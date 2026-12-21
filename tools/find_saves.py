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
- `playing:`  the blind being played, in a hand of it
- `ante:`     the ante's three blinds, and the tags they offer for a skip
`--screen` keeps the states saved on these screens (shop, blind_select, selecting_hand, ..., `pack`
for any open pack).

What no term finds, so a "none found" says nothing about it: an open pack's own key and the tags a
shop already applied (filter.rs says why), and what isn't a key (a joker's stickers, debuff or
edition, a card's seal or enhancement): those need a search of their own. `playing:` is a hand of
that blind; the terms without a place read as the checks do, so `boss` and `bl_hook` also find the
few saves at a cash-out or blind select that still name the blind just played. The bot keeps a moment
in a blind only when its analysis failed, so its folders hold few hands of one (its others are those
dealt in open packs): `ante:bl_hook` finds its saves before the blind. The report counts the states
that could hold what was asked, not all of them: a hand for `hand:N` and `face_down` (a pack's hand too:
the X-ray Vision challenge turns down cards drawn there, cardarea.lua `draw_card_from`), a shop or an
open pack for `offered:`, a shop (also one behind an open pack) for a pack's or voucher's key.

Whose choices they are, counted apart: `player` (a good player's), `advisor bot` (the advice's own),
`LLM run` (an agent choosing over the advice: leads to look at), `fixture`, and `unknown`. For a bot
folder that is inferred, never proven: a record in runs.jsonl names the folder, and its saves bear it
out (the same seed, the same shops one for one by the money logged on entering each, none past the
ante it reached). Folders vanish and get reused, and two runs of a seed can log the same money
(BAVANG02's advisor and LLM runs did), so a folder no record fits, or records of both kinds, is
`unknown`, with why; what else leaves doubt (several records that fit, no shop to compare, saves
missing or unreadable) is said beside the folder, whether or not it holds a match. A resumed run
(botrun.py `--resume`) logs only what came after the save it went on from: that save must be there,
and the records from the first one on must fit the saves in turn. The saves before it are the
run's own only when the record of that part is there and is the same kind of run's, else `unknown`.

States on one seed are mostly one situation seen again: read the seeds, not the states. The report
names the folders it searched and ends with what it didn't (folders and files it couldn't read, saves
missing from a run's numbering, records whose folder is gone, saves kept elsewhere: a test's
`capture/`, the bot's `state.jkr`), matches or not: "none found" is a claim about the sources
listed, to be written with them.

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
# the kinds of key each place holds: a term asking for another finds nothing anywhere
HOLDS = {"owned": ("j_", "c_", "v_", "tag_"), "offered": ("j_", "c_", "v_", "p_"), "playing": ("bl_",), "ante": ("bl_", "tag_")}
IN_BLIND = ("selecting_hand", "hand_played", "draw_to_hand")  # save.rs `Screen::in_blind`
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
        "has_shop": bool(state.get("shop")),
        "keys": {place: sorted({s for f in fields for s in strings(state.get(f)) if s.startswith(PREFIXES)}) for place, fields in PLACES.items()},
    }


def read_state(path):
    """A saved game boiled down, or the reason it can't be read (a string)."""
    p = subprocess.run([ADVISOR, "--json", "state", "--file", str(path)], capture_output=True, text=True, encoding="utf-8")
    if p.returncode:
        return (p.stderr.strip().splitlines() or ["no reason given"])[-1]
    try:
        return boil_down(json.loads(p.stdout))
    except (ValueError, KeyError, TypeError, AttributeError) as e:
        return f"not a state: {e!r}"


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
    marks, lost = {}, {}
    for f in files:
        try:
            s = f.stat()
            marks[str(f)] = [s.st_size, s.st_mtime_ns]
        except OSError as e:  # gone since it was listed, or a link to nothing
            lost[str(f)] = reason(e)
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
    return out | lost


def reason(e):
    """An OSError in a few words, without the path (the line it goes in names it)."""
    return (e.strerror or str(e) or type(e).__name__).lower()


