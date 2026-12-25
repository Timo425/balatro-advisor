"""A Claude agent at its plan's limit: the run waits and no move is made for it; the batch holds its seeds back.
Run: python3 -m unittest tests.test_claude_limits"""
import json
import subprocess
import sys
import tarfile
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
    """The time module for the modules under test: sleeping moves the clock."""
    now = NOW

    def time(self):
        return self.now

    def sleep(self, s):
        self.now += s


class Case(unittest.TestCase):
    def setUp(self):
        self.clock = Clock()
        for m in (ap.time, cs.time, bs.time):
            self.enterContext(mock.patch.multiple(m, time=self.clock.time, monotonic=self.clock.time, sleep=self.clock.sleep))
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


class Turn(unittest.TestCase):
    """cli_session's own reading of what Claude Code prints (the shapes of a real refusal and answer)."""

    def turn(self, *lines):
        s = cs.Session("claude", "claude-x", "high", Path(self.enterContext(tempfile.TemporaryDirectory())))
        s.log = self.enterContext((s.out / "log").open("a"))
        s.proc = subprocess.Popen([sys.executable, "-c", "import sys; sys.stdin.readline(); print(sys.argv[1], flush=True)", "\n".join(map(json.dumps, lines))],
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.addCleanup(lambda: (s.proc.wait(), s.proc.stdin.close(), s.proc.stdout.close()))
        return s, s.turn("hello", timeout=1)

    def test_a_refusal_by_the_plan_is_told_from_a_failed_turn(self):
        event = {"type": "rate_limit_event", "rate_limit_info": info(1.0, status="rejected")}
        result = {"type": "result", "subtype": "success", "is_error": True, "api_error_status": 429, "result": "You've hit your 5-hour limit"}
        s, r = self.turn(event, result)
        self.assertEqual((r["status"], s.limits["status"]), ("limited", "rejected"))
        self.assertEqual(self.turn({**result, "api_error_status": 529})[1]["status"], "ended")
        s, r = self.turn({"type": "rate_limit_event", "rate_limit_info": info(0.4)}, {"type": "result", "is_error": False, "result": "MOVE: 1"})
        self.assertEqual((r["status"], r["text"], s.limits["unifiedWindows"]["five_hour"]["utilization"]), ("complete", "MOVE: 1", 0.4))

    def test_the_owners_home_is_shut_and_the_program_bound_back(self):
        home = Path(self.enterContext(tempfile.TemporaryDirectory()))
        real, link, outside = home / "versions/9", home / "bin/claude", Path(self.enterContext(tempfile.TemporaryDirectory())) / "claude"
        for p in (real, link):
            p.parent.mkdir()
        real.touch(), link.symlink_to(real), outside.symlink_to(real)
        for cli, bound in ((link, [real, link]), (outside, [real])):  # a link that stands can't be bound over
            with mock.patch.object(cs.shutil, "which", lambda _: str(cli)):
                box = cs.Session("claude", "claude-x", "high", home / "out", closed=[home])._box()
            self.assertIn(("--tmpfs", str(home)), list(zip(box, box[1:])))
            self.assertEqual([Path(c) for a, b, c in zip(box, box[1:], box[2:]) if (a, b) == ("--ro-bind", str(real))], bound)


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
        sp.begin("t", "c" * 40, [("BAVANG01", None), ("BAVANG02", None)], [], False, {"a": "cpu"}, ["claude-sonnet-x", "high"], "claude", "main")
        return sp

    def test_a_rented_machine_is_held_back_until_the_window_opens(self):
        sp = self.split(info(0.9), info(0.0, opens=NOW + 9 * 3600))
        self.assertEqual(sp.closed("a"), 3660)
        self.clock.now += bs.QUOTA_S
        self.assertTrue(sp.closed("a"))
        self.assertEqual(self.asked.call_count, 1)  # not asked again meanwhile
        self.clock.now = NOW + 3700
        self.assertFalse(sp.closed("a"))
        self.assertFalse(sp.closed("a"))
        self.assertEqual(self.asked.call_count, 2)
        self.assertEqual(sp.s["since"].get("gones"), None)

    def test_this_pc_starts_seeds_up_to_where_a_run_in_play_waits(self):
        sp = self.split(info(0.83), info(0.89), info(0.9))
        self.assertTrue(sp.closed("a"))
        self.assertFalse(sp.closed("pc"))  # while Colab's are held
        self.clock.now += bs.QUOTA_S
        self.assertFalse(sp.closed("pc"))
        self.clock.now += bs.QUOTA_S
        self.assertTrue(sp.closed("pc"))
        self.assertTrue(cs.full(info(0.9)))  # the same line

    def test_this_pc_leaves_a_seed_on_colab_its_share_of_the_window(self):
        sp = self.split(info(0.87))
        sp.give("a", sp.s["tasks"][0], "Colab a")
        self.assertTrue(sp.closed("pc"))
        sp.s["tasks"][0]["state"] = "done"
        self.assertFalse(sp.closed("pc"))  # home before the window opened: not held till then

    def test_colabs_line_is_by_the_model_and_the_seeds_in_play(self):
        for model, lines in (("claude-haiku-5-5", (0.89, 0.885, 0.88)), ("claude-sonnet-5-5", (0.82, 0.78, 0.74)), ("claude-opus-5-6", (0.70, 0.60, 0.50))):
            for playing, line in enumerate(lines):
                for used, shut in ((line - 0.003, False), (line + 0.003, True)):
                    sp = self.split(info(used))
                    sp.s["agent"] = [model, "high"]
                    for t, on in zip(sp.s["tasks"], ("pc", "b")[:playing]):
                        t.update(state="playing", on=on)
                    self.assertEqual(bool(sp.closed("a")), shut, (model, playing, used))

    def test_near_its_opening_a_window_needs_room_only_for_what_is_left_of_it(self):
        for used, minutes, playing, shut in ((0.83, 60, 0, True), (0.83, 45, 0, False), (0.87, 30, 0, True), (0.87, 15, 0, False), (0.895, 1, 0, False),
                                             (0.9, 1, 0, True), (0.80, 60, 1, True), (0.80, 40, 1, False), (0.85, 30, 2, True), (0.85, 5, 2, False)):
            sp = self.split(info(used, opens=NOW + minutes * 60))
            for t, on in zip(sp.s["tasks"], ("pc", "b")[:playing]):
                t.update(state="playing", on=on)
            self.assertEqual(bool(sp.closed("a")), shut, (used, minutes, playing))

    def test_a_held_machine_gets_its_seed_as_soon_as_it_fits(self):
        sp = self.split(info(0.83), info(0.83))
        wait = sp.closed("a")
        self.assertTrue(450 <= wait <= 510, wait)  # 7% left is what 52.5 minutes take: short enough to keep the machine
        self.clock.now += wait
        self.assertFalse(sp.closed("a"))

    def test_the_week_near_its_opening_too(self):
        self.assertTrue(self.split(info(0.1, 0.96)).closed("a"))
        self.assertFalse(self.split(info(0.1, 0.96, week_opens=NOW + 1200)).closed("a"))
        sp = self.split(info(0.1, 0.96, week_opens=NOW + 5 * 3600))
        self.assertTrue(4 * 3600 < sp.closed("a") < 5 * 3600)
        self.assertFalse(sp.gave_up())

    def test_a_silent_plan_keeps_what_it_last_said(self):
        sp = self.split(info(0.1, 0.94), None)
        sp.give("a", sp.s["tasks"][0], "Colab a")
        self.assertTrue(sp.closed("pc"))
        self.clock.now += bs.QUOTA_S
        self.assertTrue(sp.closed("pc"))
        self.assertEqual(self.asked.call_count, 2)

    def test_a_week_that_opens_soon_holds_no_slot_past_the_seeds_in_play(self):
        sp = self.split(info(0.1, 0.94, week_opens=NOW + 5 * 3600))
        sp.give("a", sp.s["tasks"][0], "Colab a")
        self.assertTrue(sp.closed("pc"))
        sp.s["tasks"][0]["state"] = "done"
        self.assertFalse(sp.closed("pc"))

    def test_a_nearly_used_week_stops_the_batch_and_a_silent_plan_does_not(self):
        sp = self.split(None, info(0.1, 0.96))
        self.assertFalse(sp.closed("pc"))
        self.clock.now += bs.QUOTA_S
        self.assertTrue(sp.closed("pc") and sp.gave_up())
        sp.done(sp.s["tasks"][0] | {"id": "x", "where": "here"}, {"ante": 3, "won": False, "minutes": 1, "log": [], "ended": "lost"}, "f")
        self.assertTrue(sp.closed("pc"))  # a run that comes home doesn't open it
        sp.again([], sp.s["colab"])
        self.assertFalse(sp.gave_up())

    def test_the_week_keeps_room_for_each_seed_in_play(self):
        sp = self.split(info(0.1, 0.94))
        sp.give("a", sp.s["tasks"][0], "Colab a")
        self.assertTrue(sp.closed("pc"))  # 94% and two at 2% each pass 97%
        self.assertFalse(sp.gave_up())  # it isn't over: alone it fits
        sp.s["tasks"][0]["state"] = "done"
        self.assertFalse(sp.closed("pc"))
        self.assertTrue(cs.full(info(0.1, bs.WEEK_END)))  # where a run in play is ended

    def test_a_machine_with_nothing_to_play_goes_back_while_seeds_are_held(self):
        sp = self.split(info(0.9))
        sp.s["machines"]["a"] = {"session": "s", "kind": "cpu", "phase": "ready", "rented": NOW}
        with mock.patch.object(bs, "sessions", lambda: set()), mock.patch.object(bs.cr, "colab", lambda *a, **k: (0, "stopped")):
            bs.Colab(sp, "a", 40).step({"s"})
        self.assertIsNone(sp.s["machines"]["a"])
        self.assertEqual(sp.left(), 2)

    def test_a_run_that_holds_the_token_is_not_kept_and_a_pilot_still_ends(self):
        sp = self.split(info())
        sp.s["pilot"] = True
        sp.s["tasks"] = [{"seed": "BAVANG01", "slot": "a", "state": "playing", "tries": 1, "on": "a", "where": "Colab a", "id": "i"}]
        sp.s["machines"]["a"] = {"session": "s", "kind": "cpu", "phase": "ready", "rented": NOW}
        tgz = self.dir / "one.tgz"
        with tarfile.open(tgz, "w:gz") as tar:
            tar.add(__file__, "bot-colab/runs.jsonl")
        sha = bs.hashlib.sha256(tgz.read_bytes()).hexdigest()
        fetch = lambda verb, *a, **k: (bs.shutil.copy(tgz, a[-1]) if verb == "download" else None, "") and (0, "")
        with mock.patch.object(bs, "sessions", lambda: set()), mock.patch.object(bs.cr, "colab", fetch), \
                mock.patch.object(bs.cr, "token_in", lambda d: ["runs.jsonl"]), mock.patch.object(bs.Colab, "ask", lambda *a, **k: f"SHA {sha}"):
            m = bs.Colab(sp, "a", 40)
            self.assertEqual(m.bring_home(sp.playing("a")), "retry")
        self.assertEqual((sp.s["tasks"][0]["state"], sp.s["machines"]["a"]), ("failed", None))
        self.assertFalse((bs.STAGE / "home/s").exists())

    def test_a_machine_can_give_itself_back_from_its_setup_on(self):
        sp = self.split(info())
        sp.s["machines"]["a"] = {"session": "s", "kind": "cpu", "phase": "asked", "asked": NOW, "pid": 0}
        calls = []
        with mock.patch.object(bs.cr, "send_parts"), mock.patch.object(bs.cr, "start_setup", lambda s: calls.append("setup")), \
                mock.patch.object(bs.cr, "sh", lambda s, script, *a: calls.append(script) or "step-done"):
            bs.Colab(sp, "a", 40).asked({"s"})
        self.assertEqual(calls[0], "setup")
        self.assertRegex(calls[1], r"^touch /root/split/contact.*\n.*lifeline\.py")  # the packed file's own time is old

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

    def test_a_chat_uses_its_own_account_and_is_refused_the_other(self):
        main = str(bs.cr.HOME / ".claude-main")
        for env, own, other in (({"CLAUDECODE": "1"}, "secondary", "main"), ({"CLAUDECODE": "1", "CLAUDE_CONFIG_DIR": main}, "main", "secondary")):
            with mock.patch.dict(bs.os.environ, env, clear=True):
                self.assertEqual((bs.cr.claude_account(), bs.cr.claude_account(own)), (own, own))
                with self.assertRaises(SystemExit):
                    bs.cr.claude_account(other)
        with mock.patch.dict(bs.os.environ, {}, clear=True):  # the owner's own terminal
            self.assertEqual(bs.cr.claude_account("main"), "main")


if __name__ == "__main__":
    unittest.main()
