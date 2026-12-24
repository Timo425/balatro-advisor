#!/usr/bin/env python3
"""A read-only, loopback dashboard for one benchmark batch.

    tools/bench_dash.py attach --split ~/.local/share/balatro-advisor/split/LABEL
    tools/bench_dash.py attach --label bench-gold-123abc --baseline 412d099...
    tools/bench_dash.py list
    tools/bench_dash.py stop --label LABEL

One URL: the token is the same for every dashboard, and a dashboard takes the port
over from one whose batch has ended, so a bookmark goes on to the next batch.  The
page itself finds the finished runs on disk (the bot, each model) and lets the reader
pick which to compare with and draw.  A second URL comes only from a second batch at
the same time, or from asking for --baseline, which adds one run by its exact label
and shows it first, beside a batch that is already on show.

The first URL carries the capability token.  It sets an HttpOnly cookie
whose name contains the actual bound port, then redirects to ``/``; static and API
requests use that cookie.  URLs are printed only here (stdout) and by ``list``.
Runtime files live outside the batch; the token is in the files named ``token``
(0600) and nowhere else.
"""
import argparse
import contextlib
import errno
import hashlib
import hmac
import http.cookies
import http.server
import json
import os
import pathlib
import secrets
import signal
import subprocess
import sys
import threading
import time
import urllib.parse

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bench_data  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parent.parent
STATIC = pathlib.Path(__file__).resolve().parent / "bench_dash_static"
RUNTIME = pathlib.Path(os.environ.get("BAV_DASH_RUNTIME") or pathlib.Path.home() / ".cache/balatro-advisor-dash")
DEFAULT_PORT = 8765


def _read_json(path):
    try:
        value = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
        return value if isinstance(value, dict) else None
    except (OSError, ValueError, TypeError):
        return None


def _write_json(path, value):
    path = pathlib.Path(path)
    temporary = path.with_name(path.name + f".tmp-{os.getpid()}")
    fd = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump(value, f, indent=1, sort_keys=True)
        f.write("\n")
    os.replace(temporary, path)
    path.chmod(0o600)


def _runtime(root=None):
    root = pathlib.Path(root or RUNTIME)
    root.mkdir(parents=True, exist_ok=True, mode=0o700)
    root.chmod(0o700)
    instances = root / "instances"
    instances.mkdir(exist_ok=True, mode=0o700)
    instances.chmod(0o700)
    return root


