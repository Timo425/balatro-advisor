"""Unit tests for a pair of jokers bought together ("A + B", the option's `then`) in tools/botrun.py.

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import copy
import unittest
from unittest.mock import patch

from tools import botrun


def _joker(key, id, *, eternal=False, edition=None, cost=3):
    mod = {k: v for k, v in (("eternal", eternal), ("edition", edition)) if v}
    return {"key": key, "id": id, "label": key, "set": "JOKER", "modifier": mod or [], "cost": {"buy": cost, "sell": 2}}


def _shop(jokers, shop, *, limit=5, money=20):
    return {"state": "SHOP", "ante_num": 4, "round_num": 9, "money": money,
            "jokers": {"cards": list(jokers), "limit": limit}, "shop": {"cards": list(shop)},
            "consumables": {"cards": [], "limit": 2}, "packs": {"cards": []}, "vouchers": {"cards": []}}


LEAVE = {"kind": "leave", "label": "next round", "cost": 0, "note": "", "rank": 0.5}


def _pair(first, second, *, sells=None, then_sells=None):
    o = {"kind": "joker", "label": f"{first} + {second}", "key": first, "cost": 6, "note": "", "p_win": 0.8, "rank": 1.0,
         "beats_keep": True, "then": {"key": second, "cost": 3}}
    if sells:
        o["sell_index"], o["sell_key"] = sells
    if then_sells:
        o["then"]["sell_index"], o["then"]["sell_key"] = then_sells
    return o


def _advice(*options, jokers=()):
    return {"options": list(options), "shop_tie": {"tie": 0.03}, "jokers": [{"key": k, "name": k.upper()} for k in jokers],
            "order": {"is_current": True}}


class PairTest(unittest.TestCase):
    def setUp(self):
        botrun.NOT_FOLLOWED.clear()
        self.enterContext(patch.object(botrun, "VERBOSE", False))
        self.enterContext(patch.object(botrun, "AGENT", None))

    def _run(self, gs, *analyses, refuse=lambda method, params, state: None):
        """The shop played on a game that keeps the slots, a Negative joker's own counted in; the calls
        it accepted, the log, the board left and how many analyses it took."""
        state, calls, asked = copy.deepcopy(gs), [], [0]

        def rpc(method, **params):
            if method == "gamestate":
                return copy.deepcopy(state)
            if why := refuse(method, params, state):
                raise botrun.RpcError(why)
            js = state["jokers"]
            if method == "buy":
                c = state["shop"]["cards"][params["card"]]
                negative = (c["modifier"] or {}).get("edition") == "NEGATIVE"
                if len(js["cards"]) >= js["limit"] and not negative:
                    raise botrun.RpcError("joker slots are full")
                if c["cost"]["buy"] > state["money"]:
                    raise botrun.RpcError("not affordable")
                state["shop"]["cards"].pop(params["card"])
                js["cards"].append(c)
                js["limit"] += negative
                state["money"] -= c["cost"]["buy"]
            elif method == "sell":
                state["money"] += js["cards"].pop(params["joker"])["cost"]["sell"]
            elif method == "next_round":
                state["state"] = "BLIND_SELECT"
            calls.append((method, params))
            return copy.deepcopy(state)

        def analyze(sims, quick=False, keep=None):
            asked[0] += 1
            return copy.deepcopy(analyses[asked[0] - 1]) if asked[0] <= len(analyses) else _advice(LEAVE)

        log = []
        with patch.object(botrun, "rpc", side_effect=rpc), patch.object(botrun, "analyze", side_effect=analyze):
            botrun.shop(100, log)
        return calls, log, [j["key"] for j in state["jokers"]["cards"]], asked[0]

    def test_buys_both_on_one_analysis(self):
        gs = _shop([], [_joker("j_a", 1), _joker("j_b", 2)])
        calls, log, row, asked = self._run(gs, _advice(_pair("j_b", "j_a"), LEAVE))
        self.assertEqual(calls, [("buy", {"card": 1}), ("buy", {"card": 0}), ("next_round", {})])
        self.assertEqual((row, asked), (["j_b", "j_a"], 2))
        self.assertIn("buy j_b + j_a: 1st, j_b", log)
        self.assertIn("buy j_b + j_a: 2nd, j_a", log)
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_second_sale_is_the_joker_named_before_the_first_step(self):
        # (places in the row before any move: selling place 0 first shifts the second sale's place)
        for first, second, left in ((0, 2, ["j_y", "j_b", "j_a"]), (2, 0, ["j_y", "j_b", "j_a"])):
            with self.subTest(first=first):
                keys = ["j_x", "j_y", "j_x"]  # two alike: told apart by the game's ids
                gs = _shop([_joker(k, 10 + i) for i, k in enumerate(keys)], [_joker("j_a", 1), _joker("j_b", 2)], limit=3)
                calls, _, row, _ = self._run(gs, _advice(_pair("j_b", "j_a", sells=(first, keys[first]), then_sells=(second, keys[second])), LEAVE))
                self.assertEqual(calls[:4], [("sell", {"joker": first}), ("buy", {"card": 1}), ("sell", {"joker": 1 if second == 2 else 0}), ("buy", {"card": 0})])
                self.assertEqual(row, left)
                self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_negative_first_on_a_full_row_then_a_sale_for_the_second(self):
        gs = _shop([_joker("j_x", 10), _joker("j_y", 11)], [_joker("j_neg", 1, edition="NEGATIVE"), _joker("j_b", 2)], limit=2)
        calls, _, row, _ = self._run(gs, _advice(_pair("j_neg", "j_b", then_sells=(1, "j_y")), LEAVE))
        self.assertEqual(calls[:3], [("buy", {"card": 0}), ("sell", {"joker": 1}), ("buy", {"card": 0})])
        self.assertEqual(row, ["j_x", "j_neg", "j_b"])

    def test_second_step_refused_is_counted_and_analysed_again(self):
        gs = _shop([], [_joker("j_a", 1), _joker("j_b", 2, cost=99)])
        calls, _, row, asked = self._run(gs, _advice(_pair("j_a", "j_b"), LEAVE))
        self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])
        self.assertEqual((row, asked), (["j_a"], 2))
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: joker j_a + j_b (1st bought, 2nd j_b: not affordable)"])

    def test_nothing_sold_when_the_second_left_the_shop(self):
        gs = _shop([_joker("j_x", 10)], [_joker("j_a", 1)], limit=2)
        calls, _, row, _ = self._run(gs, _advice(_pair("j_a", "j_b", then_sells=(0, "j_x")), LEAVE))
        self.assertEqual((calls, row), ([("buy", {"card": 0}), ("next_round", {})], ["j_x", "j_a"]))
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: joker j_a + j_b (1st bought, 2nd j_b: not in the shop)"])

    def test_never_sells_an_eternal_or_another_joker_for_the_second(self):
        for row, place in (([_joker("j_x", 10, eternal=True)], 0), ([_joker("j_y", 10)], 0), ([_joker("j_x", 10)], 3)):
            with self.subTest(row=row, place=place):
                botrun.NOT_FOLLOWED.clear()
                gs = _shop(row, [_joker("j_a", 1, edition="NEGATIVE"), _joker("j_b", 2)], limit=1)
                calls, _, _, _ = self._run(gs, _advice(_pair("j_a", "j_b", then_sells=(place, "j_x")), LEAVE))
                self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])
                self.assertIn("no eligible j_x", botrun.NOT_FOLLOWED[0])

    def test_first_step_refused_buys_nothing(self):
        gs = _shop([], [_joker("j_a", 1), _joker("j_b", 2)])
        calls, _, _, _ = self._run(gs, _advice(_pair("j_a", "j_b"), LEAVE), refuse=lambda m, p, s: "no" if m == "buy" else None)
        self.assertEqual(calls, [("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: joker j_a + j_b (no)"])

    def test_the_agent_is_told_both_sales(self):
        a = _advice(jokers=("j_x", "j_y"))
        self.assertEqual(botrun.sells(_pair("j_a", "j_b", sells=(0, "j_x"), then_sells=(1, "j_y")), a), ", selling J_X and J_Y to make room")
        self.assertEqual(botrun.sells(_pair("j_a", "j_b", then_sells=(1, "j_y")), a), ", selling J_Y to make room")
        self.assertEqual(botrun.sells(_pair("j_a", "j_b"), a), "")


if __name__ == "__main__":
    unittest.main()
