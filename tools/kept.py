#!/usr/bin/env python3
"""A check's "before" side taken from a run some machine already did (docs/workflow.md step 4).

Many chats start from the same commit, and each used to run its before side again: the snapshot,
the history picks, the shop picks. The answers were the same on every machine compared, all Linux
(docs/design-history.md H96; docs/decisions.md D12), so a finished run's output is kept in the
fixtures repo, `tests/fixtures/private/kept/`, by what it ran on, and copied from there.

    tools/kept.py list                         what is kept, by commit
    tools/kept.py get <commit> snapshot <folder>
                                               the snapshot at that commit into a new folder, one
                                               file a fixture; what it couldn't give is named, with
                                               the BAV_ONLY to run in a worktree of the commit into
                                               the same folder. Needs no worktree or build itself.
                                               BAV_ONLY=a,b as for the check: those fixtures only
    tools/kept.py get <commit> history_picks|shop_picks <folder> [--for <list of states | picks.tsv>]
                                               the picks at that commit on those states, the
                                               missing ones named. Without --for: the 144 judge
                                               shops; for the history every state kept, which may
                                               be few: start with it, then --for your after side's
                                               picks.tsv tells what is missing. Bot states: a list
                                               of paths (a picks.tsv names them too briefly)
    tools/kept.py keep <folder> ...            a finished run's output into kept/: a before side as
                                               soon as it's done (from the base's worktree), an after
                                               side once its code is committed. Then commit and push
                                               the fixtures repo: only what is pushed helps others

`get` gives an item only when all of this is what the commit holds or this machine has now: the
library's inputs (crates/core/src, data/game.json), the Cargo files, the check's own test file; the
fixture's state (its note and expectations may change) or the saved game's bytes; the kind of machine;
for a snapshot also Balatro.exe, whose joker texts it shows. Two commits with the same code share what
is kept, so a commit to the docs voids nothing. The Rust version and glibc are shown, not held against
it: 15 snapshots came out the same on 1.97.0 and 1.98.1 (H96). An item two packs give differently is named and not given.

`keep` takes a run from this machine's log of checks (tools/checks.py): finished, on the code the
tree still holds, that code committed, none of the files it read changed since (told by their times,
so a file written again with the same bytes counts as changed: it says which), with no setting that
changes the answers (a seed, a deadline, a budget). The log doesn't say which game or Rust version a
run saw: run `keep` with the `BALATRO_EXE` and toolchain the run had. When its output differs from
what is kept for the same code and input, it says so and fails. A base too old for today's checks, their test files copied in, counts as
uncommitted: its sides aren't shared. Packs older than KEEP_DAYS are dropped then: they
are copies, no evidence, and 0.8 MB a snapshot (git's history keeps them).

Known limits, no wrong side found among the real packs (the fixtures repo's
`reviews/2026-12-24-b94c926-outside-review-evidence/`): `keep` refuses a run whose input was written in the
second it started, and a shop name two bot saves share though BAV_ONLY ran one. It keeps a snapshot file
overwritten between a killed run and the one that carried it on, and holds a carried-on picks run's Cargo files and
Rust against the last start. A failed replay run's files are kept once a later part passes. `code_key`
leaves out crates/core/tests/common/ and build.rs, though uncommitted edits there are refused. `keep` on
another check's folder, and `get` with no fixtures at all, succeed in silence. Should a wrong side ever turn up, let the checks write
what they read and each output's hash as they run, and `keep` trust that.
"""
import argparse
import hashlib
import io
import json
import lzma
import os
import pathlib
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import checks  # noqa: E402

