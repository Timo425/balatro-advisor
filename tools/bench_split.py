#!/usr/bin/env python3
"""Plays a benchmark batch on this PC and two rented Colab machines at once, from one list of seeds.

    tools/bench_split.py                          # BAVALL01-45 at origin/main's commit (`botrun --bench`)
    tools/bench_split.py --commit 56b00e3 --seeds BAVANG09,BAVANG10
    tools/bench_split.py --pilot BAVANG15,BAVANG01  # every machine plays every seed; the runs compared move by move
    tools/bench_split.py --agent-model mistral-5-0-nano   # the batch an LLM plays over the advice (Mistral Vibe)
    tools/bench_split.py --agent-model claude-sonnet-5-5 --colab v5e   # the same with Claude Code, on this chat's own plan
    tools/bench_split.py --colab-only             # no seed on this PC (it's needed for other work); the build and the checks still run here
    tools/bench_split.py --status                 # each split's seeds and machines, nothing started
    tools/bench_split.py --drain-colab            # the running batch's machines end their seed, then stop; this PC goes on
    tools/bench_split.py --overnight              # before this PC sleeps: the running batch's machines play the rest by themselves
                                                  # (2026-12-27: both were gone about 3 h into its sleep, and what they had finished with
                                                  # them: for longer than 2 hours let the `nap-and-check` skill wake it, with `--settled`)
    tools/bench_split.py --settled                # exit 0: every machine has its seed, so this PC may nap
    tools/bench_split.py --stop-machines          # finished runs home, then every machine of a split stopped

Run detached (it goes on for hours); the same command resumes a cut one: the seeds in play are found
again, here and on the machines, and `--colab` can differ (none tonight, v5e in the morning). Everything
it knows is in ~/.local/share/balatro-advisor/split/<label>/ (`state.json`, `split.log`, each run's own log).

How the seeds go round: the list has the longest first (the most minutes a seed took in the last three
full batches: one that can be long must not be started last), and each machine takes the next one when
it is free. No fixed shares: a seed's length isn't known beforehand (BAVANG14 took 99, 2 and 1 minutes).
A run comes home as it ends: this PC's into bot/, a Colab machine's into bot-colab-<session>/ (its
runs.jsonl and shops/, read by status.py and botcheck like any other machine's). When a machine is gone,
or a run died or stood still for STALL_S, its seed goes back to the head of the list, at most TRIES times, and
another machine is rented. Past MAX_AGE_S between seeds, a Colab machine is recycled cleanly to a fresh one
for the slot before starting another seed. With no seed left to hand out, a Colab machine is stopped at once.

The same on every machine: one commit (a worktree here, ../balatro-advisor-bench, with its own build; a
clone there), one packed game and bot profile, and before a machine gets a seed it analyses CHECKS saved
moments of an old batch, whose answers must equal this PC's (`check`). A machine that differs is stopped.
`--pilot` checks the game's side too.

An LLM's batch (`--agent-model`, `--agent-thinking`: botrun's `--strategy agent` through Mistral Vibe on the
owner's sign-in) is a series of its own (`agent_play.bench_label`), on the newest advice whatever the others played: a baseline to
build on, not a strict comparison (the owner). Its runs aren't the same twice, so its pilot
checks that every machine plays, not that the runs match. A run the game crashed on is void and played again from
its start. While the model can't be reached (its allowance, the network) no seed is handed out, and after
GONE_MAX pauses with no run home the batch stops, for the same command to resume later; a resumed batch also plays
its failed seeds again. An LLM's batch rents the high-RAM CPU machines unless told otherwise (the owner's word). Any move that wasn't the model's own choice is told (!!!) as the run comes home. The
pack for the machines holds the Vibe key, so it goes when the batch is done.

Claude's batch (a `claude-...` model): Claude Code on the plan of the chat that starts it (a chat
can't name the other: `colab_run.claude_account`), the same one on every machine from start to end, its resumes included. Each run gets the plan's token
as it starts, through the machine's RAM. All machines use up the plan's one 5-hour window together, and the owner's own
chats with it, so what it stands at is asked before a seed goes out (one word to Haiku). A run in play waits at 90%
where it stands (agent_play `_wait`), so this PC starts seeds up to there; a rented machine, which costs units while it waits, only with
room for a long seed of this model (RUN_TAKES), else it goes back until there is. Both leave half a seed for each one
in play beside it (this PC: on Colab). Sonnet's: this PC up to 90%, Colab's up to 82% with nothing else in play, 78%
beside one, 74% beside two. In a window's last hour that room shrinks to what the seeds can still use of it (SEED_S): with
15 minutes left Sonnet's go to Colab up to 88%, not 82%. The week can't be waited out: a seed starts only while there is
room before 97% for it and all in play (Sonnet, this PC alone: up to 95%; in the week's last hour less room, the same way),
and with room for none the batch stops, for the same command to go on later.

Run from a WSL, a new batch first takes this PC's Windows side's mods, unlocks and old runs (`windows_side.py`), or stops.

This PC plays one thing at a time: a seed starts here only while no other chat plays or tests (`busy`); until
then the machines go on alone.

Colab: v5e machines where free, else the high-RAM CPU ones (`--colab v5e|cpu|auto`, or one per machine:
`v5e,cpu`). At `--max-units` spent (an estimate from hours and rates) a machine gets no further seed.
A machine nobody asked anything for LONELY_S, with no run in play, gives itself back (`lifeline.py`): the last
runs it hadn't sent are lost then and played again. How a machine is set up: tools/colab_run.py.
Drained (`--drain-colab` beside the running batch, or the batch resumed with `--colab none`), a machine ends the seed it
plays, sends it home and is stopped; one with no seed in play is stopped at once, none is rented, and this PC plays the
rest. The batch resumed with `--colab v5e` or `cpu` rents again.
"""
import argparse
import atexit
import collections
import contextlib
import fcntl
import hashlib
import json
import os
import pathlib
import shlex
import shutil
import signal
import subprocess
import sys
import tarfile
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import agent_play  # noqa: E402
import bench_data  # noqa: E402
import cli_session  # noqa: E402
import colab_run as cr  # noqa: E402
import windows_side  # noqa: E402

REPO, DATA = cr.REPO, cr.DATA
WORKTREE = REPO.parent / "balatro-advisor-bench"
ADVISOR = WORKTREE / "bench-bin/bin/balatro-advisor"
STAGE = cr.HOME / ".cache/balatro-advisor-split"
SLOTS = ("pc", "a", "b")
HARDWARE = {"v5e": "V5E1", "cpu": "High-RAM"}  # as `colab sessions` names them
RATE = {"v5e": 3.43, "cpu": 0.26}  # compute units an hour, measured 2026-12-18
POLL_S = 60
STALL_S = 100 * 60  # nothing logged for this long: the run hangs (`-v` logs every hand and every analysis over a minute; one ends within 90: botrun's `ANALYSIS_TIMEOUT_S`)
SILENT_S = 45 * 60  # a machine still listed that answers nothing for this long is given up
RENT_AGAIN_S = 15 * 60
V5E_AGAIN_S = 3600  # `auto`: none came, so no slot asks before this
ASK_S = 20 * 60  # a v5e came 5 to 12 minutes after it was asked for (2026-12-22)
SPEED = {"this PC": 1.4, "v5e": 2.8}  # over the high-RAM CPU machine's, by jobs a second on all cores (2026-12-18)
NIGHT_S = 18 * 3600  # `--overnight`: a machine waits so long for this PC to come and get its runs
LONELY_S = {"v5e": 3600, "cpu": 3 * 3600}  # e.g. this PC suspended: an idle v5e costs 3.43 units an hour, a cpu one 0.26, and it outlasts a 2-hour nap (`--settled`)
MAX_AGE_S = 12 * 3600  # high-RAM CPU machines vanished around 16 h (2026-12-28/29); recycle between seeds before handing out another
STOP_ALONE = "pkill -f '^bash /root/split/alone.sh'"  # the run it began goes on
TRIES = 3
GONE_S = 15 * 60  # the model can't be reached: no seed is handed out for this long
GONE_MAX = 8  # so many of those with no run home between: the batch stops
FIVE_WAIT, WEEK_END = 0.90, 0.97  # cli_session.full: a run in play waits at the one, and at the other ends with no result
# What a long seed takes of the 5-hour window and of the week. Sonnet: 1% of the window was about $0.28 by the CLI's count
# in the run of 2026-12-19, its 100 decisions $1.97 (Nano's batch: 58 a seed, at most 114). Haiku: 17 decisions $0.02.
# Opus at high (BAVANG09, 2026-12-27): 81 decisions $3.23, 9% of the window and 1% of the week; a long seed taken as twice that.
RUN_TAKES = {"haiku": (0.01, 0.01), "sonnet": (0.08, 0.02), "opus": (0.20, 0.03)}
RUN_UNKNOWN = (0.20, 0.04)  # any other: a guess; measure its first seed and give it a line above
SEED_S = 3600  # a long seed uses that up in no less than this (Sonnet's took 89 and 99 minutes here): of a window that opens sooner, only its part
QUOTA_S = 240  # what a plan stands at is asked again after this long
CLAUDE_HOME = {"main": cr.HOME / ".claude-main", "secondary": None}  # each account's CLAUDE_CONFIG_DIR (None: unset, ~/.claude)
CHECKS = 4
TIMING = {"elapsed_ms", "steps_ms", "save_age_secs", "live"}  # what differs between two equal analyses

