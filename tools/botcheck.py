#!/usr/bin/env python3
"""The bot's snapshot check: re-runs the bot's own choices (tools/botrun.py) on the moments a run
kept, with an older botrun against the one in this checkout, and lists every moment where the bot
would now act differently. No game and no new analysis: each kept moment carries what BalatroBot
showed the bot (`.gamestate.json`) and the advisor's answer (`.advice.json`), saved by botrun's
`keep_state` since 2026-11-02; older runs have neither and are passed over.

    tools/botcheck.py                      # every kept run, HEAD's botrun against this checkout's
    tools/botcheck.py --base 2b66933 ~/.local/share/balatro-advisor/bot/shops/BAVANG24-6

What it replays: a shop (`shop`, until the bot's first action: later actions are kept moments of
their own), an open pack (`open_pack`) and a blind select (`blind_select`). Each answer from the
game is the moment's gamestate, changed only as far as needed for the bot to go on (a card bought
moves to your consumables; the screen moves on after a pick or a select). So a game's refusal (full
slots, a sale it won't make) isn't seen here, nor anything in a blind: those are the live run's.
What the bot did is the list of calls it made to the game and what it counted as not followed. A blind
select the new botrun would ask about again on more rounds is only asked with `--reanalyse`.

`--reanalyse <label>`, the benchmark's rerun check (docs/direction-check.md, the bot bench
paragraph in docs/design.md): the same replay, but on new advice. Each seed of the series (its last
run, on any machine) has its kept moments analysed again in the order they came (`balatro-advisor
analyze --file`, installed, at the run's simulations and advisor seed), and this checkout's botrun
replayed on the new answer against the one the run had; a seed stops at its first moment where the
bot would act differently. A seed with none plays the same run again but for its plays in a blind,
which aren't kept: those are told by the History-check and Shop-check lines of the advice commits since, listed
at the end. Heavy: a seed that doesn't change costs its kept moments' analyses again (at
0e95d7f, 4 to 92 minutes a seed, 10.2 hours for all 25, about the batch's own time). So it reads
the seeds in the order of what their moments took then, the shortest first, and starts no seed
that would end past `--max-minutes` (50): about 7 whole seeds, the runs that ended early, whose
shops are the first antes'. Advice about later antes reaches only the seeds read that got there.
It also stops once `--enough` seeds changed (5, the rerun line, a heuristic). Run it alone, under
nice.

    tools/botcheck.py --reanalyse bench-gold-0e95d7f
    tools/botcheck.py --reanalyse bench-gold-0e95d7f --seeds BAVANG01,BAVANG06"""
import argparse
import copy
import importlib.util
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
import types

REPO = pathlib.Path(__file__).resolve().parent.parent
SHOPS = pathlib.Path.home() / ".local/share/balatro-advisor/bot/shops"
LEAVE = {"options": [{"kind": "leave", "label": "next round", "cost": 0, "note": "", "rank": 1.0}], "shop_tie": None}


def load(path, name):
    """botrun as a module of its own, from `path` (it reads data/game.json beside its folder)."""
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def base_botrun(rev, into):
    """botrun.py and the game data at `rev`, written where `load` finds them together."""
    for f in ("tools/botrun.py", "data/game.json"):
        out = into / f
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_bytes(subprocess.run(["git", "-C", str(REPO), "show", f"{rev}:{f}"], capture_output=True, check=True).stdout)
    return into / "tools/botrun.py"


