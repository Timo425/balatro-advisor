#!/usr/bin/env python3
"""Plays Balatro runs through BalatroBot with the advisor making every choice, and logs
how far each run got. For strategy experiments on Profile 3. The game runs in one of three ways,
`--game` (or BAV_GAME; by default the machine's usual one, as listed):
- `steam` (Linux with Steam, the main PC): the game through Steam and Proton, its window minimized
  (`BALATROBOT_MINIMIZED=0` shows it). Start it with balatro-agent's tools/bot.sh first; botrun
  restarts it between runs through Steam.
- `native` (Linux without Steam, the WSL laptop; on the main PC asked for by name): no Steam, no
  Proton and no window. botrun starts the game itself and closes it when done: LÖVE's official
  build runs BALATRO_EXE with Lovely's liblovely.so and the mods in ~/.local/share/balatro-advisor/
  native/, saving to LÖVE's own folder (~/.local/share/love/). Plays the same seed as `steam` does
  (the game's LuaJIT, 2.0.5, below), so its runs pair with Steam's. On the main PC it can run while
  another Proton game (WoW) is up, and it never touches the owner's own game (vault
  Arvutimängud/Balatro/advisor-second-machine.md §9 sets it up, "On the main PC" there).
- `windows` (the Windows laptop): botrun starts the installed game itself on Profile 3 with
  %APPDATA%\\Balatro\\BotMods, Lovely's version.dll beside it, and closes it and gives back the
  profile when done.
Runs go to ~/.local/share/balatro-advisor/bot/ on the main PC; another
machine sets BAV_BOT_DIR to its own bot-<machine>/, a send-only Syncthing folder to the main PC
(its data folder's bot/ is the main PC's, copied in, and would overwrite its runs.jsonl).

    tools/botrun.py --runs 5 --stake WHITE
    tools/botrun.py --seeds BAV00001,BAV00002 --stake GOLD   # paired: the same seeds before and after

The advisor's simulations are seeded (`analyze --seed`, 42), so the same code on the same game
seed plays the same run. `--advisor-seed 43` is a placebo: a change that does nothing but flips
the picks noise decides, so its paired difference is the noise a real change is judged against.
Its analyses pass `--bot` (since 2026-12-25; logged as `bot_mode`): the advisor leaves out what
nothing here reads, the outlook or the shop behind an open pack (docs/design.md, "For the bot"),
so a field read here for the first time must be let back in there (`advise::Options::bot`, and
`kept` in crates/core/tests/bot_mode.rs, which checks the rest is the same). An agent's run doesn't:
it shows the agent the outlook.

Strategy "advisor": play the advisor's best play; in the shop take the advisor's top
option it can act on while it's worth it (clear of keeping the money by more than the
ranking's noise: the advisor's `beats_keep` on each option), else leave. A joker
bought into full slots sells the one the advisor's option names by place and key
(`sell_index`, `sell_key`).

Strategy "agent" (tools/agent_play.py): an LLM agent decides blind selects, shops and packs from
the advisor's analysis, among the moves the bot can carry out, and the advisor plays the hands. Its
decisions, with the advisor's pick beside each, go to bot/agent/<seed>.jsonl.

A run measures the advisor only where the bot follows it. Read runs.jsonl's `not_followed`
(each time the advisor's top choice was one the bot can't take) before reading a run as a
verdict on the advice. As of 2026-10-24 the bot:
- follows: plays and discards (Best play's quick pass, 100 simulations where the live page
  runs 300); joker buys, with the sale the advisor names, and since 2026-12-24 both jokers of a pair
  it ranks as one option ("A + B", `buy_second`; before, the first only, then a new analysis); planets; rerolls, as many a shop as
  the advisor ranks above leaving (since 2026-11-01; before, at most 2 a shop and only while $5
  stayed after it, and at most 8 actions a shop);
  Buffoon and Celestial packs and their joker and planet picks, with the sale the advisor
  names (made in the open pack, as the game allows; since 2026-10-31: before, every pick needing
  a sale failed and the pack was skipped uncounted, the series up to then included); the
  jokers' order after each shop (the advisor's `order`, one for the board: no order is advised
  per hand, docs/design.md gap 37); since 2026-10-31 (3127f3e), skip-or-play at each Small and
  Big blind (`blind_select`: one more full analysis a blind, ~8 s at 100 simulations, and one
  on 300 where playing is nearly lost, `on_more_rounds`, since 2026-12-26, where a skip on under 3%
  through the ante is played and counted in `not_followed`; "close"
  plays; the run logs every verdict with both sides' values and its `skips`). Before, it played
  every blind unasked; `--never-skip` still does, as a measurement's baseline (`never_skip` in
  runs.jsonl). Since 2026-11-02: vouchers the advisor values (not one whose note says
  "not valued"); shop tarots and spectrals that go on no card you pick (`TARGET_FREE`, from the
  game's data) and that the advisor values, bought and used at once, or, those that act on the
  cards in hand (`NEEDS_HAND`: Familiar, Grim, Incantation, Immolate, Sigil, Ouija), at the next blind's
  start, as their value counted them; a planet or such a tarot you hold, used when its
  "(you have it)" option is worth it (Blue Seals' planets, which it had held unused, and The
  High Priestess's; a held one that acts on the cards in hand or goes on cards is used only in a
  blind, on Best play's word, below, as the game allows: its "(you have it)" option ranked first in
  the shop is passed over, and since 2026-12-22 counted, "used in a blind", only where the bot will
  never use it: one acting on the whole hand it didn't buy); since 2026-11-24, a money card's "hold it" option (The Hermit,
  Temperance, where a shop ahead pays more) bought and kept; a planet Best play says to use first; a Standard pack's playing-card pick (found by its label),
  the pack bought when the advisor ranks it first (valued since 2026-11-22; the Standard Tag
  still isn't). Before, every voucher, tarot and spectral was left and every "use X first"
  ignored uncounted. Since 2026-11-15, tarots and spectrals that go on cards, on the cards the
  advisor names (its `targets`, gap 31): picked from Arcana and Spectral packs, those
  opened by a Charm or Ethereal Tag included (Death's two cards put in order first, `target_places`);
  one held (made by a joker or a seal), used in a blind before a move when Best play says "use X
  first" (its `use_targets`, `tarot_to_use`), each use followed by a new analysis; a use refused
  (or one it can't make) plays Best play's best move without a use, where its list has one. Since
  2026-12-22 a shop's tarots and spectrals that go on cards too (Aura aside, below), bought with a
  free consumable slot and held until Best play names them (the log: "buy X to use in a blind",
  then "use X on ... first"; one it never names stays held, and keeps its slot: the run's
  `blind_cards` lists those bought, used on cards and left at the end). Before, all were
  refused ("would hold it until Best play uses it (gap 2)").
- doesn't: a held tarot whose own value names cards in the hand when Best play doesn't say to use
  it first: held, and logged once a blind ("hold X: its value names …"; that value is against
  never using it, where Best play weighs using it now against a later hand: gap 4); the tarots
  and spectrals the advisor doesn't value ("not valued": Ectoplasm), one that makes a joker with
  your slots full when the advisor names no eligible sale for it ("needs a free joker slot"; since
  2026-12-20, full-row Judgement sells the joker its `sell_index`/`sell_key` names first, and The
  Emperor is bought/picked/used with its generated tarots used or held as the advice says), a shop
  or pack one needing consumable space with your consumable slots full ("needs a free consumable
  slot"; a planet too, refused by BalatroBot's `buy`, where the game's "buy and use" needs none), an
  Aura, a shop's or held ("BalatroBot's use can't select its card": use.lua selects cards only for a
  consumable with `max_highlighted`), a card you hold that the advice would use beside a tag's open
  pack ("held, BalatroBot can't use it with a pack open": use.lua takes a blind or a shop, and no
  shop comes after a tag's pack; counted since 2026-12-22, one that needs cards in hand only where
  the pack deals a hand), a pack
  pick that goes on cards whose value names none ("no cards named"), and a blind whose analysis failed: it
  plays (an analysis past `ANALYSIS_TIMEOUT_S`, 90 minutes, 300 s until 2026-12-23, counts as failed there; anywhere else it
  ends the run, logged as "errors", as a 20-card hand at The Mark did, 2026-11-19). With
  `--deadline S` each analysis answers by about S seconds with what it has then (the advisor's
  `time_limit`: Best play's leader so far, a shop's first ranking, with its packs, rerolls and tarots not
  valued: how often its top differs from the full ranking's isn't measured, so runs with a
  deadline aren't compared with runs without one; a blind select's answer so far, its skip-or-play
  not valued when the limit comes first: the bot plays), listed in the run's
  `time_limited`; the steps that can't stop yet (the joker pool's screen before a shop's first
  ranking, a held tarot's value in a blind) run on, the process limit then S + 120 s, at least `ANALYSIS_TIMEOUT_S`. With
  `--budget small|large|N` in its place, the same stops at a count of simulated decisions (`analyze
  --budget`, the advisor's `progress::BUDGETS`): a run at a budget plays the same on its seed on any
  machine and load, so runs at one budget pair before and after a change (not across 2026-12-25: with `--bot` the same
  count gets further); logged as `budget`, its
  count `budget_decisions` and `time_limited`, and not compared with runs at another count or
  none. Its process limit is 30 minutes (`BUDGET_TIMEOUT_S`): the one thing the load still decides. Skip-or-play
  doesn't read the tags held (gap 21). Vouchers move the money a run holds: compare runs on
  either side of 2026-11-02 knowing it, and of 2026-12-05: before, from the second round each
  shop had the round before's payout in place of its own (`cash_out`; a median $4 short at
  Antes 2-6 in the 0e95d7f batch, short in most shops).
  Counted in `not_followed` (all but the held tarot: holding it is Best play's own call), as is a
  pack pick it couldn't make ("pack
  pick needing a sale", "pack pick refused", "pack pick not in the pack": the bot then takes the
  best pick it can above skipping; "pack pick refused after its sale": it skips the pack). Since 2026-10-25 it also sells a joker on its own when the
  advisor's "sell X" option clears keeping the money (`worth`). Since 2026-12-20 it moves its
  jokers for a single play (Best play's `joker_indices`: a Blueprint moved to copy what scores
  most for that hand) right before it, after the move's uses, and leaves them so for the next
  analysis (`play_jokers`; the log's "jokers ... for this play" with the score against the
  advice's); before, the play went on the row as it sat. Where it can't (the row isn't the one
  the order names, as when Best play's sale wasn't made; the game refuses), `not_followed`
  ("blind: jokers ...") says why. Since 2026-12-23 it moves the hand's cards for a play the same way
  (`arrange_indices`, `play_cards`; "cards moved for this play" in the log, "blind: the cards'
  order ..." in `not_followed`); before, some plays scored less than the advice's. Since 2026-12-20 it also sells a joker in a blind when Best
  play names one (Verdant Leaf: `sell_index` / `sell_key`, checked through `sell_for`, before any
  consumable use), then re-analyses the board it leaves; a refused sale goes in `not_followed`
  ("blind: sell X first") and the bot plays Best play's best move without a sale instead.
- needs: the bot profile (3) with every joker unlocked, as the owner's (the advisor's shop pool
  assumes every joker unlocked, gap 38); Steamodded's guard against saving in an open pack
  lifted in the bot's own copy (BotMods/Steamodded/lovely/fixes.toml), or the advisor never
  sees a pack's cards; BalatroBot's `sell` allowed in an open pack in the bot's copy
  (BotMods/Balatrobot/src/lua/endpoints/sell.lua, `requires_state` and its `valid_state` check
  given SMODS_BOOSTER_OPENED; patched 2026-10-31, the original kept as sell.lua.bak), or every
  pick needing a sale is "pack pick needing a sale"; the same `sell` ending once the sold card is
  gone and its money paid, without its check that the row holds one joker fewer (patched
  2026-11-03): selling a charged Invisible Joker copies another joker into the row (card.lua
  `Card:calculate_joker`, `selling_self`), and the call never answered; and its `pack` letting a Negative joker into
  full slots as the game does (pack.lua, pack.lua.bak; button_callbacks.lua `can_select_card`)
  and ending a pick or a skip back on the blind select, where a pack a skip tag opened closes
  (button_callbacks.lua `end_consumeable`, `PACK_INTERRUPT`; patched 2026-10-31), or its call
  waits for the shop until the RPC times out; and its `buy` letting a Negative joker into full slots
  too (buy.lua; button_callbacks.lua `check_for_buy_space`; patched 2026-12-24 in balatro-game's archive, the original in
  the archive before it), or the advisor's top
  option is refused as "joker slots are full" (5 jokers in 3 of the 412d099 batch's 25 runs); and its `save` writing once no blocking event is
  queued (at most 5 s, answered `settled`), as the live mod's file waits (save.lua, save.lua.bak; game.lua `Game:update_shop`;
  patched 2026-10-31), or a shop entered with a Rare Tag is saved before the tag makes its
  joker free (tag.lua `Tag:yep`) and the advisor reads the joker at full price; botrun also
  waits on it at each blind select (`settled`, since 2026-11-03), where a skip tag's next pack
  may still be on its way; and its `rearrange` allowed at the blind select and the round's end
  as the game allows a drag there (rearrange.lua, rearrange.lua.bak; upstream's dev branch does
  the same, coder/balatrobot#207; patched 2026-11-19), or the jokers' order after a pick from a
  pack a skip tag opened fails and the run ends in errors (A7LD1T91, Ante 5).
- the game's restart between runs (Linux, through Steam) waits for Steam to be logged on, and,
  when Steam holds the launch on a prompt (a failed Cloud sync, as after a suspend while it was
  still offline, 2026-11-02; a conflict; a shader update), says which and waits up to an hour,
  launching again every 2 minutes so a cancelled dialog works as well as an answered one
  (`restart_game`, `steam_held`).
- the bot's game, in its BalatroBot copy (BotMods/Balatrobot/src/lua/settings.lua, the original
  kept as settings.lua.orig; 2026-11-01/02): starts minimized but still drawn, so it can be
  restored to watch (`BALATROBOT_MINIMIZED=0` to show it); and reads the mouse as off-screen
  (`BALATROBOT_MOUSE=1` to use it), as a pointer resting where the deck is drawn opens the deck
  preview and the game then makes no Play/Discard buttons (game.lua `Game:update_selecting_hand`):
  every play and discard failed (BAVANG25, three times at its first discard, 2026-11-02).
- the bot's own save folder (since 2026-11-02; on Windows botrun makes it the first time,
  `own_save_folder`): with the bot's Profile 3 copied to BalatroBot/3
  beside the game's Balatro folder (its profile.jkr and meta.jkr, and a settings.jkr on profile
  3), BotMods/bav-bench switches the game there (conf.lua's identity), so its saves stay off Steam
  Cloud and never touch the owner's settings.jkr or profiles; botrun and bot.sh then leave the
  owner's files alone. Without the copy everything works as before. bav-bench also keeps the
  game's window out of the way at boot (unless `BALATROBOT_MINIMIZED=0` or headless): LÖVE's
  first window opens at 1280x720 (conf.lua; desktop-sized otherwise) and is minimized at the first
  line of main.lua, and the start-up `apply_window_changes(true)` doesn't call `updateMode`, which
  opened a second, monitor-sized window in front (2560x1440, full screen, measured 2026-11-02);
  now one window, visible ~80 ms. On Linux Lovely's console is off (`--disable-console`).
Since 2026-10-29 every state the advisor analysed in a shop or an open pack (since 2026-10-31 a
blind select too), and every state an
analysis failed on (`error`), is kept (`bot/shops/<seed>/a<ante>-r<round>-<n>-<screen>.jkr`;
`analyze --file` replays it; since 2026-11-02 with what BalatroBot showed the bot and the advice
beside it, for tools/botcheck.py's old-against-new check of the bot's own choices) and the run's log is whole: each shop analysis logs the money, the jokers' stickers and every option ranked.
Every run before 2026-10-24 (none has a `commit`) is marked `void` in runs.jsonl: every pack
skipped, the jokers never arranged, "won" read from a flag the game also sets on a loss, and
before 2026-10-23 35 jokers locked and an early advisor. Don't read them as evidence.

The game is restarted before a run once it holds more than a fresh one (`--restart-game`, Linux
with Steam, Windows and natively: it grows as it plays, a run from a fresh game ending at 0.6-3.1 GB, measured 2026-10-30); elsewhere a series stops between runs
past `--max-game-mb` and prints the seeds to resume with. The runs are seeded, so a restart
between them changes nothing. Natively (`NATIVE`) that needs the Windows game's own LuaJIT, 2.0.5,
in native/love/lib (the vault note says how it's built): LÖVE's own (2.1, Nov 2023) seeds its
string hashing anew each launch, so a list the game builds with `pairs()` over string keys comes
out in another order, and so does a pick from it with the seed's own random number: the hands an
Orbital Tag levels (UI_definitions.lua, `orbital_choices`) and To Do List's hand (card.lua);
BAVANG01 gave three different `orbital_choices` in three launches. With 2.0.5 (2026-11-02) all 25
BAVANG seeds start as on the main PC (`orbital_choices`, rolled at every blind, the same on the
23 with a reference), and BAVANG07 and BAVANG13 (each offered To Do List, its hand the same: the
end-of-round re-pick is the same pick, card.lua) played every logged step and kept state as the main PC's
runs of the same advisor; only the suits' colour (a display setting) and the passing `STOP_USE`
flag differ. So a native series refuses any other LuaJIT (`check_native_luajit`).

Restarting (`--restart-below`, off by default: the bot plays every run out, a baseline; every run
logs `ante2_reach` either way). The threshold 0.30, a heuristic, was judged 2026-10-28 at 1786431
on the owner's 51 saved runs (Anaglyph Deck, Gold Stake, played with older advisors): of the 44
that reached the Ante 2 blind select, the 7 below 0.30 (6 played out) won none and none got past
Ante 5; the 37 at or above got to Ante 5.4 on average with 6 wins, and one won from 0.36, so a
higher line restarts winners. A small sample. Above it reach barely orders how far a run gets.
At Ante 1 the reach can't tell starts apart (no scoring joker yet), so the rule waits for Ante 2.
"""
import argparse
import atexit
import copy
import errno
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time
import urllib.error
import urllib.request
import zlib

