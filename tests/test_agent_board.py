"""What the advisor's view tells an LLM playing a run (tools/agent_play.py `board`) about the blinds ahead.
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


def lines(*rounds):
    return ap.board({"jokers": [], "joker_slots": 5, "rounds": list(rounds)}, GS).split("\n")[1:]


class AgentBoard(unittest.TestCase):
    def test_the_next_antes_boss_has_its_reach_and_no_win_chance(self):
        this, later = lines(BIG, BOSS, NEXT)
        self.assertEqual(this, "The next blind and this ante's boss on the board as it is, before anything more is bought: "
                               "Next: Big (Big Blind) 13500: win 85%, reaches 114% of the target on average; "
                               "Boss (The Manacle) 18000: win 37%, reaches 87% of the target on average")
        self.assertEqual(later, "Ante 5's boss (any of the 22 it can be) 50000, before anything more is bought: "
                                "the board as it is reaches 35% of the target on average")

    def test_the_last_antes_boss_stands_alone(self):  # no next ante's row at the win ante
        self.assertEqual(lines(BOSS), ["This ante's boss on the board as it is, before anything more is bought: "
                                       "Boss (The Manacle) 18000: win 37%, reaches 87% of the target on average"])


if __name__ == "__main__":
    unittest.main()
