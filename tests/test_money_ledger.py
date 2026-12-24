"""The money ledger on made-up states: each kind of flow lands on its own line, every round adds up,
and what can't be explained is shown, not spread. No saves needed."""
import collections
import unittest

from tools import money_ledger as ml

SMALL, BIG, BOSS, NEW = ({"Small": "Defeated", "Big": "Upcoming", "Boss": "Upcoming"},
                         {"Small": "Defeated", "Big": "Defeated", "Boss": "Upcoming"},
                         {"Small": "Defeated", "Big": "Defeated", "Boss": "Defeated"},
                         {"Small": "Upcoming", "Big": "Upcoming", "Boss": "Upcoming"})


def item(key, cost=0, sell=0, set_="Joker", made=0, **more):
    return {"key": key, "set": set_, "cost": cost, "sell": sell, "made": made, "name": key, "rental": False,
            "debuff": False, "extra": None, "nines": 0, "front": None, "edition": None, **more}


def state(kind=ml.SHOP, **over):
    s = {"name": "", "state": kind, "ante": 1, "round": 1, "dollars": 4, "after": kind != 1 and kind != ml.ROUND_EVAL,
         "entered": 4, "paid": 0, "hands_left": 4, "hands_played": 0, "discards_used": 0, "hands": 4, "discards": 2,
         "reroll_cost": 5, "rerolls": 0, "bought": 0, "interest": 1, "cap": 25, "no_small": True, "blinds": dict(SMALL),
         "offered_tags": {}, "boss": "bl_hook", "on_deck": None, "skips": 0, "hands_total": 0, "unused_discards": 0,
         "tags": [], "vouchers": [], "rental": 3, "planets_used": 0, "usage": {}, "jokers": [], "held": [], "shop": [],
         "boosters": [], "shop_vouchers": [], "pack": [], "seed": "S", "won": False}
    return {**s, **over}


def nonzero(c):
    return {k: v for k, v in c.items() if v}


class Parse(unittest.TestCase):
    def test_the_games_packed_table(self):
        raw = ml.parse('return {["GAME"]={["dollars"]=-3,["x"]=1.5,["t"]="a \\"b\\",} c",["won"]=false,},[1]={["k"]=true,},}')
        self.assertEqual(raw, {"GAME": {"dollars": -3, "x": 1.5, "t": 'a "b",} c', "won": False}, "1": {"k": True}})


class CashOut(unittest.TestCase):
    def test_a_big_blind_with_interest_and_hands(self):
        # $12 before it: $2 interest, $4 for the Big Blind, 3 of 4 hands left
        out = ml.cash_out(state(ml.BLIND_SELECT), state(blinds=dict(BIG), entered=21, paid=9, hands_played=1))
        self.assertEqual(nonzero(out), {"blind reward": 4, "interest": 2, "unspent hands": 3})

    def test_the_boss_pays_the_investment_tags(self):
        p = state(ml.BLIND_SELECT, blinds=dict(BIG), tags=["tag_investment", "tag_double"])
        out = ml.cash_out(p, state(ante=2, blinds=dict(NEW), entered=34, paid=33, hands_played=1))
        self.assertEqual(nonzero(out), {"blind reward": 5, "investment tag": 25, "unspent hands": 3})

    def test_a_showdown_boss_is_read_from_before_the_round_ended(self):
        q = state(1, ante=8, blinds=dict(BIG))
        end = state(ml.ROUND_EVAL, ante=9, blinds=dict(BOSS), hands_left=0)
        out = ml.cash_out(end, state(ante=9, blinds=dict(NEW), entered=9, paid=8), q)
        self.assertEqual(nonzero(out), {"blind reward": 8})

    def test_what_nothing_explains_is_not_placed(self):
        out = ml.cash_out(state(ml.BLIND_SELECT), state(blinds=dict(BIG), entered=11, paid=9, hands_played=4))
        self.assertEqual(nonzero(out), {"blind reward": 4, "not placed": 5})


