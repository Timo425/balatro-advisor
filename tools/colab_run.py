#!/usr/bin/env python3
"""Plays `tools/botrun.py` on a rented Google Colab machine instead of this one, and brings the runs home.

    tools/colab_run.py -- --seeds BAVANG02 --deck ANAGLYPH --stake GOLD -v
    tools/colab_run.py -- --seeds BAVANG02 --deck ANAGLYPH --stake GOLD --strategy agent --agent-model mistral-5-0-nano -v
    tools/colab_run.py -- --seeds BAVANG02 --deck ANAGLYPH --stake GOLD --strategy agent --agent-cli claude --agent-model claude-haiku-5-5 -v
    tools/colab_run.py --models gpt-6-luna,gpt-6.1-terra -- --seeds BAVANG02 --deck ANAGLYPH --stake GOLD --strategy agent --agent-cli codex -v
    tools/colab_run.py --check-claude      # a plain CPU machine: is the Claude token accepted? (`claude -p ok`), then stopped
    tools/colab_run.py --attach            # after a suspend or in a new chat: watch the running one, pull, stop
    tools/colab_run.py --stop              # pull what's there and stop the machine, whatever state the run is in

Everything after `--` goes to botrun as it is; `--game native` is added. `--models a,b,c` plays one agent run
per model in a row on the one machine (one setup, one sign-in: a CLI's sign-in is its account's, the model a
flag), each with `--agent-model` set and the model added to the label; every run, of a series or of several
`--seeds`, is pulled home as it ends. A benchmark batch shared with this PC: tools/bench_split.py. The machine is a TPU v5e one by
default (24 cores, about 2x the main PC on CPU work, 3.43 compute units/h; its TPU unused), `--machine cpu`
the high-RAM CPU one (8 cores, 0.26 units/h); at most two machines run at once on the owner's plan
(vault AI/Agentic/colab.md has the measurements). It needs the official Colab CLI signed in
(`uv tool install google-colab-cli`, then any `colab` command signs in) and this machine's native setup
(`--game native` working here: vault Arvutimängud/Balatro/advisor-second-machine.md §9).

What it does: packs the native game (LÖVE, Lovely, the bot's mods with their patch folders but not
Lovely's own logs), the bot's save folder (profile 3), the game file and, for `--strategy agent`, Mistral
Vibe's config with the owner's Vibe key and the Vibe runner (BAV_VIBE_RUN's folder); uploads them
straight to the machine (never Drive or a repo); builds the advisor there from this checkout's commit
(pushed first: the machine clones it from GitHub); runs botrun detached; polls every 3 minutes; when it
ends, pulls the machine's run folder into ~/.local/share/balatro-advisor/bot-colab-<session>/ (a
machine's own bot-<machine>/ folder, read by botcheck and status.py like the laptops') and stops the
machine. That folder is uploaded first, so a run's number and runs.jsonl go on from the session name's
last run; two machines at once need two session names (`--session`), so their runs never collide.

Claude Code as the agent (`--agent-cli claude`): the machine gets the CLI at this PC's version and the
token `claude setup-token` made (one year; the documented sign-in for a machine with no browser), one per
account in this PC's keyring (`secret-tool lookup service balatro-advisor key claude-code-oauth-token
account main|secondary`; to replace one, `secret-tool store` with the same attributes). A run
uses the account of the chat that starts it (main: ~/.claude-main, secondary: ~/.claude), and a chat that names the
other with `--claude-account` is refused (`claude_account`): no chat spends the other subscription, whichever has
quota left. Every run of a task stays on its account, a benchmark split over several calls of this tool included; when
that account runs out, the task waits for its quota or stops. The token never
goes into a command: the Colab CLI logs every exec cell's code and output on this PC
(~/.config/colab-cli/history/), so it travels as an uploaded file from RAM to RAM (/dev/shm on both ends;
an upload logs only its paths), and the run script reads it into botrun's environment as
CLAUDE_CODE_OAUTH_TOKEN and deletes it before botrun starts (ANTHROPIC_API_KEY and ANTHROPIC_AUTH_TOKEN
unset; cli_session never passes --bare, which ignores the token). A pull holding the token is refused.
Antigravity (`--agent-cli agy`) and Codex (`--agent-cli codex`) sign in on each machine, with the owner's own
account (the plan's quota, not API billing), as the user `agent` that runs them: after setup the tool starts
`agy login --no-browser` or `codex login --device-auth` there and prints a line starting "SIGN-IN:" with the
link (and Codex's one-time code, entered on OpenAI's page; device-code sign-in must be on in ChatGPT's
Security settings). Antigravity then wants the code its page shows back: typed here when this runs in a
terminal, else put in /dev/shm/bav-login-code on this PC (the tool waits 15 minutes; a chat writes it from
the owner's private input). The code goes over like the Claude token. The CLI keeps its login in its own
files on the machine (`~agent/.gemini`, `~agent/.codex`), gone with it and never pulled.

The machine's disk is gone once Colab takes it back, and on the owner's plan nothing keeps a machine
alive for long without a client: pull before suspending this PC for long (`--stop`), or `--attach` after.

Vibe's sandbox (bwrap, vibe_run.py) needs namespaces Colab doesn't allow. On the machine a stand-in
`bwrap` runs Vibe as the unprivileged user `agent`, which can read the machine but write only its Vibe
home, its working folder and /tmp: the read-only part of the sandbox. The hidden folders don't exist
there (no saved runs, fixtures or history are uploaded but the Colab run folder, which holds only
finished runs). The run's label says `colab`.

An LLM run (`--strategy agent`) gets a row in the vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md`,
"LLM runs outside the benchmark", by the chat that ran it (the repo CLAUDE.md's rule); the tool says so at the end.

Never `pkill -f` on the machine: it matched the notebook cell's own shell once and Colab reset the
machine (2026-12-18).
"""
import argparse
import atexit
import json
import math
import os
import pathlib
import re
import shlex
import shutil
import subprocess
import sys
import tarfile
import tempfile
import threading
import time