API = "http://127.0.0.1:12346"
VERBOSE = False
ANALYSIS_S = 0.0  # the advisor's share of a run's time
KEPT = None  # the last analysis's kept moment (`keep_state`)
NOT_FOLLOWED = []  # the advisor's top choices the bot couldn't take, or wouldn't (`by_own_line`), this run
FOR_BLIND = []  # consumables bought in a shop to use at the next blind's start (`NEEDS_HAND`), this run
PROGRESS = []  # structured hand projections, independent of `-v`; additive run metadata only
PROGRESS_FILE = None  # this run's kept folder / progress.jsonl, while a run is active
CURRENT_SEED = None
CURRENT_LABEL = None
AGENT = None  # `--strategy agent`: tools/agent_play.py's Agent, deciding blinds, shops and packs
HOME = pathlib.Path.home()
WINDOWS = sys.platform == "win32"
# Linux without Steam (the WSL laptop; vault Arvutimängud/Balatro/advisor-second-machine.md): LÖVE's
# official 11.5 build runs BALATRO_EXE natively with Lovely's liblovely.so preloaded, both in
# NATIVE_DIR. Not Ubuntu's `love`: it doesn't export PhysFS, which Steamodded's nativefs calls.
NATIVE_DIR = HOME / ".local/share/balatro-advisor/native"
GAMES = ("steam", "native", "windows")  # how the game runs: the docstring


def pick_game():
    """`--game`, else BAV_GAME, else the machine's usual way: read before argparse, as the paths
    below depend on it. `--game` only when botrun itself runs; a tool that imports it asks with
    BAV_GAME (tools/livecheck.py), or gets the default (botcheck, whose replays don't depend on it)."""
    asked = os.environ.get("BAV_GAME", "")
    argv = sys.argv[1:] if __name__ == "__main__" else []
    for i, a in enumerate(argv):
        if a == "--game" and i + 1 < len(argv):
            asked = argv[i + 1]
        elif a.startswith("--game="):
            asked = a.split("=", 1)[1]
    if not asked:
        # the benchmark (`--bench`) plays natively wherever that's set up: no window, beside other games
        native_ok = (NATIVE_DIR / "love/bin/love").exists()
        return ("windows" if WINDOWS else
                "native" if native_ok and ("--bench" in argv or not shutil.which("steam")) else "steam")
    if asked not in GAMES:
        sys.exit(f"--game {asked}: one of {', '.join(GAMES)}")
    if (asked == "windows") != WINDOWS:
        sys.exit(f"--game {asked} doesn't run on {sys.platform}")
    if asked == "native" and not (NATIVE_DIR / "love/bin/love").exists():
        sys.exit(f"--game native: no {NATIVE_DIR / 'love/bin/love'} (vault Arvutimängud/Balatro/advisor-second-machine.md §9)")
    return asked


GAME = pick_game()
NATIVE = GAME == "native"
# BAV_BOT_DIR: a machine other than the main PC writes to its own bot-<machine>/ (the docstring)
OUT = pathlib.Path(os.environ.get("BAV_BOT_DIR") or HOME / ".local/share/balatro-advisor/bot")
STATE = OUT / "state.jkr"
KEEP_DIR = None  # this run's kept states (bot/shops/<seed>/): every shop and pack the advisor analysed
# The path the game saves to: on Linux with Steam it runs under Proton, where Z: is the Linux root
WIN_STATE = str(STATE) if WINDOWS or NATIVE else "Z:" + str(STATE)


class RpcError(Exception):
    pass


_id = 0


def rpc(method, **params):
    global _id
    _id += 1
    body = json.dumps({"jsonrpc": "2.0", "method": method, "params": params, "id": _id}).encode()
    req = urllib.request.Request(API, body, {"Content-Type": "application/json"})
    # A call BalatroBot never answers (its endpoint waits for a state that doesn't come) is an
    # RpcError: an action's (a sale, a buy, a play) is logged by `one_run` and the run goes on,
    # where before the exception stopped the series. A game that stops answering altogether
    # still stops it (`one_run`'s `menu` and its loop's `gamestate` aren't caught). Its
    # waiting event stays queued in the game and, should it pass later, answers whatever call is
    # open then (server.lua `send_response` takes the current request's id).
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            data = json.load(r)
    except TimeoutError:
        raise RpcError(f"{method}: no answer in 120 s") from None
    except urllib.error.URLError as e:
        if not isinstance(e.reason, TimeoutError):
            raise
        raise RpcError(f"{method}: no answer in 120 s") from None
    if "error" in data:
        raise RpcError(f"{method}: {data['error'].get('message', data['error'])}")
    return data.get("result")


ADVISOR_SEED = 42


# Steamodded opens every pack in one state of its own (SMODS_BOOSTER_OPENED = 999, its
# lovely/booster.toml); the vanilla game, which the advisor reads, has one per pack type
# (globals.lua G.STATES), keyed here by the set of the cards in the pack.
PACK_STATES = {"Tarot": 9, "Planet": 10, "Spectral": 15, "Joker": 18}  # else Standard: 17


def vanilla_state(path):
    """Rewrites a save the bot's modded game wrote in an open pack to the vanilla state of that
    pack, so the advisor sees the pack's picks. Returns the state written, or None."""
    raw = zlib.decompress(path.read_bytes(), -15).decode()
    if '["STATE"]=999' not in raw:
        return None
    i = raw.find('["pack_cards"]')
    m = re.search(r'\["set"\]="(\w+)"', raw[i:]) if i >= 0 else None
    if not m:
        return None
    state = PACK_STATES.get(m.group(1), 17)
    c = zlib.compressobj(9, zlib.DEFLATED, -15)
    path.write_bytes(c.compress(raw.replace('["STATE"]=999', f'["STATE"]={state}').encode()) + c.flush())
    return state


def keep_state(screen):
    """Copies the state about to be analysed to this run's folder (`a<ante>-r<round>-<n>-<screen>.jkr`),
    so a run's shops can be replayed with `analyze --file` afterwards: state.jkr is overwritten.
    Beside it, what BalatroBot showed the bot then (`.gamestate.json`); `analyze` adds the
    advisor's answer (`.advice.json`). With both, tools/botcheck.py re-runs the bot's own choices
    on the moment, old code against new, without the game. Returns the kept file's path."""
    if KEEP_DIR is None:
        return None
    gs = rpc("gamestate")
    n = sum(1 for _ in KEEP_DIR.glob("*.jkr"))
    path = KEEP_DIR / f"a{gs.get('ante_num')}-r{gs.get('round_num')}-{n:03d}-{screen}.jkr"
    path.write_bytes(STATE.read_bytes())
    path.with_suffix(".gamestate.json").write_text(json.dumps(gs))
    return path


# A stop for an analysis that hangs, not a limit on slow ones: a slow one answers the same, later (300 s
# until 2026-12-23, which cut two runs on big hands: 20 cards at The Mark, 17 with 2 face down at The Wheel, which
# took 23.6 minutes here and would take about 33 on Colab's 8-core machine)
ANALYSIS_TIMEOUT_S = 5400
# `--deadline`: each analysis answers by then with what it has (`balatro-advisor analyze
# --deadline`), its process limit a margin above it for the steps that can't stop yet
DEADLINE_S = None
DEADLINE_MARGIN_S = 120
# `--budget`: each analysis answers at this work budget (`balatro-advisor analyze --budget`: a
# name or a number of simulated decisions), the same on any load. Its process limit is
# `BUDGET_TIMEOUT_S`: the one thing left that the load decides (a run cut by it there and not on a
# quieter PC doesn't replay), so it's generous: the steps a budget can't stop (an Arcana pack, a
# shop's pool screen) took up to about a minute at `small` on a loaded PC (2026-12-07)
BUDGET = None
BUDGET_TIMEOUT_S = 1800
# the named budgets' counts (`progress::BUDGETS`), logged with a run so a series names its count;
# checked against the advisor's own where an answer at the budget says it (`time_limit.budget`)
BUDGET_COUNTS = {"small": 57_000, "large": 570_000}
# the analyses answered at the deadline or budget this run (screen: the advisor's note)
TIME_LIMITED = []


def analysis_limit():
    """How long an analysis may run before it counts as failed: `ANALYSIS_TIMEOUT_S`, or with a
    deadline that plus `DEADLINE_MARGIN_S` where that's longer, or with a budget
    `BUDGET_TIMEOUT_S`."""
    if BUDGET:
        return BUDGET_TIMEOUT_S
    return max(ANALYSIS_TIMEOUT_S, DEADLINE_S + DEADLINE_MARGIN_S) if DEADLINE_S else ANALYSIS_TIMEOUT_S


class AnalysisTimeout(RuntimeError):
    """An analysis ran past `ANALYSIS_TIMEOUT_S`: a failed analysis (a blind select plays on),
    and inside a blind the run ends, logged, rather than retrying the same slow analysis."""


def budget_count():
    """`--budget`'s count of simulated decisions (a name resolved by `BUDGET_COUNTS`)."""
    return BUDGET_COUNTS.get(BUDGET) or (int(BUDGET) if BUDGET else None)


def bot_mode():
    """`analyze --bot`, leaving out what the bot never reads; not for an agent, which is shown more."""
    return [] if AGENT else ["--bot"]


def check_advisor():
    """Stops before a game is started when the installed advisor is from before `--bot`: every
    analysis would fail."""
    if bot_mode() and "--bot" not in subprocess.run(["balatro-advisor", "analyze", "--help"], capture_output=True, text=True).stdout:
        sys.exit("the installed balatro-advisor has no `analyze --bot`: cargo install --path crates/cli")


def analyze(sims, quick=False, keep=None, again=None):
    """The advice on the state on screen, from `sims` rounds. `keep`: the moment kept under this name
    (`keep_state`), the answer beside it with its rounds; `again`: a kept moment's path, asked once
    more on other rounds, whose answer replaces the first's there."""
    global ANALYSIS_S, KEPT
    saved = rpc("save", path=WIN_STATE)
    if "settled" not in (saved or {}):
        sys.exit("BalatroBot's save.lua isn't the patched copy (the docstring's \"needs\")")
    if not saved["settled"]:
        print("  (saved with events still queued after 5 s)")
    v = vanilla_state(STATE)
    kept = KEPT = again or (keep_state(keep) if keep else None)
    if VERBOSE and v:
        print(f"  (pack state {v})")
    t = time.monotonic()
    limit = analysis_limit()
    # (a session of its own, so its priority can be lowered alone: `lowest_priority`)
    proc = subprocess.Popen(
        ["balatro-advisor", "analyze", "--file", str(STATE), "--sims", str(sims), "--seed", str(ADVISOR_SEED)] + (["--quick"] if quick else [])
        + bot_mode()
        + (["--deadline", str(DEADLINE_S)] if DEADLINE_S else [])
        + (["--budget", str(BUDGET)] if BUDGET else []),
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, start_new_session=not WINDOWS,
    )
    lowest_priority(proc.pid)
    try:
        stdout, stderr = proc.communicate(timeout=limit)
    except subprocess.TimeoutExpired:
        proc.kill()
        proc.communicate()
        ANALYSIS_S += time.monotonic() - t
        keep_state("error")
        if VERBOSE:
            print(f"  (analysis stopped after {limit:.0f} s)")
        raise AnalysisTimeout(f"analysis timed out after {limit:.0f} s") from None
    except BaseException:
        # (Ctrl-C: its own session doesn't get the terminal's signal, so it's stopped here)
        proc.kill()
        proc.wait()
        raise
    out = subprocess.CompletedProcess(proc.args, proc.returncode, stdout, stderr)
    took = time.monotonic() - t
    ANALYSIS_S += took
    if VERBOSE and took > 60:
        # (what a blind select or a use before a move does isn't printed: tools/bench_split.py takes
        # a run that prints nothing for `STALL_S` for a hung one)
        print(f"  (a slow analysis: {took:.0f} s)")
    if out.returncode != 0:
        # (the state it failed on, for a fixture: kept whatever the screen)
        keep_state("error")
        raise RuntimeError(out.stderr.strip()[-300:])
    a = json.loads(out.stdout)
    if kept:
        # Compact JSON without the ~90 KB joker-pool table (`pool`), which neither botrun nor
        # botcheck reads (cuts kept sidecars ~75%; replay the sibling .jkr if pool is ever needed).
        # `sims`: the rounds asked for, which the run's own don't tell where it asked again
        slim = {k: v for k, v in a.items() if k != "pool"} | {"sims": sims}
        kept.with_suffix(".advice.json").write_text(json.dumps(slim, separators=(",", ":")))
    # answered at the deadline or budget (the advisor's `time_limit`): the best it had then, counted
    tl = a.get("time_limit")
    if tl and BUDGET and tl.get("budget") not in (None, budget_count()):
        sys.exit(f"--budget {BUDGET}: the advisor's count is {tl.get('budget')}, botrun's BUDGET_COUNTS {budget_count()} (update it)")
    if tl:
        TIME_LIMITED.append(f"{a.get('screen', '?')}: {tl.get('note', '')}")
        if VERBOSE:
            print(f"  ({tl.get('note', '')})")
    return a


# Tarots and spectrals that go on no card you pick: the game's data gives them no
# `max_highlighted` (data/game.json, as BalatroBot's `use` reads it), less Aura, which needs one
# card in hand all the same (card.lua `Card:can_use_consumeable`). Of those, the ones that act on
# the cards in hand can only be used in a blind (the same function, its SELECTING_HAND branch);
# the ones that make a joker need a free joker slot. The rest go on the cards the advisor names
# (its `targets`, gap 31): picked from an open pack on them, or held and used in a blind.
_GAME = json.loads((pathlib.Path(__file__).resolve().parent.parent / "data/game.json").read_text())
TARGET_FREE = {c["key"] for c in (_GAME["centers"] if isinstance(_GAME["centers"], list) else _GAME["centers"].values())
               if c.get("set") in ("Tarot", "Spectral") and "max_highlighted" not in (c.get("config") or {})} - {"c_aura"}
NEEDS_HAND = {"c_familiar", "c_grim", "c_incantation", "c_immolate", "c_sigil", "c_ouija"}
MAKES_JOKER = {"c_judgement", "c_wraith", "c_soul"}
# Consumables that create consumables in `G.consumeables` (card.lua `Card:can_use_consumeable`):
# when picked from an open pack (`self.area ~= G.consumeables`), they need a free consumable slot;
# when held in `G.consumeables`, using them vacates their own slot first.
MAKES_CONSUMABLES = {"c_emperor", "c_high_priestess", "c_fool"}
# BalatroBot's `use` selects cards only for a consumable with `max_highlighted` (use.lua): a held
# Aura can't be given its card (an open pack's can: pack.lua names it)
USE_CANT_SELECT = {"c_aura"}


def held(o):
    return o["label"].endswith("(you have it)")


def free_consumable_slot(gs):
    return len(cards(gs, "consumables")) < (gs.get("consumables") or {}).get("limit", 2)


