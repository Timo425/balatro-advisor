"""tools/windows_side.py: what a WSL's batch takes from its Windows side, and when it stops."""
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import windows_side as ws  # noqa: E402


def write(root, files):
    for name, text in files.items():
        (root / name).parent.mkdir(parents=True, exist_ok=True)
        (root / name).write_text(text)


@unittest.skipIf(sys.platform == "win32", "a WSL's tool: it links folders")
class Refresh(unittest.TestCase):
    MODS = {"Balatrobot/a.lua": "1", "Steamodded/lovely/p.toml": "patch", "Steamodded/src/b.lua": "2"}

    def setUp(self):
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.data, self.native, self.save, self.win = (root / n for n in ("data", "data/native", "save", "win"))
        self.src, self.said = self.win / "AppData/Roaming/Balatro/BotMods", []
        write(self.src, {**self.MODS, "lovely/log/windows.log": "x", ".stfolder/x": ""})
        write(self.win, {"AppData/Roaming/Balatro/3/meta.jkr": "new", ".local/share/balatro-advisor-main-pc/bot/runs.jsonl": ""})
        write(self.save, {"3/meta.jkr": "old", "3/profile.jkr": "mine"})
        write(self.native, {"BotMods/Balatrobot/a.lua": "0", "BotMods/gone.lua": "", "BotMods/lovely/log/here.log": "y", ws.MARK: f"{self.win}\n"})

    def refresh(self):
        ws.refresh(self.data, self.native, self.save, self.said.append)

    def test_stale_copies_are_taken_anew_and_a_second_start_changes_nothing(self):
        self.refresh()
        mods = self.native / "BotMods"
        self.assertEqual({p.relative_to(mods).as_posix() for p in mods.rglob("*") if p.is_file()}, {*self.MODS, "lovely/log/here.log"})
        self.assertEqual(ws.mod_files(mods), ws.mod_files(self.src))
        self.assertEqual([(self.save / "3" / n).read_text() for n in ("meta.jkr", "profile.jkr")], ["new", "mine"])
        self.assertTrue((self.data / "bot-windows/runs.jsonl").is_file())
        self.assertIn("4 files differed", self.said[0])
        before, at = ws.mods_print(mods), mods.stat().st_ino
        self.refresh()
        self.assertEqual((ws.mods_print(mods), mods.stat().st_ino, len(self.said)), (before, at, 3))
        self.assertIn("the same as Windows'", self.said[-1])

    def test_what_cant_be_taken_stops_the_batch_and_leaves_the_copy(self):
        def patches(): (self.src / "Steamodded/lovely/p.toml").unlink()
        def syncing(): write(self.src, {"Balatrobot/.syncthing.a.lua.tmp": "half"})
        def unlocks(): (self.win / "AppData/Roaming/Balatro/3/meta.jkr").unlink()
        def runs(): (self.win / ".local/share/balatro-advisor-main-pc/bot/runs.jsonl").unlink()
        def moved(): (self.native / ws.MARK).write_text("/mnt/c/Users/nobody")
        for spoil, why in ((patches, "Steamodded/lovely"), (syncing, "Syncthing is in the middle"), (unlocks, "meta.jkr"), (runs, "runs.jsonl"), (moved, "nobody")):
            with self.subTest(why):
                self.setUp()
                before = ws.mods_print(self.native / "BotMods")
                spoil()
                with self.assertRaises(SystemExit) as e:
                    self.refresh()
                self.assertIn(why, str(e.exception))
                if spoil in (patches, syncing, moved):
                    self.assertEqual(ws.mods_print(self.native / "BotMods"), before)

    def test_a_machine_with_one_side_is_left_alone(self):
        (self.native / ws.MARK).unlink()
        self.refresh()
        self.assertEqual((self.said, (self.data / "bot-windows").exists(), (self.save / "3/meta.jkr").read_text()), ([], False, "old"))

    def test_the_driver_starts_again_when_its_checkout_was_behind_and_only_then(self):
        git = lambda cwd, *a: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", "-C", str(cwd), *a], check=True, capture_output=True)
        origin, here = self.data / "origin", self.data / "here"
        origin.mkdir()
        git(origin, "init", "-qb", "main")
        git(origin, "commit", "-q", "--allow-empty", "-m", "a")
        git(self.data, "clone", "-q", str(origin), str(here))
        with mock.patch.object(ws.os, "execv") as again:
            ws.tools(here, self.native, ["x.py"])
            again.assert_not_called()
            git(origin, "commit", "-q", "--allow-empty", "-m", "b")
            git(here, "fetch", "-q")
            ws.tools(here, self.native, ["x.py"])
            again.assert_called_once()
            ws.tools(here, self.native, ["x.py"])
            again.assert_called_once()


if __name__ == "__main__":
    unittest.main()
