#!/usr/bin/env python3
"""Finds saved games that hold a situation, across every place saves are kept, before anyone says
"no saved example exists". Read-only on the saves; no game and no analysis.

    tools/find_saves.py bl_hook owned:j_blueprint,owned:j_brainstorm     # The Hook and a copy joker you own
    tools/find_saves.py playing:bl_hook --screen selecting_hand --all    # every match, not two a seed
    tools/find_saves.py face_down hand:10 --copy-to /tmp/hands           # a few of them, ready for the checks

Where it looks (under ~/.local/share/balatro-advisor, or --data):
- `history/`: the owner's own play, the live page's saves;
- `bot/shops/`: this machine's bot runs (in the cloud and on a copy, the main PC's);
- `bot-*/shops/`: the other PCs' runs, Colab's and the test folders;
- `tests/fixtures/private/`: the fixtures (most are copies of saves from the folders above).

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

What no term finds, so a "none found" says nothing about it: an open pack's own key and the tags a
shop already applied (filter.rs says why), and what isn't a key (a joker's stickers, debuff or
edition, a card's seal or enhancement): those need a search of their own. `playing:`, `boss` and
`face_down` can only be found in a blind, and the bot keeps a moment in a blind only when its analysis
failed; `hand:N` needs a hand, in a blind or dealt in an open pack. So the report counts the states
that could hold what was asked, not all of them. `ante:bl_hook` finds the bot's saves before the blind.

Whose choices they are, counted apart: `player` (a good player's), `advisor bot` (the advice's own),
`LLM run` (an agent choosing over the advice: leads to look at), `fixture`, and `unknown`. A bot folder is a
run's only when that run's record in runs.jsonl says so and the saves bear it out: the same seed,
the same shops one for one by the money the record logged on entering each, none past the ante it
reached (a resumed run's record from the save it went on from). Folders vanish
and get reused (BAVANG02-5: a benchmark run's, then an LLM run's), so a folder whose records don't
fit is `unknown`, with why, never credited to the run that once had its name.

States on one seed are mostly one situation seen again: read the seeds, not the states. The report
ends with what wasn't searched (unreadable saves, records whose folder is gone): "none found" is a
claim about the sources listed, to be written with them.

`--copy-to DIR` copies some matches (`--per-seed`, 2 for each seed, kind and check, spread over the
run; `--all`) to a new folder the checks read, and prints the commands: the history check
(`BAV_HISTORY`, the states in a blind) and the shop check (`BAV_SHOP_STATES`, the shops and open
packs). Fixtures aren't copied: `cargo test` runs them. The checks' own defaults don't change. DIR can't be in a git checkout: saves are never committed here."""
import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
import pathlib
import re
import shlex
import shutil
import subprocess
import sys

REPO = pathlib.Path(__file__).resolve().parent.parent
DATA = pathlib.Path.home() / ".local/share/balatro-advisor"
FIXTURES = REPO / "tests/fixtures/private"
# In a folder of its own, which tools/agent_play.py hides from an LLM playing a run (every save's shop is in it)
CACHE = pathlib.Path.home() / ".cache/balatro-advisor-find-saves/saves.json"
OLD_CACHE = pathlib.Path.home() / ".cache/balatro-advisor-find-saves.json"  # before 2026-12-21, not hidden: dropped

# filter.rs's PREFIXES, and its HELD fields by where they are
PREFIXES = ("j_", "c_", "v_", "bl_", "tag_", "p_")
PLACES = {
    "owned": ("jokers", "consumables", "vouchers", "tags"),
    "offered": ("shop", "open_pack"),
    "playing": ("current_blind",),
    "ante": ("blinds",),
}
PLAYER, BOT, LLM, FIXTURE, UNKNOWN = KINDS = ("player", "advisor bot", "LLM run", "fixture", "unknown")
# save.rs `Screen`, the ones a save is kept on; two packs by the names the game's keys give them
SCREENS = ("shop", "blind_select", "selecting_hand", "round_eval", "pack", "tarot_pack", "planet_pack", "spectral_pack", "standard_pack", "buffoon_pack")
SCREEN_ALIASES = {"arcana_pack": "tarot_pack", "celestial_pack": "planet_pack"}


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
        if not name.isdigit() or not int(name):
            sys.exit(f"{text}: hand:N takes a number of cards, 1 or more")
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


