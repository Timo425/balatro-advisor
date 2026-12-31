#!/usr/bin/env python3
"""Where balatro-advisor stands, printed on demand from the repo and the local data, never stored.
Run it, and read docs/owner-view.md, before brainstorming, judging a gap or picking work
(CLAUDE.md).

    tools/status.py
    tools/status.py --stale-days 7 --stale-commits 20

Four parts:
- code: HEAD and the recent commits, counted by their stage prefix; the history and shop checks
  their messages name (CLAUDE.md step 4); how long `cargo test`'s logged steps took last against
  the time before (D21, amended 2026-11-28); CLAUDE.md's and docs/workflow.md's sizes against what
  Antigravity reads of each (GEMINI.md and AGENTS.md include them).
- the owner's play, from ~/.local/share/balatro-advisor/history/<seed>/ (the live page's saved
  states). The game deletes its save on a game over, so no state shows the loss: a run is
  "won" when its last state has `won` set, "lost" (most likely) when its last state is a blind's
  last hand with the target not reached and nothing after it, and "left" when the saves stop
  between hands or with hands left (a restart, a quit, or the run still going). Ante 1 runs that
  ended are counted apart: the owner restarts weak starts there. The runs span many advisor
  versions. And the engine's score against the game's on every hand the history pairs, the
  mismatches with no known cause flagged (`balatro-advisor hands --history`, kept until the
  history or the installed binary changes).
- the bot, from ~/.local/share/balatro-advisor/bot/runs.jsonl and every other machine's
  bot-<machine>/runs.jsonl (synced in by Syncthing), `void` runs left out (see tools/botrun.py's
  docstring), by the machine and the commit each run played: a series never mixes machines.
- every numbered gap in docs/design.md "Known gaps" in one line: the replay fixtures waiting on
  it (`pending_gap`), the commits that name it (`git log --grep`: noisy, it matches the body and
  passing mentions), the queue's cards on it (docs/queue.md: placed above "Found along the way",
  parked below it; else the card whose text names it; `NO CARD` when none does and its title
  doesn't end "(closed <date>)" or "(done <date>)") and the owner's impact rating
  from docs/owner-view.md.

What isn't on this machine (a cloud session has only tracked files) prints "not available
here". A measurement older than --stale-days or --stale-commits is marked STALE.
"""
import argparse
import collections
import datetime
import json
import os
import pathlib
import re
import shutil
import statistics
import subprocess

if __package__:
    from . import bench_data
    from .claim import claim_flag
else:
    import bench_data
    from claim import claim_flag

REPO = pathlib.Path(__file__).resolve().parent.parent
# the advisor's data folder, as calibration.rs `default_dir` finds it
DATA = pathlib.Path(os.environ.get("XDG_DATA_HOME") or pathlib.Path.home() / ".local/share") / "balatro-advisor"
STAGES = ("valuation", "simulated player", "moves tried", "noise", "engine", "tools", "docs", "refactor")


