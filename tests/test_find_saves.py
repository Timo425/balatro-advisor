"""Run from the repository root with python3 -m unittest discover -s tests. The saves are made up:
files holding what `balatro-advisor --json state` would print, so no real save, no built advisor."""

import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from tools import find_saves

HOOK = {"key": "bl_hook", "name": "The Hook"}
KEYS = {"bl_hook", "bl_wall", "j_blueprint", "j_brainstorm", "j_joker", "c_death", "tag_double"}


def state(seed, ante=5, round=13, dollars=10, screen="selecting_hand", jokers=(), blind=None, blinds=(), offer=(), hand=()):
    return {"seed": seed, "ante": ante, "round": round, "dollars": dollars, "screen": screen, "jokers": [{"key": k} for k in jokers],
            "current_blind": blind, "blinds": [{"key": k, "skip_tag": "tag_double"} for k in blinds],
            "shop": {"jokers": [{"key": k} for k in offer]}, "hand": list(hand), "used_jokers": ["j_brainstorm"]}


def read(path):
    try:
        return find_saves.boil_down(json.loads(Path(path).read_text(encoding="utf-8")))
    except ValueError:
        return "could not inflate .jkr"


def terms(*args):
    return [[find_saves.parse_term(t, KEYS) for t in a.split(",")] for a in args]


HOOK_AND_COPY = ("bl_hook", "owned:j_blueprint,owned:j_brainstorm")


