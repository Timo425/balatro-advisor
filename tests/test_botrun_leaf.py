"""Run from the repository root with python3 -m unittest discover -s tests."""

import copy
import unittest
from unittest.mock import patch

from tools import botrun


def _gs(jokers, hand_len=5, consumables=(), discards_left=2, chips=0):
    return {
        "ante_num": 8,
        "round_num": 22,
        "blinds": {"boss": {"name": "Verdant Leaf", "status": "CURRENT", "score": 400000}},
        "round": {"chips": chips, "hands_left": 4, "discards_left": discards_left},
        "jokers": {"cards": [{"key": k, "label": lbl} for k, lbl in jokers]},
        "hand": {"cards": [{"id": 100 + i, "label": f"C{i}"} for i in range(hand_len)]},
        "consumables": {"cards": list(consumables)},
    }


def _move(action="play", indices=(0, 1), cards=("A♠", "A♥"), **extra):
    out = {
        "action": action,
        "indices": list(indices),
        "cards": list(cards),
        "hand": "Pair",
        "score": 1000.0,
        "p_win": 0.9,
    }
    out.update(extra)
    return out


class PlayHandVerdantLeafTest(unittest.TestCase):
    def setUp(self):
        botrun.NOT_FOLLOWED.clear()
        botrun.FOR_BLIND.clear()
        botrun.NAMED_LOGGED.clear()
        self.enterContext(patch.object(botrun, "VERBOSE", False))

    def _run(self, gs, analyses, *, sell_error=None, use_error=None, move_error=None, on_analyze=None):
        state = copy.deepcopy(gs)
        calls = []
        idx = [0]

        def fake_rpc(method, **params):
            if method == "gamestate":
                return copy.deepcopy(state)
            calls.append((method, copy.deepcopy(params)))
            if method == "sell":
                if sell_error is not None:
                    raise botrun.RpcError(sell_error)
                state["jokers"]["cards"].pop(params["joker"])
            elif method == "use":
                if use_error is not None:
                    raise botrun.RpcError(use_error)
                state["consumables"]["cards"].pop(params["consumable"])
            elif method == "rearrange" and "jokers" in params:
                js = state["jokers"]["cards"]
                state["jokers"]["cards"] = [js[i] for i in params["jokers"]]
            elif method == "rearrange":
                if move_error is None or move_error == "no answer":
                    state["hand"]["cards"] = [state["hand"]["cards"][i] for i in params["hand"]]
                if move_error is not None:
                    raise botrun.RpcError(move_error)
            elif method == "play":
                state["round"]["chips"] += 1500
            return copy.deepcopy(state)

        def fake_analyze(sims, quick=False, keep=None):
            self.assertTrue(quick)
            if on_analyze is not None:
                on_analyze(state)
            if idx[0] >= len(analyses):
                raise AssertionError(f"unexpected extra analyze() call #{idx[0] + 1}")
            out = copy.deepcopy(analyses[idx[0]])
            idx[0] += 1
            return out

        log = []
        with patch.object(botrun, "rpc", side_effect=fake_rpc), patch.object(botrun, "analyze", side_effect=fake_analyze):
            botrun.play_hand(100, log)
        return calls, log, idx[0], state

    def test_cards_moved_into_the_order_the_play_was_counted_in(self):
        gs = _gs([("j_raised_fist", "Raised Fist")])
        best = {"best_play": _move(indices=[1, 3], arrange_indices=[3, 1, 4, 0, 2])}
        calls, log, _, state = self._run(gs, [best])
        self.assertEqual(calls, [("rearrange", {"hand": [3, 1, 4, 0, 2]}), ("play", {"cards": [0, 1]})])
        self.assertEqual([c["id"] for c in state["hand"]["cards"]], [103, 101, 104, 100, 102])
        self.assertIn("cards moved for this play: scored 1500, Best play's 1000", log)
        self.assertEqual(botrun.NOT_FOLLOWED, [])

    def test_cards_moved_though_the_answer_never_came(self):
        gs = _gs([("j_raised_fist", "Raised Fist")])
        calls, _, _, _ = self._run(gs, [{"best_play": _move(indices=[1, 3], arrange_indices=[3, 1, 4, 0, 2])}], move_error="no answer")
        self.assertEqual(calls[-1], ("play", {"cards": [0, 1]}))

    def test_cards_order_refused_or_of_another_hand_plays_as_the_hand_sits(self):
        gs = _gs([("j_raised_fist", "Raised Fist")])
        for order, error in ([3, 1, 4, 0, 2], "no"), ([3, 1, 4, 0], None), ([0, 1, 2, 3, 4], None):
            with self.subTest(order=order):
                botrun.NOT_FOLLOWED.clear()
                calls, _, _, _ = self._run(gs, [{"best_play": _move(indices=[1, 3], arrange_indices=order)}], move_error=error)
                self.assertEqual(calls[-1], ("play", {"cards": [1, 3]}))
                self.assertEqual(len(botrun.NOT_FOLLOWED), 1)

    def test_sell_first_succeeds_reanalyses_and_plays_with_post_sale_order(self):
        gs = _gs([
            ("j_swashbuckler", "Swashbuckler"),
            ("j_blueprint", "Blueprint"),
            ("j_vampire", "Vampire"),
        ])
        a1 = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            jokers=["Vampire", "Blueprint"],
            joker_indices=[1, 0],
        )}
        a2 = {"best_play": _move(
            indices=[2, 3],
            cards=("K♠", "K♦"),
            jokers=["Vampire", "Blueprint"],
            joker_indices=[1, 0],
            score=1500.0,
        )}
        calls, log, n_analyze, state = self._run(gs, [a1, a2])
        self.assertEqual(n_analyze, 2)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("rearrange", {"jokers": [1, 0]}),
            ("play", {"cards": [2, 3]}),
        ])
        self.assertEqual([j["key"] for j in state["jokers"]["cards"]], ["j_vampire", "j_blueprint"])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        self.assertIn("sell Swashbuckler first", log)

    def test_nothing_is_sold_where_the_row_moved_during_the_analysis(self):
        # two alike, told apart by the game's ids: the place named holds the other one now
        gs = _gs([("j_joker", "Joker"), ("j_blueprint", "Blueprint"), ("j_joker", "Joker")])
        for i, j in enumerate(gs["jokers"]["cards"]):
            j["id"] = i
        a = {"best_play": _move(sell_first="Joker", sell_index=0, sell_key="j_joker"), "jokers": [{"key": k} for k in ("j_joker", "j_blueprint", "j_joker")]}
        calls, _, _, _ = self._run(gs, [a], on_analyze=lambda state: state["jokers"]["cards"].reverse())
        self.assertNotIn("sell", [c[0] for c in calls])
        self.assertEqual(botrun.NOT_FOLLOWED[0], "blind: sell Joker first")
        self.assertEqual(self._run(gs, [a, {"best_play": _move()}])[0][0], ("sell", {"joker": 0}))

    def test_sell_first_duplicate_joker_sells_exact_index(self):
        gs = _gs([
            ("j_joker", "Joker"),
            ("j_vampire", "Vampire"),
            ("j_joker", "Joker"),
        ])
        a1 = {"best_play": _move(sell_first="Joker #3", sell_index=2, sell_key="j_joker")}
        a2 = {"best_play": _move(indices=[0, 1, 2])}
        calls, log, n_analyze, state = self._run(gs, [a1, a2])
        self.assertEqual(n_analyze, 2)
        self.assertEqual(calls, [
            ("sell", {"joker": 2}),
            ("play", {"cards": [0, 1, 2]}),
        ])
        self.assertEqual([j["key"] for j in state["jokers"]["cards"]], ["j_joker", "j_vampire"])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        self.assertIn("sell Joker #3 first", log)

    def test_sell_first_runs_before_tarot_use_and_reanalyses_each(self):
        gs = _gs(
            [("j_swashbuckler", "Swashbuckler"), ("j_vampire", "Vampire")],
            consumables=[{"key": "c_heirophant", "label": "The Hierophant", "set": "TAROT"}],
        )
        targets = {"places": [0, 1], "cards": ["A♠", "A♥"], "ordered": False}
        a1 = {"best_play": _move(
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            use_first="The Hierophant",
            use_targets=targets,
        )}
        a2 = {"best_play": _move(use_first="The Hierophant", use_targets=targets)}
        a3 = {"best_play": _move(indices=[0, 1])}
        calls, log, n_analyze, _ = self._run(gs, [a1, a2, a3])
        self.assertEqual(n_analyze, 3)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("use", {"consumable": 0, "cards": [0, 1]}),
            ("play", {"cards": [0, 1]}),
        ])
        self.assertEqual(botrun.NOT_FOLLOWED, [])
        self.assertIn("sell Swashbuckler first", log)
        self.assertIn("use The Hierophant on A♠ A♥ first", log)

    def test_second_sale_after_successful_sale_is_blocked_and_falls_back(self):
        gs = _gs([
            ("j_swashbuckler", "Swashbuckler"),
            ("j_vampire", "Vampire"),
            ("j_joker", "Joker"),
        ])
        a1 = {"best_play": _move(sell_first="Swashbuckler", sell_index=0, sell_key="j_swashbuckler")}
        a2 = {"best_play": _move(
            sell_first="Vampire",
            sell_index=0,
            sell_key="j_vampire",
            alternatives=[_move(action="discard", indices=[3, 4], cards=("5♣", "3♦"))],
        )}
        calls, log, n_analyze, state = self._run(gs, [a1, a2])
        self.assertEqual(n_analyze, 2)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("discard", {"cards": [3, 4]}),
        ])
        self.assertEqual([j["key"] for j in state["jokers"]["cards"]], ["j_vampire", "j_joker"])
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: sell Vampire first (already sold a joker this move)"])
        self.assertIn("without selling Vampire: discard 5♣ 3♦", log)

    def test_sell_refused_by_game_logs_without_joker_order_and_uses_no_sale_fallback(self):
        gs = _gs([("j_swashbuckler", "Swashbuckler"), ("j_vampire", "Vampire")])
        a1 = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            alternatives=[
                _move(indices=[0], sell_first="Vampire", sell_index=1, sell_key="j_vampire"),
                _move(action="discard", indices=[3, 4], cards=("5♣", "3♦")),
            ],
        )}
        calls, log, n_analyze, state = self._run(gs, [a1], sell_error="cannot sell")
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("discard", {"cards": [3, 4]}),
        ])
        self.assertEqual(len(state["jokers"]["cards"]), 2)
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: sell Swashbuckler first"])
        self.assertTrue(any("sell Swashbuckler first failed: cannot sell" in l for l in log))
        self.assertIn("without selling Swashbuckler: discard 5♣ 3♦", log)

    def test_sell_refused_by_checked_sale_path_never_calls_rpc_sell(self):
        gs = _gs([("j_swashbuckler", "Swashbuckler"), ("j_vampire", "Vampire")])
        bad_specs = [
            ("wrong key", {"sell_first": "Vampire", "sell_index": 0, "sell_key": "j_vampire"}, "Vampire"),
            ("out of range", {"sell_first": "Swashbuckler", "sell_index": 5, "sell_key": "j_swashbuckler"}, "Swashbuckler"),
            ("negative index", {"sell_first": "Vampire", "sell_index": -1, "sell_key": "j_vampire"}, "Vampire"),
            ("bool index", {"sell_first": "Vampire", "sell_index": True, "sell_key": "j_vampire"}, "Vampire"),
            ("missing key", {"sell_first": "Swashbuckler", "sell_index": 0, "sell_key": None}, "Swashbuckler"),
            ("missing index", {"sell_first": "Swashbuckler", "sell_index": None, "sell_key": "j_swashbuckler"}, "Swashbuckler"),
        ]
        for case, spec, expected_name in bad_specs:
            with self.subTest(case=case):
                botrun.NOT_FOLLOWED.clear()
                a1 = {"best_play": _move(
                    indices=[0, 1],
                    alternatives=[_move(indices=[2, 3], cards=("Q♠", "Q♦"))],
                    **spec,
                )}
                calls, _, n_analyze, state = self._run(gs, [a1])
                self.assertEqual(n_analyze, 1)
                self.assertEqual(calls, [("play", {"cards": [2, 3]})])
                self.assertEqual(len(state["jokers"]["cards"]), 2)
                self.assertEqual(botrun.NOT_FOLLOWED, [f"blind: sell {expected_name} first"])

    def test_sell_refused_rearranges_unsold_row_for_no_sale_fallback(self):
        gs = _gs([
            ("j_swashbuckler", "Swashbuckler"),
            ("j_blueprint", "Blueprint"),
            ("j_vampire", "Vampire"),
        ])
        a1 = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            jokers=["Vampire", "Blueprint"],
            joker_indices=[1, 0],
            alternatives=[_move(
                indices=[2, 3],
                cards=("K♠", "K♦"),
                jokers=["Swashbuckler", "Vampire", "Blueprint"],
                joker_indices=[0, 2, 1],
            )],
        )}
        calls, _, n_analyze, state = self._run(gs, [a1], sell_error="refused")
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("rearrange", {"jokers": [0, 2, 1]}),
            ("play", {"cards": [2, 3]}),
        ])
        self.assertEqual([j["label"] for j in state["jokers"]["cards"]], ["Swashbuckler", "Vampire", "Blueprint"])
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: sell Swashbuckler first"])

    def test_sell_refused_with_only_sale_alternatives_skips_stale_joker_order(self):
        gs = _gs([
            ("j_swashbuckler", "Swashbuckler"),
            ("j_blueprint", "Blueprint"),
            ("j_vampire", "Vampire"),
        ])
        for with_order in (False, True):
            with self.subTest(with_order=with_order):
                botrun.NOT_FOLLOWED.clear()
                extra = {"jokers": ["Vampire", "Blueprint"], "joker_indices": [1, 0]} if with_order else {}
                a1 = {"best_play": _move(
                    indices=[0, 1],
                    sell_first="Swashbuckler",
                    sell_index=0,
                    sell_key="j_swashbuckler",
                    alternatives=[_move(indices=[2], sell_first="Swashbuckler", sell_index=0, sell_key="j_swashbuckler")],
                    **extra,
                )}
                calls, _, n_analyze, _ = self._run(gs, [a1], sell_error="refused")
                self.assertEqual(n_analyze, 1)
                self.assertEqual(calls, [("sell", {"joker": 0}), ("play", {"cards": [0, 1]})])
                expected = [
                    "blind: sell Swashbuckler first",
                    "blind: no move without selling Swashbuckler listed",
                ]
                if with_order:
                    expected.append("blind: jokers Vampire -> Blueprint for this play (Swashbuckler not sold first)")
                self.assertEqual(botrun.NOT_FOLLOWED, expected)

    def test_sell_refused_skips_paired_tarot_and_prefers_playable_no_sale_fallback(self):
        gs = _gs(
            [("j_swashbuckler", "Swashbuckler"), ("j_vampire", "Vampire")],
            consumables=[
                {"key": "c_heirophant", "label": "The Hierophant", "set": "TAROT"},
                {"key": "c_mercury", "label": "Mercury", "set": "PLANET"},
            ],
        )
        # Prefers no-sale without tarot over no-sale with tarot
        a1 = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            use_first="The Hierophant",
            alternatives=[
                _move(indices=[0, 2], use_first="The Hierophant"),
                _move(indices=[3, 4], cards=("7♠", "7♦")),
            ],
        )}
        calls, _, n_analyze, _ = self._run(gs, [a1], sell_error="refused")
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [("sell", {"joker": 0}), ("play", {"cards": [3, 4]})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: sell Swashbuckler first"])

        # Allows a no-sale fallback that uses a held planet
        botrun.NOT_FOLLOWED.clear()
        a_planet = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            alternatives=[
                _move(indices=[2, 3], use_first="Mercury"),
                _move(indices=[3, 4]),
            ],
        )}
        calls, _, n_analyze, _ = self._run(gs, [a_planet], sell_error="refused")
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [
            ("sell", {"joker": 0}),
            ("use", {"consumable": 1}),
            ("play", {"cards": [2, 3]}),
        ])
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: sell Swashbuckler first"])

        # No no-sale alternative and paired tarot: logs Swashbuckler not sold first, never uses tarot
        botrun.NOT_FOLLOWED.clear()
        a_none = {"best_play": _move(
            indices=[0, 1],
            sell_first="Swashbuckler",
            sell_index=0,
            sell_key="j_swashbuckler",
            use_first="The Hierophant",
            alternatives=[],
        )}
        calls, _, n_analyze, _ = self._run(gs, [a_none], sell_error="refused")
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [("sell", {"joker": 0}), ("play", {"cards": [0, 1]})])
        self.assertEqual(botrun.NOT_FOLLOWED, [
            "blind: sell Swashbuckler first",
            "blind: no move without selling Swashbuckler listed",
            "blind: use The Hierophant first (Swashbuckler not sold first)",
            "blind: no move without The Hierophant listed",
        ])

        # Only no-sale alternative needs a tarot/spectral: attributes fallback reason accurately
        # and does not mask Aura / not-held causes as "<sale> not sold first"
        for label, expected_why in (
            ("The Hierophant", "fallback after refused sale"),
            ("Aura", "BalatroBot's use can't select its card"),
            ("The Hermit", "not held"),
        ):
            with self.subTest(fallback_use=label):
                botrun.NOT_FOLLOWED.clear()
                gs_fb = _gs(
                    [("j_swashbuckler", "Swashbuckler"), ("j_vampire", "Vampire")],
                    consumables=[
                        {"key": "c_heirophant", "label": "The Hierophant", "set": "TAROT"},
                        {"key": "c_aura", "label": "Aura", "set": "SPECTRAL"},
                    ],
                )
                a_fb = {"best_play": _move(
                    indices=[0, 1],
                    sell_first="Swashbuckler",
                    sell_index=0,
                    sell_key="j_swashbuckler",
                    alternatives=[_move(indices=[2, 3], use_first=label)],
                )}
                calls, _, n_analyze, _ = self._run(gs_fb, [a_fb], sell_error="refused")
                self.assertEqual(n_analyze, 1)
                self.assertEqual(calls, [("sell", {"joker": 0}), ("play", {"cards": [2, 3]})])
                self.assertEqual(botrun.NOT_FOLLOWED, [
                    "blind: sell Swashbuckler first",
                    f"blind: use {label} first ({expected_why})",
                    f"blind: no move without {label} listed",
                ])

    def test_no_sale_unchanged_and_use_fallback_skips_sale_alternatives(self):
        gs = _gs(
            [("j_blueprint", "Blueprint"), ("j_vampire", "Vampire")],
            consumables=[{"key": "c_aura", "label": "Aura", "set": "SPECTRAL"}],
        )
        # Plain play with joker order unchanged
        a_plain = {"best_play": _move(
            indices=[0, 1],
            jokers=["Vampire", "Blueprint"],
            joker_indices=[1, 0],
        )}
        calls, _, n_analyze, _ = self._run(gs, [a_plain])
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [
            ("rearrange", {"jokers": [1, 0]}),
            ("play", {"cards": [0, 1]}),
        ])
        self.assertEqual(botrun.NOT_FOLLOWED, [])

        # Refused/unsupported use_first skips a sale alternative and picks the plain alternative
        botrun.NOT_FOLLOWED.clear()
        a_aura = {"best_play": _move(
            indices=[0, 1],
            use_first="Aura",
            alternatives=[
                _move(indices=[0], sell_first="Vampire", sell_index=1, sell_key="j_vampire"),
                _move(indices=[2, 3], cards=("9♠", "9♦")),
            ],
        )}
        calls, _, n_analyze, _ = self._run(gs, [a_aura])
        self.assertEqual(n_analyze, 1)
        self.assertEqual(calls, [("play", {"cards": [2, 3]})])
        self.assertEqual(botrun.NOT_FOLLOWED, ["blind: use Aura first (BalatroBot's use can't select its card)"])


if __name__ == "__main__":
    unittest.main()
