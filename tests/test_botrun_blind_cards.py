"""Unit tests for the tarots and spectrals that go on cards in tools/botrun.py's shop: bought and held
for a blind (docs/design.md gap 31).

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import copy
import unittest

from tools import botcheck, botrun

LEAVE = {"kind": "leave", "label": "next round", "cost": 0, "note": "", "rank": 0.5}
SKIP = {"kind": "skip", "label": "skip the pack", "cost": 0, "note": "", "rank": 0.5}


def card(key, label, kind="TAROT"):
    return {"key": key, "label": label, "set": kind}


def opt(key, label, beats=True, note=""):
    return {"kind": "tarot", "label": label, "key": key, "cost": 3, "note": note, "rank": 1.0, "beats_keep": beats}


DEATH, EMPRESS, STRENGTH = card("c_death", "Death"), card("c_empress", "The Empress"), card("c_strength", "Strength")


class BlindCards(unittest.TestCase):
    def setUp(self):
        for name in ("rpc", "analyze"):  # (botcheck's replay stands in for both)
            self.addCleanup(setattr, botrun, name, getattr(botrun, name))
        self.addCleanup(botrun.FOR_BLIND.clear)
        self.addCleanup(botrun.NOT_FOLLOWED.clear)

    def play(self, screen, options, held=(), shop=(), hand=()):
        gs = {"state": "SHOP" if screen == "shop" else "SMODS_BOOSTER_OPENED", "money": 20, "ante_num": 1, "round_num": 1,
              "jokers": {"cards": [], "limit": 5}, "consumables": {"cards": list(held), "limit": 2}, "shop": {"cards": list(shop)},
              "hand": {"cards": list(hand)}, "blinds": {"small": {"status": "SELECT"}} if screen == "pack" else {}}
        calls, missed = botcheck.replay(botrun, screen, copy.deepcopy(gs), {"options": options, "shop_tie": {"tie": 0}})
        return [c for c, _ in calls if c != "next_round"], missed

    def test_bought_and_held_with_a_free_slot(self):
        self.assertEqual(self.play("shop", [opt("c_death", "Death"), LEAVE], shop=[DEATH]), (["buy"], []))

    def test_refused_and_counted_with_full_slots(self):
        self.assertEqual(self.play("shop", [opt("c_strength", "Strength"), LEAVE], [DEATH, EMPRESS], [STRENGTH]),
                         ([], ["shop: tarot Strength (needs a free consumable slot)"]))

    def test_a_held_one_ranked_first_is_passed_over_for_the_next_choice(self):
        o = [opt("c_death", "Death (you have it)"), opt("c_empress", "The Empress"), LEAVE]
        self.assertEqual(self.play("shop", o, [DEATH], [EMPRESS]), (["buy"], []))

    def test_a_held_one_the_bot_never_uses_is_counted(self):
        aura, immolate = card("c_aura", "Aura", "SPECTRAL"), card("c_immolate", "Immolate", "SPECTRAL")
        self.assertEqual(self.play("shop", [opt("c_aura", "Aura (you have it)"), LEAVE], [aura]),
                         ([], ["shop: tarot Aura (you have it) (BalatroBot's use can't select its card)"]))
        self.assertEqual(self.play("shop", [opt("c_immolate", "Immolate (you have it)"), LEAVE], [immolate]),
                         ([], ["shop: tarot Immolate (you have it) (used in a blind)"]))

    def test_a_whole_hand_one_bought_for_the_next_blind_isnt_counted(self):
        self.assertEqual(self.play("shop", [opt("c_immolate", "Immolate"), LEAVE], shop=[card("c_immolate", "Immolate", "SPECTRAL")]), (["buy"], []))
        self.assertEqual(botrun.FOR_BLIND, ["c_immolate"])
        self.assertTrue(botrun.for_blind(opt("c_immolate", "Immolate (you have it)")))

    def test_beside_a_tags_pack_counted_only_where_the_pack_deals_a_hand(self):
        o = [SKIP, opt("c_death", "Death (you have it)")]
        self.assertEqual(self.play("pack", o, [DEATH])[1], [])
        self.assertEqual(self.play("pack", o, [DEATH], hand=[{"key": "H_A"}])[1],
                         ["held, BalatroBot can't use it with a pack open: tarot Death (you have it)"])
        pluto = {**opt("c_pluto", "Pluto (you have it)"), "kind": "planet"}
        self.assertEqual(self.play("pack", [SKIP, pluto], [card("c_pluto", "Pluto", "PLANET")])[1],
                         ["held, BalatroBot can't use it with a pack open: planet Pluto (you have it)"])

    def test_a_run_records_what_became_of_them(self):
        log = ["buy Death to use in a blind", "buy Strength to use in a blind", "use Death on J♥ 2♥ [mult] first", "use Pluto first"]
        gs = {"consumables": {"cards": [STRENGTH, card("c_hermit", "The Hermit"), card("c_mars", "Mars", "PLANET")]}}
        self.assertEqual(botrun.blind_cards(log, gs), {"bought": ["Death", "Strength"], "used": ["Death"], "left": ["Strength"]})


if __name__ == "__main__":
    unittest.main()
