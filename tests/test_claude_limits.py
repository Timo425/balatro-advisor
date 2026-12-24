"""A Claude agent at its plan's limit: the run waits and no move is made for it; the batch holds its seeds back.
Run: python3 -m unittest tests.test_claude_limits"""
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import agent_play as ap  # noqa: E402
import bench_split as bs  # noqa: E402
import cli_session as cs  # noqa: E402

NOW = 1_800_000_000


def info(five=0.1, week=0.1, status="allowed", opens=NOW + 3600, week_opens=NOW + 3 * 86400, **more):
    return {"status": status, "rateLimitType": "five_hour", "resetsAt": opens, **more,
            "unifiedWindows": {"five_hour": {"utilization": five, "resetsAt": opens}, "seven_day": {"utilization": week, "resetsAt": week_opens}}}


class Clock:
    """time.time and time.sleep for the modules under test: sleeping moves the clock."""
    now = NOW

    def time(self):
        return self.now

    def sleep(self, s):
        self.now += s


class Case(unittest.TestCase):
    def setUp(self):
        self.clock = Clock()
        for m in (ap.time, cs.time, bs.time):
            self.enterContext(mock.patch.multiple(m, time=self.clock.time, sleep=self.clock.sleep))
        self.enterContext(mock.patch("builtins.print"))
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))


class Full(Case):
    def test_when_a_plan_says_stop(self):
        self.assertIsNone(cs.full(None))
        self.assertIsNone(cs.full(info(0.89, 0.96)))
        self.assertEqual(cs.full(info(0.9))[0], "five_hour")
        self.assertEqual(cs.full(info(0.95, 0.98))[0], "seven_day")  # the one that opens last
        self.assertEqual(cs.full(info(0.2, status="rejected"))[2], NOW + 3600)
        self.assertIsNotNone(cs.full(info(0.2, isUsingOverage=True)))  # never billed past the plan
        self.assertIsNone(cs.full(info(1.0, opens=NOW - 1)))  # it has opened since


class FakeSession:
    script, sent = [], []

    def __init__(self, *_, **__):
        self.limits, self.open = None, True

    def start(self):
        return self

    def alive(self):
        return self.open

    def close(self):
        self.open = False

    def turn(self, text, **_):
        status, said, self.limits = self.script.pop(0)
        self.sent.append(text)
        return {"status": status, "text": said, "minutes": 1, "tokens": None, "calls": {}, "usd": 0.0}


class Run(Case):
    def agent(self, *script):
        FakeSession.script, FakeSession.sent = list(script), []
        state = self.dir / "save.jkr"
        state.write_text("x")
        a = ap.Agent("claude-x", "high", "ANAGLYPH", "GOLD", self.dir / "agent", state, cli="claude")
        a.Session = FakeSession
        a.begin("S")
        self.enterContext(mock.patch.object(ap, "board", lambda a, gs: "BOARD"))
        return a

    def choose(self, a):
        return a.choose("blind", {}, {"ante_num": 1}, ["play", "skip"], 0, "x")

    GOOD = "MOVE: 1\nWHY: w\nPLAN: p"

    def test_a_refused_message_waits_and_is_sent_again_whole(self):
        a = self.agent(("limited", "You've hit your 5-hour limit", info(1.0, status="rejected")), ("complete", self.GOOD, info(0.01, opens=NOW + 9 * 3600)))
        self.assertEqual(self.choose(a), 1)
        self.assertGreaterEqual(self.clock.now, NOW + 3600)
        self.assertEqual(FakeSession.sent[0], FakeSession.sent[1])  # the guide with it
        self.assertIn("MOVE:", FakeSession.sent[1])
        self.assertEqual((a.counts["decisions"], a.counts["fallbacks"], a.counts["overrides"]), (1, 0, 1))
        self.assertGreaterEqual(a.counts["waited"], 60)

    def test_near_the_limit_the_next_move_waits_before_it_is_asked(self):
        a = self.agent(("complete", self.GOOD, info(0.92)), ("complete", self.GOOD, info(0.02, opens=NOW + 9 * 3600)))
        self.choose(a)
        self.assertEqual(self.clock.now, NOW)
        self.choose(a)
        self.assertGreaterEqual(self.clock.now, NOW + 3600)
        self.assertEqual(a.counts["fallbacks"], 0)

    def test_a_weekly_limit_ends_the_run_without_a_result(self):
        a = self.agent(("limited", "You've hit your weekly limit", info(0.3, 1.0, status="rejected", opens=NOW + 3 * 86400)))
        with self.assertRaises(ap.ModelGone) as e:
            self.choose(a)
        self.assertEqual((e.exception.code, a.counts["fallbacks"]), (ap.GONE, 0))

    def test_an_endless_refusal_ends_it_too(self):
        a = self.agent(*[("limited", "no", None)] * ap.LIMITED_MAX)
        self.assertRaises(ap.ModelGone, self.choose, a)

    def test_a_bad_answer_is_still_reminded_once(self):
        a = self.agent(("complete", "hm", None), ("complete", self.GOOD, None))
        self.assertEqual(self.choose(a), 1)
        self.assertIn("no valid MOVE", FakeSession.sent[1])