def replay(mod, screen, gs, advice, more=None):
    """What the bot does on this moment: (its calls to the game, what it counted as not followed). A blind
    select asked again on more rounds (botrun's `on_more_rounds`) is answered by `more` (rounds ->
    advice); without it, `advice` is the last answer the bot had then, and nothing is asked again."""
    gs = copy.deepcopy(gs)
    calls, first = [], [True]

    def rpc(method, **params):
        if method == "gamestate":
            return copy.deepcopy(gs)  # (as the game's answers: the one before a step stays as it was)
        calls.append([method, params])
        if method == "buy" and "card" in params:
            shop = gs.get("shop") or {"cards": []}
            c = shop["cards"].pop(params["card"])
            if c.get("set") in ("TAROT", "PLANET", "SPECTRAL"):
                gs.setdefault("consumables", {"cards": []})["cards"].append(c)
        elif method == "sell" and "joker" in params:
            js = (gs.get("jokers") or {}).get("cards") or []
            if 0 <= params["joker"] < len(js):
                js.pop(params["joker"])
        elif method == "use" and "consumable" in params:
            cs = (gs.get("consumables") or {}).get("cards") or []
            if 0 <= params["consumable"] < len(cs):
                cs.pop(params["consumable"])
        elif method in ("pack", "select", "skip"):
            gs["state"] = "DONE"
        return gs

    def analyze(sims, quick=False, keep=None, again=None):
        if sims > 100:
            if more is None:
                raise RuntimeError("no other answer kept")  # (botrun then goes by the one it has)
            return more(sims)
        out = advice if first[0] else LEAVE
        first[0] = False
        return out

    mod.rpc, mod.analyze = rpc, analyze
    mod.NOT_FOLLOWED.clear()
    if hasattr(mod, "FOR_BLIND"):
        mod.FOR_BLIND.clear()
    log = []
    fn = {"shop": "shop", "pack": "open_pack", "blind": "blind_select"}[screen]
    if not hasattr(mod, fn):  # an older botrun that didn't make this choice
        return [["(no " + fn + ")", {}]], []
    if screen == "shop":
        mod.shop(100, log)
    elif screen == "pack":
        mod.open_pack(100, log)
    elif screen == "blind":
        # (kept from a second reading: the bot's own line on it, and no third)
        second = advice.get("sims", 100) > 100 and hasattr(mod, "by_own_line")
        mod.blind_select(types.SimpleNamespace(sims=advice["sims"] if second else 100), log, [], mod.by_own_line(advice, 0.03 - 1e-9) if second else advice)
    return calls, mod.NOT_FOLLOWED[:]


def series_runs(label):
    """The series' last run of each seed, on any machine (bot/ and bot-<machine>/), with its kept
    folder found on this machine: [(seed, run, folder or None)]."""
    data = SHOPS.parent.parent
    by_seed = {}
    for f in [data / "bot/runs.jsonl", *sorted(data.glob("bot-*/runs.jsonl"))]:
        if not f.is_file():
            continue
        for line in f.read_text(encoding="utf-8").splitlines():
            # colab_run.py writes session probes alongside runs (as in status.py).
            if not line.strip() or re.fullmatch(r"probe-[0-9]+", line.strip()):
                continue
            r = json.loads(line)
            if r.get("label") == label and not r.get("void"):
                # (a run another machine logged names its own path: its folder sits in that machine's bot-<machine>/shops/)
                name = (r.get("states") or "").replace("\\", "/").rsplit("/", 1)[-1]
                folder = f.parent / "shops" / name if name else None
                if r["seed"] not in by_seed or r["time"] > by_seed[r["seed"]][0]["time"]:
                    by_seed[r["seed"]] = (r, folder if folder and folder.is_dir() else None)
    return [(seed, r, d) for seed, (r, d) in sorted(by_seed.items())]


def run_mode(run):
    """`--bot` as the run's analyses had it (`bot_mode`); without a limit also for a run from before
    it, since it leaves out only what botrun doesn't read. At a limit it would stop elsewhere, and an
    agent's run was shown more."""
    limited = run.get("budget") or run.get("deadline_s")
    return ["--bot"] if run.get("bot_mode") or not (limited or run.get("agent")) else []


