"""Additive structured progress from the real hand path. Run: python3 -B -m unittest tests.test_botrun_progress"""
import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import botrun  # noqa: E402


def state():
    return {"ante_num": 2, "round_num": 2, "money": 7,
            "round": {"chips": 40, "hands_left": 3, "discards_left": 1},
            "blinds": {"big": {"name": "Big Blind", "status": "CURRENT", "score": 300}},
            "hand": {"cards": [{"id": 1, "key": "H_8"}]}, "consumables": {"cards": []}, "jokers": {"cards": []}}


def best_play():
    return {"action": "play", "indices": [0], "cards": ["H_8"], "hand": "High Card", "score": 120.0,
            "p_win": 0.5, "alternatives": []}


class Progress(unittest.TestCase):
    def test_the_real_hand_path_writes_a_structured_point_and_plays_the_same_move(self):
        with tempfile.TemporaryDirectory() as d:
            gs = state()
            calls = []

            def rpc(method, **params):
                calls.append((method, params))
                return copy.deepcopy(gs)

            with mock.patch.multiple(botrun, PROGRESS=[], PROGRESS_FILE=Path(d) / "progress.jsonl",
                                     CURRENT_SEED="BAVANG02", CURRENT_LABEL="bench-gold-test", FOR_BLIND=[],
                                     NAMED_LOGGED=set(), NOT_FOLLOWED=[], VERBOSE=False), \
                    mock.patch.object(botrun, "rpc", rpc), \
                    mock.patch.object(botrun, "analyze", lambda *a, **k: {"best_play": best_play()}):
                botrun.play_hand(100, [])
                points = [json.loads(line) for line in (Path(d) / "progress.jsonl").read_text().splitlines()]
                memory_points = len(botrun.PROGRESS)
            self.assertEqual(len(points), 1)
            self.assertEqual(memory_points, 1)
            self.assertEqual((points[0]["seed"], points[0]["ante"], points[0]["slot"], points[0]["win"]),
                             ("BAVANG02", 2, "big", 0.5))
            self.assertEqual((points[0]["score"], points[0]["target"], points[0]["chips"]), (120.0, 300, 40))
            self.assertIn(("play", {"cards": [0]}), calls)

    def test_a_fallback_hand_is_recorded_and_a_sidecar_failure_cannot_stop_play(self):
        with tempfile.TemporaryDirectory() as d:
            gs = state()
            with mock.patch.multiple(botrun, PROGRESS=[], PROGRESS_FILE=Path(d) / "missing/progress.jsonl",
                                     CURRENT_SEED="BAVANG03", CURRENT_LABEL="bench-gold-test", FOR_BLIND=[],
                                     NAMED_LOGGED=set(), NOT_FOLLOWED=[], VERBOSE=False), \
                    mock.patch.object(botrun, "rpc", lambda method, **params: copy.deepcopy(gs)), \
                    mock.patch.object(botrun, "analyze", lambda *a, **k: {"best_play": {}}):
                botrun.play_hand(100, [])
                self.assertEqual(len(botrun.PROGRESS), 1)
                self.assertIsNone(botrun.PROGRESS_FILE)
                self.assertIsNone(botrun.PROGRESS[0]["win"])


if __name__ == "__main__":
    unittest.main()