CHECK_PY = r'''#!/usr/bin/env python3
# check.py <advisor> <folder>: each saved moment there analysed at the bot's settings, in full (without `--bot`); its answer's hash, times left out
import hashlib, json, pathlib, subprocess, sys
TIMING = set("""{timing}""".split())
def plain(x):
    if isinstance(x, dict): return {k: plain(v) for k, v in x.items() if k not in TIMING}
    return [plain(v) for v in x] if isinstance(x, list) else x
for f in sorted(pathlib.Path(sys.argv[2]).glob("*.jkr")):
    r = subprocess.run([sys.argv[1], "analyze", "--file", str(f), "--sims", "100", "--seed", "42"], capture_output=True, text=True)
    a = json.dumps(plain(json.loads(r.stdout)), sort_keys=True) if r.returncode == 0 else r.stderr
    print("CHECK", f.stem, hashlib.sha256(a.encode()).hexdigest()[:16], flush=True)
'''

# play.sh <run id> <botrun's arguments>: one run, detached; its log, pid and exit code in the split folder
PLAY = r"""#!/bin/bash
export PYTHONUNBUFFERED=1 BAV_DASH_AUTO=0 {env}
unset BAV_GAME
id=$1; shift
echo $$ > {split}/$id.pid
cd {repo}
{before}
{nice} python3 tools/botrun.py --game native "$@" > {split}/$id.log 2>&1
echo $? > {split}/$id.exit
"""

LIFELINE = r'''#!/usr/bin/env python3
# The machine gives itself back when nobody has asked it anything for LONELY_S and no run is in play
import os, pathlib, time
from google.colab import runtime
split = pathlib.Path("/root/split")
while True:
    time.sleep(30)
    playing = [p for p in split.glob("*.pid") if not p.with_suffix(".exit").exists()]
    try: quiet = time.time() - (split / "contact").stat().st_mtime
    except OSError: quiet = 0
    if not playing and quiet > float(os.environ["LONELY_S"]):
        print("lonely: giving the machine back", flush=True)
        runtime.unassign()
'''


def claude_limits(account):
    """What the account's plan stands at, by one word to Haiku through Claude Code itself; None when it didn't say."""
    env = {k: v for k, v in os.environ.items() if not k.startswith(("CLAUDE", "ANTHROPIC"))}
    if CLAUDE_HOME[account]:
        env["CLAUDE_CONFIG_DIR"] = str(CLAUDE_HOME[account])
    try:
        out = subprocess.run(["claude", "-p", "Say ok.", "--model", "claude-haiku-5-5", "--output-format", "stream-json", "--verbose",
                              "--tools", "", *cli_session.PLAIN], env=env, cwd="/tmp", stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120).stdout
    except (OSError, subprocess.TimeoutExpired):
        return None
    said = None
    for line in out.splitlines():
        with contextlib.suppress(ValueError):
            m = json.loads(line)
            said = m.get("rate_limit_info") if m.get("type") == "rate_limit_event" else said
    return said


def git(*args, cwd=REPO):
    r = subprocess.run(["git", "-C", str(cwd), *args], capture_output=True, text=True)
    if r.returncode:
        sys.exit(f"git {' '.join(args)}: {r.stderr.strip()}")
    return r.stdout.strip()


def read_runs(path):
    """A runs.jsonl's records (a line cut off mid-write left out)."""
    out = []
    for line in path.read_text(encoding="utf-8").splitlines() if path.is_file() else []:
        try:
            out.append(json.loads(line))
        except ValueError:
            continue
    return [r for r in out if isinstance(r, dict)]


def all_runs():
    """Every machine's runs, each `states` the folder here (a Colab run's record names its path there); one in two
    folders (a copy of another machine's) once, by the one that has its saved moments."""
    once = {}
    for f in [DATA / "bot/runs.jsonl", *sorted(DATA.glob("bot-*/runs.jsonl"))]:
        for r in read_runs(f):
            r = {**r, "states": str(f.parent / "shops" / pathlib.PurePosixPath(r.get("states") or "none").name)}
            key = (r.get("seed"), r.get("label"), r["time"]) if r.get("time") else r["states"]
            if key not in once or not os.path.isdir(once[key]["states"]) and os.path.isdir(r["states"]):
                once[key] = r
    return list(once.values())


def logged(label):
    """The seeds with a result under this label, on whichever machine."""
    return {r["seed"] for r in all_runs() if r.get("label") == label and not r.get("void")}


def longest_first(seeds, runs):
    """The seeds by the most minutes each took in the last three full batches without a budget or
    a baseline's switch; one never played first of all (its length isn't known)."""
    series = collections.defaultdict(dict)
    for r in runs:
        label = r.get("label") or ""
        if label.startswith("bench-gold-") and not (r.get("void") or r.get("budget") or r.get("never_skip")):
            series[label][r["seed"]] = r
    whole = set(bench_data.bench_seeds(seeds))
    full = sorted((s for s in series.values() if set(s) >= whole), key=lambda s: max(r["time"] for r in s.values()))[-3:]
    took = {s: max((b[s]["minutes"] for b in full if s in b), default=float("inf")) for s in seeds}
    return sorted(seeds, key=lambda s: (-took[s], s))


def procs():
    for d in pathlib.Path("/proc").iterdir():
        if d.name.isdigit():
            try:
                argv = (d / "cmdline").read_bytes().decode(errors="replace").split("\0")
            except OSError:
                continue
            if argv[0]:
                yield int(d.name), argv


def busy(found=None):
    """What another chat runs on this PC that a bot run mustn't share it with (its game, a build, tests,
    a check), or None. Asked only while no run of the split plays here."""
    for pid, argv in procs() if found is None else found:
        name = pathlib.Path(argv[0]).name
        script = next((pathlib.Path(a).name for a in argv[1:3] if a.endswith(".py")), "") if name.startswith("python") else ""
        if name in ("cargo", "rustc") or "/target/" in argv[0] or argv[0] == str(cr.NATIVE / "love/bin/love") \
                or script in ("botrun.py", "livecheck.py", "botcheck.py", "checks.py", "timing.py"):
            return f"{script or name} (pid {pid})"
    return None


def wait_quiet(sp, what):
    told = None
    while why := busy():
        if why != told:
            sp.say(f"this PC: {what} waits for {why}")
        told = why
        time.sleep(POLL_S)


def differences(a, b):
    """Where two runs of one seed part: the first difference in what each logged and in each moment it
    saved (what BalatroBot showed, the advice's answer), [] when they are the same run."""
    (ra, da), (rb, db) = a, b
    out = []
    for i, (x, y) in enumerate(zip(ra["log"], rb["log"])):
        if x != y:
            out.append(f"log line {i}: {x!r} | {y!r}")
            break
    else:
        if len(ra["log"]) != len(rb["log"]):
            out.append(f"log: {len(ra['log'])} lines | {len(rb['log'])}")
    out += [f"{k}: {ra.get(k)} | {rb.get(k)}" for k in ("won", "ante", "ended", "shop_money", "skips", "not_followed", "jokers", "commit")
            if ra.get(k) != rb.get(k)]
    names = [sorted(f.name for f in d.glob("*.json")) for d in (da, db)]
    if names[0] != names[1]:
        out.append(f"saved moments: {len(names[0])} files | {len(names[1])}")
    elif not names[0]:
        out.append("no saved moments to compare")
    for n in names[0] if names[0] == names[1] else []:
        x, y = (json.loads((d / n).read_text()) for d in (da, db))
        x, y = (plain(x), plain(y)) if n.endswith(".advice.json") else (from_one(x), from_one(y))
        if x != y:
            out.append(f"{n}: differs in {', '.join(k for k in sorted(set(x) | set(y)) if x.get(k) != y.get(k))}")
            break
    return out


def plain(x):
    if isinstance(x, dict):
        return {k: plain(v) for k, v in x.items() if k not in TIMING}
    return [plain(v) for v in x] if isinstance(x, list) else x


def from_one(gs):
    """A saved gamestate with its cards' ids counted from its lowest: the game numbers every card it has made
    since it started, and a machine's count can start higher (142 more on Colab, 2026-12-22, the run the same)."""
    ids = []

    def walk(x, low=None):
        if isinstance(x, dict):
            ids.extend(v for k, v in x.items() if k == "id" and isinstance(v, int) and low is None)
            return {k: v - low if k == "id" and isinstance(v, int) and low is not None else walk(v, low) for k, v in x.items()}
        return [walk(v, low) for v in x] if isinstance(x, list) else x

    walk(gs)
    return walk(gs, min(ids, default=0))


