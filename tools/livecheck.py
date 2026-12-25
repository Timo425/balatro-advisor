#!/usr/bin/env python3
"""The bot's live check: loads a saved shop or blind select into the real game and lets the bot
(tools/botrun.py) act on it, every call to the game and what it changed written down. A change to
how the bot carries something out is seen working in minutes, on the very spot it's for, which a
natural run may never reach.

    tools/livecheck.py ~/.local/share/balatro-advisor/bot/shops/BAVANG08-12/a3-r6-017-shop.jkr
    tools/livecheck.py --blinds 2 <shop.jkr>                 # and plays on through two blinds
    tools/livecheck.py --add c_death <shop.jkr> <other.jkr>  # each with Death added to its consumables

When: after `tools/botcheck.py` (what the bot would now choose, without the game), for a change that
needs the game's answer: a buy, a sale, a use, cards selected. Find a state with
`tools/find_saves.py`, or take one botcheck lists.

What it shows: that the action works in the game, on that state. Not what it does to the win rate, and
no benchmark evidence: the runs are set up, so nothing is written to `runs.jsonl`, and
`check.json` says `saved-state setup`. The advice is asked anew (the installed `balatro-advisor`), so it
can differ from what the save's run did. A state loaded again plays the same from there, as far as the
game's own random numbers were saved with it.

It plays the native game (botrun's `--game native`, no window) on the bot's Profile 3, and one at a time:
it stops if another bot runs or a game answers on BalatroBot's port, and botrun won't start beside it. Profile 3 is copied first and put back
afterwards, also after an error or Ctrl-C. Output goes to a folder of its own (`--out`, by default a new
one under ~/.local/share/balatro-advisor/livecheck/): `check.json`, the kept moments under `shops/`
(tools/botcheck.py reads them) and, while it runs, the profile's copy. `--botrun` runs another
checkout's botrun.py, for the same state before a change (from 7c426a9 on: this tool can't run
older ones).

Exit status: 0 when every state was played as far as asked, 1 when one wasn't (an error, the time limit,
a game over). Whether the bot did the right thing there, a call the game refused included, is for you to
read."""
import argparse
import importlib.util
import json
import os
import pathlib
import re
import shutil
import signal
import sys
import time
import types
import zlib

REPO = pathlib.Path(__file__).resolve().parent.parent
DATA = pathlib.Path.home() / ".local/share/balatro-advisor"
SCREENS = {5: "SHOP", 7: "BLIND_SELECT"}  # globals.lua G.STATES: the screens a saved game loads back into here


def load_botrun(path, out):
    """botrun as a module, playing natively and writing to `out` (it reads both as it's imported)."""
    os.environ.update(BAV_GAME="native", BAV_BOT_DIR=str(out))
    spec = importlib.util.spec_from_file_location("botrun_live", path)
    bot = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(bot)
    if bot.GAME != "native" or bot.OUT != out or not hasattr(bot, "other_bots"):
        sys.exit(f"{path} is a botrun from before 7c426a9: this tool can't run it")
    return bot


def screen_of(path):
    """The screen a save was made on, None when it isn't one this check starts from (an open pack isn't:
    the game can't load one)."""
    try:
        raw = zlib.decompress(path.read_bytes(), -15).decode()
    except (OSError, zlib.error, UnicodeDecodeError) as e:
        sys.exit(f"{path}: not a readable save ({e})")
    m = re.search(r'\["STATE"\]=(\d+)', raw)
    return SCREENS.get(int(m.group(1))) if m else None


def refuse_if_busy(bot):
    """Stops when another bot plays: one game holds the port and Profile 3 at a time."""
    if others := bot.other_bots("botrun.py", "livecheck.py"):  # (a series between two runs has no game up)
        sys.exit(f"a bot is running already (pid {others[0][0]}: {others[0][1][:120]}): wait for it")
    if bot.game_pids():
        sys.exit("the bot's native game is running (another chat's check or series?): wait for it")
    try:
        bot.rpc("health")
    except Exception:
        return
    sys.exit("a game answers on BalatroBot's port already: wait for it, or close it")


def no_more_stops():
    """From here on a second Ctrl-C or stop waits: the game is closed for good, then the profile put back."""
    for sig in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP):
        signal.signal(sig, signal.SIG_IGN)


