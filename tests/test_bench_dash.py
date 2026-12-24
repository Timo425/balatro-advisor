"""HTTP capability, cookie, and failure-isolation tests; all state is temporary.
Run: python3 -B -m unittest tests.test_bench_dash
"""
import contextlib
import hashlib
import http.client
import io
import json
import os
import socket
import sys
import tempfile
import threading
import time
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "tools"))
import bench_dash as dash  # noqa: E402


class HttpFixture(unittest.TestCase):
    def setUp(self):
        self.temp = self.enterContext(tempfile.TemporaryDirectory())
        root = Path(self.temp)
        self.bot = root / "bot"
        self.bot.mkdir()
        (self.bot / "runs.jsonl").write_text("")
        self.instance = root / "instance"
        self.instance.mkdir()
        self.token = "test-capability-token"
        self.config = {"label": "bench-gold-test", "source": {"type": "label", "label": "bench-gold-test", "directory": str(self.bot)},
                       "data_dir": str(root), "baseline": "none", "port": 0, "active": True}
        self.server = dash.create_server(self.instance, self.config, self.token, requested_port=0)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        self.thread.start()
        self.addCleanup(self.server.server_close)
        self.addCleanup(self.server.shutdown)
        self.addCleanup(self.thread.join, 2)

    def request(self, path, cookie=None, host=None, method="GET"):
        connection = http.client.HTTPConnection("127.0.0.1", self.server.server_port, timeout=3)
        headers = {}
        if cookie:
            headers["Cookie"] = cookie
        if host:
            headers["Host"] = host
        connection.request(method, path, headers=headers)
        response = connection.getresponse()
        body = response.read()
        result = response.status, dict(response.getheaders()), body
        connection.close()
        return result

    def test_initial_token_sets_a_port_scoped_httponly_cookie_for_all_reloads(self):
        status, headers, _ = self.request("/?token=" + self.token)
        self.assertEqual(status, 303)
        self.assertEqual(headers["Location"], "/")
        set_cookie = headers["Set-Cookie"]
        self.assertIn(f"bench_dash_{self.server.server_port}=", set_cookie)
        self.assertIn("HttpOnly", set_cookie)
        self.assertIn("SameSite=Strict", set_cookie)
        self.assertIn("Path=/", set_cookie)
        cookie = set_cookie.split(";", 1)[0]
        for path, marker in (("/", b"Benchmark dashboard"), ("/app.js", b"fetch"), ("/style.css", b"seed-grid")):
            status, _, body = self.request(path, cookie)
            self.assertEqual(status, 200, path)
            self.assertIn(marker, body)
        status, _, body = self.request("/api/data", cookie)
        self.assertEqual(status, 200)
        self.assertEqual(json.loads(body)["batch"]["label"], "bench-gold-test")
        self.assertEqual(self.request("/")[0], 403)
        self.assertEqual(self.request("/?token=wrong")[0], 403)
        self.assertEqual(self.request("/", "bench_dash_1=wrong")[0], 403)
        self.assertEqual(self.request("/", cookie, host="evil.example")[0], 403)
        self.assertEqual(self.request("/api/data", cookie, method="POST")[0], 405)

    def test_a_busy_requested_port_falls_back_without_touching_the_first_server(self):
        other = dash.create_server(self.instance, self.config, self.token, requested_port=self.server.server_port)
        self.addCleanup(other.server_close)
        self.assertNotEqual(other.server_port, self.server.server_port)
        self.assertEqual(self.request("/api/health", self._cookie())[0], 200)

    def _cookie(self):
        status, headers, _ = self.request("/?token=" + self.token)
        self.assertEqual(status, 303)
        return headers["Set-Cookie"].split(";", 1)[0]