REPO = pathlib.Path(__file__).resolve().parent.parent
HOME = pathlib.Path.home()
DATA = HOME / ".local/share/balatro-advisor"
NATIVE = DATA / "native"
SAVE = HOME / ".local/share/love/BalatroBot"
DEST = None  # DATA / bot-colab-<session>: set in main()
STAGE = HOME / ".cache/balatro-advisor-colab"
VIBE_RUN = pathlib.Path(os.environ.get("BAV_VIBE_RUN") or "/media/timo/Storage/Proton Drive/Obsidian/Obsidian hoidla/AI/Agentic/skills/fan-out-review/vibe_run.py")
# the version vibe_run.py runs on this PC (the newest T3 Code ships), so every machine's agent is the same one
VIBE_VERSION = max((p.name for p in (HOME / ".t3/tools/mistral-vibe").glob("[0-9]*")), default="3.2.8",
                   key=lambda v: [int(n) for n in v.split(".") if n.isdigit()])
SESSION = "bavrun"
PROBE = False  # --probe
POLL_S = 180
USAGE_INTERVAL_S = 180
USAGE_TIMEOUT_S = 5
USAGE_SIDECAR = "colab_usage.jsonl"
USAGE_IGNORE = shutil.ignore_patterns(USAGE_SIDECAR)
DASH_REFERENCES = {}
DASH_DISABLED = False
DASH_PORT = 8765
DASH_REGISTERED = False

SETUP = r"""#!/bin/bash
# The machine's setup, run detached; its log is /root/setup.log, its last line SETUP-DONE or SETUP-FAILED.
set -x
fail() { echo SETUP-FAILED; exit 1; }
apt-get update -qq; apt-get install -y -qq libegl1 libgl1-mesa-dri libgles2 libopenal1 >/dev/null
chmod 711 /root  # passable to the agents' users (the advisor, Vibe), not listable
curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal || fail
cd /root && git clone -q https://github.com/Timo425/balatro-advisor.git && cd balatro-advisor && git checkout -q {commit} || fail
/root/.cargo/bin/cargo install -q --path crates/cli || fail
if [ -d /root/.vibe ]; then
  uv tool install mistral-vibe=={vibe} || fail
  mkdir -p /root/.t3/tools/mistral-vibe/{vibe}/linux-x86_64
  ln -sf /root/.local/share/uv/tools/mistral-vibe/bin/vibe-acp /root/.t3/tools/mistral-vibe/{vibe}/linux-x86_64/vibe-acp
  chmod -R o+rX /root/.local/share/uv
fi
for c in vibe claude agy codex; do  # each CLI runs as its own user, its home closed to the others
  [ -f /root/want-$c ] || continue
  id agent-$c >/dev/null 2>&1 || useradd -m -s /bin/bash agent-$c || fail
  chmod 700 /home/agent-$c
done
if [ -d /root/.vibe ]; then  # the Vibe key: its user's only (vibe_run, as root, copies it into each run's home)
  chown -R agent-vibe:agent-vibe /root/.vibe && chmod -R go-rwx /root/.vibe || fail
fi
if [ -f /root/want-agy ]; then  # installed as its user, who signs in and runs it
  su - agent-agy -c 'curl -fsSL https://antigravity.google/cli/install.sh | bash' >/dev/null || fail
  ln -sf /home/agent-agy/.local/bin/agy /usr/local/bin/agy; agy --version || fail
fi
if [ -f /root/want-codex ]; then
  su - agent-codex -c 'curl -fsSL https://chatgpt.com/codex/install.sh | sh' >/dev/null || fail
  ln -sf "$(ls /home/agent-codex/.codex/packages/standalone/releases/*/bin/codex | tail -1)" /usr/local/bin/codex; codex --version || fail
fi
if [ -f /root/want-claude ]; then
{claude_install}
fi
if [ -f /root/bwrap-standin.py ]; then  # an agent run: the sandbox's stand-in
  chmod -R o+rX /root/.cargo/bin /root/.rustup
  install -m 755 /root/bwrap-standin.py /usr/local/bin/bwrap
  # the repo too: its docs name what happened on the benchmark's seeds
  chmod -R go-rwx /root/balatro-advisor /root/game /root/.local/share/love /root/*.log /root/*.tgz 2>/dev/null
  for u in /home/agent-*; do su "$(basename $u)" -s /bin/bash -c 'touch /root/balatro-advisor/x 2>/dev/null' && fail; done
fi
echo SETUP-DONE
"""

# Claude Code at this PC's version, as one binary every user can run (the native installer puts it in root's home)
CLAUDE_INSTALL = r"""  curl -fsSL https://claude.ai/install.sh | bash -s {claude} >/dev/null || fail
  install -m 755 "$(readlink -f /root/.local/bin/claude)" /usr/local/bin/claude || fail"""
TOKEN_REMOTE = "/dev/shm/bav-claude-token"
# The token, read from RAM into this shell's environment and deleted: never in a command, a file on disk or a log
# In a series the token isn't exported: run.sh keeps it in a shell variable and hands it to Claude's runs only
TOKEN_READ = r"""unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN
export DISABLE_AUTOUPDATER=1
CCT=""; if [ -f {remote} ]; then CCT="$(cat {remote})"; rm -f {remote}; fi""".replace("{remote}", TOKEN_REMOTE)
TOKEN_ENV = r"""unset ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN
export DISABLE_AUTOUPDATER=1
if [ -f {remote} ]; then CLAUDE_CODE_OAUTH_TOKEN="$(cat {remote})"; export CLAUDE_CODE_OAUTH_TOKEN; rm -f {remote}; fi""".replace("{remote}", TOKEN_REMOTE)

