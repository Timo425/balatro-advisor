"""Unit tests for tools/livecheck.py without the game: the profile put back however it ends, and what
the exit status says.

Run from the repository root with: python3 -m unittest discover -s tests -v
"""

import json
import pathlib
import signal
import sys
import tempfile
import types
import unittest
import zlib
from unittest.mock import patch

from tools import livecheck


class Bot:
    """Stands in for botrun: a game that dirties the profile as it plays."""

    BOT_PROFILE = 3

    class RpcError(Exception):
        pass

    def __init__(self, tmp, states=("SHOP", "BLIND_SELECT"), start=None):
        self.APPDATA, self.OUT, self.KEEP_DIR = tmp / "BalatroBot", tmp / "out", None
        self.states, self.start, self.closed = list(states), start, 0
        self.NOT_FOLLOWED, self.FOR_BLIND, self.NAMED_LOGGED = [], [], set()
        (self.APPDATA / "3").mkdir(parents=True)
        (self.APPDATA / "3/profile.jkr").write_text("before")
        (self.APPDATA / "settings.jkr").write_text("before")

    def rpc(self, method, **params):
        if method == "gamestate":
            return {"state": self.states[0]}
        if method in ("next_round", "select", "play"):
            self.states.pop(0)
        return {}

    def launch_game(self):
        (self.APPDATA / "3/profile.jkr").write_text("played")
        (self.APPDATA / "3/save.jkr").write_text("played")
        (self.APPDATA / "settings.jkr").write_text("played")

    def start_game(self):
        self.launch_game()
        if self.start:
            raise self.start
        return 3

    def close_game(self):
        self.closed += 1

    def stop_game(self, was):
        self.close_game()

    def check_native_luajit(self): pass
    def cards(self, gs, area): return []
    def card_label(self, c): return ""
    def settled(self): return self.rpc("gamestate")
    def shop(self, sims, log): self.rpc("next_round")
    def blind_select(self, args, log, skips): self.rpc("select")
    def play_hand(self, sims, log): self.rpc("play")


class LiveCheck(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.tmp = pathlib.Path(tmp.name)
        for sig in (signal.SIGINT, signal.SIGTERM):
            self.addCleanup(signal.signal, sig, signal.getsignal(sig))

    def save(self, state, name="shop.jkr"):
        c = zlib.compressobj(9, zlib.DEFLATED, -15)
        path = self.tmp / name
        path.write_bytes(c.compress(f'return {{["STATE"]={state}}}'.encode()) + c.flush())
        return path

    def run_main(self, bot, *argv):
        out = types.SimpleNamespace(reconfigure=lambda **k: None, write=lambda x: len(x), flush=lambda: None)
        with patch.object(livecheck, "load_botrun", return_value=bot), patch.object(livecheck, "refuse_if_busy"), \
                patch.object(livecheck.time, "sleep"), patch.object(sys, "stdout", out), \
                patch.object(sys, "argv", ["livecheck.py", *map(str, argv), "--out", str(bot.OUT)]):
            with self.assertRaises((SystemExit, KeyboardInterrupt)) as e:
                livecheck.main()
        return e.exception

    def as_before(self, bot):
        self.assertEqual([p.name for p in sorted(bot.APPDATA.iterdir())], ["3", "settings.jkr"])
        self.assertEqual([p.name for p in (bot.APPDATA / "3").iterdir()], ["profile.jkr"])
        self.assertEqual((bot.APPDATA / "3/profile.jkr").read_text() + (bot.APPDATA / "settings.jkr").read_text(), "beforebefore")
        self.assertFalse((bot.OUT / "profile-before").exists())

    def test_a_shop_played_and_the_profile_put_back(self):
        bot = Bot(self.tmp)
        self.assertFalse(self.run_main(bot, self.save(5)).code)
        self.assertEqual(bot.closed, 1)
        self.as_before(bot)
        self.assertEqual(json.loads((bot.OUT / "check.json").read_text())[0]["evidence"], "saved-state setup")

    def test_stopped_while_the_game_starts_leaves_no_game_and_the_profile_as_it_was(self):
        for stop in (SystemExit("stopped"), KeyboardInterrupt()):
            with self.subTest(stop=stop), tempfile.TemporaryDirectory() as d:
                bot = Bot(pathlib.Path(d), start=stop)
                self.run_main(bot, self.save(5))
                self.assertEqual(bot.closed, 1)
                self.as_before(bot)

    def test_a_game_over_before_the_blinds_asked_for_is_no_success(self):
        bot = Bot(self.tmp, states=("SHOP", "BLIND_SELECT", "SELECTING_HAND", "GAME_OVER"))
        self.assertTrue(self.run_main(bot, self.save(5), "--blinds", "1").code)
        self.as_before(bot)

    def test_the_profile_that_cant_be_put_back_says_where_its_copy_is(self):
        bot = Bot(self.tmp)
        with patch.object(pathlib.Path, "rename", side_effect=OSError("no")):
            e = self.run_main(bot, self.save(5))
        self.assertIn(str(bot.OUT / "profile-before"), str(e.code))
        self.assertEqual((bot.OUT / "profile-before/3/profile.jkr").read_text(), "before")

    def test_only_a_shop_or_a_blind_select_starts_a_check(self):
        self.assertEqual([livecheck.screen_of(self.save(n)) for n in (5, 7, 9, 1)], ["SHOP", "BLIND_SELECT", None, None])


if __name__ == "__main__":
    unittest.main()