def free_joker_slot(gs):
    return len(cards(gs, "jokers")) < (gs.get("jokers") or {}).get("limit", 5)


def joker_modifier(j):
    m = j.get("modifier")
    return m if isinstance(m, dict) else {}


def can_sell_joker(gs, o, for_slot=False):
    """Whether `o` names an existing, eligible joker at `sell_index`/`sell_key` in `gs`.
    Never invents a sale, rejects invalid indices or mismatched keys, never sells an eternal
    joker, and when `for_slot` is True never sells a Negative joker (whose slot disappears with
    it, card.lua `Card:remove_from_deck`)."""
    js = cards(gs, "jokers")
    i, key = o.get("sell_index"), o.get("sell_key")
    if not isinstance(i, int) or isinstance(i, bool) or i < 0 or i >= len(js) or not key or js[i].get("key") != key:
        return False
    mod = joker_modifier(js[i])
    if mod.get("eternal"):
        return False
    if for_slot and str(mod.get("edition") or "").lower() == "negative":
        return False
    return True


def at_blind_select(gs):
    """Whether a blind waits to be selected in `gs`: at the blind select, also under a tag's pack
    opened there; never in a shop or a pack opened from one."""
    return any((b or {}).get("status") == "SELECT" for b in (gs.get("blinds") or {}).values())


def row(gs):
    """The jokers' keys in `gs`, in their places."""
    return [j.get("key") for j in cards(gs, "jokers")]


def same_row(gs, live):
    """Whether two gamestates hold the very same jokers in the same places, with the same stickers and
    editions: told by the game's own ids, so one of two alike swapped for the other is seen too."""
    return [(j.get("id"), j.get("key"), joker_modifier(j)) for j in cards(gs, "jokers")] == [(j.get("id"), j.get("key"), joker_modifier(j)) for j in cards(live, "jokers")]


def row_moved(a, was, gs):
    """Whether the joker row in `gs` isn't the one this analysis names its places in (its `jokers`,
    in the save's order), or changed since `was`, read before the analysis: one takes seconds to
    minutes, and a sale by a place of the row before is of the wrong joker."""
    return not same_row(was, gs) or bool(a.get("jokers")) and [j.get("key") for j in a["jokers"]] != row(gs)


def moved(gs, live):
    """Whether a step moved what an analysis's options rest on: money, jokers or consumables."""
    return live["state"] != gs["state"] or live["money"] != gs["money"] or not same_row(gs, live) or [c.get("key") for c in cards(live, "consumables")] != [c.get("key") for c in cards(gs, "consumables")]


def unvalued(o):
    """Whether the advisor doesn't value this tarot or spectral itself ("not valued": Ectoplasm; "(not
    modelled)": an effect on a card it can't play). A side effect it names beside a value ("not
    modelled: Campfire's growth from the sale") isn't that."""
    return "not valued" in o["note"] or "(not modelled)" in o["note"]


def needs_cards(key):
    """Whether the game uses this tarot or spectral only with cards in hand (it goes on some, or acts on
    them all): in a blind or a pack that deals a hand, never in the shop (card.lua
    `Card:can_use_consumeable`)."""
    return key in NEEDS_HAND or key not in TARGET_FREE


def for_blind(o):
    """Whether this shop option is a tarot or spectral you hold that the bot will use in a blind: on
    Best play's word (`tarot_to_use`), or at the next one's start (`FOR_BLIND`), so its rank in the shop
    is no choice the bot passed up. Not one it never uses: Aura (`USE_CANT_SELECT`), or one acting
    on the whole hand it didn't buy (Best play names none: docs/design.md gap 3)."""
    key = o.get("key")
    return o["kind"] == "tarot" and held(o) and needs_cards(key) and key not in USE_CANT_SELECT and (key not in NEEDS_HAND or key in FOR_BLIND)


def why_not_tarot(o, gs):
    """Why the bot doesn't take this shop tarot or spectral option (bought, then used or held for
    a blind; or used from your consumables), as `not_followed` words it; None when it can. One that
    goes on cards is bought to hold: Best play weighs a held one in every blind and names it when
    its cards in hand are worth more than a later hand's (docs/design.md gap 4). The advisor's own
    words decide "not valued" (its note: Ectoplasm, ...)."""
    key = o.get("key")
    if unvalued(o):
        return "not valued"
    if key in MAKES_JOKER and not free_joker_slot(gs) and not can_sell_joker(gs, o, for_slot=True):
        return "needs a free joker slot"
    if key in USE_CANT_SELECT:
        return "BalatroBot's use can't select its card"
    if held(o):
        return "used in a blind" if needs_cards(key) else None
    if not free_consumable_slot(gs):
        return "needs a free consumable slot"
    return None


def why_not_pick(o, a, gs):
    """Why the bot doesn't take this tarot or spectral pick from the open pack (used at once, on
    the cards its value names when it goes on cards), as `not_followed` words it; None when it can."""
    key = o.get("key")
    if unvalued(o):
        return "not valued"
    if key in MAKES_CONSUMABLES and not free_consumable_slot(gs):
        return "needs a free consumable slot"
    if key in MAKES_JOKER and not free_joker_slot(gs) and not can_sell_joker(gs, o, for_slot=True):
        return "needs a free joker slot"
    if key not in TARGET_FREE and targets_of(a, key) is None:
        return "no cards named"
    return None


def targets_of(a, key):
    """The cards in hand the advisor values this consumable on (its `tarots` entry's `targets`,
    gap 31): a held one in a blind, or an open pack's, on the hand on screen; None when not using
    it is kept (no set worth more; one only the open pack offers takes its best set even on a
    tie: used at once or gone)."""
    return next((t["targets"] for t in a.get("tarots", []) if t.get("key") == key and t.get("targets")), None)


def target_places(t, log):
    """The places in hand to select for these targets. Death (`ordered`: the first becomes a copy
    of the second) copies the rightmost of the two by where they sit on screen (card.lua
    `Card:use_consumeable`), so when the card to copy sits left of the other, the two swap places
    first (`rearrange`: a player drags them, in a blind or an open pack, cardarea.lua
    `CardArea:set_ranks`; the game lines the cards up by their new order each frame,
    `CardArea:align_cards`)."""
    places = list(t["places"])
    if t.get("ordered") and len(places) == 2 and places[1] < places[0]:
        perm = list(range(len(cards(rpc("gamestate"), "hand"))))
        perm[places[0]], perm[places[1]] = perm[places[1]], perm[places[0]]
        rpc("rearrange", hand=perm)
        log.append(f"move {t['cards'][1]} to the right of {t['cards'][0]}")
    return sorted(places)


def cards(gs, area):
    return (gs.get(area) or {}).get("cards") or []


def index_of_key(gs, area, key):
    for i, c in enumerate(cards(gs, area)):
        if c.get("key") == key:
            return i
    return None


def sell_joker(gs, o, for_slot=False):
    """Sells the joker the advisor's option says to sell for it: by its place in your joker row
    (`sell_index`, the save's order, which is the game's), checked against its key (`sell_key`)
    and eligibility, so two copies, an eternal/Negative joker or a label the game words
    differently can't sell the wrong one."""
    if not can_sell_joker(gs, o, for_slot=for_slot):
        return False
    rpc("sell", joker=o["sell_index"])
    return True


def wants_sale(o):
    """Whether a Best play move asks to sell a joker first (Verdant Leaf)."""
    return o.get("sell_index") is not None or o.get("sell_first") is not None or o.get("sell_key") is not None


def sale_label(o):
    return o.get("sell_first") or o.get("sell_key") or f"joker #{o.get('sell_index')}"


def held_planet(gs, label):
    return any(c.get("label") == label and c.get("set") == "PLANET" for c in cards(gs, "consumables"))


def use_held(gs, key=None, label=None):
    """Uses the consumable you hold with this key (or label), the rightmost such: True when used."""
    cs = cards(gs, "consumables")
    i = next((i for i in reversed(range(len(cs))) if cs[i].get("key") == key or (label and cs[i].get("label") == label)), None)
    if i is None:
        return False
    rpc("use", consumable=i)
    return True


def tarot_to_use(a, gs, refused):
    """The held tarot or spectral Best play says to use before this move ("use X first", on its
    `use_targets`), as (key, label, targets or None), or None. Only Best play's word: a held one
    whose own value names cards (its `targets`) says using it on them is worth more than never
    using it; Best play weighs it against a later hand's cards (gap 4), so the bot holds it until
    Best play names it (`play_hand` logs it). A planet Best play
    names is left to `play_hand` (it changes no card in hand). `refused`: keys the game refused
    this move."""
    bp = a.get("best_play") or {}
    u = bp.get("use_first")
    c = next((c for c in cards(gs, "consumables") if c.get("label") == u and c.get("set") in ("TAROT", "SPECTRAL")), None)
    if c is None or c.get("key") in refused or c.get("key") in USE_CANT_SELECT:
        return None
    if bp.get("use_targets"):
        return c["key"], u, bp["use_targets"]
    if c["key"] in TARGET_FREE:
        return c["key"], u, None
    return None


# At most this many consumables used before one move (each followed by a new analysis)
MOVE_USES = 4
# (ante, round, key) of the held tarots whose own value named cards Best play didn't use, logged
# once a blind, this run
NAMED_LOGGED = set()


def record_progress(gs, bp, blind_key, blind):
    """Append one additive projection record; a sidecar failure never changes play."""
    global PROGRESS_FILE
    round_state = gs.get("round") or {}
    point = {"v": 1, "time": int(time.time()), "seed": CURRENT_SEED, "label": CURRENT_LABEL,
             "ante": gs.get("ante_num"), "round": gs.get("round_num"), "blind": blind.get("name") or blind_key,
             "slot": blind_key, "action": bp.get("action"), "hand": bp.get("hand"),
             "score": bp.get("score"), "target": blind.get("score"), "win": bp.get("p_win"),
             "chips": round_state.get("chips"), "hands": round_state.get("hands_left"),
             "discards": round_state.get("discards_left"), "money": gs.get("money")}
    PROGRESS.append(point)
    if PROGRESS_FILE is not None:
        try:
            with open(PROGRESS_FILE, "a") as f:
                f.write(json.dumps(point) + "\n")
        except (OSError, TypeError, ValueError):
            PROGRESS_FILE = None  # the in-memory/final record remains; the game is unaffected


def play_hand(sims, log):
    gs = rpc("gamestate")
    # a spectral bought in the shop to use on a hand (`NEEDS_HAND`): at the blind's start, as its
    # value in the shop counted it (the round after it, its deck changed)
    while FOR_BLIND:
        key = FOR_BLIND.pop()
        try:
            if use_held(gs, key):
                log.append(f"use {key} at the blind's start")
                gs = rpc("gamestate")
        except RpcError as e:
            log.append(f"use {key} failed: {e}")
    # a Verdant Leaf sale (`sell_index` / `sell_key`, before any consumable use, as Best play
    # simulates them) or a held tarot/spectral (`tarot_to_use`) Best play says to do first: done,
    # then the state it changed analysed again. A sale is tried at most once per hand (selling
    # disables Verdant Leaf; a refusal or a second sale request falls back without retrying). A
    # consumable the game refuses isn't tried again this move.
    refused, counted = set(), set()  # keys refused; labels already counted in `not_followed`
    sale_tried, sale_refused, sale_name, uses = False, False, None, 0
    while True:
        was = rpc("gamestate")
        a = analyze(sims, quick=True)
        gs = rpc("gamestate")
        bp = a.get("best_play") or {}
        if wants_sale(bp):
            sale_name = sale_label(bp)
            if sale_tried:
                NOT_FOLLOWED.append(f"blind: sell {sale_name} first (already sold a joker this move)")
                if VERBOSE:
                    print(f"  (not followed: {NOT_FOLLOWED[-1]})")
                sale_refused = True
                break
            sale_tried = True
            try:
                if row_moved(a, was, gs):
                    raise RpcError("the jokers moved during the analysis")
                if not sell_for(bp, gs):
                    raise RpcError(f"no sell_key for place {bp.get('sell_index')}")
                log.append(f"sell {sale_name} first")
                if VERBOSE:
                    print(f"  {log[-1]}")
                continue
            except RpcError as e:
                log.append(f"sell {sale_name} first failed: {e}")
                NOT_FOLLOWED.append(f"blind: sell {sale_name} first")
                if VERBOSE:
                    print(f"  (not followed: {NOT_FOLLOWED[-1]})")
                sale_refused = True
                break
        use = tarot_to_use(a, gs, refused)
        if use is None:
            break
        key, label, t = use
        if uses == MOVE_USES:
            NOT_FOLLOWED.append(f"blind: use {label} first (more than {MOVE_USES} uses before one move)")
            counted.add(label)
            break
        uses += 1
        try:
            i = next(i for i in reversed(range(len(cards(gs, "consumables")))) if cards(gs, "consumables")[i].get("key") == key)
            if t is None:
                rpc("use", consumable=i)
                log.append(f"use {label} first")
            else:
                places = target_places(t, log)
                rpc("use", consumable=i, cards=places)
                log.append(f"use {label} on {' '.join(t['cards'])} first")
        except RpcError as e:
            log.append(f"use {label} failed: {e}")
            NOT_FOLLOWED.append(f"blind: use {label} first refused")
            refused.add(key)
            counted.add(label)
    bp = a.get("best_play")
    gs = rpc("gamestate")
    hand = cards(gs, "hand")
    blind_key, blind = next(((key, b) for key, b in (gs.get("blinds") or {}).items()
                             if isinstance(b, dict) and b.get("status") == "CURRENT"), ("?", {}))
    record_progress(gs, bp or {}, blind_key, blind)
    # a held one whose own value names cards in this hand that Best play doesn't use first: held
    # (`tarot_to_use`), logged once a blind
    for c in cards(gs, "consumables"):
        t = targets_of(a, c.get("key"))
        tag = (gs.get("ante_num"), gs.get("round_num"), c.get("key"))
        if t is not None and c.get("label") != (bp or {}).get("use_first") and tag not in NAMED_LOGGED:
            NAMED_LOGGED.add(tag)
            log.append(f"hold {c.get('label')}: its value names {' '.join(t['cards'])}, Best play doesn't use it first")
    if not bp or (not bp.get("indices") and not sale_refused):
        idx = list(range(min(5, len(hand))))
        rpc("play", cards=idx)
        return
    if VERBOSE:
        prefix = f"sell {sale_label(bp)}, " if wants_sale(bp) else ""
        print(f"  ante {gs['ante_num']} {blind.get('name', '?')}: {gs['round'].get('chips')}/{blind.get('score', '?')} · "
              f"hands {gs['round']['hands_left']} discards {gs['round']['discards_left']} · "
              f"{prefix}{bp.get('action', '?')} {' '.join(bp.get('cards') or [])} "
              f"({bp.get('hand', '')} {bp.get('score', 0):.0f}, win {bp.get('p_win')})")
    alts = bp.get("alternatives") or []
    # a sale refused (or a second sale asked after one already went through): play Best play's
    # best move without a sale (preferring one that needs no unmade tarot/spectral use)
    if sale_refused:
        alt = (next((o for o in alts if not wants_sale(o) and o.get("indices")
                     and (not o.get("use_first") or held_planet(gs, o["use_first"]))), None)
               or next((o for o in alts if not wants_sale(o) and o.get("indices")), None))
        if alt is not None:
            log.append(f"without selling {sale_name}: {alt['action']} {' '.join(alt.get('cards') or [])}")
            if VERBOSE:
                print(f"  {log[-1]}")
            bp = alt
        else:
            NOT_FOLLOWED.append(f"blind: no move without selling {sale_name} listed")
    if not bp.get("indices"):
        idx = list(range(min(5, len(hand))))
        rpc("play", cards=idx)
        return
    if bp["action"] not in ("play", "discard"):
        NOT_FOLLOWED.append(f"blind: {bp['action']} {' '.join(bp.get('cards') or [])}")
    # "use X first" left after the uses above: a planet changes no card in hand, so the move's
    # places stand after it; a tarot still named wasn't used (refused, past the cap, no cards
    # named, a held Aura: `USE_CANT_SELECT`, or its paired sale wasn't made), and the move was
    # valued after it: the best move without a use (or sale) is played instead
    u = bp.get("use_first")
    if u:
        c = next((c for c in cards(gs, "consumables") if c.get("label") == u), None)
        if c is not None and c.get("set") == "PLANET":
            try:
                use_held(gs, label=u)
                log.append(f"use {u} first")
            except RpcError as e:
                log.append(f"use {u} first failed: {e}")
        else:
            if u not in counted:
                why = (f"{sale_name} not sold first" if sale_refused and wants_sale(bp)
                       else "not held" if c is None
                       else "BalatroBot's use can't select its card" if c.get("key") in USE_CANT_SELECT
                       else "fallback after refused sale" if sale_refused
                       else "no cards named")
                NOT_FOLLOWED.append(f"blind: use {u} first ({why})")
            # (Best play lists its 4 next moves, which can all use it: then its own move is
            # played, on the cards it would have played after the use)
            alt = next((o for o in alts if not o.get("use_first") and not wants_sale(o) and o.get("indices")), None)
            if alt is not None:
                log.append(f"without {u}: {alt['action']} {' '.join(alt.get('cards') or [])}")
                bp = alt
            else:
                NOT_FOLLOWED.append(f"blind: no move without {u} listed")
    # the jokers' order Best play valued its play on (`joker_indices`: a Blueprint moved to copy
    # what scores most for this hand, gap 37), set right before it, after the uses above
    moved = play_jokers(bp, gs, log)
    # and the cards' order it counted the play in (`arrange_indices`)
    placed = play_cards(bp, gs, log)
    idx = placed or [i for i in bp["indices"] if i < len(hand)]
    if bp["action"] == "discard" and gs["round"]["discards_left"] > 0:
        rpc("discard", cards=idx)
    else:
        before = (gs.get("round") or {}).get("chips") or 0
        after = rpc("play", cards=idx)
        if moved or placed:
            # what the moved play scored against what Best play counted for it (the round's
            # chips, which a won blind's answer still holds: BalatroBot's play.lua answers at the
            # cash-out screen)
            got = ((after or {}).get("round") or {}).get("chips")
            rng = bp.get("score_range")
            how = " and ".join(([f"jokers {', '.join(bp['jokers'])}"] if moved else []) + (["cards moved"] if placed else []))
            log.append(f"{how} for this play: scored "
                       f"{'?' if got is None else f'{got - before:.0f}'}, Best play's {bp.get('score', 0):.0f}"
                       + (f" ({rng[0]:.0f}-{rng[1]:.0f})" if isinstance(rng, list) and len(rng) == 2 else ""))
            if VERBOSE:
                print(f"  {log[-1]}")


