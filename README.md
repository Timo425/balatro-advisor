# balatro-advisor

A local advisor for **Balatro**. It reads your run from the game's own files and
shows, in a small window that updates as you play:

- your **chance to beat** each blind of the ante, simulated with your deck, hand
  levels and jokers, plus the boss's effect and each blind's reward and skip tag;
- how much of your score **each joker** carries, what selling it would cost, and the
  **best joker order** when order matters;
- **your options**: everything you can buy right now (jokers, planets, tarots, packs,
  rerolls, vouchers) ranked by your win chance afterwards, with the money and interest
  each leaves you. While a pack is open, its picks come first;
- **worth digging for**: every joker and tarot the shop can still offer, ranked for this
  run, with the odds of seeing one that gets you to a target win chance;
- a **style outlook**: which play style (flushes, pairs, held cards, …) has the most room,
  as the best two jokers each could add, against a boss two antes ahead;
- **money valued in the same terms**: what extra cash would buy over the coming shops
  (Hermit, Temperance, economy vouchers);
- the game's own **joker text** on hover (read from your install, with current values),
  and your **Gold Stake sticker** progress.

Scoring is a line-by-line port of the game's own `evaluate_play` and joker code,
covering the scoring effects of all 150 jokers. Win chances come from Monte Carlo
round simulations with a simple play/discard policy (a heuristic, not perfect play).
Long-range numbers (the style outlook, money value) are estimates, and are labelled as such.

## Benchmark: the advice playing on its own

