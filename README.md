# balatro-advisor

A local advisor for **Balatro**. It reads your run from the game's own files and
shows, in a small window that updates as you play:

- the **best play** for the hand you hold: which cards to play or discard, each move simulated
  through the rest of the round, with your chance to win the blind;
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

![The advisor window in a shop at Ante 4: the blinds ahead, the jokers' shares, the shop's options ranked against the boss, and the jokers worth digging for](docs/images/advisor-shop.png)

In a blind, the best play for the hand you hold (here against The Arm, which lowers the level of
the hand you play):

![Best play: a Full House, Queens over Sevens, 100% to win the blind](docs/images/best-play-full-house.png)

Built against Balatro 1.0.1o, on Linux (Steam + Proton) and Windows. A one-person project, still
changing often.

## Benchmark: the advice playing on its own

A bot (`tools/botrun.py`) plays 25 fixed seeds on **Anaglyph Deck at Gold Stake**, the game's
hardest stake, taking the advisor's top choice at every shop, pack, blind and hand. There are no
human overrides, no restarts and no time limit. Each batch runs on one version of the advisor, so
the table shows progress on the same seeds. The bot drives the game through the BalatroBot mod on
Lovely, with a local game setup that isn't packaged here
([docs/development.md](docs/development.md#the-bot)).

| date | commit | runs won | mean ante reached | runs past Ante 5 | median minutes per run |
|---|---|---|---|---|---|
| 2026-10-29 | 6dd28fa | 0 of 25 | 3.52 | 0 | 4 |
| 2026-11-02 | 0b4af1a | 0 of 25 | 4.60 | 4 | 16 |
| 2026-12-05 | 0e95d7f | 0 of 25 | 4.72 | 8 | 25 |
| 2026-12-07 | 8faf446 | **1 of 25** | 4.96 | 11 | 23 |
| 2026-12-09 | 56b00e3 | **2 of 25** | 5.08 | 9 | 26 |

A won run counts as Ante 9. The 56b00e3 batch's minutes aren't comparable: it ran beside another game, the CPU's boost off for its last half. With 25 runs, a difference of a few runs can be luck. For comparison,
the author wins about 1 in 7 Gold Stake runs on this deck with the advisor's help.

**Speed** on an AMD Ryzen 5 5600 (6 cores), from the author's last run: a first answer for a hand
comes in about 5 s, and the full analysis, which is more reliable and often worth the wait, in
about 30 s; a shop takes about 35 s. The advisor window shows its best answer so far while it
works.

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

Building, the tests, the parity check against the game's own code and the bot are in
[docs/development.md](docs/development.md); how the advice decides is in
[docs/design.md](docs/design.md).

## Notes

- Written almost entirely with AI coding agents (Claude Code), reviewed and play-tested by a
  human; their working rules are `CLAUDE.md` and their work queue `docs/queue.md`.
- Real save and profile files are never committed: the replay tests' real runs live in a
  private repo.
- Not affiliated with LocalThunk or Playstack. Balatro is © LocalThunk. This repo
  ships no game code or assets; `data/game.json` holds only names and numbers.
- MIT licensed, see [LICENSE](LICENSE).