def play_jokers(bp, gs, log):
    """Puts the jokers in the order Best play valued its move on (`jokers`, its places
    `joker_indices` in your row as it sits for the move: after its sale, `sell_first`), as a player
    drags them before playing (BalatroBot's `rearrange`, which the game allows in a blind), and
    leaves them so: the next analysis reads the row as it then sits. True when moved. Where the row
    isn't the one the order names (a joker missing or another there, as when Best play's sale was
    refused and no no-sale move was listed) or the game refuses or puts them otherwise, the move
    goes on the row as it is, counted in `not_followed`."""
    want, places = bp.get("jokers") or [], bp.get("joker_indices") or []
    if not places:
        return False
    names = [j.get("label") for j in cards(gs, "jokers")]

    def not_followed(why):
        NOT_FOLLOWED.append(f"blind: jokers {' -> '.join(want)} for this {bp['action']} ({why})")
        if VERBOSE:
            print(f"  (not followed: {NOT_FOLLOWED[-1]})")
        return False
    if sorted(places) != list(range(len(names))) or [names[i] for i in places] != want:
        return not_followed(f"{sale_label(bp)} not sold first" if wants_sale(bp) else f"your row is {', '.join(names)}")
    if places == sorted(places):
        return False
    try:
        rpc("rearrange", jokers=places)
    except RpcError as e:
        log.append(f"jokers for this {bp['action']} refused: {e}")
        return not_followed("refused")
    got = [j.get("label") for j in cards(rpc("gamestate"), "jokers")]
    if got != want:
        return not_followed(f"the row came out {', '.join(got)}")
    return True


def play_cards(bp, gs, log):
    """Puts the hand in the order Best play counted its play in (`arrange_indices`, there only where
    the hand as it sits scores less: the cards to play first, in order, then the kept ones), as a
    player drags them: the game scores the played cards left to right (state_events.lua
    `play_cards_from_highlighted` sorts them by where they sit) and then the held ones (Raised Fist's
    Mult before a Steel card's x1.5). Returns the played cards' new places, None when the hand
    wasn't moved. Where the order isn't one of this hand, or the game refuses it, the play goes as the
    hand sits, counted in `not_followed`. Runs before 2026-12-23 never moved the cards: some of their plays
    scored less than Best play's, three of 412d099's runs lost on a last hand shown as a sure win."""
    places, n = bp.get("arrange_indices") or [], len(bp["indices"])
    if bp["action"] != "play" or not places:
        return None
    hand = cards(gs, "hand")

    def not_followed(why):
        NOT_FOLLOWED.append(f"blind: the cards' order for this play ({why})")
        if VERBOSE:
            print(f"  (not followed: {NOT_FOLLOWED[-1]})")
        return None
    if sorted(places) != list(range(len(hand))) or set(places[:n]) != set(bp["indices"]):
        return not_followed("not this hand's")
    want = [hand[i].get("id") for i in places]
    why = "the hand came out otherwise"
    try:
        rpc("rearrange", hand=places)
    except RpcError as e:
        log.append(f"cards for this play refused: {e}")
        why = "refused"
    # read back whatever it answered: an answer that never came can follow a move made
    # (rearrange.lua sets the order first, then answers)
    got = [c.get("id") for c in cards(rpc("gamestate"), "hand")]
    if got == want:
        return list(range(n))
    not_followed(why)
    return None if got == [c.get("id") for c in hand] else [got.index(i) for i in want[:n]]


def worth(o, a):
    """The advisor ranks every option against keeping the money ("next round" / "skip the
    pack"; a card you hold since 2026-12-24 against holding it). Worth taking: ranked above that and clear of it by more than the ranking's noise
    (the advisor's `beats_keep` on each option; from an older build, which has none, each
    option's `rank` above keeping the money's by more than `tie` of the top's, the advisor's
    `shop_tie`). The same test however hopeless the round: the advisor's ranking has no other
    rule there since 2026-11-19 (advise.rs `rank_options`). An older build's `shop_tie.trouble`
    (it ordered by the score reached when no option got through 20%) is read as that build meant
    it, for the saved moments `tools/botcheck.py` replays: ranked above keeping the money is
    enough.

    Neither is a rule of the bot's own: `beats_keep` is the advisor's own test (advise.rs
    `clearly_better`: the option against keeping the money on the simulated rounds and shops
    both rest on, the register's "Shop ranking" entry in docs/design.md). What the bot
    decides by hand is only which side of a tie to fall on: keeping the money. Both belong to
    the advisor's ranking already; nothing here to move there."""
    options, noise = a.get("options", []), a.get("shop_tie")
    keep = next((i for i, x in enumerate(options) if x["kind"] in ("leave", "skip")), len(options))
    if options.index(o) >= keep:
        return False
    k = options[keep] if keep < len(options) else None
    if k is None or noise is None or noise.get("trouble") or o.get("rank") is None or k.get("rank") is None:
        return True
    # the advisor's own finding, where it gives one (`beats_keep`: above keeping the money by
    # more than its simulated rounds' noise and its margin for what no round shows, advise.rs
    # `clearly_better`)
    if o.get("beats_keep") is not None:
        return bool(o["beats_keep"])
    top = max(x.get("rank") or 0.0 for x in options)
    return o["rank"] - k["rank"] > noise["tie"] * top


# A safety stop for the shop loop, far above any real shop: the bot acts in a shop as long as the
# advisor ranks an action above leaving (`worth`), each action followed by a new analysis
SHOP_GUARD = 50


def shop(sims, log):
    failed = set()  # options the game refused this shop: not tried again
    shop_start = len(NOT_FOLLOWED)
    for n in range(SHOP_GUARD + 1):
        if n == SHOP_GUARD:
            # never in a real shop: rerolls cost more each time and money runs out first
            log.append(f"error in SHOP: {SHOP_GUARD} actions in one shop, left (loop guard)")
            if AGENT:
                AGENT.unasked("shop left at the loop guard")
            break
        was = rpc("gamestate")
        a = analyze(sims, keep="shop")
        gs = rpc("gamestate")
        if gs["state"] != "SHOP":
            return  # (left while it was analysed: the run's loop goes on from where it is)
        if row_moved(a, was, gs):
            log.append("shop: the jokers moved during the analysis, analysed again")
            continue
        money = gs["money"]
        log_shop(a, gs, log)
        rnd = a["rounds"][a["options_round"]] if a.get("rounds") else {}
        now, reach = rnd.get("p_win", 0), rnd.get("reach", 0)
        free = len(cards(gs, "jokers")) < (gs.get("jokers") or {}).get("limit", 5)
        acted, took = False, None
        # (a held tarot that waits for a blind isn't a choice made here: `for_blind`)
        top = next((o for o in a.get("options", []) if not o.get("unaffordable") and not o["label"].startswith("pick ") and not for_blind(o) and worth(o, a)), None)
        if AGENT:
            # the agent's move among those the bot can try (leaving first): not a tarot the bot won't take
            # (`why_not_tarot`, the bot's limit, not the agent's), and one a step refuses isn't offered again
            choices = [o for o in a.get("options", []) if not o.get("unaffordable") and not o["label"].startswith("pick ")
                       and o["kind"] not in ("leave", "hold") and (o["kind"], o.get("key"), o.get("sell_index"), o.get("sell_key")) not in failed
                       and not (o["kind"] == "tarot" and why_not_tarot(o, gs))]
            if not AGENT.numbers:
                choices.sort(key=neutral)  # the game view: the advisor's order would be its ranking
            moves = ["leave the shop"] + [(o["label"] if o["label"].startswith(o["kind"]) else f"{o['kind']} {o['label']}")
                                          + (f" (${o['cost']})" if o.get("cost") else "") + sells(o, a) for o in choices]
            # the advisor's pick among the same moves: what the bot alone would take next, its top or,
            # where that can't be made, the next one `worth` takes (else leaving)
            first = next((o for o in choices if worth(o, a)), None)
            pick = AGENT.choose("shop", a, gs, moves, choices.index(first) + 1 if first else 0,
                                "Moves lists only the moves the bot can carry out."
                                if not AGENT.numbers or (top is not None and top not in choices) else "")
            if pick == 0:
                break
            o = choices[pick - 1]
            live = rpc("gamestate")  # (the choice took a while: act on the shop as it is now)
            if moved(gs, live):
                log.append("shop: moved while the agent chose, analysed again")
                AGENT.note(f"The shop changed before your last move ({moves[pick]}); it wasn't made.")
                failed.clear()
                continue
            gs = live
            try:
                acted = take(o, a, gs, sims, log, force=True)
            except RpcError as e:
                log.append(f"shop {o['label']} failed: {e}")
                acted = None
                AGENT.note(f"Your last move ({moves[pick]}) failed in the game: {e}")
            if acted or moved(gs, rpc("gamestate")):
                failed.clear()  # (the shop is another one now, also after a move that failed half way)
            else:
                failed.add((o["kind"], o.get("key"), o.get("sell_index"), o.get("sell_key")))
                if not AGENT.pending:
                    AGENT.note(f"The bot can't carry out your last move ({moves[pick]}); it's not offered again this shop.")
            continue
        if VERBOSE:
            print(f"  shop ${money} · now {now:.2f} reach {reach:.2f} free slot {free} · " + " | ".join(
                f"{o['kind']} {o['label']} ${o['cost']} p{o['p_win']:.2f} r{o.get('reach') or 0:.2f} L{o.get('long_mult') or 0:.2f}" for o in a.get("options", [])))
        top_err = None
        for o in a.get("options", []):
            if o.get("unaffordable") or o["label"].startswith("pick "):
                continue
            kind, key = o["kind"], o.get("key")
            if (kind, key, o.get("sell_index"), o.get("sell_key")) in failed:
                continue
            try:
                acted = take(o, a, gs, sims, log)
            except RpcError as e:
                log.append(f"shop {o['label']} failed: {e}")
                if o is top and top_err is None:
                    top_err = str(e)
                failed.add((kind, key, o.get("sell_index"), o.get("sell_key")))
                # a step that went through before the refusal (the sale before a buy or use, or a
                # buy before a refused sale/use) moved the jokers, consumables or money: the
                # options' places are stale, so analyse again
                live = rpc("gamestate")
                if moved(gs, live):
                    if o is not top:  # (the top one's refusal is said below)
                        NOT_FOLLOWED.append(f"shop: {kind} {o['label']} ({e})")
                    failed.clear()
                    acted = "changed"
                    break
                gs = live
                continue
            if acted:
                failed.clear()
                took = o
                break
        why = (why_not_tarot(top, gs) if top is not None and top["kind"] == "tarot" else None) or top_err
        miss = f"shop: {top['kind']} {top['label']}{f' ({why})' if why else ''}" if top is not None and took is not top else None
        if miss and miss not in NOT_FOLLOWED[shop_start:]:  # once a shop
            NOT_FOLLOWED.append(miss)
        if not acted:
            break
    arrange_jokers(a, log)
    rpc("next_round")


def log_shop(a, gs, log):
    """One line per shop analysis: the money, the jokers and their stickers, and every option
    as ranked (its `rank` to three significant digits, so the small ranks of a round lost whatever
    you pick still read apart; `*` where `worth` takes it), so where the money went can be read back."""
    noise = a.get("shop_tie") or {}
    js = ", ".join(j["name"] + "".join(f" ({s})" for s in ("rental", "eternal", "debuff") if j.get(s)) for j in a.get("jokers", []))
    opts = " | ".join(f"{'*' if worth(o, a) else ''}{o['kind']} {o['label']} ${o['cost']} r{o.get('rank') or 0:.3g}"
                      f"{' (unaffordable)' if o.get('unaffordable') else ''}" for o in a.get("options", []))
    log.append(f"shop a{gs.get('ante_num')} r{gs.get('round_num')} ${gs['money']} tie {noise.get('tie')} "
               f"· jokers {js or '-'} · {opts}")


def arrange_jokers(a, log):
    """Puts the jokers in the order the advisor scores best (its `order`), as a player drags them:
    on leaving the shop and at each blind select, so each blind is played on the order the advice
    valued (every analysis values the jokers as you'd arrange them, whatever order the game
    holds them in, a blind's too; Best play's order for a single play, `joker_indices`, is set
    before that play: `play_jokers`)."""
    order = a.get("order") or {}
    if order.get("is_current", True) or not order.get("order"):
        return
    names = [j.get("label") for j in cards(rpc("gamestate"), "jokers")]
    idx = []
    for n in order["order"]:
        i = next((k for k, x in enumerate(names) if x == n and k not in idx), None)
        if i is None:
            log.append(f"arrange: no joker named {n}")
            return
        idx.append(i)
    if len(idx) == len(names):
        rpc("rearrange", jokers=idx)
        log.append("arrange " + ", ".join(order["order"]))


def neutral(o):
    """For the agent's game view (`--agent-view game`): its moves in an order that isn't the advisor's
    ranking, by kind as a shop shows them, then by name."""
    kinds = ["joker", "tarot", "planet", "spectral", "card", "voucher", "pack", "reroll", "sell"]
    return (kinds.index(o["kind"]) if o["kind"] in kinds else len(kinds), o["label"])


def sells(o, a):
    """For the agent's moves: the joker an option sells to make room (`sell_key`; a pair's second step's
    too, `then`), which taking it does too."""
    if o["kind"] == "sell":
        return ""
    js, names = a.get("jokers", []), []
    for step in (o, o.get("then") or {}):
        i, key = step.get("sell_index"), step.get("sell_key")
        if key is None:
            continue
        if isinstance(i, int) and not isinstance(i, bool) and 0 <= i < len(js) and js[i].get("key") == key:
            names.append(js[i]["name"])
        else:
            names.append(next((j["name"] for j in js if j.get("key") == key), key))
    return f", selling {' and '.join(names)} to make room" if names else ""


SELL_UNLOCK_POLL_S = 0.15
SELL_UNLOCK_TRIES = 10


def sell_for(o, gs, for_slot=False):
    """Sells the joker the advisor names for this option (`sell_index` / `sell_key`), if any."""
    if o.get("sell_key") is None:
        return False
    if not sell_joker(gs, o, for_slot=for_slot):
        raise RpcError(f"no eligible {o['sell_key']} at place {o.get('sell_index')} to sell")
    return True


