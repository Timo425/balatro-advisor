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
    return [{"label": label, "seed": s, "minutes": minutes.get(s, 5), "time": at, **more} for s in bs.SEEDS]


class Order(unittest.TestCase):
    def test_the_longest_of_the_last_three_full_batches_first(self):
        runs = (batch("bench-gold-old", {"BAVANG20": 500}, 1) + batch("bench-gold-a", {"BAVANG14": 99}, 2)
                + batch("bench-gold-b", {"BAVANG09": 150}, 3) + batch("bench-gold-c", {"BAVANG14": 1}, 4)
                + batch("bench-gold-c-small", {"BAVANG03": 900}, 5, budget="small")
                + [{"label": "bench-gold-cut", "seed": "BAVANG04", "minutes": 800, "time": 6}])
        self.assertEqual(bs.longest_first(["BAVANG20", "BAVANG14", "BAVANG03", "BAVANG09"], runs),
                         ["BAVANG09", "BAVANG14", "BAVANG03", "BAVANG20"])


class Folders(unittest.TestCase):
    def test_a_colab_runs_saved_moments_are_looked_for_here(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.object(bs, "DATA", Path(d)):
            (Path(d) / "bot-colab-x").mkdir()
            (Path(d) / "bot-colab-x/runs.jsonl").write_text(json.dumps({"seed": "BAVANG02", "states": "/root/bot-colab/shops/BAVANG02-2"}) + "\n")
            self.assertEqual([r["states"] for r in bs.all_runs()], [f"{d}/bot-colab-x/shops/BAVANG02-2"])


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

    def test_a_batch_begun_on_this_pc_alone_takes_colabs_machines_when_resumed(self):
        self.sp.s["colab"] = {"a": "none", "b": "none"}
        self.sp.again(["BAVANG01", "BAVANG02"], {"a": "v5e", "b": "none"})
        self.step()
        self.assertEqual(self.sp.s["machines"]["a"]["kind"], "v5e")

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


if __name__ == "__main__":
    unittest.main()
