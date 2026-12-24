"""Read-only benchmark readers and capability payloads. Run: python3 -B -m unittest tests.test_bench_data"""
import hashlib
import json
import sys
import tempfile
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_data as bd  # noqa: E402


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
        self.assertEqual([round(p["x"], 5) for p in got["points"]], [0.33333, 0.66667, 1.5])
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

    def test_proper_boss_names_follow_sequence_and_unknown_fragments_are_not_misplotted(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "legacy.log"
            line = lambda blind: f"  ante 1 {blind}: 0/100 · hands 4 discards 2 · play H_8 (High Card 120, win 0.5)\n"
            path.write_text(line("Small Blind") + line("Big Blind") + line("The Wall"))
            got, _ = bd.parse_legacy_log(path)
            self.assertEqual([p["blind_index"] for p in got["points"]], [0, 1, 2])
            path.write_text(line("The Wall"))
            fragment, _ = bd.parse_legacy_log(path)
            self.assertEqual(fragment["points"], [])
            self.assertEqual(fragment["unpositioned"], 1)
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
            self.assertEqual(payload["baseline"], {"label": "bench-gold-old"})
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
                {"seed": "BAVANG03", "state": "playing", "on": "a", "id": "BAVANG03.a.1", "tries": 1, "started": now},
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
            self.assertEqual(payload["baseline"], {"label": "bench-gold-old"})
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
            self.assertTrue(any("fetch: web" in item for item in payload["anomalies"]))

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


if __name__ == "__main__":
    unittest.main()
