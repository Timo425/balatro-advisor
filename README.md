# balatro-advisor

A local advisor for **Balatro**. It reads your run from the game's own files and tells you what to
play, buy and skip. How far its advice gets:

<!-- benchmark picture (tools/bench_image.py writes it) -->
[![Benchmark at Gold Stake, runs won and runs that reached Ante 8. All 15 decks: Advice only 5 and 7 of 45. Anaglyph Deck: Advice only 2 and 6 of 25; Claude Opus 5.6, high thinking 10 and 12 of 25; Claude Sonnet 5.5, high thinking 4 and 5 of 25; Mistral 5 Nano, high thinking 2 and 6 of 25. Mean ante of the advice only, batch by batch: Anaglyph Deck 3.52 (29 October 2026), 4.60 (2 November 2026), 4.72 (5 December 2026), 4.96 (7 December 2026), 5.08 (9 December 2026), 5.76 (23 December 2026), 5.72 (27 December 2026); All 15 decks 5.64 (1 January 2027)](docs/images/benchmark.png)](#benchmark)
<!-- /benchmark picture -->

In a small window that updates as you play, it shows:

- the **best play** for the hand you hold: which cards to play or discard, each move simulated
  through the rest of the round, with your chance to win the blind;
- your **chance to beat** each blind of the ante, simulated with your deck, hand
  levels and jokers, plus the boss's effect and each blind's reward and skip tag;
- how much of your score **each joker** carries, what selling it would cost, and the
  **best joker order** when order matters;
- **your options**: everything you can buy right now (jokers, planets, tarots, packs,
  rerolls, vouchers) ranked by your win chance afterwards, with the money and interest
  each leaves you. While a pack is open, its picks come first;
- **worth finding in the shop**: every joker and tarot the shop can still offer, ranked for this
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

![The advisor window in a shop at Ante 4: the blinds ahead, the jokers' shares, the shop's options ranked against the boss, and the jokers worth finding in the shop](docs/images/advisor-shop.png)

In a blind, the best play for the hand you hold (here against The Arm, which lowers the level of
the hand you play):

![Best play: a Full House, Queens over Sevens, 100% to win the blind](docs/images/best-play-full-house.png)

Built against Balatro 1.0.1o, on Linux (Steam + Proton) and Windows. A one-person project, still
changing often.

## Benchmark

45 fixed seeds, three on each of **the game's 15 decks at Gold Stake**, its hardest stake, played by a
[bot](docs/development.md#the-bot) that follows the advisor ("Advice only"). Until the end of 2026 it was
25 seeds on Anaglyph Deck alone; the two sets don't compare. In the LLM rows a model picks the blinds,
shops and packs instead, with the advice in front of it (experimental, not packaged yet).

<!-- benchmark table: bench-gold-6ebb82f bench-gold-e5a7232 llm-gold-7f1ada3-claude-opus-5-6-high-claude llm-gold-27ad520-claude-sonnet-5-5-high-claude llm-gold-cd39904-mistral-5-0-nano-high 6dd28fa_owner-vs-bot reroll-caps-after bench-gold-0e95d7f bench-gold-8faf446 bench-gold-56b00e3 bench-gold-412d099 -->
| Deck | Who chooses | Won | Reached Ante 8 | Mean ante | Played |
|---|---|---|---|---|---|
| All 15 decks | Advice only | 5 of 45 | 7 of 45 | 5.64 | 1 January 2027, `6ebb82f` |
| Anaglyph Deck | Advice only | 2 of 25 | 6 of 25 | 5.72 | 27 December 2026, `e5a7232` |
| Anaglyph Deck | Claude Opus 5.6, high thinking | 10 of 25 | 12 of 25 | 7.00 | 29 December 2026, `7f1ada3` |
| Anaglyph Deck | Claude Sonnet 5.5, high thinking | 4 of 25 | 5 of 25 | 5.80 | 25 December 2026, `27ad520` |
| Anaglyph Deck | Mistral 5 Nano, high thinking | 2 of 25 | 6 of 25 | 5.36 | 24 December 2026, `cd39904` |
<!-- /benchmark table -->

A few runs either way can be luck, and three runs say nothing about one deck. In the mean ante a won run
counts as Ante 9. The author wins about 1 in 7 on Anaglyph Deck at this stake with the advisor's help.

The rules of all 15 decks are checked against the game's source. What the advice leaves out or only estimates on
your deck shows beside the deck's name in the window.

**Speed** on a 6-core AMD Ryzen 5 5600: a first answer for a hand appears within ~2 s (full analysis
in 2-11 s), and a shop takes 3-8 s; a hard hand or shop can take longer. The advisor window updates live with its best answer so far.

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