def list_saves(root):
    """The saves in `root`'s folders, one folder a run: ({run: files}, what couldn't be listed as
    `(path, why)`, the saves in there that aren't in a run's folder: not searched). `Path.glob`
    drops a folder it can't open without a word, so it isn't used."""
    runs, failed, stray = {}, [], []
    try:
        entries = sorted(os.scandir(root), key=lambda e: e.name)
    except OSError as e:
        return {}, [(root, reason(e))], []
    for entry in entries:
        d = root / entry.name
        try:
            if not entry.is_dir():
                if entry.name.endswith(".jkr"):
                    stray.append(d)
                elif entry.is_symlink() and not d.exists():
                    failed.append((d, "a link to nothing"))
                continue
            inside = sorted(os.scandir(d), key=lambda e: e.name)
        except OSError as e:
            failed.append((d, reason(e)))
            continue
        if fs := [d / e.name for e in inside if e.name.endswith(".jkr")]:
            runs[entry.name] = fs
        for e in inside:
            if e.is_symlink():
                try:
                    if e.is_dir():
                        failed.append((d / e.name, "a link to a folder, not followed"))
                except OSError as err:  # (a link to itself, or into a closed folder; a save's own is read, or isn't, with the saves)
                    if not e.name.endswith(".jkr"):
                        failed.append((d / e.name, reason(err)))
            elif e.is_dir():
                more, bad = saves_under(d / e.name)
                stray += more
                failed += bad
    return runs, failed, stray


def saves_under(root, skip=()):
    """The saves anywhere under `root` but in the `skip` folders, and what couldn't be listed."""
    found, failed = [], []
    for d, dirs, names in os.walk(root, onerror=lambda e: failed.append((pathlib.Path(e.filename), reason(e)))):
        dirs[:] = [x for x in dirs if pathlib.Path(d, x) not in skip and x != ".git"]
        failed += [(pathlib.Path(d, x), "a link to a folder, not followed") for x in dirs if os.path.islink(os.path.join(d, x))]
        found += [pathlib.Path(d, n) for n in names if n.endswith(".jkr")]
    return found, failed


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
    if place == "playing" and state["screen"] not in IN_BLIND:
        return False  # (a cash-out or a blind select can still name the blind before it)
    return any(k.startswith(name) for p in ([place] if place else PLACES) for k in state["keys"][p])


def could_hold(state, term):
    """Whether a state is of the kind a term reads (the docstring's list): a "none" counts no others."""
    place, name = term
    if place == "hand" or name == "face_down":
        return state["hand"] > 0
    if name == "boss":
        return bool(state["keys"]["playing"])
    return any(could_be(state, p, name) for p in ([place] if place else PLACES))


def could_be(state, place, key):
    """Whether a state has the place a key is looked for in, and that place such keys."""
    if not key.startswith(HOLDS[place]):
        return False
    if place == "playing":
        return state["screen"] in IN_BLIND
    if place == "offered":
        return state["has_shop"] or not key.startswith(("p_", "v_")) and state["screen"].endswith("_pack")
    return True


def in_blind(term):
    """Whether a term is about a blind being played."""
    return term[0] == "playing" or term[1] in ("boss", "face_down")


def left_over(state, term):
    """Whether a state holds a term by the key of a blind already played (a bare term's, as the checks read it)."""
    place, name = term
    if place or state["screen"] in IN_BLIND:
        return False
    return state["boss"] if name == "boss" else any(k.startswith(name) for k in state["keys"]["playing"])


def on_screen(state, screens):
    return not screens or state["screen"] in screens or "pack" in screens and state["screen"].endswith("_pack")


def game_keys():
    g = json.loads((REPO / "data/game.json").read_text(encoding="utf-8"))
    return {x["key"] for part in ("centers", "blinds", "tags") for x in g[part]}


def read_records(log):
    """A runs.jsonl: (its runs in the order they ended, how many session probes, how many lines that are neither).
    colab_run.py writes `probe-N` lines beside the runs, as status.py and botcheck.py know."""
    runs, probes, bad = [], 0, 0
    for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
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


def resumed_from(record):
    """The name of the save a run went on from (`--resume`), or none."""
    return (record.get("resumed_from") or "").replace("\\", "/").rsplit("/", 1)[-1] or None


def label(record):
    return str(record.get("label") or "no label")


def misfit(record, part):
    """Why these saves (`(name, state)`, in order) aren't what the record tells of, or none when they bear it out."""
    if any(s["seed"] != record.get("seed") for _, s in part):
        return "another seed"
    # botrun logs each shop's money on entering it, the money its first save there holds. One shop
    # a round: Hieroglyph and Petroglyph lower the ante inside it (card.lua `apply_to_run`)
    entered = {}
    for _, s in part:
        if s["screen"] == "shop":
            entered.setdefault(s["round"], (s["ante"], s["dollars"]))
    logged = [tuple(x) for x in record.get("shop_money") or []]
    # (logged before the shop's first save: a game that went away between the two leaves the last one
    # unsaved, and nothing after its round's hands)
    unsaved = record.get("ended") == "game crashed" and logged and not any(s["round"] > max(entered, default=0) and s["screen"] not in (*IN_BLIND, "round_eval") for _, s in part)
    if list(entered.values()) != logged and not (unsaved and list(entered.values()) == logged[:-1]):
        return "its shops aren't the saves'"
    if max(s["ante"] for _, s in part) > (record.get("ante") or 0):
        return f"the saves go past its Ante {record.get('ante')}"
    return None