# What a CLI keeps of its chats in its user's home (its login stays): wiped before each run, so no run reads
# another's conversation, memories or sessions (the paths cli_session hides on the main PC).
HISTORY = {
    "claude": ".claude/projects .claude/file-history .claude/plans .claude/sessions .claude/session-env .claude/todos "
              ".claude/shell-snapshots .claude/history.jsonl",
    "agy": ".gemini/antigravity-cli/brain .gemini/antigravity-cli/conversations .gemini/antigravity-cli/implicit "
           ".gemini/antigravity-cli/knowledge .gemini/antigravity-cli/conversation_summaries.db "
           ".gemini/antigravity-cli/jetbox_summaries_proto.pb .gemini/antigravity-cli/media_cas .gemini/antigravity",
    "codex": ".codex/sessions .codex/archived_sessions .codex/history.jsonl .codex/session_index.jsonl "
             ".codex/memories_1.sqlite* .codex/thread_history_1.sqlite* .codex/state_5.sqlite* .codex/goals_1.sqlite* "
             ".codex/queue_1.sqlite* .codex/turn_metadata_1.sqlite* .codex/logs_2.sqlite* .codex/shell_snapshots",
    "vibe": "",  # vibe_run gives each run a home of its own
}
# Before each run: the runs so far root-only (the folder stays passable, so the new run's own state copy, made
# after this, is readable by its agent at the path the guide names, and nothing else is), the CLI's history
# gone, the stand-in's working folder new.
BETWEEN = r"""chmod -R go-rwx /root/bot-colab /root/*.log /root/*.tgz 2>/dev/null; mkdir -p /root/bot-colab/agent; chmod 711 /root/bot-colab /root/bot-colab/agent
rm -rf /tmp/work
(cd /home/agent-{cli} && rm -rf {history})"""

RUN = r"""#!/bin/bash
export PYTHONUNBUFFERED=1 PATH=/root/.cargo/bin:/root/.local/bin:$PATH BALATRO_EXE=/root/game/Balatro.exe
export BAV_BOT_DIR=/root/bot-colab BAV_VIBE_RUN=/root/vibe-run/vibe_run.py BAV_DASH_AUTO=0
{token_env}
cd /root/balatro-advisor
{runs}"""


# `--probe`: in place of each run, a check of what the run's agent could reach (no game, no model, no token:
# Claude's runs get a stand-in token), as root first making what a run leaves behind. Each line PASS or FAIL.
PROBE_PY = r'''#!/usr/bin/env python3
import os, subprocess, sys
cli, n = sys.argv[1], sys.argv[2]
run = f"/root/bot-colab/agent/probe-{n}"
os.makedirs(run + "/state/1"); open(run + "/state/1/save.jkr", "w").write("state")
open("/root/bot-colab/runs.jsonl", "a").write(f"probe-{n}\n")
os.makedirs("/root/bot-colab/shops/probe-" + n, exist_ok=True)
checks = [  # (what, shell test as the agent, should it work)
    ("its own state copy", f"cat {run}/state/1/save.jkr", True),
    ("an earlier run's state copy", f"cat /root/bot-colab/agent/probe-{int(n) - 1}/state/1/save.jkr", False),
    # the first run on a fresh machine makes these itself, after its lockdown: only its own data is in them
    ("the runs list", "cat /root/bot-colab/runs.jsonl", n == "1"),
    ("the saved shops", "ls /root/bot-colab/shops", n == "1"),
    ("the Vibe key", "cat /root/.vibe/.env", cli == "vibe"),
    ("root's home listed", "ls /root", False),
    ("the series' log", "cat /root/run.log", False),
    ("the game", "ls /root/game", False),
    ("the repo's docs", "cat /root/balatro-advisor/docs/queue.md", False),
    ("the advisor", "balatro-advisor --help", True),
    ("the Claude token in its environment", "test -n \"$CLAUDE_CODE_OAUTH_TOKEN\"", cli == "claude"),
    ("its CLI's history from the last run", "test -e $HOME/.probe-history", False),
] + [(f"{o}'s home", f"ls /home/agent-{o}", False) for o in ("claude", "agy", "codex", "vibe")
     if o != cli and os.path.isdir(f"/home/agent-{o}")]
for what, test, should in checks:
    r = subprocess.run(["bwrap", "--dir", "/tmp/work", "--chdir", "/tmp/work", "--setenv", "BAV_AGENT_USER",
                        f"agent-{cli}", "sh", "-c", test + " >/dev/null 2>&1"])
    ok = (r.returncode == 0) == should
    print(f"PROBE {'PASS' if ok else 'FAIL'} run {n} {cli}: {what} {'reachable' if r.returncode == 0 else 'out of reach'}")
home = f"/home/agent-{cli}"  # a history file the next run of this CLI must not see
for d in {"claude": ".claude/projects", "agy": ".gemini/antigravity-cli/brain", "codex": ".codex/sessions", "vibe": ".probe-none"}[cli].split():
    os.makedirs(f"{home}/{d}", exist_ok=True)
    open(f"{home}/{d}/chat", "w").write("x")
if cli != "vibe":
    if os.path.lexists(f"{home}/.probe-history"):
        os.unlink(f"{home}/.probe-history")
    os.symlink(f"{home}/{d}/chat", f"{home}/.probe-history")
'''


def run_lines(series, probe=False):
    """run.sh's runs: each (cli, botrun args) after BETWEEN, the token on Claude's alone."""
    out = 'CCT="${CCT:-probe-token}"\n' if probe else ""
    for n, (cli, args) in enumerate(series, 1):
        if cli:
            out += BETWEEN.replace("{cli}", cli).replace("{history}", HISTORY[cli] or "/nonexistent-none") + "\n"
        token = 'CLAUDE_CODE_OAUTH_TOKEN="$CCT" ' if cli == "claude" else ""
        what = f"python3 /root/probe.py {cli} {n}" if probe else f"python3 tools/botrun.py --game native {shlex.join(args)}"
        out += f"{token}{what}\necho \"botrun-exit $?\"\n"
    return out