def git(*args):
    out = subprocess.run(["git", "-C", str(REPO), *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    return out.stdout.strip() if out.returncode == 0 else ""


def day(ts):
    """A Unix time as a local date (the owner's time zone)."""
    return datetime.datetime.fromtimestamp(ts).strftime("%Y-%m-%d")


def age_days(ts):
    return (datetime.datetime.now().timestamp() - ts) / 86400


def stale(days=None, commits=None, args=None):
    why = []
    if days is not None and days > args.stale_days:
        why.append(f"{days:.0f} days")
    if commits is not None and commits > args.stale_commits:
        why.append(f"{commits} commits")
    return f"  STALE ({', '.join(why)} old)" if why else ""


def commits_since(ts):
    """Commits on HEAD made after a Unix time."""
    out = git("rev-list", "--count", f"--since={int(ts)}", "HEAD")
    return int(out) if out else None


def code(args):
    print("## Code")
    head = git("log", "-1", "--format=%h %as %s")
    if not head:
        print("not available here (not a git checkout)")
        return
    print(f"HEAD {head}")
    since = (datetime.date.today() - datetime.timedelta(days=args.days)).isoformat()
    subjects = git("log", f"--since={since}", "--format=%s").splitlines()
    by = collections.Counter()
    for s in subjects:
        prefix = s.split(":", 1)[0].lower() if ":" in s else ""
        for p in [x.strip() for x in prefix.split(",")] or [""]:
            by[p if p in STAGES else "other"] += 1
    print(f"commits in the last {args.days} days: {len(subjects)} ({', '.join(f'{k} {v}' for k, v in by.most_common())})"
          "  [a commit with two stage prefixes counts in both]")
    for line in git("log", "-8", "--format=%h %as %s").splitlines():
        print("  " + line[:150])
    history_checks()
    shop_checks()
    rules_size()
    test_times()


# The steps of `cargo test` that log their runs (crates/core/tests/common/stamp.rs), shown so a
# test suite that grows is seen where work is picked (D21, amended 2026-11-28)
TEST_STEPS = ("replay_fixtures", "deadline_labels")


def test_times():
    """Each logged `cargo test` step's last finished run in this checkout against the first of the
    last 30 days, with how many items each ran: growth by many small steps shows, which against
    the run just before it wouldn't (a run's time moves a few percent with the machine's load)"""
    import importlib.util
    spec = importlib.util.spec_from_file_location("checks", REPO / "tools" / "checks.py")
    checks = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(checks)
    runs = [r for r in checks.read_log(os.path.join(checks.temp_dir(), "balatro-advisor-checks.tsv"))
            if r["check"] in TEST_STEPS and r["end"] == "done" and r["ended"] and checks.scope(r) == "(all)"
            and checks.same_dir(r["crate"], checks.CRATE)]
    parts = []
    for step in TEST_STEPS:
        its = [r for r in runs if r["check"] == step]
        if not its:
            continue
        last = its[-1]
        took = last["ended"] - last["when"]
        line = f"{step} {checks.took(took)} ({day(last['when'])}, {len(last['items'])} items)"
        month = [r for r in its if r["when"] >= last["when"] - 30 * 86400]
        if month[0] is not last:
            first = month[0]
            before = first["ended"] - first["when"]
            line += f"; {day(first['when'])} {checks.took(before)}, {len(first['items'])} items" + (f" ({took / before - 1:+.0%})" if before else "")
        parts.append(line)
    print("cargo test's logged steps here: " + ("; ".join(parts) + "  [`tools/checks.py --times <step>`: the items that grew]" if parts else "none yet (logged since 9f79bd1)"))


def history_checks():
    """The last full history check and the filtered ones since, by the commits' `History-check:`
    lines, anywhere in the message (CLAUDE.md step 4: after three filtered ones the next runs in
    full, against the last full one's commit); skipped ones aren't counted"""
    ran = []
    for rec in git("log", "--format=%h %as%x00%B%x1e").split("\x1e"):
        c, _, body = rec.strip().partition("\0")
        found = re.findall(r"^History-check:[ \t]*(.*\S)", body, re.M | re.I)
        if found and not found[-1].lower().startswith("skipped"):
            ran.append((c, found[-1]))
    full = next((i for i, (_, v) in enumerate(ran) if v.lower().startswith("full")), None)
    if full is None:
        print("history check: no full one recorded (`History-check: full`): the next one runs in full")
        return
    due = ": the next one runs in full, its before at that commit" if full >= 3 else ""
    filtered = "; ".join(f"{c.split()[0]} {v}" for c, v in ran[:full])
    print(f"history check: the last full one at {ran[full][0]}; {full} filtered since{f' ({filtered})' if filtered else ''}{due}")


# the stages whose commits change the advice (CLAUDE.md step 6), so may move a shop's top pick
ADVICE = ("valuation", "simulated player", "simulated game", "moves tried", "noise", "engine")


def shop_checks():
    """The last shop check, by the commits' `Shop-check:` lines (CLAUDE.md step 4), and the
    advice commits since that name none (skipped ones name theirs); from the rule's first commit"""
    since = git("log", "--reverse", "--format=%h", "-S", "Shop-check", "--", "CLAUDE.md").split()
    if not since:
        return
    bare = []
    for rec in git("log", f"{since[0]}~1..HEAD", "--format=%h %as %s%x00%B%x1e").split("\x1e"):
        head, _, body = rec.strip().partition("\0")
        if not head:
            continue
        found = re.findall(r"^Shop-check:[ \t]*(.*\S)", body, re.M | re.I)
        if found:
            print(f"shop check: the last at {head.split()[0]} ({found[-1]}){'; none named since by ' + ', '.join(bare) if bare else ''}")
            return
        prefix = head.split(" ", 2)[2].partition(":")[0]
        if any(p.strip() in ADVICE for p in prefix.split(",")):
            bare.append(head.split()[0])
    print(f"shop check: none recorded (`Shop-check:`){'; advice commits without one: ' + ', '.join(bare) if bare else ''}")


def rules_size():
    """Antigravity reads a rule file up to 24,000 bytes, includes expanded (its agy-customizations
    skill, docs/rules.md), and cuts the rest: GEMINI.md includes CLAUDE.md, AGENTS.md includes
    docs/workflow.md (its steps, which CLAUDE.md points to), so past that a file's end never
    reaches it"""
    for name, via in (("CLAUDE.md", "GEMINI.md"), ("docs/workflow.md", "AGENTS.md")):
        n = (REPO / name).stat().st_size
        if n > 23000:
            print(f"{name}: {n} bytes, {'over' if n > 24000 else 'near'} the 24,000 Antigravity reads ({via}): "
                  "past it the end of the file is cut")


def run_state(path):
    """The advisor's reading of one saved state, or None (no advisor installed, or it can't read it)."""
    if not shutil.which("balatro-advisor"):
        return None
    out = subprocess.run(["balatro-advisor", "state", "--file", str(path), "--json"], capture_output=True, text=True, encoding="utf-8", errors="replace")
    try:
        return json.loads(out.stdout)
    except ValueError:
        return None


def ending(s):
    """How a run's saves end: won, lost (most likely) or left, from its last state (module docstring)."""
    if s.get("won"):
        return "won"
    blind = s.get("current_blind") or {}
    if s.get("screen") == "selecting_hand" and s.get("hands_left") == 1 and blind.get("scored", 0) < blind.get("target", 0):
        return "lost"
    return "left"


def claims():
    """The claims on the queue's cards (tools/claim.py) as the fixtures repo was last pulled (at a chat's start)."""
    print("\n## Claims on the queue's cards (tools/claim.py list for the live ones)")
    fx = REPO / "tests/fixtures/private"
    files = sorted((fx / "claims").glob("*.md")) if (fx / "claims").is_dir() else []
    if not files:
        print("None: every card in docs/queue.md is free.")
    for f in files:
        out = subprocess.run(["git", "-C", str(fx), "log", "-1", "--format=%ct", "--", f"claims/{f.name}"],
                             capture_output=True, text=True).stdout.strip()
        age = age_days(int(out)) if out else None
        text = f.read_text(encoding="utf-8")
        state = next((l[len("- State:"):].strip() for l in text.splitlines() if l.startswith("- State:")), "?")
        flag = claim_flag(state, age * 24 if age is not None else None)
        print(f"- {f.stem}: {'?' if age is None else f'{age:.1f} days'} since its last change; {state}"
              + (f"  {flag}" if flag else ""))


def cards():
    """Cards finished lately: the wall time from claim to release (the fixtures repo's claims/, which
    counts sleep and waiting) beside the check hours the finishing commit names (`Check-time:`)."""
    print("\n## Cards finished in the last 30 days (wall time from claim to release; check hours from the commit)")
    fx = REPO / "tests/fixtures/private"
    def fxlog(*a):
        return subprocess.run(["git", "-C", str(fx), "log", "--since=30.days", *a, "--", "claims/"],
                              capture_output=True, text=True).stdout
    def events(flt):
        out, ts = {}, None
        for line in fxlog(f"--diff-filter={flt}", "--name-only", "--format=@%ct").splitlines():
            if line.startswith("@"):
                ts = int(line[1:])
            elif line.endswith(".md") and ts:
                out.setdefault(pathlib.Path(line).stem, []).append(ts)
        return out
    took, released = events("A"), events("D")
    checks = {}
    for body in git("log", "--since=30.days", "--format=%B%x00").split("\x00"):
        for line in body.splitlines():
            m = re.match(r"Check-time:\s*([\d.]+)\s*h,\s*claim\s+(\S+)", line.strip())
            if m:
                checks[m.group(2)] = float(m.group(1))
    rows = []
    for slug, ends in released.items():
        end = max(ends)
        starts = [t for t in took.get(slug, []) if t <= end]
        wall = (end - max(starts)) / 3600 if starts else None
        rows.append((end, slug, wall, checks.get(slug)))
    if not rows:
        print("None released yet (claims by tools/claim.py since 2026-12-04).")
    for end, slug, wall, chk in sorted(rows, reverse=True)[:12]:
        w = "?" if wall is None else f"{wall:.1f} h"
        c = "no Check-time line" if chk is None else f"{chk:.1f} h of checks"
        print(f"- {day(end)} {slug}: {w} wall, {c}")


def owner(args):
    print("\n## The owner's play (history)")
    hist = DATA / "history"
    runs = sorted(p for p in hist.glob("*") if p.is_dir() and any(p.glob("*.jkr"))) if hist.is_dir() else []
    if not runs:
        print(f"not available here (no {hist})")
        return
    rows = []
    for d in runs:
        files = sorted(d.glob("*.jkr"))
        first, last = files[0].name, files[-1].name
        s = run_state(files[-1]) or {}
        rows.append({
            "seed": d.name, "states": len(files),
            "start": int(first.split("-")[0]) / 1000, "end": int(last.split("-")[0]) / 1000,
            "first_ante": int(re.search(r"-a(\d+)-", first).group(1)),
            "ante": s.get("ante", int(re.search(r"-a(\d+)-", last).group(1))),
            "deck": s.get("deck", "?"), "stake": s.get("stake", "?"),
            "ended": ending(s) if s else "?",
        })
    rows.sort(key=lambda r: r["start"])
    newest = max(r["end"] for r in rows)
    print(f"{len(rows)} runs, {day(rows[0]['start'])} .. {day(newest)}; newest saved state {day(newest)}{stale(days=age_days(newest), commits=commits_since(newest), args=args)}"
          f" (a copy pulled from another machine is as new as its last pull; the history keeps the newest runs, up to 500 MB)")
    print(f"advisor versions: the runs span {commits_since(rows[0]['start']) or '?'} commits since the first, "
          f"{commits_since(newest) or 0} of them after the newest state: they judge the advisor as it was then")
    if not shutil.which("balatro-advisor"):
        print("balatro-advisor isn't installed: deck, stake and endings unknown ('?'), antes from file names")
    by = collections.Counter((r["deck"], r["stake"]) for r in rows)
    print("deck and stake: " + ", ".join(f"{d} stake {s} x{n}" for (d, s), n in by.most_common()))
    ends = collections.Counter(r["ended"] for r in rows)
    print(f"endings: won {ends['won']}, lost (last hand short, nothing after) {ends['lost']}, "
          f"left (saves stop between hands or with hands left) {ends['left']}" + (f", unknown {ends['?']}" if ends["?"] else ""))
    a1 = [r for r in rows if r["ante"] == 1 and r["ended"] != "won"]
    print(f"ended in Ante 1 (the owner's restarts, or a loss there; the saves can't tell): {len(a1)}"
          f" ({sum(r['ended'] == 'left' for r in a1)} left, {sum(r['ended'] == 'lost' for r in a1)} on a last hand)")
    reached = collections.Counter(r["ante"] for r in rows if r["ended"] != "won")
    print("ante reached, runs not won: " + ", ".join(f"a{a} x{n}" for a, n in sorted(reached.items())))
    late = [r["seed"] for r in rows if r["first_ante"] > 1]
    if late:
        print(f"saved from mid-run only (the live page started late): {', '.join(late)}")
    print("last 8 runs: " + "; ".join(f"{day(r['start'])} {r['seed']} a{r['ante']} {r['ended']}" for r in rows[-8:]))
    hands_check(runs)


# handlog.rs `Hand::cause`: the one cause that is the save's rounding, not the engine (the game
# floors a float the save writes rounded, so the engine can't see it); every other cause names
# where to look for an engine bug
ROUNDING = "off by one chip"


def hands_check(runs):
    """The engine's score against the game's on every hand the history pairs (`balatro-advisor
    hands --history`), so a scoring bug in real play shows where work is picked: only the
    mismatches with no known cause count. The scan takes minutes, so its counts are kept in the
    temp folder and reused while the history and the installed binary are the same."""
    exe = shutil.which("balatro-advisor")
    if not exe:
        print("hands vs engine: not available here (balatro-advisor isn't installed)")
        return
    files = [f for d in runs for f in d.glob("*.jkr")]
    b = os.stat(exe)
    key = [len(files), max(f.stat().st_mtime for f in files), b.st_size, b.st_mtime]
    cache = pathlib.Path(os.environ.get("TEMP") or os.environ.get("TMPDIR") or "/tmp") / "balatro-advisor-status-hands.json"
    got = None
    try:
        got = json.loads(cache.read_text(encoding="utf-8"))
        if got.get("key") != key:
            got = None
    except (OSError, ValueError):
        pass
    if got is None:
        print("hands vs engine: pairing the history's hands (a few minutes; kept until the history or the binary changes)...", flush=True)
        low = {"creationflags": subprocess.IDLE_PRIORITY_CLASS} if os.name == "nt" else {}
        cmd = [exe, "--json", "hands", "--history"]
        if os.name != "nt" and shutil.which("nice"):
            cmd = ["nice", "-n", "19", *cmd]
        out = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace", **low)
        try:
            hands = json.loads(out.stdout)["hands"]
        except (ValueError, KeyError, TypeError):
            print(f"hands vs engine: the scan failed (exit {out.returncode}): {out.stderr.strip()[:200]}")
            return
        bad = [h["cause"] for h in hands if h["verdict"] == "mismatch"]
        got = {"key": key, "when": datetime.datetime.now().timestamp(), "compared": len(hands),
               "rounding": sum(c.startswith(ROUNDING) for c in bad),
               "unexplained": dict(collections.Counter(c for c in bad if not c.startswith(ROUNDING)))}
        cache.write_text(json.dumps(got), encoding="utf-8")
    n = sum(got["unexplained"].values())
    head = f"hands vs engine: {got['compared']} of the history's hands compared ({day(got['when'])})"
    rounding = f"; {got['rounding']} off by a chip, the save's rounding" if got["rounding"] else ""
    if n:
        print(f"{head}: {n} UNEXPLAINED MISMATCH{'ES' if n > 1 else ''} ("
              + ", ".join(f"{c} {k}" for c, k in got["unexplained"].items()) + f"){rounding}."
              " `balatro-advisor hands --history` lists them; `--capture N --name NAME` makes one a golden case")
    else:
        print(f"{head}: no unexplained mismatch{rounding}")


def live_timings(args):
    """Live page observations across builds. Stopped passes are not completed waits."""
    path = DATA / "timings.jsonl"
    if not path.is_file():
        print("Live timings: not available here")
        return
    outcomes = collections.defaultdict(collections.Counter)
    waits = collections.defaultdict(list)
    newest = skipped = 0
    now = datetime.datetime.now().timestamp()
    with path.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            try:
                row = json.loads(line)
                ts, mode, end, ms = (row[k] for k in ("time", "pass", "ended", "total_ms"))
                if not (type(ts) is int and 0 < ts <= now and type(ms) is int and 0 <= ms < 10**12
                        and mode in ("full", "quick", "planned") and end in ("done", "stopped", "time limit", "crashed")):
                    raise ValueError
            except (TypeError, KeyError, ValueError):
                skipped += 1
                continue
            newest = max(newest, ts)
            if now - ts <= args.days * 86400:
                outcomes[mode][end] += 1
                if end == "done":
                    waits[mode].append(ms / 1000)
    latest = day(newest) + stale(days=age_days(newest), args=args) if newest else "unknown"
    print(f"Live page (mixed versions, last {args.days} days): latest labelled pass {latest}, "
          f"{skipped} unclassified rows in file")
    if not outcomes:
        print("  no recent labelled passes")
    for mode, counts in sorted(outcomes.items()):
        times = waits[mode]
        summary = f", completed median {statistics.median(times):.1f}s, max {max(times):.1f}s" if times else ""
        print(f"  {mode}: " + ", ".join(f"{n} {k}" for k, n in sorted(counts.items())) + summary)


def bot_runs():
    """Every logged bot run, this machine's (bot/) and every other machine's (bot-<machine>/), each
    marked with its machine; (runs, how many files)."""
    paths = [p for p in [DATA / "bot/runs.jsonl", *sorted(DATA.glob("bot-*/runs.jsonl"))] if p.is_file()]
    runs = []
    for p in paths:
        machine = "this machine" if p.parent.name == "bot" else p.parent.name.removeprefix("bot-")
        # colab_run.py writes probe-N markers to check the session survives between runs.
        for line in p.read_text(encoding="utf-8").splitlines():
            if line.strip() and not re.fullmatch(r"probe-[0-9]+", line.strip()):
                runs.append({**json.loads(line), "_machine": machine})
    return runs, len(paths)


# The bot benchmark (docs/design.md, the bot bench paragraph): BAVALL01-45, three seeds on each of the
# 15 decks, and before it BAVANG01-25, Anaglyph Deck (`bench_data.BENCHES`: rows of their own), Gold
# Stake, no deadline, restart off, 100 simulations; `tools/botrun.py --bench` labels its series
# `bench-gold-<commit>`, `--bench --budget <name>` `bench-gold-<commit>-<name>` (its row's commit
# column says the budget) and `--bench --never-skip` `bench-gold-<commit>-noskip` (a baseline: "no
# skips"); "The bot"'s last row is the last with neither, the benchmark as defined.
# The two series before that command, by their labels, read the same way.
BENCH_PREFIX = "bench-gold-"
BENCH_LLM = "llm-gold-"  # a batch an LLM plays over the advice (agent_play.bench_label): rows of their own
BENCH_EARLIER = ("6dd28fa owner-vs-bot", "reroll-caps-after")


def bench_rows(runs):
    """One row per benchmark series, oldest first: one run per seed (its last, on whichever
    machine), its seeds' wins, antes, the median money on entering a shop at Antes 2-5, the most
    common `not_followed` and the hours the runs took."""
    series = collections.defaultdict(dict)
    for r in sorted((r for r in runs if not r.get("void")), key=lambda r: r["time"]):
        label = r.get("label") or ""
        bench = bench_data.bench_of([r.get("seed")])
        if (label.startswith((BENCH_PREFIX, BENCH_LLM)) or label in BENCH_EARLIER) and bench:
            series[label, bench][r["seed"]] = r
    rows = []
    for (label, bench), by_seed in series.items():
        rs = list(by_seed.values())
        money = {a: sorted(m for r in rs for ante, m in r.get("shop_money") or [] if ante == a) for a in (2, 3, 4, 5)}
        missed = collections.Counter(m.split(" (")[0] for r in rs for m in r.get("not_followed") or [])
        commits = sorted({(r.get("commit") or "?") for r in rs}, key=lambda c: (c == "?", c))
        rows.append({
            "label": label, "bench": bench, "of": len(bench_data.BENCHES[bench]), "date": day(max(r["time"] for r in rs)), "commit": ", ".join(commits),
            "budget": ", ".join(sorted({str(r["budget"]) for r in rs if r.get("budget")})),
            "never_skip": any(r.get("never_skip") for r in rs),
            "agent": ", ".join(sorted({f"{r['agent'].get('model')} {r['agent'].get('thinking')}" + (" game view" if r["agent"].get("view") == "game" else "")
                                       for r in rs if r.get("agent")})),
            # moves between blinds that weren't the model's: the advice's pick for want of an answer, or never asked
            "not_its_own": sum((r.get("agent") or {}).get("fallbacks", 0) + len((r.get("agent") or {}).get("unasked") or []) for r in rs),
            "seeds": len(rs), "wins": sum(1 for r in rs if r.get("won")),
            "mean_ante": sum(r["ante"] for r in rs) / len(rs), "antes": sorted(r["ante"] for r in rs),
            "money": {a: (m[len(m) // 2] if len(m) % 2 else (m[len(m) // 2 - 1] + m[len(m) // 2]) / 2) if m else None
                      for a, m in money.items()},
            "not_followed": missed.most_common(1)[0] if missed else None,
            "hours": sum(r.get("minutes") or 0 for r in rs) / 60,
            "machines": sorted({r["_machine"] for r in rs}), "last": max(r["time"] for r in rs),
        })
    return sorted(rows, key=lambda row: row["last"])


def bench_line(row):
    money = "/".join("-" if v is None else f"${v:g}" for v in row["money"].values())
    nf = f"{row['not_followed'][0]} x{row['not_followed'][1]}" if row["not_followed"] else "none"
    commit = row["commit"] + (f" at {row['budget']}" if row["budget"] else "") + (" no skips" if row["never_skip"] else "") + (f", {row['agent']} choosing" + (f" (!!! {row['not_its_own']} moves not its own)" if row["not_its_own"] else "") if row["agent"] else "")
    return (f"{row['date']} | {commit} | {row['wins']} of {row['seeds']} | {row['mean_ante']:.2f} | "
            f"{' '.join(map(str, row['antes']))} | {money} | {nf} | {row['hours']:.1f}")


def bench_table():
    """The benchmarks' rows as the vault note's tables (`--bench`), one a benchmark."""
    runs, _ = bot_runs()
    rows = bench_rows(runs)
    for bench, seeds in bench_data.BENCHES.items():
        print(f"\n{bench} ({min(seeds)}-{max(seeds)[-2:]}, Gold Stake)" + ("" if any(r["bench"] == bench for r in rows) else ": no runs yet"))
        if any(r["bench"] == bench for r in rows):
            print("\n| date | commit | wins | mean ante | antes | median money, Antes 2/3/4/5 | most not followed | hours |")
            print("|---|---|---|---|---|---|---|---|")
        for row in rows:
            if row["bench"] == bench:
                print("| " + bench_line(row) + " |")
    readme_lacks()


def readme_lacks():
    """Says when a full batch, the bot's or a model's, isn't in README's picture and table yet, or changed since."""
    import bench_image  # (it imports this file)
    if bench_image.missing():
        print("\nREADME's benchmark isn't up to date with the batches played: run tools/bench_image.py, then commit README.md and docs/images/benchmark.png")


def bot(args):
    print("\n## The bot (tools/botrun.py)")
    runs, files = bot_runs()
    if not files:
        print(f"not available here (no {DATA / 'bot/runs.jsonl'})")
        return
    rows = [row for row in bench_rows(runs) if not row["budget"] and not row["never_skip"] and not row["agent"]]
    if rows:
        last = rows[-1]
        base = last["commit"].split(",")[0].rstrip("+")
        behind = git("rev-list", "--count", f"{base}..HEAD") if base != "?" else ""
        behind = int(behind) if behind else None
        print(f"benchmark ({last['bench']}, Gold; `tools/status.py --bench`, vault Arvutimängud/Balatro/advisor-bot-benchmark.md), "
              f"the last row ({behind if behind is not None else '?'} commits behind HEAD){stale(days=age_days(last['last']), commits=behind, args=args)}: "
              f"date | commit | wins | mean ante | antes | money A2-5 | most not followed | hours\n  " + bench_line(last)
              + ("" if last["seeds"] == last["of"] else f"  (INCOMPLETE: {last['seeds']} of {last['of']} seeds)"))
    readme_lacks()
    several = files > 1
    valid = [r for r in runs if not r.get("void")]
    print(f"{len(runs)} runs logged, {len(runs) - len(valid)} void (not evidence: tools/botrun.py's docstring)")
    if not valid:
        print("no valid bot runs: nothing measured about the advisor here")
        return
    # (a series is the runs of one commit and label: a paired before and after can share a commit;
    # a commit marked "+" ran on a checkout with changes, not the commit itself)
    groups = collections.defaultdict(list)
    for r in valid:
        # an agent run (`--strategy agent`) is an LLM's play over the advice, not the bot's: named so in its row
        agent = (f" agent {r['agent'].get('model')}" + (" game view" if r["agent"].get("view") == "game" else "")
                 if r.get("strategy") == "agent" and r.get("agent") else "")
        groups[(r["_machine"], r.get("commit") or "?", (r.get("label") or "") + (" no skips" if r.get("never_skip") else "") + agent)].append(r)
    for (machine, c, label), rs in sorted(groups.items(), key=lambda kv: max(r["time"] for r in kv[1])):
        base = c.rstrip("+")
        behind = git("rev-list", "--count", f"{base}..HEAD") if base != "?" else ""
        behind = int(behind) if behind else None
        last = max(r["time"] for r in rs)
        decks = collections.Counter(f"{r['deck']}/{r['stake']}" for r in rs)
        # each run's ante beside its minutes (`ante/minutes`, by ante): what a run's length buys
        # (queue card "What each part of the depth buys"; `?` where a run logged no minutes)
        antes = " ".join(f"{r['ante']}/{round(r['minutes']) if r.get('minutes') is not None else '?'}"
                         for r in sorted(rs, key=lambda r: (r["ante"], r.get("minutes") or 0)))
        reach = sorted(r["ante2_reach"] for r in rs if r.get("ante2_reach") is not None)
        missed = collections.Counter(m.split(":", 1)[0] + ":" + " ".join(m.split(":", 1)[1].split()[:2]) if ":" in m else m
                                     for r in rs for m in r.get("not_followed") or [])
        print(f"{machine + ': ' if several else ''}{base}{' (modified checkout)' if c.endswith('+') else ''}{f' [{label}]' if label else ''} ({behind if behind is not None else '?'} commits behind HEAD, last run {day(last)}){stale(days=age_days(last), commits=behind, args=args)}: "
              f"{len(rs)} runs ({', '.join(f'{k} x{n}' for k, n in decks.items())}), ante/minutes {antes}, "
              f"wins {sum(1 for r in rs if r.get('won'))}, restarts {sum(1 for r in rs if r.get('restarted'))}"
              + (f", ante2_reach median {reach[len(reach) // 2]:.2f}" if reach else ""))
        if missed:
            print("  most common not followed: " + ", ".join(f"{k} x{n}" for k, n in missed.most_common(3)))


def ratings():
    """The owner's impact rating for each gap, from docs/owner-view.md's table."""
    p = REPO / "docs/owner-view.md"
    out = {}
    if p.is_file():
        for m in re.finditer(r"^\|\s*(\d+)\s*\|[^|]*\|\s*([^|]*?)\s*\|", p.read_text(encoding="utf-8"), re.M):
            out[int(m.group(1))] = m.group(2) or "?"
    return out


def gap_numbers(text):
    """The gap numbers a text names: "gap 24", "gaps 2 and 31", "gap 17 (b)", "gaps 5, 12 or 36"."""
    out = set()
    for m in re.finditer(r"\b[Gg]aps? ((?:\d+(?: \([a-z]\))?(?:, | and | or |/|-)?)+)", text):
        out.update(int(n) for n in re.findall(r"\d+", m.group(1)))
    return out


def queue_cards():
    """docs/queue.md's cards as (title, text, placed): placed above "Found along the way", parked below."""
    q = (REPO / "docs/queue.md").read_text(encoding="utf-8")
    q = q[q.find("\n## Queue"):]
    parked_from = q.find("\n## Found along the way")
    cards = []
    for m in re.finditer(r"^## ([^\n]+)\n(.*?)(?=^## |\Z)", q, re.M | re.S):
        if m.group(1) in ("Queue", "Found along the way"):
            continue
        cards.append((m.group(1), m.group(2), parked_from < 0 or m.start() < parked_from))
    return cards


def gap_cards(n, title, cards):
    """The queue's cards on gap n, as the gap list prints them: by title, else the first card whose
    text names it (in passing, maybe: the direction check reads it); a gap whose title ends
    "(closed <date>)" or "(done <date>)", whole, needs none."""
    titled = [placed for card, _, placed in cards if n in gap_numbers(card)]
    if titled:
        return f"cards: {sum(titled)} placed, {len(titled) - sum(titled)} parked"
    named = [card for card, text, _ in cards if n in gap_numbers(text)]
    if named:
        return f"only named in: {named[0][:50]}" + (f" (+{len(named) - 1})" if len(named) > 1 else "")
    return "closed" if re.search(r"\((?:[a-z]+, )?(?:closed|done) \d{4}-\d{2}-\d{2}\)\W*$", title) else "NO CARD"


def gaps(args):
    print("\n## Known gaps (docs/design.md)")
    text = (REPO / "docs/design.md").read_text(encoding="utf-8")
    known = text[text.find("\n## Known gaps"):]
    found = [(n, " ".join(t.split())) for n, t in re.findall(r"^(\d+)\. \*\*(.+?)\*\*", known, re.M | re.S)]  # titles wrap
    pending = collections.defaultdict(list)
    fixtures = REPO / "tests/fixtures/private"
    have_fixtures = fixtures.is_dir()
    for f in sorted(fixtures.rglob("*.json")) if have_fixtures else []:
        try:
            g = json.loads(f.read_text(encoding="utf-8")).get("pending_gap", "")
        except (ValueError, AttributeError):
            continue
        m = re.match(r"gap (\d+)", g or "")
        if m:
            pending[int(m.group(1))].append(f.stem)
    rate = ratings()
    cards = queue_cards()
    print("columns: gap. title | fixtures waiting on it (pending_gap) | commits naming it, last date "
          "(git log --grep: noisy) | the queue's cards on it | the owner's rating")
    if not have_fixtures:
        print("(fixtures: not available here)")
    for n, title in found:
        n = int(n)
        log = git("log", "-E", "-i", f"--grep=gap {n}([^0-9]|$)", "--format=%as").splitlines()
        fx = ", ".join(pending[n]) if pending[n] else "-"
        print(f"{n:>2}. {title[:90]} | {fx if have_fixtures else 'n/a'} | {len(log)}, {log[0] if log else '-'} | {gap_cards(n, title, cards)} | {rate.get(n, '?')}")


def view(args):
    p = REPO / "docs/owner-view.md"
    print("\n## The owner's view (docs/owner-view.md)")
    if not p.is_file():
        print("missing")
        return
    dated = re.findall(r"^- \*\*(\d{4}-\d{2}-\d{2})\*\*", p.read_text(encoding="utf-8"), re.M)
    if dated:
        newest = max(dated)
        ts = datetime.datetime.fromisoformat(newest).timestamp()
        print(f"{len(dated)} dated lines, the newest {newest}{stale(days=age_days(ts), commits=commits_since(ts), args=args)}; "
              f"{sum(1 for v in ratings().values() if v != '?')} gaps rated. Read it whole.")


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--days", type=int, default=14, help="the window of recent commits counted by stage")
    p.add_argument("--stale-days", type=float, default=7, help="a measurement older than this is marked STALE")
    p.add_argument("--stale-commits", type=int, default=20, help="or one made this many commits before HEAD")
    p.add_argument("--bench", action="store_true", help="print only the bot benchmark's rows, as the vault note's table")
    args = p.parse_args()
    if args.bench:
        bench_table()
        return
    code(args)
    live_timings(args)
    claims()
    cards()
    owner(args)
    bot(args)
    gaps(args)
    view(args)


if __name__ == "__main__":
    main()
