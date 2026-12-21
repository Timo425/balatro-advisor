#!/usr/bin/env python3
"""Finds saved games that hold a situation, across every place saves are kept, before anyone says
"no saved example exists". Read-only on the saves; no game and no analysis.

    tools/find_saves.py bl_hook owned:j_blueprint,owned:j_brainstorm     # The Hook and a copy joker you own
    tools/find_saves.py playing:bl_hook --screen selecting_hand --all    # every match, not two a seed
    tools/find_saves.py face_down hand:10 --copy-to /tmp/hands           # a few of them, ready for the checks

Where it looks (under ~/.local/share/balatro-advisor, or --data):
- `history/`: the owner's own play, the live page's saves;
- `bot/shops/`: this machine's bot runs (in the cloud and on a copy, the main PC's);
- `bot-*/shops/`: the other PCs' runs, Colab's and the test folders.

What to look for: each argument must hold (AND); the commas in one mean any of them (OR). A term is
one of the checks' own `BAV_HOLDS` terms, read the same way (crates/core/tests/common/filter.rs):
`face_down`, `boss`, `hand:N`, or a game key or its start (`j_blackboard`, `c_`, `bl_wheel`), found
anywhere the state holds it. That includes a joker only on offer and a blind only ahead this ante, so
a key can say where it must be:
- `owned:`    your jokers, consumables, vouchers and tags
- `offered:`  the shop and an open pack
- `playing:`  the blind being played
- `ante:`     the ante's three blinds, and the tags they offer for a skip
`--screen` keeps the states saved on these screens (shop, blind_select, selecting_hand, ..., `pack`
for any open pack).

Whose choices they are, counted apart: `player` (a good player's), `advisor bot` (the advice's own),
`LLM run` (an agent choosing over the advice: leads to look at), and `unknown`. A bot folder is a
run's only when that run's record in runs.jsonl says so and the saves bear it out: the same seed,
every shop's money the record logged there in order, none past the ante it reached. Folders vanish
and get reused (BAVANG02-5: a benchmark run's, then an LLM run's), so a folder whose records don't
fit is `unknown`, with why, never credited to the run that once had its name.

States on one seed are mostly one situation seen again: read the seeds, not the states. The report
ends with what wasn't searched (unreadable saves, records whose folder is gone): "none found" is a
claim about the sources listed, to be written with them.

`--copy-to DIR` copies some matches (`--per-seed`, 2 a seed and kind, spread over the run; `--all`)
to a new folder the checks read, and prints the commands: the history check (`BAV_HISTORY`, the
states in a blind) and the shop check (`BAV_SHOP_STATES`, the shops and open packs). The checks'
own defaults don't change. DIR can't be in a git checkout: saves are never committed here."""
import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
DATA = pathlib.Path.home() / ".local/share/balatro-advisor"
CACHE = pathlib.Path.home() / ".cache/balatro-advisor-find-saves.json"

# filter.rs's PREFIXES, and its HELD fields by where they are
PREFIXES = ("j_", "c_", "v_", "bl_", "tag_", "p_")
PLACES = {
    "owned": ("jokers", "consumables", "vouchers", "tags"),
    "offered": ("shop", "open_pack"),
    "playing": ("current_blind",),
    "ante": ("blinds",),
}
PLAYER, BOT, LLM, UNKNOWN = KINDS = ("player", "advisor bot", "LLM run", "unknown")


def strings(v):
    """Every string in `v`, at any depth (filter.rs `strings`)."""
    if isinstance(v, str):
        yield v
    elif isinstance(v, list):
        for x in v:
            yield from strings(x)
    elif isinstance(v, dict):
        for x in v.values():
            yield from strings(x)


def boil_down(state):
    """What a search reads of a state (`balatro-advisor --json state`)."""
    hand = state.get("hand") or []
    blind = (state.get("current_blind") or {}).get("key")
    return {
        "seed": state["seed"], "ante": state["ante"], "round": state["round"], "dollars": state["dollars"], "screen": state["screen"],
        "hand": len(hand), "face_down": any(c.get("face_down") is True for c in hand), "boss": blind not in (None, "bl_small", "bl_big"),
        "keys": {place: sorted({s for f in fields for s in strings(state.get(f)) if s.startswith(PREFIXES)}) for place, fields in PLACES.items()},
    }