class Split:
    """The list, the machines and what each plays; every change goes to state.json."""

    def __init__(self, label):
        self.dir = DATA / "split" / label
        self.file = self.dir / "state.json"
        self.s = json.loads(self.file.read_text()) if self.file.is_file() else None

    def save(self):
        tmp = self.file.with_suffix(".tmp")
        tmp.write_text(json.dumps(self.s, indent=1))
        tmp.replace(self.file)

    def say(self, text):
        line = f"{time.strftime('%m-%d %H:%M')} {text}"
        print(line, flush=True)
        with open(self.dir / "split.log", "a") as f:
            f.write(line + "\n")

    def begin(self, label, commit, tasks, args, pilot, colab, agent=None, cli="vibe", account=None):
        self.dir.mkdir(parents=True, exist_ok=True)
        self.s = {"label": label, "commit": commit, "args": args, "pilot": pilot, "colab": colab, "rented": 0,
                  "units": 0.0, "machines": {}, "since": {}, "agent": agent, "cli": cli, "account": account,
                  # a task: a seed (on the slot named, for a pilot), waiting -> playing -> done | failed
                  "tasks": [{"seed": s, "slot": slot, "state": "waiting", "tries": 0} for s, slot in tasks]}
        self.save()

    def waiting(self, slot):
        """This slot's own next seed (a pilot's, or one dealt for the night), else the next of all."""
        mine = [t for t in self.s["tasks"] if t["state"] == "waiting" and t["slot"] in (None, slot)]
        return next((t for t in mine if t["slot"]), mine[0] if mine else None)

    def undeal(self, slot):
        """The seeds dealt to a machine for the night are anyone's again."""
        for t in self.s["tasks"]:
            if t["state"] == "waiting" and t["slot"] == slot and not self.s["pilot"]:
                t["slot"] = None

    def playing(self, slot):
        return next((t for t in self.s["tasks"] if t["state"] == "playing" and t["on"] == slot), None)

    def give(self, slot, t, where):
        t["tries"] += 1
        t.update(state="playing", on=slot, where=where, id=f"{t['seed']}.{slot}.{t['tries']}", started=int(time.time()))
        t.pop("mark", None)
        self.save()
        self.say(f"{where}: {t['seed']}" + (f", try {t['tries']}" if t["tries"] > 1 else "") + f" ({self.left()} left to hand out)")

    def left(self):
        return sum(t["state"] == "waiting" for t in self.s["tasks"])

    def back(self, t, why):
        """A run that gave no result: its seed is the next one handed out, up to TRIES. When it is the model that
        couldn't be reached, the handing out pauses and the seed goes last, up to twice TRIES: an outage is then
        shared by all the seeds and ends none of them, and one whose own run loses the model each time still ends."""
        gone = self.gone(t)
        if gone and not self.paused():
            self.s["since"].update(gone=int(time.time()), gones=self.s["since"].get("gones", 0) + 1)
        n = "gone" if gone else "spent"
        t[n] = t.get(n, 0) + 1
        t["state"] = "waiting" if t[n] < TRIES * (2 if gone else 1) else "failed"
        self.say(f"{t['where']}: {t['seed']} {f'THE MODEL IS GONE ({gone})' if gone else why}; "
                 + ("handed out again" if t["state"] == "waiting" else f"given up after {t[n]} tries")
                 + (f"; no seed goes out for {GONE_S // 60} minutes" if gone else ""))
        if not self.s["pilot"]:
            t["slot"] = None  # dealt for the night: its machine is at the next one by now
        if t["state"] == "waiting" and t["slot"] is None:
            self.s["tasks"].remove(t)
            self.s["tasks"].insert(len(self.s["tasks"]) if gone else 0, t)
        self.save()

    def gone(self, t):
        """Why the run stopped, when it did because its model couldn't be reached (agent_play.GONE), else None."""
        code, log = (self.dir / f"{t['id']}{x}" for x in (".exit", ".log"))
        if not code.is_file() or code.read_text().strip() != str(agent_play.GONE):
            return None
        lines = log.read_text().splitlines() if log.is_file() else []
        return next((l[:200] for l in reversed(lines) if "session didn't start" in l or "without an answer" in l), "no reason logged")

    def paused(self):
        """The model can't be reached: no seed handed out, no machine rented."""
        return self.gave_up() or time.time() - self.s["since"].get("gone", 0) < GONE_S

    def closed(self, slot):
        """Seconds until a seed may go out to this slot, 0 when one may now: the model can't be reached, or Claude's
        plan is too far used. This PC starts one up to where a run in play waits anyway (it pauses there and costs
        nothing), less what the seeds in play on Colab still need; a rented machine only with room to play it through
        beside those in play, each half done on average. The week, which no run can wait out, keeps room for all of
        them whole."""
        if self.paused():
            return POLL_S
        since, now = self.s["since"], time.time()
        if self.s.get("cli") != "claude":
            return 0
        if now < since.get(f"held {slot}", 0):
            return since[f"held {slot}"] - now
        if now - since.get("asked", 0) >= QUOTA_S:
            since["asked"], said = int(now), claude_limits(self.s["account"])
            if said:  # silent: what it last said holds, its windows until they open again
                since["plan"] = said
            else:
                self.say(f"Claude's plan ({self.s['account']}) didn't say what it stands at; the runs watch it themselves")
            self.save()
        info = since.get("plan") or {}
        on = [t["on"] for t in self.s["tasks"] if t["state"] == "playing"]
        run, week = next((v for k, v in RUN_TAKES.items() if k in self.s["agent"][0]), RUN_UNKNOWN)
        own, beside = (0, sum(x != "pc" for x in on)) if slot == "pc" else (1, len(on))

        def over(at, beside, seeds):
            """The limit in the way at that time, None when none is: what a seed still takes of a window that opens within SEED_S is its part."""
            left = {k: min(1, max(0, (w.get("resetsAt") or at + SEED_S) - at) / SEED_S) for k, w in (info.get("unifiedWindows") or {}).items()}
            five, seven = run * left.get("five_hour", 1), week * left.get("seven_day", 1)
            o = cli_session.full(info, FIVE_WAIT - own * five - beside * min(run / 2, five), WEEK_END - seeds * seven)
            return o if o and o[2] > at else None

        alone = over(now, 0, 1)
        o, room = alone or over(now, beside, len(on) + 1), (0, 1) if alone else (beside, len(on) + 1)
        if not o:
            return 0
        opens = next((t for t in range(int(now) + 60, int(o[2]), 60) if not over(t, *room)), o[2] + 60)  # it can fit before the window opens
        used = ", ".join(f"{k.replace('_', ' ')} {w.get('utilization', 0):.0%}" for k, w in (info.get("unifiedWindows") or {}).items()) or o[0]
        where = "this PC" if slot == "pc" else f"Colab {slot}"
        if alone and opens - now <= agent_play.WAIT_MAX_S:
            since[f"held {slot}"] = opens
            self.say(f"Claude's plan ({self.s['account']}): {used}; no seed goes to {where} until {time.strftime('%m-%d %H:%M', time.localtime(opens))}")
        elif alone and not on:  # the week has no room for even one
            since["week"] = o[2]
            self.say(f"Claude's plan ({self.s['account']}): {used}; no seed goes out until {time.strftime('%m-%d %H:%M', time.localtime(o[2]))}")
        elif since.get("beside") != len(on):  # it can fit once those are home: asked again at every poll, told once
            since["beside"] = len(on)
            self.say(f"Claude's plan ({self.s['account']}): {used}; no room for a seed on {where} beside the {len(on)} in play")
        self.save()
        return opens - now

    def draining(self):
        """Colab's machines are to end their seeds and go (`--drain-colab` left this file; a resume takes it away)."""
        return (self.dir / "drain").exists()

    def nobody(self):
        """No player left for the waiting seeds: this PC is kept out (`--colab-only`) and no slot may rent."""
        return bool(self.s.get("colab_only")) and all(
            self.draining() or self.s["colab"].get(slot) == "none" or self.s["since"].get(f"refused {slot}") for slot in SLOTS[1:])

    def gave_up(self):
        return self.s["since"].get("gones", 0) >= GONE_MAX or "week" in self.s["since"]

    def again(self, seeds, colab):
        """A resumed split: its failed seeds have their tries back, a seed asked for now that it lacks joins it, and
        its machines are of the kinds asked for now (a batch begun on this PC alone can take Colab's in later)."""
        self.s["colab"] = colab
        for k in list(self.s["since"]):
            if k in ("gone", "gones", "asked", "plan", "week", "beside") or k.startswith("held"):
                del self.s["since"][k]
        for t in self.s["tasks"]:
            t.update(spent=0, gone=0)
            if t["state"] == "failed" and not self.s["since"].get(f"refused {t['slot']}"):
                t["state"] = "waiting"
        if not self.s["pilot"]:
            played = logged(self.s["label"])
            for t in self.s["tasks"]:  # replayed outside the split (a failed seed, on this PC): not played over
                # one dealt for the night is logged as soon as its machine's first run is home, its own saves still there
                if t["state"] == "waiting" and not t["slot"] and t["seed"] in played:
                    t["state"] = "elsewhere"
            has = {t["seed"] for t in self.s["tasks"]} | played
            self.s["tasks"] += [{"seed": s, "slot": None, "state": "waiting", "tries": 0} for s in seeds if s not in has]
        self.save()

    def done(self, t, r, folder):
        self.s["since"].pop("gones", None)
        (self.dir / f"{t['id']}.json").write_text(json.dumps(r))
        t.update(state="done", ante=r["ante"], won=r["won"], minutes=r["minutes"], folder=str(folder))
        self.save()
        slow = [l for l in r["log"] if "timed out" in l]
        g = r.get("agent")
        self.say(f"{t['where']}: {t['seed']} home, " + ("WON" if r["won"] else f"Ante {r['ante']}") + f", {r['minutes']} min"
                 + (f", {g['decisions']} decisions, {g['overrides']} against the advice" + (f"; !!! {own}" if (own := agent_play.not_its_own(g)) else ", every one the model's") if g else "")
                 + (f"; ENDED ON ERRORS: {[l for l in r['log'] if l.startswith('error')][-1:]}" if r["ended"] == "errors" else "")
                 + (f"; {len(slow)} ANALYSES TIMED OUT, which the machine's speed decides: play it again on a faster one" if slow else ""))

    def refuse(self, slot):
        """No more machines for this slot: one that isn't this PC's equal would be again."""
        self.s["since"][f"refused {slot}"] = True
        for t in self.s["tasks"]:
            if t["slot"] == slot and t["state"] == "waiting":
                t.update(state="failed", where=f"Colab {slot}")

    def stalled(self, t, mark):
        """Whether the run's `mark` (how much it has logged) hasn't changed for STALL_S of our asking:
        polls are counted, so a suspend of this PC isn't a stall."""
        if t.get("mark") != mark:
            t.update(mark=mark, still=0)
        else:
            t["still"] = t.get("still", 0) + 1
        return t["still"] * POLL_S > STALL_S


