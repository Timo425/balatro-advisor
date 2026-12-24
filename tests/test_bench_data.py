"""Read-only benchmark readers and capability payloads. Run: python3 -B -m unittest tests.test_bench_data"""
import hashlib
import json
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
        selected, warnings = bd.choose_baseline(current, old, "bench-gold-new", ["BAVANG01"])
        self.assertIsNone(selected)
        self.assertTrue(warnings)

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

    def test_a_common_ratio_fallback_is_explicit_when_metrics_differ(self):
        current = bd.normalize_progress([{"ante": 1, "slot": "small", "win": 0.5, "score": 50, "target": 100}])
        baseline = bd.normalize_progress([{"ante": 1, "slot": "small", "win": None, "score": 25, "target": 100}])
        bd.align_metrics(current, baseline)
        self.assertEqual(current["metric"], "projected score / target (common fallback)")
        self.assertEqual((current["points"][0]["value"], baseline["points"][0]["value"]), (0.5, 0.25))


class Payloads(unittest.TestCase):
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
            self.assertEqual(payload["baseline"]["label"], "bench-gold-old")
            self.assertTrue(payload["capabilities"]["baseline"])
            self.assertEqual([c["state"] for c in payload["cells"]], ["queued", "queued"])
            self.assertEqual(payload["anomalies"], [])
            standalone = bd.build_payload({"type": "split", "path": split}, baseline="none", data_dir=data)
            self.assertIsNone(standalone["baseline"])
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
            self.assertEqual(payload["baseline"]["label"], "bench-gold-old")
            self.assertEqual(payload["cells"][0]["comparison"], "tie")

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
            self.assertEqual(cell["baseline_progress"]["source"], "legacy-verbose")
            self.assertEqual(cell["baseline_progress"]["covered"], 2)  # the L6 replay, not the L5 error attempt
            self.assertEqual((cell["baseline_mark"]["ante"], cell["baseline_mark"]["blind"]),
                             (6, "Small Blind"))

            cards = {card["id"]: card for card in payload["cards"]}
            self.assertEqual(cards["baseline"]["value"], "1/2 wins")
            self.assertEqual(cards["baseline"]["detail"], "mean Ante 7.00")
            self.assertIn("Same 1 seeds", cards["baseline"]["tooltip"])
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