def read_state(path):
    """A saved game boiled down, or the reason it can't be read (a string)."""
    p = subprocess.run([ADVISOR, "--json", "state", "--file", str(path)], capture_output=True, text=True, encoding="utf-8")
    if p.returncode:
        return (p.stderr.strip().splitlines() or ["no reason given"])[-1]
    return boil_down(json.loads(p.stdout))


ADVISOR = shutil.which("balatro-advisor") or str(REPO / "target/release/balatro-advisor")


def read_all(files, cache_file=None):
    """Each file's state (`read_state`), those unchanged since the last search from the cache."""
    exe = os.stat(ADVISOR) if os.path.exists(ADVISOR) else None
    # (what `boil_down` keeps is this file's code: an edit here reads the saves again)
    stamp = [hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(), exe and [exe.st_size, exe.st_mtime_ns]]
    known = {}
    if cache_file:
        try:
            c = json.loads(cache_file.read_text(encoding="utf-8"))
            known = c["states"] if c["stamp"] == stamp else {}
        except (OSError, ValueError, KeyError, TypeError):
            pass
    marks = {str(f): [f.stat().st_size, f.stat().st_mtime_ns] for f in files}
    out = {f: known[f][1] for f, m in marks.items() if f in known and known[f][0] == m}
    todo = [f for f in marks if f not in out]
    if todo:
        if len(todo) > 1000:
            print(f"reading {len(todo)} saves (once; later searches use what was read)...", file=sys.stderr)
        with concurrent.futures.ThreadPoolExecutor(min(8, os.cpu_count() or 1)) as pool:
            out.update(zip(todo, pool.map(read_state, todo)))
        if cache_file:
            # what's unreadable now is tried again next time: a sync may have been under way
            keep = {**{f: v for f, v in known.items() if f not in marks}, **{f: [marks[f], s] for f, s in out.items() if isinstance(s, dict)}}
            cache_file.parent.mkdir(parents=True, exist_ok=True)
            tmp = cache_file.with_suffix(f".{os.getpid()}.tmp")
            tmp.write_text(json.dumps({"stamp": stamp, "states": keep}), encoding="utf-8")
            tmp.replace(cache_file)
    return out


def parse_term(text, known_keys):
    """A term as (place or None, name); exits on one that can't be meant."""
    place, _, name = text.partition(":")
    if text in ("face_down", "boss"):
        return None, text
    if place == "hand":
        if not name.isdigit():
            sys.exit(f"{text}: hand:N takes a number of cards")
        return "hand", int(name)
    if place in PLACES:
        key = name
    else:
        place, key = None, text
    if not key.startswith(PREFIXES):
        sys.exit(f"{text}: none of face_down, boss, hand:N or a game key ({', '.join(PREFIXES)}), alone or after {', '.join(p + ':' for p in PLACES)}")
    if not any(k.startswith(key) for k in known_keys):
        sys.exit(f"{text}: no key of the game starts with {key} (data/game.json): mistyped?")
    return place, key


def holds(state, term):
    """Whether a boiled-down state holds a term (filter.rs `Term::holds`, and the places)."""
    place, name = term
    if place == "hand":
        return state["hand"] >= name
    if name in ("face_down", "boss"):
        return state[name]
    return any(k.startswith(name) for p in ([place] if place else PLACES) for k in state["keys"][p])


def on_screen(state, screens):
    return not screens or state["screen"] in screens or "pack" in screens and state["screen"].endswith("_pack")


def game_keys():
    g = json.loads((REPO / "data/game.json").read_text(encoding="utf-8"))
    return {x["key"] for part in ("centers", "blinds", "tags") for x in g[part]}


def read_records(log):
    """A runs.jsonl: (its runs, how many session probes, how many lines that are neither).
    colab_run.py writes `probe-N` lines beside the runs, as status.py and botcheck.py know."""
    runs, probes, bad = [], 0, 0
    for line in log.read_text(encoding="utf-8").splitlines() if log.is_file() else []:
        line = line.strip()
        if not line:
            continue
        if re.fullmatch(r"probe-[0-9]+", line):
            probes += 1
            continue
        try:
            r = json.loads(line)
        except ValueError:
            r = None
        if isinstance(r, dict):
            runs.append(r)
        else:
            bad += 1
    return runs, probes, bad