class Pc:
    slot, where = "pc", "this PC"

    def __init__(self, sp):
        self.sp = sp

    def build(self):
        """The worktree at the split's commit with its own advisor."""
        commit, sp = self.sp.s["commit"], self.sp
        if not WORKTREE.exists():
            git("worktree", "add", "--detach", str(WORKTREE), commit)
        elif git("rev-parse", "HEAD", cwd=WORKTREE) != commit:
            if git("status", "--porcelain", "-uno", cwd=WORKTREE):
                sys.exit(f"{WORKTREE} is at another commit with changes in it: look at them first")
            git("checkout", "-q", "--detach", commit, cwd=WORKTREE)
        stamp = WORKTREE / "bench-bin/commit"
        if not (stamp.is_file() and stamp.read_text() == commit and ADVISOR.is_file()):
            wait_quiet(sp, "the build")
            sp.say(f"this PC: building {commit[:7]}")
            r = subprocess.run(["nice", "-n", "19", "cargo", "install", "-q", "--path", "crates/cli", "--root", "bench-bin", "--force"], cwd=WORKTREE)
            if r.returncode:
                sys.exit("the build failed here")
            stamp.write_text(commit)

    def start(self, t):
        t["lines"] = len(read_runs(DATA / "bot/runs.jsonl"))
        self.sp.give(self.slot, t, self.where)
        subprocess.Popen(["bash", str(self.sp.dir / "play.sh"), t["id"], *seed_args(self.sp, t["seed"])],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)

    def alive(self, t):
        try:
            pid = int((self.sp.dir / f"{t['id']}.pid").read_text())
            return t["id"] in pathlib.Path(f"/proc/{pid}/cmdline").read_text().split("\0") and pid
        except (OSError, ValueError):
            return None

    def step(self):
        sp, t = self.sp, self.sp.playing(self.slot)
        if t:
            ended = (sp.dir / f"{t['id']}.exit").exists()
            if not ended and time.time() - t["started"] < 30:
                return
            pid = self.alive(t)
            if not ended and pid:
                log = sp.dir / f"{t['id']}.log"
                if not sp.stalled(t, log.stat().st_size if log.exists() else 0):
                    return
                self.kill(pid)
            r = next((r for r in read_runs(DATA / "bot/runs.jsonl")[t["lines"]:] if r["seed"] == t["seed"] and r["label"] == sp.s["label"] and not r.get("void")), None)
            if not r:
                return sp.back(t, "ended with no result" if ended else "stood still" if pid else "was cut off")
            sp.done(t, r, r["states"])
        t = sp.waiting(self.slot)
        if t and not sp.s.get("colab_only") and not sp.closed(self.slot):
            why = busy()
            if why != sp.s["since"].get("busy"):
                sp.s["since"]["busy"] = why
                sp.say(f"this PC: {t['seed']} waits for {why}" if why else "this PC: free")
            if not why:
                self.start(t)

    def kill(self, pid):
        if pid <= 1:  # killpg(1) signals every process of this user: a test's made-up pid ended the owner's session twice (2026-12-24)
            raise ValueError(f"pid {pid} is no run of ours")
        os.killpg(pid, signal.SIGTERM)
        for p, argv in procs():  # its game and its analysis run in sessions of their own
            if argv[0] == str(cr.NATIVE / "love/bin/love") or (argv[0] == "balatro-advisor" and os.path.realpath(f"/proc/{p}/exe") == str(ADVISOR)):
                os.kill(p, signal.SIGKILL)