def could_hold(state, term):
    """Whether a state is of the kind a term reads: one with a hand, or in a blind, for those that
    need it. Any state for a key elsewhere. (A drawn card stays face down only by the blind being
    played, blind.lua `Blind:stay_flipped`, so never in a pack's hand.)"""
    place, name = term
    if place == "hand":
        return state["hand"] > 0
    if in_blind(term):
        return bool(state["keys"]["playing"]) and (name != "face_down" or state["hand"] > 0)
    return True


def in_blind(term):
    """Whether a term can only be found in a blind."""
    return term[0] == "playing" or term[1] in ("boss", "face_down")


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


def resumed_at(record):
    """Where in its folder a run went on from (`--resume`), or none: a record that logs only what
    came after that save, the saves before it being the same run's (botrun.py `resumed_from`)."""
    name = (record.get("resumed_from") or "").replace("\\", "/").rsplit("/", 1)[-1]
    return order(name) if name else None


def misfit(record, saves, until=None):
    """Why these saves (`(name, state)`, in order) aren't the run the record tells of, or none when
    they bear it out: the record's part of them, from where it resumed `until` where a later one did."""
    since = resumed_at(record)
    part = [s for name, s in saves if (since is None or order(name) >= since) and (until is None or order(name) <= until)]
    if not part:
        return "none of its part is saved"
    if any(s["seed"] != record.get("seed") for _, s in saves):
        return "another seed"
    # botrun logs each shop's money on entering it, the money its first save there holds
    entered = {}
    for s in part:
        if s["screen"] == "shop":
            entered.setdefault((s["ante"], s["round"]), (s["ante"], s["dollars"]))
    if list(entered.values()) != [tuple(x) for x in record.get("shop_money") or []]:
        return "its shops aren't the saves'"
    if max(s["ante"] for s in part) > (record.get("ante") or 0):
        return f"the saves go past its Ante {record.get('ante')}"
    return None


def whose(records, saves, unreadable=0):
    """A bot folder's (kind, why it's unknown, the records that aren't its run), by the records
    naming it that its saves (`(name, state)`, in order) bear out."""
    if not records:
        return UNKNOWN, "no run's record names it", []
    if not saves:
        return UNKNOWN, "no save of it can be read", []

    def check(r):
        # a crashed run that was resumed (an agent's only): its record ends where the next one went
        # on, and is this folder's only if that one is
        later = [x for x in records if x is not r and x.get("strategy") == r.get("strategy") and resumed_at(x) and resumed_at(x) > (resumed_at(r) or (-1, ""))]
        w = misfit(r, saves)
        if w and later:
            following = min(later, key=resumed_at)
            w = check(following) or misfit(r, saves, resumed_at(following))
        return w

    why = [check(r) for r in records]
    kinds = {LLM if r.get("strategy") == "agent" else BOT for r, w in zip(records, why) if w is None}
    if len(kinds) == 1:
        return kinds.pop(), None, [r for r, w in zip(records, why) if w]
    if kinds:
        return UNKNOWN, "both an advisor and an LLM run's record fit it", []
    cut = f" ({plural(unreadable, 'save')} of it unreadable, which can be why)" if unreadable else ""
    return UNKNOWN, f"{plural(len(records), 'record')} named it, not borne out: " + "; ".join(sorted(set(why))) + cut, []


def read_fixtures(folder):
    """The private fixtures' states, `(file, state)`, and the files that can't be read."""
    out, bad = [], []
    for f in sorted(folder.glob("*.json")):
        try:
            out.append((f, boil_down(json.loads(f.read_text(encoding="utf-8"))["state"])))
        except (ValueError, KeyError, TypeError, AttributeError):
            bad.append(f)
    return out, bad


