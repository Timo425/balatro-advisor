"""Colab compute-unit sampling: parsing, sidecar writes, and complete failure isolation.
Run: python3 -B -m unittest tests.test_colab_run
"""
import json
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import colab_run as cr  # noqa: E402


OUTPUT = "Current balance: 93.25 compute units\nUsage rate: 3.43/hr\nActive assignments: 2"


class Parsing(unittest.TestCase):
    def test_the_installed_cli_shape(self):
        self.assertEqual(cr.parse_colab_usage(OUTPUT),
                         {"balance": 93.25, "rate_per_hr": 3.43, "active_assignments": 2})

    def test_changed_missing_and_nonfinite_shapes_are_rejected(self):
        for output in (None, "", "auth required", OUTPUT.replace("Active assignments:", "Assignments:"),
                       OUTPUT.replace("93.25", "9" * 400)):
            with self.subTest(output=output):
                self.assertIsNone(cr.parse_colab_usage(output))


class Sampling(unittest.TestCase):
    def test_a_sample_appends_only_compact_numeric_json_and_never_logs_output(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / "fresh" / "nested" / cr.USAGE_SIDECAR
            with mock.patch.object(cr, "colab", return_value=(0, OUTPUT + "\nOAuth token=never-log-this")) as cli, \
                    mock.patch.object(cr.time, "time", return_value=1_800_000_000.25), \
                    mock.patch("builtins.print") as printer:
                self.assertTrue(cr.sample_colab_usage(path))
            self.assertTrue(cli.call_args.kwargs["null_stdin"])
            self.assertEqual(json.loads(path.read_text()), {"ts": 1_800_000_000.25, "balance": 93.25,
                                                             "rate_per_hr": 3.43, "active_assignments": 2})
            self.assertNotIn("never-log-this", path.read_text())
            self.assertNotIn(": ", path.read_text())
            printer.assert_not_called()

    def test_cli_auth_parse_timeout_and_write_failures_are_contained(self):
        cases = (("missing", FileNotFoundError("colab")),
                 ("timeout", subprocess.TimeoutExpired("colab", 0.01)),
                 ("auth", (1, "OAuth token=never-log-this")),
                 ("parse", (0, "not a usage report")))
        for name, effect in cases:
            with self.subTest(name=name), tempfile.TemporaryDirectory() as d, \
                    mock.patch.object(cr, "colab") as cli, mock.patch("builtins.print") as printer:
                if isinstance(effect, BaseException):
                    cli.side_effect = effect
                else:
                    cli.return_value = effect
                path = Path(d) / "colab_usage.jsonl"
                self.assertFalse(cr.sample_colab_usage(path, timeout=0.01))
                self.assertFalse(path.exists())
                printer.assert_not_called()
        with tempfile.TemporaryDirectory() as d, mock.patch.object(cr, "colab", return_value=(0, OUTPUT)), \
                mock.patch("pathlib.Path.open", side_effect=OSError("read-only")):
            self.assertFalse(cr.sample_colab_usage(Path(d) / "colab_usage.jsonl"))

    def test_wrapper_isolates_usage_stdin_without_changing_exec_input(self):
        with mock.patch.object(cr.subprocess, "run") as run:
            run.return_value = subprocess.CompletedProcess([], 0, "ok", "")
            self.assertEqual(cr.colab("usage", null_stdin=True), (0, "ok"))
            self.assertEqual(run.call_args.kwargs["stdin"], subprocess.DEVNULL)
            self.assertNotIn("input", run.call_args.kwargs)
            self.assertEqual(cr.colab("exec", stdin="%%bash\n"), (0, "ok"))
            self.assertEqual(run.call_args.kwargs["input"], "%%bash\n")
            self.assertNotIn("stdin", run.call_args.kwargs)

    def test_detached_final_sample_is_stdio_null_and_never_waited(self):
        with mock.patch.object(cr.subprocess, "Popen") as popen:
            self.assertTrue(cr.spawn_usage_sample("sidecar", timeout=0.05))
            command = popen.call_args.args[0]
            self.assertEqual(command[1:3], [str(Path(cr.__file__).resolve()), "--usage-sample-only"])
            self.assertEqual(command[3:], ["sidecar", "0.05"])
            options = popen.call_args.kwargs
            self.assertEqual((options["stdin"], options["stdout"], options["stderr"]),
                             (subprocess.DEVNULL, subprocess.DEVNULL, subprocess.DEVNULL))
            self.assertTrue(options["start_new_session"])
            popen.return_value.wait.assert_not_called()
        with mock.patch.object(cr.subprocess, "Popen", side_effect=OSError("no process")):
            self.assertFalse(cr.spawn_usage_sample("sidecar"))

    def test_usage_sidecar_is_excluded_from_roundtrip_copies(self):
        with tempfile.TemporaryDirectory() as d:
            source, dest = Path(d) / "source", Path(d) / "dest"
            source.mkdir()
            (source / "runs.jsonl").write_text("remote\n")
            (source / cr.USAGE_SIDECAR).write_text("stale\n")
            cr.shutil.copytree(source, dest, ignore=cr.USAGE_IGNORE)
            self.assertTrue((dest / "runs.jsonl").is_file())
            self.assertFalse((dest / cr.USAGE_SIDECAR).exists())
            (dest / cr.USAGE_SIDECAR).write_text("local-new\n")
            cr.shutil.copytree(source, dest, dirs_exist_ok=True, ignore=cr.USAGE_IGNORE)
            self.assertEqual((dest / cr.USAGE_SIDECAR).read_text(), "local-new\n")

    def test_tracking_start_registration_is_also_contained(self):
        tracker = mock.Mock()
        tracker.start.return_value = tracker
        with mock.patch.object(cr, "UsageTracker", return_value=tracker), \
                mock.patch.object(cr.atexit, "register") as register:
            self.assertIs(cr.start_usage_tracking("unused"), tracker)
            register.assert_called_once_with(tracker.close)
        with mock.patch.object(cr, "UsageTracker", side_effect=OSError("no threads")):
            self.assertIsNone(cr.start_usage_tracking("unused"))


class Tracker(unittest.TestCase):
    def assertStopped(self, tracker):
        deadline = time.monotonic() + 1
        while tracker._thread and tracker._thread.is_alive() and time.monotonic() < deadline:
            time.sleep(0.005)
        self.assertFalse(tracker._thread.is_alive())

    def test_start_and_close_do_not_wait_for_a_blocked_cli(self):
        started, release = threading.Event(), threading.Event()
        def slow(_path, timeout):
            started.set()
            release.wait(2)
            return True
        tracker = cr.UsageTracker("unused", interval=60, timeout=0.05)
        with mock.patch.object(cr, "sample_colab_usage", side_effect=slow), \
                mock.patch.object(cr, "spawn_usage_sample") as final:
            before = time.monotonic()
            tracker.start()
            self.assertLess(time.monotonic() - before, 0.5)
            self.assertTrue(started.wait(0.5))
            before = time.monotonic()
            tracker.close()  # the worker is still blocked: close must not join it
            self.assertLess(time.monotonic() - before, 0.5)
            final.assert_called_once_with(tracker.path, timeout=tracker.timeout)
            release.set()
            self.assertStopped(tracker)

    def test_periodic_sampling_and_idempotent_close(self):
        calls, second = [], threading.Event()
        def fake(_path, timeout):
            calls.append(time.monotonic())
            if len(calls) == 2:
                second.set()
            return True
        tracker = cr.UsageTracker("unused", interval=0.01, timeout=0.05)
        with mock.patch.object(cr, "sample_colab_usage", side_effect=fake), \
                mock.patch.object(cr, "spawn_usage_sample") as final:
            tracker.start()
            self.assertTrue(second.wait(1))
            tracker.close()
            tracker.close()
            final.assert_called_once_with(tracker.path, timeout=tracker.timeout)
            self.assertStopped(tracker)
            count = len(calls)
            time.sleep(0.02)
        self.assertGreaterEqual(count, 2)
        self.assertEqual(len(calls), count)

    def test_an_idle_close_spawns_one_detached_final_sample(self):
        calls, waiting = [], threading.Event()
        tracker = cr.UsageTracker("unused", interval=60, timeout=0.05)
        original_wait = tracker._wake.wait
        def wait(timeout):
            waiting.set()
            return original_wait(timeout)
        tracker._wake.wait = wait
        with mock.patch.object(cr, "sample_colab_usage", side_effect=lambda *args, **kwargs: calls.append(1) or True), \
                mock.patch.object(cr, "spawn_usage_sample") as final:
            tracker.start()
            self.assertTrue(waiting.wait(0.5))
            tracker.close()
            tracker.close()
            final.assert_called_once_with(tracker.path, timeout=tracker.timeout)
            self.assertStopped(tracker)
        self.assertEqual(len(calls), 1)  # start in the worker; exit in the detached child


if __name__ == "__main__":
    unittest.main()