class Colab:
    """A slot of the plan's two Colab machines. Its machine (state.json's `machines`): session, kind, phase
    (setup, ready), when rented; none while nothing is rented."""

    def __init__(self, sp, slot, max_units):
        self.sp, self.slot, self.max_units = sp, slot, max_units
        self.pull_failed = None

    @property
    def m(self):
        return self.sp.s["machines"].get(self.slot)

    @property
    def where(self):
        return f"Colab {self.slot} ({self.m['kind']})"

    def dest(self):
        return DATA / f"bot-colab-{self.m['session']}"

    def draining(self):
        """No seed and no machine for this slot any more: its run in play ends, then its machine is stopped."""
        return self.sp.s["colab"].get(self.slot) == "none" or self.sp.draining()

    def aged(self):
        """Past MAX_AGE_S since rented: recycled before another seed starts (never mid-run)."""
        return bool(self.m and "rented" in self.m and time.time() - self.m["rented"] >= MAX_AGE_S)

    def stop_alone(self):
        """Stop alone.sh and free only the dealt seeds this machine hasn't begun yet."""
        out = self.ask(STOP_ALONE + "; cd /root/split; for p in $(ls -tr *.pid 2>/dev/null); do echo BEGUN ${p%.pid}; done")
        if out is None:
            return
        begun = {l.split()[1] for l in out.splitlines() if l.startswith("BEGUN ")}
        for task in self.sp.s["tasks"]:
            if task["state"] == "waiting" and task["slot"] == self.slot and not self.sp.s["pilot"] \
                    and f"{task['seed']}.{self.slot}.{task['tries'] + 1}" not in begun:
                task["slot"] = None
        self.sp.save()

    def ask(self, script, timeout=120):
        """The script's output on the machine, or None when it didn't run to its end."""
        night = self.sp.s["since"].get("night", 0)  # until then a machine with nothing left to play keeps its runs for this PC
        when = f"-d @{night} " if night > time.time() else ""
        out = cr.sh(self.m["session"], f"touch {when}/root/split/contact 2>/dev/null\n" + script, timeout)
        if "step-done" not in out:
            return None
        self.m["heard"] = int(time.time())
        self.m["unheard"] = 0
        return out

    def rent(self, alive):
        sp, s = self.sp, self.sp.s
        if time.time() - s["since"].get(f"rent {self.slot}", 0) < RENT_AGAIN_S or units(sp) > self.max_units or sp.closed(self.slot):
            return
        s["since"][f"rent {self.slot}"] = int(time.time())
        s["rented"] += 1
        session = f"split-{s['commit'][:7]}-{self.slot}{s['rented']}"
        while (DATA / f"bot-colab-{session}").exists() or session in alive:  # an earlier split's of this commit
            s["rented"] += 1
            session = f"split-{s['commit'][:7]}-{self.slot}{s['rented']}"
        kind = s["colab"][self.slot]
        if kind == "auto":
            kind = "v5e" if time.time() - s["since"].get("no v5e", 0) > V5E_AGAIN_S else "cpu"
        pid = ask_for(session, kind, sp.dir / f"{session}.ask")
        s["machines"][self.slot] = {"session": session, "kind": kind, "phase": "asked", "asked": int(time.time()), "pid": pid}
        sp.save()
        sp.say(f"{self.where}: asked for")

    def asked(self, alive):
        """The machine asked for: here, still awaited, or given up."""
        sp, s, m = self.sp, self.sp.s, self.m
        if m["session"] not in alive:
            with contextlib.suppress(ChildProcessError):
                os.waitpid(m["pid"], os.WNOHANG)
            asking = any(pid == m["pid"] and m["session"] in argv for pid, argv in procs())
            if asking and time.time() - m["asked"] < ASK_S:
                return
            if asking:
                os.killpg(m["pid"], signal.SIGKILL)
            now = sessions()
            if now is None:
                return
            if m["session"] not in now:
                said = (sp.dir / f"{m['session']}.ask").read_text().strip().splitlines()
                sp.say(f"{self.where}: none came ({said[-1][:120] if said else 'no answer'})")
                s["since"]["no " + m["kind"]] = int(time.time())
                if m["kind"] == "v5e" and s["colab"][self.slot] == "auto":
                    s["since"].pop(f"rent {self.slot}", None)  # a cpu one in its place, at once
                s["machines"][self.slot] = None
                return sp.save()
        m["rented"] = int(time.time())
        if self.draining():  # still "asked": should the stop not work and a resume want it, its setup begins then
            return self.drop("drained as it came")
        m["phase"] = "setup"
        sp.save()
        sp.say(f"{self.where}: rented, session {m['session']}; setting it up")
        cr.send_parts(m["session"], [STAGE / s["label"] / "game.tgz", STAGE / s["label"] / "rest.tgz"])
        cr.start_setup(m["session"])
        self.lifeline()  # this PC can fall asleep during the setup too

    def lifeline(self):
        self.ask(f"(LONELY_S={LONELY_S[self.m['kind']]} setsid nohup python3 /root/lifeline.py > /root/lifeline.log 2>&1 < /dev/null &)")

    def drop(self, why, stop=True):
        """The machine given back; its run, if one was on it, handed out again."""
        sp, m = self.sp, self.m
        t = sp.playing(self.slot)
        if stop:
            out = cr.colab("stop", "-s", m["session"])[1]
            alive = sessions()
            if alive is None or m["session"] in alive:
                sp.say(f"{self.where}: not seen to stop ({out[-160:]}); tried again at the next poll")
                return
        spent = (time.time() - m["rented"]) / 3600 * RATE[m["kind"]]
        sp.s["units"] += spent
        sp.say(f"{self.where}: {why}; stopped after {(time.time() - m['rented']) / 3600:.1f} h, about {spent:.1f} units")
        sp.undeal(self.slot)
        if t:
            sp.back(t, "was lost with its machine")
        sp.s["machines"][self.slot] = None
        sp.save()

    def step(self, alive):
        sp, m = self.sp, self.m
        if not m:
            if self.draining():
                for t in sp.s["tasks"]:  # a pilot's, which no other machine plays; given up, for a resume (`again`) to hand out
                    if t["slot"] == self.slot and t["state"] == "waiting":
                        t.update(state="failed", where=f"Colab {self.slot}")
                return
            if sp.waiting(self.slot) and not sp.s["since"].get(f"refused {self.slot}"):
                self.rent(alive)
            return
        if m["phase"] == "asked":
            return self.asked(alive)
        if m["session"] not in alive:
            return self.drop("the machine is gone", stop=False)
        if m["phase"] == "setup":
            if self.draining():
                return self.drop("drained during its setup")
            return self.settle_in() if sp.waiting(self.slot) else self.drop("no seed left for it")
        t = sp.playing(self.slot)
        if t:
            i = t["id"]
            out = self.ask(f"cd /root/split; echo \"RUN exit=$(cat {i}.exit 2>/dev/null) pid=$(cat {i}.pid 2>/dev/null) "
                           f"up=$(kill -0 $(cat {i}.pid 2>/dev/null) 2>/dev/null && echo yes) size=$(stat -c %s {i}.log 2>/dev/null)\"")
            got = dict(w.split("=", 1) for l in (out or "").splitlines() if l.startswith("RUN ") for w in l.split()[1:])
            if not got:
                m["unheard"] = m.get("unheard", 0) + 1
                if m["unheard"] * POLL_S > SILENT_S:
                    self.drop("it answers nothing")
                return
            if not got["pid"]:  # the start didn't reach it
                if self.draining():
                    return self.drop("drained before its run began")
                return self.launch(t)
            if not got["exit"] and got["up"]:
                if not sp.stalled(t, got["size"]):
                    return
                self.ask(f"kill -- -$(cat /root/split/{i}.pid); pkill -x love; pkill -x balatro-advisor; echo 143 > /root/split/{i}.exit")
                got["exit"] = "143"
            (sp.dir / f"{i}.exit").write_text(got["exit"])  # `Split.gone` reads it
            state = self.bring_home(t)
            if state == "retry":
                return
            if state == "none":
                sp.back(t, "ended with no result")
        t = sp.waiting(self.slot)
        if not t:
            return self.drop("no seed left for it")
        if t["slot"] and not sp.s["pilot"] and self.began(t):  # dealt for the night, and the machine went on by itself
            sp.give(self.slot, t, self.where)
            if self.draining() or self.aged():
                self.stop_alone()
            return
        if self.draining():
            return self.drop("drained")
        if units(sp) > self.max_units:
            return self.drop(f"about {units(sp):.0f} units spent, over --max-units {self.max_units:g}")
        if self.aged():
            old = m["session"]
            self.drop(f"aged past {MAX_AGE_S // 3600} h; recycling")
            if not self.m:
                sp.s["since"].pop(f"rent {self.slot}", None)
                sp.save()
                self.rent(alive - {old})
            return
        if wait := sp.closed(self.slot):
            return self.drop("waits for Claude's plan") if wait > 1800 else None  # its hours cost units, its setup 6 minutes
        sp.give(self.slot, t, self.where)
        self.launch(t)

    def launch(self, t):
        if self.sp.s.get("cli") == "claude":  # each run takes it from the machine's RAM as it starts (cr.TOKEN_ENV)
            cr.send_token(self.m["session"], self.sp.s["account"])
        self.ask(f"[ -f /root/split/{t['id']}.pid ] && rm -f {cr.TOKEN_REMOTE} || (setsid nohup /root/play.sh {shlex.join([t['id'], *seed_args(self.sp, t['seed'])])} "
                 ">/dev/null 2>&1 < /dev/null &); sleep 2")

    def began(self, t):
        """Whether the machine plays, or has played, this waiting seed by itself (`alone`)."""
        return "BEGAN" in (self.ask(f"[ -f /root/split/{t['seed']}.{self.slot}.{t['tries'] + 1}.pid ] && echo BEGAN") or "")

    def alone(self, first, ids):
        """The machine plays these runs one after another by itself, once `first` (its run in play) has ended.
        Claude's plan: the script takes the token from RAM once, holds it in a shell variable of root's and hands it to each run."""
        claude = self.sp.s.get("cli") == "claude"
        try:
            if claude:
                cr.send_token(self.m["session"], self.sp.s["account"])
        except SystemExit:  # the upload failed for good
            return None
        runs = "\n".join(f"next {shlex.join([i, *seed_args(self.sp, i.split('.')[0])])}" for i in ids)
        return self.ask(f"""rm -f /root/split/alone.up; cat > /root/split/alone.sh <<'ALONE'
cd /root/split
{cr.TOKEN_READ if claude else ""}
echo ALONE > alone.up
last={first}
next() {{
  while [ ! -f $last.exit ]; do sleep 5; done
  [ "$(cat $last.exit)" = {agent_play.GONE} ] && exit  # the model is gone: the next would end the same way
  [ -f $1.pid ] || {'CLAUDE_CODE_OAUTH_TOKEN="$CCT" ' if claude else ""}setsid /root/play.sh "$@" > /dev/null 2>&1 < /dev/null
  last=$1
}}
{runs}
ALONE
(setsid nohup bash /root/split/alone.sh > /root/split/alone.log 2>&1 < /dev/null &); sleep 2; cat /root/split/alone.up""")

    def settle_in(self):
        """The setup's end: the machine must give this PC's answers on the saved moments."""
        sp, m = self.sp, self.m
        out = self.ask("tail -1 /root/setup.log; grep '^CHECK ' /root/setup.log; echo HEAD $(git -C /root/balatro-advisor rev-parse --short HEAD 2>/dev/null)") or ""
        if "SETUP-DONE" in out:
            theirs = {l.split()[1]: l.split()[2] for l in out.splitlines() if l.startswith("CHECK ")}
            head = next((l.split()[1:] for l in out.splitlines() if l.startswith("HEAD")), [])
            if theirs != sp.s["checks"] or head != [sp.s["short"]]:
                sp.refuse(self.slot)
                return self.drop(f"NOT THIS PC'S ADVISOR: commit {head} for {sp.s['short']}, checks {theirs} for {sp.s['checks']}")
            m["phase"] = "ready"
            sp.save()
            sp.say(f"{self.where}: ready after {(time.time() - m['rented']) / 60:.0f} min, its {len(theirs)} check answers the same as this PC's")
            self.lifeline()  # again, should the first not have reached it: two do no harm
        elif "SETUP-FAILED" in out:
            sp.say((self.ask("grep -v '^+' /root/setup.log | tail -15") or "")[-1500:])
            sp.refuse(self.slot)
            self.drop("ITS SETUP FAILED")
        elif time.time() - m["rented"] > SILENT_S:
            self.drop("its setup didn't end")

    def bring_home(self, t):
        """The run's record, saved moments and log, into the machine's folder here: home, retry (the pull
        failed: asked again at the next poll) or none (the machine holds no result)."""
        sp, m, i, seed = self.sp, self.m, t["id"], t["seed"]
        out = self.ask(f"cd /root && shopt -s nullglob; rm -f one.tgz; tar czf one.tgz $(ls -d bot-colab/runs.jsonl 2>/dev/null) bot-colab/shops/{seed} bot-colab/shops/{seed}-* "
                       f"bot-colab/agent/{seed}.jsonl bot-colab/agent/{seed}-*.jsonl "  # an LLM's decisions
                       f"split/{i}.log 2>/dev/null; echo SHA $(sha256sum < one.tgz)", timeout=300)
        sha = next((l.split()[1] for l in (out or "").splitlines() if l.startswith("SHA ")), None)
        got = STAGE / "home" / m["session"]
        shutil.rmtree(got, ignore_errors=True)
        got.mkdir(parents=True)
        if sha:
            cr.colab("download", "-s", m["session"], "/root/one.tgz", str(got / "one.tgz"), timeout=600)
        tgz = got / "one.tgz"
        if not sha or not tgz.is_file() or hashlib.sha256(tgz.read_bytes()).hexdigest() != sha:
            if self.pull_failed != i:
                sp.say(f"{self.where}: {seed} ended, but couldn't be fetched yet")
            self.pull_failed = i
            m["unfetched"] = m.get("unfetched", 0) + 1  # its own count: the machine answers all the while
            if m["unfetched"] * POLL_S > SILENT_S:
                self.drop("its runs can't be fetched")
            return "retry"
        m["unfetched"] = 0
        with tarfile.open(tgz) as tar:
            tar.extractall(got, filter="data")
        if sp.s.get("cli") == "claude" and (leaked := cr.token_in(got)):
            shutil.rmtree(got)
            self.drop(f"THE RUN HOLDS THE CLAUDE TOKEN ({', '.join(leaked[:3])}): not kept")
            sp.refuse(self.slot)  # after the drop, which hands the run out again
            return "retry"
        if (got / f"split/{i}.log").is_file():
            shutil.copy2(got / f"split/{i}.log", sp.dir / f"{i}.log")
        r = next((r for r in reversed(read_runs(got / "bot-colab/runs.jsonl")) if r["seed"] == seed and r["label"] == sp.s["label"] and not r.get("void")), None)
        if not r:
            return "none"
        self.dest().mkdir(parents=True, exist_ok=True)
        shutil.copytree(got / "bot-colab", self.dest(), dirs_exist_ok=True, ignore=cr.USAGE_IGNORE)
        shutil.rmtree(got)
        sp.done(t, r, self.dest() / "shops" / pathlib.PurePosixPath(r["states"]).name)
        return "home"