def explain(chain, saves):
    """Whether records, each going on where the one before it stopped, account for the saves from the
    first one's start to the end: (why not or none, where each one's part starts)."""
    at = {name: i for i, (name, _) in enumerate(saves)}
    starts = []
    for i, r in enumerate(chain):
        anchor = resumed_from(r)
        if anchor and anchor not in at:
            return f"the save it went on from ({anchor}) isn't among those read", starts
        if anchor and folder_of({"states": r["resumed_from"].replace("\\", "/").rpartition("/")[0]}) != folder_of(r):
            return "it went on from another folder's save", starts
        starts.append(at[anchor] if anchor else 0)
        if i and starts[i] < starts[i - 1]:
            return "it went on from a save before the last run's start", starts
    for i, r in enumerate(chain):
        # (the save a run was resumed from ends one part and starts the next, whose first shop it can be)
        why = misfit(r, saves[starts[i]:starts[i + 1] + 1] if i + 1 < len(chain) else saves[starts[i]:])
        if why:
            return (f"a run went on from {resumed_from(r)}, but " if resumed_from(r) else "") + why, starts
    return None, starts


def strategy(record):
    return LLM if record.get("strategy") == "agent" else BOT


def owners(chain, starts, n):
    """Each of `n` saves' (kind, why it's unknown), by a chain that explains them. A save a run was
    resumed from was there before it, so it's the earlier player's."""
    first = resumed_from(chain[0])
    out = [(UNKNOWN, f"saved up to {first}, where the record of the {strategy(chain[0])} that went on from it starts: no record that fits them says who played them")] * (starts[0] + 1) if first else []
    for i, r in enumerate(chain):
        end = starts[i + 1] + 1 if i + 1 < len(chain) else n
        kind, after = strategy(r), {strategy(x) for x in chain[i + 1:]}
        other = after - {kind}
        out += [(UNKNOWN, f"the record that fits them is an {kind}'s, but an {other.pop()} went on from them") if other else (kind, None)] * (end - len(out))
    return out


def whose(records, saves, unreadable=()):
    """Whose choices a bot folder's saves (`(name, state)`, in order) are, by the records naming it, in
    the order logged: each save's (kind, why it's unknown), what leaves doubt about the folder in
    words, and the records that aren't its run. Inferred: see the docstring."""
    doubts = []
    if unreadable:
        doubts.append(f"{plural(len(unreadable), 'save')} of it unreadable ({', '.join(unreadable[:2])}{', ...' if len(unreadable) > 2 else ''}), so not compared")
    numbers = {order(name)[0] for name in [*(name for name, _ in saves), *unreadable] if re.match(r"a-?\d+-r-?\d+-\d+-", name)}
    missing = max(numbers) + 1 - len(numbers) if numbers else 0  # (botrun numbers a run's saves from 0, none left out)
    if missing:
        doubts.append(f"{plural(missing, 'save')} missing from its numbering")
    if not saves:
        return [], ["no save of it can be read"], []
    if not records:
        return [(UNKNOWN, "no run's record names it")] * len(saves), doubts, []
    # A record that resumed the folder after another ended played on that one's saves, so a run is
    # explained only together with every later resume: one that doesn't fit contradicts it. (A resume
    # logged before it was another run's.)
    tried = [(chain, *explain(chain, saves)) for i, r in enumerate(records) for chain in [[r] + [x for x in records[i + 1:] if resumed_from(x)]]]
    fit = [(chain, starts) for chain, why, starts in tried if why is None]
    # (the tail of a chain that fits fits too)
    fit = [(c, s) for c, s in fit if not any(len(o) > len(c) and all(x is y for x, y in zip(o[-len(c):], c)) for o, _ in fit)]
    if not fit:
        whys = sorted({why for _, why, _ in tried})
        return [(UNKNOWN, f"{plural(len(records), 'record')} named it, not borne out: " + "; ".join(whys))] * len(saves), doubts, []
    kinds = []
    for told in zip(*(owners(c, s, len(saves)) for c, s in fit)):
        known = {kind for kind, _ in told}
        kinds.append(told[0] if len(known) == 1 else (UNKNOWN, "both an advisor and an LLM run's record fit them" if UNKNOWN not in known else next(w for _, w in told if w)))
    if len(fit) > 1:
        doubts.append(f"{len(fit)} records fit it ({', '.join(label(c[0]) for c, _ in fit)}): which run's it is isn't known")
    if not all(any(s["screen"] == "shop" for _, s in saves[a:b]) for _, starts in fit for a, b in zip(starts, [x + 1 for x in starts[1:]] + [len(saves)])):
        doubts.append("no shop to compare in a part of it: only the seed and the ante fit")
    return kinds, doubts, [r for r in records if not any(r is x for c, _ in fit for x in c)]


