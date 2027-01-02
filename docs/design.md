# balatro-advisor: design

How the advice is built, and how to change it. New here: read "In plain words" first. Read this
before changing what the advice says (`CLAUDE.md` says how much of it); the steps of a change are in
[workflow.md](workflow.md). Finished work, by H number, is in [design-history.md](design-history.md).

**The longer text.** On 2026-12-25 this file was cut to what is true now. How each thing was found,
measured or tried is in [design-2026-12-25.md](design-2026-12-25.md), the file as it stood that day,
under the same headings and gap numbers. Read a gap or a register row there before changing what it
describes, and search it before trying an idea again. New findings go in design-history.md, their
conclusion here.

## The question every piece of advice answers

Which choice leaves the run most likely to win, and stronger? Winning the round is the entry point,
not the goal: a choice is worth its chance to get through, times the long-run value of what it leaves
you (planets, money, jokers, deck). The same measure ranks shop options, skip-or-play and the best
play, and the simulated player plays toward it.

## In plain words

**What you see.** In a blind, *Best play*: which cards to play or discard now (and which consumable
to use first), with the chance to win the round. At a blind select, play or skip. In a shop or an
open pack, one ranked list: buy this joker, sell that one for it, open the pack, reroll, or leave
("next round"), a card you hold among them only where using it now beats keeping it. With a pack open,
up to three lists: what to take from it (or skip it), the cards you hold, the shop behind it.

**How it chooses.** Four steps, the same for every screen:

1. *List the choices.* Every play, buy, sale or skip it can think of.
2. *Play each one out.* A simulated player finishes the round many times over for each choice, on
   the same card draws, so the choices differ only by what you chose.
3. *Say what's left.* Money, planets, jokers and the deck you end up with are worth something later.
   In a shop the rank is roughly the chance to get through this ante, times the chance at the next
   ante's boss, times what the choice does for your strength by Ante 8.
4. *Tell a real difference from luck.* Two choices the simulations can't separate are shown as a tie.

**Why it can be wrong.** One of the four steps failed, and the fix goes to that step:

| Step | What goes wrong | An example |
|---|---|---|
| List the choices | The right move was never compared, or on the wrong board | The Blueprint below |
| Play each one out | The simulated player plays worse than a careful player would | A much slower, careful player won 4 rounds in 100 more on the test boards of four hands a round (gap 6) |
| Say what's left | Something you'd pay for isn't priced | A joker that needs a partner you haven't found yet (gap 27) |
| Real or luck | Luck passes for a difference, or the reverse | A shop's first pick that changes with the random seed (gap 7) |

What it knows it leaves out it says: `not modelled`.

**How a fix is checked.** The moment it got wrong is saved as a test (a *fixture*) before the code
changes. Then the old and new code decide on the same saved moments from real runs, every changed
decision is explained, and the changed picks are played on to see which did better.

### One case from start to finish: the Blueprint sold right after it was picked

- **What the player saw** (a bot run, BAVANG23, Ante 4 shop, $10): the advice took Blueprint from a
  Buffoon Pack, then said to sell it. The owner: "it just picked a blueprint and then immediately
  sold it ... why not copy joker stencil?"
- **Why it was wrong:** the game puts a new joker at the right end of the row, where Blueprint has
  nothing on its right to copy, and the advice valued the row as it sat. You'd drag Blueprint beside
  Joker Stencil, for free.
- **Which step failed:** the first. The board you'd really play was never among those compared.
- **The rule that came out of it:** every board is valued with its jokers in the order you'd put
  them in (gap 26). Not "never sell Blueprint": the same fault hit any joker whose place matters.
