"""tools/bench_split.py: the order of the seeds, a run lost with its machine handed out again, what counts as the same run.
Run: python3 -m unittest tests.test_bench_split"""
import json
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_split as bs  # noqa: E402


def batch(label, minutes, at, **more):
    return [{"label": label, "seed": s, "minutes": minutes.get(s, 5), "time": at, **more} for s in bs.bench_data.BENCHES["Anaglyph Deck"]]


class Order(unittest.TestCase):
    def test_the_longest_of_the_last_three_full_batches_first(self):
        runs = (batch("bench-gold-old", {"BAVANG20": 500}, 1) + batch("bench-gold-a", {"BAVANG14": 99}, 2)
                + batch("bench-gold-b", {"BAVANG09": 150}, 3) + batch("bench-gold-c", {"BAVANG14": 1}, 4)
                + batch("bench-gold-c-small", {"BAVANG03": 900}, 5, budget="small")
                + [{"label": "bench-gold-cut", "seed": "BAVANG04", "minutes": 800, "time": 6}])
        self.assertEqual(bs.longest_first(["BAVANG20", "BAVANG14", "BAVANG03", "BAVANG09"], runs),
                         ["BAVANG09", "BAVANG14", "BAVANG03", "BAVANG20"])


class Decks(unittest.TestCase):
    def test_a_seed_goes_out_with_its_deck_where_the_run_cant_tell_it_by_itself(self):
        sp = mock.Mock(s={"args": ["--bench", "-v"], "pilot": False})
        self.assertEqual(bs.seed_args(sp, "BAVALL04"), ["--bench", "-v", "--seeds", "BAVALL04"])
        sp.s.update(args=["--stake", "GOLD"], pilot=True)
        self.assertEqual(bs.seed_args(sp, "BAVALL04")[-2:], ["--deck", "BLUE"])
        self.assertEqual(bs.seed_args(sp, "BAVANG04")[-2:], ["--deck", "ANAGLYPH"])

    def test_bench_takes_the_deck_from_the_seed_and_refuses_two_benchmarks_at_once(self):
        import argparse
        import botrun
        def settings(seeds):
            args = argparse.Namespace(seeds=seeds, strategy="advisor", budget=None, never_skip=False, resume=None)
            with mock.patch.object(botrun, "commit", lambda: "abc1234"), mock.patch("sys.stderr"):
                botrun.bench_settings(args, argparse.ArgumentParser())
            return args
        self.assertEqual((settings("BAVALL45").deck, settings("BAVANG01").deck), ("ERRATIC", "ANAGLYPH"))
        self.assertEqual((len(settings("").seeds.split(",")), settings("").deck), (45, "RED"))
        with self.assertRaises(SystemExit):
            settings("BAVALL01,BAVANG01")


