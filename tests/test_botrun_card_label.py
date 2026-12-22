"""Unit test for how the bot's tools name playing cards: tools/botrun.py a Standard pack's as the
advisor does (model.rs `Card::label`), since it finds the pick by that name; tools/agent_play.py as
the game shows them.

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import unittest

from tools import agent_play, botrun


class CardLabel(unittest.TestCase):
    def test_a_stone_card_is_named_without_its_front(self):
        # fails if the bot looks for a Stone by a front the advisor no longer names (gap 24)
        stone = {"value": {"rank": "2", "suit": "D"}, "modifier": {"enhancement": "STONE", "edition": "HOLO", "seal": "GOLD"}}
        self.assertEqual(botrun.card_label(stone), "Stone (holo) <Gold seal>")

    def test_other_cards_keep_their_front(self):
        glass = {"value": {"rank": "T", "suit": "H"}, "modifier": {"enhancement": "GLASS"}}
        self.assertEqual(botrun.card_label(glass), "10♥ [glass]")


class AgentView(unittest.TestCase):
    def test_a_stone_cards_front_isnt_told(self):
        stone = {"set": "ENHANCED", "value": {"rank": "2", "suit": "D"}, "modifier": {"enhancement": "STONE"}}
        king = {"set": "DEFAULT", "value": {"rank": "K", "suit": "D"}}
        self.assertEqual(agent_play.item(stone), "Stone Card")
        self.assertIn("Deck: 2 cards, ♦1, with stone 1", agent_play.game_view({"cards": {"cards": [stone, king]}}))


if __name__ == "__main__":
    unittest.main()
