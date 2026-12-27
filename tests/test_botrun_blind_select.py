"""Unit tests for tools/botrun.py's blind select: one with playing nearly lost on the bot's rounds is read once
more on the page's (docs/design.md gap 39).

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import tempfile
import types
import unittest
from pathlib import Path

from tools import agent_play, botrun

GS = {"state": "BLIND_SELECT", "ante_num": 5, "jokers": {"cards": []}, "consumables": {"cards": []}}


def advice(verdict, lost, valued=True, skip=0.05, play=0.0):
    s = {"play_survive": play, "play_next": 0.0, "play_long": 1.0, "play_value": 0.01, "skip_survive": 0.0 if lost else skip, "skip_next": 0.0,
         "skip_long": 1.0, "skip_value": 0.02, "error": 0.001, "tag": "", "verdict": verdict, "lost": lost, "valued": valued}
    return {"blinds": [{"slot": "Small", "state": "Select", "skip_tag": {"key": "tag_handy", "name": "Handy Tag"}, "skip": s}]}


class LostOnFewRounds(unittest.TestCase):
    def setUp(self):
        for name in ("rpc", "analyze", "arrange_jokers"):
            self.addCleanup(setattr, botrun, name, getattr(botrun, name))
        botrun.arrange_jokers = lambda a, log: None

    def act(self, *readings, sims=100):
        """The move made and the rounds of each analysis, `readings` what they answer in turn."""
        calls, asked, left = [], [], list(readings)

        def analyze(sims, quick=False, keep=None, again=None):
            asked.append(sims)
            a = left.pop(0)
            if isinstance(a, Exception):
                raise a
            return a

        botrun.analyze = analyze
        botrun.rpc = lambda method, **params: calls.append(method) or GS
        botrun.blind_select(types.SimpleNamespace(sims=sims), [], [])
        return calls[-1], asked

    def test_a_lost_ante_is_read_on_the_pages_rounds_and_that_followed(self):
        self.assertEqual(self.act(advice("play", True), advice("skip", False)), ("skip", [100, 300]))
        self.assertEqual(self.act(advice("play", True), advice("play", True)), ("select", [100, 300]))

    def test_a_chance_under_the_bots_own_line_is_still_none(self):  # the owner's call, 2026-12-07: play there
        for play in (0.0, 0.046):  # (nor where playing has one)
            self.assertEqual(self.act(advice("play", True), advice("skip", False, skip=0.015, play=play)), ("select", [100, 300]))
        # (nor for a skip found on the first rounds)
        self.assertEqual(self.act(advice("skip", False), advice("skip", False, skip=0.017)), ("select", [100, 300]))
        self.assertEqual(self.act(advice("skip", False), advice("skip", False)), ("skip", [100, 300]))

    def test_where_only_skipping_has_a_chance_not_shown_better_too(self):
        self.assertEqual(self.act(advice("close", False, skip=0.03), advice("skip", False, skip=0.04)), ("skip", [100, 300]))
        self.assertEqual(self.act(advice("close", False, skip=0.03), advice("close", False, skip=0.04)), ("select", [100, 300]))

    def test_only_with_playing_nearly_lost_and_a_tag_that_is_valued(self):
        for verdict, move in (("skip", "skip"), ("play", "select"), ("close", "select")):
            self.assertEqual(self.act(advice(verdict, False, play=0.03)), (move, [100]))
        self.assertEqual(self.act(advice("not modelled", True, valued=False)), ("select", [100]))
        self.assertEqual(self.act(advice("play", True), sims=300), ("select", [300]))

    def test_a_second_reading_that_fails_or_is_cut_short_leaves_the_first(self):
        cut = {**advice("skip", False), "time_limit": {"note": "at the budget"}}
        for second in (RuntimeError("stopped"), cut, {"blinds": []}):
            self.assertEqual(self.act(advice("play", True), second), ("select", [100, 300]))
            self.assertEqual(self.act(advice("skip", False), second), ("skip", [100, 300]))

    def test_what_a_second_reading_under_the_line_tells(self):
        lost, skipping = "play (the ante is nearly lost either way)", "play (skipping hardly ever gets through this ante)"
        for second, says in ((advice("skip", False, skip=0.017), lost), (advice("close", False, skip=0.01), lost),
                             (advice("skip", False, skip=0.017, play=0.046), skipping), (advice("close", False, skip=0.04), "close.")):
            botrun.analyze = lambda sims, quick=False, keep=None, again=None: second
            b = botrun.on_more_rounds(100, advice("play", True), [])["blinds"][0]
            self.assertIn(says, agent_play.blind({}, {**b, "target": 100, "p_win": 0.1, "reward": 3}))

    def test_a_refused_skip_is_counted_where_the_move_is_the_bots(self):
        self.addCleanup(botrun.NOT_FOLLOWED.clear)
        self.addCleanup(setattr, botrun, "AGENT", botrun.AGENT)
        refused = ["blind: skip under the bot's line (1.7% through the ante)"]
        for never, agent, counted in ((False, None, refused), (True, None, []),
                                      (False, types.SimpleNamespace(choose=lambda *a: 0, blind_text=lambda a, b: ""), [])):
            botrun.NOT_FOLLOWED.clear()
            botrun.AGENT = agent
            left = [advice("play", True), advice("skip", False, skip=0.017)]
            botrun.analyze = lambda sims, quick=False, keep=None, again=None: left.pop(0)
            botrun.rpc = lambda method, **params: GS
            botrun.blind_select(types.SimpleNamespace(sims=100, never_skip=never), [], [])
            self.assertEqual(botrun.NOT_FOLLOWED, counted)

    def test_a_cut_reading_not_followed_isnt_counted(self):
        self.addCleanup(botrun.TIME_LIMITED.clear)
        botrun.TIME_LIMITED[:] = ["Shop: at the budget"]

        def analyze(sims, quick=False, keep=None, again=None):
            botrun.TIME_LIMITED.append("BlindSelect: at the budget")
            return {**advice("skip", False), "time_limit": {"note": "at the budget"}}

        botrun.analyze = analyze
        botrun.on_more_rounds(100, advice("play", True), [])
        self.assertEqual(botrun.TIME_LIMITED, ["Shop: at the budget"])

    def test_the_kept_moment_holds_the_answer_followed(self):
        with tempfile.TemporaryDirectory() as d:
            botrun.KEPT = Path(d) / "a5-r9-040-blind.jkr"
            self.addCleanup(setattr, botrun, "KEPT", None)
            kept = Path(d) / "a5-r9-040-blind.advice.json"
            for second, left in ((advice("skip", False), "300"), (RuntimeError("stopped"), "100")):
                kept.write_text("100")

                def analyze(sims, quick=False, keep=None, again=None):
                    self.assertEqual((sims, again), (300, botrun.KEPT))
                    kept.write_text("300")
                    if isinstance(second, Exception):
                        raise second
                    return second

                botrun.analyze = analyze
                botrun.on_more_rounds(100, advice("play", True), [])
                self.assertEqual(kept.read_text(), left)


if __name__ == "__main__":
    unittest.main()