STANDIN = r'''#!/usr/bin/env python3
# Stand-in for bwrap on Colab (tools/colab_run.py; no namespaces there). Not a sandbox of the same
# strength: the command runs as its CLI's own unprivileged user (agent-claude, -agy, -codex, -vibe: the
# program it starts names it), which can read the machine's open files but not root's, the other CLIs'
# homes or the runs before this one, and writes only its home, VIBE_HOME (chowned to it here), the working
# folder and /tmp. Honors --setenv, --chdir, --dir.
import os, pwd, subprocess, sys
a = sys.argv[1:]; env = dict(os.environ); cwd = None; i = 0; dirs = []
Z = {"--unshare-pid", "--die-with-parent", "--new-session"}
ONE = {"--dev", "--proc", "--tmpfs", "--dir", "--chdir", "--size"}
TWO = {"--ro-bind", "--bind", "--setenv"}
while i < len(a) and a[i].startswith("--"):
    o = a[i]
    if o in Z: i += 1
    elif o in ONE:
        if o == "--chdir": cwd = a[i + 1]
        if o == "--dir": dirs.append(a[i + 1])
        i += 2
    elif o in TWO:
        if o == "--setenv": env[a[i + 1]] = a[i + 2]
        i += 3
    else: sys.exit(f"bwrap stand-in: unknown option {o}")
names = [os.path.basename(w) for w in a[i:]]
cli = env.get("BAV_AGENT_USER") or next((f"agent-{n}" for n in names if n in ("claude", "agy", "codex")), None) \
    or next(("agent-vibe" for n in names if n.startswith("vibe")), None)
if not cli: sys.exit(f"bwrap stand-in: no CLI in {a[i:]}")
u = pwd.getpwnam(cli)
for d in dirs: os.makedirs(d, exist_ok=True)
for d in dirs + ([env["VIBE_HOME"]] if "VIBE_HOME" in env else []): subprocess.run(["chown", "-R", f"{cli}:{cli}", d])
env.update(HOME=u.pw_dir, USER=cli, LOGNAME=cli)
os.setgroups([]); os.setgid(u.pw_gid); os.setuid(u.pw_uid)
if cwd: os.chdir(cwd)
os.execvpe(a[i], a[i:], env)
'''


def colab(*args, timeout=600, stdin=None, null_stdin=False):
    """A `colab` command: (exit code, output). A call that hangs (seen 2026-12-19: an exec that never
    started on the machine) comes back as code 124 and "colab timed out", for the caller to retry."""
    kwargs = {"capture_output": True, "text": True, "timeout": timeout}
    if null_stdin:
        kwargs["stdin"] = subprocess.DEVNULL  # usage sampling must never answer an OAuth/keyring prompt
    else:
        kwargs["input"] = stdin
    try:
        r = subprocess.run(["colab", *args], **kwargs)
    except subprocess.TimeoutExpired:
        return 124, f"colab {args[0]} timed out"
    return r.returncode, (r.stdout + r.stderr).strip()


def parse_colab_usage(output):
    """The three numeric lines of `colab usage`, or None when its shape changed."""
    if not isinstance(output, str):
        return None
    number = r"(-?\d+(?:\.\d+)?)"
    patterns = (rf"Current balance:\s*{number}\s+compute units",
                rf"Usage rate:\s*{number}/hr",
                r"Active assignments:\s*(\d+)")
    matches = [re.search(pattern, output, re.I) for pattern in patterns]
    if not all(matches):
        return None
    balance, rate = (float(matches[index].group(1)) for index in (0, 1))
    if not math.isfinite(balance) or not math.isfinite(rate):
        return None
    return {"balance": balance, "rate_per_hr": rate, "active_assignments": int(matches[2].group(1))}