def seed_args(sp, seed):
    """botrun's arguments for one seed. `--bench` knows a seed's deck by itself; a pilot isn't one, so it is told."""
    return [*sp.s["args"], "--seeds", seed, *(["--deck", bench_data.bench_seeds([seed])[seed]] if sp.s["pilot"] else [])]


def expected(seeds):
    """Each seed's minutes on a high-RAM CPU machine, by the last finished split of the bot's: the others' times by the
    machines' measured speeds. {} when there is none."""
    for f in sorted((DATA / "split").glob("bench-gold-*/state.json"), key=lambda f: -f.stat().st_mtime):
        tasks = json.loads(f.read_text())["tasks"]
        if {t["seed"] for t in tasks if t["state"] == "done"} >= set(bench_data.bench_seeds(seeds)):
            return {t["seed"]: t["minutes"] * next((v for k, v in SPEED.items() if k in t["where"]), 1) for t in tasks}
    return {}


def deal(sp, machines):
    """`--overnight`: this PC goes to sleep, so every machine gets its share of the seeds left and plays them by itself;
    its runs come home when this PC is awake again. The shares take about equally long (`expected`). Asked again, the seeds
    not begun are dealt anew. Claude's plan isn't asked before these seeds: each run watches it itself (it waits at FIVE_WAIT). Waits for a machine in its setup or without its first seed. Whether it is done."""
    if any(m.m and (m.m["phase"] != "ready" or not sp.playing(m.slot) and sp.waiting(m.slot)) for m in machines):
        return False  # one just set up gets its first seed at the next poll
    ready, has, load = [m for m in machines if m.m and sp.playing(m.slot)], {}, {}
    if not ready:
        return False
    took, now = expected([t["seed"] for t in sp.s["tasks"]]), time.time()
    usual = sum(took.values()) / len(took) if took else 40
    for m in ready:
        # an earlier deal's script ends (the run it began goes on), and what it has begun stays with its machine
        out = m.ask(STOP_ALONE + "; cd /root/split; for p in $(ls -tr *.pid); do echo BEGUN ${p%.pid}; done")
        if out is None:
            return False  # tried again at the next poll, before anything has moved
        begun = [l.split()[1] for l in out.splitlines() if l.startswith("BEGUN ")]
        has[m.slot] = [t for i in begun for t in sp.s["tasks"] if t["state"] == "waiting" and t["slot"] == m.slot and i == f"{t['seed']}.{m.slot}.{t['tries'] + 1}"]
        t = sp.playing(m.slot)
        load[m.slot] = max(0, took.get(t["seed"], usual) - (now - t["started"]) / 60) + sum(took.get(t["seed"], usual) for t in has[m.slot])
    sp.s["since"]["night"] = int(now) + NIGHT_S
    if not sp.s["pilot"]:
        for t in sp.s["tasks"]:
            if t["state"] == "waiting" and not any(t in kept for kept in has.values()):
                t["slot"] = None
    left = [t for t in sp.s["tasks"] if t["state"] == "waiting" and t["slot"] is None]
    targets = {m.slot for m in ready if not m.aged()} or set(load)  # prefer fresh machines over aged ones for new overnight seeds
    for t in sorted(left, key=lambda t: -took.get(t["seed"], usual)):  # the longest first, each to whoever would be free first
        slot = min(targets, key=load.get)
        load[slot] += took.get(t["seed"], usual)
        t["slot"] = slot
    for m in ready:
        kept = has[m.slot]
        mine = kept + [t for t in left if t["slot"] == m.slot]
        sp.s["tasks"] = kept + [t for t in sp.s["tasks"] if t not in kept]  # those come next, here as there
        said = m.alone(sp.playing(m.slot)["id"], [f"{t['seed']}.{m.slot}.{t['tries'] + 1}" for t in mine])  # the ids `give` will name them by
        if not said or "ALONE" not in said:
            sp.undeal(m.slot)
            sp.say(f"{m.where}: couldn't be given its seeds for the night; it ends the one it plays")
        else:
            sp.say(f"{m.where}: plays on alone after {sp.playing(m.slot)['seed']}: {', '.join(t['seed'] for t in mine) or 'nothing left for it'}"
                   + (f" (about {load[m.slot] / 60:.1f} h)" if took else ""))
    sp.save()
    return True


def ask_for(session, kind, out):
    """`colab new` in the background, in a process that outlives this one: all else goes on meanwhile. Its pid."""
    with open(out, "w") as f:
        return subprocess.Popen(["colab", "new", "-s", session, *cr.MACHINES[kind]], stdin=subprocess.DEVNULL, stdout=f, stderr=f,
                                start_new_session=True, env=dict(os.environ, COLAB_CLI_ASSIGN_RETRIES="5")).pid


def stop_strays(sp, alive):
    """A machine asked for and given up on that came after all: Colab lists it as "?" (no session here), and
    it costs units. Only of a kind given up on in the last hour, and none while one is still asked for."""
    if any(m and m["phase"] == "asked" for m in sp.s["machines"].values()):
        return
    late = [hw for kind, hw in HARDWARE.items() if time.time() - sp.s["since"].get("no " + kind, 0) < 3600]
    for name in alive:
        if name.startswith("?") and any(hw in name for hw in late):
            sp.say(f"a machine came too late ({name[1:]}): stopped, {cr.colab('stop', '-s', name[1:].split()[0])[1].splitlines()[-1]}")


def sessions():
    """The names of the Colab sessions running ("?<endpoint> <hardware>" for one with no session here), or None
    when Colab couldn't be asked."""
    code, out = cr.colab("sessions", timeout=120)
    if code or not ("No active sessions" in out or "[" in out):
        return None
    names = {l.split("]")[0].split("[", 1)[1]: l for l in out.splitlines() if "[" in l and "]" in l and "[?]" not in l}
    strays = {"?" + l.split("]", 1)[1].strip() for l in out.splitlines() if l.startswith("[?]")}
    return set(names) - {"colab"} | strays


def units(sp):
    now = time.time()
    return sp.s["units"] + sum((now - m["rented"]) / 3600 * RATE[m["kind"]] for m in sp.s["machines"].values() if m and "rented" in m)


def checks_from(runs, n=CHECKS):
    """Saved moments for `check`: of the last full batch with its folders here, one a run, shops, blinds and packs
    in turn, each the latest in its run that took a few seconds."""
    out, screens = [], ["shop", "blind", "pack"]
    for r in sorted((r for r in runs if (r.get("label") or "").startswith("bench-gold-") and not r.get("budget")), key=lambda r: -r["time"]):
        folder = pathlib.Path(r["states"])
        for f in sorted(folder.glob(f"*-{screens[len(out) % 3]}.advice.json"), reverse=True):
            jkr = f.with_name(f.name.replace(".advice.json", ".jkr"))
            if 4000 < json.loads(f.read_text()).get("elapsed_ms", 0) < 15000 and jkr.is_file():
                out.append((f"{folder.name}-{jkr.stem}", jkr))
                break
        if len(out) == n:
            return out
    sys.exit(f"only {len(out)} saved moments to check a machine with (of {n})")


def claude_env(s):
    """play.sh's lines that sign a run here in on the batch's plan alone: nothing of the chat that started it, no API key."""
    if s.get("cli") != "claude":
        return ""
    home = CLAUDE_HOME[s["account"]]
    return "unset ${!CLAUDE@} ${!ANTHROPIC@}\nexport DISABLE_AUTOUPDATER=1" + (f" CLAUDE_CONFIG_DIR={shlex.quote(str(home))}" if home else "")