class Batch(Case):
    def split(self, *answers):
        self.enterContext(mock.patch.multiple(bs, DATA=self.dir, STAGE=self.dir / "stage"))
        self.asked = mock.Mock(side_effect=list(answers))
        self.enterContext(mock.patch.object(bs, "claude_limits", self.asked))
        sp = bs.Split("t")
        sp.begin("t", "c" * 40, [("BAVANG01", None), ("BAVANG02", None)], [], False, {"a": "cpu"}, ["claude-x", "high"], "claude", "main")
        return sp

    def test_seeds_are_held_back_until_the_window_opens(self):
        sp = self.split(info(0.7), info(0.0, opens=NOW + 9 * 3600))
        self.assertTrue(sp.closed())
        self.assertTrue(sp.closed())
        self.assertEqual(self.asked.call_count, 1)  # not asked again meanwhile
        self.clock.now = NOW + 3700
        self.assertFalse(sp.closed())
        self.assertFalse(sp.closed())
        self.assertEqual(self.asked.call_count, 2)
        self.assertEqual(sp.s["since"].get("gones"), None)

    def test_a_nearly_used_week_stops_the_batch_and_a_silent_plan_does_not(self):
        sp = self.split(None, info(0.1, 0.96))
        self.assertFalse(sp.closed())
        self.clock.now += bs.QUOTA_S
        self.assertTrue(sp.closed() and sp.gave_up())
        sp.again([])
        self.assertFalse(sp.gave_up())

    def test_a_machine_with_nothing_to_play_goes_back_while_seeds_are_held(self):
        sp = self.split(info(0.7))
        sp.s["machines"]["a"] = {"session": "s", "kind": "cpu", "phase": "ready", "rented": NOW}
        with mock.patch.object(bs, "sessions", lambda: set()), mock.patch.object(bs.cr, "colab", lambda *a, **k: (0, "stopped")):
            bs.Colab(sp, "a", 40).step({"s"})
        self.assertIsNone(sp.s["machines"]["a"])
        self.assertEqual(sp.left(), 2)

    def test_each_run_on_a_machine_gets_the_batchs_own_plan(self):
        sp = self.split(info())
        sp.s["machines"]["a"] = {"session": "s", "kind": "cpu", "phase": "ready", "rented": NOW}
        with mock.patch.object(bs.cr, "send_token") as token, mock.patch.object(bs.cr, "sh", lambda *a, **k: "step-done"):
            bs.Colab(sp, "a", 40).step({"s"})
        token.assert_called_once_with("s", "main")
        self.assertEqual(sp.playing("a")["seed"], "BAVANG01")

    def test_a_run_here_signs_in_on_that_plan_alone(self):
        self.assertEqual(bs.claude_env({"agent": ["m", "high"]}), "")  # Vibe's, and a split begun before Claude's
        self.assertIn(".claude-main", bs.claude_env({"cli": "claude", "account": "main"}))
        other = bs.claude_env({"cli": "claude", "account": "secondary"})
        self.assertIn("unset ${!CLAUDE@} ${!ANTHROPIC@}", other)
        self.assertNotIn("CLAUDE_CONFIG_DIR", other)


if __name__ == "__main__":
    unittest.main()