- **The evidence** ([in full](design-history.md#h29)): leaving's rank (step 3's product) went from 0.121 to 0.208, selling
  Blueprint from 0.323 to 0.084, and the fixture `shop_blueprint_sold_unarranged` holds leaving above
  selling it on every commit. On 85 saved shops and packs the top pick moved on 6.

### Words used here

What the code itself is named after; everything else is said in the game's words.

| Word | What it means |
|---|---|
| **By Ante 8**, the long run, the projection (`LongRun`) | Your board imagined at Ante 8, and how much stronger or weaker a choice makes it: ×1.10 is 10% more score there |
| **A find** | A joker you'd come across in a later shop; a *typical* one, ×1.25 of score, is what a joker on offer is measured against in its slot |
| **The money's walk** (`walk`, `money_walks`) | Your money played forward shop by shop, with cash-outs, interest, rent and rerolls, buying the finds it can pay for |
| **The interest line**, **past the cap** (`past_cap`) | The money that earns the most interest ($25 on a normal run); "past the cap" is what you hold over that line + $30, which buys only rerolls and packs, no more planet levels |
| **The simulated player**, its policy (`sim::decide`) | The quick rules that play out the simulated rounds. Weaker than Best play |
| **The oracle** (`set_oracle`) | A much slower player that tries the alternatives before each move. Never used for advice, only to judge it |
| **The judge** (`Options::judge`) | Plays an old and a new pick on from the same saved moment and compares: the *history check's* for hands, the *shop judge* for shops, which stops at the next ante's boss |
| **The quick pass**, the full pass | In a blind, Best play alone, answered first; then everything on the page |

## Four stages

Every piece of advice goes through the same four stages. When advice is wrong, one of them failed:
fix that stage for every case, not the case.

**1. Moves tried** — which choices are compared? All of them while the search can take them, narrowed
down by simulation; beyond that, the moves the hand's structure gives, over every card, never a cut by
the cards' order (D10).

- *Best play* (`advise/play.rs`): every play and discard of a hand of up to 12 cards (`sim::all_plays`,
  `all_discards`, `ALL_MOVES_MAX`); of a bigger hand, `sim::big_hand_moves` (gap 20). Tried for your
  hand as it is and after each held consumable, those that destroy cards included, and under Verdant
  Leaf after each joker's sale; these ways to start are first narrowed by simulation (register "Best
  play's first steps"), then all moves run in one race (`compare::race_by_round`). A face-down card is
  a card like any other, drawn anew in every simulated round (`sim::deal_hidden`, gap 25).
- *Shop* (`advise.rs` `shop_options`): every item, pack pick and "leave", and selling each joker you can
  sell. With no slot free, a joker is tried in place of each joker whose sale makes room (not an
  eternal's; a Negative's slot goes with it; a charged Invisible Joker's copy fills its own), on the
  board it leaves with the jokers as you'd arrange them (`Ctx::placed`); a perished one you can sell is
  the only sale tried, and always among a pair's. All swaps run in one race on
  the ranking's own measure (`shop_measure`). Two jokers on screen the money pays for are also one
  option, with every set of sales that makes room for them (`pair_options`, gap 23). The pool's screen
  tries only the joker whose removal leaves most (`Ctx::removal_rank`).
- *Skip-or-play:* the blind you're choosing, or in a shop with no pack open the next one, with the
  money you have now.
- *A consumable's targets:* every set of cards its game data allows (`engine::consumable`), in the hand
  it's used from, in one race on the deck projection (`target_race`); a random effect as its outcomes
  with their chances. DNA goes through the same search round by round (`LongRun::round_decks`).

**2. Simulated player** — how is the rest of the round played out? Toward the same measure the advice
uses.

- `sim::decide` is a labelled heuristic. It digs for a hand (`aims`, `chase`) when the round's expected
  points with the dig beat playing on, and on the round's last hand when its chance to reach the score
  does. It paces by playing on (`playing_on`): the best play now, then the best play of the same cards
  each later hand on the board the hand before leaves. It keeps cards that score while held, and a
  discard throws first the cards whose going helps most (`throw_order`).
- With a face-down card in hand it decides on 4 draws of what the card could be (`decide_unseen`), and
  the cards a boss turns down are dealt face down in every simulated round (`Board::stays_flipped`).
- The round is played on the board each play and discard leaves: the engine's own steps,
  `Board::after_hand` and `Board::discard`, and a won round's money (`engine::won_round_money`).
- What the round is worth beyond winning is `sim::RoundGoals`: the winning play worth most
  (`finish_play`), playing on instead of winning now (`play_on_instead`), a play that grows the jokers
  at no cost in pace (`spare_instead`), cards that pay at round end kept while on pace (`pays_at_end`).
  Held consumables are used as soon as they lift the best play (`use_if_better`), unless keeping them is
  worth more, and before the winning hand where that makes the win worth more (`finish_with_uses`).
- Measured by `tests/player.rs`: win rates on test boards, against the oracle, and `player_values` for
  boards with goals. Its register row has the hand-set numbers.

**3. Valuation** — what is an outcome worth? One measure, from simulating your board
(`advise/value.rs`).

- `LongRun` is your board projected to Ante 8. Each joker you could sell is kept, or sold outright, or
  replaced by a typical find, where that is clearly more on 48 paired rounds (`Fate`), decided for all
  of them together. Empty slots are filled with the finds the run's money pays for by then (`walk`).
- `LongRun::value(&Gain)` values anything a run gains: money once or held, planets, levels, consumable
  slots, hand size, hands, discards, a joker's numbers (`Gain::joker`), and the events between rounds a
  joker grows from. `Spending` is what money past the cap buys: rerolls and packs.
- `RoundGoals` for the simulated player is built from these. In Best play's round each also counts by
  what it does in this ante's blinds still ahead (`Ahead`).
- Every board is valued with its jokers as you'd arrange them (`order_search`), and each hand is then
  scored with a copy joker moved beside what's worth copying for it (`copy_arrangements`, gap 37), on
  what the player sees before pressing Play.
- Shop ranking (`rank_options`): the chance through this ante × the chance at the next ante's boss ×
  the geometric mean of the long run and the strength at that boss. A joker that saves a lost round (Mr.
  Bones) counts in both chances (`save_lift`).

**4. Noise** — which differences are real?

- `compare::race`: the same draws for every option, in batches on fresh rounds until the best is clear.
  Options clearly worse drop; where a round can be lost outright, only once a rare round in their favour
  could have shown (the rule of three). Options shown within 1% of the leader are ties, and so are those
  still undecided at the round cap. On rounds all worth nothing, nothing is shown equal.
- A status quo (keeping the consumable, "no target") is never cut by the budget, and is kept on a tie
  where not acting keeps something (D8). Where what waiting is worth is itself valued, a use as good as
  waiting is taken if the estimate favours it.
- Past that an explicit budget limits how many stay in (`compare::halving`: at least half for each
  doubling of the rounds), cutting those shown furthest behind (`compare::better_by`). It is named as a
  budget, not a finding.
- With a deadline or work budget (`--deadline`, `--budget`, D22) every race ends when it is spent: the
  leader stands, the rest are "not decided", and the output says so (`time_limit`).
- The shop ranking has no race: each option is simulated on a fixed count of rounds, and two are told
  apart by the paired error of what they rest on (`compare::Noise`, `clearly_better`, gap 7).
- Same seeds everywhere, and cards are put in one fixed order before anything random touches them, so
  card order never changes the advice (tested).
- The search is measured against a reference (`search_against_reference`, D7); a pick a change moves is
  judged against the old one with the oracle playing on (D12).

**Layers underneath:** `save` reads the game's files; `engine` scores, checked against real in-game
scores; `sim` plays rounds; `advise` is the four stages and the output. The game scores cards in the
order they sit, so the engine scores a hand in the order a player would arrange it: exact where no
effect reads a card's place, otherwise a proposal kept only when the whole hand scores more,
with no less money and the jokers left the same (`engine::score`, gap 19). A face-down card keeps its place and is taken as doing nothing when the order
is chosen (gap 25 (h)). `score_as_played` keeps the order given, for the golden checks.
A hand with every roll failing is scored as a sum of parts where that is the whole pass's to the last bit (`engine/floors.rs`: what
the jokers and the hand's type add, what each card adds), else by the whole pass; and an analysis remembers its simulated player's
decisions by all they read (`known.rs`). A new thing a score or a decision reads goes into those keys. For a new field of the structs
`known::Key` takes apart (`Board`, `Joker`, `Card`, ...) the compiler asks for it. It doesn't for a field
bound to `_` there that a rule starts to read, nor for what The Hook's discard reads (`Key::hooked`) or a card's own part
(`floors::CardReads`): those rest on `a_hand_under_the_hook_is_told_on_its_own_board`, `parts_of_a_hand_are_the_whole` and the two `…an_analysis_has_met…` tests ([H136](design-history.md#h136)).

**The first ranking.** In a shop or an open pack the page shows a first ranking while the full analysis
works (`advise::FirstSink`): the options whose numbers are already final (`FIRST_KINDS`, but none that buys or sells a Diet Cola), ranked among
themselves, the rest named as still to come (so with a full row and a Diet Cola the one to
sell, a Buffoon Pack has no pick left for one and gets none, and a time limit there has no answer to fall back on). None is made with money past the cap, in a pack none of
whose picks it holds, or where the long run counts money past the cap (`past_counted`). An option that
starts reading a later value must leave `FIRST_KINDS` with that change (`tests/first_ranking.rs` and the
replay test fail otherwise). Leaving is held back until the full ranking, since it can't be undone. The
finished analysis is the same with or without it ([H43](design-history.md#h43)).

**For the bot** (`analyze --bot`, `Options::bot`, passed by `tools/botrun.py`): the same analysis less
what the bot never reads: the outlook; how the pool's jokers grow in an ante; with a pack open, the shop
behind it; at a blind select and in a blind, the options that use or hold a card you have (its value
stays in `tarots`); at a blind you can't skip, everything after the blinds' chances but the joker order.
A field botrun starts to read is let back in there first, or the bot acts on an empty part. `heuristics`
says what was left out; `tests/bot_mode.rs` compares the rest ([H115](design-history.md#h115)). An LLM's
run (`--strategy agent`) goes without it: it is shown the outlook.

**The engine against the owner's hands** (`handlog`): the save before a hand and the one after give the
cards played, the cards held and the game's score, and the engine scores the same cards. The live page
logs each to `hands.jsonl`; `balatro-advisor hands` lists the mismatches (`--history`: the saved
history) and `--capture` saves one to `tests/golden/`. A hand with a roll only has to land between every
roll failing and every roll hitting. Not paired: a hand that won the round, a joker added or moved or a
consumable used before the hand, a run that ended. One known mismatch: Ramen's ×Mult drifts in floating
point, which the save rounds.

**The owner's overrides** (`choices`, `balatro-advisor overrides`): the choice made between two saves in
a row, against what today's code says on the saved state (not what the page showed then). Two choices
between two saves are counted as unreadable, never guessed; so are a card from a Tarot, Spectral or
Standard pack, a consumable used and the round-winning hand. Plays and discards are judged with the
oracle playing on, so it is the advice judging itself, and the output says so. Shop, pack, skip and
joker-order choices are graded by agreement only. It's for finding one questionable call in a run
(`--run SEED`) and capturing it; whole-session review and top players' runs are parked (the owner's
queue, 2026-10-25).

**The parity tier** (D17, `tests/parity.rs --ignored`) checks the engine's steps against the game's own
code, run headless by `tools/parity/`: the game's Lua is read from the install in place, each job loads
a saved state, takes one step through the game's button functions and writes the game's own save of what
it leaves. Run it on the game's own LuaJIT, 2.0.5 (`BAV_LUAJIT`): another version picks differently from
an unordered list. It replays the history's own steps, which checks the harness, and generated plays and
discards, which reach plays the owner didn't make. Every difference falls in a known group or fails the
test. It runs where a change touches the engine or a `Board` step, and after a game update. Known
differences ([first run](design-history.md#the-parity-tiers-first-run)): Ceremonial Dagger and Madness
at blind choice (gap 8), Riff-raff's random jokers, Amber Acorn's shuffle and Crimson Heart (gap 15), a
Glass card breaking (gap 18), rolls in range. Not checked by a step: rent and Gold cards' money, Popcorn,
Rocket, Gros Michel's end, bosses' debuffs lifted. Not exercised by the owner's history: 39 of the 150
jokers, Violet Vessel, consumables used, buying, selling, skipping.

**The bot bench** (`tools/botrun.py`, the real game on the bot's own profile) plays whole runs with the
advisor choosing; how a card uses it is CLAUDE.md's "Test a card by what it changes" (D20). The
measurements are in [design-history.md](design-history.md#the-bot-benchs-measurements), where a new
one's numbers go too, its conclusion here. Before reading a run:

- **It measures the advice only where the bot follows it.** Each run records the top choices it couldn't
  take (`not_followed`; the list is in botrun's docstring). A shop tarot that goes on cards is bought by
  the shop's ranking and used when Best play says so: one never named keeps its slot without counting as
  not followed, so read `blind_cards` too. Not followed today: Aura, any shop consumable while your
  consumable slots are full and, where BalatroBot's `buy` isn't patched (the queue's card on it), a
  Negative joker into a full row. Runs before 2026-12-22 refused shop tarots; before 2026-12-24 they
  bought a pair's first joker, then whatever the next analysis ranked first.
- **The same game seed and advisor seed give the same run.** Another advisor seed flips near-ties and
  the run goes its own way: no pair of runs says which played better, and no series had a placebo.
- **Runs not to compare across:** before 2026-10-24 void; before 2026-11-01 rerolls capped by the bot; a
  new baseline on 2026-11-02 (4a06dd3) and 2026-12-07 (1c91aa0).
- **For one decision, play on from the saved state,** the old and the new choice on the same game seed:
  sharper than whole runs.
- **The restart rule** (`--restart-below` on `ante2_reach`) is off by default. Its threshold 0.30 is a
  heuristic judged on the owner's 51 runs (7 of the 44 that got there were below it, none won or passed
  Ante 5), not judged again since that row reads every boss the next ante can have (gap 15).
- **Analysis is nearly all of a run's time** (91-97%), so a faster game saves almost nothing.

What the runs have shown, each as strong as its series allows:

- *Rent, not prices, emptied the bot's money* (gaps 16, 17): with rent in the money's walk, shops below
  $0 fell 47 → 14. It still holds less than the owner, why is open (gap 40); where a board's rent already
  outruns its income, one more rental still reads as free (gap 16).
- *Rerolling as often as advised, not at most twice a shop, gained nothing a series could tell* (H53).
- *Skipping as advised against playing every blind: no difference 25 seeds can tell* (2026-12-09).
- *Eternals:* 7 of the 0e95d7f batch's runs died with three or more. Whether charging them for their slot
  pays is open: four seeds for, one against (gap 27, H113).
- *Odds:* a blind shown at 10-90% is won more often than shown, why isn't settled (gap 6, "Blinds at
  risk"). From the Small Blind, the next ante's boss also reads low. On e5a7232, 95 wins on
  116 paths that cleared this ante (58% shown), the same 95 on 106 that reached the boss (61%).
  The jokers that arrive have often grown and the hands levelled up (gap 17, [H132](design-history.md#h132)).
- *Open on a fixture:* `shop_gluttonous_spent_below_interest`, a joker bought at $14 on its By Ante 8
  alone where the owner would "rather save the economy": the judge can't tell the two apart (gap 40; the
  queue's "Spending at $10-19 or saving past $20").

**The benchmark:** 45 seeds, `tools/botrun.py --bench` (BAVALL01-45, three on each of the 15 decks in the game's
order, the deck by the seed: `bench_data.BENCHES`; Gold Stake, 100 simulations, advisor seed 42, no deadline, restart off, labelled `bench-gold-<commit>`; at a work budget
`bench-gold-<commit>-<budget>`, its own row). A finished batch, the bot's or a model's, gets one row in
the owner's vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md` (`tools/status.py --bench` prints
them) and one in `README.md` (`tools/bench_image.py`). Before it, to 2026-12-31, BAVANG01-25 on Anaglyph Deck, whose rows stay
apart: 0e95d7f 0 wins, mean ante 4.72; 8faf446 1
win, 4.96; 56b00e3 2 wins, 5.08; 412d099 4 wins, 5.76 (one run cut by the time limit counts by its replay; 5.72 with the cut one). Whether to run a new batch is decided at each
direction check ([direction-check.md](direction-check.md)): first the advice commits since, by their
check lines; where they don't settle it, `tools/botcheck.py --reanalyse bench-gold-<last commit>`, the
last batch's kept moments analysed again, each seed stopping at its first changed choice, the shortest
seeds first under a 50-minute cap.

## Deck rules at Gold Stake

The game applies the deck's starting effects once (`game.lua` `P_CENTERS` and `Game:start_run`, `back.lua`
`Back:apply_to_run`). The advisor reads the result from the save (`save::from_value`). Applying
the starting bonuses again would double them. Two decks also act during play through
`Back:trigger_effect`. This is a source audit. A rule reaching the simulation says nothing about
how often it changes a pick.

| Deck | What the game changes | What the advice counts and where it falls short |
|---|---|---|
| Red | +1 discard each round (3 at Gold) | `round_discards` in fresh rounds and the Ante 8 projection, `discards_left` in play. |
| Blue | +1 hand each round (5) | `round_hands` in both projections, `hands_left` in play. Spare hands pay at cash-out. |
| Yellow | +$10 at the start ($14) | `dollars` in `RunState::can_pay` and the money available to `LongRun`. Later shops start from the balance then saved. |
| Green | $2 per hand and $1 per discard left, no interest | `money_per_hand` and `money_per_discard` reach round goals and projected income. `RunState::interest` pays zero even with To the Moon, and the page says so. The spending threshold is still the interest cap, and the simulated player can spend discards without deducting the lost payout (gap 36). |
| Black | +1 Joker slot (6), −1 hand (3) | `Board::from_run` and `LongRun::fill_slots` use the slot limit. Hands as for Blue. The extra slot delays the penalty for keeping eternal Jokers by one Joker. |
| Magic | Crystal Ball (+1 consumable slot) and two Fools | The save supplies three slots and both cards. `shop_options` and `tarot_long` value a copy of the last Tarot or Planet. They leave out chains with both Fools, and Best play has no move to use The Fool in a blind. |
| Nebula | Telescope and −1 consumable slot (1) | `LongRun::consumable_slots` counts room for Blue Seal planets, `cards_made` the one planet The High Priestess has room for (`card.lua` `Card:use_consumeable`). Telescope's planet is counted in closed packs, Meteor Tag and the packs money buys later (below). |
| Ghost | Hex and Spectral cards in shops (weight 2) | `tarot_values` simulates Hex's Polychrome and lost Jokers for current odds. `tarot_long` gives neither a direct By Ante 8 value (×1 before price). `spectral_rate` changes the chance of finding a Joker. Future Joker purchases leave out the Spectral cards themselves. |
| Abandoned | Remove Jacks, Queens and Kings (40 cards) | Deals from the saved cards. `Board::from_run` also reads `starting_deck_size` for Erosion. Face cards added later can score. |
| Checkered | Clubs become Spades, Diamonds become Hearts (26 each) | Keeps both copies of each rank in each suit. Future rounds draw from this deck, including any other suits added since. |
| Zodiac | Tarot Merchant, Planet Merchant and Overstock | `Card:apply_to_run` changes the rates and adds a shop slot. `ShopRates::joker_share` and `money_walks` use the saved rates and row width. The projection buys Jokers with that money. It gives no direct value to the extra Tarots and keeps the same price per planet level. |
| Painted | +2 hand size (10), −1 Joker slot (4) | Uses `hand_size` and `joker_slots` through the projection. Losing a slot leaves eternal prices unchanged. One Juggle Tag brings the starting hand to 13, past the 12 cards where Best play tries every move (`sim::ALL_MOVES_MAX`, gap 20). |
| Anaglyph | Gain a Double Tag after beating each boss | Skip-or-play reads held copies from `tags`. It leaves out the copies from future bosses (`functions/state_events.lua` `G.FUNCS.evaluate_round`, gap 21). |
| Plasma | Double blind targets and balance Chips and Mult before scoring | `ante_scaling` reaches the blind list and `next_boss_pool` (`blind.lua` `Blind:set_blind`). `MainRunner::run` sets both factors to the rounded-down average, including for projected Jokers. The typical find varies with the balance. |
| Erratic | Random rank and suit for each of 52 cards | Keeps the actual multiplicities, including missing ranks and duplicate cards. Later deals shuffle those cards without rolling new ranks or suits. |

**Which deck later rounds use.** `RunState::full_deck` joins the draw pile, hand and discard pile.
`advise::fresh_deck_of` supplies `blind_from_start` and `LongRun::build`, with the saved hand size,
hands and discards adjusted for the projected Jokers by `long_spec_for`. `shop_pool` checks
enhancement requirements on the cards owned. A Standard Pack can still offer any of the 52 fronts
(`card.lua` `Card:open`, `functions/common_events.lua` `create_card`, `advise::standard_pack_kinds`).
Some changing targets, such as Castle's suit, stay fixed in projected rounds (gap 8).

**What the page says.** `deck_notes` names what the advice leaves out (`not modelled`) or only estimates
of the rules above, in a tag beside the deck in the page's header and in the JSON. It goes by the rule, so a
voucher bought or a Fool held brings its note to any deck.

**Telescope.** Once a visible hand has been played, the first planet in a Celestial Pack is for
the most played visible hand, of those as often the first in `G.handlist` (`card.lua` `Card:open`,
`telescope_hand`). A closed pack in the shop, Meteor Tag (`celestial_share`) and the typical pack
`Spending::new` prices count it, by the hand you played most so far. Open packs show the actual cards.
`Spending::new` samples even locked hands for the other planets.

**Which estimates need checking.** `LEVEL_ONCE` prices a main-hand level at $12 partly because a
normal Celestial Pack offers its planet about one time in three. With Telescope, a $4 pack already
contains it whenever the main hand is the most played visible hand with at least one play.
How often that pack appears and whether another purchase is better still matter.

`LongRun::slot_held` uses five prices (`ANTE8_SLOTS`, measured
on boards with five or six slots). It subtracts slots above five after excluding Negative Jokers'
own slots. On a four-slot board the fourth lasting eternal therefore costs the fourth price, even
though it ties up the last slot.

On Plasma, a final ×1.25 Mult from `stand_in` changes 200 Chips
and 20 Mult from 110² to 112² (×1.037), but 100 and 400 from 250² to 300² (×1.44).
Empty slots use a separate mix of Chips, +Mult and ×Mult (`fill_slots`). How far these estimates
move a choice on these decks is unmeasured.

## Patterns

- **One source of truth.** Each idea is defined once and reused: what a run gains (`Gain`), what it's
  worth (`LongRun::value`, and `Ahead` in this ante's blinds), a planet (`LongRun::planet`), held money
  (`Spending`), how options are compared (`compare.rs`). Two formulas for one thing drift apart.
- **A pipeline of stages.** Each piece of code belongs to one stage and each fix to one stage.
- **Search, then narrow.** Generate every candidate and let simulation discard the bad ones; never rely
  on a list of moves someone thought of (rule 2).
- **Assumptions are parameters.** A number nobody can derive is a named value in one place, listed in
  the register, labelled in the output, and replaceable by a measurement.
- **Calibrated words.** Outcomes are chances, not verdicts: no certainty words ("easily", "100%") unless
  the chance is at least 95%.
- **Deterministic.** Same input, same output: fixed seeds, and nothing depends on the order cards or
  options are listed in. An answer given at a time limit depends on how fast the machine ran and says so
  (`time_limit`); every check runs without one unless it measures the limit itself (D22). One given at a
  work budget (`--budget`, a count of simulated decisions) is the same on any machine, and says so too.
- **Regression-proofed.** Every state where the advice was caught wrong becomes a replay fixture;
  restructurings must reproduce the output exactly; behaviour changes are reviewed as differences.
- **Fresh eyes.** A reviewer that hasn't seen the reasoning (`advisor-reviewer`) checks every change to
  how advice is decided or valued, and the fixes to its findings.

## Rules for changing the advice

1. **One measure.** Every value of money, planets, jokers or cards goes through `advise/value.rs`
   (`Gain` → `LongRun::value`, `LongRun::planet`, `Spending`; in Best play's round also `Ahead`). A new
   kind of gain is a new field in `Gain`, not a new formula somewhere else.
2. **Search, don't pick.** A new kind of decision generates all its candidates and lets simulation
   narrow them down. Where they are more than the race can take, they come from a generator that covers
   every card by the game's own rules (a superset of a defined class, checked against every candidate on
   small cases); any cut beyond that is a budget named in the register and labelled in the output, never
   a cut by the cards' order (D10).
3. **The simulated player shares the goal.** Anything worth having beyond winning goes into `RoundGoals`
   and `sim::Outcome`, so the advice and the simulated player both see it. When the advice misses a
   line, first ask whether the simulated player would ever play it.
4. **Groups the game defines, not cards.** When something should apply to a card, ask what the card is
   an example of and where the game defines that group (cite the Lua file and function), e.g. "cards
   that pay at the end of the round" (`card.lua` `get_end_of_round_effect`: Blue Seal, Gold card).
5. **Card-specific code only as game facts, only in the engine and `data/`.** Moves tried, the simulated
   player and valuation stay general: no branches on a joker, card or suit name there. Existing ones are
   on the retire list below.
6. **Noise is handled by simulation, not by side numbers.** Compare on the same draws, simulate more
   where options are close, report ties.
7. **Every hand-set number is in the register below,** with what it stands for, and labelled in the
   output as a heuristic. Replacing one with a measurement is the best kind of change.
8. **Prove and review** (`docs/workflow.md`): fixture first; tests and replay exit 0; snapshots identical
   for a restructuring, differences explained for a behaviour change; the picks a change moves on the
   owner's saved states judged by the oracle (D12); the slow checks where they apply; `advisor-reviewer`
   on the change and on the fixes.

## Assumption register

Hand-set values: where they live, what they stand for, and what is known of them or could measure them
(most from `~/.local/share/balatro-advisor/calibration.jsonl`, predicted against actual blind results
and every shop seen). "At half" or "kept" with no other source is H89/H97: each budget halved alone on
2026-12-23. The measurements in full are in the [longer copy](design-2026-12-25.md#assumption-register).

| Value | Where | Stands for | Known, or could be measured by |
|---|---|---|---|
| Typical find ×1.25; empty slots ×1.5 / +60 Chips / +15 Mult by shop weights | `value.rs` `stand_in`, `fill_long` | the jokers you'll find by Ante 8 | final boards of won runs |
| A slot held for good (an eternal on offer, not a Negative): what a strong Ante 8 board's k-th weakest joker is worth, ×1.0, 1.3, 1.8, 2.2, 2.7 a typical find, k your eternals that take a slot and last to Ante 8 with it. In full to Ante 3, then by the antes left over 5.5. Your first eternal isn't charged | `value.rs` `ANTE8_SLOTS`, `ETERNAL_FULL_ANTES`, `LongRun::slot_held` | what that slot would hold by Ante 8 in a run that could have sold it | the owner's late shops (13 runs; 2.7 from 2 boards); paired bot runs, six seeds: not settled (H113). The antes-left scale is unmeasured |
| Finds by Ante 8 are bought with the run's money at a typical find's price (`find_price`, ~$5), ante by ante in the cash-out's order: rent off, the blind's reward, the interest, what a round pays your board. At each ante's end the finds it pays for, then planets from what's left (`levels_per_ante`, $18 a level; rent costs planets first, then finds). Order of finds: the typical find an option is compared with, the empty slots', those replacing jokers let go; the last one in part. Money above the interest line is spent every ante on levels and events; one-off money below it starts on the walk; an Investment Tag's comes at the next boss (`at_boss`). Not counted: an economy voucher's money every ante (gap 16), the rerolls that find them, a find's rental sticker | `value.rs` `walk`, `round_base`, `fill_slots` | the jokers a run's money buys by Ante 8 (gap 16) | the bot's final boards and money by ante |
| The jokers as you'd arrange them: the order worth most on 64 fixed deals of a fresh round (`ORDER_DEALS`), each scored at the round's first hand and its last, rolls at floor and ceiling averaged, times the hands that order starts the blind with. Every order of the jokers whose place matters (`place_matters`) while at most 6 (`ORDER_FULL`), else the best swap of two until none helps, from two starts. Ceremonial Dagger and its right neighbour are held where they sit (`PLACE_UNMODELLED`). Ties go to fewer ×Mult jokers left of the rest. The order advice speaks above a 0.5% gain (`ORDER_GAIN`), or where a copy joker would rest 0.5% better (`as_they_rest`) | `advise.rs` `order_search`, `Ctx::placed`, `Ctx::arranged` | the order a player drags the jokers into (gap 26) | against 200 deals: another order on 3 of 5,513 boards, at most 1% below; the two starts found the best order on all 8 boards past 6 jokers. Not measured: plays chosen in each order tried; what the hands before the last grow or wear down. Boards projected to Ante 8 are arranged on this run's round, not their own hands and hand size |
| A hand's own joker order: the order valued, and that order with one copy joker (Blueprint, Brainstorm) moved to copy each other joker, one at a time; the best kept only with no lower floor, no less money and the jokers changing alike, on what you see before pressing Play. None under Amber Acorn. Best play shows it past a 0.5% gain, or where only it reaches the chips needed; never one that gives up a sure win your row has | `engine/score.rs` `copy_arrangements`; `advise/play.rs` `arranged` | moving a copy joker beside what scores most for each hand | the best order over all on 91 of 95 in-blind states; another joker's order per hand never beat the round's best one (0 of 359). Left: gap 37 |
| A Stone card's front once Vampire (or Midas Mask with Pareidolia) strips it in a simulated round: an Ace of Spades, so a play that needs one can read as a sure win | `model.rs` `Card::front_hidden` | the hidden rank and suit; high by about 4 Chips on that hand | the front drawn over what it could be (gap 24 (a)) |
| Money worth 30·(1 − e^(−m/30)), for one-off money above the interest line | `value.rs` `spendable`, `spent_above` | money buys less the more you have | what money turned into in logged shops |
| A one-off amount's interest: below the interest line along the money's walk, above it none | `value.rs` `split_once`, `walk` | dropping below an interest step costs until you've saved back up | — |
| What the money's walk leaves at the end, against what it leaves on your board as it is (`left_base`): more buys planets for your main hand at $12 a level (`LEVEL_ONCE`), less costs them. What passes the line on the way (`Walk::spare`) counts at $20 a level (`LEVEL_ABOVE_LINE`). Both within `levels_per_ante`'s cap of 2 an ante. A debt at the end counts as $0, so a smaller debt buys nothing (gap 16). Planets only: events bought with it aren't modelled (gap 17) | `value.rs` `fill_split`, `LongRun::left_base` | money a board saves more or less than yours buys or costs planets | the bot's money and main-hand levels by ante |
| The economy vouchers' money held: halfway between now and saving one ante's income | `advise.rs` `held_later` | Seed Money's and Money Tree's caps pay only once you hold more | — |
| Planet levels from money held: 0.5 an ante + (money − interest line)/20, at most 2 an ante; $18 an ante below the line | `value.rs` `levels_for` | planets bought with spare money | logged planet buys per ante |
| Spare money each ante and one-off money are one budget: with a joker that grows from shop events, levels first or events first, whichever the projection scores more than 1% higher (else levels), each dollar once. $20 a level an ante held, $12 once, $4 any planet | `value.rs` `fill_long`, `spare_to_events`, `spend_once`, `event_price` | what spare money buys | logged shops |
| Rent $9 an ante | `value.rs` `RENT_PER_ANTE`, `RENT_PER_ROUND` | $3 a round × 3 (card.lua `Card:calculate_rental`) | exact |
| An Invisible Joker's copy: the average over the jokers it could copy decides whether it's sold for one; the projected board holds a copy of the joker nearest that average, as it is now. A sale's rounds play the copies in turn | `value.rs` `copies_by_end`, `copy_of`; `advise.rs` `sold_for_a_copy` | the joker the game picks, each as likely (card.lua `Card:calculate_joker`) | valuing every option on each copy (not measured) |
| Selling a joker now: its rounds without it, its sale, and the run with it let go its better way (`sold_now`). One the projection lets go anyway is only held one round more, to the next shop (`round_flow`). Leaving wins a tie with a sale (D8), with the ranking's 3% margin. The projection lets a joker go only where that is clearly more on the 48 paired rounds, all jokers decided together, the largest gain first; its sale counts once, a replacement is bought on the money's walk | `value.rs` `sold_now`, `round_flow`, `LongRun::build` | holding it one shop more | a standalone sale played on against holding it (`tests/shop_playon.rs`, not run yet) |
| A joker's money: what a won round pays on the board the projection holds against your board, on 32 of each of this ante's three plain blinds (`MONEY_ROUNDS`), the same deals for both, counted past $0.5 an ante (`MONEY_NOISE`) and 2 standard errors (`MONEY_CLEAR`), 3 rounds an ante. Plus Rocket's raises, Egg's sell value, and To the Moon as a change to the interest rate the walk pays. A deck change's money is the same measure, dealt card by card against your deck (`deck_income`). On the walk each joker sold or bought changes the round's money, never below $0 a round. Not modelled: Matador, Gift Card, Credit Card, 9s added later for Cloud 9, planets used later for Satellite, interest on the money a joker brings, To Do List's changing hand; the empty slots' stand-ins earn none | `value.rs` `income`, `money_board`, `deck_income`, `money_difference`, `payout_besides`, `cash_out`; `engine::PAYS_MONEY` | money as the round pays it, at this ante's rate | the same measure on more rounds; rounds won only, so a lost round's money with Mr. Bones' save is left out |
| 48 rounds per projected board | `value.rs` `long_score` | projection noise | at 24 no pick is judged worse for 10% less work, but By Ante 8 is off by 5.1%, not 3.8%, at the 90th percentile of the options it isn't fixed for: kept |
| Growth by Ante 8: a reroll an ante done anyway; a pack skipped only when the budget buys it ($4), at most 6 an ante (`PACKS_PER_ANTE`); rerolls at the game's price, at most 5 bought an ante; what no round or event changes by a per-joker table (Popcorn, Hologram, Constellation, Madness, Campfire). The dig list's next-ante reach counts only the reroll done anyway | `value.rs` `fill_long`, `events_per_ante`; `advise.rs` `grow_antes`, `grow_one_ante` | how growing jokers grow | logged runs |
| Growth in rounds: 16 runs of rounds (`GROWTH_CHAINS`), 3 an ante to Ante 8 at this ante's plain blind sizes, from your board as it is; your own jokers in a second pass by the player playing to the round's goals, a shop joker by the plain player (so the same joker can differ). A joker used up in half the runs is gone. A lost round doesn't end a run. Supernova also gets the runs' mean plays of each hand (`Growths::plays`; Obelisk doesn't: gap 18) | `value.rs` `Growths`, `LongRun::played_for`; `advise.rs` `growths_for` | how the run's rounds grow them | more runs; the save's own counters against the runs'. At half 4 of 129 Best play picks moved, none shown worse |
| Madness horizon 1 ante | `value.rs` `long_of` | it eats your jokers | — |
| Spending: the level cap is the interest line + $30; packs $4 (`PACK_PRICE`), 2 a shop, each further one ×0.8, a typical pack by shop weights, Standard counted as 0; the rerolls' walk starts from the row each option leaves, every joker on it at its By Ante 8 over the board with a typical find in its place (`Owned::place`), yours as a copy bought in its own place (`swap_ratios`, a workaround: the queue's "Your board's baseline on a full row"), no floor on yours; one that runs out before Ante 8 at nothing; no other joker's sale paid: heuristics | `value.rs` `Spending`, `option_factor`, `open_slots`; `advise.rs` `swap_yours` | money past the cap buys rerolls and packs | logged packs and picks. Standard counted moved no first pick on 12 rich shops (H119) |
| Money a board's jokers pay every ante past the cap (less rent): what it buys through `Spending` against your board's, in $1 steps an ante; counted in a shop or open pack where some projected board differs from yours there by $0.50 an ante or more, on a second long run | `value.rs` `LongRun::past_cap`, `past_of`, `past_reached` | money jokers' income past the cap buys rerolls and packs, rent costs them | counted on 11 of the owner's 20 rich shops, the first option moved on none |
| The money's walk: 2,000 walks (`WALKS`), the policy chosen on half and valued on the other. Tried in turn: the bar a find must clear to be bought (none, once or twice what a shop's joker adds per dollar: `BUY_BARS`); the most rerolls a later shop (up to 8, `WALK_REROLLS`); then this shop's own cap; with a boss reroll in hand, keeping its $10 (`BOSS_REROLL_COST`). A find goes in a free slot, or in place of the joker whose loss costs least (not Eternal or Negative). Joker gains are added (each multiplier less 1; a replaced joker loses 1 − 1/its multiplier, given back once to a pool joker simulated in its place), read off your board's scores as a lognormal of spread at least 0.05 (`Scores`), under 3 wins no more than 3 wins' gain, never under the best one's own simulated gain. By Ante 8, reach and next-ante strength value the best find, each further buy ×0.6. Playing's side may also leave its first shop as it comes (`Shops::prepaid`) | `value.rs` `money_value_with`, `money_walks`, `Kept`, `Scores`, `Start`, `Owned`; `advise.rs` `BoardChange` | what money buys in the shops ahead; joker gains don't add up as chances | **measured** 2026-11-30 against the money played on, 25 shops (`shop_playon.rs` `money_finds`): this boss 0.022 low (mean error 0.041), the next ante's 0.028 high (0.062). Gains combined by each joker's scoring steps, or multiplied: worse, not kept (gap 17) |
| A money card held (The Hermit, Temperance) goes to the first shop ahead whose worth is within $0.50 of the most, when that's $1 more than used now; a later pay is counted as money now, which reads holding high; it holds a slot from your Blue Seal planets until then | `advise.rs` `hold_plan`, `hold_at`; `value.rs` `money_card_pays`, `HeldMoney` | when a money card pays most | the owner's history; bot runs that hold one |
| A dollar in Best play by Ante 8: what +$10 does, taken as linear | `play.rs` `dollar_gain` | money won this round | **measured** (H107): $1 to $20 more buy 0.8 to 1.15 times that rate in the middle, $1 alone 0.3 to 2.7 times; its size checked only as far as the next ante's boss (gap 30) |
| Comparison: at most 3,200 rounds an option, batches doubling from 16; "clearly worse" at 95% (paired; where a round can be lost outright, one unseen round in its favour counted); "equal" within 1% of the leader's value | `compare.rs` `MAX`, `EQUAL` | when a difference is real enough to act on | raised from 1,600 on 2026-12-23: 6 picks moved, none worse, each closer to the reference's best; hands +3%, face-down hands +15%. Stopping near-ties sooner: not kept (H46) |
| The live page's time limit: a blind's quick pass answers by 30 s with what it has (the owner's call, 2026-11-23); shops, packs and full passes run on. botrun's process limit with `--deadline S` is S + 120 s, at least 300 s. Best play's race can stop inside a batch (8 pieces), the others only between batches | `ui.rs` `DEFAULT_DEADLINE_S`; `botrun.py` `DEADLINE_MARGIN_S`; `compare.rs` `race_with` | the owner's wait against the advice's strength (97% of quick passes were within 30 s) | the history check at the limit (`BAV_DEADLINE`); `timings.jsonl`'s "time limit" passes |
| The bot's work budgets (D22): `small` 57,000 and `large` 570,000 simulated decisions; a race at a budget stops only between batches; parallel pieces get equal shares; process limit 1,800 s | `progress.rs` `BUDGETS`; `botrun.py` `BUDGET_COUNTS`, `BUDGET_TIMEOUT_S` | about what 3 s and 30 s hold, so a run replays on any machine | over the benchmark's seeds `small` plays worse than no limit (mean ante 4.24 against 4.96; part may be the code), so reruns stay without one; `large` not run (the queue's parked card) |
| Best play's search budget: first batch 16 rounds; then at least half the moves for each doubling, and never fewer than 48 after 16 and 32 rounds, 24 after 64, 12 after 128, 8 after that, kept by how little they are shown worse than the leader | `advise.rs` `SEARCH_FIRST`, `SEARCH_BUDGET`; `compare::halving` | cost vs. coverage | `search_against_reference`: every pick passes on 11 fixtures (gap 1). A near-hopeless round races to the cap, 2-3 times the rounds |
| Best play on a hand of more than 12 cards: the structure's plays, each also topped up with up to the 5 least-worth cards outside it, the best 8 of each kind (`BIG_HAND_PER_KIND`), then the best by score now, 256 in all, plus the structure's discards (D10); the first 64 cards, the first 10 Stone cards. Face-down cards: the structure of 4 draws (`BIG_HAND_DRAWS`) and every play holding one, listed for at least 16 draws (`BIG_HAND_LIST_DRAWS`), ranked over up to 128 (`BIG_HAND_RANK_DRAWS`, at most 16 million scores, `BIG_HAND_RANK_SCORES`) | `sim.rs` `BIG_HAND_*`, `big_hand_moves` | cost vs. coverage | a big hand against a reference with every play the structure gives |
| Face-down cards drawn: card by card in the rank sort's order, at most 4,096 choices before a constraint is dropped (`HIDDEN_TRIES`: the boss's rule first, then their order, then their bounds), then each redrawn 16 times given the others (`HIDDEN_SWEEPS`). A play holding one is shown over 64 draws (`SHOWN_DRAWS`) | `sim.rs` `Hidden::draw`, `play.rs` | every set of cards that fits what the sorts and the boss show, about equally likely (gap 25) | the draws' shares against an exact count on small hands |
| The simulated player in a hand of more than 16 cards (`SUBSETS_MAX`), 14 where every card can count (`SUBSETS_MAX_KICKED`: Splash, Half Joker, Blackboard, The Psychic): it picks from the strongest few plays of each poker hand, not every subset (`STRONG_STRAIGHTS` 10, `STRONG_TRIPS` 3, `STRONG_FILLED` 4, `STRONG_CHANGED` 5 hands, 2 where every card can count, `STRONG_CHANGED_KICKED`; the first 32 cards held); a part of at most 8 cards still tries every play (`BIG_PART_MAX`) | `sim.rs` `best_play_strong`, `strong_plays` | an answer within the page's 30 s (gap 20) | at 17 cards −0.1 points of a round's chance on average, −3.5 at worst; Photograph with Hanging Chad beside Half Joker, Hiker, Splash or The Psychic loses 2 points (H118) |
| The simulated player with a face-down card in hand: decides on 4 draws of it (`UNSEEN_DRAWS`): the consumable most use first; else, where not every draw has a sure win and they disagree, the action its own estimates value most summed over the draws; else the action most make | `sim.rs` `decide_unseen`, `policy_estimates` | deciding over everything the card could be (gap 25 (a)) | 2 draws: one pick 12% worse, 3: up to 7.5 points lost on big hands; 8: none better for twice the time. Still 6.4 points under an oracle that can't see either, on the bosses that hide cards (gap 25 (a)). Kept at 4, the bot too |
| A tie takes n shared rounds with 3 × the largest round value / n ≤ 1% of the leader's value (about 300), and a round worth something seen | `compare.rs` `paired` | a rare round where they part ways: the rule of three | — |
| Which hands carry your points: shown, those of the ante's hardest round from its start; for the hand planets go to by Ante 8 (`run_hand`) and what growing jokers are played for, a round of a boss's size without its rule | `advise.rs` `hand_mix`, `run_mix`, `plain_rounds_of` | your hands in a typical round | — |
| The simulated player's digs. Plans (`aims`): a flush of a suit you hold 2+ of; a straight you hold all but 1 or 2 ranks of (Four Fingers, Shortcut); a straight flush by the game's rule; one more of a rank you hold 2+ of; a Full House from Two Pair; a Two Pair from a Pair or a Full House from Three of a Kind. Each is chased dig by dig (`chase`) when the points the rest of the round is expected to score with it beat playing on; on the round's last hand by the chance to reach the score still needed (`reached`, `play_reach`), points again where nothing reaches. On pace only one card away, when the best hand would spend 2+ of its cards, and by more than half a best play (`ON_PACE_MARGIN` 0.5). Odds: exact for a flush (`flush_odds`), else the digs' cards read as one draw (`draw_odds`). A made hand is played once, later hands at `playing_on`'s average; a dig with a junk hand costs that hand. A lesser plan whose cards it keeps can end the chase. A plan is screened on its middle completion, the best 2 in full (`AIM_FINALISTS`; on the last hand all). Under The Serpent (3 cards drawn whatever is thrown, `score::fixed_draw`): one card a dig, 3 cards a dig in the odds, the best play taken as still the best in the hand a dig leaves, and no discard where the best play after it scores no more on 4 draws (`dig_shrinks`) | `sim.rs` `decide_cards`, `aims`, `chase`, `aim_odds`, `aim_score` | how a player digs | the player benchmark and the oracle (D9): 50.1% → 65.65% at the fixed targets, 2026-10-05; margin 0.5 against 0 to 1.0: +1.71 points against +1.22 to +1.67; blinds shown at 10-90% read 11 points low, why open (gap 6) |
| The same player's plays. A play is chosen by its floor (every roll failing, The Hook's pair averaged), a winning one by what the round is worth (`finish_play`), one that grows the jokers more taken where it costs no pace (`spare_instead`); pace and the chase go by the average over 8 fixed rolls (`MEAN_ROLLS`); under The Serpent a later hand is the best of the cards the hands before leave, the 3 drawn each time not counted (`playing_out`). Cards that add to the best play while held are never thrown away nor played in a dig, all or nothing. Discards that pay money (`engine::discard_money`) are cashed while on pace, at most 16 tried; discards are burned first where the play scores over 0.1% more with none left (`burn_pays`) | `sim.rs` `decide_cards`, `held_value`, `burn_pays` | how a player plays, keeps and discards | the same; a keep weighed against the dig: tried, lost (gap 15); what a burnt discard does to the jokers isn't weighed (gap 8) |
| Cards held beside a dig plan's completion, and beside the play of the hand its first dig leaves, when the score reads held cards: the plan's own beyond five, those worth holding, what the dig leaves, the rest drawn from the pile. The same 4 draws for every plan (`HELD_DRAWS`), 16 on the round's last hand (`HELD_DRAWS_LAST`, `reach_samples`: each draw counts only when it reaches the score); the screen (`aim_quick`) on the first draw only. A plan that doesn't fit beside the cards held back has no odds | `sim.rs` `held_beside`, `held_draws`, `play_reach` | the hand a plan is completed in | 16 for 4 elsewhere: within noise. On the last hand 4 lost 2.7 points on held cards, 8 lost 1.2, 32 as 16 (`enhanced_1h3d` −0.3 stays). Exact over the pile's kinds would remove the sampling; every draw in the screen, its bias |
| A Two Pair or Full House plan keeps its group and at most 2 single cards beside it; only the best of a group's plans gets the full estimate (`Aim::family`) | `sim.rs` `AIM_SINGLES` | draws given up for more ranks that complete it | 1 single 60.97%, 2: 61.03%, 3: 60.73%; counting every card that makes the hand (`hand::detect`) would let the chase weigh it |
| A draw pile of over 256 kinds of card (`Card::same_kind`, debuffed apart) is told to the plans by rank, suits and debuff alone, a plan's completion scored with the plainest card of each; a hand's plans look at its first 63 cards | `sim.rs` `Pile::of`, `Kept::MOST` | kinds and cards kept as bits, for speed | the biggest deck in the middle and last saves of each run has 68 cards, the biggest hand saved 32 |
| The hand it locks The Mouth on: of each type it holds a play of, the one that reaches the score needed most often over 256 rests of the round (`LOCK_ROUNDS`) put together from 64 dealt hands (`LOCK_DEALS`), as dealt and after one dig; coming near counts 0.05 of a won round (`LOCK_NEAR`), its own hand on a tie. Later hands are whole new deals (High Card reads too well), without the jokers' growth or what pays by hands or discards left (Acrobat, Dusk, Banner, Mystic Summit). Not on hands over 12 cards (`ALL_MOVES_MAX`) | `sim.rs` `lock_instead`, `lock_deals` | how a careful player picks the hand to live on | +3.3 points on 174 of the owner's boards, +2.5 on 436 of the bot's (H123); 32 deals 0.2 less, 128 the same |
| Playing on's later hands search only the plays a full search left unbeaten: of each hand type, those no other beats in both chips and Mult. Searched in full again after a step that moves plays of one hand apart (a level changed, The Arm, a joker gone, Dusk's last hand). Missed: an effect that differs by play scored after a joker whose numbers moved, unless both add | `sim.rs` `later_best`, `front_of`; `Board::after_hand` | cost vs. coverage: searching again was ~63% of a late shop's time | 0-3 of 24,000 totals differ, worst 1.6% low (`the_later_hands_front_finds_what_searching_them_all_finds`) |
| What a round leaves the jokers it changes (`engine::CHANGE_IN_ROUND`): their Mult, ×Mult and Chips after the round against before, each at what one more adds by Ante 8, measured on a step of +2 Mult, +×0.25 or +10 Chips (`GROWTH_STEPS`) and taken as linear; several jokers multiplied. A fall never costs more than losing the joker; used up costs that. Nothing for a joker the projection drops or replaces, or a debuffed one. A counter (`Joker::counter`: Loyalty Card, Yorick, Seltzer) counts in this ante's blinds ahead, Yorick's also as progress to its next step. Not counted: what a hand does to your cards (Vampire, Midas Mask, Hiker, Glass), hand levels it changes, how often each hand was played, consumables used in the round | `value.rs` `joker_worth`; `sim.rs` `RoundGoals::jokers`, `JokerWorth::of` | what a joker's growth is worth | linearity: steps of half and double size (not checked) |
| Where a Loyalty Card's count stands in a later blind: the hands the blinds before it take, each played by the simulated player; in a round that stands for any blind, each of its six places as often | `sim.rs` `RoundStart::later`, `board_in_round`; `advise.rs` `blinds_before` | the hands you'll have played by then | the counts at which the owner's blinds start; gap 28's chain |
| What a round leaves does in this ante's blinds still ahead (`value::Ahead`): the Big Blind and the boss played one after another on 300 runs (`sim::chained_runs`) by the player without goals. The board carries the shops' find: every score ×x, sized so the boss gets through as often as the shops' estimate says (`size_find`, at most 6 searches of runs, ×1000), and where the runs get through under 10%, every blind raised until they do (`AHEAD_FLOOR`). A joker's fall leaves at least a millionth of the run's worth (`LEAST_FACTOR`). Each change is a shift of the log-odds, counted only where the paired runs show it, the shifts added. A joker's numbers one step up, one down and none; a counter at up to 8 values (`COUNTER_POINTS`); a dollar as a tenth of what $10 more finds in the shops before each blind, not gated. A card worth drawing only once its Ante 8 worth passed. None of the shops' part in the quick pass. Not counted: the next ante, a skipped Big Blind, the game's other round-end steps between the blinds. Skip-or-play reads the same runs for what the Big Blind does to the boss's chance | `value.rs` `Ahead`, `size_find`, `FIND_STEPS`, `FIND_MAX`; `sim.rs` `chained_runs`, `AheadWorth`, `CounterWorth`, `Grown`, `log_odds`; `advise.rs` `Ctx::ahead`, `survival_with` | what surviving this ante is worth | log-odds add within 0.02-0.06 of the joint runs, shares were off by 0.1-0.9; the measured find is within 0.04 of a round of another find's (a change moved over from runs without it was 0.08 off); a dollar within 0.021 of what $10 more finds (whether that is right: gap 30). On boards the runs leave near none no measure on them shows a reset's cost (gap 18) |
| A card's cost at The Pillar, for Best play's round: 32 random sets (`PILLAR_SETS`) of 5 cards (`PILLAR_SET_SIZE`) not played this ante, on the chained runs; each card the sum of its groups' weights (played, suit, rank, enhancement, edition, seal) by ridge least squares shrunk by one set (`PILLAR_RIDGE`), a weight kept past two standard errors | `value.rs` `PILLAR_*`, `Ahead::played` | what playing a card does to the chance through The Pillar | as set, 38 picks moved on 175 states, 4 better, 2 worse; a joint test of the groups on resampled runs |
| Cards worth drawing this round: for each held consumable that goes on one card, its value on each kind of card in the draw pile against its target in hand (48-round screen, kept when over 1% on the full projection). One that takes more cards isn't counted | `play.rs` `seen`, `sim::RoundGoals::seen` | a better target may come | — |
| A consumable's targets: every set in the hand it's used from, else 4 sampled hands for one you can buy, pick or hold, 1 for the rest of the pool, at a fresh round's hand size (not modelled: a Juggle Tag's or The Manacle's size at the next blind, gap 12's card). Race on the deck projection: first batch 16 rounds, at most 12 sets undecided after 16, 6 after 32, 3 after that, 128 rounds (48 for one no option takes, `TAROT_SCREEN_ROUNDS`, projected to Ante 8 on 100, `TAROT_SCREEN_LONG`). The money a set earns: its own in a race of at most 4 (`TARGET_FINALISTS`), else one per effect, and the leaders raced again on their own. "No target" is never cut and wins a tie for a held card (D8); not for one only the open pack offers | `advise.rs` `TARGET_FIRST`, `TARGET_MAX`, `TARGET_BUDGET`; `value.rs` `deck_rounds`, `deck_value` | cost vs. accuracy | whether better targets are ever cut; 2 sampled hands instead of 4 moved no top option of 48 shops (−4% time) |
| A face-down card a consumable goes on: each target race round on a draw of its own; the pick's odds and decks on the first 8 (`TARGET_DRAWS`) | `advise.rs` `TARGET_DRAWS` | cost | the pick on a face-down fixture with 32 draws |
| Tarots and spectrals no option takes as its own value (`valued_singly`: they only go into averages and bests) on 60 rounds this ante and the next, a target race of at most 48, projected on 100. So a pack's or the money's value can move a little when another shop slot changed | `advise.rs` `TarotBudget`; `value.rs` `deck_value_part` | cost vs. accuracy | against the full budget: every option in the same order on 10 shops, for 20% less time |
| Random effects (Immolate, Familiar, Grim, Incantation, Aura, Sigil, Ouija) and sampled hands: several outcomes (6 for the destroyers, Aura's 3 editions, Sigil's 4 suits, Ouija's 13 ranks), the projection's 300 rounds split between them; the destroyers' odds this round come from one outcome | `advise.rs` `RANDOM_OUTCOMES`; `value.rs` `LongRun::decks_value` | the average outcome | — |
| DNA: one sampled opening hand a round, 3 an ante (digging first isn't tried), the best set copied, less the hand the copy spends (`hand_cost`), with its Blue Seals' planets; from the pool one race an ante | `value.rs` `round_decks`, `round_effect_long`; `advise.rs` `UsePrice` | the cards you'd copy, and when | logged runs with DNA |
| Typical hands with jokers that pay by discards left: scored with your discards and with none, the better counts | `advise.rs` `Ctx::typical_n` | you'd keep or burn them | — |
| Typical hands (a joker's score share and gain on the page, the pool's screen) as a round's hands: deals of your full deck in turn, each played on the board the hands before it leave, so over whole cycles Loyalty Card pays one hand in six whatever its count. The mean is a hand's, so hands a joker adds or takes move it only through what they leave. Heuristic: each deal fresh, none discarded, every round played to its last hand. Not modelled: what a discard does, what a hand does to its cards | `sim.rs` `typical_hands_detail` | a round's hands | a joker's factor is off by 0.107 in the log on average on owned jokers, 0.059 on the pool's (H93); Ride the Bus, Square Joker and Card Sharp read a little high, and on offer Banner (×1.65, the simulated rounds ×0.99), Blue Joker (×1.88, ×1.53) and Burglar (×1.02, ×0.86) |
| Look-ahead: 8 futures, one step deep, each line on the same futures, an alternative taken only past 2 standard errors and only when it could add 1% of a won round (`LOOKAHEAD_MIN`): with a win on the table, cards that pay at round end or the play that grows the jokers most; with none, one growing play that costs no pace, on 16 futures in steps of 4 and 8 (`SPARE_ROLLOUTS`, `SPARE_STEPS`) | `sim.rs` `play_on_instead`, `spare_instead`, `paired_pick`, `LOOKAHEAD_ROLLOUTS` | cost vs. depth | `player_values` in `tests/player.rs`; 4 futures lose on four of six Blue Seal boards, 16 cost +12% of a hand's time: kept at 8. A loss rarer than 1 in 8 can go unseen |
| A consumable is used in a simulated round when it lifts the best play by > 1%; one that would put a card that pays at round end in hand waits while on pace; equal gains by key | `sim.rs` `use_if_better`, `finish_with_uses` | when a player uses one | — |
| Verdant Leaf's sale in the simulated round: the joker whose sale leaves the most pace on the hand held and 8 deals (`LEAF_DEALS`), none when keeping them all scores more | `sim.rs` `leaf_choice` | which joker a player sells to lift the Leaf (gap 15) | on 40 boards 0.012 below the best sale on average, 3 more than 0.05 below |
| Keeping a consumable you hold in a blind (`TarotValue::kept`): the deck it would leave used on each of 4 sampled later hands (`KEPT_HANDS`), at a fresh round's hand size, never below your deck as it is; "Keep for later" is said only over 1%. A use counts only where the rounds show it at two standard errors (`use_or_keep`). Shown as good as waiting, the use is named first when its deck is worth over 1% more than yours and the round doesn't read below. Not worked out for one on two or more cards with none worth it in hand (+48% of the quick pass) | `advise.rs` `KEPT_HANDS`; `value.rs` `use_or_keep`; `advise/play.rs` `best_play` | what waiting is worth: one later hand's targets, not the best of several | 2 to 16 hands move the value by 0.003-0.03 with no trend; whether the best of 2 or 3 hands decides better: tried, too noisy to tell (H112) |
| Best play's first steps with a held consumable (none used, each of them) screened by the simulated player playing on from each, at most 512 rounds a step (`USE_SCREEN_MAX`); of those as good, one to use now and one keeping are kept, and any still undecided or a planet | `advise/play.rs` `best_play` | the ways to start worth trying every move after | every move after every one took 2-3 times as long. A step dropped can still hold as good a move |
| Best play's first steps at Verdant Leaf (keeping every joker, each sale) screened the same way, at most 256 rounds a step (`STEP_SCREEN_MAX`) | `advise/play.rs` `best_play` | the same | every step raced in full: 47 → 188 s. A dropped step's better move: not measured |
| Blue Seal: drawn with the hand plus 3 cards an action, each card independently; a round's planets the expected number that fit your consumable slots (by Ante 8, `LongRun::consumable_slots`, less those held; free now for this round); Mail-In rank 4 in 13 | `advise.rs` `seal_round_chance`, `seal_planets_a_round`; `value.rs` `seal_planets_in` | how often a card shows up | game source + logged rounds |
| Consumables held at round end, besides those planets: 1 in 4 rounds, whatever your slots | `value.rs` `HELD_AT_ROUND_END` | slots the planets can't have | **measured** on one run's 4 rounds with Blue Seals: too few; log the seals and slots with each shop |
| Glass cards: about 1.5 scores an ante before breaking; what a deck's extra Glass adds counts for the share of the antes left they last | `advise.rs` `glass_presence`; `value.rs` `without_new_glass` | Glass breaking | — |
| A Standard pack card with a held consumable on it: credited only when the best targets include the card and beat the best set without it (paired, 95%); labelled "assuming you draw it while you still hold" it | `advise.rs` standard pack cards, `target_race` | you'll draw it and keep the consumable for it | the chance to draw it first (`seal_round_chance`) |
| Deck changes (tarots, pack cards): 300 rounds against your deck (100 for a tarot no option takes); the odds of one on offer, this ante and the next, on half `Options::sims`; a board without a chips joker (`CHIP_JOKERS`) gets a +60 Chips find | `value.rs` `deck_stats`, `TAROT_ROUNDS` | deck changes are small; a chips gap closes by Ante 8 | at half: no top option of 48 shops moved, 10 of 129 hands' picks with a held tarot did, not settled |
| A shop's Standard Pack: the expected best of its cards, each drawn as the game rolls it (card.lua `Card:open`), by kinds, each half of the rounds 75 (`ADDED_CARD_ROUNDS`): a plain card by rank; each enhancement, edition and seal alone; a card with two or three as the best of them; a Mega's second pick not counted. Each kind played on 150 rounds at this ante's hardest round (not where your board passes it 97% of the time, `STANDARD_SURE`) and the next ante's boss; at this ante's other blinds your board's chance | `advise.rs` `standard_odds`, `standard_pack_kinds`, `standard_pack_draws`, `added_card_rounds` | the gains of two modifiers together and the suit or rank you'd want aren't counted (reads low); 0-5% high By Ante 8 against rolled cards on six shops (H119) | each kind's best front, or the modifiers' pairs, where a fixture shows it matters |
| Vouchers: Overstock half a reroll a shop, Reroll Surplus $2 a shop, Clearance 25% of ~$8, Hone one buy an ante, a voucher shows 1 in 16, Planet Merchant one in as many planets as the game offers on your main hand (`main_planet_share`). One that changes slots, hands, discards or hand size by what it changes in the run (`plan::apply_voucher`); a slot only by its Blue Seal planets, and says so. Hieroglyph and Petroglyph are not valued, and say so | `advise.rs` economy and voucher values, `voucher_gain` | what each voucher saves | logged shops |
| Tags, packs and made jokers. **Planets:** Meteor's planet for the wanted hand 5 in as many as the game offers, less those you hold but its own, taken as used first (its level then on neither side, no one told to use it, and the bot skips with it held: high; Telescope's always there), one of it a pack at most (Showman can show two: low), read on two hands, the one this ante's boss is won with and the run's main one (its two picks can be both). **Investment Tag:** $25 at the next boss's cash-out, held or skipped for; nothing at the last boss; not discounted for losing first. **Tarots made:** Emperor the average tarot raised to the slots free when used; High Priestess's planets by the slots free too, now (nothing By Ante 8). **Packs:** a Mega Buffoon's second pick $2.50; Spectral cards from the 16 in the game's pool, The Soul and Black Hole counted as never (0.3%); any pack at least its skip. **Money tags** (Handy, Garbage) pay now from the save's counts. **When:** a tag that acts at once lifts the Big Blind, Juggle gives it the hand size, or the boss where skipping the Big Blind too is better (gap 39; one copy of the Big's own tag counted there only if it's a Juggle), the others count from the shop after. **Coupon Tag:** the next shop's jokers, a Buffoon Pack's best among them, cost nothing on the walks, one shop a tag, one you hold on both sides; By Ante 8 what its cards and packs are worth free over what one purse through those shops would buy of them at their prices, and the money that saves, on 2,000 draws (`COUPON_DRAWS`; the paid side leaves out Credit Card's debt and a discount held, so high with either), a further joker ×0.6 and a further card or pack ×0.8, a Standard Pack and a playing card nothing; the tarots, planets and other packs in no chance at a boss (low), the Buffoon Pack there only when free (high where you could pay for it). **Orbital Tag:** its levels on the hand it names (one not shown yet: your main hand 1 time in as many as you see), read at both bosses on that board's own spread of scores (`Scores::on_board`; heuristic, not measured on the next ante's mix of bosses, whose differences read as spread too); the planets ahead still go to your main hand. **Top-up Tag:** Commons free and without stickers into free slots, each kept or sold; at this ante's boss two together as the walk keeps two finds, on 1,000 draws (`TOP_UP_DRAWS`). **Double Tag:** copies the tag a skip takes, a pack or joker tag's each the same again (gap 21); on offer, one more kept over those you hold, and so is the one a Diet Cola sells for (bought with a slot free: sold at once where that's more than holding it). **Standard Tag:** a Mega Standard Pack as a shop's, its best card only, each copy's multiplied, at this ante's boss too. **D6 Tag:** one shop a tag with its rerolls from $0 on the walks (the reroll cap of that shop chosen apart), one you hold on both sides; by Ante 8 the jokers and cards those rerolls show over what the same money rerolls at the usual price, each side at its best cap, chosen on half of 2,000 draws and read on the other (`D6_DRAWS`). **Voucher Tag:** one more voucher next shop a tag, the mean over those the game can draw, each bought or left, as many as leave the skip best on the whole measure, up to what the money there pays for (so never worth less than no tag); those without a value as nothing (said how many); its price off the walks' money, what it does in no chance at a boss. **Boss Tag:** this ante's boss as the mean over those it can become, each as likely, your jokers' and the walks' chances read on the scores against all of them (`Scores::on_new_boss`); copies only roll again. **Joker tags** (Rare, Uncommon, Buffoon, edition): the pool's jokers of that rarity, with the stake's stickers (`sticker_mix`), at shop price though free (a Coupon's and a Top-up's free: the price's worth measured on a typical find, H102); an edition as one multiplier measured on a typical find (Foil and Holographic read high beside a joker that adds the same); in a free slot, sold on the walk for what its rarity does on average, read at 1 at the next ante's boss; on a full row over keeping the joker it replaces: your weakest, but each of the 12 simulated in full its own best sale (the edition and the rent still measured in the weakest's place); the best of those made in one shop at this ante's boss. **Skipped blind's growth** (Throwback) counted by Ante 8 and at both bosses (at the next ante's, one skip too few when both blinds are skipped: gap 39) | `advise.rs` skip-or-play, packs, tarots, `pack_value`, `take`, `tag_joker`, `sticker_mix`, `made`, `celestial_share`; `standard_pick`, `vouchers_to_come`, `Ctx::bosses_on`; `value.rs` `TagFinds`, `finds_score`, `over_kept`, `at_boss`, `Shops::coupons`, `coupons_worth`, `Shops::d6`, `rerolled_shops`, `Scores::on_board`, `Scores::on_new_boss` | — | logged tags and packs; the tag joker's strength at the next ante, the pack's rarity odds |
| The tag a kept Double Tag copies: playing keeps the Doubles for the next tag you skip for, worth what their copies add to that tag, each blind ahead skipped as often as the owner skipped for it (`TAG_SKIPS`: 62 of 421 blinds). In playing's long run only (a Double on offer: in skipping's too, one more); a Juggle's or a Double's own copy, or a mod's tag's, as the mean of those valued; as if taken now | `advise.rs` `TAG_SKIPS`, skip-or-play's `kept` | what the Doubles bring a later skip | the tags taken with Doubles held; the advice's own verdicts at the blinds ahead |
| Skip-or-play "close": tied as two shop options are (2 standard errors and the 3% margin), each side on the ranking's measure; not in the error: the long run's rounds, the pool screen, a tag's own estimate, the Big Blind's chained runs. This ante and the next ante's boss each count at least three wins in their rounds on both sides; a skip is better only where its own chance through this ante is that high; where it isn't, "play", whatever the tag gives (with neither side's that high the owner's call, 2026-12-07, not measured), with only skipping's that high, a skip or close, never play. Where playing's isn't the bot reads the select once more on 300 rounds, and skips only on 3% there (`botrun.py` `on_more_rounds`; heuristic). How far the two sides share their luck is told by their falls before that floor cuts them (`Noise::add_cut`). A tag's pack or joker isn't counted at the next ante's boss. A tag not valued gives no verdict, but skip at the Big Blind where the Juggle Tags held put it clearly ahead without the tag, over playing and over the same skip without them, the rest of its value counted at most as playing's. A boss reroll is still close within 3% | `advise.rs` `skip_verdict`, `juggles_decide`, `SkipCompare::lost`, `BossReroll` | noise | (should become `compare.rs`) |
| Shop ranking: an option is above another when its rank is higher by more than 2 standard errors (`SHOP_ERRORS`): what the paired rounds and walks show, and a margin for what no round shows, 3% of the higher rank (`SHOP_TIE`; 1% for a held planet), for the long run's own luck, a pack's unseen cards and what the estimates leave out. Order: the options better than the status quo (leaving, skipping the pack, holding the card), then it with what it isn't clearly better than, then the rest; within each, ties by value. In its own tie leaving and holding come first (D8), a pack's skip after the picks worth more. In a shop a card you hold is told from holding it: found better used it goes among the options above leaving, even if worth less than leaving; else after holding, below the shop's options, one that can't be used on that screen last (`waits`). With a pack open, its picks, your cards and the shop behind it are three lists (`rank_on_screen`). A chance is told from none at 3 wins in its rounds (`three_wins`), so a round hopeless whatever you pick is the same factor for all; a joker the shops may show counts only from 3 wins (`measured_p`) | `advise.rs` `rank_options`, `clearly_better`, `tie_margin`, `slope_at`, `three_wins`; `compare.rs` `Noise`, `over` | noise and hopeless rounds | the 3% covers the long run's luck at the median and 75th percentile (0.3%, 1.1%), not one option in ten (2-3%); 1% made wrong sales findings. Its luck by pairing the long run too; its left-out worth by closing gaps 33, 36 (a) (gap 7) |
| A joker that saves a lost round (Mr. Bones): on the board each option leaves, chained runs through every blind of this ante and the next (its boss any the game can draw); of the runs that lose a round, the share the saves get through is applied to the option's own losses, not told from fewer than 3. Its luck isn't in the error | `advise.rs` `save_lift`, `SAVE_DRAWS` | a save spent once on the rounds ahead | the save played on in the shop judge |
| The next ante's bosses read off scores: your board against each boss it can be on a third of the rounds each (`NEXT_BOSS_SHARE`, at least 20), a lognormal each, all as likely, shifted together to your simulated chance; an option's chance is the mix's at its multiplier, on a grid of 4,097 (`MIX_POINTS`). With a boss reroll in hand, each boss kept or rerolled, whichever is better by two standard errors; one reroll a boss | `value.rs` `Scores::mixed`, `with_reroll`; `advise.rs` `Ctx::next_bosses`, `reroll_into` | how a stronger board's chance moves against different bosses | each boss simulated on the option's board (cost); the fits' luck on rounds the ranking pairs |
| Joker pool: every joker the shops could offer screened on 60 rounds of each blind (`screen_sims`; the next boss's up to as many as your board gets) and 100 typical hands (`SCREEN_DEALS`), read against your board on the same rounds; the best 12 (`rescue_top`) simulated in full, by `rank_value`: this ante's hardest round ×10, the best later round's change (at most 1) ×5, the typical hand's gain (at most 5) ×0.1 | `advise.rs` `Options`, `rank_value` | the pool's budget, and a ranking of this ante against the next | the shop ranking's own measure. At half: the screen −7%, the refine −3% of a shop's time, but with both a rank's error is a third larger at its 90th percentile (a tenth without Arcana and Spectral packs, whose tarots share the screen's rounds): kept |
| A pack's or tarot's chance at this ante's blinds before its hardest round, not simulated: read off its scores there from its reach at the hardest round, else from that round's multiplier where your board passes it 10% of the time (`BEFORE_READ_FLOOR`), below that from its strength at the next boss. A voucher that changes none of those rounds, a boss reroll and a Standard Pack play them as your board does | `advise.rs` `BEFORE_READ_FLOOR`; `value.rs` `Scores::ratio_for` | an option not simulated there | **measured** on 20 shops: off by 0.03 on average (your board's own chance 0.099) |
| The joker a buy replaces (no slot free): every sale (only the perished joker's, if you hold one you can sell) and place raced from 32 rounds (`SWAP_FIRST`) to 300, at most 6 swaps after 32, 4 after 64, 3 after 128 (`SWAP_BUDGET`), on the ranking's measure round by round (`SwapRound::value`), the ante's rounds, the next boss and the strength there on draws of their own; a lost round counted at the chance told from none, so where no swap gets through, what each sale leaves decides. The pool's screen uses the same in expectation (`swap_measure`). Not counted: the survival money left adds, money past the cap | `advise.rs` `evaluate_candidate`, `shop_measure` | noise and cost | every swap on 1,600 rounds against the pick |
| Perishable gone by Ante 8 if its rounds < 3 × antes left | `value.rs` `lasts` | — | game source (exact) |
| Gros Michel held to Ante 8, though he breaks 1 in 6 a round; only a perishable one on offer counts the Cavendish his break lets in | `value.rs` `lasts`, `advise.rs` (after `long_mult`) | his break and Cavendish | a known error, small on the picks (H104) |
| Full-row consumables that make a joker (Judgement, Wraith, The Soul, The Fool copying one; the game needs a free slot): commits to selling the one weakest joker (`weakest_swappable`, a perished one first, never an Eternal, a Negative or a charged Invisible Joker; the screen's `removal_rank`; no race of every sale) before the random joker is seen, and names it. Valued on the pool against that sale as the dud. Wraith leaves $0 (`wipes_money`). The made joker is read at shop price though free (a Buffoon pack about 2% low, H102), and the sold one isn't put back in the pool. Said in the output (`ROW_SALE_NOTE`) | `advise.rs` `RowCreateSale`, `build_row_pool`, `tarot_values`; `value.rs` `replace_base` | a single committed sale | racing every sale when a fixture shows the wrong sacrifice (seen once on a nearly lost board: Ramen sold in Raised Fist's place) |

## Retire list

Narrow rules still in the code, each to be replaced by its stage's general mechanism. Don't
add to this list's kind; remove from it.

| Rule | Where | General replacement |
|---|---|---|
| `kickers_matter` list (the jokers and the boss that read unscored kickers) | `sim.rs` `kickers_matter` | game facts in `data/` or the engine; or scoring with and without a card |
| Played cards ordered with Glass and Polychrome last, where the engine's arrangement starts from and falls back to | `sim.rs` `arrange` | the engine's arrangement from the cards in a fixed order (gap 19) |
| A face-down card keeps its place among the scoring cards and is taken as doing nothing when the order is chosen and checked | `engine/score.rs` `Ops::best_order`, `score_arranged` (`Pass::mask_down`) | an order chosen over what the card could be (gap 25 (h)) |
| Constellation grows from planets in several places (debuffed or not) | `value.rs` `add_planets`, `spend_once`; `advise.rs` Meteor tag, `grow_constellation`; `sim.rs` `Use::apply` | a planet used as an event in `engine::RunEvent`, applied by `Board::after`, counted through `Gain::planets`; `bought_event` then compares by measured value, not Mult per dollar |
| A short perishable's price dropped from its value | `advise.rs` (`long_mult = 1 + unlock`) | `LongRun::value` with its price |
| What a joker adds to a round (hand size, hands, discards) as a table, and Turtle Bean's shrink by name | `engine/joker.rs` `Joker::round_mods` (read by `apply_mods`, `Board::at_blind_set`), `value.rs` `long_spec_for` | the center's config in `data/` (`h_size`, `d_size`, `extra`) as game facts; a fading joker projected as growth is |
| A fresh round's blind beside `fresh` (`RoundStart::blind`, `disabled`), named again by `Spec::blind_key`; `RoundStart::hands_on`, two of the three numbers `Board::at_blind_set` sets | `sim.rs` `RoundStart`; `advise.rs` `Spec`, `fresh_round`, `boss_reroll_option` | a start that is either fresh, with its blind, or in progress (an enum); callers read what a round is played with off `at_blind_set`'s start |
| Showman and Astronomer found by their keys (Showman debuffed or not) | `advise.rs` `celestial_share`, `shop_pool`, `legendary_pool`, a Coupon Tag's `goods` | game facts in the engine: whether the pools repeat, what a card costs |
| Chaos the Clown's free reroll found by its key (`j_chaos`) | `value.rs` `money_walks`, `tests/shop_playon.rs` | a game fact for the shop's free rerolls (state_events.lua `new_round`: `free_rerolls`) |

## What strong play does

Lines experienced players know win, and what the simulation needs to find each on its own. They aren't
rules: nothing in the code branches on them. A line blocked by several gaps moves those gaps up; one with
no gap behind it is a blind spot nobody has written down yet.

- **Small hands over and over to grow jokers that grow when hands are played** (Ride the Bus, Square
  Joker, Runner, Green Joker). Best play and the simulated player's finish play for it. Blocked: gap 18
  (digs and junk hands, a play that gives up pace for growth, a joker replaced by Ante 8 worth nothing
  before then). Check: on `player_values`' growers board the player plays more hands with no face card
  scored than with Ride the Bus taken off.
- **Retriggered ×Mult on one card** (Photograph + Hanging Chad, Idol + Sock and Buskin, Baron + Mime on
  Steel Kings, a Red Seal Glass or Polychrome card). Scoring is exact, tested one joker at a time, not the
  pairs. Two on screen are bought together (gap 23); a partner you'd find later is worth only a generic
  find (gap 27). Not measured: whether a consumable's target search puts the Red Seal or the edition on
  the card that leads. Check: an engine test per pair (Photograph + Hanging Chad on a lone King is ×8),
  and a shop with one of the pair owned ranks the other first.
- **Glass and Steel against the last bosses** (their ×Mult doesn't care which hand you can make). Blind
  spot: the projection plays rounds with no boss rule and no target (`long_spec`); gaps 12 and 13 cover
  the target and the horizon, not the bosses. Check: Justice on a card is worth more to a deck facing The
  Eye or The Psychic than to one facing plain rounds.
- **Early, buy only jokers that clearly help; money and interest first; skip a blind for an economy tag**
  (the owner: "what is worth buying and keeps me afloat", "rarely about the combos because most jokers are
  not even good enough on their own"). Blocked: gap 7 (near-zero ranks decided by noise), gap 16 (rent in
  the long run; rentals are 20% of the bot's shop jokers at Antes 1-3 and 32% later, the owner's 17% and
  19%, H103), gap 36 (a) (money past the cap), gap 21 (held tags). Check: the bot's money by ante against
  the owner's and its same-shop reversals, both on paired series.

Endless play (past Ante 8) is out of scope; it rewards the same retriggered ×Mult.

## Known gaps

Each numbered gap is something the advice is known to get wrong or leave out; the number stays when
the gap closes. An *In play* line says what the gap looks like at the table; the rest is for whoever works
on it. `tools/status.py` lists every gap with its fixtures and the queue's cards on it. Finished work, one
line each by H number, is the index at the top of [design-history.md](design-history.md): something new
gets the next number, its line and its entry there.

**Where things stand** (kept current with every commit that changes it):

- **Now: the simulated player (gap 6),** made to choose closer to a careful player so the chances shown
  can be trusted, each step judged by the player benchmark and the oracle (D9) and the history check (D12).
- **Next:** the queue's order. This ante's blinds chained in the shop (gap 28) is parked on the owner's
  word (2026-12-04): the chained shop judge read its moved picks about even.
- **Not built yet** (ideas, not gaps): a rush check ("skip every small and big blind to Ante 8", with
  perishables that age only on played rounds, separate from the options ranking); a chance to beat the
  next boss after the shops before it (a separate forecast line, never part of the win chance); interest
  in the long-run money value (measured, gap 17: not where any over-spending was); Director's Cut's later
  boss rerolls.

Ranked by how likely each is to cause the next round of patch-on-patch.

1. **Best play's search still misses sometimes.** Checked by `search_against_reference`: every pick
   passes on the fixtures it last ran on. Where moves are close, the budget cuts on few rounds and luck
   picks among the near-ties. "Clearly worse" and the budget's cut both count one round in the move's
   favour not yet seen, the budget halves the moves (`compare::halving`), nothing is shown equal on rounds
   all worth nothing, and the cap is 3,200 rounds (raised 2026-12-23: 6 moments moved, each closer to the
   reference's best, none read worse; hands +3%, the slow state and face-down hands +15%, kept because the
   owner wants the advice at its best over its speed for now).
   - Tried, not kept: stopping near-ties early saved 6% of the rounds and its picks leaned worse (H46);
     halving from 32 rounds instead of 16 picked the same, 34% slower.
   - Left: which near-tie is picked where hundreds are within 1% is noise (`big_blind_keep_spade_ace`,
     77-163 of 436 moves); on `ride_the_bus_queens_dig` seed 42 the pick is 3.3% ± 1.0% below the best,
     cut after 16 rounds; FHEJG3QR a3-r5 0.8% below, cut after 256 (H88). The target search still cuts
     to a fixed 12 sets after 16 rounds, however many there are (`TARGET_BUDGET`). A round no move can win races to the cap; stopping it on how
     close lost rounds came is unmeasured. In a group of moves with the same won rounds the cut falls by
     the cards' order.
   - Not run on the raised cap: seeds 43 and 44, the reference on every fixture, the bot's runs. What the
     face-down hands pay for it is a parked card (depth that follows the stakes).
2. **Best play and the simulated round try one target per consumable**, the one its search chose by the
   Ante 8 projection; a simulated round that draws a better target doesn't switch to it. Targets that win
   this blind but leave a weaker deck aren't tried. The general fix: the race's best sets go to Best play
   as separate uses, told apart by the deck they leave (gap 4), each one more way to start raced over
   every move. A target that wins this blind is a small case, measured and not built: of 23 blinds with
   one held, one was at risk where Best play didn't use it, and its best target lifts that only from 2.8% to
   4.8% (the parked card "A tarot whose target wins this blind is used":
   weigh each round's projection by whether the blind is won on it with the set used). In an open pack
   the same choice costs little too: on 50 of the owner's picks their targets were +0.3 points (± 0.3) at
   this ante's boss; two clear misses, 35K1TYBU a2-r2 (Death on 3♥, a Mult Q♣) and GA74B7U3 a4-r8 (The
   Hanged Man on Q♠ J♥).
3. **Random effects and DNA reach only part of the search.** Aura's edition isn't a Best play move (random
   outcomes aren't turned into `sim::Use`) nor among the "cards worth drawing". DNA's race prices the hand
   a copy costs by a share measured apart, and tries only the opening hand, not the cards after a discard
   (card.lua: DNA checks `hands_played == 0`). Blue Seal planets are counted from the cards held in a
   simulated round and as an expected number in the projection. The general fix: random outcomes as moves
   with weights in Best play, and a hands field in the deck projection.
4. **What a simulated round ends with: the deck a held consumable leaves is counted, the rest of the end
   state isn't.**
   *In play:* you hold a tarot that won't help win this blind but would leave a better deck. Best play
   names it when its cards in hand are worth over 1% more by Ante 8, at least what a later hand's would
   leave on average, and the round after it doesn't read below the one without it. Else its tip says
   "Keep for later", "No good cards now for" it, or "close call" (silent while still undecided at the
   screen's cap).
   A use adds the log of its deck's value over the kept one's, where the rounds show a difference
   (`Use::long`, `RoundGoals::used`, register "Keeping a consumable"). In the win ante's boss blind the
   deck counts nothing (`run_ends_here`). The Hanged Man is a move, but not with a face-down card in hand;
   Death needs both cards in hand.
   - Whether, and on which cards, turns on the seed on 26 of 45 hands ([H112](design-history.md#h112)). The
     picks leave a deck 0.5% under the best on average, the worst 3.8%; most picks over 1% come from the
     target race (the queue's "Best play's tarot target turns on the seed"). A use only where it reads
     1-2% above keeping would lose 0.1-0.2% less (the queue's "What's left of gap 4").
   - Not counted: the slot a use frees (leans to using); two of one tarot held count the first's deck
     twice and drop its cards worth drawing with the first (`Use::apply`); the consumables a round ends with; a deck a round changes otherwise; what a changed deck does in
     this ante's blinds ahead; random and whole-hand effects as moves (Aura, Sigil, Ouija, Immolate,
     Familiar, Grim, Incantation: gap 3); a destroyed Glass or face card growing Glass Joker or Caino
     (card.lua `Card:calculate_joker`, `using_consumeable`, `remove_playing_cards`).
   - Should: report the board, deck and consumables a round ends with, valued by `LongRun`.
5. **Valuation is still split.** Deck changes are valued in `value.rs` (`deck_stats`), not yet through
   `Gain`. The money a deck's cards earn is measured as a joker's (`LongRun::deck_income`, register "A
   joker's money"), dealt card by card against your deck. Its 96 rounds are few: one Gold card read $1.25
   to $2.62 an ante by the seed, where a dollar an ante is worth 0-5% by Ante 8, and no test of two decks
   sees that error (H112). One Lucky card's money (about $0.55 a round) mostly counts as none. The rolled
   payouts and round targets are the queue's "What's left of gap 5".
   - A target race of more than 4 changes cuts on one income per effect, so a set cut early isn't told
     apart by its money (a Hanged Man on a Gold card or a plain one).
   - Also split: the voucher, tag and Emperor formulas. The shop ranking spends leftover money on rerolls
     in each of its three factors. A price lowers Constellation and main-hand levels below what you
     already have. A pack's skip counts as one more on top of the projection's. DNA you own isn't projected
     with its copies; one you'd buy is its board times its deck change, measured apart. The rerolls
     `Spending` and the walk assume don't grow Flash Card. A joker debuffed by the current boss stays
     debuffed in the projection.
   - The general fix: deck, joker and hand-size fields in `Gain`, and each dollar spent once in one model.
6. **The simulated player's policy (`decide_cards`) is still partly a rulebook.**
   *In play:* the odds on a blind come from a simulated player that follows quick rules, and it
   misses lines you'd find, so a blind can read harder than it is.

   **What it does now** (the rows in the register; D9). Behind, it digs for a hand when the points the rest of
   the round is expected to score that way beat playing on (`chase` against `playing_on`), worked out dig by dig
   with honest odds, a failed dig valued at the hand it leaves. On the round's last hand it goes by the chance to
   reach the score still needed (`reached`, `play_reach`, 8 rolls or 16 held-card draws, H110). On pace it's
   still rules: one card away, and half a best play more than playing on (`ON_PACE_MARGIN`). Under The Mouth it
   locks the hand it can make again (`lock_instead`, [H123](design-history.md#h123)). Its plans cover seven
   kinds of hand. A search inside every simulated round (the oracle in `tests/player.rs`) costs hundreds of
   times as much, so it only measures; it doesn't know a straight flush's suited run, so its lead reads low there.

   **How far off it is.** On the player benchmark the oracle wins 4.0 points more on the 58 four-hand boards on
   average (widest: `memory_4h3d` 19, `trousers_goad_4h3d` 15, `hit_road_4h3d` 13.5), 3.4 on the 25 one-hand
   ones. It makes the hands it digs for less often than it reckons (2026-10-05: a flush 94% reckoned, 72% made; a
   straight 87% / 65%; Four of a Kind 25% / 18%).

   **Known misses:**
   - *Later hands are the cards you hold, again.* `playing_on` takes the cards held to come back every hand.
     That over-counts under The Eye, Card Sharp, Vampire and Ride the Bus with 1 discard, and undercounts Hiker,
     Lucky Cat and Space Joker (growth on a roll). Dealing later hands from the draw pile instead was tried and lost
     4-5 points: the pace must judge the hand you hold. A fix has to correct only what real draws wouldn't repeat
     (a hand type again, a growth's condition).
   - *A chase counts points, not the win,* before the last hand. Every version capped at the score still needed
     lost (last tried 2026-12-02, −1.3 points: nothing estimates how far later hands spread); at most 0.9 of the
     4.0 points are there. In 75% of the oracle's better moves the estimates rank the moves wrong: found by
     tracing the widest boards, not done.
   - *After a dig,* a later hand is worth one of the hand you hold now, not of the hand made then (a Flush made on
     Spare Trousers gets the Two Pairs' growth); a lesser plan ends the chase by the flat pace, and its progress over several digs isn't counted; a
     later dig is decided against the hand the dig leaves, not by the player's own next decision; a junk hand's points aren't counted; pairs among the cards
     drawn aren't counted. The fix: each branch's own `playing_on`.
   - *The last hand:* the plain discard (no plan chased) isn't valued, and isn't taken on a hand that wins on average but not
     surely (Lucky cards, Misprint); `play_on_instead` still ends there whatever discards are left; plans tied on reach have no second key; the burn of discards doesn't
     count what each does to the jokers (gap 8).
   - *On pace* a chase is weighed by score, not by what the round is worth (spare hands, discard money).
   - *Held cards:* three stand-ins answer what's held beside a play (`playing_on`, `held_value`, `held_beside`);
     one function would keep them from disagreeing. Cards that pay at round end are held beside none of them
     (Blackboard ignores a red Gold card held). Raised Fist with Joker and one discard chases wrongly (7 points
     behind the oracle): the junk-hand dig is where to look. The 16 draws also run for Reserved Parking, which
     only pays money.
   - *Order of the hand:* a dig breaks ties of equal chips, and a plan two cards away draws its fills, by the
     cards' places; a straight two ranks away is dropped when one a rank away keeps the same cards.
   - *The Mouth:* it doesn't discard to look for a better hand to lock, hands over 12 cards keep the old choice,
     and it locks High Card too often (the queue's "The simulated player at The Mouth, what's left"). Whether to dig before locking is still the pace's.

   The general fix: a chase weighed by what the round is worth (`RoundGoals::value`, the win first), on pace as
   behind, the best play after a dig estimated. **Tried and not kept** (the numbers:
   [the text of 2026-12-25](design-2026-12-25.md), gap 6): the old odds × score rule in five forms; never chasing
   on pace; no one-card-away rule on pace; a junk hand's points counted; lesser plans found in the hand a dig
   leaves; a floor under which every last-hand chase counts points; the plain discard's redraw simulated (3.4
   times the time); before the last hand, a made flush as a plan or the discards burned in every completion
   (4-5 points lost on a board).

   **Blinds at risk: their chances read low; why isn't settled** (`crates/core/tests/blind_odds.rs`,
   2026-12-22). 125 blinds shown at 10-90% were won 76.8% of the time, 65.5% expected: +11.3 ± 4.2 points. On the 106
   replayed, the oracle wins 4.2 ± 0.6 points more than this player; Best play's quick pass in its place, on 26
   blinds the test could carry, 8.5 ± 3.5 more (rough). Neither is shown to explain the 11. It isn't too few
   rounds, unlucky draws, Mr. Bones or, as far as replayed, old code; held consumables, unused in the simulated rounds, explain at most 3
   points. Leads found afterwards, not diagnosed: the bosses that turn cards down (oracle +8.2 ± 2.0; gap 25
   (a)) and Blackboard. A higher chance everywhere would move little: read 5-10 points up, 6-9 of 95 shops' first
   picks clearly and no skip verdict from play to skip or back ([H110](design-history.md#h110)); one read low on some boards only isn't
   covered by that. Open: the cause, the leads, the quick pass's goals (the queue's "What's left of gap 6").
7. **Shop ranking: ties told on the paired rounds and shops (since 2026-11-13); the long run's
   luck, a pack's cards and skip-or-play still by a margin, and the blinds before this ante's
   hardest round read without the shops before them.**
   *In play:* two shop options can be close enough that luck decides which is first; those are shown
   as a tie (≈), by what the simulated rounds can and can't tell apart.

   **What it does now.** Each option's rank carries what it owes to luck (`compare::Noise`): each round's
   and each walk's part in it, paired between options so that luck they share cancels (`compare::over`). An
   option is above another by a finding (`clearly_better`) when it's ahead by more than 2 standard errors,
   the paired error and a 3% margin for what no round shows added in squares. Slopes are read each way over
   two standard errors of the chance (`slope_at`), because the walk bends near no chance. The order is
   anchored on keeping your money (D8): nothing of the shop's sits above "next round" that isn't found better. The bot
   buys on that (`beats_keep`). The rank reads every blind left this ante (`Ctx::before`): simulated on the
   option's board where it has one, else read off its scores (register "A pack's or tarot's chance"). A
   joker the shops may still show is read beside your board on the same rounds (`beside_yours`,
   [H120](design-history.md#h120)); on a board that nearly always wins that shows nothing, 0.7-1.0 points
   too much on average.

   On saved risky Gold ties with cash the judge favoured one paid reroll this ante.
   Before Ante 8 it can't tell whether the gain lasts ([H131](design-history.md#h131),
   gap 17). Leaving still comes first. A change to that rule hasn't been tested.

   **How far luck still reaches.** On 54 saved shops, seeds 42-44, what the bot takes first differs by
   seed in 7, buying against keeping in 2. The error read is about 1.5 times too small for jokers and
   sales, 2-2.5 times for packs and vouchers before the margin; with it the bar is about 2 real standard
   errors at the median and short in the tail. The fixture `pack_pick_before_the_shop_behind_it` waits here.

   **Left.**
   - *An option exactly at the floor it is read at* (three wins in the rounds) can't fall, so it shows no luck shared with the
     others on the same rounds and is told from them late, or from one above it too soon. Put right for skip-or-play
     (`Noise::add_cut`, [H129](design-history.md#h129)), left in the shop: another reading that shows such luck changed 2 of 1,046
     comparisons in 40 low-chance shops, neither the top pick.
   - *The blinds before this ante's hardest round are read beside `value::Ahead`, not through it.* This
     bends "One source of truth", for now; the queue card "Gap 28: blind odds, shop survival and outlook
     chained" replaces it. Each blind is played from the board as it stands and the chances multiplied, so
     what one blind leaves the next is missing (over 0.05 off in roughly 11% of the owner's shops, the top
     pick moved in about 1.5%: gap 28). And the walk lifts the hardest round only: where a blind before the
     boss is at risk, keeping your money, a reroll or a buy that can wait reads low against what lifts that
     blind now (by how much: not measured). A second walk for the Big Blind beside the boss's was tried for
     skip-or-play and taken out: it spent the money twice. `Ahead`'s lift at each blind, sized from each option's own walk,
     would carry both.
   - *A joker that reads your money is played with the money you hold before paying for it*
     (`Board::dollars`), and a sale's board misses the sale's money: BAVANG04-3's Ante 3 Bootstraps read as
     the first take for money it wouldn't have (at $10 it beats the Big Blind 95%, at the $3 left 56%). The
     fix: each blind played with the money held then.
   - *Packs and tarots are read off their scores at those blinds.* That reading's error (0.03 of a chance
     on average, up to 0.30) isn't in the noise, and a pack read from its mean reads above its cards'
     average, which may be what leans packs toward taking. Each card's own reading, weighted as the pack
     picks it (`best_of_subsets`), would mend it, checked against the Celestial Pack.
   - *A reading's tail above the floor* can put a pack far above everything: BAVANG09-5's Ante 5 shop lists
     the Jumbo Arcana Pack at 51 times leaving's rank (how much is the tail: not measured).
   - *A hopeless round's options told apart on the margin alone.* Where every round this ante is at the
     floor (3 wins), the long run decides, whose own luck the error doesn't hold: on the 34 shops in trouble
     of the bot bench 1 of 32 first moves is found better by the margin alone. A leader its own chance's
     error keeps from being a finding goes below leaving while an option it beats goes above (3 of the 34).
     The run got through none of the 44 such antes, so it costs little.
   - *Two rules for a money card.* `money_only` takes your board's chances though Immolate also destroys
     five cards; the long run asks for one that changes no card. One rule.
   - *Ranks near zero.* Where the next ante is all but lost, the money's step-shaped estimate decides: in
     BAVANG03's Ante 3 shop both buying Card Sharp and selling it again read better than standing still
     (fixture `shop_card_sharp_sold_after_buying`; holds on seed 42, seeds 43-44 not read again).
   - *One 3% margin for every pair* (1% for a held planet, gap 32), for luck and left-out worth alike. At 1%
     selling Mail-In Rebate for $2 became a finding: what the long run leaves out of a joker's worth later
     is no luck, and a sale can't be taken back. That part goes only as gaps 33 and 36 (a) close.
   - *Not in the error:* the long run's own luck (0.3% of the rank at the median, 2-3% for one option in
     ten); the pool's screen; which bar and reroll cap a walk's first half chose; a Mr. Bones save's share;
     the next ante's bosses' fits and a boss reroll's.
   - *A pack's, a reroll's, a tarot's and a voucher's own estimate has no error of its own.* A deck change
     that adds or removes cards isn't paired with your deck by Ante 8, and a pack takes the best of its
     cards, so luck lifts it (under 1% where no card matters). A tarot's odds rest on 150 rounds: off by 3.9
     points (one standard deviation) at this ante's boss on 29 packs, more than the error shown. More
     rounds or pairing: which is the right fix isn't shown (600 rounds cost +14% on one pack). A tarot or
     spectral is on offer or held in 643 of the owner's 2,104 shops. Immolate, Familiar, Grim and
     Incantation read their odds on one of six drawn outcomes. What to test first: the queue's "What's left
     of gap 7".
   - *Where two estimates bend, `compare::over` switches between readings,* so near-equal cases can differ in
     error by a jump. *A chance of none or all of its rounds has no error:* keeping your money at 0 of 100
     reads as sure.
   - *No more rounds are simulated where options are close,* though rule 6 asks it.
   - *Skip-or-play ties as the shop's options do* (gap 39 (a)), so it leaves out the same and more: the Big
     Blind's chained runs and the skip side's boards read on your board's rounds.
   - A sale's score ratio also scales what its money finds (gap 17), so what moves that ratio moves
     near-ties too.
   - The simulated player's play rules read only the jokers and boss that act this round, never a debuffed or
     disabled one (`BlindRules::active`, H64). Still reading a debuffed joker: Constellation's growth (the retire list) and the joker
     order search (harmless).
   What's left but the first is one parked card, "What's left of gap 7".
8. **The policy weighs what a discard does to the jokers only in this round's points, and only in
   its digs.**
   *In play:* some jokers grow or shrink with what you discard (Castle, Hit the Road, Green Joker).
   The simulated player counts that for this round's score, not for what the joker is worth later.
   It plays on the board each discard leaves (`Board::discard`); a dig is scored on the board its cards
   leave (`dig_board`, `ChaseRound::lift`), and playing on is charged the same step for the fallback discard
   (`ChaseRound::spent`), by one measure for every joker in card.lua's `discard` context, with no list. A
   discard throws first the cards whose going helps most (`throw_order`). Weighing digs by the round's goals
   wasn't built: beyond winning, the oracle's gap there was at most 0.005 of a round (H24, H25).
   - Left in the policy: burning discards on pace (`burn_pays`) looks only at jokers that score by discards
     left (burning on the discard's lift was measured and lost up to 10.8 points); a chase counts only its
     first dig's board, playing on only its first fallback discard, not what its redraw adds, and scores there the
     plays the board before it picks (low with Burnt Joker, whose level can make another hand the best); the cards
     are ordered by each one's discard alone (not Burnt Joker's level for the set, Faceless's three faces);
     a junk hand's cards are the lowest whatever their play does to the jokers; cashing paying discards is a
     threshold, and Delayed Gratification's money isn't weighed.
   - Growers valued at their size now, and labelled so (`unprojected_growth`; a test keeps every growing
     joker in one of the three groups): Ceremonial Dagger, Glass Joker, Hiker, Caino, Fortune Teller. The
     save's own `unused_discards` could check the simulated player's discards.
   - Ceremonial Dagger's and Madness's eating of jokers isn't modelled, at blind choice or by Ante 8. It
     needs a joker's loss as an event the projection can price, for every joker; until then a Dagger and its
     right neighbour stay where they sit (`PLACE_UNMODELLED`). Measured, nothing changed
     ([H85](design-history.md#h85)): the Dagger's worth isn't settled (at two antes' growth counted from
     today, first on 8 of its 14 offers); Madness's growth moved the pick in 8 of 46, 2 better, 1 worse, 3
     even. What's left: a loss by Ante 8 measured in the growth runs (`sim::grown_over`); the bosses' odds
     need gap 28's chain.
   - Not modelled in the discard step: Purple Seal's Tarot (raised in play, BLZMQ7NJ: a Purple Seal 2♠ gave
     Justice, which won the round; the fix values the discard over the Tarots it can give, as
     `RANDOM_OUTCOMES`), and what Trading Card's destroyed card changes beyond the deck's size (Caino, Glass
     Joker, the counts Steel Joker, Stone Joker, Driver's License and Cloud 9 read: card.lua `Card:update`).
     In a projected round this round's targets are kept (Castle's suit, Mail-In's rank), and Campfire's reset
     after a boss isn't made.
9. **The long-run projection spends money on your main hand's planets.** A board that wants several hands
   levelled is valued as if it wanted one, the first of 200 rounds; where two are close, luck names it
   (another seed names another on 29 of the owner's 554 shop visits, [H90](design-history.md#h90)). Early in
   a run a planet or Celestial Pack ranks with leaving or below where one level moves the next boss little,
   as on boards whose hands are spread (the bot's B43IFPN9), and clearly above it where a level counts
   (A7LD1T91-2 Ante 2). Played on by the shop judge, it was even on all four shops tried, so to the next
   boss an early planet is worth about its money, as the advice reads it. Of the owner's 26 early packs
   ranked, 14 were clearly above leaving, 11 tied, 1 below (H58; the queue's "The bot's early boards spread
   over several hands…").
10. **Packs are valued in two places.** A shop pack and the same pack from a skip tag have their own branches
   (Meteor's by explicit planets, the shop's by an average), and a tag's pack has its size set in code, not
   read from the center's `extra` / `choose` (`pack_size`). In an open Mega pack, picking one card and then
   skipping the rest (for Red Card) isn't an option: the picks left aren't read from the save. The general
   fix: one pack valuation from the center config (`pack_value`), used by shop packs, tags and the open pack.
   A shop's Standard Pack is the expected best of cards as the game rolls them, counted by Ante 8, at this
   ante's hardest round and at the next ante's boss ([H119](design-history.md#h119)); its value is mostly its
   rarest good card (a Blue Seal is ×1.45-2.2).
   - Left: `Spending` counts a Standard pack as 0; Hone's and Glow Up's
     value leaves out a Standard pack's editions; a card picked from an open Standard pack isn't counted at
     the next ante's boss, nor at this ante's blinds for jokers that count your deck's cards (Steel Joker);
     an Arcana, Spectral or Celestial Pack's chance at that boss is read off its scores (for one playing
     card at this ante's hardest round that read 0.3 to 4.5 times its size), its best card picked and valued on the same rounds.
   - Planets are drawn from those the game offers (`offered_planets`). The game leaves out a planet you hold or
     the shop shows (unless Showman): counted for a Meteor Tag's pack (`celestial_share`, with Showman's repeats), not for the shop's.
11. **`advise.rs` still holds the shop options, tarot valuation and outlook inline,** and the outlook's
   heuristics note says growth isn't projected, which is out of date (`value::Growths`, `grow_antes`).
12. **Consumable slots, hands, discards and hand size grow only by a voucher bought now, and a
   slot only counts for Blue Seals.**
   *In play:* one more hand, discard, card in hand or consumable slot is counted from a voucher on sale now
   or a joker that gives it, not from a voucher you might buy later; and a consumable slot is worth something
   only for Blue Seal planets, not for a tarot you'd hold in it.
   A voucher on sale is played: By Ante 8 through its `Gain` field (`voucher_gain`), at the next ante's boss
   with its own hand, discard or card. A planet's chance there is still read off its scores, a tarot's off its
   reach.
   - *Worth* ([H109](design-history.md#h109)): a slot more is hardly used; a growing joker's growth on the
     voucher's round moves By Ante 8 by ×0.87-1.18 (Grabber beside Green Joker reads low, Wasteful high) and
     no first pick. Not measured: Antimatter (not valued by Ante 8: a joker slot is worth what the shops
     ahead put in it), what vouchers to come do to a pick, and a tarot's targets in the hand of a Paint Brush
     bought in the same shop.
   - *Paint Brush,* which the owner bought in all 10 run-antes they could, ranks 1st to 9th, under leaving on
     6 of the 10; the judge reads it 2 better, 2 worse, 6 within ([H84](design-history.md#h84)). Its price
     takes most of the card's worth back. Open: whether the price is read right (×0.68 by Ante 8 on $10 with
     $22 held, ×0.98 with $60; the queue's "A price's interest read along the money's path"), and whether the
     card pays past that boss.
   - *Left:* what a slot does besides Blue Seals (a tarot kept for its target, Observatory, Perkeo); a held
     consumable isn't charged the Blue Seal planets it keeps out (few, H109), but for a money card held to a shop
     ahead; Blue Seal cards aren't kept in hand in projected rounds, which
     play to an unbounded target, so a discard more is worth about nothing there (×0.99-1.03); growth, DNA's
     opening hand and the choice of which joker a find replaces read today's round; the economy, Hone / Glow Up
     and Planet Merchant vouchers have their own blocks.
   - The general fix: consumables held at round end as an output of the simulated round, projected rounds
     played to the target of the blind they stand for, and the projected round read wherever the projection
     reads a round.
13. **The long run doesn't know the run ends.** The projection values money, rerolls and packs as if the run
   went on past Ante 8, so near the end skips are undervalued and spending overvalued on a board that already
   beats what's ahead. The general fix: its horizon is the win ante, and what's left past it counts nothing. At the
   win ante no next ante is read (`next_boss_pool`), and a held tarot's deck counts nothing in the last boss
   blind. Six Economy copies near the end (+$240 at Ante 7) still count (fixture
   `skip_or_play_double_tags_kept_economy_plays`; H122).
   - In the shop, skip-or-play takes the money you have now, not what each option would leave; the shop
     ranking doesn't weigh skipping the next blind. The jokers the shops ahead may show are measured on your
     board as it is, not the one a skip grows, and the tag text says so.
   - (a) *Boss rerolls* (Director's Cut, Retcon) are valued on the money's walk where the money left pays the
     $10 (button_callbacks.lua `G.FUNCS.reroll_boss`): each boss kept or rerolled, whichever the board does
     better against by two standard errors (`Scores::with_reroll`, `Ctx::reroll_into`). The keep-or-reroll
     verdict (`BossReroll`) comes only at the boss's own blind select. Still left of (a): Retcon's rerolls
     past the first; this ante's reroll and the next's paid from one walk's money; the pool a reroll narrows;
     a pool of one least-drawn boss; a find that beats the boss itself (Chicot, Luchador) counted with the
     reroll on top; Credit Card's debt; the reroll in `value::Ahead`; the fits' luck (gap 7); the $10's worth
     past the win; the verdict on the shop ranking's measure and ties (gap 39). The voucher's note and the
     blind select read your board as it is, not as the blinds before the boss grow it (Q815VJET: 0% → 3% two
     blinds before, 0% → 33% one before; gap 28). The bot doesn't use one (the queue's "The bot rerolls the
     boss where the advice says").
   - (b) *"Anticipate earlier"* (the owner, 2026-11-19): at Antes 5-6 only By Ante 8 could see a final boss
     the board can't beat, and it plays rounds with no boss. Read as the chance against the five final bosses
     it would move the pick in 10 of 71 shops and win no more by its own reading (23.4% a shop either way): not
     built ([H100](design-history.md#h100)). Open: a pack or reroll read as its draws, not their average. A
     later try should know the projection is about a quarter of what boards reach by Ante 8 as seen from Ante
     5, and that three of the five bosses are about a plain target in the simulation (gap 15).
14. **You can't keep a joker out of the sell choices.** Every choice that makes room may sell any joker that
   isn't eternal, also one you're finishing for a reason the advice doesn't weigh (a Gold sticker:
   `missing_gold` is shown, never weighed), and a pack's joker counts as if you'd make room for it. The
   general fix: a per-joker "keep" on the page, kept with the run, that every sell choice respects as it does
   eternal. A Gold sticker goes to every joker held when the run is won (misc_functions.lua
   `set_joker_win`), so a kept joker is a condition on the win: its slot is taken in every plan, and what
   makes it useful is worth more, valued only through win chance, never as a goal of its own. Raised in play
   twice (Arrowhead at Ante 7; Superposition at Ante 2, where Death went on a second Steel 4♦ while the owner
   was moving to Straights). Deck shaping's own value is gap 27.
15. **Bosses whose rule isn't in the simulated round are played as plain blinds.**
   **What's simulated:** the suit and face debuffs, The Pillar, Verdant Leaf, The Manacle, The Needle, The Water,
   the bosses that turn cards down (gap 25), The Hook, The Serpent, and the scoring bosses (`engine/score.rs`). The rest only
   change their target, said as "not simulated" on the blind. Chicot disables a boss in every round ahead;
   Luchador's sale isn't a move. The next ante's boss, not drawn yet, is one of those the game can draw there,
   each as likely, in every simulated round (`next_boss_pool`, `get_new_boss`; `pool_unmodelled` says which rules
   are missing).

   **Cerulean Bell** keeps one card of each hand selected, in whatever you play, discard or use a card
   on. Best play's moves for the hand on screen all hold it (`RunState::forced_cards`, `play.rs` `moves_of`),
   and so do the cards a tarot goes on; a copy Death makes of it is kept too (`forced_after`)
   ([H133](design-history.md#h133)). Left: the simulated player plays without one, in this blind and before it,
   so the blind's chance, the hand mix, the tarots' chances and the choice of a tarot to use first leave out what
   it costs. A tarot isn't valued
   where the card it keeps is one the tarot's effect can't be told on (a Stone card). The save marks a copy
   made of the card too, but not which marked cards are selected (`forced_cards`): of two marked both are held,
   though the second may be free; of three or more only the first, as Cryptid's copies are free. Cryptid and then
   Death on the same card leave four with two of them selected, and the moves then hold only the first.

   **The Hook** (`score::pressed`) takes 2 held cards before the hand scores. An estimate averages every pair it
   could take (D15), as each is as likely; what a play *surely* scores is the pair that costs most
   (`Play::sure`). Best play shows one card order for every pair ([H108](design-history.md#h108)). A held card's
   worth is measured there against a card drawn in its place, and a dig with a junk hand goes on only with the
   chance the Hook spares the plan's cards. Revisit the average if the Hook boards or their oracle gap get worse,
   a round is lost on a finish that won only on average, or its cost shows in the timings.
   Left: later hands keep the cards it took; on the last hand a play that wins only on average isn't weighed by
   its chance over the pairs; the junk hand's size isn't a move; a plan that loses a card isn't resumed, nor are
   the cards drawn for those taken counted toward it; a card Trading Card destroys isn't carried on; a golden case would need the cards it took recorded. On every other
   board a held card is measured left out, not against a card drawn (Raised Fist: a 9 beside a King isn't kept).
   Tried and not kept: the drawn-card measure on every board (held-card boards −3 to −8 points), the same with the
   other cards thrown drawn too (−12.5), and a held card weighed against what the dig gains (−0.3 to −1.8 on four
   hands): retry the last when the chase predicts its round better or the oracle throws cards this keeps.

   **The Pillar** debuffs the cards played this ante: the save's marks and those the simulated rounds before it
   play (`Card::played_this_ante`, `Board::played_ante`; blind.lua `Blind:debuff_card` ported as
   `Board::debuff_cards`). Best play counts what its cards cost there (`value::Ahead::played`): 32 random sets of
   5 cards played on the same chained runs, each card's cost fitted by suit, rank and extras, counted only where
   the sets together move the runs (register). Of 38 moved picks 4 are better by a judge that plays on through
   the ante (+3% to +48%), 2 worse, the rest ties or unclear. That judge is `BAV_JUDGE_CHAIN=n`
   (`tests/history.rs`; it shares `Ahead` and the simulated player with what it judges).
   Left (the parked "What's left of gap 15: The Pillar's cost read per card…"): (1) each card's own cost tested
   with its standard error, not each group's weight (a suit's cost leaks onto other cards, noise passes); (2) the
   simulated player's plays and digs steered by the cost (only its finish and fillers are: rule 3), its fillers
   weighed against the card they draw; (3) a card made or changed in the round costs nothing; (4) the groups
   built from the engine's `hand::is_suit` and `card_id`; (5) the sets played in batches that stop once nothing
   shows (the cost: +32% on Pillar hands). The boss's own row ahead, the shop ranking's, and the find `Ahead`
   sizes on it count only the cards already played (said on the blind). In the save, a joker or consumable added
   or removed during the blind sets it again and debuffs this round's played cards too; those still read as played
   before it (said). A card Midas Mask or Vampire changes keeps its mark, unlike the game.
   Fixtures: `pillar_last_hand_keeps_steel_and_stones`, `pillar_blind_set_again_by_purple_seal`,
   `pillar_this_rounds_cards_replayed_unplayed`; `ride_the_bus_queens_dig` is pending (the cost doesn't show on
   every seed).

   **Verdant Leaf** debuffs every card until a joker is sold. Best play tries selling each joker as a first step
   against keeping them all (`leaf_sales`, "Sell X, then"), a step clearly worse dropped early, and on a tie a move that wins now with no sale first; the simulated
   player sells the joker that leaves the round scoring most over its hand and 8 deals (`leaf_sale`,
   `LEAF_DEALS`), 0.012 under the best sale on average. A sale is worth only what it does to the round, as winning
   there wins the run. A bend of rule 1 for now: its money is left out in the code rather than valued at nothing,
   while the rest of a win there is still valued as if the run went on; the queue's "Gap 13's horizon at the win
   ante's boss" replaces it.
   Left: what a joker sold does itself (Luchador, Diet Cola, Invisible Joker) and what it gave while held
   (Juggler's hand size, Drunkard's discards: gap 22); the simulated player's sale goes by points alone, not Mr. Bones' save or money (the blind
   says so); Campfire's reset after a boss (gap 8). No fixture holds an active Leaf (a unit test builds one).

   **The Serpent** draws exactly 3 cards after every play or discard, whatever the hand holds (state_events.lua
   `G.FUNCS.draw_from_deck_to_hand`; `score::refilled`), in every simulated round. The player knows it: it tops no play
   up, throws or plays one card a dig, counts 3 cards a dig in its odds, makes its later hands of the cards the ones
   before leave (`playing_out`), and discards nothing after which its best hand scores no more (`dig_shrinks`)
   ([H127](design-history.md#h127)).
   Left (the parked "What's left of gap 15: the simulated player at The Serpent"): (1) that pace is low, so a board that wins by
   a fair hand each time (a made board of Pairs, 15% where the old pace won 49%; 5 points at most on a saved one) digs instead, and
   spends discards that would pay (Green Deck, Delayed Gratification); comparing the lines wins more for 6 times the time;
   (2) with Blackboard five cards thrown can be better than one (4 saved boards 6 to 10 points under the old player), and a dig
   that pays by the cards thrown (Castle, Hit the Road) still throws one; (3) with 3 or 4 discards the
   hand grows past 12 cards, and the quick pass there takes up to 3 times as long, a shop in that ante up to 1.6 times.
   Fixtures: `serpent_*`.

   **Read wrongly today** ([H124](design-history.md#h124)), a card in the queue: *Crimson Heart* read 0% in the
   blind on a board that won (one seed), perhaps as the joker disabled in the save stays so all round.

   **The general fix for the rest:** the game's press-play step (blind.lua `Blind:press_play`: The Tooth, Crimson Heart) in the
   engine's `score`, as The Hook is, with The Tooth's money, now only in the round's outcome, in the round's
   value. The parity tier's known differences here are Amber Acorn and Crimson Heart, and one Pillar setup (D17). On `boss_hook_ante1`
   Best play's early cuts were the weak spot; since gap 1's halving every seed picks within 1% of the best.
16. **What isn't valued ranks as worth nothing, and rent cost a full board only planets (until 2026-11-18).**
   Effects the valuation doesn't cover (Ectoplasm, room in the consumable slots, some tags and vouchers; By
   Ante 8 also The High Priestess's planets, and what Hex or Ankh leaves of your jokers) say
   "not valued" or "not modelled" and add nothing to the ranking: a person reads the label, a player that takes the top option
   never picks them. Empty joker slots are filled with stand-ins for what the shops ahead would sell, even
   when no shop is left before the boss. What a reroll may find is the pool's jokers without editions: a
   Negative (0.3% a card) is a joker and a slot. Gift Card and Credit Card still say "not modelled" when
   sold. The general fix: each "not valued" effect through the one measure, and stand-ins only for the shops
   still ahead (with gap 13's run end).
   - *Rent and one-off money* are on the money's walk: the finds an option is compared with, the empty
     slots' and the replacements for jokers let go are bought with the run's money, then planets; rent on a
     board whose rent outruns its income costs the finds it can no longer buy (H49, H52). A joker sold later is held
     some rounds with its rent, then sold for a find bought on the walk (`held_for`).
     `shop_eternal_rental_while_renting` guards the rent in the long run and on the walk.
     `shop_splash_eternal_rental_half_renting` holds by the tie margin only, on 4 of 5 seeds
     (fixtures repo, `reviews/bot-bosses-met-2026-12-25/splash-seeds.txt`): why Splash comes so near leaving is gap 27's.
   - *Left, rent and debt:* once the money pays for no find, more rent costs nothing (a board in debt for
     good sees no loss from another rental; an end debt counts as $0). Paying a debt by selling jokers needs
     which of your jokers go decided on each option's money: it is decided once, on your board, so an
     option's board keeps a rental yours keeps (too low by that, in the safe direction). Leaving's walk never
     sells a joker to stop its rent, so leaving still ranks below Mad Joker on
     `shop_third_rental_into_debt` (waits on gap 17).
   - *Left, three reads of the leftover:* (i) money past the line is valued two ways, a benchmark find's
     price saved at $20 a level, an option's own price on the `spendable` curve, which bends "One source of
     truth": on a board between $25 and $55 an $8 joker comes out about 0.05 of a level ahead of the $5
     find where it should be behind. The fix is the option's price above the line at the walk's rate, or one
     curve for both. (ii) A debt at the end counts as $0, so on a board in debt either way a rental can read
     higher than before; the fix would read a debt as what paying it back costs, bounded by the room. (iii) `saved` reads
     three references, so an option can add levels past the cap. All three tried as local fixes and not
     kept: the spare difference on `spendable` moved prices the wrong way; (ii) moved nothing where it was
     written for; (iii) is sound but moved no state tried. Which of the two rates is right: not measured.
   - *Are the advice's rental buys wrong?* At Antes 1-3 the owner bought 2 of 15 fading rentals
     ranked first, against 11 of 23 fading non-rentals and 19 of 27 other rentals
     ([H103](design-history.md#h103)). Which buys help a run is open. For a perishable rental
     that runs out before Ante 8, the projection charges a new buy rent for its remaining rounds
     (`held_for`). Once owned, it drops out of recurring rent (`owned_rent`, `lasts`). The spending
     walk charges rent, and selling now credits one round's rent less income (`sold_now`,
     `round_flow`). A held Negative ordinarily frees no slot on sale, so the walk keeps charging
     rent past expiry while it stays on the board (`board_rent`, `swap_yours`). The game also
     charges rent after expiry (card.lua `Card:calculate_rental`). See the parked card "What's left of gap 16:
     rentals that fade, and small reads of rent and money cards".
   - *The money cards* (The Hermit, Temperance: `Pays`) are valued at their best moment: used now, or held
     to a richer shop ahead ("The Hermit · hold it", `hold_plan`, `ShopOption::hold`), its slot a fewer for Blue
     Seal planets until then; a pack's is used at once. A held one's "(you have it)" option is told from
     holding it. The owner settled the direction (2026-11-26): "use it later when you have more money (if
     low)". How much holding pays isn't proven: a later pay counts as money now, which reads holding high
     (the queue's "The Hermit held for a richer shop"). Not modelled: a second money card held; more money
     buying more in between; a held Temperance's pay on the board an option leaves; a slot's other uses; sell values grown by
     Egg or Gift Card; The Hermit used before a round's cash-out; Temperance used after the shop's buys
     (`order_tips` says it); skip-or-play counts a held one as used either way; The Fool copying the last
     tarot used.
17. **The money's finds add every joker's gain and count a full board's swaps in two units.**
   *In play:* what your money will still buy. The advice plays your dollars forward through the
   shops to come, and this gap is about where that reads too much or too little: which joker a new
   one replaces, and how several finds add up.

   **What it does now** (`survival_with`, `money_value_with`; register "The money's walk"). Money is spent
   shop by shop as a player buys, on 2,000 walks. In the shop you're in only its rerolls count (its cards are
   the options). Before each later shop come the rent, the cash-out and what a round pays on the board the
   option leaves. A joker is bought from the shop it shows in, never from one already left. Every walk starts
   from the board the choice leaves, with your jokers a find may take the place of, through one constructor
   (`BoardChange::start`, H78). A full row swaps as a player does, each joker taken off once
   (`Kept::given_back`, `Kept::owned`, H75, H81). A row with none to sell has no place for a find
   (`open_slots`). Leaving walks out of the shop. To the Moon pays a rate on the money held.

   **Do the shops ahead find more than expected?** [H132](design-history.md#h132), Gold Anaglyph
   bot, e5a7232. The next boss reads low even counting losses before it. No clear excess from
   the jokers retained at their first seen values. In points per 116 next-ante starts, 95% ranges
   resampling game seeds, changes counted on arrivals only:
   - Relative to the forecast, keeping just surviving originals and shelf finds leaves −15.4
     [−19.8, −11.5]. Shop Buffoons add 6.8 [3.7, 10.7], skip Buffoons 6.5 [1.7, 12.3],
     other sources 2.3 [0.4, 4.9]. Together +0.2 [−3.9, 4.2] against a miss of +24.4
     [17.5, 30.0]. Large changes cancel. The forecast omits shop Buffoons and the Buffoon
     Tag's pack here (gap 39 (a2)). Gross contributions depend on order and give no money
     back. Correcting for the starting simulation's offset gives +1.5 [−2.7, 5.5] overall.
   - In separate matched tests on play starts, direct simulation less the walk for plain finds
     together is −1.1 [−4.6, 2.0] points on 25. On 35 matched offers, saved card less gated
     pool gain is +1.4 [−2.2, 6.8]. No sign the walk buys too little on the first shelf.
     Removing its buy bar adds 0.2 [0.0, 0.7], disabling paid rerolls costs 2.7 [0.2, 5.7],
     forbidding swaps of originals costs 3.0 [0.5, 6.5]. A simplified paid pack in nine
     Ante 1 shops adds 3.1 [0.8, 5.4] after shelf buys or 2.6 [−0.5, 5.5] before them.
   - Back on 116, after status changes, joker counters add 7.9 [3.3, 12.6] and hand levels
     3.8 [2.1, 5.8]. Still +10.8 [5.5, 15.9] unexplained at that point, including +7.1
     [2.6, 11.4] over the simulation even on the board and boss faced (gap 6, play and luck
     mixed). The oracle gained 0.6 [−0.2, 1.4] on 106 boss boards and 2.4 [−1.0, 5.7]
     on the 26 at risk. The older 412d099 batch showed more from finds where the forecast
     was low. There, counters add 3.1 [−2.0, 10.2], levels 3.9 [1.6, 7.4]. All in hindsight.
     Skips occur in 94 of 116 windows. Without any Meteor skip, levels add 2.6 [1.2, 4.3]
     and 4.0 [1.5, 7.6] respectively. Testing predictable levels is parked, as are growing
     and fading jokers (gap 28). No causal split or size of a correction established.

   **Against the money played on** (`shop_playon.rs` `money_finds`, 25 shops): this boss 0.022 low, the next
   ante's boss 0.028 high (mean errors 0.041, 0.062). On 12 full rows about the same lean, at a power that
   can't see one under about 0.06. On shops with a rental the walk reads about 0.06 high, much of it the
   judge spending what rent then takes; a lean against every policy stays on 8I93CDBG a3-r6, CFWUUN7H a1-r2,
   BLZMQ7NJ a3-r7 and RB51DNGQ a3-r7 (the queue's "The money's walk on a board with rentals…"). On the
   owner's blind selects next-ante chances showed 0.70 on average, 0.80 got through.

   **One more paid reroll on a risky tie** ([H131](design-history.md#h131)). On 22 screens,
   10 seeds, the paired judge read +1.95 ± 0.79 percentage points through this boss and
   +1.03 ± 0.50 through both (two sets of shop draws averaged, Ante 8 once, SE across seeds).
   At Ante 8, +2.01 ± 1.08 on three seeds. Earlier the gain through both was +1.08 ± 0.91,
   then +0.12 ± 0.12 on separate shop draws by seed, almost all of the latter after buying
   nothing on the roll. Whether the gain lasts is open.
   Only 85 buys on 1,056 rolls. Even a gain of 24 points at this boss can fall short
   when the next looks lost ([H121](design-history.md#h121) covers zero wins).
   The policy can count jokers about to expire and overlooks Mr. Bones saves. Scoring
   misses shop spending on Bull and Bootstraps. The safer ties differ in boards and
   horizons too. A change to the tie rule hasn't been tested.

   **Tried, not kept.** Gains multiplied: small finds on a hopeless board stack into a near-sure pass.
   *Tried 2026-11-29:* finds combined by each joker's own scoring steps, as the game's score is: the next
   ante's boss 0.082 high against adding's 0.033. Why, not proven: jokers acting on different hands may not
   stack (one board), or the version multiplied every joker with no scoring step (Four Fingers, Mime, Hack,
   Dusk, Pareidolia). Queued: "The money's finds combined on the hands they act on". Other buying bars tried
   again under the chosen reroll caps: 8 picks moved, −0.054. The walk without the option's board, or
   without swaps: worse. No over-buying was shown on the owner's runs, by a judge that then charged no rent
   and stops at the next ante's boss.

   **How the picks were judged** (to redo it). The 144 shops are
   `tests/fixtures/private/shop_judge_states.txt`. The picks: `BAV_SHOP_PICKS=<dir> cargo test --release
   --test shop_picks -- --ignored shop_picks --nocapture` on each side (the base's in a `git worktree` with
   `tests/shop_picks.rs` and `tests/common/{stamp,source_hash}.rs` copied in; `BAV_SHOP_STATES` for another
   list, `BAV_ONLY` to filter). The judge: `BAV_SHOP_PICKS_BEFORE=<dir> BAV_SHOP_PICKS_AFTER=<dir> cargo test
   --release --test shop_playon -- --ignored shop_judge --nocapture`: every moved top pick, old and new,
   played on the same shops and rounds, averaged over its two policies, better or worse past two standard
   errors; cached in `shop_judge_cache.tsv`; 20 s to 15 min an option at 12 trials (`BAV_PLAYON_TRIALS`).
   An option can be a sequence, `a+b+c`. What to know when reading it:
   - It stops at the next ante's boss, so what a deck change, a voucher or a pack is worth after that it
     can't say; playing one or two antes further told fewer choices apart on a proxy sample, though the
     archived patch also zeroed out round cash-out past the next boss ([H121](design-history.md#h121)).
   - A pick is the first option the run can pay for, as the page greys out the others and the bot passes
     over them. Before 2027-01-01 an option out of reach could stand first (10 of the 144) and hide a
     change behind it, so both sides' picks must be from the same version of the check ([H137](design-history.md#h137)).
     Behind an open pack that is told on the money before the pack's pick, as the advice tells it (gap 32): what
     Temperance or The Hermit would pay for is left out, and what Wraith's $0 no longer buys still leads.
   - A verdict goes by the run's chance to be alive after the next ante's boss: every blind up to it got
     through, a round Mr. Bones saves counted ([H139](design-history.md#h139)). Its player picks by chances on
     score, without his save, so it can sell him too early, or once he's used up. Where the next ante is
     lost either way a real difference at this boss reads as within: `shop_playon` prints this one apart.
   - Every option's branch then shops the rest of this shop by its policy, while leaving walks out. So an
     option is credited with what is bought after it. A move to or from leaving, or of several things, is
     also read walking out after it: a pack that beats a pair by buying the pair too shows there
     ([H111](design-history.md#h111)). The policy buys only jokers and rerolls, so in a move between a pack and
     something else each side does the other's too, after its own, where it still can and a joker doesn't cost
     the row: the verdict says which to do first, and 0.000 mostly that both get done, not that both
     are worth doing: to see that, play each with `+leave` in `shop_playon` ([H139](design-history.md#h139); the queue's "The shop judge's pack against something else"). A side that names no sale gets the judge's own best
     one, which leans against newer code.
   - Written `-`, not played: a Standard pack, a playing card picked from an open pack (a joker picked, or
     the skip but with Red Card, is played: gap 32), vouchers but Seed Money, Money Tree
     and the six that change a round. It doesn't count a tarot held for a better moment, or a second deck
     change after one that destroyed or added cards (the queue's "The shop judge's policy reads a held joker
     as the rounds left it").
   - Not comparable with later verdicts: those before 2027-01-02 went by the two bosses' own chances
     multiplied (of 17 clear ones read both ways 4 changed between clear and within, none turned round); those before 2026-12-04; before 2026-12-25 those on a board with
     Chaos the Clown and, by less, any with a Buffoon pack, a reroll or shops ahead; and from before 0625b26
     those on Judgement, Wraith or The Soul into a full row, whose sign can be wrong (BAVANG17-6 a3-r4 +0.008 to
     −0.332, BAVANG23-9 a6-r14 +0.025 to −0.170).

   **Left** (the queue's "What's left of gap 17" has the letters):
   - *How finds add up:* the gains add, which on the one board tried reads Chips against Mult on a Pair low
     (3.4 against 4.13), two +Mult on a Pair and jokers on different hands high. A narrow-spread board needing
     every score ×2 still leans high (8I93CDBG a3-r6). The option's own board multiplies the finds' gains
     (`Kept::together`), a unit error; an accounting that fixes it moved picks the wrong way. The walks on
     chances and strength still read the joker an option bought and a find in two units, so a weaker find can
     take a stronger one's place. Why sales that leave a slot free read lower with rerolls ((k)) isn't traced;
     likely the policy's budget, the bar chosen before the caps.
   - *Two models of what money buys:* By Ante 8 values money as finds, then main-hand levels; survival as
     jokers found; multiplied in the ranking. What the walk leaves buys planets only, not the events a growing
     joker takes.
   - *The walk's own finds* carry no stickers, though from stake 8 30% are rentals ($3 a round uncounted),
     and earn no money; nor does a Buffoon pack's unseen pick or a joker Judgement, Wraith or The Soul makes
     ((c)). A joker found is read on 60 rounds (gap 7). Leaving's next-ante chance (a pack's, a planet's) is
     read off its scores, up to half a round off its simulated one.
   - *Which joker goes:* the walk picks the one a find replaces by its scores, not its money; it never sells
     one to stop its rent (`shop_third_rental_into_debt`), and a swap's sale money comes after the find is
     paid for. In `Spending` no joker's sale but one's that runs out is paid.
   - *A round's money:* at this ante's plain blinds' rate for every round ahead; Rocket's rise and To Do
     List's changing hand left out; a perishable's money counts past its last round; each joker's money past
     the threshold on its own, so a copied money joker counts twice when its copy is sold; Egg's value spent
     before it's sold; money made while a round is played comes after the interest is read ($0.09 a round on
     the owner's play, (h)).
   - *To the Moon owned:* its interest past the cap and the levels read the jokers' money apart, so a dollar
     can count both ways, and past the line it buys levels only. No saved state owns one.
   - *Boards an option leaves:* a Negative's rent once it runs out or is let go is paid on to Ante 8; what an
     unopened Arcana or Spectral pack does to the row, and Ectoplasm's Negative slot, aren't seen; Ankh's and Hex's row is an expected one (heuristic, labelled); a made joker sells for its rarity's mean; a running-out rental's later rent
     isn't saved with an Eternal or a pair in its place ((ak), (al)). Skip-or-play has no next-ante strength of a tag's joker,
     and reads money past the cap on your row on both sides ((s)).
   - *Hermit's and Temperance's win chance* reads higher on some weak boards since the walk gives a find under
     three wins its mean score (`Scores::ratio_for`).
   - Fixture `shop_gluttonous_spent_below_interest` is still open: to the judge the buy is a wash, an ante
     further too (gap 40).
18. **Growth is played for at Best play's own move, the simulated player's finish and its plays
   that cost no pace, in its digs only as this round's points (gap 8), and a joker the projection replaces counts only in this ante's blinds ahead.**
   *What it does now.* A round's value (`RoundGoals::value`) counts what its hands and discards leave the
   jokers a round changes, by Ante 8 (`joker_worth`) and in this ante's blinds still ahead (`Ahead`, both in
   the register). So with Square Joker Best play leaves out a fifth card that doesn't score and plays a
   4-card hand that doesn't win yet on a safe round (`square_four_card_two_pair`). The simulated player
   finishes with the winning play worth most (`finish_play`), looks one hand ahead at the play that grows the
   jokers most (`play_on_instead`, `growth_play`, gate `playing_on_adds`), and with no win on the table takes a
   growing play that costs no pace (`spare_instead`, `line_pace`). How jokers grow by Ante 8 is measured from
   simulated rounds (`value::Growths`), yours a second time by a player who plays for them (`played_for`). A
   counter a round moves (Loyalty Card, Yorick, Seltzer: `Joker::counter`) counts in the blinds ahead.

   *Left:*
   - **The quick pass can read growth too high:** one more Chip on Square Joker at 0.164 of a won round
     against 0.012 on the full pass (A2LFYPWG a5-r13), Obelisk's ×1 at 0.53 against 0.29 (FHEJG3QR a3-r5).
     Two states; how common isn't measured (H88, H114).
   - **The player's digs and junk hands:** digs are chosen by points; a junk hand's cards are the lowest,
     whatever they reset. Weighing them by the goals gained 0.0006-0.001 of a round for 30-80% slower rounds:
     not kept; a cheap test of which parts are worth the futures comes first. Cards that pay at round end stay
     out only while the rest keeps pace.
   - **A play that gives up pace for growth isn't weighed** (`psychic_kings_zero_score`: Kings that score 0
     over the owner's Pair of 4s, which the oracle puts 0.76% ahead, inside the tie). Pace tests at 80% of
     the policy's or lowered by the growth: not kept (slower, or worse on seals).
   - **The look-ahead** goes one hand deep, so at Loyalty Card's count 0 it stays shut where two hands more
     would land the ×4; tries one growth play; takes the win after it as the same cards; counts a fade every
     hand takes (Ice Cream) as spared; its futures don't look ahead, and Lucky Cat's growth isn't seen by the
     pace test. Finding that win by `finish_play` would answer two of these (not measured).
   - **Growth by Ante 8:** a difference now is carried whole, so a Ride the Bus or Obelisk reset is priced as
     lasting the run. A joker the plain runs use up is worth nothing, so no line that keeps it is tried
     (Ramen with fewer discards). A shop's joker keeps the plain player's growth. Vampire isn't measured
     (`GROWS_BY_TAKING_CARDS`). The runs use this ante's sizes and your board as it is. Gros Michel is read as
     lasting (H104).
   - **The blinds ahead (`Ahead`):** the next ante and a skipped Big Blind aren't counted; the blinds are
     played without goals; between them only the round-end reset and targets happen, not Popcorn, Turtle Bean,
     Gros Michel, a perishable's rounds, rent, money or what a round does to your deck (gap 28). The shops'
     find is a multiplier on every score, sized on the boss, the first shop's standing for the Big Blind's. On
     a board the shops leave near none, `AHEAD_FLOOR` binds, and what $10 adds there has no measure (with two
     blinds ahead the dollar is off by 0.018 of a round). A card worth drawing is added, not combined in the
     odds, so with growth it can pass a sure pass. Money made before a mid-round outcome isn't carried.
     `ride_the_bus_queens_dig` is pending on gap 15: The Pillar's cost per card, fitted on few sets, doesn't
     show on every seed.
   - **Counters:** measured from your board as it is and added to the numbers' shift; the reference is a count
     no won round leaves; Yorick's 23 values read between 8 measured. By Ante 8 only as progress to a step
     (`counter_lasting`), credited in the last turn too though no step lands (gap 13).
   - **The deck isn't counted:** a card a play destroys or changes costs nothing in the round's value. Vampire
     is one-sided (Best play feeds it Steel or Glass freely). A Glass card's 1-in-4 break isn't played (card.lua
     `Card:shatter`): it costs a median 0.4% of the run's worth, at most 2.1%, and would put a move scoring no
     Glass first in 2 of 15 sampled rounds; a Glass Joker isn't credited the break
     ([H86](design-history.md#h86)). Hand levels a round changes aren't counted (The Arm, Burnt Joker, Space
     Joker), nor what grows when a played card is destroyed (Glass Joker, Caino). The fix: the engine reports
     a step's lasting card and level changes, valued through `deck_value`, `without_new_glass` and `planet`.
   - **The hands' times played:** Supernova's counts are carried to Ante 8 (`Growths::plays`,
     [H92](design-history.md#h92)). What one play leaves it isn't counted in Best play: to settle it, a judge
     that plays each pick past this ante and leaves the worth under test out of its score (a queue card).
     Obelisk's aren't carried: which hand leads is a threshold, neither a mean nor a rate says it (but where a
     Supernova is yours or on offer, a projected Obelisk reads the mean counts too). A Supernova
     the shop could still offer is read on today's count and says so; the next ante's part of a shop's rank
     reads every grower at today's size. The quick pass counts no shop ahead, so `Ahead` can read a joker's change
     there far too big (seen for Supernova, others not measured).
   - **Growth against win chance:** on 2 of 40 of the owner's hands at risk the quick pass gives up about 4
     points for growth (H107); whether that pays isn't measured.
19. **The card order tried is one proposal, checked, not a search.** The engine proposes the order its cards'
   effects say scores most, and keeps it, or either half, only when the whole hand scores more as played
   (`engine::score`). Where an effect reads a card's place (Photograph, Hanging Chad, Raised Fist on a tied
   lowest rank) the proposal can miss a better order, never claim one that doesn't score. A gain in chips
   alone (Hanging Chad on a Foil card) is never proposed; an order that earns less money or leaves the jokers
   in another state isn't taken, though it might be worth more; and it's chosen with every roll failing. The
   general fix: for each effect that reads a place, each candidate for it (at most 5 played cards, or the tied
   held ones), the rest arranged with it fixed, all scored as played; an order that changes money or the
   jokers handed to the caller's valuation. Then see whether `sim::strong_plays` still needs its flushes that
   start at each card: with Photograph, Hanging Chad and Joker the Flush K A A Q J scores 3,852 with the King
   first, 1,308 as the engine orders it ([H118](design-history.md#h118)).
20. **Big hands: moves from the structure, screened by their score now.** A hand of more than 12 cards gives
   Best play the plays whose cards can all score, over every card (`sim::scoring_plays`), each also topped up
   with the least-worth cards outside it, 256 in all (`BIG_HAND_PLAYS`), and the discards of the hand's
   structure (`structure_discards`) (D10). In a hand of more than 16 cards (14 where every card can count) the
   simulated player picks from the strongest few plays of each poker hand (`best_play_strong`,
   [H118](design-history.md#h118)). On timo-PC at the page's 30 s all 17 saved huge hands answer
   within 30.4 s (d03c47d, 2026-12-26), 9 decided, 8 with the best so far; the 2 blind selects before one in 28 and 30 s.
   At The Psychic with 15 cards or more it can miss far more than below (the queue's "At The Psychic with 15
   cards or more").
   - *Time limits* (D22): on the page a blind's quick pass answers at 30 s ("let it finish" lets it run on);
     `analyze --deadline`, `--budget` (the same stops at a count of simulated decisions: `progress::Clock`,
     `Fork`) and botrun's for every pass. A shop answers with its first ranking, a blind select with what it
     has, each naming what isn't valued yet; the steps that can't stop run on and say how far past. What a
     pick at the limit costs against waiting isn't measured (the queue's "A shop's first ranking at a deadline
     against its full ranking, judged").
   - *Left* (the queue's "What's left of gap 20"): the joker pool's screen and refine before a shop's first
     ranking (277 s and 59 s on B43IFPN9's 20-card Ante 5 state) and a held tarot's value in a blind's quick
     pass can't stop. The simulated player sees no card past the 32nd; its strongest-plays search can miss a
     best play two cards from every play tried (Photograph with Hanging Chad beside Half Joker, Hiker or
     Splash or under The Psychic loses 2 points of a round's chance), and the history judge plays with the
     same player, so only the test against every play shows it. Outside the budget: a winning play that scores
     less but keeps, pays or feeds more; a discard outside the structure that pays or feeds a joker (Mail-In
     Rebate, Faceless Joker, Castle, Hit the Road, Burnt Joker); kickers beyond the 5 least worth (with Splash
     the best would be the highest); the player's money discards read the first 12 cards; three orders of
     "junk" (`with_fillers`, `structure_discards`, `junk_order`); the first 10 Stone and 64 cards.
   - *Known breach of rule 2:* `structure_discards` isn't a generator over a defined class. The fix:
     discards as the complements of the structure's plays, plus the cards the engine's discard effects read,
     each class of identical cards counted once.
   - *Face-down hands* are the slowest: each decision is made on about 2.7 draws, so a raced round costs 3
     times a face-up one. The owner's slowest (7JR7ZTZ6's Ante 7 at The Mark) took 15-22 minutes in full.
     Fewer draws lose up to 7.5 (3) or 20 (2) points of the round's chance: 4 stay. Stopping undecided moves
     early leaned worse (gap 1).
   - A Juggle Tag's or The Manacle's hand size lasts only the round in play (`RunState::round_hand_size`).
21. **Of the tags you hold only the Juggle and Double Tags (the Double since 2026-12-05), those
   that make a joker (Rare, Uncommon and the edition tags, since 2026-12-23) and the Investment Tag
   (its $25 at the boss, since 2026-12-25: gap 39) and, in skip-or-play, the Coupon and the D6 are read, and a tag's
   effect on a later blind is valued only in three cases (the Juggle's hand size, the Boss's new boss, and the Doubles
   kept).**
   - *Juggle Tags* held give the next round its hand size (`RoundStart::juggle`); a save between selecting a
     blind and its first cards gives them to the blind after it. With the Small Blind on offer they count at
     the Big Blind, or at the boss with the Big skipped too, whichever line is better (gap 39).
   - *Double Tags* (tag.lua `Tag:apply_to_run`, `tag_add`): skipping takes a valued tag 1 + d times (`take`),
     each pack tag's copy its own pack; playing keeps the Doubles for the next tag you skip for (`TAG_SKIPS`,
     register "The tag a kept Double Tag copies"). Both are shown on the skip line and its tooltip.
     The estimate leaves out the Double Tags Anaglyph Deck will gain at later bosses
     (`back.lua` `Back:trigger_effect`, the queue's Anaglyph card, part (e)).
     Heuristic: on your board as it is, as if taken now; the chances are the owner's skips, not the advice's
     own verdicts ahead; the kept copies count in playing's By Ante 8 alone, while the skip side's money
     counts in the chances too (how much that leaves out isn't measured); a kept money tag is read with nothing spent in between. On 51 of the owner's
     blind selects with a Double the advice agrees with 20 of 21 skips and 15 of 30 plays. The paired pilot
     (gap 39) leaves the value of keeping a Double open. Fixtures: `skip_or_play_double_tag_charm_before_investment`,
     `skip_or_play_double_tags_copy_garbage`, `skip_or_play_double_tags_kept_economy_plays`,
     `skip_or_play_this_ante_lost_both_ways_plays`. Left: the kept tag valued at the ante it would come, its
     chance from the advice's own verdicts (`skip_or_play_rare_tag_full_row_not_skip`, on the tie line, is pending on it).
   - *Tags that make a joker* ([H99](design-history.md#h99), [H130](design-history.md#h130)): each Rare or Uncommon Tag makes one, the edition
     tags' editions go on those first, then on the pool's own (UI_definitions.lua `create_card_for_shop`); one
     shop makes a card for each slot (`made_in_one_shop`). By Ante 8 a skip is worth the jokers made with its
     tag over those made without (`jokers_long`), with the stickers the stake gives them (`sticker_mix`). On a
     full row one takes your weakest joker's place and counts only by what it's worth over keeping that one
     (`LongRun::over_kept`; [H128](design-history.md#h128)); a Negative takes none, and is the only one that
     counts where none can go. Where one of yours is gone by Ante 8 it's read in the place that leaves, your weakest
     kept (heuristic: what selling it now costs isn't charged, as for a shop's joker there). This ante each side counts the best its first shop before the boss makes
     (`jokers_boss`), an edition on top of the joker's own scores there (`Scores::before_edition`; a Negative's can read low beside a
     strong weakest joker). Not modelled,
     said: a shop joker that already has an edition is passed over by an edition tag. Heuristic: an edition and a rental's rent are
     measured on a typical find, and a free joker read at its shop price (H102). Left (the queue's "What's
     left of a skip tag's jokers"): the first shop still draws every card beside these jokers (high); only the
     best counts though you could keep several (low); in a shop, held tags count on neither side this ante;
     an eternal one can be sold on the walk and is charged as your first by Ante 8; a discount held is left out.
   - *Coupon, Orbital and Top-up Tags* ([H135](design-history.md#h135)): register "Tags, packs and made jokers"
     says how each is read. An Orbital Tag's hand is in the save from the ante's first blind select
     (`BlindSlot::orbital_hand`). Left: levels on a hand that would become your main one read low (the planets
     ahead still go to the old one); a Coupon's tarots, planets and packs count in no chance at a boss; in a shop, the
     ranking doesn't count a Coupon you hold for the next one, nor does By Ante 8 on either side here; the Top-up's
     jokers aren't counted at the next ante's boss (gap 39, as the other tags'), nor a held joker tag's beside them on the
     walk's board. A hand made now and then (Straight Flush) is won in few of the rounds, so its verdict can turn on the
     seed (one select play, close and skip on three), which the error doesn't show. A Buffoon Pack counts at the bosses only where a
     Coupon makes it free, so that reads high where you could have paid for it (the walk never offers one at its price). The simulated player digs for
     such a hand once it's levelled, where playing on wins more: levels are never read under none By Ante 8, but this
     ante's chance with them isn't told apart from that fault. Fixtures: `skip_or_play_coupon_tag_in_debt_skips`,
     `skip_or_play_coupon_tag_first_shop_skips`, `skip_or_play_orbital_tag_flush_copied_skips`,
     `skip_or_play_top_up_tag_weak_board_plays`. Found by the outside review, no verdict moved on the saves tried (the queue's "What's
     left of a skip tag's jokers" (m)): a Coupon's paid side can't use Credit Card's debt; a Meteor Tag with your main hand's planet held
     assumes you use it first; an Orbital Tag's levels play the Big Blind only where they raise the boss's simulated chance (without that
     condition a Straight Flush board read lower, 0.98 to 0.94 this ante, the digging above); a Top-up's Common can come with an edition, a Negative making room for the next (0.3% each).
   - *Standard, D6, Boss, Voucher and Double Tags, and Diet Cola* ([H138](design-history.md#h138)): register
     "Tags, packs and made jokers" says how each is read. Every tag of the game now gets a verdict; one from a
     mod gets none. What is rough, each said on the line or in the note:
     the Standard pack's second pick is left out (low), its card counts at this ante's boss, not the next
     ante's (gap 39), and copies multiply, as other packs' do (high where a card is worth much: three packs ×6.4 by
     Ante 8 on S1XKN84L's Flush board at Ante 3, whose next shop's Jumbo Standard Pack reads ×1.67 at its price).
     The D6's finds past the walks are an average shop's, its packs as they are. The Voucher is an average over
     what can come, those without a value as nothing, what each does by Ante 8 alone (low: a hand or a
     discard more at this ante's boss isn't counted), its price off the shops ahead on the walks. As many are bought as leave
     the skip best, none among them, for the average voucher before seeing which comes (low: you'd buy only the good ones); the best of
     several estimates is taken with no allowance for its luck (high, not measured). What playing keeps a Double for, on a
     Big Blind's Voucher Tag, counts all the money pays for (high, rare). What a round pays is
     read as its average to the dollar, so near a price it's all or nothing. The Boss's new boss counts one whose rule isn't simulated at its target
     alone (high), and lifts nothing past this ante. A Double's worth is the owner's skips ahead,
     as those held: a player who skips less for tags gets less from it. Diet Cola is worth the
     Double it makes at the blind on offer, sold now; kept to sell later isn't read apart (one with an edition is read as kept, its Double said and not counted), and in this ante's
     chances, the next ante's and the strength there it still fills its slot and pays its rent, so one that costs nothing can rank below leaving (low: 2 of 30 saved shops'
     first picks; in a pair it can also name a joker to sell that needn't go; the queue's "A Diet Cola bought and sold at once"). In a shop, the ranking doesn't count a D6 Tag still held for the next one (as a Coupon).
     The jokers a D6's or a Coupon's shops leave you with are at most the free slots and those you can sell, each
     past the first counted for less, its place's old joker for nothing. Found by the outside review, no verdict moved on the saves tried (the queue's "What's
     left of a skip tag's jokers" (n)): a Voucher Tag's price comes off before the round's interest, and an Investment Tag's $25 isn't in what you'd have there; the ante's own voucher,
     unsold, is counted among those a Small Blind's tag can bring; a Boss Tag with more copies than bosses drawn least leaves out the boss shown; its shops' finds are read
     against the boss shown; a Negative counts as a place to sell; a D6 Tag can leave skipping under ×1 By Ante 8 (×0.94, 1 of 32). Fixtures:
     `skip_or_play_standard_tag_copied_skips`, `skip_or_play_standard_tag_weak_board`, `skip_or_play_d6_tag_copied_rich_skips`,
     `skip_or_play_boss_tag_easy_boss_plays`, `skip_or_play_voucher_tag_copied_plays`, `skip_or_play_double_tag_on_offer_plays`,
     `shop_diet_cola_sold_for_a_double`.
   - *Saves mid-event* (tag.lua `Tag:yep`): a reroll saves before the new row's joker tags act, and such a save
     is read as the game leaves it (`save::apply_pending_store_tags`). Not read: a shop entered with three or
     more tags acting, shown half done; rerolls after Chaos the Clown's free ones are priced from the base cost,
     not a D6 Tag's $0; a run continued from a reroll's save can show a Rare Tag whose card stays at full price.
   - The general fix: a tag's effect as a `Gain` for the round it acts on (gap 16).
22. **A joker bought or sold during a blind doesn't change that blind's hand size or discards.** The game
   changes them at once (card.lua `add_to_deck` / `remove_from_deck`; hands only from the next round), but
   `advise::apply_mods` applies them only to rounds not yet started: selling Juggler, Troubadour, Turtle Bean,
   Stuntman, Merry Andy or Drunkard mid-blind is valued as if the round kept them. Rare. The general fix:
   `apply_mods` on the round in progress too, with hand size and discards, not hands.
23. **A reroll doesn't count the shop it replaces; two jokers on screen are bought together as
   one option only in the shop, with what's left below.** Each two jokers on screen the money pays for are one
   option (`pair_sims`, `pair_options`, H77): simulated and valued on the board both leave, every set of sales
   that makes their room raced, each sale made right before the buy it makes room for; the option's `key` is
   the first step, `then` the second. On 34 shops with two affordable jokers a pair is first on 3: judged one
   better (RB51DNGQ a3-r6, +0.077 ± 0.028), two within (H111). Following the top pick one screen at a time
   mostly reaches the pair anyway. Fixtures `shop_pair_blue_green_after_wily`,
   `shop_pair_photograph_hanging_chad_full_row`.
   Left (the parked card "What's left of gap 23"): (a) neither joker of a pair may later be sold on the money's
   walk or valued at selling it later (reads a pair low, the safe direction); (b) a swap's money left leaves out
   its sale's money (`money_after`); (c) the walk counts Chaos the Clown's free reroll even on an option that
   sells it (I6XKKH65's ×2.22 reads high); (d) not tried, each said `not modelled`: a perishable in a pair,
   three jokers, a pack's two picks, a reroll or boss reroll on Credit Card's debt, a buy on it after a reroll or in the shops ahead, Credit Card and a joker bought on its debt, a sale before the first buy where a free slot would
   take it, an over-full row; not said: a Judgement or Wraith on a full row whose sale would pay for it reads
   as unaffordable, and the walk takes no free reroll in debt; (e) the reroll after the buys, and a reroll's
   worth against the shop it throws away; two DNAs each count alone, multiplied; (f)
   `LongRun::past_reached` counts each joker on offer, not a pair; (g) ranked again after its first step, a
   pair's second isn't always first (4 of 21 bot shops, why not known; the bot buys both without asking again).
24. **What a Stone card turns into when it stops being one isn't valued.** The game shows no rank or suit on a
   Stone card, so nothing in the advice reads its real one (`RunState::fronts_hidden`, `Card::front_hidden`):
   it's named "Stone" with its edition and seal, and counts its 50 Chips. Not modelled, said in a note: the
   card that turns up once the Stone is taken off. A tarot that would isn't put on one; one that Vampire (or
   Midas Mask with Pareidolia) strips in a simulated round is an Ace of Spades for that hand.
   Left: (a) a front valued over what it could be: the card you saw before it turned (The Tower on a card you
   chose), else one of 52. Not built for what it can move: 35 of 15,643 saved states have a Stone in hand with
   a tarot that would take it off, 201 more one in the deck; none has a Vampire owned or on offer. It would
   need Stones with the same seal and edition read as alike once shuffled, Marble Joker's as random fronts, and
   a lost history read as not seen. (b) The game's deck view lists a Stone in its hidden suit's row, so a
   player can read the suit; the advice doesn't.
25. **A few places still read a face-down card as the card it is.** A face-down card is any card that fits what
   you can tell of it: its place in both of the game's sorts among the face-up cards (`model::sort_bounds`),
   the face-down cards' order among themselves, and the boss's rule (The Mark hides only face cards). They're
   drawn together from the unseen cards (`sim::Hidden`), anew in every simulated round, every move on round i
   meeting the same cards. Best play tries every play and discard with them, shows a play's hands likeliest
   first and its lowest to highest score over 64 draws, and a tarot can go on a face-down card, its targets
   chosen over the draws. A card a consumable changes takes the boss's debuff on what it became
   (`sim::debuff_after`), and one turned face up is seen.
   - **(a) The simulated player** decides on 4 draws (`decide_unseen`), by its own estimates summed over them
     where they disagree (`policy_estimates`: The House +6.9 points of round wins over a plain vote, The Mark
     +3.0). The oracle can't see the cards either. It is still 6.4 points under the oracle on average on the
     bosses that hide cards, so chances under The House, The Mark, The Wheel and The Fish lean low by about
     that. Tried, not kept: valuing each decision on 8 futures (The Mark lost 1.5, 14 times the time); 8 draws;
     a cap on the points; counting only face-up cards in the dig odds (lost up to 20 points: both sorts show
     where a hidden card falls).
     This bends rule 3: the choice over a face-down card is ranked in points, so what else the round is worth
     isn't weighed there. Fixing it isn't queued, the owner's call (2026-11-09): it changes at most about 3
     decisions in 100 rounds. Left: a
     fallback discard's draw isn't valued (gap 6); a dig is credited its plan's full draws however few cards it
     throws; only the draws' own decisions are candidates; what a card seen earlier in the round showed isn't
     remembered; each draw's look-ahead knows that draw's card; `playing_on` doesn't see The Fish's hidden draw;
     an estimate counting what the sorts pin of a dug card is untried (queued); a held Death needs its right
     card still in hand (queued for face-up cards). The destroyers' odds this blind (The Hanged Man, Immolate, Familiar, Grim,
     Incantation) are still a fresh round's; the fix takes the cards from their places in the round's hand
     (`RoundStart::short`; queued).
   - **(b)** done: which card a tarot goes on is chosen over the draws.
   - **(c)** done: a hand of more than 12 cards reads its structure on 4 draws, lists every play holding a
     face-down card and ranks over up to 128 draws. Measured on 14 and 16 cards only: a bigger hand all face
     down, ranked on fewer, may still pass the best by luck.
   - **(d)** done: cards alike are never told apart by the sorts.
   - **(e)** the boss's rule is the only cause of a face-down card the draw reads: the X-ray Vision challenge's
     quarter of cards drawn face down isn't modelled (cardarea.lua `draw_card_from`). Where nothing fits, the
     draw drops the boss's rule, then the order, then the bounds, and says so (`fell_back`). The simulated
     player's Verdant Leaf sale reads such a hand.
   - **(f)** done: with no round to simulate Best play takes the play best on average over 64 draws, labelled.
   - **(g)** a face-up play that keeps a face-down card held shows the stand-in's score and `sure` alone (Baron,
     Raised Fist, Steel cards), and `sure` orders the moves tied with the leader. Under a consumable used first on a
     face-down card its name and order are of the hand before the change (`move_hand`; a play holding one the use
     changed, or Cryptid's copy of one, is shown over the draws). The fix: name, dig, score and `sure` from the draws
     whenever the hand holds one (`OverDraws`).
   - **(h)** no order, copy or tie is chosen by what a face-down card is: the arrangement leaves it where it sits
     and takes it as doing nothing (heuristic). Not yet, queued together: what you do know of it doesn't place it
     (under The Mark a face card, where Photograph pays most); a play holding one is listed as the hand holds it
     but scored in the engine's arrangement, so "a score is always what the order shown scores" doesn't hold
     there; Best play's arrange row and a face-up play read the stand-in of a copy kept in hand; the target race
     keeps one of two equal face-down sets by the first draw's keys; after Cryptid the copies show the card but
     it's still drawn as unknown (the safe side).
   - A hand left short by a destroyed card makes its next move as it is, the draw after filling it, as the game
     does (The Serpent's draw: gap 15).
   Fixtures: `house_facedown_spades_flush`, `mark_facedown_spade_kept` (the owner's line, keeping the leftmost
   spade: expected since 2026-12-22, but inside a tie of over 100 moves, so a change can move it out: gap 1), `house_all_face_down_burglar`.
26. **A joker added to a board goes in one fixed place, so the jokers' order isn't the one you'd
   pick.** Jokers act left to right (state_events.lua `evaluate_play`), so +Mult before ×Mult scores more, and
   you can reorder them for free. Every board is now valued with its jokers as you'd arrange them, by one step
   (`order_search`, budgets in the register): yours, the one each option leaves, those projected to Ante 8, and
   in a blind each play's own copy order on top (gap 37). The search reads the jokers, never how they're listed.
   Each deal is scored at the round's first and last hand, and equal orders put the ×Mult jokers last
   (`engine::TIMES_MULT`). The order advice names a move only past 0.5%. `whatif` outside a blind arranges both
   boards too (`--as-listed` doesn't). Found on BAVANG23's Blueprint (`shop_blueprint_sold_unarranged`). On the
   144 judge shops arranging moved your own board on 2, both up.
   Left (the queue's parked "What's left of gap 26"): the order is worth a hand's score times the hands the
   blind's start gives it, not the discards a copied Burglar takes, a copy's money at the round's end or what a
   Ceremonial Dagger eats (it and its right neighbour stay where they sit, so a joker added after a rightmost
   Dagger isn't eaten as in the game); each deal's play is chosen in one fixed order; past 6 jokers
   whose place matters two climbs, not every order; an edition that lands after the board is arranged (Wheel of
   Fortune's, `odds_at`; Hone's or Glow Up's on a stand-in) keeps its slot; the cost (half of one 6-joker
   shop's time).
27. **The long run can't see a joker's future partner, so nothing builds toward a combo.**
   *In play:* Photograph is on sale and Hanging Chad would make it great, but you don't have Hanging
   Chad yet. The advice values Photograph as if the partner could never turn up.

   **What it does now.** The projection fills empty slots with stand-ins of three kinds (`fill_slots`: ×1.5,
   +15 Mult or +60 Chips, in the shares your pool offers), and an option is compared with a typical find
   (×1.25) in its slot; neither works with what you own. A partner on the same screen is gap 23's pair. The style
   outlook (`archetype_outlook`) is a rough answer kept apart: pairs within hand-made groups, greedy over the
   top 3 single jokers, on 32 rounds (can't tell two pairs 7% apart), against a fixed boss two antes ahead, listed by odds
   per shop even when one is on screen.
   - **A partner.** *Measured 2026-12-05,* 173 of the owner's offers: stand-ins drawn as real jokers from the pool
     are the wrong model (they move an offer's By Ante 8 by 4.9% on average, because a random joker is weaker
     than a chosen find, not by partners). The best
     partner bought once seen (4-32% likely by Ante 8) adds 10% or more on 26 of 173 and would cross leaving on
     11, about 5 past noise: Photograph with Hanging Chad, Mime with Baron. It costs 6-23% of a shop's time, and
     the judge can't see that far. Not built (the parked card "Gap 27: a future partner bought once seen…").
     The outlook could then show which partners lift your board most, with their odds.
   - **The deck.** Each change is valued alone, on the deck as it is, so one Death, Strength or Hanged Man that
     moves the deck a step toward a shape can read as "no target", and a Standard pack's cards count as nothing
     by Ante 8. Drawing the later steps too was measured and not built: six later steps add 0.6% ± 0.3% by
     Ante 8. Of the owner's 24 picks the advice ranks over 3% low, six steps toward the owner's own shape bring none
     within 3% and twelve bring 2 (one more, at Ante 8, has no steps left to come): in 23 of them most of the gap
     isn't By Ante 8 but this ante's and the next ante's blinds, their odds and the score there
     ([H98](design-history.md#h98); not measured: a Death that copies a strong card, spectrals with random
     results, a Standard pack's cards, jokers bought for the shape). On picks that shape the deck the advice is within 3% of the owner's 59% of
     the time, 75% on others (p about 0.09); some of that is luck in the odds (gap 7), and through the next ante's boss
     the advice's own cards mostly do better. What explains the rest is open.
   - **An eternal's slot** is held for good: its By Ante 8 is read against what a strong Ante 8 board holds in
     that slot (`LongRun::slot_held`, `ANTE8_SLOTS`; heuristic, H80), your first eternal free of it. Whether it pays
     is open, and it stays: with it the bot got further on 4 of 6 seeds, as far on one, less far on one
     ([H113](design-history.md#h113)); the shop judge reads 2 of 7 moves worse, none better. Fixture
     `shop_mail_in_eternal_full_board`. Left (the queue's "What's left of gap 27's eternal slot"): the five
     numbers rest on 13 of the owner's runs, read by what a sale leaves; a strong eternal you hold counts as
     filling a weak slot; at the last shop half an ante still counts (gap 13); Buffoon packs, rerolls and the
     walk's finds carry no eternal share; a copy of an eternal isn't charged.
   - To the Moon reads high the same way: its interest is bought as main-hand levels, while keeping the
     money never competes with buying the jokers the board lacks (one point: 1.45 against Golden Joker's 1.35).
28. **Every blind ahead starts from your board as it is now, not the one the blinds before it
   leave.**
   *In play:* in the shop and at the blind select, the odds for the boss are read on your jokers as
   they are now. An Ice Cream that will have melted by then still counts in full, and a joker that
   will have grown counts at today's size.

   The blind odds, the next ante's boss and the style outlook each start from the current board
   (`Board::at_blind_set`), so what a round does to the jokers, or its setup makes (Riff-raff, Marble Joker), is
   undone before the next. Carried from blind to blind already: the run's hands for Loyalty Card
   ([H117](design-history.md#h117)); the long run's growth (`sim::grown_over`); Best play's blinds ahead
   (`value::Ahead`, gap 18); the shop judge's bosses (`whatif::chained`).
   - *Measured 2026-12-03* on 173 of the owner's shops: with a joker a round fades or grows the odds are off
     by over 0.05 on roughly 11% (this ante) and 18% (the next boss) of all shops, up to 0.57, too low for a
     grower and too high for a fader; without one they agree. The first pick moves outside a tie on about 1.5% of
     all shops, always toward the grower; of the six moved picks judged (ties too) 2 were better, 2 worse. The
     owner had wanted it "only if picks move"; as they move seldom and about even, it's parked on their word
     (2026-12-04; the queue's parked card).
   - Counting Popcorn's Mult and perishables' rounds together changed the first pick in 10 of
     36 sampled owner shops at Antes 1-3 with one first. The judge's two-boss chances rose by
     1.00 summed across those shops (rough unpaired error ±0.33), half from one shop. The judge
     chose its own sale for room and shopped without aging the jokers between rounds. That limits
     what the result says about better picks ([H103](design-history.md#h103)). Not built.
   - The general fix: the rounds ahead chained, each from the board the simulated round before leaves (its jokers'
     state, the perishables' rounds, its money). It would replace the shop's separate reading of this ante's earlier blinds
     (`BEFORE_READ_FLOOR`, gap 7). Pillar antes would then read low: the simulated player spends the cards the owner
     keeps for it (gap 15).
   - The judge's chain doesn't model what a round does to the deck (Hiker, Midas Mask, Vampire), what a shop
     does to a joker (Campfire, Flash Card), Riff-raff's jokers, a perishable sticker on a drawn joker, the money, or, for The Pillar, the cards its
     own simulated rounds play (it reads those the save marks: likely high before a Pillar). The outlook's boss two antes ahead: not measured.
29. **Plays that win the round now and are worth the same are shown as one arbitrary pick.** When several plays
   win on the spot and leave the same, the last tie-break is the cards themselves (`advise/play.rs`), and the
   page shows that one, not marked as a tie, so it can name a card that does nothing (I6XKKH65, The Plant:
   three Stones, a debuffed J♥ and the 4♣ over four Stones and the 4♣). Why they aren't flagged isn't traced;
   likely the noise stage cuts moves of exactly equal value as "budget", not "equal", before the about 300 shared rounds a tie needs. Not gap 1
   (moves within 1%). The fix: such plays reported as one group ("any of these wins"), the highest score first.
30. **Best play trades win chance for money: seldom; whether it pays the right price is open**
   ([H107](design-history.md#h107); nothing built). A won round is worth more by its money in two places
   (`sim::RoundGoals::value`): by Ante 8 (`dollar_gain`) and, in the full pass, in this ante's blinds ahead
   (`value::Ahead::dollar`); together a dollar is 0.9% of a won round on the middle hand. None of 76 such hands
   gave up win chance for it, but none was offered a likelier move for over $0.11 less; one of 52 boss hands
   did. On I6XKKH65 a5-r11 (a dollar at 2.2%) 2 of 6 positions do, up to 4.5 points for $4; played on, a dollar
   pays that back, but nearly all at the next ante's boss, which neither part counts. The second part was never
   set against a judge that counts the same chance (through every blind ahead, from the hand's money): the
   queue's "What's left of gap 30". The quick pass has only the first part, so its pick can
   differ. Growth outbids win chance too (gap 18).
31. **Best play says "use Death first" without naming its cards.** Done (reporting only): a tarot or spectral
   valued on the hand on screen reports the cards its target race chose (`TarotValue::targets`), and Best play
   says "Use Death: 6♦ becomes 2♠ [steel], then …". One valued on hands you'd hold is marked `targets_later`.
   The bot picks pack tarots on those cards, buys them in the shop, and uses a held one when Best play says so.
   With two cards alike but for Hiker's bonus or The Pillar's mark, the one named is the one it was valued on and
   the one it changes ([H134](design-history.md#h134)). Left, as small: a card worth drawing, and what a
   face-down card could be, are still matched by `Card::same_kind`, which ignores both.
32. **An open pack's "skip" wins ties, even when skipping keeps nothing.** Fixed: in the skip's tie the picks
   worth more by value go above it (D8), but not one that leaves less money (Wraith) or is worth less, and a
   tarot only the pack offers takes its best target even on a tie. What isn't a pick is ranked in its own list
   (`rank_on_screen`): the cards you hold against holding them, the shop behind the pack against leaving. In the
   shop and at a blind select a held card is told from holding it too ([H105](design-history.md#h105)), a
   planet by 1%, the others by 3%. `shop_picks` and the shop judge read the three lists the same way.
   Fixtures: `pack_planet_skip_tie`, `pack_tarot_takes_its_target`, `pack_pick_before_the_shop_behind_it`,
   `pack_shop_row_emptied`, `pack_tag_held_card`, `shop_held_mars_worth_nothing`,
   `shop_held_justice_waits_for_a_blind`, `shop_held_venus_better_used`, `blind_select_held_judgement`.
   - *Left, beside a pack:* (a) the shop behind it is valued without the pick (heuristic, said): a pick that
     takes your last slot isn't seen by the joker after it, nor The Hermit's, Wraith's, Temperance's or
     Immolate's money by what it could pay for (rare in the saved packs, H105); (b) selling a joker is an option
     only once the pack closes; (c) a Planet X, Ceres or Eris held before its hand was ever played has no row;
     (d) holding is worth never using the card, but for a money card, so it leans to using it now; (e) holding is
     charged nothing for the slot it keeps full (gap 31).
   - *Left, the picks* (parked: "What's left of gap 32"): picking a joker only to sell it isn't an option; an
     eternal, or a pick that sells a joker whose value isn't simulated (Cartomancer), goes above the skip on a
     tie though skipping keeps something; a pick worth less than the skip by noise alone still lists the skip
     first; a pack's copy of a tarot you hold shares the held one's search; a shop joker of a pack joker's kind is labelled
     a pick; 1% for a planet is thin against the odds' own luck (gap 7).
   - *Seen along the way:* tied planets go by the easier hand first, which compares only planets, so with other
     options in the tie the order isn't a total one (parked: "The shop ranking's planet tie-break…";
     `pack_planet_skip_tie`'s `pending_expect`: Mercury first).
   - *The judge doesn't play:* a playing card from a pack, skipping a pack with Red Card, a card bought to hold, a second deck change after a
     card was destroyed, a joker with a state of its own (To Do List's hand, Loyalty Card's count), holding a
     Hermit or Temperance; it never uses a held card later, so it leans to using it.
33. **Selling a Negative joker is counted as making room.**
   *In play:* a Negative joker brought its own slot, so selling it frees nothing; the advice knows
   that since 2026-10-24. Sell a charged Invisible Joker and the game puts a copy of another of
   your jokers in its slot: counted in the shop's sale and the antes ahead since 2026-12-23.

   Fixed: a sale is a step of the engine that leaves a row (`Board::take_off`, `slots_freed_by_sale`: 1, 0 or
   −1; H95), read by every caller that makes room. An Invisible Joker charged by Ante 8 is sold for its copy
   where the average over the jokers it could copy is clearly more than keeping it (`Fate::Copied`; the
   projected board holds the one copy nearest that average, heuristic). The projection decides which of your
   jokers to keep in one ordered pass, letting one go only where that is clearly better (`Fate`).
   Fixture `shop_charged_invisible_full_row`.
   Left: under Verdant Leaf no sale puts the copy in the row (said as not modelled), nor does `whatif --sell`
   (said), which sells what it's told; the walk's copy is averaged over your whole row even for an option that sells one of
   those jokers, pays no sale for a copy it later sells nor moves the sell values Temperance reads, and doesn't
   lock an Invisible Joker it found itself or a copy that is one; one on offer is worth only its resale by Ante 8
   (the queue's "An Invisible Joker on offer is worth the copy it becomes").
34. **The simulated player never banks a free hand before the hand that wins (measured, closed
   2026-12-03).** A strong player may play junk first when a spare hand is worth almost nothing. On the one
   fixture that raised it (`head_keep_spades_and_seal`) Best play's junk play beats the owner's old discard by
   0.02-0.03 of a round, so the owner closed it; other boards aren't measured. Reopen if a saved state shows a
   junk hand banked first clearly beating Best play's line. Numbers:
   [closed gap 34](design-history.md#closed-gap-34).
35. **Face-down cards named by their place and what the sorts show (done 2026-10-31).** "Face-down card, 1st from
   left: ♠ 9 to A", never the real card or its stand-in (`model::hand_labels`); a fixture names one `"#n"`. What
   the boss says of it isn't in the name (gap 25). Left: in a hand you rearranged the order the cards sit is
   taken for the game's tie-break between cards alike, so a name can miss what the screen shows (no saved state;
   the simulated player meets it in every round on a deck with cards alike). The fix: the simulated round sorts its hand after each draw as the
   game does, and the draws weigh both sides a card alike could land. Why: [closed gap 35](design-history.md#closed-gap-35).
36. **Money past the cap counts in the long run for the shop's options but not for the pool, and
   the race for the joker a buy replaces counts saves at the two bosses only.**
   *In play:* money far past what earns interest still buys rerolls and packs, so a joker that pays
   every round, or a rental that costs, matters even when you're rich. Counted for what's on sale,
   not yet for jokers you might find.

   **What it does now.** The joker a buy replaces is chosen by the shop ranking's measure (register "The joker a
   buy replaces"). A joker's money is what a won round pays with it against without it, measured on this ante's
   plain blinds and carried every ante (`LongRun::money_board`, `LongRun::income`; register "A joker's money").
   Where a board's money past the cap differs from yours, the long run is built a second time counting what it
   buys (`LongRun::past_cap`, `past_reached`), for the jokers on offer, a pack's pick, your sales and a voucher
   that changes a round.

   **What's left** (the queue's "What's left of gap 36"):
   - **(a) Past the cap, not yet:** the pool and what draws from it (the dig list, rerolls, Buffoon packs,
     Judgement, Wraith, the tarot packs with them, The Fool, The Emperor) and what `Spending` is valued from; the
     rescue list; the race for the joker a buy replaces; a sellable option's floor (`floor_for`: its rent and
     money as one-off money); a deck change's money (Gold cards). The rerolls' walk pays interest on the money
     past the cap alone and every round's whole cash-out on top of the levels it buys (gap 17's two models). The
     money a swap's sale gives up counts only in the race. Where the second long run keeps other jokers than the
     first, the pool's draws are still read against the first's board. One-off money past the cap and a board's
     money every ante aren't one budget, and an economy voucher's money every ante counts as money held (gap 16).
     Best play in a blind reads a long run with none of it (waits on `Spending` valued outside a shop). The second
     pass measures the first's money boards again (its cost).
     On Green Deck the discards left pay. `Back:apply_to_run` sets `modifiers.no_interest`, which
     `G.FUNCS.evaluate_round` checks before applying the rate, as `RunState::interest` does.
     Spare money still takes the line at the interest cap, which there earns nothing, and the
     difference in dollars the page gives beside Best play's moves leaves out the discards left ((m), (m2), (o)).
     Fixture `shop_mail_in_sold_rich`: keeping Mail-In ranks above selling it since gap 26's change, not by this
     gap's fix, cause not traced; the sale still leads on survival.
   - **(b) The money is this ante's rate on your board as it is:** Satellite's planets and Cloud 9's 9s as now.
     Not counted: Matador's and Gift Card's; an option that sells a money joker the engine doesn't pay says "not
     modelled" (`engine::PAYS_MONEY`: Gift Card, Credit Card, Matador). The empty slots' stand-ins earn nothing.
     The rounds are played without the round's goals; giving them goals was measured and not built (D21: 4 of 23
     shops moved, by $0.2-1.2, no top three changed). Trading Card measures $0 a round: the player cashes a
     paying discard only when discarding the whole hand would pay (the queue's "Found along the way").
   - **(c) Mr. Bones:** the ranking counts his save through every round to the next ante's boss (`save_lift`);
     the race for the joker a buy replaces only at the two bosses, not on the rounds between. Best play's blinds
     ahead (`value::Ahead`) don't count it. A saved round pays no blind reward in the game, but the money's walk
     pays every round's; what the cash-out still pays there (Gold cards, round-end money, Blue Seal planets)
     isn't paid in the simulated round. Fixture `shop_bones_save_counted`.
   - **(e)** Cartomancer's worth isn't modelled (gap 16), so she goes first where nothing else costs less.
   - **(f)** A perishable on offer counts its income to Ante 8 (`long_of`; only Gros Michel's run-out is valued).
37. **The jokers' order is one order for the board, never chosen for the moment it acts in
   (partly done 2026-12-13: each hand scored with a copy joker beside what it copies for that
   hand, and a blind's board on the order found; left: the order at a discard, the blind's start
   and the round's end, "What's left of gap 37").**
   *In play:* Blueprint copies the joker on its right, and you can move it for free at any moment:
   beside Burglar when the blind starts, beside your best scorer when you play a hand. The advice
   counts both. It doesn't yet look for the best order at other moments: beside Riff-raff or Marble
   Joker when the blind starts, on the first hand drawn, at a discard (Burnt Joker), at the round's
   end or on leaving the shop.

   **What it does now** (H94). Every hand is scored in the order that scores it most among the row and each copy
   joker moved to copy each other joker (`engine::score`'s `copy_arrangements`, `copy_order`), chosen on what
   you see before pressing Play (a face-down card does nothing; under The Hook before its discard), and kept only with no lower floor, no less money
   and the jokers left the same. Best play names an order for its play ("Set jokers first") where your row scores it less or
   misses chips the order reaches, never one that gives up a sure win. The order advice ranks orders with those
   moves, names the best resting place by its gain "unless you move Blueprint each hand"
   (`OrderAdvice::as_they_rest`), and gives none under Amber Acorn. Conditional jokers alone never needed a
   per-hand order (0 of 359 hands). Judged on the owner's Blueprint boards: of 27 moved Best play picks 8 better,
   none worse. Fixtures: `blind_blueprint_moved_for_the_play`, `blind_order_found_for_the_play`.
   What the game does: a copy pays nothing at the round's end (`calculate_dollar_bonus` is the joker's own), and
   Rocket's raise, Egg, Gift Card and Trading Card can't be copied (`not context.blueprint`).
   **Left:** the moments besides a hand read the resting row: a blind's start (Burglar, Riff-raff, Marble
   Joker, Cartomancer), the first hand drawn (Certificate), a discard (Burnt Joker, Mail-In Rebate, Faceless
   Joker), the round's end (Mime's held cards), leaving the shop (Perkeo). One copy is moved at a time; the choice weighs the hand's
   chips alone, not money or growth; the order named can move jokers that change nothing. The general fix: the
   order chosen per moment as part of the move. Cost when it came: hands +88%, shops +143% on copy boards, since
   cut in part. `tests/joker_order_moments.rs` measures what's left.
38. **The shop pool assumes every joker unlocked.** The game offers a locked joker in no shop or pack
   (common_events.lua `get_current_pool`: `unlocked ~= false`), and `shop_pool` doesn't read the profile's
   unlocks (`meta.jkr`), so on a profile with some still locked the shops ahead are valued with jokers they can't
   show. Every joker is unlocked on the owner's profile and, since 2026-10-23, the bot's. The fix: the pool read
   with the profile's unlocks, as the parity tier does.
39. **Skip-or-play on a poor board: the money's walk and the blind it doesn't count (partly done
   2026-11-17: the walk's greedy buy, the next ante's floor, an unvalued tag's verdict (every tag of the game valued since 2027-01-01: gap 21); done
   2026-12-02: the Big Blind between, a shop paid for up front never lower; 2026-12-04: the
   shop ranking's measure and ties; 2026-12-05: a Double Tag's copies (gap 21); 2026-12-23:
   the edition tags valued (gap 21); 2026-12-25: skipping both blinds for the boss's Juggle Tags;
   left: the rest of "What's left of gap 39").**
   *In play:* skip this blind for its tag, or play it for its money and shop? On a weak, poor board
   the two are hard to tell apart, and part of what each side brings isn't counted.

   **What it does now.** Each side is read on the shop ranking's measure (`shop_measure`): this ante × the next
   ante's boss × √(the long run × the strength at that boss), and a verdict is play or skip only when clearly
   better by the shop's test, else close; play too wherever skipping has no chance through this ante.
   - *This ante:* the boss's chance from that side's money, times what the Big Blind between does to it, the two
     played one after the other (`Ahead::before_boss`). Playing has the shop more; its walk is never lower than
     skipping's from the same money (`Shops::prepaid`). A tag that gives something at once lifts the Big Blind
     too; a Juggle Tag held or taken acts on the next round played.
   - *Skipping the Big Blind too* ([H126](design-history.md#h126)): at the select of a Small Blind with a
     Juggle Tag on offer, each side is the better of two lines, playing the Big or skipping it, so the tags give the boss their
     hand size: skipping both (`SkipCompare::then_big`), the ones taken here; playing here, the Big's own Juggle
     and what your Doubles' copies of its tag add (`play_then_big`). The line that skips the Big gives up its shop, before this boss and the
     next, its cash-out and its Blue Seal planets, and is taken only where 3% better (`SHOP_TIE`).
   - *The next ante:* the side's finds there. A tag's joker counts in this ante's chance (where a shop comes
     before the boss; a Top-up Tag's at once), not in the next's; Meteor's planets and an Orbital Tag's levels count in both.
   - *An Investment Tag's $25* comes at the boss that pays it, on both sides, one you hold included
     (`LongRun::at_boss`, [H122](design-history.md#h122)).
   - *An ante skipping doesn't get through is played* (`skip_verdict`): what comes after the ante is worth nothing without a
     chance through it. Where playing doesn't either, that is the owner's call (2026-12-07: "Yes, play there"), for the
     shop, not something the numbers show ([H106](design-history.md#h106)). Where only skipping does, it's a skip only when
     clearly better, else close: three wins in the rounds can be luck ([H129](design-history.md#h129)). The line is three wins in the
     rounds simulated, 3% at the bot's 100 and 1% at the page's 300. Where playing is under it
     the bot reads the select once more on 300, and skips only on a chance of 3% there (heuristic), so between 1% and 3% it
     plays where the page can say skip; a skip at 4% on its tag's cards alone still reads better.
   - *A tag whose effect isn't valued* gives no verdict (the bot plays): only a mod's since 2027-01-01 (gap 21). One exception: at the Big Blind, where the Juggle Tags held
     for the boss put skipping clearly ahead whatever the tag gives (`juggles_decide`).
   - From Red Stake the Small Blind pays no reward of its own (game.lua `no_blind_reward.Small`), and a skipped
     round charges no rent, so on a poor rental board skipping can save money. The owner calls that a backwards
     reason: a weak board skipping is "running into losing". It still counts, unmarked: `skip_or_play_standard_tag_weak_board` led by 20% before its
     tag had a value (open: the queue's "What's left of gap 39" (c)).

   On 75 of the owner's blind selects with a valued tag (2026-12-04) the advice was against their choice on 13,
   all where they played, with it on 37, close on the rest. Run again on another seed 17 verdicts change, none from
   play to skip: a seed moves the lead by more than its stated error says (1.0-1.2 of it at the median, 0.67 if it were right).
   In a different sample two unchanged Gold skips moved all the way to play over five
   advisor seeds (BAVANG06 and 08, Ante 1 Small). Most of the spread came from this ante.

   **Early edition tags** ([H130](design-history.md#h130)). Of eight Gold skips that became
   close, five stayed close over five advisor seeds, three also said play. Six leaned skip on
   seed 42, only three at their median lead. The bot would play all eight on every reading.
   The reverse change (BAVANG18) always leaned skip but only twice clearly.
   On the same build from the same saves, all eight known benchmark survivors and two
   fresh close calls survived either way through the following ante's boss. Skipping left
   higher simulated scores on six of the eight and less cash on four. One boss further,
   the four preselected pairs still survived both ways. Extending the rest later found
   one loss after playing (04) and none after skipping. That settles this opening under
   this policy through that boss. The small pilot cannot settle win rate or separate the
   joker's value from the shops and later choices. A general judge is still missing.

   A skipped blind's shop is charged about 1% of playing's value and turns out to be worth more, but
   whether playing or skipping is underpriced more isn't resolved by the saved runs (the paid-tag drift is
   driven mostly by Buffoon Tags omitted from the next-ante chance and credited in By Ante 8, and the
   outcome comparison is wide and sensitive to unvalued-tag plays): no verdict is shown wrong. After three
   skips in a row the advice says skip more often, not less, though skipping both blinds of a late ante
   seems to cost the board growth ([H125](design-history.md#h125)). The bot following the verdicts did no better or worse than playing every blind, as far as 25 seeds can
   tell. Fixtures: `skip_or_play_standard_tag_weak_board`, `skip_or_play_weak_board_plays`, `skip_or_play_money_tag_skips`,
   `skip_or_play_next_ante_hopeless_plays`, `shop_rare_tags_free_jokers`,
   `skip_both_juggles_against_the_vessel`, `skip_both_juggles_ante3_pillar`, `skip_both_juggles_pillar_rare_next`, `skip_big_unvalued_tag_juggles_held`.

   From the Small, the chance through both bosses reads low by 23 points on plays and skips
   alike on e5a7232 ([H132](design-history.md#h132), gap 17). Different boards took those
   actions. The 56b00e3 long shots and four Meteor skips give no separate verdict on tags.

   **Left** (the queue's and the parked "What's left of gap 39"):
   - The Juggle Tags' two-blind line leaves out: a Big Blind whose own tag is a Juggle behind another tag on the
     Small (neither side looks ahead to it; its own select does), a Big with a Boss Tag, and the preview in the
     shop before the Small, which says so (until both sides' walks start in the shop you're in, (f) on that card, a line
     near a sure pass would lead by what the others leave out). Of the play side's two lines only the one that
     skips the Big carries what the Small's round leaves, the cards The Pillar counts too ((e) there). A grown hand is read as
     simulated: low where many cards are face down (The House), where the simulated player does worse with more.
   - A tag whose effect isn't valued, with no Juggle Tags to decide it: a skip that wins without it would win with
     it. Tried, not kept until a judge can say: it turned 4 no-verdicts to skip,
     all on Gold Stake rental boards (rent, above).
   - The same card is read two ways, a bend of "The same measure ranks shop options, skip-or-play and the best
     play": a tag's pack or joker isn't counted at the next ante's boss, where the shop's is. Reading it as the
     shop does turned more verdicts against the owner (24 → 30 of 75); on an earlier build; not kept until a judge says which is right.
   - The Big Blind's multiplier is sized on the boss (heuristic: far too large where the boss is hard for its
     own rule); the play side's Big Blind is played from your board as it is, without what the Small leaves, and
     its next ante from it too (a played round's Blue Seal planets count in its long run only, Meteor's in both).
   - The boss reroll still multiplies the long run in whole and closes within 3% (gap 13 (a)). The verdict's error leaves out the luck in
     the Big Blind's own rounds.
   - A Rare, Uncommon or Buffoon Tag's joker with Throwback held: a walk selling the joker sells the skip's own growth too
     (one bot state; the one try divided by the wrong number, dividing by `p_boss` is untried).
   - Money tags that give up some of this ante's chance (the parked card's (k)): BAVANG15's second skip is close now; BAVANG14's at
     Ante 1 (the $25 against the chance and shop given up) stands, and whether it's right isn't known.
   - Playing's extra shop can read a little worse than not having it, as the walk never tries leaving it (seen at the
     blind before `shop_blueprint_sold_unarranged`'s shop); a version that does moved every shop's walk (the fixtures repo's `patches/gap39-walk-leave-ladder-2026-12-02.patch`,
     for the shop judge).
40. **Money held is worth less to the advice than to the owner (closed 2026-11-22 for joker buys
   below the interest line: it isn't).** On 174 rental-free first shops at Antes 2-4 the advice buys about as often as
   the owner. Where it bought and the owner saved, the shop judge has the 7 joker buys ahead (+0.181, 5 clearly),
   the 9 packs +0.059 and the 2 rerolls no worse, to the next ante's boss. The 18 shops where the owner spent and
   the advice kept aren't judged. An ante further the spends at a sure win still can't be told apart
   ([H121](design-history.md#h121)). Open: `shop_gluttonous_spent_below_interest` (the owner: "I'd rather save
   the economy"; the advice +0.042 over leaving, the judge a wash). Entering Ante 4 the bot holds $20 against the
   owner's $32 (most of it opened in Ante 2), mostly less income; the cause is open: Hermits it passed, rental boards,
   or spending at $10-19, where it spends twice as much though overall equal-money spending is not shown higher
   ([H101](design-history.md#h101), `tools/money_ledger.py`). The judge's player that pays for no rerolls below the interest cap got further on one option side
   (+0.048 ± 0.017 at the next boss, looked for afterwards; +0.019 ± 0.017 on the tarot side and +0.027 ± 0.015
   on leaving, under two errors by seed one ante further, and confounded by `spend` rerolling at sure wins and
   by the patch's $0 round-money bug past the next boss), while adding the 5-point buy bar without those
   rerolls cost at the first boss and was unresolved at the second (fourth factorial cell untested; [H121](design-history.md#h121),
   the queue's "Spending at $10-19 or saving past $20").