class Lifecycle(unittest.TestCase):
    def test_spawn_failure_is_contained_and_writes_no_url_to_runtime_metadata(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            bot.mkdir()
            (bot / "runs.jsonl").write_text("")
            errors = io.StringIO()
            with mock.patch.object(dash.subprocess, "Popen", side_effect=OSError("no spawn")), contextlib.redirect_stderr(errors):
                reference = dash.ensure_for_local(bot, "bench-gold-test", data_dir=root,
                                                  runtime_dir=root / "runtime", port=0, active=True)
            self.assertIsNone(reference)
            self.assertIn("no spawn", errors.getvalue())
            for path in (root / "runtime").rglob("*"):
                if path.is_file() and path.name != "token":
                    self.assertNotIn("http://", path.read_text(errors="replace"))

    def test_stop_refuses_a_pid_that_is_not_the_verified_daemon(self):
        with tempfile.TemporaryDirectory() as d:
            instance = Path(d) / "instance"
            instance.mkdir()
            (instance / "instance.json").write_text(json.dumps({"pid": os.getpid(), "running": True, "label": "x"}))
            with mock.patch.object(dash.os, "kill") as kill:
                with self.assertRaises(RuntimeError):
                    dash.stop_instance(instance)
            self.assertTrue(all(call.args[1] == 0 for call in kill.call_args_list))  # liveness probes only, never SIGTERM/SIGKILL

    def test_real_sidecar_prints_url_only_to_stdout_and_list_and_stops_its_own_pid(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            bot.mkdir()
            runs = bot / "runs.jsonl"
            runs.write_text("")
            before = hashlib.sha256(runs.read_bytes()).hexdigest()
            output = io.StringIO()
            reference = None
            try:
                with contextlib.redirect_stdout(output):
                    reference = dash.ensure_for_local(bot, "bench-gold-test", data_dir=root,
                                                      runtime_dir=root / "runtime", port=0, active=True, idle_seconds=0)
                self.assertIsNotNone(reference, "sidecar did not start")
                self.assertIn(reference["url"], output.getvalue())
                token = (Path(reference["instance_dir"]) / "token").read_text()
                for name in ("source.json", "instance.json", "daemon.log"):
                    text = (Path(reference["instance_dir"]) / name).read_text(errors="replace")
                    self.assertNotIn(token, text, name)
                    self.assertNotIn("http://", text, name)
                listed = io.StringIO()
                with contextlib.redirect_stdout(listed):
                    dash.list_instances(root / "runtime")
                self.assertIn(reference["url"], listed.getvalue())
                self.assertEqual(hashlib.sha256(runs.read_bytes()).hexdigest(), before)
            finally:
                if reference:
                    with contextlib.suppress(Exception):
                        dash.stop_instance(reference["instance_dir"])
            if reference:
                self.assertFalse(dash._pid_alive(reference["pid"]))

    def test_a_launcher_that_disappears_does_not_leave_an_immortal_sidecar(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            bot.mkdir()
            (bot / "runs.jsonl").write_text("")
            owner = 999999
            while dash._pid_alive(owner):
                owner += 1
            reference = None
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    reference = dash.ensure_for_local(bot, "bench-gold-test", data_dir=root,
                                                      runtime_dir=root / "runtime", port=0, active=True,
                                                      idle_seconds=0.2, owner_pid=owner)
                self.assertIsNotNone(reference)
                deadline = time.monotonic() + 5
                while dash._pid_alive(reference["pid"]) and time.monotonic() < deadline:
                    time.sleep(0.05)
                self.assertFalse(dash._pid_alive(reference["pid"]))
                self.assertFalse((Path(reference["instance_dir"]) / "token").exists())
            finally:
                if reference and dash._pid_alive(reference["pid"]):
                    with contextlib.suppress(Exception):
                        dash.stop_instance(reference["instance_dir"])

    def test_reattach_clears_a_dead_owner_and_keeps_the_normal_idle_window(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            bot.mkdir()
            (bot / "runs.jsonl").write_text("")
            owner = 999999
            while dash._pid_alive(owner):
                owner += 1
            first = second = None
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    first = dash.ensure_for_local(bot, "bench-gold-test", data_dir=root,
                                                  runtime_dir=root / "runtime", port=0, active=True,
                                                  idle_seconds=5, owner_pid=owner)
                    second = dash.ensure_for_local(bot, "bench-gold-test", data_dir=root,
                                                   runtime_dir=root / "runtime", port=0, idle_seconds=5)
                self.assertIsNotNone(first)
                self.assertIsNotNone(second)
                self.assertEqual(first["pid"], second["pid"])
                time.sleep(1.5)  # no owner-death fast-forward; the five-second idle window remains
                self.assertTrue(dash._pid_alive(second["pid"]))
                instance = dash._read_json(Path(second["instance_dir"]) / "instance.json")
                self.assertIsNone(instance["owner_pid"])
                self.assertFalse(instance["active"])
            finally:
                for reference in {id(first): first, id(second): second}.values():
                    if reference and dash._pid_alive(reference["pid"]):
                        with contextlib.suppress(Exception):
                            dash.stop_instance(reference["instance_dir"])

    def test_a_batch_that_ended_or_lost_its_runner_gives_the_port_up(self):
        waiting = mock.patch.object(dash.bench_data, "load_source", return_value={"active": True})
        with waiting:  # seeds left over, as after a stop on the week's limit
            by_hand = {"source": {}, "data_dir": "."}
            self.assertFalse(dash._still_playing({**by_hand, "active": False}))
            self.assertTrue(dash._still_playing({**by_hand, "active": True}))
            self.assertTrue(dash._still_playing({**by_hand, "active": True, "owner_pid": os.getpid()}))
            with mock.patch.object(dash, "_pid_alive", return_value=False):
                self.assertFalse(dash._still_playing({**by_hand, "active": True, "owner_pid": 999999}))

    def test_one_url_goes_on_to_the_next_batch_but_a_batch_still_playing_keeps_its_port(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            bot = root / "bot"
            bot.mkdir()
            (bot / "runs.jsonl").write_text("")
            with socket.socket() as probe:
                probe.bind(("127.0.0.1", 0))
                port = probe.getsockname()[1]
            made = []

            def start(label, **kwargs):
                with contextlib.redirect_stdout(io.StringIO()):
                    reference = dash.ensure_for_local(bot, label, data_dir=root, runtime_dir=root / "runtime",
                                                      port=port, active=True, owner_pid=os.getpid(), **kwargs)
                self.assertIsNotNone(reference)
                made.append(reference)
                return reference

            try:
                first = start("bench-gold-first")
                self.assertEqual(first["port"], port)
                beside = start("bench-gold-beside")
                self.assertNotEqual(beside["port"], port)
                self.assertTrue(dash._pid_alive(first["pid"]))
                dash.finish_dashboard(first)
                later = start("bench-gold-later")
                self.assertEqual(later["url"], first["url"])
                self.assertFalse(dash._pid_alive(first["pid"]))
                self.assertTrue(dash._pid_alive(beside["pid"]))
                self.assertEqual((root / "runtime/token").stat().st_mode & 0o777, 0o600)
                dash.stop_instance(later["instance_dir"])
                self.assertEqual(start("bench-gold-later")["url"], first["url"])  # stopped and started: the same again
            finally:
                for reference in made:
                    with contextlib.suppress(Exception):
                        dash.stop_instance(reference["instance_dir"])


if __name__ == "__main__":
    unittest.main()
