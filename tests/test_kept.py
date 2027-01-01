"""tools/kept.py on made-up runs in a throwaway repo: what it gives, and what it must refuse."""

import contextlib
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import unittest
from unittest import mock

from tools import kept

LIB = "crates/core/src/lib.rs"
NOW = 4_000_000_000  # the first run's start, far ahead of when the test's own files are made; what a run reads is written before it


class KeptTest(unittest.TestCase):
    def setUp(self):
        self.t = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.repo, self.history, self.exe = (self.t / d for d in ("repo", "history", "Balatro.exe"))
        self.fx = self.repo / "tests/fixtures/private"
        self.enterContext(mock.patch.dict(os.environ, {"TMPDIR": str(self.t), "TMP": str(self.t), "BAV_HISTORY": str(self.history),
                                                       "BALATRO_EXE": str(self.exe)}))
        os.environ.pop("BAV_ONLY", None)
        self.enterContext(mock.patch.object(kept, "rustc", return_value=None))
        self.enterContext(mock.patch.multiple(kept, REPO=self.repo, FIXTURES=self.fx, KEPT=self.fx / "kept", KEEP_DAYS=10**6))
        self.machine = self.enterContext(mock.patch.object(kept, "machine", return_value="linux-x86_64-rust-1"))
        self.when, self.n = NOW, 0
        self.write(self.repo / ".gitignore", "tests/fixtures/private")
        for f in (LIB, "data/game.json", *kept.CARGO, *(k[1] for k in kept.KINDS.values())):
            self.write(self.repo / f, "first")
        self.write(self.exe, "game 1")
        self.git("init", "-q")
        self.commit()
        for n in "ab":
            self.fixture(n, n)
        self.write(self.history / "S/1-Shop.jkr", "save 1")
        self.write(self.history / "S/2-SelectingHand.jkr", "save 2")

    def write(self, path, text, when=None):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
        os.utime(path, (when or self.when - 50,) * 2)

    def git(self, *args):
        subprocess.run(["git", "-C", str(self.repo), "-c", "user.name=t", "-c", "user.email=t@example.org", *args], check=True, capture_output=True)

    def commit(self):
        self.git("add", "-A")
        self.git("commit", "-qm", "x")

    def fixture(self, name, state, note="", when=None):
        self.write(self.fx / f"{name}.json", json.dumps({"note": note, "state": {"x": state}}), when)

    def run_check(self, out, check="snapshot", items="ab", end="done", settings="", text="out", resumed=False):
        """A check's run as stamp.rs logs it, and what it writes"""
        self.n += 1
        self.when += 100
        crate, out = self.repo / "crates/core", self.t / out
        with open(self.t / "balatro-advisor-checks.tsv", "a") as f:
            f.write(f"{self.when}\tstart\t{self.n}\t{check}\t{out}\t{kept.tree_hash(str(crate))}\t{crate}\tc\tclean\tBAV_SOURCE=x {settings}\t{kept.KINDS['snapshot'][1]}\n")
            f.write(f"{self.when}\tresumed\t{self.n}\t1\n" if resumed else "")
            f.writelines(f"{self.when}\titem\t{self.n}\t{i}\t1.0\n" for i in items)
            if end:
                f.write(f"{self.when + 1}\tend\t{self.n}\t{end}\n")
        for i in items:
            self.write(out / f"{i}.json", json.dumps({text: i, "desc": "X4 Mult" if self.exe.exists() else ""}), self.when + 1)
        return out

    def said(self, f):
        """What a file given back says: a snapshot's text and fixture, or a picks.tsv as it is"""
        return " ".join(next(iter(json.loads(f.read_text()).items()))) if f.suffix == ".json" else f.read_text()

    def shop_run(self, out, states, settings="", **how):
        folder = self.run_check(out, "shop_picks", "", settings=f"BAV_HISTORY={self.history} {settings}", **how)
        self.write(folder / "picks.tsv", "".join(f"{s}\t1\tleave\tpick of {s}\t\n" for s in states), self.when + 1)
        return folder

    def call(self, f, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            try:
                code = f(*args)
            except SystemExit as e:
                return "refused", str(e)
        return code, out.getvalue()

    def keep(self, folder):
        return self.call(kept.keep, folder)

    def get(self, commit="HEAD", kind="snapshot", wanted=None):
        shutil.rmtree(self.t / "got", ignore_errors=True)
        code, said = self.call(kept.get, commit, kind, self.t / "got", wanted)
        return code, said, {f.name: self.said(f) for f in (self.t / "got").glob("*")}

    def test_a_finished_run_comes_back_whole_and_is_kept_once(self):
        o = self.run_check("o")
        self.assertIn("2 kept", self.keep(o)[1])
        self.assertIn("kept already", self.keep(o)[1])
        self.assertEqual(self.get()[::2], (0, {"a.json": "out a", "b.json": "out b"}))

    def test_what_a_fixture_holds_decides(self):
        self.keep(self.run_check("o"))
        self.fixture("a", "a", note="another")
        self.assertEqual(self.get()[0], 0)
        self.fixture("a", "changed")
        self.fixture("c", "c")
        code, said, files = self.get()
        self.assertEqual((code, list(files)), (1, ["b.json"]))
        self.assertIn("BAV_ONLY=a,c", said)

    def test_only_the_same_code_is_given(self):
        self.keep(self.run_check("o"))
        self.write(self.repo / "README", "docs")
        self.commit()
        self.assertEqual(self.get()[0], 0)
        for f in (LIB, "data/game.json", *kept.CARGO, kept.KINDS["snapshot"][1]):
            with self.subTest(f):
                self.write(self.repo / f, "other " + f)
                self.commit()
                self.assertEqual(self.get()[::2], (1, {}))
                self.git("revert", "--no-edit", "HEAD")
                self.assertEqual(self.get()[0], 0)

    def test_code_that_moved_on_or_isnt_committed_is_refused(self):
        o = self.run_check("o")
        self.write(self.repo / LIB, "second, longer")
        self.assertIn("other code", self.keep(o)[1])
        o = self.run_check("o2")
        self.assertIn("uncommitted", self.keep(o)[1])
        self.commit()
        self.assertIn("2 kept", self.keep(o)[1])

    def test_a_file_written_after_the_run_is_refused(self):
        for f in (*kept.CARGO, kept.KINDS["snapshot"][1]):
            with self.subTest(f):
                o = self.run_check("o" + f.replace("/", ""))
                self.write(self.repo / f, "later " + f, self.when + 5)
                self.commit()
                self.assertIn(f, self.keep(o)[1])
                os.utime(self.repo / f, (NOW, NOW))
        o = self.run_check("game")
        self.write(self.exe, "game 2", self.when + 5)
        self.assertIn("newer than the run", self.keep(o)[1])

    def test_runs_that_dont_answer_as_a_plain_one_are_refused(self):
        for s in ("BAV_SEED=7", "BAV_SNAPSHOT_DEADLINE=9", "BAV_SOMETHING_NEW=1"):
            self.assertIn("changes the answers", self.keep(self.run_check(s[:8] + s[-3:], settings=s))[1])
        for end in (None, "failed"):
            self.assertIn("didn't finish", self.keep(self.run_check(f"e{end}", end=end))[1])

    def test_parts_of_other_runs_in_the_folder_stay_out(self):
        self.run_check("o", items="a")
        self.write(self.repo / LIB, "second, longer")
        self.commit()
        o = self.run_check("o", items="b")
        self.assertIn("left out", self.keep(o)[1])
        self.assertEqual(list(self.get()[2]), ["b.json"])
        self.run_check("s", items="a", settings="BAV_SEED=3")
        self.assertIn("kept already", self.keep(self.run_check("s", items="b"))[1])
        self.assertEqual(list(self.get()[2]), ["b.json"])

    def test_each_part_answers_for_what_it_ran_on(self):
        for f in (*kept.CARGO, kept.KINDS["snapshot"][1], "exe"):
            with self.subTest(f):
                o = "p" + f.replace("/", "")
                self.run_check(o, items="a")
                self.write(self.exe if f == "exe" else self.repo / f, f"since {f}")
                self.git("commit", "--allow-empty", "-qam", "x")
                # written between the two parts
                path = self.exe if f == "exe" else self.repo / f
                os.utime(path, (self.when + 50,) * 2)
                self.run_check(o, items="b")
                self.assertIn("1 kept", self.keep(self.t / o)[1])
                self.assertEqual(list(self.get()[2]), ["b.json"])

    def test_an_output_changed_since_stays_out(self):
        o = self.run_check("o")
        self.write(o / "a.json", '{"edited": "a", "desc": "x"}', self.when + 60)
        self.keep(o)
        self.assertEqual(list(self.get()[2]), ["b.json"])
        o = self.run_check("o2", items="ab")
        self.write(o / "a.json", '{"older": "a", "desc": "x"}', self.when - 60)
        shutil.rmtree(self.fx / "kept")
        self.keep(o)
        self.assertEqual(list(self.get()[2]), ["b.json"])

    def test_a_game_the_run_didnt_see_isnt_claimed(self):
        self.exe.unlink()
        o = self.run_check("o")
        self.write(self.exe, "game 1", NOW - 10**6)  # installed since, with an old file time
        self.assertEqual(self.keep(o)[0], "refused")
        with mock.patch.dict(os.environ, {"BALATRO_EXE": ""}):  # as describe.rs: no game
            self.assertIn("2 kept", self.keep(o)[1])

    def test_a_killed_runs_items_count_once_carried_on(self):
        self.run_check("o", items="a", end=None)
        self.assertIn("2 kept", self.keep(self.run_check("o", items="b"))[1])

    def test_a_fixture_written_since_is_named(self):
        o = self.run_check("o")
        self.fixture("a", "a", when=self.when + 5)
        said = self.keep(o)[1]
        self.assertIn("left out", said)
        self.assertIn("1 kept", said)

    def test_another_machine_or_game_is_named_and_not_given(self):
        self.keep(self.run_check("o"))
        self.write(self.exe, "game 2")
        code, said, files = self.get()
        self.assertEqual((code, files), (1, {}))
        self.assertIn("another game", said)
        self.exe.unlink()
        self.assertIn("here none", self.get()[1])
        self.write(self.exe, "game 1")
        self.assertEqual(self.get()[0], 0)
        self.machine.return_value = "windows-amd64-rust-1"
        self.assertIn("another machine", self.get()[1])

    def test_each_game_and_machine_has_its_own(self):
        self.keep(self.run_check("o"))
        self.exe.unlink()
        self.assertIn("2 kept", self.keep(self.run_check("o2", text="no game"))[1])
        self.assertEqual(self.get()[2]["a.json"], "no game a")
        self.write(self.exe, "game 1")
        self.assertEqual(self.get()[2]["a.json"], "out a")
        self.machine.return_value = "windows-amd64-rust-1"
        self.assertIn("2 kept", self.keep(self.run_check("o3", text="windows"))[1])
        self.assertEqual(self.get()[2]["a.json"], "windows a")

    def items_of(self, pack):
        with tarfile.open(pack) as t:
            return json.loads(t.extractfile("meta.json").read())["items"]

    def test_kept_for_this_code_but_not_what_was_asked(self):
        self.keep(self.run_check("o", items="b"))
        with mock.patch.dict(os.environ, {"BAV_ONLY": "a"}):
            self.assertIn("none of what is kept", self.get()[1])

    def test_another_rust_version_shares_and_a_difference_is_told(self):
        self.keep(self.run_check("o"))
        self.machine.return_value = "linux-x86_64-rust-2"
        code, said, files = self.get()
        self.assertEqual((code, files["a.json"]), (0, "out a"))
        self.assertIn("linux-x86_64-rust-1,", said)
        self.assertIn("kept already", self.keep(self.run_check("o2"))[1])
        said = self.keep(self.run_check("o3", text="rust 2"))[1]
        self.assertIn("NOT THE SAME", said)
        for rust in ("rust-1,", "rust-2,"):
            self.assertIn(rust, said)

    def test_two_packs_that_disagree_are_named_and_neither_is_given(self):
        def kept_apart(*runs):
            """Each run kept by a chat that doesn't see the others' packs, then all of them pushed"""
            for i, how in enumerate(runs):
                self.keep(self.run_check(f"o{i}", **how))
                shutil.move(self.fx / "kept", self.t / f"kept{i}")
            for i in range(len(runs)):
                shutil.copytree(self.t / f"kept{i}", self.fx / "kept", dirs_exist_ok=True)
                shutil.rmtree(self.t / f"kept{i}")

        # b alike in both, a not
        kept_apart(dict(), dict(items="b"), dict(items="a", text="other"))
        code, said, files = self.get()
        self.assertEqual((code, files), (1, {"b.json": "out b"}))
        self.assertIn("not the same: a (from", said)
        for pack in {f.name for f in (self.fx / "kept").rglob("*.xz") if "a" in self.items_of(f)}:
            self.assertIn(pack, said)
        self.assertNotIn("not the same: b", said)
        self.assertIn("BAV_ONLY=a", said)
        shutil.rmtree(self.fx / "kept")
        kept_apart(dict(), dict(text="other"))
        code, said, files = self.get()
        self.assertEqual((code, files), (1, {}))
        self.assertNotIn("nothing kept for this code", said)

    def test_picks_come_with_every_row_of_a_state(self):
        o = self.shop_run("o", ["S/1-Shop.jkr", "S/1-Shop.jkr held beside the pack"], f"BAV_SHOP_STATES={self.t / 'list'}")
        self.write(self.t / "list", "# shops\n/elsewhere/S/1-Shop.jkr\n")
        self.keep(o)
        rows = (o / "picks.tsv").read_text()
        self.write(self.fx / "shop_judge_states.txt", "/a/S/1-Shop.jkr\n")  # the default list
        self.assertEqual(self.get(kind="shop_picks")[::2], (0, {"picks.tsv": rows}))
        self.write(self.t / "want", "S/1-Shop.jkr\nS/2-SelectingHand.jkr\nQ/9-gone.jkr\n")
        code, said, files = self.get(kind="shop_picks", wanted=self.t / "want")
        self.assertEqual((code, files), (1, {"picks.tsv": rows}))
        self.assertTrue(said.endswith("BAV_ONLY=S/2-SelectingHand.jkr\n"), said)
        self.assertIn("no save here by that name, or two: Q/9-gone.jkr", said)
        self.write(self.history / "S/1-Shop.jkr", "another save")
        self.assertEqual(self.get(kind="shop_picks")[::2], (1, {}))

    def test_picks_of_another_version_of_the_check_are_told(self):
        """A base's own shop_picks.rs can write other rows than this checkout's: said with what is kept, and where nothing is"""
        self.write(self.fx / "shop_judge_states.txt", "/a/S/1-Shop.jkr\n")
        said = self.get(kind="shop_picks")[1]
        self.assertTrue("then `tools/kept.py keep` it" in said and "copied in" not in said, said)
        self.assertIn("1 kept", self.keep(self.shop_run("o", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.fx / 'shop_judge_states.txt'}"))[1])
        self.assertNotIn("WARNING", self.get(kind="shop_picks")[1])
        self.write(self.repo / kept.KINDS["shop_picks"][1], "second")
        self.assertIn("WARNING", self.get(kind="shop_picks")[1])
        shutil.rmtree(self.fx / "kept")
        said = self.get(kind="shop_picks")[1]
        self.assertTrue("copied in" in said and "then `tools/kept.py keep` it" not in said, said)

    def test_a_pick_is_filed_under_the_save_the_run_read(self):
        """Bot folders reuse names: the run's own list and history say which save, not this shell's"""
        for batch in "AB":
            self.write(self.t / f"bot{batch}/S/1-Shop.jkr", f"batch {batch}")
        self.write(self.t / "list", f"{self.t}/botA/S/1-Shop.jkr\n")
        o = self.shop_run("o", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.t / 'list'}")
        with mock.patch.dict(os.environ, {"BAV_HISTORY": str(self.t / "botB")}):
            self.assertIn("1 kept", self.keep(o)[1])
            self.write(self.t / "short", "S/1-Shop.jkr")
            self.assertEqual(self.get(kind="shop_picks", wanted=self.t / "short")[::2], (1, {}))
        self.assertEqual(self.get(kind="shop_picks", wanted=self.t / "list")[0], 0)
        # both in one list: which one the row is about can't be told
        self.write(self.t / "both", f"{self.t}/botA/S/1-Shop.jkr\n{self.t}/botB/S/1-Shop.jkr\n")
        self.assertEqual(self.get(kind="shop_picks", wanted=self.t / "both")[::2], (1, {}))
        o = self.shop_run("o2", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.t / 'both'}")
        self.assertEqual(self.keep(o)[0], "refused")
        o = self.shop_run("o4", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.t / 'list'}")
        self.write(self.t / "list", (self.t / "list").read_text(), self.when + 5)
        self.assertIn("gone or newer", self.keep(o)[1])
        o = self.shop_run("o3", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.t / 'gone'}")
        self.assertIn("gone or newer", self.keep(o)[1])

    def test_places_are_the_checks_own(self):
        """A relative path in a list is from the crate, as cargo runs the test, not from this shell"""
        self.write(self.repo / "crates/core/shops/S/1-Shop.jkr", "from the crate")
        self.write(self.t / "list", "shops/S/1-Shop.jkr\n")
        self.git("add", "-A")
        self.keep(self.shop_run("o", ["S/1-Shop.jkr"], f"BAV_SHOP_STATES={self.t / 'list'}"))
        self.write(self.t / "short", "S/1-Shop.jkr")
        self.assertEqual(self.get(kind="shop_picks", wanted=self.t / "short")[::2], (1, {}))
        self.assertEqual(self.get(kind="shop_picks", wanted=self.t / "list")[0], 0)

    def test_picks_that_read_or_wrote_something_newer_stay_out(self):
        self.write(self.t / "list", "S/1-Shop.jkr\nS/2-SelectingHand.jkr\nS/4-lost.jkr\n")
        o = self.shop_run("o", ["S/1-Shop.jkr", "S/2-SelectingHand.jkr"], f"BAV_SHOP_STATES={self.t / 'list'}")
        self.write(o / "picks.tsv", (o / "picks.tsv").read_text() + "S/4-lost.jkr\t0\t-\t\tnot found on this machine\n", self.when + 1)
        self.write(self.history / "S/1-Shop.jkr", "save 1", self.when + 5)
        said = self.keep(o)[1]
        self.assertIn("1 kept", said)
        self.assertNotIn("4-lost", said)
        for t in (self.when - 5, self.when + 50):
            os.utime(o / "picks.tsv", (t, t))
            self.assertIn("isn't the last run's", self.keep(o)[1])

    def test_history_picks_from_the_runs_own_folder(self):
        o = self.run_check("o", "history_picks", "", settings=f"BAV_HISTORY={self.history}")
        self.write(o / "picks.tsv", "S/2-SelectingHand.jkr\tplay 0 []\tplay A []\nS/3-X.jkr\tload error\tx\n", self.when + 1)
        # a save of the same name where the check runs isn't one it reads
        self.write(self.repo / "crates/core/S/2-SelectingHand.jkr", "not the history's")
        self.git("add", "-A")
        with mock.patch.dict(os.environ, {"BAV_HISTORY": "/nowhere"}):
            said = self.keep(o)[1]
        self.assertIn("1 kept", said)
        self.assertNotIn("left out", said)
        (self.repo / "crates/core/S/2-SelectingHand.jkr").unlink()
        code, said, files = self.get(kind="history_picks")
        self.assertEqual((code, files), (1, {"picks.tsv": "S/2-SelectingHand.jkr\tplay 0 []\tplay A []\n"}))
        self.assertIn("not a full side", said)
        self.assertEqual(self.get(kind="history_picks", wanted=o / "picks.tsv")[0], 1)
        self.write(self.t / "one", "S/2-SelectingHand.jkr")
        self.assertEqual(self.get(kind="history_picks", wanted=self.t / "one")[0], 0)

    def test_a_carried_on_run_read_its_first_items_when_the_killed_one_did(self):
        for again in (self.t / "list", self.history / "S/1-Shop.jkr"):
            with self.subTest(again.name):
                self.write(self.t / "list", "S/1-Shop.jkr\nS/2-SelectingHand.jkr\n")
                on = f"BAV_SHOP_STATES={self.t / 'list'}"
                both = ["S/1-Shop.jkr", "S/2-SelectingHand.jkr"]
                self.shop_run("c" + again.name, both[:1], on, end=None)
                self.write(again, again.read_text() + "\n", self.when + 50)
                self.shop_run("c" + again.name, both[:1], on, end=None, resumed=True)
                said = self.keep(self.shop_run("c" + again.name, both, on, resumed=True))[1]
                self.assertIn("gone or newer" if again.name == "list" else "left out", said)
        o = self.shop_run("lost", both, on, resumed=True)
        self.assertIn("this log doesn't hold", self.keep(o)[1])
        self.shop_run("fine", both[:1], on, end=None)
        self.assertIn("kept", self.keep(self.shop_run("fine", both, on, resumed=True))[1])

    def test_a_name_no_fixture_has_is_refused(self):
        self.keep(self.run_check("o"))
        for only in ("a,typo", "typo"):
            with mock.patch.dict(os.environ, {"BAV_ONLY": only}):
                self.assertIn("mistyped", self.get()[1])

    def test_a_game_or_rust_put_there_since_is_refused(self):
        o = self.run_check("o")
        real = kept.changed
        for f in ("game", "rust"):
            p = self.exe if f == "game" else self.write(self.t / "rustc", "") or self.t / "rustc"
            with self.subTest(f), mock.patch.object(kept, "rustc", return_value=self.t / "rustc" if f == "rust" else None), \
                    mock.patch.object(kept, "changed", side_effect=lambda q, p=p: self.when + 5 if q == p else real(q)):
                self.assertIn("newer than the run", self.keep(o)[1])
        self.assertIn("2 kept", self.keep(o)[1])

    def test_a_file_put_there_with_an_old_time_has_changed(self):
        self.write(self.t / "f", "x", 1000)
        self.assertGreater(kept.changed(self.t / "f"), 1_700_000_000)

    def test_a_file_cut_short_stays_out(self):
        o = self.run_check("o")
        self.write(o / "a.json", '{"out": "a", "desc": "x"', self.when + 1)
        self.assertIn("1 kept", self.keep(o)[1])
        self.assertEqual(list(self.get()[2]), ["b.json"])

    def test_an_output_edited_between_parts_stays_out(self):
        for end in ("done", None):
            o = f"e{end}"
            self.run_check(o, items="a", end=end)
            self.write(self.t / o / "a.json", '{"edited": "a", "desc": "x"}', self.when + 60 if end else self.when + 150)
            self.keep(self.run_check(o, items="b"))
            self.assertEqual(list(self.get()[2]), ["b.json"])

    def test_a_second_run_that_differs_is_told(self):
        self.keep(self.run_check("o"))
        said = self.keep(self.run_check("o2", text="another"))[1]
        self.assertIn("NOT THE SAME", said)
        self.assertEqual(self.get()[2]["a.json"], "out a")
        self.assertIn("kept already", self.keep(self.run_check("o3"))[1])

    def test_uncommitted_changes_in_what_the_checks_share_are_refused(self):
        self.write(self.repo / "crates/core/tests/common/stamp.rs", "edited")
        self.assertIn("uncommitted", self.keep(self.run_check("o"))[1])

    def test_a_folder_with_files_is_left_alone(self):
        self.keep(self.run_check("o"))
        self.assertIn("isn't empty", self.call(kept.get, "HEAD", "snapshot", self.t / "o", None)[1])

    def test_old_packs_go(self):
        self.keep(self.run_check("o"))
        with mock.patch.object(kept, "KEEP_DAYS", 3), mock.patch("time.time", return_value=NOW + 9 * 86400):
            self.call(kept.drop_old)
            self.assertEqual(list((self.fx / "kept").iterdir()), [])
            self.assertIn("days old", self.keep(self.t / "o")[1])


if __name__ == "__main__":
    unittest.main()