class Shop(unittest.TestCase):
    def step(self, p, s, paid=None):
        return nonzero(ml.shop_step(state(**p), state(**s), paid))

    def test_a_joker_bought(self):
        j = item("j_egg", 5, 2)
        self.assertEqual(self.step({"dollars": 9, "shop": [j, item("j_joker", 2)]},
                                   {"dollars": 4, "shop": [item("j_joker", 2)], "jokers": [j], "bought": 1}), {"jokers": -5})

    def test_a_joker_bought_on_the_way_out(self):
        j = item("j_egg", 5, 2)
        self.assertEqual(self.step({"dollars": 9, "shop": [j, item("j_joker", 2)]},
                                   {"kind": ml.BLIND_SELECT, "dollars": 4, "jokers": [j], "bought": 1}), {"jokers": -5})

    def test_a_voucher_counts_as_no_card(self):
        # `cards_purchased` counts it too: the joker left behind isn't taken for a buy
        self.assertEqual(self.step({"dollars": 24, "shop": [item("j_joker", 5)], "shop_vouchers": [item("v_blank", 10, set_="Voucher")]},
                                   {"kind": ml.BLIND_SELECT, "dollars": 14, "vouchers": ["v_blank"], "bought": 1}), {"vouchers": -10})

    def test_a_pack_and_two_rerolls(self):
        pack = item("p_arcana_normal_1", 4, set_="Booster")
        self.assertEqual(self.step({"dollars": 20, "boosters": [pack]}, {"kind": 9, "dollars": 16, "bought": 1}), {"arcana packs": -4})
        self.assertEqual(self.step({"dollars": 20}, {"dollars": 9, "rerolls": 2, "reroll_cost": 7}), {"rerolls": -11})

    def test_the_hermit_used_and_a_card_sold(self):
        self.assertEqual(self.step({"dollars": 12, "held": [item("c_hermit", set_="Tarot")]},
                                   {"dollars": 24, "usage": {"c_hermit": 1}}), {"money cards": 12})
        self.assertEqual(self.step({"dollars": 12, "held": [item("c_moon", sell=1, set_="Tarot")]}, {"dollars": 13}), {"cards sold": 1})

    def test_a_joker_bought_and_sold_again(self):
        j, paid = item("j_egg", 5, 2), {}
        self.step({"dollars": 9, "shop": [j]}, {"dollars": 4, "jokers": [j], "bought": 1}, paid)
        self.assertEqual(self.step({"dollars": 4, "jokers": [j]}, {"dollars": 6}, paid), {"jokers sold": 2, ml.RESOLD: -3})

    def test_an_economy_tag_doubled(self):
        p = state(ml.BLIND_SELECT, dollars=10, on_deck="Small", offered_tags={"Small": "tag_economy"}, tags=["tag_double"])
        s = state(ml.BLIND_SELECT, dollars=40, skips=1)
        self.assertEqual(nonzero(ml.shop_step(p, s)), {"skip tags": 30})
        self.assertEqual(ml.tag_pay(p, s), 30)


class Ledger(unittest.TestCase):
    rental = item("j_joker", 1, 1, rental=True)

    def run_of(self, *middle):
        """Ante 1's Big Blind on a rental: $4 at its start, what `middle` saves, the shop after it."""
        return ml.ledger([state(ml.BLIND_SELECT, round=0, jokers=[self.rental], blinds=dict(NEW)), *middle,
                          state(round=1, blinds=dict(BIG), entered=8, dollars=8, paid=7, hands_played=1, jokers=[self.rental]),
                          state(ml.BLIND_SELECT, round=1, blinds=dict(BIG), entered=8, dollars=8, jokers=[self.rental])])

    def test_every_round_adds_up_and_rent_is_paid_once(self):
        hand = state(1, round=1, jokers=[self.rental], blinds={"Small": "Skipped", "Big": "Current"})
        end = state(ml.ROUND_EVAL, round=1, dollars=1, hands_left=3, jokers=[self.rental], blinds=dict(BIG))
        for middle in ((), (hand,), (hand, end), (hand, end, end), (end,)):
            with self.subTest(states=len(middle)):
                first, last = self.run_of(*middle)
                self.assertEqual(nonzero(first["flows"]), {"rent": -3, "blind reward": 4, "unspent hands": 3})
                self.assertEqual(first["from"] + sum(first["flows"].values()), first["entered"])
                self.assertIsNone(last["entered"])

    def test_a_missing_round_is_not_placed(self):
        rounds = ml.ledger([state(ml.BLIND_SELECT, round=0), state(round=3, ante=2, entered=20, dollars=20)])
        self.assertEqual(nonzero(rounds[0]["flows"]), {"not placed": 16})

    def test_the_money_at_an_antes_first_shop(self):
        flows = lambda **k: collections.Counter({x.replace("_", " "): v for x, v in k.items()})
        rounds = [{"ante": 1, "round": 1, "slot": "Big", "entered": 9, "from": 4, "flows": flows(interest=5), "skips": 1},
                  {"ante": 2, "round": 2, "slot": "Boss", "entered": 6, "from": 9, "flows": flows(interest=1, jokers=-4), "skips": 1},
                  {"ante": 2, "round": 3, "slot": None, "entered": None, "from": 6, "flows": flows(jokers=-6), "skips": 1}]
        money, total, _ = ml.windows(rounds, 4)[2]
        self.assertEqual((money, dict(total)), (6, {"interest": 6, "jokers": -4}))
        self.assertEqual(ml.windows([{**rounds[0], "from": None}, *rounds[1:]], 4), {})


if __name__ == "__main__":
    unittest.main()