def folder_of(record):
    """The name of the folder a run kept its saves in (on whichever system it ran), or none."""
    return (record.get("states") or "").replace("\\", "/").rstrip("/").rsplit("/", 1)[-1] or None


def order(name):
    """A bot save's place in its run (`a<ante>-r<round>-<n>-<screen>.jkr`)."""
    m = re.match(r"a-?\d+-r\d+-(\d+)-", name)
    return (int(m[1]) if m else 0, name)


def misfit(record, states):
    """Why these saves (in order) aren't the run the record tells of, or none when they bear it out."""
    if any(s["seed"] != record.get("seed") for s in states):
        return "another seed"
    logged = [tuple(x) for x in record.get("shop_money") or []]
    if not logged:
        return "it logged no shop to check against"
    shops = iter([(s["ante"], s["dollars"]) for s in states if s["screen"] == "shop"])
    missing = sum(1 for want in logged if want not in shops)  # (`in` reads on from the last found)
    if missing:
        return "its shops' money isn't the saves'"
    if max(s["ante"] for s in states) > (record.get("ante") or 0):
        return f"the saves go past its Ante {record.get('ante')}"
    return None


def whose(records, states):
    """A bot folder's kind and why: by the records naming it that its saves bear out."""
    if not records:
        return UNKNOWN, "no run's record names it"
    if not states:
        return UNKNOWN, "no save of it can be read"
    why = [misfit(r, states) for r in records]
    kinds = {LLM if r.get("strategy") == "agent" else BOT for r, w in zip(records, why) if w is None}
    if len(kinds) == 1:
        return kinds.pop(), None
    if kinds:
        return UNKNOWN, "both an advisor and an LLM run's record fit it"
    return UNKNOWN, f"named by {plural(len(records), 'record')}, which its saves don't fit: " + "; ".join(sorted(set(why)))


def search(data, wanted, screens=(), cache_file=None):
    """Every save under `data` holding `wanted` (a list of lists of terms: all of them, any of each).
    Returns (matches, sources, gaps): matches `{path, source, run, kind, state}`; sources
    `{name, states, runs}` as searched; gaps what wasn't, in words."""
    matches, sources, gaps = [], [], []
    roots = [("history", data / "history")] + [(d.name, d / "shops") for d in [data / "bot", *sorted(data.glob("bot-*"))] if d.name == "bot" or d.is_dir()]
    files = {name: sorted(root.glob("*/*.jkr")) for name, root in roots}
    states = read_all([f for fs in files.values() for f in fs], cache_file)
    for name, root in roots:
        by_run = collections.defaultdict(list)
        for f in files[name]:
            by_run[f.parent.name].append(f)
        unreadable = [f for f in files[name] if not isinstance(states[str(f)], dict)]
        sources.append({"name": name, "states": len(files[name]) - len(unreadable), "runs": len(by_run)})
        if not files[name]:
            gaps.append(f"{name}: " + (f"no saves in {root}" if root.is_dir() else f"no folder {root}"))
        if unreadable:
            some = ", ".join(f"{f.parent.name}/{f.name}" for f in unreadable[:3])
            gaps.append(f"{name}: {len(unreadable)} unreadable (cut short?): {some}{', ...' if len(unreadable) > 3 else ''}")
        records = collections.defaultdict(list)
        if name != "history":
            log = root.parent / "runs.jsonl"
            if not log.is_file():
                gaps.append(f"{name}: no runs.jsonl, so whose runs these are isn't known")
            runs, probes, bad = read_records(log)
            for r in runs:
                records[folder_of(r)].append(r)
            if probes:
                gaps.append(f"{name}: {probes} session probe{'s' * (probes > 1)} in runs.jsonl, no runs")
            if bad:
                gaps.append(f"{name}: {bad} line{'s' * (bad > 1)} of runs.jsonl unreadable")
            gone = sum(len(rs) for folder, rs in records.items() if folder and folder not in by_run)
            if gone:
                gaps.append(f"{name}: {gone} runs recorded, their folder gone: not searched")
            if records[None]:
                gaps.append(f"{name}: {len(records[None])} runs recorded without a folder: not searched, unless a folder without a record is theirs")
        for run, fs in by_run.items():
            read = [(f, states[str(f)]) for f in (fs if name == "history" else sorted(fs, key=lambda f: order(f.name))) if isinstance(states[str(f)], dict)]
            kind, why = (PLAYER, None) if name == "history" else whose(records[run], [s for _, s in read])
            replaced = [r for r in records[run] if kind != UNKNOWN and misfit(r, [s for _, s in read])] if name != "history" else []
            if replaced:
                gaps.append(f"{name}: {len(replaced)} earlier run's saves replaced in {run} ({', '.join(str(r.get('label')) for r in replaced)}): not searched")
            for f, s in read:
                if on_screen(s, screens) and all(any(holds(s, t) for t in either) for either in wanted):
                    matches.append({"path": f, "source": name, "run": run, "kind": kind, "why": why, "state": s})
    return matches, sources, gaps


