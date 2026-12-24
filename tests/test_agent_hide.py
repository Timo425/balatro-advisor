"""What an LLM playing a run (tools/agent_play.py) mustn't read is hidden in the places this repo's tools keep it.
Run: python3 -m unittest tests.test_agent_hide"""
import contextlib
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

# In a process of its own: the lists are built at import, from HOME and the folders that exist then
PROBE = """
import json, sys
sys.path.insert(0, "tools")
import agent_play, claim, cli_session, find_saves
s = cli_session.Session("claude", "m", "high", sys.argv[1], hide=agent_play.HIDE)
print(json.dumps({"hide": [str(p) for p in agent_play.HIDE], "box": s._box(),
                  "kept": [str(p) for p in (find_saves.DATA, find_saves.CACHE, find_saves.FIXTURES.resolve(), claim.CLONE)]}))
"""


class AgentHide(unittest.TestCase):
    def probe(self, make=()):
        home = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        for d in make:
            (home / d).mkdir(parents=True)
        env = {k: v for k, v in os.environ.items() if k not in ("CLAUDE_CONFIG_DIR", "BAV_CLAIMS_DIR")}
        r = subprocess.run([sys.executable, "-c", PROBE, str(home / "out")], cwd=REPO, env={**env, "HOME": str(home)},
                           capture_output=True, text=True, check=True)
        return home, json.loads(r.stdout)

    def test_the_run_datas_copies_are_hidden(self):
        mirror = re.search(r'^mirror="\$HOME/([^"]+)"', (REPO / "tools/push-data.sh").read_text(), re.M).group(1)
        home, got = self.probe([".local/share/balatro-advisor", mirror, ".cache/balatro-advisor-claims",
                                ".cache/balatro-advisor-find-saves", "balatro-advisor-data", "balatro-advisor-fixtures"])
        hidden = [Path(p) for p in got["hide"]]
        want = [Path(p) for p in got["kept"]] + [home / mirror, home / "balatro-advisor-data", home / "balatro-advisor-fixtures"]
        for p in want:
            self.assertTrue(any(h == p or h in p.parents for h in hidden), f"an agent can read {p}")

    def test_every_checkout_of_this_repo_is_hidden(self):  # its docs name what happened on the benchmark's seeds
        home, got = self.probe([".t3/worktrees/balatro-advisor/one"])
        for p in (REPO, home / ".t3/worktrees/balatro-advisor"):
            self.assertIn(str(p), got["hide"])

    def test_every_hidden_folder_of_a_fresh_checkout_exists(self):  # a batch's worktree has no fixtures, and bwrap stops on a missing one
        _, got = self.probe()
        self.assertEqual([p for p in got["hide"] if p.startswith(f"{REPO}/") and not Path(p).is_dir()], [])

    def test_a_copy_this_machine_lacks_isnt_named(self):  # vibe_run's bwrap stops on one
        home, got = self.probe()
        self.assertEqual([p for p in got["hide"] if p.startswith(str(home))], [str(home / ".local/share/balatro-advisor")])

    def test_every_claude_accounts_records_are_hidden(self):
        home, got = self.probe([f"{d}/{n}" for d in (".claude", ".claude-main") for n in ("projects", "tasks", "skills")])
        for d in (".claude", ".claude-main"):
            for n in ("projects", "tasks", "skills"):
                self.assertIn(str(home / d / n), got["box"])


class NotTheModels(unittest.TestCase):
    """A move that isn't the model's own is told, and a model that is gone doesn't leave the run to the bot."""

    def agent(self, replies):
        sys.path.insert(0, str(REPO / "tools"))
        import agent_play
        d = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (d / "save.jkr").write_text("x")

        class Fake:
            def __init__(self, *a, **k): pass
            def start(self): return self
            def alive(self): return True
            def close(self): pass
            def turn(self, *a, **k): return {"calls": {}, "status": "complete", "minutes": 0, "tokens": None, "text": next(replies)}
        a = agent_play.Agent.__new__(agent_play.Agent)
        a.Session, a.NotStarted, a.cli, a.model, a.thinking, a.deck, a.stake, a.numbers = Fake, RuntimeError, "claude", "m", "high", "RED", "WHITE", False
        a.out_dir, a.state_file, a.session = d / "out", d / "save.jkr", None
        a.begin("S")
        return agent_play, a

    def ask(self, a):
        with open(os.devnull, "w") as f, contextlib.redirect_stdout(f):
            return a.choose("blind", {}, {}, ["play", "skip"], 1)

    def test_answers_are_its_own_and_a_missing_one_is_told(self):
        play, a = self.agent(iter(["MOVE: 0", "no", "no", "MOVE: 1"]))
        self.assertEqual([self.ask(a), play.not_its_own(a.counts)], [0, ""])
        self.assertEqual([self.ask(a), self.ask(a)], [1, 1])
        self.assertIn("1 of 3 decisions the ADVICE'S", play.not_its_own(a.counts))

    def test_a_model_that_is_gone_stops_the_run(self):
        play, a = self.agent(iter(["no"] * 20))
        for _ in range(play.FALLBACKS_MAX - 1):
            self.ask(a)
        with self.assertRaises(SystemExit) as stop:
            self.ask(a)
        self.assertEqual(stop.exception.code, play.GONE)  # bench_split pauses on it

    def test_a_start_that_fails_once_is_tried_again_and_twice_is_a_model_gone(self):
        play, a = self.agent(iter(["MOVE: 0"]))
        fails = iter([True, False, True, True])

        def start(session):
            if next(fails):
                raise a.NotStarted("timeout")
            return session
        a.Session.start = start
        self.assertEqual(self.ask(a), 0)
        a.session = None
        with self.assertRaises(play.ModelGone):
            self.ask(a)

    def test_the_move_a_reply_ends_on_is_played(self):
        play, a = self.agent(iter(["MOVE: 0 would keep the money, but\nMOVE: 1\nWHY: the tag\nPLAN: ="]))
        self.assertEqual((self.ask(a), a.moves[-1][2]), (1, "the tag"))

    def test_a_cli_that_dies_as_it_is_written_to_is_no_crash_of_the_game(self):
        play, a = self.agent(iter(["MOVE: 0"]))
        turn, calls = a.Session.turn, []

        def dies_once(*args, **k):
            calls.append(1)
            if len(calls) == 1:
                raise BrokenPipeError("gone")
            return turn(*args, **k)
        a.Session.turn = dies_once
        self.assertEqual((self.ask(a), a.restarts), (0, 1))

    def test_a_web_look_up_is_in_the_runs_log(self):
        play, a = self.agent(iter(["MOVE: 0"]))
        turn = a.Session.turn
        a.Session.turn = lambda *x, **k: {**turn(*x), "calls": {"1": {"kind": "fetch", "title": "web", "rawInput": {"url": "github.com/x"}}}}
        self.ask(a)
        self.assertIn("github.com/x", json.loads(a.log.read_text())["turns"][0]["tools"][0])

    def test_vibe_sees_nothing_of_this_machine_but_what_it_needs(self):
        play, a = self.agent(iter([]))
        a.cli, got = "vibe", {}

        class Fake:
            def __init__(self, *x, **k): got.update(k)
            def start(self): return self
        a.Session = Fake
        a._start()
        home = Path.home()
        self.assertIn(home, got["hide"])
        self.assertEqual([p for p in got["read"] if p not in (a.state_dir, home / ".t3/tools/mistral-vibe", home / ".vibe/.env")], [])
        self.assertFalse([p for p in got["hide"] if home in p.resolve().parents])  # one inside would be remade, its name showing


if __name__ == "__main__":
    unittest.main()