def prepare(sp):
    """This PC's side, the pack every machine gets and this PC's answers to the checks."""
    if windows_side.side(cr.NATIVE):
        if not sp.s.get("mods"):  # a new batch takes them as they are now and keeps them to its end
            if not any(t["tries"] for t in sp.s["tasks"]):
                wait_quiet(sp, "the bot's mods")
                windows_side.refresh(DATA, cr.NATIVE, cr.SAVE, sp.say)
            sp.s["mods"] = windows_side.mods_print(cr.NATIVE / "BotMods")
            sp.save()
        elif sp.s["mods"] != (now := windows_side.mods_print(cr.NATIVE / "BotMods")):
            sys.exit(f"the bot's mods here ({now}) aren't those this batch began with ({sp.s['mods']}): put them back, or start a new batch")
    Pc(sp).build()
    s, stage, clis = sp.s, STAGE / sp.s["label"], (sp.s.get("cli", "vibe"),) if sp.s.get("agent") else ()
    s["short"] = git("rev-parse", "--short", "HEAD", cwd=WORKTREE)
    (sp.dir / "play.sh").write_text(PLAY.replace("{split}", shlex.quote(str(sp.dir))).replace("{repo}", shlex.quote(str(WORKTREE))).replace("{nice}", "nice -n 19").replace("{before}", claude_env(s))
                                    .replace("{env}", f"PATH={shlex.quote(str(ADVISOR.parent))}:$PATH BAV_BOT_DIR={shlex.quote(str(DATA / 'bot'))}"))
    if s.get("checks") and (stage / "rest.tgz").is_file() and (stage / "game.tgz").is_file():
        return sp.save()
    wait_quiet(sp, "the pack (a copy of the bot's profile)")
    shutil.rmtree(stage, ignore_errors=True)
    stage.mkdir(parents=True)
    stage.chmod(0o700)  # an agent's pack holds its key
    root = stage / "root"
    (root / "check").mkdir(parents=True)
    (root / "split").mkdir()
    (root / "split/contact").write_text("")
    cr.pack_game(root)
    cr.pack_agents(root, clis)
    for name, jkr in checks_from(all_runs()):
        shutil.copy2(jkr, root / "check" / f"{name}.jkr")
    (root / "check.py").write_text(CHECK_PY.replace("{timing}", " ".join(sorted(TIMING))))
    (root / "lifeline.py").write_text(LIFELINE)
    short = f"git -C /root/balatro-advisor config core.abbrev {len(s['short'])}\n"
    (root / "setup.sh").write_text(cr.setup_script(s["commit"], clis).replace(
        "echo SETUP-DONE", short + "BALATRO_EXE=/root/game/Balatro.exe python3 /root/check.py /root/.cargo/bin/balatro-advisor /root/check || fail\n"
        "chmod -R go-rwx /root/check || fail  # saves of the benchmark's own seeds: not for an agent's user\necho SETUP-DONE"))
    (root / "play.sh").write_text(PLAY.replace("{split}", "/root/split").replace("{repo}", "/root/balatro-advisor").replace("{nice}", "")
                                  .replace("{before}", "chmod 700 /root/split; " + cr.BETWEEN.replace("{cli}", clis[0]).replace("{history}", cr.HISTORY[clis[0]] or "/nonexistent-none")
                                           + ("\n" + cr.TOKEN_ENV if clis[0] == "claude" else "") if clis else "")
                                  .replace("{env}", "PATH=/root/.cargo/bin:/root/.local/bin:$PATH BALATRO_EXE=/root/game/Balatro.exe BAV_BOT_DIR=/root/bot-colab BAV_VIBE_RUN=/root/vibe-run/vibe_run.py"))
    for f in ("setup.sh", "play.sh"):
        (root / f).chmod(0o755)
    cr.tar_parts(root, stage)
    out = subprocess.run(["nice", "-n", "19", "python3", str(root / "check.py"), str(ADVISOR), str(root / "check")], capture_output=True, text=True).stdout
    s["checks"] = {l.split()[1]: l.split()[2] for l in out.splitlines() if l.startswith("CHECK ")}
    if len(s["checks"]) != CHECKS:
        sys.exit(f"this PC's own checks failed: {out}")
    shutil.rmtree(root)
    sp.save()
    sp.say(f"this PC: built and packed, {len(s['checks'])} check answers")


def drop_key(sp):
    """An LLM batch's pack for the machines holds the Vibe key: gone when no machine needs it (`prepare` makes it anew)."""
    if sp.s.get("agent"):
        shutil.rmtree(STAGE / sp.s["label"], ignore_errors=True)


def finish(sp):
    s = sp.s
    done = [t for t in s["tasks"] if t["state"] == "done"]
    sp.say(f"split tasks finished: {len(done)} of {len(s['tasks'])} runs, {sum(t['won'] for t in done)} won, about {s['units']:.1f} units"
           + "".join(f"; {t['seed']} FAILED" for t in s["tasks"] if t["state"] == "failed"))
    again = [f"{t['seed']} ({t['tries']})" for t in s["tasks"] if t["tries"] > 1]
    if again:  # an LLM plays a seed differently each time, so one started over is told
        sp.say(f"started more than once: {', '.join(again)}")
    drop_key(sp)
    if s["pilot"] and not s.get("agent"):
        for seed in dict.fromkeys(t["seed"] for t in s["tasks"]):
            sides = {t["slot"]: (t, json.loads((sp.dir / f"{t['id']}.json").read_text())) for t in done if t["seed"] == seed}
            if "pc" not in sides:
                continue
            here, ours = sides.pop("pc")
            for t, r in sides.values():
                d = differences((ours, pathlib.Path(here["folder"])), (r, pathlib.Path(t["folder"])))
                same = f"the same run ({len(r['log'])} log lines, {len(list(pathlib.Path(t['folder']).glob('*.advice.json')))} saved analyses)"
                sp.say(f"{seed}: {t['where']} against this PC: {'DIFFERS: ' + '; '.join(d) if d else same}, {r['minutes']} min against {ours['minutes']}")


def status(sp):
    s = sp.s
    count = collections.Counter(t["state"] for t in s["tasks"])
    print(f"{s['label']}: " + ", ".join(f"{n} {k}" for k, n in count.items()) + f"; about {units(sp):.1f} units")
    for t in s["tasks"]:
        if t["state"] != "waiting":
            print(f"  {t['seed']} {t['state']} on {t['where']}" + (f": {'WON' if t['won'] else 'Ante ' + str(t['ante'])}, {t['minutes']} min" if t["state"] == "done"
                                                             else f", {(time.time() - t['started']) / 60:.0f} min so far" if t["state"] == "playing" else ""))
    for slot, m in s["machines"].items():
        if m:
            print(f"  machine {slot}: {m['session']} ({m['kind']}), {m['phase']}")


def settled(sp):
    """Nothing for this PC to do before a nap: every machine that may play has its seed (`--settled`)."""
    if (sp.dir / "overnight").exists():
        return False  # the seeds are to be dealt first
    s, waiting = sp.s, any(t["state"] == "waiting" for t in sp.s["tasks"])
    for slot in SLOTS[1:]:
        if s["machines"].get(slot):
            if not sp.playing(slot):
                return False
        elif waiting and s["colab"].get(slot) != "none" and not s["since"].get("week") and s["since"].get(f"held {slot}", 0) < time.time():
            return False  # one is to be rented yet
    return True


def drain(sp):
    """Asks the running batch to drain its machines: it looks for this file at every poll."""
    held = [f"{m['session']} ({'plays ' + t['seed'] if (t := sp.playing(slot)) else m['phase']})" for slot, m in sp.s["machines"].items() if m]
    if not held and set(sp.s["colab"].values()) <= {"none"}:
        return print(f"{sp.s['label']}: it plays on this PC alone, nothing to drain")
    (sp.dir / "drain").touch()
    print(f"{sp.s['label']}: asked to drain {', '.join(held) or 'its machines (none is up now)'}; split.log says when it begins, within minutes")


def start_dashboard(sp, port=8765, disabled=False):
    """The orchestrator alone starts a sidecar; pilots and opted-out splits do not."""
    if disabled or sp.s.get("pilot"):
        return None
    try:
        import bench_dash
        return bench_dash.ensure_for_split(sp.dir, data_dir=DATA, port=port, active=True, owner_pid=os.getpid())
    except Exception as e:
        print(f"dashboard not started for {sp.s.get('label')}: {type(e).__name__}: {e}", file=sys.stderr, flush=True)
        return None