def buy_second(o, was, log):
    """The second joker of a pair the advisor ranks as one option (`then`: "A + B"), bought right after
    the first: its own sale made before it, where it names one. `then` names that joker's place in the
    row before the first step (`was`), whose sale and buy move the places, so it's found again by the
    game's own id. A step the game refuses, or a shop that no longer shows the joker, raises: the first
    is bought, so `shop` analyses again and `not_followed` has the pair with the reason."""
    t, gs = o["then"], rpc("gamestate")
    try:
        if index_of_key(gs, "shop", t["key"]) is None:
            raise RpcError("not in the shop")
        if t.get("sell_key") is not None:
            if not can_sell_joker(was, t, for_slot=True):
                raise RpcError(f"no eligible {t['sell_key']} at place {t.get('sell_index')} to sell")
            sold = cards(was, "jokers")[t["sell_index"]].get("id")
            at = next((k for k, j in enumerate(cards(gs, "jokers")) if sold is not None and j.get("id") == sold), None)
            sell_for({**t, "sell_index": at}, gs, for_slot=True)
            gs = rpc("gamestate")
        i = index_of_key(gs, "shop", t["key"])
        if i is None:
            raise RpcError("missing from shop after sale")
        rpc("buy", card=i)
    except RpcError as e:
        raise RpcError(f"1st bought, 2nd {t['key']}: {e}") from e
    log.append(f"buy {o['label']}: 2nd, {t['key']}")


def take(o, a, gs, sims, log, force=False):
    """Acts on one shop option if the bot can and it's worth it (`force`: the agent chose it, worth it or
    not): what it did, or None."""
    kind, key = o["kind"], o.get("key")
    if not key and kind != "reroll" or not (force or worth(o, a)):
        return None
    if kind == "joker":
        i = index_of_key(gs, "shop", key)
        if i is None:
            return None
        was = gs  # (the row the pair's second sale names its place in)
        if sell_for(o, gs, for_slot=True):
            gs = rpc("gamestate")
            i = index_of_key(gs, "shop", key)
            if i is None:
                raise RpcError(f"{key} missing from shop after sale")
        rpc("buy", card=i)
        log.append(f"buy {o['label']}" + (f": 1st, {key}" if o.get("then") else ""))
        if o.get("then"):
            buy_second(o, was, log)
        return "joker"
    if kind == "planet" and held(o):
        use_held(gs, key)
        log.append(f"use {o['label']}")
        return "planet"
    if kind == "planet":
        i = index_of_key(gs, "shop", key)
        if i is None:
            return None
        rpc("buy", card=i)
        gs = rpc("gamestate")
        rpc("use", consumable=len(cards(gs, "consumables")) - 1)
        log.append(f"planet {o['label']}")
        return "planet"
    if kind == "voucher":
        i = index_of_key(gs, "vouchers", key)
        if i is None or "not valued" in o["note"]:
            return None
        rpc("buy", voucher=i)
        log.append(f"voucher {o['label']}")
        return "voucher"
    if kind == "tarot":
        if why_not_tarot(o, gs):
            return None
        was = gs
        if not held(o):
            i = index_of_key(gs, "shop", key)
            if i is None:
                return None
            rpc("buy", card=i)
            gs = rpc("gamestate")
            # (one more than before: you may have held one already, with Showman)
            if [c.get("key") for c in cards(gs, "consumables")].count(key) <= [c.get("key") for c in cards(was, "consumables")].count(key):
                raise RpcError(f"{key} not held after buying it")
            if key in NEEDS_HAND:
                FOR_BLIND.append(key)
                log.append(f"buy {o['label']} for the next blind")
                return "tarot"
            # one that goes on cards: held, and used in the blind Best play names it in
            if key not in TARGET_FREE:
                log.append(f"buy {o['label']} to use in a blind")
                return "tarot"
            # a money card bought to hold (`hold`: The Hermit, Temperance where a shop ahead pays
            # more): kept, and used where its "(you have it)" option clears holding it
            if o.get("hold"):
                log.append(f"buy {o['label']}")
                return "tarot"
        elif index_of_key(gs, "consumables", key) is None:
            return None
        sold = False
        if key in MAKES_JOKER and not free_joker_slot(gs):  # (as it is now, the buy made)
            if not same_row(was, gs):  # (the place to sell is one of the row before the buy)
                raise RpcError("the jokers changed during the buy")
            if not sell_for(o, gs, for_slot=True):
                raise RpcError("needs a free joker slot")
            sold = True
            log.append(f"sell {o['sell_key']} for {o['label']}")
            gs = rpc("gamestate")
            if not free_joker_slot(gs):
                raise RpcError("sale did not free a joker slot")
        # a use the game refuses (no joker it can hit, ...) leaves it held, its price and any sale
        # spent: raised, so `not_followed` has the refusal and `shop` analyses again.
        # Card:sell_card() (card.lua:1591-1635) keeps G.CONTROLLER.locks.selling_card and STOP_USE
        # briefly past sell.lua's return; wait for that transient unlock before counting a refusal.
        try:
            for attempt in range(SELL_UNLOCK_TRIES if sold else 1):
                try:
                    if not use_held(gs, key):
                        raise RpcError(f"no held {key} to use")
                    break
                except RpcError as e:
                    if sold and "cannot be used at this time" in str(e) and attempt + 1 < SELL_UNLOCK_TRIES:
                        time.sleep(SELL_UNLOCK_POLL_S)
                        gs = rpc("gamestate")
                        if not free_joker_slot(gs):
                            raise RpcError("sale did not free a joker slot") from e
                        continue
                    raise
            log.append(f"use {o['label']}")
        except RpcError as e:
            log.append(f"use {o['label']} failed{' after sale' if sold else ''}: {e}")
            raise
        return "tarot"
    if kind == "pack" and key.startswith(("p_buffoon", "p_celestial", "p_arcana", "p_spectral", "p_standard")):
        i = index_of_key(gs, "packs", key)
        if i is None:
            return None
        rpc("buy", pack=i)
        log.append(f"pack {o['label']}")
        open_pack(sims, log)
        return "pack"
    if kind == "sell":
        if not sell_for(o, gs):
            return None
        log.append(o["label"])
        return "sell"
    if kind == "reroll":  # as the advisor ranks it: no count or money floor of the bot's own
        rpc("reroll")
        log.append("reroll")
        return "reroll"
    return None


SUITS = {"S": "♠", "H": "♥", "C": "♣", "D": "♦"}


def card_label(c):
    """A playing card from BalatroBot's gamestate as the advisor labels it (model.rs `Card::label`:
    `K♠ [glass] (foil) <Red seal>`), to find a Standard pack's pick, which has no key of its own."""
    v, m = c.get("value") or {}, c.get("modifier") or {}
    rank = {"T": "10"}.get(v.get("rank"), v.get("rank"))
    s = f"{rank}{SUITS.get(v.get('suit'), '?')}"
    if (m.get("enhancement") or "").lower() == "stone":  # shows no rank or suit
        s = "Stone"
    elif m.get("enhancement"):
        s += f" [{m['enhancement'].lower()}]"
    if m.get("edition"):
        s += f" ({m['edition'].lower()})"
    if m.get("seal"):
        s += f" <{m['seal'].capitalize()} seal>"
    return s


def pack_index(o, gs):
    """The pick's place in the open pack: by key, or a playing card by its label."""
    if o["kind"] != "card":
        return index_of_key(gs, "pack", o.get("key"))
    want = o["label"].removeprefix("pick ")
    return next((i for i, c in enumerate(cards(gs, "pack")) if card_label(c) == want), None)


def pick_from_pack(o, gs, log, targets=None):
    """Takes one pick from the open pack, first selling the joker the advisor names for it (the
    game sells on any screen, card.lua `Card:can_sell_card`; BalatroBot's `sell` needs the
    bot's patched copy, see the docstring); a tarot or spectral that goes on cards, on the ones
    its value names (`targets`). None when taken, else why not, as `not_followed` words it."""
    i = pack_index(o, gs)
    if i is None:
        log.append(f"pack pick: no {o.get('key') or o['label']} in the pack")
        return "pack pick not in the pack"
    needs_room = (
        (o["kind"] == "joker" and o.get("sell_key") is not None)
        or (o.get("key") in MAKES_JOKER and not free_joker_slot(gs))
    )
    sold = False
    if needs_room:
        try:
            sold = sell_for(o, gs, for_slot=True)
            if not sold:
                raise RpcError("no joker named to sell")
        except RpcError as e:
            log.append(f"pack pick's sale failed: {e}")
            return "pack pick needing a sale"
    if sold:
        log.append(f"sell {o['sell_key']} for the pick")
        gs = rpc("gamestate")
        i = pack_index(o, gs)
        if i is None:
            log.append(f"pack pick: {o.get('key') or o['label']} missing after sale")
            return "pack pick refused after its sale"
        if o.get("key") in MAKES_JOKER and not free_joker_slot(gs):
            log.append("pack pick: sale did not free a joker slot")
            return "pack pick refused after its sale"
    try:
        if targets:
            rpc("pack", card=i, targets=target_places(targets, log))
        else:
            rpc("pack", card=i)
    except RpcError as e:
        log.append(f"pack pick failed{' after its sale' if sold else ''}: {e}")
        return "pack pick refused after its sale" if sold else "pack pick refused"
    log.append(o["label"] + (f" on {' '.join(targets['cards'])}" if targets else ""))
    return None


def open_pack(sims, log):
    """Takes the advisor's top pick while it is one the bot follows (a joker, a planet, a tarot or
    spectral, on the cards its value names when it goes on cards, or a Standard pack's playing
    card), else the best one it follows ranked above skipping, else skips. Each time the top pick
    isn't the one taken, `not_followed` says why: a kind the bot doesn't take ("pack: …"), one it
    can't (`why_not_pick`: "not valued", "no cards named", ...), a sale
    it couldn't make ("pack pick needing a sale: …"), a pick the game refused or not found. A pick
    refused after its sale went through skips the pack: the analysis's other sales were named
    for the board before it."""
    for _ in range(5):  # (a Mega pack's two picks, a look at the pack closed, two analyses again)
        gs = rpc("gamestate")
        if gs["state"] != "SMODS_BOOSTER_OPENED":
            return
        a = analyze(sims, keep="pack")
        was, gs = gs, rpc("gamestate")  # (as it is now, the analysis done: a sale is by its places)
        if gs["state"] != "SMODS_BOOSTER_OPENED":
            return
        if row_moved(a, was, gs):
            log.append("pack: the jokers moved during the analysis, analysed again")
            continue
        # (the shop's own options follow the pack's picks where the analysis has them, an agent's run,
        # flagged as the shop's line flags them)
        log.append(f"pack screen ${gs['money']} · " + " | ".join(f"{o['kind']} {o['label']} r{o.get('rank') or 0:.3g}"
                                                                 f"{' (unaffordable)' if o.get('unaffordable') else ''}" for o in a.get("options", [])))
        if VERBOSE:
            print(f"  pack screen {a.get('screen')} · " + " | ".join(f"{o['kind']} {o['label']} {o.get('key')}" for o in a.get("options", [])))
        if AGENT:
            # the picks the bot can make (the kinds and tarots it follows below), skipping first
            opts = a.get("options", [])
            picks = [o for o in opts if o["label"].startswith("pick ") and o["kind"] in ("joker", "planet", "card", "tarot")
                     and not (o["kind"] == "tarot" and why_not_pick(o, a, gs))]
            if not AGENT.numbers:
                picks.sort(key=neutral)
            ahead = opts[:next((i for i, o in enumerate(opts) if o["kind"] == "skip"), len(opts))]
            first = next((o for o in ahead if o in picks), None)
            pick = AGENT.choose("pack", a, gs, ["skip the pack"] + [o["label"] + sells(o, a) for o in picks],
                                picks.index(first) + 1 if first else 0,
                                "Moves lists only the picks the bot can carry out.")
            if pick:
                o = picks[pick - 1]
                live = rpc("gamestate")
                if live["state"] != "SMODS_BOOSTER_OPENED":
                    return
                if moved(gs, live) or pack_index(o, live) != pack_index(o, gs):
                    log.append("pack: moved while the agent chose, analysed again")
                    AGENT.note(f"The pack changed before your last pick ({o['label']}); it wasn't made.")
                    continue
                gs = live
                why = pick_from_pack(o, gs, log, targets_of(a, o.get("key")) if o["kind"] == "tarot" else None)
                if why:
                    AGENT.note(f"Your last pick ({o['label']}) wasn't made: {why}.")
                continue
            if rpc("gamestate")["state"] == "SMODS_BOOSTER_OPENED":
                log.append("skip the pack")
                rpc("pack", skip=True)
            return
        took, why_not, first = None, None, None
        opts = a.get("options", [])
        # A card you hold the advice would use first. Since 2026-12-22 the advice lists those after
        # the pack's picks and the skip, with the shop behind the pack, whose own screen comes next
        # and is followed there; a tag's pack, opened at the blind select (a blind waits to be
        # selected, which none does in a shop), has no shop behind it, so none comes: said here
        # (picks worth less than the skip come between it and them)
        # (one that needs cards in hand can't be used in a pack that deals none: it waits for a blind)
        waits = lambda o: o["kind"] == "tarot" and held(o) and needs_cards(o.get("key")) and not cards(gs, "hand")
        beside = [o for o in opts[next((i for i, o in enumerate(opts) if o["kind"] == "skip"), len(opts)) + 1:]
                  if not o["label"].startswith("pick ") and not waits(o)]
        if beside and held(beside[0]) and beside[0].get("beats_keep") and at_blind_select(gs):
            first = f"held, BalatroBot can't use it with a pack open: {beside[0]['kind']} {beside[0]['label']}"
        for o in opts:
            if o["kind"] == "skip":
                break
            if not o["label"].startswith("pick "):
                # (an older build's list: held cards among the picks) one ranked above every
                # pick: the game would let you use it here, BalatroBot's `use` only in a blind or
                # a shop (use.lua `requires_state`)
                if held(o) and first is None and why_not is None and not o.get("unaffordable") and not waits(o):
                    first = f"held, BalatroBot can't use it with a pack open: {o['kind']} {o['label']}"
                continue
            if o["kind"] not in ("joker", "planet", "card", "tarot"):
                why = "pack"  # a kind the bot doesn't take
            elif o["kind"] == "tarot" and (w := why_not_pick(o, a, gs)):
                why = w
            else:
                why = pick_from_pack(o, gs, log, targets_of(a, o.get("key")) if o["kind"] == "tarot" else None)
                if why is None:
                    took = o
                    break
            if why_not is None:
                why_not = f"{why}: {o['kind']} {o['label']}"
            if why == "pack pick refused after its sale":
                break  # the other picks' sales were named for the board before this one: skip
            if why != "pack":
                was, gs = gs, rpc("gamestate")
                if gs["state"] != "SMODS_BOOSTER_OPENED":  # a refused pick still closed the pack
                    break
                if not same_row(was, gs):  # the other picks' sales were named for the row before
                    log.append("pack: the jokers changed during a refused pick")
                    break
        NOT_FOLLOWED.extend(w for w in (first, why_not) if w is not None)
        if took is None:
            gs = rpc("gamestate")
            if gs["state"] == "SMODS_BOOSTER_OPENED":
                log.append("skip the pack")
                rpc("pack", skip=True)
            return
    # still open after that many looks (an agent's pick refused each time): never left open under
    # the shop's next move
    if rpc("gamestate")["state"] == "SMODS_BOOSTER_OPENED":
        log.append("skip the pack (loop guard)")
        if AGENT:
            AGENT.unasked("pack skipped at the loop guard")
        rpc("pack", skip=True)


# Tags whose value in skip-or-play is a pick the bot doesn't make yet (none since 2026-11-15:
# Charm's and Ethereal's packs, valued as their best pick with its targets, advise.rs's
# skip-or-play block, are opened and picked from as `open_pack` follows them). A tag the advisor
# doesn't value at all (`valued` false) gets no verdict ("not modelled", since 2026-11-17), so
# the bot plays, but where the Juggle Tags held for the boss put skipping ahead without the tag:
# "skip", followed as any other.
TAGS_NOT_FOLLOWED = {}


LOST_SIMS = 300  # the live page's rounds


def the_skip(a):
    """The skip-or-play of the blind on deck, {} with none."""
    return next((b["skip"] for b in a.get("blinds", []) if b.get("state") == "Select" and b.get("skip")), {})