class Folders(unittest.TestCase):
    def test_a_colab_runs_saved_moments_are_looked_for_here(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(bs, "DATA", Path(d)):
            (Path(d) / "bot-colab-x").mkdir()
            (Path(d) / "bot-colab-x/runs.jsonl").write_text(json.dumps({"seed": "BAVANG02", "states": "/root/bot-colab/shops/BAVANG02-2"}) + "\n")
            self.assertEqual([r["states"] for r in bs.all_runs()], [f"{d}/bot-colab-x/shops/BAVANG02-2"])

    def test_a_run_in_two_folders_is_one_and_the_one_with_its_saved_moments(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(bs, "DATA", Path(d)):
            for folder in ("bot", "bot-windows"):
                (Path(d) / folder).mkdir()
                (Path(d) / folder / "runs.jsonl").write_text(json.dumps({"seed": "BAVANG02", "label": "x", "time": 5, "states": "/home/a/BAVANG02"}) + "\n")
            (Path(d) / "bot-windows/shops/BAVANG02").mkdir(parents=True)
            self.assertEqual([r["states"] for r in bs.all_runs()], [f"{d}/bot-windows/shops/BAVANG02"])


class Busy(unittest.TestCase):
    def test_another_chats_heavy_work_is_seen_and_the_rest_is_not(self):
        love = str(bs.cr.NATIVE / "love/bin/love")
        for argv in (["python3", "tools/botrun.py", "--bench"], ["/usr/bin/cargo", "test"], [love, "Balatro.exe"],
                     ["/x/target/release/deps/shop_picks-1", "--ignored"], ["python3", "tools/checks.py"], ["python3", "tools/livecheck.py", "x.jkr"]):
            self.assertIsNotNone(bs.busy([(1, argv)]), argv)
        for argv in (["bash", "-c", "pgrep -af 'botrun.py|cargo'"], ["balatro-advisor", "ui"], ["Z:\\Balatro.exe"], ["vim", "tools/botrun.py"]):
            self.assertIsNone(bs.busy([(1, argv)]), argv)


class Same(unittest.TestCase):
    def run_of(self, log, advice):
        d = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (d / "a1-r1-000-shop.advice.json").write_text(json.dumps(advice))
        return {"log": log, "ante": 1}, d

    def test_times_apart_a_moves_or_an_answers_difference_is_told(self):
        a = self.run_of(["buy X"], {"options": [{"rank": 1.0}], "elapsed_ms": 5})
        self.assertEqual(bs.differences(a, self.run_of(["buy X"], {"options": [{"rank": 1.0}], "elapsed_ms": 9})), [])
        self.assertIn("log line 0", bs.differences(a, self.run_of(["buy Y"], {"options": [{"rank": 1.0}]}))[0])
        self.assertIn("differs in options", bs.differences(a, self.run_of(["buy X"], {"options": [{"rank": 1.1}]}))[0])


    def test_cards_numbered_from_elsewhere_are_the_same_and_another_order_is_not(self):
        def gs(*ids):
            return {"cards": {"cards": [{"key": k, "id": i} for k, i in zip(("D_Q", "H_8"), ids)]}}
        self.assertEqual(bs.from_one(gs(37, 45)), bs.from_one(gs(179, 187)))
        self.assertNotEqual(bs.from_one(gs(37, 45)), bs.from_one(gs(187, 179)))


class Agents(unittest.TestCase):
    """An LLM's batch: its label, apart from the bot's, and its pack for a machine."""

    def test_botruns_label_is_the_splits_and_no_reader_of_the_bots_batches_takes_it(self):
        import argparse
        import botrun
        import status
        args = argparse.Namespace(seeds="BAVANG02", strategy="agent", budget=None, never_skip=False, resume=None,
                                  agent_model="nano", agent_thinking="high", agent_view="advisor", agent_cli="vibe")
        with mock.patch.object(botrun, "commit", lambda: "abc1234"):
            botrun.bench_settings(args, argparse.ArgumentParser())
        self.assertEqual((args.label, args.strategy), (bs.agent_play.bench_label("abc1234", "nano", "high"), "agent"))
        runs = batch("bench-gold-a", {}, 1, ante=3) + batch(args.label, {"BAVANG03": 900}, 2, ante=8, agent={"model": "nano", "thinking": "high"})
        self.assertEqual(bs.longest_first(["BAVANG01", "BAVANG03"], runs), ["BAVANG01", "BAVANG03"])
        rows = status.bench_rows([{**r, "_machine": "x"} for r in runs])
        self.assertEqual([(r["mean_ante"], r["agent"]) for r in rows], [(3, ""), (8, "nano high")])

    def test_a_run_the_game_crashed_on_is_handed_out_again(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(bs, "DATA", Path(d)), mock.patch("builtins.print"), \
                mock.patch.object(bs, "busy", lambda: "another chat"):
            (Path(d) / "bot").mkdir()
            sp = bs.Split("t")
            sp.begin("t", "c" * 40, [("BAVANG01", None)], [], False, {}, ["nano", "high"])
            t = sp.waiting("pc")
            t["lines"] = 0
            sp.give("pc", t, "this PC")
            (Path(d) / "bot/runs.jsonl").write_text(json.dumps({"seed": "BAVANG01", "label": "t", "void": "the game crashed: x"}) + "\n")
            (sp.dir / f"{t['id']}.exit").write_text("0")
            bs.Pc(sp).step()
            self.assertEqual((t["state"], t["tries"]), ("waiting", 1))


class Machines(unittest.TestCase):
    """Colab's side with the Colab CLI stood in for: `self.alive` is what it lists, `self.answer` what a machine prints."""

    def setUp(self):
        d = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.alive, self.answer, self.asked = set(), "", []
        self.enterContext(mock.patch.multiple(bs, DATA=d, STAGE=d / "stage", sessions=lambda: set(self.alive), ask_for=self.ask_for))
        self.enterContext(mock.patch.multiple(bs.cr, send_parts=mock.DEFAULT, start_setup=mock.DEFAULT,
                                              sh=lambda s, script, timeout: self.answer + "\nstep-done", colab=self.colab))
        self.enterContext(mock.patch("builtins.print"))
        self.sp = bs.Split("t")
        self.sp.begin("t", "c" * 40, [("BAVANG01", None), ("BAVANG02", None)], [], False, {"a": "auto", "b": "auto"})
        self.sp.s.update(checks={"x": "1"}, short="ccccccc")
        self.m = bs.Colab(self.sp, "a", 40)

    def ask_for(self, session, kind, out):
        self.asked.append(kind)
        out.write_text("no machine free")
        if kind != "v5e":
            self.alive.add(session)
        return -1  # its process is over

    def colab(self, *args, **_):
        if args[0] == "stop":
            self.alive = {a for a in self.alive if args[2] not in a}
        return 0, "stopped"

    def step(self, answer=""):
        self.answer = answer
        self.m.step(set(self.alive))

    def machine(self):
        for _ in range(4):  # a v5e asked for, none came, a cpu one asked for, here
            self.step()

    def play(self):
        self.machine()
        self.assertEqual(self.sp.s["machines"]["a"]["kind"], "cpu")  # no v5e was free
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()
        return self.sp.playing("a")

    def test_a_run_lost_with_its_machine_is_the_next_one_handed_out(self):
        t = self.play()
        self.assertEqual(t["seed"], "BAVANG01")
        self.alive.clear()
        self.step()
        self.assertIsNone(self.sp.s["machines"]["a"])
        self.assertEqual((self.sp.waiting("pc")["seed"], t["tries"]), ("BAVANG01", 1))

    def test_a_v5e_not_free_for_one_slot_is_not_asked_for_by_the_other(self):
        self.machine()
        bs.Colab(self.sp, "b", 40).step(set(self.alive))
        self.assertEqual(self.asked, ["v5e", "cpu", "cpu"])

    def test_a_v5e_that_came_after_all_is_stopped_and_another_kind_is_not(self):
        self.machine()
        ours = set(self.alive)
        self.alive |= {"?tpu-1 | Hardware: V5E1", "?gpu-1 | Hardware: L4"}
        bs.stop_strays(self.sp, set(self.alive))
        self.assertEqual(self.alive, ours | {"?gpu-1 | Hardware: L4"})

    def test_a_machine_that_answers_otherwise_gets_no_seed(self):
        self.machine()
        self.step("SETUP-DONE\nCHECK x 2\nHEAD ccccccc")
        self.assertEqual((self.alive, self.sp.left()), (set(), 2))
        self.step()
        self.assertEqual(self.alive, set())  # and none is rented in its place

    def test_a_stop_not_seen_to_work_is_tried_again(self):
        self.play()
        with mock.patch.object(bs, "sessions", lambda: None):
            self.m.drop("done")
        self.assertIsNotNone(self.sp.s["machines"]["a"])
        self.m.drop("done")
        self.assertIsNone(self.sp.s["machines"]["a"])

    def test_past_the_units_no_seed_and_no_machine(self):
        self.machine()
        self.sp.s["machines"]["a"]["rented"] = time.time() - 200 * 3600
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()
        self.assertEqual((self.alive, self.sp.left()), (set(), 2))
        self.sp.s["since"].clear()
        self.step()
        self.assertEqual(self.alive, set())

    def test_a_run_that_keeps_dying_is_given_up(self):
        t = self.play()
        for _ in range(bs.TRIES - 1):
            self.sp.back(t, "died")
            self.sp.give("a", t, "Colab a")
        self.sp.back(t, "died")
        self.assertEqual((t["state"], self.sp.waiting("a")["seed"]), ("failed", "BAVANG02"))
        self.sp.again(["BAVANG01", "BAVANG02", "BAVANG03"], self.sp.s["colab"])  # resumed: it has its tries back, and a new seed joins
        self.assertEqual([(t["seed"], t["state"]) for t in self.sp.s["tasks"]], [(f"BAVANG0{i}", "waiting") for i in (1, 2, 3)])
        self.assertEqual(t["tries"], bs.TRIES)  # its next run's files don't meet the old ones

    def test_a_model_that_is_gone_pauses_the_batch_and_costs_the_seed_no_try(self):
        t = self.play()
        with mock.patch.object(bs.Colab, "bring_home", lambda m, t: "none"):
            self.step("RUN exit=75 pid=1 up= size=9")
        self.assertEqual((t["state"], t.get("spent", 0), self.sp.paused()), ("waiting", 0, True))
        self.step()
        self.assertIsNone(self.sp.playing("a"))
        self.sp.s["since"]["gone"] -= bs.GONE_S
        self.step()
        self.assertEqual(self.sp.playing("a")["seed"], "BAVANG02")  # the other seeds first: an outage uses up no one seed

    def test_a_resume_leaves_out_a_seed_played_outside_the_split(self):
        (bs.DATA / "bot").mkdir()
        (bs.DATA / "bot/runs.jsonl").write_text(json.dumps({"seed": "BAVANG03", "label": "t"}) + "\n")
        self.sp.again(["BAVANG01", "BAVANG03", "BAVANG04"], self.sp.s["colab"])
        self.assertEqual([t["seed"] for t in self.sp.s["tasks"]], ["BAVANG01", "BAVANG02", "BAVANG04"])

    def test_a_resume_doesnt_play_over_a_waiting_or_failed_seed_replayed_outside_the_split(self):
        self.sp.s["tasks"] += [{"seed": "BAVANG03", "slot": None, "state": "done", "tries": 1},
                               {"seed": "BAVANG04", "slot": "a", "state": "waiting", "tries": 0}]  # dealt for the night, its saves still there
        self.sp.s["tasks"][0]["state"] = "failed"
        (bs.DATA / "bot").mkdir()
        (bs.DATA / "bot/runs.jsonl").write_text("".join(json.dumps({"seed": s, "label": "t"} | more) + "\n" for s, more in
                                                        (("BAVANG01", {}), ("BAVANG02", {"void": "cut"}), ("BAVANG03", {}), ("BAVANG04", {}))))
        self.sp.again(["BAVANG01", "BAVANG02", "BAVANG03", "BAVANG04"], self.sp.s["colab"])
        self.assertEqual([t["state"] for t in self.sp.s["tasks"]], ["elsewhere", "waiting", "done", "waiting"])
        self.assertEqual(self.sp.waiting("pc")["seed"], "BAVANG02")

    def test_a_batch_begun_on_this_pc_alone_takes_colabs_machines_when_resumed(self):
        self.sp.s["colab"] = {"a": "none", "b": "none"}
        self.sp.again(["BAVANG01", "BAVANG02"], {"a": "v5e", "b": "none"})
        self.step()
        self.assertEqual(self.sp.s["machines"]["a"]["kind"], "v5e")

    def drained(self, t):
        """The run on the machine ends while it is drained: home, the machine stopped, nothing rented, the rest for this PC."""
        self.step("RUN exit= pid=1 up=yes size=5")
        self.assertEqual((t["state"], len(self.alive)), ("playing", 1))  # its seed isn't cut
        with mock.patch.object(bs.Colab, "bring_home", lambda m, t: t.update(state="done") or "home"):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual((t["state"], self.alive, self.sp.s["machines"]["a"]), ("done", set(), None))
        self.sp.s["since"].clear()
        asked = len(self.asked)
        for _ in range(3):
            self.step()
        self.assertEqual((len(self.asked), self.sp.waiting("pc")["seed"]), (asked, "BAVANG02"))

    def test_a_drained_machine_ends_its_seed_and_goes(self):
        t = self.play()
        bs.drain(self.sp)
        self.drained(t)

    def test_a_resume_without_colab_drains_the_machine_it_still_has(self):
        t = self.play()
        self.sp.again(["BAVANG01", "BAVANG02"], {"a": "none", "b": "none"})
        self.drained(t)

    def test_this_pc_may_nap_once_every_machine_has_its_seed(self):
        self.assertFalse(bs.settled(self.sp))  # none is rented yet
        self.sp.s["colab"]["b"] = "none"
        self.machine()  # in its setup
        self.assertFalse(bs.settled(self.sp))
        self.play()
        self.assertTrue(bs.settled(self.sp))
        self.sp.s["colab"]["b"] = "cpu"
        self.assertFalse(bs.settled(self.sp))
        self.sp.s["since"]["held b"] = bs.time.time() + 600  # Claude's plan has no room for a seed there
        self.assertTrue(bs.settled(self.sp))

    def test_a_drained_machine_with_no_seed_yet_goes_at_once(self):
        self.machine()  # in its setup
        bs.drain(self.sp)
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.assertEqual((self.alive, self.sp.left()), (set(), 2))
        (self.sp.dir / "drain").unlink()
        self.sp.s["since"].clear()
        with mock.patch.object(bs.cr, "send_parts") as sent:
            for _ in range(3):  # asked for, not here yet
                self.step()
            bs.drain(self.sp)
            sent.reset_mock()
            self.step()
        self.assertEqual((self.alive, self.sp.s["machines"]["a"], sent.called), (set(), None, False))

    def test_a_run_lost_on_a_drained_machine_goes_to_this_pc(self):
        t = self.play()
        bs.drain(self.sp)
        self.alive.clear()
        self.step()
        self.step()
        self.assertEqual((self.sp.s["machines"]["a"], self.sp.waiting("pc")), (None, t))

    def test_a_drained_machine_does_not_begin_a_seed_its_start_never_reached(self):
        t = self.play()
        bs.drain(self.sp)
        with mock.patch.object(bs.Colab, "launch") as launch:
            self.step("RUN exit= pid= up= size=")
        self.assertEqual((launch.called, self.alive, self.sp.waiting("pc")), (False, set(), t))

    def test_a_drained_machine_not_seen_to_stop_is_set_up_when_a_resume_wants_it(self):
        for _ in range(3):  # asked for, not here yet
            self.step()
        bs.drain(self.sp)
        with mock.patch.object(bs.cr, "colab", lambda *a, **k: (1, "no answer")):
            self.step()
        self.assertEqual(len(self.alive), 1)
        (self.sp.dir / "drain").unlink()
        self.step()
        self.assertEqual((self.sp.s["machines"]["a"]["phase"], bs.cr.start_setup.called), ("setup", True))

    def test_a_machine_whose_runs_cannot_be_fetched_is_given_up(self):
        t = self.play()
        for _ in range(bs.SILENT_S // bs.POLL_S + 1):
            self.assertEqual(len(self.alive), 1)
            self.step("RUN exit=0 pid=1 up= size=9\nSHA abc")
        self.assertEqual((self.alive, t["state"]), (set(), "waiting"))

    def test_a_pilots_drained_seeds_do_not_hold_it_up_and_come_back(self):
        self.sp.begin("t", "c" * 40, [("BAVANG01", "a")], [], True, {"a": "cpu", "b": "none"})
        bs.drain(self.sp)
        self.step()
        self.assertEqual(self.sp.s["tasks"][0]["state"], "failed")
        self.sp.again(["BAVANG01"], {"a": "cpu", "b": "none"})
        self.assertEqual(self.sp.s["tasks"][0]["state"], "waiting")

    def main(self, *argv):
        """`main` itself on the batch "t", its machines and this PC stood in for; the polls it took."""
        polls = []

        def poll(_):
            polls.append(1)
            self.assertLess(len(polls), 20, "the batch never ends")
            self.answer = "RUN exit=0 pid=1 up= size=9" if len(polls) > 3 else "RUN exit= pid=1 up=yes size=5"

        def pc(p):
            if (t := self.sp.waiting("pc")) and not self.sp.s.get("colab_only"):
                t.update(state="done", won=False, tries=1)
        self.answer = "RUN exit= pid=1 up=yes size=5"
        with mock.patch.object(sys, "argv", ["bench_split.py", *argv]), mock.patch.multiple(bs, prepare=lambda sp: None, git=lambda *a, **k: "c" * 40, start_dashboard=lambda *a: None, Split=lambda label: self.sp), \
                mock.patch.object(bs.agent_play, "bench_label", lambda *a, **k: "t"), mock.patch.object(bs.cr, "start_usage_tracking"), mock.patch.object(bs.time, "sleep", poll), \
                mock.patch.object(bs.Pc, "step", pc), mock.patch.object(bs.Colab, "bring_home", lambda m, t: t.update(state="done", won=False) or "home"):
            bs.main()
        return len(polls)

    def test_a_batch_resumed_without_colab_gets_its_seed_in_play_home_and_ends(self):
        t = self.play()
        self.sp.s.update(agent=["mistral-x", "high"], cli="vibe", account=None)
        self.sp.save()
        (self.sp.dir / "drain").touch()  # an earlier drain's
        self.assertGreater(self.main("--agent-model", "mistral-x", "--seeds", "BAVANG01,BAVANG02", "--colab", "none"), 3)
        self.assertEqual(({x["state"] for x in self.sp.s["tasks"]}, t["on"], self.alive), ({"done"}, "a", set()))
        self.assertFalse(self.sp.draining())

    def test_colab_only_starts_no_seed_here_and_stops_when_no_machine_may_play(self):
        with mock.patch.object(bs, "busy", lambda: None), mock.patch.object(bs.Pc, "start") as start:
            self.sp.s["colab_only"] = True
            bs.Pc(self.sp).step()
            self.assertEqual((start.called, self.sp.nobody()), (False, False))
            self.sp.refuse("a")
            self.assertFalse(self.sp.nobody())  # the other slot still may
            self.sp.refuse("b")
            self.assertTrue(self.sp.nobody())
            self.sp.s["colab_only"] = False  # resumed without it
            bs.Pc(self.sp).step()
            self.assertEqual((start.called, self.sp.nobody()), (True, False))

    def test_a_colab_only_batch_that_is_drained_ends_with_its_seeds_kept(self):
        t = self.play()
        self.sp.s.update(agent=["mistral-x", "high"], cli="vibe", account=None)
        self.sp.save()
        real = bs.Split.again

        def again(sp, *a):
            real(sp, *a)
            bs.drain(sp)
        with mock.patch.object(bs.Split, "again", again):
            self.assertLess(self.main("--agent-model", "mistral-x", "--seeds", "BAVANG01,BAVANG02", "--colab", "cpu", "--colab-only"), 20)
        self.assertEqual((self.alive, sorted(x["state"] for x in self.sp.s["tasks"])), (set(), ["done", "waiting"]))

    def dealt(self, seeds=("BAVANG01", "BAVANG02", "BAVANG03")):
        """The night begins with one machine playing the first seed; what the machine was sent."""
        self.sp.s["tasks"] = [{"seed": s, "slot": None, "state": "waiting", "tries": 0} for s in seeds]
        self.play()
        sent = []
        with mock.patch.object(bs.cr, "sh", lambda s, script, timeout: sent.append(script) or "ALONE\nstep-done"):
            self.assertTrue(bs.deal(self.sp, [self.m, bs.Colab(self.sp, "b", 40)]))
        return sent

    def test_before_the_night_a_machine_gets_the_seeds_left(self):
        self.assertIn("next BAVANG02.a.1 --seeds BAVANG02\nnext BAVANG03.a.1", self.dealt()[1])
        self.assertIsNone(self.sp.waiting("b"))
        with mock.patch.object(bs.Colab, "bring_home", lambda m, t: t.update(state="done") or "home"):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual(self.sp.playing("a")["id"], "BAVANG02.a.1")  # the name the machine plays it under
        self.sp.back(self.sp.playing("a"), "ended with no result")
        self.assertEqual((self.sp.waiting("a")["seed"], self.sp.waiting("b")["seed"]), ("BAVANG03", "BAVANG02"))

    def test_the_nights_shares_take_equally_long_and_a_begun_seed_stays(self):
        tasks = [{"seed": s, "slot": None, "state": "waiting", "tries": 0} for s in ("BAVANG03", "BAVANG04", "BAVANG05", "BAVANG06", "BAVANG07")]
        self.sp.s["tasks"] = tasks + [{"seed": s, "slot": None, "state": "playing", "on": on, "tries": 1, "id": f"{s}.{on}.1", "started": bs.time.time()} for s, on in (("BAVANG01", "a"), ("BAVANG02", "b"))]
        self.sp.s["machines"] = {x: {"session": x, "kind": "cpu", "phase": "ready", "rented": 1} for x in "ab"}
        machines = [self.m, bs.Colab(self.sp, "b", 40)]
        minutes = {"BAVANG01": 100, "BAVANG02": 10, "BAVANG03": 60, "BAVANG04": 50, "BAVANG05": 40, "BAVANG06": 10, "BAVANG07": 10}
        begun, share = "", lambda slot: [t["seed"] for t in self.sp.s["tasks"] if t["slot"] == slot]
        with mock.patch.object(bs, "expected", lambda seeds: minutes), mock.patch.object(bs.cr, "sh", lambda s, script, timeout: (begun if s == "b" else "") + "ALONE\nstep-done"):
            self.assertTrue(bs.deal(self.sp, machines))
            self.assertEqual((share("a"), share("b")), (["BAVANG05"], ["BAVANG03", "BAVANG04", "BAVANG06", "BAVANG07"]))
            begun = "BEGUN BAVANG02.b.1\nBEGUN BAVANG07.b.1\n"
            minutes.update(BAVANG07=200)
            self.assertTrue(bs.deal(self.sp, machines))
            self.assertEqual(self.sp.waiting("b")["seed"], "BAVANG07")  # it plays there already
            self.assertEqual(share("a"), ["BAVANG03", "BAVANG04", "BAVANG05"])

    def test_the_night_waits_for_a_machine_without_its_first_seed(self):
        self.play()
        self.sp.s["machines"]["b"] = {**self.sp.s["machines"]["a"], "session": "other"}
        self.assertFalse(bs.deal(self.sp, [self.m, bs.Colab(self.sp, "b", 40)]))
        self.assertEqual([t["slot"] for t in self.sp.s["tasks"] if t["state"] == "waiting"], [None])

    def test_a_machine_gone_in_the_night_gives_its_seeds_back(self):
        self.dealt()
        self.alive.clear()
        self.step()
        self.assertEqual([(t["seed"], t["slot"], t["state"]) for t in self.sp.s["tasks"]], [(f"BAVANG0{i}", None, "waiting") for i in (1, 2, 3)])

    def test_a_claude_machine_hands_the_plans_token_to_each_run_of_the_night(self):
        root = bs.DATA / "root"
        (root / "split").mkdir(parents=True)
        (root / "play.sh").write_text(f'#!/bin/bash\necho "$1 $CLAUDE_CODE_OAUTH_TOKEN" >> {root}/played; echo 0 > {root}/split/$1.exit\n')
        (root / "play.sh").chmod(0o755)
        (root / "split/BAVANG01.a.1.exit").write_text("0")
        token = root / "token"
        with mock.patch.object(bs.cr, "send_token", create=True), mock.patch.object(bs.Split, "closed", lambda *a: 0):
            self.sp.s["cli"], self.sp.s["account"] = "claude", "secondary"
            script = self.dealt()[1].replace("/root", str(root)).replace(bs.cr.TOKEN_REMOTE, str(token))
        token.write_text("secret")
        bs.subprocess.run(["bash", "-c", script], capture_output=True, timeout=30)
        self.assertEqual((root / "played").read_text().split("\n"), ["BAVANG02.a.1 secret", "BAVANG03.a.1 secret", ""])
        self.assertFalse(token.exists())
        self.assertNotIn("secret", (root / "split/alone.sh").read_text())

    def test_a_dealt_seed_the_machine_began_by_itself_is_not_held_or_started_again(self):
        self.dealt()
        began = self.sp.s["tasks"][1]
        with mock.patch.object(bs.Split, "closed", lambda *a: 9999), mock.patch.object(bs.Colab, "bring_home", lambda m, t: t.update(state="done")), \
                mock.patch.object(bs.Colab, "launch") as launch:
            self.step("RUN exit=0 pid=5 up= size=1\nBEGAN")
        self.assertEqual((began["state"], began["on"], launch.called, len(self.alive)), ("playing", "a", False, 1))

    def test_the_nights_script_plays_one_after_another_and_stops_when_the_model_is_gone(self):
        root = bs.DATA / "root"
        (root / "split").mkdir(parents=True)
        (root / "play.sh").write_text(f"""#!/bin/bash
echo $$ > {root}/split/$1.pid
[ "$1" = BAVANG03.a.1 ] && code={bs.agent_play.GONE} || code=0
echo "$*" >> {root}/played; echo $code > {root}/split/$1.exit
""")
        (root / "play.sh").chmod(0o755)
        (root / "split/BAVANG01.a.1.exit").write_text("0")
        script = self.dealt(("BAVANG01", "BAVANG02", "BAVANG03", "BAVANG04"))[1].replace("/root", str(root))
        out = bs.subprocess.run(["bash", "-c", script], capture_output=True, text=True, timeout=30).stdout
        self.assertIn("ALONE", out)
        self.assertEqual((root / "played").read_text().split("\n"), ["BAVANG02.a.1 --seeds BAVANG02", "BAVANG03.a.1 --seeds BAVANG03", ""])

    def test_drain_colab_reaches_only_a_running_batch(self):
        with self.assertRaises(SystemExit), mock.patch.object(sys, "argv", ["bench_split.py", "--drain-colab"]):
            bs.main()
        self.assertFalse(self.sp.draining())
        old = bs.Split("old")
        old.begin("old", "d" * 40, [], [], False, {"a": "cpu", "b": "cpu"})
        bs.os.utime(old.file, (1, 1))
        with open(bs.DATA / "split/lock", "w") as lock:
            bs.fcntl.flock(lock, bs.fcntl.LOCK_EX)
            with mock.patch.object(sys, "argv", ["bench_split.py", "--drain-colab"]):
                bs.main()
                self.assertEqual((self.sp.draining(), old.draining()), (True, False))
                (self.sp.dir / "drain").unlink()
                self.sp.s["colab"] = {"a": "none", "b": "none"}  # on this PC alone
                self.sp.save()
                bs.main()
                self.assertFalse(self.sp.draining())

    def test_no_pid_that_means_everyone_is_ever_signalled(self):
        with mock.patch.object(bs.os, "killpg") as killpg, mock.patch.object(bs.os, "kill") as kill:
            for pid in (1, 0, -1):
                self.assertRaises(ValueError, bs.Pc(self.sp).kill, pid)
        self.assertFalse(killpg.called or kill.called)

    def test_a_model_gone_for_long_stops_the_batch_until_a_run_comes_home(self):
        self.sp.s["since"]["gones"] = bs.GONE_MAX
        self.assertTrue(self.sp.paused())
        t = self.sp.s["tasks"][0]
        t.update(where="x", id="y")
        self.sp.done(t, {"ante": 1, "won": False, "minutes": 1, "log": [], "ended": "game over"}, "f")
        self.assertFalse(self.sp.gave_up())

    def test_an_aged_machine_ends_its_seed_then_recycles_to_the_same_kind(self):
        self.sp.s["colab"] = {"a": "cpu", "b": "none"}
        self.step()  # cpu asked for and here
        self.step()  # setup
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()  # BAVANG01 launched
        t = self.sp.playing("a")
        old_session = self.sp.s["machines"]["a"]["session"]
        self.sp.s["machines"]["a"]["rented"] = bs.time.time() - bs.MAX_AGE_S - 60
        # Never cut a running seed
        self.step("RUN exit= pid=1 up=yes size=5")
        self.assertEqual((t["state"], self.sp.s["machines"]["a"]["session"]), ("playing", old_session))
        # Once the seed ends, drop the aged machine and immediately ask for a fresh cpu replacement
        with mock.patch.object(bs.Colab, "bring_home", lambda m, x: x.update(state="done") or "home"):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual(t["state"], "done")
        self.assertEqual(self.sp.waiting("a")["seed"], "BAVANG02")
        self.assertEqual(self.sp.s["machines"]["a"]["phase"], "asked")
        self.assertEqual(self.sp.s["machines"]["a"]["kind"], "cpu")
        self.assertNotEqual(self.sp.s["machines"]["a"]["session"], old_session)
        self.assertFalse(bs.settled(self.sp))  # waits for the replacement before a nap
        self.step()  # setup
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()  # BAVANG02 launched on the fresh machine
        self.assertEqual(self.sp.playing("a")["seed"], "BAVANG02")

    def test_an_aged_machine_retries_drop_when_stop_is_not_confirmed(self):
        self.sp.s["colab"] = {"a": "cpu", "b": "none"}
        self.step()
        self.step()
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()
        old_session = self.sp.s["machines"]["a"]["session"]
        self.sp.s["machines"]["a"]["rented"] = bs.time.time() - bs.MAX_AGE_S - 60
        with mock.patch.object(bs.Colab, "bring_home", lambda m, x: x.update(state="done") or "home"), \
                mock.patch.object(bs.cr, "colab", lambda *a, **k: (1, "no answer")):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual(self.sp.s["machines"]["a"]["session"], old_session)  # stop unconfirmed: kept, BAVANG02 not launched
        self.assertIsNone(self.sp.playing("a"))
        self.step()  # stop succeeds now and replacement is asked for
        self.assertNotEqual(self.sp.s["machines"]["a"]["session"], old_session)
        self.assertEqual(self.sp.s["machines"]["a"]["phase"], "asked")

    def test_an_aged_machine_adopts_begun_overnight_seeds_without_losing_later_begun_ones(self):
        self.dealt(("BAVANG01", "BAVANG02", "BAVANG03", "BAVANG04"))
        began2, began3, unbegun4 = self.sp.s["tasks"][1], self.sp.s["tasks"][2], self.sp.s["tasks"][3]
        self.sp.s["machines"]["a"]["rented"] = bs.time.time() - bs.MAX_AGE_S - 60
        scripts = []

        def fake_sh(s, script, timeout):
            scripts.append(script)
            if bs.STOP_ALONE in script:
                return "BEGUN BAVANG02.a.1\nBEGUN BAVANG03.a.1\nstep-done"
            return self.answer + "\nstep-done"

        with mock.patch.object(bs.cr, "sh", fake_sh), mock.patch.object(bs.Colab, "bring_home", lambda m, x: x.update(state="done") or "home"):
            self.step("RUN exit=0 pid=5 up= size=1\nBEGAN")
            self.assertEqual((began2["state"], began2["on"], began3["slot"], unbegun4["slot"]), ("playing", "a", "a", None))
            self.assertTrue(any(bs.STOP_ALONE in s for s in scripts))
            # Next poll: BAVANG02 finishes and BAVANG03 (already begun on the VM) is adopted rather than cut
            self.step("RUN exit=0 pid=6 up= size=1\nBEGAN")
            self.assertEqual((began2["state"], began3["state"], began3["on"], len(self.alive)), ("done", "playing", "a", 1))

    def test_overnight_prefers_fresh_machine_over_aged_one(self):
        tasks = [{"seed": s, "slot": None, "state": "waiting", "tries": 0} for s in ("BAVANG03", "BAVANG04")]
        self.sp.s["tasks"] = tasks + [{"seed": s, "slot": None, "state": "playing", "on": on, "tries": 1, "id": f"{s}.{on}.1", "started": bs.time.time()} for s, on in (("BAVANG01", "a"), ("BAVANG02", "b"))]
        now = bs.time.time()
        self.sp.s["machines"] = {
            "a": {"session": "a", "kind": "cpu", "phase": "ready", "rented": now - bs.MAX_AGE_S - 60},
            "b": {"session": "b", "kind": "cpu", "phase": "ready", "rented": now - 600},
        }
        machines = [self.m, bs.Colab(self.sp, "b", 40)]
        with mock.patch.object(bs.cr, "sh", lambda s, script, timeout: "ALONE\nstep-done"):
            self.assertTrue(bs.deal(self.sp, machines))
        self.assertEqual([t["slot"] for t in tasks], ["b", "b"])

    def test_an_aged_machine_drops_during_short_pause_instead_of_idling(self):
        self.sp.s["colab"] = {"a": "cpu", "b": "none"}
        self.step()
        self.step()
        self.step("SETUP-DONE\nCHECK x 1\nHEAD ccccccc")
        self.step()
        self.sp.s["machines"]["a"]["rented"] = bs.time.time() - bs.MAX_AGE_S - 60
        with mock.patch.object(bs.Split, "closed", lambda *a: 600), \
                mock.patch.object(bs.Colab, "bring_home", lambda m, x: x.update(state="done") or "home"):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual((self.alive, self.sp.s["machines"]["a"]), (set(), None))  # dropped, not held idle or re-rented yet

    def test_a_fresh_machine_under_max_age_is_not_recycled(self):
        t = self.play()
        session = self.sp.s["machines"]["a"]["session"]
        self.sp.s["machines"]["a"]["rented"] = bs.time.time() - bs.MAX_AGE_S + 300
        with mock.patch.object(bs.Colab, "bring_home", lambda m, x: x.update(state="done") or "home"):
            self.step("RUN exit=0 pid=1 up= size=9")
        self.assertEqual((t["state"], self.sp.playing("a")["seed"], self.sp.s["machines"]["a"]["session"]), ("done", "BAVANG02", session))


if __name__ == "__main__":
    unittest.main()