def read_fixtures(folder):
    """The private fixtures' states, `(file, state)`, and what can't be read, `(path, why)`."""
    out, bad = [], []
    try:
        files = sorted(folder / n for n in os.listdir(folder) if n.endswith(".json"))
    except OSError as e:
        return [], [(folder, reason(e))]
    for f in files:
        try:
            out.append((f, boil_down(json.loads(f.read_text(encoding="utf-8"))["state"])))
        except OSError as e:
            bad.append((f, reason(e)))
        except (ValueError, KeyError, TypeError, AttributeError):
            bad.append((f, "not a fixture, or cut short"))
    return out, bad


def some(items, n=3):
    items = list(items)
    return ", ".join(map(str, items[:n])) + (f", ... ({len(items)} in all)" if len(items) > n else "")


def elsewhere(saves, base):
    """Saves outside the folders searched, counted by the folder under `base` that keeps them (one of its own named)."""
    at = collections.Counter()
    for f in saves:
        parts = f.relative_to(base).parts
        deep = 2 if parts[0].startswith("bot") else 1  # (a bot folder's, by what's in it)
        at["/".join(parts[:deep]) + ("/" if len(parts) > deep else "")] += 1
    return [f"{where} ({plural(n, 'save')})" if where.endswith("/") else where for where, n in sorted(at.items())]