def spread(items, n):
    """`n` of `items`, evenly over them, the first and the last included."""
    if n >= len(items):
        return items
    return [items[round(i * (len(items) - 1) / (n - 1))] for i in range(n)] if n > 1 else items[len(items) // 2:][:1]


def pick(matches, per_seed):
    """The matches to show or copy: `per_seed` for each seed and kind (0: all)."""
    groups = collections.defaultdict(list)
    for m in matches:
        groups[KINDS.index(m["kind"]), m["state"]["seed"]].append(m)
    out = []
    for _, ms in sorted(groups.items()):
        ms.sort(key=lambda m: (m["state"]["ante"], m["state"]["round"], m["source"], m["run"], order(m["path"].name)))
        out += spread(ms, per_seed) if per_seed else ms
    return out


def copy_for_checks(matches, into):
    """Copies the matches to `into`, one folder a run named by kind and source (two sources can
    hold one seed), with `shops.txt` for the shop check. Returns (in a blind, shops and packs)."""
    into = into.expanduser().resolve()
    if any((d / ".git").exists() for d in [into, *into.parents]):
        sys.exit(f"{into} is in a git checkout: saves are never committed (CLAUDE.md)")
    if into.exists() and (not into.is_dir() or any(into.iterdir())):
        sys.exit(f"{into} isn't empty: name a new folder")
    into.mkdir(parents=True, exist_ok=True)
    blinds, shops = [], []
    for m in matches:
        d = into / f"{m['kind'].replace(' ', '-')}__{m['source']}__{m['run']}"
        d.mkdir(exist_ok=True)
        shutil.copy2(m["path"], d)
        screen = m["state"]["screen"]
        if screen == "selecting_hand" and m["state"]["hand"]:
            blinds.append(d / m["path"].name)
        elif screen == "shop" or screen.endswith("_pack"):
            shops.append(d / m["path"].name)
    if shops:
        (into / "shops.txt").write_text("".join(f"{p}\n" for p in shops), encoding="utf-8")
    return blinds, shops


def plural(n, one):
    return f"{n} {one}{'' if n == 1 else 's'}"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("terms", nargs="+", metavar="TERM[,TERM...]", help="what the state must hold: all of the arguments, any of one's terms")
    p.add_argument("--screen", default="", help="only states saved on these screens (comma-separated)")
    p.add_argument("--per-seed", type=int, default=2, help="matches listed or copied for each seed and kind (default 2)")
    p.add_argument("--all", action="store_true", help="list or copy every match")
    p.add_argument("--copy-to", type=pathlib.Path, metavar="DIR", help="copy the listed matches to this new folder for the checks")
    p.add_argument("--data", type=pathlib.Path, default=DATA, help="the data folder (default ~/.local/share/balatro-advisor)")
    p.add_argument("--no-cache", action="store_true", help="read every save again")
    args = p.parse_args()
    if not os.path.exists(ADVISOR):
        sys.exit("no balatro-advisor to read saves with: cargo install --path crates/cli")
    if args.per_seed < 1:
        p.error("--per-seed takes 1 or more (--all for every match)")
    keys = game_keys()
    wanted = [[parse_term(t.strip(), keys) for t in a.split(",") if t.strip()] for a in args.terms]
    if not all(wanted):
        p.error("an empty term")
    screens = [s.strip() for s in args.screen.split(",") if s.strip()]
    matches, sources, gaps = search(args.data, wanted, screens, None if args.no_cache else CACHE)
    known_screens = {"shop", "blind_select", "selecting_hand", "round_eval", "pack"}
    for s in screens:
        if s not in known_screens and not s.endswith("_pack"):
            p.error(f"--screen {s}: one of {', '.join(sorted(known_screens))} or a pack's (tarot_pack, ...)")

    print(" AND ".join("(" + " or ".join(a.split(",")) + ")" if "," in a else a for a in args.terms) + (f", on screen {args.screen}" if screens else ""))
    print(f"\n{'source':32}{'whose':14}{'states':>8}{'runs':>6}{'seeds':>7}   searched")
    for s in sources:
        mine = [m for m in matches if m["source"] == s["name"]]
        where = f"{plural(s['states'], 'state')} of {plural(s['runs'], 'run')}"
        for kind in [k for k in KINDS if any(m["kind"] == k for m in mine)]:
            of = [m for m in mine if m["kind"] == kind]
            print(f"{s['name']:32}{kind:14}{len(of):8}{len({m['run'] for m in of}):6}{len({m['state']['seed'] for m in of}):7}   {where}")
            where = ""
    empty = [f"{s['name']} ({s['states']})" for s in sources if not any(m["source"] == s["name"] for m in matches)]
    if empty:
        print(f"none in (states searched): {', '.join(empty)}")
    print()
    for kind in KINDS:
        of = [m for m in matches if m["kind"] == kind]
        if of:
            print(f"{kind}: {plural(len(of), 'state')} on {plural(len({m['state']['seed'] for m in of}), 'seed')} ({', '.join(sorted({m['state']['seed'] for m in of}))})")
    if not matches:
        print("none found in the sources above; what they leave out is below")
    unsure = {(m["source"], m["run"]): m["why"] for m in matches if m["why"]}
    if unsure:
        print("\nwhose choices these are isn't known:")
        for (source, run), why in sorted(unsure.items()):
            print(f"  {source}/{run}: {why}")
    print("\nnot searched, or not sure:")
    for g in gaps or ["nothing missing in these folders"]:
        print(f"  {g}")
    print("  saves on another machine that hasn't synced here; the live page keeps only its newest runs, up to 500 MB")

    chosen = pick(matches, 0 if args.all else args.per_seed)
    if chosen:
        print(f"\n{'every match' if len(chosen) == len(matches) else f'{len(chosen)} of {len(matches)} matches, up to {args.per_seed} a seed and kind (--all: every one)'}:")
        for m in chosen:
            s = m["state"]
            print(f"  {m['kind']:12} a{s['ante']}-r{s['round']} {s['screen']:15} {m['path']}")
    if args.copy_to and chosen:
        blinds, shops = copy_for_checks(chosen, args.copy_to)
        into = args.copy_to.expanduser().resolve()
        print(f"\ncopied to {into}. To check a change on them (docs/workflow.md step 4), on each side:")
        if blinds:
            print(f"  history check, {plural(len(blinds), 'state')} in a blind:\n    BAV_HISTORY={into} BAV_SAMPLE=0 BAV_PICKS=<out> cargo test --release --test history_picks -- --ignored history_picks --nocapture")
        if shops:
            print(f"  shop check, {plural(len(shops), 'shop or pack screen')}:\n    BAV_SHOP_STATES={into / 'shops.txt'} BAV_SHOP_PICKS=<out> cargo test --release --test shop_picks -- --ignored shop_picks --nocapture")
        rest = len(chosen) - len(blinds) - len(shops)
        if rest:
            print(f"  {rest} on another screen (a blind select, a cash-out), which neither check runs: balatro-advisor analyze --file <save>")


if __name__ == "__main__":
    main()
