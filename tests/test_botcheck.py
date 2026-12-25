"""Run from the repository root with python3 -m unittest discover -s tests."""

import json
import tempfile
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


class RunModeTest(unittest.TestCase):
    def test_bot_mode_as_the_run_had_it(self):
        for run, mode in [({"bot_mode": True}, ["--bot"]), ({"bot_mode": True, "budget": "small"}, ["--bot"]),
                          ({}, ["--bot"]),  # from before it, no limit: what botrun reads is the same
                          ({"budget": "small"}, []), ({"deadline_s": 30.0}, []),  # would stop elsewhere
                          ({"bot_mode": False, "agent": {"model": "m"}}, [])]:
            with self.subTest(run=run):
                self.assertEqual(botcheck.run_mode(run), mode)