class Profile:
    """The bot's Profile 3 and settings.jkr, copied before the game starts and put back after."""

    def __init__(self, bot, out):
        self.dir, self.copy = bot.APPDATA, out / "profile-before"
        self.parts = [str(bot.BOT_PROFILE), "settings.jkr"]
        self.new, self.played = (self.dir / f"{self.parts[0]}-livecheck-{x}" for x in ("new", "played"))
        for left in (self.new, self.played):
            if left.exists():
                sys.exit(f"{left} is left from a check whose Profile 3 wasn't put back: see that {self.dir / self.parts[0]} "
                         "is right (that check's profile-before/ has its copy), then remove it")

    def save(self):
        self.copy.mkdir()
        shutil.copytree(self.dir / self.parts[0], self.copy / self.parts[0])
        shutil.copy2(self.dir / self.parts[1], self.copy / self.parts[1])

    def restore(self):
        """The copy put in place whole before what the check played is let go."""
        no_more_stops()
        folder, new, played = self.dir / self.parts[0], self.new, self.played
        try:
            shutil.copytree(self.copy / self.parts[0], new)
            folder.rename(played)  # (beside it, not in the output folder: that can be on another disk)
            new.rename(folder)
            shutil.copy2(self.copy / self.parts[1], self.dir / self.parts[1])
        except OSError as e:
            sys.exit(f"Profile 3 NOT put back ({e}): copy {self.copy}'s {self.parts[0]}/ and {self.parts[1]} into {self.dir} by hand, and remove {new.name} and {played.name} there")
        shutil.rmtree(played)
        shutil.rmtree(self.copy)
        print("  (Profile 3 put back as it was)")


def brief(bot, gs):
    names = lambda area: [c.get("key") for c in bot.cards(gs, area)]
    return {"state": gs.get("state"), "ante": gs.get("ante_num"), "round": gs.get("round_num"), "money": gs.get("money"),
            "chips": (gs.get("round") or {}).get("chips"),
            "jokers": names("jokers"), "consumables": names("consumables"), "pack": names("pack"),
            "hand": [bot.card_label(c) for c in bot.cards(gs, "hand")]}


def traced(bot, calls):
    """botrun's `rpc`, each call that acts on the game kept in `calls` with the board before and after,
    and printed as it's made."""
    real = bot.rpc

    def rpc(method, **params):
        if method in ("gamestate", "save", "health"):
            return real(method, **params)
        call = {"call": method, "params": params, "before": brief(bot, real("gamestate"))}
        calls.append(call)
        try:
            r = real(method, **params)
        except bot.RpcError as e:
            call["refused"] = str(e)
            print(f"  {say(call)}")
            raise
        call["after"] = brief(bot, real("gamestate"))
        print(f"  {say(call)}")
        return r
    bot.rpc = rpc
    return real


def say(call):
    """One line a call: what was asked, on which cards in hand, and what it changed."""
    a, b, asked = call["before"], call.get("after"), dict(call["params"])
    on = asked.pop("cards", None) or asked.pop("targets", None) or []
    what = call["call"] + "".join(f" {k} {v}" for k, v in asked.items()) + (f"{' ' if call['call'] in ('play', 'discard') else ' on '}{' '.join(a['hand'][i] for i in on if i < len(a['hand']))}" if on else "")
    if b is None:
        return f"{what}: REFUSED, {call.get('refused', 'no answer')}"
    diff = [f"{k} {a[k]} -> {b[k]}" for k in ("state", "money", "chips", "jokers", "consumables") if a[k] != b[k]]
    if call["call"] in ("use", "rearrange") and a["hand"] != b["hand"]:
        diff.append(f"hand {' '.join(a['hand'])} -> {' '.join(b['hand'])}")
    return f"{what}: {'; '.join(diff) or 'nothing changed on the board'}"