REPO = pathlib.Path(__file__).resolve().parent.parent
FIXTURES = REPO / "tests/fixtures/private"
KEPT = FIXTURES / "kept"
KEEP_DAYS = 3
CODE = ["crates/core/src", "data/game.json"]  # checks.INPUTS, from the repo's root
CARGO = ["Cargo.lock", "Cargo.toml", "crates/core/Cargo.toml"]
# each kind of output: the checks that write it, and the test file they are in
KINDS = {
    "snapshot": (("snapshot", "replay_fixtures"), "crates/core/tests/replay.rs"),
    "history_picks": (("history_picks",), "crates/core/tests/history_picks.rs"),
    "shop_picks": (("shop_picks",), "crates/core/tests/shop_picks.rs"),
}
# settings that only say where to write or read, or which items to run; any other refuses the run
HARMLESS = {"BAV_SNAPSHOT_DIR", "BAV_PICKS", "BAV_SHOP_PICKS", "BAV_ONLY", "BAV_HOLDS", "BAV_SAMPLE", "BAV_HISTORY",
            "BAV_SHOP_STATES", "BAV_SNAPSHOT_FIRST", "BAV_SOURCE", "BAV_LUAJIT", "BAV_BOT_DIR", "BAV_CLAIMS_DIR"}


def die(text):
    sys.exit(f"kept: {text}")


def git(*args, cwd=None):
    r = subprocess.run(["git", "-C", str(cwd or REPO), *args], capture_output=True)
    return r.stdout if r.returncode == 0 else None


def machine():
    """Where an output was made: the system, the processor's kind, Rust"""
    try:
        rust = subprocess.run(["rustc", "--version"], capture_output=True, text=True, cwd=REPO).stdout.split()
    except OSError:
        rust = []
    if len(rust) < 2:
        die("no rustc here: which Rust the outputs need can't be told")
    return f"{platform.system()}-{platform.machine()}-rust-{rust[1]}".lower()


def same_kind(a, b):
    """Two `machine`s whose outputs stand for each other: any Rust version (docs/design-history.md H96)"""
    return a.partition("-rust-")[0] == b.partition("-rust-")[0]


def made_on(meta):
    """What a pack was made on, and its file, as shown"""
    return f"{meta['commit']} on {meta['cpu']}, {meta['machine']}, {meta['libc']}" + (f", {meta['file']}" if "file" in meta else "")


def which_is_wrong(commit, packs_in):
    return (f"Run those again at {commit} here to tell which is wrong and delete its pack in {packs_in}; "
            "where only the Rust version parts them neither is (docs/decisions.md D12, amended 2026-12-24)")


def game_exe():
    """The Balatro.exe the library reads (crates/core/src/describe.rs `game_exe`), or None"""
    if "BALATRO_EXE" in os.environ:
        p = pathlib.Path(os.environ["BALATRO_EXE"])
        return p if p.is_file() else None
    home = pathlib.Path.home()
    libs = [home / d for d in (".steam/debian-installation", ".steam/steam", ".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam")]
    libs.append(pathlib.Path("C:/Program Files (x86)/Steam"))
    for root in list(libs):
        try:
            text = (root / "steamapps/libraryfolders.vdf").read_text(encoding="utf-8", errors="replace")
        except OSError:
            continue
        for line in text.splitlines():
            parts = [x for x in line.split('"') if x.strip()]
            if len(parts) > 1 and parts[0] == "path":
                libs.append(pathlib.Path(parts[1]))
    return next((p for p in (x / "steamapps/common/Balatro/Balatro.exe" for x in libs) if p.is_file()), None)


def game():
    """The game whose joker texts a snapshot shows: a hash of its exe, or "none" """
    p = game_exe()
    return sha(p.read_bytes()) if p else "none"


def changed(path):
    """When a file last changed: written, or put there with an older time (a copy, a move)"""
    st = pathlib.Path(path).stat()
    return max(st.st_mtime, st.st_ctime)


def sha(data):
    return hashlib.sha256(data).hexdigest()[:16]


def code_key(commit, kind, cwd=None):
    """What `kind`'s answers at `commit` depend on, but for the items: read from git, no checkout"""
    tree = git("ls-tree", "-r", commit, "--", *CODE, *CARGO, KINDS[kind][1], cwd=cwd)
    if not tree:
        die(f"no commit {commit} here (a shallow clone? `git fetch --depth 200 origin main`)")
    return sha(b"\n".join(sorted(tree.splitlines())))


