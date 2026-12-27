"""What the advisor's view tells an LLM playing a run (tools/agent_play.py) about its chances: a board's share of a
target and a win chance can't be taken for each other.
Run: python3 -m unittest tests.test_agent_board"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import agent_play as ap  # noqa: E402

GS = {"ante_num": 4, "round_num": 11, "money": 12}
BIG = {"label": "Next: Big", "blind": "Big Blind", "target": 13500.0, "p_win": 0.85, "reach": 1.14, "horizon": False}
BOSS = {"label": "Boss", "blind": "The Manacle", "target": 18000.0, "p_win": 0.37, "reach": 0.87, "horizon": False}
NEXT = {"label": "Ante 5", "blind": "any of the 22 it can be", "target": 50000.0, "p_win": 0.03, "reach": 0.35, "horizon": True}
REROLL = {"kind": "reroll", "label": "reroll", "cost": 5, "survive": 0.97, "survive_next": 0.31, "long_mult": 1.06}
SMALL = {"slot": "Small", "name": "Small Blind", "target": 25000.0, "p_win": 1.0, "reward": 3, "skip_tag": {"name": "Foil Tag"},
         "skip": {"play_survive": 0.63, "play_next": 0.16, "play_long": 1.2, "play_value": 0.11, "skip_survive": 0.77,
                  "skip_next": 0.11, "skip_long": 1.3, "skip_value": 0.09, "error": 0.004, "verdict": "play"}}


def lines(*rounds):
    return ap.board({"jokers": [], "joker_slots": 5, "rounds": list(rounds)}, GS).split("\n")[1:]


class AgentBoard(unittest.TestCase):
    def test_the_next_antes_boss_has_its_share_and_no_win_chance(self):
        self.assertEqual(lines(BIG, BOSS, NEXT), [
            "Next blind and this ante's boss, current board (no further buys): Big Blind (13,500 target) — win 85%, averages 114% "
            "of target; The Manacle (18,000 target) — win 37%, averages 87% of target",
            "Ante 5 boss (22 possible, 50,000 target) — current board (no further buys) averages 35% of target"])

    def test_the_last_antes_boss_stands_alone(self):  # no next ante's row at the win ante
        self.assertEqual(lines(BOSS), ["This ante's boss, current board (no further buys): The Manacle (18,000 target) — win 37%, "
                                       "averages 87% of target"])

    def test_an_options_chances_are_named_win_chances(self):
        self.assertEqual(ap.option(REROLL, "next round"), "reroll $5 · win chance: rest of this ante 97%, next ante 31% · by Ante 8 ×1.06")
        self.assertEqual(ap.option({**REROLL, "survive_next": None, "long_mult": None}, "next round"),
                         "reroll $5 · win chance: rest of this ante 97%")

    def test_skip_or_plays_chances_are_named_win_chances(self):
        self.assertIn("play 0.110 (win chance: rest of this ante 63%, next ante 16%; long run ×1.200) against "
                      "skip 0.090 (win chance: rest of this ante 77%, next ante 11%; long run ×1.300), ±0.004: play.",
                      ap.blind({"rounds": [BIG, BOSS, NEXT]}, SMALL))

    def test_skip_or_play_has_no_next_ante_at_the_last(self):  # the advice gives 1 for it there, which would read as a sure win
        s = {**SMALL["skip"], "play_next": 1.0, "skip_next": 1.0}
        self.assertNotIn("next ante", ap.blind({"rounds": [BIG, BOSS]}, {**SMALL, "skip": s}))

    def test_a_lost_ante_is_said_only_of_a_tag_the_advice_counts(self):  # a Boss Tag would replace the boss that loses it
        s = {**SMALL["skip"], "play_survive": 0.0, "skip_survive": 0.0, "lost": True}
        told = lambda **k: ap.blind({"rounds": [BIG, BOSS, NEXT]}, {**SMALL, "skip": {**s, **k}})
        self.assertNotIn("nearly lost", told(verdict="not modelled", valued=False, tag="Boss Tag: its effect isn't valued, only what skipping costs"))
        self.assertIn("play (the ante is nearly lost either way).", told(verdict="play", valued=True))

    def test_play_with_skipping_ahead_says_why(self):  # skipping has no chance of its own through the ante
        s = {**SMALL["skip"], "play_survive": 0.04, "skip_survive": 0.0, "play_value": 0.02, "skip_value": 0.026}
        self.assertIn("play (skipping hardly ever gets through this ante).", ap.blind({"rounds": [BIG, BOSS, NEXT]}, {**SMALL, "skip": s}))
        self.assertIn("±0.004: play.", ap.blind({"rounds": [BIG, BOSS, NEXT]}, SMALL))


if __name__ == "__main__":
    unittest.main()