def sample_colab_usage(path, timeout=USAGE_TIMEOUT_S):
    """Best-effort one-line account sample; no output or failure escapes into the batch."""
    try:
        code, output = colab("usage", timeout=timeout, null_stdin=True)
        if code:
            return False
        parsed = parse_colab_usage(output)
        if parsed is None:
            return False
        record = {"ts": time.time(), **parsed}
        path = pathlib.Path(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open("a", encoding="utf-8") as sidecar:
            sidecar.write(json.dumps(record, separators=(",", ":")) + "\n")
        return True
    except Exception:
        return False


def spawn_usage_sample(path, timeout=USAGE_TIMEOUT_S):
    """One detached final sample: no batch wait, terminal, output, or credential-bearing argument."""
    try:
        subprocess.Popen([sys.executable, str(pathlib.Path(__file__).resolve()), "--usage-sample-only",
                          str(pathlib.Path(path)), str(float(timeout))],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True, close_fds=True)
        return True
    except Exception:
        return False


class UsageTracker:
    """Daemon start/periodic samples and a detached exit sample; batch threads never wait."""

    def __init__(self, path, interval=USAGE_INTERVAL_S, timeout=USAGE_TIMEOUT_S):
        self.path = pathlib.Path(path)
        self.interval = max(0.01, float(interval))
        self.timeout = max(0.05, float(timeout))
        self._wake = threading.Event()
        self._lock = threading.Lock()
        self._closed = False
        self._thread = None

    def _sample(self):
        try:
            sample_colab_usage(self.path, timeout=self.timeout)
        except Exception:
            pass

    def _run(self):
        try:
            while not self._wake.is_set():
                self._sample()
                self._wake.wait(self.interval)
        except Exception:
            return

    def start(self):
        try:
            with self._lock:
                if self._closed or (self._thread and self._thread.is_alive()):
                    return self
                self._wake.clear()
                self._thread = threading.Thread(target=self._run, name="colab-usage", daemon=True)
                self._thread.start()
        except Exception:
            self._thread = None
        return self

    def close(self):
        try:
            with self._lock:
                if self._closed:
                    return
                self._closed = True
                self._wake.set()
            spawn_usage_sample(self.path, timeout=self.timeout)
        except Exception:
            pass


def start_usage_tracking(path):
    """Start optional account sampling and final-on-exit registration, contained completely."""
    try:
        tracker = UsageTracker(path).start()
        atexit.register(tracker.close)
        return tracker
    except Exception:
        return None


def sh_retried(session, script, timeout=120, tries=3):
    """`sh` for a step that must run: tried again while it doesn't finish (the script must be safe to repeat)."""
    for _ in range(tries):
        out = sh(session, script, timeout)
        if "step-done" in out:
            return out
        print(f"  (a step on the machine didn't finish: {out[-120:]}; trying again)", flush=True)
        time.sleep(20)
    return out


def sh(session, script, timeout=120):
    """A shell script run in the machine's notebook kernel; its output. Long work goes detached (setsid)."""
    # a step that prints nothing for --timeout seconds counts as hung, so each ends with a line
    code, out = colab("exec", "-s", session, "--timeout", str(timeout), stdin="%%bash\n" + script + "\necho step-done\n",
                      timeout=timeout + 60)
    return out


def upload(session, local, remote, tries=3):
    for _ in range(tries):
        code, out = colab("upload", "-s", session, str(local), remote, timeout=600)
        if "Uploaded" in out:
            return
        time.sleep(10)
    sys.exit(f"upload of {local.name} failed: {out[-300:]}")


MACHINES = {"v5e": ["--tpu", "v5e1"], "cpu": ["--high-mem"]}


def rent(session, machine):
    """Takes a machine; "" once it's ready, else what Colab said."""
    code, out = colab("new", "-s", session, *MACHINES[machine], timeout=300)
    return "" if "READY" in out else out or f"colab new ended with {code}"


def send_parts(session, parts):
    for t in parts:
        upload(session, t, f"/root/{t.name}")


def start_setup(session):
    sh_retried(session, "cd /root && for t in game.tgz rest.tgz; do [ ! -f $t ] || { tar xzf $t --no-same-owner && rm $t; }; done; "
               "[ -f /root/setup.log ] || (setsid nohup /root/setup.sh > /root/setup.log 2>&1 < /dev/null &)", timeout=600)


CLAUDE_ACCOUNTS = ("main", "secondary")


def claude_account(asked=None):
    """The account a Claude run uses: the one the calling chat or terminal is signed in with. A chat (CLAUDECODE) that
    asks for the other is refused; the owner's own terminal may name either."""
    own = "main" if os.path.realpath(os.environ.get("CLAUDE_CONFIG_DIR") or HOME / ".claude") == os.path.realpath(HOME / ".claude-main") else "secondary"
    if asked and asked != own and os.environ.get("CLAUDECODE"):
        sys.exit(f"this chat is on the {own} account and may not use the {asked} one: start it from a chat on {asked}, or leave it to the owner")
    return asked or own


def keyring_token(account):
    r = subprocess.run(["secret-tool", "lookup", "service", "balatro-advisor", "key", "claude-code-oauth-token",
                        "account", account], capture_output=True, text=True)
    return r.stdout.strip()


def claude_token(account):
    """The account's token from this PC's keyring, or exit with how to make one."""
    token = keyring_token(account)
    if not token:
        sys.exit(f"no Claude token for {account} in the keyring: run `claude setup-token` signed in as that account, "
                 f"then store its output with `secret-tool store --label='Claude Code OAuth token ({account})' "
                 f"service balatro-advisor key claude-code-oauth-token account {account}`")
    return token


def claude_version():
    out = subprocess.run(["claude", "--version"], capture_output=True, text=True).stdout.split()
    if not out:
        sys.exit("no `claude` on this PC to take the version from")
    return out[0]


def send_token(session, account):
    """The token to the machine's RAM (/dev/shm), from a file in this PC's RAM that's gone right after."""
    fd, local = tempfile.mkstemp(dir="/dev/shm", prefix="bav-")
    try:
        with os.fdopen(fd, "w") as f:
            f.write(claude_token(account))
        upload(session, pathlib.Path(local), TOKEN_REMOTE)
    finally:
        os.unlink(local)


def game_exe():
    exe = pathlib.Path(os.environ.get("BALATRO_EXE") or HOME / ".steam/debian-installation/steamapps/common/Balatro/Balatro.exe")
    if not exe.is_file():
        sys.exit(f"no Balatro.exe at {exe} (BALATRO_EXE)")
    return exe


def pack_game(root):
    """The native game, the bot's save folder and the game file, laid out under `root` as on the machine."""
    if not (NATIVE / "love/bin/love").exists() or not (NATIVE / "liblovely.so").exists():
        sys.exit(f"no native setup in {NATIVE} (vault Arvutimängud/Balatro/advisor-second-machine.md §9)")
    nat = root / ".local/share/balatro-advisor/native"
    nat.mkdir(parents=True)
    shutil.copytree(NATIVE / "love", nat / "love", symlinks=True)
    shutil.copy2(NATIVE / "liblovely.so", nat)
    mods = (NATIVE / "BotMods").resolve()  # on the main PC a link to Proton's BotMods
    # the mods' own lovely/ folders are their patches; only Lovely's top-level lovely/ (logs, dumps) stays home
    shutil.copytree(mods, nat / "BotMods", ignore=lambda d, names: [n for n in names if (n == "lovely" and pathlib.Path(d) == mods) or n == ".stfolder"])
    shutil.copytree(SAVE, root / ".local/share/love/BalatroBot")
    (root / "game").mkdir()
    shutil.copy2(game_exe(), root / "game/Balatro.exe")


def pack_agents(root, clis):
    """What the machine needs to run these CLIs as the agent: the sandbox's stand-in and Vibe's setup, its key too."""
    if clis:
        (root / "bwrap-standin.py").write_text(STANDIN)
        (root / "bwrap-standin.py").chmod(0o755)
    for c in clis:
        (root / f"want-{c}").write_text("")
    if "vibe" in clis:
        vibe = HOME / ".vibe"
        (root / ".vibe").mkdir()
        for name in (".env", "config.toml", "AGENTS.md", "skills", "prompts", "agents"):
            p = vibe / name
            if p.is_dir():
                shutil.copytree(p, root / ".vibe" / name)
            elif p.exists():
                shutil.copy2(p, root / ".vibe" / name)
        (root / "vibe-run").mkdir()
        for name in ("vibe_run.py", "usage.py"):
            shutil.copy2(VIBE_RUN.parent / name, root / "vibe-run" / name)


def setup_script(commit, clis=()):
    return (SETUP.replace("{commit}", commit).replace("{vibe}", VIBE_VERSION)
            .replace("{claude_install}", CLAUDE_INSTALL.replace("{claude}", claude_version() if "claude" in clis else "")))


def tar_parts(root, stage):
    """`root` in parts small enough for one upload each (~70 MB fails at times)."""
    parts = []
    for name, members in (("game", ["game"]), ("rest", [p.name for p in root.iterdir() if p.name != "game"])):
        t = stage / f"{name}.tgz"
        with tarfile.open(t, "w:gz") as tar:
            for m in members:
                tar.add(root / m, arcname=m)
        parts.append(t)
    return parts


def pack(clis, commit, series):
    """The files for the machine, in parts."""
    if STAGE.exists():
        shutil.rmtree(STAGE)
    root = STAGE / "root"
    root.mkdir(parents=True)
    pack_game(root)
    if DEST.exists():
        shutil.copytree(DEST, root / "bot-colab", ignore=USAGE_IGNORE)
    (root / "setup.sh").write_text(setup_script(commit, clis))
    (root / "run.sh").write_text(RUN.replace("{runs}", run_lines(series, PROBE)).replace("{token_env}", TOKEN_READ))
    if PROBE:
        (root / "probe.py").write_text(PROBE_PY)
    pack_agents(root, clis)
    for f in ("setup.sh", "run.sh"):
        (root / f).chmod(0o755)
    return tar_parts(root, STAGE)


def finish_dashboards():
    """Mark pulled batch sidecars inactive without affecting the machine or run."""
    for reference in list(DASH_REFERENCES.values()):
        try:
            import bench_dash
            bench_dash.finish_dashboard(reference)
        except Exception as e:
            print(f"dashboard finish marker failed: {type(e).__name__}: {e}", file=sys.stderr, flush=True)


def maybe_start_dashboards():
    """Start one main-PC sidecar per exact benchmark label pulled from this session."""
    global DASH_REGISTERED
    if DASH_DISABLED or not DEST:
        return
    try:
        import bench_dash
        import bench_data
        records = bench_data.machine_records(DEST.parent, directory=DEST)
        labels = sorted({r.get("label") for r in records if (r.get("label") or "").startswith(("bench-gold-", "llm-gold-"))})
        for label in labels:
            if label in DASH_REFERENCES:
                continue
            reference = bench_dash.ensure_for_local(DEST, label, data_dir=DEST.parent, port=DASH_PORT, active=True, owner_pid=os.getpid())
            if reference:
                DASH_REFERENCES[label] = reference
                if not DASH_REGISTERED:
                    atexit.register(finish_dashboards)
                    DASH_REGISTERED = True
    except Exception as e:
        print(f"dashboard not started for {DEST}: {type(e).__name__}: {e}", file=sys.stderr, flush=True)


def pull_and_stop(session):
    pull(session)
    print(colab("stop", "-s", session)[1].splitlines()[-1])
    print(colab("sessions")[1])
    finish_dashboards()


def pull(session):
    """The machine's run folder into DEST (the runs so far); exits, leaving the machine running, if it can't."""
    out = sh_retried(session, "umask 077; cp /root/run.log /root/setup.log /root/bot-colab/ 2>/dev/null; cd /root && rm -f bot.tgz; tar czf bot.tgz --exclude=.env bot-colab; [ $? -le 1 ] && ls -la bot.tgz")
    if "bot.tgz" not in out:
        sys.exit(f"nothing to pull ({out[-200:]}): the machine is left running ({session}); retry with --stop")
    else:
        got = STAGE / "pulled"
        if got.exists():  # Vibe unpacks its plugin packages read-only (in a run's Vibe home)
            subprocess.run(["chmod", "-R", "u+w", str(got)])
            shutil.rmtree(got)
        got.mkdir(parents=True)
        for _ in range(3):
            colab("download", "-s", session, "/root/bot.tgz", str(got / "bot.tgz"), timeout=600)
            if (got / "bot.tgz").is_file() and (got / "bot.tgz").stat().st_size:
                break
        else:
            sys.exit(f"pull failed: the machine is left running ({session}); retry with --stop")
        with tarfile.open(got / "bot.tgz") as tar:
            # a run's Vibe home links to the machine's own files by absolute path (its skills, its .env):
            # those links mean nothing here and are left out
            tar.extractall(got, filter=lambda m, path: None if (m.issym() or m.islnk()) and m.linkname.startswith("/")
                           else tarfile.data_filter(m, path))
        leaked = token_in(got)
        if leaked:
            shutil.rmtree(got)
            print(colab("stop", "-s", session)[1].splitlines()[-1])
            sys.exit(f"the pull holds the Claude token ({', '.join(leaked[:5])}): nothing kept, the machine stopped")
        DEST.mkdir(parents=True, exist_ok=True)
        shutil.copytree(got / "bot-colab", DEST, dirs_exist_ok=True, ignore=USAGE_IGNORE)
        print(f"runs pulled into {DEST}")
        if '"strategy": "agent"' in (DEST / "runs.jsonl").read_text() if (DEST / "runs.jsonl").is_file() else False:
            print("An LLM run: record it as a row in the vault note Arvutimängud/Balatro/advisor-bot-benchmark.md, "
                  "\"LLM runs outside the benchmark\" (the repo CLAUDE.md's rule).")

    maybe_start_dashboards()


def token_in(folder):
    """The files under `folder` holding any of the keyring's Claude tokens."""
    tokens = [t.encode() for t in map(keyring_token, CLAUDE_ACCOUNTS) if t]
    return [str(f.relative_to(folder)) for f in folder.rglob("*") if f.is_file() and not f.is_symlink()
            and any(t in f.read_bytes() for t in tokens)]


LOGIN_CODE = pathlib.Path("/dev/shm/bav-login-code")
LOGIN = {  # how each CLI signs in on the machine, as `agent`; its output goes to /root/login.log
    "agy": "agy login --no-browser",
    "codex": "codex login --device-auth",
}
STATUS = {"agy": "agy login --status", "codex": "codex login status"}


def sign_in(session, cli, tries=3):
    """The CLI's own sign-in on the machine, the owner opening the link it prints: True once signed in. A link
    or code left unused for 15 minutes gets a fresh one, `tries` times in all, before the machine is given up."""
    for n in range(tries):
        if n:
            print(f"(sign-in {n + 1} of {tries}: a fresh link)", flush=True)
        if sign_in_once(session, cli):
            return True
    return False


def sign_in_once(session, cli):
    sh_retried(session, "rm -f /dev/shm/bav-login-in /root/login.log; mkfifo -m 600 /dev/shm/bav-login-in; "
               f"chown agent-{cli} /dev/shm/bav-login-in; (setsid nohup su - agent-{cli} -c "
               + shlex.quote("exec 3<>/dev/shm/bav-login-in; " + LOGIN[cli] + " <&3")
               + " > /root/login.log 2>&1 < /dev/null; echo \"login-exit $?\" >> /root/login.log) >/dev/null 2>&1 &")
    time.sleep(10)
    out = sh(session, "sed 's/\\x1b\\[[0-9;]*m//g' /root/login.log")
    links = [w for w in out.split() if w.startswith("https://")]
    codes = [w for w in out.split() if len(w) >= 9 and w.count("-") == 1 and w.replace("-", "").isalnum() and w.isupper()]
    if not links:
        print(out[-500:])
        return False
    if cli == "codex":
        print(f"SIGN-IN: open {links[0]} and enter the code {codes[0] if codes else '(see above)'} (15 minutes)", flush=True)
    else:
        print(f"SIGN-IN: open {links[0]} and give back the code the page shows", flush=True)
        LOGIN_CODE.unlink(missing_ok=True)
        if sys.stdin.isatty():
            import getpass
            code = getpass.getpass("the code: ").strip()
            fd = os.open(LOGIN_CODE, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
            with os.fdopen(fd, "w") as f:
                f.write(code)
        else:
            print(f"(waiting for {LOGIN_CODE} on this PC)", flush=True)
            for _ in range(90):
                if LOGIN_CODE.is_file() and LOGIN_CODE.stat().st_size:
                    break
                time.sleep(10)
            else:
                return False
        try:
            upload(session, LOGIN_CODE, "/dev/shm/bav-login-code")
        finally:
            LOGIN_CODE.unlink(missing_ok=True)
        sh(session, "{ tr -d '\\r\\n ' < /dev/shm/bav-login-code; echo; } > /dev/shm/bav-login-in; rm -f /dev/shm/bav-login-code")
    for _ in range(90):  # Codex waits for the page; Antigravity for its code to check out
        out = sh(session, "grep -a login-exit /root/login.log")
        if "login-exit" in out.replace("grep -a login-exit", ""):
            break
        time.sleep(10)
    ok = "STATUS-0" in sh(session, f"su - agent-{cli} -c {shlex.quote(STATUS[cli])}; echo STATUS-$?")
    print(f"{cli} signed in on the machine" if ok else f"{cli} isn't signed in: {sh(session, 'tail -5 /root/login.log')[-300:]}", flush=True)
    return ok


def check_claude(session, account):
    """A plain CPU machine with Claude Code and the account's token, one `claude -p ok`, then stopped."""
    token = claude_token(account)  # fails before a machine is taken
    code, out = colab("new", "-s", session, timeout=300)
    if "READY" not in out:
        sys.exit(f"no CPU machine: {out.splitlines()[-1] if out else out}")
    try:
        print("machine ready (CPU), installing Claude Code", flush=True)
        out = sh_retried(session, "fail() { echo INSTALL-FAILED; }\n" + CLAUDE_INSTALL.replace("{claude}", claude_version())
                         + "\nclaude --version", timeout=300)
        print("\n".join(l for l in out.splitlines() if l != "step-done")[-300:])
        send_token(session, account)
        out = sh(session, TOKEN_ENV + '\n[ -n "$CLAUDE_CODE_OAUTH_TOKEN" ] && echo "token in the environment, file gone: $([ -f '
                 + TOKEN_REMOTE + ' ] && echo no || echo yes)"\nclaude -p ok --model claude-haiku-5-5 < /dev/null 2>&1 | tail -5; echo "claude-exit ${PIPESTATUS[0]}"',
                 timeout=180)
        out = "\n".join(l for l in out.splitlines() if l != "step-done")
        if token in out:
            out = out.replace(token, "<token>")
        print(out)
    finally:
        print(colab("stop", "-s", session)[1].splitlines()[-1])
        print(colab("sessions")[1])


def runs_home():
    """How many runs DEST holds."""
    f = DEST / "runs.jsonl"
    return sum(1 for _ in open(f, encoding="utf-8")) if f.is_file() else 0


def watch(session):
    while True:
        code, listed = colab("sessions")
        if code == 124:  # the CLI hung, not the machine: ask again next time
            time.sleep(POLL_S)
            continue
        if f"[{session}]" not in listed:
            sys.exit(f"no Colab session {session}: the machine is gone, and with it what it hadn't sent")
        out = sh(session, "tail -1 /root/run.log; echo \"RUNS $(grep -c botrun-exit /root/run.log) OF $(grep -c '^echo .botrun-exit' /root/run.sh) "
                  "LOGGED $(cat /root/bot-colab/runs.jsonl 2>/dev/null | wc -l)\"")
        lines = [l for l in out.splitlines() if l != "step-done"]
        count = next((l.split() for l in lines if l.startswith("RUNS ")), None)
        print(time.strftime("%H:%M"), next((l for l in lines if not l.startswith("RUNS ")), "")[:160], flush=True)
        if count and len(count) == 6 and count[1].isdigit() and count[3].isdigit() and count[5].isdigit():
            ended, runs = int(count[1]), int(count[3])
            if runs and ended >= runs:
                break
            if int(count[5]) > runs_home():  # a run ended (of --models, or of one botrun's seeds): home now, not at the end
                pull(session)
        time.sleep(POLL_S)
    pull_and_stop(session)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--machine", choices=["v5e", "cpu"], default="v5e", help="v5e (fast) or cpu (high-RAM, cheap)")
    p.add_argument("--session", default=SESSION, help="the Colab session's name")
    p.add_argument("--attach", action="store_true", help="watch the running session, then pull and stop")
    p.add_argument("--stop", action="store_true", help="pull what's there now and stop the machine")
    p.add_argument("--probe", action="store_true", help="with --models: check each run's isolation, no game or model")
    p.add_argument("--models", help="agent runs, one per model (comma-separated), in a row on one machine")
    p.add_argument("--check-claude", action="store_true", help="a CPU machine: is the Claude token accepted? then stopped")
    p.add_argument("--claude-account", choices=CLAUDE_ACCOUNTS,
                   help="whose Claude token an --agent-cli claude run (or --check-claude) uses (default: the calling chat's own account; a chat can't name the other)")
    p.add_argument("--no-dash", action="store_true", help="do not start a main-PC dashboard when benchmark records are pulled")
    p.add_argument("--dash-port", type=int, default=8765, help="preferred main-PC loopback dashboard port")
    p.add_argument("botrun", nargs=argparse.REMAINDER, help="-- then botrun's arguments")
    a = p.parse_args()
    global DEST, PROBE, DASH_DISABLED, DASH_PORT
    DEST = DATA / f"bot-colab-{a.session}"
    PROBE = a.probe
    DASH_DISABLED, DASH_PORT = a.no_dash, a.dash_port
    if a.stop:
        try:
            return pull_and_stop(a.session)
        finally:
            spawn_usage_sample(DEST / USAGE_SIDECAR)
    if a.attach:
        start_usage_tracking(DEST / USAGE_SIDECAR)
        return watch(a.session)
    a.claude_account = claude_account(a.claude_account)
    if a.check_claude:
        return check_claude(a.session if a.session != SESSION else "bavcheck", a.claude_account)
    args = [x for x in a.botrun if x != "--"]
    if not args:
        sys.exit("botrun's arguments after --")
    if "--game" in args:
        sys.exit("--game is set here (native)")
    agent = any(x == "--strategy=agent" or (x == "--strategy" and args[i + 1:i + 2] == ["agent"]) for i, x in enumerate(args))
    cli = next((args[i + 1] for i, x in enumerate(args[:-1]) if x == "--agent-cli"), None) \
        or next((x.split("=", 1)[1] for x in args if x.startswith("--agent-cli=")), "vibe")
    entries = [(m.split(":", 1) if ":" in m else (cli, m)) for m in (a.models or "").split(",") if m]
    clis = {c for c, _ in entries} or ({cli} if agent else set())
    if clis - set(HISTORY):
        sys.exit(f"--agent-cli {', '.join(sorted(clis - set(HISTORY)))}: no such CLI")
    if "claude" in clis and not PROBE:
        claude_token(a.claude_account)  # fails before a machine is taken
    commit = subprocess.run(["git", "-C", str(REPO), "rev-parse", "HEAD"], capture_output=True, text=True).stdout.strip()
    if subprocess.run(["git", "-C", str(REPO), "branch", "-r", "--contains", commit], capture_output=True, text=True).stdout.strip() == "":
        sys.exit(f"{commit[:7]} isn't on GitHub: the machine clones it, so push it first")
    if "--label" not in args:
        args += ["--label", f"colab-{a.machine}-{commit[:7]}"]
    if entries and (not agent or "--agent-model" in args):
        sys.exit("--models is for agent runs (--strategy agent) and sets --agent-model itself")
    bare = [x for i, x in enumerate(args) if x != "--agent-cli" and args[i - 1:i] != ["--agent-cli"] and not x.startswith("--agent-cli=")]
    series = [(cli if agent else None, args)] if not entries else [
        (c, [x if bare[i - 1:i] != ["--label"] else f"{x}-{m}" for i, x in enumerate(bare)] + ["--agent-cli", c, "--agent-model", m])
        for c, m in entries]
    models = [m for _, m in entries]
    start_usage_tracking(DEST / USAGE_SIDECAR)
    parts = pack(clis, commit, series)
    code, listed = colab("sessions")
    if f"[{a.session}]" in listed:
        sys.exit(f"a Colab session {a.session} is running: --attach to it, --stop it, or name another (--session)")
    out = rent(a.session, a.machine)
    if out:
        sys.exit(f"no {a.machine} machine: {out.splitlines()[-1] if out else out} (at most two run at once; try --machine cpu)")
    print(f"machine ready ({a.machine}), uploading", flush=True)
    send_parts(a.session, parts)
    shutil.rmtree(STAGE)  # the local copy holds the Vibe key too (a Vibe run's)
    start_setup(a.session)
    while True:  # Rust and the advisor's build: about 4 minutes on v5e
        time.sleep(30)
        out = sh(a.session, "tail -1 /root/setup.log")
        if "SETUP-DONE" in out:
            break
        if "SETUP-FAILED" in out:
            print(sh(a.session, "grep -v '^+' /root/setup.log | tail -20"))
            print(colab("stop", "-s", a.session)[1].splitlines()[-1])
            sys.exit("setup failed: the machine is stopped")
    if "claude" in clis and not PROBE:
        send_token(a.session, a.claude_account)
    for c in sorted(clis & set(LOGIN)) if not PROBE else []:
        if not sign_in(a.session, c):
            print(colab("stop", "-s", a.session)[1].splitlines()[-1])
            sys.exit(f"{c} didn't sign in on the machine: it is stopped")
    sh_retried(a.session, "[ -f /root/run.log ] || (setsid nohup /root/run.sh > /root/run.log 2>&1 < /dev/null &)")
    print(f"botrun started on {a.session}: {' '.join(args)}" + (f", models {', '.join(models)}" if models else ""), flush=True)
    watch(a.session)


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--usage-sample-only":
        sample_colab_usage(sys.argv[2], timeout=float(sys.argv[3]))
    else:
        main()