def canonical_state(path):
    """A fixture's state, whatever its note and expectations say"""
    v = json.loads(pathlib.Path(path).read_text(encoding="utf-8"))
    return sha(json.dumps(v["state"], sort_keys=True).encode())


def fixture_files(root=None):
    return {f.stem: f for f in sorted((root or FIXTURES).glob("*.json"))}


def history(bav_history, crate):
    """The history folder a check reads (a relative one from the crate, where cargo runs tests)"""
    data = os.environ.get("XDG_DATA_HOME") or pathlib.Path.home() / ".local/share"
    return pathlib.Path(crate, bav_history) if bav_history else pathlib.Path(data) / "balatro-advisor/history"


def short(path):
    return "/".join(str(path).replace("\\", "/").split("/")[-2:])


def saves(kind, names, root, crate):
    """Each state's file by its short name (`<seed>/<state>.jkr`), found as the check finds it: in the
    history folder `root`, a shop at its listed path first (shop_picks.rs `resolve`). Bot folders
    reuse names: one that stands for two different saves is None, as one not found is"""
    out = {}
    for name in names:
        p = pathlib.Path(crate, name)
        p = p if kind == "shop_picks" and p.exists() else root / short(name)
        p = p if p.is_file() else None
        n = short(name)
        if n in out and p != out[n] and (p is None or out[n] is None or p.read_bytes() != out[n].read_bytes()):
            p = None
        out[n] = p
    return out


def listed(file):
    """The states a file names: a list of paths, or a picks.tsv's rows"""
    lines = pathlib.Path(file).read_text(encoding="utf-8").splitlines()
    return [n for n in (state_of(x.strip()) for x in lines if x.strip() and not x.lstrip().startswith("#")) if n]


def state_of(row):
    """The state a picks row is about: its first field up to the save's name (`HELD` and `BESIDE` after it)"""
    first = row.split("\t", 1)[0]
    i = first.rfind(".jkr")
    return first[:i + 4] if i >= 0 else None


# ---- keep

def settings(run):
    """The run's `BAV_*` settings by name. The log joins them with spaces, so a value's part after
    a space is put back to it"""
    out, last = {}, None
    for word in run["settings"].split(" "):
        if word.startswith("BAV_") and "=" in word:
            last, value = word.split("=", 1)
            out[last] = value
        elif last:
            out[last] += " " + word
    return out


def tree_hash(crate):
    """checks.source_hash of the crate at `crate`"""
    was, checks.CRATE = checks.CRATE, crate
    try:
        return checks.source_hash()
    finally:
        checks.CRATE = was


def why_not(run, kind):
    """Why a logged run can't be kept, or None"""
    root = pathlib.Path(run["crate"]).parent.parent
    if run["end"] != "done":
        return f"it didn't finish ({run['end']})"
    odd = sorted(k for k in settings(run) if k not in HARMLESS)
    if odd:
        return f"{', '.join(odd)} changes the answers"
    if not root.is_dir():
        return f"its tree {root} is gone"
    if tree_hash(run["crate"]) != run["hash"]:
        return f"{root} holds other code now than it ran on"
    paths = [*CODE, *CARGO, KINDS[kind][1], "crates/core/tests/common", "crates/core/build.rs"]
    if git("status", "--porcelain", "--", *paths, cwd=root) != b"":
        return f"{root} has uncommitted changes in what it ran on: commit first"
    return written_since(run, kind)


def written_since(run, kind):
    """What a run ran on that was written after it started, or None: asked of each run of a folder"""
    root = pathlib.Path(run["crate"]).parent.parent
    late = [s for s in [*run["sources"], *CARGO] if (root / s).exists() and changed(root / s) > run["when"]]
    if late:
        return f"{late[0]} was written after it started, so what it ran on can't be told: run it again"
    for p in (game_exe() if kind == "snapshot" else None, rustc()):
        if p and changed(p) > run["when"]:
            return f"{p} is newer than the run"
    return None