class FindSavesTest(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data = self.dir / "data"
        self.enterContext(patch.object(find_saves, "read_state", read))

    def save(self, where, *states):
        """Saves in a folder under the data folder, named in order as botrun names them."""
        d = self.data / where
        d.mkdir(parents=True, exist_ok=True)
        for s in states:
            n = len(list(d.glob("*.jkr")))
            (d / f"a{s['ante']}-r{s['round']}-{n:03d}-{s['screen']}.jkr").write_text(json.dumps(s), encoding="utf-8")

    def log(self, source, *lines):
        f = self.data / source / "runs.jsonl"
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text("\n".join(x if isinstance(x, str) else json.dumps(x) for x in lines), encoding="utf-8")

    def found(self, *args, screens=()):
        return find_saves.search(self.data, terms(*args), screens)

    def test_a_case_only_a_colab_folder_holds(self):
        """One seed seen three times in a Colab folder, whose log has the session's probes: found,
        an LLM's, three states and one seed; the other folders searched and named."""
        self.save("history/OWNER", state("OWNER", jokers=["j_blueprint"], blind={"key": "bl_wall"}))
        # The Hook, but the copy joker only on offer: not in the row
        self.save("bot/shops/B1", state("B1", screen="shop", dollars=7, blinds=["bl_hook"], offer=["j_blueprint"]))
        self.log("bot", dict(strategy="advisor", seed="B1", ante=5, shop_money=[[5, 7]], states="/x/B1"))
        self.save("bot-colab-x/shops/C1", state("C1", screen="shop", dollars=4, blinds=["bl_hook"], jokers=["j_brainstorm"]),
                  *[state("C1", blind=HOOK, jokers=["j_joker", "j_brainstorm"])] * 2)
        self.log("bot-colab-x", "probe-1", dict(strategy="agent", seed="C1", ante=5, shop_money=[[5, 4]], states=r"C:\bot\shops\C1"), "probe-2")
        matches, sources, gaps = self.found(*HOOK_AND_COPY)
        self.assertEqual([(m["source"], m["kind"]) for m in matches], [("bot-colab-x", find_saves.LLM)] * 3)
        self.assertEqual({m["state"]["seed"] for m in matches}, {"C1"})
        self.assertEqual([(s["name"], s["states"], s["runs"]) for s in sources], [("history", 1, 1), ("bot", 1, 1), ("bot-colab-x", 3, 1)])
        self.assertEqual(gaps, ["bot-colab-x: 2 session probes in runs.jsonl, no runs"])

    def test_the_report_counts_states_and_seeds(self):
        self.save("bot-colab-x/shops/C1", *[state("C1", blind=HOOK, jokers=["j_brainstorm"])] * 3)
        out = io.StringIO()
        argv = ["find_saves", *HOOK_AND_COPY, "--data", str(self.data), "--no-cache"]
        with patch.object(sys, "argv", argv), patch.object(find_saves, "ADVISOR", __file__), contextlib.redirect_stdout(out):
            find_saves.main()
        self.assertRegex(out.getvalue(), r"bot-colab-x +unknown +3 +1 +1 +3 states of 1 run\n")
        self.assertIn("unknown: 3 states on 1 seed (C1)", out.getvalue())
        self.assertIn(f"history: no folder {self.data / 'history'}", out.getvalue())
        self.assertIn("bot-colab-x: no runs.jsonl", out.getvalue())

    def test_a_reused_folder_is_the_run_its_saves_bear_out(self):
        self.save("bot/shops/S", state("S", ante=1, screen="shop", dollars=6), state("S", ante=2, screen="shop", dollars=9))
        first = dict(strategy="advisor", seed="S", ante=2, label="bench", shop_money=[[1, 6], [2, 14]], states="/x/S")
        second = dict(first, strategy="agent", label="llm", shop_money=[[1, 6], [2, 9]])
        self.log("bot", first, second)
        matches, _, gaps = self.found("tag_double,hand:0")
        self.assertEqual({m["kind"] for m in matches}, {find_saves.LLM})
        self.assertIn("bot: 1 earlier run's saves replaced in S (bench): not searched", gaps)

    def test_a_folder_no_record_fits_is_unknown(self):
        fits = dict(strategy="advisor", seed="S", ante=2, shop_money=[[2, 9]], states="/x/S")
        saves = [find_saves.boil_down(state("S", ante=2, screen="shop", dollars=9))]
        self.assertEqual(find_saves.whose([fits], saves), (find_saves.BOT, None))
        for change in (dict(seed="T"), dict(ante=1), dict(shop_money=[[2, 9], [2, 9]]), dict(shop_money=[])):
            with self.subTest(**change):
                self.assertEqual(find_saves.whose([{**fits, **change}], saves)[0], find_saves.UNKNOWN)
        self.assertEqual(find_saves.whose([], saves)[0], find_saves.UNKNOWN)
        self.assertEqual(find_saves.whose([fits, dict(fits, strategy="agent")], saves)[0], find_saves.UNKNOWN)
        self.assertEqual(find_saves.whose([fits, dict(fits)], saves), (find_saves.BOT, None))  # a run resumed: two records

    def test_what_cannot_be_searched_is_said(self):
        self.save("history/H", state("H"))
        (self.data / "history/H/1-a5-r13-Shop.jkr").write_text("{cut", encoding="utf-8")
        self.log("bot", dict(strategy="advisor", seed="G", states="/x/G"), dict(strategy="advisor", seed="N"), "{half a li")
        _, sources, gaps = self.found("bl_hook")
        self.assertEqual(sources[0], {"name": "history", "states": 1, "runs": 1})
        text = "\n".join(gaps)
        for said in ("history: 1 unreadable (cut short?): H/1-a5-r13-Shop.jkr", "bot: no folder", "bot: 1 line of runs.jsonl unreadable",
                     "bot: 1 runs recorded, their folder gone", "bot: 1 runs recorded without a folder"):
            self.assertIn(said, text)

    def test_terms_read_as_the_checks_read_them(self):
        """filter.rs's own cases: a key anywhere the state holds it,
        not in the run's history (`used_jokers`); and the places."""
        s = find_saves.boil_down(state("S", jokers=["j_joker"], blind=HOOK, blinds=["bl_small", "bl_hook"], offer=["j_blueprint"], hand=[{"face_down": True}, {}]))
        for yes in ("j_blueprint", "offered:j_blueprint", "owned:j_joker", "playing:bl_hook", "ante:bl_hook", "ante:tag_double", "boss", "face_down", "hand:2"):
            self.assertTrue(find_saves.holds(s, terms(yes)[0][0]), yes)
        for no in ("j_brainstorm", "owned:j_blueprint", "offered:j_joker", "owned:tag_double", "hand:3"):
            self.assertFalse(find_saves.holds(s, terms(no)[0][0]), no)
        small = find_saves.boil_down(state("S", blind={"key": "bl_small"}))
        self.assertFalse(find_saves.holds(small, terms("boss")[0][0]))
        for bad in ("j_blueprnt", "hook", "hand:x", "held:j_joker"):
            with self.subTest(term=bad), self.assertRaises(SystemExit):
                find_saves.parse_term(bad, KEYS)

    def test_copies_for_the_checks(self):
        """A few a seed, over the run; two sources' folders of one name kept apart; never into a checkout."""
        self.save("history/A", *[state("A", ante=a, blind=HOOK, hand=[{}]) for a in range(1, 6)])
        self.save("bot/shops/A", state("A", screen="shop", blinds=["bl_hook"]))
        self.save("bot-colab-x/shops/A", state("A", screen="blind_select", blinds=["bl_hook"]))
        chosen = find_saves.pick(self.found("bl_hook")[0], 2)
        self.assertEqual([(m["source"], m["state"]["ante"]) for m in chosen], [("history", 1), ("history", 5), ("bot", 5), ("bot-colab-x", 5)])
        into = self.dir / "checks"
        blinds, shops = find_saves.copy_for_checks(chosen, into)
        self.assertEqual((len(blinds), len(shops)), (2, 1))
        self.assertEqual(sorted(d.name for d in into.iterdir()), ["player__history__A", "shops.txt", "unknown__bot-colab-x__A", "unknown__bot__A"])
        self.assertEqual((into / "shops.txt").read_text(encoding="utf-8").splitlines(), [str(p) for p in shops])
        for bad in (into, find_saves.REPO / "saves-here"):
            with self.subTest(into=bad), self.assertRaises(SystemExit):
                find_saves.copy_for_checks(chosen, bad)
        self.assertFalse((find_saves.REPO / "saves-here").exists())

    def test_a_save_that_changed_is_read_again(self):
        self.save("history/A", state("A"))
        f = next((self.data / "history/A").glob("*.jkr"))
        cache = self.dir / "cache.json"
        self.assertEqual(find_saves.read_all([f], cache)[str(f)]["dollars"], 10)
        with patch.object(find_saves, "read_state", side_effect=AssertionError("read again")):
            self.assertEqual(find_saves.read_all([f], cache)[str(f)]["dollars"], 10)
        f.write_text(json.dumps(state("A", dollars=123)), encoding="utf-8")
        self.assertEqual(find_saves.read_all([f], cache)[str(f)]["dollars"], 123)


if __name__ == "__main__":
    unittest.main()