def search(data, wanted, screens=(), cache_file=None, fixtures=None):
    """Every save under `data` holding `wanted` (a list of lists of terms: all of them, any of each).
    Returns (matches, sources, gaps): matches `{path, source, run, kind, state}`; sources
    `{name, states, runs, could}` as searched, `could` the states of the kind asked for (`could_hold`,
    the screen); gaps what wasn't searched, in words."""
    matches, sources, gaps = [], [], []

    def fits(s):
        return on_screen(s, screens) and all(any(holds(s, t) for t in either) for either in wanted)

    def could(s):
        return on_screen(s, screens) and all(any(could_hold(s, t) for t in either) for either in wanted)

    roots = [("history", data / "history")] + [(d.name, d / "shops") for d in [data / "bot", *sorted(data.glob("bot-*"))] if d.name == "bot" or d.is_dir()]
    files = {name: sorted(root.glob("*/*.jkr")) for name, root in roots}
    states = read_all([f for fs in files.values() for f in fs], cache_file)
    for name, root in roots:
        by_run = collections.defaultdict(list)
        for f in files[name]:
            by_run[f.parent.name].append(f)
        unreadable = [f for f in files[name] if not isinstance(states[str(f)], dict)]
        readable = [s for f in files[name] if isinstance(s := states[str(f)], dict)]
        sources.append({"name": name, "states": len(readable), "runs": len(by_run), "could": sum(map(could, readable))})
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
            kind, why, others = (PLAYER, None, []) if name == "history" else whose(records[run], [(f.name, s) for f, s in read], len(fs) - len(read))
            if others:
                gaps.append(f"{name}: {plural(len(others), 'earlier run')}'s saves replaced in {run} ({', '.join(str(r.get('label')) for r in others)}): not searched")
            for f, s in read:
                if fits(s):
                    matches.append({"path": f, "source": name, "run": run, "kind": kind, "why": why, "state": s})
    kept, bad = read_fixtures(fixtures) if fixtures else ([], [])
    if bad:
        gaps.append(f"fixtures: {len(bad)} unreadable: {', '.join(f.name for f in bad[:3])}{', ...' if len(bad) > 3 else ''}")
    if fixtures:
        sources.append({"name": "fixtures", "states": len(kept), "runs": len(kept), "could": sum(could(s) for _, s in kept)})
        if not kept:
            gaps.append(f"fixtures: none in {fixtures}")
    matches += [{"path": f, "source": "fixtures", "run": f.stem, "kind": FIXTURE, "why": None, "state": s} for f, s in kept if fits(s)]
    return matches, sources, gaps