def rustc():
    """The Rust compiler's own file (rustup's `rustc` is a stand-in that never changes), or None"""
    try:
        r = subprocess.run(["rustc", "--print", "sysroot"], capture_output=True, text=True, cwd=REPO)
    except OSError:
        return None
    files = [pathlib.Path(r.stdout.strip(), "bin", n) for n in ("rustc", "rustc.exe")]
    return next((f for f in files if f.is_file()), None)


def began(runs):
    """When the last run's first item was made: its start, or that of the killed run whose items it
    carried on (stamp.rs `Partial`), which may be several back. None when that isn't in the log"""
    for r in reversed(runs):
        if not r["resumed"]:
            return r["when"]
    return None


def keep(folder):
    folder = pathlib.Path(folder).resolve()
    log = pathlib.Path(checks.temp_dir()) / "balatro-advisor-checks.tsv"
    runs = [r for r in checks.read_log(str(log)) if r["out"] and checks.same_dir(r["out"], str(folder))]
    if not runs:
        die(f"{folder}: no run logged into it on this machine")
    for kind, (names, _) in KINDS.items():
        mine = [r for r in runs if r["check"] in names]
        if mine:
            keep_kind(folder, kind, mine)


def keep_kind(folder, kind, runs):
    # one code: the last run's. A part run on other code before it leaves its files out, below
    last = runs[-1]
    why = why_not(last, kind)
    if why:
        die(f"{folder} {kind}: not kept: {why}")
    if last["ended"] < time.time() - KEEP_DAYS * 86400:
        die(f"{folder} {kind}: not kept: over {KEEP_DAYS} days old")
    root = pathlib.Path(last["crate"]).parent.parent
    commit = git("rev-parse", "HEAD", cwd=root).decode().strip()
    items, left = {}, []  # name -> (input's hash, output); names not kept
    if kind == "snapshot":
        items, left = snapshot_items(folder, runs, root)
    else:
        # picks.tsv is written whole as a run ends: the last run's
        f = folder / "picks.tsv"
        if not f.is_file() or not last["when"] <= f.stat().st_mtime <= last["ended"] + 2:
            die(f"{f} isn't the last run's")
        rows = {}
        for line in f.read_text(encoding="utf-8").splitlines():
            if state_of(line) and "\tload error" not in line and "\tnot found on this machine" not in line:
                rows.setdefault(state_of(line), {})[line + "\n"] = None  # (a state listed twice: once)
        since = began(runs)
        if since is None:
            die(f"{folder} {kind}: not kept: it carried on a run this log doesn't hold")
        # the files the run read, from its own settings
        env = settings(last)
        names = list(rows)
        if kind == "shop_picks":
            names = pathlib.Path(last["crate"], env["BAV_SHOP_STATES"]) if env.get("BAV_SHOP_STATES") else root / "tests/fixtures/private/shop_judge_states.txt"
            if not names.is_file() or changed(names) > since:
                die(f"{folder} {kind}: not kept: its list of states {names} is gone or newer than the run")
            names = listed(names)
        files = saves(kind, names, history(env.get("BAV_HISTORY"), last["crate"]), last["crate"])
        for name, lines in rows.items():
            p = files.get(name)
            if p is None or changed(p) > since:
                left.append(name)
            else:
                items[name] = (sha(p.read_bytes()), "".join(lines))
    if left:
        print(f"{kind}: left out (what they read or wrote is gone, was written since, is one of two by that name, or the run was on other code or another game): {', '.join(sorted(left))}")
    if not items:
        die(f"{folder} {kind}: nothing in it to keep")
    key = code_key(commit, kind, cwd=root)
    meta = dict(kind=kind, key=key, machine=machine(), game=game() if kind == "snapshot" else None, commit=commit[:10], when=int(last["ended"]), libc=" ".join(platform.libc_ver()),
                cpu=cpu(), settings={k: v for k, v in settings(last).items() if k in ("BAV_ONLY", "BAV_HOLDS", "BAV_SAMPLE")},
                items={n: h for n, (h, _) in sorted(items.items())})
    out = KEPT / f"{kind}-{key}"
    # already there, from this machine or another: only what is new is added
    have, differ = set(), []
    for m, read in packs(kind, key):
        if same_kind(m["machine"], meta["machine"]) and m["game"] == meta["game"]:
            same = [n for n, h in m["items"].items() if meta["items"].get(n) == h]
            have.update(same)
            theirs = read() if same else {}
            differ += [f"{n} (kept from {made_on(m)})" for n in same if theirs[n] != items[n][1]]
    if differ:
        die(f"{folder} {kind}: NOT THE SAME as what is kept for this code and input: {', '.join(sorted(differ))}. Here: {made_on(meta)}. Nothing kept. "
            + which_is_wrong(commit[:10], out))
    new = {n: v for n, v in items.items() if n not in have}
    if not new:
        print(f"{kind} at {commit[:10]}: all {len(items)} kept already")
        return
    meta["items"] = {n: h for n, h in meta["items"].items() if n in new}
    out.mkdir(parents=True, exist_ok=True)
    data = pack(meta, {n: o for n, (_, o) in new.items()})
    f = out / f"{sha(data)}.tar.xz"
    f.write_bytes(data)
    print(f"{kind} at {commit[:10]}: {len(new)} kept ({len(data) / 1024:.0f} KB) in {f.relative_to(FIXTURES)}")
    drop_old()