def run_limit(run):
    """The limit the run's analyses ran at, for `analyze`: its work budget (`budget`, a name or a
    count; the same answers on any load) or its deadline (`deadline_s`; a time, so a re-analysis
    can stop elsewhere than the run did), or none."""
    if run.get("budget"):
        return ["--budget", str(run["budget"])]
    if run.get("deadline_s"):
        return ["--deadline", str(run["deadline_s"])]
    return []


def kept_moments(d):
    """A run folder's kept moments with their advice, in the order they came."""
    return sorted((a for a in d.glob("*.advice.json") if a.name.rsplit("-", 1)[-1] in ("shop.advice.json", "pack.advice.json", "blind.advice.json")),
                  key=lambda a: int(a.name.split("-")[2]))


def took_s(moments):
    """What the moments' analyses took when the run made them (their `elapsed_ms`)."""
    s = 0.0
    for a in moments:
        try:
            s += json.loads(a.read_text()).get("elapsed_ms", 0) / 1000
        except ValueError:
            pass
    return s


def reanalyse(label, seeds=None, enough=5, max_minutes=50):
    """The benchmark's rerun check (the docstring): per seed, its first kept moment where new
    advice moves the bot's choice, the seeds shortest first, until `enough` seeds changed or the
    next seed would end past `max_minutes`."""
    every = series_runs(label)
    runs = [r for r in every if not seeds or r[0] in seeds]
    if not runs:
        sys.exit(f"no runs labelled {label!r}")
    new = load(REPO / "tools/botrun.py", "botrun_new")
    changed, failed, nice = 0, 0, ["nice", "-n", "19"] if shutil.which("nice") else []
    absent = [(seed, run) for seed, run, d in runs if d is None]
    for seed, run in absent:
        print(f"{seed}: its kept moments aren't on this machine ({run.get('states')})")
    todo = sorted(((took_s(kept_moments(d)), seed, run, d) for seed, run, d in runs if d is not None), key=lambda t: t[0])
    t0, read, left = time.monotonic(), 0, []
    for k, (cost, seed, run, d) in enumerate(todo):
        if changed >= enough:
            print(f"(stopped: {enough} seeds changed, enough for a new batch by the rerun line)")
            left = [t[1] for t in todo[k:]]
            break
        if (time.monotonic() - t0 + cost) / 60 > max_minutes:
            left = [t[1] for t in todo[k:]]
            print(f"(stopped: the next seed, {seed}, took {cost / 60:.0f} min then, past --max-minutes {max_minutes:g})")
            break
        read += 1
        moments = kept_moments(d)
        first, fail = None, None
        for i, adv in enumerate(moments, 1):
            stem = adv.name.removesuffix(".advice.json")
            gsf, jkr = d / f"{stem}.gamestate.json", d / f"{stem}.jkr"
            if not gsf.exists() or not jkr.exists():
                continue
            kept, failed_now = json.loads(adv.read_text()), []

            def ask(sims):
                out = subprocess.run([*nice, "balatro-advisor", "analyze", "--file", str(jkr), "--sims", str(sims),
                                      "--seed", str(run.get("advisor_seed") or 42), *run_mode(run), *run_limit(run)], capture_output=True, text=True)
                if out.returncode != 0:
                    failed_now.append(out.stderr.strip()[-200:])  # (botrun plays on where its second reading fails)
                    raise RuntimeError(failed_now[-1])
                return json.loads(out.stdout)

            screen, gs = stem.rsplit("-", 1)[-1], json.loads(gsf.read_text())
            a = replay(new, screen, gs, kept)
            try:
                # (asked as the bot asks: on the run's rounds, then on more where its `on_more_rounds` does)
                b = replay(new, screen, gs, ask(run.get("sims") or 100), ask)
            except RuntimeError:
                pass
            if failed_now:
                # (not a change: the seed is left unread from here, and doesn't count towards --enough)
                fail = (i, stem, failed_now[-1])
                break
            if a != b:
                first = (i, stem, a, b)
                break
        if first:
            changed += 1
            i, stem, a, b = first
            print(f"{seed}: changed at moment {i} of {len(moments)}, {stem}\n  then {a[0]} {a[1]}\n  now  {b[0]} {b[1]}", flush=True)
        elif fail:
            failed += 1
            print(f"{seed}: not read past moment {fail[0]} of {len(moments)}, {fail[1]}: the analysis failed now: {fail[2]}", flush=True)
        elif not moments:
            print(f"{seed}: no kept moments with their advice (an older run): not checked", flush=True)
        else:
            print(f"{seed}: the same at all {len(moments)} kept moments", flush=True)
    base = (runs[0][1].get("commit") or "").rstrip("+")
    print(f"\n{changed} of the {read} seeds read ({len(runs)} asked, {len(every)} in the series"
          + (f", {failed} not read to the end: a failed analysis" if failed else "")
          + (f"; not read: {', '.join(left)}" if left else "")
          + (f"; not here: {', '.join(s for s, _ in absent)}" if absent else "")
          + f") would play differently from their kept moments on ({label} → the installed advisor, this checkout's botrun)")
    if base:
        lines = subprocess.run(["git", "-C", str(REPO), "log", "--format=@@%h %s%n%b", f"{base}..HEAD"], capture_output=True, text=True).stdout
        hist, head = [], None
        for line in lines.splitlines():
            if line.startswith("@@"):
                head = line[2:].split(" ", 1)[0]
            elif line.startswith(("History-check:", "Shop-check:")) and "skipped" not in line:
                hist.append(f"  {head} {line}")
        print(f"advice commits since {base} whose history or shop check ran (what moved is in their messages; plays in a blind and later antes' shops are told only there):"
              + ("\n" + "\n".join(hist) if hist else " none"))


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("dirs", nargs="*", help="kept-run folders (default: every one under bot/shops)")
    p.add_argument("--base", default="HEAD", help="the botrun to compare against (a git revision)")
    p.add_argument("--reanalyse", metavar="LABEL", help="the benchmark's rerun check on the series LABEL (the docstring)")
    p.add_argument("--seeds", default="", help="with --reanalyse: only these seeds (comma-separated)")
    p.add_argument("--enough", type=int, default=5, help="with --reanalyse: stop once this many seeds changed")
    p.add_argument("--max-minutes", type=float, default=50, help="with --reanalyse: start no seed that would end past this (by what its moments took then)")
    args = p.parse_args()
    if args.reanalyse:
        reanalyse(args.reanalyse, {s for s in args.seeds.split(",") if s}, args.enough, args.max_minutes)
        return
    dirs = [pathlib.Path(d) for d in args.dirs] or sorted(d for d in SHOPS.iterdir() if d.is_dir())
    with tempfile.TemporaryDirectory() as tmp:
        old = load(base_botrun(args.base, pathlib.Path(tmp)), "botrun_base")
        new = load(REPO / "tools/botrun.py", "botrun_new")
        seen = moved = 0
        for d in dirs:
            for adv in sorted(d.glob("*.advice.json")):
                stem = adv.name.removesuffix(".advice.json")
                screen = stem.rsplit("-", 1)[-1]
                gsf = d / f"{stem}.gamestate.json"
                if screen not in ("shop", "pack", "blind") or not gsf.exists():
                    continue
                gs, advice = json.loads(gsf.read_text()), json.loads(adv.read_text())
                a, b = replay(old, screen, gs, advice), replay(new, screen, gs, advice)
                seen += 1
                if a != b:
                    moved += 1
                    print(f"{d.name}/{stem}:\n  before {a[0]} {a[1]}\n  after  {b[0]} {b[1]}")
    print(f"{seen} kept moments replayed, {moved} where the bot acts differently ({args.base} → this checkout)")
    if seen == 0:
        print("(no kept moment has its gamestate and advice: runs before 2026-11-02 don't)", file=sys.stderr)


if __name__ == "__main__":
    main()
