"""Read-only benchmark readers and capability payloads. Run: python3 -B -m unittest tests.test_bench_data"""
import hashlib
import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_data as bd  # noqa: E402
import colab_run as cr  # noqa: E402


def run(label, seed, ante=3, won=False, at=1, **more):
    # Small values are relative fixture offsets after all documented breaks; large values stay absolute.
    timestamp = 1_800_000_000 + at if isinstance(at, (int, float)) and 0 <= at < 100_000_000 else at
    return {"label": label, "seed": seed, "ante": ante, "won": won, "time": timestamp, "minutes": 2,
            "deck": "ANAGLYPH", "stake": "GOLD", "sims": 100, "advisor_seed": 42,
            "commit": "abc1234", "states": f"/remote/shops/{seed}", "log": [], **more}


def write_runs(root, records, tail=""):
    root.mkdir(parents=True, exist_ok=True)
    (root / "runs.jsonl").write_text("probe-1\n" + "".join(json.dumps(r) + "\n" for r in records) + tail)


def tree_hash(root):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in root.rglob("*") if p.is_file()}


class Readers(unittest.TestCase):
    def test_probe_and_a_partial_tail_are_tolerated_and_counted(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "runs.jsonl"
            path.write_text('probe-2\n{"seed": "BAVANG01"}\n{"seed":')
            self.assertEqual([r["seed"] for r in bd.read_jsonl(path)], ["BAVANG01"])
            problems = bd.read_problems(path)
            self.assertEqual(len(problems), 1)
            self.assertTrue(problems[0]["tail"])

    def test_latest_non_void_record_of_the_exact_label_wins(self):
        records = [run("bench-gold-a", "BAVANG01", ante=2, at=1),
                   run("bench-gold-a", "BAVANG01", ante=8, at=2, void="crash"),
                   run("bench-gold-a", "BAVANG01", ante=4, at=3),
                   run("bench-gold-b", "BAVANG01", ante=8, won=True, at=99)]
        self.assertEqual(bd.select_series(records, "bench-gold-a")["BAVANG01"]["ante"], 4)
        self.assertEqual(bd.select_series(records, "bench-gold-a", ["BAVANG02"]), {})
        tied = [run("bench-gold-a", "BAVANG01", ante=4, at=3), run("bench-gold-a", "BAVANG01", ante=5, at=3)]
        self.assertEqual(bd.select_series(tied, "bench-gold-a")["BAVANG01"]["ante"], 5)  # file order breaks equal-time retries

    def test_pre_break_baselines_are_warned_about_and_not_auto_selected(self):
        current = [run("bench-gold-new", "BAVANG01", at=2)]
        old = [run("bench-gold-old", "BAVANG01", at=1_700_000_000)]
        self.assertTrue(any("2026-11-01" in reason for reason in bd.compatibility(current, old)))
        runs, warnings = bd.completed_runs(current, old, "bench-gold-new", ["BAVANG01"])
        self.assertEqual(runs, [])
        self.assertTrue(warnings)
        runs, warnings = bd.completed_runs(current, old, "bench-gold-new", ["BAVANG01"], "bench-gold-old")
        self.assertEqual([r["label"] for r in runs], ["bench-gold-old"])  # named, it is shown, with the warning
        self.assertTrue(any("2026-11-01" in warning for warning in warnings))

    def test_structured_points_share_the_fixed_blind_scale(self):
        got = bd.normalize_progress([
            {"v": 1, "ante": 1, "slot": "small", "win": 0.2, "score": 10, "target": 100},
            {"v": 1, "ante": 1, "slot": "small", "win": 0.4, "score": 20, "target": 100},
            {"v": 1, "ante": 1, "slot": "big", "win": None, "score": 50, "target": 100},
        ])
        self.assertEqual(got["metric"], "advisor win chance")
        self.assertEqual(got["covered"], 2)
        self.assertIsNone(got["points"][2]["value"])  # no ratio is substituted into a win-chance series
        self.assertEqual([round(p["x"], 5) for p in got["points"]], [0.25, 0.75, 1.5])
        ratio = bd.normalize_progress([{"ante": 2, "blind": "Boss", "score": 50, "target": 200}])
        self.assertEqual((ratio["metric"], ratio["points"][0]["value"], ratio["points"][0]["x"]),
                         ("projected score / target", 0.25, 5.5))

    def test_legacy_verbose_is_a_labelled_fallback_not_an_action_log(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "attempt.log"
            path.write_text(
                "  ante 2 Big Blind: 100/300 · hands 3 discards 1 · sell Misprint, play H_8 H_9 (Pair 250, win 0.25)\n"
                "  ante 2 Boss Blind: 100/500 · hands 2 discards 1 · discard H_8 (High Card 100, win None)\n"
                "  !!! FALLBACK, not the model's choice\n")
            got, anomalies = bd.parse_legacy_log(path)
            self.assertEqual(got["source"], "legacy-verbose")
            self.assertEqual(got["metric"], "advisor win chance")
            self.assertEqual([p["action"] for p in got["points"]], ["play", "discard"])
            self.assertEqual(got["points"][0]["win"], 0.25)
            self.assertIsNone(got["points"][1]["win"])
            self.assertEqual(len(anomalies), 1)
            self.assertEqual(bd.progress_for({"log": ["ante 1 Small: 1/2"]})["source"], "unavailable")

    def test_retry_agent_log_uses_the_kept_folder_basename_exactly(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for name, pick in (("BAVANG15", "old"), ("BAVANG15-2", "new")):
                (root / "shops" / name).mkdir(parents=True)
                (root / "agent").mkdir(exist_ok=True)
                (root / "agent" / f"{name}.jsonl").write_text(json.dumps(
                    {"screen": "shop", "ante": 2, "round": 1, "moves": ["leave", pick], "advisor": 0, "pick": 1,
                     "override": True, "fallback": False, "turns": []}) + "\n")
            record = {"_folder": str(root / "shops/BAVANG15-2")}
            self.assertEqual(bd.agent_log_path(record), root / "agent/BAVANG15-2.jsonl")
            decisions, _ = bd.decisions_for(record)
            self.assertEqual([d["pick"] for d in decisions], ["new"])

    def test_proper_boss_names_use_the_boss_slot_without_sequence_inference(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "legacy.log"
            line = lambda ante, blind: (f"  ante {ante} {blind}: 0/100 · hands 4 discards 2 · "
                                        "play H_8 (High Card 120, win 0.5)\n")
            path.write_text("".join(line(ante, blind) for ante, blind in [
                (1, "Big Blind"), (1, "The Manacle"), (2, "Big Blind"), (2, "The Needle"),
                (3, "The House"), (4, "The Fish"), (5, "The Wheel"), (6, "The Wall")]))
            got, _ = bd.parse_legacy_log(path)
            self.assertEqual(got["covered"], 8)
            self.assertEqual(got["unpositioned"], 0)
            self.assertEqual((got["points"][-1]["ante"], got["points"][-1]["blind"],
                              got["points"][-1]["blind_index"]), (6, "The Wall", 17))
            path.write_text(line(1, "The Wall"))
            fragment, _ = bd.parse_legacy_log(path)
            self.assertEqual(fragment["unpositioned"], 0)
            self.assertEqual(fragment["points"][0]["blind_index"], 2)
            self.assertEqual(bd.normalize_progress([{"ante": 1, "slot": 3, "win": 0.5}])["unpositioned"], 1)


class Benches(unittest.TestCase):
    def test_the_seed_says_its_deck_and_a_batch_is_of_one_benchmark(self):
        seeds = bd.bench_seeds()  # today's
        self.assertEqual((len(seeds), [seeds[f"BAVALL{i:02d}"] for i in (1, 3, 4, 37, 39, 45)]),
                         (45, ["RED", "RED", "BLUE", "ANAGLYPH", "ANAGLYPH", "ERRATIC"]))
        self.assertEqual((bd.bench_of(["BAVANG25"]), bd.bench_of(["BAVDECK1"])), ("Anaglyph Deck", None))
        self.assertIsNone(bd.bench_error(["BAVALL45", "BAVALL01"]))
        for wrong in (["BAVALL01", "BAVANG01"], ["BAVALL46"], ["BAVDECK1"]):
            self.assertIn("one benchmark", bd.bench_error(wrong))

    def test_a_batch_of_15_decks_is_whole_with_every_seed_on_its_own_deck(self):
        rows = [run("bench-gold-x", s, at=1, deck=deck, ended="game over") for s, deck in bd.bench_seeds().items()]
        with tempfile.TemporaryDirectory() as d:
            write_runs(Path(d) / "bot", rows)
            self.assertIn("bench-gold-x: 45 canonical results", "\n".join(bd.batch_handoff("bench-gold-x", d)))
            rows[4]["deck"] = "ANAGLYPH"
            write_runs(Path(d) / "bot", rows[:44])
            self.assertEqual(list(bd.batch_handoff("bench-gold-x", d)), ["bench-gold-x incomplete: BAVALL05 played on ANAGLYPH, not BLUE, BAVALL45 missing"])

    def test_two_batches_of_15_decks_compare_whatever_seed_each_logged_first(self):
        a, b = ([run(f"bench-gold-{n}", s, at=1_800_000_000, deck=bd.bench_seeds()[s])] for n, s in (("a", "BAVALL01"), ("b", "BAVALL45")))
        self.assertEqual(bd.compatibility(a, b), [])


class Runs(unittest.TestCase):
    SEEDS = ["BAVANG01", "BAVANG02"]

    def setUp(self):
        self.enterContext(mock.patch.object(bd, "BENCHES", {"two": dict.fromkeys(self.SEEDS, "ANAGLYPH")}))

    def series(self, label, at, model=None, thinking="high", seeds=None, **extra):
        if model:
            extra.update(strategy="agent", agent={"model": model, "thinking": thinking, "cli": "vibe"})
        return [run(label, seed, at=at, **extra) for seed in seeds or self.SEEDS]

    def named(self, records, current=None, label="llm-gold-now", **kwargs):
        current = current or self.series(label, 99, "claude-sonnet-5-5")
        runs, warnings = bd.completed_runs(current, records + current, label, self.SEEDS, **kwargs)
        return [(r["name"], r["label"]) for r in runs], warnings

    def test_short_names(self):
        for model, name in {"mistral-5-0-nano": "Nano", "claude-sonnet-5-5": "Sonnet", "claude-haiku-5-5": "Haiku",
                            "deepseek-v4-1-flash-1017": "Flash", "gpt-6.1-terra": "Terra", "gpt-6": "GPT 6",
                            "gemini-helium-high": "Helium", "zai-glm-5-3": "GLM", None: "LLM"}.items():
            self.assertEqual(bd.short_name(model), name)

    def test_finds_the_newest_finished_run_of_each_player_with_the_bot_first(self):
        records = [*self.series("bench-gold-a", 1), *self.series("bench-gold-b", 2),
                   *self.series("llm-gold-nano-a", 3, "mistral-5-0-nano"), *self.series("llm-gold-nano-b", 4, "mistral-5-0-nano"),
                   *self.series("llm-gold-haiku", 5, "claude-haiku-5-5", seeds=self.SEEDS[:1]),  # not finished
                   *self.series("bench-gold-small", 6, budget="small"), *self.series("bench-gold-noskip", 7, never_skip=True),
                   *self.series("bench-gold-other", 8, stake="WHITE"), *self.series("my-tryout", 9)]
        self.assertEqual(self.named(records), ([("Bot", "bench-gold-b"), ("Nano", "llm-gold-nano-b")], []))

    def test_a_batch_with_one_seed_played_lists_no_other_unfinished_run(self):
        one = self.SEEDS[:1]
        records = [*self.series("bench-gold-whole", 1), *self.series("llm-gold-part", 2, "mistral-5-0-nano", seeds=one)]
        runs, _ = bd.completed_runs(self.series("bench-gold-now", 9, seeds=one), records, "bench-gold-now", one)
        self.assertEqual([r["label"] for r in runs], ["bench-gold-whole"])

    def test_a_batch_is_named_by_its_model_before_its_first_seed_ends(self):
        with tempfile.TemporaryDirectory() as d:
            split = Path(d) / "split"
            split.mkdir()
            (split / "state.json").write_text(json.dumps({
                "label": "llm-gold-now", "args": ["--bench", "--strategy", "agent", "--agent-model", "claude-sonnet-5-5",
                                                  "--agent-thinking", "high", "--agent-cli", "claude"],
                "tasks": [{"seed": s, "state": "waiting"} for s in self.SEEDS]}))
            batch = bd.build_payload({"type": "split", "path": split}, data_dir=Path(d))["batch"]
            self.assertEqual((batch["current_name"], batch["thinking"], batch["cli"]), ("Sonnet", "high", "claude"))

    def test_runs_of_one_short_name_say_what_they_differ_in(self):
        records = [*self.series("llm-gold-n-high", 1, "mistral-5-0-nano"), *self.series("llm-gold-n-low", 2, "mistral-5-0-nano", "low"),
                   *self.series("llm-gold-f-m", 3, "mistral-5-0-flash"), *self.series("llm-gold-f-d", 4, "deepseek-v4-1-flash-1017"),
                   *self.series("llm-gold-s-old", 5, "claude-sonnet-5-5", commit="aaa1111")]
        names = dict((label, name) for name, label in self.named(records)[0])
        self.assertEqual(names, {"llm-gold-n-high": "Nano high", "llm-gold-n-low": "Nano low",
                                 "llm-gold-f-m": "Flash Mistral", "llm-gold-f-d": "Flash Deepseek",
                                 "llm-gold-s-old": "Sonnet aaa1111"})  # the batch on show is Sonnet too, of another commit

    def test_a_named_run_comes_first_and_the_rest_stay(self):
        records = [*self.series("bench-gold-a", 1, commit="aaa1111"), *self.series("bench-gold-b", 2, commit="bbb2222"),
                   *self.series("llm-gold-nano", 3, "mistral-5-0-nano")]
        self.assertEqual(self.named(records, explicit="bench-gold-a")[0],
                         [("Bot aaa1111", "bench-gold-a"), ("Bot bbb2222", "bench-gold-b"), ("Nano", "llm-gold-nano")])
        self.assertEqual(self.named(records, explicit="none"), ([], []))
        found, warnings = self.named(records, explicit="bench-gold-gone")
        self.assertEqual([name for name, _ in found], ["Bot", "Nano"])
        self.assertIn("bench-gold-gone", warnings[0])


class Payloads(unittest.TestCase):
    @mock.patch.object(bd, "BENCHES", {"two": {"BAVANG01": "ANAGLYPH", "BAVANG02": "ANAGLYPH"}})
    def test_live_split_uses_state_settings_for_a_complete_auto_baseline(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, split = root / "data", root / "split"
            seeds = ["BAVANG01", "BAVANG02"]
            write_runs(data / "bot", [run("bench-gold-old", s, at=10) for s in seeds])
            write_runs(data / "bot-colab-new", [run("bench-gold-incomplete", seeds[0], at=20)])
            split.mkdir()
            (split / "state.json").write_text(json.dumps({
                "label": "llm-gold-current", "commit": "def5678", "args": ["--bench", "-v"], "pilot": False,
                "machines": {}, "tasks": [{"seed": s, "slot": None, "state": "waiting", "tries": 0} for s in seeds]}))
            payload = bd.build_payload({"type": "split", "path": split}, data_dir=data)
            self.assertEqual([(r["label"], r["name"]) for r in payload["runs"]], [("bench-gold-old", "Bot")])
            self.assertEqual(payload["cells"][0]["runs"]["bench-gold-old"]["comparison"], None)  # not played yet
            self.assertEqual([c["state"] for c in payload["cells"]], ["queued", "queued"])
            self.assertEqual(payload["anomalies"], [])
            standalone = bd.build_payload({"type": "split", "path": split}, baseline="none", data_dir=data)
            self.assertEqual(standalone["runs"], [])
            self.assertEqual(standalone["cells"][0]["runs"], {})
            self.assertFalse(any(c["id"] == "h2h" for c in standalone["cards"]))

    def test_live_attempt_does_not_inherit_an_earlier_result_and_remote_has_no_local_content(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, split = root / "data", root / "split"
            old = run("bench-gold-x", "BAVANG02", ante=7, at=1)
            write_runs(data / "bot", [old])
            split.mkdir()
            now = int(time.time())
            tasks = [
                {"seed": "BAVANG02", "state": "playing", "on": "pc", "id": "BAVANG02.pc.2", "tries": 2, "started": now},
                {"seed": "BAVANG03", "state": "playing", "on": "a", "id": "BAVANG03.a.1", "tries": 1,
                 "started": now, "mark": "24156"},
            ]
            (split / "state.json").write_text(json.dumps({"label": "bench-gold-x", "args": ["--bench", "-v"],
                "machines": {"a": {"heard": now}}, "tasks": tasks}))
            (split / "BAVANG02.pc.2.log").write_text(
                "  ante 1 Small Blind: 0/100 · hands 4 discards 2 · play H_8 (High Card 120, win 0.5)\n")
            payload = bd.build_payload({"type": "split", "path": split}, baseline="none", data_dir=data)
            live, remote = payload["cells"]
            self.assertEqual((live["state"], live["ante"], live["retry"]), ("live", None, 2))
            self.assertEqual(live["progress"]["metric"], "advisor win chance")
            self.assertTrue(remote["remote_live"])
            self.assertFalse(remote["content"])
            self.assertIn("heartbeat_age", remote)
            self.assertEqual(remote["remote_mark"], 24156)
            self.assertEqual([worker["name"] for worker in payload["workers"]], ["This PC", "Colab a"])

    def test_pilot_cells_are_keyed_by_seed_and_worker(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, split = root / "data", root / "split"
            data.mkdir()
            split.mkdir()
            tasks = [{"seed": "BAVANG01", "slot": slot, "on": slot, "state": "done", "id": f"BAVANG01.{slot}.1",
                      "folder": str(root / slot), "tries": 1, "ante": 2 + i, "won": False} for i, slot in enumerate(("pc", "a"))]
            (split / "state.json").write_text(json.dumps({"label": "split-pilot-x", "pilot": True, "args": [], "machines": {}, "tasks": tasks}))
            for task in tasks:
                (split / f"{task['id']}.json").write_text(json.dumps(run("split-pilot-x", "BAVANG01", ante=task["ante"])))
            payload = bd.build_payload({"type": "split", "path": split}, baseline="none", data_dir=data)
            self.assertEqual({c["key"] for c in payload["cells"]}, {"BAVANG01@pc", "BAVANG01@a"})
            self.assertEqual({w["id"] for w in payload["workers"]}, {"pc", "a"})

    def test_an_explicit_baseline_label_builds_a_payload(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, current = root / "data", root / "current"
            write_runs(data / "bot", [run("bench-gold-old", "BAVANG01", at=1)])
            write_runs(current, [run("bench-gold-new", "BAVANG01", at=2)])
            payload = bd.build_payload({"type": "label", "label": "bench-gold-new", "directory": str(current)},
                                       baseline="bench-gold-old", data_dir=data)
            self.assertEqual(payload["runs"][0]["label"], "bench-gold-old")
            self.assertEqual(payload["cells"][0]["runs"]["bench-gold-old"]["comparison"], "tie")

    @mock.patch.object(bd, "BENCHES", {"two": {"BAVANG01": "ANAGLYPH", "BAVANG02": "ANAGLYPH"}})
    def test_each_finished_run_has_its_own_comparison_and_head_to_head(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, current = root / "data", root / "current"
            nano = {"strategy": "agent", "agent": {"model": "mistral-5-0-nano", "thinking": "high"}}
            point = {"ante": 1, "slot": "small", "win": 0.5, "score": 50, "target": 100}
            write_runs(data / "bot", [
                run("bench-gold-old", "BAVANG01", ante=4, at=1, progress=[point]), run("bench-gold-old", "BAVANG02", ante=8, won=True, at=1),
                run("llm-gold-nano", "BAVANG01", ante=8, at=1, **nano), run("llm-gold-nano", "BAVANG02", ante=3, at=1, **nano)])
            write_runs(current, [run("llm-gold-now", seed, ante=5, at=2, strategy="agent",
                                     agent={"model": "claude-sonnet-5-5", "thinking": "high"}) for seed in ("BAVANG01", "BAVANG02")])
            payload = bd.build_payload({"type": "label", "label": "llm-gold-now", "directory": str(current)}, data_dir=data)
            self.assertEqual(payload["batch"]["current_name"], "Sonnet")
            heads = {r["name"]: next(c for c in r["cards"] if c["id"] == "h2h") for r in payload["runs"]}
            self.assertEqual((heads["Bot"]["value"], heads["Bot"]["detail"]),
                             ("Sonnet 1–1 Bot", "W 0–1 · deeper 1–0 · 0 ties"))
            self.assertEqual((heads["Nano"]["value"], heads["Nano"]["detail"]),
                             ("Sonnet 1–1 Nano", "W 0–0 · deeper 1–1 · 0 ties"))
            first, second = (cell["runs"] for cell in payload["cells"])
            self.assertEqual([first[k]["comparison"] for k in ("bench-gold-old", "llm-gold-nano")], ["current", "other"])
            self.assertEqual([second[k]["comparison"] for k in ("bench-gold-old", "llm-gold-nano")], ["other", "current"])
            self.assertEqual(first["bench-gold-old"]["ghost"]["points"], [[0.5, 0.5, 0.5]])
            self.assertEqual(first["llm-gold-nano"]["ghost"]["points"], [])
            self.assertNotRegex(json.dumps(payload), r"(?i)baseline")

    def test_label_less_sidecars_do_not_become_phantom_live_cells(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            current = root / "current"
            write_runs(current, [run("bench-gold-new", "BAVANG01", at=1)])
            for folder, seed, label in (("BAVANG02", "BAVANG02", "bench-gold-new"), ("BOT00001", "BOT00001", "")):
                sidecar = current / "shops" / folder
                sidecar.mkdir(parents=True)
                (sidecar / "progress.jsonl").write_text(json.dumps(
                    {"ante": 1, "slot": "small", "seed": seed, "label": label, "win": 0.5}) + "\n")
            payload = bd.build_payload({"type": "label", "label": "bench-gold-new", "directory": str(current)},
                                       baseline="none", data_dir=root)
            self.assertEqual({c["seed"] for c in payload["cells"]}, {"BAVANG01", "BAVANG02"})
            self.assertNotIn("BOT00001", {c["seed"] for c in payload["cells"]})

    def test_override_payload_is_minimal_but_tool_anomalies_remain(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            record = run("llm-gold-x", "BAVANG01", agent={"model": "m", "tokens": 4})
            write_runs(bot, [record])
            folder = bot / "shops/BAVANG01"
            folder.mkdir(parents=True)
            (bot / "agent").mkdir()
            (bot / "agent/BAVANG01.jsonl").write_text(json.dumps({
                "time": 1, "screen": "shop", "ante": 2, "round": 1, "money": 8,
                "moves": ["leave", "buy"], "advisor": 0, "pick": 1, "override": True, "fallback": False,
                "turns": [{"reply": "private model text", "tokens": {"totalTokens": 999}, "tools": ["fetch: web"]}]
            }) + "\n")
            payload = bd.build_payload({"type": "label", "label": "llm-gold-x", "directory": str(bot)},
                                       baseline="none", data_dir=root)
            override = payload["cells"][0]["overrides"][0]
            self.assertEqual((override["advisor"], override["pick"]), ("leave", "buy"))
            for key in ("turns", "moves", "reply", "tokens", "commands"):
                self.assertNotIn(key, override)
            self.assertTrue(any("fetch: web" in event["message"] for event in payload["anomalies"]))

    def test_anomaly_events_are_clean_deduplicated_and_newest_first(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            record = run("llm-gold-x", "BAVANG01", at=400, errors=2)
            write_runs(bot, [record])
            (bot / "shops/BAVANG01").mkdir(parents=True)
            (bot / "agent").mkdir()
            records = [
                {"time": 1_800_000_100, "turns": [{"tools": ['search: {"query": "Older query"}']}]},
                {"time": 1_800_000_200, "turns": [{"tools": ['search: {"query": "Older query"}']}]},
                {"time": 1_800_000_300, "turns": [{"tools": [
                    "search: Searching the web: 'Newer query' {\"query\": \"Newer query\"}", "fetch: web"]}]},
            ]
            (bot / "agent/BAVANG01.jsonl").write_text("".join(json.dumps(item) + "\n" for item in records))
            payload = bd.build_payload({"type": "label", "label": "llm-gold-x", "directory": str(bot)},
                                       baseline="none", data_dir=root)
            events = payload["anomalies"]
            self.assertEqual(len(events), 4)
            self.assertEqual([event["timestamp"] for event in events],
                             sorted((event["timestamp"] for event in events), reverse=True))
            self.assertEqual((events[0]["kind"], events[0]["timestamp"]), ("error", 1_800_000_400.0))
            searches = [event for event in events if event["kind"] == "search"]
            self.assertEqual([event["timestamp"] for event in searches], [1_800_000_300.0, 1_800_000_200.0])
            self.assertEqual([event["message"] for event in searches],
                             ["BAVANG01 web search: Newer query", "BAVANG01 web search: Older query"])
            fetch = next(event for event in events if event["kind"] == "tool")
            self.assertEqual(fetch["message"], "BAVANG01: tool: fetch: web")
            for event in events:
                self.assertEqual((event["worker"], event["seed"]), ("This PC", "BAVANG01"))
                self.assertEqual(event["time"], time.strftime("%m-%d %H:%M", time.localtime(event["timestamp"])))
                self.assertRegex(event["time"], r"^\d{2}-\d{2} \d{2}:\d{2}$")
                self.assertNotIn("Searching the web", event["message"])
                self.assertNotIn('{"query"', event["message"])

    def live_log(self, root, lines, written, state="playing"):
        """The payload of a split with one seed on this PC, its log last written at `written`."""
        split = Path(root) / "split"
        split.mkdir(exist_ok=True)
        (split / "state.json").write_text(json.dumps({"label": "llm-gold-now", "args": ["--bench", "--agent-model", "claude-sonnet-5-5"],
            "tasks": [{"seed": "BAVANG01", "state": state, "on": "pc", "id": "BAVANG01.pc.1", "tries": 1}]}))
        log = split / "BAVANG01.pc.1.log"
        log.write_text("".join(line + "\n" for line in lines))
        os.utime(log, (written, written))
        payload = bd.build_payload({"type": "split", "path": split}, data_dir=Path(root))
        return payload["cells"][0], [(e["kind"], e["message"], e["timestamp"]) for e in payload["anomalies"]]

    PLAY = "  ante 6 Big Blind: 0/100 · hands 4 discards 2 · play H_8 (High Card 120, win 0.5)"

    def test_a_wait_for_the_limit_is_a_pause_while_it_lasts_and_after(self):
        def clock(moment):
            return time.strftime("%H:%M", time.localtime(moment))
        now = time.time()
        with tempfile.TemporaryDirectory() as d:
            until = now + 40 * 60
            wait = f"  AGENT WAITS: five hour limit 90% used, until {clock(until)}"
            cell, events = self.live_log(d, [self.PLAY, wait, wait, wait], now - 300)
            self.assertEqual(cell["paused_until"], clock(until))
            self.assertEqual([(kind, message) for kind, message, _ in events],
                             [("pause", f"BAVANG01: paused until {clock(until)}: five hour limit 90% used")])
            self.assertAlmostEqual(events[0][2], now - 300 - 1200, delta=2)  # three lines, ten minutes apart
            # over, and the run went on: still told, at its end, and the seed is plainly live again
            until = now - 30 * 60
            wait = f"  AGENT WAITS: five hour limit 90% used, until {clock(until)}"
            cell, events = self.live_log(d, [self.PLAY, wait, wait, self.PLAY], now - 60)
            self.assertNotIn("paused_until", cell)
            self.assertNotIn("quiet_min", cell)
            self.assertEqual([(kind, message) for kind, message, _ in events],
                             [("pause", f"BAVANG01: paused for about 15 min, until {clock(until)}: five hour limit 90% used")])
            self.assertAlmostEqual(events[0][2], until, delta=61)

    def test_a_silent_seed_on_this_pc_is_a_stall_but_not_while_it_waits_or_once_it_ended(self):
        now = time.time()
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.live_log(d, [self.PLAY], now - 16 * 60)[1], [])
            cell, events = self.live_log(d, [self.PLAY], now - 25 * 60 - 5)
            self.assertEqual((cell["quiet_min"], events[0][:2]),
                             (25, ("stall", "BAVANG01: nothing logged for 25 min, a hang or a very slow analysis")))
            self.assertEqual(self.live_log(d, [self.PLAY], now - 3600, state="failed")[1], [])
            # a wait that ended 25 minutes ago with no word since: the silence counts from its end
            wait = time.strftime("  AGENT WAITS: limit, until %H:%M", time.localtime(now - 25 * 60))
            cell, events = self.live_log(d, [self.PLAY, wait], now - 30 * 60)
            self.assertIn(cell["quiet_min"], (25, 26))
            self.assertEqual([kind for kind, _, _ in events], ["stall", "pause"])

    def test_a_run_that_died_while_it_waited_is_not_paused(self):
        now = time.time()
        clock = time.strftime("%H:%M", time.localtime(now + 3 * 3600))
        lines = [self.PLAY, f"  AGENT WAITS: limit, until {clock}"]
        with tempfile.TemporaryDirectory() as d:
            cell, events = self.live_log(d, lines, now - 3600)  # it would have said so again each ten minutes
            self.assertNotIn("paused_until", cell)
            self.assertIn(cell["quiet_min"], (59, 60))
            self.assertEqual([kind for kind, _, _ in events], ["stall", "pause"])
            for state in ("failed", "waiting"):  # stopped by hand: no pause with a time still to come
                _, events = self.live_log(d, lines, now - 300, state=state)
                self.assertEqual([(kind, message) for kind, message, _ in events],
                                 [("pause", f"BAVANG01: stopped while paused until {clock}: limit")])
                self.assertAlmostEqual(events[0][2], now - 300, delta=2)

    def test_a_rented_machines_wait_has_a_length_but_no_clock_time(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "x.log"
            wait = "  AGENT WAITS: limit, until 03:10"
            log.write_text("\n".join([self.PLAY, wait, wait, self.PLAY]))
            pause, = bd.pauses_for({"_log": str(log), "_worker": "a"}, time.time())
            self.assertEqual((pause["minutes"], pause["until"], pause["ends"], pause["waiting"]), (15, None, None, False))

    def test_a_clock_time_is_found_across_midnight(self):
        late = time.mktime((2026, 12, 24, 23, 28, 30, 0, 0, -1))
        self.assertEqual(time.strftime("%d %H:%M", time.localtime(bd._clock_near("00:31", late, True))), "25 00:31")
        self.assertEqual(time.strftime("%d %H:%M", time.localtime(bd._clock_near("23:28", late, True))), "24 23:28")
        self.assertEqual(time.strftime("%d %H:%M", time.localtime(bd._clock_near("23:50", late, False))), "23 23:50")

    def test_cost_never_sums_overlapping_shared_account_counters(self):
        def cell(start, end, at):
            return ("s", {}, {"agent": {"budget_used_eur": [start, end]}, "time": at})
        cost = bd._cost([cell(10, 12, 1), cell(11, 13, 2)])
        self.assertEqual(cost["value"], 3)
        self.assertTrue(cost["approximate"])
        self.assertIn("not summed", cost["label"])
        self.assertEqual(bd._cost([cell(0, 100, 2), cell(50, 60, 1)])["value"], 50)  # chronological, not min/max samples
        self.assertIsNone(bd._cost([cell(10, 5, 1)]))  # a counter reset is not zero spend
        usd = bd._cost([("s", {}, {"agent": {"usd": 1.25, "tokens": 99, "budget_used_eur": [1, 2]}})])
        self.assertEqual((usd["value"], usd["unit"]), (1.25, "USD"))
        self.assertIsNone(bd._cost([("s", {}, {"agent": {"budget_used_eur": [None, None]}})]))

    def test_unordered_override_is_not_positioned_from_a_global_round_counter(self):
        points = bd.normalize_progress([{"ante": 1, "slot": "big", "win": 0.5, "line": 1}])["points"]
        decisions = [{"time": 123, "screen": "shop", "ante": 2, "round": 7,
                      "pick": "buy Hack", "advisor": "leave the shop", "override": True}]
        pins = bd._override_pins(points, decisions)
        self.assertIsNone(pins[0]["boundary"])
        self.assertIsNone(pins[0]["after_ante"])

    def test_compact_token_counts_promote_a_rounded_thousand(self):
        self.assertEqual(bd._compact_count(999_999, "tokens"), "1M tokens")
        self.assertEqual(bd._compact_count(999_499, "tokens"), "999.5k tokens")
        self.assertEqual(bd._compact_count(999_999_999, "tokens"), "1B tokens")
        self.assertEqual(bd._compact_count(56_539_319, "tokens"), "56.5M tokens")

    def test_legacy_replay_baseline_workers_summaries_and_spend_regressions(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, current, saved = root / "data", root / "data/split/current", root / "data/split/saved"
            current.mkdir(parents=True)
            saved.mkdir(parents=True)

            def verbose(ante, blind):
                return (f"  ante {ante} {blind}: 0/100 · hands 4 discards 2 · "
                        "play H_8 (High Card 120, win 0.5)\n")

            old = run("bench-gold-old", "BAVANG22", ante=5, won=False, at=1, minutes=49.5)
            replay = run("bench-gold-old", "BAVANG22", ante=6, won=False, at=2, minutes=76.9)
            won = run("bench-gold-old", "BAVANG01", ante=8, won=True, at=1, minutes=80)
            write_runs(data / "bot", [old, replay, won])
            (saved / "state.json").write_text(json.dumps({
                "label": "bench-gold-old", "commit": "abc1234", "args": ["--bench", "-v"],
                "machines": {}, "tasks": [{"seed": "BAVANG22", "state": "done", "on": "a",
                                            "id": "BAVANG22.a.1", "ante": 5, "won": False}]}))
            (saved / "BAVANG22.a.1.json").write_text(json.dumps(old))
            (saved / "BAVANG22.a.1.log").write_text(
                verbose(5, "The Wall") + "run 1: ante 5 · 49.5 min · Old Joker\n")
            (saved / "BAVANG22.pc.2.log").write_text(
                verbose(1, "Big Blind") + verbose(6, "Small Blind") +
                "run 1: ante 6 · 76.9 min · Splash, Hack\n")

            agent = {"model": "mistral-5-0-nano", "decisions": 2, "overrides": 2,
                     "tokens": 56_539_319, "budget_used_eur": [12.752, 14.546]}
            summary = run("llm-gold-current", "BAVANG22", ante=6, won=False, at=30,
                          minutes=58.9, agent=agent)
            (current / "BAVANG22.a.1.json").write_text(json.dumps(summary))
            points = [(1, "Big Blind"), (1, "The Manacle"), (2, "Big Blind"), (2, "The Needle"),
                      (3, "The House"), (4, "The Fish"), (5, "The Wheel"), (6, "The Wall")]
            log = verbose(*points[0])
            log += "  AGENT shop a1 $5: buy Hack  [override; advisor: leave the shop]\n"
            log += "  AGENT pack a1 $5: pick Hack  [override; advisor: pick Joker]\n"
            log += "".join(verbose(*point) for point in points[1:])
            log += "run 1: ante 6 · 58.9 min · Splash, Hack\n"
            (current / "BAVANG22.a.1.log").write_text(log)
            agent_dir = root / "remote/agent"
            agent_dir.mkdir(parents=True)
            structured = [
                {"time": 1_800_000_001, "screen": "shop", "ante": 1, "round": 6, "money": 5,
                 "pick": "buy Hack", "advisor": "leave the shop", "override": True, "fallback": False,
                 "turns": [{"tools": ["fetch: web"]}]},
                {"time": 1_800_000_002, "screen": "pack", "ante": 1, "round": 7, "money": 5,
                 "pick": "pick Hack", "advisor": "pick Joker", "override": True, "fallback": False, "turns": []},
            ]
            (agent_dir / "BAVANG22.jsonl").write_text("".join(json.dumps(record) + "\n" for record in structured))
            (current / "state.json").write_text(json.dumps({
                "label": "llm-gold-current", "commit": "cd3990401234567",
                "args": ["--bench", "-v", "--strategy", "agent"], "machines": {"a": {"heard": 1_800_000_030}},
                "tasks": [{"seed": "BAVANG22", "slot": None, "state": "done", "tries": 1, "on": "a",
                           "id": "BAVANG22.a.1", "ante": 6, "won": False, "minutes": 58.9,
                           "folder": str(root / "remote/shops/BAVANG22")},
                          {"seed": "BAVANG01", "slot": None, "state": "waiting", "tries": 0}]}))

            payload = bd.build_payload({"type": "split", "path": current},
                                       baseline="bench-gold-old", data_dir=data)
            self.assertEqual([cell["seed"] for cell in payload["cells"]], ["BAVANG01", "BAVANG22"])
            self.assertEqual([worker["id"] for worker in payload["workers"]], ["a"])
            self.assertEqual(payload["workers"][0]["name"], "Colab a")
            queued, cell = payload["cells"]
            self.assertEqual((queued["state"], queued["worker"]), ("queued", None))
            self.assertEqual((cell["progress"]["covered"], cell["progress"]["unpositioned"]), (8, 0))
            self.assertEqual((cell["status"]["ante"], cell["status"]["blind"], cell["status"]["phase"]),
                             (6, "The Wall", "ended"))
            self.assertEqual(cell["ante_progress"]["slots"]["17"]["state"], "died")
            self.assertEqual([pin["boundary"] for pin in cell["overrides"]], [2, 2])
            self.assertTrue(any("fetch: web" in event["message"] for event in payload["anomalies"]))  # structured JSONL was read
            saved_run = cell["runs"]["bench-gold-old"]
            self.assertEqual(saved_run["ghost"]["source"], "legacy-verbose")
            self.assertEqual(len(saved_run["ghost"]["points"]), 2)  # the L6 replay, not the L5 error attempt
            self.assertEqual((saved_run["mark"]["ante"], saved_run["mark"]["blind"]),
                             (6, "Small Blind"))

            cards = {card["id"]: card for card in payload["cards"] + payload["runs"][0]["cards"]}
            self.assertEqual((cards["run"]["label"], cards["run"]["value"]), ("BOT", "1/2 wins"))
            self.assertEqual(cards["run"]["detail"], "mean Ante 7.00")
            self.assertIn("Same 1 seeds", cards["run"]["tooltip"])
            self.assertEqual(cards["h2h"]["detail"], "W 0–0 · deeper 0–0 · 1 ties")
            self.assertEqual(cards["cost"]["value"], "56.5M tokens")
            self.assertIn("≈€1.79", cards["cost"]["detail"])
            self.assertNotIn("e+", cards["cost"]["value"] + cards["cost"]["detail"])

    def test_payload_construction_leaves_the_whole_input_tree_untouched(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, split = root / "data", root / "split"
            write_runs(data / "bot", [run("bench-gold-old", "BAVANG01", at=1)])
            split.mkdir()
            (split / "state.json").write_text(json.dumps({"label": "bench-gold-new", "args": ["--bench"], "machines": {},
                "tasks": [{"seed": "BAVANG01", "state": "waiting", "tries": 0}]}))
            before = tree_hash(root)
            bd.build_payload({"type": "split", "path": split}, data_dir=data)
            self.assertEqual(tree_hash(root), before)


class ColabUsage(unittest.TestCase):
    def test_sidecar_parsing_skips_corrupt_records_and_summarizes_latest(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "colab_usage.jsonl"
            path.write_text("".join((json.dumps({"ts": 1, "balance": 100, "rate_per_hr": 3.43, "active_assignments": 1}) + "\n",
                                      "{corrupt\n",
                                      json.dumps({"ts": 2, "balance": "98"}) + "\n",
                                      json.dumps({"ts": 3, "balance": 96.5, "rate_per_hr": 0.26, "active_assignments": 2}) + "\n",
                                      '{"ts":')))
            records = bd._colab_usage_records(d)
            self.assertEqual(len(records), 2)
            self.assertEqual((records[0]["balance"], records[-1]["balance"]), (100, 96.5))
            card = bd._colab_usage_card(d)
            self.assertEqual(card["value"], "96.50 CU")
            self.assertEqual(card["detail"], "−3.50 CU session · 0.26 CU/hr")
            self.assertIn("Account-wide", card["tooltip"])
            self.assertIn("active assignments: 2", card["tooltip"])

    def test_top_up_clamps_negative_delta_and_is_disclosed(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "colab_usage.jsonl"
            rows = [{"ts": 1, "balance": 100, "rate_per_hr": 3.43, "active_assignments": 1},
                    {"ts": 2, "balance": 125, "rate_per_hr": 3.43, "active_assignments": 1},
                    {"ts": 3, "balance": 110, "rate_per_hr": 0.26, "active_assignments": 0}]
            path.write_text("".join(json.dumps(row) + "\n" for row in rows))
            card = bd._colab_usage_card(d)
            self.assertEqual(card["value"], "110.00 CU")
            self.assertEqual(card["detail"], "−0.00 CU session · top-up · 0.26 CU/hr")
            self.assertIn("top-up detected", card["tooltip"])
            rows[-1]["balance"] = 90
            path.write_text("".join(json.dumps(row) + "\n" for row in rows))
            card = bd._colab_usage_card(d)
            self.assertEqual(card["detail"], "−10.00 CU session · top-up · 0.26 CU/hr")
            self.assertIn("top-up detected", card["tooltip"])

    def test_missing_corrupt_and_nonfinite_sidecars_produce_no_card(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertIsNone(bd._colab_usage_card(d))
            path = Path(d) / "colab_usage.jsonl"
            path.write_text('{corrupt\n[]\n{"balance": NaN}\n{"balance": "90"}\n')
            self.assertIsNone(bd._colab_usage_card(d))

    def test_payload_adds_colab_only_when_valid_and_never_calls_cli_or_network(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            data, split = root / "data", root / "split"
            write_runs(data / "bot", [run("bench-gold-old", "BAVANG01", at=1)])
            split.mkdir()
            (split / "state.json").write_text(json.dumps({"label": "bench-gold-new", "args": ["--bench"],
                "machines": {}, "tasks": [{"seed": "BAVANG01", "state": "waiting", "tries": 0}]}))
            source = {"type": "split", "path": split}
            with mock.patch.object(cr, "colab", side_effect=AssertionError("dashboard invoked Colab")), \
                    mock.patch("subprocess.run", side_effect=AssertionError("dashboard spawned a process")), \
                    mock.patch("subprocess.Popen", side_effect=AssertionError("dashboard spawned a process")), \
                    mock.patch("urllib.request.urlopen", side_effect=AssertionError("dashboard used the network")), \
                    mock.patch("http.client.HTTPSConnection", side_effect=AssertionError("dashboard used the network")):
                before = bd.build_payload(source, baseline="none", data_dir=data)
                self.assertNotIn("colab", {card["id"] for card in before["cards"]})
                rows = [{"ts": 1, "balance": 100, "rate_per_hr": 3.43, "active_assignments": 1},
                        {"ts": 2, "balance": 97.5, "rate_per_hr": 0.26, "active_assignments": 1}]
                (split / "colab_usage.jsonl").write_text("".join(json.dumps(row) + "\n" for row in rows))
                tree_before = tree_hash(root)
                after = bd.build_payload(source, baseline="none", data_dir=data)
                self.assertEqual(tree_hash(root), tree_before)
                self.assertEqual(after["cards"][:-1], before["cards"])
                self.assertEqual(after["cards"][-1]["id"], "colab")
                self.assertEqual(after["cards"][-1]["value"], "97.50 CU")
                self.assertEqual(after["cards"][-1]["detail"], "−2.50 CU session · 0.26 CU/hr")
                (split / "colab_usage.jsonl").write_text("{corrupt\n")
                corrupt = bd.build_payload(source, baseline="none", data_dir=data)
                self.assertEqual(corrupt["cards"], before["cards"])

    def test_a_lane_names_its_machine(self):
        tasks = [{"where": "Colab a (v5e)", "started": 1}, {"where": "Colab a (cpu)", "started": 2}, {"where": "Colab b (cpu)", "started": 3}]
        now = {"a": {"kind": "v6", "phase": "ready"}, "b": None}
        self.assertEqual(bd._lane_name("a", {"machines": now, "tasks": tasks}), "Colab a (v6)")  # any kind there will be
        self.assertEqual(bd._lane_name("b", {"machines": now, "tasks": tasks}), "Colab b (cpu)")  # given back
        self.assertEqual(bd._lane_name("a", {"machines": {}, "tasks": tasks}), "Colab a (cpu)")  # the last it had
        self.assertEqual(bd._lane_name("a", {"machines": {"a": {"heard": 1}}}), "Colab a")
        self.assertEqual(bd._lane_name("pc", {"machines": now, "tasks": tasks}), "This PC")

    def test_standalone_directory_uses_its_own_sidecar(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            canonical = root / "bot-colab-test"
            write_runs(canonical, [run("bench-gold-local", "BAVANG01", at=1)])
            (canonical / "colab_usage.jsonl").write_text(json.dumps(
                {"ts": 1, "balance": 42.5, "rate_per_hr": 0.26, "active_assignments": 1}) + "\n")
            payload = bd.build_payload({"type": "label", "label": "bench-gold-local", "directory": canonical},
                                       baseline="none", data_dir=root)
            card = next(card for card in payload["cards"] if card["id"] == "colab")
            self.assertEqual((card["value"], card["detail"]), ("42.50 CU", "−0.00 CU session · 0.26 CU/hr"))


if __name__ == "__main__":
    unittest.main()