def on_more_rounds(sims, a, log):
    """A blind select where playing has no chance through this ante, read once more on the page's rounds:
    a chance is told from none at three wins in the rounds, 3% on the bot's 100, which one of 5%
    misses one time in eight and one of 1.7% passes one time in four (gap 39). The second answer is
    followed, by the bot's own line (`by_own_line`), and is the one kept and the one an LLM player
    reads. `a` as it is where the tag has no value (no verdict either way), or the second reading
    fails or is cut short (a deadline, a budget)."""
    s, line = the_skip(a), 3 / sims - 1e-9
    if not s.get("valued") or s["play_survive"] >= line or sims >= LOST_SIMS or a.get("time_limit"):
        return a
    path = KEPT and KEPT.with_suffix(".advice.json")
    first, limited = path.read_text() if path and path.exists() else None, len(TIME_LIMITED)
    try:
        more = analyze(LOST_SIMS, again=KEPT)
        says = "cut short" if more.get("time_limit") or not the_skip(more) else None
    except RuntimeError as e:
        says = f"failed: {e}"
    if says:
        log.append(f"blind: playing nearly lost on {sims} rounds; the reading on {LOST_SIMS} {says}")
        del TIME_LIMITED[limited:]  # (an answer not followed)
        if first:
            path.write_text(first)
        return a
    ours, told = by_own_line(more, line), the_skip(more)["verdict"]
    log.append(f"blind: playing nearly lost on {sims} rounds ({s['verdict']}), read on {LOST_SIMS}: {told}"
               + (f" on {the_skip(ours)['refused']}, no real chance: play" if the_skip(ours).get("refused") else ""))
    return ours


def by_own_line(a, line):
    """The page's rounds tell 1% from none; the bot still wants `line` (3%), a heuristic of its own: with neither
    side there the ante is nearly lost and it plays, as the owner does with no real chance (2026-12-07), and
    a skip under it is refused (`refused`: its chance, counted in `not_followed`)."""
    a = copy.deepcopy(a)
    s = the_skip(a)
    if s["skip_survive"] < line and (s["verdict"] == "skip" or s["play_survive"] < line):
        if s["verdict"] == "skip":
            s["refused"] = f"{s['skip_survive']:.1%}"
        s["verdict"], s["lost"] = "play", s["play_survive"] < line
    return a


def blind_select(args, log, skips, a=None):
    """Skips the blind on deck when the advisor's skip-or-play says skip (the blind's `skip`:
    `verdict` skip, play, close, or "not modelled" for a tag it doesn't value), else
    selects it; "close" and "not modelled" play. A skip whose tag is valued as a pick the bot
    can't make (`TAGS_NOT_FOLLOWED`) plays instead, counted in `not_followed`, as does a blind
    whose analysis failed. With `--never-skip` (a measurement's baseline: what skipping
    gains, on the same commit) it plays every blind, the verdict still logged and a skip it
    passes up marked "never-skip". `a` is an analysis of this screen already made (the Ante 2
    check's)."""
    if a is None:
        try:
            a = analyze(args.sims, keep="blind")
        except RuntimeError as e:
            log.append(f"blind: analysis failed, played: {e}")
            NOT_FOLLOWED.append("blind: analysis failed, played")
            if AGENT:
                AGENT.unasked("blind played, its analysis failed")
            rpc("select")
            return
    a = on_more_rounds(args.sims, a, log)
    # the jokers as the advice valued them (outside a blind it values them as you'd arrange
    # them: gap 26), before the blind is played; a pack a skip tag opened at the last blind
    # select leaves its pick at the right end, with no shop to leave in between
    arrange_jokers(a, log)
    gs = rpc("gamestate")
    b = next((b for b in a.get("blinds", []) if b.get("state") == "Select" and b.get("skip")), None)
    if b is None:
        on_deck = next((x for x in a.get("blinds", []) if x.get("state") == "Select"), {})
        if on_deck.get("slot") != "Boss":
            log.append(f"blind: no skip-or-play for {on_deck.get('slot')}, played")
            if AGENT:
                AGENT.unasked("blind played, the advice gave no skip to choose")
        rpc("select")
        return
    s, tag = b["skip"], b.get("skip_tag") or {}
    # what the verdict compares (the next ante counted at least three wins in its rounds; since
    # 2026-12-04 the long run's square root with the next ante's strength, the shop ranking's
    # measure, and ± the two's standard error); an advisor older than 2026-11-17 doesn't give
    # it: the plain products
    pv = s.get("play_value", s["play_survive"] * s["play_next"] * s["play_long"])
    sv = s.get("skip_value", s["skip_survive"] * s["skip_next"] * s["skip_long"])
    st = f" str {s['skip_strength']:.3f}" if "skip_strength" in s else ""
    err = f" ±{s['error']:.3f}" if "error" in s else ""
    log.append(f"blind a{gs.get('ante_num')} {b.get('slot')} {tag.get('name')}: {s['verdict']} · play {s['play_survive']:.2f}"
               f"×{s['play_next']:.2f} long {s['play_long']:.3f}={pv:.3f} skip {s['skip_survive']:.2f}×{s['skip_next']:.2f}"
               f" long {s['skip_long']:.3f}{st}={sv:.3f}{err} · {s['tag']}{' · ' + s['held'] if s.get('held') else ''}{' · the ante nearly lost either way' if s.get('lost') and s.get('valued') else ''}")
    if AGENT:
        # the advisor bot's own move for comparison: skip on a skip verdict whose tag it follows
        followed = s["verdict"] == "skip" and not TAGS_NOT_FOLLOWED.get(tag.get("key"))
        pick = AGENT.choose("blind", a, gs, [f"play the {b.get('slot')} blind", f"skip it for the {tag.get('name')}"],
                            1 if followed else 0, AGENT.blind_text(a, b))
        if pick == 0:
            rpc("select")
            return
        rpc("skip")
        skips.append([gs.get("ante_num"), b.get("slot"), tag.get("key")])
        return
    if s["verdict"] != "skip":
        if s.get("refused") and not getattr(args, "never_skip", False):
            NOT_FOLLOWED.append(f"blind: skip under the bot's line ({s['refused']} through the ante)")
        rpc("select")
        return
    if getattr(args, "never_skip", False):  # (tools/botcheck.py's replay passes only sims)
        log.append(f"blind: never-skip, played {b.get('slot')} (skip for {tag.get('name')})")
        rpc("select")
        return
    why = TAGS_NOT_FOLLOWED.get(tag.get("key"))
    if why:
        NOT_FOLLOWED.append(f"blind: skip {b.get('slot')} for {tag.get('name')} ({why})")
        rpc("select")
        return
    rpc("skip")
    skips.append([gs.get("ante_num"), b.get("slot"), tag.get("key")])
    # a tag that opens a pack (Buffoon, Meteor, ...) does so a moment after the skip: the loop's
    # `settled` waits for it (the skip's tag events are queued before BalatroBot's `skip`
    # answers: button_callbacks.lua `skip_blind`'s immediate event runs ahead of skip.lua's check)


def settled():
    """The game's state once no blocking event is queued (the patched `save` waits for that, at
    most 5 s). At a blind select a skip tag's pack may still be on its way: each time the screen
    comes to the blind select (from the shop, a pack closing, a skip, a boss reroll) the game
    applies the next tag that opens one (game.lua `Game:update_blind_select`, button_callbacks.lua
    `end_consumeable`, `skip_blind`, `reroll_boss`), queued behind its 0.4 s flourish (tag.lua `Tag:yep`), so with two Double Tags
    held a Meteor Tag opens three packs in a row (BAVANG24). The bot read the blind select between
    them, and the next pack opened under its analysis ("select requires BLIND_SELECT")."""
    rpc("save", path=WIN_STATE)
    return rpc("gamestate")


CASH_OUT_SAVES = 6  # settled saves to wait for the round's payout, each at most 5 s


def round_dollars(path):
    """The round's payout as a saved state holds it (`G.GAME.current_round.dollars`), None if it
    can't be read."""
    try:
        raw = zlib.decompress(path.read_bytes(), -15).decode()
    except (OSError, zlib.error, UnicodeDecodeError):
        return None
    i = raw.find('["current_round"]={')
    if i < 0:
        return None
    depth = 0  # only current_round's own key, not one in a table inside it
    for m in re.finditer(r'[{}]|\["dollars"\]=(-?\d+)', raw[i + len('["current_round"]='):]):
        if m.group(0) == "{":
            depth += 1
        elif m.group(0) == "}":
            depth -= 1
            if depth == 0:
                return None
        elif depth == 1:
            return int(m.group(1))
    return None


def cash_out(log):
    """Cashes out once the round's payout rows have run. BalatroBot's `play` answers at the round's
    end once the first payout row is drawn and a Cash Out button exists, but from the second round
    the button it finds can be the round before's: that button's UIBox is tied to the payout panel
    by `major`, not as its child, so it stays in G.I.UIBOX (common_events.lua `add_round_eval_row`,
    its 'bottom' row). `cash_out` then paid `G.GAME.current_round.dollars` (button_callbacks.lua
    `G.FUNCS.cash_out`) before the 'bottom' row's event set it to this round's total: every round
    from the second paid the round before's total, an Ante 1 Investment Tag's $25 a round late
    (BAVANG15, a shop at $2 where the game held $33 to pay; every bot run before 2026-12-05).
    coder/balatrobot#231 reports the race, open. The rows are all queued before the first is drawn
    (state_events.lua `G.FUNCS.evaluate_round`; game.lua `Game:update_round_eval` before it), so
    the patched `save`'s wait for no blocking event covers them. Logged when the money paid isn't
    the total the game then holds (`cash-out paid ...`): late, the 'bottom' row would set it after
    the payout."""
    for _ in range(CASH_OUT_SAVES):
        if (rpc("save", path=WIN_STATE) or {}).get("settled"):
            break
    else:
        log.append(f"cash-out: the round's payout not settled after {CASH_OUT_SAVES * 5} s")
    before = rpc("gamestate")["money"]
    rpc("cash_out")
    gs = settled()
    due = round_dollars(STATE)
    paid = gs["money"] - before
    if gs["state"] == "SHOP" and due is not None and paid != due:
        log.append(f"cash-out paid ${paid}, the round's total ${due}")
        print(f"  {log[-1]}")
    elif VERBOSE:
        print(f"  cash out ${paid} (the round's total ${due})")


def won(gs):
    """The game sets `G.GAME.won` at the end of the win ante's boss round whether it was beaten
    or not (state_events.lua `end_round`): a loss there is a game over with it set."""
    return bool(gs.get("won")) and gs["state"] != "GAME_OVER"


def windows_games():
    """The game's processes on Windows, {pid: resident MB}, from tasklist (its memory column is
    the working set, in K, with the locale's thousands separator)."""
    out = subprocess.run(["tasklist", "/FO", "CSV", "/NH", "/FI", "IMAGENAME eq Balatro.exe"],
                         capture_output=True, text=True, errors="replace").stdout
    games = {}
    for line in out.splitlines():
        f = [x.strip('"') for x in line.split('","')]
        if len(f) >= 5 and f[0].lower() == "balatro.exe":
            games[int(f[1])] = int(re.sub(r"\D", "", f[4]) or 0) // 1024
    return games


def game_pids():
    """The game's own process (Linux /proc: its executable, not the Steam and Proton wrappers
    that wait for it, nor a shell whose command line names it)"""
    if WINDOWS:
        return list(windows_games())
    pids = []
    for d in pathlib.Path("/proc").iterdir():
        try:
            argv0 = (d / "cmdline").read_bytes().split(b"\0")[0] if d.name.isdigit() else b""
            # natively only LÖVE's own process: a Balatro.exe is then the owner's game (or a Steam one)
            if (argv0 == str(NATIVE_DIR / "love/bin/love").encode() if NATIVE else argv0.endswith(b"Balatro.exe")):
                pids.append(int(d.name))
        except OSError:
            pass
    return pids


def other_bots(*scripts):
    """What of these tools (`botrun.py`, `livecheck.py`) runs on this PC beside this process, as (pid,
    command): the native game, its port and Profile 3 take one at a time, and a tool holds the profile
    for some seconds before its game is up and after it closes."""
    found = []
    for d in [] if WINDOWS else pathlib.Path("/proc").iterdir():
        try:
            argv = (d / "cmdline").read_bytes().decode(errors="replace").split("\0") if d.name.isdigit() and int(d.name) != os.getpid() else [""]
        except OSError:
            continue
        if "python" in argv[0] and any(a.rsplit("/", 1)[-1] in scripts for a in argv[1:4]):
            found.append((int(d.name), " ".join(argv).strip()))
    return found


def game_rss_mb():
    """The game's resident memory (Linux, Windows; None elsewhere). The bot's modded game grows by about
    0.6-3.1 GB by a run's end from a fresh start (11.9 GB after 19 runs in one session, 2026-10-29)."""
    if WINDOWS:
        return next(iter(windows_games().values()), None)
    try:
        for pid in game_pids():
            kb = next(l for l in pathlib.Path(f"/proc/{pid}/status").read_text().splitlines() if l.startswith("VmRSS"))
            return int(kb.split()[1]) // 1024
    except (OSError, StopIteration, ValueError):
        pass
    return None


# The game launched with the bot's mods, as balatro-agent's tools/bot.sh `start` does (adapted
# from it: the launch only; bot.sh sets Profile 3 and backs up the owner's settings, which a
# restart in the bot's session leaves as they are). On Windows and natively botrun also starts and
# stops the game itself (`start_game`): there is no bot.sh there. Natively the game's save folder
# is LÖVE's (~/.local/share/love/Balatro), this machine's own, and the mods are NATIVE_DIR/BotMods.
if NATIVE:
    APPDATA = HOME / ".local/share/love/Balatro"
else:
    APPDATA = pathlib.Path(os.environ.get("APPDATA", HOME / "AppData/Roaming")) / "Balatro"
# The bot's own save folder, BalatroBot beside Balatro, once its profile is copied there: the bot's
# mods (BotMods/bav-bench) then switch the game to it, which Steam Cloud doesn't sync and the
# owner's game never reads. The mods stay in Balatro/BotMods (Windows) or NATIVE_DIR.
MODS_HOME = APPDATA


def own_save_folder():
    """On Windows, where the game is Steam's and Steam Cloud syncs its Balatro folder, botrun makes
    the bot's own folder the first time: the bot's Profile 3 (profile.jkr, meta.jkr) and a
    settings.jkr on profile 3 copied into BalatroBot. Natively there's no Steam Cloud to keep off,
    and on Linux with Steam bot.sh's machine has its copy already, so nothing is made there."""
    own = APPDATA.parent / "BalatroBot"
    if not WINDOWS or (own / "3" / "profile.jkr").exists() or not (APPDATA / "3" / "profile.jkr").exists():
        return
    (own / "3").mkdir(parents=True, exist_ok=True)
    for f in ("profile.jkr", "meta.jkr"):
        if (APPDATA / "3" / f).exists():
            shutil.copy2(APPDATA / "3" / f, own / "3" / f)
    if (APPDATA / "settings.jkr").exists():
        text = zlib.decompress((APPDATA / "settings.jkr").read_bytes(), -15).decode()
        text = re.sub(r'\["profile"\]=\d+', '["profile"]=3', text)
        c = zlib.compressobj(9, zlib.DEFLATED, -15)
        (own / "settings.jkr").write_bytes(c.compress(text.encode()) + c.flush())
    print(f"  (made the bot's own save folder {own}: its Profile 3 copied, off Steam Cloud)")


own_save_folder()
if (APPDATA.parent / "BalatroBot" / "3" / "profile.jkr").exists():
    APPDATA = APPDATA.parent / "BalatroBot"
if WINDOWS:
    BOT_MODS = str(MODS_HOME / "BotMods")
elif NATIVE:
    BOT_MODS = str(NATIVE_DIR / "BotMods")
else:
    BOT_MODS = r"C:\users\steamuser\AppData\Roaming\Balatro\BotMods"
BOT_PROFILE = 3
FRESH_MB = 1000  # a game just started holds ~0.6 GB


def windows_game_exe():
    """The installed game on Windows: BALATRO_EXE when it's an installed game (Lovely's
    version.dll beside it), else Steam's library from the registry."""
    exe = pathlib.Path(os.environ.get("BALATRO_EXE", ""))
    if exe.name.lower() == "balatro.exe" and (exe.parent / "version.dll").exists():
        return exe
    steam = pathlib.Path(r"C:\Program Files (x86)\Steam")
    try:
        import winreg
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\Valve\Steam") as k:
            steam = pathlib.Path(winreg.QueryValueEx(k, "SteamPath")[0])
    except OSError:
        pass
    libraries = [steam]
    vdf = steam / "steamapps/libraryfolders.vdf"
    if vdf.exists():
        libraries += [pathlib.Path(p.replace("\\\\", "\\")) for p in re.findall(r'"path"\s+"([^"]+)"', vdf.read_text(errors="replace"))]
    for lib in libraries:
        exe = lib / "steamapps/common/Balatro/Balatro.exe"
        if exe.exists():
            return exe
    sys.exit("no installed Balatro.exe with Lovely's version.dll found (BALATRO_EXE, Steam's libraries)")


