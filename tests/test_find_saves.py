"""Run from the repository root with python3 -m unittest discover -s tests. The saves are made up:
files holding what `balatro-advisor --json state` would print, so no real save, no built advisor."""

import contextlib
import io
import json
import os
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
        # never the real index: a search writes it, and drops the old one
        self.enterContext(patch.object(find_saves, "CACHE", self.dir / "cache/saves.json"))
        self.enterContext(patch.object(find_saves, "OLD_CACHE", self.dir / "old-cache.json"))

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

    def report(self, *args, fixtures="none"):
        """What the tool prints for a search of the made-up data."""
        out = io.StringIO()
        with patch.object(sys, "argv", ["find_saves", *args, "--data", str(self.data), "--no-cache"]), patch.object(find_saves, "ADVISOR", __file__), \
                patch.object(find_saves, "FIXTURES", self.dir / fixtures), contextlib.redirect_stdout(out):
            find_saves.main()
        return out.getvalue()

    def closed(self, *names):
        """Folders and files that can't be opened (by a patch: a test run as root can open anything)."""
        scan, text, ls = os.scandir, Path.read_text, os.listdir

        def shut(real):
            def opened(path, *a, **k):
                if any(Path(path) == self.dir / n for n in names):
                    raise PermissionError(13, "Permission denied", str(path))
                return real(path, *a, **k)
            return opened
        self.enterContext(patch.object(os, "scandir", shut(scan)))
        self.enterContext(patch.object(os, "listdir", shut(ls)))
        self.enterContext(patch.object(Path, "read_text", shut(text)))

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
        self.save("bot-colab-y/shops/C1", *[state("C1", screen="shop", blinds=["bl_hook"], jokers=["j_brainstorm"])] * 4)
        out = io.StringIO(self.report("playing:bl_hook", *HOOK_AND_COPY))
        self.assertRegex(out.getvalue(), r"bot-colab-x +unknown +3 +1 +1 +3 states on 1 run\n")
        self.assertIn("unknown: 3 states on 1 seed (C1)", out.getvalue())
        self.assertIn(f"history: no folder {self.data / 'history'}", out.getvalue())
        self.assertIn("bot-colab-x: no runs.jsonl", out.getvalue())
        # four shops can't hold a blind being played: not "none in 4 states"
        self.assertIn("bot-colab-y (0 of 4 states)", out.getvalue())
        self.assertIn("the bot keeps a moment in a blind only when its analysis failed", out.getvalue())

    def test_a_screen_no_save_has_is_refused(self):
        for name, ok in (("arcana_pack", True), ("tarot_pack", True), ("arcana_packs", False), ("mega_pack", False)):
            argv = ["find_saves", "tag_double", "--screen", name, "--data", str(self.data), "--no-cache"]
            self.save("history/A", state("A", screen="tarot_pack", blinds=["bl_hook"])) if ok else None
            with self.subTest(screen=name), patch.object(sys, "argv", argv), patch.object(find_saves, "ADVISOR", __file__), \
                    patch.object(find_saves, "FIXTURES", self.dir / "none"), contextlib.redirect_stdout(io.StringIO()) as out, contextlib.redirect_stderr(io.StringIO()):
                if ok:
                    find_saves.main()
                    self.assertIn("tarot_pack", out.getvalue())
                else:
                    self.assertRaises(SystemExit, find_saves.main)

    def test_a_case_only_a_fixture_holds(self):
        fixtures = self.dir / "fixtures"
        fixtures.mkdir()
        (fixtures / "hook.json").write_text(json.dumps({"note": "", "state": state("F", blind=HOOK, jokers=["j_blueprint"])}), encoding="utf-8")
        self.save("history/A", state("A"))
        (fixtures / "cut.json").write_text('{"state": {', encoding="utf-8")
        matches, _, gaps = find_saves.search(self.data, terms(*HOOK_AND_COPY), fixtures=fixtures)
        self.assertIn("fixtures: 1 unreadable: cut.json (not a fixture, or cut short)", gaps)
        self.assertEqual([(m["kind"], m["run"]) for m in matches], [(find_saves.FIXTURE, "hook")])

    def test_a_reused_folder_is_the_run_its_saves_bear_out(self):
        self.save("bot/shops/S", state("S", ante=1, round=1, screen="shop", dollars=6, blinds=["bl_wall"]), state("S", ante=2, round=4, screen="shop", dollars=9))
        first = dict(strategy="advisor", seed="S", ante=2, label="bench", shop_money=[[1, 6], [2, 14]], states="/x/S")
        second = dict(first, strategy="agent", label="llm", shop_money=[[1, 6], [2, 9]])
        self.log("bot", first, second)
        matches, sources, _ = self.found("tag_double")
        self.assertEqual({m["kind"] for m in matches}, {find_saves.LLM})
        self.assertEqual(sources[1]["unsure"], {"S": ["1 other record named it (bench), not borne out by the saves there now: what that run saved can be gone"]})

    def whose(self, records, *shops, unreadable=()):
        """`whose` on a folder of shops, each (ante, round, money): (each save's kind, the reasons and doubts as one text, the records not its run's)"""
        saves = [(f"a{a}-r{r}-{n:03d}-shop.jkr", find_saves.boil_down(state("S", ante=a, round=r, dollars=d, screen="shop"))) for n, (a, r, d) in enumerate(shops)]
        kinds, doubts, others = find_saves.whose(records, saves, unreadable)
        self.assertEqual(len(kinds), len(saves))
        self.assertTrue(all(why for kind, why in kinds if kind == find_saves.UNKNOWN))
        return [k for k, _ in kinds], "\n".join([w for _, w in kinds if w] + doubts), others

    def test_a_folder_no_record_fits_is_unknown(self):
        fits = dict(strategy="advisor", seed="S", ante=2, shop_money=[[2, 9]], states="/x/S")
        shop, unknown = (2, 4, 9), [find_saves.UNKNOWN]
        self.assertEqual(self.whose([fits], shop, (2, 4, 3)), ([find_saves.BOT] * 2, "", []))  # (one shop, after a buy)
        for change in (dict(seed="T"), dict(ante=1), dict(shop_money=[[2, 9], [2, 9]]), dict(shop_money=[[2, 3]]), dict(shop_money=[])):
            with self.subTest(**change):  # a stale record alone
                self.assertEqual(self.whose([{**fits, **change}], shop)[0], unknown)
        self.assertEqual(self.whose([], shop)[0], unknown)
        # a shop the record doesn't log: a later run, unlogged, in a folder that had its name
        self.assertEqual(self.whose([fits], shop, (2, 5, 12))[0], unknown * 2)

    def test_records_alike_are_told_apart_by_nothing(self):
        """Two runs of a seed can log the same money: said, and never which came last"""
        bot = dict(strategy="advisor", seed="S", ante=2, label="bench", shop_money=[[2, 9]], states="/x/S")
        llm = dict(bot, strategy="agent", label="llm")
        for records in ([bot, llm], [llm, bot], [bot, llm, bot]):
            kinds, why, others = self.whose(records, (2, 4, 9))
            self.assertEqual((kinds, others), ([find_saves.UNKNOWN], []))
            self.assertIn("both an advisor and an LLM run's record fit", why)
        for records, kind in (([bot, dict(bot, label="again")], find_saves.BOT), ([llm, dict(llm, label="again")], find_saves.LLM)):
            kinds, why, _ = self.whose(records, (2, 4, 9))
            self.assertEqual(kinds, [kind])
            self.assertRegex(why, r"2 records fit it \(\w+, again\): which run's it is isn't known")

    def test_saves_missing_or_unreadable_leave_doubt(self):
        fits = dict(strategy="advisor", seed="S", ante=2, shop_money=[[2, 9]], states="/x/S")
        cut = ("a2-r5-001-shop.jkr",)
        for shops, kind in ([(2, 4, 9)], find_saves.BOT), ([(2, 5, 12)], find_saves.UNKNOWN):
            kinds, why, _ = self.whose([fits], *shops, unreadable=cut)
            self.assertEqual(kinds, [kind])
            self.assertIn("1 save of it unreadable (a2-r5-001-shop.jkr), so not compared", why)
            self.assertNotIn("missing", why)
        s = find_saves.boil_down(state("S", ante=2, round=4, dollars=9, screen="shop"))
        self.assertIn("2 saves missing from its numbering", find_saves.whose([fits], [("a2-r4-000-shop.jkr", s), ("a2-r4-003-shop.jkr", s)])[1])
        self.assertEqual(find_saves.whose([fits], [], cut)[0], [])

    def test_a_run_that_ended_before_a_shop(self):
        saves = [("a1-r0-000-blind.jkr", find_saves.boil_down(state("S", ante=1, round=0, screen="blind_select")))]
        kinds, doubts, _ = find_saves.whose([dict(strategy="advisor", seed="S", ante=1, shop_money=[])], saves)
        self.assertEqual((kinds, doubts), ([(find_saves.BOT, None)], ["no shop to compare in a part of it: only the seed and the ante fit"]))

    def test_a_voucher_lowering_the_ante_is_one_shop(self):
        """Hieroglyph and Petroglyph, bought in the shop: the same round, an ante lower"""
        record = dict(strategy="advisor", seed="S", ante=3, shop_money=[[3, 20], [2, 11]])
        self.assertEqual(self.whose([record], (3, 6, 20), (2, 6, 10), (2, 7, 11)), ([find_saves.BOT] * 3, "", []))

    def test_a_resumed_run_is_one_run(self):
        """botrun's --resume: the crashed run's record, then one that logs from the save it went on from"""
        bot, llm, unknown = find_saves.BOT, find_saves.LLM, find_saves.UNKNOWN
        shops = [(1, 1, 6), (2, 4, 9), (2, 4, 9), (3, 7, 5)]
        crashed = dict(strategy="agent", seed="S", ante=2, label="crashed", shop_money=[[1, 6], [2, 9]], states="/x/S")
        resumed = dict(crashed, ante=3, label="resumed", shop_money=[[2, 9], [3, 5]], resumed_from="/x/S/a2-r4-001-shop.jkr")
        self.assertEqual(self.whose([crashed, resumed], *shops), ([llm] * 4, "", []))
        # twice
        again = dict(crashed, ante=4, label="again", shop_money=[[3, 5], [4, 8]], resumed_from=r"C:\x\S\a3-r7-003-shop.jkr", states=r"C:\x\S")
        self.assertEqual(self.whose([crashed, resumed, again], *shops, (4, 10, 8)), ([llm] * 5, "", []))
        # the saves before it, with no record of who played them, or one of another player's
        kinds, why, _ = self.whose([resumed], *shops)
        self.assertEqual(kinds, [unknown] * 2 + [llm] * 2)
        self.assertIn("saved up to a2-r4-001-shop.jkr", why)
        kinds, why, _ = self.whose([dict(crashed, strategy="advisor"), resumed], *shops)
        self.assertEqual(kinds, [unknown] * 2 + [llm] * 2)
        self.assertIn("an advisor bot's, but an LLM run went on from them", why)
        old = dict(crashed, strategy="advisor", shop_money=[[1, 6], [2, 14]])
        self.assertEqual(self.whose([old, resumed], *shops)[::2], ([unknown] * 2 + [llm] * 2, [old]))

    def test_a_resume_that_doesnt_fit(self):
        unknown = [find_saves.UNKNOWN]
        crashed = dict(strategy="agent", seed="S", ante=2, label="crashed", shop_money=[[1, 6], [2, 9]], states="/x/S")
        resumed = dict(crashed, ante=3, label="resumed", shop_money=[[2, 9], [3, 5]], resumed_from="/x/S/a2-r4-001-shop.jkr")
        shops = [(1, 1, 6), (2, 4, 9), (2, 4, 9)]
        # the saves after it are another's, or aren't there: the crashed record alone would fit the second
        self.assertEqual(self.whose([crashed, resumed], *shops, (3, 7, 50))[0], unknown * 4)
        self.assertEqual(self.whose([crashed], *shops[:2])[0], [find_saves.LLM] * 2)
        self.assertEqual(self.whose([crashed, resumed], *shops[:2])[0], unknown * 2)
        # the very save it went on from is gone: one like it (the same shop) isn't it
        kinds, why, _ = self.whose([crashed, dict(resumed, resumed_from="/x/S/a2-r4-009-shop.jkr")], *shops, (3, 7, 5))
        self.assertEqual(kinds, unknown * 4)
        self.assertIn("(a2-r4-009-shop.jkr) isn't among those read", why)
        self.assertEqual(self.whose([dict(resumed, resumed_from="/x/T/a2-r4-001-shop.jkr")], *shops, (3, 7, 5))[0], unknown * 4)
        # nor can a run go on from before the last one's start
        back = dict(resumed, resumed_from="/x/S/a1-r1-000-shop.jkr")
        self.assertIn("a save before the last run's start", find_saves.explain([resumed, back], [("a1-r1-000-shop.jkr", {}), ("a2-r4-001-shop.jkr", {})])[0])
        # a resume logged before the run that fits was another run's in this folder
        bot = dict(crashed, strategy="advisor", label="bench")
        for earlier in (resumed, dict(resumed, resumed_from="/x/S/a5-r9-050-shop.jkr")):
            self.assertEqual(self.whose([earlier, bot], *shops[:2]), ([find_saves.BOT] * 2, "", [earlier]))

    def test_a_game_that_went_away_entering_a_shop(self):
        """botrun logs a shop before its first save: the crashed record's last shop has none"""
        saves = [(n, find_saves.boil_down(state("S", ante=a, round=r, dollars=d, screen=s))) for n, a, r, d, s in
                 (("a1-r1-000-shop.jkr", 1, 1, 6, "shop"), ("a1-r1-001-blind.jkr", 1, 1, 2, "blind_select"), ("a2-r2-002-shop.jkr", 2, 2, 9, "shop"))]
        crashed = dict(strategy="agent", seed="S", ante=2, ended="game crashed", shop_money=[[1, 6], [2, 9]], states="/x/S")
        resumed = dict(crashed, ended="game over", shop_money=[[2, 9]], resumed_from="/x/S/a1-r1-001-blind.jkr")
        self.assertEqual([k for k, _ in find_saves.whose([crashed, resumed], saves)[0]], [find_saves.LLM] * 3)
        for other in (dict(crashed, ended="game over"), dict(crashed, shop_money=[[1, 6], [2, 9], [2, 12]]), dict(crashed, shop_money=[[1, 7], [2, 9]])):
            self.assertEqual([k for k, _ in find_saves.whose([other, resumed], saves)[0]], [find_saves.UNKNOWN] * 2 + [find_saves.LLM])
        # the last shop can have no save only if the run ended there: a blind select after it says it didn't
        for screen, kind in (("blind_select", find_saves.UNKNOWN), ("selecting_hand", find_saves.LLM)):
            after = (f"a2-r2-002-{screen}.jkr", find_saves.boil_down(state("S", ante=2, round=2, screen=screen)))
            self.assertEqual({k for k, _ in find_saves.whose([crashed], saves[:2] + [after])[0]}, {kind})

    def test_what_cannot_be_searched_is_said(self):
        self.save("history/H", state("H"))
        (self.data / "history/H/1-a5-r13-Shop.jkr").write_text("{cut", encoding="utf-8")
        self.log("bot", dict(strategy="advisor", seed="G", states="/x/G"), dict(strategy="advisor", seed="N"), "{half a li")
        _, sources, gaps = self.found("bl_hook")
        self.assertEqual({k: sources[0][k] for k in ("name", "states", "runs", "could", "unread")}, {"name": "history", "states": 1, "runs": 1, "could": 1, "unread": 1})
        text = "\n".join(gaps)
        for said in ("history: 1 save unreadable: H/1-a5-r13-Shop.jkr (could not inflate .jkr)", "bot: no folder", "bot: 1 line of runs.jsonl unreadable",
                     "bot: 1 run recorded, their saves gone", "bot: 1 run recorded without a folder"):
            self.assertIn(said, text)

    def test_what_cannot_be_opened_is_said(self):
        """A folder, a log or a save that can't be read, whether or not anything else matches"""
        self.save("history/H", state("H", jokers=["j_joker"]))
        self.save("history/SHUT", state("SHUT"))
        self.save("bot-a/shops/A", state("A", screen="shop"))
        self.log("bot-a", dict(strategy="advisor", seed="A", ante=5, shop_money=[[5, 10]], states="/x/A"))
        self.save("bot-b/shops/B", state("B", screen="shop"))
        self.log("bot-b", dict(strategy="advisor", seed="B", ante=5, shop_money=[[5, 10]], states="/x/B"), dict(strategy="advisor", seed="GONE", states="/x/GONE"))
        (self.data / "history/H/9-gone.jkr").symlink_to(self.dir / "nowhere")
        (self.data / "bot-c").symlink_to(self.dir / "nowhere")
        (self.dir / "fixtures").mkdir()
        for n in ("ok", "shut"):
            (self.dir / f"fixtures/{n}.json").write_text(json.dumps({"state": state("F")}), encoding="utf-8")
        self.closed("data/history/SHUT", "data/bot-a/runs.jsonl", "data/bot-b/shops", "fixtures/shut.json")
        for term in ("j_joker", "bl_hook"):
            with self.subTest(term=term):
                text = self.report(term, fixtures="fixtures")
                for said in ("history: 1 folder not searched: SHUT (permission denied)", "history: 1 save unreadable: H/9-gone.jkr (no such file or directory)",
                             "bot-a: runs.jsonl unreadable (permission denied), so whose runs these are isn't known", f"bot-b: {self.data / 'bot-b/shops'} not searched, permission denied",
                             "bot-c: not searched, no such file or directory", "fixtures: 1 unreadable: shut.json (permission denied)", "nothing read in: bot, bot-b"):
                    self.assertIn(said, text)
        self.assertIn("none found in what was read (not all of history, bot, bot-a, bot-b, fixtures could be)", text)
        # what can still be read is
        self.assertRegex(self.report("j_joker", fixtures="fixtures"), r"history +player +1 +1 +1 +1 state, 2 unreadable on 1 run\n")
        self.closed("data")
        self.assertIn(f"{self.data}: not searched, permission denied", self.found("j_joker")[2])

    def test_saves_kept_outside_the_folders_searched_are_named(self):
        """The Mouth with a Blueprint and a Brainstorm, only in a bot test's `capture/`: not read, and said"""
        mouth = state("M", blind={"key": "bl_mouth"}, jokers=["j_blueprint", "j_brainstorm"], hand=[{}])
        self.save("bot-joker-order-test/shops/M", state("M", screen="shop"))
        self.save("bot-joker-order-test/shops/M/inputs", mouth)
        self.save("bot-joker-order-test/capture", mouth, mouth)
        self.save("bot-joker-order-test/inputs/x", mouth)
        self.save("timing-states/M", mouth)
        for transient in ("bot/state.jkr", "history/state.jkr"):
            (self.data / transient).parent.mkdir(parents=True, exist_ok=True)
            (self.data / transient).write_text(json.dumps(mouth), encoding="utf-8")
        with patch.dict(find_saves.__dict__, game_keys=lambda: KEYS | {"bl_mouth"}):
            text = self.report("playing:bl_mouth", "owned:j_blueprint", "owned:j_brainstorm")
        self.assertIn("none found in what was read", text)
        self.assertIn("saves outside the folders searched, not read: bot-joker-order-test/capture/ (2 saves); bot-joker-order-test/inputs/ (1 save); "
                      "bot-joker-order-test/shops/ (1 save); bot/state.jkr; history/ (1 save); timing-states/ (1 save)", text)
        self.assertIn(f"searched, under {self.data}: bot-joker-order-test/shops\n", text)

    def test_folders_nobody_searches_that_cannot_be_opened(self):
        """In the data folder and the fixtures repo: closed, or a link that isn't followed"""
        self.save("bot/shops/S", state("S", screen="shop"))
        self.log("bot", dict(strategy="advisor", seed="S", ante=5, shop_money=[[5, 10]], states="/x/S"), dict(strategy="advisor", seed="T", states="/x/T"))
        self.save("bot/shops/T", state("T", screen="shop"))
        self.save("bot/capture", state("S"))
        self.save("../fixtures/bot-cloud/run/shops/S", state("S"))
        self.save("../fixtures/kept/shops/S", state("S"))
        (self.dir / "fixtures/ok.json").write_text(json.dumps({"state": state("F")}), encoding="utf-8")
        for link in ("data/bot/linked", "data/bot/shops/S/linked", "fixtures/linked"):
            (self.dir / link).symlink_to(self.data / "bot/capture", target_is_directory=True)
        self.closed("data/bot/capture", "data/bot/shops/T", "fixtures/bot-cloud")
        text = self.report("bl_hook", fixtures="fixtures")
        for said in ("bot: 2 folders not searched: S/linked (a link to a folder, not followed), T (permission denied)",
                     "outside those searched that weren't opened, so what they keep isn't known: bot/linked (a link to a folder, not followed), bot/capture (permission denied)",
                     "saves in the fixtures repo that are no fixtures, not read: kept/ (1 save)", "bot-cloud (permission denied)", "linked (a link to a folder, not followed)"):
            self.assertIn(said, text)
        # T's record isn't one whose saves are gone: its folder is shut
        self.assertNotIn("their saves gone", text)

    def test_links_that_lead_nowhere_stop_nothing(self):
        self.save("bot/shops/S", state("S", jokers=["j_joker"]))
        (self.data / "bot/shops/S/loop").symlink_to(self.data / "bot/shops/S/loop")
        self.log("bot", dict(strategy="advisor", seed="loop", states="/x/loop"))
        # a bot folder that is itself a link: searched, and its other saves named
        self.save("../else/shops/X", state("X", jokers=["j_joker"]))
        self.save("../else/capture", state("X"))
        (self.data / "bot-x").symlink_to(self.dir / "else", target_is_directory=True)
        # a fixtures repo with no fixture in it
        self.save("../fixtures/bot-cloud/run", state("S"))
        text = self.report("j_joker", fixtures="fixtures")
        for said in ("bot: 1 folder not searched: S/loop (too many levels of symbolic links)", "bot: 1 run recorded, their saves gone", "bot-x/shops/X/",
                     "not read: bot-x/capture/ (1 save)", "fixtures: none in", "no fixtures, not read: bot-cloud/run/ (1 save)"):
            self.assertIn(said, text)
        self.assertNotIn("bot-x (a link", text)

    def test_doubts_are_said_without_a_match(self):
        self.save("bot/shops/S", state("S", ante=2, screen="shop", dollars=9))
        self.save("bot/shops/T", state("T", ante=2, screen="shop", dollars=9))
        record = dict(strategy="advisor", seed="S", ante=2, label="bench", shop_money=[[2, 9]], states="/x/S")
        self.log("bot", record, dict(record, strategy="agent", label="llm"), dict(record, seed="T", states="/x/T"), dict(record, seed="T", label="stale", shop_money=[[2, 4]], states="/x/T"))
        text = self.report("bl_hook")
        for said in ("none found in what was read", "bot: S: both an advisor and an LLM run's record fit them",
                     "bot: T: 1 other record named it (stale), not borne out", "is inferred from the run record naming it"):
            self.assertIn(said, text)
        self.save("bot/shops/S", state("S", ante=2, screen="shop", dollars=4, blinds=["bl_hook"]))
        self.assertIn("bot: S*: both an advisor", self.report("bl_hook"))

    def test_the_blind_played_and_the_blind_named_after(self):
        """`playing:` is a hand of the blind; a bare term reads the key a cash-out keeps, as the checks do"""
        self.save("history/A", state("A", blind=HOOK, hand=[{}]), state("A", screen="round_eval", blind=HOOK), state("A", screen="blind_select", blind=HOOK), state("A", screen="shop"))
        for term, n, could in (("playing:bl_hook", 1, 1), ("boss", 3, 3), ("bl_hook", 3, 4)):
            matches, sources, _ = self.found(term)
            self.assertEqual((len(matches), sources[0]["could"]), (n, could), term)
        self.assertIn("(2 of the matches, at a cash-out or blind select, still name the blind just played", self.report("boss"))
        self.assertNotIn("still name the blind", self.report("playing:bl_hook"))

    def test_the_bots_few_hands_are_explained(self):
        self.save("bot/shops/A", state("A", screen="blind_select", blinds=["bl_hook"]))
        for args in (("bl_hook", "--screen", "selecting_hand"), ("playing:bl_hook",), ("face_down",), ("hand:5",)):
            self.assertIn("the bot keeps a moment in a blind only when its analysis failed", self.report(*args), args)
        self.assertNotIn("its analysis failed", self.report("bl_hook"))
        self.assertIn("the tags a shop already applied", self.report("bl_hook"))

    def test_the_states_that_could_hold_an_offer(self):
        shop = find_saves.boil_down(state("S", screen="shop", offer=["j_joker"]))
        behind = find_saves.boil_down(state("S", screen="tarot_pack", offer=["j_joker"]))
        tag_pack = find_saves.boil_down({**state("S", screen="tarot_pack"), "shop": None})
        blind = find_saves.boil_down({**state("S", blind=HOOK), "shop": None})
        for term, want in (("offered:j_joker", [1, 1, 1, 0]), ("offered:p_arcana", [1, 1, 0, 0]), ("p_arcana", [1, 1, 0, 0]), ("offered:v_telescope", [1, 1, 0, 0]),
                           ("v_telescope", [1, 1, 1, 1]), ("j_joker", [1, 1, 1, 1]), ("owned:p_arcana", [0] * 4), ("offered:tag_double", [0] * 4), ("ante:bl_hook", [1] * 4)):
            t = find_saves.parse_term(term, KEYS | {"p_arcana", "v_telescope"})
            self.assertEqual([find_saves.could_hold(s, t) for s in (shop, behind, tag_pack, blind)], [bool(x) for x in want], term)

    def test_terms_read_as_the_checks_read_them(self):
        """filter.rs's own cases: a key anywhere the state holds it,
        not in the run's history (`used_jokers`); and the places."""
        s = find_saves.boil_down(state("S", jokers=["j_joker"], blind=HOOK, blinds=["bl_small", "bl_hook"], offer=["j_blueprint"], hand=[{"face_down": True}, {}]))
        for yes in ("j_blueprint", "offered:j_blueprint", "owned:j_joker", "playing:bl_hook", "ante:bl_hook", "ante:tag_double", "boss", "face_down", "hand:2"):
            self.assertTrue(find_saves.holds(s, terms(yes)[0][0]), yes)
        for no in ("j_brainstorm", "owned:j_blueprint", "offered:j_joker", "owned:tag_double", "hand:3"):
            self.assertFalse(find_saves.holds(s, terms(no)[0][0]), no)
        # what could hold each: a pack's hand is a hand, its cards face down under X-ray Vision
        pack = find_saves.boil_down(state("S", screen="tarot_pack", hand=[{}] * 8))
        self.assertEqual([find_saves.could_hold(pack, terms(x)[0][0]) for x in ("hand:9", "face_down", "boss", "playing:bl_hook", "j_joker")], [True, True, False, False, True])
        self.assertTrue(all(find_saves.could_hold(s, terms(x)[0][0]) for x in ("hand:9", "face_down", "boss", "playing:bl_wall")))
        small = find_saves.boil_down(state("S", blind={"key": "bl_small"}))
        self.assertFalse(find_saves.holds(small, terms("boss")[0][0]))
        for bad in ("j_blueprnt", "hook", "hand:x", "hand:0", "held:j_joker"):
            with self.subTest(term=bad), self.assertRaises(SystemExit):
                find_saves.parse_term(bad, KEYS)

    def test_copies_for_the_checks(self):
        """A few a seed for each check, over the run; two sources' folders of one name kept apart;
        never into a checkout."""
        self.save("history/A", *[state("A", ante=a, blind=HOOK, hand=[{}]) for a in range(1, 6)], *[state("A", ante=a, screen="shop", blinds=["bl_hook"]) for a in range(1, 6)])
        self.save("bot/shops/A", state("A", screen="shop", blinds=["bl_hook"]))
        self.save("bot-colab-x/shops/A", state("A", screen="blind_select", blinds=["bl_hook"]))
        chosen = find_saves.pick(self.found("bl_hook")[0], 2)
        self.assertEqual([(m["source"], m["state"]["screen"], m["state"]["ante"]) for m in chosen],
                         [("history", "selecting_hand", 1), ("history", "selecting_hand", 5), ("history", "shop", 1), ("history", "shop", 5), ("bot", "shop", 5), ("bot-colab-x", "blind_select", 5)])
        into = self.dir / "for the checks"
        out = io.StringIO()
        argv = ["find_saves", "bl_hook", "--copy-to", str(into), "--data", str(self.data), "--no-cache"]
        with patch.object(sys, "argv", argv), patch.object(find_saves, "ADVISOR", __file__), patch.object(find_saves, "FIXTURES", self.dir / "none"), contextlib.redirect_stdout(out):
            find_saves.main()
        # the blind select, which neither check runs, stays out
        self.assertEqual(sorted(d.name for d in into.iterdir()), ["player__history__A", "shops.txt", "unknown__bot__A"])
        self.assertEqual(len(list(into.glob("player*/*.jkr"))), 4)
        listed = (into / "shops.txt").read_text(encoding="utf-8").splitlines()
        self.assertEqual((len(listed), all(Path(p).is_file() for p in listed)), (3, True))
        self.assertIn(f"BAV_HISTORY='{into.resolve()}' BAV_SAMPLE=0", out.getvalue())
        # (a checkout of its own: this repo's tests can run from an archive, which has no .git)
        checkout = self.dir / "checkout"
        (checkout / ".git").mkdir(parents=True)
        for bad in (into, checkout / "saves-here", checkout / "deep/saves-here"):
            with self.subTest(into=bad), self.assertRaises(SystemExit):
                find_saves.copy_for_checks(chosen, bad)
        self.assertEqual([d.name for d in checkout.iterdir()], [".git"])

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