To see what the advice is worth without a human in the loop, a bot (`tools/botrun.py`) plays the
same 25 seeds (`BAVANG01`-`BAVANG25`) on **Anaglyph Deck at Gold Stake**, the game's hardest
stake, from the first blind to the end of the run. At every shop, pack, blind select and hand it
does what the advisor ranks first where it can (advice it can't carry out yet is logged as not
followed: some in 13 of the last batch's 25 runs), with no human overrides, no restarts and no
time limit (100 simulations a decision). Each batch plays one commit, so the rows below are the
same seeds measured as the advisor and the bot changed:

| date | commit | runs won | mean ante reached | runs past Ante 5 | median minutes of analysis a run |
|---|---|---|---|---|---|
| 2026-10-29 | 6dd28fa | 0 of 25 | 3.52 | 0 | 4 |
| 2026-11-02 | 0b4af1a | 0 of 25 | 4.60 | 4 | 16 |
| 2026-12-05 | 0e95d7f | 0 of 25 | 4.72 | 8 | 25 |
| 2026-12-07 | 8faf446 | **1 of 25** | 4.96 | 11 | 23 |

A won run counts as ante 9. One batch is 25 draws: a difference of a few runs can be luck (the
0b4af1a to 0e95d7f change, 8 seeds further and 4 ending earlier, is within it). Rows before
8faf446 had a bot bug that paid each round's money a round late, so 8faf446 starts a new
baseline. For scale, the author's own Gold Stake runs on Anaglyph Deck with the advisor of the
time (other seeds, weak starts restarted): 7 won of 52 (13%).

**Speed**, on an AMD Ryzen 5 5600 (6 cores, 12 threads): while you play, the advice for a hand in
a blind comes in about 6 s and a shop's full analysis in about 26 s (the page's 300 simulations,
the average over a fixed set of saved states, idle PC, 3386c1f on 2026-12-04); the page shows its
best answer so far while it works. The bot's time is the table's last column, longer for runs
that go deep (the won run: 150 minutes); those rows were measured with other programs running
beside the bot (0b4af1a's partly on a laptop), so read them as rough.

## Install and run

Needs Rust ([rustup](https://rustup.rs)).

```bash
git clone https://github.com/Timo425/balatro-advisor && cd balatro-advisor
cargo install --path crates/cli
balatro-advisor ui          # opens the advisor window (Chrome/Chromium app window, else your browser; Edge on Windows)
```

On Windows, Rust needs the MSVC C++ build tools (`winget install Microsoft.VisualStudio.2022.BuildTools`
with the "Desktop development with C++" workload).

The save folder is found automatically on Linux (Steam + Proton) and Windows
(`%APPDATA%\Balatro`). Override with `--save-dir`, the `BALATRO_DIR` env var, or
`save_dir` in `~/.config/balatro-advisor/config.toml`. The advisor's own data (history,
calibration) lives in `~/.local/share/balatro-advisor/` (`$XDG_DATA_HOME`; on Windows under
`%USERPROFILE%`).

### Optional: live updates (Lovely mod)

Without a mod, the game only writes its save at checkpoints (entering the shop,
each new hand…), so buys, sells and consumables show up late. The included
**advisor-live** mod writes the current state twice a second instead:

1. Install [Lovely](https://github.com/ethangreen-dev/lovely-injector) (on Linux/Proton,
   Steam launch option `WINEDLLOVERRIDES="version=n,b" %command%`).
2. Copy `mod/advisor-live` into `%APPDATA%\Balatro\Mods\`.

It only serialises the run the same way the game's own `save_run()` does; it doesn't
change gameplay. Don't combine it with Steamodded if you care about achievements:
Steamodded turns them off, Lovely alone does not.

## Other commands

```bash
balatro-advisor analyze            # the full analysis as JSON (for scripts / AI agents)
balatro-advisor state [--json]     # the parsed run
balatro-advisor gold               # Gold Stake stickers you're missing
balatro-advisor score --hand 1,2,5 --trace          # score cards from your hand, step by step
balatro-advisor score "KS KH:glass 5D:stone" --held "KD:steel"
balatro-advisor whatif --sell misprint --add cavendish   # a plan vs the blinds ahead
balatro-advisor bench              # engine timings
```

Card notation: `KS`, `10H`, plus `:modifiers`: `bonus mult wild glass steel stone gold
lucky`, `foil holo poly`, `red blue goldseal purple`, `debuff`, `+N` (perma chips).

**Golden tests:** while `ui` runs, every hand you play is scored on the engine and logged
beside the score the game gave (`hands.jsonl`). `balatro-advisor hands` lists the mismatches
(`--history` pairs the saved history instead), and `hands --capture N --name NAME` saves one to
`tests/golden/`, which `cargo test` keeps checking. By hand: `score --hand 1,2,5 --golden name`
before playing, `golden set name <score the game showed>` after.

**Overrides:** `balatro-advisor overrides` reads the choices you made in a saved run (the
newest by default; `--run SEED`, `--runs N`), joker order included, and sets each beside the advice on the state you
made it from. Plays and discards are judged against Best play's pick (by the advice's own
measure), and shop, pack and skip-or-play choices by agreement only. It lists the overrides
worth capturing as replay fixtures, each with a ready command. `--count` only reads the choices.
Slow: `--only blind|shop`, `--limit N`.

**Parity tier:** the engine's steps checked against the game's own Lua, run headless from your
install with [LuaJIT](https://luajit.org/) and a stand-in for LÖVE (`tools/parity/`), on your saved
history: `BAV_PARITY_DIR=/tmp/before nice -n 19 cargo test --release --test parity -- --ignored
parity --nocapture` (about 5 minutes; the game's code is read from `Balatro.exe` in place, never
copied). Use the game's own LuaJIT, 2.0.5: `git clone --branch v2.0 --single-branch
https://github.com/LuaJIT/LuaJIT.git lj && cd lj && git checkout 0bf80b0 && make`, then
`BAV_LUAJIT=/absolute/path/to/lj/src/luajit`. The packaged 2.1 (`sudo apt install luajit`;
`winget install DEVCOM.LuaJIT`) runs too, with a warning: it orders a `pairs()` list anew at each
launch, so a pick the game makes from one (To Do List's hand) isn't the game's. Windows also needs
an `unzip.exe` on PATH (e.g. Git for Windows' `usr\bin`).

`data/game.json` (joker/blind/tag numbers) is generated from a local install:
`unzip -p .../Balatro.exe game.lua > /tmp/game.lua && cargo run -- extract-data /tmp/game.lua`.

## Notes

- Written almost entirely with an AI coding assistant (Claude Code), reviewed and
  play-tested by a human.
- Real save/profile files are never committed; tests use synthetic ones.
- Not affiliated with LocalThunk or Playstack. Balatro is © LocalThunk. This repo
  ships no game code or assets; `data/game.json` holds only names and numbers.
- MIT licensed, see [LICENSE](LICENSE).
