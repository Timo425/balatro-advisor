"""Unit tests for full-row Judgement and The Emperor handling in tools/botrun.py.

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import copy
import unittest
from unittest.mock import patch

from tools import botrun


def _joker(key, label=None, *, eternal=False, edition=None):
    mod = {}
    if eternal:
        mod["eternal"] = True
    if edition:
        mod["edition"] = edition
    return {"key": key, "label": label or key, "set": "JOKER", "modifier": mod or []}


def _item(key, label=None, card_set="TAROT"):
    return {"key": key, "label": label or key, "set": card_set}


def _opt(label, kind="tarot", *, key=None, cost=0, rank=1.0, beats_keep=True, note="",
         sell_index=None, sell_key=None, unaffordable=False, hold=None):
    o = {
        "label": label,
        "kind": kind,
        "key": key,
        "cost": cost,
        "p_win": 0.8,
        "rank": rank,
        "beats_keep": beats_keep,
        "note": note,
        "unaffordable": unaffordable,
    }
    if sell_index is not None:
        o["sell_index"] = sell_index
    if sell_key is not None:
        o["sell_key"] = sell_key
    if hold is not None:
        o["hold"] = hold
    return o


LEAVE = _opt("next round", "leave", rank=0.5, beats_keep=None)
SKIP = _opt("skip the pack", "skip", rank=0.5, beats_keep=None)
SHOP_TIE = {"tie": 0.03}


def _shop_gs(jokers, *, joker_limit=5, shop=(), consumables=(), cons_limit=2, money=20):
    return {
        "state": "SHOP",
        "ante_num": 4,
        "round_num": 9,
        "money": money,
        "jokers": {"cards": list(jokers), "limit": joker_limit},
        "shop": {"cards": list(shop)},
        "consumables": {"cards": list(consumables), "limit": cons_limit},
        "packs": {"cards": []},
        "vouchers": {"cards": []},
    }


def _pack_gs(jokers, pack, *, joker_limit=5, consumables=(), cons_limit=2, money=20):
    return {
        "state": "SMODS_BOOSTER_OPENED",
        "ante_num": 4,
        "round_num": 9,
        "money": money,
        "jokers": {"cards": list(jokers), "limit": joker_limit},
        "pack": {"cards": list(pack)},
        "consumables": {"cards": list(consumables), "limit": cons_limit},
        "hand": {"cards": [{"label": f"C{i}"} for i in range(8)]},
    }


class _Agent:
    """Stands in for `agent_play`'s agent: picks the moves whose words are `wants`, in turn (else the
    first: leave, skip); `meanwhile` runs while it chooses."""
    numbers, pending = True, []

    def __init__(self, *wants, meanwhile=None):
        self.wants, self.meanwhile, self.offered, self.notes = list(wants), meanwhile, [], []

    def choose(self, screen, a, gs, moves, advised, text):
        self.offered.append(moves)
        if self.meanwhile is not None:
            self.meanwhile()
            self.meanwhile = None
        want = self.wants.pop(0) if self.wants else None
        return next((i for i, m in enumerate(moves) if want and want in m), 0)

    def unasked(self, what):
        pass

    def note(self, text):
        self.notes.append(text)


def _advice(*options, jokers=()):
    return {"options": list(options), "shop_tie": SHOP_TIE, "jokers": [{"key": k, "name": k} for k in jokers],
            "tarots": [], "order": {"is_current": True}}


class BotrunJudgementEmperorTest(unittest.TestCase):
    def setUp(self):
        botrun.NOT_FOLLOWED.clear()
        botrun.FOR_BLIND.clear()
        botrun.NAMED_LOGGED.clear()
        self.enterContext(patch.object(botrun, "VERBOSE", False))
        self.enterContext(patch.object(botrun, "AGENT", None))

    def _run_shop(self, gs, analyses, *, sell_error=None, buy_error=None, use_error=None,
                  sell_keeps_full=False, on_use=None, on_analyze=None, on_buy=None):
        state = copy.deepcopy(gs)
        calls = []
        idx = [0]

        def fake_rpc(method, **params):
            if method == "gamestate":
                return copy.deepcopy(state)
            calls.append((method, copy.deepcopy(params)))
            if method == "buy" and "card" in params:
                if buy_error is not None:
                    raise botrun.RpcError(buy_error)
                c = state["shop"]["cards"].pop(params["card"])
                state["money"] -= 3
                if c["set"] in ("TAROT", "PLANET", "SPECTRAL"):
                    state["consumables"]["cards"].append(c)
                if on_buy is not None:
                    on_buy(c, state)
            elif method == "sell" and "joker" in params:
                if sell_error is not None:
                    raise botrun.RpcError(sell_error)
                if not sell_keeps_full:
                    state["jokers"]["cards"].pop(params["joker"])
                else:
                    # Simulate a charged Invisible Joker duplicating another joker
                    state["jokers"]["cards"][params["joker"]] = _joker("j_joker", "Joker Copy")
                state["money"] += 2
            elif method == "use" and "consumable" in params:
                err = use_error(params, state) if callable(use_error) else use_error
                if err is not None:
                    raise botrun.RpcError(err)
                c = state["consumables"]["cards"].pop(params["consumable"])
                if on_use is not None:
                    on_use(c, state)
            elif method == "next_round":
                state["state"] = "BLIND_SELECT"
            return copy.deepcopy(state)

        self.live = state  # (what an agent's choice may move: `_Agent`)

        def fake_analyze(sims, quick=False, keep=None):
            if on_analyze is not None:
                on_analyze(idx[0], state)
            if idx[0] >= len(analyses):
                return {"options": [LEAVE], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
            out = copy.deepcopy(analyses[idx[0]])
            idx[0] += 1
            return out

        log = []
        with patch.object(botrun, "rpc", side_effect=fake_rpc), patch.object(botrun, "analyze", side_effect=fake_analyze):
            botrun.shop(100, log)
        return calls, log, idx[0], state

    def _run_pack(self, gs, analyses, *, sell_error=None, pack_error=None, sell_keeps_full=False, on_pack=None, on_analyze=None):
        state = copy.deepcopy(gs)
        calls = []
        idx = [0]

        def fake_rpc(method, **params):
            if method == "gamestate":
                return copy.deepcopy(state)
            calls.append((method, copy.deepcopy(params)))
            if method == "sell" and "joker" in params:
                if sell_error is not None:
                    raise botrun.RpcError(sell_error)
                if not sell_keeps_full:
                    state["jokers"]["cards"].pop(params["joker"])
                else:
                    state["jokers"]["cards"][params["joker"]] = _joker("j_joker", "Joker Copy")
                state["money"] += 2
            elif method == "pack":
                if pack_error is not None and not params.get("skip"):
                    raise botrun.RpcError(pack_error)
                if not params.get("skip") and on_pack is not None:
                    on_pack(params, state)
                state["state"] = "SHOP"
            return copy.deepcopy(state)

        self.live = state

        def fake_analyze(sims, quick=False, keep=None):
            if on_analyze is not None:
                on_analyze(idx[0], state)
            if idx[0] >= len(analyses):
                return {"options": [SKIP], "shop_tie": SHOP_TIE, "tarots": []}
            out = copy.deepcopy(analyses[idx[0]])
            idx[0] += 1
            return out

        log = []
        with patch.object(botrun, "rpc", side_effect=fake_rpc), patch.object(botrun, "analyze", side_effect=fake_analyze):
            botrun.open_pack(100, log)
        return calls, log, idx[0], state

    # --- Full-row Judgement: open pack ---

    def test_pack_judgement_sells_exact_duplicate_index_then_picks(self):
        jokers = [_joker("j_joker"), _joker("j_joker"), _joker("j_duo")]
        gs = _pack_gs(jokers, [_item("c_judgement", "Judgement")], joker_limit=3)
        a = {"options": [
            _opt("pick Judgement", key="c_judgement", sell_index=1, sell_key="j_joker",
                 note="creates a random joker; needs a free joker slot: sell Joker (place 2) first"),
            SKIP,
        ], "tarots": []}
        calls, _, _, _ = self._run_pack(gs, [a])
        self.assertEqual(calls, [("sell", {"joker": 1}), ("pack", {"card": 0})])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_pack_judgement_never_invents_sale_or_sells_ineligible(self):
        cases = [
            ("missing sale", [_joker("j_joker"), _joker("j_duo")], None, None),
            ("eternal joker", [_joker("j_joker", eternal=True), _joker("j_duo")], 0, "j_joker"),
            ("negative joker", [_joker("j_joker", edition="NEGATIVE"), _joker("j_duo")], 0, "j_joker"),
            ("wrong key", [_joker("j_joker"), _joker("j_duo")], 0, "j_duo"),
            ("negative index", [_joker("j_joker"), _joker("j_duo")], -1, "j_duo"),
            ("bool index", [_joker("j_joker"), _joker("j_duo")], True, "j_duo"),
        ]
        for name, js, si, sk in cases:
            with self.subTest(name=name):
                botrun.NOT_FOLLOWED.clear()
                gs = _pack_gs(js, [_item("c_judgement", "Judgement")], joker_limit=len(js))
                a = {"options": [
                    _opt("pick Judgement", key="c_judgement", sell_index=si, sell_key=sk, note="creates a random joker"),
                    SKIP,
                ], "tarots": []}
                calls, _, _, _ = self._run_pack(gs, [a])
                self.assertEqual(calls, [("pack", {"skip": True})])
                self.assertEqual(botrun.NOT_FOLLOWED, ["needs a free joker slot: tarot pick Judgement"])

    def test_pack_judgement_sale_refused_falls_back_without_picking(self):
        gs = _pack_gs([_joker("j_joker"), _joker("j_duo")], [_item("c_judgement", "Judgement")], joker_limit=2)
        a = {"options": [
            _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker"),
            SKIP,
        ], "tarots": []}
        calls, _, _, _ = self._run_pack(gs, [a], sell_error="cannot sell")
        self.assertEqual(calls, [("sell", {"joker": 0}), ("pack", {"skip": True})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["pack pick needing a sale: tarot pick Judgement"])

    def test_pack_judgement_sale_not_freeing_slot_stops_without_hanging_or_stale_pick(self):
        gs = _pack_gs([_joker("j_invisible"), _joker("j_duo")],
                      [_item("c_judgement", "Judgement"), _item("c_hermit", "The Hermit")], joker_limit=2)
        a = {"options": [
            _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_invisible"),
            _opt("pick The Hermit", key="c_hermit", rank=0.9),
            SKIP,
        ], "tarots": []}
        calls, _, _, _ = self._run_pack(gs, [a], sell_keeps_full=True)
        # Never calls pack(card=0) when row stayed full, and never acts on stale second option
        self.assertEqual(calls, [("sell", {"joker": 0}), ("pack", {"skip": True})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["pack pick refused after its sale: tarot pick Judgement"])

    # --- Full-row Judgement: shop buy & held ---

    def test_shop_buy_judgement_buys_sells_then_uses(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")])
        a1 = {"options": [
            _opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, state = self._run_shop(gs, [a1])
        self.assertEqual(calls, [("buy", {"card": 0}), ("sell", {"joker": 0}), ("use", {"consumable": 0}), ("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        self.assertEqual(len(state["jokers"]["cards"]), 1)

    def test_shop_buy_judgement_full_consumables_does_not_sell(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")],
                      consumables=[_item("c_hermit"), _item("c_fool")], cons_limit=2)
        a1 = {"options": [
            _opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, _ = self._run_shop(gs, [a1])
        self.assertEqual(calls, [("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (needs a free consumable slot)"])

    def test_shop_buy_judgement_buy_refused_never_sells_joker(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")])
        a1 = {"options": [
            _opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, state = self._run_shop(gs, [a1], buy_error="not affordable")
        self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (not affordable)"])

    def test_shop_buy_judgement_sale_refused_keeps_held_and_reanalyses(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")])
        a1 = {"options": [
            _opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"),
            _opt("reroll", kind="reroll", cost=5, rank=0.8),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, n_analyze, state = self._run_shop(gs, [a1], sell_error="cannot sell")
        # Does NOT run reroll on stale analysis; re-analyses after state changed (buy succeeded)
        self.assertEqual(calls, [("buy", {"card": 0}), ("sell", {"joker": 0}), ("next_round", {})])
        self.assertEqual(n_analyze, 1)  # 1 from list + 1 fallback LEAVE
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertEqual(len(state["consumables"]["cards"]), 1)
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (cannot sell)"])

    def test_shop_buy_judgement_use_refused_after_sale_reanalyses_and_logs(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")])
        a1 = {"options": [
            _opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, _ = self._run_shop(gs, [a1], use_error="cannot use")
        self.assertEqual(calls, [("buy", {"card": 0}), ("sell", {"joker": 0}), ("use", {"consumable": 0}), ("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (cannot use)"])

    def test_held_judgement_full_row_sells_then_uses_even_with_full_consumables(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      consumables=[_item("c_hermit"), _item("c_judgement", "Judgement")], cons_limit=2)
        a1 = {"options": [
            _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, state = self._run_shop(gs, [a1])
        self.assertEqual(calls, [("sell", {"joker": 0}), ("use", {"consumable": 1}), ("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        self.assertEqual(len(state["jokers"]["cards"]), 1)

    # --- The Emperor: pack, shop buy, held, and generated tarots ---

    def test_pack_emperor_picked_with_free_slot_and_refused_when_consumables_full(self):
        gs_free = _pack_gs([_joker("j_joker")], [_item("c_emperor", "The Emperor")], cons_limit=2)
        a = {"options": [_opt("pick The Emperor", key="c_emperor"), SKIP], "tarots": []}
        calls, _, _, _ = self._run_pack(gs_free, [a])
        self.assertEqual(calls, [("pack", {"card": 0})])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

        botrun.NOT_FOLLOWED.clear()
        gs_full = _pack_gs([_joker("j_joker")], [_item("c_emperor", "The Emperor")],
                           consumables=[_item("c_hermit"), _item("c_fool")], cons_limit=2)
        calls, _, _, _ = self._run_pack(gs_full, [a])
        self.assertEqual(calls, [("pack", {"skip": True})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["needs a free consumable slot: tarot pick The Emperor"])

    def test_shop_emperor_uses_and_holds_generated_tarots_per_advice(self):
        # Shop offers The Emperor; using it generates The Hermit (advised to use) and Temperance
        # (advised to hold: ranked below next round). Bot must use Hermit and keep Temperance.
        gs = _shop_gs([_joker("j_joker")], shop=[_item("c_emperor", "The Emperor")], cons_limit=2)

        def spawn_tarots(used, state):
            if used["key"] == "c_emperor":
                state["consumables"]["cards"].extend([
                    _item("c_hermit", "The Hermit"),
                    _item("c_temperance", "Temperance"),
                ])

        a1 = {"options": [_opt("The Emperor", key="c_emperor", cost=3), LEAVE],
              "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        a2 = {"options": [
            _opt("The Hermit (you have it)", key="c_hermit", rank=1.2, beats_keep=True),
            LEAVE,
            _opt("Temperance (you have it)", key="c_temperance", rank=0.4, beats_keep=False),
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        a3 = {"options": [
            LEAVE,
            _opt("Temperance (you have it)", key="c_temperance", rank=0.4, beats_keep=False),
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, state = self._run_shop(gs, [a1, a2, a3], on_use=spawn_tarots)
        self.assertEqual(calls, [
            ("buy", {"card": 0}),
            ("use", {"consumable": 0}),  # The Emperor
            ("use", {"consumable": 0}),  # The Hermit
            ("next_round", {}),
        ])
        self.assertEqual([c["key"] for c in state["consumables"]["cards"]], ["c_temperance"])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_held_emperor_usable_when_consumables_full_and_chains_into_full_row_judgement(self):
        # Held The Emperor with 2/2 consumables vacates its own slot (card.lua) and spawns
        # Judgement; next shop iteration sees full-row Judgement (you have it) with sell_index/key.
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      consumables=[_item("c_empress", "The Empress"), _item("c_emperor", "The Emperor")],
                      cons_limit=2)

        def spawn_jud(used, state):
            if used["key"] == "c_emperor":
                state["consumables"]["cards"].append(_item("c_judgement", "Judgement"))

        a1 = {"options": [_opt("The Emperor (you have it)", key="c_emperor"), LEAVE],
              "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        a2 = {"options": [
            _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, _, _, state = self._run_shop(gs, [a1, a2], on_use=spawn_jud)
        self.assertEqual(calls, [
            ("use", {"consumable": 1}),   # The Emperor
            ("sell", {"joker": 0}),       # Joker sold for Judgement
            ("use", {"consumable": 1}),   # Judgement
            ("next_round", {}),
        ])
        self.assertEqual([c["key"] for c in state["consumables"]["cards"]], ["c_empress"])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_mega_arcana_pack_emperor_then_full_consumables_and_judgement(self):
        # Mega Arcana Pack (2 picks): pick 1 takes The Emperor (filling 2/2 consumables);
        # pick 2 sees another Emperor (refused: needs a free consumable slot) and full-row
        # Judgement (sells named joker and picks Judgement).
        jokers = [_joker("j_joker"), _joker("j_duo")]
        gs = _pack_gs(jokers, [_item("c_emperor", "The Emperor"), _item("c_judgement", "Judgement")],
                      joker_limit=2, cons_limit=2)
        picks_left = [2]

        def on_pack(params, state):
            c = state["pack"]["cards"].pop(params["card"])
            picks_left[0] -= 1
            if c["key"] == "c_emperor":
                state["consumables"]["cards"].extend([_item("c_hermit", "The Hermit"), _item("c_empress", "The Empress")])
                # Put a second Emperor in pack to test full-consumables refusal on pick 2
                state["pack"]["cards"].insert(0, _item("c_emperor", "The Emperor"))
            if picks_left[0] > 0:
                state["state"] = "SMODS_BOOSTER_OPENED"
            else:
                state["state"] = "SHOP"

        a1 = {"options": [_opt("pick The Emperor", key="c_emperor"), SKIP], "tarots": []}
        a2 = {"options": [
            _opt("pick The Emperor", key="c_emperor", rank=1.2),
            _opt("pick Judgement", key="c_judgement", rank=1.1, sell_index=0, sell_key="j_joker"),
            SKIP,
        ], "tarots": []}
        # Patch _run_pack's state transition by letting on_pack control state
        state = copy.deepcopy(gs)
        calls, idx = [], [0]

        def fake_rpc(method, **params):
            if method == "gamestate":
                return copy.deepcopy(state)
            calls.append((method, copy.deepcopy(params)))
            if method == "sell" and "joker" in params:
                state["jokers"]["cards"].pop(params["joker"])
            elif method == "pack":
                on_pack(params, state)
            return copy.deepcopy(state)

        def fake_analyze(sims, quick=False, keep=None):
            out = copy.deepcopy([a1, a2][idx[0]])
            idx[0] += 1
            return out

        with patch.object(botrun, "rpc", side_effect=fake_rpc), patch.object(botrun, "analyze", side_effect=fake_analyze):
            botrun.open_pack(100, [])
        self.assertEqual(calls, [("pack", {"card": 0}), ("sell", {"joker": 0}), ("pack", {"card": 1})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["needs a free consumable slot: tarot pick The Emperor"])

    # --- A sale is by the places of the row on screen now ---

    def test_a_row_moved_during_the_analysis_is_analysed_again_not_sold_from(self):
        # the advice names The Duo's neighbour at place 0; the row turns round while it's worked out
        def turn(n, state):
            if n == 0:
                state["jokers"]["cards"].reverse()

        row = [_joker("j_joker"), _joker("j_duo")]
        first = _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker")
        again = _opt("pick Judgement", key="c_judgement", sell_index=1, sell_key="j_joker")
        calls, _, n, state = self._run_pack(_pack_gs(row, [_item("c_judgement")], joker_limit=2), [
            _advice(first, SKIP, jokers=["j_joker", "j_duo"]), _advice(again, SKIP, jokers=["j_duo", "j_joker"])], on_analyze=turn)
        self.assertEqual((calls, n), ([("sell", {"joker": 1}), ("pack", {"card": 0})], 2))
        self.assertEqual([j["key"] for j in state["jokers"]["cards"]], ["j_duo"])
        # two of the same joker (one perished, say): its key alone wouldn't tell the places apart
        twins = [_joker("j_joker"), _joker("j_duo"), _joker("j_joker")]
        held_first = _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker")
        calls, _, _, _ = self._run_shop(_shop_gs(twins, joker_limit=3, consumables=[_item("c_judgement")]), [
            _advice(held_first, LEAVE, jokers=["j_joker", "j_joker", "j_duo"])])
        self.assertEqual(calls, [("next_round", {})])

    def test_two_alike_that_change_places_are_told_apart_by_the_games_ids(self):
        # (keys alone read the same: the one to sell is the plain one, not the one with a sticker)
        twins = [{**_joker("j_joker"), "id": 1}, {**_joker("j_joker"), "id": 2, "modifier": {"rental": True}}]
        a = _advice(_opt("Judgement (you have it)", key="c_judgement", sell_index=1, sell_key="j_joker"), LEAVE, jokers=["j_joker", "j_joker"])
        gs = _shop_gs(twins, joker_limit=2, consumables=[_item("c_judgement")])

        def swap(n, state):
            if n == 0:
                state["jokers"]["cards"].reverse()

        self.assertEqual(self._run_shop(gs, [a], on_analyze=swap)[0], [("next_round", {})])
        self.assertEqual(self._run_shop(gs, [a])[0], [("sell", {"joker": 1}), ("use", {"consumable": 0}), ("next_round", {})])

    def test_a_sticker_or_two_alike_changed_is_a_changed_row_in_a_pack_and_for_an_agent_too(self):
        def twins():
            return [{**_joker("j_joker"), "id": 1}, {**_joker("j_joker"), "id": 2}]

        def swap(state):
            state["jokers"]["cards"].reverse()

        def sticker(state):
            state["jokers"]["cards"][1]["modifier"] = {"edition": "POLYCHROME"}

        pick = _opt("pick Judgement", key="c_judgement", sell_index=1, sell_key="j_joker")
        used = _opt("Judgement (you have it)", key="c_judgement", sell_index=1, sell_key="j_joker")
        pack = _pack_gs(twins(), [_item("c_judgement")], joker_limit=2)
        shop = _shop_gs(twins(), joker_limit=2, consumables=[_item("c_judgement")])
        for change in (swap, sticker):
            with self.subTest(change.__name__):
                then = lambda n, state: change(state) if n == 0 else None
                # the analysis made again names nothing to sell
                self.assertEqual(self._run_pack(pack, [_advice(pick, SKIP), _advice(SKIP)], on_analyze=then)[0], [("pack", {"skip": True})])
                self.assertEqual(self._run_shop(shop, [_advice(used, LEAVE)], on_analyze=then)[0], [("next_round", {})])
                with patch.object(botrun, "AGENT", _Agent("Judgement", meanwhile=lambda: change(self.live))):
                    self.assertEqual(self._run_shop(shop, [_advice(used, LEAVE)] * 2)[0], [("next_round", {})])

    def test_a_row_changed_by_a_refused_pick_stops_the_next_picks_sale(self):
        first = _opt("pick The Hermit", key="c_hermit")
        second = _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker", rank=0.8)
        gs = _pack_gs([{**_joker("j_joker"), "id": 1}, {**_joker("j_joker"), "id": 2}], [_item("c_hermit"), _item("c_judgement")], joker_limit=2)
        real = botrun.pick_from_pack

        def refused(o, gs_, log, targets=None):
            why = real(o, gs_, log, targets)
            if o["key"] == "c_hermit":
                self.live["jokers"]["cards"].reverse()
            return why

        with patch.object(botrun, "pick_from_pack", side_effect=refused):
            calls, _, _, _ = self._run_pack(gs, [_advice(first, second, SKIP)], pack_error="refused")
        self.assertNotIn("sell", [c[0] for c in calls])
        # with the row as it was, the next pick's sale is made
        calls, _, _, _ = self._run_pack(gs, [_advice(first, second, SKIP)], pack_error="refused")
        self.assertIn(("sell", {"joker": 0}), calls)

    def test_a_card_bought_for_the_next_blind_is_kept_for_it_whatever_the_row_does(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], shop=[_item("c_familiar")])
        self._run_shop(gs, [_advice(_opt("Familiar", key="c_familiar", cost=3), LEAVE)], on_buy=lambda _c, state: state["jokers"]["cards"].reverse())
        self.assertEqual(botrun.FOR_BLIND, ["c_familiar"])

    def test_a_row_that_changes_during_the_buy_stops_the_sale(self):
        # the joker to sell is still at its place, the board it was chosen on isn't
        def other(_c, state):
            state["jokers"]["cards"][1] = _joker("j_blueprint")

        a = _advice(_opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"), LEAVE, jokers=["j_joker", "j_duo"])
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2, shop=[_item("c_judgement")])
        calls, _, _, state = self._run_shop(gs, [a], on_buy=other)
        self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (the jokers changed during the buy)"])

    def test_a_card_held_before_doesnt_stand_in_for_one_the_buy_lost(self):
        a = _advice(_opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"), LEAVE)
        gs = _shop_gs([_joker("j_joker")], joker_limit=1, shop=[_item("c_judgement")], consumables=[_item("c_judgement")])
        calls, _, _, _ = self._run_shop(gs, [a], on_buy=lambda _c, state: state["consumables"]["cards"].pop())
        self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])

    def test_a_shop_left_during_the_analysis_or_the_agents_choice_is_not_acted_in(self):
        def leave(*_):
            self.live["state"] = "BLIND_SELECT"

        a = _advice(_opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker"), LEAVE)
        gs = _shop_gs([_joker("j_joker")], joker_limit=1, consumables=[_item("c_judgement")])
        self.assertEqual(self._run_shop(gs, [a], on_analyze=leave)[0], [])
        with patch.object(botrun, "AGENT", _Agent("Judgement", meanwhile=leave)):
            self.assertEqual(self._run_shop(gs, [a, a])[0], [])

    def test_a_lower_option_refused_after_its_buy_is_recorded_too(self):
        aura = _opt("Aura", key="c_aura", cost=3)  # (one the bot can't use)
        emperor = _opt("The Emperor", key="c_emperor", cost=3, rank=0.8)
        gs = _shop_gs([], shop=[_item("c_aura"), _item("c_emperor")])
        calls, _, _, _ = self._run_shop(gs, [_advice(aura, emperor, LEAVE)], use_error="refused")
        self.assertEqual([c for c in calls if c[0] != "next_round"], [("buy", {"card": 1}), ("use", {"consumable": 0})])
        self.assertIn("shop: tarot The Emperor (refused)", botrun.NOT_FOLLOWED)

    def test_a_pack_closed_during_the_analysis_is_left(self):
        def close(n, state):
            state["state"] = "SHOP"

        gs = _pack_gs([_joker("j_joker")], [_item("c_judgement")], joker_limit=1)
        a = _advice(_opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker"), SKIP, jokers=["j_joker"])
        calls, _, _, _ = self._run_pack(gs, [a], on_analyze=close)
        self.assertEqual(calls, [])

    def test_shop_buy_sells_only_what_the_bought_card_needs(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2, shop=[_item("c_judgement")])
        a = _advice(_opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"), LEAVE, jokers=["j_joker", "j_duo"])

        def room(_c, state):
            state["jokers"]["limit"] = 3

        calls, _, _, _ = self._run_shop(gs, [a], on_buy=room)
        self.assertEqual(calls, [("buy", {"card": 0}), ("use", {"consumable": 0}), ("next_round", {})])

        # the card bought isn't there: no joker sold for it
        def lost(_c, state):
            state["consumables"]["cards"].clear()

        calls, _, _, state = self._run_shop(gs, [a], on_buy=lost)
        self.assertEqual(calls, [("buy", {"card": 0}), ("next_round", {})])
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (c_judgement not held after buying it)"])

    # --- What `not_followed` says ---

    def test_a_side_effect_not_modelled_doesnt_stop_a_valued_creator(self):
        note = "creates a random joker; needs a free joker slot: sell Joker first · not modelled: Campfire's growth from the sale"
        row = [_joker("j_joker"), _joker("j_campfire")]
        pick = _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker", note=note)
        calls, _, _, _ = self._run_pack(_pack_gs(row, [_item("c_judgement")], joker_limit=2), [_advice(pick, SKIP)])
        self.assertEqual(calls, [("sell", {"joker": 0}), ("pack", {"card": 0})])
        shop = _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker", note=note)
        calls, _, _, _ = self._run_shop(_shop_gs(row, joker_limit=2, consumables=[_item("c_judgement")]), [_advice(shop, LEAVE)])
        self.assertEqual(calls, [("sell", {"joker": 0}), ("use", {"consumable": 0}), ("next_round", {})])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        for note in ("Negative on a random joker, −1 hand size (not valued)", "Purple Seal (not modelled)", "not valued"):
            self.assertEqual(botrun.why_not_tarot(_opt("X", key="c_x", note=note), _shop_gs([])), "not valued")
            self.assertEqual(botrun.why_not_pick(_opt("pick X", key="c_x", note=note), {}, _pack_gs([], [])), "not valued")

    def test_a_held_card_ranked_above_every_pick_is_recorded(self):
        held = _opt("The Empress (you have it)", key="c_empress", rank=1.2)
        a = _advice(held, _opt("pick The Hermit", key="c_hermit"), SKIP)
        gs = _pack_gs([], [_item("c_hermit")], consumables=[_item("c_empress")])
        calls, _, _, _ = self._run_pack(gs, [a])
        self.assertEqual(calls, [("pack", {"card": 0})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["held, BalatroBot can't use it with a pack open: tarot The Empress (you have it)"])
        # below the pick taken: nothing the advice asked for first
        botrun.NOT_FOLLOWED.clear()
        self._run_pack(gs, [_advice(_opt("pick The Hermit", key="c_hermit"), held, SKIP)])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_a_held_card_listed_beside_the_pack_is_recorded_where_no_shop_follows(self):
        # (advise.rs `rank_on_screen`: the picks and the skip, then what's beside them)
        pick, held = _opt("pick The Hermit", key="c_hermit"), _opt("The Empress (you have it)", key="c_empress", rank=1.2)
        gs = _pack_gs([], [_item("c_hermit")], consumables=[_item("c_empress")])
        said = ["held, BalatroBot can't use it with a pack open: tarot The Empress (you have it)"]
        weak = _opt("The Empress (you have it)", key="c_empress", rank=0.4, beats_keep=False)
        hold = {**LEAVE, "kind": "hold", "label": "hold The Empress"}
        select, shop = ({"small": {"status": "SKIPPED"}, "big": {"status": x}} for x in ("SELECT", "UPCOMING"))
        for name, blinds, options, want in [
            ("a tag's pack", select, [pick, SKIP, held], said),
            ("a tag's pack, holding it listed below", select, [pick, SKIP, held, hold], said),
            ("a tag's pack, a pick worth less than the skip listed between", select, [pick, SKIP, _opt("pick The Fool", key="c_fool", rank=0.3), held, hold], said),
            ("a tag's pack, holding it is better", select, [pick, SKIP, hold, held], []),
            ("no better than not using it", select, [pick, SKIP, weak], []),
            ("the shop behind it follows it", shop, [pick, SKIP, held, hold, LEAVE], []),
            ("a shop with nothing left to list", shop, [pick, SKIP, held, hold], []),
        ]:
            with self.subTest(name):
                botrun.NOT_FOLLOWED.clear()
                calls, _, _, _ = self._run_pack({**gs, "blinds": blinds}, [_advice(*options)])
                self.assertEqual((calls, botrun.NOT_FOLLOWED), ([("pack", {"card": 0})], want))

    def test_a_held_card_on_top_doesnt_hide_a_pick_that_cost_a_joker(self):
        held = _opt("The Empress (you have it)", key="c_empress", rank=1.2)
        a = _advice(held, _opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker"), SKIP)
        gs = _pack_gs([_joker("j_joker")], [_item("c_judgement")], joker_limit=1, consumables=[_item("c_empress")])
        self._run_pack(gs, [a], pack_error="refused")
        self.assertEqual(botrun.NOT_FOLLOWED, ["held, BalatroBot can't use it with a pack open: tarot The Empress (you have it)",
                                               "pack pick refused after its sale: tarot pick Judgement"])

    def test_a_pack_is_never_left_open(self):
        a = _advice(_opt("pick The Hermit", key="c_hermit"), SKIP)
        agent = _Agent(*["Hermit"] * 9)
        with patch.object(botrun, "AGENT", agent):
            calls, _, _, state = self._run_pack(_pack_gs([], [_item("c_hermit")]), [a] * 9, pack_error="refused")
        self.assertEqual((calls[-1], state["state"]), (("pack", {"skip": True}), "SHOP"))

    def test_a_refused_use_after_buying_is_recorded(self):
        for key, name in (("c_emperor", "The Emperor"), ("c_judgement", "Judgement")):
            with self.subTest(key):
                botrun.NOT_FOLLOWED.clear()
                gs = _shop_gs([_joker("j_joker")], shop=[_item(key, name)])
                calls, _, _, _ = self._run_shop(gs, [_advice(_opt(name, key=key, cost=3), LEAVE)], use_error="cannot use")
                self.assertEqual(calls, [("buy", {"card": 0}), ("use", {"consumable": 0}), ("next_round", {})])
                self.assertEqual(botrun.NOT_FOLLOWED, [f"shop: tarot {name} (cannot use)"])

    # --- An agent choosing (`--strategy agent`) ---

    def test_agent_shop_acts_on_the_shop_as_it_is_after_choosing(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2, consumables=[_item("c_judgement")])
        named = _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker")
        agent = _Agent("Judgement", meanwhile=lambda: self.live["jokers"]["cards"].reverse())
        with patch.object(botrun, "AGENT", agent):
            calls, _, n, state = self._run_shop(gs, [_advice(named, LEAVE, jokers=["j_joker", "j_duo"])])
        self.assertEqual(calls, [("next_round", {})])
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertIn("wasn't made", agent.notes[0])

    def test_agent_shop_offers_a_refused_move_again_once_the_shop_changed(self):
        gs = _shop_gs([_joker("j_joker")], consumables=[_item("c_judgement"), _item("c_hermit")])
        jud, hermit = _opt("Judgement (you have it)", key="c_judgement"), _opt("The Hermit (you have it)", key="c_hermit")
        refused = iter(["cannot use", None])
        agent = _Agent("Judgement", "Hermit")
        with patch.object(botrun, "AGENT", agent):
            calls, _, _, _ = self._run_shop(gs, [_advice(jud, hermit, LEAVE), _advice(jud, hermit, LEAVE), _advice(jud, LEAVE)],
                                            use_error=lambda _p, _s: next(refused))
        self.assertEqual(calls, [("use", {"consumable": 0}), ("use", {"consumable": 1}), ("next_round", {})])
        self.assertEqual([sum("Judgement" in m for m in moves) for moves in agent.offered], [1, 0, 1])

    def test_agent_shop_move_that_failed_half_way_starts_the_shop_anew(self):
        # bought, the sale refused: the card is held now, its move offered from there
        gs = _shop_gs([_joker("j_joker")], joker_limit=1, shop=[_item("c_judgement")])
        opts = {"key": "c_judgement", "sell_index": 0, "sell_key": "j_joker"}
        agent = _Agent("Judgement")
        with patch.object(botrun, "AGENT", agent):
            self._run_shop(gs, [_advice(_opt("Judgement", cost=3, **opts), LEAVE), _advice(_opt("Judgement (you have it)", **opts), LEAVE)],
                           sell_error="cannot sell")
        self.assertTrue(any("Judgement (you have it)" in m for m in agent.offered[1]), agent.offered)

    def test_agent_pack_moved_while_choosing_sells_nothing(self):
        gs = _pack_gs([_joker("j_joker"), _joker("j_duo")], [_item("c_judgement")], joker_limit=2)
        a = _advice(_opt("pick Judgement", key="c_judgement", sell_index=0, sell_key="j_joker"), SKIP, jokers=["j_joker", "j_duo"])
        agent = _Agent("Judgement", meanwhile=lambda: self.live["jokers"]["cards"].reverse())
        with patch.object(botrun, "AGENT", agent):
            calls, _, _, state = self._run_pack(gs, [a])
        self.assertEqual(calls, [("pack", {"skip": True})])
        self.assertEqual(len(state["jokers"]["cards"]), 2)

    def test_botcheck_replay_pops_sold_joker_and_used_consumable(self):
        from tools import botcheck
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      consumables=[_item("c_judgement", "Judgement")], cons_limit=2)
        advice = {"options": [
            _opt("Judgement (you have it)", key="c_judgement", sell_index=0, sell_key="j_joker"),
            LEAVE,
        ], "shop_tie": SHOP_TIE, "jokers": [], "order": {"is_current": True}}
        calls, nf = botcheck.replay(botrun, "shop", gs, advice)
        self.assertEqual(calls, [["sell", {"joker": 0}], ["use", {"consumable": 0}], ["next_round", {}]])
        self.assertEqual(nf, [])

    def test_shop_judgement_retries_transient_sell_unlock_and_logs_persistent_refusal(self):
        gs = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                      shop=[_item("c_judgement", "Judgement")], cons_limit=2)
        a_buy = {"options": [_opt("Judgement", key="c_judgement", cost=3, sell_index=0, sell_key="j_joker"), LEAVE], "shop_tie": SHOP_TIE}
        a_done = {"options": [LEAVE], "shop_tie": SHOP_TIE}
        uses = [0]

        def transient_lock(_params, _state):
            uses[0] += 1
            if uses[0] < 3:
                return "use: Consumable 'Judgement' cannot be used at this time"
            return None

        def add_joker(_c, state):
            state["jokers"]["cards"].append(_joker("j_sly"))

        with patch.object(botrun, "SELL_UNLOCK_POLL_S", 0.0):
            calls, _log, _n, state = self._run_shop(gs, [a_buy, a_done], use_error=transient_lock, on_use=add_joker)
        self.assertEqual(calls, [
            ("buy", {"card": 0}),
            ("sell", {"joker": 0}),
            ("use", {"consumable": 0}),
            ("use", {"consumable": 0}),
            ("use", {"consumable": 0}),
            ("next_round", {}),
        ])
        self.assertEqual([j["key"] for j in state["jokers"]["cards"]], ["j_duo", "j_sly"])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

        # Persistent "cannot be used at this time" exhausts retries and logs accurately
        botrun.NOT_FOLLOWED.clear()
        gs2 = _shop_gs([_joker("j_joker"), _joker("j_duo")], joker_limit=2,
                       shop=[_item("c_judgement", "Judgement")], cons_limit=2)
        with patch.object(botrun, "SELL_UNLOCK_POLL_S", 0.0), patch.object(botrun, "SELL_UNLOCK_TRIES", 3):
            calls2, _log2, _n2, _state2 = self._run_shop(
                gs2, [a_buy, a_done], use_error="use: Consumable 'Judgement' cannot be used at this time"
            )
        self.assertEqual(calls2.count(("use", {"consumable": 0})), 3)
        self.assertEqual(botrun.NOT_FOLLOWED, ["shop: tarot Judgement (use: Consumable 'Judgement' cannot be used at this time)"])


if __name__ == "__main__":
    unittest.main()