def settings_profile(profile=None):
    """The profile the game opens (settings.jkr's `profile`, the save's raw deflate as the game
    writes it, misc_functions.lua `compress_and_save`); with `profile`, sets it first and returns
    the one it replaced."""
    path = APPDATA / "settings.jkr"
    raw = zlib.decompress(path.read_bytes(), -15).decode()
    m = re.search(r'\["profile"\]=(\d+)', raw)
    was = int(m.group(1)) if m else 1
    if profile is not None and profile != was:
        raw = raw.replace(m.group(0), f'["profile"]={profile}') if m else raw.replace("return {", f'return {{["profile"]={profile},', 1)
        c = zlib.compressobj(9, zlib.DEFLATED, -15)
        path.write_bytes(c.compress(raw.encode()) + c.flush())
    return was


def close_game():
    """Closes the game (asked to quit, then forced after 20 s)."""
    import signal
    for pid in game_pids():
        if WINDOWS:
            subprocess.run(["taskkill", "/PID", str(pid)], capture_output=True)
        else:
            try:
                os.kill(pid, signal.SIGTERM)
            except OSError:
                pass
    t = time.monotonic()
    while game_pids() and time.monotonic() - t < 20:
        time.sleep(0.5)
    for pid in game_pids():
        if WINDOWS:
            subprocess.run(["taskkill", "/F", "/PID", str(pid)], capture_output=True)
        else:
            try:
                os.kill(pid, signal.SIGKILL)
            except OSError:
                pass
    time.sleep(3)


def lowest_priority(pid):
    """Linux: the lowest CPU priority for an analysis or the game botrun started, each in a
    session of its own, so the owner's own programs come first. A nice level alone doesn't do it:
    Linux first shares the CPU between sessions (autogroups, /proc/sys/kernel/sched_autogroup_enabled)
    and orders by nice only inside one, so the session's nice is set too; botrun's own session is
    left alone (it's the shell's it was started from). Seen 2026-12-04 on the main PC: a bot series
    started from a Claude shell (nice -8, so `nice -n 10` gave 2) took as much CPU as WoW beside
    it. A slower analysis changes no answer without --deadline."""
    if WINDOWS:
        return
    try:
        os.setpriority(os.PRIO_PROCESS, pid, 19)
    except OSError:
        pass
    for _ in range(10):  # the kernel takes one session's nice change in 0.1 s (EAGAIN)
        try:
            pathlib.Path(f"/proc/{pid}/autogroup").write_text("19")
            return
        except OSError as e:
            if e.errno != errno.EAGAIN:
                return
            time.sleep(0.15)