def snapshot_items(folder, runs, root):
    """Each fixture's file, when the last run that wrote it is as good as the folder's last one: the
    same code in the same tree, no odd setting, and nothing it read or wrote changed since"""
    last, wrote = runs[-1], {}
    for i, r in enumerate(runs):
        # a killed run wrote its files before the folder's next run began
        until = (r["ended"] or min((q["when"] for q in runs[i + 1:]), default=0)) + 2
        for name in r["items"]:
            wrote[name] = r, until
    has_game = game() != "none"
    items, left, fixtures = {}, [], fixture_files(root / "tests/fixtures/private")
    for name, (r, until) in wrote.items():
        f, fixture = folder / f"{name}.json", fixtures.get(name)
        ok = r["hash"] == last["hash"] and r["crate"] == last["crate"] and not set(settings(r)) - HARMLESS and not written_since(r, "snapshot") \
            and f.is_file() and r["when"] <= f.stat().st_mtime <= until and fixture is not None and changed(fixture) <= r["when"]
        text = f.read_text(encoding="utf-8") if ok else ""
        ok = ok and whole(text)
        # (joker texts filled in: the run saw a game, whatever this shell sees)
        if not ok or bool(re.search(r'"desc": "[^"]', text)) != has_game:
            left.append(name)
            continue
        items[name] = (canonical_state(fixture), text)
    return items, left


def whole(text):
    """A run that died, or a full disk, can leave a file cut short"""
    try:
        json.loads(text)
    except ValueError:
        return False
    return True


def cpu():
    try:
        lines = pathlib.Path("/proc/cpuinfo").read_text().splitlines()
    except OSError:
        lines = []
    return next((x.split(":", 1)[1].strip() for x in lines if x.startswith("model name")), platform.processor())


def pack(meta, outputs):
    """One tar.xz of `meta.json` and each output by its place in `meta`'s items, the same bytes for the same content"""
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w") as t:
        files = [("meta.json", json.dumps(meta, indent=1, sort_keys=True))] + [(str(i), outputs[n]) for i, n in enumerate(sorted(outputs))]
        for name, text in files:
            data = text.encode()
            info = tarfile.TarInfo(name)
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))
    return lzma.compress(buf.getvalue(), preset=9)


