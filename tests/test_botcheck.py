"""Run from the repository root with python3 -m unittest discover -s tests."""

import json
import tempfile
import types
import unittest
from pathlib import Path
from unittest.mock import patch

from tools import botcheck


class SeriesRunsTest(unittest.TestCase):
    def setUp(self):
        data = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.local = data / "bot"
        self.remote = data / "bot-colab"
        self.local.mkdir()
        self.remote.mkdir()
        self.enterContext(patch.object(botcheck, "SHOPS", self.local / "shops"))

    def test_mixed_logs(self):
        old = dict(label="series", seed="A", time=1, states="/bot/shops/old")
        new = dict(old, time=2, states=r"C:\bot\shops\new")
        folder = self.remote / "shops/new"
        folder.mkdir(parents=True)
        (self.local / "runs.jsonl").write_text(json.dumps(old), encoding="utf-8")
        rows = ["probe-1", "  ", json.dumps(new), " probe-23 ",
                json.dumps(dict(new, time=3, void=True)),
                json.dumps(dict(new, time=4, label="other")), json.dumps(old)]
        (self.remote / "runs.jsonl").write_text("\n".join(rows), encoding="utf-8")
        self.assertEqual(botcheck.series_runs("series"), [("A", new, folder)])

    def test_probes_only(self):
        (self.remote / "runs.jsonl").write_text("probe-1\nprobe-2\n", encoding="utf-8")
        self.assertEqual(botcheck.series_runs("series"), [])

    def test_invalid_lines(self):
        for line in ("probe-", "probe-1 extra", "xprobe-1", "probe-１", '{"seed":'):
            with self.subTest(line=line):
                (self.remote / "runs.jsonl").write_text(line, encoding="utf-8")
                with self.assertRaises(json.JSONDecodeError):
                    botcheck.series_runs("series")


class ReanalyseTest(unittest.TestCase):
    def test_a_blind_select_asked_again_is_read_as_the_bot_reads_it(self):
        """On the run's rounds first, then on 300: no change where the kept moment holds that second answer,
        a refused skip too; an older run's moment is what it did then."""
        def advice(verdict, lost, chance=0.05, play=0.0, **more):
            side = {f"{k}_{x}": 0.0 for k in ("play", "skip") for x in ("survive", "next", "long")}
            return {"blinds": [{"slot": "Small", "state": "Select", "skip_tag": {"key": "tag_handy", "name": "Handy Tag"},
                                "skip": {**side, "play_survive": play, "skip_survive": 0.0 if lost else chance, "tag": "", "verdict": verdict,
                                         "lost": lost, "valued": True}}], **more}
        good, refused, mixed = advice("skip", False), advice("skip", False, 0.017), advice("skip", False, 0.015, 0.046)
        same, changed = "the same at all 1", "changed at moment 1"
        for name, kept, second, says in (("second answer kept", {**good, "sims": 300}, good, same), ("refused", {**refused, "sims": 300}, refused, same),
                                         ("refused, playing told", {**mixed, "sims": 300}, mixed, same), ("older, played", advice("play", True), good, changed),
                                         ("older, skipped at none", advice("skip", False, 0.0), refused, changed)):
            with self.subTest(name):
                d, seen, said = Path(self.enterContext(tempfile.TemporaryDirectory())), [], []
                (d / "a5-r9-040-blind.jkr").write_bytes(b"")
                (d / "a5-r9-040-blind.gamestate.json").write_text(json.dumps({"state": "BLIND_SELECT", "jokers": {"cards": []}}))
                (d / "a5-r9-040-blind.advice.json").write_text(json.dumps(kept))

                def run(cmd, **_):
                    seen.append(cmd[cmd.index("--sims") + 1])
                    return types.SimpleNamespace(returncode=0, stdout=json.dumps(second if seen[-1] == "300" else advice("play", True)), stderr="")

                with patch.object(botcheck, "series_runs", lambda label: [("S", {"sims": 100}, d)]), patch.object(botcheck.subprocess, "run", run), \
                        patch("builtins.print", lambda *a, **k: said.append(" ".join(map(str, a)))):
                    botcheck.reanalyse("x")
                self.assertEqual(seen[:2], ["100", "300"])
                self.assertTrue(any(says in line for line in said), said)

    def test_a_second_reading_that_fails_now_leaves_the_seed_unread(self):
        side = {f"{k}_{x}": 0.0 for k in ("play", "skip") for x in ("survive", "next", "long")}
        lost = {"blinds": [{"slot": "Small", "state": "Select", "skip_tag": {"key": "tag_handy", "name": "Handy Tag"},
                            "skip": {**side, "tag": "", "verdict": "play", "lost": True, "valued": True}}]}
        d, said = Path(self.enterContext(tempfile.TemporaryDirectory())), []
        (d / "a5-r9-040-blind.jkr").write_bytes(b"")
        (d / "a5-r9-040-blind.gamestate.json").write_text(json.dumps({"state": "BLIND_SELECT", "jokers": {"cards": []}}))
        (d / "a5-r9-040-blind.advice.json").write_text(json.dumps(lost))

        def run(cmd, **_):
            fails = cmd[cmd.index("--sims") + 1] == "300"
            return types.SimpleNamespace(returncode=int(fails), stdout=json.dumps(lost), stderr="stopped" if fails else "")

        with patch.object(botcheck, "series_runs", lambda label: [("S", {"sims": 100}, d)]), patch.object(botcheck.subprocess, "run", run), \
                patch("builtins.print", lambda *a, **k: said.append(" ".join(map(str, a)))):
            botcheck.reanalyse("x")
        self.assertTrue(any("not read past moment 1" in line for line in said), said)


class RunModeTest(unittest.TestCase):
    def test_bot_mode_as_the_run_had_it(self):
        for run, mode in [({"bot_mode": True}, ["--bot"]), ({"bot_mode": True, "budget": "small"}, ["--bot"]),
                          ({}, ["--bot"]),  # from before it, no limit: what botrun reads is the same
                          ({"budget": "small"}, []), ({"deadline_s": 30.0}, []),  # would stop elsewhere
                          ({"bot_mode": False, "agent": {"model": "m"}}, [])]:
            with self.subTest(run=run):
                self.assertEqual(botcheck.run_mode(run), mode)