def spread(items, n):
    """`n` of `items`, evenly over them, the first and the last included."""
    if n >= len(items):
        return items
    return [items[round(i * (len(items) - 1) / (n - 1))] for i in range(n)] if n > 1 else items[len(items) // 2:][:1]


def check_of(state):
    """The check that runs a state: `history` (a hand in a blind), `shop` (a shop or an open pack), or none."""
    if state["screen"] == "selecting_hand" and state["hand"]:
        return "history"
    return "shop" if state["screen"] == "shop" or state["screen"].endswith("_pack") else None


def pick(matches, per_seed):
    """The matches to show or copy: `per_seed` for each seed, kind and check (0: all)."""
    groups = collections.defaultdict(list)
    for m in matches:
        groups[KINDS.index(m["kind"]), m["state"]["seed"], check_of(m["state"]) or "~"].append(m)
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
        check = check_of(m["state"])
        if check:
            (blinds if check == "history" else shops).append(d / m["path"].name)
    if shops:
        (into / "shops.txt").write_text("".join(f"{p}\n" for p in shops), encoding="utf-8")
    return blinds, shops


def plural(n, one):
    return f"{n} {one}{'' if n == 1 else 's'}"


def searched(source):
    n, could = source["states"], source["could"]
    return plural(n, "state") if could == n else f"{could} of {plural(n, 'state')}"


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("terms", nargs="+", metavar="TERM[,TERM...]", help="what the state must hold: all of the arguments, any of one's terms")
    p.add_argument("--screen", default="", help="only states saved on these screens (comma-separated)")
    p.add_argument("--per-seed", type=int, default=2, help="matches listed or copied for each seed, kind and check (default 2)")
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
    screens = [SCREEN_ALIASES.get(s.strip(), s.strip()) for s in args.screen.split(",") if s.strip()]
    for s in screens:
        if s not in SCREENS:
            p.error(f"--screen {s}: one of {', '.join(SCREENS)}")
    OLD_CACHE.unlink(missing_ok=True)
    matches, sources, gaps = search(args.data, wanted, screens, None if args.no_cache else CACHE, FIXTURES)

    print(" AND ".join("(" + " or ".join(a.split(",")) + ")" if "," in a else a for a in args.terms) + (f", on screen {args.screen}" if screens else ""))
    print(f"\n{'source':32}{'whose':14}{'states':>8}{'runs':>6}{'seeds':>7}   searched")
    for s in sources:
        mine = [m for m in matches if m["source"] == s["name"]]
        where = f"{searched(s)} of {plural(s['runs'], 'run')}" if s["name"] != "fixtures" else searched(s)
        for kind in [k for k in KINDS if any(m["kind"] == k for m in mine)]:
            of = [m for m in mine if m["kind"] == kind]
            print(f"{s['name']:32}{kind:14}{len(of):8}{len({m['run'] for m in of}):6}{len({m['state']['seed'] for m in of}):7}   {where}")
            where = ""
    empty = [f"{s['name']} ({searched(s)})" for s in sources if not any(m["source"] == s["name"] for m in matches)]
    if empty:
        print(f"none in: {', '.join(empty)}")
    if any(s["could"] < s["states"] for s in sources):
        print("(\"n of m states\": only those n could hold it, the rest being on another screen or without the hand or blind in play it needs)")
    if any(any(map(in_blind, either)) for either in wanted):
        print("(the bot keeps a moment in a blind only when its analysis failed: ante:<blind> finds its saves before the blind)")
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

    print("  what no term finds: stickers, debuffs, editions, seals, enhancements, an open pack's own key (--help)")

    pool = matches if args.all or not args.copy_to else [m for m in matches if check_of(m["state"])]
    if args.copy_to:
        pool = [m for m in pool if m["kind"] != FIXTURE]
    chosen = pick(pool, 0 if args.all else args.per_seed)
    if args.copy_to and matches and not chosen:
        print("\nnothing to copy: no match is a hand, a shop or an open pack from a saved game")
    if chosen:
        some = "" if args.all else f", up to {args.per_seed} for each seed, kind and check (--all: every one)"
        left = " (fixtures not copied" + ("" if args.all else ", nor screens neither check runs") + ")" if args.copy_to and len(pool) < len(matches) else ""
        print("\n" + ("every match" if len(chosen) == len(matches) else f"{len(chosen)} of {len(matches)} matches{some}{left}") + ":")
        for m in chosen:
            s = m["state"]
            print(f"  {m['kind']:12} a{s['ante']}-r{s['round']} {s['screen']:15} {m['path']}")
    if args.copy_to and chosen:
        blinds, shops = copy_for_checks(chosen, args.copy_to)
        into = args.copy_to.expanduser().resolve()
        print(f"\ncopied to {into}. To check a change on them (docs/workflow.md step 4), on each side:")
        if blinds:
            print(f"  history check, {plural(len(blinds), 'state')} in a blind:\n    BAV_HISTORY={shlex.quote(str(into))} BAV_SAMPLE=0 BAV_PICKS=<out> cargo test --release --test history_picks -- --ignored history_picks --nocapture")
        if shops:
            print(f"  shop check, {plural(len(shops), 'shop or pack screen')}:\n    BAV_SHOP_STATES={shlex.quote(str(into / 'shops.txt'))} BAV_SHOP_PICKS=<out> cargo test --release --test shop_picks -- --ignored shop_picks --nocapture")
        rest = len(chosen) - len(blinds) - len(shops)
        if rest:
            print(f"  {rest} on another screen (a blind select, a cash-out), which neither check runs: balatro-advisor analyze --file <save>")


if __name__ == "__main__":
    main()