def search(data, wanted, screens=(), cache_file=None, fixtures=None):
    """Every save under `data` holding `wanted` (a list of lists of terms: all of them, any of each).
    Returns (matches, sources, gaps): matches `{path, source, run, kind, why, state}`; sources
    `{name, root, states, runs, could, unread, unsure}` as searched, `could` the states of the kind asked
    for (`could_hold`, the screen), `unread` how many folders and files couldn't be read, `unsure`
    `{run: [doubts about whose it is]}`; gaps what wasn't searched, in words. The last two don't
    depend on what matched."""
    matches, sources, gaps = [], [], []

    def fits(s):
        return on_screen(s, screens) and all(any(holds(s, t) for t in either) for either in wanted)

    def could(s):
        return on_screen(s, screens) and all(any(could_hold(s, t) for t in either) for either in wanted)

    def under(path, base):
        return path.relative_to(base) if path != base else path

    roots, extra = [("history", data / "history"), ("bot", data / "bot/shops")], []
    try:
        for name in sorted(n for n in os.listdir(data) if n.startswith("bot-")):
            try:
                os.stat(data / name)
            except OSError as e:
                gaps.append(f"{name}: not searched, {reason(e)}")
                continue
            if os.path.isdir(data / name):
                roots.append((name, data / name / "shops"))
    except OSError as e:
        gaps.append(f"{data}: not searched, {reason(e)}")
    listed = {name: list_saves(root) for name, root in roots}
    states = read_all([f for runs, _, _ in listed.values() for fs in runs.values() for f in fs], cache_file)
    for name, root in roots:
        by_run, failed, stray = listed[name]
        extra += stray
        files = [f for fs in by_run.values() for f in fs]
        unreadable = [f for f in files if not isinstance(states[str(f)], dict)]
        readable = [s for f in files if isinstance(s := states[str(f)], dict)]
        source = {"name": name, "root": root, "states": len(readable), "runs": len(by_run), "could": sum(map(could, readable)), "unread": len(failed) + len(unreadable), "unsure": {}}
        sources.append(source)
        if failed and failed[0][0] == root:
            gaps.append(f"{name}: " + (f"{root} not searched, {failed[0][1]}" if os.path.lexists(root) else f"no folder {root}"))
        elif failed:
            gaps.append(f"{name}: {plural(len(failed), 'folder')} not searched: {some(f'{under(d, root)} ({why})' for d, why in failed)}")
        elif not files:
            gaps.append(f"{name}: no saves in {root}")
        if unreadable:
            gaps.append(f"{name}: {plural(len(unreadable), 'save')} unreadable: {some(f'{f.parent.name}/{f.name} ({states[str(f)]})' for f in unreadable)}")
        records = collections.defaultdict(list)
        if name != "history":
            log = root.parent / "runs.jsonl"
            try:
                runs, probes, bad = read_records(log)
            except OSError as e:
                runs, probes, bad = [], 0, 0
                source["unread"] += not isinstance(e, FileNotFoundError)
                gaps.append(f"{name}: " + ("no runs.jsonl" if isinstance(e, FileNotFoundError) else f"runs.jsonl unreadable ({reason(e)})") + ", so whose runs these are isn't known")
            for r in runs:
                records[folder_of(r)].append(r)
            if probes:
                gaps.append(f"{name}: {plural(probes, 'session probe')} in runs.jsonl, no runs")
            if bad:
                source["unread"] += bad
                gaps.append(f"{name}: {plural(bad, 'line')} of runs.jsonl unreadable: a run's record can be among them")
            unlisted = {d.name for d, _ in failed if d.parent == root}
            gone = sum(len(rs) for folder, rs in records.items() if folder and folder not in by_run and folder not in unlisted)
            if gone:
                gaps.append(f"{name}: {plural(gone, 'run')} recorded, their saves gone: not searched")
            if records[None]:
                gaps.append(f"{name}: {plural(len(records[None]), 'run')} recorded without a folder: not searched, unless a folder without a record is theirs")
        for run, fs in by_run.items():
            if name != "history":
                fs = sorted(fs, key=lambda f: order(f.name))
            read = [(f, states[str(f)]) for f in fs if isinstance(states[str(f)], dict)]
            if name == "history":
                kinds = [(PLAYER, None)] * len(read)
            else:
                kinds, doubts, others = whose(records[run], [(f.name, s) for f, s in read], [f.name for f in fs if f in unreadable])
                if others:
                    doubts.append(f"{plural(len(others), 'other record')} named it ({', '.join(map(label, others))}), not borne out by the saves there now: what that run saved can be gone")
                unsure = [w for w in dict.fromkeys(why for _, why in kinds) if w] + doubts
                if unsure:
                    source["unsure"][run] = unsure
            for (f, s), (kind, why) in zip(read, kinds):
                if fits(s):
                    matches.append({"path": f, "source": name, "run": run, "kind": kind, "why": why, "state": s})
    # saves nobody asked the search to read: a test's captures and inputs, the state being analysed
    skip = [root for _, root in roots]
    linked = [root.parent for name, root in roots if name != "history" and root.parent.is_symlink()]  # (searched, so looked into like the others)
    walked = [saves_under(d, skip) for d in linked] + ([saves_under(data, [*skip, *linked])] if data.is_dir() else [])
    more, failed = [f for fs, _ in walked for f in fs], [d for _, ds in walked for d in ds]
    if more or extra:
        gaps.append(f"saves outside the folders searched, not read: {'; '.join(elsewhere(more + extra, data))}")
    if failed:
        gaps.append(f"folders outside those searched that weren't opened, so what they keep isn't known: {some(f'{under(d, data)} ({why})' for d, why in failed)}")
    if fixtures:
        kept, bad = read_fixtures(fixtures)
        if bad and bad[0][0] == fixtures:
            gaps.append(f"fixtures: {fixtures} not searched, {bad[0][1]}")
        elif bad:
            gaps.append(f"fixtures: {len(bad)} unreadable: {some(f'{f.name} ({why})' for f, why in bad)}")
        elif not kept:
            gaps.append(f"fixtures: none in {fixtures}")
        sources.append({"name": "fixtures", "root": fixtures, "states": len(kept), "runs": len(kept), "could": sum(could(s) for _, s in kept), "unread": len(bad), "unsure": {}})
        more, failed = saves_under(fixtures) if not bad or bad[0][0] != fixtures else ([], [])
        if more:
            gaps.append(f"saves in the fixtures repo that are no fixtures, not read: {'; '.join(elsewhere(more, fixtures))}")
        if failed:
            gaps.append(f"folders in the fixtures repo that weren't opened, so what they keep isn't known: {some(f'{under(d, fixtures)} ({why})' for d, why in failed)}")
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
    n, could, unread = source["states"], source["could"], source["unread"]
    return (plural(n, "state") if could == n else f"{could} of {plural(n, 'state')}") + (f", {unread} unreadable" if unread else "")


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
        where = f"{searched(s)} on {plural(s['runs'], 'run')}" if s["name"] != "fixtures" else searched(s)
        for kind in [k for k in KINDS if any(m["kind"] == k for m in mine)]:
            of = [m for m in mine if m["kind"] == kind]
            print(f"{s['name']:32}{kind:14}{len(of):8}{len({m['run'] for m in of}):6}{len({m['state']['seed'] for m in of}):7}   {where}")
            where = ""
    empty = [f"{s['name']} ({searched(s)})" for s in sources if s["states"] and not any(m["source"] == s["name"] for m in matches)]
    if empty:
        print(f"none in: {', '.join(empty)}")
    if any(s["could"] < s["states"] for s in sources):
        print("(\"n of m states\": only those n could hold it, the rest being on another screen or without the hand or blind in play it needs)")
    if nothing := [s["name"] for s in sources if not s["states"]]:
        print(f"nothing read in: {', '.join(nothing)}")
    asked = [t for either in wanted for t in either]
    if any(in_blind(t) or t[0] == "hand" for t in asked) or set(screens) & set(IN_BLIND):
        print("(the bot keeps a moment in a blind only when its analysis failed, so its folders hold few hands of one: ante:<blind> finds its saves before the blind)")
    if after := sum(any(left_over(m["state"], t) for t in asked) for m in matches):
        print(f"({after} of the matches, at a cash-out or blind select, still name the blind just played, as the checks read a bare term: playing:<blind> leaves them out)")
    print()
    for kind in KINDS:
        of = [m for m in matches if m["kind"] == kind]
        if of:
            print(f"{kind}: {plural(len(of), 'state')} on {plural(len({m['state']['seed'] for m in of}), 'seed')} ({', '.join(sorted({m['state']['seed'] for m in of}))})")
    if not matches:
        short = [s["name"] for s in sources if s["unread"] or not s["states"]]
        print("none found in what was read" + (f" (not all of {', '.join(short)} could be)" if short else "") + "; what that leaves out is below")
    pool = matches if args.all or not args.copy_to else [m for m in matches if check_of(m["state"])]
    if args.copy_to:
        pool = [m for m in pool if m["kind"] != FIXTURE]
    chosen = pick(pool, 0 if args.all else args.per_seed)
    if args.copy_to and matches and not chosen:
        print("\nnothing to copy: no match is a hand, a shop or an open pack from a saved game")
    if chosen:
        limit = "" if args.all else f", up to {args.per_seed} for each seed, kind and check (--all: every one)"
        left = " (fixtures not copied" + ("" if args.all else ", nor screens neither check runs") + ")" if args.copy_to and len(pool) < len(matches) else ""
        print("\n" + ("every match" if len(chosen) == len(matches) else f"{len(chosen)} of {len(matches)} matches{limit}{left}") + ":")
        for m in chosen:
            s = m["state"]
            print(f"  {m['kind']:12} a{s['ante']}-r{s['round']} {s['screen']:15} {m['path']}")
    print(f"\nsearched, under {args.data}: " + ", ".join(s["root"].relative_to(args.data).as_posix() for s in sources if s["states"] and s["name"] != "fixtures"))
    if any(s["states"] for s in sources if s["name"] == "fixtures"):
        print(f"and {FIXTURES}/*.json")
    if any(s["name"] not in ("history", "fixtures") and s["states"] for s in sources):
        print("\nwhose a bot folder is, is inferred from the run record naming it (seed, each shop's money, ante), not proven: another run with the same would look the same")
    where = {(m["source"], m["run"]) for m in matches}
    unsure = collections.defaultdict(list)
    for s in sources:
        for run, doubts in s["unsure"].items():
            unsure[s["name"], "; ".join(doubts)].append(run)
    if unsure:
        print("not sure whose (* holds a match):")
        for (source, why), runs in sorted(unsure.items()):
            hit = [run + "*" for run in sorted(runs) if (source, run) in where]
            print(f"  {source}: {', '.join(hit + [some([r for r in sorted(runs) if (source, r) not in where], 6)]).strip(', ')}: {why}")
    print("\nnot searched:")
    for g in gaps or ["nothing missing in these folders"]:
        print(f"  {g}")
    print("  saves on another machine that hasn't synced here; the live page keeps only its newest runs, up to 500 MB")

    print("  what no term finds: stickers, debuffs, editions, seals, enhancements, an open pack's own key, the tags a shop already applied (--help)")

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