def check(bot, real, calls, path, args):
    """Loads one state and lets the bot act: on the screen it loads, then on through `--blinds` blinds
    and the shops between them, to the door of the shop after the last. Returns the record."""
    for x in (calls, bot.NOT_FOLLOWED, bot.FOR_BLIND, bot.NAMED_LOGGED):
        x.clear()
    name, k = f"{path.parent.name}-{path.stem}", 1
    bot.KEEP_DIR = bot.OUT / "shops" / name
    while bot.KEEP_DIR.exists():
        k += 1
        bot.KEEP_DIR = bot.OUT / "shops" / f"{name}-{k}"
    bot.KEEP_DIR.mkdir(parents=True)
    log, skips, t0 = [], [], time.monotonic()
    rec = {"evidence": "saved-state setup", "source": str(path), "added": args.add, "blinds": args.blinds, "log": log, "kept": str(bot.KEEP_DIR)}
    try:
        real("load", path=str(path))
        for key in args.add:
            real("add", key=key)
        time.sleep(1)
        rec["start"] = brief(bot, bot.settled())
        # (a blind select loaded is itself the way into the first blind)
        won, acted, step = 0, False, types.SimpleNamespace(sims=args.sims, never_skip=False)
        while True:
            if time.monotonic() - t0 > args.minutes * 60:
                raise TimeoutError(f"stopped after {args.minutes:g} minutes")
            st = real("gamestate")["state"]
            if st == "GAME_OVER":
                rec["ended"] = "game over"
                break
            if st in ("SHOP", "BLIND_SELECT") and acted and won >= args.blinds:
                rec["ended"] = f"played as asked, now at the {'next shop' if st == 'SHOP' else 'blind select'}"
                break
            if st == "SHOP":
                bot.shop(args.sims, log)
                acted = True
            elif st == "BLIND_SELECT":
                bot.settled()
                if real("gamestate")["state"] == "BLIND_SELECT":  # (else a tag's pack opened first)
                    bot.blind_select(step, log, skips)
                    acted = True
            elif st == "SMODS_BOOSTER_OPENED":
                bot.open_pack(args.sims, log)
            elif st == "SELECTING_HAND":
                if won >= args.blinds:
                    rec["ended"] = "in the blind the bot chose"
                    break
                bot.play_hand(args.sims, log)
            elif st == "ROUND_EVAL":
                won += 1
                bot.cash_out(log)
            else:
                time.sleep(0.5)
    except Exception as e:  # one state's failure leaves the next ones to run
        rec["error"] = f"{type(e).__name__}: {e}"
    try:
        rec["end"] = brief(bot, real("gamestate"))
    except Exception as e:
        rec.setdefault("error", f"the game stopped answering: {e}")
    return {**rec, "skips": skips, "seconds": round(time.monotonic() - t0), "not_followed": list(bot.NOT_FOLLOWED), "calls": list(calls)}


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("states", nargs="+", type=pathlib.Path, metavar="STATE.jkr", help="saved shops or blind selects, checked one after another in one game")
    p.add_argument("--blinds", type=int, default=0, metavar="N", help="play on through N blinds, to the door of the shop after the last (default 0: the loaded screen only)")
    p.add_argument("--add", action="append", default=[], metavar="KEY", help="put this card in first (BalatroBot's `add`, in a shop: c_death, j_blueprint); may be repeated")
    p.add_argument("--sims", type=int, default=100, help="the advice's round simulations (default 100, the bot's)")
    p.add_argument("--minutes", type=float, default=20, help="stop a state after this long (default 20)")
    p.add_argument("--out", type=pathlib.Path, help="a new folder for the output")
    p.add_argument("--botrun", type=pathlib.Path, default=REPO / "tools/botrun.py", help="another checkout's botrun.py")
    args = p.parse_args()
    sys.stdout.reconfigure(line_buffering=True)  # (each action shows as it's made, in a log file too)
    args.states = [s.expanduser().resolve() for s in args.states]
    for s in args.states:
        if screen_of(s) is None:
            p.error(f"{s}: not saved in a shop or at a blind select")
        if args.add and screen_of(s) != "SHOP":
            p.error(f"{s}: --add needs a shop (BalatroBot's add.lua)")
    out = (args.out or DATA / "livecheck" / time.strftime("%Y-%m-%d-%H%M%S")).expanduser().resolve()
    if out.exists():
        p.error(f"{out} exists: --out makes a new folder")
    # looked up before anything is made: importing botrun and asking the port change nothing
    bot = load_botrun(args.botrun.expanduser().resolve(), out)
    refuse_if_busy(bot)
    bot.check_native_luajit()
    if hasattr(bot, "check_advisor"):  # (not in a `--botrun` from before 2026-12-25)
        bot.check_advisor()
    profile = Profile(bot, out)
    out.mkdir(parents=True)
    for sig in (signal.SIGTERM, signal.SIGHUP):  # (so the profile is put back; SIGHUP: the terminal closed)
        signal.signal(sig, lambda *_: sys.exit("stopped"))
    calls, done = [], []
    real = traced(bot, calls)
    launch, launched = bot.launch_game, []
    bot.launch_game = lambda: (launched.append(True), launch())
    profile.save()
    try:
        try:
            was = bot.start_game()
        except BaseException:  # stopped or failed while starting: its own game isn't left on the profile
            no_more_stops()
            if launched:
                bot.close_game()
            raise
        try:
            for path in args.states:
                print(f"\n{path.parent.name}/{path.stem}" + (f" with {', '.join(args.add)} added" if args.add else ""))
                rec = check(bot, real, calls, path, args)
                done.append(rec)
                (out / "check.json").write_text(json.dumps(done, indent=1, ensure_ascii=False))
                print(f"  {rec.get('error') or rec.get('ended')} · {rec['seconds']} s · not followed: {'; '.join(rec['not_followed']) or 'nothing'}")
        finally:
            no_more_stops()
            bot.stop_game(was)
    finally:
        profile.restore()
    print(f"written to {out / 'check.json'}")
    sys.exit(any("error" in r or r["ended"] == "game over" for r in done))


if __name__ == "__main__":
    main()