def packs(kind, key):
    """(meta, read) of every pack kept for this kind and code: `read()` gives its outputs by name"""
    for f in sorted((KEPT / f"{kind}-{key}").glob("*.tar.xz")):
        with tarfile.open(f) as t:
            meta = json.loads(t.extractfile("meta.json").read()) | dict(file=f.name)

        def read(f=f, meta=meta):
            with tarfile.open(f) as t:
                return {n: t.extractfile(str(i)).read().decode() for i, n in enumerate(sorted(meta["items"]))}
        yield meta, read


def all_packs():
    for d in sorted(KEPT.glob("*-*")):
        kind, _, key = d.name.rpartition("-")
        if kind in KINDS:
            for meta, _ in packs(kind, key):
                yield d, meta


def drop_old():
    newest = {}
    for d, meta in all_packs():
        newest[d] = max(newest.get(d, 0), meta["when"])
    for d, when in newest.items():
        if when < time.time() - KEEP_DAYS * 86400:
            shutil.rmtree(d)
            print(f"dropped {d.name}, over {KEEP_DAYS} days old")


# ---- get

def get(commit, kind, folder, wanted_file):
    folder = pathlib.Path(folder)
    if folder.exists() and any(folder.iterdir()):
        die(f"{folder} isn't empty: another run's files could pass for these")
    if kind == "snapshot":
        only = [x.strip() for x in os.environ.get("BAV_ONLY", "").split(",") if x.strip()]
        unknown = [o for o in only if not any(o in n for n in fixture_files())]
        if unknown:
            die(f"BAV_ONLY: {', '.join(unknown)} is in no fixture's name: mistyped?")
        wanted = {n: canonical_state(f) for n, f in fixture_files().items() if not only or any(o in n for o in only)}
    else:
        # without --for: the default list of shops; for the history, whose sample only the check knows, all there is
        if kind == "shop_picks":
            wanted_file = wanted_file or FIXTURES / "shop_judge_states.txt"
        names = listed(wanted_file) if wanted_file else sorted({n for m, _ in packs(kind, code_key(commit, kind)) for n in m["items"]})
        crate = REPO / "crates/core"
        wanted = {n: sha(p.read_bytes()) if p else None for n, p in saves(kind, names, history(os.environ.get("BAV_HISTORY"), crate), crate).items()}
    if not wanted and wanted_file:
        die(f"{wanted_file} names no states")
    key = code_key(commit, kind)
    found, sources, reasons, givers, differ = {}, [], {}, {}, set()
    ours = dict(machine=machine(), game=game() if kind == "snapshot" else None)
    for meta, read in packs(kind, key):
        other = "machine" if not same_kind(meta["machine"], ours["machine"]) else "game" if meta["game"] != ours["game"] else None
        if other:
            reasons.setdefault(f"kept for another {other} ({meta[other]}, here {ours[other]})", set()).update(n for n in meta["items"] if n in wanted)
            continue
        hit = [n for n, h in meta["items"].items() if n in wanted and wanted[n] == h]
        reasons.setdefault("its state isn't the same here", set()).update(n for n, h in meta["items"].items() if n in wanted and wanted[n] not in (h, None))
        if hit:
            out = read()
            for n in hit:
                givers.setdefault(n, []).append(made_on(meta))
                if found.setdefault(n, out[n]) != out[n]:
                    differ.add(n)
            sources.append(f"{len(hit)} from {made_on(meta)}, {time.strftime('%Y-%m-%d %H:%M', time.gmtime(meta['when']))} UTC")
    for n in differ:
        del found[n]
    missing = [n for n in wanted if n not in found]
    if found:
        folder.mkdir(parents=True, exist_ok=True)
        if kind == "snapshot":
            for n, text in found.items():
                (folder / f"{n}.json").write_text(text, encoding="utf-8", newline="")
        else:
            (folder / "picks.tsv").write_text("".join(found[n] for n in wanted if n in found), encoding="utf-8", newline="")
    print(f"{kind} at {commit}: {len(found)} of {len(wanted)} kept" + (f" -> {folder}" if found else ""))
    # (the key is the base's own test file: what this checkout's would have written can differ, H137)
    test = KINDS[kind][1]
    other_check = kind == "shop_picks" and (git("show", f"{commit}:{test}") or b"").split() != (REPO / test).read_bytes().split()
    if found and other_check:
        print(f"  WARNING: made by {commit}'s {test}, not this checkout's: compared with picks made here, it can show moves that aren't. Unless the two differ in comments only, run this side with this checkout's file copied in")
    for s in sources:
        print(f"  {s}")
    for n in sorted(differ):
        print(f"  NOT GIVEN, kept twice and not the same: {n} (from {'; from '.join(givers[n])})")
    if differ:
        print(f"  {which_is_wrong(commit, KEPT / f'{kind}-{key}')}")
    if kind != "snapshot":
        gone = [n for n in wanted if wanted[n] is None]
        missing = [n for n in missing if n not in gone]
        if gone:
            print(f"  no save here by that name, or two: {', '.join(gone)}")
    if missing or not found:
        for why, names in reasons.items():
            names -= set(found)
            if names:
                print(f"  {why}: {', '.join(sorted(names))}")
        if not found:
            how = f"with this checkout's {test} copied in: {commit}'s own can write other rows, and so show moves that aren't (`keep` won't take that run)" if other_check else "then `tools/kept.py keep` it"
            print(f"  {'none of what is kept for this code can be given here' if any(packs(kind, key)) else 'nothing kept for this code'} ({key}); `git -C tests/fixtures/private pull` first? Run the whole before side in a worktree of {commit}, {how}")
        elif kind == "snapshot":
            print(f"  still to run at {commit}, into the same folder:\n  BAV_ONLY={','.join(missing)}")
            longer = [n for n in found if any(m in n for m in missing)]
            if longer:
                print(f"  (that also runs {', '.join(longer)} again: their names hold one of these)")
        else:
            of = "BAV_SAMPLE=0" if kind == "history_picks" else "BAV_SHOP_STATES=<your list, unless it's the default one>"
            print(f"  still to run at {commit}, into another folder (a run replaces picks.tsv), its rows then added:\n  {of} BAV_ONLY={','.join(missing)}")
    if kind == "history_picks" and not wanted_file:
        print("  that is only what is kept, not a full side: --for <your after side's picks.tsv> names the states missing")
        return 1
    return 0 if len(found) == len(wanted) else 1