def _jsonable(value):
    if isinstance(value, pathlib.Path):
        return str(value)
    if isinstance(value, dict):
        return {k: _jsonable(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [_jsonable(v) for v in value]
    return value


def _instance_id(source, data_dir, baseline):
    identity = {"source": _jsonable(source), "data_dir": str(pathlib.Path(data_dir).resolve()),
                "baseline": baseline or "auto"}
    return hashlib.sha256(json.dumps(identity, sort_keys=True).encode()).hexdigest()[:20]


def _pid_alive(pid):
    if not isinstance(pid, int) or pid <= 1:
        return False
    if os.name == "posix":
        try:
            stat = pathlib.Path(f"/proc/{pid}/stat").read_text()
            if stat.rsplit(")", 1)[1].split()[0] == "Z":
                return False
        except (OSError, IndexError):
            pass
    try:
        os.kill(pid, 0)
        return True
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    except OSError:
        return False


def _verified_pid(pid, instance_dir):
    """Only a live process whose own argv names this daemon and instance may be signalled."""
    if not _pid_alive(pid) or os.name != "posix":
        return False
    try:
        argv = pathlib.Path(f"/proc/{pid}/cmdline").read_bytes().decode(errors="replace").split("\0")
    except OSError:
        return False
    script = str(pathlib.Path(__file__).resolve())
    return script in argv and "serve" in argv and str(pathlib.Path(instance_dir).resolve()) in argv


@contextlib.contextmanager
def _instance_lock(path):
    path = pathlib.Path(path)
    with open(path, "a+") as lock:
        os.chmod(path, 0o600)
        if os.name == "posix":
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        else:
            import msvcrt
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_LOCK, 1)
        try:
            yield
        finally:
            if os.name == "posix":
                import fcntl
                fcntl.flock(lock, fcntl.LOCK_UN)
            else:
                import msvcrt
                lock.seek(0)
                msvcrt.locking(lock.fileno(), msvcrt.LK_UNLCK, 1)


def _token(instance_dir):
    try:
        return (pathlib.Path(instance_dir) / "token").read_text(encoding="utf-8").strip()
    except OSError:
        return ""


def _shared_token(root):
    """One capability token for all of this machine's dashboards, made once, so their URL stays the same."""
    path = pathlib.Path(root) / "token"
    if not _token(root):
        # Written whole, then linked into place, so nobody reads half a token.
        path.unlink(missing_ok=True)
        temporary = path.with_name(f"token.tmp-{os.getpid()}-{threading.get_ident()}")
        try:
            with os.fdopen(os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w") as f:
                f.write(secrets.token_urlsafe(32))
            with contextlib.suppress(FileExistsError):
                os.link(temporary, path)
        finally:
            temporary.unlink(missing_ok=True)
    return _token(root)


def _still_playing(config):
    """Whether a running dashboard's batch goes on: not once its runner said it ended or is gone; a dashboard
    attached by hand goes by the batch's files."""
    if not config.get("active"):
        return False
    if config.get("owner_pid"):
        return _pid_alive(config["owner_pid"])
    try:
        return bool(bench_data.load_source(config["source"], config["data_dir"])["active"])
    except Exception:
        return True  # unreadable now: leave it alone


def _free_port(root, port, instance_dir):
    """Stop the dashboard holding this port once its batch has ended; one still playing keeps it."""
    for other_dir, config in _instances(root):
        if (port and config.get("port") == port and config.get("running") and other_dir.resolve() != instance_dir
                and _verified_pid(config.get("pid"), other_dir) and not _still_playing(config)):
            stop_instance(other_dir)


def _url(port, token):
    return f"http://127.0.0.1:{port}/?token={urllib.parse.quote(token, safe='')}"


def _reference(instance_dir, config):
    return {"instance_dir": str(instance_dir), "id": pathlib.Path(instance_dir).name,
            "label": config.get("label"), "port": config.get("port"), "pid": config.get("pid")}


def _print_reference(instance_dir, config):
    token = _token(instance_dir)
    if token and config.get("port"):
        print(f"dashboard {config.get('label', '')}: {_url(config['port'], token)}", flush=True)


def ensure_dashboard(source, label, data_dir=bench_data.DATA, baseline=None, port=DEFAULT_PORT,
                     runtime_dir=None, idle_seconds=1800, active=None, owner_pid=None):
    """Start or reuse one sidecar; any failure is contained and returns None."""
    try:
        root = _runtime(runtime_dir).resolve()
        source = _jsonable(source)
        data_dir = pathlib.Path(data_dir)
        identity = _instance_id(source, data_dir, baseline)
        instance_dir = (root / "instances" / identity).resolve()
        instance_dir.mkdir(exist_ok=True, mode=0o700)
        instance_dir.chmod(0o700)
        with _instance_lock(instance_dir / "lock"):
            instance_path = instance_dir / "instance.json"
            old = _read_json(instance_path) or {}
            if old.get("pid") and _pid_alive(old["pid"]):
                if not _verified_pid(old["pid"], instance_dir):
                    raise RuntimeError("the recorded dashboard pid is not this daemon; leaving it alone")
                token = _token(instance_dir)
                if not token:
                    raise RuntimeError("the running dashboard has no readable capability token")
                old.update(running=True)
                dead_owner = owner_pid is None and old.get("owner_pid") and not _pid_alive(old["owner_pid"])
                if dead_owner:
                    old["owner_pid"] = None
                    try:
                        old["active"] = bool(bench_data.load_source(source, data_dir)["active"])
                    except Exception:
                        old["active"] = False
                if owner_pid is not None:
                    old["owner_pid"] = int(owner_pid)
                if active is not None:
                    old["active"] = bool(active)
                elif "active" not in old:
                    old["active"] = True
                _write_json(instance_path, old)
                _print_reference(instance_dir, old)
                return {**_reference(instance_dir, old), "url": _url(old["port"], token)}
            for name in ("instance.json", "token"):
                (instance_dir / name).unlink(missing_ok=True)
            if active is None:
                try:
                    active = bool(bench_data.load_source(source, data_dir)["active"])
                except Exception:
                    active = False
            config = {"version": 1, "label": label, "source": source, "data_dir": str(data_dir),
                      "baseline": baseline, "port": int(port), "idle_seconds": float(idle_seconds),
                      "active": bool(active), "running": False,
                      "owner_pid": int(owner_pid) if owner_pid is not None else None}
            _write_json(instance_dir / "source.json", config)
            try:
                _free_port(root, int(port), instance_dir)
            except Exception as e:
                print(f"the older dashboard keeps port {port}: {type(e).__name__}: {e}", file=sys.stderr, flush=True)
            token = _shared_token(root)
            fd = os.open(instance_dir / "token", os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            with os.fdopen(fd, "w") as f:
                f.write(token)
            log = open(instance_dir / "daemon.log", "a")
            command = [sys.executable, "-B", str(pathlib.Path(__file__).resolve()), "serve",
                       "--instance-dir", str(instance_dir)]
            kwargs = {"stdin": subprocess.DEVNULL, "stdout": log, "stderr": subprocess.STDOUT,
                      "env": {**os.environ, "PYTHONDONTWRITEBYTECODE": "1"}, "close_fds": True}
            if os.name == "posix":
                kwargs["start_new_session"] = True
            else:
                kwargs["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP | subprocess.DETACHED_PROCESS
            try:
                process = subprocess.Popen(command, **kwargs)
            finally:
                log.close()
            threading.Thread(target=process.wait, daemon=True).start()  # reap on exit; no destructor warning or zombie
            deadline = time.monotonic() + 8
            while time.monotonic() < deadline:
                current = _read_json(instance_path) or {}
                if current.get("running") and current.get("port") and _pid_alive(current.get("pid")):
                    if not _verified_pid(current["pid"], instance_dir):
                        process.terminate()
                        raise RuntimeError("the started dashboard pid failed verification")
                    _print_reference(instance_dir, current)
                    return {**_reference(instance_dir, current), "url": _url(current["port"], token)}
                if process.poll() is not None:
                    try:
                        detail = (instance_dir / "daemon.log").read_text(encoding="utf-8", errors="replace")[-500:]
                    except OSError:
                        detail = ""
                    raise RuntimeError(f"dashboard exited with {process.returncode}: {detail}")
                time.sleep(0.05)
            process.terminate()
            raise RuntimeError("dashboard did not publish its bound port")
    except Exception as e:
        print(f"dashboard not started for {label}: {type(e).__name__}: {e}", file=sys.stderr, flush=True)
        return None


def ensure_for_split(split_dir, data_dir=bench_data.DATA, **kwargs):
    split_dir = pathlib.Path(split_dir).resolve()
    state = bench_data.read_json(split_dir / "state.json") or {}
    return ensure_dashboard({"type": "split", "path": str(split_dir)}, state.get("label") or split_dir.name,
                            data_dir=data_dir, **kwargs)


def ensure_for_local(directory, label, data_dir=bench_data.DATA, **kwargs):
    directory = pathlib.Path(directory).resolve()
    return ensure_dashboard({"type": "label", "label": label, "directory": str(directory)}, label,
                            data_dir=data_dir, **kwargs)


def ensure_for_label(label, data_dir=bench_data.DATA, **kwargs):
    return ensure_dashboard({"type": "label", "label": label}, label, data_dir=data_dir, **kwargs)


def finish_dashboard(reference):
    """Mark a sidecar idle-after-finish; never propagate a dashboard error."""
    if not reference:
        return
    try:
        path = pathlib.Path(reference["instance_dir"]) / "instance.json"
        current = _read_json(path)
        if current:
            current["active"] = False
            _write_json(path, current)
    except Exception as e:
        print(f"dashboard finish marker failed: {type(e).__name__}: {e}", file=sys.stderr, flush=True)


def _instances(runtime_dir=None):
    root = pathlib.Path(runtime_dir or RUNTIME) / "instances"
    if not root.is_dir():
        return []
    return [(path.parent, _read_json(path) or {}) for path in sorted(root.glob("*/instance.json"))]


def list_instances(runtime_dir=None):
    for instance_dir, config in _instances(runtime_dir):
        running = bool(config.get("running") and _verified_pid(config.get("pid"), instance_dir))
        token = _token(instance_dir) if running else ""
        if running and token and config.get("port"):
            print(f"{config.get('label', '')}\t{_url(config['port'], token)}")
        else:
            print(f"{config.get('label', '')}\tstopped\t{instance_dir}")


def stop_instance(instance_dir):
    instance_dir = pathlib.Path(instance_dir).resolve()
    config = _read_json(instance_dir / "instance.json") or {}
    pid = config.get("pid")
    if not _verified_pid(pid, instance_dir):
        raise RuntimeError(f"refusing to signal unverified pid {pid!r}")
    os.kill(pid, signal.SIGTERM)
    deadline = time.monotonic() + 5
    while _pid_alive(pid) and time.monotonic() < deadline:
        time.sleep(0.05)
    if _pid_alive(pid):
        if not _verified_pid(pid, instance_dir):
            raise RuntimeError("dashboard pid changed during stop; not signalling it")
        os.kill(pid, signal.SIGKILL)
    (instance_dir / "token").unlink(missing_ok=True)
    current = _read_json(instance_dir / "instance.json") or config
    current.update(running=False, active=False)
    _write_json(instance_dir / "instance.json", current)
    return config.get("label")


class DashboardServer(http.server.ThreadingHTTPServer):
    daemon_threads = True
    block_on_close = False


class DashboardHandler(http.server.BaseHTTPRequestHandler):
    server_version = "BenchDash/1"
    sys_version = ""

    def log_message(self, *args):
        return  # request paths can contain the initial capability token

    def _reply(self, status, body=b"", content_type="text/plain; charset=utf-8", headers=None):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy", "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:")
        for key, value in (headers or {}).items():
            self.send_header(key, value)
        self.end_headers()
        if body:
            self.wfile.write(body)

    def _authorized(self, path, query):
        token = self.server.token
        supplied = query.get("token") or []
        if supplied:
            if len(supplied) == 1 and hmac.compare_digest(supplied[0], token):
                cookie = f"bench_dash_{self.server.server_port}={token}; Path=/; HttpOnly; SameSite=Strict"
                self._reply(303, headers={"Location": path or "/", "Set-Cookie": cookie})
            else:
                self._reply(403, b"forbidden\n")
            return False
        try:
            cookies = http.cookies.SimpleCookie(self.headers.get("Cookie", ""))
            morsel = cookies.get(f"bench_dash_{self.server.server_port}")
            if morsel and hmac.compare_digest(morsel.value, token):
                return True
        except (http.cookies.CookieError, TypeError):
            pass
        self._reply(403, b"forbidden\n")
        return False

    def do_GET(self):
        self.server.last_request = time.monotonic()
        parsed = urllib.parse.urlsplit(self.path)
        host = self.headers.get("Host", "")
        try:
            hostname = urllib.parse.urlsplit("//" + host).hostname
        except ValueError:
            hostname = None
        if hostname not in ("127.0.0.1", "localhost"):
            self._reply(403, b"forbidden\n")
            return
        query = urllib.parse.parse_qs(parsed.query, keep_blank_values=True)
        if not self._authorized(parsed.path, query):
            return
        if parsed.path == "/api/data":
            try:
                with self.server.payload_lock:
                    payload = bench_data.build_payload(self.server.config["source"],
                                                       baseline=self.server.config.get("baseline"),
                                                       data_dir=self.server.config["data_dir"])
                body = json.dumps(payload, separators=(",", ":"), allow_nan=False).encode()
                self._reply(200, body, "application/json; charset=utf-8")
            except Exception as e:
                print(f"dashboard API: {type(e).__name__}: {e}", file=sys.stderr, flush=True)
                self._reply(500, b'{"error":"data read failed"}', "application/json; charset=utf-8")
            return
        if parsed.path == "/api/health":
            self._reply(200, b'{"ok":true}', "application/json; charset=utf-8")
            return
        files = {"/": ("index.html", "text/html; charset=utf-8"),
                 "/app.js": ("app.js", "text/javascript; charset=utf-8"),
                 "/style.css": ("style.css", "text/css; charset=utf-8")}
        if parsed.path in files:
            name, content_type = files[parsed.path]
            try:
                self._reply(200, (STATIC / name).read_bytes(), content_type)
            except OSError:
                self._reply(404, b"not found\n")
            return
        if parsed.path == "/favicon.ico":
            self._reply(204)
            return
        self._reply(404, b"not found\n")

    def do_POST(self):
        self._reply(405, b"read only\n", headers={"Allow": "GET"})


def create_server(instance_dir, config=None, token=None, requested_port=None):
    """Bind loopback, falling back to an ephemeral port if the requested one is busy."""
    instance_dir = pathlib.Path(instance_dir).resolve()
    config = config or _read_json(instance_dir / "source.json") or {}
    token = token if token is not None else _token(instance_dir)
    if not token:
        raise RuntimeError("missing dashboard capability token")
    requested = int(config.get("port", DEFAULT_PORT) if requested_port is None else requested_port)
    try:
        server = DashboardServer(("127.0.0.1", requested), DashboardHandler)
    except OSError as e:
        if e.errno != errno.EADDRINUSE or requested == 0:
            raise
        server = DashboardServer(("127.0.0.1", 0), DashboardHandler)
    server.config = config
    server.token = token
    server.instance_dir = instance_dir
    server.payload_lock = threading.Lock()
    server.last_request = time.monotonic()
    return server


def serve(instance_dir):
    instance_dir = pathlib.Path(instance_dir).resolve()
    config = _read_json(instance_dir / "source.json") or {}
    if os.name == "posix":
        try:
            os.nice(19)
        except OSError:
            pass
    server = create_server(instance_dir, config)
    instance_path = instance_dir / "instance.json"
    current = {**config, "port": server.server_port, "pid": os.getpid(), "running": True}
    _write_json(instance_path, current)
    idle = float(current.get("idle_seconds", 1800))
    server.timeout = 1
    try:
        while True:
            server.handle_request()
            latest = _read_json(instance_path) or current
            owner = latest.get("owner_pid")
            if owner and not _pid_alive(owner):
                latest["active"] = False  # normal idle timing still runs from the last request
            if not latest.get("running", True):
                break
            if idle > 0 and not latest.get("active") and time.monotonic() - server.last_request > idle:
                break
    finally:
        server.server_close()
        latest = _read_json(instance_path) or current
        latest.update(running=False, active=False)
        _write_json(instance_path, latest)
        (instance_dir / "token").unlink(missing_ok=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    attach = commands.add_parser("attach", help="start or reuse a dashboard for a split or saved label")
    attach.add_argument("--split", type=pathlib.Path)
    attach.add_argument("--label")
    attach.add_argument("--directory", type=pathlib.Path, help="one local bot directory for --label")
    attach.add_argument("--data-dir", type=pathlib.Path, default=bench_data.DATA)
    attach.add_argument("--baseline", help="exact saved label to add and show first, or none (default: the finished runs found on disk)")
    attach.add_argument("--port", type=int, default=DEFAULT_PORT)
    attach.add_argument("--runtime-dir", type=pathlib.Path, default=RUNTIME)
    attach.add_argument("--idle-seconds", type=float, default=1800)
    listing = commands.add_parser("list", help="print running dashboard URLs to stdout")
    listing.add_argument("--runtime-dir", type=pathlib.Path, default=RUNTIME)
    stop = commands.add_parser("stop", help="stop only a verified dashboard process")
    stop.add_argument("--label", required=True)
    stop.add_argument("--runtime-dir", type=pathlib.Path, default=RUNTIME)
    internal = commands.add_parser("serve")
    internal.add_argument("--instance-dir", type=pathlib.Path, required=True)
    args = parser.parse_args(argv)
    if args.command == "serve":
        serve(args.instance_dir)
        return 0
    if args.command == "list":
        list_instances(args.runtime_dir)
        return 0
    if args.command == "stop":
        found = [(d, c) for d, c in _instances(args.runtime_dir) if c.get("label") == args.label]
        if not found:
            print(f"no dashboard instance for {args.label}")
            return 1
        for directory, _ in found:
            try:
                print(f"stopped {stop_instance(directory)}")
            except Exception as e:
                print(f"not stopped: {type(e).__name__}: {e}", file=sys.stderr)
                return 1
        return 0
    if bool(args.split) == bool(args.label):
        parser.error("attach takes exactly one of --split or --label")
    if args.split:
        reference = ensure_for_split(args.split, data_dir=args.data_dir, baseline=args.baseline,
                                     port=args.port, runtime_dir=args.runtime_dir, idle_seconds=args.idle_seconds)
    else:
        source = {"type": "label", "label": args.label}
        if args.directory:
            source["directory"] = str(args.directory.resolve())
        reference = ensure_dashboard(source, args.label, data_dir=args.data_dir, baseline=args.baseline,
                                     port=args.port, runtime_dir=args.runtime_dir, idle_seconds=args.idle_seconds)
    return 0 if reference else 1


if __name__ == "__main__":
    sys.exit(main())