def launch_game():
    """Starts the game with the bot's mods. On Windows the game's own exe, which finds Steam
    through its steam_appid.txt (Lovely's version.dll beside it loads the --mod-dir), in a console
    of its own: Lovely shows its log there, as a normal launch does."""
    if WINDOWS:
        exe = windows_game_exe()
        subprocess.Popen([str(exe), "--mod-dir", BOT_MODS], cwd=str(exe.parent),
                         creationflags=subprocess.CREATE_NEW_CONSOLE | subprocess.CREATE_NEW_PROCESS_GROUP)
    elif NATIVE:
        exe = native_game_exe()
        # SDL's offscreen driver: no window at all (headless alone opens one at boot, then shrinks
        # it), and so no pointer over the game either; it still renders on the GPU
        env = dict(os.environ, LD_LIBRARY_PATH=str(NATIVE_DIR / "love/lib"),
                   LD_PRELOAD=str(NATIVE_DIR / "liblovely.so"), BALATROBOT_HEADLESS="1",
                   SDL_VIDEODRIVER="offscreen")
        # OpenAL's silent device: a machine with no sound device (Colab, cloud sessions) gave the
        # game none, its music then never "played", and each frame the game restarted every music
        # track, reading and decoding them from Balatro.exe (MODULATE, functions/misc_functions.lua):
        # ~10 of a run's 11 minutes on Colab, 2026-12-19. The bot plays muted anyway.
        env.setdefault("ALSOFT_DRIVERS", "null")
        if pathlib.Path("/dev/dxg").exists():
            env["GALLIUM_DRIVER"] = "d3d12"  # WSL: the GPU through Direct3D 12, not llvmpipe on the CPU
        wait_port_free()
        with open(NATIVE_DIR / "game.log", "w") as log:
            game = subprocess.Popen([str(NATIVE_DIR / "love/bin/love"), str(exe), "--mod-dir", BOT_MODS], cwd=str(exe.parent),
                                    env=env, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
        lowest_priority(game.pid)
    else:
        # Lovely's console off under Proton: its window popped up at boot, and from 2026-11-02 10:55
        # Lovely hung writing to it (its log stopped at the 5th line, five launches) until disabled
        subprocess.Popen(["steam", "-applaunch", "2379780", "--mod-dir", BOT_MODS, "--disable-console"],
                         stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)


STEAM_EXE = HOME / ".steam/debian-installation/steamapps/common/Balatro/Balatro.exe"


def native_game_exe():
    """BALATRO_EXE, else Steam's copy where there is one (the main PC: the same file Steam runs)."""
    exe = pathlib.Path(os.environ.get("BALATRO_EXE") or (STEAM_EXE if STEAM_EXE.exists() else ""))
    if exe.name != "Balatro.exe" or not exe.exists():
        sys.exit("set BALATRO_EXE to the game file (vault advisor-second-machine.md)")
    return exe


def wait_port_free(s=90):
    """Linux: waits until no socket holds BalatroBot's port. A game started while the last one's
    connections linger finds it taken and runs without its API ("Failed to bind", seen 2026-11-02)."""
    port = ":%04X " % int(API.rsplit(":", 1)[1])
    t = time.monotonic()
    while time.monotonic() - t < s:
        held = any(port in line.split()[1] + " " for f in ("/proc/net/tcp", "/proc/net/tcp6")
                   if os.path.exists(f) for line in open(f).read().splitlines()[1:])
        if not held:
            return
        time.sleep(1)


def wait_for_bot(s=180):
    t = time.monotonic()
    while time.monotonic() - t < s:
        try:
            rpc("health")
            return time.monotonic() - t
        except Exception:
            time.sleep(2)
    return None


def check_native_luajit():
    """Natively, the LuaJIT the game loads (or will) must be the Windows game's own 2.0.5 (the
    docstring): the one in native/love/lib, and any a running game has mapped."""
    libs = {str(NATIVE_DIR / "love/lib/libluajit-5.1.so.2")}
    for pid in game_pids():
        try:
            maps = pathlib.Path(f"/proc/{pid}/maps").read_text()
        except OSError:
            continue
        libs |= {line.split(None, 5)[5] for line in maps.splitlines()
                 if len(line.split(None, 5)) == 6 and "libluajit" in line}
    for lib in libs:
        try:
            ok = b"LuaJIT 2.0.5" in pathlib.Path(lib).read_bytes()
        except OSError:  # replaced on disk since the game loaded it (" (deleted)")
            ok = False
        if not ok:
            sys.exit(f"{lib} isn't LuaJIT 2.0.5, the Windows game's: with LÖVE's own the runs aren't "
                     "the main PC's (the docstring); the vault's advisor-second-machine.md says how to build "
                     "it (close a game started with another first)")


def start_game():
    """What bot.sh `start` does on Linux with Steam, on Windows and natively: the game on the bot's
    profile with its mods, waited for until BalatroBot answers. Returns the profile settings.jkr
    had, for `stop_game`."""
    if NATIVE:
        needs = (pathlib.Path(BOT_MODS) / "Balatrobot", NATIVE_DIR / "liblovely.so", APPDATA / str(BOT_PROFILE))
        note = "advisor-second-machine.md"
    else:
        needs = (pathlib.Path(BOT_MODS) / "Balatrobot", windows_game_exe().parent / "version.dll")
        note = "advisor-windows-laptop.md"
    for need in needs:
        if not need.exists():
            sys.exit(f"missing {need}: the vault's {note} says how the bot is set up")
    if game_pids():
        sys.exit("Balatro is running without BalatroBot answering: close it first (the bot starts its own)")
    was = settings_profile(BOT_PROFILE)
    launch_game()
    s = wait_for_bot()
    if s is None:
        close_game()
        settings_profile(was)
        sys.exit("BalatroBot didn't answer within 3 minutes of starting the game")
    print(f"  (game started on profile {BOT_PROFILE} in {s:.0f} s)")
    return was


def stop_game(was):
    """What bot.sh `stop` does: closes the game and gives the game back the profile it had."""
    close_game()
    settings_profile(was)
    print(f"  (game closed, profile {was} restored)")


STEAM_LOG = pathlib.Path.home() / ".steam/steam/logs/console_log.txt"
STEAM_WAIT_S = 3600  # how long a restart waits on Steam (offline, or a dialog) before the series stops
STEAM_PASSING = ("ShowInterstitials", "CreatingProcess")  # prompts every launch logs and passes at once
STEAM_HELD_S = 20  # a prompt still open after this long holds the launch (a dialog, a shader update)


def steam_log_tail(size=2_000_000):
    """The last `size` bytes of Steam's console log (Linux) as lines; [] where there's none."""
    try:
        with open(STEAM_LOG, "rb") as f:
            f.seek(0, 2)
            f.seek(max(0, f.tell() - size))
            return f.read().decode("utf-8", "replace").splitlines()
    except OSError:
        return []


def steam_log_since(t0, lines=None):
    """Steam's console log lines written at or after the wall-clock time `t0`. Each line starts
    "[YYYY-MM-DD HH:MM:SS]", local time, so they compare as strings."""
    since = time.strftime("[%Y-%m-%d %H:%M:%S]", time.localtime(t0))
    return [l for l in (steam_log_tail() if lines is None else lines) if l[:21] >= since]


def steam_offline():
    """Whether Steam's latest logon line is a failure: after a suspend it can take minutes to log on
    again ("LogonFailure No Connection"), and a game launched meanwhile stops at its Cloud sync
    ("syncfailed") and waits for a click. A logon logs "post-logon"."""
    for l in reversed(steam_log_since(time.time() - 6 * 3600)):
        if "post-logon" in l:
            return False
        if "LogonFailure" in l:
            return True
    return False


def steam_held(launched, lines=None):
    """What Steam holds the game's launch on, if anything: the launch's last "waiting for user
    response to <stage> <detail>" since `launched` with no "continues with user response" after it,
    open for STEAM_HELD_S, and not one of the prompts every launch passes (STEAM_PASSING). None
    where nothing holds it."""
    last, at = None, None
    for l in steam_log_since(launched, lines):
        if "2379780" not in l:
            continue
        if "waiting for user response to" in l:
            last, at = l.split("waiting for user response to", 1)[1].strip(), l[1:20]
        elif "continues with user response" in l:
            last = None
    if not last or last.split()[0] in STEAM_PASSING:
        return None
    opened = time.mktime(time.strptime(at, "%Y-%m-%d %H:%M:%S"))
    return last if time.time() - opened >= STEAM_HELD_S else None


def restart_game():
    """Closes the bot's game and starts it again (Linux with Steam, Windows, natively), so a run
    starts from a fresh game: the modded game grows as it plays. False where it can't. On Linux
    with Steam it waits for Steam to be logged on before launching; when Steam holds the launch on
    a prompt (a Cloud sync that failed or conflicts, a shader update) it says which and waits, up to
    STEAM_WAIT_S, launching again every 2 minutes: a dialog cancelled lets the next launch through,
    one still open ignores it."""
    if GAME == "steam" and not shutil.which("steam"):
        return False
    close_game()
    if WINDOWS or NATIVE:
        settings_profile(BOT_PROFILE)  # the game saves its settings as it quits
    else:
        t = time.monotonic()
        if steam_offline():
            print("  (Steam is offline, e.g. just after a suspend: waiting for it to log on)")
            while steam_offline() and time.monotonic() - t < STEAM_WAIT_S:
                time.sleep(10)
            if steam_offline():
                sys.exit(f"Steam didn't log on within {STEAM_WAIT_S // 60} minutes")
            print(f"  (Steam logged on after {time.monotonic() - t:.0f} s)")
    launched = time.time()
    launch_game()
    t = relaunched = time.monotonic()
    told = None
    while True:
        try:
            rpc("health")
            print(f"  (game restarted in {time.monotonic() - t:.0f} s)")
            return True
        except Exception:
            time.sleep(2)
        held = None if WINDOWS or NATIVE else steam_held(launched)
        if held and held != told:
            told = held
            print(f"  (Steam holds the game's launch on: {held}. In Steam, answer it: a Cloud sync that failed"
                  " (Retry, or cancel it), a conflict (Keep local), a shader update (wait, or Skip);"
                  " the series goes on once the game answers)", flush=True)
        if told and time.monotonic() - relaunched > 120:
            relaunched = time.monotonic()
            launch_game()  # ignored while the dialog is open; goes through once it's cancelled
        if time.monotonic() - t > (STEAM_WAIT_S if told else 180):
            break
    sys.exit("the game didn't come back after a restart" + (f" (Steam held it on {told} for an hour)" if told else " within 3 minutes"))


def bench_settings(args, p):
    """`--bench`'s fixed settings over whatever else was given; a run on a checkout with changes
    isn't the commit's, so it refuses one."""
    c = commit()
    if not c or c.endswith("+"):
        p.error("--bench runs on a commit: this checkout has changes to tracked files (commit or stash them)")
    seeds = list(dict.fromkeys(s.strip() for s in args.seeds.split(",") if s.strip()))
    import bench_data  # only here: tools/botcheck.py loads this file alone at a past commit
    if why := bench_data.bench_error(seeds):
        p.error(f"--bench plays {why}")
    args.bench_decks = bench_data.bench_seeds(seeds)
    args.seeds = ",".join(seeds or args.bench_decks)
    args.repeat, args.deck, args.stake, args.sims = 1, args.bench_decks[args.seeds.split(",")[0]], "GOLD", 100
    args.advisor_seed, args.deadline, args.restart_below = 42, None, 0.0
    # (a budget is the one setting it takes: its series apart, by label)
    args.label = f"bench-gold-{c}" + (f"-{args.budget}" if args.budget else "") + ("-noskip" if args.never_skip else "")
    if args.strategy == "agent":  # an LLM's batch, a series of its own
        if args.budget or args.never_skip or args.resume:
            p.error("--bench --strategy agent takes no --budget, --never-skip or --resume")
        import agent_play
        args.label = agent_play.bench_label(c, args.agent_model, args.agent_thinking, args.agent_view, args.agent_cli)


def start_benchmark_dashboard(args):
    """Main-local --bench only; remote and per-attempt processes always opt out."""
    if not args.bench or getattr(args, "no_dash", False) or os.environ.get("BAV_BOT_DIR") or os.environ.get("BAV_DASH_AUTO") == "0":
        return None
    try:
        import bench_dash
        return bench_dash.ensure_for_local(OUT, args.label, data_dir=OUT.parent,
                                           port=getattr(args, "dash_port", 8765), active=True, owner_pid=os.getpid())
    except Exception as e:
        print(f"dashboard not started for {args.label}: {type(e).__name__}: {e}", file=sys.stderr, flush=True)
        return None


def finish_benchmark_dashboard(reference):
    if reference:
        try:
            import bench_dash
            bench_dash.finish_dashboard(reference)
        except Exception as e:
            print(f"dashboard finish marker failed: {type(e).__name__}: {e}", file=sys.stderr, flush=True)


def bench_done(label):
    """The seeds this machine already logged under the benchmark's label."""
    f = OUT / "runs.jsonl"
    if not f.is_file():
        return set()
    done = set()
    for line in f.read_text(encoding="utf-8").splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue  # (blank, or cut off mid-write)
        if r.get("label") == label and not r.get("void"):
            done.add(r.get("seed"))
    return done


def commit():
    """The checkout's commit, to tie a run to the code (the installed advisor is whatever
    `cargo install` last built: keep them the same)."""
    here = str(pathlib.Path(__file__).resolve().parent)
    out = subprocess.run(["git", "-C", here, "rev-parse", "--short", "HEAD"], capture_output=True, text=True)
    # (a checkout with changes to tracked files is marked: its runs aren't the commit's)
    dirty = subprocess.run(["git", "-C", here, "status", "--porcelain", "-uno"], capture_output=True, text=True).stdout.strip()
    return (out.stdout.strip() + ("+" if dirty else "")) or None


def blind_cards(log, gs):
    """What became of the tarots and spectrals that go on cards bought in a shop: those bought, every
    held one used on cards, and those still held at the run's end. One bought and never named by
    Best play isn't in `not_followed` (holding it is the advice), but keeps its slot."""
    return {"bought": [m[1] for x in log if (m := re.fullmatch(r"buy (.+) to use in a blind", x))],
            "used": [m[1] for x in log if (m := re.fullmatch(r"use (.+) on .+ first", x))],
            "left": [c.get("label") for c in cards(gs, "consumables") if c.get("set") in ("TAROT", "SPECTRAL") and c.get("key") not in TARGET_FREE]}


def one_run(args, n, seed=None):
    global ANALYSIS_S, KEEP_DIR, PROGRESS_FILE, CURRENT_SEED, CURRENT_LABEL
    ANALYSIS_S = 0.0
    NOT_FOLLOWED.clear()
    PROGRESS.clear()
    TIME_LIMITED.clear()
    FOR_BLIND.clear()
    NAMED_LOGGED.clear()
    resume = getattr(args, "resume", None)
    if resume:
        # an agent run the game crashed out of: its last kept state loaded, the same folder and agent log
        KEEP_DIR = pathlib.Path(resume).expanduser().resolve()
        seed = KEEP_DIR.name.split("-")[0]
        state = sorted(KEEP_DIR.glob("*.jkr"))[-1]
        AGENT.resume(KEEP_DIR.name, state.name)
        rpc("load", path=str(state) if WINDOWS or NATIVE else "Z:" + str(state))
    else:
        rpc("menu")
        seed = seed or f"BOT{int(time.time()) % 100000:05d}{n}"
        # a seed played again (paired runs, --repeat) keeps its states in a folder of its own
        KEEP_DIR = OUT / "shops" / seed
        k = 1
        while KEEP_DIR.exists():
            k += 1
            KEEP_DIR = OUT / "shops" / f"{seed}-{k}"
        KEEP_DIR.mkdir(parents=True)
        if AGENT:
            AGENT.begin(seed if KEEP_DIR.name == seed else KEEP_DIR.name)
        rpc("start", deck=args.deck, stake=args.stake, seed=seed)
    CURRENT_SEED, CURRENT_LABEL = seed, args.label
    PROGRESS_FILE = KEEP_DIR / "progress.jsonl"
    if resume:  # keep the earlier attempts' points in the final record too
        try:
            for line in PROGRESS_FILE.read_text(encoding="utf-8").splitlines():
                try:
                    point = json.loads(line)
                    if isinstance(point, dict):
                        PROGRESS.append(point)
                except ValueError:
                    continue
        except OSError:
            pass
    for _ in range(60):  # the last run's game-over screen can outlast the start
        if rpc("gamestate")["state"] in (("SHOP", "BLIND_SELECT", "SMODS_BOOSTER_OPENED") if resume else ("BLIND_SELECT",)):
            break
        time.sleep(0.5)
    # monotonic: a suspended PC pauses the clock, so a run that spans a suspend keeps its true time
    log, best_ante, t0, shop_money = [], 1, time.monotonic(), []
    checked, restarted, ante2_reach, skips = False, False, None, []
    crashed, last_gs = None, None
    while True:
        try:
            gs = rpc("gamestate")
        except (ConnectionError, urllib.error.URLError) as e:  # the game went away
            if not AGENT:  # an advisor run is replayed from its start instead (the same choices)
                raise
            crashed = str(e)
            break
        last_gs, st = gs, gs["state"]
        best_ante = max(best_ante, gs.get("ante_num", 1))
        if st == "GAME_OVER" or won(gs):
            break
        try:
            if st == "BLIND_SELECT":
                gs = settled()  # a tag's pack still to open opens first
                st = gs["state"]
            if st == "BLIND_SELECT" and gs.get("ante_num") == 2 and not checked:
                # Gold Stake habit: a weak start isn't worth playing out. After Ante 1, if the
                # board reaches less than this share of a plain Ante 3 boss, start over.
                checked = True
                a = analyze(args.sims, keep="blind")
                hz = next((r for r in a.get("rounds", []) if r.get("horizon")), None)
                # logged on every run, so a restart threshold can be judged afterwards on runs played out
                ante2_reach = hz.get("reach") if hz else None
                if hz and args.restart_below and hz.get("reach", 1) < args.restart_below:
                    log.append(f"restart: next-ante reach {hz['reach']:.2f}")
                    restarted = True
                    break
                blind_select(args, log, skips, a)
            elif st == "BLIND_SELECT":
                blind_select(args, log, skips)
            elif st == "SELECTING_HAND":
                play_hand(args.sims, log)
            elif st == "ROUND_EVAL":
                cash_out(log)
            elif st == "SHOP":
                shop_money.append([gs.get("ante_num"), gs["money"]])
                shop(args.sims, log)
            elif st == "SMODS_BOOSTER_OPENED":
                open_pack(args.sims, log)
            else:
                time.sleep(0.5)
        except (ConnectionError, urllib.error.URLError) as e:
            if not AGENT:
                raise
            crashed = str(e)
            break
        except (RpcError, RuntimeError) as e:
            log.append(f"error in {st}: {e}")
            if isinstance(e, AnalysisTimeout):
                break
            time.sleep(1)
            if sum(1 for l in log if l.startswith("error")) > 20:
                break
    if AGENT:
        AGENT.end()
    if crashed:
        # an agent run plays differently each time: its record is kept, cut where the game went away
        log.append(f"game crashed: {crashed}")
        gs = last_gs or {"state": "?"}
    else:
        gs = rpc("gamestate")
    result = {
        "strategy": args.strategy, "deck": args.deck, "stake": args.stake, "seed": seed,
        "won": won(gs), "ante": best_ante, "restarted": restarted,
        # a benchmark seed the game crashed on is played again from its start: this run is no result
        **({"void": f"the game crashed: {crashed}"} if crashed and args.bench else {}),
        "ended": "game crashed" if crashed else "won" if won(gs) else "game over" if gs["state"] == "GAME_OVER" else "errors" if not restarted else "restart",
        "errors": sum(1 for l in log if l.startswith("error")), "shop_money": shop_money, "ante2_reach": ante2_reach, "skips": skips, "never_skip": args.never_skip, "label": args.label, "advisor_seed": ADVISOR_SEED, "sims": args.sims, "commit": commit(), "game": GAME, "bot_mode": bool(bot_mode()),
        "not_followed": NOT_FOLLOWED[:],
        "progress": PROGRESS[:],
        "blind_cards": blind_cards(log, gs),
        **({"resumed_from": str(KEEP_DIR / AGENT.resumed_from)} if resume else {}),
        **({"agent": {"model": args.agent_model, "thinking": args.agent_thinking, "view": args.agent_view,
                      **({"cli": args.agent_cli} if args.agent_cli != "vibe" else {}), **AGENT.counts}} if AGENT else {}),
        **({"deadline_s": DEADLINE_S, "time_limited": TIME_LIMITED[:]} if DEADLINE_S else {}),
        **({"budget": BUDGET, "budget_decisions": budget_count(), "time_limited": TIME_LIMITED[:]} if BUDGET else {}),
        "jokers": [j.get("label") for j in cards(gs, "jokers")],
        "game_rss_mb": game_rss_mb(), "minutes": round((time.monotonic() - t0) / 60 - (AGENT.counts.get("waited", 0) if AGENT else 0), 1), "analysis_minutes": round(ANALYSIS_S / 60, 1), "log": log, "states": str(KEEP_DIR), "time": int(time.time()),
    }
    with open(OUT / "runs.jsonl", "a") as f:
        f.write(json.dumps(result) + "\n")
    PROGRESS_FILE = None  # no late hand from another caller may write into this finished run
    print(f"run {n + 1}: {'restarted after Ante 1' if restarted else f'ante {best_ante}'}{' WON' if result['won'] else ''} · {result['minutes']} min · {', '.join(result['jokers'])}")
    return result


def main():
    # no abbreviations: `pick_game` reads --game before argparse and wouldn't see `--gam native`
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    p.add_argument("--game", choices=GAMES, default=GAME,
                   help="how the game runs (the docstring; BAV_GAME; default this machine's usual way, here %(default)s)")
    p.add_argument("--runs", type=int, default=1)
    p.add_argument("--seeds", default="", help="comma-separated game seeds to play (paired runs); overrides --runs")
    p.add_argument("--repeat", type=int, default=1, help="runs per seed in --seeds")
    p.add_argument("--advisor-seed", type=int, default=42, help="the advisor's simulation seed (another one is a placebo change)")
    p.add_argument("--label", default="", help="a tag stored with each run (e.g. the commit)")
    p.add_argument("--deck", default="RED")
    p.add_argument("--stake", default="WHITE")
    p.add_argument("--sims", type=int, default=100, help="advisor round simulations (fewer = faster)")
    p.add_argument("--deadline", type=float, default=None,
                   help="each analysis answers within about this many seconds with what it has then (balatro-advisor analyze --deadline); "
                        "the run's `time_limited` lists those that did; the process limit is this plus 120 s, at least 90 minutes")
    p.add_argument("--budget", default=None,
                   help="in place of --deadline, each analysis answers at this work budget (balatro-advisor analyze --budget: small, "
                        "large or a number of simulated decisions), the same on any machine and load; logged as `budget`; "
                        "with --bench, the series' label ends in -<budget>")
    p.add_argument("--never-skip", action="store_true",
                   help="a measurement's baseline: play every blind, skip-or-play's verdict still logged (a skip passed up as "
                        "\"never-skip\"); with --bench, the series' label ends in -noskip. Paired with the same commit's runs "
                        "it measures what the skips gain")
    p.add_argument("--strategy", choices=["advisor", "agent"], default="advisor",
                   help="advisor: the advisor makes every choice; agent: an LLM agent (tools/agent_play.py, Mistral Vibe) "
                        "decides blinds, shops and packs from the advisor's analysis, the advisor plays the hands")
    p.add_argument("--agent-model", default="mistral-5-0-flash", help="--strategy agent: the Vibe model")
    p.add_argument("--resume", metavar="KEPT_RUN_DIR",
                   help="--strategy agent: go on with a run the game crashed out of, from the last state kept in its "
                        "bot/shops/<run> folder, with the agent's moves so far from bot/agent/<run>.jsonl (one run)")
    p.add_argument("--agent-thinking", default="high", choices=["low", "medium", "high", "xhigh", "max"],
                   help="--strategy agent: its thinking (Vibe takes low, high, max)")
    p.add_argument("--agent-cli", default="vibe", choices=["vibe", "claude", "agy", "codex"],
                   help="--strategy agent: whose CLI runs the model (vibe: Mistral Vibe; the others: tools/cli_session.py, "
                        "the owner's own sign-in on this machine), with --agent-model its model id")
    p.add_argument("--agent-view", default="advisor", choices=["advisor", "game"],
                   help="--strategy agent: what the agent sees; advisor: the advisor's options with its numbers, "
                        "and `whatif`; game: only what the game shows, its moves in a neutral order, no advisor to "
                        "run (does the advice's reading help it, or only its list of moves)")
    p.add_argument("-v", "--verbose", action="store_true", help="print every hand")
    p.add_argument("--restart-game", choices=["each", "never"], default="each",
                   help="each: restart the game before a run once it holds more than a fresh one (it grows as it plays; Linux with Steam, Windows, native)")
    p.add_argument("--max-game-mb", type=int, default=8000,
                   help="where the game isn't restarted: stop between runs once its memory passes this, printing the seeds to resume with")
    p.add_argument("--restart-below", type=float, default=0.0,
                   help="after Ante 1, start over if the board reaches less than this share of the next plain boss (e.g. 0.5)")
    p.add_argument("--bench", action="store_true",
                   help="the bot benchmark (docs/design.md, the bot bench paragraph): BAVALL01-45 (or --seeds among them), "
                        "three seeds on each of the 15 decks (the deck comes from the seed; BAVANG01-25, the one before, on Anaglyph Deck), Gold Stake, 100 simulations, advisor seed 42, no deadline, restart off, labelled "
                        "bench-gold-<commit> (with --budget, -<budget> after it), natively where set up; a seed already logged under that label is skipped, so "
                        "the same command resumes a cut batch. Run it in a worktree of the commit with that worktree's own advisor first "
                        "on PATH (the vault note's command): the shared checkout moves and gets reinstalled under a long batch. "
                        "Its other settings but --budget and --never-skip can't be changed")
    p.add_argument("--no-dash", action="store_true",
                   help="do not start the read-only benchmark dashboard for this run (internal attempts use BAV_DASH_AUTO=0)")
    p.add_argument("--dash-port", type=int, default=8765,
                   help="preferred loopback port for the --bench dashboard; a busy port falls back to an ephemeral one")
    p.add_argument("--max-minutes", type=float, default=None,
                   help="start no run past this many minutes (a part of a long series; --bench resumes it)")
    args = p.parse_args()
    if args.bench:
        bench_settings(args, p)
    global VERBOSE, ADVISOR_SEED, DEADLINE_S, BUDGET
    VERBOSE = args.verbose
    ADVISOR_SEED = args.advisor_seed
    DEADLINE_S = args.deadline if args.deadline and args.deadline > 0 else None
    if args.budget and DEADLINE_S:
        p.error("--budget and --deadline: one or the other")
    if args.budget and not (args.budget in ("small", "large") or args.budget.isdigit()):
        p.error("--budget takes small, large or a number of simulated decisions")
    BUDGET = args.budget
    OUT.mkdir(parents=True, exist_ok=True)
    dash_reference = start_benchmark_dashboard(args)
    if dash_reference:
        atexit.register(finish_benchmark_dashboard, dash_reference)
    if args.strategy == "agent":
        global AGENT
        import agent_play  # only here: tools/botcheck.py loads this file alone at a past commit
        AGENT = agent_play.Agent(args.agent_model, args.agent_thinking, args.deck, args.stake, OUT / "agent", STATE,
                                 numbers=args.agent_view == "advisor", cli=args.agent_cli)
    check_advisor()
    started_from = None  # Windows, native: the profile settings.jkr had before botrun started the game
    if checks := other_bots("livecheck.py"):  # (whichever game is asked for: its game answers on the port)
        sys.exit(f"a live check is playing (pid {checks[0][0]}): wait for it, a few minutes")
    if NATIVE:
        check_native_luajit()
    try:
        rpc("health")
        if NATIVE and not game_pids():
            sys.exit("--game native, but BalatroBot answers from another game (a Steam one? balatro-agent's tools/bot.sh stop)")
    except Exception:  # a sys.exit above passes through
        if not (WINDOWS or NATIVE):
            sys.exit("BalatroBot isn't answering on 127.0.0.1:12346: start the game with balatro-agent's tools/bot.sh start")
        started_from = start_game()
    try:
        seeds = [s.strip() for s in args.seeds.split(",") if s.strip()]
        todo = [s for s in seeds for _ in range(args.repeat)] or [None] * args.runs
        if args.bench:
            todo = [s for s in todo if s not in bench_done(args.label)]
            print(f"benchmark {args.label}: {len(todo)} seeds to play" + (f" ({', '.join(todo)})" if todo else ""))
        series_t0 = time.monotonic()
        for n, seed in enumerate(todo):
            if args.max_minutes is not None and (time.monotonic() - series_t0) / 60 >= args.max_minutes:
                left = ",".join(todo[n:]) if seeds else f"{len(todo) - n} more runs"
                print(f"--max-minutes {args.max_minutes:g} passed: stopping, {left} left"
                      + (" (the same --bench command resumes)" if args.bench else f" (resume with --seeds {left})"))
                break
            rss = game_rss_mb()
            if rss and rss > FRESH_MB and not (args.restart_game == "each" and restart_game()) and rss > args.max_game_mb:
                left = ",".join(todo[n:]) if seeds else f"{len(todo) - n} more runs"
                sys.exit(f"the game holds {rss} MB (over --max-game-mb {args.max_game_mb}): restart it, then resume with --seeds {left}")
            if args.bench:  # the seed says the deck
                args.deck = args.bench_decks[seed]
                if AGENT:
                    AGENT.deck = args.deck
            one_run(args, n, seed)
    finally:
        if started_from is not None:
            stop_game(started_from)
        finish_benchmark_dashboard(dash_reference)
    # Split workers and remote machines leave the handoff to the main PC.
    if args.bench and not os.environ.get("BAV_BOT_DIR") and os.environ.get("BAV_DASH_AUTO") != "0":
        import bench_data
        for line in bench_data.batch_handoff(args.label, OUT.parent):
            print(line)


if __name__ == "__main__":
    main()