def finish_dashboard(reference):
    if reference:
        try:
            import bench_dash
            bench_dash.finish_dashboard(reference)
        except Exception as e:
            print(f"dashboard finish marker failed: {type(e).__name__}: {e}", file=sys.stderr, flush=True)


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    p.add_argument("--commit", help="the revision to play (default: a cut split's own, else origin/main's); it must be on GitHub")
    p.add_argument("--seeds", default=",".join(bench_data.bench_seeds()), help="which of BAVALL01-45, the deck by the seed (default all); BAVANG01-25 are the benchmark before it, on Anaglyph Deck")
    p.add_argument("--pilot", metavar="SEEDS", help="every machine plays all of these, then the runs are compared")
    p.add_argument("--colab", help="v5e, cpu or auto (v5e, else cpu), or one for each machine: v5e,cpu; none: this PC alone, a resumed batch's machines drained (default: auto, an LLM's batch cpu)")
    p.add_argument("--colab-only", action="store_true", help="no seed on this PC; one it already plays ends here. For this start only: the batch resumed without it plays here again")
    p.add_argument("--max-units", type=float, default=40, help="hand a Colab machine no seed past this many units (default %(default)s)")
    p.add_argument("--agent-model", metavar="MODEL", help="an LLM plays, choosing over the advice: a Vibe model id, or claude-... for Claude Code")
    p.add_argument("--claude-account", choices=cr.CLAUDE_ACCOUNTS, help="whose plan a Claude batch uses, from start to end (default: the calling chat's own; a chat can't name the other. main: ~/.claude-main; secondary: ~/.claude)")
    p.add_argument("--agent-thinking", default="high", choices=["low", "medium", "high", "xhigh", "max"])
    p.add_argument("--status", action="store_true")
    p.add_argument("--settled", action="store_true", help="exit 0 when every Colab machine of the newest batch has its seed, 1 when one still needs this PC")
    p.add_argument("--drain-colab", action="store_true", help="the running batch's Colab machines end the seed they play and are stopped, none is rented again; this PC goes on. Nothing is restarted")
    p.add_argument("--overnight", action="store_true", help="before this PC sleeps: the running batch's Colab machines get the seeds left and play them by themselves; the runs come home once it is awake. Asked again, the seeds not begun are dealt anew. Nothing is restarted")
    p.add_argument("--stop-machines", action="store_true")
    p.add_argument("--no-dash", action="store_true", help="do not start the read-only live dashboard for this split")
    p.add_argument("--dash-port", type=int, default=8765, help="preferred loopback dashboard port (busy: ephemeral fallback)")
    a = p.parse_args()
    known = [Split(f.parent.name) for f in sorted((DATA / "split").glob("*/state.json"), key=lambda f: f.stat().st_mtime)]
    if a.settled:
        sys.exit(0 if not known or settled(known[-1]) else 1)
    if a.status:
        for sp in known:
            status(sp)
        return
    (DATA / "split").mkdir(parents=True, exist_ok=True)
    lock = open(DATA / "split/lock", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        if a.drain_colab:
            return drain(known[-1])  # the running one saves its state at every poll
        if a.overnight:
            (known[-1].dir / "overnight").touch()
            return print(f"{known[-1].s['label']}: asked; split.log says within minutes what each machine got (one in its setup is waited for)")
        sys.exit("a split is running already (--status)")
    if a.overnight:
        sys.exit("no batch is running")
    if a.drain_colab:
        sys.exit("no batch is running; --stop-machines stops the machines of one that was cut, the batch's own command with --colab none goes on with it and drains them")
    if a.stop_machines:
        for sp in known:
            for slot in SLOTS[1:]:
                c = Colab(sp, slot, 0)
                if c.m:
                    t = sp.playing(slot)
                    if t and c.m["phase"] == "ready":
                        c.bring_home(t)
                    if c.m and c.m["phase"] == "asked":
                        with contextlib.suppress(ProcessLookupError):
                            os.killpg(c.m["pid"], signal.SIGKILL)
                        sp.s["since"]["no " + c.m["kind"]] = int(time.time())
                        if c.m["session"] in (sessions() or ()):
                            cr.colab("stop", "-s", c.m["session"])
                        sp.s["machines"][slot] = None
                        sp.save()
                        print("one was still asked for: it can come up to 10 minutes late, so look at `colab sessions` then")
                    if c.m:
                        c.drop("stopped on request")
            if not any(sp.s["machines"].values()):
                drop_key(sp)
        print(cr.colab("sessions")[1])
        return
    git("fetch", "-q", "origin")
    agent = [a.agent_model, a.agent_thinking] if a.agent_model else None
    cli = "claude" if agent and a.agent_model.startswith("claude-") else "vibe"
    if a.claude_account and cli != "claude":
        p.error("--claude-account goes with a claude-... model")
    account = cr.claude_account(a.claude_account) if cli == "claude" else None
    cut = [sp for sp in known if sp.s["pilot"] == bool(a.pilot) and sp.s.get("agent") == agent
           and any(t["state"] in ("waiting", "playing") + (("failed",) if agent else ()) for t in sp.s["tasks"])]
    if cut and not a.commit:  # main may have moved since: a cut split goes on at its own commit
        a.commit = cut[-1].s["commit"]
    if not cut:
        windows_side.tools(REPO, cr.NATIVE, sys.argv)
    commit = git("rev-parse", (a.commit or "origin/main") + "^{commit}")
    if not git("branch", "-r", "--contains", commit):
        sys.exit(f"{commit[:7]} isn't on GitHub: the machines clone it, so push it first")
    a.colab = a.colab or ("cpu" if agent else "auto")
    kinds = a.colab.split(",") if "," in a.colab else [a.colab] * 2
    if len(kinds) != 2 or set(kinds) - {"v5e", "cpu", "auto", "none"}:
        p.error("--colab: v5e, cpu, auto or none, one or two of them")
    if a.colab_only and (a.pilot or set(kinds) == {"none"}):
        p.error("--colab-only needs a Colab machine, and a pilot needs this PC")
    short = git("rev-parse", "--short", commit)
    pilot = [s for s in (a.pilot or "").split(",") if s]
    label = agent_play.bench_label(short, *agent, cli=cli) if agent else f"bench-gold-{short}"
    if pilot:
        label = "split-pilot-" + (label.removeprefix("llm-gold-") if agent else short)
    slots = ["pc"] + [s for s, k in zip(SLOTS[1:], kinds) if k != "none"]
    seeds = pilot or [s for s in a.seeds.split(",") if s]
    if why := bench_data.bench_error(seeds):
        p.error(why)
    sp = Split(label)
    (sp.dir / "drain").unlink(missing_ok=True)  # an earlier drain is over: `--colab` says what runs now
    if not sp.s:
        order = longest_first(seeds, all_runs())
        if pilot:
            tasks = [(s, slot) for s in order for slot in slots]
            args = ["--stake", "GOLD", "--label", label, "-v"]  # --bench's own settings, its label aside (the deck: `seed_args`)
        else:
            played = logged(label)
            tasks = [(s, None) for s in order if s not in played]
            args = ["--bench", "-v"]
        if agent:
            args += ["--strategy", "agent", "--agent-model", agent[0], "--agent-thinking", agent[1], "--agent-cli", cli]
        sp.begin(label, commit, tasks, args, bool(pilot), dict(zip(SLOTS[1:], kinds)), agent, cli, account)
        sp.say(f"{label}: {len(tasks)} runs, in order {', '.join(dict.fromkeys(s for s, _ in tasks))}")
    else:
        if account != sp.s.get("account"):
            sys.exit(f"this batch plays on the {sp.s['account']} plan and this is {account}: it goes on from a chat on {sp.s['account']}, or waits (one plan a task)")
        sp.again(pilot or longest_first(seeds, all_runs()), dict(zip(SLOTS[1:], kinds)))
        sp.say(f"{label}: resumed, {sp.left()} left to hand out")
    sp.s["colab_only"] = a.colab_only
    sp.save()
    if cli == "claude" and len(slots) > 1:
        cr.claude_token(sp.s["account"])  # fails before a machine is taken
    if len(slots) > 1 or any(sp.s["machines"].values()):
        cr.start_usage_tracking(sp.dir / cr.USAGE_SIDECAR)
    prepare(sp)
    dash_reference = start_dashboard(sp, a.dash_port, a.no_dash)
    if dash_reference:
        atexit.register(finish_dashboard, dash_reference)
    # a slot of kind none too: a machine it still has from before a resume is drained, not forgotten
    pc, machines, told = Pc(sp), [Colab(sp, slot, a.max_units) for slot in SLOTS[1:]], False
    while any(t["state"] in ("waiting", "playing") for t in sp.s["tasks"]) or any(m.m for m in machines):
        pc.step()
        if sp.draining() and not told:
            told = True
            sp.say("Colab: draining; each machine ends the seed it plays and is stopped" + ("" if a.colab_only else ", this PC goes on"))
        alive = sessions()
        if alive:
            stop_strays(sp, alive)
        for m in machines if alive is not None else []:
            try:
                m.step(alive)
            except SystemExit as e:  # an upload that failed for good: this machine only
                m.drop(str(e))
            except (OSError, ValueError, tarfile.TarError) as e:
                sp.say(f"Colab {m.slot}: {type(e).__name__}: {e}")
        if (sp.dir / "overnight").exists() and alive is not None and deal(sp, machines):
            (sp.dir / "overnight").unlink()
        stuck = sp.nobody() and any(t["state"] == "waiting" for t in sp.s["tasks"])
        if (sp.gave_up() or stuck) and not any(t["state"] == "playing" for t in sp.s["tasks"]):
            for m in machines if alive is not None else []:
                if m.m and m.m["phase"] != "asked":
                    m.drop("no more runs now")
            if not any(m.m for m in machines):
                drop_key(sp)
                sp.save()
                week = sp.s["since"].get("week")
                why = f"Claude's week is nearly used up, open again {time.strftime('%m-%d %H:%M', time.localtime(week))}" if week \
                    else "this PC is kept out (--colab-only) and no Colab machine may take a seed" if stuck else f"the model couldn't be reached {GONE_MAX} times in a row"
                return sp.say(f"STOPPED: {why}; {sp.left()} seeds left, the same command goes on")
        sp.save()
        time.sleep(POLL_S)
    finish(sp)
    if not pilot:
        for line in bench_data.batch_handoff(label, DATA):
            sp.say(line)
    finish_dashboard(dash_reference)


if __name__ == "__main__":
    main()
