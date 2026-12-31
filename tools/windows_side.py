#!/usr/bin/env python3
"""What a batch run from a WSL takes from its Windows side, so the WSL's own copies can't go stale unnoticed.

A laptop with both has two of everything, and only Windows' is kept current (Syncthing, Steam). `native/windows-side`
in the WSL's data folder names that side's home (`/mnt/c/Users/<name>`); a machine without the file has one side and
nothing here happens. `tools/bench_split.py` calls it as a new batch starts, before anything is built or packed:

- `tools`: this checkout, brought to origin/main (the driver is a program of it);
- `refresh`: the bot's mods copied anew when they differ, and the bot profile's unlocks (`meta.jkr`); the main PC's runs
  (`bot-windows`, read where they lie: the machine check's saved moments and the seeds' lengths come from old batches).

What it can't take stops the batch with the reason. The game file needs nothing: BALATRO_EXE is Steam's own. LÖVE and
`liblovely.so` are the WSL's alone, with no other side to follow. The bot profile's statistics are its own too.
A batch keeps the mods it began with: `mods_print` goes into its state, and a later pack must match it."""
import hashlib
import os
import pathlib
import shutil
import subprocess
import sys

MARK = "windows-side"


def side(native):
    """The Windows home this machine's copies follow, None where there is none."""
    mark = pathlib.Path(native) / MARK
    return pathlib.Path(mark.read_text(encoding="utf-8").strip()) if mark.is_file() else None


def stop(why):
    sys.exit(f"THE WINDOWS SIDE: {why}. Nothing was packed; the same command starts the batch once that is put right")


def mod_files(mods):
    """{path: hash} of the mods themselves: without Lovely's own logs and dumps and Syncthing's marks, all at the top."""
    mods = pathlib.Path(mods).resolve()
    return {str(p.relative_to(mods)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(mods.rglob("*"))
            if p.is_file() and (top := p.relative_to(mods).parts[0]) != "lovely" and not top.startswith(".")}


def mods_print(mods):
    return hashlib.sha256(repr(sorted(mod_files(mods).items())).encode()).hexdigest()[:16]


def refresh_mods(native, home, say):
    src, dst = home / "AppData/Roaming/Balatro/BotMods", pathlib.Path(native) / "BotMods"
    theirs = mod_files(src) if src.is_dir() else {}
    if half := [f for f in theirs if ".syncthing." in f or "~syncthing~" in f or ".sync-conflict-" in f]:
        stop(f"Syncthing is in the middle of {src} or left a conflict there ({half[0]})")
    # without its patches Steamodded doesn't load; a backup that leaves out every folder named lovely has done that twice
    for need in ("Balatrobot/", "Steamodded/lovely/"):
        if not any(f.startswith(need) for f in theirs):
            stop(f"no {need} in {src}, so the bot's game couldn't run on it")
    ours = mod_files(dst) if dst.is_dir() else {}
    if ours == theirs:
        return say(f"the bot's mods are the same as Windows' ({len(theirs)} files)")
    new, old = dst.with_name("BotMods.new"), dst.with_name("BotMods.old")
    for left in (new, old):
        shutil.rmtree(left, ignore_errors=True)
    for f in theirs:
        (new / f).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(src / f, new / f)
    if mod_files(new) != theirs:
        shutil.rmtree(new)
        stop(f"{src} changed or couldn't be read whole while it was copied")
    if (dst / "lovely").is_dir():
        shutil.copytree(dst / "lovely", new / "lovely")  # Lovely's logs of the games here
    if dst.exists():
        dst.rename(old)
    new.rename(dst)
    shutil.rmtree(old, ignore_errors=True)
    changed = sorted(f for f in ours.keys() | theirs.keys() if ours.get(f) != theirs.get(f))
    say(f"the bot's mods taken anew from Windows: {len(changed)} files differed ({', '.join(changed[:3])}{', ...' if len(changed) > 3 else ''})")


def refresh_profile(save, home, say, profile="3"):
    src, dst = home / "AppData/Roaming/Balatro" / profile / "meta.jkr", pathlib.Path(save) / profile / "meta.jkr"
    if not src.is_file():
        stop(f"no {src} (the bot's unlocks, by Steam Cloud)")
    if not dst.is_file() or src.read_bytes() != dst.read_bytes():
        tmp = dst.with_name("meta.jkr.new")
        shutil.copyfile(src, tmp)
        tmp.replace(dst)
        say("the bot profile's unlocks taken anew from Windows")


def link_runs(data, home):
    """The main PC's runs as Windows gets them, one more `bot-*/` folder here: a link, so never older than Windows'."""
    src, link = home / ".local/share/balatro-advisor-main-pc/bot", pathlib.Path(data) / "bot-windows"
    if not (src / "runs.jsonl").is_file():
        stop(f"no {src}/runs.jsonl (the main PC's runs, by Syncthing)")
    if link.is_symlink() and pathlib.Path(os.readlink(link)) != src:
        link.unlink()
    if not link.is_symlink():
        if link.exists():
            stop(f"{link} is a folder of its own, where the link to {src} belongs")
        link.symlink_to(src)


def refresh(data, native, save, say):
    """Everything a new batch takes from the Windows side; nothing where there is none."""
    if home := side(native):
        try:
            if not home.is_dir():
                stop(f"{home}, named in {pathlib.Path(native) / MARK}, isn't there")
            refresh_mods(native, home, say)
            refresh_profile(save, home, say)
            link_runs(data, home)
        except OSError as e:
            stop(f"{type(e).__name__}: {e}")


def tools(repo, native, argv):
    """This checkout brought to origin/main, and the program started again in its new version when that changed it."""
    if not side(native):
        return
    git = lambda *a: subprocess.run(["git", "-C", str(repo), *a], capture_output=True, text=True)
    if git("merge-base", "--is-ancestor", "origin/main", "HEAD").returncode == 0:
        return
    if (r := git("merge", "-q", "--ff-only", "origin/main")).returncode:
        stop(f"{repo} is behind origin/main and can't be brought up to it: {(r.stderr.strip().splitlines() or ['?'])[0]}")
    print(f"{repo} brought to origin/main, starting again with its tools", flush=True)
    os.execv(sys.executable, [sys.executable, "-u", *argv])