def show():
    rows = {}
    for d, meta in all_packs():
        r = rows.setdefault(d.name, dict(kind=meta["kind"], commits=set(), items=set(), when=0, size=0))
        r["commits"].add(meta["commit"])
        r["items"] |= set(meta["items"])
        r["when"] = max(r["when"], meta["when"])
        r["size"] = sum(f.stat().st_size for f in d.iterdir())
    if not rows:
        print("nothing kept")
    for r in sorted(rows.values(), key=lambda r: -r["when"]):
        print(f"{time.strftime('%Y-%m-%d %H:%M', time.gmtime(r['when']))} UTC  {r['kind']:<14} {len(r['items']):>4} items {r['size'] / 1024:>6.0f} KB  {', '.join(sorted(r['commits']))}")
    return 0


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="do", required=True)
    sub.add_parser("list")
    k = sub.add_parser("keep")
    k.add_argument("folders", nargs="+")
    g = sub.add_parser("get")
    g.add_argument("commit")
    g.add_argument("kind", choices=KINDS)
    g.add_argument("folder")
    g.add_argument("--for", dest="wanted")
    a = ap.parse_args()
    if not FIXTURES.is_dir():
        die(f"no fixtures at {FIXTURES}")
    if a.do == "list":
        return show()
    if a.do == "keep":
        for f in a.folders:
            keep(f)
        return 0
    return get(a.commit, a.kind, a.folder, a.wanted)


if __name__ == "__main__":
    sys.exit(main())
