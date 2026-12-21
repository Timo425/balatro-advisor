# balatro-advisor: design

How the advice is built, and how to change it. Read it before changing what the advice says
(`CLAUDE.md` says how much of it). The required workflow for a change (fixture, diagnosis, fix,
proof, review, record) is in `CLAUDE.md`.

## The question every piece of advice answers

Which choice leaves the run most likely to win, and stronger? Winning the round is the
entry point, not the goal: a choice is worth its chance to get through, times the long-run
value of what it leaves you (planets, money, jokers, deck). The same measure ranks shop
options, skip-or-play and the best play, and the simulated player plays toward it.

## In plain words

What the rest of this file says in the code's terms, first in the game's.

**What you see.** In a blind, *Best play*: which cards to play or discard now (and which consumable
to use first), with the chance to win the round. At a blind select, play or skip. In a shop or an
open pack, one ranked list: buy this joker, sell that one for it, open the pack, reroll, or leave
("next round").

**How it chooses.** Four steps, the same for every screen (the next section has each in full):

1. *List the choices.* Every play, buy, sale or skip it can think of.
2. *Play each one out.* A simulated player finishes the round many times over for each choice, on
   the same card draws, so the choices differ only by what you chose.
3. *Say what's left.* Winning isn't all: money, planets, jokers and the deck you end up with are
   worth something later. In a shop the rank is roughly the chance to get through this ante, times
   the chance at the next ante's boss, times what the choice does for your strength by Ante 8.
4. *Tell a real difference from luck.* Two choices the simulations can't separate are shown as a
   tie, not as a winner and a loser.

**Why it can be wrong.** One of the four steps failed, and the fix goes to that step:

| Step | What goes wrong | An example |
|---|---|---|
| List the choices | The right move was never compared, or was compared on the wrong board | The Blueprint below |
| Play each one out | The simulated player plays worse than you, so a chance reads low | Blinds shown at 10-90% were won 74% of the time, shown 63% (gap 6; the queue's "Blind odds at risk read low") |
| Say what's left | Something you'd pay for isn't priced | A joker that needs a partner you haven't found yet (gap 27) |
| Real or luck | Luck passes for a difference, or the reverse | A shop's first pick that changes with the random seed (gap 7) |

What it knows it leaves out it says: `not modelled`.

**How a fix is checked.** The moment it got wrong is saved as a test (a *fixture*) before the code
changes. Then the old and new code decide on the same saved moments from real runs, every changed
decision is explained, and the changed picks are played on to see which did better
(`docs/workflow.md`, steps 1-6).

### One case from start to finish: the Blueprint sold right after it was picked

- **What the player saw** (a bot run, BAVANG23, Ante 4 shop, $10): the advice took Blueprint from a
  Buffoon Pack, then said to sell it. The owner, watching: "it just picked a blueprint and then
  immediately sold it ... why not copy joker stencil?"
- **The choice as the advice read it:** selling Blueprint 0.323, leaving the shop with it 0.121.
- **Why it was wrong:** the game puts a new joker at the right end of the row, where Blueprint has
  nothing on its right to copy. The advice valued the row as it sat. You'd drag Blueprint beside
  Joker Stencil, for free.
- **Which step failed:** the first. The board you'd really play was never among those compared.
- **The rule that came out of it:** every board is valued with its jokers in the order you'd put
  them in (stage "Moves tried" below: "with the jokers as you'd arrange them"; gap 26). Not "never
  sell Blueprint": the same fault hit any joker whose place matters.
- **The evidence** (2026-11-02): leaving 0.208, selling Blueprint 0.084. The fixture
  `shop_blueprint_sold_unarranged` holds that order on every commit. On 85 other saved shops and
  packs the top pick moved on 6; on 135 saved hands in a blind 2 moved, both ties.

### Words used here

The code's and the docs' own terms that stay, because the rest of the file leans on them.

| Word | What it means |
|---|---|
| **By Ante 8**, the long run, the projection | Your board imagined at Ante 8, and how much stronger or weaker a choice makes it: ×1.10 is 10% more score there (`LongRun`) |
| **A find**, a typical find | A joker you'd come across in a later shop; "typical" is the yardstick a joker on offer is measured against in its slot, ×1.25 of score |
| **The money's walk** | Your money played forward: shop by shop, with cash-outs, interest, rent and rerolls, buying the finds it can pay for. It turns dollars into a chance to win |
| **The interest line**, **past the cap** | The interest line is the money that earns the most interest ($25 on a normal run; some cards write it "cap 25"). Money "past the cap" is what you hold over that line + $30, so over $55: it buys no more planet levels, only rerolls and packs (`Spending`) |
| **The let-go** | The projection deciding that a joker of yours won't be there at Ante 8: sold, or replaced by a find (`Fate`) |
| **The slot's charge** | What an eternal joker costs for sitting in its slot for good, since you can't sell it for a better one (`slot_held`) |
| **The simulated player**, its policy | The quick rules that play out the simulated rounds. Weaker than Best play, which is why some chances read low |
| **The oracle** | A much slower player that tries the alternatives before each move. Never used for advice, only to judge it |
| **The judge** | Plays an old and a new pick on from the same saved moment and compares: the *history check's* for hands in a blind, the *shop judge* for shops, which stops at the next ante's boss |
| **The snapshot** | What the advice says on every fixture, written to files, so old and new code can be compared line by line |
| **A pick moved** | Old and new code put a different choice first on the same saved moment |
| **The quick pass**, the full pass | In a blind, Best play alone, answered first; then everything on the page |
| **Growers** | Jokers whose bonus changes as you play (Green Joker, Ride the Bus, Runner) |
| **A bend** | A place where the code knowingly breaks one of the rules below for now, named in its gap |

## Four stages

Every piece of advice goes through the same four stages. When advice is wrong, one of them
failed: fix that stage for every case, not the case.

| Stage | Question | Where |
|---|---|---|
| **Moves tried** | Which choices are compared? All of them while the search can take them, narrowed down by simulation; beyond that, the moves the hand's structure gives, over every card (D10): no cut by the cards' order, the budgets named in the register. | Best play (`advise/play.rs`): `sim::all_plays` (every 1–5 card play) and `sim::all_discards` (every discard) of a hand of up to 12 cards (`sim::ALL_MOVES_MAX`); a bigger hand's `sim::big_hand_moves` (the plays whose cards can all score, `scoring_plays`, each also topped up with the least-worth cards outside it, the best few of each kind then by score now, 256 in all, a budget; the discards of the hand's structure, `structure_discards`), for your hand as it is and after each held consumable (and under Verdant Leaf after each joker's sale, the debuffs lifted: `leaf_sales`, gap 15), all in one race (`compare::race_by_round`: `compare::race` with a move's rounds split between the cores once fewer moves are left than cores); face-down cards are in them like any card (a bigger hand's structure, plays and discards, read on 4 draws of them, `BIG_HAND_DRAWS`, with every play holding one, each play ranked by its mean score now over up to 128 draws, `BIG_HAND_RANK_DRAWS`, `BIG_HAND_RANK_SCORES`: gap 25 (c)), each move valued over what they could be (`sim::deal_hidden`: drawn anew in every simulated round; gap 25). Shop: `advise.rs` `shop_options` (every shop item, pack pick and "leave"; in the shop, selling each sellable joker outright too: its rounds without it from the contribution pass, its sale, the run with it let go, `LongRun::sold_now`, ranked like every option); a joker with no slot free, in place of each joker whose sale makes room (not eternal, and a slot freed: `Board::slots_freed_by_sale`, a Negative's goes with it, a charged Invisible Joker's copy fills it) and on the board it leaves with the jokers as you'd arrange them (`Ctx::placed`, `order_search`, gap 26; in a blind too since 2026-12-13, gap 37) (`evaluate_candidate`; only a perished one, if any), all in one `compare::race` on the shop ranking's measure (`shop_measure`, one function for both: through this ante (for a joker on offer every blind still ahead before its hardest round, `Ctx::before`, then that round; for one the shops ahead may show, mostly bought after those blinds, that round alone) × the next ante's boss × the geometric mean of the long run with that sale, `LongRun::long_of`, and the strength at the next ante; in the race per round, `SwapRound::value`, with Mr. Bones' save counted), those it can't tell apart from the pick reported as ties (`Candidate::sell_tied`): what a joker does outside a hand (Burglar's hands, Drunkard's discard, Mr. Bones' save, Card Sharp's later hands) shows in the rounds, what it leaves the run (its income, its growth) in the long run; the pool's screen tries only the joker whose removal leaves most by the same measure in expectation (`Ctx::removal_rank`, `swap_measure`, from the contribution pass; the outlook gives up the same); in the shop, each two jokers on screen the money pays for (each step's price no more than the money held then, the sales counted), bought together as one option on the board both leave, every set of your sellable jokers whose sales make the room they need raced the same way (a perished one always among them; `pair_options`, `swap_rounds`, gap 23). Skip-or-play: the blind you're choosing, or in the shop (no pack open) the next blind still to come, with the money you have now. A consumable's targets: every set of cards its game data allows (`engine::consumable`; a random effect on them, Aura's edition, as its outcomes with their chances, a set worth its outcomes' values on each round), in the hand it's used from, in one `compare::race` on the deck projection (`target_race`). A joker that changes a card each round (DNA: `consumable::round_card_effect`) goes through the same search, round by round (`LongRun::round_decks`). |
| **Simulated player** | How is the rest of the round played out? Toward the same measure the advice uses. | `sim::decide` (play/discard policy, a labelled heuristic: with a face-down card in hand, decided on 4 draws of what it could be: the consumable most of them use first, then what's next decided again on the hand it leaves, else, where the draws that use none disagree and not every draw has a sure win, the action the policy's own estimates value most summed over the draws (`policy_estimates`), otherwise the action most of them make, `decide_unseen`, gap 25 (a); the cards a boss turns down dealt face down as they're drawn, in every simulated round and the look-ahead's futures (`Board::stays_flipped`: The House's first deal, The Mark's face cards, The Wheel's 1 in 7, The Fish's draw after a play, from the board's round state); a hand short since its last draw (a card destroyed) makes its next move as it is, the draw after it filling it (`RoundStart::short`); dig plans, `sim::aims` (a flush, a straight, a straight flush, one more of a rank, a Full House from Two Pair, Two Pair from a Pair, a Full House from Three of a Kind), each chased dig by dig as the policy would, when the round's expected points with it beat playing on, and on the round's last hand when its chance to reach the score still needed does (`sim::chase`, `reached`: a hand there worth that score when it reaches it, else nothing; points again where neither playing now nor any plan reaches it on its estimate; a flush made is a plan there too, and a plan's completions are scored after the burn the policy makes before playing it, `burn_reads`; after a first dig that discards, the plan's completion, the lesser plans and the hand a failed chase is left with scored on the board its cards leave, and a later hand played on by what that board makes of the best play now: `dig_board`, what the engine's step, `Board::discard`, does to the board's state, the count of discards left too; off pace with a discard left and something to throw, playing on is charged the same step for the fallback discard the policy makes instead of a chase, `ChaseRound::spent`); where which card is thrown changes what a score reads, a discard throws first the cards whose discard alone leaves the best play of the cards that stay scoring most, then the lowest (`throw_order`: Hit the Road's Jacks, Castle's suit; an effect every card has alike, Green Joker's, changes nothing); pace by playing on (`playing_on`: the best play's average now, then the best play of the same cards each hand after on the board the hand before leaves (among the plays a full search left unbeaten in chips and Mult, `later_best`: the decision's own search of the hand, searched again when a hand's step moves plays of one hand apart; every play when The Hook's pick matters, `front_holds`), the engine's own step, `Board::after_hand`, but not The Eye's ban on the hands played since: the cards held stand in for the ones drawn); cards that score while held kept, `held_value`; the round plays on the board each play and discard leaves: the engine's steps, `Board::after_hand` (jokers' state, the hand's level, money, Ice Cream and Seltzer after the hand) and `Board::discard` (card.lua's discard contexts; The Hook's through `discard_by`), and a won round's money for how it was played: Gold cards held and every joker's `calculate_dollar_bonus`, `engine::won_round_money`; the hands left counted apart at `money_per_hand` and the discards left at `money_per_discard`, Green Deck's, `RoundGoals::value`), measured by `tests/player.rs` (win rates on one board per play style at fixed targets, plus boards with jokers that grow in the round, a deck with a few strong cards and debuffing bosses; and against `sim::set_oracle`, a slow player that tries alternatives on simulated futures; `player_values`: the round's value on boards with fixed goals, three of them under The House at fixed targets), `sim::RoundGoals` + `finish_play` (the winning play worth most) + `play_on_instead` (weighs "win now" against playing on, with a few simulated futures, paired: `paired_pick`; playing on includes the play that grows the jokers most, `growth_play`) + `spare_instead` (with no win on the table, the policy's play gives way to the highest-floor play that grows the jokers clearly more, `sparing_play`, when the round played on after it scores as much as after the policy's play and 16 paired futures show it worth more by `RoundGoals::value`, run in steps that only turn it down), `sim::pays_at_end` (cards that pay at round end stay in hand while on pace), held consumables: used for score as soon as they lift the best play, the biggest lift first (`sim::use_if_better`), except one that would put a card that pays at round end in hand, which is held while on pace; right before the winning hand, each that makes the win worth more by `RoundGoals::value` is used (`sim::finish_with_uses`: a Blue Seal or Gold card more in hand at the end, a slot freed for a planet). The "play on" futures play to the same goals, the finish included, without looking ahead again, and by the policy alone when the oracle is on (`sim::policy_outcomes`, as the oracle's own futures) |
| **Valuation** | What is an outcome worth? One measure, measured by simulating your board. | `advise/value.rs`: `LongRun` (your board projected to Ante 8, each joker you could sell kept or let go where that is clearly more on the projection's 48 paired rounds (`compare::clearly_better_ratio`), decided jointly in one ordered greedy pass against the fates already set (with `round` set before each pass so hand-size, hands and discards jokers count their Blue Seal planets): replaced by a typical find in its best slot, or sold outright, no find, its slot left empty to Ante 8, `Fate`, its sale counted once either way (half the joker's own cost, at least $1, a rental's $1, also for one that came free from a pack, a coupon or a tag: card.lua `Card:set_cost`, a shop joker's the save's `sell_cost`, a pack's `value::sell_value`), a find's price on top for a find; its empty slots filled with the finds the run's money pays for by then, on a walk ante by ante in the cash-out's order (rent off, the blind's reward, the interest on what's left), rent taking the planets first and then the finds, `walk`; a Negative only sold, and its slot goes with it whenever it leaves the board, card.lua `Card:remove_from_deck`, as one bought brings its own; `value(&Gain)` for anything a run gains: one-off money, money held, planets with Constellation, levels, consumable slots (the planets your Blue Seal cards make with them: `seal_planets_for`; your slots by Ante 8 are a projected quantity, `consumable_slots`, as hands and hand size are), hand size, hands and discards a round (`Gain::hand_size` / `hands` / `discards`: added to the projected round, `long_spec_for`, so it's played with them, and to the round your Blue Seal cards are seen in: every projected board is scored on its own round, its jokers' and a `Gain`'s, with the planets your Blue Seals make more or fewer in it than in yours, `long_score`, `seal_planets_for`), the events between rounds the board grows from (pack skips, rerolls, blind skips: `engine` `Board::after`, the game's amounts via `Joker::mult_from` / `xmult_from` and its counters; money, once or held, buys them through one chooser, `bought_event`, at `event_price`); `planet(hand)`; `long_of` for jokers; `joker_worth`, what one more Mult, ×Mult or Chip on a joker is worth and losing it, through `Gain::joker`), `Spending` (money held past the planet-level cap, worth the rerolls and packs it buys; in a shop or an open pack where a board's money past it every ante differs from yours, the long run built again counting it: `LongRun::past_cap`, gap 36 (a)). `RoundGoals` for the simulated player is built from these (a Blue Seal's planet by hand, a dollar, cards worth drawing, and what the jokers a round changes are left with: `RoundGoals::jokers`, counted at each hand and discard as `Outcome::grown`; in Best play's round each also by what it does in this ante's blinds still ahead, `Ahead`, before The Pillar each card a play spends by what its debuff there costs (`Ahead::played`, gap 15), and there also the counter a joker's ability keeps that a round moves, `Joker::counter`). Every board is valued with its jokers as you'd arrange them (they act left to right, state_events.lua `evaluate_play`, and you reorder them for free): the order that scores most (`order_search`, the same however they're listed but beside a Ceremonial Dagger, held where it sits; budgets in the register); your own board in every screen, a blind's too but Amber Acorn's (the analysis runs on the jokers in that order and maps what it says by a joker's place back to where it sits: `analyze`), the board each option leaves (`Ctx::placed`) and the boards projected to Ante 8 (`LongRun::fill_slots`, `Ctx::arranged`); and on top of that order each hand is scored with the jokers in the order that scores it most, a copy joker (Blueprint, Brainstorm) set beside what it copies for that hand, the rest of the row as it is (`engine::score`, `copy_arrangements`; Best play names that order for its play: `jokers`), as a player moves them for free before each hand (gap 37; the order search ranks each order by its hands scored with those moves, orders of equal worth by the order they rest in scored as they rest, and where your row's hands tie the order found the order advice names a better resting place by its gain as the jokers rest, `OrderAdvice::as_they_rest`; the order a hand takes is chosen on what the player sees before pressing Play: a face-down card doing nothing, and The Hook's discard not yet made, `engine::score`'s `copy_order`, in Best play and the simulated round alike). Shop ranking: `rank_options` (survive × next-ante survival × long-run; survive is this ante's blinds before its hardest round, each on the board the option leaves where that's simulated (else your board's, or read off its scores: a pack, a tarot), then that round with what the shops before it find); a joker that saves a lost round (Mr. Bones, `Board::saves_lost_round`, spent once for each copy) counted in both survivals through the rounds ahead, on the board each option leaves (`save_lift`). |
| **Noise** | Which differences are real? | `advise/compare.rs` `race`: the same draws for every option, in batches on fresh rounds until the best is clear; options clearly worse drop (where a round can be lost outright, a steady small deficit isn't clearly worse until a rare round in its favour could have shown: the rule of three), options shown within 1% of the leader's value are ties, reported as ties (showing it takes enough shared rounds for a rare round where they part ways to have turned up: 3 × the largest round value / n ≤ 1% of the leader's value, and a round worth something: on rounds all worth nothing, a round you rarely win, nothing is shown equal, since 2026-10-11; a tie stands only through ties to the final leader; tied moves are ordered by their paired difference to the leader); a race with a status quo (a target search's "no target") never cuts it by the budget, only by a finding, and keeps it when it ends as good as the leader and not acting keeps something (D8: a held consumable isn't spent on a change that can't be told from none; DNA's round, gone if unused, takes the leader, as does a tarot or spectral only an open pack offers, used at once or gone, since 2026-11-14); options still in at the round cap are "undecided" and every caller reports them as ties too (as good as far as those rounds can tell; at a low cap, such as the target search's 128 rounds, that's all a tie can be, since showing one needs about 300; stopping them once shown no more than 1% better than the leader was tried and rejected 2026-11-14: it saved 6% of the rounds, and the picks that moved leaned worse, gap 1); an analysis given a deadline (`progress::Progress::with_deadline`: `analyze --deadline`, `ui --deadline`, botrun's `--deadline`; since 2026-11-23, gap 20) ends every race once it's past, between batches or inside one at the last round every option still in has (a race sampled by round, Best play's, its first batch too, every option on the same first rounds, with no option leaving on so few: since 2026-11-24; one sampled by range at the batch before, never before its first batch): its leader so far stands, those still in are not decided (`Race::still`: neither ties nor undecided at the cap, ranked below the leader by their estimate; a status quo still in is kept as D8 keeps it at the cap: a held consumable isn't spent on a change not told apart from none), and the race says so (`Race::timed_out`, the analysis' `time_limit`: "the best so far, not decided"); with no deadline nothing changes (D22); past that, an explicit budget limits how many stay in (with many options at least half of them for each doubling of the rounds, `compare::halving`: successive halving, so a field of hundreds isn't cut to a few dozen on its first batch), keeping those least shown worse than the leader (`compare::better_by`, the bound "clearly worse" uses: a move a rare round could still separate isn't cut for a steady edge on few rounds; an option whose rounds differ more from the leader's stays before a steady one as far behind, so in a graded race (the target search) what is still in at the cap leans to the noisier sets; since 2026-10-05, before by value), on exact ties by value, then a secondary value such as how close lost rounds came to the target, and is named as a budget, not a finding. The search is measured against a reference (every move on `compare::MAX` rounds of its own: `search_against_reference` in tests/replay.rs); a pick a change moves on the owner's saved states is judged against the one before with the rest of the round played by the oracle (`Options::judge`, tests/history_picks.rs and `history_judge` in tests/history.rs, D12). The shop ranking has no race (its options are valued by separate simulations, each on a fixed count of rounds; its status quo is placed in a tie by D8 as a race's is, the register's "Shop ranking"): since 2026-11-13 it reads each rank's error from the rounds and the shops' walks it rests on and pairs two options on them (`compare::Noise`, `compare::over`, `advise.rs` `clearly_better`: a tie is what two standard errors can't tell apart, a margin for what no round shows counted in; no more rounds are simulated where options are close, gap 7). Same seeds (common random numbers) everywhere; cards are put in one fixed order (`Card::order_key`; a face-down card in your hand where the rank sort shows it among them, `model::fixed_order`) before anything random touches them, so card order never changes the advice (tested). |

Layers underneath: `save` (reads the game's files), `engine` (the scoring pass, checked
against real in-game scores in the golden tests; the cards played and held are scored in the
order a player would arrange them, `engine::score`, since the game scores them in the order
they sit and the player drags them: each card's effect, worked out in the order given, is a
map of Mult, `mult → x·mult + b`, and sorting by b / (x − 1) leaves the most. Where no effect
read where a card sits and no card asked for a roll, the maps are exact and the order is
applied in the same pass; otherwise (an effect says when it reads a place: Photograph with two
face cards scoring, Hanging Chad, Raised Fist on a tied lowest rank) the order (and each half
of it alone) is scored as played, with every roll failing as a player arranges before any
roll, and kept when the whole hand scores more with no less money and the jokers left the
same; the order kept is then scored with the real rolls. A face-down card keeps its place among
the scoring cards and the face-up cards are arranged round it by what they show, as if it did nothing (most cards
add only chips: heuristic); with one in hand the order is chosen and checked wholly on passes
where it does nothing (`Pass::mask_down`), whether to check included, the one kept then scored
on the real cards, since any pass on them would read it (gap 25 (h)). So a score is always what the order shown
scores in the game (not yet for a play holding a face-down card, whose order Best play doesn't show: gap 25 (h)), effects that read where a card sits included (Photograph, Hanging Chad,
Raised Fist); `score_as_played` keeps the order given, for the golden checks; Best play shows
the hand's order when the hand as it sits scores less), `sim` (rounds), `advise` (the four
stages above, and the output).

In a shop or an open pack the live page shows a first ranking while the full analysis works
(`advise::FirstSink`, handed over once the offers' By Ante 8 values are in): the options that
read nothing worked out after that (`FIRST_KINDS`: the jokers, planets and vouchers on offer, the
planets held, a sale, leaving, and in a pack its joker and planet picks and the skip), each with the numbers the
finished analysis gives it, ranked among themselves, the rest named as still to come. None is
made with more money than the planet-level cap (`Spending::starts_at`: every amount up to it
reads the same, so no option's money changes its number), nor in a pack none of whose picks it
holds, nor where the long run counts what money past the cap buys (`past_counted`, gap 36 (a)): it's
built again once `Spending` is valued, and where it keeps or lets go your jokers differently every
option's number moves. An option that starts reading a later value (the pool's By Ante 8, a tarot's, a planet
not on offer, a pack's playing cards, the money past the cap) leaves `FIRST_KINDS` with that
change: the replay test, `tests/first_ranking.rs` and the shop test in `advise.rs` fail on a
first-ranking number that differs from the finished one. While options are still to come, the
page holds leaving back until the full ranking (it can't be undone, and what's still to come, the
reroll and the packs, is what spends the money it keeps: a first ranking put it on top 48 times
in 113, the finished one agreed in 17). The finished analysis is the same
with or without it; its options are valued twice (measured in "Where things stand", Done
2026-11-12).

The engine is checked against every hand the owner plays (`handlog`): the save before a hand
and the save after it give the cards played (followed by their ids from the hand to the
discard pile, in play order; The Hook's reach the pile first), the cards held and the score
the game gave (the round's chips moved); the engine scores the same cards from the board
before. The live page logs each hand to `hands.jsonl` from a thread of its own, off the
analysis' path; `balatro-advisor hands` lists the mismatches (`--history`: the saved history
paired the same way; `tools/status.py` counts its mismatches with no known cause, so one shows
where work is picked) and `--capture` saves one to `tests/golden/` (`pending` while it shows a
known engine bug, D14's pattern). A hand with a roll (Lucky, Misprint, Bloodstone…) only has
to land between every roll failing and every roll hitting. On 2026-10-23 the history paired
863 of 1,434 hands: 742 exact, 120 in range, one off by a chip (Ramen's ×Mult drifts in floating
point, 2 − 0.01 × 18 = 1.8199999999999998, which the save writes as 1.82, so the game's floor
of 61151.99… isn't seen). Not paired: a hand that won the round (541: the save after it has
no cards left), a joker added or moved or a consumable used before the hand, a run that ended.

The owner's overrides are collected the same way (`choices`, `overrides`; `balatro-advisor
overrides`). The live page shows the advice before the owner acts, so a choice other than the
advice's is deliberate. `choices::step` reads the choice made between two saves in a row: a hand
(the hands log's pairing) or a discard (the cards' ids again), by the cards' places in the hand;
a buy (a joker bought in place of one sold is one choice, the shop ranking's swap), a sale, a
reroll, leaving the shop; a pick or a skip in a pack; playing or skipping a blind; the jokers'
order (only a move of the jokers whose order can change a score, `advise::place_matters`, read
beside whatever else was done between the saves). The game
doesn't save after every click, so two choices between two saves are counted as unreadable,
never guessed, and so are a card taken from a Tarot, Spectral or Standard pack (what it changed
isn't followed), a consumable used and the round-winning hand (its cards are gone from the save
after it). Plays and discards are judged as the history check judges a moved pick: the owner's
move against Best play's quick pick with the oracle playing on (`Options::judge`, D12), the
verdict by the search's tie margin (yours ahead, the pick ahead, a tie, unclear). It is the
advice judging itself, and the output says so. Shop, pack and skip-or-play choices are graded by
agreement only: the ranking's top option, one shown tied with it, one ranked below or not among
its options; skip or play against `SkipCompare::verdict`; the jokers' order against the order
advice (`OrderAdvice`) on those same jokers. Nothing judges a shop choice yet, so no cost is
given. Overrides the judge can't show were worse are listed as candidate fixtures, each
with a capture command (CLAUDE.md step 1). The advice is today's code on the saved state, not
what the page showed then: the page keeps no analyses. It's for finding one questionable call in
a run (`--run SEED`) and capturing it, one at a time: a whole run's list goes stale as the advice
changes, so whole-session review, the page logging what it showed, and top players' runs are
parked (the owner's queue, 2026-10-25).

The parity tier (D17) checks the engine's steps against the game's own code, run headless.
`tools/parity/` is our own LuaJIT code, a stand-in for LÖVE and a job runner: the game's Lua is
read from the install in place (`unzip -p`, nothing extracted), the owner's settings and profile
as plain-text copies (unlocks shape the shop's pools). Each job loads a saved state through the
game's `Game:start_run`, takes one step through its button functions, runs its event queue until
it rests and writes the game's own save of what it leaves; the game rolls its own RNG from the
save, so a roll is the game's. It's meant to run on the game's own LuaJIT, 2.0.5 (`BAV_LUAJIT`;
the default is the PATH's `luajit`, and the system package's 2.1 orders a `pairs()` list of string keys anew at each launch, so a pick from one,
To Do List's hand or an Orbital Tag's, isn't the game's; the summary names the LuaJIT, and a run
warns on any other). `tests/parity.rs` (`--ignored`) makes the jobs from a sample of
the history chosen by name as the history check's is (8,000 states by default): the history's
own steps (hands, round-winning hands with their cards inferred, discards, blind setups,
cash-outs run on from the winning hand, shop rerolls, pack openings), checked against the
game's next save, which checks the harness; and generated ones from each state in a hand (the
play the engine scores most, a random play, a random discard, seeded by the state's name),
which reach plays the owner didn't make. Against the harness it checks each hand's score
(`handlog`'s verdict: a roll lands between every roll failing and every roll hitting) and the
state `Board::after_hand`, `Board::discard` and `Board::at_blind_set` leave. Every difference
goes in a known group (a roll in range, gap 15's bosses, a step not modelled yet, the owner
acting between two saves, a save written early, card ids, Ramen's rounded float) or is listed
as new, and the test fails on a new one; a summary is written for a before/after `diff`. It
runs where a change touches the engine or a `Board` step the simulated round plays, and after a
game update (CLAUDE.md step 4).

First run, 2026-10-23, on the whole history (6,270 states, 9,298 jobs, 11-12 minutes on 6
runners at nice 19; the feasibility run that led to D17 gave the same, within its own random
plays): the harness matched the game's next save on 2,971 of the history's 2,984 steps (hands
861 of 862, round-winning hands 139 of 140, discards 673 of 674, blind setups 571 of 576,
cash-outs 134 of 139, shop rerolls 150 of 150, pack openings 443 of 443); the other 13 are the
owner acting between two saves (8), the game's save written early (2), card ids (2) and Ramen's
rounded float (1). The engine: every one of 5,594 hands scores the same or in range (604 with a
roll); `after_hand` leaves the same state after 4,235 of 4,298 hands (the rest rolls in range,
a Glass card breaking, which no step does (18), and Crimson Heart (6)); `discard` after all
2,305 discards; `at_blind_set` sets 532 of 576 blinds the same. The 44 are the jokers'
`setting_blind` context besides Burglar (22: Ceremonial Dagger eating its neighbour, Riff-raff's
jokers, Madness), bosses gap 15 plays as plain blinds (21: The Pillar and Verdant Leaf 17, Amber
Acorn's shuffle 3, Crimson Heart 1) and a Juggle Tag's `round_start_bonus` (1): not modelled.
Since 2026-10-27 (The Pillar and Verdant Leaf simulated, gap 15): `at_blind_set` 548 of 576,
the 28 left the `setting_blind` jokers (23, one of them a Pillar setup), Amber Acorn (3),
Crimson Heart (1) and the Juggle Tag (1). Since 2026-10-27 (the round's start: Chicot,
Riff-raff, Marble Joker and the Juggle Tags held set as a blind is): 549 of 576, the 27 left
Ceremonial Dagger and Madness (18, not modelled: gap 8), Riff-raff's random jokers (5: as many
made as the game's, other keys; none of 256 seeds drew the game's), Amber Acorn (3), Crimson
Heart (1); nothing new. A
round won changes more that no step does (983 hands in the feasibility run): rent and Gold cards'
money, Popcorn, Rocket, Gros Michel's end, bosses' debuffs lifted, all valued outside the
round. What the history can't exercise: 39 of the 150 jokers never owned (Glass Joker, DNA,
Hiker, Midas Mask, Bloodstone, Brainstorm, Perkeo…), Violet Vessel, consumables used, buying,
selling, skipping.

The bot bench (`tools/botrun.py`, through BalatroBot in the real game on the bot's own profile)
plays whole runs with the advisor choosing. It isn't a check for changes to the advice: a run
measures the advisor only where the bot follows it, and the bot doesn't follow a shop tarot that goes on cards (it would hold them:
a held one is used only when Best play says "use X first", gap 2) (it follows skip-or-play since
2026-10-31, vouchers and the tarots and spectrals that go on no card since 2026-11-02, and since
2026-11-15 Arcana and Spectral packs, their picks on the cards the advice names (gap 31), "use X
first" for a tarot and the Charm and Ethereal tags' skips; since 2026-12-20 full-row joker-creating
consumables that name an eligible sale and The Emperor, using or holding the tarots it makes as
the advice says) (its docstring
keeps the list; each run records the advisor's top choices it couldn't take, `not_followed`).
On 2026-11-15 (10a7f09 and the bot change after it) BAVANG20 and BAVANG16 (Anaglyph Deck, Gold
Stake) reached Antes 4 and 6, with no errors and nothing in `not_followed`: on BAVANG16 the bot
took both Ethereal Tags and picked Talisman on K♦, and in a Jumbo Arcana Pack moved K♠ to the
right of 3♣ and picked Death on them (the deck's K♠ went from two to three, its one 3♣ gone). A
held tarot used in a blind came up in neither run; on the same game, with The Star and Death
added by hand and Best play's "use X first" stood in for, the bot's path for it used The Star on
its three cards and Death on two given right to left.
What was measured on 2026-10-23/24, at 1904f2d (Red Deck, 100 simulations a board): a run on the
same game seed with the same advisor seed is the same run (10 seeds played twice, every pair
identical), so before and after can be paired seed by seed and re-run when needed rather than
kept; another advisor seed (a placebo) flips the near-ties and the run goes its own way (seed
BAVGOLDA: a first discard rated 99.4% against 99.6% left $4 less, no Popcorn, a loss at the
Ante 1 boss against Ante 3); a Gold Stake run takes 1-21 minutes (most 3-9) and one White Stake
run to the Ante 8 boss 31, 91-97% of it the advisor's analysis, so a faster game or a simulated
one saves almost nothing. Measured on a bot that skipped every pack (below), so not a level: the
same 10 Gold seeds reached Antes 1-5, mean 3.5, no wins. Five faults of the bench, found and
fixed in that time, voided every run before 2026-10-24 (`void` in `runs.jsonl`): the bot's
Steamodded doesn't save while a pack is open (its `fixes.toml` guard, lifted in the bot's copy),
so the advisor never saw a pack's cards and every pack was skipped; the jokers were never put in
the advisor's order; a pick from a pack never sold for a free slot (the sale itself then refused until 2026-10-31,
below); the game sets `G.GAME.won`
at the end of the Ante 8 boss round even on a loss (state_events.lua `end_round`); and the bot's
profile had 35 jokers locked (gap 38). The runs of 2026-10-01 (an early advisor besides) are no
evidence of over-buying. Since 2026-11-02 (4a06dd3, gap 26) the advice values the jokers as
you'd arrange them outside a blind, and the bot arranges them as advised on leaving the shop and
at each blind select (a pack a skip tag opens leaves its pick at the right end): series from then
are on a new baseline, not paired with earlier ones. How a card uses the bot is CLAUDE.md's
"Test a card by what it changes" (D20), not repeated here. On 2026-10-30 paired whole runs (BAVANG01-25, a series at the base and one
with the change) judged the rent fix (9285bbd) by money by ante, and the habit was then copied
into ten cards, bot changes among them, 10-20 hours a pair; dropped 2026-11-02. They judged only
where the bot follows: its `not_followed` was their blind spot, the same in both arms. Until 2026-10-31 a pack
pick needing a sale also failed uncounted (BalatroBot's `sell` refused an open pack, which the
game allows) and the pack was skipped: in 10 runs of the series to then, on BAVANG11, 13, 21
and 22, at Ante 3 (twice at Ante 5) in runs that reached Antes 4-5 (a Card Sharp pick on
BAVANG13), on the same seeds in both arms of a pair but for BAVANG11 (rent-after only); since,
the bot's patched copy sells there and a pick it can't make is counted (tools/botrun.py's
docstring). At 9f9f892 BAVANG13 sold Dusk for Card Sharp and reached Ante 6 (Antes 4-5 in the
four series before): one run, not a measure. Paired play-ons from a
saved state (the old and the new choice played on with the same game seed) stay the sharper
judge of one decision; whole runs would be cheaper run around the clock through the D17
harness, headless, so the owner can play alongside.
The bench's restart rule (`--restart-below` on `ante2_reach`, the horizon row at the Ante 2 blind
select) has the heuristic threshold 0.30, judged 2026-10-28 at 1786431 against the owner's 51 saved
runs (Anaglyph Deck, Gold Stake; 44 reached that screen, 7 below the line, none of them won or got
past Ante 5; a win from 0.36 rules out a higher line). The default stays off, so a run is a
baseline; runs played out are filtered by the logged `ante2_reach` afterwards. Since 2026-11-22
that row's reach is over the bosses the next ante can be (gap 15), a plain boss's target the
yardstick: its rounds at The Needle and the debuffs are expected to reach less (not measured), so
a run's `ante2_reach` on a later build may read lower than on an earlier one, and the 0.30 line,
judged on the plain boss, isn't judged again.
Measured 2026-10-29 at 6dd28fa, 25 runs (Anaglyph Deck, Gold Stake, seeds BAVANG01-25, 100
simulations, restart off): Antes 2-5, mean 3.5, no wins, none past Ante 5; 23 at or above 0.30
(the owner's 37: 6 wins, 14 past Ante 5); the 12 runs with `not_followed` empty died at Antes 2-4
like the rest. One run ended on an advisor panic (`advise/play.rs`, no move for a hand), three had
a pack pick fail for a sale in an open pack, and 12 went below $0 in a shop (causes queued).
Where the money went (2026-10-29, six of those seeds replayed with every shop kept, each the
same run as logged): rent. Each held 2-3 rentals by Ante 2, $1 buys and Buffoon pack picks, many
eternal, $6-9 a round against a Gold Stake ante's $9 of blind rewards, so below $0 from then on
and nothing bought again. In the 15 runs of the 2bd251f series below that went below $0 at
Antes 1-4, rent was three quarters of the money out (about $41 a run, against $13 on purchases,
the rentals' $1 prices 2% of it; the 10 that didn't paid $15 in rent and spent $32): the cost is
holding them, not buying them. Split by the board (the first shop of each round at Antes 2-4,
2bd251f): no rental held, median $11.5/$17.5/$19.5 and none under $5 (46 shops); one or more,
$3/$0/-$2 and 47 of 120 below $0. The money's walk charged no rent (gap 17). The card's other
suspects: botrun's buying anything above leaving when the round is in trouble (`worth`, gone
since 2026-11-19) acted in 3 of 74 shops at Ante 2 and 2 of 60 at Ante 3, not the cause there; money held valued too
low stays open (fixture `shop_gluttonous_spent_below_interest`, BAVANG07 at 0b4af1a: Gluttonous Joker
bought at $14 on its By Ante 8 alone, where the owner would "rather save the economy"; listed
first again since 2026-11-15, against the owner's pick. The money's walk pays a round's measured
money there (about $2 of hands left a round, where it counted $1), so the $5 spent takes less
from the shops ahead: its lead over leaving went +2.9% → +3.8% of the rank with an error of
1.0-1.1%, past the 3.6% that two errors, with the margin counted in, ask (`clearly_better`), so its
`above` waits on gap 40 beside `rank_above`): rental-free boards hold less than the owner ($10/$13/$19 at Antes 2-4 after the
fix, the owner's $17/$25/$27), and on the owner's shops the advisor took something in 192 where
the owner spent in 154 (queued). On the owner's 219 first
shops of a round at Antes 2-3, the advisor of then (6dd28fa) would have taken something under the
bot's rule in 192 and a $1 rental in 31 of them; the owner kept the money in 65 of the same
shops and took 18 rentals among the 150 jokers they added (its output wasn't kept: rerun from
the history with the first pick under `worth`, 100 simulations, seed 42).
Paired runs on BAVANG01-25 (restart off, 100 simulations), at 2bd251f (2026-10-29) and with the
walk paying rent (9285bbd: its first version, then its final code but the last fix, eternal
buys kept out of the walk's swaps, the second figures): mean ante 3.48 → 4.00 / 3.92, past Ante 4 in 1 → 7 / 7 runs; by seed 10 further, 3 / 4
shorter, 12 / 11 the same (BAVANG10's after runs ended on the Best play panic, at Ante 4);
median money in the shops at Antes 2/3/4 $5/$2/$2 → $8/$9/$8 / $9/$8/$8.5, shops below $0
47 → 15 / 14; rentals held at Ante 3 1.48 → 0.72 / 0.81; Buffoon packs bought a shop 0.16 → 0.19 /
0.18 (a pack's unseen picks charged their rent in the second). Where a board's rent already
outruns its income the walk sees no more loss from more rent (no find is affordable either
way), and the long run neither: BAVANG25 still took four rentals by Ante 2 and ended at -$76
(gap 16). No placebo series was run: an advisor seed's own spread on these seeds is unmeasured,
and 10 against 4 is a sign test's p of about 0.18, so the ante reached is suggestive; the money
by ante is the measure. The bot followed less after the fix (runs with a `not_followed` 13 → 20,
items 26 → 46, mostly Arcana and Spectral packs and rerolls), keeping some money the advice
would have spent: too little to make $2 → $8, but some of it. 2bd251f against
6dd28fa (two simulated-player commits between, gaps 6 and 8): mean ante 3.52 → 3.48, median money
at Antes 3/4 $3.5/$4.5 → $2/$2, shops below $0 39 → 47: a little poorer, within what one series
can tell from noise. The bot's modded game grows as it plays (a run started fresh ends at
0.6-3.1 GB, longer runs more; 4.9 GB after 12 runs in one session, 11.9 GB seen after 19): botrun
restarts it before a run once it holds more than a fresh one (`--restart-game`, 12-16 s a
restart).
Until 2026-11-01 the bot rerolled at most twice a shop, only while $5 stayed after it, and acted
at most 8 times a shop: caps of its own, in no register. Paired runs on BAVANG01-25 at 0b4af1a
(2026-11-01/02, 100 simulations, restart off; 02-06 played on the Windows laptop, BAVANG01 on
both machines and the same move for move), capped against rerolling and acting as the advisor
ranks (2b66933; a guard at 50 actions a shop, never reached): the caps had stopped the advisor's
top choice in 24 of 259 shops (`not_followed` rerolls 24 → 0). Rerolls a shop 0.31 → 0.40
(Antes 4/5 0.55/0.83 → 0.63/1.43); 15 shops took 3 or more, at most 8 (BAVANG09, Ante 5, $79 on a
board three of whose five slots were eternal, gaps 27 and 36 (a)). Median money at a shop's entry at Antes
2/3/4/5 $9.5/$12/$27/$29 → $9.5/$12/$20/$21, shops below $0 17 → 18. Mean ante 4.48 → 4.60: 10
seeds played the same, 3 went further (BAVANG10 5 → 7, 14 5 → 6, 20 4 → 5), 1 shorter (09 6 → 5),
11 differed but reached the same ante; no wins. The money the caps had kept went to rerolls with no gain in antes this series
can tell from noise (the medians are over the shops each arm reached), and mostly in shops in
trouble: rerolls there 38 → 57 ($206 → $379 spent), elsewhere 41 → 46 ($217 → $251). In trouble
the ranking went by the score reached and didn't weigh money held (register "Shop ranking"),
and `worth` followed it: 45 of the 103 uncapped rerolls ranked no higher than leaving, most at an
exact 0.000 tie on boards whose blinds ahead were all but lost (BAVANG09's eight at Ante 5,
$79 → $8, the series' one shorter seed). What spending in trouble is worth is the advisor's to
value, not the bot's to cap. Since 2026-11-19 ("Where things stand", Done 2026-11-19) the ranking has no trouble line (register "Shop ranking"): on 34
of the bot's saved shops in it holding $10 or more (every other one of the 73 there were with
some rank above none, and BAVANG09's; three the replayed seeds repeated left out; 100
simulations, as the bot runs), at 5ed99ea 24 of the bot's first moves (18 of its 21 rerolls)
weren't found better than leaving, in 17 of them while another option was; with the change the
bot takes only what the ranking finds better there too, as everywhere else, and 23 moved
(rerolls first 21 → 2, leaving 0 → 2, packs 4 → 14, jokers 6 → 11, tarots and planets 2 → 4;
the first move's spending $149 → $129; in 11 of the 21 the reroll's own chance this ante is the
same both ways, so what moved there is the order by the score reached; whole visits' spending
not measured): BAVANG15-4's Ante 4
shop at $47 rerolled past a Crazy Joker ranked 3× leaving, and buys it now (the run got through). A series' length follows how far each seed gets (5-68 minutes a run on the
main PC, up to 75 on the laptop; 593 and 602 minutes the two arms): the same seeds' minutes in the series before predict it, an average of a
few runs doesn't. Faults of the bench found on the way and fixed in the bot's BalatroBot copy or
botrun: a pointer resting where the deck is drawn opened the game's deck preview, which leaves
out the Play and Discard buttons (game.lua `Game:update_selecting_hand`), so every discard
failed (BAVANG25's uncapped arm, three runs in a row, at its first discard); a restart after a suspend found Steam still offline and stopped at its
Cloud sync dialog (tools/botrun.py's docstring). A `select` sent while a pack a skip's tag opened
is still open fails once and is retried (13 → 20 such errors, more in the longer runs; both arms alike).
The benchmark (since 2026-12-05): these 25 seeds as fixed by `tools/botrun.py --bench` (Anaglyph
Deck, Gold Stake, 100 simulations, advisor seed 42, no deadline, restart off, labelled
`bench-gold-<commit>`, natively where set up; a series at a work budget, `--bench --budget`, is
labelled `bench-gold-<commit>-<budget>`, its own row), one row a batch in the owner's vault note
`Arvutimängud/Balatro/advisor-bot-benchmark.md` and in `README.md`'s "Benchmark" table, both added
when a batch is done (`tools/status.py --bench` prints the rows, the
last at the top of its "The bot"). Its first new row, at 0e95d7f (2026-12-05, native on the main
PC, WoW running beside it), against 0b4af1a's uncapped arm above (one run a seed): mean ante 4.60
→ 4.72, no wins, 8 seeds further, 4 shorter, 13 the same (a sign test's p about 0.39: no change
it can tell from noise); past Ante 5 4 → 8 runs, the first to Ante 8 (BAVANG15, lost at its boss
at a 2-5% chance); median money at a shop's entry at Antes 2/3/4/5 $9.5/$12/$20/$21 →
$8/$13.5/$17/$14, shops below $0 18 → 16; runs with something not followed 23 → 9, items 103 →
25 (tarots that go on cards, gap 2, and Judgement with the joker slots full), so these runs
measure more nearly the advice than the earlier ones, which measured the bot's gaps as well. Read outcome-blind
across the 25 (the note keeps how): 7 ended below $0, each holding 1-3 rentals (gap 16); 7 died
with 3 or more eternals (12 at 0b4af1a), the 3 that died with $50-78 unspent among them (BAVANG09,
12, 13); of the 46 eternal takes, By Ante 8 rated 7 at ×1.68 to ×4.92 (Bootstraps the most),
charging nothing for a slot held for good (gap 27; how much that moves them not measured); the
eternal-heavy runs went further on average, so the runs don't show what the eternals cost.
BAVANG14's analyses were the slowest: 5 of its Ante 4 shops took 163-196 s, 72-114 s of each in
refining the joker candidates (its other shops 61-103 s, BAVANG13's slowest 42 s), and it spent
30 minutes in its Ante 4 boss blind, unexplained (in-blind states aren't kept). Whether to run a
new batch is decided at each direction check (the queue's header, (a)): first the advice commits
since, by their check lines; then, where they don't settle it, `tools/botcheck.py --reanalyse
bench-gold-<last commit>`, the last batch's kept moments analysed again (at the run's own budget
or deadline), each seed stopping at its first changed choice. Re-analysing all 25 seeds costs what the batch's shop analyses took
(10.2 hours at 0e95d7f, 4 to 92 minutes a seed), so it reads the shortest seeds first under a
50-minute cap (about 7, the runs that ended early). Checked on BAVANG01, 06 and 10 at the batch's
own commit: the same at all 17, 20 and 17 kept moments (the analyses repeat exactly).
The 8faf446 batch (2026-12-07), the first with each round's money on time (botrun 1c91aa0), so a
new baseline: the first win (BAVANG09), mean ante 4.96, past Ante 5 11 runs. Read outcome-blind
(the note keeps it): two runs died at the Ante 1 boss with no joker after Investment Tag skips
at 0.73 and 0.77, the record's lowest Ante 1 skip chances; whether those odds are right the
bot's skips can't tell (counted once a seed, 3 informative Ante 1 skips: 2.3 predicted through,
1 through), and nothing says they read high; a blind's
chance shown at 10-90% reads low, the bot's bosses at their blind select (69: 62% shown, 71%
through) and the owner's calibration log (44: 65% shown, 80% won), 2.8 standard errors
together, at 90%+ as shown (283 bot bosses in all: 84% shown, 86% through), under 10% too few
to tell; not
yet explained (the queue's "Blind odds at risk read low: shown 10-90%, 63% shown and 74% won").
The 56b00e3 batch (2026-12-09; native beside WoW, the CPU's boost off for its last half, so its
hours don't compare): 2 wins (BAVANG09, 23), mean ante 5.08, past Ante 5 9 runs; 62 skips (by tag:
Meteor 11, Investment 8, Buffoon 8, Speed 5, Economy 5, Charm 5, Rare, Uncommon, Garbage and
Ethereal 4 each, Handy 3, Juggle 1; by ante 7, 13, 12, 11, 10, 4, 2, 3), no errors, every skip for a
pack's tag followed by its pick (28 of 28); every seed holds Anaglyph's Double Tags, so a tag's
copies are in its skips (BAVANG20's Investment Tag was worth $75 with two, though the run died
before the payout; BAVANG24's Economy paid $48 with one). Skipping measured against it the same day:
`--bench --never-skip` (bench-gold-56b00e3-noskip; botrun 56b00e3), the same commit playing every
blind, on the 24 seeds that skipped (BAVANG07 didn't: its one run counts on both sides, so over the
25): 1 win, mean ante 4.76 (4.75 on the 24), past Ante 5 7 runs; seed by seed skipping went further
on 10, shorter on 7, the same on 8 (7 of the 24 and BAVANG07) (a sign test's p about 0.63): over
whole runs no difference 25 seeds can tell. Median money on entering a shop, Antes 2-5: $10, $11.5,
$18.5, $18 skipping; $9, $8, $9, $8 playing every blind (the runs still alive there, so it favours
the survivors). By the first skip's tag (where a pair parts): the tags that pay money (Investment,
Economy, Speed, Handy, Garbage) 4 further, 5 shorter, 1 the same, the rest 6, 2 and 6, too few pairs
to tell apart (2 of the 5 shorter are BAVANG14 and 15, the 8faf446 screens replayed). Read as a
filter, not a verdict (the owner, 2026-12-08: a pair's outcome doesn't say a skip was right), on the
verdicts both series logged: one per run and ante, its last (the Big Blind's where both were logged:
the side the run then took), a play-every-blind run's verdicts before its pair parts dropped as the
as-is run's own (the bot folder's `calib3.py`; verdicts within a run aren't independent). (1) Money
tags that give up this ante's chance: BAVANG14 and 15 met the 8faf446 batch's screens again (the
same seeds' runs replay them: 0.87 against 0.73 and 0.91 against 0.77, skipped for Investment, both
dead at that ante's boss, The Club and The Psychic, with no joker; on BAVANG14 the bot had also
passed up Ceremonial Dagger from a Buffoon Pack); the new ones giving up 5 points or more, 3
(BAVANG16 the Ante 1 Big, 20 the Ante 3 Big, dead at The House, 24 an Ante 2 Small), 2 through at
2.3 expected: nothing a count can tell yet. On all four kept screens this ante's chance times the
next ante's alone leans to the skip (BAVANG24 0.64 against 0.48; BAVANG14 0.628 against 0.617, under
3% apart, as the rest there is without the next ante's lift, 1.007: neither alone would clear
skip-or-play's "close", at least 3%; the skip takes both, the money's lift of the next ante's chance
and the long run and strength, ×1.095 and ×1.101); the queue's "What's left of gap 39" (k) says what
to check. (2) This ante's chance read at the ante's last blind select reads about as shown, under
10% too (32, 0.4 expected, 2 through), and at 10-95% leans low as the boss's at its own select does
(78, 51.6 expected, 63 through, another measure: the chance through the ante with its shops in the
money's walk). Read at the Small, a chance under 10% got through more often, lifted inside the ante
by a skip's packs: Meteor's planets, which the skip side's chance counts on your top hand alone
(advise.rs `tag_meteor`, its long run the others too; BAVANG21 Ante 4: the skip side 0.08, then 8
planets on four hands, Pair and High Card 3 levels each, The Wall 0.02 → 0.48 at the Big's select
before any shop, 0.76 after the Big's shop), and a later skip's packs, which the Small's verdict
can't hold (BAVANG16 Ante 6, no buy at −$9, Charm's packs at the Big 0.12 → 0.39). The next ante's
chance under 10% reads low: 73, 1.1 expected (6.6 with each counted at the walk's resolution, 3 in
33 at least), 14 through, 12 of them from a chance this ante of 10% or more; why isn't measured (the
queue's "What's left of gap 39" (j)). Skips at the floor (both sides 3% or less this ante, where the
tag's money decides): 3, none through. (3) Skips where the tag's pick or Meteor's planets lift this
ante (the skip side at or above play's), at 95% and over: 8, all through. A first reading of these
verdicts blamed the floor on the walk's 3-win gate (advise.rs `measured_p`) and counted screens by
their outcome; an outside review found both wrong (2026-12-09, 94fcae4~1..d452b0e): under 3 wins a
find counts by its mean score (`Scores::ratio_for`), and the counts above are outcome-blind.

## Patterns

The engineering practices behind the stages, in plain words:

- **One source of truth.** Each idea is defined once and reused: what a run gains (`Gain`),
  what it's worth (`LongRun::value`, and in this ante's blinds ahead `Ahead`), a planet
  (`LongRun::planet`), held money (`Spending`),
  how options are compared (`compare.rs`: `race` where they're raced round by round,
  `Noise` and `over` where a rank is worked out from several simulations, the shop's). Two
  formulas for one thing will drift apart.
- **A pipeline of stages.** Moves tried → simulated player → valuation → noise. Each piece of
  code belongs to one stage and each fix to one stage.
- **Search, then narrow.** Generate every candidate and let simulation discard the bad ones;
  never rely on a list of moves someone thought of. Where there are more than a race can take,
  a generator over every card by the game's own rules (a superset of a defined class, checked
  against every candidate on small cases) gives them, and any cut beyond it is a budget named
  in the register and in the output (D10).
- **Assumptions are parameters.** A number nobody can derive is a named value in one place,
  listed in the register, labelled in the output, and replaceable by a measurement.
- **Calibrated words.** Outcomes are chances, not verdicts: no certainty words ("easily",
  "100%") unless the chance is at least 95%. Advice that sounded sure and then missed is
  worse than a plain number.
- **Deterministic.** Same input, same output: fixed seeds, and nothing depends on the order
  cards or options happen to be listed in. An answer given at a time limit (the live page's
  quick pass at 30 s, a `--deadline` asked for) depends on how fast the machine ran and says so
  (`time_limit`); with no limit reached the output is the same, and every check runs without
  one unless it measures the limit itself (D22). One given at a work budget (`--budget`, a count
  of simulated decisions: the bot's) is the same on any machine and load, and says so too.
- **Regression-proofed.** Every state where the advice was caught wrong becomes a replay
  fixture; restructurings must reproduce the output exactly; behaviour changes are reviewed as
  differences.
- **Fresh eyes.** A reviewer that hasn't seen the reasoning (`advisor-reviewer`) checks every
  change to how advice is decided or valued, and checks the fixes to its findings.

## Rules for changing the advice

1. **One measure.** Every value of money, planets, jokers or cards goes through
   `advise/value.rs` (`Gain` → `LongRun::value`, `LongRun::planet`, `Spending`; in Best play's
   round also `Ahead`, what it does in this ante's blinds still ahead). A new kind
   of gain is a new field in `Gain`, not a new formula somewhere else.
2. **Search, don't pick.** A new kind of decision generates all its candidates and lets
   simulation narrow them down. Where they are more than the race can take, they come from a
   generator that covers every card by the game's own rules (a superset of a defined class,
   checked against every candidate on small cases); any cut beyond that is a budget named in
   the register and labelled in the output, never a cut by the cards' order (D10).
3. **The simulated player shares the goal.** Anything worth having beyond winning goes into
   `RoundGoals` and `sim::Outcome`, so the advice and the simulated player both see it. When
   the advice misses a line, first ask whether the simulated player would ever play it.
4. **Groups the game defines, not cards.** When something should apply to a card, ask what
   the card is an example of and where the game defines that group (cite the Lua file and
   function), e.g. "cards that pay at the end of the round" (`card.lua`
   `get_end_of_round_effect`: Blue Seal, Gold card).
5. **Card-specific code only as game facts, only in the engine and `data/`.** A joker's own
   effect belongs in the engine (scoring) or `data/`. Moves tried, the simulated player and
   valuation stay general: no branches on a joker, card or suit name there. Existing ones are
   on the retire list below.
6. **Noise is handled by simulation, not by side numbers.** Compare on the same draws,
   simulate more where options are close, report ties.
7. **Every hand-set number is in the register below,** with what it stands for, and labelled
   in the output as a heuristic. Replacing one with a measurement is the best kind of change.
8. **Prove and review** (`CLAUDE.md` workflow): fixture first; tests and replay exit 0;
   snapshots identical for a restructuring, differences explained for a behaviour change; the
   picks a change moves on the owner's saved states judged by the oracle (D12); the slow checks
   where they apply; `advisor-reviewer` on the change and on the fixes.

## Assumption register

Hand-set values, where they live, what they stand for, and how each could be measured
instead (most from `~/.local/share/balatro-advisor/calibration.jsonl`, which logs predicted
vs actual blind results and every shop seen).

| Value | Where | Stands for | Could be measured by |
|---|---|---|---|
| Typical find ×1.25; empty slots ×1.5 / +60 Chips / +15 Mult by shop weights | `value.rs` `stand_in`, `fill_long` | the jokers you'll find by Ante 8 | final boards of won runs (calibration log) |
| A slot held for good (an eternal joker on offer, not a Negative): the k-th weakest joker of a strong Ante 8 board, ×1.0, 1.3, 1.8, 2.2 and 2.7 a typical find (k your eternals that take a slot and last to Ante 8 with it, past a 5-slot row's, a Negative's own slot not among them), in full to Ante 3 (5.5 antes left), then by the antes left over 5.5; the eternal keeps r / max(r, W) of its sellable twin's By Ante 8 | `value.rs` `ANTE8_SLOTS`, `ETERNAL_FULL_ANTES`, `LongRun::slot_held` | what a slot an eternal holds would hold by Ante 8 in a run that could have sold it | measured 2026-12-11 on the owner's late shops (13 runs, each sellable joker's 1 / By Ante 8 by its own sale option, gap 27; 1.3 from the boards with at most one eternal, 2.7 from 2 boards); bot benchmark runs with and without it (the antes-left scale is unmeasured) |
| The finds by Ante 8 bought with the run's money at a typical find's price (`find_price`: the pool's prices by rarity, ~$5), on one walk ante by ante in the cash-out's order (`cash_out`, as `cashed_out`): from the money held up to the interest line with the one-off money below it (a price, a sale, a money card's, the sell-later floor's rent and earnings, Best play's money: `split_once`; a debt paid back first; what's above it is the spare money the levels and events take every ante), each round the jokers' money less rent (`Projected::flow`), then this ante's blind's reward, the interest on what's left and what a round pays your board without its money jokers (`round_base`); at each ante's end the finds it pays for, bought then, then the planets that money buys from what's left (`levels_per_ante` without the money above the line, at $18 a level: $9 an ante on a board with no money jokers or rent; it reads the money every ante net of rent, so rent costs the planets first and, once they're at none, the interest and the finds), the finds in this order: the typical find an option is compared with in its slot (the ×1.00 benchmark, none for an option bought now), the empty slots' stand-ins, the typical finds the projection puts in place of jokers it lets go; what's left at the end pays for a part of the next (its ×Mult, Chips or Mult scaled), the rest of the slots left empty, and what it still leaves buys planets (the row "What the money's walk leaves"). The jokers' money is counted past 2 standard errors (`money_difference`), so on a board whose rent already takes its planets to none a joker's $1 a round crossing that line moves about 3 × the antes left ÷ $5 finds (3.9 at Ante 2); above that, a dollar of flow (the jokers', a deck's) moves planets ($18 a level) before finds. Whole finds are bought at an ante's end, so rarely a little more money leaves less interest and a little less by Ante 8. The jokers' money above the line goes on the levels and events every ante; the walk keeps its money at the line each ante, what passes it counted as spare (`Walk::spare`), so it's spent once. Not counted: an economy voucher's money every ante (`Gain::held`, given as money held: it would start the walk richer once, not every ante; gap 16), the rerolls that find them, a find's rental sticker (taken as a non-rental: a player passes on a rental's rent when money is short) | `value.rs` `walk`, `round_base`, `fill_slots` | the jokers a run's money buys by Ante 8 (gap 16) | the bot's final boards and money by ante |
| The jokers as you'd arrange them: the order worth most in a round on 64 fixed deals of a fresh round (`ORDER_DEALS`), each deal's play the best in the order the search starts from, scored at the round's first hand and its last (that hand's type played before in the round, no discard left: Card Sharp's, Acrobat's and Mystic Summit's moment, none of which pays on a round's first hand) and at the rolls' floor and ceiling, the four averaged (Misprint at its middle, a chance half the time: the same for every order; the ceiling scored only where the floor's pass asked for a roll, a pass that asked none being its own ceiling: `FloorAsked`, since 2026-12-05, the same values, scored once where a pass asks no roll: not where the play asks one, Misprint, a Lucky card scoring, Bloodstone, Business Card, Space Joker), times the hands the blind's start gives that order (a Blueprint copying Burglar's 3; the discards it takes and money at the round's end not counted); the round as this run starts one, for the boards projected to Ante 8 too (their hands and hand size not read); every order of the jokers whose place can change a score (`place_matters`: not order-free, beside a copy joker, or acted on by another as it scores, Baseball Card's Uncommons) while they're at most 6 (`ORDER_FULL`, 720 orders), else the best swap of two until none is worth more, climbed from the order started from and from those jokers reversed, the better kept; the order started from those jokers sorted by what they are (`joker_order_key`: all but their place in the save), the others after them, equal values to the order with fewer ×Mult jokers left of the rest (`engine::TIMES_MULT`, or a Polychrome edition: never worse there; the start has none), then the first tried, so nothing is read from the order they're listed in and the same jokers listed any way are one board; a joker whose place does what the engine doesn't model and its right neighbour held where they sit (`engine::PLACE_UNMODELLED`: Ceremonial Dagger), the others then searched in the slots they sit in; every board valued on the order found, the order advice searched again from the order as they sit on each deal's play chosen in it (equal orders keep your row but for the same ×Mult tie-break) and keeping the order below a 0.5% gain (`ORDER_GAIN`), but where the hands' gain is below it and the order found rests a copy joker at least 0.5% better, naming that order by its gain as the jokers rest (`OrderAdvice::as_they_rest`, gap 37) | `advise.rs` `order_search`, `place_matters`, `Ctx::placed`, `Ctx::arranged`, `arranged_as_valued` (`whatif`); `engine::PLACE_UNMODELLED`, `engine::acts_on_joker` | the order a player drags the jokers into (gap 26) | 2026-11-02, against 200 deals (the order advice's before) on the 5,513 boards searched in 10 sampled shop and pack states (1,025 of them rearranged): another order on 3, at most 0.97% below 200's pick and none on average; 32 deals: another order on 10, 7 of them more than 1% below (at most 5.5%); the same at the floor's rolls with no hands counted, and with seeded rolls a deal (the floor and ceiling averaged since, not compared). 2026-11-30, on the owner's distinct boards outside a blind in 5 listings each (as saved, reversed, 3 shuffles): before, 710 of 728 arranged differently by listing, 17 valued 25-150% apart (Baseball Card's Uncommons, run LK1JWUX3), 1 20% (a Dagger board), 3 at most 0.02%, the rest the same score on another board; after (on the code before the review's last fixes; the unit test `the_order_search_arranges_the_same_jokers_alike_however_theyre_listed` holds it since), one board in every listing on all of 857 but the 48 holding a Dagger (measured before the two-start climb, the last-hand moment and the ×Mult tie-break; not rerun since). Each deal's play chosen again in the order found and searched once more moved no order on 735 boards (the Dagger boards then searched in other slots than now) and doubled the search's time (not kept). The figures above were measured scoring each deal at the round's first hand alone (the last hand added 2026-12-01; the change's timing in its commit). 2026-12-05 (cloud, on 564b2ef, the owner's 829 distinct boards outside a blind with two or more jokers whose place matters, of 3,949 states): the two-start climb found every order's best on all 8 boards past 6 (one run's, 3L1TV9BZ a3-a5, one board growing: 7 such jokers, none more); the first and last hands' equal weight against every hand of the round (the first and last at 1/hands each, the hands between at the round's middle, a hand type played before) picks another order on 1 board (P6TPNC3T a8-r21, where the equal weight's order, the one kept, scores 6.4% below the every-hand order on the every-hand measure), the first hand alone on 26 (worst 24% below) and the last at 1/hands on 11: kept. Not measured: plays chosen in each order tried; what the hands before the last grow or wear down (Ride the Bus, Ice Cream) on the last |
| A hand's own joker order: the order valued, and that order with one copy joker (Blueprint, Brainstorm) moved to copy each other joker that isn't debuffed (Blueprint set just left of it, the joker moved to the front for Brainstorm), one copy at a time; the order that scores the hand most kept (on the floor pass, and where a joker rolls a chance the floor and ceiling averaged; on what the player sees before pressing Play: a face-down card doing nothing, under The Hook the hand without its discard, then kept only where the hand with it floors no lower than the row; the simulated round sets it before The Hook's discard, makes the discard with the jokers so set and scores what it leaves on it, `joker_order_before_press`) only with no lower floor, no less money and the jokers' own changes as on the row; none under Amber Acorn (face down); Best play shows it past a 0.5% gain over your row as it sits on the same measure (`ORDER_GAIN`), or where only it reaches the chips still needed, never one that doesn't surely reach chips still needed your row surely reaches, as it sits or with its copy moves (every roll failing, and under The Hook whichever cards it takes, `Outcome::sure`, each pair's cards arranged again, not yet on the one order the player holds: the queue's "The Hook: one card order for every pair it could take"; a Misprint's ceiling doesn't buy away a sure win; the order the advice values is the analysis's row, so `copy_order`'s floor rule, against that row, doesn't guard yours), and named where only your row's copy moves make the win sure | `engine/score.rs` `copy_arrangements`, `jokers_arranged`; `advise/play.rs` `arranged` | a player moving a copy joker beside what scores most for each hand (on the owner's two copy runs the row with these moves reached the best order over every permutation on 91 of 95 in-blind states, the 4 short not the order valued; measured before the floor rule); other jokers' order chosen per hand never beat the round's best one order (0 of 359 states) | two copies' targets searched together, and each copy's moment besides the hand (gap 37's "What's left"), on boards that hold two copies; the chance's measure by its odds (floor and ceiling averaged weighs a Lucky card's 1 in 5 as a half, where the floor doesn't fall); the order with a face-down card chosen over what it could be, with what you know of it, as the cards' order below (gap 25 (h): under The Mark a face card, which Photograph or Hanging Chad and a copy of them read, now taken as doing nothing) |
| Money worth 30·(1 − e^(−m/30)), for one-off money above the interest line (`spent_above`; below it, money is on the money's walk at its face value) | `value.rs` `spendable` | money buys less the more you have | what money turned into in logged shops |
| A one-off amount's interest (a price, a sale): below the interest line, along the money's walk (each ante's cash-out reads the money with it, so it costs or earns interest until the walk's money is back at the line); above it none | `value.rs` `split_once`, `walk` | dropping below an interest step costs it until you've saved back up | none |
| What the money's walk leaves at the end (at most the interest line: past it each ante is spare money), against what it leaves on your board as it is (`left_base`, read on your board): more buys planets for your main hand at $12 a level (`LEVEL_ONCE`), less costs them (down to level 1; a debt at the end counts as $0 on both sides, costing only through the planets and finds it left unbought, `short`, so a smaller debt buys nothing, and on a board in debt on both walks a price, a sale or Best play's money moves only the finds and planets the walk leaves unbought: gap 16); what one-off money below the line, the finds a board buys and a To the Moon it puts on or lets go move past the line on the way (`Walk::spare`, against the walk with your board's finds, sales and interest rate on this board's money every ante, so a find costs its price whether or not the walk passes the line, and To the Moon's interest past it is spare money every ante it pays; since 2026-12-03) counts at $20 a level (`LEVEL_ABOVE_LINE`), as spare money buys them; the two together at most the room `levels_per_ante`'s cap (2 an ante) leaves on your board; what a To the Moon's rate adds to the walk (left and spare) buys levels only (a joker's money every ante also buys events: not modelled, gap 17), less the part `past_of` counts past the cap at your money now (left to `Spending`), and grows no Constellation (one-off money spent on planets grows it, `spend_once`); planets only (not modelled: events bought with it, gap 17). One reference for every board, so the leftover lifts no board's levels by itself (taken as itself, every board ending at the line got ~2 main-hand levels, which halved what a main-hand planet is worth, and the cap's room filled whatever a board's income left: Cloud 9's income worth nothing) | `value.rs` `fill_split`, `LongRun::left_base`, `LEVEL_ONCE` | money a board saves more or less than yours buys or costs planets before the run ends | the bot's money and main-hand levels by ante |
| The economy vouchers' money held: halfway between now and saving one ante's income (`ante_money`) | `advise.rs` `held_later` | Seed Money's and Money Tree's caps pay only once you hold more | none |
| Planet levels from money held: 0.5 an ante + (money − interest line)/20, at most 2 an ante; $18 an ante below the line | `value.rs` `levels_for` | planets bought with spare money | logged planet buys per ante |
| Spare money (held above the interest line, each ante) and one-off money are one budget: on a board with a joker that grows from shop events, it's split levels first (up to what `levels_per_ante` can use) or events first (up to what the shops hold), the rest on the other, whichever the projection scores higher by more than 1% (else levels first: `spare_to_events`, decided once per set of such jokers, on your projected board with that option, slots filled), each dollar once; one-off money above the line takes the same route (a price takes back events, then levels; Constellation follows the planets bought); levels $20 an ante held (`levels_per_ante`) or $12 once (`LEVEL_ONCE`), added to the level already there (`add_levels`, a fraction included); $4 any planet (the same planets both level and grow Constellation) | `value.rs` `fill_long`, `spare_to_events`, `spend_once`, `add_levels`, `event_price` | what spare money buys | logged shops |
| Rent $9 an ante | `value.rs` `RENT_PER_ANTE`, `RENT_PER_ROUND` (the money's walk, each round's end) | $3 a round × 3 (card.lua `Card:calculate_rental`, at each round's end) | exact |
| Selling a joker now (the shop's sell option): its rounds without it (the contribution pass), its sale now, the run with it let go its better way (`sold_now`: replaced or sold outright; one that doesn't last gone by then anyway); where the projection lets it go anyway, the one round it would be held for until the next shop, which decides again (`round_flow`: its rent, less its money on that round and what it pays besides, Rocket's raises, Egg's sell value, To the Moon's interest, a round's as `floor_for` counts its rounds; `floor_for` holds a joker bought about an ante), not the rounds until the projection's let-go (so the rent a perishable pays until it runs out, or a perished one until it's sold, is that one round); a joker that runs out leaves its slot to the stand-ins (a find assumed then), one sold outright leaves it empty (being replaced is the find); leaving wins a tie with a sale (D8: leaving keeps the joker); since 2026-11-13 a sale is told from leaving on the simulated rounds and shops both rest on (`clearly_better`, the "Shop ranking" entry), with the 3% margin for what no round shows, as every option (what a sale gains is money and a slot, what it gives up the joker's worth later as the long run projects it, neither shown by a round). The projection's own keep-or-let-go (`LongRun::build`, `Fate`) decides jointly in one ordered greedy pass against the fates already set (with `round` set before each pass so jokers changing hand size, hands or discards count their Blue Seal planets), letting a joker go (replaced in its best slot, or sold outright, whichever leaves more) only where that is clearly more than keeping it on the 48 paired rounds (`compare::clearly_better_ratio`), committing the highest relative gain first (canonical joker facts break exact ties) until none is clearly better, kept otherwise (`joker_worth` clamps a kept joker's loss at ≤ 0); what a joker it lets go nets is money once, its sale, and a typical find where one replaces it, bought on the money's walk (`walk`, at `find_price`: the shop pool's prices, each joker by its rarity's odds, 70/25/5, over that rarity's count; every joker the game has when the pool isn't known); on every board the projection's sales and the option's money are one sum on that walk (`split_once`; the sale against leaving told exactly); for a joker let go anyway, the sale isn't counted again in what money past the cap buys (`Spending`) | `value.rs` `sold_now`, `round_flow`; `advise.rs` `analyze`, `rank_options` | holding it one shop more | a standalone sale against holding it, played on (`tests/shop_playon.rs` plays a sale, `sell:`, and charges rent since 2026-11-28; not run on a standalone sale yet) |
| A joker's money: the money a round won pays on the board the projection holds (the jokers kept, one replaced by its typical find, a joker bought, a `Gain`'s round) against your board, and your board against it without the jokers the engine pays money for (`engine::PAYS_MONEY`; so a copy counts once, with the joker it copies), each the mean difference on the rounds both boards win (`sim::RoundResult::cash`: scoring, discards, the round's end with every joker's `calculate_dollar_bonus`, a hand left at `money_per_hand`, a discard at `money_per_discard`) of 32 of each of this ante's three plain blinds (`MONEY_ROUNDS`, `advise::plain_rounds_of`: the rounds `value::Growths` plays, by the simulated player without the round's goals, round targets drawn each round), the same deals for both; counted past $0.5 an ante (`MONEY_NOISE`, the deck path's threshold too) and 2 standard errors of that mean (`MONEY_CLEAR`), 3 rounds an ante, as money held every ante; plus what the jokers pay besides a round's play: Rocket's raises, the mean over the rounds ahead of those paid by then ((antes − 1)/2 + 1/3: the plain blinds measured have no boss; a boss round won pays its own raise in the engine), Egg's sell value a round as money, To the Moon's interest not as income but, as the game pays it, a change to the interest rate the long run's walk pays on the money it holds each round (`Projected::rate`: one bought +1, one of yours the projection doesn't keep as itself −1; `LongRun::walk`, `cash_out`; since 2026-12-03, so it counts once and pays little at $4 until the walk saves), what it pays past the interest line as spare money (the row "What the money's walk leaves") and past the levels' cap in `past_of` at your money now, as the money's walk carries it; a round's own measures (a rental held a round, the hold-and-sell floor, whatif's round) at your money now (`payout_besides`). A deck change's money (a tarot's, a pack card's) is the same measure on the same blinds, its rounds dealt card by card against yours dealt the same way (each round your deck in one order, the changed deck's cards where yours were, an added card at a drawn place: `value::dealt_order`, `RoundStart::ordered`) dealt from the changed deck against yours on the board the projection holds, a change with several decks (a random effect's outcomes, what a face-down card could be) each round from one of them by their chances (`value::deck_dealt`) and measured once, the jokers that read the deck counting its cards (`Board::count_deck`: Cloud 9's 9s), as money held every ante (`deck_income`, `money_board_on`; since 2026-12-02, gap 5); the target race measures each change's own when it has at most 4, else one per effect over all its sets to cut them (register "A consumable's targets"). Not modelled: Matador (pays on a boss's rule; the plain blinds have none), Gift Card (others' sell values), Credit Card, 9s added later for Cloud 9 and planets used later for Satellite, interest on the money a joker brings; the empty slots' stand-ins earn none. What a round you play brings before the shop after it (the money's walk, skip-or-play's play side, the economy vouchers' ante) is your board's round money as it is (its mean on the rounds won, and the sell value a round adds), with the blind's reward and the interest on what the rent leaves (none on a deck that pays none, Green Deck: `RunState::interest`) (`cashed_out`; three blinds of it, `ante_money`); in the money's walk, that of the board the option leaves: each joker of yours it sells less what it adds to a round on your board as it is (with it against without it, on the same rounds), a joker it buys, in a free slot or in place of one of yours, the board it leaves against yours as one difference, Ankh's and Hex's row each joker's at its chance of going, the sell value a round each adds included, never below $0 a round (`cash_out`: the game pays a plain blind no less; since 2026-11-30); the joker it buys or picks as the card on offer has it (its edition, To Do List's hand, a pack's card as the save holds it: `Joker::from_pack`; To Do List's hand held for every round, though the game draws another at each round's end, card.lua `calculate_joker`: not modelled), To the Moon as the game has it, a change to the interest rate the walk pays on the money it holds each round (`BoardChange::interest`, `Start::interest`, `cash_out`'s `rate`: sold −1, bought +1, Ankh's and Hex's row at its chance of going), a voucher's hands, discards or hand size by what they add to a round on your board (`more_round_money`; since 2026-12-01) | `value.rs` `income`, `money_board`, `money_board_on`, `deck_income`, `money_difference` (whatif's too), `added_money`, `owned_round_money`, `added_round_money`, `left_round_money`, `money_between`, `payout_besides`, `round_money_now`, `cashed_out`, `ante_money`, `MONEY_ROUNDS`, `MONEY_NOISE`, `MONEY_CLEAR`; `advise.rs` `plain_round_cash`; engine `Joker::round_end_dollars`, `payout_after_bosses`, `sell_value_a_round`, `interest_added`, `PAYS_MONEY` | money as the round pays it, at this ante's rate | noise: the same measure on more rounds; the rounds won only: a lost round's money with Mr. Bones' save |
| 48 rounds per projected board | `value.rs` `long_score` | projection noise | compare against more rounds |
| Growth by Ante 8: a reroll an ante done anyway; a pack skipped only when the budget buys it (skipping gives up what the pack holds, so it costs a pack: $4), at most the 6 packs an ante's shops hold (2 a shop, game.lua); rerolls at the game's price (+$1 for each before it in a shop; one-off money buys them at the first price), at most 5 bought an ante; packs from skip tags are counted in skip-or-play; every joker that grows from an event grows; what no round or event changes by a per-joker table (Popcorn, Hologram, Constellation, Madness, Campfire). The dig list's growth label (and next-ante reach) counts only the reroll done anyway; what spare money buys is By Ante 8's | `value.rs` `fill_long`, `events_per_ante`, `PACKS_PER_ANTE`; `advise.rs` `grow_antes`, `grow_one_ante` | how growing jokers grow | logged runs |
| Growth in rounds (the jokers a round changes) measured on 16 runs of rounds (`GROWTH_CHAINS`), 3 an ante to Ante 8, at this ante's plain blind sizes in turn (×1, ×1.5, ×2 the base: no boss's rule or size), from your board as it is, by the plain player (it plays to win, not to grow them), then yours again (growth and whether they last) by the player playing to the round's goals as Best play's are made (a second pass since 2026-10-17, on the same deals: `LongRun::round_goals`, a dollar without what money held buys; their worths from a projection that keeps them however they project, linear without the floor at losing them, used up as their numbers at none; one pass, not iterated to a fixed point); a shop joker's by the plain player (the same joker owned and in the shop can project apart); the second pass costs 0.07-1.7 s an analysis with such jokers (2026-10-17, most at late antes); a joker used up in at least half the runs is gone; a difference now carried whole (resets not priced); a lost round doesn't end a run, a save is spent in it (the Mr. Bones that saved is gone for the rounds after) | `value.rs` `Growths`, `GROWTH_CHAINS`, `LongRun::played_for`; `advise.rs` `growths_for`, `played_for`, `growth_rounds`; `sim.rs` `grown_over`, `JokerGrowth::numbers` | how the run's rounds grow them | more runs; the save's own counters (`unused_discards`, rounds played) against the runs' |
| Madness horizon 1 ante | `value.rs` `long_of` | it eats your jokers | — |
| Spending: level cap reached at the interest line + $30; packs $4 (`PACK_PRICE`), 2 a shop, each further one ×0.8; typical pack by shop weights (game.lua 4/4/1.2/0.6/4), Standard counted as 0 (the shop values a Standard pack on offer since 2026-11-22: here it still buys nothing); the rerolls' walk from the row each option leaves (since 2026-12-10, gap 17), your jokers to swap each at a copy of it bought in its own place over your board with it sold for a typical find (`LongRun::swap_ratios`, the unit a joker bought there is read in, so an even swap reads 1; the copy grown as `l0` grows yours (until 2026-12-13 as a pool joker, which held a growing joker of yours flat: the independent review) but kept, where `l0` may let yours go, and with no floor: heuristic, a workaround until `l0` is right, the queue's "Your board's baseline on a full row"; until 2026-12-12 your board's `l0` over that, which on a full row holds the benchmark stand-in past the slots: where the long run sees the row full, and on a row full now with jokers that run out before Ante 8, whose slots then read free from the walk's first shop, heuristic), a joker an option puts on at its By Ante 8 (its unit theirs; until 2026-12-12 ×that of the one it takes off again), in a free slot at its By Ante 8 over your board; a find goes in a free slot or in place of one the walk may sell, none where there's neither (until 2026-12-12 at least one) | `value.rs` `Spending`, `option_factor`, `open_slots`, `LongRun::swap_ratios`; `advise.rs` `swap_yours` | money past the cap buys rerolls and packs | logged packs opened and picks; a free slot's joker against a typical find in that slot |
| Money a board's jokers pay every ante past the cap (less rent, with the interest a To the Moon put on or let go changes, `Projected::rate`, since 2026-12-03; on top of the money you hold now, the same every ante): what it buys through `Spending` against your board's; packs bought from the money held past the cap and the board's whole flow, the rerolls' walk paid the difference before each shop (a third of an ante's), in $1 steps an ante; counted in a shop or an open pack where some board the long run projects (yours without a joker you could sell, during keep-or-let-go or as it keeps or lets them go; with a joker on offer, with a voucher's round) differs from yours there by $0.50 an ante or more (in whole dollars, as `Spending::factor_with` rounds: `past_reached`), on a second long run built once `Spending` is valued (`past_moves`: the options it values again; every option where it keeps or lets go your jokers differently) | `value.rs` `LongRun::past_cap`, `past_of`, `past_reached`, `Spending::factor_with` | money joker income past the cap buys rerolls and packs, rent costs them | the owner's rich shops (2026-11-21: counted on 11 of 20, the first option moved on none) |
| The money's walk: 2000 walks, the policy chosen on half of them and valued on the other half (`WALKS`; since 2026-12-02, gap 39, a walk whose first shop is paid for up front, `Shops::prepaid`, the side that plays a blind, also tries leaving that shop as it comes, nothing bought, no reroll: from there the walk without it, `Shops::dropped`, the skip side's, with its own policy, kept where it's chosen, so playing walks at least as skipping does from the same money): first the bar a find must clear to be bought, what it adds for each dollar of its price as a share of what a shop's joker adds per dollar on average (each rarity at the shop's odds, `RARITY_ODDS`; each joker on its own on the board the walk starts from, where its first buy would put it: a free slot, else in place of the joker of yours whose loss costs least, counted only where it costs, since 2026-12-06), none, as much or twice (`BUY_BARS`), each tried at the fewest rerolls; then the most rerolls a shop after a blind under that bar (up to 8, `WALK_REROLLS`), then the shop you're in's own under both (since 2026-11-27: with one cap for every shop, an option that stays in the shop read low against one that leaves it, which keeps the whole cap for later; a reroll's own reroll counts in the shop you're in only, so its shops after a blind may reroll none, where the one cap held them to one at least and chose its bar there, against leaving's at none, which read a reroll high: P4NKP4S7 a3-r7 0.722 against leaving's 0.679, now 0.621, the shop judge putting leaving +0.059 ± 0.032 above it), not the bar and a cap together nor the two caps, and with a boss reroll in hand the policy chosen once more keeping its $10 (`BOSS_REROLL_COST`: no buy or reroll below it but the reroll the option makes, each buy judged with the reroll used; the boss rerolled at the walk's end wherever the money left pays it, either way: gap 13 (a)) (a budget; since 2026-11-16, gap 39: buying whatever adds anything let a shop more lower the walk, the weak find there leaving too little for a better one later); a find in a free slot or, the slots full, in place of the joker of yours (not Eternal or Negative, the one the option buys among them) or the one found before whose loss costs least, whichever leaves more; the jokers kept, and the board an option leaves, as score gains added (each joker's multiplier less 1; one of yours replaced loses 1 − 1/its multiplier; on a full row a pool joker, simulated in place of one of yours, is given back that joker's share of your board's scores (1 − 1/its multiplier), so a joker of yours is taken off once: `Kept::given_back`, `Start::replaced`, since 2026-12-05), read off your board's scores in that round as a lognormal with the spread of its p10 and p90 (at least 0.05 in log terms), placed along the scores at its simulated chance (at none or a sure pass no nearer the target than half a round in its count and its median allow, `Scores`); each joker's and each option's multiplier the one its own simulated chance gives there, under 3 wins its mean against yours but no more than 3 wins' (`Scores::ratio_for`); never under the best one's own simulated gain; By Ante 8, reach and next-ante strength values the best, each further buy ×0.6, a joker of yours replaced losing its share of the board's value, 1 − 1/x (since 2026-12-06; before, x − 1: the queue's gap 17 card's (f)), and a pool joker simulated in its place given that share back; each round's money that of the board the walk holds (the option's, less a joker of yours sold for a find: register "A joker's money") | `value.rs` `money_value_with`, `money_walks`, `Kept`, `Scores`, `Start`, `Owned`; the board an option leaves `advise.rs` `BoardChange` | what money buys in the shops ahead; joker gains don't add up as chances | **measured** against the same money played on (`shop_playon.rs` `money_finds`, the judge's leaving with up to 8 rerolls a shop, "spend8", on the 25 shops in `tests/fixtures/private/money_finds_states.txt`; the judge buys whatever adds anything, against the walk's bar): 2026-11-30 (on 3730971 with the change), each round's money that of the board the walk holds, this boss 0.022 low (0.041), the next ante's boss 0.028 high (0.062), against 0.033 high (0.068) on 3730971: the move on two full rows whose walk sells a joker of yours for a find (I6XKKH65 a4-r8 at $10, 0.453 → 0.316 against the judge's 0.266 ± 0.052; S1XKN84L a3-r6, 0.527 → 0.516); 2026-11-29 (on 57af726, not kept), the gains combined as the game's score is by each joker's own scoring steps, the next ante's boss 0.082 high (mean absolute error 0.091), on the 13 shops without a rental 0.072 high (0.072) against adding's 0.006 high (0.045): why is not proven, jokers acting on different hands (one board) or the jokers with no scoring step multiplied (gap 17); 2026-11-28 (on 9f79bd1 with the change), with each round paying what a round won pays on the board the judge holds then, as the advice measures it (the walk too, since 2026-11-15) and each rental's $3 rent off at each round's end, as the walk and the game take it (card.lua `Card:calculate_rental`), this boss 0.022 low (mean absolute error 0.041), the next ante's boss 0.033 high (0.068), all of the move on the 12 shops holding a rental (there 0.006 low (0.025) and 0.063 high (0.093), against 0.030 low and 0.129 low with no rent; the best of the judge's three policies shop by shop 0.020 high there, so much of it is spend8 spending what rent then takes, gap 17; the 13 without unchanged, 0.037 low and 0.006 high); with no rent in the judge (5295323), this boss 0.032 low (0.045), the next ante's boss 0.060 low (0.095); with the judge's $1 a round of a hand's money (on 9358b88, two commits before; the advice's lift the same on all 25), 0.028 low (0.048) and 0.011 low (0.085): the judge's next-ante chance up on all 25 (median +0.037, at most +0.271), this boss's moved on 4 (up on 2). 2026-10-27, both sides paying $1 a round: 0.018 high (0.023) and 0.021 high (0.046), against the old sum's 0.036 high (0.044) and 0.062 low (0.128); the gains multiplied stack small finds on a hopeless board into a near-sure pass (gap 17) |
| A money card held (The Hermit, Temperance) goes to the first shop ahead whose worth is within $0.50 of the most, when that's $1 more than used now; its worth there is what it pays there (its mean over the walks the value is read on, before that shop's buys, the card unused) as money now, less what its pay now would have grown to by then through the same cash-outs and buys (its interest; a later pay counted as money now, its wait uncharged: what money now would buy in the shops before it isn't taken off, which reads holding high), plus its pay now; its slot a fewer for your Blue Seal cards' planets in the rounds before it (`Gain::slot_rounds`) | `advise.rs` `hold_plan`, `hold_at`; `value.rs` `money_card_pays`, `HeldMoney` | when a money card pays most | the owner's history (when they used theirs); bot runs that hold one |
| A dollar in Best play: what +$10 does, taken as linear | `play.rs` `dollar_gain` | money won this round | — |
| Comparison: at most 1,600 rounds an option, "clearly worse" at 95% (paired; where a round can be lost outright, as in Best play, with one round in its favour worth the largest round value counted as if it had happened: what a parting round not yet seen could make up, about 3 × the largest round value / n with no spread, the rule of three as for a tie; a graded measure, a deck's score ratio, as it is), "equal" within 1% of the leader's value | `compare.rs` `MAX`, `EQUAL` | when a difference is real enough to act on | the cap measured 2026-11-14 (gap 1): Best play's rounds past 512 are 10% of its race's rounds on the owner's states; stopping its near-ties sooner saved 6% of the rounds, and the picks that moved leaned worse (not shown by 2 standard errors) |
| The live page's time limit: a blind's quick pass answers by 30 s with what it has (the owner's call, 2026-11-23); a shop's or pack's full pass and a blind's full pass run on (the first ranking, the quick pass's Best play already on screen); botrun's process limit with `--deadline S` S + 120 s, at least 300 s; a race with a deadline over a simulated round (Best play's) samples each option's batch in at least 8 pieces, so it can stop between them, its first batch at its first piece; the others (which joker to sell, which cards a tarot goes on) stop only between whole batches and drop one cut part way | `ui.rs` `DEFAULT_DEADLINE_S`; `botrun.py` `DEADLINE_MARGIN_S`; `compare.rs` `race_with` | the owner's wait against the advice's strength (97% of the quick passes in a blind logged 2026-10-09..11-13 within 30 s); the margin: the steps that can't stop yet (a shop's pool screen, a held tarot's value in a blind); the pieces: how far past it a race runs | the history check at the limit (`BAV_DEADLINE`: the picks it moves, judged, and the time saved); `timings.jsonl`'s "time limit" passes |
| The bot's work budgets (D22 as amended 2026-12-07): `small` 57,000 and `large` 570,000 simulated decisions, an analysis answering at its budget as at a deadline (`analyze --budget`, botrun's `--budget`; botrun's process limit at a budget 1200 s, `BUDGET_TIMEOUT_S`); a race at a budget stops only between batches, its last one cut to the budget left by what a round cost it so far, each round counting one besides its decisions; the pieces of one fan-out each get an equal share of what's left | `progress.rs` `BUDGETS`; `compare.rs` `race_with`; `botrun.py` `BUDGET_COUNTS`, `BUDGET_TIMEOUT_S` | what about 3 s and the page's 30 s hold, pooled, so a run at a budget replays on any load: sized 2026-12-07 on the main PC (no other heavy job) on 56 states with no limit at 100 simulations (24 shops, 10 packs, 10 blind selects of the bot's bench-gold-8faf446 batch, 12 of the owner's hands, quick), 19,000 decisions a second over their time in all, a state's own 4,400-70,000; at `small` on the same states the median shop 3.3 s (13.8 s with no limit), blind select 1.4 s (20.6 s), hand 2.4 s (2.4 s; 45 s in all against 94 s), pack 13.6 s (16.9 s: 6 of 10 packs hold no first ranking to answer with, as at a deadline); the slowest 47 s (a shop's pool screen) and 56 s (a pack). Over the benchmark's seeds `small` plays worse than no limit (9578dc9 at `small`, 2026-12-07, against 8faf446: mean ante 4.24 against 4.96, past Ante 5 1 run against 11; no blind select at `small` reached skip-or-play, 0 of 204, so 0 skips against 58; 29 packs opened against 219). Where the seeds part: 11 of 25 inside the Ante 1 Small Blind's hands (their first shop's money differs; the unlimited 0e95d7f and 8faf446 batches differ there on 3), so Best play answering with its best so far cuts as well as a shop's first ranking and a blind select's answer so far; the rest at a pack (10) or a skip (4). The code differs too, by 9dc8b09 and ad3602e (61ffd9d and 06866f4 change only skip-or-play, which `small` never reaches): how much of the gap is the budget isn't measured. So the benchmark's reruns stay without a limit; `large` not run (the queue's parked card) | whether a budget plays as well as no limit over the benchmark's seeds (the queue's card) |
| Best play's search budget: first batch 16 rounds (batches double); at most 48 undecided moves after 16 and 32 rounds, 24 after 64, 12 after 128, 8 after that, and with many moves at least half of them for each doubling instead (`compare::halving`: an 8-card hand's 436 moves, 218 after 16 rounds, 109 after 32, 55 after 64; since 2026-10-11, before a first batch of 32 rounds cut to 48: below), kept by how little the rounds show them worse than the leader (Noise stage; until 2026-10-05 by value, which on few rounds kept a steady money edge over a move a rare lost round would separate), on exact ties by value, then how close lost rounds came to the target (a first cut at 16 rounds, to a few moves by value, ranked moves on money before a rare lost round could show: the safest discards fell out; the cut at 16 rounds now keeps half, by the bound that counts the unseen round) | `advise.rs` `SEARCH_FIRST`, `SEARCH_BUDGET`; the halving factor 2 (`compare::halving`) | cost vs. coverage (2026-10-11: the rounds raced on 101 of the owner's states +13%, Antes 4–6 +20–31%, mostly near-hopeless rounds that before stopped on a false "equal"; a round no move can win races to the cap, 2.2–3.1× the rounds on three fixtures made unwinnable, 1,710 moves with a Cryptid 54.7k → 117.8k) | `search_against_reference` (2026-10-03, seeds 42-44, the 6 fixtures in a blind; a pick passes when gap − 2·se ≤ 1%; 2026-10-11, 11 fixtures: every pick passes) and the history check: see known gap "search misses" |
| Best play on a hand of more than 12 cards (`ALL_MOVES_MAX`; every play and discard of 12 is ~3,200 moves): its structure's plays, each also topped up with up to the 5 least-worth cards outside it (plain first, then chips), the best 8 of each kind (hand, cards played) and then the best by score now with every roll failing, 256 in all (an 8-card hand has 218 plays), plus the structure's discards (D10); the first 64 cards, the first 10 Stone cards; with face-down cards, the structure (plays, kickers, discards) of 4 draws of them on seeds the race doesn't play (`BIG_HAND_DRAWS`) and every play holding one (while there are draws enough to rank everything listed, 16: `BIG_HAND_LIST_DRAWS`, up to 42 cards all face down), ranked by score now on every core over as many of 128 draws as 16 million scores allow (`BIG_HAND_RANK_DRAWS`, `BIG_HAND_RANK_SCORES`: 128 up to 28 cards all face down, 65 at 32, 21 at 40; the screen and its draws 0.3 s on 16 cards, 2.2 s on 32, on 16 threads; with 4 draws a suited hand's best blind plays were passed only by luck, gap 25 (c)) | `sim.rs` `ALL_MOVES_MAX`, `BIG_HAND_PLAYS`, `BIG_HAND_PER_KIND`, `BIG_HAND_DRAWS`, `BIG_HAND_RANK_DRAWS`, `BIG_HAND_RANK_SCORES`, `BIG_HAND_LIST_DRAWS`, `big_hand_moves` | cost vs. coverage (32 cards: tens of thousands of plays from the structure, 242,824 with every card face down) | a big-hand state against a reference with every play the structure gives |
| Face-down cards drawn: card by card in the rank sort's order, each kind of card tried once, at most 4,096 choices before a constraint is dropped (`HIDDEN_TRIES`: the boss's rule first, then their order among themselves, then their bounds), each card still to draw kept a card it could be, then each redrawn 16 times given the others (`HIDDEN_SWEEPS`; 4 left the highest of four chained cards a Q or better in 0.56 of draws, 16 and 32 in 0.66, 100 in 0.64: where it levels off, the even share itself not counted); a play holding one shown over 64 draws, and with no round to simulate Best play's pick the play best on average over them, a play keeping one held shown over them too (`SHOWN_DRAWS`; every play of the hand × 64 scores) | `sim.rs` `Hidden::draw`, `play.rs` | every set of cards that fits what the sorts and the boss show, close to equally likely (gap 25) | the draws' shares against an exact count of the sets that fit, on small hands |
| The simulated player with a face-down card in hand: decides on 4 draws of what it could be, the consumable most of them use first (then decided again); else, where not every draw has a sure win (a finish, or a best play that surely reaches the score) and they disagree, the action the policy's own estimates value most summed over the draws (`policy_estimates`, a heuristic), the action most of them make otherwise, the first draw's on a tie; it stops drawing once the draws so far agree and the rest can't outvote them (`UNSEEN_DRAWS`) | `sim.rs` `decide_unseen` | deciding over everything the card could be (gap 25 (a)) | 8 draws instead (2026-11-07): +0.4 points on average over 4 on the face-down boards, within noise, at 1.5 times the player's cost; the estimates against the vote (2026-11-07, 4,000 paired rounds): live-mid The House +6.9 ± 0.9 points, The Mark +3.0 ± 0.4, the boss boards 0 to +4.7, none worse, a full analysis 20–28% slower (a first version, valuing only where no draw had a win on the table and charging a dig the on-pace rules: The House +2.0, The Mark +3.2); since 2026-11-06 also every round simulated under The House, The Mark, The Wheel or The Fish, where the cards they turn down are dealt face down: on the bench's boards for them its gap to the oracle went from +3.3 to +6.5 points on average (The Mark with one hand +13.0 ± 2.1; gap 25); `tests/player.rs` live-mid boards against an oracle that can't see (2026-11-06): The House +5.5 ± 2.5 points below it, The Mark +4.5 ± 2.5 (not significant); each decision valued over 8 futures instead won back 5.3 ± 1.7 on The House and lost 1.5 ± 0.7 on The Mark, at 14 times a House screen's analysis: not kept (gap 25 (a)); each draw's estimate capped at the score needed (2026-11-09), in every draw or only in one whose hand holds a sure win: lost on the boss boards, not kept (gap 25 (a)) |
| A tie (two options within 1%) takes n shared rounds with 3 × the largest round value / n ≤ 1% of the leader's value (about 300 when a round is worth about the leader's value): a round where they part ways may be rare, and when none has turned up in n rounds it may still happen 3 in n (95%, the rule of three); and a round worth something seen (on rounds all worth nothing, a round you rarely win with none won yet, the round that would part them could be worth anything: since 2026-10-11) | `compare.rs` `paired` | the rule of three | — |
| Which hands carry your points (the main hand planets go to, joker growth, the style outlook): the hardest round of the ante, played from the start (a round in progress begins again, with the blind's own rules) | `advise.rs` `hand_mix`, `fresh_round`, `blind_from_start` | your hands in a typical round of that blind | — |
| Simulated player's policy: a dig plan (`aims`: a flush of a suit you hold 2+ of; a straight you hold all but 1 or 2 ranks of, with Four Fingers and Shortcut; a straight flush by the game's rule, a flush part and a straight part found apart (with Four Fingers each is 4 of the 5 cards played): for each suit you hold need − 2 or more of (Wild and Smeared counted) and each straight, the suit's copy of each rank, another only within the 5 − need cards a play may have off the suit, plus the suit's other cards while there's room; one card away, its fits are the deck's cards that make a straight flush with them (`hand::detect`), two away a card of each missing rank, as many of them of the suit as the flush part lacks (the likelier way when either can be); one more of a rank you hold 2+ of; a Full House from Two Pair; one more of a single card's rank beside a Pair (Two Pair) or Three of a Kind (a Full House), with one or two singles (`AIM_SINGLES`), those with the most cards of their rank left first) chased dig by dig (`chase`, worked out from the last dig back: a later dig is spent while the chase from there beats playing the hand the first dig leaves, the same at every dig), when the points the rest of the round is expected to score with the chase beat playing on (on the round's last hand, with a discard to dig with: the chance to reach the score still needed, each hand it can end with worth that score when it reaches it and nothing when it doesn't, `reached`, a plan's completions counted one by one; points again where neither playing now nor any plan reaches it on its estimate, as the estimates can't tell them apart there; a flush made is a plan there, one more of its suit, and a completion is scored at the better of the discards left and none, as the policy burns them first when that scores more, `burn_reads`; playing the best play now counted the same way, per roll and after the burn, `play_reach`, and points only where neither playing now nor a plan reaches; the policy's fallback discard isn't valued there, gap 6) (the best play now, then a later hand played on each hand after (`playing_on`); off pace with a discard left and something to throw, on the board the policy's fallback discard leaves, as the dig's own discard is charged, else it plays and keeps its discards: `ChaseRound::spent`, gap 8), on pace by more than half a best play over playing on, but on the round's last hand, where the values aren't points (`ON_PACE_MARGIN` = 0.5; 0.25 measured within noise of it; then only one card away and when playing the best hand would spend 2+ of its cards); at each dig the plan is made with its chance given the digs before failed (odds exact for a flush, `flush_odds`, else the cards the digs would see as one draw, `draw_odds`: exact for one card away when every other card is thrown each dig; the cards held back for their held value take slots a dig would refill, and a plan whose cards don't fit beside them has none (since 2026-10-16), and a straight two ranks away counts only its likeliest pair of ranks), else a lesser plan whose cards it keeps (a straight or flush on the way to a straight flush) ends it there when it puts the round on pace (its chance per dig: its cards among the dig's new ones; valued on its full estimate, and when the score reads held cards in the chasing plan's hand: beside its other cards and what its dig leaves, `lesser_of`), else the chase goes on or stops with the hand it leaves (the best play of the hand the first dig leaves: all but the cards its discard or junk hand takes, `dig_for`; cards worth holding stay); a hand made is played once, the hands after it at a later hand's average (`playing_on`); a dig made with a junk hand costs that hand (its own points aren't counted), and under a press-play discard (The Hook) goes on only with the chance the discard spares every card the plan keeps among the cards the junk hand leaves (its own, those kept for their held value, the rest of up to 5 not played), else the round plays on from the hand it leaves; a later hand, made, failed or stopped, is worth a later hand of playing on the hand you hold now (`later`, from `playing_on`: what the jokers grow or fade by and the round's memory count, but not The Eye's ban on the hands played since, the cards are taken to come back); a lesser plan ends the chase when its score every hand left keeps pace (the flat pace: the made hand's own growth isn't worked out); its score the average over its completions, each played beside the cards the hand holds then when the score reads held cards (what the dig leaves and cards drawn into the rest, `held_beside`, `HELD_DRAWS`; the hand the first dig leaves the same: since 2026-10-16, before only the cards kept for their held value, so Raised Fist read nothing beside a completion and Blackboard always paid) (`aim_completions`: every distinct card that fits, by its copies, when one is missing from each group, else 4 seeded random draws; a fixed typical card was biased both ways: neighbouring middle ranks made flush draws straight flushes, spread ones never did), screened on its middle completion, the best 2 in full (`AIM_FINALISTS`; on the last hand every plan in full, as one completion can't tell its share that reaches); duplicates (Smeared Joker) once; a straight keeps the copy of a rank in the suit you hold most; a straight two ranks away only when no straight one rank away keeps the same cards; the play itself chosen by its floor (every roll failing, a pick of cards such as The Hook's averaged over what it could take, gap 15; whether it surely wins by the pick that costs most, `Play::sure`; with the round's goals, a winning play by what the round is worth, `finish_play`, and with no win on the table, a play that grows the jokers more when it costs no pace, `spare_instead`, gap 18), pace and the chase on its average over 8 fixed rolls (`MEAN_ROLLS`; a completion on the last hand one a held draw where those are more); cards that add to the best play while held never thrown away, nor played in a dig (under The Hook, measured against a card drawn from the pile in their place over the sets it could take, gap 15; else left out; the keep is all or nothing: the drawn-card measure on every board and a keep weighed against the dig were measured and rejected, gap 15); discards that pay money (`engine::discard_money`: Mail-In Rebate, Faceless Joker, Trading Card) cashed while on pace (a threshold, not yet weighed against `RoundGoals` money), the best-paying one whose remaining hand keeps pace, at most 16 tried, the last one right before the round ends; discards burned first when the chosen play scores > 0.1% more with none left (`burn_pays`, by discards left only: what the discards do to the jokers isn't weighed, gap 8; which cards, the policy's own dig choice) | `sim.rs` `decide_cards`, `aims`, `chase`, `aim_odds`, `aim_score` | how a player digs | `tests/player.rs` (2026-10-04: 50.1% → 62.5% at the fixed targets, 2026-10-04 straight flush plans: 63.75%, 2026-10-05 chases dig by dig: 65.65%; 2026-10-10 the last hand digs while a discard is left (button_callbacks.lua `can_discard`): every 4-hand round 61.84% → 63.19%, none worse, then Two Pair and Full House plans from a Pair and Three of a Kind: every round 59.52% → 61.03%, none worse (the Spare Trousers boards +13 to +20), The Needle's one hand with 3 discards about 4% → 52% (targets set by that player), the gap to the oracle 11.0 → 5.1 points over 74 cases (boards and fixtures, 200 rounds); on fresh rounds against the version before, +1.94 ± 0.10 points (seed 1234, where the on-pace margin was chosen: 0 +1.22, 0.25 +1.67, 0.5 +1.71, 1.0 +1.53, never chasing on pace +1.15, before the hand a chase leaves counted the cards worth holding) and +2.03 ± 0.10 held out (seed 5678); against the oracle; D9); replay fixtures; calibration of win chances |
| Cards held beside a dig plan's completion, and beside the play of the hand its first dig leaves, when the score reads held cards: the plan's own cards beyond the five played, the cards worth holding, then the rest the dig leaves, up to the hand's size (a guard: a plan that doesn't fit beside the cards held back has no odds), the slots left drawn from the pile; the same 4 draws for every plan and the hand a dig leaves, a completion on 16 on the round's last hand (`HELD_DRAWS_LAST`: there each draw counts only when it reaches the score needed) (each completion one draw at least, every draw used, though not equally often: with 3 completions two of the 4 count twice; one order of the whole pile per draw, the plan's own fits skipped); the screen (`aim_quick`) on the first draw only | `sim.rs` `HELD_DRAWS`, `HELD_DRAWS_LAST`, `held_beside`, `held_draws`, `aim_quick` | the hand a plan is completed in | `tests/player.rs` and paired rounds (2026-10-16: 16 draws for the completions in place of 4 moved no board beyond noise, ±1 point on 2,000 rounds; measured in points. On the last hand, 2026-12-01, 20,000 rounds: on 4 draws a plan reads in quarters of the score needed (on held_1h3d's traced rounds 0 or ¼), held_1h3d 2.7 points below 736d196; 8 draws −1.2, 16 +0.2, 32 as 16, 16 only there as each draw costs every plan's estimate; enhanced_1h3d −0.3 with 16, at 32 too; a floor under which every chase was weighed in points (1/16 of the score needed) took it to +0.3 and was tried and dropped: a hand-set cut no test pinned, gated on `score::held_read`, which also holds for Reserved Parking and one Steel card in the pile, where its every-board losses (straight_easy_1h3d −1.9) would show (gap 6)); exact over the pile's kinds would remove the sampling; the screen on every draw would remove its one-draw bias (Raised Fist reads the lowest of about 3 drawn cards) |
| A Two Pair or Full House dig plan keeps its group and at most 2 single cards beside it (each another rank that completes it, one card fewer drawn per dig); the best of a group's plans only gets the full estimate (`Aim::family`) | `sim.rs` `AIM_SINGLES` | how many draws a plan gives up for more ranks that complete it | `tests/player.rs` (2026-10-10, every round: 1 single 60.97%, 2: 61.03%, 3: 60.73%; with three the plans overrate themselves, since a pair among the cards drawn isn't counted); counting every card that makes the hand (`hand::detect`) would let the chase weigh it |
| Playing on's later hands (`playing_on`) search only the plays a full search left unbeaten: of each hand type, those no other play of it beats in both chips and Mult, before a deck balances them (what the board one hand on adds to every play, +Chips, +Mult, ×Mult, keeps a beaten play beaten). The search is the decision's own of the hand (hands of up to 12 cards, `HandParts`; else the first later hand's); searched in full again after a hand's step that moves plays of one hand apart (`Board::after_hand` says: a hand's level changed, The Arm, whose Mult comes before the cards' ×Mult; a joker gone, Ice Cream, Seltzer; the last hand reached with a joker that retriggers played cards, Dusk). Missed: a joker effect that differs by play scored after a joker whose numbers moved, unless both add (a ×Mult that differs by play after a growing +Mult: Flower Pot, Seeing Double, The Duo to The Tribe; a +Mult that differs by play after a growing ×Mult: Jolly to Crafty, Half Joker after Obelisk, Vampire, Loyalty Card) | `sim.rs` `later_best`, `front_of`; `Board::after_hand` | cost vs. coverage (2026-10-12: searching every later hand again was ~63% of a late-ante shop analysis; a top 2 of each hand type instead missed 27 of 9,000 hands of enhanced cards, up to 17.5% of the total; under The Arm no later hand is spared a search) | against searching every later hand: held out (other seeds, 5 hands, hands of 8 and 10, 16 growers, faders and retriggers beside every joker, five bosses), 0-3 of 24,000 totals differ, worst 1.6% low (with the Plasma Deck 12-15, worst 1.3% low); on two Ante 7 shop analyses 1 of 1.3M decisions' pace totals, 0.7%; `the_later_hands_front_finds_what_searching_them_all_finds` (27,000 hands, the grower after the joker over 4 hands and before it over 6); the player benchmark (every board's win rate and oracle gap unchanged) |
| What a round leaves the jokers it changes (`engine::CHANGE_IN_ROUND`: Green Joker, Ride the Bus, Runner, Square, Spare Trousers, Wee, Lucky Cat, Vampire, Obelisk, Ice Cream, Seltzer, Ramen, Castle, Yorick; each told apart from its copies by its place on your board, `Joker::id`): its Mult, ×Mult and Chips as they'll stand after the round (`Joker::lasting`: Hit the Road's ×Mult back to ×1) against where they were when the analysis started, each at what one more adds by Ante 8, measured on a step of +2 Mult, +×0.25 or +10 Chips (`GROWTH_STEPS`, about a hand or two of the growers' own; only on the numbers its measured rounds move, `Growths::moved`) and taken as linear, never below nothing per unit, several jokers' as factors of the run's value multiplied (`sim::Grown`: since 2026-10-18; added, falls past a round floored a won round at nothing); a fall never costs more than losing the joker, which is its place to the ×1.25 typical find it's kept against (`Fate::Replaced`; not in the growth runs' second pass, `JokerWorth::floor`, where it would make every fall below a typical find free); used up (Ice Cream, Seltzer, Ramen), that loss. Nothing for a joker the projection drops (a perishable that runs out) or replaces, nor for one debuffed. In this ante's blinds still ahead also the counter a joker's ability keeps that a round moves, apart from its three numbers (`Joker::counter`: Loyalty Card's place in its cycle, Yorick's discards to its next step, Seltzer's hands left; next row), and by Ante 8 as the progress it makes toward a step of its numbers (`Joker::counter_lasting`, a game fact checked by playing each joker through whole turns: Yorick's every card discarded a 23rd of its next ×Mult, so the discard that crosses the step gets a 23rd, not the whole ×1; Loyalty Card and Seltzer nothing, no turn of theirs changes their numbers; since 2026-12-03). Not counted: what a hand does to your cards (Vampire's enhancements, Midas Mask's Gold, Hiker's Chips, Glass breaking), hand levels it changes (The Arm, Burnt Joker, Space Joker), the game's own counts a round moves that jokers read (each hand's times played: Supernova's Mult, Obelisk's most played hand), consumables used in the round (Constellation: holding the planet grows it later too) | `value.rs` `joker_worth`, `GROWTH_STEPS`; `sim.rs` `RoundGoals::jokers`, `JokerWorth::of`, `grown` | what a joker's growth is worth | 2026-10-14: Square at 28 Chips (Ante 2) 0.0037 of a won round a Chip, Spare Trousers 0.0048 a Mult, Green Joker 0.019 a Mult, Obelisk 0.55 a ×Mult; linearity not checked (steps of half and double size would show it), nor the steps against memoised exact end states |
| What the board a round leaves does in this ante's blinds still ahead, for Best play's round (`value::Ahead`): the Big Blind's (if still to come, taken as played) and the boss's played one after another on the analysis's simulation count of runs (`sim::chained_runs`, 300, the player without goals, each round on its own stream), each from the board the one before ends with; every board played carrying the shops' find (`Ahead::find`): every score in a blind ×x (its target divided by x: it takes no slot and no joker reads it; outside Plasma Deck the same as a ×Mult joker scored last), sized shop by shop where the shops' estimate is measured, on the boss alone from your board as it is (`boss_runs`): the first shop's on every blind ahead, sized so the boss gets through as often as its chance as it is plus one shop's lift, then each next shop's, where it adds to the lift, on top of it from the blind after that shop, to that many shops' lift (the boss's chance with them by the money you hold, `money_value_with` as `survival_with` counts it, less its chance as it is: the shop ranking's estimate of what money buys (on your board as it is, its jokers to swap at their chance-ratios to the key round's, `BoardChange::start`: gap 17); the boss's estimate with one shop stands for the Big Blind's, whose pool isn't measured; at most 3 runs short of all, the rule of three, `shops_target`; none in the quick pass, which screens no pool); then, where your board carrying it gets through these blinds less often than 10%, every blind raised by one more multiplier until it does (`AHEAD_FLOOR`: the shops' estimate counts only the jokers money finds, so a board it leaves near none meets the blinds stronger; with the rule of three's 3 wins instead the same change was worth 9× more on 300 runs than on 60); each multiplier found by a search over ln x against the log-odds (`size_find`: from ×2, then each step's slope, at most ×10 a step, ×10 after a step that moved nothing and two such steps in a row end it, then the secant kept a tenth inside the two either side; stopping within 2 standard errors of the chance; at most 6 sets of runs a search, `FIND_STEPS`, and ×1000, `FIND_MAX`: a budget, the closest tried kept, the smallest of those as close; named in the output; it also gives the points it tried, `Curve`); each goal's change as the shift of the log-odds between the chances it was measured at on those runs (chances of none or all taken half a run in, `sim::log_odds`), counted only where the paired runs show it either way (`compare::better_by`, the paired difference less 2 standard errors), placed at the chance it was measured at (the find board's through these blinds, the reference); the shifts of what a round leaves added (odds multiply) and the chance they give taken against the reference (`RoundGoals::value`: between none and a sure pass; with no shops counted and a board at 10% or more, one change alone is the share it was before); a joker's numbers stepped up, down a step of the same size and down to none (`sim::AheadWorth`), linear in the log-odds between them, and the joker taken away, kept apart from its Ante 8 worth (the two parts multiplied, `sim::Grown`); a joker's counter a round moves (`Joker::counter`) at each value the round in play can leave it at (`Ahead::counter`: `Joker::counter_after` with its hands and discards left, at most 5 cards a discard and The Hook's 2 a hand), each a shift against the counter as the analysis started, gated as the numbers are, added to its numbers' shift (`sim::CounterWorth`), at most `COUNTER_POINTS` (8) values measured, every so many of the values reachable in the order the fewest hands and cards reach them, the first and last included, the rest linear between them by value (a budget: Loyalty Card's 6 and Seltzer's hands fit, Yorick's up to 23 are read between); a Blue Seal planet as a level more; a dollar by what $10 more buys in the shops before each blind (`survival_with` with $10 more, `Ahead::dollar`): the shift between your board carrying the find and carrying the find for $10 more, a tenth of it, linear in the log-odds; the find for $10 more raises each blind's multiplier so the boss, carrying the find for the shops before that blind, gets through as much more often as $10 more adds to those shops' lift, from where the find put it (the difference of the lifts: sized to the lift with $10 more on its own, the search's 2 standard errors take a typical $10 lift of 0.03-0.05 to nothing or twice over), at most the rule of three's 3 runs short of all (`shops_target`), never less on a blind than on the one before; with one blind ahead the chance it gives is that (a search for it only adds its tolerance), with two measured on the runs (`find_10`), each multiplier read off the points the find's own search tried for that blind (`Curve::raise`: linear up to the first tried past that chance, so never past a multiplier it saw get there; else the slope across its last bracket; a stage that leaves the boss's runs as they were, a shop that adds nothing or a search that found it there already, keeps the points of the one before), and where they don't reach it (none tried, or no bracket) or `AHEAD_FLOOR` binds, a search on the boss carrying the find, the floor's too, within one standard error of the difference on the same runs and at least a run (from those points' slope, or the floor's where it binds; unseeded, from ×2, where no search tried any; a seeded search's step that moves no run keeps its slope); not gated by the paired runs: the runs size a change whose being there is the shops' estimate's (gated by its rule of three, `measured_p`), as the shops' find itself isn't gated (on the same runs a 0.04 lift the find put on the boss was taken to nothing about half the time) (none in the quick pass); several jokers' Ante 8 factors multiplied (not measured: the evidence below is the blinds ahead's); a factor at least a millionth (`sim::LEAST_FACTOR`, so its log stays finite where a fall or a loss costs the whole run); a card worth drawing only once its Ante 8 worth passed (a budget), as a share of a round added to its Ante 8 worth. Not counted: the next ante, a skipped Big Blind, the game's other round-end steps between the blinds. Skip-or-play reads the same runs for what the Big Blind does to the boss's chance (its losses and the board's growth in it) with the Small Blind on offer (since 2026-12-02, gap 39: `Ahead::with_lifts`, each side's board and the lifts its money walk reads before each blind; `Ahead::before_boss`, the chain's chance against the boss's alone on the chain's draws (`sim::chained_runs_from`), both carrying the shops' find before `AHEAD_FLOOR`, which only places changes; where the boss alone wins under three runs, `three_wins`' count, the chance through the blinds before it alone) | `value.rs` `Ahead`, `AHEAD_FLOOR`, `size_find`, `FIND_STEPS`, `FIND_MAX`, `Ahead::counter`, `COUNTER_POINTS`; `joker.rs` `Joker::counter`, `counter_after`; `sim.rs` `chained_runs`, `AheadWorth`, `CounterWorth`, `Grown`, `log_odds`, `JokerWorth::of`, `RoundGoals::value`; `advise.rs` `Ctx::ahead`, `survival_with` | what surviving this ante is worth | 2026-10-17: `ride_the_bus_queens_dig` (The Pillar played as a plain boss, gap 15): Ride the Bus +0.075 of a round a Mult above +7 (the Big Blind borderline), the reset costing the Queen plays their place. 2026-10-18, against the joint runs on 43 saved Small and Big Blind states with two or three jokers a round changes: several jokers reset at once, added as shares off by 0.86 and 0.32 of the chance's share on average (19 of 21 below a lost round), as log-odds 0.028 and 0.016; all a step up, added 0.13 and 0.11 (14 of 19 past a sure pass), log-odds 0.020 and 0.060; five steps up from one, linear in the share 0.51 off, in the log-odds 0.12. Moving a change measured on the runs to a stronger board (100 resets measured again with a ×1.25 to ×3 stand-in joker added): where the stand-in lifts the chance modestly (×1.25, ×1.5: 65), the same log-odds shift off by 0.13 of the chance there, the same share 0.13, the same change of chance 0.31; where it dwarfs the joker reset (×2, ×3: 35), every rule 0.36-0.41; on boards the runs leave near none, the reset loses all the stand-in added there, which no measure on the runs can show. The shops' lift, 14 sampled Small and Big Blind states (full pass): the boss's chance 0.37 → 0.98, 0.72 → 0.98, 0.16 → 0.39, 0 → 0.25 with the money held, 6 of 14 lifted by more than 0.2. 2026-10-18, the change measured on a board carrying the shops' find against transported from the runs without it: on 47 saved Small and Big Blind states with two or more jokers a round changes (and `ride_the_bus_queens_dig`), 35 where the shops lift the chain's chance (by 0.02 to 0.79), each grower's step up, step down and reset (209 changes, gated as the code gates them): the transported share off by 0.084 of a round on average from the same change measured with every score ×x and 0.088 from it measured with a +Chips stand-in joker as the find, while those two finds differ by 0.039 (gate disagreements 63 against 26); transport counted a step up 30% higher (0.079 against 0.060 on average) and a step down 20% dearer; on a board at 1% lifted to 64% (Ante 7: Ride the Bus, Green Joker, Ramen) it counted nothing for resets that cost 0.80 to 1.0 of the round there, and at 3-5% lifted to 81-84% it gave every losing change the same −0.74 or −0.82 where the find board told an Ice Cream reset (−1.0) from a Square reset (−0.29). The find's shape: a ×x joker scored last agreed with every score ×x within 0.003 (apart from where a joker copying the one beside it took it up); a +Mult stand-in placed last was 0.10 to 0.17 off on ×Mult resets (scored after them, it dilutes them). Sizing it on the chain, by doubling and halving: 4-5 sets of runs, within 0.023 of the estimate on average; the multiplier ×1.05 to ×5, most ×1.25-×1.5 (sized on the chain, a Small Blind's Big Blind took both shops' find, and where the Big Blind held the chain back the boss's climbed to ×1000: it's sized on the boss alone since). The dollar, 2026-10-18, on 40 saved Small and Big Blind states (35 where $10 more lifts the shops' estimate), against the same find for $10 more sized by a search on 1,200 runs, each as the share of a round $10 gives at its own reference: off by 0.021 of a round on average, against 0.044 for the shops' estimate's slope at your board's chance with the lift (the measure before); with one blind ahead 0.0024 against 0.0038 (14 states), two about the same, 0.018 against 0.019 (15), below 30% 0.076 against 0.20 (6: the estimate's slope near none placed at the floor's 10%, off by 0.56 on one board; what's left there is mostly where the find's or the floor's search stopped, e.g. 6.7% on 300 runs against 10.4% on 1,200); with two blinds ahead, the find for $10 more sized by a search instead (within one standard error): 0.020 (in the flat top of the boss's chances, where the find landed up to 2 standard errors high, the search raised the boss by ×1.41 for a few hard runs where the search's points put ×1.13), by the slope between the point kept and the one tried nearest it, unbounded: 0.013 (but resting on a run or two where those points are close); unseeded (a first step of at least ×1.1, more than most $10 moves) a search landed past its target on 6 of 8 tries. The counters, 2026-10-22: every one of the 35 saved Small and Big Blind states with Loyalty Card (seeds `LK1JWUX3`, `A7LD1T91`, the history's only ones; Seltzer is on 125 saved states, 17 of them in a Small or Big Blind, Yorick's 12 all at The Wall or outside a blind) gets through its boss in every run whatever the ×4's hand, so the history can't show a phase's worth; with the boss's target scaled so the board gets through about half the time, the 6 phases moved the boss's chance by 0.35-0.80 and neighbouring phases 0.30-0.62 apart; on 7-hand Burglar boards 0.71-0.98 with the ×4 on hands 1 and 7 against 0.17-0.45 with it once, on 4-hand boards none with it on a 5th or 6th hand (never); on the test board (`the_hands_a_round_takes_land_loyalty_cards_x_mult_in_the_boss`) 0.41 with it on the boss's 4th hand against 0.09 on a 5th. Cost, on 4 saved Loyalty states (quick pass): 4-5 sets of runs more (6-21 before), Best play's goals 0.27-0.91 s → 0.41-1.46 s, its race the same; playing each simulated round's board on through the blinds ahead instead would add 1-2 rounds to each of the race's 12,600-42,800 rounds, about 2-4× the race's CPU, with a 0/1 outcome a round in place of a chance, much noisier. |
| A card's cost at The Pillar, for Best play's round (`value::Ahead::played`): 32 random sets (`PILLAR_SETS`, a budget) of 5 cards (`PILLAR_SET_SIZE`, a play's most: the cost read at a play's step, linear around it) of the hand's and draw pile's cards not played this ante, on the same chained runs as an empty set; each card's cost the sum of its groups' weights (every card played, suit, rank, enhancement, edition, seal) by ridge least squares shrunk by one set's worth (`PILLAR_RIDGE`), a weight kept past two standard errors of the sets' paired noise | `value.rs` `PILLAR_SETS`, `PILLAR_SET_SIZE`, `PILLAR_RIDGE`, `Ahead::played` | what playing a card this round does to the chance through The Pillar | the judge through The Pillar (`history_judge`, `BAV_JUDGE_CHAIN`) on the moved picks at other sizes, shrinkages and gates (2026-11-30: as set, 38 moved on 175 states, 4 better, 2 worse); a joint test of the groups on resampled runs |
| Cards worth drawing this round: for each held consumable that goes on one card (one that takes more isn't counted: a race per card kind costs too much, so a pack card picked for an Empress isn't "worth drawing" later), its value on each kind of card in the draw pile minus its value on the target its search chose in hand (48-round screen with the money the effect earns over all the kinds, one `deck_income`; kept when over 1% on the full projection with each kind's own; Blue Seal planets counted); tied to its consumable and gone once that's used; a simulated round counts the best one it draws | `play.rs` `seen`, `sim::RoundGoals::seen` | a better target may come | — |
| A consumable's targets (every one that goes on cards you pick): every target set in the hand it's used from (yours when it's held or in the open pack and a hand is on screen, else 4 sampled hands for one you can buy, pick or hold, 1 for the rest of the pool: noisy, and in a blind it reaches Best play's money value through pack values), plus no target (your deck as it is), sets leaving the same decks counted once, a random effect's outcomes (Aura) each valued on the same rounds and weighted by their chances, chosen by `compare::race` on the deck projection (first batch 16 rounds; at most 12 sets undecided after 16, 6 after 32, 3 after that, kept as in the Noise stage (2026-10-05: the sets' values moved up to ~1%, Hanged Man's long-run 1.249 → 1.236 on the fixtures, The Star found a target worth +0.3% where it found none); at most 128 rounds (48 for a tarot no option takes as its own value: `TarotBudget`), however many sets a big hand gives (not halving like Best play's: not measured); the money a set's cards earn an ante measured on this ante's plain blinds as a joker's (`LongRun::deck_income`; register "A joker's money"), each set's own in a race of at most 4 changes (`TARGET_FINALISTS`); a bigger race cuts on what the effect earns over its sets, one per outcome, each round dealt from one of them (a set's own, 96 rounds, cost six times the 16 rounds most sets are cut on: shops +26% on `tools/timing.py`, 2026-12-03), then, when their own money differs from that, the first race's leader and the changes as good as it (up to 4) are raced again with no target, each on its own, so the pick and whether to use it at all (D8) are judged on the pick's own; the first race's other sets as good as its first stay listed as good, not raced again; no target keeps the money of the deck the race is on, which isn't always yours (DNA's later rounds, an open pack's card added)), on rounds of their own (after the 300 the pick is then valued on); no target never cut by the budget and, deciding a use on the hand on screen (the consumable stays held), kept when it's as good as the best (D8; valued on sampled hands the best set is taken, and so it is for one only the open pack offers, used at once or gone, since 2026-11-14, gap 32); the sets it can't tell apart from the best are listed (at 128 rounds the race can't show a tie, so these are the sets still in at its cap); the rest ordered by their paired estimate against the best; a deck's extra Blue Seal cards counted as planets (`seal_planets_in`, 3 rounds an ante) | `advise.rs` `TARGET_FIRST`, `TARGET_MAX`, `TARGET_BUDGET`, `value.rs` `deck_rounds`, `deck_value` | cost vs. accuracy (a first batch of 8 dropped the best targets) | check if better targets are ever cut by the budget |
| A face-down card a consumable goes on: each target race round on a draw of its own of what it could be (the blind's first 128 simulated rounds' draws, `TARGET_MAX`: as many rounds, each distinct deck projected once), the pick's odds this blind and next ante and the decks it leaves on the first 8 (`TARGET_DRAWS`, one run each); the random effects on your whole hand (Sigil, Ouija, the destroyers) each outcome on a draw in turn | `advise.rs` `TARGET_DRAWS` | cost: the pick's odds 8 runs (not measured against more draws) | the pick's value on a face-down fixture with 32 draws |
| Tarots and spectrals no option takes as its own value (not in the shop, an open pack or held, nor the one The Fool on offer would copy: `valued_singly`), whose values only go into averages and bests (the packs that hold them, what money buys, `value::Spending`, The Emperor's own value, the Charm and Ethereal tags' packs when skipping a blind) and the list: their change simulated on 60 rounds this ante and the next (`Options::screen_sims`, paired: the change on those rounds against your deck on the same ones, on top of your deck's value on the full rounds), their target race to at most 48 rounds (`TAROT_SCREEN_ROUNDS`; its first batch the full 16), projected to Ante 8 on 100 (`TAROT_SCREEN_LONG`; random outcomes against your deck on the rounds they cover together). Which tarots are screened depends on what's on screen, so a pack's or the money's value can move a little when only another shop slot changed | `advise.rs` `TarotBudget`, `valued_singly`; `value.rs` `deck_value_part` | cost vs. accuracy (2026-10-12: an Ante 7 shop spent ~45% of its rounds on tarots; projected on 48 rounds, Ante 8 values moved up to 0.4 and the best-of-3 money value up with them) | against the full budget, 2026-10-12: 10 shop states (Antes 4–8, 4 with Arcana packs), every option in the same order, the largest moves Seed Money −0.014 By Ante 8 (tied) and Arcana packs ≤ 0.010 and 0.6 points of win chance; screened tarots' own values up to 0.13 off (Ante 8), their mean shift per state −0.009 to +0.002; 6 blind selects with skip tags (one Charm): every verdict the same; ~20% of a shop's CPU (2,868 → 2,243 s over the 10) |
| Random effects (Immolate, Familiar, Grim, Incantation, Aura, Sigil, Ouija) and the shop's sampled hands: valued over several outcomes (6 for the destroyers; Aura's 3 editions at the game's chances, on the target its search chose; Sigil's 4 suits, Ouija's 13 ranks with its −1 hand size this blind, next ante and in the projection's round: `TarotValue::round`), the projection's 300 rounds split between them (however many outcomes: the target search picks on the rounds after them), each outcome on rounds of its own (`deck_value_part`, through `decks_value`), against your deck on the rounds they cover together (100 rounds for a tarot no option takes as its own value: `TarotBudget`; outcomes of unequal chances aren't weighted the same way below, so each slice's luck is left in by its chance less its share); this round's odds for the destroyers come from one outcome | `advise.rs` `RANDOM_OUTCOMES`, `value.rs` `LongRun::decks_value` | the average outcome | — |
| DNA (a joker that changes a card each round): one sampled opening hand a round (3 rounds an ante; discarding first to dig isn't tried; when it isn't offered now, only in the dig list's pool, one race an ante, its pick made in each of the ante's rounds: a third of the cost, a coarser deck), drawn from the deck with the copies so far, each round's race on rounds of its own, its best set copied as a consumable's is (a set that leads on noise included); what comes round by round is a flow, in the race (`UsePrice`) and the value alike: the hand a copy spends (that round's share of a hand fewer every round, measured once on your projected board, the Blue Seals it sees fewer included: `hand_cost`) and the planets its Blue Seal cards make (from the round it's made); the deck valued as the one it ends with by Ante 8 (as a grower's state) | `value.rs` `round_decks`, `round_effect_long`, `hand_cost`; `advise.rs` `UsePrice` | the cards you'd copy, and when | logged runs with DNA |
| Typical hands with jokers that pay by discards left: scored with your discards and with none, the better counts (only when a reference Pair scores differently) | `advise.rs` `Ctx::typical_n` | you'd keep or burn them | — |
| Look-ahead: 8 futures (one step: they don't look ahead again; seeded from the round's stream without drawing from it, `lookahead_seed`), each line on the same futures, winning now included, an alternative taken only when its paired gain is above 2 standard errors (`paired_pick`, as the oracle; a loss rarer than 1 in 8 can still go unseen), only when it could add ≥ 1% of a won round (`LOOKAHEAD_MIN`): with a win on the table, in the cards that pay at round end (every Blue Seal in hand at the best hand's planet, every Gold card's money, against what the finish keeps) or in growth (the play that doesn't win yet and grows the jokers most, then keeps the winning play's cards, then scores most, one play tried, gated since 2026-12-01 on what it adds over the win it puts off, it and then the winning play against the winning play alone, `playing_on_adds`, over a spare hand's money); with no win on the table, the highest-floor play that grows the jokers by ≥ `LOOKAHEAD_MIN` more than the policy's (one tried), looked at only when the round played on after it scores at least what it would after the policy's play (`line_pace`: each once, then the policy's best play on the stepped board, `playing_on`: a budget, measured below; since 2026-12-03 also where both fall short of the round's target), on 16 futures (`SPARE_ROLLOUTS`) in steps (`SPARE_STEPS`: turned down after 4 when worth less than the policy's play over them, after 8 when worth no more; budgets: a step only rejects, so it can turn down a play all 16 would take, measured within noise of one step of 8 below), the policy's line a future at a time and stopped once a step's verdict can't change (a round's value is never below 0: exact); `sparing_play` is also among the oracle's alternatives | `sim.rs` `play_on_instead`, `growth_play`, `spare_instead`, `line_pace`, `paired_pick`, `LOOKAHEAD_ROLLOUTS`, `SPARE_ROLLOUTS`, `SPARE_STEPS`, `LOOKAHEAD_MIN` | cost vs. depth | `player_values` in `tests/player.rs` (the round's value and win rate on boards with fixed goals); replay fixtures; 2026-10-17 `spare_instead` against the player before (2,000 rounds a board): with the pace alone and no futures the Square board lost 7.6 points of win rate (500 rounds); with 8 futures and no "as much as the policy's play" screen, Square −0.0026 ± 0.0016 of a round, with 16 −0.0008 ± 0.0007 (8 took the 4-card play on noise) but a Square board's quick pass 6 → 20 s; as built, Spare Trousers +0.0119 ± 0.0027 and +0.0181 ± 0.0036 (win +1.1, +1.7 points), growers +0.0006 and +0.0012, Square, seals and seals_growers unchanged; a screen at 80% of the policy's pace instead kept the same gains with growers +0.0019 and +0.0020 but made a Square board's quick pass 6 → 16 s; 2026-10-22 (8,000 rounds a board): the line played on as the pace plays it instead of the same cards every hand, Spare Trousers +0.0031 ± 0.0009 and +0.0035 ± 0.0009 (win +0.27, +0.33 points), the rest unchanged, the Square and seals_growers boards ~35% slower, quick passes on the fixtures as before but `ride_the_bus_queens_dig` 3.3 → 4.0 s and `square_four_card_two_pair` 2.6 → 2.7 s; tested against the policy's line alone, Trousers +0.0041 and +0.0051 but that quick pass 7.6 s; the finish's growth counting what winning now takes off the jokers opened the look-ahead once in 80,000 rounds; 2026-12-03 on 6b5f72e (8,000 rounds a board, paired against the target test): the target test dropped with the steps, Spare Trousers +0.0009 ± 0.0005 and +0.0016 ± 0.0006 of a round (win +0.09, +0.15 points), growers_4h1d +0.0011 ± 0.0005, growers_house +0.0005 and +0.0009, the rest within ±0.0001; the 20 in-blind fixtures' quick passes +1.5% in all, `ride_the_bus_queens_dig` 7.4 → 9.3 s (+25%, past the card's ~20%: there the sparing play is weighed nearly every decision, the round far behind; its pick doesn't move, the time buys the gain above; on e155b88 one step of 8 without the test gave the same values at 10.5 s, the steps alone 9.5 s); on e155b88 turning it down after 4 on a tie too lost most of Trousers' gain (+0.0003 and −0.0001), steps of 2, 4 and 8 lost more than the test gives (−0.0030 and −0.0041), as both lines are often worth the same over a few futures, both lost |
| Consumable used in a simulated round when it lifts the best play by > 1%; one that would put a card that pays at round end in hand (counted on the board after it's used: the slot any use frees doesn't count) is held while the best hand times hands left covers what's still needed (on pace); equal gains by key, not slot order | `sim.rs` `use_if_better`, `finish_with_uses` | when a player uses one | — |
| Verdant Leaf's sale in the simulated round: the joker whose sale leaves the most pace (`playing_on` over the hands left) on the hand held and 8 deals of the round's cards (`LEAF_DEALS`, a fixed order and seed), none when keeping them all scores more; equal ones by money, then key (it's named on the blind; Best play races each sale as its first step since 2026-11-30) | `sim.rs` `leaf_choice`, `LEAF_DEALS` | which joker a player sells to lift Verdant Leaf (gap 15) | racing each sale on paired rounds. 2026-10-27, 40 Ante 6-9 boards from the saves played at the Leaf (300 rounds each): 0.012 below the best of every sale and keeping them all on average, 3 more than 0.05 below; the hand held alone sold the wrong joker on a saved Leaf state (2.3% where Swashbuckler's sale wins 57%) |
| Best play's first steps at Verdant Leaf (keeping every joker, each sale) screened before every move after them is raced: each step with the simulated player playing the round on from it, on the race's rounds, dropped when clearly worse than the leader, at most 256 rounds a step (`STEP_SCREEN_MAX`; a step still in then gets every move) | `advise/play.rs` `best_play`, `STEP_SCREEN_MAX` | the steps worth trying every move after | every move after every step: 2026-11-30, P6TPNC3T's quick pass 47 → 188 s and, at the page's 30 s limit, 4 rounds raced against the base's 144; screened, 47 s and 112 rounds. A step the player's own line after it shows clearly worse can still hold a better move (not measured) |
| Blue Seal: drawn with the hand plus 3 cards an action, each card independently (in the projection the round of the board scored: its jokers' hand size, hands and discards, `long_spec_for`, plus a `Gain`'s, against your projected board's, `LongRun::round`; this round's for skip-or-play); a round's planets the expected number drawn that fit your consumable slots (E[min(drawn, slots)], card.lua `get_end_of_round_effect`): in the projection your slots by Ante 8 (`LongRun::consumable_slots`: today's, less the one each Negative consumable you hold adds, which goes with the card; plus a voucher's, `Gain::consumable_slots`) less the consumables held at round end (below), the ones free now for this round's end (skip-or-play: the money cards it counts as used don't hold one); each deck's own Blue Seals at its own size; Mail-In rank 4 in 13 | `advise.rs` `seal_round_chance`, `seal_planets_a_round`, Mail-In income; `value.rs` `seal_planets_in` | how often a card shows up | game source + logged rounds |
| Consumables held at round end, besides the planets Blue Seals make there: 1 in 4 rounds (none or one, mixed in that share), the same count whatever your slots | `value.rs` `HELD_AT_ROUND_END` | slots the planets can't have (card.lua `get_end_of_round_effect`: a Blue Seal's planet needs the consumables held to be fewer than the slots) | **measured** in the calibration log (2026-10-01): the consumables in each round's first shop, less planets new since the last shop, on the rounds that had Blue Seal cards (one run, 99XSP7C7, rounds 10–13, 2 slots: one held in 1 round, none in 3; over all 13 rounds 7, mostly a Cryptid held before there were Blue Seals). Few rounds, and the logged player followed advice that never charged for holding: log the deck's Blue Seals and the slots with each shop to remeasure, per slot count |
| Glass cards: about 1.5 scores an ante before breaking; what a deck's extra Glass cards add (against the deck with them destroyed, as breaking does) counts for the share of the antes left they last, the rest of the change in full | `advise.rs` `glass_presence`, `value.rs` `without_new_glass` | Glass breaking | — |
| A Standard pack card with a consumable you hold on it: for every held one that goes on cards (`engine::consumable`), one race (`target_race`) over a hand you'd hold with the card in it (the first hand its own value is sampled on, one card swapped for it); credited only when the best targets include the card, nothing the race can't tell apart from them leaves it out, and the best set with the card is clearly better (paired, 95%) than the best set without it (by paired estimate), as the card × (with it used on the card) / (with it used on the best set without it), paired on the same rounds; labelled "assuming you draw it while you still hold" it | `advise.rs` standard pack cards, `target_race` | you'll draw it and keep the consumable for it | the chance to draw it before you'd use the consumable elsewhere (`seal_round_chance`) |
| Deck changes (tarots, pack cards): 300 rounds against your deck (split between outcomes for random effects; 100 for a tarot no option takes as its own value: `TarotBudget`); a board without a chips joker (`CHIP_JOKERS` list) gets a +60 Chips find | `value.rs` `deck_stats`, `TAROT_ROUNDS` | deck changes are small; a chips gap closes by Ante 8 | — |
| A shop's Standard Pack: the expected best of as many cards as it holds, drawn independently (its center's `extra`; a Mega's second pick not counted, a skip instead of it) each card as the game rolls it (card.lua `Card:open`, each its own roll: Enhanced 40%, the eight alike; a seal 20%, the four alike; an edition 8% × the edition rate, never Negative; any of the 52): a plain card by its rank's kind (its suit any of the four); each enhancement, edition and seal a kind over all 52 cards with it alone, valued as one random outcome over them (`decks_value`); a card with two or three of them worth the best of their kinds (`standard_pack_draws`); each kind a deck change as above; at the blinds ahead your board's chance | `advise.rs` `standard_odds`, `standard_pack_kinds`, `standard_pack_draws`, `best_of_drawn` | a card with two or three modifiers (about 12% of a pack's cards at the base edition rate, 22% with Glow Up) worth the best of them, their gains together not counted (reads low, unless one costs the card: a Stone card's lost rank and suit); a plain card's suit and a modified card's rank and suit as an average, not the one picked (reads low where your deck or a joker wants a rank or suit) | each kind's best front picked (13 kinds per modifier, at 13× the projections) or the modifiers' pairs as kinds, where a fixture shows the pick matters |
| Vouchers: Overstock half a reroll a shop, Reroll Surplus $2 a shop, Clearance 25% of ~$8, Hone one buy an ante, a voucher shows 1 in 16, Planet Merchant one in as many planets as the game offers on your main hand (`main_planet_share`: 1 in 9 until a secret hand is played); one that changes your consumable slots (Crystal Ball) or what a round starts with (Grabber, Wasteful, Paint Brush: hands, discards, hand size) by what it changes in the run (`plan::apply_voucher`, card.lua `Card:apply_to_run`), through `Gain::consumable_slots` / `hand_size` / `hands` / `discards` with its price (`voucher_gain`; a slot's only by its Blue Seal planets: room to hold more tarots and planets isn't modelled, and says so; a hand's money left at cash-out counts in the long run's income, `income`'s `more`, and in the money's walk, `more_round_money`, as a joker bought's money counts in both; Hieroglyph and Petroglyph are not valued, and say so); this round's odds with it from the same change, the blind's rules on top (`Board::at_blind_set`: The Needle, The Water), and the next ante's boss's (its own chance and strength there, as a joker bought's, gap 12) | `advise.rs` economy and voucher values | what each voucher saves | logged shops |
| Tags: Meteor's main-hand planet 5 in as many planets as the game offers (`main_planet_share`: 5 in 9 until a secret hand is played), best 1 of the pick 2; Investment not discounted for arriving later; a Mega Buffoon pack's second pick $2.50 (shop and tag); Emperor the average of the tarots valued raised to the consumable slots free when used (`min(2, limit - #cards)` for a shop/pack Emperor, `min(2, limit - #cards + 1)` for a held one: card.lua `Card:use_consumeable`; `average²` in the dig list/Arcana pack estimate, not the spectrals: it makes Tarots; in a blind's quick pass only those held, at least ×1.00; High Priestess still assumes 2 planets). Any pack can be skipped once while a pick is left: a one-pick pack is worth at least the skip, a Mega pack's second pick at least the skip (`pack_value`); a skipped blind's growth (Throwback) counted by Ante 8 and for this ante's boss and the next ante's (the skip side's board after `Board::after`), the jokers the shops ahead may show measured on your board as it is (their lift on top understated); a tag paying $ per hand played or per discard left unused this run (Handy, Garbage: the tag's config rate) as money now, from the save's counts (`GAME.hands_played`, `GAME.unused_discards`, paid when the tag is given: tag.lua `Tag:apply_to_run`); with the Small Blind on offer, a tag whose config type acts at once (`new_blind_choice`: the packs, Meteor, Boss) lifts the Big Blind by what it adds to the boss, a `round_start_bonus` (Juggle) gives the Big Blind its hand size, the others (a shop's joker, money) count from the shop after the Big Blind (gap 39); a Double Tag held copies the tag a skip takes (gap 21): a pack or joker tag's copies each the same again, their By Ante 8 values multiplied, the best card for this ante's boss among packs drawn apart, a Buffoon pack past your free slots (one at least) as its two picks sold, a Rare or Uncommon Tag's joker past them as nothing; Economy's copies each at the money it then finds; on the board the skip side's walks of what money buys start from (since 2026-12-10, gap 17), a Rare, Uncommon or Buffoon Tag's joker in a free slot priced as the pool's jokers of its rarity on average (Buffoon's: every rarity, unweighted) and read at 1 at the next ante's boss (its strength not counted there) | `advise.rs` skip-or-play, packs, tarots, `pack_value`, `take`, `tag_joker` | — | logged tags and packs; the tag joker's strength at the next ante, the pack's rarity odds |
| The tag a kept Double Tag copies (playing keeps the d Doubles you hold for the next tag you skip for): what its d copies add to the one copy that skip takes anyway, valued as skipping values them (`take`, 1 + d copies over 1, its money from the money after the round, nothing spent in the shops between), in playing's long run only (By Ante 8, under the measure's square root; not this ante's chance or the next ante's strength, where the skip side's money copies count too), as an expected value over when the skip comes: with the Small Blind on offer, the Big Blind's tag, skipped as often as the owner skipped for that tag; then each blind left before the win ante's boss (2 an ante) skipped as often as the owner skipped a blind with a choice, for a tag as the tags they skipped for, each by how often (`TAG_SKIPS`: per tag, blinds offered with it and skipped, 421 Small and Big Blind selects with the choice seen in 53 runs, 62 skipped, 2026-12-05); a copy of a tag whose effect isn't valued, or one that acts only on a round's chance (Juggle), as the mean of those valued; a money tag's money on top of the round's and its own copy's (`gain_long`, as the skip side counts its own); on your board as it is, as if taken now | `advise.rs` `TAG_SKIPS`, skip-or-play's `kept` | what the Doubles bring a later skip | the tags taken after a play with Doubles held, in the history; overrides once a judge reads skip verdicts; each tag's chance from the advice's own verdicts at the blinds ahead |
| Skip-or-play "close": as two shop options are tied (since 2026-12-04, gap 39 (a): `clearly_better`'s test, ahead by more than two standard errors, `SHOP_ERRORS`, the two sides' luck and 1.5% of the larger added in squares, `SHOP_TIE`, so by 3% at least; each side's `compare::Noise` from this ante's boss rounds by the walk's slope and each walk's gain, the blind on offer's own rounds playing, the next ante's boss the same way and the strength finds' walks; not the long run's rounds, the pool screen, a tag's own estimate nor the Big Blind's chained runs), each side on the shop ranking's measure (`shop_measure`: the long run's geometric mean with the strength at the next ante's boss: what each side's money finds in the shops before it, `Kept::Weighted`, and skipping, what the boards the skip leaves add there, Meteor's planets or a joker the skip grows; an Investment Tag's $25 in the next ante's shops, `Shops::boss_bonus`; a tag's pack or joker isn't counted there, only this ante and in its long run, heuristic) (before: within 3%, the long run multiplied in whole) (and a boss reroll's, still within 3% and the long run whole at the boss's blind select, `BossReroll`, gap 13 (a): the boss's chance against the average of those it can become, each counted at least three wins in its rounds; a reroll ahead also close unless its chance is above the boss's by two standard errors, as the walks read a reroll); each round this ante (playing: the blind on offer, and the boss or, with the Small Blind on offer, the Big Blind and the boss on one set of chained runs; skipping: the boss, or those two) and the next ante's boss each counted at least three wins in its rounds on both sides (`three_wins(now_rounds)`, `three_wins(next_rounds)`, as the shop ranking counts them; the next ante since 2026-11-17, this ante since 2026-11-19), so a round hopeless both ways leaves the rest to decide (what the skip gives and costs later: its tag, its money, the long run); a tag not valued gives no verdict ("not modelled") | `advise.rs` skip-or-play | noise | (should become `compare.rs`) |
| Shop ranking: an option is above another by a finding when its rank is higher by more than 2 standard errors of their difference (`SHOP_ERRORS`, as `compare.rs` asks of Best play's moves; `clearly_better`). The error has two parts, added in squares. What the rounds show: the simulated rounds (this ante's blinds before its hardest round among them since 2026-11-17, in the same set as that round, each by the rank's share through it) and the walks through the shops ahead each rank rests on, paired round by round and walk by walk (`compare::Noise`, `compare::over`; gap 7 says how and what isn't in it), each chance's part by the rank's slope on it, measured over two standard errors of the chance below it and above it, the walk rerun at both ends (`slope_at`: 2 more walks an option and ante; a standard error at least one round's worth). What no round shows, as a margin (half of it the standard error): 3% of the higher rank (`SHOP_TIE`, the band's old width, not sized to what it stands for) for every pair, standing for two kinds of thing. Luck no round of the ranking carries: the long run's own (0.3% of the rank by seed at the median, 1.1% at the 75th percentile, 2-3% for one option in ten, 54 shops on 3 seeds at 4910659: the margin covers the first two, not the tail), a pack's or a reroll's cards not seen yet. And worth left out, which no number of rounds would show: a tarot's or a voucher's estimate, an effect not modelled, what the long run leaves out of a joker's worth later (its money past the planet-level cap, gap 36 (a); a copy it would make, gap 33), which a sale gives up for money and a slot. 1% for options simulated throughout made sales of jokers that still do something findings at +2.8% (fixture shop_mail_in_sold_rich), which no luck explains: the left-out worth was in it too. The order is anchored on the status quo (leaving the shop, skipping an open pack: D8): the options found better than it (`ShopOption::beats_keep`, which the bot buys on), then it with what it isn't clearly better than, then the rest; within each, ties (shown: `ShopOption::tied`, ≈ in the page) are the best by value and every option not clearly worse than it, then the best of the rest, and so on, ordered by value (two planets by the easier hand first), then the score reached; in its own tie the status quo goes where what it keeps puts it (D8): leaving first (the money it keeps is spent in the shops ahead); skipping a pack above the shop's buys and a held consumable's use (it keeps what they spend) and below the pack's picks worth more by value, since 2026-11-14 (gap 32: the pack's cards are gone once it closes and its price is paid, so against a pick the skip keeps nothing, also against one that sells a joker to make room, both boards valued (a sale alone can wait for a later shop: leaving wins that tie), and the best estimate leads, as a race's leader does, unless the pick leaves less money (Wraith), which it keeps; a joker that grows from the skip, Red Card, is in the skip's own value; a pick valued exactly as the skip, a tarot with no target worth it or a card not valued, isn't worth more and stays below); a win chance told from none at 3 wins in its rounds (`three_wins`: with none, up to 3 in n can't be ruled out, the rule of three; with 1 or 2 more): each round's chance in this ante's survival (every blind before its hardest round, and that round with the money's walk; their rounds: the simulations', `now_rounds`) and next-ante survival (a third of the simulations, at least 20, `spec_rounds`) each counted at least that (the survival `analyze_as_given` builds, blind by blind and in its walk loop; `option_value` where an option has none; a round's slope and its part of the error none below it, round by round, so a blind before the boss that is told from none still tells options apart: a round hopeless whatever you pick is then the same factor for every option, so what each leaves you ranks them, the money it spends included, and a lucky round doesn't zero the others; a cut at 1% for every option did, shop_gros_michel_for_mail_in 2026-10-05), and a joker the shops or packs ahead may show adds to a survival or expected-buy estimate only from 3 wins in its own rounds (`measured_p`: 100 at the next ante, 20 for a screened joker). Until 2026-11-19, under 20% this round for every option (`TROUBLE`) the score reached decided, no ties shown, a rule from 2026-10-01, before the survival counted the shops ahead or had a floor: in the bot's runs (Gold Stake, 1,276 shop visits, as each run's own build ranked them) 172 opened in it, and the bot spent by the score reached there (a reroll's best find always above your board's, so it rerolled while it could pay); in the 44 where every rank was under 0.0005 (the bot's log keeps three decimals) the run never got through the ante, in the 128 where one was above it 30% did; of the 30 entered with over $25, 50% got through, and they spent $19 each. The owner's 5 shops in it (8 antes whose blind started under 20%) were all in runs that ended there; they spent in 4 ($2-21). | `advise.rs` `rank_options`, `option_value`, `three_wins`, `clearly_better`, `slope_at`, `SHOP_ERRORS`, `SHOP_TIE`; `advise/compare.rs` `Noise`, `over` | noise and hopeless rounds | the 3% margin's luck: its own error read as the rounds' is (the long run's rounds paired too, a pack's cards, a reroll's); its left-out worth only by closing those gaps (33, 36 (a), the tarot and voucher estimates), each estimate then carrying what it still leaves out (gap 7) |
| A joker that saves a lost round in the shop ranking (Mr. Bones): on the board each option leaves, the analysis's simulation count of chained runs (`sim::chained_through`: each save played on without the copy that made it) through every blind still to come this ante (a round in progress first), then the next ante's Small and Big Blind at their plain sizes (×1, ×1.5 its base) and its boss (any of those the game can draw there, gap 15); each round with what the joker sold or bought adds to it; of the runs that lose a round on score, the share the saves get through, this ante and the next ante among the runs alive after this one (one group of runs each, nothing told from fewer than 3 lost), applied to the option's own losses (`p + (1 − p)·share`, on its survivals with the money walk's finds (`survive`, `survive_next`); labelled heuristic in the note; measured on the shared runs; its own luck isn't in the ranking's error, gap 7); the board an option leaves read from its kind (yours, a sale's, a joker bought's, or without `sell_index` for a full-row joker-creating consumable; Ankh and Hex keep yours; gap 17's walk sees them since 2026-11-29, `BoardChange`) | `advise.rs` `save_lift`, `SAVE_DRAWS` | a save spent once on the rounds ahead, beside what money finds | the save played on in the shop judge (`tests/shop_playon.rs` counts score only) |
| The next ante's bosses read off scores: your board against each boss the next ante can be (`next_boss_pool`), each on a third of the next ante's own count of rounds (that a third of the simulations, `spec_rounds`; so 33 at 300, at least 20: `NEXT_BOSS_SHARE`, a budget), a lognormal for each (`Scores::from_odds`: the spread of its p10 and p90, placed at its simulated chance, at none or a sure pass by half a round), the bosses each as likely, all moved by one shift so the mix gives your board's simulated chance against the pool (at none or a sure pass half a round short, no nearer the target than the bosses' own fits); an option's chance there at a multiplier on your scores is the mix's (`Scores::mixed`), read on a grid of 4,097 multipliers from ×1/3000 to ×3000 (`MIX_POINTS`, a budget: at most about 2e-4 of a chance off). With a boss reroll in hand (gap 13 (a)), the chance at each multiplier with each boss kept or rerolled into the others, whichever reads higher, on the same grid (`Scores::with_reroll`); this ante's known boss against the bosses a reroll can draw instead, each simulated on a third of its round's rounds as the next ante's are (`Ctx::reroll_into`, the same `NEXT_BOSS_SHARE`; 100 at 300, where the voucher's note had 150 each before), read as `from_odds` reads one; one reroll a boss (Retcon's more not counted), a boss rerolled only where the others' average is above it by two standard errors (`SHOP_ERRORS`; each chance's on its own rounds, read no nearer 0 or 1 than 3 wins in them) | `value.rs` `Scores::mixed`, `Scores::with_reroll`, `MIX_POINTS`; `advise.rs` `Ctx::next_bosses`, `Ctx::reroll_into`, `NEXT_BOSS_SHARE` | how a stronger board's chance moves against bosses of different sizes and rules (each boss's fit on its own rounds: its luck shapes the mix and isn't in the ranking's error, gap 7) | each boss's chance simulated on the option's board (its cost: a simulation per boss per option); the fits from the pool's own rounds split by the boss each met (the pick is the setup seed's), so their luck is on rounds the ranking pairs |
| Joker pool: every joker the shops could offer screened on 60 rounds (`screen_sims`) and 100 typical hands (`SCREEN_DEALS`); the best 12 (`rescue_top`) simulated on the full count, best by `rank_value`: win chance gained in this ante's hardest round ×10, plus the best change in a later round's reach (lost or gained; at most +1) ×5, plus the typical hand's gain (at most +5) ×0.1. A later round's reach lost counts in full. With no slot free, the joker it replaces: the next row | `advise.rs` `Options`, `rank_value` | the pool's simulation budget, and a ranking that weighs this ante against the next | the shop ranking's measure (`rank_options`: survive × next-ante survival × long run), as the joker it replaces is chosen |
| A pack's or a tarot's chance at this ante's blinds before its hardest round, where neither is simulated (`rank_options`' survival through this ante; a Celestial Pack is its planets' simulated chances there): read off its scores against yours on your board's scores at each blind (`Scores`, anchored on your chance there), from its reach at the hardest round where it has one (a Buffoon Pack, Judgement); else from the multiplier its chance there gives where your board gets through that round 10% of the time or more (`BEFORE_READ_FLOOR`); below that, from its strength at the next ante's boss. A voucher that changes none of those rounds, a boss reroll and a Standard Pack (its one card more in your deck isn't simulated there: heuristic) play them as your board does | `advise.rs` `BEFORE_READ_FLOOR`, `rank_options`; `value.rs` `Scores::ratio_for` | an option not simulated there | **measured** 2026-11-17 (seed 42, the 20 of gap 7's 55 shops with a blind before the boss under 97%, against the 60 simulated chances there of jokers and planets): from the hardest round's chance off by 0.025 on average where that round is 10% or more, 0.090 below (up to 0.77 at none); from the next ante's strength 0.048 where it's 10% or more, 0.036 below; joined at any cut from 5% to 50% 0.031-0.032 (the reach read, which of the packs and tarots only a Buffoon Pack and Judgement have, 0.030; your board's own chance 0.099) |
| The joker a buy replaces (no slot free): every sale and place raced (`compare::race`, a round lost outright counted) from a first batch of 32 rounds (`SWAP_FIRST`) to the full count (300), at most 6 swaps after 32 rounds, 4 after 64, 3 after 128 (`SWAP_BUDGET`; halving from all of them where that keeps more), still in at the cap reported as ties; a sale's places that play the first batch the same are one; this ante's blinds before its hardest round (for a joker on offer), the next ante's boss and the strength there on draws of their own (`BEFORE_DRAWS`, `NEXT_DRAWS`, `STRENGTH_DRAWS`: the measure multiplies them, as `rank_options`; a save spent on a blind before that round gone for the rounds after it), a loss at the next boss counted at the three-wins floor on each round (`p + (1 − p)·floor` on the mean, a little above `rank_options`' `max(p, floor)`), the strength under the square root on each round (a little below the root of the mean); this ante's rounds lost counted at the chance told from none (`SwapRound::value`, `three_wins` of the race's rounds: the blinds before its hardest round as one, a loss at any of them counted once, where `rank_options` floors each on its own, gap 7; that round on its own; `p + (1 − p)·floor` on the mean, as the next ante's), so where no swap gets through what each sale leaves decides, its money included, ties shown as anywhere (until 2026-11-19, under 20% this round for every swap of the first batch, `TROUBLE`, the score reached decided, no ties shown: a joker that scores nothing, a money joker, was sold before any other, as its sale costs no score); a save spent on this round leaves one for the next ante's boss only with a second copy (`Board::round_saves`), in the race and in `swap_measure`; the screen's removal measure the same in expectation for a joker the shops ahead may show (`swap_measure`, the pool's screen and the outlook; a round lost counted at the floor there too, on every full board: until 2026-11-19 at nothing outside trouble, so a removal that leaves the hardest round nearly lost now reads closer to the others and the long run decides more, which moved the joker a find replaces, or its place, on two fixtures: `flush_wins_now`'s outlook, the Flushes style replacing Constellation, not Erosion, its reach 0.81 → 0.64; `house_facedown_spades_flush`'s pool and rescue list, a find in Stuntman's slot now put rightmost, its reach 0.38 → 0.45). Not counted: the survival money left adds (the sales differ by a sell value, counted in the long run), money past the planet-level cap (`Spending` is built after the pool: a money joker's income buys nothing there, for a buy as for a sale) | `advise.rs` `evaluate_candidate`, `shop_measure`, `SwapRound`, `swap_measure`, `SWAP_FIRST`, `SWAP_BUDGET`, `BEFORE_DRAWS`, `NEXT_DRAWS`, `STRENGTH_DRAWS`, `three_wins` | noise and cost | every swap on 1,600 rounds against the pick |
| Perishable gone by Ante 8 if its rounds < 3 × antes left; Gros Michel breaks 1 in 6 a round | `value.rs` `lasts`, `advise.rs` | — | game source (exact) |
| Full-row joker-creating consumables (Judgement, Wraith, The Soul, and The Fool copying one; `card.lua` `Card:can_use_consumeable` requires `#jokers < limit` before use): commits to selling the single weakest eligible slot-freeing joker (`weakest_swappable` = `Ctx::removal_rank`, the same pick as the pool screen: perished first, excluding eternal, Negative and charged Invisible Joker; does not race all eligible sales, omits `Ctx::before`, `Spending` and `past_cap`) before seeing the random joker created, naming it in `sell_index`/`sell_key` and the note (`c_fool` keeps `sell_index`/`sell_key` `None` because it creates the consumable first). Valued on the replacement pool against `LongRun::replace_base(s)` with `without_p`/`without_reach`/`without_hz` and `LongRun::sold_now(s)` as the dud floor (`c_wraith` also charges the wiped sale proceeds to `$0`); `c_wraith` reads Rare jokers from `rs.pool`/`pool` without re-simulating them; `c_soul` projects the 5 Legendaries uniformly for full-row and free-slot boards; gated off in `quick_blind` | `advise.rs` `RowCreateSale`, `weakest_swappable`, `build_row_pool`, `tarot_values`; `value.rs` `replace_base` | single committed-sale pick (`removal_rank`, no swap race) | racing every eligible sale when a fixture shows `removal_rank` picks the wrong sacrifice (e.g. rental rent vs score contribution) |

## Retire list

Narrow rules still in the code, each to be replaced by its stage's general mechanism. Don't
add to this list's kind; remove from it.

| Rule | Where | General replacement |
|---|---|---|
| `kickers_matter` list (the jokers and the boss that read unscored kickers) | `sim.rs` `kickers_matter` | game facts: move to `data/` or the engine; or work out what to keep by scoring with and without a card |
| Played cards ordered with Glass and Polychrome last (`sim::arrange`; a face-down card by nothing), the order the engine's arrangement starts from and falls back to | `sim.rs` `arrange` | the engine's arrangement from the cards in a fixed order (the fallback then matters only where an effect reads a card's place: gap 19) |
| The engine's arrangement keeps a face-down card in its place among the scoring cards and takes it as doing nothing (most cards add only chips), in its choice and, where the maps aren't exact, in the check of that choice | `engine/score.rs` `Ops::best_order`, `score_arranged` (`Pass::mask_down`) | an order chosen over what the card could be (the draws), with what you know of it (under The Mark a face card) (gap 25 (h)) |
| Constellation grows from planets in several places (debuffed or not) | `value.rs` `add_planets`, `spend_once`; `advise.rs` Meteor tag (a Double Tag's copies of it too, since 2026-12-05: the same rule, not a new one), `grow_constellation`; `sim.rs` `Use::apply` (a planet used in the simulated round) | a planet used as an event in `engine::RunEvent`, applied by `Board::after` (`xmult_from`), counted through `Gain::planets`; `bought_event` then compares what money buys by measured value, not Mult per dollar |
| A short perishable's price dropped from its value | `advise.rs` (`long_mult = 1 + unlock`) | `LongRun::value` with its price |
| What a joker adds to a round (hand size, hands, discards) as a table (its `add_to_deck` effects, taken back by `remove_from_deck`, which the save's `round_resets` holds once it's yours; the `setting_blind` context is the engine's, `Board::at_blind_set`, set on each fresh round from the board played, after the boss's own rule: card.lua `calculate_joker`, checked 2026-10-19 and 2026-10-27; the jokers that context makes give theirs through this table, none while debuffed), and Turtle Bean's shrink by name | `engine/joker.rs` `Joker::round_mods` (read by `advise.rs` `apply_mods` and `Board::at_blind_set`), `value.rs` `long_spec_for` | the center's config in `data/` (`h_size`, `d_size`, `extra`) as game facts; a fading joker's state projected as growth is (`value::Growths`, `grow_antes`) |
| A fresh round's blind beside `fresh` (`RoundStart::blind`, `disabled`: ignored on a round in progress, whose board has its blind), named again by `Spec::blind_key`; and `RoundStart::hands_on`, two of the three numbers `Board::at_blind_set` sets, next to the hand size before it's set (`value.rs` `lr.round` once paired them) | `sim.rs` `RoundStart`; `advise.rs` `Spec`, `fresh_round`, `boss_reroll_option` | a start that is either fresh, with its blind, or in progress (an enum), the spec reading the blind from it; callers read what a round is played with off `at_blind_set`'s start |
| Chaos the Clown's free reroll a shop found by its key (`j_chaos`) | `value.rs` `money_walks`, `tests/shop_playon.rs` | a joker game fact for the shop's free rerolls in the engine or `data/` (state_events.lua `new_round`: `free_rerolls` = how many are held) |

## What strong play does

Lines experienced players know win, each with what the simulation needs to find it on its own,
where that stands, and the check that would show it. They aren't rules (nothing in the code
branches on them): a line blocked by several gaps moves those gaps up, and a line with no gap
behind it is a blind spot nobody has written down yet.

- **Small hands over and over to grow jokers that grow when hands are played** (Ride the Bus,
  Square Joker, Runner, Green Joker: Pair is the hand you can always make). Needs a joker's
  state at the round's end in the round's value (since 2026-10-14: Best play plays for it,
  e.g. a 4-card hand that doesn't win yet with Square, a lone card with Green Joker while the
  round stays safe; and the simulated player at its finish, in its look-ahead and, since
  2026-10-17, in a play that doesn't win when it costs no pace), and the player's digs playing
  for it, with growth measured from what it plays (the projection's, since 2026-10-17, from
  rounds played to the round's goals). Blocked: gap 18 (the policy's digs and junk hands, a play
  that gives up pace for growth, a joker replaced by Ante 8 worth nothing before then). Check: on `player_values`' growers board the player
  plays more hands with no face card scored than on the same board with Ride the Bus taken off.
- **Retriggered ×Mult on one card** (Photograph + Hanging Chad, Idol + Sock and Buskin, Baron +
  Mime on Steel Kings, a Red Seal Glass or Polychrome card). Scoring is exact: each trigger
  applies the card's ×Mult and the jokers that read it again (`engine/score.rs`, `PlayRepetition`
  and `HeldRepetition`), tested one joker at a time (`engine/tests.rs`), not the pairs. Building
  toward it: two jokers on screen are one option bought together in the shop since 2026-12-05
  (gap 23: Photograph + Hanging Chad on I6XKKH65 a2-r3 first); a partner you'd find later is
  worth only a generic stand-in (gap 27). Not measured: whether a consumable's target search
  puts the Red Seal or the edition on the card that leads. Check: an engine test per pair
  (Photograph + Hanging Chad on a lone King is ×8), and the shop on a board with one of the
  pair owned ranks the other first.
- **Glass and Steel against the last bosses** (their ×Mult doesn't care which hand you can
  make). Needs the bosses ahead in the rounds a deck change is valued on. Blind spot: the
  projection plays rounds with no boss rule and no target (`value.rs`, `long_spec`);
  gaps 12 and 13 cover the target and the horizon, not the bosses. Check: Justice on a card is
  worth more to a deck facing The Eye or The Psychic than to one facing plain rounds.

- **Early, buy only jokers that clearly help; money and interest first; skip a blind for an
  economy tag** (the owner, 2026-10-30: "what is worth buying and keeps me afloat", "rarely
  about the combos because most jokers are not even good enough on their own"). Needs a
  joker's price weighed against what the money does held (interest, a better joker later) to
  the run's end, near-ties not decided by noise, and skip-or-play with the tags held read.
  Since 2026-10-30 the money's walk pays rent. Blocked: gap 7 (ranks near zero decided by noise:
  in the 2026-10-30 bot series 6 jokers bought and sold again in the same shop, e.g. Card Sharp
  $6 → $3), gap 16 (rent in the long run: since 2026-11-16 it costs the finds of a board
  with slots to fill, still only planets on a full one, and the sell-later floor holds a
  rental at ×1.00; a third of the bot's joker buys are $1 rentals, the owner's 14%), gap 36 (a) (money past the cap), gap 21 (held tags in
  skip-or-play: Anaglyph's Double Tags, counted since 2026-12-05); and the bot skips no blind and uses no tarot (queued).
  Check: the bot's money by ante against the owner's ($8 against $25 at Ante 3, 2026-10-30)
  and its same-shop reversals, both on paired series.

Endless play (past Ante 8) is out of scope (the question above is winning the run); it rewards
the same retriggered ×Mult.

## Known gaps

Each numbered gap is something the advice is known to get wrong or leave out; the number stays when
the gap closes. A gap's *In play* line says what it looks like at the table; the rest is for whoever
works on it. `tools/status.py` lists every gap with its fixtures and the queue's cards on it.

**Where things stand** (kept current with every commit that changes it):
- **Now: the simulated player (gap 6),** in steps, each judged by the player benchmark and the
  oracle (D9) and the history check (D12). 1. The last hand digs while a discard is left (done
  2026-10-10). 2. Dig plans for Two Pair from a Pair and a Full House from Three of a Kind (done
  2026-10-10). 3. Pace by playing on: each later hand the best play again on the board the one
  before leaves, the game's own step but The Eye's ban (done 2026-10-11; the Goad fixture keeps its Bonus Gold 3).
  What's left of gap 6: later hands taken as the cards held again (behind the over-counts under
  The Eye, Card Sharp and Ride the Bus with 1 discard; dealing them from the draw pile instead
  was tried and rejected 2026-10-11, below: the pace must judge the hand you hold, so its later
  hands must depend on it), the Goad-like boards' gap of 14 with 3 discards, growth that depends on
  which cards are played (gap 8), each chase branch's own growth (made, failed, stopped), the
  last hand's fallback discard still unvalued (held_1h3d's loss since the last hand is weighed
  by reaching the score needed was the held cards' 4 draws, closed 2026-12-02: 16 draws there;
  the one-hand oracle gap 9.2 → 3.4 on average since 2026-10-29), before the last hand most of the
  oracle's corrections are the estimates ranking moves wrong (2026-12-02; a measure of the chance
  to get through there measured as not worth it); a free junk hand banked before the hand that
  wins, measured on its fixture and closed (gap 34, 2026-12-03).
- **Done 2026-12-16:** gap 37's order fixed as its outside review found it: a copy joker's order
  for a hand chosen on what you see before pressing Play (a face-down card doing nothing, The
  Hook's discard not yet made) in Best play and every simulated round alike, a copy's better
  resting place named again ("if Blueprint isn't moved each hand"), no order under Amber Acorn,
  and Best play's order after a sale mapped to your row (it had crashed the analysis on a
  Verdant Leaf board). No Best play pick or top shop pick moved on the copy boards; 100 of 535
  saved copy states outside a blind and 17 of 95 in one now name a resting move.
- **Done 2026-12-13:** the jokers' order chosen per hand for a copy joker, and a blind's board
  valued on the order found (gap 37): each hand is scored with Blueprint or Brainstorm moved
  beside the joker worth copying for it (the simulated rounds and Best play; the order search
  ranks each order on its hands scored that way, ties to the order worth most as the jokers
  rest), and Best play names an order for its play where your row scores it less ("Before
  playing, set jokers"); in a blind the order search runs too, but under Amber Acorn. On the
  history check (129 states) 3 Best play picks moved (1 better, 1 tie, 1 unclear at +0.6%),
  none of 144 shops' top picks; on the owner's Blueprint boards (95 in-blind states) 27 moved,
  8 better, 0 worse, and 3 of 31 copy shops, 1 better, 0 worse; of 174 shops (the 144 judge
  shops and 30 offering Blueprint or Brainstorm) 2 moved, each a Brainstorm you can't afford
  ranked above the same first affordable pick. The cost is on boards with a
  copy joker, yours or one an option adds (on the owner's copy boards +88% a hand in a blind,
  +143% a shop; on the default set +1% and +7%): the queue's "Copy-joker boards' analysis
  time". Left: the queue's "What's left of gap 37" (the bot follows the order per play since
  2026-12-20).
- **Done 2026-12-12:** money past the cap as the reviews of 2026-12-10's found it (gap 17, gap
  39): your jokers to swap read as a copy bought in their own place (`LongRun::swap_ratios`, not
  `l0` with its stand-in past the slots) and an option's joker not counted twice; no slot the
  row doesn't have; a perishable full row swaps your jokers that last and reads the perishables'
  slots free (heuristic, labelled); `past_cap`'s curve walks your row; a tag's joker off the
  next ante's chance. On 173 shops and packs (money past the cap, $30 over the interest cap: 144 on a full row, 29 with a free slot) 8 top picks moved, all in the 3 runs with a perishable full row, 7 of them on a row where a joker runs out (the running-out heuristic) and N2ELPHBR a4-r12 (reroll → sell Chaos the Clown) on one where none does, through the swap's unit; it judged −0.055 ± 0.033, the one leaning worse, with a walk that keeps a sold Chaos the Clown's free reroll under it (the queue's (ae)): judged 1
  better, 5 within two standard errors (summing +0.001), 0 worse; 2 at a Standard Pack the judge
  doesn't play (N2ELPHBR a3-r7 the pack below leaving, LVZ4W3KB a4-r9 a reroll below the pack:
  money past the cap reads more where the perishables' slots read free, so what spends it reads
  lower). On the other 121 full rows with money past the cap (with the 144, all 265 full rows' shops
  and packs with money past the cap before the win ante in the owner's history), 1 moved (N2ELPHBR a4-r12 again, within two
  standard errors, +0.002). Of 54 blind selects with a Rare, Uncommon or Buffoon Tag and 64
  full-row ones with money past the cap or a money tag, 5 verdicts moved (all among the first),
  2 toward what the owner chose (all 5 played) and 3 away, the 3 an Uncommon Tag's skip read
  higher at the next ante (no judge of either); on full rows money past the cap reads more on
  both sides (EH6FFRAK a7-r16's skip 1.51 → 2.02 By Ante 8); no fixture's pick moved. Shops +0%
  on the timing set, +3% on 8 perishable full-row states. Left: `l0`'s stand-in past the slots
  for its other readers (the queue's "Your board's baseline on a full row holds a typical find
  past the slots"), the perishable row's option read with no sale (the queue's "What's left of
  gap 17", (ab)), Throwback's growth on the tag's joker (gap 39). Since 2026-12-13 your joker's copy grows as `l0` grows yours, not as a pool joker (the independent review: a growing joker of yours read flat): on the 166 full-row shops and packs with money past the cap before the win ante and a joker that grows or changes in round (not eternal), 0 top picks moved (a third, FIPKWV7K a5-r13's Pluto → Hieroglyph, unjudged); on the 51 full-row blind selects with such a joker values moved on 14 (by at most 3%), 0 verdicts.
- **Done 2026-12-11:** an eternal joker on offer charged for the slot it holds for good (gap 27,
  `LongRun::slot_held`): its By Ante 8 read against the k-th weakest joker of a strong Ante 8
  board (measured on the owner's late shops, 13 runs), as a single, in a pair and in its sale
  race; your first eternal unchanged. On 42 eternal shops 11 top picks moved off the eternal, the
  second to fourth weak eternal, mostly at Ante 1-4: judged 0 better, 5 within, 2 worse to the
  next ante's boss, which can't see the slot's cost; the owner's buys hold. Over whole runs
  unmeasured: the queue's "Does keeping a slot open repay the survival it costs?". Left (the queue's
  "What's left of gap 27's eternal slot"): a strong eternal you hold counted as a weak slot, the
  pool's finds never eternal, open-pack picks unjudged.
- **Done 2026-12-10:** one estimate of what money buys (gap 17): its walks start from the
  board the choice leaves with your jokers to swap (skip-or-play's skip side from the board the
  skip leaves, `Spending` from the row each option leaves, the money tarots' win chance by the
  shop ranking's own walk); a full row reads a slot it doesn't have only where none of your
  jokers can be swapped there. 4 of 221 reached shops' top picks moved, each judged within two
  standard errors of the base's (summing −0.012; whether inside the tie band not recorded), 5 of 57 skip verdicts (3 toward what
  the owner chose, 2 away: ARQU9E56, BAVANG15) and 10 of 29 with a tag's joker, all toward
  playing (the owner played 40 of the 45 blind selects with any tag rerun on the final code, so their
  agreement says little; no
  judge of either); shops −3%. Left:
  `LongRun::past_cap`'s curve, skip-or-play's money past the cap on your row (the queue's
  "What's left of gap 17", (l)-(aa)).
- **Done 2026-12-10:** next-ante survival plays a voucher's hand, discard or hand size (gap 12:
  Grabber, Wasteful, Paint Brush and their upgrades at the next ante's boss, as a joker bought
  is); on 66 of the owner's shops and packs with one on offer, 8 top picks moved to it, judged
  (12 trials a policy, half the judge's default) 2 better, 0 worse, 4 within (one of them a
  state where every branch read 0: the judge saw nothing there), 1 not judged, and 1 (an open
  pack's) played as the screen doesn't offer it (the queue's "An open pack's screen"). The shop judge
  plays these vouchers too. Paint Brush still never leads (gap 12).
- **Done 2026-12-05:** a full row's money finds take a joker of yours off once (gap 17 (b)):
  each find given back the joker its own simulation replaced; on 12 full-row shops no lean of
  its own found against the judge, to within about 0.06 (`money_finds`); of the 4 moved picks on
  67 full-row states, 3 judged within two standard errors (sum −0.014), 1 not judged (a
  voucher). Its outside review's fixes, 2026-12-06: a joker of yours taken off costs its share
  in next-ante strength too (the queue's gap 17 card's (f)), a find the walk replaces sells, and
  the bar's unit is read where a buy goes; the bars tried again under the reroll caps chosen
  were tried and not kept (gap 17, "Done 2026-12-06").
- **Measured 2026-12-05:** a joker's future partner (gap 27): stand-ins drawn from the pool
  by their odds model a player who doesn't choose (not the fix); the best partner bought once
  seen moves a joker on offer's long ratio past leaving's on about 5 of 173 owner offers, named
  combos (Photograph with Hanging Chad, Mime with Baron), for about a sixth more shop time. Not
  built: past the shop judge's reach; parked as its own card.
- **Done 2026-12-05:** two jokers on the shop's screen bought together as one option (gap 23:
  the sales that make their room raced, valued on the board both leave); of 34 shops showing
  two the money pays for, a pair ranks first on 3 (judged 1 BETTER, 2 within, one of those
  not yet reliable: it sells Chaos the Clown), I6XKKH65's Photograph + Hanging Chad among them. Left: the parked card "What's left of gap 23"; gap 27
  (a future partner) its own card.
- **Done 2026-12-03:** a joker's counter counts by Ante 8 as progress toward its next step
  (gap 18: Yorick's every card discarded a 23rd of its next ×Mult); the hands' times played
  (Supernova, Obelisk's lead) measured and left for the projection to carry them (gap 8's
  unprojected growers first).
- **Done 2026-10-11:** the search budget's first cut (gap 1): the budget halves many moves
  instead of cutting them to 48 on 32 rounds, and nothing is shown equal on rounds all worth
  nothing.
- **Done 2026-10-12:** late-ante speed, part 1: a simulated round about 40% cheaper (a scoring
  pass skips the contexts no joker on the board answers; playing on's later hands search only
  the plays a full search left unbeaten in chips and Mult, `later_best`); an Ante 7 shop
  analysis 112 → 60 s, an Ante 8 quick pass 2.5 → 1.8 s, every benchmark win rate, oracle gap,
  snapshot and history pick unchanged. The logged 20-60 s quick passes were mostly a busy
  machine (the same states take 1.5-5 s alone) and 10-12-card hands. Part 2 so far: the
  shortlist starts from the decision's own search (a round 16% cheaper again). Measured and
  dropped: work handed out item by item to the threads (they were already busy; put back
  2026-11-09 where items cost unevenly, gap 20), fewer
  simulations (300 → 100 saves 13%: the long-run values have budgets of their own), a shop
  quick pass first (still ~30 s: the joker pool and By Ante 8 come before it), an exact cache
  across analyses (money is part of every board: nothing repeats once it changes). Then the
  tarots no option takes as its own value screened (`TarotBudget`): ~20% of a shop.
- **Done 2026-10-14:** playing for a joker's growth, part 1 (gap 18): a round's value counts
  what its hands and discards leave the jokers a round changes, so Best play plays a 4-card
  hand for Square, a lone card for Green Joker or to spare Obelisk while the round stays won;
  49 of 284 saved picks moved, 35 BETTER, 8 tie, 6 unclear, none worse (the judge shares the
  valuation); quick passes no slower.
- **Done 2026-10-14:** playing for growth, part 2 (gap 18): the simulated player finishes with
  the winning play worth most and looks ahead at a growing play and at keeping the cards that
  pay at round end, paired; `player_values` (boards with fixed round goals) measures it: the
  round's value up on 9 of 10 rounds, win rates up on the seal boards, a round 3-13% slower. A
  fixture's expectation waited on gap 34 (D14, `pending_expect`) until its line was measured
  worse (2026-12-03).
- **Done 2026-10-15:** The Hook in the estimates (gap 15): the engine's `score` runs its
  discard; an estimate averages the pairs it could take, "surely wins" reads the costliest.
  Three Hook boards in `tests/player.rs`: win rates up on held cards (+8, +12 points with 1
  discard or 1 hand), the gap to the oracle 85.0 → 80.5 over the nine, two boards lower (gap 15);
  every other board the same; 3 of 341 saved picks moved (1 BETTER, 2 tie); a round on a Hook
  board whose jokers read held cards costs about twice as much.
- **Done 2026-10-16:** The Hook's two lower boards (gap 15): a junk hand played to dig loses
  held cards to the Hook, which the chase now counts (growers_hook played twice as many junk
  hands); a held card is measured against a card drawn from the pile in its place, over the
  sets the Hook could take. Over 20,000 rounds against the player
  before the Hook: held_hook +3.5/+12.0/+13.5 points, enhanced_hook +0.3 to +1.5, growers_hook
  −0.5/−0.4 (gap 8: its discards' Green Joker Mult); held_hook 4h3d's drop was noise. Every other
  board the same; 3 of 367 saved picks moved (2 tie, 1 unclear). Tried and not kept: the same
  drawn-card measure without the Hook (gap 15): the held boards lost 2.8-8.0 points, as a keep
  is all or nothing and a card that only guards Raised Fist's read blocked the dig.
- **Done 2026-10-16:** a dig plan scored in the hand it's completed in (gap
  15): when the score reads held cards, its completion and the hand its dig leaves hold the
  dig's leftovers and cards drawn; cards held back for their held value take dig slots on every
  board. Over 20,000 rounds: held +4.2/+4.6/+2.6 points, held_hook +16.9/+5.9/+10.5; two scratch
  boards lower (Raised Fist 4h1d −1.7, Blackboard 1h3d −0.8: the chase's optimism, gap 6). The
  drawn-card held measure on every board and a keep weighed against the dig were measured and
  rejected.
- **Done 2026-10-17:** the projection's growth in rounds measured (gap 18): the jokers a
  round changes grow or fade by Ante 8 as 16 runs of the simulated player's rounds leave them
  (`value::Growths`), not by a table; a joker the runs use up doesn't last. No fixture's Best
  play moved; 6 of 136 saved picks moved (1 BETTER, 4 tie, 1
  unclear within noise; the judge shares the valuation); a shop analysis 0.1-0.4 s slower, a
  quick pass ~0.1 s. Pool jokers that grow now carry their measured growth (Obelisk on a run
  whose most played hand is High Card ×1.10 → ×3.34 by Ante 8; Wee and Runner lower, Square
  and Castle higher than the table). Ride the Bus can now be replaced (below).
- **Done 2026-10-17:** the simulated player's plays that don't win weigh growth (gap 18,
  `spare_instead`: a play that grows the jokers more, when it costs no pace, on 16 paired
  futures), and your jokers' growth measured again on runs played to the round's goals (the
  second pass, `played_for`). `player_values`: Spare Trousers +0.012/+0.018 of a round (win
  +1.1/+1.7 points), growers +0.001, nothing worse; the benchmark and the oracle gap unchanged
  (no goals there); 2 of 136 saved picks moved, both Ride the Bus states now playing a junk hand
  with no face card instead of discarding (ties, +0.4%); no fixture's Best play moved. A quick
  pass on the saved states with jokers a round changes: median +14% (the second pass 0.07-1.7 s,
  most at late antes), the fixture's 2.4 s as before. Ride the Bus on `ride_the_bus_queens_dig` stays at +1.1 by Ante 8 as played for,
  replaced: on that flush board its resets are the flushes' price.
- **Done 2026-10-17:** Best play's round values what it leaves in this ante's blinds still
  ahead (gap 18/28, `value::Ahead`): the Big Blind and the boss played one after another from
  the board it leaves, for the jokers' numbers (a step up, a step down, a fall to none; the
  share multiplied with the Ante 8 worth), a Blue Seal's planet, a dollar and a card worth
  drawing, each share counted where the paired runs show it.
  `ride_the_bus_queens_dig`'s expectation restored (the Queens kept out of the dig); 6 of 136
  saved picks moved (2 BETTER, 2 tie, 2 unclear within noise); a quick pass 0-6% more CPU,
  21-44% where a grower is now played for.
- **Done 2026-10-18:** what a round leaves in this ante's blinds still ahead combined in the
  odds (gap 18): each joker's, planet's and dollar's change a shift of the log-odds, placed at
  one chance, your board's with what the shops before the boss add (as the shop ranking counts
  them; the quick pass as before), the shifts added and the Ante 8 factors multiplied, so
  several resets no longer floor a won round at nothing and growth never passes a sure pass
  (measured against the joint runs on 43 saved states). One fixture's pick moved
  (`ride_the_bus_queens_dig`, still keeping the Queens, tied with the old pick); 3 of 139 saved
  picks moved (1 BETTER, 2 tie); no measurable cost.
- **Done 2026-10-18:** every change in the blinds ahead measured on a board carrying the shops'
  find (gap 18): every score ×x, sized shop by shop on the boss alone to the shop ranking's
  estimate, then to at least 10% on the chain, so no change is moved from one chance to another
  (on 35 lifted saved states the transport was off by 0.084 of a round, the find's shape
  0.039). One fixture's pick moved (`ride_the_bus_queens_dig` plays a Queen again: its chain is
  97% with the find; the owner's line waits on The Pillar's rule, gap 15); 3 of 139 saved picks
  moved (1 BETTER, 1 tie, 1 unclear +0.30% ± 0.41%), all quick passes on boards below 10%;
  CPU within noise on 8 in-blind states (a quick pass −8% to +8%, a full pass −4% to +3%).
- **Done 2026-10-18:** the money in the blinds ahead measured as the other changes are (gap
  18): your board carrying the shops' find for $10 more against the find, each blind's
  multiplier raised from where the find landed by what $10 more adds to the shops' lift (with
  one blind ahead the chance that gives, with two the runs, read off the points the find's own
  search tried), so it's no longer read off the estimate's slope at another chance: on 35
  saved states off a 1,200-run find by 0.021 of a round per $10, against 0.044 before (0.076
  against 0.20 below 30%, near the floor; with two blinds ahead about the same, 0.018 against
  0.019). No fixture's pick moved; the 139 saved picks the
  same (quick passes: no shops counted there); CPU within noise (with one blind ahead no runs,
  with two one set more).
- **Done 2026-10-22:** the counters a round leaves the jokers counted in the blinds ahead (gap
  18): Loyalty Card's place in its cycle, Yorick's discards, Seltzer's hands left, each value
  the round can leave a shift of its own, so the hands a round takes land Loyalty Card's ×4 in
  the boss or off it (on a marginal test board 0.41 against 0.09; the saved Loyalty states all
  get through their boss whatever the phase). No fixture's Best play moved (none holds a
  counter); 0 of 136 saved picks moved (14 of them from runs with Loyalty Card or Seltzer); a
  quick pass on saved Loyalty states 4-5 sets of runs more (Best play's goals +0.1-0.6 s).
  Left in gap 18: Yorick's count by Ante 8, the reference at a counter no won round leaves, the
  simulated player's look-ahead one hand deep for a counter.
- **Done 2026-10-22:** the simulated player's sparing play judged by the round played on
  after it (gap 18, `line_pace`: the play once, then the policy's best play, as the pace plays
  every decision, not the same cards every hand), and the finish's look-ahead to growth counting
  what winning now takes off the jokers (a reset playing on spares). `player_values` Spare
  Trousers +0.0031/+0.0035 of a round, the rest unchanged; no fixture's Best play moved, 0 of
  136 saved picks moved; a quick pass as before but `ride_the_bus_queens_dig` +17-20%. Replaces
  PR #10 (measured, not kept: gap 18). `psychic_kings_zero_score` stays pending: its moves are all within the tie
  margin, and 7 of its 11-12 resets now come where the round is behind pace on the policy's
  play too (the target test, a cost budget).
- **Done 2026-10-24:** over-buying in the shop measured on the owner's Gold Stake runs that
  ran low, against leaving by playing on (gap 17, `tests/shop_playon.rs`): not there. Joker
  buys and Buffoon packs ranked first were right (+0.18 and +0.04 of the bosses' joint chance),
  the top rerolls a wash that costs $3. Gap 17's fix tried three ways and not kept: the money's
  finds lean high (the best of every draw, read off the screen's chances), so they come first.
  The bot buys only what clears keeping the money by the ranking's noise and sells by place.
  (Superseded 2026-10-26: the finds' lean wasn't the screen's but how the money was spent, gap 17.)
  (Reopened 2026-10-29: the play-on judged to the next ante's boss only, which can't see interest
  paid over Antes 4-8, and from the owner's money; 25 bot runs at 6dd28fa spent to a median
  $3.5-5 at Antes 2-4, half their shops under $5, so "not there" isn't shown. Found 2026-10-30:
  rent, which neither the play-on nor the money's walk charged; the walk's part done, below.)
- **Done 2026-10-24:** the joker a buy replaces chosen by the shop ranking's measure (gap 36):
  every sale and place raced on the same rounds (`shop_measure`, one function for the shop and
  the race; Mr. Bones' save counted in the race), ties reported, the by-name sell rules and the
  second long-run pick retired, a Negative joker never sold to make room (gap 33), the
  projection's own swap and the floor judged with the money. On 32 saved full-slot shops (the
  owner's runs with money jokers, Cartomancer or growers) 167 of 398 sales moved (43 with the old
  sale among the new ties); whatif on 2,000 rounds over 92 of them: 26 old sales were of a
  Negative joker (not allowed), 21 better on this ante's and the next boss, 38 the same, 7 lower
  there and traded for the long run (3 with the old sale tied). Fixture
  `shop_golden_kept_by_name` (Golden kept by name cost 20 points at The Eye). 2 of 135 saved
  Best play picks moved (1 tie, 1 unclear within noise): the long run's values moved under them.
  A full 8-slot shop as before (51 s); most saved shops 10-40% slower, a few up to 80%, one Ante 7 shop 2.2×
  (The Hook with Raised Fist kept, the joker the measure keeps). Left: gap 36 (money past the
  cap, Mr. Bones' save in the shop ranking).
- **Done 2026-10-25:** a joker's money is the round's as the game pays it (gap 36): measured on
  the same rounds of this ante's plain blinds with and without it (scoring, discards, the
  engine's round end with every `calculate_dollar_bonus`, hands left), carried as income; the
  income table (`income_per_ante`) retired. Left: gap 36 (money past the cap, this ante's rate,
  Matador).
- **Done 2026-10-25:** a joker can be let go for money, in the projection and as a shop option,
  by the same measure (gap 33): the projection's keep-or-let-go (`Fate`) tries selling outright
  too (no find, its slot left empty; a Negative's only way, its slot gone with it), a let-go
  joker's sale counted once (less a typical find's price for a find, `find_price`), and the find
  a replaced joker leaves is now held in the slot it was chosen in (it went back to the joker's
  own place: on `shop_next_ante_hopeless` Mail-In's find leftmost cost l0 9%); in the shop,
  selling each sellable joker is an option (`sold_now`: its rounds without it, its sale, a
  round's rent and money where the projection lets it go anyway), ranked like every option,
  leaving first on a tie (D8). A Negative's slot also goes when it runs out or is used up, and
  comes with a Negative bought; what a sale does that isn't modelled is said (Diet Cola,
  Invisible Joker, Campfire). The owner's 1,131 saved shops with a rental: whatif on 2,000
  rounds kept every sampled rental as right this ante (selling Misprint 98% → 2% at a Big Blind,
  Swashbuckler 90% → 85% at the next boss; fixture `shop_negative_rental_swashbuckler_kept`).
  On the fixtures Best play moved on none; sales rank above leaving on three (a perished Half
  Joker; Faceless Joker and Mail-In Rebate, let go anyway, $2 lifting the next ante's survival:
  gap 17's finds); orders moved on two (`burglar_banner_no_discards`: a band edge, Baseball
  Card's long run −5%; `shop_golden_kept_by_name`: Grabber ×1.46 → ×1.40, tied with the reroll
  now, the find's price keeping Superposition, Swashbuckler and Droll on the projected board,
  before it a $2 margin let Wrathful Joker go on another fixture and moved Business Card 11%: the
  line is exact); 2 of 135 saved
  Best play picks moved (a tie; −1.07% ± 0.55% unclear on a face-down discard at The House, from
  the replaced jokers' net money in the round goals). Left (ties by paired differences: done 2026-11-13, gap 7; keep-or-let-go jointly and by noise: done 2026-11-27, gap 33):
  only this ante's hardest round read.
- **Done 2026-10-27:** The Pillar and Verdant Leaf in the simulated round (gap 15): one port of
  `Blind:debuff_card` in the engine, The Pillar's cards played this ante read from the save and
  carried from round to round, Verdant Leaf's sale made by the simulated player (and before Best
  play's moves). 38 of 103 saved boss chances before The Pillar moved by more than 0.02; parity's
  blind setups 532 → 548 of 576; 2 of 135 saved picks moved (1 better, 1 tie). Left: Best play
  weighing its own cards' cost at The Pillar and racing the sale, the boss row chaining the blinds
  before it.
- **Done 2026-10-27:** the money's finds made honest and counted from the board each option
  leaves (gap 17): the money spent shop by shop as a player buys (no hindsight across shops, no
  income spent before it's earned, a debt paid back), a find in a free slot or in place of the
  joker whose loss costs least (yours sold for it, or the one the option buys), the jokers kept
  as score gains added, the walk starting from the option's own chance, scores and slots;
  leaving walks out, a reroll is its money's chain. Against the same money played on, on 25
  saved shops (`money_finds`): this boss 0.036 → 0.018 high, the next ante's boss 0.062 low →
  0.021 high (mean absolute error 0.044 → 0.023, 0.128 → 0.046); the screen's winner's curse
  wasn't there on average. 45 of the 144 Gold Stake shops' top picks moved: 28 judged by playing
  on, +0.11 of the two bosses' joint chance in all (1 clearly better, none clearly worse), 17
  unjudged (tarot packs). Five other versions measured and not kept (gap 17). Left: gap 17.
- **Done 2026-10-27:** the round's start (`Board::at_blind_set`): the jokers' `setting_blind`
  context as the game runs it, left to right (Chicot disabling a boss after the rest, Riff-raff's
  Common jokers drawn per simulated round from the one joker pool, `in_joker_pool`, Marble Joker's
  Stone card carried to later rounds), the Juggle Tags you hold on the next round played (skip-or-
  play's Big Blind skip too), what a joker gives while held none while debuffed. Snapshot: only
  pool candidates now simulated (Riff-raff, Marble) and what reads the pool moved, no top option
  or Best play pick; 0 of 135 saved picks moved; the player benchmark the same on every board;
  parity's blind setups 548 → 549 of 576, nothing new. Ceremonial Dagger and Madness were tried
  and left not modelled: a joker the advice added went at the right end (gap 26, then), where a
  rightmost Dagger ate every buy, and a joker's loss isn't priced (gap 8); both first.
- **Done 2026-10-27:** Mr. Bones' save in the shop ranking (gap 36 (c)): a save is spent once
  for each copy (`Board::saves_lost_round`, the saver dissolves in the simulated round), and
  every option's survival counts the share of lost rounds the saves on its board rescue through
  this ante's blinds and the next ante (`save_lift`, chained runs); the trouble line counts it.
  On the fixtures only `shop_bones_save_counted` moved (Mr. Bones for Gros Michel 7th → 4th,
  0.298 → 0.446, just below leaving's 0.461: this ante 0.60 → 0.84 against leaving's 0.76, the
  next ante 0.57 against 0.61 without Gros Michel); the 135 saved Best play picks and parity
  unchanged; the player bench not run (no bench board holds a saver). Money past the cap
  (gap 36 (a)) tried and parked: the bias it exposed (×0.78 a buy) was read as the policy's
  digs, but the whatif row behind it was a rental's rent (2026-10-28): its cause is open.
- **Done 2026-10-28:** the policy's digs count what their discard does to the round's later
  hands (`dig_board`, `throw_order`, gap 8): win rates up on the Hit the Road and Castle
  boards (most by 5-8 points), the oracle's gap there narrowed; weighing digs by the round's goals measured
  as not paying (the oracle's gap beyond winning ≤ 0.005 of a round).
- **Done 2026-10-29:** a discard's whole step (the count Banner and Mystic Summit read, Green
  Joker's Mult, Hit the Road's Jacks) charged on both sides of a chase: playing on, off pace, is
  charged the fallback discard the policy makes instead (`ChaseRound::spent`, gap 8). The
  `discards` board +0.3 / −0.4 / +1.0 points instead of the −10.4 / −2.5 / −15.9 the dig's side
  alone cost; `growers` +1.1 on 4 hands and 3 discards.
- **Done 2026-10-30:** the money's walk pays rent (gap 17): the rentals on the board each option
  leaves pay $3 at each round's end, before the cash-out's interest (card.lua
  `Card:calculate_rental`), a Buffoon pack's unseen picks at the stake's share of rentals, a
  pack's jokers read with their own stickers; skip-or-play's interest after rent. Found by the
  bot's spend-down to $0 (six broke seeds replayed: 2-3 rentals each by Ante 2). Paired bot runs:
  shops below $0 at Antes 2-4 47 → 14, median money $2 → $8 at Ante 3, mean ante 3.48 → 3.92 (no
  placebo series; by seed 10 further and 4 shorter, a sign test's p about 0.18: suggestive; the
  bot bench paragraph). Best play moved on no fixture and on 0 of 135 saved states; shop
  rankings moved only on boards with a rental. Left: the long run's finds are free and its rent
  stops costing at no levels (gap 16, queued), the walk's own finds carry no stickers (gap 17),
  and money held still below the owner's on boards without rentals (queued).
- **Done 2026-10-31:** face-down cards named by their place and what the sorts show (gap 35):
  "face-down card, 1st from left: ♠ 9 to A", or in an all-face-down hand "the 2nd highest by the
  rank sort", from what you can see or get by pressing a sort button (bar two things the hidden
  card still decides: cards alike, and whether the hand counts as sorted: gap 35); fixtures name one as
  `"#n"`. What the advice decides didn't change; the alternatives shown can (moves that used a
  different face-down card were merged under one label), and a discard lists face-down cards
  last, by place.
- **Done 2026-11-01:** face-down cards known by both sorts, playable, a fresh draw each round
  (gap 25): drawn together as both sorts, their order among themselves and the boss's rule
  allow, anew in every simulated round; every play and discard with them tried, a play holding
  one shown with its score range; a tarot on one valued by its effect on each round's draw.
  Snapshot: only the three face-down fixtures moved (`house_facedown_spades_flush` plays the
  Flush, 0.3% → 5.5%; `mark_facedown_spade_kept` uses The World and keeps the spade, 70% → 99.8%;
  `house_all_face_down_burglar` 61% → 99%, the face-down cards a blind play leaves no longer
  held unplayed all round); the reference search puts every pick within noise of the best (the
  flush state was 57% below on one seed); 3 of 135 saved picks moved (1 BETTER, 1 tie, 1 unclear
  +0.38%); a full analysis on a free CPU 131 → 142 s on the Mark state, 131 → 126 s on the flush
  state (both timings before the review's last fixes, which leave the hot loop alone). Left: gap
  25 (a)-(c), queued; (d) (cards alike: their order and whether the hand counts as sorted read
  from the real cards) and (f) (the fallback's one draw) in one card; (e) reported as not
  modelled.
- **Done 2026-11-02:** every option valued on the jokers as you'd arrange them (gap 26): outside
  a blind your board, the board each option leaves and every board projected to Ante 8 go
  through one order search (`order_search`: the order worth most on 64 fixed deals, times the
  hands the blind's start gives it), the analysis mapping what it says by place back to where
  the jokers sit; in a blind they were scored as they sat until 2026-12-13 (gap 37). Found by the bot selling a
  Blueprint it had just picked (`shop_blueprint_sold_unarranged`: leaving 0.121 → 0.208,
  selling Blueprint 0.323 → 0.084; the top is now selling the rental Fibonacci, as Joker Stencil
  gains a slot Blueprint copies, and the other options' By Ante 8 fell against leaving's own,
  which rose). On 85 sampled shop and pack states (history and bot, the final build) the order
  advice wasn't current on 1, so mostly the boards options leave moved; the top pick moved on 6:
  two Buffoon packs now take a ×Mult pick (Blackboard, The Tribe, 13-16% clear) the long run used
  to score before its +Mult stand-ins, two owner shops are out of trouble on the arranged board
  (Ice Cream 16% clear, a Celestial Pack 3%), two near-ties (0.6%, 2.2%). Snapshot: the top
  option moved on one fixture (the Blueprint one), the ranking below the top on 8 shop fixtures,
  one order advice past 6 jokers (the same +Mult before Blackboard), no Best play pick (its
  numbers on 2, through the long run); `shop_splash_eternal_rental_half_renting` (gap 16) holds
  since. 2 of 135 saved picks moved, both ties, but the history check sees only picks in a
  blind, and the moved shop picks can't be judged yet (`whatif` values the jokers as given:
  queued). A full analysis on a free CPU 106.6 → 108.9 s over 8 states. The engine's change is
  a list and a comment (no parity run); the simulated round is unchanged (no player tier). Left
  (gap 26): plays and ties chosen in the order as listed, `whatif` as given, the gate inside the
  valuation (queued); in a blind as they sit, a copy's discards and round-end money (gap 37's
  card); the Dagger held (gap 8's card).
- **Done 2026-11-03:** the simulated player decides over draws of the face-down cards it holds
  (gap 25 (a), `sim::decide_unseen`): 4 draws by what the sorts show then, the decision most of
  them make; the all-face-down blind dig (rule 2's bend) is gone. Only the three face-down
  fixtures moved, each within its tie band by the reference search (`mark_facedown_spade_kept`
  narrowed to The World used first, keeping its face-down spade waiting on gap 1: the
  reference's best keeps it); 1 of the 4 saved states with a face-down card moved, a tie by a
  judge that half judges itself; the player bench's live boards within noise, every other board
  unchanged; a face-down screen's analysis about twice as slow. The simulated player still
  reads a face-down card in two places: a held consumable on its place (queued, said as not
  modelled) and the Verdant Leaf sale under X-ray Vision (gap 25 (e)). Left: the vote valued
  over the draws and measured on boards it can move, that consumable (queued); (c), (d), (e),
  (f) as before.
- **Done 2026-11-05:** a hand of more than 12 cards takes its moves from its structure with
  face-down cards in it, never reading their stand-ins (gap 25 (c)): the structure, plays and
  discards, read on 4 draws of them, and an all-face-down hand no longer takes only its 12
  highest by the rank sort (rule 2's bend gone). Hands without a face-down card get the same
  moves as before. Unjudged end to end: one built such hand took over 15 minutes an analysis
  (gap 20), and on all-face-down hands of 16 the screen sometimes drops the best blind plays
  (done since: below).
- **Done 2026-11-03:** a charged Invisible Joker is never the sale that makes room (gap 33):
  its copy fills the slot it would free (`Board::slots_freed_by_sale`, the room check of every
  sale made now; the long run's let-go is gap 33's "Left"). On F67C37FV a3-r7
  (`shop_charged_invisible_full_row`) Zany Joker went from "sell Invisible Joker for it" (a buy
  the game refuses) to replacing Hit the Road, below leaving; the money's walk no longer buys
  finds into Invisible's slot, so every option's next-ante chance fell 2.5-4.6 points there
  (partly an under-count: the copy a charged sale gives isn't valued, gap 33's "Left"), and
  the outlook and rescue list sell Hit the Road for their adds. Snapshot: that fixture, and an
  uncharged Invisible's sale no longer labelled "not modelled" (`shop_mail_in_sold_rich`); no
  Best play pick moved. Also: the outlook names the joker a single add replaces on a full row
  (it showed none), and `whatif` counts owned Negatives once in its slot warning.
- **Done 2026-11-04:** the last reads of a face-down card's real self in its names and Best
  play's fallback (gap 25 (d), (f)): each sort is the one the game would show, cards alike in
  the order they sit (in a hand you rearranged, taken for the game's: gap 35), so a face-down
  card's bounds never tell which card alike it is; the fallback with no round to simulate picks
  the play best on average over 64 draws instead of on one, and shows the hands and score range
  (a face-up play that keeps a face-down card held, its score over the draws: a range where it
  moves; an exact tie to the fewest cards).
  Bounds moved on 1 of 91 saved face-down states; the snapshot moved no Best play pick; 6 of
  the 70 saved face-down picks moved, which a seed change alone moves as much (placebo), so it
  can't be told from the quick pass's noise. Left: gap 25 (a)'s rest, (e), (g) (the look-ahead's
  face-up play beside a face-down card held), the stand-ins' places and the ties (queued), gap
  35's tie in hands in no sort.
- **Done 2026-11-06:** the player bench's face-down boards also at the target the player wins
  half the time, and the oracle there can't see the face-down cards either (gap 25 (a)): the
  vote is 5.5 ± 2.5 points of round wins below it on The House at that target (The Mark
  4.5 ± 2.5, not significant).
  Valuing each draw's decision over the draws closes about that on The House (+5.3 ± 1.7 on
  1,000 paired rounds) but loses on The Mark (−1.5 ± 0.7), at 14 times a House screen's analysis: not kept, the
  vote stays (the advice unchanged: the snapshot identical). Left: a valuation the analysis can
  afford, tried first by the policy's own estimate (queued); The Mark board's gap, there on a
  fresh round too, likely the policy's (gap 6).
- **Done 2026-11-06:** a consumable held for a face-down card's place goes, in each draw the
  simulated player decides on, on the card that draw has there, and in each of the oracle's
  futures on the card that future deals (gap 25 (a), `Use::unplaced`); it needs every card it
  reads in hand; with a face-down card in hand the player uses first the consumable most
  draws use first and then decides what's next again on what it showed. The snapshot moved no pick or
  number (the face-down note's text only); the 12 saved face-down states with a held tarot kept
  every pick; in the full analysis of 3 of them the pick and its chance held, on one the plays
  that keep The World held for the face-down card now tie with using it first (likely as the
  round can use it later: unverified), on another the pick's spare hands and round money moved
  slightly, and the time moved within one run's spread (164 → 157, 142 → 146, 47 → 49 s); the
  player bench holds no consumables, so it can't move. Its effect on round wins is unmeasured:
  no fixture or bench board holds a consumable for a face-down card. Left: gap 25
  (a)'s valuation over the draws (queued).
- **Done 2026-11-06 (partly):** a big face-down hand's screen keeps the best blind plays and
  its analysis takes about a third less time (gap 25 (c), (a), gap 20): every play holding a
  face-down card listed, ranked on up to 128 draws (on built suited hands of 16 the passed plays
  held the best on every seed, where 4 draws' were 1.5–25% below; fewer draws past 28 cards all
  face down, unmeasured there), and the simulated player's vote stops once its winner is
  settled (the same decisions: the analysis' output identical with and without it; the
  snapshot moved only the face-down note's wording, and holds no hand the screen reaches). A
  built 14-card all-face-down House hand: quick pass 420–469 s → 276 s (on 16810dd's two-step
  vote 413 → 272 s), still about 2.7 times the face-up hand's 100 s; the full pass 1,565 →
  1,292 s (face up not timed). Where the rest went: split and partly cut 2026-11-09 (below).
- **Done 2026-11-06:** the simulated round deals face down the cards The House, The Mark, The
  Wheel and The Fish turn down (gap 25, `Board::stays_flipped`), in Best play's futures too; the
  simulated player decides over them as over any face-down card. Before, every card it drew was
  face up. The boss boards' round wins fell from about 50% to 16–44% (The Fish with one hand, where no draw follows a play, unchanged) and the player's gap to the
  oracle there grew from +3.3 to +6.5 points on average (The Mark with one hand +13): the vote's
  cost, now in every round under these bosses. `mark_facedown_spade_kept` keeps its spade again
  (two seeds of three: mixed); 44 of 120 saved picks facing these bosses moved, 5 BETTER, 24 unclear, none WORSE (a
  judge that half judges itself); a fresh round 4–10 times as slow; a full analysis 5–23% slower, a shop facing The House 2.5 times (8.5 → 21.0 s; one run each). Left: the
  valuation over the draws (queued, now worth more).
- **Done 2026-11-07:** the simulated player's face-down choice is valued over the draws by the
  policy's own estimates where they disagree and not every draw has a sure win (gap 25 (a),
  `policy_estimates`), not by their vote: against the vote, on 4,000 paired rounds, every face-down
  board gains or holds (live-mid The House +6.9 ± 0.9 points of round wins, The Mark +3.0 ± 0.4;
  the other boss boards +0.9 to +4.7, The Fish with one hand unchanged: no card face down), at a full analysis 20–28% slower (the three face-down fixtures,
  one run each). The gap to the oracle on the boss boards +7.3 → +6.4 points on average (400
  rounds). The snapshot moved no Best play pick (in a shop facing The Wheel two options 1–3% apart swapped, and a sell moved within a tie); 20 of 120 saved picks facing these bosses moved, 1 BETTER,
  2 WORSE (one hand saved twice, inside Best play's tie band), 15 unclear. Left: the choice is
  ranked in points, not by the round's goals (a bend of rule 3, measured small below, not queued: the owner's call 2026-11-09); each
  draw's decision and estimate is made with that draw's card known, and where a consumable leads
  it's still the vote. Tried 2026-11-09 and not kept (on 3ddc053's code, the player bench paired,
  the player alone, every target fixed, the live rounds' mid targets given with `BAV_MID`): each
  draw's estimate capped at the score needed (min(estimate, need), so a sure win counts the same
  however far it overshoots) changed the pick in about a quarter of the valued decisions (14,048
  of 54,104 over a run, its target searches included), lost on six boards and gained on none
  beyond noise: The House with 4 hands −0.9 ± 0.5 points (3 discards) and −2.9 ± 0.6 (1
  discard), its live round −2.0 ± 0.4 and at its mid target −4.8 ± 1.1, The Wheel −1.6 ± 0.5 and
  −1.1 ± 0.5, The Mark and The Fish within noise (−0.6 to +0.4; 2,000 rounds), the face-down goal
  boards below −0.6 (within noise) to −3.7 points of round wins (4,000); one hand moves nothing
  (there the estimate is already the score needed times the chance). Capped only in the draws
  whose hand holds a sure win (the policy's own test, `surest`, the case the bend names): The Fish
  −2.4 ± 0.8 and −1.1 ± 0.7, The Mark −0.4 ± 0.2 (its live round at mid target) and −0.5 ± 0.3 (1
  discard), the rest within ±0.1 and the goal boards within noise (at most −0.12 ± 0.08): not kept
  either. Likely (unverified) the points past the score needed say how surely a play gets there,
  which a cap throws away, its ties going to the vote's order. A chance to get through for each
  draw's actions before the last hand isn't a cap and wasn't tried: the estimates don't give one
  (on the last hand they are the score needed times it). (The cap's first record, +6.8 ± 1.2 at
  the mid target, was paired at another target, the capped player's own half point, 32,010
  against 34,068.) The goals' part measured (2026-11-09, a probe not kept, 8,000 rounds a board):
  on `player_values`' boards under The House (`GOAL_TARGETS`) and on copies of them under The
  Wheel and The Mark (probe only, at their half points), a draw's decision that differs with the
  goals from without them is among the draws summed in, and the sum outranks it in: growing
  jokers (Green Joker, Ride the Bus, Runner) 171 and 117 under The House (of 15,845 valued
  decisions), 494 and 247 under The Wheel, 352 and 165 under The Mark; Blue Seals and Gold cards
  61 and 13, 175 and 61, 230 and 61; Mail-In Rebate 24 and 5, 150 and 40 (The Wheel). So at most
  about 3 decisions in 100 rounds, each worth a share of what the goals add to a won round (a
  growth step about 2% of it); decisions inside the look-ahead's futures are counted too, so a
  round's own are fewer. It bounds the bend as named (a draw's decision made for the goals,
  outranked), not all a valuation by the goals could move (a discard that happens to pay).
- **Done 2026-11-07 (partly):** no play order, copy, tie or stand-in's place is chosen by
  what a face-down card is, but for a copy of one kept in hand (gap 25 (h)): the engine arranges the face-up cards round one as if it did
  nothing, Cryptid's copies of one are dealt face up as in the game, exact ties are broken by
  the cards as you see them, and the stand-ins sit where the rank sort shows them. Of the 70
  saved states holding a face-down card 9 picks moved (5 moments), 2 BETTER, 7 tie, none WORSE
  (on top of the valued choice above: 10 moved, all tie);
  of the 237 in a blind of an ante whose boss is one of those four, none in hand, none moved; no Best play pick in the
  snapshot moved; the bench the same but for one board's noise. Left: what you
  know of a face-down card (under The Mark a face card) doesn't place it; a play holding one
  is scored in the engine's arrangement but listed as your hand holds it; a copy of one kept in
  hand still steers Best play's arrange row, a move's given order and a face-up play's score
  by the stand-in (queued with (g)).
- **Done 2026-11-08:** a hand short since its last draw (a consumable that destroyed cards)
  makes its next move as it is and is filled by the draw after it (gap 25), where the simulated
  round and Best play's line filled it first (one fixture moved, inside a tie; 7 of 17 saved
  picks, none WORSE, one blind's two decisions leaning to the old picks inside the tie margin,
  unexplained). Tried and rejected: the simulated
  player's dig odds counting only the cards dealt face up (The Mark 8.4 to 8.7 points of round
  wins lower, The Fish 5 and 20 with 4 hands, The Wheel within 0.2), likely as the sorts show most of a face-down
  card.
- **Done 2026-11-09:** a big face-down hand's analysis split and about half of it cut on the
  built hand, every decision the same (gap 20, gap 25 (c)), little of it on the owner's own
  face-down spots: on the built 14-card House hand (this laptop, quick pass) 2,617 →
  1,282–1,394 s face down and 600 → 289–307 s face up (face down still about 4.5 times face up),
  the analysis' output identical on both, the snapshot, the player bench's face-down boards round
  for round and Best play's pick on 97 of the 103 saved face-down or big hands; on those saved
  hands the owner's 70 with a face-down card 5% faster, the bot's 21 27%, the 6 of 13 or more
  cards 60%, the owner's slowest (Ante 7, The Mark) still 15–22 minutes, nearly all of it Best
  play's race between moves that all win (82% of its rounds before 512, in the halving of
  1,524 moves; 18% past it, to the round cap: gap 1, 2026-11-14). The time was the
  simulated player's search for a hand's best play (93%), which a decision repeated on parts of
  a hand of more than 12 cards and the vote's valuation repeated on every draw; the race also
  played 1.57 times the rounds, 7 blind plays undecided to the 1,600-round cap. Left: the vote's
  own cost (2.7 draws a decision); those undecided moves stay (measured 2026-11-14, gap 1).
- **Done 2026-11-10:** the advice's time has a check and a budget (D21, `tools/timing.py`, CLAUDE.md
  step 4). Ten of the owner's states, main PC: the build of 2026-10-22 (a46578b) against the one
  of 2026-11-07 (98d7f26), five hands in a blind on the quick pass 21.9 → 29.0 s, five shops on
  the full pass 94.9 → 117.9 s; the code of 761226d, timed 2026-11-11, 27.5 and 117.7 s, inside
  the budget (33 and 130 s). In the owner's logged play of October a shop's analysis finished
  in 129 of 538 shop visits (since 2026-11-12 a first ranking comes before it: below). Which
  part of the depth pays for its time isn't measured (parked in the queue: "What each part of
  the depth buys").
- **Done 2026-11-12:** a shop's first ranking on the live page (the paragraph after the
  layers): the jokers, planets and vouchers on offer, the sales, leaving and a pack's joker and
  planet picks, each with the finished analysis' numbers, shown once the offers' By Ante 8
  values are in, the rest named as still to come. On 140 of the owner's saved shop and pack
  states (this laptop; 70 a visit's first shop screen, 70 later screens; each one's wait to the
  next save from the history's file names, which come a little after the click), a ranking was
  made before the next save on 39 of 70 first screens (the whole pass: 24) and 19 of 70 later
  screens (9); one whose top was the finished top on 22 and 11 (19 and 9 with leaving held back,
  below). At the main PC's speed, 1.3 to 1.5 times (its timing of the same shops, 117.7 s,
  against this laptop's 90.7 and 77.4 s), 37 to 34 and 19 to 17 (the whole pass 20 to 17 and 6).
  On first screens the first ranking came at a median 3.3 s, the whole pass 12.3 s. Its top was
  the finished top in 60 of the 113 made; most of the finished tops it lacked were the reroll
  (13) and a Buffoon or Arcana pack (Buffoon 14, Arcana 13), which read every pool joker's or
  tarot's By Ante 8 value. Leaving was its top in 48, the finished top in 17 of them: so the
  page holds leaving back while options are to come (one made on screen in time with leaving on
  top and another finished top: 4 first screens, 2 later). By the finished ranking's value
  (`ShopOption::rank`), of the 53 the first ranking's top was above the finished top's in 4 (the
  finished one in trouble, ordered by the score reached, or within its tie band), up to 5% below
  it in 13 (2 within the 3% tie band), 5-10% in 15, 10-50% in 17 and below half in 4 (at worst
  leaving, where a Mega Buffoon Pack was worth 7 times as much): the page shows what
  isn't ranked yet as greyed "still working out" rows in the table, and "next round" as one
  "waits until the rest is ranked" (the owner's look on 2026-11-13: a paragraph above the table, and one below
  it on leaving, were hard to connect to the table). In one the finished top was in it but second (Gluttonous Joker above leaving
  at half its value): the tie bands and the trouble rule (`rank_options`) are decided on the
  options each ranking holds. None made in 27: 16 shops with money past the planet-level cap (the run's
  interest cap + $30), 11 Tarot, Spectral or Standard packs. The finished analysis is unchanged (the snapshot of the 40
  fixtures the same with and without it; the history check's 135 picks the same; the timing
  shops 77.4 -> 77.7 s); the first ranking's own work is a median 1.7% of a pass where one is made, at most
  4.7 s of 119 s. Left (parked): the
  reroll and the Buffoon packs in a second ranking once the pool's By Ante 8 values are in;
  values not worked out yet unavailable to the first pass rather than empty; the analysis
  carried across a buy or a reroll, for later screens.
- **Done 2026-11-13:** shop options told apart on the rounds and shops they share (gap 7):
  each rank carries its error, two options are paired round by round and walk by walk, one is
  above another only when ahead by 2 standard errors with a 3% margin for what no round shows,
  and the order is anchored on keeping your money; the bot buys on that finding
  (`beats_keep`). On 54 shops on 3 seeds the bot's first take flips by seed in 7 (8 before),
  buy-or-keep in 2 (2 before): the error read is about 1.5× short of the spread by seed. Left
  (gap 7): this ante's every round read (queued), the error's missing parts, a let-go or
  perished joker's sale still inside the 3% margin, and the rest (parked: "What's left of gap 7").
- **Done 2026-11-14:** an open pack's skip no longer comes first on a tie with a pick worth
  more by value, and a tarot only the pack offers takes its best target (gap 32, D8 carried
  out): on 39 of the owner's open-pack states the skip came first on such a tie in 3 (now 0), the 28
  tied picks worth more listed below it now go above, and the first option moved in 4 (the
  owner's own pick in 1); out of trouble a pick valued at or below the skip still
  comes after it, also a planet a hair below by noise (0 of the 9 Planet packs).
- **Measured 2026-11-14, nothing changed:** Best play's moves undecided at the round cap (gap 1,
  gap 20). On the owner's states the rounds past 512 are a tenth of the race's; a stop once a move
  is shown no more than 1% better than the leader saved 6% of all its rounds (18% on the slowest
  state, still minutes) and moved 6 of 134 picks, 4 leaning worse (not shown by 2 standard
  errors): too little saved for that lean, so the rounds stay.
- **Done 2026-11-15:** a tarot's cards named (gap 31): every tarot or spectral valued on the hand
  on screen reports the cards its value was worked out on, by their places and as the hand shows
  them, and Best play's "use X first" names them ("Use The Empress on 6♥ 3♥", "Use Death: 6♦
  becomes 2♠ [steel]"); reporting only, no pick moved. What's left is gap 2's.
- **Done 2026-11-15:** what a round you play brings before the shop after it is the round's
  measured money on your board (in the money's walk, since 2026-11-30, the board the option leaves) (`LongRun::cashed_out`: the rent off, then the blind's reward,
  the interest on what's left, and the hands and discards left and the cards' and jokers'
  money), in the money's walk (where a flat $1 of a hand's money stood), skip-or-play's play
  side and the economy vouchers' ante (`ante_money`: three rounds of it, the interest on what's
  saved by then, your rent off; it was three times a reward, $1 and the interest on the money
  now). On 135 of the owner's saved shops (every 15th of 2,027, at b27bb1d) a round pays a
  median $2.84, over $5 in 42. The skip side's shops are drawn as the play side's at the same
  point (gap 39), and what money past the cap buys (`Spending`) walks with your rent too (its
  interest still that money's alone: gap 36 (a)). On the fixtures 5 shop picks moved: 3 to leaving the shop (a Golden Joker
  board's Arcana Pack, a $1 eternal rental, a pack at $0), and two to buys the owner turned
  down: Gluttonous Joker with $14 held back on top (its `above` waiting on gap 40), and Mail-In
  Rebate, eternal, on a full board first in place of the reroll it was tied with, so the bot
  now buys it where the owner called it "over the top" (`shop_mail_in_eternal_full_board`,
  already pending on gap 27). 3 skip-or-play verdicts became "close", no Best play pick. On
  the owner's own choices (`overrides --only shop --limit 20`, the 6 newest runs, against
  b27bb1d): 37 of 71 shop and pack choices had the owner's pick first before, 36 after; 12
  moved, 6 toward it and 6 away, one a free Holo Luchador rental ($3 a round) at $2 held now
  first over the Blue Joker the owner took (gap 16); skip-or-play the same 16 → 17 of 25. Not
  judged by playing on: the shop judge pays $1 a round (queued).
- **Done 2026-11-16:** the long run's finds are paid for with the run's money (gap 16): the empty
  slots of every board projected to Ante 8 get only the finds the money pays for by then at a
  typical find's price (`LongRun::finds_bought`, since 2026-11-18 `walk`: a walk ante by ante in the cash-out's order,
  from the money held up to the interest line, a debt first, each round the jokers' money less
  rent, the blind's reward, the interest on what's left and a round's money besides the money
  jokers', the planets it buys first at each ante's end, then the finds, bought then), the last
  in part, the rest left empty, so rent past what the planets take costs the interest and the
  finds, and a debt buys nothing; on boards with slots to fill (with one or none, rent still
  costs only planets: gap 16). On the fixtures 4 of 43 moved and no Best play pick: a third
  eternal rental at $4 (Mad Joker ×0.91 → ×0.36, rank 0.770 → 0.484; selling Gros Michel first
  now, the projection letting him go for his rent, which shifts the packs ×1.05 → ×1.06), a
  second at $5 (Raised Fist ×1.03 → ×0.29, rank 0.874 → 0.461, below leaving and the Arcana
  Packs), a second and third beside one renting at $5 (Smiley Face ×0.91 → ×0.21, Mad Joker
  ×0.88 → ×0.20, leaving first before and after) and selling Misprint on a $0 board renting Odd
  Todd (×0.77 → ×0.61: without Misprint its rounds pay $1.50 less, fewer hands left, which with
  the rent leaves no money for the two finds). On the third rental's shop your own projected
  board now lets Gros Michel go for his rent, so what's valued against it moved too: 61 of the
  pool's 137 jokers (44 up) and the tarots, three of which (Hanged Man, Moon, World) now find a
  target worth using. History check, full: 0 of 134 picks moved. On 60 of the bot's saved Gold
  Stake shops with a rental on offer at Ante 2+: no first pick moved, a rental first in 12 on
  both builds, 9 of them non-eternal at the sell-later floor's ×1.00 exactly (`floor_for`), most
  on boards with one empty slot or none, which the walk doesn't reach; so no bot runs (nothing
  for them to show), and the bot's rental buys are unchanged (gap 16's Left). The owner's free
  Holo Luchador rental at $2 (B43IFPN9 a1-r1) is still first over the Blue Joker they took.
  An economy voucher's money every ante stays out of the finds for now (gap 16): on 9 of the
  bot's shops with one on offer each is within 0.01 of before, no first pick moved. Timing +2% in a blind, +4% in a shop (load 19.5 from other chats: base and change both over
  this PC's budget, not called over).
- **Done 2026-11-17, partly:** skip-or-play on a poor board (gap 39). The money's walk buys a
  find only when it adds a bar per dollar of its price (`BUY_BARS`, chosen with the rerolls),
  so a shop more no longer spends the money on a weak find before a better one; a tag
  skip-or-play doesn't value gives no verdict ("not modelled": 238 of the owner's 451 blind
  selects with a choice; the bot already played those); the next ante's boss is floored at
  three wins in its rounds, as the shop ranking floors it (it moved no verdict measured). On
  60 of the owner's blind selects no verdict on a valued tag moved; on the card's six bot
  states the advice says skip on two where it said five. On the 47 fixtures 14 verdicts
  became not modelled and five shop rankings reorder below their top (a sale of Wrathful Joker
  no longer beats keeping it); no top option or Best play pick moved. Timing +2% in a
  blind and in a shop, +5% on three blind selects (quiet PC, inside the budget). Left (gap
  39): the walk still higher with a shop fewer on two fixtures, the Big Blind between, a
  Double Tag's copies, and whether a broke rental board's Small Blind skip is wrong (the
  owner's call, and runs').
- **Done 2026-11-17:** the shop ranking reads this ante's every blind (gap 7): the survival
  through this ante is each blind still ahead before its hardest round on the board the option
  leaves (simulated for a joker, a sale, a planet, a card, a Celestial Pack's planets or a
  voucher that changes a round; your board's for leaving, a reroll, a money card or a boss
  reroll; read off its scores against yours for another pack or a tarot), times the money's
  walk through the hardest round; the swap race of a joker on offer reads the same blinds. On
  55 shops (seed 42) 9 of 445 options changed whether they beat keeping your money, 5 toward
  taking (3 of them packs where the Big Blind is at risk), and a sale that guts a blind before
  the boss now ranks so; the bot's first take moved in 3, none to a better pick (a money joker
  played at the Big Blind with money it wouldn't have, two lost boards). Left (gap 7): those blinds read beside
  `value::Ahead` (unchained, none of the shops' finds), money jokers played with the money
  before paying, other packs and tarots read off.
- **Done 2026-11-18, partly:** rent and one-off money cost the long run finds, not only planets
  (gap 16). The money held and one-off money (a price, a sale, a money tarot's, the sell-later
  floor's rent) are one budget on the money's walk below the interest line; the walk buys the
  option's benchmark find, the empty slots' and the let-go jokers' replacements first, then
  planets, and what it leaves at the end more or less than your board's buys or costs
  main-hand planets. The sell-later floor holds a rental an ante with its rent before selling
  it. On 134 of the bot's Gold Stake shops with a rental on offer: 11 top picks moved, 8 of them
  a rental at the floor's ×1.00 to something else; a rental first 32 → 25; rentals at ×1.00
  exactly 67 → 12 of 154 (8 of the 12 on boards in debt). On the fixtures one Best play pick
  moved: `psychic_kings_zero_score` now plays the owner's Pair first, inside a tie with the
  King plays (a tie, not a fix of The Psychic: its pending expectation restored; gap 18 still
  open); two of the owner's shop rankings reorder inside the tie band at the top. History
  check, full: 12 of 134 moved, 4 better, 7 ties, 1 unclear (+0.58% ± 0.22%), none worse (the
  judge shares the valuation: in part the change judging itself). Rental values on the bot's
  poor boards rose in 9 places, one the card's own debt example (gap 16's (ii)). Timing within
  noise (−3% in a blind, −2% in a shop). Not proven on bot runs; left (gap 16): those runs, a board in debt for
  good (another rental still costs it nothing), the benchmark on poor boards, the let-go
  choices made on your board only, and saved money buying no events (gap 17).
- **Done 2026-11-19:** money spent in trouble is weighed (register "Shop ranking"): the shop
  ranking's trouble line (under 20% this round for every option, the score reached first) is
  gone; each round's chance in this ante's survival counts at least the chance told from none,
  as the next ante's does, so a round lost whatever you pick ranks options by what they leave
  you, money included, and skip-or-play floors this ante's rounds the same way. In the bot's runs the trouble shops where some
  option's rank was above none got through the ante 30% of the time (50% with over $25 held)
  while spending by the score reached; on 34 of them the bot's first move moved in 23, rerolls
  first 21 → 2 (the bench paragraph). The swap race of the joker a buy replaces lost its trouble
  line the same way (it sold a money joker first: its sale costs no score), and the removal
  ranking (`swap_measure`) counts this ante's lost round at the floor on every full board, as it
  counted none outside trouble before (register "The joker a buy replaces": on two fixtures the joker a
  find replaces, or its place, moved). Fixtures: no Best play pick or skip verdict moved. On the 22 blind selects of the antes the owner's trouble shops were
  in (8 with a verdict both ways), one verdict moved: RB51DNGQ's Ante 4 Big Blind, skip → play (the boss at the floor either
  way, playing leaves the next ante 54% against 33%; the owner played it); on the 21 the bot
  reached right after its trouble shops, none of the 9 with a verdict both ways moved. On the owner's 5
  trouble shops (300 simulations) the first option moved in 4: leaving at Ante 2 with $6, nothing
  found better (the owner bought nothing), and a joker or pack instead of a reroll in 3 (Even
  Steven, Grabber, a Mega Arcana Pack); in the fifth the reroll stays first, now found better,
  with Venus, higher by value, below leaving (gap 7). Time: inside the limit on the timing set; a
  shop in trouble with its slots full takes longer, the sale's race running on with lost rounds at
  the floor (4 of the bot's: 321 → 346 s in all, the slowest 80 → 89 s). Left (gap 7, the queue's
  "What's left of gap 7"): options at the floor told apart by the 3% margin alone, a noisy
  leader listed below leaving, the floor on the money's walk's result, the sale's race reading
  this ante's blinds before as one, luck at the floor read three ways, no test pinning the
  ranking's floor round by round.
- **Done 2026-11-21, partly:** money past the cap counts in the long run (gap 36 (a)): in a shop
  or an open pack where some board the long run projects holds a different amount past the
  interest line + $30 every ante, the long run is built again once `Spending` is valued, and the
  money a joker pays there or a rental's rent takes counts as the rerolls and packs it buys or
  costs (register "Money a board's jokers pay every ante past the cap"), for the jokers on offer,
  your jokers' sales, round-changing vouchers and the keep-or-let-go. On F67C37FV's Ante 3 shop
  at $60 the projection keeps Mail-In and the Greedy Joker rental falls ×0.864 → ×0.751; on 20
  of the owner's richer shops it is counted on 11 and the first option moved on none; those shops' full pass +7%,
  the timing set's +1%. Left (the queue's "What's left of gap 36 (a)"): the pool and its draws,
  the rescue list, the race, the floor, one-off money's own budget, Best play in a blind, the
  money boards measured twice, no first ranking where it's counted.
- **Done 2026-11-22:** the next ante's boss read as the game draws it (gaps 13 and 15): each
  simulated round of the next ante meets one of the bosses the game can draw there (the pool
  Director's Cut's reroll reads, `boss_pool`), each with its own target and rule, the five
  showdown bosses when the next ante is the last, Violet Vessel's 6× among them; at the win
  ante nothing past its boss counts; an option's chance there read off its scores is a mix of
  your board's against each boss (`Scores::mixed`). Diagnosed first with the pool alone (before
  the mix), on 12 of the owner's and the bot's shops at Antes 5-7 (seed 42): 1 top pick moved,
  within a tie; every option's next-ante factor falls about alike (100% → 84% on a strong Ante 7
  board, 52% → 26% at Ante 6). On the fixtures, with the mix: every next-ante chance moved (most down, 0.79 → 0.49 on the Head fixtures), 4 shop
  top options (2 leads no longer clear of the noise, 1 tie reordered, Mail-In Rebate below
  leaving: its expectation restored, gap 27) and 2 skip verdicts to "close"; no Best play pick
  moved (Best play reads no next ante). The advice's time on the timing set (a busy PC, old
  and new interleaved): a blind's quick pass +6%, a shop −4% (the Ante 8 shop, with no next
  ante, faster on every run: 32 → 28 s on a quiet one). Tried and taken out: a boss
  reroll's worth at the next ante (gap 13 (a), the queue).
- **Done 2026-11-22:** a shop's Standard pack is an option (gap 10), valued by the expected best
  of its cards added to your deck by Ante 8, or skipping it, at the game's odds
  (`standard_pack_draws`); every shop pack sized from its center (`pack_size`); the bot buys one
  ranked first. On the 12 fixtures offering one, the first option shown is unchanged and the pack
  is never clear of leaving (above it but tied with it in 5); on 17 bot seeds' first Ante 2-4
  shop with one, first and clear in 1, clear in 4 more; a bot run on BAVANG06 bought and opened
  one. The owner opened 93 of the 238 offered: whether the advice reads them low against that
  isn't measured (the queue's "What's left of gap 10"). Shops +6% on the timing set.
- **Done 2026-11-23:** boss rerolls valued and advised (gap 13 (a)): Director's Cut or Retcon,
  held or on offer, is a purchase on the money's walk ($10 kept for it where the money left
  pays it, the forced shop reroll paid first), used on this ante's known boss while it hasn't
  been rerolled and on the next ante's drawn boss, only where the boss your board does worse
  against is clear of the average over the rest by two standard errors. At a boss's blind
  select with a reroll held and $10, the boss's row says reroll, keep or close (earlier selects: decide at its blind select). On the
  fixtures: only the Director's Cut fixture moved, Director's Cut 0.744 (below leaving) →
  first at 0.925 (next ante 75% → 93%, Violet Vessel rerolled): its expectation restored. On 30
  of the owner's screens with a reroll voucher (3 runs, a shop and the blind select a round):
  1 shop top pick moved (an earlier save of that shop), 2 shops' top options' ranks moved by under 1%, the
  blind select's keep values rose where the next ante's boss can be rerolled (0.728 → 0.907 on
  A7LD1T91 Ante 7); the boss's own select said keep on GA74B7U3's Ante 8 Amber Acorn (5.7%
  against 4.5% rerolled). No Best play pick moved (the quick pass reads no reroll). The
  advice's time on the timing set: a blind's quick pass 30.1 → 30.0 s, a shop 113.6 → 111.2 s
  (−2%, within noise; a busy PC, load 34.6, the code before the rebase onto 3143be3); on the 30
  reroll-voucher screens, one run each on a busy PC: about alike, two Ante 8 GA74B7U3 states
  +7 and +9 s (+17%, +20%), the rest within ±3 s, not timed again.
- **Done 2026-11-23:** a planet early in a run ranks with leaving the shop or below it where
  one level moves the next ante's boss little, as on the bot's boards with hands spread; the
  owner's board on the same shop ranks the pack clearly above (gap 9). A Celestial pack's planets (the shop's and Meteor's) and Planet Merchant's are
  drawn from the 9 the game offers until a secret hand is played, not 12 (gap 10,
  `offered_planets`, `main_planet_share`): on the fixtures 13 Celestial packs read ×1.00-1.03
  higher by Ante 8 (2 moved up within their tie), no first option moved, one Meteor skip
  verdict close → skip (Ante 6, Constellation); Planet Merchant's long value fell 0.1-0.3% on
  both fixtures offering it, though more of its planets now go to your main hand: unexplained,
  the simulated rounds' paths parting after a changed choice not ruled out (the queue's "The
  long value's monotonicity in a hand's levels…").
- **Done 2026-11-23:** an answer by a deadline (gap 20, D22): an analysis given a time limit
  answers by it with what it has, labelled: the races stop with their leader so far once every
  option has its first batch, a shop or pack answers with its first ranking, the steps that can't
  stop yet say how far past it they ran. The page answers a blind's quick pass by 30 s ("⏱ Best so
  far · still checking", "let it finish" in the status line) while the full pass runs on;
  `analyze --deadline`, botrun's `--deadline`. With no limit, or an hour's, the snapshot is
  byte-identical on the 51 fixtures; at 30 s on the history check's 134 hands, the 12 over 30 s
  moved 7 picks, the judge seeing no difference, 1786 → 1348 s; the advice's time without a limit −1% / +1%
  (both builds over this PC's budget on a loaded PC, load 14). A
  bot run on B43IFPN9 at 10 s: lost at Ante 4 in 7.6 minutes with one joker, 24 answers at the
  limit (19 shops on their first ranking), no errors; it didn't reach the Ante 5 blind select that
  still runs past any limit. Left: the steps a deadline
  can't stop yet, put back at the top of the queue (the bot's half: that blind select); a shop's
  first ranking against its full ranking, not measured (parked).
- **Done 2026-11-26:** a blind select answers by a deadline with what it has (its blinds' chances,
  then everything but the outlook; the skip and the boss reroll named as not valued when cut, so
  the bot plays), and Best play's first batch stops at the rounds every move has (gap 20, D22):
  B43IFPN9's Ante 5 blind select at a 30 s limit 665.6 s → 30.3 s. The snapshot byte-identical on
  the 51 fixtures with no limit and with an hour's; on the 92 face-down and 11-card hands at 30 s,
  1904 s → 1577 s, 12 → 6 over 35 s. A bot run at `--deadline 30` on B43IFPN9 (2026-11-26, a
  loaded PC): 42 answers, none past 30.0 s, 16 at the limit (four blind selects as far as they
  got, each blind played), no errors, nothing not followed; it lost at Ante 5's Big Blind, before
  the boss blind select above. Not met: "every analysis answers by its deadline plus a few
  seconds" (a shop's pool screen ends up to 78 s in and a blind's held tarots run up to 25 s past,
  under botrun's process limit: the queue's "What's left of gap 20"); what a pick at the limit
  costs against waiting, not measured (gap 20).
- **Done 2026-11-27:** the money's walk caps the shop you're in's rerolls apart from the shops
  ahead (gap 16): an option that stays no longer reads low against leaving, and a money card
  bought to hold walks the shop as every buy does. Q84UC3NR's held Hermit: using it now 0.762 →
  0.851 next-ante survival against 0.867 held. The snapshot moved 31 shop and pack fixtures, five
  top picks: four from leaving to a pack or a sale, one from Greedy Joker to Arcana Pack; shop_mail_in_sold_rich now expects Arcana Pack
  above the sale, and the reroll above it is pending (gap 36). A reroll's shops after a blind no longer take one reroll at least, which read it high
  against leaving (the register). The shop judge on the 144 saved shops: 3 top picks moved, none
  better or worse by two standard errors (+0.014 summed): the reroll to leaving on P4NKP4S7 a3-r7
  +0.059 ± 0.032, and the two from leaving leaning worse, The Chariot on 1RVL49LQ a4-r8 −0.012 ±
  0.033 and the Celestial Pack on P4NKP4S7 a2-r4 −0.033 ± 0.023. Their walks reroll none here (a
  trace), so the judge, which plays an option and then leaves the shop, plays them as valued; where
  an option's walk does reroll here (13 of 38 staying walks on P4NKP4S7 a3-r7) it can't see that
  (the queue's "What's left of gap 17"). The
  advice's time: +0% on the timing states, +1% on three rich shops.
- **Done 2026-11-27:** a round in progress at The Pillar played again from its start (the hand
  mix, a tarot that changes the deck's size, the outlook) has this round's cards unplayed (gap 15,
  `fresh_deck_of`; the "not simulated" label only where a hand has scored and a discarded card is
  marked and debuffed, before on every Pillar round in progress). Best play's quick pass plays on
  from the screen, so the history check on The Pillar's 175 states moved no pick; on the new
  fixture of this round's plays the hand mix, six tarots' chances (Familiar 0.92 → 0.95) and the
  outlook move, Best play doesn't; on the one of the blind set again nothing moves.
  Worth: about 29 of the 2,347 saved in-blind states hold cards this round played at The Pillar,
  its cost one pass over the deck (not timed). The Pillar's cost in Best play's round tried and not kept: the judge can't
  see it (gap 15, "Tried 2026-11-27"); a judge that plays a pick on through The Pillar exists
  since 2026-11-29 (`history_judge` with `BAV_JUDGE_CHAIN`); on the tried patch's 34 picks it
  read 6 better, 2 worse, 8 tie, 18 unclear, two far better (gap 15). Best play counts each
  card's cost at The Pillar since 2026-11-30, fitted per group on random sets at a play's size
  (gap 15, "Done 2026-11-30": 38 picks moved, 4 better, 2 worse through The Pillar).
- **Done 2026-11-27:** the projection's keep-or-let-go (`LongRun::build`, `Fate`) judged jointly
  and by its noise (gap 33): each step sets `round` first (so hand-size, hands and discards jokers
  count their Blue Seal planets), evaluates remaining sellable lasting jokers against the fates
  already set on the 48 paired rounds (`compare::clearly_better_ratio`: mean higher and paired
  log-ratios past 2 SE so heavy-tailed boards don't hide steady multiplicative gains), and commits
  the highest relative gain until none is clearly better let go (`Replaced` preferred over `Sold`
  on exact ties so empty slots stay fillable; debuffed, canonical joker facts with shorter-lived
  perishables and lower editions first, and lower current stats break ties; `past_kept` tracked
  across all passes; `spare_choice` reused from the final baseline with `round = None`; identical
  arranged `(Board, past)` ways deduplicated; `joker_worth` clamps a kept joker's loss at ≤ 0). On
  the 144 owner shops (`shop_judge_states.txt`, diagnosed on `127309c`), 10 of 62 let-go decisions
  sat within noise (including exact 1.0000 ties in debt, `j_chaos` 25/23 flips and `j_photograph`
  at +0.78%) and 9 differed jointly (16 of 144 shops moved under joint + paired noise). Snapshot
  against `2ce0cde`: 7 of 54 fixtures moved in values (47 tooltip-text-only; 0 Best play picks, 0
  top shop options; `shop_blueprint_sold_unarranged` keeps Popcorn, Blueprint and Joker Stencil
  instead of dropping all four jokers, `shop_golden_kept_by_name` keeps Superposition and Droll,
  and `ride_the_bus_queens_dig` keeps Hanging Chad). Full history check against `2ce0cde` (134
  blind states): 1 pick moved (`8I93CDBG` a4-r10, judged a tie at +0.26% ± 0.01%, judge shares the
  valuation). Shop check on all 144 judge shops, `2ce0cde` against `479d2ca`'s code (run
  2026-11-28): 0 top picks moved, so nothing for `shop_judge` to play; 3 shops' second or third
  option moved (`I6XKKH65` a3-r4 and a3-r6: selling Marble Joker now second; `8I93CDBG` a2-r4: a
  Flush planet and a reroll swap places). `timing.py` on `479d2ca`'s code at load 4.5 (new
  build only): quick 31.2 s (budget 33), full 127.8 s (budget 130); not measured quietly against
  `2ce0cde` (the chat's own run against it was at load 35.6: quick +3%, full +1%).
- **Done 2026-12-01:** a joker that does nothing this round (debuffed) or a disabled Psychic
  steers no play of the simulated player (gap 7: `kickers_matter`, the engine's `Answers`); on
  the 35 saved states it reaches, 3 discards moved (ties) and 6 shop picks (2 worse by the
  judge, both Blue Joker in one shop, inside the tie band: gap 7).
- **Done 2026-12-01:** the simulated player's look-ahead opens on what the hand more adds over
  the win it puts off (gap 18: `playing_on_adds`), so inside its rounds it spends a hand to land
  Loyalty Card's ×4 on the boss; on the saved games almost nothing moved (1 of 57 fixtures'
  numbers, 1 of 134 history picks, a tie; 0 of 50 shops), `player_values` unchanged.
- **Done 2026-12-02:** skip-or-play counts the Big Blind between through `Ahead`'s chained runs
  on both sides, and playing's walk can leave the shop it paid for, so it walks at least as the
  skip side does (gap 39); on a 45-state sample of the owner's Small Blind selects with a valued tag, 8
  verdicts moved, all where they played (against them 22 -> 16; none of their 8 skips moved),
  their Juggle Small selects get a verdict, and no shop option or Best play pick moved.
- **Measured 2026-12-03:** this ante's blinds chained (gap 28): your board's chance is off by
  more than 0.05 in roughly 11% of the owner's shops (boards with a joker a round fades or
  grows), and the shop's top pick moves outside a tie in about 1.5% (about 3% counting ties),
  toward a grower bought early; not judged yet (the shop judge has the same gap).
- **Done 2026-12-04:** the jokers' order search reads the jokers, not the order they're listed
  in (gap 26): the same jokers listed any way are one board (`Found::valued`), every board
  outside a blind valued on the order found (the 0.5% gate only the order advice's "keep the
  order"), Baseball Card's Uncommons moved (`place_matters`, `engine::acts_on_joker`), each deal
  scored at the round's first hand and its last (Card Sharp, Acrobat, Mystic Summit), equal
  orders to the ×Mult jokers after the rest (`engine::TIMES_MULT`), and `whatif` arranging both
  boards outside a blind. Against `d2a5a87` (the checks rerun there, a cloud session): values
  moved on most fixtures outside a blind, Best play's picks and numbers on none in a blind, the
  order advice on 2 boards (Card Sharp to the right end past Swashbuckler and Blackboard,
  Mystic Summit left of a Polychrome Arrowhead), `shop_mail_in_sold_rich`'s pending expectation held (gap 36), and
  `drunkard_obelisk_sell_screen`'s Small Blind went from close to skip (0.582 against 0.581 ->
  0.596 against 0.578: skipping's next ante 0.631 -> 0.642, a near tie crossing); history
  check, full: 2 of 134 picks moved (a tie; an unclear, the Purple Seal Ace discarded instead
  of A♣ on a Blueprint-and-Card-Sharp board, +0.28% ± 0.44%); shop check, 144 shops: no top pick
  moved (on `7176fde` P4NKP4S7 a3-r6's near tie had, Blue Joker -> Arcana Pack, judged worse
  -0.067 ± 0.015; on `d2a5a87` it stays), 8 Baseball Card shops (LK1JWUX3, the first of each round it's held in, a5-r11 to a8-r18):
  1 top pick moved, a7-r16 Buffoon Pack -> Constellation, judged better (+0.004 ± 0.001);
  timing quick +0%, full +1%, but the Baseball Card shops +43% (695 -> 991 s, the shop check's
  own times: the Uncommons now movable, more orders tried). Rebased onto `7668358` since: `cargo test`, and the Yorick states
  its gap 18 change reaches on both sides (the 14 Yorick states, BAV_HOLDS=j_yorick BAV_SAMPLE=0, 8 picks, 0 moved; the 5 Yorick shops, 73XDXKGR a2-r5, 0 moved; the snapshot against d2a5a87's run the same but the notes' text and 1.1e-16 on 5 skip-or-play fixtures, 2808105's arithmetic).
- **Done 2026-12-03:** the simulated player weighs a play that grows the jokers more also
  where the round is behind its target on both lines (gap 18: the target test, a cost budget,
  dropped; the futures in steps of 4 and 8, the policy's line stopped once a step decides).
  `player_values` Spare Trousers +0.0009/+0.0016 of a round over the target test (on 2026-10-22's
  code +0.0010/+0.0016; the card's "≥ +0.004" was the whole look-ahead's gain then, not measured
  again on this base), growers +0.0011, nothing worse; on
  the saved games nothing moved (1 of 57 fixtures' numbers, 0 of 68 history picks, 0 of 50
  shops); `ride_the_bus_queens_dig`'s quick pass +25%, the rest about the same.
- **Done 2026-12-03:** gap 34 measured and closed: on its fixture the owner's discard loses to
  Best play's junk hand by 0.02-0.03 of a round with the oracle playing on, also with junk
  hands open to the oracle after it; other boards not measured.
- **Done 2026-12-03:** the shop judge reads each boss on the blinds before it played one after
  another on the boards a branch holds, round-end steps included (gap 28); on gap 28's six moved
  picks the chained pick reads better on 2, worse on 2 (summing −0.05, against −0.73 read alone),
  and boards no round changes judge as before.
- **Done 2026-12-03:** 71f96d9's outside review fixed (gap 17): the long run pays To the Moon
  as the shop's walk does, a rate on the money its walk holds (`Projected::rate`), not again as
  flat income at your money now; what the rate adds buys main-hand levels only, less what
  `Spending` already counts past the cap. Each joker on offer is its own card from the save
  through every reader (`Offer`, `ShopOption::offer`: stickers, edition, To Do List's hand, the
  fallback plan), and the finds' cache tells boards apart by the interest they change. On the
  fixtures no pick moved; To the Moon's pool value now follows the money the walk holds: up on
  all 15 below the $25 interest line, where the walk saves up to it (ride_the_bus_queens_dig at
  $19: 1.17 → 1.38, beside Golden Joker's 1.30; shop_mail_in_eternal_full_board at $14: 1.04 →
  1.45, above Golden Joker's 1.35, gap 27), and on 3 between $30 and $36; down on 13 at $25 or
  more (head_dig_for_flush_finish at $114: 1.07 → 1.03). Shop check on 345 shops: no top pick moved,
  3 second places did (a Holographic Superposition twice, a Polychrome Credit Card: the edition
  now kept), on 0b5f969's base too.
- **Done 2026-12-04:** skip-or-play on the shop ranking's measure and ties (gap 39 (a)): each
  side's long run under the square root with its strength at the next ante's boss (its money's
  finds, and Meteor's planets or a joker the skip grows), a verdict only when clearly better by
  the shop's test, and an Investment Tag's $25 in the next ante's shops; on the owner's 75
  sampled blind selects with a valued tag, verdicts against their choice 25 -> 13 (none on a
  state they skipped), play against skip between two seeds 1 -> 0; no shop option or Best play
  pick moved.
- **Next:** Ceremonial Dagger's value (gap 8). This ante's blinds chained in the shop (gap 28)
  parked on the owner's word 2026-12-04: the chained shop judge read its moved picks about even.
- **Not built yet** (ideas, not gaps): a rush check ("skip every small and big blind to Ante
  8", with perishables that age only on played rounds, separate from the options ranking); a
  chance to beat the next boss after the shops before it (a separate forecast line, never part
  of the win chance); interest in the
  long-run money value (dropping under the interest line; measured 2026-10-24, gap 17: not
  where any over-spending was); Director's Cut's later boss rerolls.

Ranked by how likely each is to cause the next round of patch-on-patch.

1. **Best play's search still misses sometimes.** Measured by `search_against_reference`: the
   budget cuts moves on few rounds (losing is rare, so early rounds rank moves on money). With
   the dig plans in the simulated player (2026-10-04) every pick passes (wall_cryptid seed 44,
   1.64% ± 0.51% below the best before, the Cryptid-first Flush cut at 64 rounds, now picks a line
   1.5% ± 0.6% above the reference's best), but nothing in the budget changed, so the risk stays: with chases worked out dig by dig (2026-10-05) wall_cryptid seed 42 picks a plain Two Pair 1.01% ± 0.47% below the reference's best, the Cryptid-first Flush (passes, barely).
   How each move left the race is now recorded (`compare::Race::left`, printed by
   `search_against_reference`), 2026-10-05: on wall_cryptid seed 44 the Cryptid-first Flush,
   0.14% below the reference's best, was called clearly worse after 32 rounds (a steady small
   money edge, no spread, before a rare lost round could show). "Clearly worse" now counts a
   round in the move's favour not yet seen (rule of three, where a round can be lost
   outright: Best play); with it no move near the best is called worse early, and every pick
   still passes (seeds 42–44 every fixture, 45–46 wall_cryptid; seed 42 0.98% ± 0.44% below the
   best, seed 44 0.31% ± 0.54%, seed 46 0.53% ± 0.49%, was on the best). The budget's cut
   then ranked by value on few rounds, with the same blind spot; it now ranks by the same bound
   as "clearly worse" (`compare::better_by`: each move's paired difference to the leader, the
   unseen round counted, less 2 standard errors), 2026-10-05: wall_cryptid picks the
   reference's best on seeds 42, 43 and 46 and is 1.28% ± 0.49% above it on 44; every other
   pick passes as before (seeds 42–44, every fixture). What's left: where far more moves are
   within 1% than the budget keeps (big_blind_keep_spade_ace: 77–108 of 436), which near-tie
   is picked is still noise (seed 42 now throws the A♠ the owner objected to, 0.50% ± 0.30%
   below the best, as close as the line it picked before); the cut is a cost limit, and a
   larger first batch is the lever if that matters. It does matter where the leaders are far
   apart from the rest but noisy on 32 rounds: the first cut threw out the best move on
   boss_hook_ante1 seed 44 (2026-10-09, 5.1% below the best) and on big_blind_crafty_close_race
   seed 42 (2026-10-10, a history state the last-hand change moved: its two best moves, 0.33 and
   0.32, cut "budget after 32 rounds", the pick 31.9% ± 4.2% below; seeds 43 and 44 pick the best).
   Why (2026-10-11): on crafty, 355 moves still in after 32 rounds had about 54 distinct
   results between them (a round's value is its win, spare hands and money, so different moves
   can match round for round), so the 48 kept held 17 distinct results and the best sat 57th;
   moves with the same results differ in the reference (0.33 down to 0.17), so one per group
   can't stand for the rest. On the Hook state the results were distinct, but 32 rounds barely
   ranked them (the cut's order against the reference: correlation 0.27; the best three 78th,
   117th and 222nd). Since 2026-10-11 the budget halves many moves (`compare::halving`:
   successive halving from a first batch of 16 rounds, 436 → 218 → 109 → …, never below the
   table): every fixture in a blind on seeds 42–44, 2 misses → 0, the mean gap to the
   reference's best 1.40% → 0.14%, 7 picks moved (6 closer, keep_spade_ace seed 44 −0.32% →
   +0.17% among 163 moves within 1%). Halving from 32 rounds picked the same but made the quick
   pass 34% slower (Antes 5–7 40–75%); from 16 rounds −4%. The history check then found a pick
   80% worse in a round won 3% of the time (fixture `hopeless_glass_junk_play`): the first 16
   rounds were lost by every move (the same draws), and `paired` showed them all equal on it
   (3 × the largest round value, 0, within 1% of the leader's, 0), so the race ended on no
   evidence; this was there before (at 32 rounds, less often). Nothing is now shown equal on
   rounds all worth nothing. The rounds raced on 101 of the owner's states rose 13% (Antes 4–6
   20–31%, mostly near-hopeless rounds that had stopped on that false tie). History check: 15 of
   149 picks moved, the crafty state BETTER (+31.9% ± 8.1%), 5 ties, 9 unclear (at 1,600–6,400
   rounds within 1%, or noise in a round won 2% of the time), no WORSE. What's left: which
   near-tie is picked where hundreds are within 1% is noise (keep_spade_ace); the target search
   (`TARGET_BUDGET`) still cuts to a fixed 12 after 16 rounds, however many sets; a round no
   move can win races to the cap (no finding separates moves all worth 0: 2–3× the rounds,
   ranked in the end by how close lost rounds came; racing on that measure while nothing is won
   would stop it early, but would also rank rare-win rounds by it, unmeasured); in a group of
   moves with the same rounds, all won (closeness is 0 then), the cut's boundary falls by the
   cards' order. 2026-10-18 (after Best play's round took the blinds ahead in the odds, gap 18):
   on `ride_the_bus_queens_dig` seed 42 the pick (play 10♦ 8♦ 6♣ 4♦) is 3.3% ± 1.0% below the
   reference's best (discard Q♣ J♥ 6♣ 3♥, cut by the budget after 16 rounds); seeds 43 and 44
   pick it. Both keep the Queens unplayed.
   2026-11-14 (main PC, 9a61813; gap 20's undecided moves): on the history sample's 134 owner
   states with a race, the rounds past 512 were 9.9% of Best play's raced rounds (past 1,024:
   3.7%); 46 races ran to the cap (4 on rounds no move wins), leaving 78 moves undecided outside
   those 4. Each played on 1,600 fresh rounds of its own beside the leader, they averaged 0.91%
   below it, 33 more than 1% (4 of them shown so by 2 standard errors), none ahead of it by 2
   standard errors. Tried: a stop for a move shown no more than 1% better than the leader (the half
   of "equal" that bounds how far it could be ahead, `−m + 2se < 1%` of the leader's value with m
   the leader's lead over it, once enough rounds are in, as for equal; no new number), undecided as
   at the cap where the leader it was found against stands, as a tie does. It cut the rounds 6%
   (14% on the 48 states it stopped in, 18% on the slowest, 7JR7ZTZ6's Ante 7 discard, which still
   takes minutes) and moved 6 picks: 1 tie (0.00% ± 0.00%) and 5 unclear, 4 of them leaning to the
   old pick (−1.91% ± 1.43%, −1.14% ± 0.63%, −0.91% ± 0.93%, −0.41% ± 0.55%; +0.52% ± 0.77%;
   together −3.9% ± 2.0%). The 319 moves it left undecided (stopped or at the cap) were as far
   below their leader on fresh rounds as the 78 at the cap before (0.88% against 0.91%): what it
   costs is which near-tie ends as the leader, picked on 512 rounds instead of 1,600. It shows
   where picks moved: on 3L1TV9BZ's Ante 4 the stop's leader was 1.2% below the old one on the same
   1,600 fresh rounds, and three moves it stopped were ahead of it there by 2 to 3.5 standard
   errors. So the rounds past 512 aren't shown to be spent for nothing: with 8 to 24 moves left (8
   kept past 256 rounds, more where the halving of a big field keeps more: 24 of 1,524) they decide
   which of the near-ties ends as the leader, the picks the stop moved leaned worse (not shown by 2
   standard errors), and the 6% it saved is small beside what the slow states take. Rejected; the
   rounds stay. Not timed: the owner's three Ante 7 states at The Mark (7JR7ZTZ6, gap 20; one of
   them in the sample, the 18% above), the built hand (gap 20), whose 7 blind plays of face-down
   cards may be the case where more rounds buy nothing (not measured).
2. **Best play and the simulated round try one target per consumable** (a simulated round
   that draws a better target doesn't switch to it), the one its search chose by the Ante 8
   projection (ties listed, not weighed by this round), as its "use now" move. Targets that win this
   blind but leave a weaker deck aren't tried. The general fix comes with the next gap: the
   race's best sets go to Best play as separate uses, once a simulated round values the deck
   it leaves. A target that wins this blind is a smaller case, measured 2026-11-21 at 8208304
   and not built (CLAUDE.md step 2): 264 of the owner's 2,347 saved states in a blind hold a
   consumable that goes on cards, in 91 blinds one other than The Hanged Man (whose destroy the
   round in progress doesn't play, `sim::effect_on`). On each of 23 of those blinds' last state
   holding it (the 13 left with 2 hands or fewer, 2 of the 3 a run's history ends in, 8 more),
   Best play's quick pass wins 17 at 100% without it, uses it in 4 (two at 88%), plays one at
   99.7% without it and loses one: EH6FFRAK's Ante 7 Big Blind at 2.8%, which Justice's best
   Glass lifts to 4.8% (`whatif`, 400 rounds), its boss next at 0.2%. The third, LVZ4W3KB's
   Ante 4 Big Blind (The Magician used with 4 hands left), is not this case: the race's target
   there, 9♦ 7♠, is the best of 5 pairs tried for the blind too (`whatif`, 14% → 31.5%), though
   Best play plays on without it at 29% (why: not read). One of the other 67 checked at its
   start (7JR7ZTZ6, Ante 8's Big Blind, The Sun) wins at 100% without it. The bot holds none
   in a blind: it uses a pack's at once and buys no shop one (gap 31), and none of the 161
   blind selects it saved a game state for holds one. The fix it takes, the race weighing each
   of its rounds' projection by whether the blind in progress is won on that round with the
   set used, is the parked card "A tarot whose target wins this blind is used".
3. **Random effects and DNA reach only part of the search.** Aura's random edition isn't a
   Best play move (random outcomes aren't turned into `sim::Use`) nor counted in "cards worth
   drawing" (`play.rs` reads `consumable::card_effect`, certain effects only); DNA's race
   prices the hand a copy costs by a share measured apart (on your projected board, not round
   by round on the same draws), and tries only the opening hand, not the cards you'd see after discarding first (card.lua: DNA checks
   `hands_played == 0`). Blue Seal planets are counted by `sim::seal_planets` (cards actually
   held, free slots) in a simulated round and by `seal_planets_a_round` (expected, the slots your other consumables leave at round end)
   in the projection. The general fix: random outcomes as moves with weights in Best play, and
   a hands field in the deck projection so DNA's race weighs the hand on the same rounds.
4. **The simulated round only reports planets, money, hands left and the best card it drew
   for a held consumable (`seen`).**
   *In play:* you hold a tarot that won't help win this blind but would leave a better deck for the
   next ones. The simulated round doesn't look at the deck it ends with, so Best play doesn't
   name it for that.
   It should report the board, deck and consumables it ends
   with, valued by `LongRun`, and let the look-ahead weigh more than what `RoundGoals` counts
   (seal planets, money, the jokers a round changes: since 2026-10-14 the look-ahead weighs all
   three, gap 18).
5. **Valuation is still split.** Deck changes are valued in `value.rs` (`deck_stats`) but not
   yet through `Gain`; the money a deck's cards earn is measured as a joker's since 2026-12-02
   (`LongRun::deck_income`: the round's money on this ante's plain blinds dealt from the changed
   deck against yours, `money_board_on`, `money_difference`; register "A joker's money"), once
   for a change however many decks it leaves (a random effect's outcomes, what a face-down card
   could be), in a target race of more than 4 changes one per effect over all its sets to cut
   them, its leader and the changes as good as it (up to 4) then raced again on their own (so a set cut early isn't told apart by its
   money: a Hanged Man on a Gold card or a plain one), and the draw pile's cards worth drawing
   screened on one over all the kinds, where it was the projected rounds' money (never won, so Gold cards held, Cloud 9's 9s and the hands left
   paid nothing, and noise of up to ±$2 an ante passed its $0.5 threshold). A payout the game
   rolls is noise in that measure: one Lucky card's money (about $0.55 a round on a plain Ante 2
   board, standard error ~$0.35 on 96 rounds; measured 2026-12-02 on 728d24b with this change) mostly doesn't clear its 2 standard errors and
   counts as none, where the projected rounds read it high (up to $7.50 an ante for one card, on
   728d24b).
   The money rounds deal by card, not by position (`value::pair_decks`, `dealt_order`; the
   round's own shuffle skipped, `RoundStart::ordered`): your deck in one order a round, the
   changed deck's cards where yours were (a card changed in place where it was, its rank or suit
   too, one added at a drawn place, one destroyed leaving its place, the cards the blind's set
   adds at drawn places), so a deck of another size (a Standard pack's
   card added, DNA's copies, The Hanged Man, Cryptid) or order is dealt paired with yours as
   an in-place change is (its round targets, Idol's card or Mail-In Rebate's rank, drawn from
   its own cards: those rounds partly unpaired); dealt by position, every Standard pack kind read below none on a shop
   (BLZMQ7NJ ante 5) and your own deck reversed read $2.95 against its own $5.06. The rolled
   payouts and those targets: the queue's "What's left of gap 5: rolled payouts, round targets"; the voucher, tag and Emperor
   formulas, and the shop ranking spend leftover money on rerolls in each of its three
   factors (the projection's spare money is one budget for levels or events, but not yet for
   the rerolls and packs `Spending` and `money_value_with` count); a price lowers
   Constellation and main-hand levels below what you already have (only event Mult is
   protected); a concrete pack's skip counts as one more on top of the projection's; DNA you own isn't projected with its copies (only one you could buy is: `round_effect_long`), and one you'd buy is its board (one hand fewer) times its deck change, measured apart; the rerolls `Spending`
   and `money_value_with` assume don't grow Flash Card; the projection keeps a joker debuffed by
   the current boss debuffed (so it doesn't grow either). The general fix: deck, joker and hand-size fields in `Gain`, and each dollar
   spent once in one model.
6. **The simulated player's policy (`decide_cards`) is still partly a rulebook.**
   *In play:* the odds on a blind come from a simulated player that follows quick rules, and it
   misses lines you'd find, so a blind can read harder than it is.
   Behind, a
   chase is decided by expected points before the round's last hand (on it, by the chance to
   reach the score still needed, at the end of this gap): the rest of the round with it, worked out dig by dig
   as the policy plays it (`chase`: honest odds, a lesser plan it keeps alive valued where it
   ends the chase, a failed chase valued at the hand it leaves, a junk hand costing a hand),
   against playing on. On pace it's still rules: one card away, breaking the best play's draw,
   and half a best play more than playing on (`ON_PACE_MARGIN`). A search inside every simulated round (the oracle in
   `tests/player.rs`) costs hundreds of times the policy, and the advice runs simulated rounds
   everywhere, so it only measures (its alternatives follow the game's hand rules: suits as
   flushes count them, runs with Four Fingers and Shortcut; a straight flush's suited run
   isn't one of them, so its gap is understated where those decide). Predicted against made
   (every board, 1,000 rounds, 2026-10-05; before the dig-by-dig chase in brackets): straight
   flush 55% / 50% (74% / 60%), Four of a Kind 25% / 18% (58% / 13%), Full House 66% / 64%
   (88% / 66%), straight 87% / 65% (85% a straight or better), flush 94% / 72% (80% or better).
   Known misses: before the round's last hand a chase is weighed in points, not the win (what's
   past the target counts as much as what's short of it), yet every cap at the score still
   needed lost (below, and on the last hand alone again 2026-10-29), and so did a step at the
   score needed on the later hands' average (2026-12-02, at the end of this gap: with no spread
   it calls playing on lost on every off-pace hand); since
   2026-10-10 the last
   hand digs while a discard is left, and since 2026-10-29 its chase is weighed by reaching the
   score still needed (at the end of this gap), a last hand whose best play wins on its average
   but not surely (Lucky cards, Misprint) is still played without the free discard (on pace), and "play on" with a win on
   the table (`play_on_instead`) still ends at the last hand whatever discards are left; after a
   dig, made, failed or stopped, a later hand is worth a later hand of playing on the hand you
   hold now (`later`, from `playing_on`): the growth of what you hold, not of the hand played
   then (a Flush made on Spare Trousers is credited with the Two Pairs' growth, a Straight on
   Runner without its own, a failed chase's hand with the growth of cards it threw), and a lesser
   plan ends the chase by the flat pace (its score every hand left); the general fix is each
   branch's own `playing_on`, from its completions; a later dig is decided against the hand the dig leaves, not by the policy's
   own test at its next decision (which sees the new cards, and on pace its margin and rules);
   when the policy doesn't chase, it still discards toward a better best play while behind,
   which is worth more than playing on it's compared with; a junk hand's own
   points aren't counted; flushes and straights are still predicted well above made, since a chase is
   also cut by a better plan after a dig and by hands that aren't plans (a Full House from
   Three of a Kind); a lesser plan's progress across digs isn't counted (only its cards in one
   dig); a plan's score holds the cards worth holding beside it, and when the score reads held
   cards also the rest of the hand then (the dig's leftovers and cards drawn, since 2026-10-16),
   but not as a hand of its own (a pair among the cards drawn); the oracle (200 rounds a board) wins 3.6 points more on average (4.1 before the
   dig-by-dig chase), most with pairs and 3 discards (9.5 ± 2.4), Smeared with 1 (9.5 ± 2.4), held
   cards with 3 (9.5 ± 2.4), faces with 3 (7.0 ± 2.4) and high cards with 3 (7.0 ± 3.8); on the mark_facedown_spade_kept fixture's fresh round 5.0 ± 2.4 (2026-11-06; about as much at its live hand's mid target, where valuing the face-down choice over the draws didn't close it, gap 25 (a)); on the boards added 2026-10-09 (1,000 rounds) most with two Spare Trousers and 3 discards (9.8 ± 1.4, under The Goad 13.3 ± 1.4) and on the goad_digs_gold_three fixture's fresh round (14.4 ± 1.4): pace took every later hand to score like the best play now, which one strong card inflates (there, a Bonus pair of 3s counted as on pace, so Best play threw the Bonus Gold Seal 3); since 2026-10-11 playing on counts what the jokers grow or fade by each hand and the round's memory of it (`playing_on`), and the Two Pair plans and the last hand's dig took most of the rest: kept, the Bonus 3 is 0.69 ± 0.39 points below a plain one there (was 2.5), keeping beats throwing it, and the same cards are still taken to come back every hand; on pace, a
   chase is weighed by score (`ON_PACE_MARGIN`), not by what the round is
   worth (`RoundGoals`: spare hands, discard money), though the round is likely won either way;
   plans cover seven kinds of hand (Two Pair from a Pair and a Full House from Three of a Kind
   since 2026-10-10: the Spare Trousers boards' win rates +13 to +20 points, their oracle gap
   15.0 → 10.0 and 6.5 → 1.5; a plan's odds count only the ranks it keeps, so a pair among the
   cards drawn isn't counted, which is why it keeps at most two singles, `AIM_SINGLES`); playing
   on (2026-10-11; 2,000 rounds a board: mean 61.03% → 61.34%, nothing else moved; the
   benchmark 42.3 s → 46.1 s, a play searched again only when what it scores by moved): Spare
   Trousers with 3 discards +7.6 points (oracle gap 10.0 → 4.0), with 1 +1.3 (1.5 → 0.0), the
   growers with 3 +2.3 (6.0 → 2.5), under The Goad +4.4 and +2.2 (the gap with 3 discards stays
   at 14.0: the oracle gained as much); the growers with 1 discard −1.6 (real at 8,000 rounds):
   a growth that depends on which cards are played or thrown (Ride the Bus resets on a face card,
   Green Joker loses Mult to discards, gap 8) is counted as if the same cards came back each
   hand, more than the round gives. On the boards added 2026-10-11 (2,000 rounds, the half
   points of the player before): Card Sharp, Acrobat and Obelisk +11.4 with 3 discards (the gap
   16.0 → 18.0 ± 3.5: the oracle, which plays its futures with the policy, gained as much),
   −1.6 with 1 (Card Sharp's ×3 for a hand type again counted as if the same cards came back,
   the gap 1.5 → 4.5 ± 2.2); Ice Cream and Seltzer −0.9 with 3 discards (8,000 rounds; the gap
   2.5 → 4.5 ± 2.1: Ice Cream's fade lowers the pace a little and the player digs a little more
   often, not explained further); the one-hand rounds and the rest within 0.2. The same assumption overcounts Vampire (it eats the
   enhancements again every hand) and undercounts Hiker (its chips on the played cards are lost)
   and Lucky Cat: the board steps on with every roll failing, so growth on a roll (Lucky Cat,
   Space Joker's level) isn't counted. The round's
   memory is the game's (The Arm lowers the hand, Card Sharp, Obelisk, Supernova and Acrobat
   follow, The Mouth's lock holds whatever is drawn) but for The Eye's ban on the hands played
   since: with the cards held standing in for the ones drawn, every later hand under The Eye was
   a lesser hand of these cards, and the player dug where it should play (the trousers_eye board: 42.2% and 40.8% with 3
   and 1 discards against 50.1% before the change; without the ban 53.5% and 51.4%, the oracle
   gap 5.0 → 4.0 and 6.0 → 6.5), which in turn counts a growth The Eye would stop (Spare Trousers
   credited with Two Pairs that can't be played again); both are the cards held taken to come
   back. Dealing the later hands from the draw pile instead (4 seeded deals of the pile in an
   order of its own, the cards left after each play and the ones drawn, the board stepping on;
   2,000 rounds a board, 2026-10-11) was rejected: with no discard spent on a later hand the
   17 older boards' mean fell 61.34% → 55.93% (plain with 3 discards −24.2), with the discards
   left spread over the later hands 57.60%, and also asking that playing now beat throwing the
   cards outside the best play first (both on the same deals) 57.37%, at 1.6–2.2× the time.
   Split in two: drawn hands in the on-pace test alone 57.63% (the whole loss: the player spent
   its discards chasing and then dug with junk hands, a High Card junk dig first in 17% of plain
   rounds against 5%), in the chase's `later` alone 61.43% (within noise, at 1.8× the time). The
   reason is general: three of four hands are later ones, and a drawn estimate barely depends on
   the hand held, so the pace stops judging that hand and asks only whether the round is
   winnable on average, a coin flip at targets near the half point; the cards held taken again
   are what make it a test of this hand. A fix for the over-counts must keep that: correct what
   the cards held taken again would repeat that real draws wouldn't (a hand type again for Card
   Sharp and The Eye, a growth's condition), not replace them; a straight two ranks away is dropped when a straight one rank away keeps the same
   cards (an odds judgement the chase now makes itself); face-down cards are planned with as if
   seen. It cost time (a simulated round about 40% longer, mostly the best play of the hand each
   plan's dig leaves, worked out for every plan in every decision), won back by speedups that
   leave every decision identical (2026-10-05; `player_win_rates`, 2,000 rounds a board, the
   average of 3 runs on one 4-core machine: 34.3 s before the chase, 47.8 s with it, 30.5 s
   now; the same per-board results to the last digit; on the owner's machine 34.1 s → 20.8 s,
   and the private fixtures' full analysis 169 s → 107 s, its snapshot identical): the best plays of a decision's hand and
   its parts share hand detection, and floors no held card takes part in (`HandParts`,
   `Outcome::held_used`); a floor that rolls nothing is its average (`Watched`); draw odds are
   cached like flush odds; 5-card plays that can't all score skip detection; no formatted card
   keys in `aims`. What's left is mostly the best play of each decision's own hand (the
   scoring engine, about 40%) and `aims` (about 12%). Already tried and rejected (paired against the version before on 6,000 fresh rounds a
   board, seed 1234, 2026-10-05; the oracle (fixed hand rules) judged the moves where the third
   one differed on Four Fingers + Shortcut and Smeared, 3 discards: the old moves won 101 to 23
   and 120 to 31, −6.6 and −6.4 points a move): the old rule (odds × score × (hands − 1, 1 to
   2) against the best × hands, a failed chase worth 0) with honest odds worked out dig by dig
   (one dig alone never passes, so a one-card-away straight flush the old rule made 99% of the
   time was never chased: −6 to −7 on those boards); the old rule on every dig's odds with
   plans ranked by honest value (−0.04 ± 0.06); its form with the hand a chase ends with valued
   (+0.01 ± 0.08: plain +4.3, Four Fingers + Shortcut −7.5, Smeared −6.2), the failure at the
   best play (−0.30 ± 0.07), later digs weighed against the cards kept (−0.11 ± 0.06); points
   capped at the score still needed, in the old form (−0.34 ± 0.12) and in the expected-value
   form (−0.49 ± 0.11; 4 points lost before, 2026-10-04); expected points with lesser plans on
   their middle completion (a flush draw's can be a straight flush: the straight was crowded out
   of the finalists, straight −0.55 ± 0.17); never chasing on pace (+1.15 against +1.71 with the
   0.5 margin; both margins measured before the hand a chase leaves counted the cards worth
   holding); dropping the on-pace one-card-away rule (+0.08 ± 0.03 more, but held cards −1.9 ±
   0.25; again −1.83 ± 0.24 with the hand a chase leaves counting the cards worth holding); a
   junk hand's own points counted (the best play of the cards it throws, at every junk dig:
   −0.55 ± 0.09, faces with 1 discard −2.7, discards −2.6; Four Fingers + Shortcut +2.4); lesser
   plans found among the plans of the hand a dig leaves rather than the hand's own plans
   (−0.03 ± 0.05: Smeared +1.0, plain −3.9 with 3 discards, and slower). The 10% odds floor and the (hands − 1, 1 to 2) factor are gone: the comparison makes
   them redundant (identical results without the floor). The general fix: weigh a chase by what
   the round is worth (`RoundGoals::value`, the win first), on pace as behind, with the best
   play after a dig estimated rather than kept. A dig's cards (`dig_for`: the up to 5 of fewest
   chips outside the plan and the cards worth holding) break ties by their place in the hand: a
   10, Jack, Queen and King are all 10 chips, so which of them a dig throws is the hand's order,
   not what each is worth held or toward another plan, and since 2026-10-16 that order also moves a
   plan's score through the cards its dig leaves (seen in a review, 2026-10-16; older
   than it). A plan more than one card away is completed by random fills drawn from its fits in
   the pile's order (`aim_completions_held`), so the same cards in another order can score it
   differently (older than that change). Three stand-ins answer "what's held beside a play": playing on
   takes the cards held now to come back every hand (`playing_on`), the cards worth holding are
   measured left out or, under The Hook, against one card drawn (`held_value`), and a dig plan's
   completion holds what its dig leaves and cards drawn (`held_beside`); one function for the
   hand held after some cards change, called by all three, would keep them from disagreeing
   (the same review). Cards that pay at the end of the round while held (Gold, Blue Seal) are set
   aside before a decision (`decide_with`) and held beside none of these scores: under Blackboard
   a red Gold card held doesn't stop its ×3 here, and Raised Fist never reads a Gold 2 (the
   same review; older than it). Since 2026-10-16 a plan's completion holds the cards drawn beside it, so plans on
   Raised Fist and Blackboard boards are no longer undervalued against playing on; the player
   chases more there (Raised Fist with Joker 4h1d: 0.13 junk hands a round played to dig, none
   before; flushes 46% more often) and two scratch boards lost a little (Raised Fist 4h1d −1.7 ±
   0.3, Blackboard 1h3d −0.8 ± 0.3 points): the chase's optimism above, which the undervalued
   plans had offset. The oracle (200 rounds) says the new chases on Raised Fist 4h1d are the wrong
   ones: its gap +4.0 → +7.0 ± 2.6 (the player 49.0 → 45.5%, the oracle level), Blackboard 1h3d
   +4.5 → +5.5 ± 2.8, Raised Fist 4h3d +18.5 → +12.5 ± 3.2; the junk-hand dig the chase takes
   with one discard left is where to look.
   **The round's last hand, 2026-10-29.** Most one-hand rounds (The Needle) were far behind the
   oracle (200 rounds: plain 17.0, discards 18.0, growers 19.0, straight_easy 22.5; 9.2 on
   average over the 25).
   Logged where the two differed on plain_1h3d and discards_1h3d: the chase weighed the last hand
   in points, so it kept the plan with the most points on average (a flush draw whose completions
   score far past the target, or nothing) over the one most likely to reach the score needed, or
   played on with a hand that can't reach it. Since then, on the last hand with a discard left
   (`decide_cards_with`'s `reach`), every hand the chase can end with is worth the score needed
   when it reaches it and nothing when it doesn't (`reached`): a completion counted one by one
   (so no screen on the middle completion, every plan in full), a lesser plan by its share of
   completions that reach, playing now by its share of rolls that reach (`play_reach`, the 8
   fixed rolls), each at the better of the discards left and none since the policy burns them
   first when that scores more (`burn_reads`, the same roll for both); a flush already made is a
   plan there (one more of its suit: four of a suit and a fifth in hand is otherwise played as
   is, never improved). Where no plan reaches on its estimate (every plan worth 0), the
   decision is made again in points: the estimates can't see a pair among the cards drawn or
   held cards gathered by later digs, and the fallback discard isn't valued, so 0 there doesn't
   mean the round is lost. The burn's own inner decision (`burn_pays`) now takes the score
   needed rather than none, off pace: on 4-hand boards its lesser plans may end a chase there,
   which moved no 4-hand board beyond 0.3 points. Measured (20,000 rounds a board, base 736d196
   against the change as committed, after the second review below, 2026-10-29): the mean 59.76%
   → 62.05%, the one-hand boards 54.62% → 61.39% (plain 54.6 → 72.2, straight_easy 53.7 → 73.3,
   growers 49.6 → 70.4, discards 54.5 → 71.9, faders 50.6 → 69.5, straight 54.6 → 65.5, ranks
   51.9 → 59.4), every 4-hand board within 0.3 but high_card_4h3d 77.3 → 78.4; lower: held_1h3d
   −2.7, high_card_1h3d, trousers_1h3d, flush_club_1h3d and held_hook_1h3d −0.5, castle_1h3d
   −0.4, discards_4h3d −0.2 (the rounds are paired; all but held within about 1.5 times the
   20,000-round error). The oracle gap (200 rounds) on the 25 one-hand boards: 9.2 points on
   average → 3.4, plain 17.0 → 3.0 ± 1.9, discards 18.0 → 3.0, growers 19.0 → 1.5, straight_easy
   22.5 → 1.5, faders 19.0 → 4.0, straight 12.0 → 3.5, held_hook 12.0 → 10.5, held 4.5 → 1.5
   (the oracle lost as much as the player there, 59.5 → 45.5: it plays its futures with the
   policy); wider: castle 3.5 → 6.0 ± 2.1, flush_smeared 4.0 → 6.5 ± 2.6 (the player 57.5 → 50.5
   at 200 rounds, −0.1 at 20,000), flush 0.0 → 2.0, enhanced 2.5 → 3.5, hit_road 3.0 → 4.0;
   plain_4h3d 1.0 → 1.0. Cost: the benchmark 235 s → 213 s at 20,000 rounds (a shared machine),
   but the flush boards' last hands slower, every plan scored in full and the made flush a plan
   (flush_smeared_1h3d 0.85 → 2.28 s, flush_1h3d 0.71 → 0.97 s); Best play's own time on such
   boards not measured. `player_values` (20,000 rounds): the mean value 0.5451 → 0.5437, square_4h3d
   and seals_growers_4h3d −0.009, castle_4h3d −0.002, seals_4h1d +0.0035; all of it the boards'
   targets, which the goal-less player sets at its own half point (`half_point`) and which rose
   with it (square_4h3d 1879 → 1887, seals_growers_4h3d 1324 → 1330): at the old targets the
   change is 0.5451 → 0.5456, no board lower. Tried and
   rejected (2,000 rounds a board, one-hand mean): points capped at the score needed 53.28%
   (below the base's 54.6: a cap gives the plans past the target nothing extra but still weighs
   the short ones by how close they get); the step alone, no points where nothing reaches,
   58.61%; the fallback discard valued by drawing its redraw (Monte Carlo, on the version before
   the made flush's plan) lifted held_1h3d 45.5 → 49.9 but cost 3.4× the benchmark's time and
   lowered plain and straight_easy (the made flush's plan alone then took held_1h3d to 51.0, so
   that lift is not evidence for the version committed); the made flush
   as a plan on every hand (flush_smeared_4h3d −4.8) and the burn in every completion
   (discards_4h3d −4.3): before the last hand the points chase doesn't charge a spent discard,
   so a plan that only reshuffles a made hand looks free there. **held_1h3d's −2.7, located
   2026-12-01:** not the fallback discard. Logged on the rounds 736d196 won and the change lost
   (held_1h3d plays identically at 92da01f and at ffa4338): the player broke a made Two Pair
   (its Full House reaches the score needed with a Queen held) to chase a flush or a straight
   with two or three of its cards. Where the score reads held cards, a completion is scored with
   the cards drawn beside it (`held_beside`), and on the last hand each such draw counts all or
   nothing (Raised Fist's lowest held card, Baron's Kings decide whether it reaches): on the 4
   draws (`HELD_DRAWS`, measured in points) a plan reads in quarters of the score needed (on the
   rounds traced every plan 0 or ¼), the same 4 draws for every plan, so the Full House and a
   flush draw both read ¼ and the plan with more draws to complete won. Since then the last hand
   scores completions on 16 draws (`HELD_DRAWS_LAST`, the register). The test
   `the_last_hand_keeps_a_two_pair_whose_full_house_reaches_with_the_cards_held` is the traced
   round's first discard (it fails on 4 draws). Measured (20,000 rounds a board, paired, against
   4 draws): held_1h3d +2.9 ± 0.3 (50.2 → 53.1%, 736d196's 52.9), held_hook_4h3d +0.1,
   held_hook_1h3d +0.0 ± 0.2, trousers_goad_1h3d −0.1 ± 0.1, enhanced_hook_1h3d −0.1 ± 0.1,
   enhanced_1h3d −0.3 ± 0.1 (55.6 → 55.3%; at 32 draws too, so not the sampling; inferred, not
   traced: plans that read 0 on 4 draws, and went to points, are chased there on small chances
   whose reach on the held draws leaves out the held cards a later dig gathers, and the fallback
   discard isn't valued); seven 4-hand boards 1-5 rounds of 20,000 apart; so the boards whose
   only reader is Steel cards (enhanced, trousers_goad, enhanced_hook, most of the owner's reach
   below) lean slightly lower, their last hands 23-34% slower, and only the board whose jokers
   read held cards gains; the other boards not a round different (no held cards read). 8 draws
   took held_1h3d only to −1.2 against 736d196, 32 no further than 16. Tried and dropped
   2026-12-02 (d0f7636, reverted after a fan-out review): a floor under which every chase was
   weighed in points (1/16 of the score needed, where completions are scored on drawn held
   cards) took enhanced_1h3d to +0.3 and the others to +0.4, but it was a hand-set cut no test
   pinned, gating the chase's whole value (odds times reach) where its reason covered only the
   reach, and its gate (`score::held_read`) also holds for Reserved Parking (money only) and one
   Steel card in the pile, where its losses on every board would show (not measured: no bench
   board holds them; straight_easy_1h3d −1.9 ± 0.2, trousers_eye_1h3d −0.5, straight_1h3d and
   hit_road_1h3d −0.4). The mean 60.83 → 60.85%, the one-hand boards 60.27 → 60.35%; the
   benchmark 543 → 551 s here, the last hands of boards reading held cards slower (held_1h3d 7.7
   → 8.4 s, enhanced_1h3d 3.2 → 4.0 s, held_hook_1h3d 39.7 → 43.5 s, enhanced_hook_1h3d 13.2 →
   17.6 s). The oracle gap (200 rounds, ffa4338 against the change; the other boards play
   identically) moved by less than the two runs' combined error on the six boards that moved:
   held_1h3d +1.5 → +2.0 ± 1.9 (the oracle too 45.5 → 52.5%: it plays its futures with the
   policy), enhanced_1h3d +3.5 → +5.0 ± 2.1, trousers_goad_1h3d +0.5 → +2.0, held_hook_1h3d
   +10.5 → +12.0 ± 3.4, enhanced_hook_1h3d +4.5 → +4.0, held_hook_4h3d +0.5 → −0.5 ± 4.0. Reach
   on the owner's games (a scan of the saves, about the code's gate: Steel cards anywhere in the
   deck, Reserved Parking alone left out, 1 state): 2,766 of 6,296 saved states (44%, 24 of 52
   runs) hold a board whose score reads held cards (mostly Steel cards), so every simulated
   round they analyse has such a last hand; 35 of the 88 saved last hands with a discard left
   are on one. Timing (old against new, 71f96d9): the owner's 10 states quick −1%, shops +2%; 6
   such last hands and 3 shops of held-card boards +2% and +1%. No `player_values` board reads
   held cards (their rounds draw nothing beside a completion, the same code as before). What's
   left: the policy's fallback discard (what the hand redraws when no plan is chased) still
   isn't valued on the last hand; the last hand's three reach estimates have three resolutions:
   a plan's on 16 held draws, playing now on 8 rolls (`play_reach`), the hand a dig leaves on 4
   draws, its average then checked against the score needed (`left_after`, `reached`), not each
   draw's reach (one budget for all three, or held cards scored exactly over the pile's kinds,
   would make them alike); on a board with random effects that reads held cards a plan's
   completions take one roll a held draw, 16 there against playing now's 8; the policy's
   estimates of a decision asked (`policy_estimates`, `decide_unseen`'s face-down choice) have
   no points fallback; the held draws are gated on `score::held_read`, which also holds for
   Reserved Parking (its held effect is money only): there 16 draws change nothing a score reads
   but cost, and on a board with random effects a completion takes 16 rolls in place of 8
   (`held_individual` split into what reads the score and what pays money, in the engine, would
   end both); plans tied on reach (equal shares) have no second key, so the order found decides;
   before the last hand the chase still counts points (a step on the later hands' average lost
   there, below); the burn is modelled by the discards' count alone (`burn_scores`, and so
   `burn_reads`, a completion's board and `play_reach`), not the discard's whole engine step
   that a dig is charged (Green Joker's Mult, Ramen, Castle, Yorick, Hit the Road: gap 8), so on
   such a board a completion after the burn is scored a little high; on pace only the plans one
   card away that break the best play's draw are chased there, and the fallback discard isn't
   taken, so a last hand that wins on its average but not surely mostly still plays without its
   free discard (the known miss above). After the second review: `ON_PACE_MARGIN` (in points,
   against values that are the score needed times a chance, almost never met) no longer applies
   on the last hand (20,000 rounds against the version before it: high_card_4h3d 77.0 → 78.4,
   every other board within 0.3), and points are asked only where playing now doesn't reach
   either (no board moved: a best play that reaches on some rolls beside plans that never do
   isn't on the benchmark).
   **Before the round's last hand, 2026-12-02: measured, not worth it.** The oracle (200 rounds,
   43f76ac) is 4.0 points ahead on the 58 four-hand boards on average; widest memory_4h3d 19.0 ±
   3.1, trousers_goad_4h3d 15.0, hit_road_4h3d 13.5, flush_smeared_4h3d 9.0, straight_fish_4h3d
   8.5, faces_4h3d 8.0. On twelve boards (those six but straight_fish, and enhanced_hook,
   growers_hook, straight_easy and pairs with 3 discards; trousers_eye, memory and high_card with
   1) every decision the oracle weighed before the last hand (9,038) was logged with each move's
   points from now on 24 fresh futures played to the round's end, won or not (not the futures
   the oracle picked on, whose wins would select for points). Of the 1,056 decisions the oracle
   took over, in 789 (75%) its move also scores more points (median +6% of the score still
   needed): the policy's estimates ranked the moves wrong. The other 267 (25%; 23% of the
   oracle's gain there) are where the policy's move scores as many points but wins less: the most
   a measure of the chance to get through could move before the last hand, about 0.9 of the 4.0
   points on these boards (an upper bound: the gain is read on the oracle's own futures). Off
   pace the futures score a median 0.44 of the score needed more than the policy's estimates, on
   pace about 0.28 less, plays and discards alike: playing on takes the cards held again, so the
   hand's luck repeats. As it falls on every move alike it doesn't explain the ranking errors
   (the later hands cancel between moves with as many hands after them), and drawing the later
   hands in the chase's `later` was measured within noise 2026-10-11 (above). Caveats of the
   logging: a junk hand the policy played to dig was estimated as a play (the oracle's moves
   carry no junk flag), which moves the count of estimates favouring the policy's move and the
   plays' median; decisions with a sure win on the table are among those logged, and futures past
   the target stop discarding, which lowers the on-pace median. Tried (a scratch build, not kept,
   with the logging: the fixtures repo's `patches/2026-12-02-chase-reach-before-last-hand.patch`):
   off pace before the last hand, the hand a chase ends with worth the score needed when it makes
   up what the later hands at their average leave short (the last hand's `reached` against that
   score, its points fallback kept, only the discards dig): 2,000 rounds a board, paired, the
   four-hand mean −1.3 points, 51 of 58 boards lower (discards_4h3d −10.4, castle_4h3d −5.8,
   discards_4h1d −4.5; the most up straight_4h1d +1.6 ± 0.6); with junk hands digging free −2.6.
   Off pace the best play's average is below that score by construction, so with no spread the
   step calls playing on lost on every hand without random effects and takes any plan whose
   completions reach. The build also had faults of its own: it fired inside the burn's inner
   decision (which runs off pace by design: the discards boards, Mystic Summit), where the score
   left can be at or below zero, and it dropped what a dig's discard does to the later hands
   (`lift`: Castle, Hit the Road). A chance measure here needs a spread for the later hands, which
   nothing estimates; for at most 0.9 points on the bench, not worth it. The 75% would be found by
   tracing what ranks the moves wrong on the widest boards (memory: Card Sharp and Obelisk;
   trousers_goad; hit_road's Jacks), not measured.
7. **Shop ranking: ties told on the paired rounds and shops (since 2026-11-13); the long run's
   luck, a pack's cards and skip-or-play still by a margin, and the blinds before this ante's
   hardest round read without the shops before them.**
   *In play:* two shop options can be close enough that luck decides which is first; those are shown
   as a tie (≈), by what the simulated rounds can and can't tell apart.
   Until 2026-11-13 options tied within 3% of the top's value, because they are valued
   by separate simulations, not round by round in a race. Measured on that code (4910659; 54
   saved shops, 36 the owner's and 18 the bot's, each analysed on seeds 42-44): what the bot's
   rule takes first differs by seed in 8 shops, and buying against keeping the money in 2; an
   option's rank against leaving's moves between seeds by 2.5% at the median, 6.9% at the 75th
   percentile and 14.2% at the 90th (386 options), wider than the band for 46% of them. Near
   zero a chance moves by whole rounds (4 of 100 against 3 is ×1.33), and what moved most was
   next-ante survival, almost all of it the shops ahead (`survival_with`).

   A deck change that adds or removes cards (a Standard pack's card, Cryptid, Hanged Man) isn't
   paired with your deck: `sim::shuffle` over a deck of another length shares no order with
   yours, and its long value carries no error into the ranking (`noise` empty on a Standard
   pack), so it rides on the 3% margin. Measured on three shops (2026-11-22, the 16 plain cards
   of the first Standard-pack sample): plain cards within 1% of ×1.00 on two boards, 0.98–1.10
   on a board with rank and suit jokers (Hit the Road, Cloud 9, Blackboard: part real). That
   luck isn't even for a pack: each kind's value is floored at skipping and the pack is the
   best of its cards, so a kind read high counts and one read low doesn't; at that 1% spread
   it lifts a pack by under 1% where no card matters (worked out, not measured).

   **What it does now.** Each option's rank carries what it owes to luck (`compare::Noise`), as
   a share of the rank: for every simulated chance or score ratio the rank is worked out from,
   the rank's slope on it times each round's part in it, and for the shops ahead its money is
   walked through (`money_value_with`) each walk's gain, this ante, the next, and in the
   strength its finds add. Round i is dealt from the same seed for every board and for this
   ante's round and the next ante's alike (one set), and walk i draws the same shops for every
   option (leaving now walks the shops an option that stays walks, `Shops::left`: it drew its
   own before), so two options pair up item by item (`compare::over`) and what both owe to the
   same luck cancels: a sale that changes no round differs from leaving by its money alone,
   however wide each rank's own error (told from leaving at the margin alone). An option is
   above another by a finding (`clearly_better`) when it's ahead by more than 2 standard
   errors, the error being the paired one and a margin for what no round shows, added in
   squares (3% of the higher rank, the register's "Shop ranking"). The slopes are
   read each way over two standard errors of the chance (`slope_at`, the walk rerun at both
   ends), because the walk bends near no chance: 2 or 3 wins of 100 at the next ante's boss
   can't be many too many and can easily be too few, and a chance can't fall below none or
   below the three-wins floor. Read with one slope at the point, Raised Fist in fixture
   shop_keep_unfaded_ramen (the Serpent 31% → 71%, the next ante 2 of 100) had an error as
   wide as its lead and fell under leaving, and The Order in the bot's BAVANG24 Ante 4 shop
   (this round 2% → 39%, the next ante 3 of 100) likewise; on six seeds Raised Fist's rank is
   1.3 to 3.4 times leaving's. The order is anchored on keeping your money (D8): what is found
   better than keeping it, then keeping it with what it isn't clearly better than, then the
   rest, so nothing sits above "next round" that isn't found better (ties made from the top
   down alone put 13 options above it in 8 of the 54 shops, 3 of them ranked below it: a
   noisy option stays in the leader's tie where keeping your money, less noisy, drops out of
   it). Each option says the gap to keeping your money, its error each way and whether it's a
   finding (`vs_keep`, `beats_keep`); the bot buys on that (`tools/botrun.py` `worth`).

   **Every blind of this ante (since 2026-11-17).** The survival through this ante is no
   longer its hardest round alone: each of its blinds still to play before that one is a factor
   (`Ctx::before`, in the shop and its packs; a Big Blind behind the next Small is simulated
   besides `specs`), the option's own chance there where its board is simulated (a joker on
   offer, a sale, a planet, a playing card, a voucher that changes one of those rounds, each
   blind as it sets the round: `Ctx::before_odds`, the next blind's rounds the ones `specs`
   already holds; a Celestial Pack the planet each set of its cards picks, simulated there),
   your board's where it keeps your board there (leaving, a reroll's chain, a money card, as at
   the next ante; a voucher that changes none of those rounds, a boss reroll), else read off its
   scores against yours on your board's scores at each blind (an Arcana, Spectral or Buffoon
   Pack, a tarot: `Scores`, anchored on your own chance there, so one as strong as yours reads
   exactly it, also at a sure pass): its reach at the hardest round over yours where it has one
   (a Buffoon Pack, Judgement); else, where your board gets through that round 10% of the time
   or more (`BEFORE_READ_FLOOR`), the multiplier
   its chance there gives on your scores there; below that, its strength at the next ante's
   boss (near none, its chance at the hardest round is a step in that round's tail:
   BAVANG24-2's Celestial Pack, the boss 1.7% → 9%, read ×1.38 and took the Big Blind from 40%
   to 99%). Measured on the jokers and planets, which are simulated at those blinds (20 shops
   with one under 97%, 60 of their chances there): the reach read is off by 0.030 on average,
   the two others joined at 10% 0.031 (any cut from 5% to 50% the same), the hardest round's
   chance alone 0.063, the next ante's strength alone 0.041, your board's chance 0.099. The
   money's walk then lifts the hardest round, as before. Round i of every blind is dealt alike,
   so those rounds go in the same set as the hardest round's (`ROUNDS`) and pair across
   options; the swap race of a joker on offer reads them too (`SwapRound::before`, on draws of
   their own, so a round's measure averages to the ranking's product), a save spent on one gone
   for the rounds after it.

   Measured (2026-11-17, the commit's code against a289c0d; the 54 shops above and A2LFYPWG's,
   seed 42): 15 of the 55 have a blind before the boss under 90% on your board, most a Big
   Blind behind the Small (3L1TV9BZ Ante 3: the Small 97%, the Big 56%). The bot's first take
   (the first option that beats keeping your money, else keeping it) moved in 3, none of them
   to a better pick: BAVANG04-3 Ante 3 from selling a perished Lusty Joker for $2 to
   Bootstraps, read at the Big Blind with money it wouldn't have (the second bullet of "Left":
   reading that blind is where the fault weighs most), and two lost boards
   whose ranks are all near none (BAVANG09-2 Ante 5, the Big 1%: a Jumbo Arcana Pack to Venus;
   MXW8ATQD Ante 5, the Small 4%: Mystic Summit to keeping the money). Of 445 options 9
   changed whether they beat keeping your money. 5 toward taking: Bootstraps; Venus; a
   Spectral Pack and a Celestial Pack on BAVANG24-2 Ante 4 with the Big 40%, the Celestial
   +3.5% → +29% of the rank over keeping your money, its error 3.0% → 6.2%; a Celestial Pack
   on Q84UC3NR Ante 5 with the Big 28%, which the owner bought. 4 away: BAVANG09-2's Celestial Pack; selling Half Joker on RB51DNGQ, its lead +4.1%
   → +5.2% but its error 1.3% → 2.1%; MXW8ATQD's Mystic Summit and Uranus. The top five
   reordered in 6 shops. A sale that guts a blind before the boss now ranks so (A2LFYPWG:
   selling Gros Michel 96% → 4% through this ante; the Negative rental Joker's sale 99.8% →
   86%, fixture shop_negative_rental_joker_big_blind, a guard: it ranked level with leaving on
   2026-11-13 and below it already at a289c0d). By seed (43 and 44, on 9 shops: the 8 where
   anything moved on 42 and 9UNV6SQ3 Ante 2, whose packs' gap to keeping your money moved
   most): 7 and 8 options changed, 2 away on each (MXW8ATQD's Mystic Summit and Uranus
   again); outside MXW8ATQD's lost board all 11 changes were toward taking, 9 of them packs.
   BAVANG24-2's packs worth taking on all three seeds; the first take in Q84UC3NR Ante 5 from
   keeping the money to an Arcana Pack on 43 and 44 (the Celestial Pack the owner bought worth
   taking on 42 and 44; on 42 the first take a reroll before and after); QBJCMCRM Ante 4 (the Big 71%) from
   keeping the money to a Jumbo Arcana Pack on 44. Packs turned toward taking in 5 shops on one
   seed or more, 4 of them among the 15 (the first and third bullets of "Left"). No moved pick is judged (the shop judge plays no tarots, and the card's
   time ran out).

   **Measured after** (the same 54 shops and seeds, 2026-11-13, the commit's code): on seed 42
   the bot's first take moved in 2 shops, both between two options that beat keeping your
   money (inside their tie, by value), and buy-or-keep in none; 5 options stopped being worth
   taking (packs, a planet, a voucher at +3.8 to +5.4% against errors of 2.2 to 2.4%) and 2
   started (rerolls at +4.0 and +4.2%, errors 0.3 to 1.3%). By seed the first take still differs
   in 7 shops (8 before). In 2 it's buy or keep (2 before; one the same shop): a Celestial Pack
   at +0.8 to +3.3% over keeping your money, an Arcana Pack at +3.5 to +11%. In 4 it's between
   two options worth taking on every seed, but tied on every seed in only 1: in the other 3 one
   seed tells them apart where another lists them the other way (Half Joker over Gluttonous
   Joker, Gros Michel over Abstract Joker, and near zero Devious Joker and a reroll, told apart
   both ways). In 1 it's a Spectral Pack against a sale, the pack not worth taking on one seed.
   A finding another seed reverses is the error read short again. The error read is too small: the spread over seeds of an option's gap to keeping your
   money, over its predicted error, is at the median 1.26 for jokers (69), 1.25 for sales
   (119), 1.03 for rerolls (41), 1.74 for planets (10), 2.03 for packs (58), 2.08 for vouchers
   (31), where three seeds would put it at 0.83 if the error were right (the median of a
   3-sample spread): about 1.5× short for jokers and sales, 2-2.5× for what the margin stands
   in for (a pack's cards). With the margin counted, the bar is about 2 real standard errors
   at the median and short in the tail. On the 40 fixtures every shop moved (its numbers: the
   walks leaving shares), none outside the shop; the bot's first take moved in 3 of 23:
   Gluttonous Joker and a $2 Mad Joker sale became "keep" (the first the owner's call in
   shop_gluttonous_spent_below_interest, now expected), a reroll became Uranus (both findings,
   by value); shop_mail_in_sold_rich listed leaving above the Mail-In sale (expected until 2026-11-27,
   chiefly by the margin, below; since then leaving ranks below the options that stay, and the
   fixture expects keeping Mail-In above the sale: pending on gap 36 until 2026-12-03, held since
   inside the margin, cause not traced, gap 36 (a)).

   **Left.**
   - *The blinds before this ante's hardest round are read beside `value::Ahead`, not through
     it* (since 2026-11-17, when they began to be read). This bends "**One source of truth.**
     Each idea is defined once and reused: … what it's worth (`LongRun::value`, and in this
     ante's blinds ahead `Ahead`)", for now; the queue card "Gap 28: blind odds, shop survival
     and outlook chained" replaces it. Each blind is played from the board as it stands and the
     chances multiplied (heuristic), not chained as `Ahead` plays them. The game deals each
     blind anew, so for a board no blind changes the product is the chained chance; what it
     leaves out is what a blind leaves the next: the jokers it changes (Ice Cream's chips, a
     grower, a Gros Michel lost), the cards The Pillar reads, and the money (how far: gap 28,
     measured 2026-12-03: off by more than 0.05 through this ante in roughly 11% of the owner's
     shops, the top pick moved outside a tie in about 1.5%, toward a grower bought early). And the walk lifts
     the hardest round only, so a find the shop after the Small would buy lifts the boss and not
     the Big Blind: where a
     blind before the boss is at risk, keeping your money, a reroll or a buy that can wait reads
     low against a buy, a pack or a card that lifts that blind now (by how much: not measured;
     reading a blind at risk lifts what lifts it whether or not this lean is there, so the
     flips toward taking can't tell them apart, and the owner's shops are mixed: in Q84UC3NR
     Ante 5 they took the Celestial Pack the change now favours, in QBJCMCRM Ante 4 they left
     where a Jumbo Arcana Pack now leads further). Counting the walk at each blind was tried for
     skip-or-play and taken out (gap 39: a walk for the Big with its own buy policy beside the
     boss's, the money read twice); `Ahead`'s lift at each blind, sized from each option's own
     walk, would carry both, and skip-or-play's Big Blind (gap 39 (a)) would read the same.
   - *A joker that reads your money is played with the money you hold before paying for it*
     (seen 2026-11-17, in every round: the board an option leaves keeps the run's money,
     `Board::dollars`). It's widest at the blinds before the boss: in BAVANG04-3's Ante 3 shop
     ($10, Bootstraps $7) your board with Bootstraps played at $10 gets through the Small 97%,
     the Big 95%, the boss 61%; at the $3 you'd hold, 94%, 56% and 4%, your board's own, so
     Bootstraps read as the first take on seeds 42-44 for money it wouldn't have (over selling
     a perished Lusty Joker). A sale's board misses the sale's money the same way. Each blind
     played with the money held then (the price off, then each round's money as it comes) is
     the fix.
   - *Packs and tarots are read off their scores at those blinds* where nothing is simulated
     there (`BEFORE_READ_FLOOR`: Arcana, Spectral and Buffoon Packs, tarots; a Celestial Pack
     is its planets' simulated chances there), and the reading's own error (0.03 of a chance on
     average on jokers and planets, up to 0.30) isn't in the noise; a tarot's deck could be
     simulated there as a Standard Pack's card is. A pack is a mix of what it may hold, read
     from its mean: an easier blind's chance curves below the boss's, so the mean's reading is
     above the mean of the readings (a pack at the boss 20% or 60%, 7 to 3, on a board at the
     boss 20% and the Big 56%, reads the Big 70% where its cards give 66% on average); measured
     on single boards only, it may be what leans the packs toward taking. Each card's own
     reading, weighted as the pack picks it (`best_of_subsets`' wins), would mend it, checked
     against the Celestial Pack, which is simulated there.
   - *A reading's tail above the floor.* Since 2026-11-19 the shop ranking has no trouble line
     (the survival `analyze_as_given` builds counts each of this ante's rounds no lower than the
     chance told from none):
     a blind before the boss that no option gets through leaves every simulated option at that
     floor, and a pack or tarot read off its scores whose reading's tail is below it counts the
     same (until then that tail ranked it above them all by construction); a tail read above
     the floor still does: BAVANG09-5's Ante 5 shop at $79 (300 simulations) lists the Jumbo
     Arcana Pack at 51× leaving's rank, every simulated option within 2× (how much of it is the
     tail: not measured).
   - *A hopeless round's options told apart on the margin alone.* Where an option and leaving
     are both at the floor in every round this ante (3 wins in its rounds, 2026-11-19), what
     tells them apart is the long run, whose own luck the rank's error doesn't hold (this gap's
     first bullet), and the next ante's strength, whose luck it holds only where that strength is
     simulated, not read off scores, so the 3% margin alone decides: on the bench paragraph's 34 shops in trouble,
     1 of the 32 first moves is found better than leaving by the margin alone (BAVANG09-5's Ante
     5 at $23, a Jumbo Arcana Pack, +9.6% on its long run; a reroll and a Celestial Pack there
     too, +4.7% and +4.5%), and on BAVANG09-5's Ante 5 path (eight rerolls at the base, $79 →
     $8) the reroll still is in 3 of its 11 shops, so a bot buying while anything is would still
     reroll there after the pack. And a leader by value that its own chance's error keeps
     from being found better than leaving goes below it while an option it beats, read closer, is
     found better and goes above: in 3 of the 34, none at the top, and at the top in 1 of the owner's
     5 trouble shops (300 simulations: 41EW553P's Ante 5 at $20, Venus at 3.2× leaving below it, a
     reroll at 2.2× above it, first) (BAVANG21-4's Ante 4: Blue
     Joker at 1.21× leaving below it, The Tower at 1.15× and a reroll at 1.11× above). Where
     every rank is at the floor the run got through the ante none of the 44 times (the bench
     paragraph's split), so what they spend there costs little. The long run's own error read
     (this gap's first bullet), and the status quo placed as a race's is (D8: kept when the
     leader by value can't be told from it), would mend each.
   - *Two rules for a money card.* `money_only` (a tarot that gives money) takes your board's
     chances at those blinds and at the next ante, though Immolate also destroys five cards;
     the long run's money (`Spending`, a money tarot's value by Ante 8) asks for one that
     changes no card too. One rule.
   - *Ranks near zero.* Where the next ante is all but lost, the money's step-shaped estimate
     still decides, and it isn't noise: in the bot's BAVANG03 Ante 3 shop (the card's case: Card
     Sharp bought for $6, then sold for $3 in the same shop) the buy is no longer a finding on
     any of 3 seeds (+0.007 to +0.046 on ranks of 0.04 to 0.08, error 0.011 to 0.027), but with
     it held and $0, selling it still is on 2 of 3 (+0.012 to +0.054, error 0.018 to 0.025),
     though it lifts that boss from about 46% to 76%: both the buy and the sale read as better
     than standing still, which no error explains (fixture shop_card_sharp_sold_after_buying:
     since 2026-11-15, the money's walk paying a round's measured money, the rounds ahead buy
     finds from $0, leaving's next-ante chance 0.060 → 0.116 on seed 42, the sale's lead over
     leaving +3.8% → −0.4% of the rank, so its `above` is expected again; seeds 43-44 not read
     again).
   - *One 3% margin for every pair, for luck and left-out worth alike.* With 1% between
     options simulated throughout (a joker bought, a planet, keeping your money, a sale),
     selling Mail-In Rebate for $2 and an uncharged Invisible Joker for $4 became findings at
     +2.8% (fixture shop_mail_in_sold_rich): what the long run leaves out of a joker's worth
     later (its money past the planet-level cap, gap 36 (a); the copy it would make, gap 33) is
     no luck, and a sale can't be taken back. Reading the margin's luck as an error (below)
     can't retire that part: narrowed for luck alone, those sales become findings again. It
     goes only as those gaps close, each estimate then carrying what it still leaves out, which
     also lets through a perished joker's sale (nothing left out) with no rule by kind. Until
     then a let-go joker's round of rent, or a perished one's sale, is inside the margin, as
     before 2026-11-13.
   - *The long run's own luck isn't in the error* (By Ante 8's rounds, the growth chains): by
     seed 0.3% of the rank at the median and 2-3% for one option in ten, inside the margin. Nor
     the pool's screen (each pool joker's chance from 20 to 60 rounds, which the walks' gains
     rest on), nor which buy bar and reroll cap a walk's first half chose, nor a save's share (Mr. Bones),
     nor the next ante's bosses' own fits that shape a chance read off scores there (since
     2026-11-22, `Ctx::next_bosses`: each on rounds of its own), nor the fits a boss reroll is
     read on (`Ctx::reroll_into`, this ante's: gap 13 (a)).
   - *A pack's, a reroll's, a tarot's and a voucher's own estimate has no error of its own*: the
     margin stands in (a pack's rank moves about 2% by seed at the median).
   - *The error read is short of the spread by seed*, about 1.5× for jokers and sales at the
     median ("Measured after"): some luck the ranks rest on isn't in it (above). Until it is,
     the 2 standard errors are fewer than they say.
   - *Where two estimates bend, `compare::over` takes one luck's reading by which one falls
     (or rises) further*: a switch, not a blend, so two near-equal cases either side of it can
     differ in error by a jump (its size on saved shops not measured).
   - *A chance of none or all of its rounds has no error*: the round not yet seen (the rule of
     three, as `compare::paired` counts it for Best play) isn't counted, so keeping your money
     at 0 of 100 next ante reads as sure of it.
   - *No more rounds are simulated where options are close.* Rule 6's "simulate more where
     options are close" isn't carried out in the shop: the error is read, not raced down.
   - *Skip-or-play ties as the shop's options do since 2026-12-04* (gap 39 (a)): what this
     list says the shop's error leaves out it leaves out too, and more: the Big Blind between
     (its chained runs; the shop carries the blinds before the hardest round), the skip side's
     boards read on your board's rounds at this ante's boss and the next's, and the mean score
     the boards the skip leaves add to the strength. Its error falls short of what a seed moves
     the lead by (gap 39), on the Big Blind's selects as much as on the Small's.
   - Since 2026-10-26 a sale's score ratio also scales what its money finds (gap 17), so what
     moves that ratio moves near-ties too. The debuffed suit joker that showed it (a perished
     rental Greedy's sale 3% under your board, blamed in ff02159 on the simulated player's suit
     map `sim::keep_suit`) no longer does: that map had no caller since e20f9df (so the blame
     was wrong; removed 2026-12-01), and the sale ranks above leaving again at 7176fde (0.288
     against 0.230: the unit test's full expectation, restored; what restored it isn't
     bisected). Since 2026-12-01 the simulated player's play rules read only the jokers and the
     boss that act this round (`Board::has`, `BlindRules::active`): `kickers_matter`, the
     engine's `Answers` with what reads it (`held_read`, The Hook's pick), and
     `retriggers_played`. A debuffed Half Joker or Raised Fist had stopped its short plays'
     free fillers (35 of the owner's 6,296 readable saved states hold one: 8 in a blind, 11
     shops, 7 open packs, 9 round ends and blind selects; and 9 of the bot's 4,672, shops and
     packs); no saved state holds a debuffed joker of the other kinds those read, or Chicot
     (which disables the Psychic in the simulated rounds, `Board::at_blind_set`) or a disabled
     Psychic; The Soul's worth, whose legendary may be Chicot, moved by up to 0.003 of reach in
     11 fixtures. Measured on all of them (2026-12-01): 3 of the 8 blind states' discards
     moved, all ties by the judge. On the owner's 18 shops and packs, at 99a71d4 (after gap
     17's money walk; at 7176fde only the first of these moved), 4 top picks moved: in run
     P4NKP4S7's Ante 3 shop, two saves of it, Blue Joker → Arcana Pack and Blue Joker →
     leaving, which the shop judge calls worse (0.053 ± 0.019, 0.042 ± 0.018), and Turtle Bean
     → Arcana Pack (P4NKP4S7, Ante 3) and The Tribe → Green Joker (RB51DNGQ, Ante 3), even by
     it. Blue Joker is in the tie band both times: at 7176fde 0.797 against the pack's 0.796
     before and 0.809 against 0.803 after; at 99a71d4 it still ranks above leaving (0.704
     against 0.646) but no longer clears it by two standard errors. At 7176fde Blue Joker
     gained least from the change (+0.006 against the pack's +0.013 and leaving's +0.012),
     consistent with, not proof of, this cause: the fillers this turns on cycle the draw pile,
     which Blue Joker reads (`deck_remaining`), and a filler counts as free when this hand's
     score is unchanged (gap 15's open item (2)). On the bot's 9, 2 top picks moved (Ante 5,
     selling the dead Half → a Celestial Pack, → a reroll), even by the judge; the 2 blind
     selects of the owner's keep their verdicts. Still reading a debuffed joker:
     Constellation's growth from planets (the retire list's row, in five places); the jokers'
     order search tries moving one (a dead joker isn't `order_free`, so it's moved: only orders
     tried, as it scores the same anywhere but right of a Blueprint).
   What's left but the first is one parked card, "What's left of gap 7".
8. **The policy weighs what a discard does to the jokers only in this round's points, and only in
   its digs.**
   *In play:* some jokers grow or shrink with what you discard (Castle, Hit the Road, Green Joker).
   The simulated player counts that for this round's score, not for what the joker is worth later.
   The simulated round plays on the board each discard leaves (`Board::discard`), so
   Best play's moves are valued with it. Since 2026-10-28 the policy's digs are too: after a
   first dig that discards, a plan's chase scores its completion, the lesser plans it keeps
   alive and the hand a failed chase is left with on the board the dig's cards leave, and a
   later hand played on by what that board makes of the best play now (`dig_board`: what the
   engine's step does to the board's state, the jokers' `discard` context and Burnt Joker's
   level, the count of discards left; `ChaseRound::lift`). Where which card is thrown changes
   what a score reads (`HandParts::card_discards`), a discard throws first the cards whose
   discard alone leaves the best play of the cards that stay scoring most, then the lowest
   (`throw_order`; an effect every card has alike, Green Joker's, changes nothing). One measure,
   the engine's step, for every joker in card.lua's `discard` context (Hit the Road's Jacks,
   Castle's suit, Green Joker's and Ramen's losses, Burnt Joker's level), with no list of
   jokers. Since 2026-10-29 the same step is charged on both sides: off pace with a discard
   left, the policy's alternative to a chase isn't playing on but its fallback discard (the
   cards outside the best play and those worth holding, in the order a discard throws them), so
   playing on is valued on the board that discard leaves (`ChaseRound::spent`, `spent_by`:
   `dig_board` on the fallback's cards); on pace, or with nothing to throw, it plays and keeps
   its discards. That weighs the count of discards left (Banner's Chips, Mystic Summit's Mult)
   and every other effect of the discard (Green Joker's Mult, Hit the Road's Jacks) on both
   sides alike. Charging the count on the dig's side alone cost the `discards` board (Banner,
   Mystic Summit) −10.4 / −2.5 / −15.9 points (2026-10-28), and so did charging playing on
   only its later hands, at its next decision (−8.1 / −2.4 / −15.9, 2026-10-29: on one hand that
   charges nothing, and off pace the fallback discards before this hand). Charged as the policy
   discards (`player_win_rates`, 20,000 rounds a board, 4 hands and 3 / 1 discards, 1 hand and
   3): `discards` +0.3 / −0.4 / +1.0 points, `growers` +1.1 / +0.1 / 0, `hit_road` −0.1 / −0.1 /
   0, `castle` 0 / −0.1 / 0, every other board the same (to 0.1%); the oracle's gap (1,000
   rounds) on `discards` +0.7 → −0.1, +0.9 → +0.7, +16.7 → +15.7 (the one-hand gap was gap 6's: the board without jokers, `plain_1h3d`, had +17.0 ± 3.2 at 200 rounds, +3.0 ± 1.9 since the last hand is weighed by reaching the score needed, 2026-10-29),
   on `growers` 4h3d +6.6 → +4.2, on `hit_road` 4h3d +11.8 → +12.6 (± 1.3). `discards` 4h1d's −0.4 isn't explained by a decision found; the oracle on the same 1,000 rounds fell alike (56.3 → 55.4%), its futures played by this policy. A first version
   charged playing on the count alone (no Green Joker, no Jacks): the same on `discards`, every
   other board unmoved, as it left the rest of the fallback's step out (the reviewer's
   finding). The owner's saved states: 5 of 135 picks moved, all on boards with Green Joker, Ramen or Mystic Summit, 3 ties and 2 unclear (3L1TV9BZ, Green Joker: −0.31% ± 0.42% at 1,600 rounds; 545MMUWQ's Ante 7 Big Blind with Ramen: −0.71% ± 0.29% at 3,200 rounds, a likely small loss (2.4 standard errors) whose estimate is inside the 1% tie margin but not shown a tie; the pick moved from one High Card junk play to another the race holds tied either way (9♠ kept, not played), likely (not tested) as the fallback's per-card Ramen loss, now charged to playing on, changes the futures behind each); the judge plays by this policy, so it partly judges itself. No fixture's Best play moved but a tie's order (`ride_the_bus_queens_dig`; its reference gap 1.27% → 1.22%, seed 43's miss 2.94% → 1.75%), and `shop_keep_unfaded_ramen`'s third option (Arcana Pack → reroll); Banner's and Mystic Summit's shop values move where they are offered or a typical or random find (Judgement) can be them. A full analysis costs within run-to-run noise of before (CPU seconds, two runs each, alternating with the version before: Mystic Summit 419 / 487 → 439 / 425, Hit the Road 286 / 293 → 286 / 292, no joker a discard moves 74 / 71 → 76 / 72). Raised by the oracle: on a board with Greedy
   Joker, Hit the Road and Joker the oracle won 19 points more, throwing 1.32 Jacks a round
   against the policy's 0.89 with as many discards (it picked the digs that throw Jacks).
   Measured (2026-10-28, `player_win_rates`, 2,000 rounds a board, the boards `hit_road` and
   `castle` added at the half points of the player before): Hit the Road +7.8 / +5.9 / +2.0
   points (4 hands and 3 / 1 discards, 1 hand and 3), Castle +7.3 / +0.2 / +8.6, Green Joker's
   boards +0.6 / −0.2 and with The Hook +1.0 / +0.7, every other board the same round for
   round; the oracle's gap (200 rounds) on Hit the Road 18.5 → 11.0, 8.0 → 5.0 and 4.0 → 2.5
   points, on Castle 7.0 → −0.5 and 11.5 → 3.5. A first version took the ratio the discard
   gives the hand the dig leaves as a factor on every hand of the chase: right for a ×Mult
   (Hit the Road), too much for added Chips (Castle's three Chips a card read off a High Card as ×1.56 where
   the flush the chase completes gains about ×1.12) and for Green Joker's Mult; it won Castle's one-hand board +12.3 but lost
   Castle and Green Joker boards 0.6-0.7 points (the reviewer's finding). The owner's saved
   states: 5 of 135 picks moved, 2 ties and 3 unclear (+0.29% ± 0.87%, +0.37% ± 0.86%, +0.46% ±
   0.48%), none shown worse; the judge plays its futures by this policy, so it partly judges
   itself. No fixture's Best play moved; two shop rankings reorder below their top three, the
   jokers' measures played by this player (selling Hit the Road beside Banner falls 0.954 →
   0.827, the player now feeds it Jacks, and Banner's sale rises past Cloud 9's; on
   `shop_keep_unfaded_ramen` every option ~8% lower, Green Joker and Ramen measured anew). A
   full analysis of a saved state with Hit the Road and Mail-In 4-28% more CPU (more digs, and
   the chase's terms scored again on the dig's board), one without such a joker 3-7% (each
   card's discard tried once a hand, `card_discards`; the same machine busy, two runs each). What's left: burning
   discards while on pace (`burn_pays`) still looks only at jokers that score by discards left;
   burning on the discard's lift was measured the same day and not kept (Castle −10.8 points,
   Hit the Road −1.0: burns throw away digs, as in 2026-10-05's measurement, Hit the Road +1.3
   / +0.5, Castle −5.4 / −1.7); a chase counts its first dig's board, not its later digs', and playing on likewise only the policy's first fallback discard, not the ones it may make at later decisions, nor what that discard's redraw adds to the best play (before 2026-10-29 neither its cost nor its redraw was counted);
   the plays scored there are those `b` picks (with Burnt Joker the dig's level can make
   another hand the best: understated); the cards are ordered by each one's discard alone, so
   what a set does together (Burnt Joker's level for the hand the set makes, Faceless's three
   faces) doesn't choose them; a
   junk hand's cards are the lowest whatever their play does to the jokers; cashing paying
   discards is a threshold, and Delayed Gratification's money, which spending a discard gives
   up, isn't
   weighed. What a discard leaves beyond the round's points (`RoundGoals`: the jokers past the
   round, its money) was measured against the oracle by the round's value, on boards with
   goals for Green Joker, Castle, Ramen, Yorick, Delayed Gratification, Mail-In Rebate,
   Faceless and Trading Card (1,000 rounds each, 2026-10-28): the oracle's gap beyond winning
   was 0.0000 to 0.0049 of a round (its win gap 0.8 to 21 points), so weighing digs by the
   round's goals wasn't built: the gap is in the points. What a discard or a hand does to the jokers over the run is
   measured since 2026-10-17 from the simulated player's rounds (`value::Growths`, gap 18:
   Green Joker, Castle, Ramen, Ice Cream, Seltzer and every joker a round changes), not from
   the run's own play: before, a table faded Ramen −×0.3 an ante whatever was played, and a
   run played without discards kept it whole (raised in play 2026-10-11: still ×2 three antes
   after buying it, Green Joker at +25) while By Ante 8 preferred selling it over Wily Joker
   (fixture `shop_keep_unfaded_ramen`). The save counts the run's own discards
   (`unused_discards`, with the rounds played), a direct check on the simulated player's; the
   growers in neither the rounds nor the shop events (Ceremonial Dagger, Glass Joker, Hiker,
   Caino, Fortune Teller, Supernova)
   are valued at their size now and labelled so (`unprojected_growth`; a test keeps every
   growing joker in one of the three). Ceremonial Dagger's is a choice: what you put to its
   right (raised in play 2026-10-09: a Dagger read as no better than taking nothing, unlabelled),
   so it needs a joker's loss as an event the projection can price (Madness's destroyed
   jokers aren't counted either; neither is played as a blind is set, `Board::at_blind_set`:
   tried 2026-10-27 and not kept, since a joker the advice added went at the right end, gap 26,
   where a rightmost Dagger ate every buy and the projection's finds (on a fixture with its
   Dagger moved last every shop option's measure fell ~15×), and the growth measure counted a
   grower destroyed as used up while a joker that doesn't grow lasted: the loss priced as an
   event for every joker, and the place a joker is added, come first; since 2026-11-02 a joker
   is placed where it scores most, gap 26, but a Dagger and its right neighbour are held where
   they sit, `engine::PLACE_UNMODELLED`, until the Dagger's eat is modelled), and money for how a round is
   played (Delayed Gratification, Trading Card, Faceless Joker) is measured since 2026-10-25
   (a round's money with and without the joker on this ante's plain blinds: `LongRun::income`,
   gap 36). The general fix for the loss: measured from projected rounds (the board at a
   round's end against its start). Not
   modelled in the discard step: Purple Seal's Tarot (raised in play 2026-10-11, run
   BLZMQ7NJ, The Eye: discarding a Purple Seal 2♠ gave Justice, Glass on a Straight's J♦ took
   its last hand from 49,084 to 76,828 and won the round. The Tarot is random, but going for
   it raises the odds: the fix values the discard over the Tarots it can give, each at its
   chance, as the random effects already are (`RANDOM_OUTCOMES`), so a Purple Seal is thrown
   first when a round is short and a consumable slot is free), and what Trading Card's destroyed card
   changes beyond the deck's size (Caino, Glass Joker); in a projected round (`Board::new_round`),
   the targets the game draws anew each round (Castle's suit, Mail-In's rank: this round's are
   kept) and Campfire's reset after a boss.
9. **The long-run projection spends money on your main hand's planets.** A board that wants
   several hands levelled is valued as if it wanted one. Early in a run a planet or a Celestial
   pack ranks with leaving the shop or below it where one level moves the next ante's boss
   little (measured 2026-11-23 at 3143be3, before the Celestial pack's pool was corrected, gap
   10): on the bot's B43IFPN9 at Antes 2-4, hands spread at about 30% each, a planet or pack moves
   the next boss's mean score ×0.99-1.02, and its $3-6 buys more there through the money's walk's
   finds (a Celestial pack at Ante 3: next-ante survival 0.697 against leaving's 0.768, below it;
   Pluto on High Card 0.817 against 0.835, tied once the long run by Ante 8 adds its ×1.04).
   Where a level moves the score, it ranks clearly above leaving (A7LD1T91-2 Ante 2, Flush 43%: a
   Celestial pack ×1.27 on the next boss's score, 0.58 against 0.31). On the same shop the
   owner's board and the bot's part: B43IFPN9 Ante 3, the owner's pack ×1.055 on the next boss
   and clearly above leaving (0.961 against 0.916), the bot's ×1.001 and below it: on that one
   pair the difference is the board's, not how a planet is valued (the queue's "The bot's early
   boards spread over several hands…"). The money term was
   played on by the shop judge (it plays to the next ante's boss, so it sees what the money buys
   there, not a level's worth later; 2026-11-24 at 0e64cca with this change, spending the rest
   and keeping $25): both bosses' chance against leaving within ±0.04 on all four shops tried,
   none past 2 standard errors (the bot's pack at B43IFPN9 Ante 3 −0.018 ± 0.039 and
   +0.007 ± 0.011, its Pluto −0.011 ± 0.028 and −0.031 ± 0.020; the owner's packs shown tied
   just below leaving, F67C37FV Ante 4 +0.018 ± 0.015 and +0.015 ± 0.011, 7JR7ZTZ6 Ante 4
   +0.005 ± 0.008 and −0.008 ± 0.010), so a planet early is worth about its money to the next
   boss, as the advice reads it. Of the owner's Celestial packs opened at Antes 1-4
   (51 of their 557 shop buys there; one Planet bought in the shop in all, none at Antes 1-4),
   the first 26 by seed (12 of 21 runs) ranked at 3143be3: 14 clearly above leaving (10 first),
   11 shown tied with it, 1 below it on a board all but lost (0.008 against 0.011); the pool's
   correction raised such packs ×1.00-1.03 by Ante 8 since.
10. **Packs are valued in two places.** A shop pack and the same pack
   from a skip tag have their own branches (Meteor's Mega Celestial by explicit planets, the
   shop's by an average), and a tag's pack has its size set in code, not read from the center's
   `extra` / `choose` as a shop's packs are since 2026-11-22 (`pack_size`). In an open Mega pack, picking one card and then skipping the rest (for
   Red Card) isn't an option: the picks left aren't read from the save. The general fix: one
   pack valuation from the center config (`pack_value`'s rule), used by shop packs, tags and
   the open pack. A shop's Standard Pack (2026-11-22) is valued from its center's `extra` and
   `choose` (`pack_size`, which every shop pack's option and value read) by `pack_value`'s rule
   (`pack_value_by`: the best card or skipping, a Mega's second pick not counted), its best the
   expected best of cards drawn independently (`best_of_drawn`), where a tarot pack's is over
   sets of distinct cards (`best_of_subsets`); the one valuation for tags and the open pack is
   still to come. Before, it wasn't an option at all, so a shop with one showed no pack to
   compare (238 of 540 of the owner's shop visits offer one; they opened 93). Its cards are
   as the game rolls them, each roll on its own (`standard_pack_draws`), each kind valued as an open pack's
   card is (by your run with it in your deck), without the races an open pack's card gets with
   a consumable you hold. Not a sample: a fixed draw of 32 held two Blue Seals (1.6 expected)
   and a Glass Holographic Red Seal 6 of Hearts (that front about 1 card in 740,000 in the game,
   any Glass Holographic Red Seal card 1 in 14,000), standing for 1 in 32 and worth ×3.1 on Half Joker and Hanging Chad (the pack's lead was mostly that
   card); nor modifiers on fixed cards (a first version put each on 2 ranks and suits by its
   place in a list: Steel never a King, Glass never a Spade). A pack's value is mostly its
   rarest good card: a Blue Seal is ×1.45–2.2 on the boards probed (its planets by Ante 8, the
   open pack's valuation). Left: the Standard Tag's pack isn't valued (the owner never skipped
   for it); `Spending` still counts a Standard pack as 0 (the register's row) where the shop
   now values it; Hone's and Glow Up's own value counts the editions of shop jokers only, not
   those of a Standard pack's cards. Celestial packs (shop and Meteor's) and Planet Merchant's
   planets are drawn from the planets the game offers (`offered_planets`, since 2026-11-23:
   Planet X, Ceres and Eris only once their hand was played, common_events.lua
   `get_current_pool`), so your main hand's planet is 1 card in as many as the game offers (9
   until a secret hand is played), not 1 in 12 as before (`main_planet_share`, 0 while its
   planet isn't offered). Not counted there: the game also leaves out a planet that exists
   (held or for sale, unless you own Showman: `G.GAME.used_jokers`; how often your main hand's
   planet is held or for sale beside a Celestial pack isn't measured): one held and kept
   (Observatory) never comes, one used or bought and used first can; and Telescope's first card, your most played hand's planet (card.lua
   `Card:open`), not valued (5 of the owner's 92 saved shops where they bought a Celestial pack
   had it, all at Ante 5+).
11. **`advise.rs` still holds the shop options, tarot valuation and outlook inline,** and the
   outlook's heuristics note says growth isn't projected, which is out of date (the projection
   grows jokers: `value::Growths`, `grow_antes`).
12. **Consumable slots, hands, discards and hand size grow only by a voucher bought now, and a
   slot only counts for Blue Seals.**
   *In play:* one more hand, discard, card in hand or consumable slot is counted only when the
   voucher for it is on sale now, and a consumable slot is worth something only for Blue Seal
   planets.
   Your slots and your round (hand size, hands, discards) by
   Ante 8 are projected quantities (`LongRun::consumable_slots`; `long_spec_for` from the
   jokers of the board scored), and a voucher that adds to them (Crystal Ball, Grabber, Wasteful,
   Paint Brush) is valued through the `Gain` field for it (`voucher_gain`): the projected round
   is played with it and your Blue Seal cards are seen in it, as they are in the round of a
   joker that changes it (Juggler, Stuntman: `long_score`; not yet in the choice of which of
   your jokers a typical find replaces, made before your board is known). But a voucher you
   might buy later isn't projected (none is); what a slot more does besides Blue Seals (holding a
   tarot for its target, planets for Observatory, Perkeo) isn't modelled; holding a consumable
   costs no Blue Seal planets (the consumables held at round end are a measured constant, not
   what you hold or would buy: holding one for k rounds costs about `seal_planets_for(b, (0, 0, 0), -1)` ×
   k / rounds left); nor does keeping Blue Seal cards in hand for them, since projected rounds
   play to an unbounded target, never "on pace", so the simulated player's keep
   (`sim::pays_at_end`, against the board's `planet_slots`) never acts in the projection (deck
   changes, DNA and Crystal Ball alike). A round's extras reach the round, the Blue Seals and
   the round's money (`LongRun::income`, measured on this ante's plain blinds: a hand left
   at cash-out, a discard that pays), not the rest that reads today's round: joker
   growth in rounds is measured at this ante's three plain blind sizes with your board as it is
   (`value::Growths`), DNA's opening hand today's hand size (`round_decks`). Projected rounds are
   played out with no target, so a discard
   more is worth what the simulated player makes of it when it's always behind (its dig
   threshold scales with the hands left against the best hand, not with what's needed): about
   nothing on the boards measured (×0.99–1.03 on 400 rounds), so Wasteful comes out near its
   price. Next-ante survival sees a voucher that changes a round (Grabber, Nacho Tong,
   Wasteful, Recyclomancy, Paint Brush, Palette; since 2026-12-10): the next ante's boss is played
   with its hand, discard or hand size on your board's rounds and seed, as a joker bought is, so
   it gets its own chance there and its scores against yours (the strength); before, its next
   ante read your board's chance less its price (BAVANG15 a3-r5: Grabber 0.820, tied under
   leaving's 0.815, → 1.001, first; a4-r7: Nacho Tong 0.132 under Crazy Joker's 0.133 → 0.180,
   first; fixtures `shop_bavang15_grabber_a3`, `shop_bavang15_nacho_tong_a4`). A planet's and a
   tarot's next ante stay as they were: a chance read off their scores there (a planet's) or
   their reach (a tarot's), not their own simulated chance. The shop judge plays these vouchers
   too (`shop_playon`'s `Rest`: the hands, discards and hand size a round, from the shop it's
   bought in, each read from `plan::apply_voucher` by shop_picks' `judged_voucher`). On the
   owner's 66 shops and open packs with one on offer (ante < 8; 2026-12-10, cloud), first
   before → after: Grabber 3 → 9 of 14, Nacho Tong 0 → 1 of 2, Recyclomancy 0 → 1 of 8,
   Wasteful 0 of 16, Paint Brush 0 of 25 (top 3: 0 → 3), Palette 0 of 1. Paint Brush, which the
   owner bought in all 10 run-antes they could afford it in, still never leads: in those 10
   buying shops it ranks 3rd to 9th, its next-ante strength 0.97-1.13 against Grabber's about 1.2,
   so a hand size more reads as nearly nothing, not yet diagnosed (the queue's "What's left of gap 12"). Antimatter (a joker slot) isn't valued by Ante 8: a
   slot is worth the joker you'd fill it with, which needs the shops ahead (the projection's
   stand-ins fill the slots you have). The general fix: held at round end as an output of the
   simulated round, projected rounds played to the target of the blind they stand for, and the
   projected round read wherever the projection reads a round. The economy, Hone / Glow Up and
   Planet Merchant vouchers are still valued by their own blocks (Planet Merchant with its own
   planet rate beside `apply_voucher`'s).
13. **The long run doesn't know the run ends.** The projection values money, rerolls and packs
   as if the run went on past Ante 8 (`LongRun`, `Spending`): near the end, on a board that
   already beats the bosses ahead, the shops' worth falls (the survival factors cap at 100%,
   but the long run still counts money), so skips are undervalued and spending overvalued. The
   general fix: the projection's horizon is the run's end (the win ante), and what's left past
   it counts nothing (or what endless play is worth, if that's ever the goal). A skip's Double
   Tag copies (gap 21, since 2026-12-05) multiply this on a money tag near the end: six Economy
   copies, +$240 at Ante 7 with $112 held, read skip where only the long run decides (fixture
   `skip_or_play_double_tags_kept_economy_plays`, pending on this gap: expected to come back
   with its fix, not shown; a fix that counts nothing past the win may leave both sides near 1,
   which reads close, not play (inferred from the skip side's strength there, ×1.001, not run):
   close agrees with the owner's play too, so the fixture waits for either, and a close there
   from another change, gap 21's kept side say, doesn't close this gap). Raised in play,
   2026-10-05 (Ante 7, Throwback, Handy Tag). Done since (2026-10-05): money tags (Handy,
   Garbage) are valued as money now; the skip line says "tag not valued" and a skip's joker
   growth in plain view, not only in its hover; the skip side meets this ante's boss and the
   next ante's on the board the skip leaves (`Board::after` `SkipBlind`, as Meteor's
   `next_boards`), though the jokers the shops ahead may show are still measured on your board
   as it is (their lift on top of a grown board understated, and said in the tag text); and
   skip-or-play is shown in the shop for the next blind, with the money you have now. Still
   left: the money that run's end makes worthless, which matters most near Ante 8; and in the
   shop, skip-or-play takes the money you have now, not what each shop option would leave you
   (the shop ranking doesn't weigh skipping the next blind). When the next ante's boss was
   at 0% on both sides, both products were 0 and the verdict "close" whatever this ante showed
   (seen in the shop fixtures: skip 90% against play 88% this ante, $22 from Handy); the shop
   ranking floors that factor with three wins (`rank_options`), and since 2026-11-17
   skip-or-play does too (gap 39), so this ante decides there. Done 2026-11-22: at the win ante
   there's no next ante (`next_boss_pool` is none, so nothing reads its boss or its strength:
   the shop ranking, skip-or-play, the tarots' and the pool's reach; on the bot's 17 Ante 8 shop
   screens on the owner's seeds, 2026-11-19, leaving the two out moved 1 top pick, at this ante's
   floor by 0.02 points; Mr. Bones' save there still counts through this ante's blinds,
   `save_lift`); and the next ante's boss is the one the game draws (gap 15), so at Ante 7 it's
   a showdown boss, Violet Vessel 1 time in 5. A chance there read off an option's scores (a
   pack, a planet, a tarot, the money's walk: `Scores::mixed`) is your board's against each boss
   it can be (each simulated on the next ante's own rounds, a lognormal for each), moved together
   to your board's chance against the pool: a board much stronger than yours gets past the
   others before Violet Vessel's 6× (register "the next ante's bosses"). Done 2026-11-22 (a): a
   boss reroll (Director's Cut, Retcon), held or on offer, is valued on the money's walk: at the
   boss's blind select, after the shops before it, where the money left pays its $10
   (button_callbacks.lua `G.FUNCS.reroll_boss`), the boss is rerolled where your board's chance
   against it is below its average against the ones it can become by two standard errors of
   their difference, at the strength the walk's finds reach (`Scores::with_reroll`: the next
   ante's mix each boss kept or rerolled into the rest, this ante's known boss into the bosses
   `boss_pool` draws from, `Ctx::reroll_into`; each chance on its own rounds, its error no nearer
   0 or 1 than the rule of three, so the best of several chances alike doesn't read their luck
   as a reroll's worth; this ante's only while it can still be rerolled, `boss_rerolled`); the walk tries its chosen policy
   once more keeping the $10 (register "the money's walk"); the voucher on offer is your board
   with its price paid and those walks, and skip-or-play's walks use a reroll you hold. At a
   blind select with one you can use and $10, the boss's row says keep or reroll (`BossReroll`:
   skip-or-play's measure until 2026-12-04, the chance × the next ante × the long run whole,
   your board as it is, the $10 off the next ante's walk and the long run; within 3% a close
   call; not yet on the shop ranking's measure and ties as skip-or-play is since then, gap 39), a verdict only at the boss's own blind select (before it the
   reroll can wait for the board the shops leave: "decide at its blind select"). On the owner's A7LD1T91 Ante 7 shop (the fixture
   `shop_directors_cut_for_the_final_boss`, its expectation restored) the voucher went from
   below leaving (0.744 against 0.747) to first (0.925: the next ante 75% → 93%, Violet Vessel
   rerolled); on GA74B7U3 at Ante 8, where the owner held one with $18 and lost to Amber Acorn,
   the boss's row says decide at its blind select at the first one (70% kept against 30% over
   the four it can become, Violet Vessel among them) and keep at the boss's own (5.7% against
   4.5%). Still left of (a): Retcon's rerolls past the first, a
   reroll of this ante's boss and the next ante's paid from one walk's money (each walk pays its
   own), a reroll of this ante's boss drawing one more (`bosses_used`) and so narrowing the next
   ante's pool, the next ante's pool of one least-drawn boss (its reroll draws from the next
   tier, not valued), a find whose simulated gain is beating the boss itself (Chicot, Luchador)
   read as score and the reroll counted on top, Credit Card's debt in the $10 (the walk buys
   nothing in debt either), in a blind the
   boss's chance ahead (`value::Ahead`, Best play's) without the reroll, the fits' luck out of the
   ranking's error (gap 7), and the $10's worth past the win ante counted (this gap's general
   fix); the bot doesn't use one (the queue's "The bot rerolls the boss where the advice says").
   The voucher's note and the blind select read a reroll of this ante's boss on your board as it
   is, so on the bot's Q815VJET at Ante 8 it
   read 0% → 3% two blinds before Violet Vessel and 0% → 33% one blind before
   (`bot/shops/Q815VJET/a8-r15-097`, `a8-r16-100`): Ride the Bus grew +36 → +43 Mult over the Big
   Blind (the typical hand +13%) and the four other bosses' 2× target sat at the board's mean,
   where the chance is steep (gap 28: the blinds before it aren't played first); (b) the
   owner's "anticipate earlier" (2026-11-19): at Antes 5-6 only the long run (By Ante 8) could
   see a final boss the board can't beat, and it plays rounds with no boss and no target
   (`long_spec`): its horizon is this gap's general fix.
14. **You can't keep a joker out of the sell choices.** Every choice that makes room (a shop
   joker replacing one, a pack's joker, the rescue list, skip-or-play's Buffoon pack) may sell
   any joker that isn't eternal; a joker you're finishing for a reason the advice doesn't
   weigh (a Gold sticker: `missing_gold` is shown, never weighed) can be the one it sells, and
   a pack's joker counts as if you'd make room for it. The general fix: a per-joker "keep"
   choice on the page, kept with the run, that every sell choice respects as it does eternal
   (a pack joker then counts only into a free slot or by selling another). Raised in play,
   2026-10-05 (Ante 7, Arrowhead without its Gold sticker). A keep is more than a sell filter:
   a Gold sticker goes to every joker held when the run is won (misc_functions.lua
   `set_joker_win`), so a kept joker is a condition on the win, and the measure stays the same
   (win chance and strength, with the joker held to the end). Its slot is then taken in every
   plan, and what makes it useful (Straights for Superposition, a Death that fills a rank) is
   worth more because there's no other joker for that slot. That's valued only through win
   chance, never as a goal of its own, so the keep adds no second objective and no "worse play
   for later". Today the advice weighs the slot as free to swap, so it shapes the deck for the
   jokers that do the scoring now. Raised again 2026-10-12 (run on Anaglyph Deck, Ante 2,
   Superposition without its Gold sticker: Death went on a second Steel 4♦ while the owner
   was moving to Straights). Deck shaping's own value is gap 27.
15. **Bosses whose rule isn't in the simulated round are played as plain blinds.** The
   simulated round knows the suit and face debuffs, The Pillar's and Verdant Leaf's (below), The
   Manacle, The Needle, The Water (set as a fresh round's blind is: `Board::at_blind_set`), the bosses that turn cards down as they're drawn (The House, The Mark, The Wheel, The Fish: `Board::stays_flipped`, those cards then decided over as face-down cards are, gap 25), The Hook (2 held cards discarded at random
   once a hand is played, before it scores: `sim` `boss_takes_held`, `Board::discard_by`) and
   the scoring bosses (`engine/score.rs`); the rest only change their target (said as "not simulated" on the
   blind). Since 2026-11-22 the next ante's boss, which the game draws only once this ante's is beaten,
   is drawn in the simulation too: each of its simulated rounds meets one of the bosses the game
   can draw there (`advise.rs` `next_boss_pool`, the pool
   `get_new_boss` draws from, as a Director's Cut reroll's: allowed at that ante, the five
   showdown bosses alone at the win ante, banned ones out, the least drawn so far; each as
   likely, picked from the round's setup seed, `RoundStart::pool`, so round i meets the same boss
   on every board), each with its own target (The Wall 4×, The Needle 1× with one hand, Violet
   Vessel 6×) and its rule where it's simulated, nothing played in that ante yet (The Pillar);
   the round says which of them aren't (`pool_unmodelled`). The Hook is in the engine's `score` (its press-play step, `score::pressed`): once the
   played cards leave the hand it discards 2 held cards through `Board::discard_by`, before the
   hand scores, and which ones is a pick (`Rolls::pick`), asked only when it can change the hand
   (`hook_pick_matters`: a held card the score reads, a discard joker that reads the cards). An
   estimate averages every pair it could take (the floor a play is chosen by, `Play::mean`
   and pace, the big-hand shortlist, the score Best play shows), and what it surely
   scores is the pair that costs most (`Outcome::sure`, `Play::sure`: the finish, "play it now",
   Best play's "wins now"); every roll for you takes the pair that costs least. Each pair's
   cards left are arranged again (`press_with`, `score_arranged`), while the player holds one
   order before Play and Best play shows the costliest pair's: where their order changes the
   score (Shoot the Moon's Queens beside Baron's Kings) the average and the sure overstate
   what the order shown scores (queue: "The Hook: one card order for every pair it could
   take", found 2026-12-20).
   Why the average (2026-10-15, once D15): which pair is taken isn't a roll that fails, every
   pair is as likely; with the costliest pair as the floor a held card worth anything was always
   the one taken (Baron and a Steel King held: both Kings played, floor 108, over a Pair of 7s
   that holds them, floor 48, expected 116; Baron with Shoot the Moon's best floor 960 → 360).
   The costliest pair answers only "does it surely win", and any pick over sets of cards is
   averaged the same way. Revisit if the Hook boards or their gap to the oracle get worse than
   with the costliest pair, a Hook round is lost on a finish that won only on average, or the
   cost (every pair scored, ~16× a best play; the held-card measure below about C(n,2) + the
   pile's kinds × C(n,3) for n held) shows in the timings. The round makes
   its own pick (`boss_takes_held`: each held card keyed at random from a seed of its own, so a
   play leaves the round's draws as a discard does and moves holding the same cards lose them
   alike) and scores what's left (`score_pressed`). A win now's value (`finish_value`) averages
   every pair whole: its money, growth and what the cards left pay at round end (`held_at_end`,
   `over_hook_sets`, also in `play_on_instead`'s gate). An eaten Ramen leaves the board after the
   hand (`Outcome::eaten`); the jokers' counters move by The Hook's cards in `Board::after_hand`
   (Yorick's count, since 2026-12-03, gap 18). Not carried to the board after the hand in an
   estimate: a card Trading Card destroys. What a held card adds (`held_value`), when the score
   reads held cards, is measured against a card drawn from the pile in its place, over every set
   the Hook could take (a discard draws back to hand size: the Hook picks from as many cards,
   and the card counts only when it stays, with the cards it may stay with, and where a copy
   joker's order set before Play moves with the card drawn in its place, also on the sets that
   take its place, the same cards held on another order: Blueprint set to copy Shoot the Moon
   rather than Baron with a King thrown, since 2026-12-19; those counts follow the order the
   round sets on the hand without the discard, gap 37's "What's left" (d), and an order chosen
   on what The Hook leaves would move some); none when it takes every card held. A junk hand played to dig is a played hand: the chase goes on past one only
   with the chance the Hook spares every card the plan keeps (`chase`, `ChaseRound::takes`).
   The averaged outcome takes its score, money and each
   joker's numbers from every pair; whether the round can be won surely now is the highest
   `sure` of any play (`Play::surest`), and without goals the finish is then the best floor that
   surely wins (`surely_winning`). Where the pick matters a play's chips and Mult no longer
   order it, so `playing_on`'s later hands search in full (`front_holds`). Not yet: the
   look-ahead's later hands keep the cards The Hook took (the cards held stand in for the ones
   drawn); a golden case under The Hook would need the cards it took recorded (`Given`): its
   rescore is the average; on the last hand a play that wins on average but not surely is
   weighed only by its average, not by its chance over the pairs; without The Hook a card is
   still measured left out, not against a card drawn (Raised Fist: a 9 beside a King isn't kept,
   as leaving it out lets the Fist read the King; the drawn-card measure was tried on every
   board and lost, below); the junk hand's size isn't a move (with 8 cards and none
   kept for its held value a plan of 2+ kept cards is never spared, where playing 1 card and
   holding 7 would be 10 times in 21), a plan that loses a card to the Hook isn't resumed, and
   the cards drawn for the ones it took aren't counted toward it.
   Measured 2026-10-15 (`tests/player.rs`, boards with The Hook; 2000 rounds, targets the
   player's at 04410bb): held_hook 50.0/50.0/50.3% → 48.2/58.1/61.8% (4h3d, 4h1d, 1h3d),
   enhanced_hook 50.0/50.1/50.7 → 49.9/50.2/51.6, growers_hook 50.0/50.1/50.5 → 50.5/48.6/50.5;
   the gap to the oracle over the nine 85.0 → 80.5 points (200 rounds each, ±3-5 a board); every
   other board the same. Two boards lower: on rounds 2000-22000 (paired with the player at
   04410bb) held_hook 4h3d was level (−0.17 ± 0.45: the 1.8 points on the benchmark's 2000 were
   noise), growers_hook 4h1d wasn't (−2.36 ± 0.28): the player played twice as many junk hands
   (0.31 → 0.64 a round), each a dig the Hook broke by taking the plan's cards, which the chase
   didn't count; it had chased less before only as its pace counted a Green Joker Mult a hand
   the Hook's discard takes back. With the chase counting the Hook and `held_value` measured
   against a card drawn (2026-10-15), over the same rounds against 04410bb: held_hook
   +3.50/+12.02/+13.53 (±0.43-0.46), enhanced_hook +0.62/+0.33/+1.49 (±0.12-0.24), growers_hook
   −0.48 ± 0.30 / −0.38 ± 0.27 / 0, with no discard +1.13 ± 0.17 (no junk hand played under the
   Hook any more). On the benchmark's own rounds (2000, the targets above): held_hook
   48.2/58.1/61.8 → 54.4/62.1/65.5%, enhanced_hook 49.9/50.2/51.6 → 50.2/50.8/51.6, growers_hook
   50.5/48.6/50.5 → 50.4/49.5/50.5 (the player at 04410bb: 50.1 on growers_hook 4h1d), every
   other board the same; the gap to the oracle over the nine 80.5 → 86.0 points (held_hook
   10.5/11.5/11.0 → 18.0/7.0/13.0 for 1h3d/4h1d/4h3d, growers_hook 4h3d 7.0 → 4.5, the rest
   within ±2; ±3-5 a board, the oracle's futures played by the better policy too: on held_hook
   1h3d and 4h3d it gained 11 and 9 points to the player's 3.5 and 7, so its choices there are
   the next place to look); 3 of 367 saved picks moved (2
   tie, 1 unclear: the Hook fixture `boss_hook_ante1`, whose pick is within 1% of the reference's
   best before and after); a round on a held_hook board about 10-20% slower. growers_hook's rest
   is gap 8: the player now spends more discards (2.60 → 2.71 a round with 3, 0.85 → 0.95 with
   1), each a Green Joker Mult the dig doesn't weigh.
   Against a card that adds nothing in its place (the hand keeping its size) instead of a drawn
   one, held_hook was level or lower (−0.08, +0.47, −2.25 ± 0.3-0.4): that stand-in made every
   card Raised Fist could read a keeper.
   Tried 2026-10-16 and not kept: the drawn-card measure on every board (the same code with no
   set taken, gated on `score::held_read` as under the Hook). Only the held boards move, all
   lower: over rounds 2000-22000 paired with the player before, −2.76 ± 0.23 / −3.60 ± 0.26 /
   −7.98 ± 0.33 points (4h3d/4h1d/1h3d; the benchmark's 2000 rounds 92.0/81.7/50.8 →
   89.1/77.3/43.5%), every other board the same (the enhanced deck's boards, whose Steel cards
   are read, round for round); the gap to the oracle on the held boards 1.5/2.0/2.5 →
   4.0/4.5/13.0 points (200 rounds, ±1.3-3.2; the oracle itself lower, its futures played by the
   same policy); a round on the held boards about 1.5× as slow (the benchmark's 6.4/5.2/3.7 →
   13.1/9.9/8.5 s on a busier machine, its unchanged Hook boards 1.4× slower in the same run).
   On scratch boards (rounds 2000-12000, targets by the player before): Raised Fist with Joker
   +12.0/+2.5/+19.2
   (± 0.6), Baron with Shoot the Moon +0.0/+0.1/+0.6 (± 0.2), Blackboard with Joker
   +0.8/−0.2/+0.7 (± 0.5). Why the held boards lose: beside Kings and Queens the Fist reads a
   Jack, a 10 or an Ace, and every card held above the lowest became a keeper, since a card drawn
   in its place is lower on average. The measure replaces one card with the rest held as they
   are, but a dig throws up to 5 together, and the lowest of their draws is nearly always
   below the Jack: the keep protects little, and it takes the slots the dig for Kings and
   Queens draws into. A keep is all or nothing (never thrown), whatever it's worth beside what
   the dig is for, so a small, real held value blocks a large dig. The Best play picks of the 18
   replay fixtures stayed (the joker pool's, tarots' and outlook's values moved, through the
   held-card jokers they simulate). Tried again 2026-10-16 with the other held cards a dig throws
   drawn too (up to 4 beside the card): held 1h3d −12.5 ± 0.4 points (20,000 rounds paired), the
   same failure; under The Hook it was also 0.3-0.8 points below the drawn-card measure. And a keep
   weighed against what the dig gains (each plan's dig also trying to throw the least-worth
   keepers, the chase taking the best, later hands and the hand left charged what the cards
   thrown were worth held): it lost to keeping them on four-hand rounds (−0.3 to −1.8 points
   paired) and gained on some one-hand rounds; played on from the decisions where it threw a
   keeper (Baron with Shoot the Moon, 4h1d, 300 futures each), throwing lost 6.7 ± 1.4 points of
   win chance where the chase expected 3.5% of the target more, mostly junk-hand digs: the
   chase's points aren't fine enough to trade a held card against a card more drawn. Built
   instead (2026-10-16): when the score reads held cards, a dig plan's completion and the play of
   the hand its first dig leaves are scored with the cards the hand holds then (the plan's own
   cards beyond five, the cards worth holding, what the dig leaves, up to the hand's size, and
   cards drawn into the slots left: `held_beside`, `held_draws`, `HELD_DRAWS`), a lesser plan
   inside a chase in the chasing plan's hand (`lesser_of`); and the cards held back for their
   held value take the slots a dig would refill on every board (`ChaseRound::stays`, before only
   under The Hook), a plan that doesn't fit beside them having no odds (`aim_odds`). The keep
   itself stays all or nothing, measured as above. Over 20,000 rounds paired with the player
   before (rounds 2000-22000): held +4.2/+4.6/+2.6 points (4h3d/4h1d/1h3d), held_hook
   +16.9/+5.9/+10.5, the enhanced deck's boards +0.1 to +0.7, enhanced_hook and trousers_goad
   level, growers_hook the same round for round; on scratch boards (targets at the half points of
   the player before) Baron with Shoot the Moon +9.5/+6.1/+4.6, Raised Fist with Joker
   +6.6/−1.7/+9.1, Blackboard with Joker +5.2/+0.7/−0.8, under The Hook Raised Fist
   +21.5/+5.8/+13.9, Baron with Shoot the Moon +3.0/−0.1/+3.4 (± 0.04-0.43; the two lower: gap 6).
   The benchmark (2,000 rounds) every board level or better, mean 59.16 → 59.78%; the
   gap to the oracle over the 15 boards whose score or deck reads held cards 93.5 → 74.5 points
   (200 rounds each, ±0.5-4.8 a board: held_hook 13.0/7.0/18.0 → 0.0/5.0/12.0, the rest within
   ±2; on Raised Fist with Joker 4h1d +4.0 → +7.0, gap 6).
   No replay fixture's Best play pick moved; 40 of 387 saved picks moved (5 better, 20 tie, 15
   unclear, none worse). A round on the enhanced deck's Hook boards about 1.5× as slow, the
   others about as before. Revisit when the chase predicts its round better (a keep weighed
   against the dig could then be tried again) or the oracle throws cards this keeps.
   The Tooth is in the round's outcome only (its money leaves the board, not the round's
   value: `Outcome::cash` counts money made), and the blind says so. Since 2026-10-27 Chicot
   disables a boss as its blind is set in every round ahead (`Board::at_blind_set`, its
   `setting_blind`; the row then names nothing unmodelled), Luchador's sale still isn't a move;
   a round in progress replayed from its start (`fresh_round`) keeps the save's disabled blind
   (before 2026-10-27 it was replayed active). The general fix for what's left: the rest of the
   game's press-play step (blind.lua `Blind:press_play`: The Tooth, Crimson Heart; The Fish's
   since 2026-11-06, `BlindRules::prepped` in `Board::after_hand`) in the engine's `score` as
   The Hook is, with The Tooth's money in the round's value. Raised in
   play 2026-10-09 (Ante 1, The Hook not simulated). Best play's search against the reference
   on that Hook state (fixture `boss_hook_ante1`): two seeds of three pick within noise of the
   best (0.7%, 1.1% ± 1.3%), the third a Two Pair 5.1% ± 1.5% below it, the best moves all cut
   by the budget after 32 rounds. Keying the Hook's pick by card rather than by position didn't
   change it (4.8% before), so it's the search's first cuts under the Hook's added spread: a
   question for the noise stage (`SEARCH_BUDGET`), measured on this fixture; with the budget
   halving many moves (2026-10-11, gap 1) every seed picks within 1% of the best (0.73% ± 1.08%
   on seed 44).
   The Pillar and Verdant Leaf are in the simulated round (2026-10-27), through one port of
   blind.lua `Blind:debuff_card` in the engine (`Board::debuff_cards`, which `at_blind_set` and a
   sale call on every card, as `Blind:set_blind` and `Blind:disable` do): while the blind is
   active, a card of its suit, a face card (The Plant), a card played this ante (The Pillar) and
   every card (Verdant Leaf). No other card rule of it is used by a vanilla boss (`debuff.value`
   and `debuff.nominal` are set by none), so the port is the whole of it for playing cards.
   The Pillar reads a card's own state, `Card::played_this_ante`: the save's
   (`ability.played_this_ante`, which state_events.lua `G.FUNCS.play_cards_from_highlighted` sets
   on each card played and `end_round` clears on every card once a boss is beaten), and the
   board's simulated rounds': a round adds the cards it played to `Board::played_ante` as it ends
   (`sim` `play_round`, kept out of the boards its choices try), and a fresh round's start marks
   each on a card like it not marked yet (`at_blind_set`), so the rounds chained through the
   blinds ahead (`sim::chained_runs`, `value::Ahead`) meet The Pillar with what the Big Blind
   played debuffed; a boss beaten ends the ante (`Board::won_round`: the board's cards cleared,
   and a fresh round's start read with none played, `Board::ante_over`). A round in progress at
   The Pillar plays the save's debuffs; played again from its start (`fresh_round`, from
   `fresh_deck_of`; since 2026-11-27), a card marked played this ante but not debuffed is
   unplayed, as this round played it: the game debuffs the cards played this ante when the
   blind is set (blind.lua `Blind:set_blind`), and playing a card only marks it (state_events.lua
   `G.FUNCS.play_cards_from_highlighted`). A joker or consumable added or removed during the blind
   (sold, used, made by a Purple Seal or 8 Ball), or a playing card destroyed (Glass, Sixth
   Sense), sets the blind again (card.lua `Card:add_to_deck`, which returns first for a playing
   card, and `Card:remove_from_deck`) and debuffs this round's played cards too: those still read
   as played before it (the save can't tell them from a debuffed card played as a filler), and the
   blind says so
   wherever a hand has scored and a discarded card is marked and debuffed (before 2026-11-27,
   every card this round played read so; fixtures `pillar_blind_set_again_by_purple_seal`,
   `pillar_this_rounds_cards_replayed_unplayed`).
   Verdant Leaf: while a sale would lift the blind (`Board::sale_lifts_blind`), selling each joker
   that can be sold is a first step of Best play's, raced with every move after it as a held
   consumable's use is (`play.rs` `leaf_sales`; a sale and then a use too), against keeping them
   all, whose first move is played with every card debuffed; each sale's moves are played and
   shown on the board it leaves ("Sell X, then", since 2026-11-30: before, every first move was
   played after the simulated player's sale, `outcomes_after`, and shown debuffed). The first
   steps are screened before every move after them is tried: each, kept or a sale, with the
   simulated player playing the round on from it (`sim::outcomes_played`; kept, its first hand
   decided with every joker kept, `RoundStart::keep_jokers`), a step clearly worse than the
   leader dropped (register "Best play's first steps at Verdant Leaf"). A sale,
   Best play's or the simulated player's later, is worth only what it does to the round (its
   points, Campfire's growth, a joker the round's goals count left gone, `RoundGoals::at`): the
   Leaf comes only at the win ante's showdown or past it (`get_new_boss`), where winning the
   round wins the run, so the sale's money and what the joker would leave the run after the
   round lie past the run's end (gap 13), and counting either alone tipped the race (its money
   made a sale nothing needed beat keeping them all; the joker's let-go value, tried first,
   charged a projection the run won't play). Among moves as good as the leader, one that wins
   now with no first step goes first (no joker sold that nothing shows is needed, as D8 keeps a
   held consumable). A bend for now of rule 1 ("Every value of money, planets, jokers or cards
   goes through `advise/value.rs`"): the sale's money is left out in `sim` `leaf_sale` and
   `play.rs` `leaf_sales`, not valued at nothing there, while the rest of a win at the Leaf (the
   round's money and Gold cards', Blue Seal planets, a joker the goals count, which a sale leaves
   charged as gone) is still valued as if the run went on (gap 13): a sale of a grower can cost
   more than one of a joker they don't count, and with Gold cards or Blue Seals held a sale nothing
   needs can lead. Replaced by the queue card "Gap 13's horizon at the win ante's boss: a win that
   ends the run worth only the win" (`LongRun::round_goals` setting every long-run part to none
   there, the sale's money back in the round's like any money). The simulated player
   weighs a sale before each hand (`sim` `leaf_sale`): the joker whose sale leaves the round
   scoring most by the policy's own pace (`playing_on` over the hands left), from the hand held and from `LEAF_DEALS` (8, a budget) deals of the round's cards
   (hand and pile, in a fixed order, on a seed of their own), when that beats keeping them all;
   equal ones by the most money, then by key. Never an eternal joker. `Board::sell_joker` pays
   its sell value, grows Campfire (`selling_card`, not a debuffed one) and disables the Leaf, and
   the cards' debuffs are set again. Not modelled: what a joker sold does itself (`selling_self`:
   Luchador disabling any boss, Diet Cola, Invisible Joker; Best play says so when a move it shows
   sells Diet Cola or a charged Invisible Joker) and what it gave while held
   (`remove_from_deck`: Juggler's, Troubadour's, Turtle Bean's, Merry Andy's and Stuntman's hand
   size, Drunkard's and Merry Andy's discards: every sale is weighed at the same hand size, gap
   22's class); `sell_joker` is where Luchador's sale would go, with the rest of `Blind:disable`
   (The Needle's hands, The Water's discards, The Manacle's card) applied to the round. The
   player's choice is by points: jokers that add none tie and go by money, then key (Mr. Bones'
   save and a round's end money aren't weighed in it). The choice is remembered per board, hand
   and cards left (`leaf_choice`): every round of a start whose hand is dealt makes the same one,
   so a round in progress's runs weigh it once a thread.
   Done 2026-11-30 (WSL laptop): Best play races the sale. On the 34 saved in-blind states with
   the Leaf in their ante (`BAV_HOLDS=bl_final_leaf`, `BAV_SAMPLE=0`), 2 with it still to lift,
   both picks moved, to the move the owner made after the sale they made: P6TPNC3T "sell
   Swashbuckler, then 9♥ 7♦ 6♥ 6♣ 5♠", judged better (+10.2% ± 1.5%) against the old pick
   played as shown, with every joker kept (the old rounds played it after the player's sale,
   which its page never named); 2BTAA2XK "sell Egg, then discard Q♦ 8♦ 6♥ 2♣", a tie with
   keeping them all. What racing can move beyond naming the sale: at most the player's
   points-based sale's 0.012 below the best (above). The quick pass on those two states 8.6 → 18.5
   s and 46 → 46 s (racing every move after every step, before the screen: 26 s and 188 s, and 4
   rounds by the page's 30 s limit against the base's 144; screened, 112); the timing set's
   states, which hold no Leaf, the same. Not yet: no fixture holds an active Leaf (the unit test
   `best_play_races_each_sale_under_verdant_leaf` builds one). The bot acts on `sell_first` since
   2026-12-20 (`tools/botrun.py` `play_hand`).
   Why the pace over deals, not the hand's best play: on the saved Verdant Leaf state P6TPNC3T
   (Swashbuckler, Shoot the Moon, Blueprint, Vampire, Card Sharp, Ante 8) the hand held's best
   play sold Shoot the Moon (no Queen in hand, five in the pile: 2.3% to win), its best play over
   deals Card Sharp (whose ×3 needs a hand played again: 0.7%), where selling Swashbuckler wins
   57%; the pace over deals sells Swashbuckler. And keeping them all can be best: with Duo, Card
   Sharp, Gros Michel and Ride the Bus the debuffed cards' hands still score (GA74B7U3, Ante 6:
   83% keeping them all, 31% for the best sale).
   Measured 2026-10-27 (300 rounds each). The Pillar: on the 103 saved Small and Big Blind
   states with it ahead (15 runs), the boss alone from your deck as the save leaves it moved by
   more than 0.02 on 38 (mean −0.049; QBJCMCRM's Big Blind, 5-14 cards played, 0.43-0.50 →
   0.14-0.21; I6XKKH65's Stone deck, 15-27 played, 0.73-0.79 → 0.45-0.57), and the Small Blind's
   chain through the Big Blind into it (the Big Blind's cards carried) 0.12-0.28 lower than with
   The Pillar played as a plain blind wherever it was below 99% (Ante 1: 0.75-0.84 →
   0.53-0.69). Verdant Leaf: on the two saved states in it the player's sale is the best of
   every joker's (60.7%, 57.3%); on 40 Ante 6-9 boards from the saves played at Verdant Leaf from
   a fresh round, 0.012 below the best of every sale and keeping them all on average, 3 more
   than 0.05 below it (two where keeping them all was best, 0.31 against 0.15 and 0.83 against
   0.74; one where Card Sharp's sale was, 0.51 against 0.39): the pace's later hands are the
   cards held again (gap 6), which counts a repeated hand's Card Sharp and a sale's chips past
   what the round sees. Racing each sale on rounds of its own would close it, at about 6 × 32
   rounds per decision where the pace takes (1 + 8 deals) × (1 + the jokers sellable) paces.
   The parity tier (D17, against 2026-10-27's baseline): `Board::at_blind_set` 532 → 548 of 576
   the same, the known gap 15 group 21 → 4 (Amber Acorn, Crimson Heart; one Pillar setup still
   differs by a `setting_blind` joker), nothing new; The Pillar and Verdant Leaf left the test's
   known group (`GAP15_BOSSES`).
   Left, Best play's side (it needs the valuation, left alone while gap 17 was worked on):
   Best play's own play in the Small and Big Blind counts what its cards cost at The Pillar
   since 2026-11-30 ("Done 2026-11-30" below; fixture `ride_the_bus_queens_dig` held it until
   2026-12-06, pending again since: gap 17's "Done 2026-12-06"); Best play
   races Verdant Leaf's sale since 2026-11-30 (above), while the simulated player's own sale, in
   the rounds after Best play's first move and in the blind's row, is still chosen by points (the
   blind says so: "not simulated: this blind's odds assume selling X first, the sale that keeps
   the most points"). A replay from the start keeps a
   blind its round disabled (`fresh_round`: Chicot, Luchador's or the Leaf's sale; before, a Leaf
   already lifted was replayed active and another joker sold). The
   simulated player weighs that cost only in its finish (the winning play worth most,
   `finish_value`) and its fillers (`with_fillers`), not in its other plays, digs and discards
   (`play_growth`, `growth_play` and `spare_instead` count only the jokers): the rest of a round
   Best play's first move starts spends the cards at no cost there (rule 3). The
   boss's own row ahead (and the shop ranking's, and the shops' find `value::Ahead` sizes on the
   boss alone) counts only the cards the save shows played, not those the blinds before it will
   still play (said on the blind: "not simulated"); only `Ahead`'s chain carries the Big Blind's.
   Tried 2026-11-27 and not kept: The Pillar's cost in Best play's round, each card a line plays
   costing its debuff's shift of the log-odds through the blinds ahead (`value::Ahead`'s runs
   with the cards marked played, the rounds before The Pillar played once for every set; added
   to `Grown::ahead` as each card is played, a goal of the round like the jokers' numbers). What
   was learned, on 8 saved Small and Big Blind states before The Pillar: alone, a card moves the
   chain too little for the paired runs (300) where the chain is above about 80% (Q84UC3NR's
   Small Blind at 83%: 2 cards of 44 passed the test, by chance, the hand together nothing); on
   hard boards single cards show clearly (QBJCMCRM's Big Blind, a clubs Flush board at 30%: 10
   clubs at −0.22 to −0.46 log-odds each; I6XKKH65's Stone and Steel deck at 64-79%: a Steel
   Queen −0.82, Steel cards −0.5 to −0.66); added up they overstate the hand's (−0.94 for three
   clubs against −0.61 for the hand's seven unplayed cards together); measuring every kind of
   card in the deck cost 0.3-10.7 s a state (with the rounds before The Pillar shared, about
   half that). Counting only the hand's cards made Best play throw a club (0.81 → 0.71 this
   round) to draw another the round played at no cost; with the pile's counted it played an
   off-suit Pair to keep every club out (0.79). Card by card, two cards alike read apart (a Flush
   with 2♣ for 3♣ judged 69% better); by the game's groups (suit, rank, extras) shared per card,
   an off-suit 3 pays for a club's share of its rank. On the history (`BAV_HOLDS=bl_pillar`,
   175 states) the group version moved 34 picks, judged 23 better, 2 worse, 1 tie, 8 unclear,
   but the judge plays only the rest of this round and values it by the same measure, so it
   can't see whether the cost is right (the largest: I6XKKH65's Steel Ace and two Stone cards
   kept out, +57%); both worse picks throw a card the simulated player would play later at a
   cost, which it's charged and never avoids (it weighs the cost only in its finish). Not kept
   until a judge plays a line on through the Big Blind and The Pillar. That judge exists since
   2026-11-29 (`tests/history.rs` `history_judge` with `BAV_JUDGE_CHAIN=n`,
   `advise::Options::judge_chain`, `value::Ahead::through`): each pick's round, once won, is
   played on from the board it ends on (its jokers as it left them, the cards it played marked)
   through the ante's blinds still ahead on `n` chained runs a round carrying the shops' find,
   paired across the two picks, on the full analysis; the round goals' shift ahead from the
   jokers is left out, their long-run value and what money and planets add ahead stay. It
   shares `Ahead` and the simulated player with what it judges, so it tests a cost's per-card
   reading, not whether the player plays to the cost or whether `Ahead` is right. The rest of
   each pick's round is played by a player that doesn't weigh the cost, so a card kept out of
   this hand and played by a later one gains nothing: each verdict says in what share of the
   rounds both won the two boards marked different cards. Not counted: the board The Pillar's
   round leaves (a joker's growth spent there, its money; the card asked for the line carried
   on to the next ante's boss, but The Pillar's marks end with the ante, `Board::won_round`), and
   a move with a consumable used first meets the blinds ahead on the save's deck, not the one
   it changed. Its positive control (`the_judge_through_the_ante_sees_the_pillars_cost`): a Big
   Blind any play wins before a Pillar only Aces not yet played this ante pass (debuffed, they
   still make the hand but score no chips), the Aces played against a 2, even
   by the round goals, far apart through the ante. A pilot on 3 states before The Pillar (n = 8,
   400 rounds; picks written by hand, the pick against its runner-up): about 14 minutes a state
   on the Windows laptop, ±1.5-2.5% a verdict, all three unclear (QBJCMCRM's play of 5 non-club
   cards on a clubs Flush board over discarding them +2.40% ± 2.02%). The round goals' judge on
   the same pairs read +0.46% ± 0.61% there, but on the quick pass and against the code's own
   pick: not like for like. Run on the tried patch's 34 picks on 2026-11-30 (162aa61, n = 8, the
   base's picks against the patch's, a share of the base's value; the chances themselves aren't
   printed; under 2 min a state at antes 1-3 on the Windows laptop, the ante 4-5 ones up to 14):
   6 better, 2 worse, 8 tie, 18 unclear (unclear: the judge can't tell at n = 8, ±0.1-2.2%; 10
   lean better, 8 worse). Of the 23 the patch's own judge called better, at most 6 hold through
   the ante and the rest aren't shown either way. Pick for pick (the old judge rerun on the WSL
   laptop on the same picks, its counts the 11-27 ones): of its 23 better, 6 stay better, 6 tie,
   11 are unclear (−0.8% to +2.0%), none worse; the six ties are its Ante 1-2 picks 2.5-10.7%
   ahead (2BTAA2XK twice, 35K1TYBU, M9T2ND47, 545MMUWQ, B43IFPN9; three ± 0.00, the same gap in
   every round, as a fixed cost gives), so the cost credited on easy boards doesn't show through
   the blinds, and does no harm there. The two lines' boards marked different cards in
   80-100% of the rounds both won in all but 4 picks, so the judge sees a difference of cards
   there. Two picks read far better: I6XKKH65's Small Blind on its last hand, 23256 of 25000,
   where the base plays a Steel Ace and two Stone cards and 10♠ 2♣ wins as well, +50.08% ± 2.09%
   (the patch's own judge +57%; the round goals on the quick pass 0.00% ± 0.00%: any play wins,
   so it's The Pillar's), cards played past what the hand needs, the player's fillers' kind (the
   card's (c)); and QBJCMCRM's Big Blind (the clubs Flush board, 3 hands and a discard left),
   discarding three clubs and the J♦ over playing the five off-suit cards, +80.91% ± 6.30%,
   though the round goals (quick pass, not like for like) read the play +9.24% ± 2.70% better
   and the full analysis has it winning the Big Blind slightly more often (0.894 against the
   discard's 0.853): the gain lies in the blinds ahead. The five off-suit cards cost little at The Pillar on a clubs board; likely, not traced, the
   base's line then wins the round with a club Flush and marks the clubs, the patch's another way,
   both played on by a player that ignores the cost (a Best play that weighs it at the next hand
   could win part back). The other seven picks on those two boards read within ±4.3%, one
   leaning worse (I6XKKH65's Big Blind discard of the Gold K♦ over a pair of 8s, −4.33% ± 2.22%).
   Smaller betters: I6XKKH65 +3.8% and +6.0% (Gold and Stone cards kept out), 545MMUWQ and
   P4NKP4S7's Small Blinds +3.1% and +1.5%. Both worse picks swap one card in the same move at
   antes 1-2 (892GTHNB's Two Pair played with the 3♣ for the K♣ −1.57% ± 0.69%; M9T2ND47's
   discard with the K♣ for the K♥ −1.54% ± 0.59%), not the old judge's kind (a card thrown that
   the player plays later). M9T2ND47's is worse by both judges (old −1.48% ± 0.64%), 892GTHNB's
   was unclear (−0.84% ± 0.52%); the old judge's other worse is I6XKKH65's Gold K♦ discard above
   (old −5.42% ± 2.40%), now unclear. The old judge's others: unclear → tie 1, → unclear 6, tie
   → tie 1. So: one clean case
   of a real, large cost (cards spent where the hand didn't need them), one large case not
   traced, the rest small or unseen at this n. What a measure then needs: a card's own share
   (an additive fit over suit, rank and extras, Stone and Wild by the game's `Card:is_suit` and
   `Card:get_id`), the cost read at a play's size (a Flush board's isn't linear in the cards
   lost), and the simulated player's own plays steered by it (rule 3); that card says where
   the patch is.
   Done 2026-11-30 (WSL laptop): the patch rebased, its measure replaced. `value::Ahead::played`
   plays 32 random sets of 5 of the hand's and draw pile's cards not played this ante
   (`PILLAR_SETS`, `PILLAR_SET_SIZE`, a play's most cards: the cost read at a play's step, (b))
   on the same chained runs as an empty set, and fits each card's cost as the sum of its groups'
   weights ((a): every card played, the group The Pillar reads, `engine::score::debuffs_played`;
   its suit by `Card:is_suit`, none for Stone and Wild; its rank by `Card:get_id`, none for
   Stone; its enhancement, edition, seal) by least squares shrunk toward nothing (`ridge`,
   `PILLAR_RIDGE`), each weight kept only past two standard errors (each set's paired runs'
   differences from the empty set's). Nothing counts unless the sets together move the runs
   ((d): each run's share of sets through against the empty set's, `compare::better_by`). The
   simulated player's fillers skip a card that costs there ((c), its fillers only). On the
   history (`BAV_HOLDS=bl_pillar`, `BAV_SAMPLE=0`, 175 states) it moved 38 picks, judged through
   The Pillar (`BAV_JUDGE_CHAIN=8`): 4 better (I6XKKH65's last hand, the Steel Ace and two
   Stones kept out, +48%; QBJCMCRM's Big Blind discard, +41%; its Flush of clubs playing the 2♣
   for the Q♣, +12.6%; 545MMUWQ's Ante 1 Pair of 2s, +3.1%), 2 worse (M9T2ND47's K♣-for-K♥
   discard, moved by every version, −1.5%; I6XKKH65's play with a 7♣ added, −1.3%), 6 tie, 26
   unclear (−4.5% to +2.2%, averaging −0.45%, 15 of them below nothing: within noise each, but
   leaning worse together, about −12 points over the 32 against the four better's +105). The judge isn't wholly apart from it: the rest of
   each round finishes through `finish_value` and the oracle's fillers, both with the fitted
   cost, on both sides of a verdict. How it got there: the fit with no gate moved 43 (5 better,
   6 worse, one adding junk cards a noisy weight read as a gain); a gate on unpaired noise moved
   12 (1 better, 1 worse) and lost QBJCMCRM's +41%; the paired gate without the every-card group
   33 (3 better, 1 worse). Fixture `ride_the_bus_queens_dig` held on its replay seed (Best play discards both
   Queens, 93% this round against 96%), not on every seed: `search_against_reference`'s seed 43
   still plays both, the sets showing nothing there; since 2026-12-06 it's pending again (the
   money's walk's fixes to gap 17 (b) raised the chain carrying the shops' find 0.830 → 0.837,
   and Best play plays both Queens on seed 42 too, the reference search putting that first); `pillar_last_hand_keeps_steel_and_stones` (I6XKKH65's
   last hand) keeps the Steel Ace out, but plays a Stone K♣ alone where the 2♣ would cost less:
   one Stone's cost is inside the fit's noise there (`pending_expect`, all three Stones; the
   reference search puts K♣ 2♣ about 0.5% above the Stone alone on one seed, tied on two). Time:
   on 8 Pillar states (quick pass, `tools/timing.py`, load 7.7 on both sides) 34.7 → 45.8 s, +32%
   (I6XKKH65's slowest 21.6 → 26.8 s, near the live page's 30 s quick-pass limit on a busy PC);
   every set is played even where the gate then counts
   nothing. Left (the reviews, 2026-11-30): (1) each card's own fitted cost tested, with its
   standard error from the fit's covariance, instead of each group's weight: the every-card
   group overlaps the suits and ranks (it is their sum), so the split between them is the fit's,
   and a suit's cost leaks a little onto off-suit cards (in a model, −0.01 a card where the truth
   is nothing) while noise groups pass at two standard errors each (about 0.6 rank groups a fit,
   ±0.05-0.08, as large as a real suit's cost a card); the groups' noise resampled from the runs,
   keeping the sets' correlation; (2) the simulated player's other plays steered by the cost
   (rule 3, above), and its fillers weighed against the draw they cycle in: before The Pillar
   they're off for nearly every card, since the every-card group gives each a cost below
   nothing; (3) a card made or changed during the round (Certificate's, DNA's, Marble's Stone, one
   enhanced) costs nothing, its kind not in the list: priced by its groups instead; (4) the
   groups built from the engine's `hand::is_suit` and `card_id` (Smeared Joker's suits as one),
   not their own Stone and Wild branches; (5) the sets played in batches that stop once nothing
   shows, and `runs[0]` duplicating `Ahead::now`.
   A card a tarot or spectral enhances loses `played_this_ante`, as in the game (card.lua
   `Card:set_ability` rebuilds `ability`; `consumable::apply`), and with it The Pillar's debuff
   (`sim::debuff_after`). Also not yet: the same for a card Midas Mask or Vampire changes;
   Campfire's reset at a boss's end (gap 8), which a Leaf sale's growth now reaches. Raised in
   play 2026-10-11 (run I6XKKH65, Ante 5 shop, a Stone deck at 56% for The Pillar) and 2026-10-05
   (Ante 8, Verdant Leaf, Arrowhead kept for its Gold sticker, gap 14). Seen in Best play
   2026-10-05: on Ante 8's Small blind every move wins, and the Blue Seal planets a line keeps
   are valued only by their gain in a long run past the run's end ("Ante 10 boss", gap 13) on a
   final boss at 100%, so lines making 0.64–0.71 planets tie, where after the sale at Verdant
   Leaf each Flush planet is worth about a tenth more points: the long run measured to the final
   boss (gap 13) is what's left there.
16. **What isn't valued ranks as worth nothing, and rent cost a full board only planets (until 2026-11-18).** Effects
   the valuation doesn't cover (Ectoplasm, room in the consumable slots, some tags and
   vouchers) say "not valued" and add nothing to the ranking: a person reads the label, a
   player that takes the top option never picks them. And a choice is valued by the board it
   leaves (simulated rounds and the long-run projection), where empty joker slots are filled
   with stand-ins for the jokers the shops ahead would sell, even when no shop is left before
   the boss: a slot is worth a stand-in after a skip that leaves no shop, and nothing for what
   it would actually hold (a cheap joker to sell at Verdant Leaf, gap 15). The general fix: each
   "not valued" effect through the one measure, and stand-ins only for the shops still ahead
   (with gap 13's run end). Raised 2026-10-05, thinking of the advice playing on its own
   (balatro-agent). Likewise what a reroll may find is the pool's jokers without editions
   (`shop_pool`, `money_value_with`): a Negative one (0.3% a joker card, poll_edition, not
   raised by Hone; not checked against the game here) is a joker and a slot, worth little on
   average but much where a slot is (a joker to sell at Verdant Leaf, with a joker kept: seen
   in play the same day, a Negative joker and an Ectoplasm both in Ante 8's shops). A joker's
   round money is valued since 2026-10-25 (measured, gap 36); a joker whose role is money and
   whose rounds pay none (Gift Card, Credit Card) still says "not modelled" when sold.
   Until 2026-11-16 the long run's stand-ins were free, a slot filled whatever the money (a board
   in debt still found its jokers there), and rent reached the long run only through the planet levels the
   money an ante buys (`project_as`'s flow, `levels_per_ante` stopping at none: a second rental
   on a poor board cost nothing there) and once through the sell-later floor (`floor_for`);
   after the money's walk was made to pay rent (2026-10-30) an eternal rental on a board already
   renting still ranked first, on its By Ante 8 (Raised Fist ×1.19 at $5, BAVANG25 a2-r3) or on
   its own next-ante chance, the walk's floor (a third rental at $4, BAVANG06 a2-r3).
   `shop_eternal_rental_while_renting` holds since 2026-11-15, when the money's walk began
   paying a round's measured money: leaving's next-ante chance at $5 went 0.684 → 0.849 and
   Raised Fist's lead over leaving 27% → 5% of the rank, with an error of 4.5-5.6%, no finding; its By
   Ante 8 still doesn't pay its rent to Ante 8, so it guards the rent only through the walk.
   `shop_splash_eternal_rental_half_renting` (BAVANG07 a2-r5 at 0b4af1a: Splash, eternal and
   rental, first on a board renting Half Joker) holds since gap 26's fix of 2026-11-02, by the
   slot it takes: the long run's boards arranged, a slot's ×Mult find scores after the +Mult, and
   Splash, which adds little there, fell ×0.87 → ×0.74 By Ante 8; its rent is counted as before,
   so this fixture no longer guards the rent.
   Since 2026-11-16 the long run's finds are bought with the run's money: the empty slots get
   only the stand-ins the money pays for by Ante 8 at a typical find's price (`finds_bought`,
   now `walk`, the register), on a walk ante by ante in the cash-out's order (`cash_out`, as the money's
   walk has it): from the money held up to the interest line (a debt paid back first), each
   round the jokers' money less rent, then the blind's reward, the interest on what's left and
   what a round pays besides; at each ante's end the planets that money buys first, then the
   finds it pays for, bought then (since 2026-11-18 the finds first, then the planets: below);
   what's left at the end a part of the next, the rest of the slots left empty. Rent took the planets first (`levels_per_ante`, $18 a level, stopping at
   none), then the interest and the finds, so a rental on a board whose rent outruns what an
   ante pays costs the finds it can no longer buy, and a board in debt buys nothing until it's
   paid back. On `shop_third_rental_into_debt` (BAVANG06 a2-r3: Mad Joker, a third rental and
   eternal at $4 beside Gros Michel and Smiley Face renting) Mad Joker's By Ante 8 went ×0.91 →
   ×0.36 (its board's money pays for none of the two finds, leaving's for both) and its rank
   0.770 → 0.484; selling Gros Michel, which the projection lets go for its rent, is first
   (×0.77 → ×1.00, rank 0.607 → 0.690), above Mad Joker (the fixture's `above` since). On
   `shop_eternal_rental_while_renting` (BAVANG25 a2-r3: Raised Fist, rental and eternal at $1,
   a second rental at $5 beside Wily Joker's) Raised Fist went ×1.03 → ×0.29 and its rank
   0.874 → 0.461, below leaving (0.825) and the Arcana Packs, so that fixture guards the rent in
   the long run too; on `shop_eternal_rental_on_a_renting_board` ($5) Smiley Face ×0.91 → ×0.21
   and Mad Joker ×0.88 → ×0.20, leaving first before and after. Left: leaving still ranks below
   Mad Joker on `shop_third_rental_into_debt`, on the walk: leaving's walk keeps paying Gros
   Michel's rent (it sells a joker of yours only to put a find in its slot, never to stop a
   rent), so its next-ante chance is 0.34 against Mad Joker's own 0.77, and the ranking takes
   the long run's square root with the next ante's strength (`shop_measure`); that `above`
   waits on gap 17 (since 2026-11-18, the one budget below: Mad Joker ×0.29, rank 0.433). The walk's own finds carry no stickers (gap 17's Left). Once the money
   pays for no find, more rent costs nothing again (the finds stop at none, as the levels do):
   a board in debt for good sees no loss from another rental, and paying that debt by selling
   jokers would need the projection's let-go choices made on each option's money (they are
   decided once, on your board). Until 2026-11-18 one-off money (a price, a sale, a money
   tarot's, the sell-later floor's ante of rent, the price of the find the projection puts in
   place of a joker it lets go, Best play's money for the simulated player) bought or cost
   planets and events only, at your money now (`LongRun::once`, now gone), never a find; the walk
   reached only boards with slots to fill; and the typical find an option is compared with in
   its slot, and the floor's find after its rental, came free. So a price or rent on a board
   whose planets were already at none cost nothing (the main hand can't go below level 1), and
   a sellable rental at the sell-later floor ranked exactly ×1.00, as good as a typical find,
   whatever the money. Since then the money held and one-off money are one budget
   (`fill_split`, `walk`): one-off money below the interest line is on the walk (`split_once`:
   its interest read along the money's path; above the line it's spent once, as before), the
   walk buys the option's benchmark find, the empty slots' and the let-go jokers' replacement
   finds first, then planets, and what it leaves at the end more or less than on your board
   as it is buys or costs main-hand planets (the register). The sell-later floor is a joker held some rounds
   with its rent and money, sold, then a typical find bought on the walk (`held_for`: an ante,
   or a perishable on offer until it runs out, which before counted ×1.00 exactly with its
   price and rent left out). Measured on 134 of the bot's Gold Stake shops with a rental on
   offer (BAVANG01-11, its distinct shops, 5ed99ea against this change, 2026-11-19): 11 top
   picks moved, 8 of them a rental sellable at the floor's ×1.00 (Mad Joker, Flower Pot, Half
   Joker, Swashbuckler, The Order at $2-$30, now ×0.15-×0.91) to leaving, a pack, a reroll, a
   sale or another joker; 2 a Jumbo Celestial Pack on a poor board ($4, −$6: ×1.06 → ×0.61,
   ×1.13 → ×0.54) to a Celestial Pack or leaving; one leaving to a Buffoon Pack ($12, ×1.10);
   a rental first 32 → 25; of 154 rental offers 67 at ×1.00 exactly → 12, the median ×1.00 →
   ×0.88, 92 lower and 44 higher (9 by over 0.1, all on boards at $9 or less: an eternal Jolly
   Joker rental at −$23, (e) below, ×1.07 → ×1.33; Gros Michel at −$5 ×1.03 → ×1.24, first both
   ways; The Tribe at −$5 and Mail-In Rebate at $1-$2 up to ×1.00-×1.17: leaving's walk can't
   pay for the typical find it's compared with, and past the debt the rent costs nothing, (ii)); the other jokers, packs, planets, vouchers and tarots on offer at a median ×1.03 →
   ×1.00 (338); the analysis' time within noise (`tools/timing.py`: a blind's quick pass −3%,
   a shop's full pass −2%, on 5 states each). The fixtures:
   `shop_third_rental_into_debt` Mad Joker ×0.36 → ×0.29, rank 0.484 → 0.433, still above
   leaving (0.322: (a) below); `shop_mail_in_eternal_full_board` Mail-In Rebate ×1.59 → ×1.35,
   still first (gap 27); `shop_eternal_rental_while_renting` unchanged (Raised Fist ×0.29, Even
   Steven, a perishable rental, ×1.00); selling a rental the projection lets go gained (Ice
   Cream at $4, BAVANG04-2 a4-r9, ×1.15 → ×1.35). Left: of the 12 still at ×1.00, 8 are on
   boards in debt (−$5 to −$18), where a debt at the end costs only through the finds and
   planets it leaves unbought, which stop at none, so more rent costs nothing; the other 4 are
   rentals at $1 on boards at $2-$7 (Devious Joker, Walkie Talkie, Mail-In Rebate, Joker
   Stencil), whose money pays for the benchmark, the typical find an option is compared with,
   only in part (Mail-In Rebate at $2, BAVANG06-2 a2-r4, ×0.80 → ×1.00, below leaving 0.740
   to 0.760). Two of the owner's shop fixtures reorder inside the tie band at the top
   (`shop_faceless_sold_for_a_find`: a reroll above leaving, 0.560 against 0.535;
   `shop_charged_invisible_full_row`: the Jumbo Celestial Pack above Uranus, 0.999 against
   0.997). Rebased on 73f673b (the shop ranking's trouble line gone, gap 7), the 27 of the 134
   shops in trouble moved their top pick in 2, both the bot's BAVANG10-5 with every option at
   the floor: a Ramen rental at ×1.00 → ×0.69, leaving first ($22, a5-r12), and a Jumbo Buffoon
   Pack at $1 ×1.37 → ×0.39, selling Ramen first (a7-r17). And which of your jokers the projection lets go is decided on your
   board, so an option's board keeps a rental yours keeps: on `shop_eternal_rental_while_renting`
   Raised Fist's board still pays Wily Joker's rent (−$18 an ante, none of the three finds),
   where a player buying an eternal rental would sell Wily for $1 (−$9, all three), and on
   `shop_eternal_rental_on_a_renting_board` Gros Michel's likewise; the ×0.29 and ×0.21 are too
   low by that, in the safe direction (by how much, not measured). Since 2026-11-18 the sale
   baselines (`sell_base`, a full board's swaps and the sell-later floor) count the sale they
   stand for, on the walk, as the option they're compared with does. Three reads of the
   leftover are left (the 2026-11-19 review; not measured). (i) Money past the line is valued
   two ways: the benchmark find's price an option saves shows in `Walk::spare` at $20 a level,
   an option's own price above the line on the `spendable` curve, so on a board between about
   $25 and $55 an $8 joker comes out about +0.05 of a main-hand level ahead of the $5 find it
   replaces where it should be behind (at 5ed99ea, the benchmark free, −0.20); against the
   pattern "One source of truth" ("Two formulas for one thing will drift apart") for now: one
   curve for money past the line, the spare difference read on `spendable` or the price on the
   walk. (ii) An end debt counts as $0 (the register row), so a board in debt on both walks
   values money only by the finds and planets it leaves unbought (none once both walks buy none), Best play's dollar weight included, where the simulated player's
   money would pay the debt back, and a rental there can value higher than before, its rent
   past the debt free while leaving's walk can't pay for the typical find it's compared with
   (an eternal Jolly Joker rental at −$23 ×1.07 → ×1.33); a debt read as what paying it back costs, its gain bounded
   by the room as savings are, would replace the clamp (the state that needed it, Mail-In
   Rebate ×2.54 first on a debt board, isn't a fixture yet). (iii) `saved` reads three
   references (your board's leftover, this board's spare without the option, the room from
   your board's levels), so an option whose own money reaches the cap can add levels past it,
   and income past the line that `top_level` spends can show again as saved; a walk that buys
   the levels `top_level` counts, each ante at their rates, leaves no leftover to reference.
   Measured 2026-11-20 on the bot's saved games (bd53fb5): of the 182 non-eternal rentals the bot
   held, 74 stayed 4 rounds or more and 96 were still on its board at the run's end (a median of
   4 rounds), longer than the ante the sell-later floor assumes (`held_for`); but the floor isn't
   what puts them first. On the 127 shops where it bought one, the floor's ×1.00 put 9 of the 65
   rentals ranked first there; the rest were first on the next ante's strength (`shop_measure`'s
   `strength`), and (a)-(f) could reach at most 5 of the 38 distinct shops with a rental first
   ((a) and (d), each only by cutting its long value by 30% or more; (e) none). (i)-(iii) were
   then tried as local fixes in `fill_split` and not committed. First, with the spare difference
   added to the one-off money above the line, the end debt linear and the room from this board's
   own levels: 3 fixture decisions moved (`psychic_kings_zero_score`'s tie leader a King play;
   `shop_gluttonous_spent_below_interest` leaving listed first, Gluttonous Joker 1.028 → 1.022
   against 0.986, its lead no longer a finding; `shop_burglar_mail_in` two options at 0.977
   swapped); the history check, full, moved 10 of 134 picks (8 ties, 2 unclear leaning better,
   none worse); on 99 of the 127 rental shops 5 top picks moved, on 2 shops: a $2 Ante 1 shop on
   4 seeds (BAVANG09), leaving → a Buffoon Pack (1.030 → 1.035 against 1.000), and a $3 board
   (BAVANG11-3 a2-r5), selling Scary Face → leaving (1.09 → 1.05); the options' long values moved
   by a median of 0.000, 19 of 580 by more than 0.05. On the 3 shops checked with (i) left out,
   read (i) moved all of it, and the wrong way for this gap: the spare difference, summed over
   the antes, was read once on `spendable` from the line down; read each ante from that ante's
   money instead (never below the line), it moved about as far on the 2 shops tried, the reroll
   the other way. Both readings make money past the line cheaper than `levels_per_ante`'s $20 a
   level, the rate the projection itself spends it at every ante (`top_level`), so rent and
   prices below the line cost less and sales gain less: Mad Joker, a $1 rental at $7 (BAVANG11-2
   a2-r4), ×0.61 → ×0.69 (summed) → ×0.75 (each ante), rank 0.795 → 0.881 against leaving's
   0.887; a reroll there ×0.89 → ×0.88 → ×1.01; selling Half Joker at $8 (BAVANG07 a3-r8) ×1.18 →
   ×1.09 → ×1.10. The linear read of the spare difference is the one that agrees with the levels;
   (i)'s fix is the other half of "or": the option's price above the line at the walk's rate, or
   `spendable` and `levels_per_ante` made one curve (which of the two rates is right: not
   measured). (ii) moved nothing where it was written for: the eternal Jolly Joker rental at −$23
   (BAVANG06 a4-r9, a lost board: every option's rank 0) stays ×1.33, since the planets a debt
   costs stop at the main hand's level 1, and on boards in debt for good that floor is reached
   (the other 8 debt boards still at ×1.00 not tried); a debt is paid by selling jokers, which
   needs (d). (iii) is sound but moved none of the states tried. What is left is the queue's
   parked card "What's left of gap 16".
   Since 2026-11-24 a money consumable (The Hermit, Temperance: `Pays`, their caps from the
   game's data) is valued at its best moment, not only as used now. A shop one pays on the money
   its price leaves (card.lua `Card:use_consumeable`, after `G.FUNCS.buy_from_shop`), and is
   valued by its money only even where that's $0 (bought with your last dollars: before, its
   walks read the tarot's reach, its pay counted before the price, as board strength, and the
   bot bought one at $3 to use at once, Q84UC3NR, 2026-11-24). Where a
   shop ahead pays more (`hold_plan`: the money's walk through the next ante's boss, the card
   unused, reads what it would pay at each shop before that shop's buys; for Temperance the
   sell values of the jokers the walk buys and sells), the shop's card gets a second option,
   "The Hermit · hold it" (`ShopOption::hold`, offered with a consumable slot free for it,
   button_callbacks.lua `G.FUNCS.check_for_buy_space`: bought, kept in its slot and used there
   in its walks; its long run is its worth there as money now, `HeldMoney::worth`, the interest
   its pay now would have earned by then taken off, also in the money `Spending` reads, and its
   slot a fewer for your Blue Seals' planets until then, `Gain::slot_rounds`; its walks stay in
   the shop, as every buy's). Since 2026-11-27 the shop you're in has a reroll cap of its own
   in the money's walk, apart from the shops ahead (`money_walks`; the register), so using one
   now, holding one and leaving walk the same shops ahead and the first two may reroll here
   only where that pays: at no reroll here past its free ones a walk takes only those (with none
   free, it is leaving's). With one cap for every shop,
   using one now read low against holding (on Q84UC3NR's held Hermit, 2026-11-24, 0.762
   next-ante survival walked in the shop, 0.851 walked out, against 0.867 held); now it reads
   0.851 against 0.867.
   A held one and one on offer are planned alike (`shop_hold_plans`: from your board's
   next-ante reach, the same in the first ranking, so one bought to hold isn't told to be used
   at once on the next screen; the plan's walk keeps your jokers as they are, heuristic: the
   options' walks that use it may sell yours). A held one is used there in
   every other option's walks, so its "(you have it)" option ranks using it now against holding
   it, not against nothing. A pack's is used at once (UI_definitions.lua
   `G.UIDEF.use_and_sell_buttons`: only USE for `G.pack_cards`), so it stays used now. Not
   modelled: a second money card held (of two you hold, the one worth more held is; a shop's
   bought to hold leaves yours out of its walks), more money buying more in between (the
   register), a held Temperance's pay on the board an option leaves (read on yours: a sale's
   sell value counted twice, a buy's missing), a slot's other uses (a tarot or planet bought into
   it), sell values grown by Egg or Gift Card, using The Hermit before a round's cash-out for its
   interest, using Temperance after the shop's buys (the walk uses it before them;
   `order_tips` says it), and skip-or-play still counts a held one as used either way. What
   each pays is a game fact, `engine::consumable::money_effect`, read by `Pays`. How often:
   of the owner's 2,026 shop states (51 runs), The Hermit is on offer in 12 and Temperance in 9
   (in Arcana packs, used at once, 73 and 60 more), and one is held in 8; each of the 11 the
   owner held was used in the shop (or blind) they got it in, never held to a later one, and the
   Hermits they bought in a shop below the cap (Q84UC3NR and 8I93CDBG, $12-13) were used at once,
   then copied by The Fool and used at once again ($10-12). Using one now makes it the last tarot
   used for The Fool to copy (`G.GAME.last_tarot_planet`): not modelled. The owner settled the direction
   (2026-11-26, `docs/owner-view.md`): their words ("use it later when you have more money (if
   low)") came after that play, so the advice holds. How much holding pays isn't proven: a lean
   reads holding high and can carry the margins (a later pay counted as money now, its wait
   uncharged, which ranks buying one with the last $3 to hold, paying five shops on, first on
   the bot's Q84UC3NR shop, 0.367 against 0.341 for leaving; the reroll cap's lean, about 9 of
   the 10.5 points on Q84UC3NR's held Hermit, is gone since 2026-11-27). The queue's card "The
   Hermit held for a richer shop" measures it.
17. **The money's finds add every joker's gain and count a full board's swaps in two units.**
   *In play:* what your money will still buy. The advice plays your dollars forward through the
   shops to come, and this gap is about where that reads too much or too little: which joker a new
   one replaces, and how several finds add up.
   Since 2026-10-26 what an option's money left buys
   (`survival_with`, `money_value_with`) is the money spent shop by shop as a player buys, on
   2000 walks: in the shop you're in only its rerolls (its cards are the options), then before
   each shop after a blind the rent of the rentals on the board the option leaves (since
   2026-10-30: card.lua `Card:calculate_rental` at the round's end, before the cash-out reads the
   money for interest; yours, a rental bought from the shop or picked from an open pack (its
   stickers read from the pack while one is open), a Buffoon pack's picks at the stake's share of
   rentals (from stake 8, 3 in 10: common_events.lua `create_card`), less a rental sold, and
   stopped when the walk sells one for a find (not an Eternal one, bought or yours); `Start.rent`, set by the caller: `Spending`
   passed none until 2026-11-15, when its walk began paying a round's measured money: it takes
   both now, though from the money past its line alone, gap 36 (a)), its cash-out (`LongRun::cashed_out`: its reward,
   the interest, and what a round pays on your board as it is, measured since 2026-11-15 where a
   flat $1 of a hand's money stood, register "A joker's money"; since 2026-11-30 on the board the
   option leaves: a joker of yours it takes off stops paying, one it puts on pays what it adds to
   a round's money there, `BoardChange::money`, measured as the board it leaves against yours in
   one difference on the rounds both win (`LongRun::left_round_money`, through `money_between`,
   the one measure of a change in a round's money between two boards: a sale, a joker bought in
   a free slot or in place of one of yours; two differences would each pass the draws' threshold
   or not on their own, so Hit the Road's −$0.69 would count beside Walkie Talkie's +$0.16 that
   doesn't pass, where the board left makes −$0.54), and a joker of yours the walk sells for a
   find stops paying from then, as its rent stops, `Owned::money`; a debt is paid back from it
   first, no longer counted as $0), its free cards, its rerolls; a joker is bought from the shop it
   shows in when it adds to what's kept, never from a shop already left, and the rerolls a shop
   are a policy chosen on half the walks and valued on the other half (up to 8). The walk starts
   from the board each option leaves (`Start`): its own chance the floor a find must beat, a
   joker bought or a Buffoon pack's pick taking one of your free slots, a sale freeing what the
   game's does (`Board::slots_freed_by_sale`); and since 2026-10-27 a find goes in a free slot or in place of the joker whose loss costs least,
   a joker of yours (its contribution read from the contribution pass as a sale's is; not an
   Eternal one, nor one whose sale frees no slot; its sale's money paid) or the one the option buys, so a full board
   swaps as a player sells for a better joker. The jokers kept count as score gains added on
   your board's scores in that round (`Kept::Chances`, `Scores`: a lognormal through its p10 and
   p90, shifted to its simulated chance; each joker's multiplier the one its own simulated
   chance gives there, `Scores::ratio_for`), never under the best one's own chance; an option
   with no simulated chance at the next ante's boss (packs, planets, tarots) gets one read off
   its scores there, a reroll your board's. Leaving walks out of the shop; a reroll is its
   money's own chain of rerolls, this shop's next one first (`Stay`); next-ante strength counts
   the money's finds for every option, keeping the money ×1.00.
   Measured on 25 of the 144 shops below (`tests/shop_playon.rs` `money_finds`, the states in
   `tests/fixtures/private/money_finds_states.txt`: the advice's leaving against the judge's
   leaving played on with up to 8 rerolls a shop, "spend8", the walk's budget;
   `BAV_FINDS_QUICK`, about 35 minutes on the main PC on 2026-10-27; on the Windows laptop 6.0 hours with the judge's $1, 8.4 with a round's money): this
   boss 0.018 high (mean absolute error 0.023), the
   next ante's boss 0.021 high (0.046), against the commit before's 0.036 high (0.044) and 0.062
   low (0.128); the judge's "cap" policy buys less, so the advice reads 0.10 high against it at
   this boss. Both sides paid a round $1 of a hand's money then. Since 2026-11-28 the judge pays
   what a round won pays on the board it holds then (whatif's `Money::per_round_after`, its rent
   added back: the advice's own measure, as the walk's since 2026-11-15); measured on 5295323,
   this boss 0.032 low (0.045), the next ante's boss 0.060 low (0.095), against 0.028 low (0.048)
   and 0.011 low (0.085) with the judge's $1 (on 9358b88, the advice's lift the same; the register).
   Since 2026-11-28 the judge also charges rent as the game does ($3 a rental at each round's
   end, before the cash-out reads the money for interest, into debt if need be: card.lua
   `Card:calculate_rental`; a rental sold stops it), as the walk does: this boss 0.022 low
   (0.041), the next ante's boss 0.033 high (0.068), about 2 hours on the main PC. Split by
   rent: the 13 shops without a rental are unchanged (this boss 0.037 low (0.057), next 0.006
   high (0.045): the rest of the lean, G7I6T9AB a2-r3 at The Hook alone 0.565 low at this
   boss); on the 12 with one, the judge's next-ante chance fell on all 12 (median −0.15, at most
   −0.48, EH6FFRAK a2-r2), so the advice there went from 0.030 low (0.035) and 0.129 low
   (0.146) to 0.006 low (0.025) and 0.063 high (0.093) against "spend8". Much of that is the
   judge's spending under rent, not the walk: the judge's three policies each read the advice
   about 0.06 high there, the best of them shop by shop 0.020 high (0.067; −0.017 on the 13
   without, a best of three on the same trials, so leaning low), and on EH6FFRAK a2-r2 keeping
   the interest cap ("cap") reaches 0.744 against spend8's 0.452 and the advice's 0.648 (before
   rent 0.933 and 0.928: spending to $2-3 left the rent nothing but the interest to take). A
   lean against every policy stays on 8I93CDBG a3-r6 (the advice 0.245, the judge 0.093 at
   best), CFWUUN7H a1-r2, BLZMQ7NJ a3-r7 and RB51DNGQ a3-r7 (the queue's "The money's walk
   on a board with rentals against a judge that spends for rent"). Tried 2026-11-29 on 57af726 and
   not kept: the finds combined as the game puts a score together, each joker's gain split by its
   own scoring steps on its board's typical hands (the engine's trace: Chips, Mult added, ×Mult,
   each in log terms against the Chips and Mult just before it; what has no step of its own, a
   retrigger or a rule change, multiplying), +Chips and +Mult adding within their term, the
   terms and ×Mult multiplying. Against the same judge's numbers (the run above, 9f79bd1 with
   db1f58d's rent; cc36368 doesn't touch leaving's play), mean absolute errors in brackets: this
   boss the same (0.021 low), the next ante's boss 0.082 high (0.091) against adding's 0.033 high
   (0.068) and every gain multiplied's 0.108 high (0.111); on the 13 shops without a rental, where
   the judge's spending under rent doesn't enter, 0.072 high (0.072) against adding's 0.006 high
   (0.045, about the judge's own error a shop there), further from it on 10 of the 13, most on Ante 1's
   empty boards (S1XKN84L a1-r1: 0.842 against 0.760 added and 0.749 played on); the first
   ranking's top option moved on 1 of the 25 (BLZMQ7NJ a3-r7, an Arcana Pack → leaving). Why,
   not proven; two causes, not told apart. (1) Each find's gain is measured alone on your typical
   hands, and jokers that act on different hands may not stack: on S1XKN84L a1-r1's empty board
   (`whatif`, 2000 rounds, the share of the next ante's boss's target reached, 30% with none; a
   round stops at its target, so a strong board's share is cut short) Sly Joker alone ×1.5 and
   Jolly Joker alone ×2.9, both on a Pair, reach ×4.13 together (multiplied 4.35, added 3.4);
   Sly Joker and Crazy Joker (alone ×2.67), a Pair and a Straight, ×2.83 (multiplied 4.0, added
   3.17), barely above the better one alone; but two Jolly Jokers, both +Mult on a Pair, reach
   ×3.97 where adding within Mult says 4.8. One board, one pair a case, on a share cut at the
   target. (2) The version tried multiplies every joker with no scoring step of its own (Four
   Fingers, Mime, Hack, Dusk, Pareidolia: retriggers and rule changes). Queued: "The money's finds
   combined on the hands they act on" (the patch, the engine's parts included, in the fixtures
   repo: `tests/fixtures/private/patches/gap17-finds-by-parts-57af726.diff`). No pick was judged: a reading that moves
   away from the money played on in most shops wasn't run through the 144. The versions were compared in an earlier setup (the better of the judge's two
   policies with this shop's rerolls taken first, the advice's leaving made to take them too by
   a switch since removed): the pool screen has no winner's curse on average (2026-10-25: the 12
   jokers screening best simulated again on 400 fresh rounds gained as much; only the Ante 1
   empty boards leaned high), so the old finds' lean was how money was spent. On the 22 of them
   without Chaos the Clown (the judge played it only later): the old sum this boss 0.033 high
   (mean absolute error 0.043), the next ante's boss 0.071 low (0.122: one joker counted where a
   player stacks several, a debt as $0, income spent before it's earned); the walk with gains
   multiplied and no swaps 0.024 high (0.035), 0.025 low (0.090); with swaps, multiplied 0.027
   high (0.036), 0.028 high (0.046), and as kept, added, 0.023 high (0.034), 0.026 low (0.051).
   Multiplied, swaps stack small finds on a hopeless board into a near-sure pass (I6XKKH65
   a4-r7, 7 of 7 slots, The Plant at 0.007: leaving 0.71 and above Mime, which the judge puts
   +0.39 above leaving at this boss), so the gains add, as most jokers' Chips and Mult do;
   without swaps a full board took one find at a time (RB51DNGQ a3-r6: the next ante's boss 0.27
   against 0.91 played on; with swaps 0.94).
   How the picks were judged (to redo it): the 144 shops are
   `tests/fixtures/private/shop_judge_states.txt`; each version's top option per shop from
   `balatro-advisor --json analyze --file <state>` (`options[0].label`); each moved pick turned
   into a judge option (a shop joker `joker:<key>[:<edition>]`, a sale `sell:<key>`, `reroll`, a
   Buffoon pack `pack:<2 or 4>:<price>[:2]`, a Celestial pack `celestial:<3 or 5>:<price>`, a
   planet `planet:<hand>:<price>`, since 2026-11-20 a tarot or spectral `tarot:<key>:<price>`, an
   Arcana or Spectral pack `arcana:` / `spectral:<cards>:<price>:<picks>`, Seed Money or Money
   Tree `voucher:<key>:<price>`; leaving is the zero every option is played against) and
   played by `shop_playon` (`BAV_PLAYON`), the mean of its two policies' "both bosses" lines; a
   move better or worse where the difference is over two standard errors. Since 2026-11-25 two
   commands do this for any change. The picks: `BAV_SHOP_PICKS=<dir> cargo test --release --test
   shop_picks -- --ignored shop_picks --nocapture` on each side (the base's in a `git worktree`
   with `tests/shop_picks.rs` and `tests/common/{stamp,source_hash}.rs` copied in; about 30
   minutes a side on the WSL laptop; `BAV_SHOP_STATES` for another list, `BAV_ONLY` to filter)
   writes each shop's top 3 options with the judge option read from the option's own fields and
   its shop's cards, never its label (a Standard pack, a card or joker from an open pack and
   vouchers but Seed Money, Money Tree and, since 2026-12-10, the six that change a round
   (shop_picks' `judged_voucher`) are written `-` with why). The judge:
   `BAV_SHOP_PICKS_BEFORE=<dir> BAV_SHOP_PICKS_AFTER=<dir> cargo test --release --test
   shop_playon -- --ignored shop_judge --nocapture` plays every moved top pick, old and new,
   against leaving, and judges the new less the old trial by trial on the same shops and
   rounds, averaged over the two policies (paired errors); what it played is cached
   (`shop_judge_cache.tsv` in the live page's folder, by code, state file, option, trials and
   rounds). An option plays in 15 s to 3.5 min at 12 trials (`BAV_PLAYON_TRIALS`). Rerun on
   51dbc73 and ff02159 (2026-11-25): 45 top picks moved, as gap 17 counted (it kept only the
   count; by kind 29 the judge of then could play and 16 tarot-related, against its 28 and 17,
   so at least one moved pick differs; why, not found), all playable by today's judge. The
   tool reproduces the 17's verdicts on their own code: today's judge files in a worktree of
   bd53fb5, P4NKP4S7 a4-r10's Spectral Pack over a reroll −0.116 ± 0.057, WORSE (−0.12 ± 0.06
   below), a reroll → Judgement (8I93CDBG a4-r8) +0.076 ± 0.044 (+0.08 ± 0.05). On today's code
   (dd89b45) they read −0.127 ± 0.066 (within) and +0.024 ± 0.023, the library's tarot values
   and pools having moved since; and Chaos the Clown (Foil) → a Buffoon Pack (8I93CDBG a1-r1,
   one of the 28, within below on the judge before the sorted deck) reads −0.136 ± 0.038,
   WORSE, while today's advice still ranks the Buffoon Pack first there. All 45 weren't judged
   again (about 4-5 hours at 12 trials): on today's library that judges gap 17's picks anew,
   not redoes them. Top picks on the 144
   shops against the commit before (51dbc73, the judge playing each option against leaving on
   the two bosses' joint chance, the mean of its two policies; the judge now also plays planets,
   Celestial packs, a sale, a Mega Buffoon's two picks and Chaos the Clown's free reroll): 45
   moved, 28 judged: 1 clearly better (a reroll → a Celestial Pack, +0.05 ± 0.02), none clearly
   worse, 27 within two standard errors, summing +0.11 (17 up, 11 down; the largest down within
   their noise: Chaos the Clown (Foil) → a Buffoon Pack −0.10 ± 0.08, a reroll → a Jumbo
   Celestial Pack −0.09 ± 0.11; Mime stays the pick above); 17 couldn't be judged then, most a
   reroll → an Arcana or Spectral pack, the rest tarots, Seed Money and planets over an Arcana
   Pack. Since 2026-11-20 the judge plays them: a tarot or spectral used at once as the advice
   values it (`TarotValue`: its deck or decks, hand size, `money_gain`; the game-effect ones from
   card.lua), an Arcana or Spectral pack's cards drawn from the game's pool and its pick the one
   the advice values most by Ante 8 (none above ×1.00: the skip; the advice's own skip is
   `SkipPack`'s worth, above 1 with Red Card, and it counts no Mega pack's second pick, which the
   judge plays), Seed Money's interest cap. A deck change checked against `whatif` with the cards
   changed (1RVL49LQ a4-r8, The Chariot's Steel 6♠: The Head 0.988 and the next ante's boss
   0.028 on the judge's deck, 0.993 and 0.015 in `whatif`, within its noise). All 17 judged (12
   trials a policy, not the 24 above: 2 h 13 min, and 1 h for 3 packs rerun once a second deck
   change was left unused instead of failing the option), against the same commit: none clearly
   better, 1 worse, 16 within two standard errors (each option's error the mean of its two
   policies', which share their draws), summing +0.02 (9 up, 7 down, 1 even; the largest up a
   reroll → an Arcana Pack +0.08 ± 0.12 and → Judgement +0.08 ± 0.05). Inconclusive about the
   tarot valuation: the errors are 0.01-0.13 a move, and the judge stops at the next ante's boss
   while the advice values a deck change, a pack's pick and Seed Money by Ante 8. The worse, at
   $104 (P4NKP4S7 a4-r10, a $4 Spectral Pack −0.12 ± 0.06 against a reroll, 2.05 errors), is
   mostly the judge's frame: every option but the money's is played as itself and then leaving
   the shop (a reroll as one reroll and one buy), so the pack's branch never rerolls there, as
   a player with $104 does after opening it; whether the pack is valued too high against the
   reroll the judge can't say. 12 of the 17 moves are a reroll against a pack or a tarot, which
   that frame leans on wherever the money buys both. Since 2026-11-19 every branch's rounds are
   dealt from the advice's sorted deck in one fixed order (before, the save's draw pile, so a
   deck change wasn't paired between branches): the 28 verdicts above came from the judge before
   that, the 17 from the judge after it. Since 2026-12-03 each boss is read on the rounds before
   it played one after another on the boards the branch held (gap 28: a grower bought early
   meets the boss grown, a fader used up), `BAV_PLAYON_ALONE=1` the reading before; on boards
   no round changes the two agree within noise (gap 28), and an option costs no more time to
   play (the policy's picks are most of it: 20 s to 15 min an option at 12 trials in the cloud).
   Since 2026-12-04 (the card "The shop judge plays a pair of jokers, and an option with the
   rest of its shop") an option can be a sequence of moves in this shop, `a+b+c` (`sell:j_joker+
   sell:j_chaos+joker:j_hanging_chad+joker:j_photograph`: each step paid from what the steps
   before left, a joker the shop's card still on screen (gone once bought; not there, an error), a sale the save's sell
   value, an eternal or missing one an error, cached as its own option), and every option's
   branch then shops the rest of this shop by its policy: the jokers still on screen at their
   prices, the rerolls from the price the option left (a reroll option's unbought cards stay on
   screen; free rerolls follow the Chaos the Clowns held, a sale taking one away, card.lua
   `Card:remove_from_deck` as remembered, not read in the cloud: the queue card "The shop judge's
   new play checked with the game" reads them). Leaving
   still walks out, as the advice's "leave" means, so an option is judged as "it first, then
   what a player does with the rest of the shop" against walking out. Checked at 12 trials
   (0ddca1e's library, the cloud: 39 min, the judge before 42 min): P4NKP4S7 a4-r10's
   $4 Spectral Pack against a reroll, −0.098 ± 0.074 on the judge before (within; −0.116 ±
   0.057 on bd53fb5's), +0.106 ± 0.091 now (within): on the same pack draws the rest of the
   shop lifts the pack +0.014 → +0.108 over leaving, while the reroll, now drawn on the shop's
   own stream, moved +0.113 → +0.002 within its noise, so the frame explains about half the
   swing, within either way; with the chained bosses' rounds arranged (2026-12-05, gap 26; the
   leaving base's boss 0.797 → 0.915; 12 trials as above) the pack's lead +0.014 (pack +0.065 ± 0.018, reroll +0.051 ± 0.026 over
   leaving), within; I6XKKH65 a2-r3's pair (Joker and Chaos the Clown sold, Hanging
   Chad and Photograph bought, gap 23) −0.068 ± 0.028 below the Mega Buffoon Pack the advice
   ranks first, WORSE (+0.102 ± 0.054 and +0.170 ± 0.061 over leaving), mostly by the "cap"
   policy (−0.084 ± 0.030; "spend" −0.051 ± 0.040, within); not yet a reliable reading (the
   pair sells Chaos the Clown, whose rule above is unread, and the cap lead is untraced: the
   same queue card). Why not traced: in a
   `BAV_PLAYON_LEGS` run of 3 trials 2 "spend" ones end holding both after the pack (its picks'
   sales paying for the pair still on screen, or a later shop drawing them again: not told
   apart), no "cap" one. The judge before read the sequence as a sale of a joker it couldn't
   find, nothing sold: as leaving. The frame leans one way where a moved pick is leaving: the
   option also gets what the policy does with the rest of the shop after it (its jokers on
   screen, up to 3 paid rerolls) where the advice, ranking again, might say leave; within the
   judge's horizon that favours spending. Verdicts before 2026-12-04 were read with every option
   walking out after itself and aren't comparable with later ones.
   Tried on the same shops and not kept: the walk alone with finds added to each option's own
   chance (13 judged, −0.18: a pack's or reroll's own next-ante chance wasn't counted); the walk
   with the earlier fix but not the option's board (23 judged, −0.17); the option's board with a
   last-slot buy only replaceable itself and a sale freeing a slot, but no swaps of your jokers
   (35 judged, +0.07 but −0.64 over 17 against the version before it: sales picked over buys,
   e.g. selling Ice Cream over a $1 Smiley Face (Holo), −0.04 ± 0.02); swaps with the gains
   multiplied (29 judged, +0.10; Mime dropped below leaving, above); and the review's accounting
   on top of the kept version (every joker's share in your board's units, the option's board
   added to rather than multiplying the finds', a pool joker simulated in place of one of yours
   given that one's share back, so the walk doesn't take a joker away twice on a full board;
   leaving's next-ante chance your board's own; a find swapped out sold; skip-or-play and
   `Ahead` given your jokers to swap): the finds measured the same (the next ante's boss 0.024
   low, 0.050), but 29 judged picks −0.09 against the commit before and −0.12 over the 4 that
   differ from the kept version (Hanging Chad → leaving −0.14 ± 0.07), and Mime → selling
   Fortune Teller; right in principle, it moves picks the wrong way, likely because the double
   count on a full board offsets finds that read high there (measured 2026-12-05 and not found:
   below, "Done 2026-12-05"). The version before the review's
   fixes (the option's board, a buy on the last slot given a free sixth slot, a money tarot's
   money counted twice) judged +0.84 over 27; against it the kept version moves 14 judged picks
   −0.54, most by the long run deciding once survival saturates (RB51DNGQ a3-r6: every option's
   next-ante survival 0.95-0.96, so Green Joker's long run ×1.65 beats The Tribe's ×0.97, which
   the judge's two bosses put +0.07 ± 0.05 ahead) or within their noise (8I93CDBG a3-r6 with
   Chaos the Clown, Wrathful Joker → reroll, −0.16 ± 0.11: the lean below).
   Done 2026-12-05 (the queue's "The full-board double count in the money's walk (gap 17 (b))"):
   on a full row a pool joker is simulated in place of one of your jokers (`evaluate_candidate`,
   `Candidate::sell_index`), so what the walk reads for it is net of that joker, and the walk
   then takes a joker of yours off again where it puts it. Each walk that starts with your jokers
   to swap (this ante's boss and the next ante's survival, next-ante strength) now gives each pool
   joker back the joker its simulation replaced (`Start::replaced`, `replaced_ratios`), as that
   joker's share of your board's scores in both kinds of walk (`Kept::given_back`, `owned_share`:
   1 − 1/x, x its multiplier over your board without it), so a find reads its own gain whether
   the walk takes that joker off again or starts without it (an option that sold it or bought in
   its place, a free slot). Next-ante strength took a joker of yours off as x − 1 (the
   queue's gap 17 card's (f): (1 − m)²/m more than its share, m = 1/x), its share since
   2026-12-06 (below, "Done 2026-12-06"); a first version gave back
   in that unit, so a find over a joker the walk didn't take off again read that much high (the
   review: a gain of up to 999 at the clamp on a row with one swappable carry). The 2026-10-27 reading
   that finds read high on full rows, which the double count offset, was never measured there
   (1 of `money_finds`' 25 shops is a full row); measured on 12 of the owner's full-row shops (2
   a run at most, $8 or more, Antes 2-6, at least one boss off 0 and 1; `money_finds` with
   `BAV_FINDS_QUICK`, 12 trials, each boss read alone, `BAV_PLAYON_ALONE=1`, as the 25 were; on
   the first version, the same for the chances these read):
   leaving's lift from the money less "spend8" played on, this boss −0.016 (mean absolute error
   0.082), the next ante's boss +0.035 (0.101) before, −0.013 (0.081) and +0.044 (0.096) after:
   about the 25's lean (0.028 high at the next boss, the register's 2026-11-30 row, on older code
   and judge, not measured again), so no full-row lean of its own found at this power (12 shops,
   a standard error about 0.03: a lean under about 0.06 can't be seen); and the double count was
   small there, as the joker a find replaces on the owner's full rows mostly adds little (Mail-In
   Rebate, Invisible Joker, Chaos the Clown): leaving's lift moved at most +0.06 (MXW8ATQD a4-r8's
   next boss), within 0.03 on the other 11. Read chained (the judge's default since 2026-12-03),
   a grower's board parts from the advice for gap 28's reason, not this one: 2BTAA2XK a3-r5's
   Green Joker board +0.004 played on against the walk's +0.567 (+0.562 ± 0.011 alone). Moved:
   21 of the 60 fixtures' numbers (every one a full row), one top pick (`shop_money_tree_rich`,
   99XSP7C7 a6-r12 at $91: Money Tree → Arcana Pack, both above leaving as the fixture asks; its
   save isn't in the history kept, so not judged: at that money a walk buys many finds, each now
   given its share back; why the pack's next-boss survival rose more than leaving's, 0.251 →
   0.403 against 0.242 → 0.309, not traced: its walk starting from its own scores, the `from ×`
   above, is the likely part);
   on 67 full-row states (the owner's 60 full-row shops and 7 full-row open packs, base 81242c3)
   4 top picks moved, judged by the shop judge (12 trials a policy, bosses chained): A7LD1T91
   a4-r8 Arcana Pack → leaving −0.066 ± 0.080, B43IFPN9 a4-r8 Jumbo Arcana Pack → reroll +0.006
   ± 0.063, BLZMQ7NJ a5-r12 The Magician → Celestial Pack +0.046 ± 0.025, all within two
   standard errors (sum −0.014), M9T2ND47 a6-r13 Grabber → Saturn not judged (a voucher the judge
   doesn't play). Snapshot falls explained: shop_negative_rental_joker_big_blind's next-boss
   survival down by up to 0.13 (leaving −0.09, the sales that start weaker less), every find simulated in place of Drunkard, which reads
   ×0.88-0.93 there (the board does better without it beside Mystic Summit), so removing it was
   a gain counted twice. Not explained then: the next-boss survival of options that leave a slot
   free (shop_bones_save_counted's sales of Card Sharp 0.375 → 0.319 and Gros Michel 0.377 → 0.329
   and its Credit Card 0.352 → 0.298, shop_keep_unfaded_ramen's sale of Wily Joker 0.091 → 0.050,
   shop_money_tree_rich's options that leave Erosion's slot empty), whose finds read higher but
   whose walks with rerolls read lower (the queue's gap 17 card's (k): raised part of the way back
   2026-12-06, not traced, below); the next-ante strength
   falls (shop_bones_save_counted's Photograph (Holo) −0.075) are read against leaving's walk
   (`own × finds / keep`), so they can be leaving's walk rising, not the option falling. The 67
   states (the fixtures repo's `patches/gap17b-full-row-states-2026-12-05.txt`): the 144 judge
   shops' full rows (20), the owner's full-row shops at Antes 2-6 with $8 or more, at most 2 a
   run (one save a shop, the cloud's copy of the history as of 2026-12-04; 40 more), and 7
   full-row Buffoon and Spectral packs. Blind
   selects weren't reached then (their walks started from your board with none of your jokers to
   swap; since 2026-12-10 they start from the board each side leaves, below).
   Done 2026-12-06 (53ad918's outside review): next-ante strength takes a joker of yours off as
   its share, 1 − 1/x (`Kept::owned`: the queue's gap 17 card's (f)), the unit a find's gain and
   its give-back are in, so taking one off and giving it back cancel (a bought joker that lowers
   the board, Photograph filling Joker Stencil's slot on `shop_blueprint_sold_unarranged` at
   ×0.43, now reads its sale back to your board exactly); a joker the walk found and replaces
   sells (card.lua `Card:sell_card`: its sale back in the money); `per_dollar` reads each shop
   joker where the first buy would put it ((j)). The falls above, before 53ad918 → on it → now:
   Card Sharp's sale 0.375 → 0.319 → 0.341, Gros Michel's 0.377 → 0.329 → 0.353, Credit Card
   0.352 → 0.298 → 0.322, Wily Joker's sale 0.091 → 0.050 → 0.056, Erosion's 0.239 → 0.219 →
   0.231, Arrowhead's 0.239 → 0.215 → 0.229 (Wily Joker's back the least): the refund brings back part of a fall the give-back
   can't reach (their slot is free), and why they fell (k) is not traced (the queue's card).
   Against leaving, which the ranking reads, they stay lower (Card Sharp's −0.057 → −0.137 →
   −0.121, Erosion's −0.003 → −0.090 → −0.079), mostly as leaving rose on 53ad918 (0.432 →
   0.457, 0.242 → 0.309: a full row's finds counted once).
   Tried and not kept: the other bars tried again under the reroll caps chosen (the fixtures
   repo's `patches/gap17b-rebars-2026-12-06.patch`), which raised those options above where
   they were before 53ad918 (Card Sharp's 0.387; against leaving −0.085, Erosion's −0.069), so
   the policy's budget (the bar chosen before the caps) is the likely rest of (k), and lifted
   leaving where money buys most (BLZMQ7NJ a3-r7 at $15: 0.443 → 0.495, the pack's 0.481 →
   0.478); whether that widens the walk's high lean on money at the next boss (`money_finds`:
   +0.028 on the 25 shops, the register's 2026-11-30 row; +0.044 on 12 full rows, 2026-12-05)
   is not measured (`money_finds` can't settle it: the lift shows on one of its 25 shops, within
   the judge's noise there, and on 12 full rows a lean under about 0.06 can't be seen); on the 144 judge shops it moved 8 picks (−0.054, better only P4NKP4S7 a3-r7's +0.048) where
   this version moves 5, all among those 144 (+0.055: better P4NKP4S7 a2-r4's +0.161, a pick
   the bars tried again didn't move), their one WORSE pick the same (below). On the 61 fixtures 55 moved, no top pick (next-boss survival +0.007 for leaving on
   average, +0.006 the rest); `drunkard_obelisk_sell_screen`'s playing side rose (this-ante survival 0.856 → 0.892,
   skipping's the same to 4 places), its verdict skip → close on the base before gap 21's
   Double Tag copies (06866f4), skip on this one (the copied pack: skipping 0.778 against 0.635;
   the refund pays only where a find replaces one bought before, from a later shop or after a
   reroll, and skipping walks one shop before the boss, playing two; so blind selects are
   reached: on 75 of the owner's 225 blind selects with a valued tag (the sample gap 39 used,
   drawn again; on 8e3fd68), no verdict moved, against the owner's choice 15 → 15; 15 moved a
   side by more than 0.01, most both sides up, the most 8I93CDBG a3-r6's skip (its $24 and
   copies: next-boss survival 0.582 → 0.656, the walk with money replacing more finds)); `ride_the_bus_queens_dig`'s Best play moved (gap
   15: pending again): Best play's full pass in a blind is reached through `Ahead`, which no
   history check sees (the quick pass's pool is empty, so its `Ahead` walks no money). On 191 shops (the 144 judge
   shops and the 47 other full rows above) 5 top picks moved, judged 1 better (P4NKP4S7 a2-r4,
   Celestial Pack → leaving +0.161 ± 0.036), 1 worse (BLZMQ7NJ a3-r7 at $15, Arcana Pack →
   leaving −0.090 ± 0.038: the pack's lead over keeping your money 0.059 → 0.051, under the
   noise stage's margin of 0.053 (twice its error down), the refund lifting leaving's walk and (f) the pack's next-ante strength
   1.024 → 1.020; the walk's money lean above), 3 within, summing +0.055. On 24 open packs on
   boards with room (9 Tarot, 8 Buffoon, 5 Planet, 2 Spectral, the fixtures repo's
   `patches/gap17b-open-packs-with-room-2026-12-06.txt`) 1 pick moved, within (A7LD1T91 a5-r13,
   Uranus → Earth, +0.003 ± 0.003).
   Left: what the money's walk leaves more or less than your board's, and the spare money one-off money moves on it, buy or cost main-hand planets only, not the events a growing joker takes (Red Card's pack skips: `fill_split`; one-off money above the line still takes them back; since 2026-11-18, gap 16); the walk's own finds carry no stickers, though from stake 8 (Gold Stake) 30% of the
   shop's and packs' jokers are rentals (common_events.lua `create_card`,
   `enable_rentals_in_shop`): such a find costs $1 and $3 a round there, the walk counts its price
   and no rent (2026-10-30). The option's own
   board multiplies the finds' gains (`Kept::together`'s `from ×`: a find's share of your board's
   scores counted as a share of the option's), a unit error the review's accounting fixes (above,
   not kept); the other it named, a full row's find already net of the joker its simulation
   replaced (`evaluate_candidate`) while the walk took one of yours away again, is fixed since
   2026-12-05 (`Kept::given_back`: above, "Done 2026-12-05"); leaving's next-ante chance (and a
   pack's, a planet's) starts from your board's read off its scores, which at a chance of none
   or a sure pass is up to half a round off its simulated one (its own simulated chance is the
   general fix, in the review's accounting above); the gains added follow the game's arithmetic for +Chips and
   +Mult jokers within their term, not for ×Mult ones or Chips against Mult on the same hands;
   on the one board tried (a share cut at the target) they read Chips against Mult on a Pair low
   (3.4 against 4.13), two +Mult on a Pair high (4.8 against 3.97) and jokers acting on different
   hands high (3.17 against 2.83); combined as the game does without knowing
   which hands each acts on, the finds read further high (2026-11-29, above; queued); a narrow-spread board needing
   every score ×2 or more still leans high (8I93CDBG a3-r6: +0.72 against +0.24 played on, by a
   judge then without Chaos the Clown); the judge plays an option and then leaves the shop, so
   with much money a cheap pack or tarot loses to a reroll a player would also take (above), it
   stops at the next ante's boss, short of most of a deck change's or Seed Money's worth, and it
   doesn't count a tarot held for a better moment or a second deck change on one that destroyed
   or added cards (left unused): queued, "What's left of gap 17"; the walk's own chances still read the screen
   (60 rounds, the next ante's boss on 20); a sale's or a buy's score ratio carries the
   contribution pass's noise (a test near-tie moved within the tie margin: gap 7); a round's
   money is that of the board the option leaves (since 2026-11-30; before, your board's for every
   option, so a money joker sold kept paying in the walk and one bought paid nothing there; never
   below $0 a round, as the game pays none: your board's mean and a joker's difference are each
   taken on the rounds they win, so a scoring joker sold (the board then wins with fewer hands left) can take more
   than the board earns: Ramen's $1.57 against $0.82 on `shop_keep_unfaded_ramen`; checked
   2026-11-30 against 3730971 (the picks on the code that measures a swap as one difference): on the 144 judge shops 7 top picks moved, the shop judge finding 1
   better (Faceless Joker, +0.219 ± 0.046), none worse, 6 within two standard errors; on the 40
   of the owner's saved shops with a full row holding a money joker, 4 moved: 1 better (G1SF8AK5
   a3-r7, leaving over selling Pareidolia, +0.091 ± 0.021), 2 within, 1 worse (F67C37FV a6-r13,
   leaving over Walkie Talkie (Foil) in place of Hit the Road, −0.082 ± 0.016: that board makes
   $0.54 a round less on this ante's plain blinds, which takes Walkie Talkie's lead over leaving
   from 0.051 to 0.044 against the 0.045 a finding needs, where the judge puts it at 0.082: the
   change tipped it, the advice having read Walkie Talkie's lead low before it, one shop); on the
   card's own shop (F67C37FV a3-r6 at $60, fixture `shop_mail_in_sold_rich`) selling Mail-In
   Rebate no longer beats leaving: it is below leaving, in its tie (by value still 0.290 against
   leaving's 0.278, and reroll's 0.282 below it, the fixture's pending gap 36); on
   the 117 open packs in the owner's history (102 Buffoon, 15 Spectral holding Ankh or Hex), 5
   top picks moved, none judged (the shop judge can't play a pick from an open pack): Business
   Card over Square Joker (A2LFYPWG a1-r1, its money now counted, against skipping 0.021 →
   0.178); Seeing Double over Credit Card (35K1TYBU a1-r1, a rental paying no money itself: the
   hands its stronger board leaves pay, the next ante's boss 0.61 → 0.70); Golden Joker over a
   Jumbo Celestial Pack the $1 doesn't buy (N2ELPHBR a1-r1, the best pick there before too, only
   its margin over skipping up, 0.073 → 0.347); and 2 inside a tie, the new top gaining more
   than the old (Half Joker and Blackboard, GA74B7U3 a1-r1; Crafty Joker +0.106 and Green Joker
   +0.024, Z1I5TR1A a1-r1, both rentals on an empty board at $3, the cause not isolated). Since
   2026-12-01 the offer is measured as the shop's or the pack's card, To the Moon as a change to
   the interest rate and a voucher's hands, discards or hand size count: on the 303 owner shops
   that reach (To the Moon owned or on offer, To Do List on offer, a voucher changing a round, an
   editioned joker on offer) and the 3 open packs whose save changes what the engine reads of a
   joker (To Do List's hand, Loyalty Card's count), 3 top picks moved: F67C37FV a6-r13 back to
   Walkie Talkie (Foil) in place of Hit the Road, its +50 Chips now on the board it leaves,
   judged better (+0.082 ± 0.016, the worse pick above undone); FIPKWV7K a1-r2 Delayed
   Gratification (Holo) over Popcorn (Holo), inside the tie on both versions, judged worse by
   0.004 ± 0.001 (each about +0.155 over leaving); M9T2ND47 a6-r13 Grabber over a reroll, the
   three first inside the tie on a board at 18% to survive, not judged (the judge plays no
   Grabber). Since 2026-12-03 the long run pays To the Moon as the shop's walk does, a rate on
   the money its walk holds (`Projected::rate`: one bought puts it on, yours sold or replaced
   lets it go), the interest it adds past the line counted as spare money that buys main-hand levels
   (not Constellation's planets), less the part `past_of` counts past the cap at your money now
   (with your own To the Moons' interest, `past_money`), which goes to `Spending`; and no longer again
   as flat income at your money now; no saved state, the owner's or the bot's, owns one, so
   its effect on a board that owns one is unmeasured (tests build one); one on offer moves no
   top pick in the shop check (Done 2026-12-03). Not modelled yet, on a board that owns one:
   the money past the cap counts its interest (`past_money`) while the levels and their room read
   the jokers' money without it (`top_level`, `base_walk`'s room, the event split's spare and
   `levels_cap`, the walk's planets), so money an option adds or takes there (a money joker, rent,
   a sale, a price) can count both as levels and past the cap; and the rate's money past the line
   buys levels only, never events (a joker's money every ante splits between them). One measure of
   money every ante with the interest in it, read by all of them, fixes both (queued in "What's
   left of gap 17"). But a
   Buffoon pack's unseen pick, a joker Judgement, Wraith or The Soul creates and the walk's own finds pay nothing (a
   money joker bought now pays in the walk, the same one found a shop later doesn't; queued with
   the rest of this list as "What's left of gap 17" (c)), Rocket's rise (counted on neither side: your board's round money,
   `round_money_now`, leaves it out too), To Do List's hand held for every round ahead (the game
   draws another at each round's end), a perishable joker's money counts
   past its last round (`money_mask` reads the board as it is), a joker of yours the walk sells
   for a find stops paying what it adds on your board as it is (`Owned::money`), the one the
   option bought what it adds on your board without the one it replaced (`AddedJoker::money`),
   each past the draws' threshold on its own, not the
   board the walk then holds against yours (a copy of a money joker counts twice there: on
   "sell Mail-In Rebate" with Blueprint copying it, Blueprint's money goes with Mail-In's and
   again when the walk sells Blueprint, its scores then none; same card), Ankh's
   and Hex's row is each joker's money summed one by one at its chance of going, Ankh's copy's at
   the picks' mean (a heuristic, as its rent), and the walk picks the joker of yours a find replaces by its scores alone, not its money
   (F67C37FV a3-r6: Mail-In Rebate's $2.60 a round, its scores a shade under none, goes before
   Invisible Joker's none), at this
   ante's plain blinds' rate for every round ahead (a boss's rule, The Needle's one hand, not
   counted), with Egg's sell value spent as money before Egg is sold; the part of it paid while
   the round is played (scoring, discards, Gold cards held at its end: state_events.lua
   `end_round`) comes after the interest is read, though the game's cash-out reads the money with
   it (`evaluate_round`): on 349 of the owner's rounds with a hand-select save before the
   round's first hand and its round-end save (2026-12-05, at 81242c3; Burglar's and The
   Needle's rounds left out), the round money netted before the cash-out was nonzero in 53, and
   taking it out of that cash-out's interest changes 28 of them, $30 in all (24 by $1), $0.09 a
   round: a sensitivity on the owner's play, not a bound (a choice that earns more, or money held
   on, moves more); parked (the queue's "What's left of gap 17", (h)); the judge (`shop_playon`) pays each
   round what it pays on the board the judge holds then and charges each rental's rent as the
   walk does (both since 2026-11-28; `money_finds` reads the walk 0.033 high at the next ante's
   boss, the register, the lean on the 12 shops holding a rental, 14 rentals in all: the money's
   walk on a board with rentals, queued). Not yet told apart: the walk's finds earning no round
   money where the judge's bought jokers earn theirs; a swap's sale money comes after the find is
   paid for, not before; a joker of yours is sold only to put a find in its slot, never to stop
   its rent, so leaving's walk on a board renting more than it earns keeps paying it (fixture
   `shop_third_rental_into_debt`'s leaving above Mad Joker waits on it; gap 16 says how);
   By Ante 8 values money as the finds it buys first (the slots to fill and the finds put in
   place of jokers let go) and then main-hand levels (`walk`, gap 16), while survival
   values it as jokers found (two models of what money buys, multiplied in the ranking). Since
   2026-12-10 every walk of what money buys starts from the board the choice leaves with your
   jokers a find may take the place of, through one constructor (`BoardChange::start`), each
   joker read in its walk's unit: `Ahead` and the boss reroll's next ante by their chances
   (`owned_chances`, as the shop ranking's leaving); skip-or-play's play side from your board,
   its skip side from the board the skip leaves (a Rare, Uncommon or Buffoon Tag's joker on it,
   `BoardChange::buffoon_pick`, at the tag's raised chance where it's above playing's); the money
   tarots' and a held money card's reach walks as a share of your board's reach (`Yours::reach`),
   the money tarots' win chance by the shop ranking's own walk of the same money (`Kept::Chances`
   on your board's scores in its round, your jokers at their chance-ratios there, `Yours::chance`,
   held to a sure win as `survival_with` is; it summed each find's gain, `Kept::Weighted`, which
   with swaps read past a sure win); `Spending` from the row each option leaves, your jokers in
   By Ante 8's unit (where the long run sees the row full, and since 2026-12-12 on a row full now
   with jokers that run out before Ante 8, their slots read free from the walk's first shop
   (heuristic; on a row with a free slot those slots aren't read free, the queue's (ac): 32
   shops); each a copy of it bought in its own place over your board with it sold for a
   typical find, `LongRun::swap_ratios` (grown as `l0` grows yours, since 2026-12-13; kept whatever the
   long run does with yours: a workaround for `l0` with a baseline of its own, the queue's "Your board's
   baseline on a full row"), where until 2026-12-12 it was `l0` over that, `l0`
   holding the benchmark stand-in past the slots on a full row (the first review's finding:
   ×1.25 or so on each of yours, an even swap read below 1); each pool joker
   read over your board, `value::over_yours`; a joker an option puts on in their unit, its By
   Ante 8 as the long run reads it, and in a free slot its By Ante 8 over your board, a find
   in no one's place: heuristic; until 2026-12-12 the joker put on read its By Ante 8 ×that of
   the one it takes off, below), what money past the cap buys on that row read against none
   past it there (`Spending::option_factor`), so a sale's free slot, which its long run counts,
   isn't counted again. A Buffoon pack's pick and a tag's joker hold their own rent on the board
   they leave (`BoardChange::buffoon_pick`, as `BoardChange::joker`'s), so a walk that sells
   them stops it. Skip-or-play's money past the cap is read on your row on both sides
   (`gain_long`: the skip side's tag joker not on it, the queue's "What's left of gap 17", (s)). The full row's phantom
   slot is gone wherever a joker of yours can be sold; a row with none (all Eternal) read one
   until 2026-12-12 (`open_slots`' `.max(1)`, below). One estimate of what money buys, rule 1's bend closed
   (since 2026-12-12 also on `LongRun::past_cap`'s own `Spending` curve, which until then walked
   your row with none of yours and, on a full row, the slot it doesn't have: `MoneyCurve` carries
   them, the queue's "What's left of gap 17", (l)). Measured (2026-12-10, cloud session, against c357577): the snapshot (64 fixtures):
   no fixture's pick, two skip verdicts (`shop_gros_michel_for_mail_in`'s Big Blind play →
   close, `shop_keep_unfaded_ramen`'s Small close → play: rows where money and shops now buy
   swaps the one phantom slot capped) and the money tarots' values (their order as before);
   the shop check (167 of the owner's shops the change reaches: full rows, money cards, Arcana
   packs, rich rows), 3 top picks moved, all inside the tie band (P4NKP4S7 a3-r6 Blue Joker →
   Arcana Pack and B43IFPN9 a4-r8 reroll → Jumbo Arcana Pack, through the packs' money tarots;
   545MMUWQ a8-r21 The Hermit → leaving, money past the cap on a full row now swapping one of
   yours where it filled the phantom slot free, ×1.09 → ×1.05), judged 3 within two standard
   errors, summing −0.017 (1 up, 2 down; leaving at Ante 8 −0.013 ± 0.010, past the win ante's
   boss the judge doesn't play); on 54 more, every saved shop with money past the cap and one free
   slot (the base against the final code), 1 top pick moved, N2ELPHBR a2-r6 Blue Joker → sell
   Delayed Gratification (the sale's two free slots read higher past the cap, a joker bought
   into the last one lower), judged within (+0.005 ± 0.003), and BAVANG15 a3-r6's sale of Zany
   Joker up the top three four times. A first after side moved a fourth, LVZ4W3KB a4-r9 leaving →
   Constellation (judged −0.021 ± 0.011): its row holds Sly Joker (perishable, 0 rounds left)
   and Mad Joker (4 left at Ante 4), which run out before Ante 8, so the long run didn't see the
   full row full (`LongRun::full` reads the jokers that last, `lasts`, never the let-go fates;
   written here until 2026-12-12 as "its long run let Odd Todd go", the cross-model review's
   M1) and `Spending` had none of your jokers to swap, and your row read the walk's
   one slot free (`open_slots`' `.max(1)`) where Constellation's row held Constellation in it;
   on a full row with none of yours every row now reads as yours (a row with a free slot keeps
   the joker an option puts on there to swap), and it didn't move (written here until
   2026-12-12 as "every row now reads as yours": the one phantom slot was read on yours and on
   Constellation's alike; since 2026-12-12 such a row swaps your jokers that last and reads the
   perishables' slots free). A third review also found the
   money tarots' win chance summing each find's gain (`Kept::Weighted`: 1.0001 on a sure board,
   The Hermit 0.046 → 0.150 on `shop_trouble_reroll_past_a_found_joker`'s weak board), now the
   shop ranking's walk: 0.060 there, but on other weak boards higher than the base's
   (`hopeless_glass_junk_play` 0.111 → 0.209, `big_blind_crafty_close_race` 0.181 → 0.271:
   the ranking's walk reads a find under three wins by its mean score, `Scores::ratio_for`,
   where the base's `measured_p` read it as none; not swaps: `hopeless_glass_junk_play` has two
   free slots, so its walk swaps none of yours before two finds), the same reading the Hermit
   gets as a shop option; a Buffoon pick's rent outliving its sale; Hex's kept joker and Ankh's
   kept one read at your whole row's strength in `Spending` (now Hex's at 1, as before; Ankh's
   at 1 over its copy, below 1: the queue's (x)); and the
   tag's joker on the skip side's next-ante strength walk taking a slot and charging rent with
   no strength (now off that walk, its strength not counted there). LK1JWUX3 a4-r8's close →
   play, traced: on the base the next ante's walk read the same (0.891) from a chance of 0.063
   as from 0.13 (the finds' chances carry it, with a free slot and none of yours to lose), so
   its slope below was 0 on both sides and the sides' rounds didn't pair; the new walk swaps
   your jokers, whose ratios move with the chance it starts from, so they pair (error 0.035 →
   0.004). Skip-or-play and the boss reroll on 93 of the owner's blind selects (57 skip, 38
   reroll verdicts; GA74B7U3 a8-r23 panics on both sides, the queue's Ante 8 card): 5 skip
   verdicts moved, no reroll: two Ante 1 Charm Tags close → play with no jokers (1RVL49LQ,
   W3VJ9L1D: the skip walk's finds now read at the tag's own chance, 0.98 → 0.94 through the
   boss, where they were read on your board's and added to the tag's), and rows where money
   now buys swaps of your jokers (a free slot filled first, ARQU9E56's 4 of 5 and LK1JWUX3's 7 of
   8): ARQU9E56 a4-r9 play → close (a hopeless board, the skip's $144), LK1JWUX3 a4-r8 close →
   play (its error 0.035 → 0.004: the next ante's slope below its chance was 0 on both sides on the old walk, so the sides' same rounds didn't pair: traced below), BAVANG15 a8-r14 skip → close
   (the skip's money past the cap at Ante 8, as 545MMUWQ's; the owner skipped); no judge of skip
   verdicts. A skip that leaves your board walks from it at every chance, as playing does (the
   shop ranking's `on_board`), so the two sides read one slope on one board. On 29 more of the
   owner's blind selects with a Rare, Uncommon or Buffoon Tag on offer and a free slot (one a
   run), the path the tag's joker takes: 10 verdicts moved, all toward playing (8 close → play
   at Ante 1, 7 Small Blinds and PSU5PB8E's Big, mostly with no jokers: the skip's chance through this ante's boss
   read without the old walk's double count, the finds' gains read on your board added to the
   tag's raised chance, ARDZK4QE's 0.949 → 0.847 against playing's 0.878, the skip having one
   shop fewer before the boss; the same 10 with the tag's joker off the next-ante strength walk,
   where it took a slot and charged rent with no strength), and the owner played in all 10 (and 40
   of the 45 blind selects with any tag: agreement, not evidence); on 53
   open Buffoon and Arcana packs (the final code against the base) no top three moved. The next-ante chances shown on 60 of the owner's blind selects before Ante 8 rose (mean
   0.67 → 0.70; the owner got through 0.80 of them; Brier score 0.162 → 0.150; on the code
   before the third review's fixes, which moved no blind-select verdict of the 45 with a tag
   they reach), most on rows
   where money now buys swaps (BAVANG15 a4-r7 0.16 → 0.43, through): a sensitivity on the owner's
   play, not a judge. BLZMQ7NJ a3-r7, the 2026-12-02 try's one WORSE pick,
   didn't move. The time (`tools/timing.py`, the cloud VM, load 1.1): hands in a blind −2%,
   shops +2% (on the final code, rebased on 0ab6419: hands +1%, shops −3%, load 8.6), six of the slowest blind selects −2% (their own list). An earlier try
   (d8ad2d3, reverted 2026-12-02; the fixtures repo's
   `patches/gap17-walk-with-your-jokers-d8ad2d3-2026-12-02.patch`) converted four callers and
   left skip-or-play and `Spending`, the two that move picks, waiting on the full row's double
   count (done 2026-12-05) and a walk per projected board; its tie-break among your jokers by
   money less rent wasn't kept. An
   option's change to the board has been its own since 2026-11-29 (`BoardChange`, set where the
   option is made: a joker bought and the one it replaces, a sale, a Buffoon pack's pick, a
   joker Judgement, Wraith or The Soul creates in a free slot, Antimatter's slot, and Ankh's and
   Hex's row: each of your jokers whose sale frees a slot ends as a free slot (destroyed) or the
   one kept (one to sell), exact in number; which is kept is random, so it's counted as one to
   sell where most it may be can be sold, at its expected sale and rent (Ankh's read with its
   copy beside it, the copy not counted), a heuristic, labelled; The Fool as the card it copies; a
   joker created sells for the mean of every joker of its rarity, not the pool's, and its rolled
   edition isn't counted). Not seen yet: what an Arcana or Spectral pack bought unopened does to
   the row (Judgement, Wraith, Ankh, Hex among its cards: the pack's board is yours; an open
   pack's pick is seen), a full row with none of yours a find may take the place of (all Eternal)
   read as one slot free (`money_walks`' `open_slots` is at least 1; since ff02159), so Antimatter
   adds no slot there, and Ectoplasm's
   Negative slot (its option is "not valued"); Ankh on a full row isn't valued, as the game
   refuses it (button_callbacks.lua `G.FUNCS.use_card`, `Card:check_use`); on the 35 of the owner's 2,027
   saved shops holding Judgement or The Fool (none holds a readable Wraith, The Soul, Ankh, Hex
   or Antimatter; 26 of the 35 are ones it leaves unchanged: Judgement on a full row, The Fool
   not copying it) and the 144 judge shops, no top three options moved (277ce8d against
   0a1b18b, the same code as 883e321); on the 72 of the owner's 347 saved open Arcana and
   Spectral packs holding Judgement, The Soul, Wraith, Ankh or Hex, 4 top picks moved (2026-11-29's
   Ankh/Hex fix against 883e321), each off Judgement whose joker fills a slot the walk no
   longer also counts free for its finds (to The Hermit, The Moon, Ice Cream in two states of one
   pack), and Ankh rose to third in 2 Spectral packs; a pack's pick the judge can't play, so
   unjudged; skip-or-play has
   no next-ante strength.
   Earlier (2026-10-24): no over-buying on the owner's Gold Stake runs that ran low (144 first
   shops of each round at Antes 1-5 of 15 runs: joker buys +0.18 of the bosses' joint chance
   against leaving, Buffoon packs +0.04, the top rerolls a wash costing $3), and three fixes of
   the old sum not kept against finds that leaned high. Amended 2026-10-30: that judge
   (`shop_playon`) plays to the next ante's boss and charged no rent (it does since 2026-11-28), so it couldn't see what
   the bot runs showed: $1 rentals bought and picked while poor, $6-9 rent a round by Ante 2, a
   debt for the rest of the run (six broke seeds replayed, the bot bench paragraph); nor
   interest paid past that boss. Its verdict holds only for what it plays. Fixture
   `shop_gluttonous_spent_below_interest`'s `pending_expect` waits on a judge that plays past that
   boss: to it, the buy is a wash (gap 40, 2026-11-22).
18. **Growth is played for at Best play's own move, the simulated player's finish and its plays
   that cost no pace, in its digs only as this round's points (gap 8), and a joker the projection replaces counts only in this ante's blinds ahead.** Since 2026-10-14 a round's value
   (`RoundGoals::value`) counts what its hands and discards leave the jokers a round changes,
   each by what one more Mult, ×Mult or Chip adds by Ante 8 (`LongRun::joker_worth`, in the
   register), so Best play weighs a hand's growth against its points: with Square Joker (+4
   Chips for each hand of exactly 4 cards, for the run) it no longer adds a fifth card that
   doesn't score, and on a round it wins anyway it plays a 4-card hand that doesn't win yet to
   grow it twice (raised in play 2026-10-05 and 2026-10-10; fixture `square_four_card_two_pair`);
   Green Joker's +1 a hand and −1 a discard turn digs into junk hands, and Obelisk's reset on
   your most-played hand is avoided while the round stays won. What's left:
   - Since 2026-10-14 (the same day) the simulated player plays toward the round's value too,
     where a win is on the table: its finish is the winning play worth most (`finish_play`: of
     the plays `best_play` tries that surely win, the most by `finish_value`, which counts what it
     leaves the jokers, the money it makes and the Blue Seals and Gold cards left in hand; the
     highest floor on a tie); and it looks ahead (`play_on_instead`) at the play that doesn't win
     yet and grows the jokers most (`growth_play`, topped up with fillers when they leave its
     growth and the winning cards alone), when what it adds over the win it puts off is worth
     more than a spare hand's money by 1% of a won round (since 2026-12-01 `playing_on_adds`:
     the counted jokers after it and then the winning play against after winning now as it
     would be played, with the consumables it uses, those used again on the board the play
     leaves before the win after it too, so both sides have what they do to the jokers (since
     2026-12-02; the plain win on both sides before, and still where one can't be used again),
     joker by joker, what the win's numbers take off after it left out, as playing on
     can win with a play that spares a reset (a fade every hand takes is left out too: below,
     the counters' paragraph), what it moves a counter by kept, as every hand
     moves it; the win after it is the winning play's cards as they are, those it spent
     included, the gate's estimate, as the futures play the real one; before, what the play
     alone changed, plus what winning now took off joker by joker since 2026-10-22), and at keeping every card that pays at round end (not only
     those the finish keeps), winning now valued on the same 8 futures as playing on and an
     alternative taken only when clearly better, paired (`paired_pick`, the oracle's test). This
     replaced two rules: the finish kept those cards only when a win without them was there
     (`win_keeping_seals`, still the player's own without goals: the player benchmark, which has
     none, plays exactly as before), and the look-ahead opened only for the Blue Seals the
     finish kept. Measured by `player_values` (fixed goals on 5 boards, 2,000 rounds each, paired
     against the player before): the round's value up on 9 of 10 rounds (growers +0.0048 and
     +0.0035, Blue Seals and Gold +0.0082 and +0.0052, Square +0.0012; Spare Trousers with 3
     discards within noise), the win rate up on the seal boards (+0.75 ± 0.19 and +0.45 ± 0.15
     points) and nowhere down by more than a round in 2,000; a round 3-13% slower (the finish
     shares the decision's search, `HandParts::plays`). Tried and rejected the same day:
     weighing a move that doesn't win but spends a card that pays at round end against the line
     that keeps such cards out of every move that doesn't win (8 futures each): no gain (0.5550
     against 0.5551 without it) and the seal boards 18-20× slower; keeping them out as a fixed
     rule: the seal board's win rate 55% → 9%. On the fixtures, head_keep_spades_and_seal moved
     to a junk play (gap 34). Since 2026-10-17 the plays that don't win weigh growth too
     (`spare_instead`): with no win on the table, the policy's play (the best play, or a junk
     hand that digs) gives way to the highest-floor play that grows the jokers by at least
     `LOOKAHEAD_MIN` more, when the round played on after it scores at least what it would after
     the policy's play (since 2026-12-03 also where both fall short of the target) (`line_pace`: each once, then the best play on the board it
     leaves and playing on from there, `playing_on`, the one pace every decision uses, so its
     first hand can cost pace the rest makes up; until 2026-10-22 the same cards again every hand, which turned a play that spares a reset once down whenever repeating
     it fell short; so what a reset or a growth does to this round's later hands is in it; a
     budget, in the register)
     and 16 paired futures show it worth more by `RoundGoals::value`. One test for whatever
     joker the goals count: Ride the Bus spared a scored face card, Obelisk its reset, Square's
     4 cards, Spare Trousers' Two Pair (`sparing_play`, which the oracle tries too, so the
     history judge plays on with it). `player_values`: Spare Trousers +0.012 and +0.018 of a
     round (win +1.1 and +1.7 points: the Two Pair grows the Mult the later hands score with),
     growers +0.001, nothing worse; on the owner's saved states two Ride the Bus picks moved from
     a discard to a junk hand with no face card (the judge: ties, +0.4%; it plays on with the
     oracle, which now tries the sparing play too, so it partly judges this change itself). Tried first and not
     kept: the pace test alone, without futures (the Square board lost 7.6 points of win rate),
     and the futures without the "as much as the policy's play" test (with 8, Square −0.003 of a
     round on noise; with 16, a quick pass on a Square board 6 → 20 s). Still not done: the digs are chosen by points (a
     chase doesn't weigh growth past the round, nor a discard's: since 2026-10-28 a dig counts
     what its discard does to this round's later hands, gap 8, where the oracle's gap by the
     round's value was measured to lie; a junk hand's cards are the lowest,
     whatever they reset (tried 2026-10-28 and not kept: once the plan is picked, the throw of as
     many of the cards it may throw whose step the goals value most, jokers and money, by
     `LOOKAHEAD_MIN`, never scoring less or leaving less that pays at round end: on top of
     `throw_order` no `player_values` board moved, the castle board included; before it castle
     +0.0026 ± 0.0013 of a round with 3 discards, all from throwing the suit, which `throw_order`
     now does by points; and a junk hand giving way to its largest part that grows the jokers
     more, Ride the Bus spared a lone King, on 16 futures and screened against the dig's own
     line: growers +0.0006 ± 0.0004 and +0.0010 ± 0.0005, Square and seals_growers +0.0004 at
     most, for simulated rounds 30-80% slower where junk hands dig, as nearly every one passes
     the screen; a cheaper test of which parts are worth the futures comes first); nor the cards that pay at round end, which stay out only while the
     rest keeps pace); a play that gives up pace for growth isn't weighed (with the test at 80%
     of the policy's pace growers gained +0.002 more, and a Square board's quick pass went 6 →
     16 s; raised in play 2026-10-17, fixture `psychic_kings_zero_score`, pending until 2026-11-18, when the owner's line came first inside a tie of four with the King plays (gap 16's money walk moved the growth's value by Ante 8; not this gap's fix): Ride the Bus
     at +33 under The Psychic, hand K♠ K♣ 5♠ 4♠ 4♣ 3♥, Best play spends a hand on K♠ K♣, which
     scores 0 and leaves Ride the Bus alone (a blocked hand skips the jokers' before step), over
     the owner's Pair of 4s with a King kicker (+1 Ride the Bus and Green Joker now): after the
     Pair of 4s the simulated player resets Ride the Bus in 17% of rounds against the oracle's 3%,
     so the policy's value of that line is 1.001 against the oracle's 1.049 (the Kings' 1.033
     and 1.041); judged with the oracle playing on, the Pair of 4s is +0.76% ± 0.26% over the
     Kings; every move Best play shows there is inside its 1% tie margin, and the oracle's
     +0.76% is too, so the pick follows the policy's estimate on noise). Where the policy resets
     Ride the Bus after the Pair of 4s (2026-10-22, the fixture's race, 12 resets after each of
     the two Pair of 4s plays): 11 where the pace test turned the sparing play down, 1 at the
     finish; with the line played on as the pace plays it (above) 4-5 against the policy's line
     and 7 against the target, where the round is behind on the policy's play too: the target
     test was a cost budget (dropping it alone, 2026-10-22, `player_values`: Spare Trousers
     +0.0041 and +0.0051 of a round, but a quick pass on `ride_the_bus_queens_dig` 3.3 → 7.6 s),
     dropped 2026-12-03 once the futures were cheaper: in steps (`SPARE_STEPS`, after 4 and 8),
     the policy's line a future at a time and stopped once a step's verdict can't change
     (paired against the test, 8,000 rounds a board: Spare Trousers +0.0009 and +0.0016,
     growers_4h1d +0.0011, the House growers +0.0005 and +0.0009, the rest within ±0.0001; that
     quick pass 7.4 → 9.3 s, the in-blind fixtures +1.5% in all; fewer futures first lost the
     gain, register) (the fixture's own numbers, the resets after the Pair of 4s,
     1.001 against 1.049, +0.76% ± 0.26% and the 7 of 11-12, were measured with its 6-card hand
     filled to 8 before the first move, which no longer happens since 2026-11-08, gap 25: Best
     play now plays K♠ 3♥, still inside a tie; to measure again). Tried 2026-10-22 and
     not kept (PR #10): the pace test at `min(the policy's line, the target) × (1 − the growth
     added)` (a growth in won rounds taken as a share of points) with the finish's look-ahead
     measured over the winning play's whole growth: Spare Trousers +0.0030 and +0.0041,
     growers_4h3d −0.0012 ± 0.0006, seals_growers_4h3d −0.0015 ± 0.0003, the Square and
     seals_growers boards 3-4× slower, that quick pass 3.3 → 6.7 s, the fixture's pick moved on
     2 seeds of 3; the finish part alone growers −0.0019 and −0.0018 ± 0.0003 (a win's own
     growth is still there to win later: subtracting it shut the look-ahead to Green Joker's next
     +1); a chance-based growth (Lucky Cat's) isn't seen by the test, which scores every roll
     failing (the futures roll); the futures don't look ahead, so a growth a later play in the
     round would reset is weighed as the policy would reset it; with a win on the table the
     look-ahead tries one growth play, the one that grows most (then keeps the winning play's
     cards, then scores most), not every one, one step deep, and on 8 futures a loss rarer than
     1 in 8 can go unseen. So Best play counts a growth the rest of the round would keep, but not
     one it can't see kept: with Ride the Bus at +7 (raised in play 2026-10-15, fixture
     `ride_the_bus_queens_dig`, pending) it digs with a Pair of Queens, as every move it tried
     shows the reset; since 2026-10-17 Ride the Bus is also replaced there (below).
   - Since 2026-10-17 the projection grows the jokers a round changes as the simulated
     player's rounds leave them, not by a table (`value::Growths`, `sim::grown_over`): 16 runs
     of rounds played one after another, 3 an ante to Ante 8, at this ante's three plain blind
     sizes in turn (no boss's rule or size), each round dealt anew from your deck, the board
     carried from round to round (its round-end reset, and the round targets the game draws anew,
     `Board::draw_round_targets`: Castle's suit). A pool joker is measured on your board as it
     is, one ante (its growth label) and to Ante 8. A joker used up in at least half the runs
     doesn't last to Ante 8 (`LongRun::lasts`, as a perishable that runs out): yours leaves the
     projected board, its slot filled like any empty one, and is worth nothing to keep or lose
     there; a shop one is worth what taking nothing is (its slot the typical find an option is
     compared with). Obelisk, Lucky Cat, Yorick and Ride
     the Bus's resets are in the projection for the first time; `grow_antes` keeps what no round
     changes (Popcorn's round end, Hologram, Constellation, Madness, Campfire). Vampire isn't
     measured (`engine::GROWS_BY_TAKING_CARDS`): each round dealt from the same deck would let
     it strip the same card every round. What's left:
     - Since 2026-10-17 (the same day) your jokers' growth is measured again on runs played to
       the round's goals (`advise.rs` `played_for`, a second pass): the projection that keeps
       your jokers whose growth rounds measure however they project (`LongRun::played_for`:
       never let go, `fates`, else a joker the plain runs leave below a typical find would be worth
       nothing and nothing would be played for) gives what their numbers are worth
       (`round_worths`), each linear in its numbers without the floor at losing the joker, and
       used up as its numbers at none (`JokerWorth::floor`: with the floor every fall below a
       typical find was free and the second pass played as the first); the growth runs are
       played again on the same deals to goals made as Best play's (`LongRun::round_goals`: the
       jokers, Blue Seal planets, a dollar without what money held buys, a hand left), and the
       projection is built on what they leave, whether a joker lasts included. A joker that
       projection still replaces is dropped from the goals and the runs played once more, so the
       others aren't measured by a player that gives things up for a joker Best play counts as
       nothing (once, not to a fixed point). So a reset is
       priced by a player that avoids one where it's worth it. The shop's jokers keep the plain
       runs' growth (no goals of theirs are known: the same joker owned and in the shop can
       project apart). On `ride_the_bus_queens_dig` the goal-played runs leave Ride the Bus at
       +1.7 after 3 rounds and +1.1 by Ante 8, as the plain runs (+1.0, +1.1), still replaced (it
       would take about +19): on that flush board (Hanging Chad, Crafty, Droll) the plays that
       reset it are flushes with a face card, at a pace of about 9,000 against needs of 3,200 to
       6,400, beside non-face plays such as a lone Ace at a sixth of that, and the finish needs
       the face flush too; so the reset is the price of the board's flushes, not of the policy.
       (With goals of the jokers alone, a spare hand cost nothing and the runs left it at +5.3:
       a player that chases growth harder than Best play's.) Still circular: a joker the plain
       runs use up (`lasts`) is worth nothing in the projection that asks what it's worth kept,
       so the second pass never tries a line that keeps it (Ramen with fewer discards); unlike
       letting a joker go (`fates`), the keep doesn't reach it. No fixture's Best play
       moved; values move a little where a joker's growth is measured again (Spare Trousers
       0.0086 → 0.0082 a Mult on `goad_digs_gold_three`, Square 0.0036 → 0.0034 a Chip on
       `square_four_card_two_pair`; on `shop_keep_unfaded_ramen` Raised
       Fist ×1.22 → ×1.16 and the second and third options swap, Buffoon Pack over leaving, a 3%
       tier). Still, a difference now (one more Mult, ×Mult or Chip: `joker_worth`) is carried
       whole to Ante 8: a Ride the Bus or Obelisk reset is priced as lasting the run while its
       level is measured with the resets.
     - Since 2026-10-17 Best play's round also counts what the board it leaves does in this
       ante's blinds still ahead (`value::Ahead`), for every goal, as the founding question
       values a choice: its chance to get through times the long-run value of what it leaves.
       The blinds ahead (`Ctx::ahead`: the Big Blind's if it's still to come, taken as played,
       then the boss's) are played one after another on 300 runs (`sim::chained_runs`, by the
       player without goals, each round of each run dealt from its own stream so two boards
       stay paired past the first), each from the board the one before ends with, so a number
       the Big Blind would reset anyway isn't priced as lasting into the boss. Each goal's change
       of the chance to get through counts only where the paired runs show it either way
       (`compare::better_by`: the paired difference less 2 standard errors). Since 2026-10-18
       each change is the shift of the log-odds between the chances it was measured at, and
       every change is measured on your board carrying what the shops before each blind find
       (`Ahead::find`, since the second 2026-10-18 change: every score in a blind ×x, sized shop
       by shop on the boss alone from your board as it is, where the shop ranking's estimate is
       measured: the first shop's on every blind ahead, so the boss gets through as often as its
       chance plus one shop's lift with the money you hold, each next shop's on top from the
       blind after it, to that many shops' lift, the shop ranking's estimate of what money buys (on your board as it is, its jokers to swap at their chance-ratios to the key round's, `BoardChange::start`: gap 17)
       (`money_value_with` as `survival_with` counts it; none in the quick pass,
       which screens no pool); then every blind raised alike where the board gets through these
       blinds less often than `AHEAD_FLOOR`, 10%); every shift is placed at that board's chance
       through these blinds, the reference, the chance it was measured at (no change of the
       board is moved from one chance to another, register); the shifts of what a round leaves are added and the chance they give taken
       against the reference (`RoundGoals::ahead`, `sim::chance_ratio`), so together they stay
       between none and a sure pass (several jokers' resets or growth against the joint runs,
       and five steps from one, in the register). With no shops counted and a board at 10% or
       more, one change alone is worth what its share was. A joker's numbers
       (only those its measured rounds move, `Growths::moved`, also now in `joker_worth`: a
       step on Ride the Bus's ×Mult made it a ×Mult joker, as the game reads it) are stepped up
       (the same steps), down a step of the same size and down to none (`sim::AheadWorth`: up,
       near, far, as a blind's chance isn't linear in them: a fall of a step may move nothing
       where a reset loses the boss; linear in the log-odds between the steps), and the joker
       taken away. The round's value keeps the two parts apart (`sim::Grown`, `RoundGoals::value`):
       1 plus the planets, money and card drawn by Ante 8, times the jokers' factors by Ante 8
       multiplied (each `ln(1 + worth)` added, the factor at least `LEAST_FACTOR`; not measured
       against the projection with several changed), times the chance with every shift of the blinds
       ahead against the reference; each part at least nothing, so a won round is never worth less
       than a lost one without a floor on their sum. An outcome from a board mid-round (the
       simulated player's finish, look-ahead and the oracle's futures) starts where the round
       so far left the jokers (`RoundGoals::at`, each against its own start), so the jokers are
       valued against the analysis start, and the player's thresholds are differences of the
       same value (`dollar_worth`, `planet_worth`, `grown_worth`). Losing a joker costs at least what its
       numbers at none do (its loss and its fall are gated apart). A Blue Seal's planet is a level more as the
       simulated round uses one (Constellation too), a shift of its own; a dollar is what $10
       more buys in the shops before each blind (`survival_with`), what it adds to the shops'
       lift, measured as the other changes are: your board carrying the shops' find for $10
       more against the find (since the third 2026-10-18 change, `Ahead::dollar`, register;
       with one blind ahead, where the find put the boss plus what $10 more adds, as a find
       sized to that gets through, with two measured on the runs, each blind's multiplier read
       off the points the find's own search tried), not gated by the paired runs (the runs
       size a change whose being there is the shops' estimate's, gated by its own rule of
       three, as the find itself isn't gated);
       a card worth
       drawing is your deck with the consumable on it against the same deck its Ante 8 worth is
       weighed against, as a share of a round added to that worth (`seen` is the best card
       drawn, one number). So a joker the projection
       replaces by Ante 8 still counts before then: on `ride_the_bus_queens_dig` (Ride the Bus
       at +7 before the Big Blind and The Pillar, whose own rule isn't modelled, gap 15) Best
       play discards Q♣ Q♦ J♥ 6♣ 3♥ to dig with the diamonds (89% this round against 98% for a
       play with a Queen), ahead of other lines that keep the Queens unplayed: the owner's
       line, the fixture's expectation restored (since 2026-10-18 Best play plays 10♦ 8♦ 6♣ 4♦
       there, tied with that discard; on seed 42 the search cut a better Queen-keeping discard by
       its budget, gap 1; since the find, below, Best play plays a Queen there again: with the
       shops' estimate lifting The Pillar alone from 69% to 99% the chain is 97%, Ride the Bus's
       +7 counts nothing in it, and what keeps the Queens out is The Pillar's own rule, gap 15,
       where the owner's line now waits). Since 2026-10-18 (the odds, the reference and the money above): 3 of
       139 saved picks moved, 1 BETTER (+2.5% ± 0.7%), 2 tie (one at 400 rounds −1.9% ± 1.4%,
       at 1,600 −0.1% ± 0.7%: two Spare Trousers, whose Ante 8 factors now multiply); the judge
       values with the same `RoundGoals::value`, so it partly judges this change itself; on the
       fixtures the jokers' figure moves a little where two jokers count or money and planets
       sit beside them (the figure is now what the jokers change of the round's value); the
       best-play step of a full in-blind pass the same within ±3% on four states. Since the
       find (2026-10-18, evidence in the register): on the fixtures only
       `ride_the_bus_queens_dig`'s pick moved (above; against the reference seeds 42 and 44 pick
       the best, seed 43 1.8% ± 0.7% below it, its best cut by the budget, gap 1), the others the
       same; 3 of 139 saved picks moved, all quick passes on boards below 10% (where the floor's
       find now lifts the board measured on, 3% → 9% and 0% → 12%, or a board at 8% is placed at
       its own chance): 1 BETTER (+1.9% ± 0.9% at 1,600 rounds), 1 tie, 1 unclear (+0.3% ± 0.4%
       at 1,600); the judge values with the same `RoundGoals::value`, so it partly judges this
       change itself; CPU within noise on 8 in-blind states, a quick pass −8% to +8% and a full
       pass −4% to +3% (the find's search: 4 sets of runs on the Ride the Bus fixture, 0.3 s). Since the money is measured as the other changes (the third 2026-10-18 change, register): no fixture's pick moved (`ride_the_bus_queens_dig`'s jokers' figure 0.0002 lower, two tied alternatives swapped in order); the 139 saved picks the same (the quick pass counts no shops, so no dollar there); CPU within noise on 8 saved in-blind states (a full pass −11% to +4%, Best play's step −21% to +9%, about what two runs of a state differ by): with one blind ahead the dollar takes no runs, with two one set through the blinds (and a search on the boss where the find's points don't reach). On the owner's saved states (2026-10-17) 6 of 136 picks moved (2 BETTER, 2 tie, 2 unclear within noise: −0.3% ± 1.0%, +1.8% ± 1.4%; the judge shares the valuation, so it partly judges this change itself); on the fixtures, a Big Blind with no grower (`big_blind_crafty_close_race`) keeps a spare hand a little more for the dollar's share in the boss (−0.7 points of this round on the same pick). A quick pass costs 0-6% more CPU on sampled in-blind states, 21-44% on the Ride the Bus states (the look-ahead now has a grower to play for). What's left: the next ante isn't
       counted (your board meets it after shops Best play doesn't model; on the board as it is
       it's often hopeless); a skipped Big Blind isn't weighed; the blinds ahead are played
       without goals, as the blind odds; between them the chain applies only the round-end
       reset and targets, not the game's other round-end steps (card.lua `end_of_round`:
       Popcorn, Turtle Bean, Gros Michel, a perishable's rounds, rent, the round's money), nor
       what a round does to your deck (Vampire's stripped cards are whole again), as the blind
       odds don't (gap 28); a card worth drawing is counted there only when its Ante 8 worth
       passed the screen (a budget); the shops' find is a multiplier on every score, the shape
       a ×Mult joker scored last has (outside Plasma Deck), not the joker the shops would offer
       (a +Chips stand-in measured within 0.039 of a round of it, a +Mult one placed last
       further, register); the shops' lift is the boss's (`money_value_with`), each shop's
       find sized on the boss, the first shop's standing for the Big Blind's own (its pool isn't
       measured: the Big Blind isn't among the rounds the pool is screened on); where the
       search's budget stops short of the estimate, the change is measured at the chance
       reached (the output says so); the money's change and the shops' lift read the shop's estimate,
       gated by its own rule of three (`measured_p`), the jokers', planets' and cards' the
       runs, gated by the paired test; what $10 more adds is the estimate's difference added
       to the boss's chance where the find put it (as the shop ranking's estimate of what money
       buys reads it), so where `AHEAD_FLOOR` raised a board the estimate leaves near
       none, $10 more adds the sliver it adds there, not the odds it multiplies there (no
       measure says which; the measure before, the odds, put 0.63 of a round on one board where
       the 1,200-run find said 0.075); with two blinds ahead the dollar is still off the 1,200-run
       find by 0.018 of a round on average, about as the measure before was (300 runs and where
       the find landed: the same noise every change measured there has); `AHEAD_FLOOR` still binds where the shops' estimate leaves a board near none (the estimate counts only the jokers money finds), now as the least chance the board the
       changes are measured on gets through these blinds; the money a round made before a
       mid-round outcome isn't carried into it (the same for every move compared there, it moves
       their order only where the chance ahead bends); a card worth drawing is a share added to
       its Ante 8 worth, not a shift, so it doesn't combine in the odds with the rest (with
       growth, the two can still pass a sure pass); the shop ranking's own survival is
       the boss's alone, from your board as it is (`rank_options`, gap 28); a joker's
       numbers to step are measured (`Growths::moved`), so an unmeasured one (Vampire) is
       stepped on all three; the growth runs' second pass (`played_for`) plays to Ante
       8 worths only, as its rounds are past these blinds.
     - Since 2026-10-22 the blinds ahead count the counter a joker's ability keeps that a round
       moves, apart from its three numbers (`Joker::counter`, game facts in the engine, checked
       by playing every joker: Loyalty Card's place in its cycle, from the hands played in the
       run; Yorick's discards to its next step; Seltzer's hands left): the chain started from the
       hands played as the analysis started, as if the round took no more, so where Loyalty
       Card's ×4 lands in the boss was never weighed, and a 4-hand boss loses it outright when it
       falls on a 5th or 6th hand. Each value the round in play can leave the counter at
       (`Joker::counter_after`, with its hands and discards left) is a shift of its own against
       the counter as it is (`Ahead::counter`, on the same runs as every change, gated by them),
       added to the joker's numbers' (`sim::CounterWorth`, read off the joker as each hand and
       discard leaves it, `RoundGoals::jokers_now`), so the hands a round takes are weighed: on a
       marginal board Best play spends a hand to land the ×4 on the boss's 4th hand rather than
       win now and leave it past the boss's last (`the_hands_a_round_takes_land_loyalty_cards_x_mult_in_the_boss`:
       0.41 against 0.09 there); one set of runs a value, at most `COUNTER_POINTS` (register).
       Measured against playing every simulated round's board on through the blinds ahead
       instead (each outcome with its own counters and more): that costs 2-4× the race's CPU and
       a 0/1 outcome a round, much noisier (register). Since 2026-12-01 the simulated player's look-ahead weighs it
       too (above: what the hand more adds over the win it puts off): inside its rounds it
       spends a hand where that lands the ×4 on the boss and wins now where a hand more takes it
       past (`the_simulated_player_spends_a_hand_to_land_loyalty_cards_x_mult_in_the_boss`);
       before, it opened on what one play changed, which winning now changes alike for a
       counter, so it looked where winning now already landed the phase and not where the hand
       more did, and such a line was found only at Best play's own move. Measured 2026-12-01
       (against 3d919f9): `player_values` the same round by round on its 18 boards (the gate
       opens there 387 times in 9,000 rounds and closes 236, each as before: there a grower adds about
       as much a hand from where the win leaves it as from the board as it is); one fixture of
       57 moved, `ride_the_bus_queens_dig`, its pick the same (Ride the Bus grows on the winning
       play too, so the hand more's +1 is weighed from where the win leaves it, whose worth
       saturates: 0.0099 a hand against the 0.01 bar, 0.0122 before); the full history check 1 of 134 picks (a tie);
       0 of 50 shops; time +0-1%. Gemini's PR (#9, not merged) measured a
       spread of 0.000 on 34 of 35 saved Loyalty states and concluded it didn't matter; every one
       of those states gets through its boss whatever the phase, so the history can't tell, and
       on boards scaled to about half the phases moved the boss's chance by 0.35-0.80 (register).
       What's left of the look-ahead's gate (since 2026-12-01): it looks one hand deep (the
       play, then the win), so at Loyalty Card's counter 0 it stays shut where two hands more
       would land the ×4 (Best play's own first move adds one); the win after the play is the
       winning play's cards again (with no draw between, and The Hook's discard after the play, which
       can take the winning cards, missed; The Eye or The Mouth can refuse it after the play,
       which can shut the gate where a different winning hand would do), and a drop in a joker's numbers on it is taken as a reset
       playing on can spare (the max with the play's numbers), so a fade every hand takes (Ice
       Cream's −5 Chips) is counted as spared, as the gate before did too (it only opens the
       paired futures, which value the fade: mostly time, each extra opening one more paired
       test on 8 futures, where an alternative can still be taken on noise); the plays are ranked by what
       each changes from your board (`play_growth`) and only the top one is gated. Finding the
       win after the play by `finish_play` on the board it leaves would answer the fade and the
       reused cards, and ranking the plays by what each adds the ranking (not measured; the gate
       is reached about 600 times in 9,000 `player_values` rounds); the depth stays.
       What's left of the counters: the counter's shift is measured from your board as it is (its numbers at the
       start, the chance there the reference), added to the numbers' in the odds, not measured
       with them (and floored at losing the joker where that loss was measured); the reference's
       counter is one no won round leaves (the round takes at least a hand: Loyalty Card one on,
       Seltzer one down), so every other change, the find and `AHEAD_FLOOR` are measured where
       no outcome lands, and each value of the counter is gated against it, not against the
       others (Loyalty Card one hand on against two, what a choice parts); the shops' find for the boss is sized on your board as it is, its counter as
       if the Big Blind took no hands either; by Ante 8 only as progress toward a step of the
       joker's numbers (since 2026-12-03, `Joker::counter_lasting` through `joker_worth`'s worth
       of a ×Mult: Yorick's count, each card a 23rd of its next ×Mult; Loyalty Card's cycle and
       Seltzer's hands add nothing to their numbers, checked by playing them through whole turns,
       `a_counters_worth_spreads_a_turns_step_evenly`; Seltzer's never turns, so it makes no
       progress toward anything), taken as linear over the turn, as `joker_worth` takes a ×Mult
       (heuristic: right while a turn or more of discards is left before the run ends, as every
       later step then comes a card sooner; in the last turn before Ante 8 or the run's end the
       progress is credited though no step lands, gap 13); the game's own counts (Supernova, Obelisk,
       above) aren't counters on a joker and aren't counted (below); Yorick's up to 23 values are read
       between `COUNTER_POINTS` measured ones (the nearest always among them), linearly, where
       its worth is a step (the blind-ahead discard its ×Mult lands on). The Hook's discard before
       a hand moves a joker's counter on both of the engine's paths since 2026-12-03 (an
       estimate's `score` then `after_hand`, by `Outcome::hooked`; the simulated round's
       `discard_by` then `score_pressed`: `the_hooks_discard_moves_yoricks_count_on_both_paths`);
       before, the estimate's stepped Yorick's ×Mult but not its count.
     - The runs are on your board as it is at this ante's sizes: a later ante's board and
       target change how many hands a round takes.
   - The deck isn't counted: a card a play destroys or changes costs nothing in the round's
     value. Vampire is now one-sided (its ×Mult counts, the enhancements it strips don't: Best
     play feeds it Steel or Glass cards freely). A Glass card breaks 1 in 4 each hand it scores
     (card.lua `Card:shatter`; the engine takes it out for the rest of the round,
     `engine/score.rs`), so in a round won whatever is played, Best play plays it as readily
     as anything else (raised in play 2026-10-11, run I6XKKH65: Glass K♠ with Photograph and
     Hanging Chad, ×64 Mult as the first card scored, in a Small Blind every move won; the
     discard picked it, by $2 of money). Hand levels a round changes aren't counted either
     (The Arm's −1, Burnt Joker, Space Joker: `LongRun::planet` prices a level), nor the game's
     own counts a round moves (each hand's times played: Supernova's Mult, Obelisk's most played
     hand). The fix: the engine reports a step's lasting card and level changes, valued
     through the deck projection (`deck_value`, `without_new_glass`) and `planet`. (A counter on
     a joker is counted by Ante 8 since 2026-12-03 as its progress toward a step, above.)
     The hands' times played, measured 2026-12-03 (cloud session; the scratch test is the
     fixtures repo's `patches/gap18-counts-lead-2026-12-03.patch`): the growth runs (`grown_over`)
     carry them from round to round (the engine's `after_hand`), so their players build a lead
     and play other hands where it pays; the projection (`project_as`) doesn't: every projected
     round starts from the counts as they are now (it copies the levels, `add_levels` keeps
     `played`). On the owner's Obelisk shop (FHEJG3QR Ante 3, Obelisk ×1.4, Flush ahead; one
     state, 16 growth runs each), the main hand's lead set to 0, 1, 5, 14 and 30 plays: Obelisk by
     Ante 8 ×2.4, ×2.5, ×2.3, ×3.2, ×3.6 on the plain runs and ×1.9, ×2.4, ×2.3, ×5.9, ×8.9 on the
     runs played to the round's goals, flat within noise up to 5 plays and rising from 14; the
     value of losing it −0.10, −0.38, −0.55, −0.66, −0.70 of the run's value (played for: −0.04,
     −0.37, −0.55, −0.80, −0.87). So Obelisk's worth by Ante 8 moves with the lead its board starts
     from, but a play's own share isn't reached either way. Through the projection a play's +1
     on Obelisk's board is a lead every projected round starts from (lead 0 to 1 alone moves the
     value of losing it by 0.29, one state, against about 0.07-0.12 for the ×0.4 its reset costs
     at `joker_worth`'s 0.18-0.31 a ×Mult), which would build leads at any price; through the growth
     runs measured again with the play's count, one play is within their noise (leads 0, 1 and 5
     above) and each candidate play costs a growth pass. Supernova's is another blocker: its
     +1 on a hand does last into every later round, but its growth isn't projected at all (gap
     8's unprojected growers), so the base it adds to is today's. Valuing a play by its counts
     needs the projection to carry them as its rounds move them: the gap 8 card's, ahead of the
     queue card for it. How often: Obelisk on 63 of the owner's 6,298 saved states (2 runs of 52,
     a lead of at most 1 play), Supernova on 277 (6 runs), none of the bot's 5,333.
   - What isn't modelled in a hand: what grows when a played card is destroyed (card.lua's
     `cards_destroyed` and `remove_playing_cards` contexts: Glass Joker, Caino).
   - Growth is weighed against win chance at the same unmeasured weight as money (gap 30).
19. **The card order tried is one proposal, checked, not a search.** The engine proposes the
   order its cards' maps say scores most (worked out in the order given; Mult only), and keeps
   it, or either half of it, only when the whole hand scores more as played (`engine::score`).
   Where an effect reads a card's place (Photograph: the first face card; Hanging Chad: the
   first card; Raised Fist: the last held card of the lowest rank) the maps were worked out
   for the order given, so the proposal can miss a better order (which face card leads, which
   card Hanging Chad doubles, which tied card takes Raised Fist), never claim one that
   doesn't score; a gain in chips alone (Hanging Chad on a Foil card) is never proposed; maps
   already in order propose nothing. An order that would earn less money or leave the jokers
   in another state (a Gold Seal or Lucky Cat on the card Hanging Chad doubles) isn't taken,
   though it might be worth more: the trade isn't weighed (it would need both outcomes for
   `RoundGoals`). The order is chosen with every roll failing, not on the rolls' odds. The
   general fix: for each effect that reads a place, each candidate for it (at most 5 played
   cards, or the tied held cards), the rest arranged by their maps with it fixed, all scored as
   played; and an order that changes money or the jokers handed to the caller's valuation.
20. **Big hands: moves from the structure, screened by their score now.** Since 2026-10-08 (D10)
   a hand of more than 12 cards gives Best play the plays whose cards can all score, over
   every card (`sim::scoring_plays`), each also topped up with the least-worth cards outside
   it, the best 8 of each kind and then by score now (`BIG_HAND_PLAYS`, 256 in all), and the
   discards of the hand's structure (`structure_discards`). Before, it saw only the first 12 cards by rank. Left
   open: the simulated player's best play still tries only the first 16 cards
   (`sim::SUBSETS_MAX`; the structure's plays over every card made the 32-card analysis's
   simulations ~10x slower: it needs a search that stops once no play left can beat the best
   found), a play outside the budget (one that scores less but keeps a better hand for later,
   pays money, or feeds a joker), a discard outside the structure's (a discard that pays money
   or feeds a joker: Mail-In Rebate, Faceless Joker, Castle, Hit the Road, Burnt Joker: a
   12-card hand races every discard, a 13-card one only the structure's), kickers beyond the 5
   least worth outside a play (with Splash every card scores and the best extra cards would be
   the highest), the simulated player's money discards (`decide_cards`: the first 12 cards),
   three orders of "junk" (`with_fillers`, `structure_discards`, `junk_order`), the first 10
   Stone cards and the first 64 cards. Known breach of rule 2: `structure_discards` (the
   oracle's keep-sets) isn't a generator over a defined class; the general fix generates
   discards as the complements of the structure's plays, plus the cards the engine's discard
   effects read, each class of identical cards counted once (which also lifts the Stone cap). The live page stops an analysis when the
   game writes another state (`progress`), shows how far it got, and runs at a lower CPU
   priority; since 2026-11-23 an analysis answers by a time limit when given one (D22;
   `progress::Progress::with_deadline`, the analysis' `time_limit`, said on the thing it cut
   short): on the page a blind's quick pass at 30 s by default (the owner's call, `ui --deadline`;
   "let it finish" in the status line lets it run on), the full pass after it running on to decide
   Best play and replace the quick pass's (a shop's first answer is its first ranking, within
   seconds, so its passes have none); `analyze --deadline` and botrun's `--deadline` for every
   pass. Since 2026-12-07 a work budget in its place (`Progress::with_budget`, `analyze
   --budget`, botrun's `--budget small|large|N`; D22 as amended): the same stops at a count of
   simulated decisions, so the bot's answers, and its runs, are the same on any core count and
   load. Each thread reads the count where its piece of work was handed out plus its own as if
   the pieces beside it were as far along (`progress::Clock`, `Fork`: an equal share of what's
   left each, a piece with nothing to do included, whose share goes unspent: a fan-out over items
   most of which do nothing cuts its costly ones sooner than it needs to; how much that costs at
   `small` not measured), pieces split by the cores only where they were handed out, a cache's fill not at
   all (`progress::uncounted`); a race stops only between batches, its last cut to the budget
   left, each of its rounds counting one besides its decisions. An analysis that runs past its
   budget with nothing it could stop says so with its count, as one past a deadline does. The races stop with their leader so far once every option has its first batch (the noise
   stage; Best play's first 16 rounds of the 32-card state's 580 moves take 32 s, the quick pass
   65 s with a 20 s limit on a loaded PC), a shop or an open pack answers with its first ranking
   (the reroll, packs and tarots it leaves out named as not valued, leaving not weighed against
   them; an Ante 2 shop at 8.0 s on an 8 s limit), and the steps that can't stop yet run on and
   say how far past it they ran. Since 2026-11-24 a blind select answers with what it has too
   (its blinds' chances once they're made, what isn't yet named as not valued: the skip and the
   boss reroll among them, so the bot plays the blind; then the full answer but for the outlook,
   built by the same step as the full one): B43IFPN9's Ante 5 blind
   select at The Mark with four Juggle Tags, a 20-card round, 665.6 s → 30.3 s at a 30 s limit
   (the joker pool's screen 277 s of it before; the final build, 2026-11-26), and Best play's first batch stops at the rounds
   every move has (see the noise stage). On the history check's 134 hands at 30 s (2026-11-23,
   the base 0e64cca with the first change, a loaded PC): the 12 that took over 30 s answered in
   30–47 s but three (47, 82 and 103 s), 1786 s in all against 1348 s. With the first batch cut
   (2026-11-24, an earlier build of this change, WoW running, load about 40): the 7 that reached
   the limit answered in 30.0–32.1 s but 2BTAA2XK's Ante 7 hand (38.1 s: its held tarots' values
   3 s past, Best play 5 s), 220 s in all against the base's 329 s at the same limit (30–84 s
   each, load about 14). On the whole history's 92 face-down and 11-card hands at 30 s
   (`BAV_HOLDS=face_down,hand:11`, `BAV_SAMPLE=0`), the old code against the new: 1904 s →
   1577 s in all, 12 → 6 over 35 s (at most 121 → 55 s; the 6 all BLZMQ7NJ's Ante 6 boss,
   9–25 s past, its held tarots' values 7–19 s of it). What a pick at the limit costs against
   waiting isn't measured: the history judge's yardstick is the code's own pick with no limit
   (`history_judge`), so a pick made at the limit goes in `BAV_PICKS_BEFORE`; the verdicts
   first written here had it the other way round (a pick judged against itself, or the old
   code's picks at the limit against waiting), measuring nothing about the cut (the queue's "A
   shop's first ranking at a deadline against its full ranking, judged", with Best play's). A
   held answer (a shop's first ranking, a blind select's) carries the heuristics' labels the
   full one would (`analysis_notes`; the first ranking had left out The House's, The Mark's,
   The Wheel's and The Fish's and the Standard pack's before) and says
   how far past the limit the steps before it ran. Left (the queue's "What's left of gap 20"): the joker pool's
   screen and refine before a shop's first ranking (277 s and 59 s on B43IFPN9's 20-card Ante 5
   state)
   and a held tarot's value in a blind's quick pass, which run on and say so; a Juggle Tag's or The Manacle's hand size lasts only the round in play
   (`RunState::round_hand_size`). The motivating state (8 Juggle Tags, 32 cards; kept outside
   the repo: `~/.local/share/balatro-advisor/hand32-stuck.jkr`) took about two days, then
   ~15 minutes with the round's hand size, then ~3.5 minutes (quick; Best play ~170 s, its moves
   now from every card: it discards 5♣ 5♦ 4♣ 4♦ 2♠ where it threw K♥ Q♦ and the 10s).
   Still too slow to use in play (2026-10-11, run BLZMQ7NJ, The Eye at Ante 6 after Hieroglyph,
   5 Juggle Tags, 28 cards in hand): every quick pass of the round was stopped by the next
   save after 27–54 s (`timings.jsonl`: "stopped", 3–9 steps done), so the round was played
   with no Best play at all. A built 14-card hand all face down (gap 25 (c), timed 2026-11-06 on
   16 threads): the quick pass 272–277 s, Best play 200 s, against 100 s and 47 s with the same
   cards face up. Split 2026-11-09 on 9296467 (the Windows laptop, 8 threads; since 4bd48a4 The
   House deals every simulated fresh round's first hand face down and since 98d7f26 the
   face-down choice is valued, so these aren't the 2026-11-06 times; `replay.rs`
   `big_face_down_hand_timing` builds the hand and times it): the quick pass 2,617 s face down
   (Best play 2,086 s) against 600 s (399 s). Best play's race played 1.57 times the rounds
   (22,464 against 14,336): the same 256 moves in and the same cuts, down to 8 by 256 rounds,
   but where the face-up race ends at 512 rounds, 7 blind plays of five face-down cards stay to
   the 1,600-round cap, undecided (within 1% of each other as far as the rounds show, never shown
   to be): noise the race can't resolve, not more moves or later cuts. Each raced round cost 3.3
   times the CPU (697 against 213 ms). Of the analysis' thread time 93% (92% face up) was the
   simulated player's search for a hand's best play (`best_play`; on this board Blackboard reads
   the held cards, so every play of each part searched is scored), 3.6 million searches against
   0.72 million: the vote decides each decision with a face-down card in hand on 2.7 draws, each
   a full decision searching 6.8 parts of the hand (the whole hand, what each plan's dig leaves);
   its valuation searched each draw's hand again (12%) and drawing the face-down cards took
   2.6%. Cut that day, every decision the same (both hands' analysis identical to the last
   field; the snapshot's 40 fixtures byte for byte; the player bench's 21 face-down boards, 1,000
   rounds each, round for round, and the snapshot, on the change before its last two review fixes,
   which reach neither: 13 to 16-card hands, and a guard; Best play's pick on 97 of the 103 saved
   states in a blind with a face-down card or 13 or more cards in hand, the owner's and the bot's
   (six more saves of one 28-card round left out for time, one kept), in 9,707 s against
   12,180 s: a sample of where the change reaches, as any analysis that simulates a face-down
   boss ahead runs it too, the tests against the plain forms standing for the rest): a decision's
   parts of a hand of 13 to 16 cards share hand detection, and floors no held card takes part
   in, as a smaller hand's do (`HandParts`, `SHARE_MAX`; its whole-hand plays kept for the
   finish, playing on's shortlist still from 12 cards down, `PARTS_MAX`) and a bigger hand's
   parts are each searched once (the round in progress, 100 rounds all face down: 16 cards
   16.4 → 12.6 s with the table, 14 cards 7.9 → 6.7 s, a 16-card table's 5 MB filled at every
   decision included); each draw's estimates take what its
   decision's search of that hand found (`HandParts::with`); the draw of the face-down cards
   works each card's places in the sorts, its bounds and the boss's rule out once, and its order
   with the others as one window per sort (the same cards and rolls: a test against the plain
   form); the hand mix's 200 rounds run on every core (they ran on one: 53–62 s of either hand's
   pass); Best play's race splits a move's rounds between the cores once fewer moves are left
   than cores (`compare::race_by_round`: the last batch's cores 85% → 94% busy here; on 16
   threads half of them sat idle from 256 rounds on, by count, not timed there), and the
   analysis' fan-out hands items out one at a time (unmeasured on its own; on 2026-10-12 it gave
   nothing where the threads were busy anyway). Then the quick pass took 1,282–1,394 s face down
   (Best play 1,023–1,037 s) and 289–307 s face up (192–214 s), two runs: 1,282 s on a build
   instrumented to profile, before the review's fixes, 1,394 s on the change as committed but for
   a guard added after, which only keeps one hand's search from being handed to another (the gap
   between them not explained); face down still about 4.5 times face up, as before; a raced round
   353 against 117 ms. On the saved states the cut is smaller: in the history check above, the
   owner's 70 with a face-down card took 7,639 → 7,284 s (5%; the median state 7% faster, 21 of
   67 slower, one run each, so not told from noise), the bot's 21 1,886 → 1,369 s (27%), the 6
   hands of 13 or more cards 2,654 → 1,052 s (60%). The owner's slowest, three Ante 7 states at
   The Mark (seed 7JR7ZTZ6: three of nine cards face down, nine jokers with Blackboard, the round
   99% won), took 936–1,298 s each after; saved 1 to 24 s apart, they got no Best play on the live
   page (which drops a pass once a newer save comes) before or after. On one, 1,206 of the quick
   pass' 1,251 s were Best play: a discard raced to the 1,600-round cap with 4 ties, every move
   shown winning 99.6–100% of its rounds (the race's undecided moves below). What's left is the
   vote's own cost (each decision on 2.7 draws; a raced round still 3.0 times a face-up one's CPU,
   353 against 117 ms; on the profiled build the vote's decisions were 98% of the analysis'
   thread time, the search for a hand's best play 85%, 2.86 million searches) and the race's
   undecided moves (1.57 times the rounds), whose cuts change decisions: measured on the owner's
   states 2026-11-14 and kept: stopping them saved 6% of the rounds there and the picks that
   moved leaned worse (gap 1); on the built hand not measured, where its 7 blind plays of
   face-down cards may be the case more rounds buy nothing; the vote's draws not (4 is a budget measured within noise of 8, gap 25
   (a); fewer would decide on less). The full pass not timed again (`BAV_FULL`; over an
   hour on this laptop, estimated).
21. **Of the tags you hold only the Juggle and Double Tags are read (the Double since
   2026-12-05), and a tag's effect on a later blind is valued only in two cases (the Juggle's
   hand size, and the Doubles playing keeps).** Skip-or-play values a Juggle Tag (+3 hand size, tag.lua
   `round_start_bonus`: the next round played) on a Big blind skip (at the boss) and, since
   2026-12-02, on a Small blind skip (at the Big Blind, gap 39). Since
   2026-10-27 the Juggle Tags you hold give the next round played their hand size
   (`RoundStart::juggle`, set in `Board::at_blind_set`): the next blind's row, and the boss on
   skip-or-play's skip side of a Big Blind (whatever tag the skip takes; a Juggle Tag taken adds
   its own). Not read: a save in the moment between selecting a blind and
   its first cards drawn gives them to the blind after it. The other tags you hold (`save` reads them:
   `RunState::tags`) aren't used: a
   Double Tag copies the next tag taken (tag.lua `Tag:apply_to_run`, 'tag_add'), so with 7
   Double Tags a Juggle Tag skip is 8 Juggles (+24 hand size for the next round, with Steel
   cards held a large ×Mult). Since 2026-12-05 skip-or-play counts them (`take` in its
   block, read by the tag's config type `tag_add`, not its key): skipping takes a valued tag
   1 + d times (money tags paid each time, Economy's copies each at the money it then finds,
   as the owner's saves show ($16 with one Double Tag became $64, $19 with two $116; not read
   in the Lua here); Investment's
   $25 each; Juggle's +3 each; Meteor's packs each showing your main hand's planet by its
   chance, binomial over the packs; a pack or joker tag's copies each the same again, their
   By Ante 8 values multiplied and the best card for this ante's boss among packs drawn apart
   (the order statistic over the packs, `best_of_packs`; since 2026-12-06, was one draw of all
   the packs' cards, sure at five Mega Arcana copies), a Buffoon
   pack past your free slots (one at least) as its two picks sold, a Rare or Uncommon Tag's
   joker past them as nothing: heuristic), and playing keeps the d Doubles for the next tag
   you skip for, valued by what they add to the one copy that skip takes anyway, as the skip
   side values them (`take`, 1 + d copies over 1; since 2026-12-06, was d copies from nothing:
   an Economy copy doubled the money before the round's cash-out, an Investment Tag's $25 was
   read apart from the round's money) and counted in playing's long
   run only, as an expected value over when that skip comes: with the Small Blind on offer the
   Big Blind's tag, skipped as often as the owner skipped for that tag; then each blind left
   before the win ante's boss, skipped as often as they skip a blind with a choice, for a tag
   as the tags they skipped for (`TAG_SKIPS`, register; a copy of a tag whose effect isn't
   valued as the mean of those valued). Heuristic: on your board as it is, as if taken now
   (a money tag from your money after this round)
   (a tag at Ante 8 lifts fewer antes than one now), the chances the owner's rather than the
   advice's own verdicts at the blinds ahead, and what the kept copies would add to an ante's
   chance or the next ante's strength not counted: they enter playing's By Ante 8 alone, under
   the measure's square root, where a money tag's copies on the skip side count in the strength
   at the next ante's boss too (and in this ante's chance for the Big Blind's tag, which acts
   before the boss: the outside review, 2026-12-06). How much that leaves out isn't measured; on
   the fixtures the skip side's money moves the strength from about nothing late (+$240 at Ante 7:
   ×1.001 against ×1.19 in the long run) to a third of the long run's move early (Handy ×4, +$92
   at Ante 4: ×1.41 against ×2.91; Garbage ×3 at Ante 3: ×1.11 against ×1.33), net of the shop the
   skip loses. A kept money tag's money is
   read from the money after this round with nothing spent in the shops between (high where a
   shop comes before that blind, and past the planet-level cap where money is worth more). The page shows the copies on the skip line
   ("Skip → Handy Tag ×3 with your 2 Double Tags: +$39 now", a money or hand-size tag's line
   the advice's own amount) and what playing keeps ("play's ×1.12 includes ×1.11 for keeping
   your Double Tags", left out where keeping them adds under 0.5%, as at the win ante's Big
   Blind); the copies of a tag whose effect isn't valued are shown too (a game
   fact), with no verdict as before. A kept money tag's money is counted on top of the round's
   and the tag's own copy's, as the skip side counts its own (an Investment Tag's $25 a copy,
   paid after the boss, in one sum with the money cards' on the skip side too, since
   2026-12-06); a tag that acts only on a round's chance (Juggle) as the other tags' average.
   Measured on 51 of the owner's 161 saved blind selects holding a Double Tag with a valued
   tag on offer (all their 21 skips, 30 of their 130 plays drawn at random, 300 rounds, seed
   42; the fixtures repo's `patches/gap21-double-tag-*`): 14 verdicts moved; on their skips
   the advice agrees 17 → 20 (close 3 → 1, against 1 → 0), on their plays 13 → 14 (close
   12 → 8, against 5 → 8). Against their plays now: Economy ×6 (+$240 at $112, A7LD1T91
   Ante 7: they kept the Doubles, skipped Ante 8's Big Blind for a Charm Tag ×7 and won),
   Meteor ×2 at Ante 2 and Garbage ×3 at Ante 3. A first version that counted each kept
   Double as a sure copy agreed with their plays 18 times; it valued the same money two ways
   (a copy at a time against the copies summed) and a tag at Ante 8 as surely taken. The copies
   alone (no kept side) put their plays against 5 → 14. With the kept copies read as 1 + d over
   1 and copied packs drawn apart (2026-12-06, the fixtures repo's
   `patches/gap21-double-tag-rerun-2026-12-06b.tsv`): 3 more verdicts moved, their skips
   unchanged (20 with them, 1 close), their plays 14 → 15 with them, close 8 → 7, against 8;
   against now Economy ×6 and Garbage ×3 as above and Charm ×7 at FIPKWV7K Ante 7 (both sides'
   chances near none, 0.007 against 0.008: the kept factor fell ×1.29 → ×1.16, the six copies'
   money now on top of money already past the cap), Meteor ×2 now close. The kept factor moves
   both ways: up where the round's money takes the later tag past the planet-level cap, where
   money is worth more (`Spending::factor`: A2LFYPWG Ante 3, $22 plus the round's $31,
   Investment's three copies ×1.05 → ×1.30, kept ×1.08 → ×1.16, close → play), down on top of
   much money. No judge reads skip verdicts (gap 39):
   which plays better is not measured. Fixtures `skip_or_play_double_tag_charm_before_investment`
   (the owner's BAVANG15 Ante 7 question, Charm Tag now or the Double kept for the Big Blind's
   Investment Tag: skip, as they chose and judged after), `skip_or_play_double_tags_copy_garbage`
   (close → skip, their skip), `skip_or_play_double_tags_kept_economy_plays` (their play,
   pending on gap 13: both sides sure this ante and the next, the long run alone decides (the
   skip side's strength at Ante 8's boss ×1.001, By Ante 8 1.194 against 1.064), and six
   Economy copies multiply gap 13's late-run money six times; expected to come back with gap
   13's fix, which also lowers the money in the kept side's mix, so not shown, and a fix that
   counts nothing past the win may read it close rather than play, which agrees with their play
   too: the outside review, 2026-12-06) and
   `skip_or_play_this_ante_lost_both_ways_plays` (three Doubles copy a Juggle Tag: +12 hand size
   at the boss, 38% against nearly none playing; they played and lost there). Each copy of a pack tag opens its own pack (tag.lua
   `Tag:apply_to_run`, read 2026-11-17 for a289c0d; the owner's saves show the packs). Left: the kept
   tag valued at the ante it would come (a `LongRun` from there) and its chance from the
   advice's own verdicts at the blinds ahead; a Double not copying a Double, and several Rare or
   Uncommon Tags against a shop's joker slots, not read in the Lua here. The general fix stays: a tag's effect
   as a `Gain` for the round it acts on (through the one measure, gap 16).
   Since 2026-11-17 a skip whose tag skip-or-play doesn't value gives no verdict (gap 39; the
   bot plays). The edition tags and the Coupon, Orbital and Top-up Tags are queued; the D6,
   Voucher, Boss and Standard Tags aren't: the owner never skipped for them in 451 saved blind
   selects with a choice (offered 18, 19, 30 and 10 times).
   The tags that change a shop act in events (tag.lua `Tag:yep`). Entering a shop saves after
   those of the Rare, Uncommon, D6, Voucher and Coupon Tags (game.lua `Game:update_shop`; an
   edition tag on an ordinary card acts after it, read by `apply_pending_edition_tags`), but a reroll saves before the new row's Rare, Uncommon
   and edition tags act (button_callbacks.lua `G.FUNCS.reroll_shop`; a Rare or Uncommon Tag is
   still held at a reroll only when there were more of them than the row's slots): since
   2026-10-31 such a save is read as the game leaves it, the tag's joker free and the tag gone
   (`save::apply_pending_store_tags`, beside `apply_pending_edition_tags`). The bot's snapshot
   used to be written at once, mid-way through those events (BAVANG01 held two Rare Tags and
   was shown The Order $8 and Blueprint $10, both free a moment later); its `save` now waits
   until no blocking event is queued, as the live mod's file does (tools/botrun.py, "needs"). Not read: the
   advisor-live mod writes after 3 s of events anyway (`ADVISOR_BUSY_T`), so a shop entered
   with three or more tags acting can show the page some of them half done; and the money's
   walk prices the rerolls after Chaos the Clown's free ones from the base cost, not a D6
   Tag's $0 (`money_value_with`); a run continued from a reroll's save shows a Rare Tag held
   whose card stays at full price, read as free.
22. **A joker bought or sold during a blind doesn't change that blind's hand size or discards.**
   The game changes them at once (card.lua `add_to_deck` / `remove_from_deck`:
   `G.hand:change_size`, `ease_discard`; hands only from the next round, through
   `round_resets.hands`), but `advise::apply_mods` applies a joker's hand size, hands and
   discards only to rounds not yet started, so selling Juggler, Troubadour or Turtle Bean (or
   Stuntman, Merry Andy, Drunkard) mid-blind is valued as if the round in play kept them. Rare
   (most joker moves are in the shop). The general fix: `apply_mods` on the round in progress
   too, with hand size and discards, not hands.
23. **A reroll doesn't count the shop it replaces; two jokers on screen are bought together as
   one option only in the shop, with what's left below.** Since 2026-12-05 each two jokers on the
   shop's screen the money pays for are one option (`pair_sims`, `pair_options`), valued on the
   board both leave as one joker on offer is: this ante's blinds and hardest round and the next
   ante's boss simulated with both, the long run with both (`LongRun::long_of_pair`; on a full
   row against your board with those sold and typical finds in their places, as a swap's), the
   money's walk from the board they leave (`BoardChange::pair`); one joker beside the
   projection and the other in the option's slot, a joker the runs use up in the option's (so
   the typical find takes its place, as a single's; with both used up the other's place is an
   empty slot's stand-in, a heuristic), the money's spare split decided on the board with both
   (`spare_to_events`); each joker's own notes on the row. Where they need room, every set
   of your sellable jokers whose sales make it (a perished one always among them) is raced as a
   joker's swaps are (`swap_rounds`), the leader kept and the sets it can't tell from it named.
   The steps: the first bought is the one whose price the money held pays first, each sale made
   right before the buy it makes room for, the one that pays more first; the option's `key` and
   sale are the first step, `then` the second. Simulated once a shop, valued on each long run the
   ranking reads (the first ranking's and the one past the cap). Until then a pair was bought only
   where one of the two ranked first alone, the ranking redone after each move.
   Measured before the fix (0eb1a8a, the fixtures repo's
   `patches/gap23-combo-diag-2026-12-04.patch`, the ranking's own numbers): of the owner's 540
   shop visits, 290 open with two or more jokers on screen; the owner bought two off one screen in
   15, and the advisor's own path (top pick taken, the shop ranked again), followed on 8, reached
   the same pair in 6: Blue + Green Joker (2BTAA2XK a2-r2, fixture
   `shop_pair_blue_green_after_wily`), Swashbuckler + Golden Joker, Green + Golden Joker, Green
   Joker + The Tribe, Turtle Bean + Clever Joker, Photograph + Wrathful Joker. Both misses were
   full rows: I6XKKH65 a2-r3 (5 of 5 jokers, $8; Photograph, rental $1, and Hanging Chad, eternal
   $4; the Mega Buffoon Pack first, ×1.62 over leaving) and GA74B7U3 a5-r12 (Abstract Joker for
   Hallucination first, then Gros Michel for Hanging Chad tied with leaving). Since the fix,
   I6XKKH65 a2-r3 ranks Photograph + Hanging Chad (selling Marble Joker, then Chaos the Clown)
   first, ×2.22 against the pack's ×1.49, as the owner played it (fixture
   `shop_pair_photograph_hanging_chad_full_row`, its expectation on the owner's play; the ×2.22
   counts Chaos the Clown's free reroll after it's sold, (c) below, by how much not measured). How often a pair ranks first: of the owner's 2,027 saved shop
   screens, 343 (162 visits) show two jokers the money pays for; on the 34 checked (the 33 of
   the 144 judge shops that do, I6XKKH65 a2-r3 among them, and LK1JWUX3 a3-r4) a pair is in the top
   three on 10 and first on 3, all three judged (`shop_judge`, 24 trials a policy, to the next
   ante's boss): RB51DNGQ a3-r6 Green Joker + The Tribe (selling Half Joker) over Green Joker
   alone, BETTER +0.077 ± 0.028; I6XKKH65 a2-r3 over the Mega Buffoon Pack +0.019 ± 0.045,
   within (not yet a reliable reading: the pair sells Chaos the Clown, whose free rerolls the
   judge plays by a rule not yet read in the game source, the parked card "The shop judge's new
   play checked with the game"); EH6FFRAK a5-r10 Reserved Parking + Zany Joker over Reserved Parking alone +0.000
   ± 0.000 (the judge's policy buys Zany Joker after Reserved Parking anyway). LK1JWUX3 a3-r4
   (Banner and Mime, both Negative) still ranks the Mega Arcana Pack first. The owner, on the
   three: bought both on RB51DNGQ (Half Joker sold) and I6XKKH65 (Joker and Chaos the Clown sold,
   not Marble Joker), neither on EH6FFRAK. After the pair's first step the shop ranked again
   (fixtures repo `patches/gap23-combo-diag-2026-12-04.patch`, 300 sims, 2026-12-05) puts its
   second first on I6XKKH65 (Hanging Chad for Chaos the Clown ×1.88, the pack ×1.31) and
   RB51DNGQ (The Tribe for Half Joker, tied with the Spectral Pack), tied with leaving on
   EH6FFRAK (Zany Joker), so following the top pick one screen at a time mostly reaches the
   pair already. The shop judge plays a pair
   (`sell:x+joker:a+sell:y+joker:b`, gap 17's "How the picks were judged"); before the fix it put
   the owner's pair on I6XKKH65 a2-r3 −0.068 ± 0.028 below the Mega Buffoon Pack (12 trials, to
   the next ante's boss; mostly the "cap" policy, why not traced; not a reliable reading, gap
   17's paragraph says why).
   What's left (the parked card "What's left of gap 23"): (a) neither joker of a pair is one the
   money's walk may later sell for a find (`BoardChange::added` none, a heuristic labelled in the
   option's note), so the walk reads a pair low where a later find would beat one of them, and
   neither is valued at least at what selling it later for a typical find gives, as a single
   joker is (`floor_for`; both read a pair low, the safe direction); (b) a
   swap's money left (`money_after`) leaves out its sale's money, a single swap's as a pair's;
   (c) the money's walk counts Chaos the Clown's free reroll from your jokers even on an option
   that sells it (the walk reads `run.jokers`), so I6XKKH65's ×2.22 reads high, by how much
   not measured; (d) not tried, each said `not modelled` in the analysis's heuristics: a
   perishable joker in a pair (its fall-back plan is `held_for`'s, which a pair's long run
   doesn't read; said on its own option where the money and room would pair it), three jokers, a pack's picks (Mega Buffoon's
   two), a pair bought on debt (Credit Card: each step's price within the money held), a sale
   before the first buy where a free slot would take it (the steps sell only once no slot is
   free), and an over-full row; (e) the reroll after the buys, and a reroll's worth against the
   shop it throws away (on 9 of the 104 first screens of two the money pays for it ranks first;
   on one, A7LD1T91 a6-r15 at $94, a joker on screen ranks above leaving: Popcorn for Business
   ×1.043 below the reroll's ×1.052); two jokers that change a card each round (DNA) each count
   their factor measured alone, multiplied (a heuristic); (f) `LongRun::past_reached` (the money past the cap's
   find) counts each joker on offer, not a pair; (g) the bot carries out only a pair's first
   step and analyses again, which reaches the second on the three checked but tied on two (the
   card "The bot buys both jokers of a pair").
24. **A Stone card's rank and suit are shown and used, though the game hides them.** The game
   draws no front on a Stone card and its tooltip names only the enhancement (card.lua
   `Card:draw`: `ability.effect ~= 'Stone Card'`; common_events.lua `generate_card_UI`), but
   the save keeps its `base`, so `state` prints `7♥ [stone]` and the analysis can use it. In
   play the front does nothing: `Card:get_id` gives a random negative id (no rank: no pairs,
   straights, faces, Raised Fist) and `Card:is_suit` is false for every suit, flush or not, so
   a Stone held in hand breaks Blackboard whatever its hidden suit (the engine already does
   this: `engine/hand.rs` `is_suit`). Its seal and edition do act and are visible in the game:
   Red Seal retriggers and Purple Seal makes a tarot on discard (`Card:calculate_seal`), Gold
   Seal pays $3 when scored (`Card:get_p_dollars`), Blue Seal makes a planet at the end of the
   round (`Card:get_end_of_round_effect`); none of them checks for Stone. The front matters
   only when the Stone is taken off or copied: Vampire (`vampired`, then `get_id` gives the
   base rank), a tarot that sets another enhancement, Death, Cryptid, DNA; Strength and the
   suit tarots change the hidden front as they would a visible one. Where the advisor leaks
   it: the state and the page show the front (in Best play's cards and its "Arrange your
   hand" order too, where an instruction names a card you can't find), and code that
   counts suits or ranks over the
   hand and deck counts Stone cards' hidden fronts (to be audited). What the player knows
   depends on how the Stone was made: The Tower on a card you chose, you saw (raised in play
   2026-10-11: Anaglyph Deck run 2BTAA2XK, the 7♥ in
   hand turned Stone during the Ante 4 Spectral Pack, shown as `7♥ [stone]` at Ante 5); one
   Marble Joker adds is a random front over all 52 (card.lua: `pseudorandom_element(G.P_CARDS)`),
   never shown (the simulated rounds' own, since 2026-10-27 `Board::at_blind_set`, are all A♠: a
   fixed lean to Spades in whatever counts fronts, until this gap's fix), and so are Stones from
   Standard packs; a deck can hold both kinds. The save
   doesn't say which, and the advisor reads every front today, so with several Stones it
   "knows" the ones you never saw too. The history can tell them apart: a card keeps its
   `sort_id` through saves (card.lua `Card:save` / `Card:load`; `save.rs` doesn't read it yet),
   so a Stone whose `sort_id` the history saw as a plain card was seen by the player; one it
   never saw that way (made while the page wasn't running, or pruned) counts as unknown. This is
   the rule face-down cards already follow (178249c: shown as face-down; planned around only as
   what they could be since 2026-11-01, gap 25),
   which didn't cover Stone fronts. Knowing a Stone's front isn't knowing which Stone you
   drew: Stones that look the same (same seal and edition) can't be told apart on screen once
   shuffled, so the `sort_id` must not say which one is in hand. A Stone you drew is any of the
   look-alikes it could be (one known 7♥ and one unknown: half 7♥, half one of 52), and only a
   Stone that looks different from the rest keeps its own front. The general fix: a Stone's front is
   known (seen before it turned Stone) or unknown (one of 52, uniform); the display shows a
   Stone as what it could be ("Stone (was 7♥)" only when no look-alike could be it, else
   "Stone (?)" or "Stone (7♥ or ?)"), and the analysis never
   reads an unknown front: where it matters (the moves that take Stone off or copy it), it's
   valued over what it could be, as other random effects (gap 3). What it costs in play
   (2026-10-11, run I6XKKH65, Ante 4 Big Blind, Hanging Chad): Best play's order was "A♠
   Q♠ [stone] 10♣ 10♦ 9♥", the Stone first among the scoring cards so Chad retriggers it
   (+100 Chips, 8,280). The owner saw no Q♠, only a Stone, played the hand as it sat, Stone
   last, and the 10♣ got the retriggers: 4,600, and the round's chance fell from 99.8% to 84%
   on that one hand. So the display fix covers instructions too: a Stone is named as a Stone
   in every card list and order the page gives.
25. **A few places still read a face-down card as the card it is.** Since 2026-11-01 a
   face-down card is any card that fits everything you can tell of it: its place in both of the
   game's sorts among the face-up cards (`model::sort_bounds`, the bounds `hand_labels` names it
   by: the game sorts face-down cards by their real key and only reorders, cardarea.lua
   `CardArea:sort`, card.lua `Card:get_nominal`, so a card raised before a switch can be followed
   to where it lands), the face-down cards' order among themselves in both sorts, and the boss's
   rule (The Mark turns down only face cards, blind.lua `Blind:stay_flipped`, card.lua
   `Card:is_face`; every card with Pareidolia). They're drawn together from the unseen cards (the
   draw pile and themselves; `sim::Hidden`): once for the stand-ins the analysis reads
   (`advise::face_down_drawn`, also whatif's round in progress and the player bench's live
   rounds) and anew in every simulated round of the blind in progress, from a seed of the round's
   own, so every move tried on round i meets the same cards (`sim::deal_hidden`). The draw goes
   card by card in the rank sort's order with backtracking, then redraws each card given the
   others (the register's `HIDDEN_TRIES`, `HIDDEN_SWEEPS`): close to every set that fits being as
   likely, not exactly; a round's draw is made once and met by every move tried on it. Best play tries every play and discard with them (`sim::all_plays`,
   `all_discards`; `blind_moves`, its cut by the rank order, and the "never planned around" mask
   are gone, and an all-face-down hand is one more case), so a play that rests on what the sorts
   pin (the suit for a Flush) comes out sure and one that hopes for a rank is averaged; such a
   play shows the hands it makes, likeliest first, and its lowest to highest score over 64 of the
   draws (`play.rs` `SHOWN_DRAWS`; `score` and `sure` its lowest); a face-up play that keeps one
   held still shows the stand-in's score and `sure` (gap 25 (g)). Measured on the states from
   play (the snapshot at this change against 0b4af1a, 2026-11-01): `house_facedown_spades_flush` (run 1RVL49LQ, The House, K♠ ? ? 6♠ 5♠ 4♠ 3♥ 5♦ 2♦ by
   suit) plays the Flush, 43,018 to 46,488, where it played a Pair of 5s to dig (12,127; its
   chance 0.3% → 5.5%); `mark_facedown_spade_kept` (run Q84UC3NR, The Mark, ? 9♠ 8♠ 4♠ ? 9♥ 2♥ ?:
   the leftmost a J, Q or K of spades) keeps that spade (since 2026-11-03 it throws it, inside a tie: the fixture below), using The World first (the blind's odds 32% → 99%, Best play's own chance 70% → 99.8%: Photograph and Hanging Chad want the
   face cards The Mark hides, which could never be played before; the owner won it with 3 hands
   left). A tarot can go on a face-down card, as in the game (the owner used The World on that
   K♣): the move is valued over what the card could be too. Its card effect and the places it
   goes on (`consumable::apply`, `sim::effect_on`) are done to the cards each simulated round
   deals there, in Best play's "use it first" moves (`RoundStart::changes`), in the held
   consumables the simulated player uses later (`sim::Use::at`, turned into the round's own cards
   by `uses_on`) and in the tarot's own odds for this blind; Death copying a face-down card,
   Cryptid's copies of one (face up, as the game deals them, (h); their places at the hand's end, Best play's moves listed on the hand
   it leaves, the deck's count grown by them: `Use::apply`), Sigil's suit and Ouija's rank are done
   on your whole hand alike. Which card it goes on is chosen over the draws too (since
   2026-11-03): the hands the blind's first simulated rounds meet (`sim::hidden_hands`) give
   each face-down card a deck card it is in each draw, and a target set holding one is raced on
   the deck projection with each round on a draw of its own (`LongRun::deck_rounds`, on the same
   rounds as every other set; its income over all of them; the register's `TARGET_DRAWS`),
   counted once and ordered by what's drawn, a face-down card a target when one of what it could
   be can take it (Aura: one without an edition; a draw where it can't leaves the deck as
   it is, `drawn_apply`, and a simulated round where the card dealt there can't take it is played
   without it, `sim::effect_on`); the pick's odds this blind and next ante, and the decks it
   leaves for By Ante 8, are its first 8 draws' average. Sigil and Ouija, on your whole hand
   (`consumable::hand_outcomes`: 4 suits; 13 ranks and −1 hand size this blind, next ante and in
   the projection's round with the Blue Seal planets it costs, `TarotValue::round`), and the
   destroyers' random cards (Immolate, Familiar, Grim, Incantation) take their outcomes each on
   one of the draws in turn; a target set of a hand you'd hold (a tarot you can't use now) is
   valued this blind by the deck it leaves, never put on your hand's face-down cards. Nothing in the choice reads the card it really is (a test swaps a face-down 9♠ for an
   8♠ or a 9♥ the sorts can't tell apart: the same targets, values and moves). Every card effect
   on your hand but those that destroy cards in it (The Hanged Man, Immolate, Familiar, Grim,
   Incantation: their this-blind odds still a fresh round with the deck they leave; since a round
   in progress can start short, `RoundStart::short`, their fix is the cards taken from their
   places in the round's hand, which then waits for its next draw: queued) is now valued this blind on its places in the round's hand (`sim::effect_on`), as
   Best play's move with it is, so the cards keep their order and debuffs (before, the tarot's
   odds took your hand from the deck: no card debuffed). A card whose suit, rank or
   enhancement a consumable changes takes the boss's debuff on what it became, as the game sets
   it again (card.lua `Card:set_base`, `Card:set_ability` → blind.lua `Blind:debuff_card`: The
   Star's diamonds free under The Club, The Lovers' Wild card debuffed under The Goad, The
   Tower's Stone card freed under The Plant, an enhanced card freed under The Pillar, as
   `set_ability` clears its `played_this_ante`), and Death's copy the copied card's (common_events.lua
   `copy_card`), in one place every card changed in a blind's hand goes through
   (`sim::debuff_after`: Best play's moves, the consumables the simulated player uses, a tarot's
   odds this blind); a deck a consumable changes before a fresh round has its debuffs set as the
   blind is (`Board::debuff_cards`, from `at_blind_set`). The cards
   worth drawing are the draw pile's and the face-down cards' together, as the game's deck view
   counts what's still to come (UI_definitions.lua `G.UIDEF.view_deck`). The game flips a card it changes face up and
   back (card.lua `Card:use_consumeable`), and a card turned up loses the mark of one drawn
   flipped (`ability.wheel_flipped`: set by cardarea.lua `CardArea:emplace`, cleared by card.lua
   `Card:flip`), so the save reads a card as face down only while it has that mark (`save.rs`):
   one you've seen is the card it is. What's left:
   (a) done 2026-11-03: the simulated player can't see a face-down card either
   (`sim::decide_unseen`). At each of its decisions with one in hand it decides on 4 draws of
   what they could be (`UNSEEN_DRAWS`, a budget): what both sorts show of them among the cards
   in hand then, their order among themselves and the boss's rule (`Hidden`, built anew from the
   hand), from the unseen cards (the pile and themselves, the pile it decides with being what
   that draw leaves), each played as if seen, and it decides by the draws: since 2026-11-07, where they disagree
   and not every draw has a sure win, by the policy's estimates summed over them (below), else the
   decision most of them make (the first draw's on a tie); its consumables used on the cards as they are (`decide_step`: the
   consumables, the finish, playing on, the policy). The oracle (the history judge's and the
   player bench's) can't see them either: since 2026-11-06 it searches outside the draws, never
   inside one (`oracle_unseen`: except where every draw has a win on the table, as on a hand you
   see it stays out of a win, the vote's pick against the other draws' picks and its own alternatives,
   `oracle_alts`, on 4 fresh draws, `ORACLE_DRAWS`, each played first on futures that draw the
   face-down cards anew, `RoundStart::hidden`, as Best play's first move is valued; before, it
   searched inside each draw, seeing that draw's cards and sharing the vote, so the history
   judge's verdicts on face-down states before and after aren't comparable). It weighs more
   alternatives there than on a hand you see (each draw's structure differs) with the same
   paired test, so a noise pick is likelier: that makes it weaker, not stronger, and pulls the
   gaps measured below toward zero. Where it starts from differs too: on a hand you see, the
   policy's play without its growth look-ahead (`spare_instead`), on a face-down one the vote's
   whole decision. Before, it played them by what
   they were in its round, which leaned Best play toward moves that leave face-down cards in
   hand, and dug an all-face-down hand blind by the rank sort (rule 2's bend, gone). Measured
   (this change against eec32af, 2026-11-03): the player bench's live boards (200 rounds, within
   noise: a point's standard error about 0.7 to 1.7) The House with Burglar 99.5% → 98.0% (−1.5,
   not significant, the way a vote that plays one draw's pick on an all-face-down hand would go), the
   spades-Flush House 5.0% → 5.0%, The Mark 99.5% → 99.0%, the oracle within 1.0 ± 0.7 of the
   player on each, which says little: the oracle searched inside each draw, sharing the vote, and the
   boards are near sure or near hopeless (measured since on boards at a mid target, against an
   oracle that can't see either: below); every other board's win rate unchanged (none holds a face-down card); a
   round there 2 to 4.5 times as slow, and a full analysis of a face-down screen about twice as
   slow (the history check's, on a loaded PC: 7JR7ZTZ6 a7-r22 45.8 → 91.6 s, FHEJG3QR a2-r4
   5.9 → 13.6 s, 35K1TYBU a2-r4 0.5 → 1.9 s). Since 2026-11-06 the vote stops drawing once the
   draws left can't change its winner, using no consumable and one action (`unseen_settled`,
   `vote_settled`; not where a consumable wins, as what's decided after it is seeded from the
   draws' stream past the last draw; never for the oracle, which weighs every draw's decision):
   the same decision, on
   about 2.6 of the 4 draws on a built 14-card all-face-down House hand, where the vote had taken
   three quarters of Best play's time (its analysis' output identical with and without the stop;
   Best play 307 → 196 s; on 16810dd's two-step vote 323 → 200 s, the output again identical
   with and without it, the full analysis too). Snapshot: only the three
   face-down fixtures moved, each pick within its tie band (below); the history check: of 135
   saved states 4 hold a face-down card, and 1 pick moved (7JR7ZTZ6 a7-r22, The Mark: a blind play of a face-down card for a
   discard holding it, −0.55% ± 0.16%, a tie by the 1% margin, by a judge whose oracle decides
   in the same draws, so it half judges itself); 35K1TYBU's House hand (a2-r4) still plays one
   card blind, so the lean reasoned before (toward moves that keep face-down cards, which took it
   from 5 cards to 1 on 2026-11-01, a tie then) doesn't show there.
   The vote measured (2026-11-06, on 0298fe3 with the bench's live face-down boards also at the
   target the player wins half the time, `half_point`, against the blind oracle; 200 rounds, 24
   futures per alternative): The House with Burglar (target 32,088) player 53.5%, oracle 59.0%,
   gap +5.5 ± 2.5 (about 2 standard errors); The Mark (33,822) 44.0% / 48.5%, +4.5 ± 2.5 (not
   significant); the spades-Flush House (95,313)
   50.5% / 50.5% (nothing to weigh); at their real targets within 1.0 ± 0.7 (The House +0.5 ± 0.5, the spades-Flush House +0.5 ± 1.3, The Mark +1.0 ± 0.7; the same with the oracle's fixes after review). Valuing each draw's
   decision over the draws instead (each decision with its consumables played first on 8
   futures that draw the face-down cards anew, the player playing on by the vote, the best mean
   played; only where the draws disagree and not inside a future) was tried and not kept: on
   1,000 rounds paired against the vote at those targets The House +5.3 ± 1.7 points, The Mark −1.5 ± 0.7, a loss (16
   futures +7.7 ± 1.7 / −0.5 ± 0.6; the paired pick of `paired_pick` +2.7 ± 1.0 / 0.0 ± 0.3;
   valued only when no decision has more than half the draws +3.8 ± 1.7 / 0.0 ± 0.4), but a
   House screen's full analysis went from 77 s to 1,116 s (16 futures 2,193 s; only when the
   draws split 1,006 s) and The Mark's from 49 s to 124 s (the replay snapshot of each fixture
   alone, release build, one run each), as every round the analysis simulates values every
   decision with a face-down card in hand on its own futures. Valuing doesn't close The Mark's
   gap to the oracle (+6.5 ± 2.5 with it, 200 rounds, the oracle before the review's fixes), and
   that board shows about the same gap on a fresh round, where no card is face down (+5.0 ± 2.4,
   one run): likely the policy's on that board (gap 6), not the face-down cards', unverified.
   Since 2026-11-07 the choice is valued over the draws by the policy's own estimates
   (`policy_estimates`, a heuristic, the policy's: the values its decision weighs, from
   `policy_core`, the decision's own body): a play at its own cards' average now, as played,
   then a later hand played on each hand after (the same for every play: the cards held stand
   in for the ones drawn); a dig (a discard, or a junk hand) at the better of playing on from the
   hand it leaves and the plans it keeps whole, chased from it on the board it leaves (screened
   as the decision screens them: the best of a family, `AIM_FINALISTS`; the cards held for their
   value beside the plan held back), but not by the decision's on-pace rules (`eligible`,
   `ON_PACE_MARGIN`), which decide whether to start a dig, not what a dig made is worth
   (measured: applying them lost 1.0 to 1.3 points of round wins on The Mark's boards and won
   0.4 and 0.5 on The House's and The Wheel's 4-hand, 3-discard boards); on the
   round's last hand the score still needed times the chance to reach it (in points where
   nothing reaches it on any draw, as the policy weighs it there). So on a hand it sees, the
   policy's own decision is valued at least as high as playing its best play, and that play as
   playing on counts it (tested on eight hands; not in general where a discard costs the jokers
   something, Green Joker's Mult, as the decision then charges playing on and the estimates
   don't). Where not every draw has a sure win (a finish, or a best play that surely reaches the
   score: the policy's own test, with goals or without; the oracle's gate stays the finish, as
   on a hand you see; valuing only where no draw has a sure win lost up to 2.9 points on the
   boss boards, none on two of The House's), none used a consumable first, and they disagree,
   each draw's action is scored on every draw and the one with the most in sum is played (the
   vote's order on a tie). No
   futures, and no hand searched again: each draw's estimates take what its decision's search
   of that hand found (`HandParts::with`, since 2026-11-09; before, about one more policy
   decision a draw, 12% of a big face-down hand's analysis). The vote's early stop now waits for the draws so far to agree
   (two alike of four: a budget, as the later draws' dissent isn't valued). Against the vote, on 4,000 paired rounds a board (2026-11-07): every face-down board gains or holds; live-mid The House +6.9 ± 0.9 points of round wins, The Mark +3.0 ± 0.4; the boss boards +0.9 to +4.7 (The Mark +3.0 to +4.7, The Fish +2.3 and +3.1, The House +0.9 to +4.5, The Wheel +0.9 to +1.4; The Fish with one hand never has a card face down). A full analysis of the three face-down fixtures 20–28% slower (53 → 68 s, 30 → 36 s, 36 → 45 s; one run each).
   Scored on 8 draws (4 more drawn for the valuation only; measured on a first version that
   valued a dig on every plan it keeps, chased or not, and a play at the best play among its
   cards): +0.4 points on average over 4 (The House +0.9 ± 0.5), within noise, at 1.5 times the
   player's cost: not kept. Futures only at a round's first decision, shared, weren't tried: under
   The House that decision is Best play's own (its rounds start after the move it tries), so
   they'd move only the bench and a fresh round's odds. The gap to the oracle on the boss boards (400 rounds, about ± 2 points a board): +7.3 → +6.4 points on average, live-mid The House +4.8 → +2.8, The Mark +9.8 → +8.0; the oracle decides face-down cards the same way and moved too (−3.7 to +5.6 points a board). The snapshot moved only the three face-down fixtures and a shop facing The Wheel: no Best play pick changed (the moves listed beside it, tied with it, changed; the pick on The House's all-face-down hand from 98.8% to 99.1% of its rounds won), and in the shop the second and third options (Blackboard, a Jumbo Celestial Pack, 1–3% apart) swapped and Blackboard's sell moved from Obelisk to Drunkard, both before and after one of three sells "as good". Of 120 saved picks facing these bosses 20 moved: 1 BETTER, 2 WORSE, 2 tie, 15 unclear, none lost; the two WORSE are one hand under The House saved twice (−1.0 ± 0.5%: The World before a three-card discard → a five-card discard), where Best play ties its top moves at 99.5–99.8% won and the old code also picks a discard without The World on another seed: one state, about 2 standard errors, consistent with noise but not shown to be (the judge's oracle and the tie band decide face-down cards the same way: they half judge themselves). A bend of rule 3
   ("Anything worth having beyond winning goes into `RoundGoals` and `sim::Outcome`") for now:
   the actions are ranked in points, so a draw's decision made for what else the round is worth
   (a discard that pays, a play that grows the jokers more, `spare_instead`, a card that pays at
   round end kept, a finish) is weighed without it, and a sure win in some draws is valued in
   points like any play (a discard that keeps its cards ties it there), and as the sum is of
   points, uncapped off the last hand, one draw's big score can outweigh the others' sure wins; a discard that keeps the
   best play ties playing it and the vote decides, but a growth play can be outranked (the face-down
   choice valued by `RoundGoals` not queued, the owner's call 2026-11-09, as measured small: a draw's decision made
   for the goals is outranked in at most about 3 decisions in 100 rounds on goal boards under
   The House, The Wheel and The Mark, and a cap on the points, in every draw or only in a draw
   whose hand holds a sure win, lost: the 2026-11-07 passage). What's left of it: the estimates are the
   policy's, with its gaps (gap 6: a fallback discard's draw isn't valued, so it ties playing
   on), a dig another draw made is credited the draws of each plan's full dig however few cards
   it throws (`chase` draws as many each dig: on the policy's own dig they're the same), and only
   the draws' own
   decisions are candidates; where every draw has a sure win or a consumable leads, it's
   still the vote; what a card seen earlier in the round showed of them (one played since) isn't
   remembered, so the player knows less than you could; each draw's decision, and its estimate,
   is still made with that draw's card known in its own look-ahead (the chase, playing on), which
   deciding over the draws eases but doesn't cure (the lean toward keeping a face-down card:
   valued on each draw as the card that draw has). The cards the simulated game draws are dealt face down
   where the boss turns them down (since 2026-11-06: `Board::stays_flipped`, blind.lua
   `Blind:stay_flipped`, in every simulated round and in the look-ahead's futures,
   `outcomes_after`): The House's first deal (no hand played and no discard used this round:
   the hands' `played_this_round` and `discards_used`, so a fresh round's whole first hand),
   The Mark's face cards (a debuffed one too, every card with a Pareidolia that isn't
   debuffed), The Wheel's 1 in 7 (times `probabilities.normal`, rolled on a stream of the
   round's own so its other draws stay as they were) and The Fish's draw after a play
   (`BlindRules::prepped`, set by `Board::after_hand` as `Blind:press_play` sets it, cleared by
   every draw as `Blind:drawn_to_hand` does, and as a won round ends); each such card is then decided over as any
   face-down card is (above). Before, every card was dealt face up, so those draws
   were seen. Measured at the change: on the player bench's boss boards (one per boss, its
   targets set where every card was face up, 16810dd; 1,000 rounds) the player's round wins
   fell from about 50% to 39/38/38% on The House (4 hands and 3 discards, 4 and 1, 1 and 3),
   25/28/42% on The Mark, 40/39/44% on The Wheel and 20/16/51% on The Fish (one hand leaves
   no draw after a play), and its gap to the oracle (which can't see them either; 400 rounds)
   from +3.3 to +6.5 points on average over the 12 (The Mark with one hand +4.0 ± 1.2 → +13.0
   ± 2.1, The House with 4 and 3 −0.8 ± 1.5 → +6.2 ± 1.8): the vote's cost, now paid in every
   round under these bosses, and the reason a valuation over the draws matters more (queued).
   So the chances the advisor gives under these bosses now lean low by about that gap, where
   before they leaned high (the player saw cards no player sees); which error is smaller is
   unmeasured (`calibration.jsonl` holds 10 rounds against these bosses).
   1,000 fresh rounds cost 4 to 10 times as much (The House with 4 and 3: 94 → 866 ms).
   (Measured against 16810dd, before 49e786a's early stop of the vote, which makes the same
   decisions; the four boards' targets were then reset to about 50% on this change.) A full
   analysis (release build, one run each, 49e786a → this change): in a blind under The Fish
   24.0 → 25.7 s, under The Wheel 13.4 → 14.0 s; a shop facing The Fish 21.2 → 26.0 s and
   facing The House 8.5 → 21.0 s (there every simulated boss round deals its whole first
   hand face down, so each of its decisions is a vote). The snapshot moved 4 fixtures, all under these bosses: `mark_facedown_spade_kept`
   keeps its face-down spade again (its expectation back from pending: the reference search's
   pick keeps it on seeds 42 and 43, rank 1 and 2 of 872, and throws it on 44, rank 6, 0.67% ±
   0.29% below the best, where the reference's best throws it too: two seeds of three, so
   mixed, not robust), the 3 others numbers only (a shop facing The Wheel: the boss's chance 58%
   → 49%). The history check on 120 saved states facing these bosses: 44 picks moved, judged
   (its oracle plays the same face-down game, so it half judges itself) 5 BETTER, 15 ties, 24
   unclear (the three most negative rerun on 1,600 rounds: −0.58% ± 0.35%, +0.85% ± 1.04%, a
   tie), none WORSE; its quick pass 1.75 times as slow over them. The parity tier can't see it
   (it compares the board's steps, not a deal). Not modelled: X-ray Vision's flipped cards
   (gap 25 (e)). A hand short since its last draw (a consumable that destroyed cards:
   `RoundStart::short`, set where a round in progress starts from the save, whatif's too, and at
   each simulated decision) makes its next move as it is, and the draw after that move fills it,
   by the boss's state then (since 2026-11-08; the game draws only after a play or a discard,
   game.lua `Game:update_hand_played` and state_events.lua `G.FUNCS.discard_cards_from_highlighted`
   leading to `G.FUNCS.draw_from_deck_to_hand`, at once only into an empty hand, game.lua
   `Game:update`, or for a hand size raised, cardarea.lua `CardArea:change_size`). Before, the
   round and Best play's line filled it first: the move held cards it doesn't have, and under
   The House they came face down where the game deals them face up. The snapshot moved only
   `psychic_kings_zero_score` (The Hanged Man's 6 cards of 8 under The Psychic: still a play
   that scores nothing, K♠ K♣ → K♠ 3♥ inside a tie of three; against the reference search the
   picks on seeds 42-44 are 0.48% ± 0.17%, 0.44% ± 0.27% and 0.00% below the best, each a pass;
   all three seeds' best a King play); the player bench can't see it: every board but one
   starts with a full hand (the try below ran with this change in: its House boards and boards
   without such a boss, 8,000 rounds each, didn't differ in one round), and the fixture's own live round is won in every
   round before and after (8,000 rounds; the oracle's 200 too). The history check on the 17 saved
   states with a short hand (none facing these four bosses; 3 under The Serpent, whose 3-card
   draws aren't modelled): 7 picks moved, none WORSE; 5 tie and 2 unclear, with 1,600 rounds
   for three of the four 400 left unclear (the fourth the same hand saved again). Run
   545MMUWQ's Ante 8 Big Blind (6 cards of 8, every play winning it) holds both unclear and one
   tie: its two decisions now play two cards, 9♣ 7♣ and then, with the 10♠ turned Gold under
   Golden Ticket, 10♠ 9♣, over a Pair of Jacks and kickers. The judge leans to the old picks
   (−0.58% ± 0.19%, tie; −0.75% ± 0.24%, unclear), inside the 1% tie margin, while Best play's
   full pass picks the new one at the second (five plays tied, its money the Gold 10♠ scored):
   unexplained. The Serpent's Q84UC3NR a5-r15 is a tie (+0.38% ± 0.23%). The judge plays both
   picks the new way, so it half judges itself. The policy's own estimates (the
   chase's odds, `draw_odds`, `flush_odds`) count every card a dig draws, face down or not.
   Tried 2026-11-08 and rejected: counting a dug card only where the round deals it face up
   (each dig's chance by `Blind:stay_flipped` right after a discard and right after a play, The
   Mark's face cards never, The Wheel's an expectation over its rolls). On 8,000 paired rounds of
   the player bench's boss boards (win rates; the gap to the oracle not run, the losses deciding
   it) it lost The Mark 8.4 to 8.7 points of round wins (all three
   boards), The Fish 5.2 (4 hands, 3 discards) and 20.4 (4 hands, 1 discard), its one-hand board
   unchanged (no dig follows a play there), The Wheel within 0.2, The House and the boards
   without such a boss unchanged (round for round). Likely why (not measured): a face-down card isn't unseen, both sorts show where it
   falls among the face-up cards (above) and the player decides over what it could be, so a dig's
   face-down cards mostly serve its plan as seen ones do; weakest where the loss was largest (The
   Fish with one discard: a junk hand's 5 face-down cards beside 3 face-up ones). An estimate counting what the sorts pin of a dug card is untried
   (queued). `playing_on` stands the cards held in for the ones drawn, so it doesn't see The
   Fish's face-down draw after a play either (unmeasured). A card a tarot flips face up while it changes it
   (one that sets its enhancement, rank or suit; not a seal, an edition or Cryptid's original,
   card.lua `Card:use_consumeable`) is seen (face up in the
   round, as the save reads it: `sim::effect_on`, and a tarot the simulated player uses later,
   `Use::apply`), and a face-down card is never counted as a card
   worth drawing seen (`RoundGoals::seen_gain`, and the round's own credit the decisions read,
   `note_seen`, since 2026-11-03). A consumable held for a face-down card's place (`Use::at`)
   keeps its effect beside the change of the card a round dealt there (`sim::Placed`, from
   `uses_on`), and while that card is face down it goes back to an effect on the place the card
   has now (`Use::unplaced`), so each draw the player decides on puts it on the card that draw
   has there, and each of the oracle's futures on the card that future deals there; it needs
   every card it reads still in hand, the one it leaves as it is too (Death's right card,
   Cryptid's original: card.lua `Card:can_use_consumeable`; a held Death for face-up cards
   doesn't yet, queued), and a face-down card is never taken for another by what it is. Before, a draw could use it only
   where it put the card it really is. And the player uses first the consumable most draws
   use first, then decides what's next again on the hand it leaves, the cards it changed seen, as
   the game shows them (card.lua `Card:use_consumeable`), not the play a draw chose for what it
   imagined there (since 2026-11-06); (b) done
   2026-11-03 (above: which card a tarot goes on, over the draws); (c) done 2026-11-05: a hand of more than 12 cards
   takes its moves from its structure with face-down cards in it (`sim::big_hand_moves`): its
   plays whose cards can all score, their kickers and the structure's discards (each draw's best
   play kept first) are read on 4 draws of the face-down cards (`hidden_hands` on seeds the race
   doesn't play, so the screen doesn't favour the plays its first rounds suit; a consumable used
   first done to each; `BIG_HAND_DRAWS`), the moves their union, each play's score now its mean
   over them and its kind the hand most of them make. Before, the structure left face-down cards
   out (no play held one), its discards read the analysis' one draw, and a hand of only them took
   every play and discard of its 12 highest by the rank sort, rule 2's bend (gone; it never
   discarded the two lowest of 14). Measured with a scratch test at this change, not kept, on
   built 14- and 16-card House hands, all face down (2026-11-05), each set's best play picked on
   64 draws and scored on 256 others: on 14 cards the old cut's 156.5, the new screen's (8 seeds
   of its 4 draws) 156.5 on 5, 152.0–152.6 on 2, 168.7 on 1; on 16 cards the old cut's 146.7, the
   new 146.7 on 2, 149.3 on 2, 128.9–143.0 on 4 (down to 12% below). Since 2026-11-06 every play
   holding a face-down card is listed too (while 16 draws can rank everything listed,
   `BIG_HAND_LIST_DRAWS`: up to 42 cards all face down; past it the structure alone), and the plays are ranked on
   up to 128 draws (`BIG_HAND_RANK_DRAWS`, as many as 16 million scores on every core allow,
   `BIG_HAND_RANK_SCORES`: 128 up to 28 cards all face down, 65 at 32, 21 at 40, never fewer than
   the 4 the structure and its discards are still read on; the screen with its draws 0.3 s on
   16 cards, 2.2 s on 32, 16 threads): a blind play is worth what it may make (a run of places in a
   suited hand, a Flush on about 3% of draws), which a few draws list or rank only by luck.
   Measured with a scratch test, not kept (2026-11-06), on all-face-down hands (16 cards
   rank-sorted, mixed and suited, 14 rank-sorted) and three boards (no jokers; Joker; BAVANG10's
   Gros Michel, Joker Stencil, Burglar, Blackboard), by a measure without the old one's luck:
   every play's value on 2,048 draws nothing else uses, each passed set judged by the best value
   it holds, against the best of every play (the old measure's best picked on 64 draws and
   scored on 256 carried that pick's luck: the suited hand's 69.6 there was 55.7 ± 2.0 on 4,096
   fresh draws, level with four others). With 4 draws the set held the best, or within 0.7%, on
   the other hands, and 1.5–25% below on the suited hand on every seed (4% or more on most); with 128, the best on
   every seed of every case (kept as a test on the suited hand), at 0.16–0.73 s a screen on one
   thread (4 draws: 7–29 ms); measured on 14 and 16 cards only, where the budget allows 128, so
   a bigger hand all face down, ranked on fewer, may still pass them by luck. Listing every play
   holding a face-down card added nothing measurable over many draws' structure; it's
   kept so what's listed never rests on what the structure's 4 draws happened to make. A
   bucket by the best hand a play makes on any draw, not the most made, was no better. Timed
   (2026-11-06, quick pass, 16 threads) on a built 14-card House hand, all face down (BAVANG10's
   first hand with the next six cards of its pile; Burglar: no discards): at 4428670 (before
   this (c)) Best play didn't finish in 20 minutes (it raced every play of the 12 highest); at
   0298fe3 the pass took 420–469 s, Best play 333–370 s (21,888 simulated rounds, 16.9 ms of
   wall time each, against 14,336 at 3.2 ms with the cards face up), three quarters of its CPU in the simulated
   player's vote (18 decisions a round: 4.5 decisions, each on 4 draws; drawing them 0.5%); now
   272–277 s, Best play 200 s (at 16810dd 413 s and 323 s: the vote's stop, (a); the screen's
   128 draws cost the race nothing
   there), against 100 s and 47 s face up; the full pass 1,565 s without the stop, 1,292 s with
   it (face up not timed). Where the rest goes was split and about half of it cut on the built
   hand on 2026-11-09, every decision the same; on the owner's 70 saved face-down states 5%, their
   slowest still Best play's race, most of its rounds before 512 (gap 1, gap 20); the reference search on the built hand not
   timed again. No saved state holds a face-down card in
   a hand of more than 9 (2026-11-06: of the owner's 6,270, 70 hold one; of the bot's 4,656, 21,
   in hands of up to 8). (h) done 2026-11-07, but for a copy of one kept in hand (Not yet, below): no order, copy, tie
   or stand-in's place is chosen by what a face-down card is. The engine's arrangement (`engine::score`, `Ops::best_order`)
   leaves a face-down card where it sits among the scoring cards (a card that doesn't score
   goes last, as any does) and arranges the face-up cards round it by what they show, choosing as if it did nothing (most cards add only chips: heuristic, in Best play's
   note), and chooses and checks the orders (where the maps aren't exact: Photograph, Hanging Chad, a
   Lucky card's roll), whether to check them included, on passes where each face-down card does nothing
   (`Pass::mask_down`: its own steps skipped, and no read across the cards sees it:
   Photograph's first face card, a suit, Raised Fist's lowest rank, which can move an order, and
   Blackboard, Flower Pot and Vampire's count, which scale every order alike), the order kept then scored on the real
   cards; the simulated player's own proposal (`sim::arrange`, Glass and
   Polychrome last) reads nothing of one either. Before, both put a face-down Glass or
   Polychrome card last by what the round dealt, and the check chose by its real worth; a first
   version asked the real cards whether to check (a face-down King taking Photograph left
   nothing to arrange, a 2 left it to the Queen: the review's case, now a test). A hand holding one with no two face-up
   cards in a part to arrange takes one pass on the real cards, as before. Left: which cards
   score is the hand the real cards make, as in the game, in the check too (the slots it
   leaves free with them). The analysis' hand (`model::fixed_order`: the
   face-up cards by `Card::order_key`) puts each face-down card right after the face-up card the
   game's rank sort shows just above it (the sort button shows that however the hand sits), so
   the stand-ins are drawn at places (and every simulated round deals at places) that don't
   depend on the card's own key; before, a Stone card face down sat among its rank's cards and
   a 2♦ after the 2♣ though the sorts show both in one spot. Cryptid's copies of a face-down
   card are dealt face up, as the game deals them (card.lua `Card:use_consumeable`,
   common_events.lua `copy_card` doesn't copy `facing`, cardarea.lua `CardArea:emplace` turns
   nothing down; `play.rs` `move_hand`; the simulated rounds already did; Death's two cards are
   turned over and back, so the game shows their faces and they count as seen, `sim::effect_on`), and a play
   holding a card each round deals anew (a face-down card, also after a consumable used first changed it,
   Cryptid's copy of one, the card Death turns into one: `play.rs` `drawn`) is shown over the
   draws. Exact ties between moves, Best play's and its fallback's, are broken by the cards as
   you see them (`play.rs` `tie_key`: a face-up card by its key, one dealt anew by its place),
   never by a stand-in's key. Not yet: what you do know of a face-down card doesn't place it
   either (under The Mark it's a face card, which a player would put where Photograph pays
   most); Best play lists a play holding a face-down card as your hand holds it but scores it
   in the engine's arrangement round that card, so "a score is always what the order shown
   scores in the game" (the engine, above) doesn't hold for it until the order is shown; Best
   play's arrange row, a move's given order (`sim::arrange`) and a face-up play's
   score still read the stand-in of a copy kept in hand (with the rest of (g), queued); the
   tarot target race keeps one of two equal sets of face-down targets by the first draw's keys;
   after Cryptid the copies show what the face-down card is, but it's still drawn as unknown
   (the safe side). These are queued together.
   With no face-down card in hand every piece reduces to what it was (the same sorts and keys),
   but the simulated rounds under The House, The Mark, The Wheel and The Fish deal them, so the
   history check ran on the saved states holding one and on those in these bosses' antes. Measured
   2026-11-07 on 4bd48a4 (Windows laptop): the snapshot moved no Best play pick and no option's
   order; The Mark's fixture (`mark_facedown_spade_kept`) lists other lower alternatives, its
   round money 0.904 → 0.834 and a few pool jokers' estimates (its simulated rounds no longer
   arrange by what the face-down cards are), The House's two fixtures change Best play's note
   and a few rescue and pool numbers, one more fixture numbers only, the 21 shop fixtures
   nothing. The history check on the 70 saved states holding a face-down card: 9 picks moved
   (5 moments), BETTER 2 (one discard, a King more, +1.27% ± 0.41%), tie 7 (three exact ties
   now broken by the cards as seen; four in one round another junk play, +0.32% ± 0.22%), none
   worse; on the 237 in a blind of an ante whose boss is one of those four, none in hand, no
   pick moved. Again on 98d7f26 (the face-down choice valued over the draws, (a)): the snapshot
   changed as on 4bd48a4 (no Best play pick); of the 70, 10 moved, all tie (the two BETTER already that commit's pick; three more
   in that round an exact tie, which 9 to discard, now broken by the cards as seen) (the
   judge shares the engine, so it half judges itself). The player bench on the face-down boards: the same but
   for The Mark's live-mid board (player 45.0 → 44.5%, oracle 55.5 → 54.0%, gap 10.5 → 9.5 ±
   3.1; the oracle arranges the same way). The parity tier was skipped: it scores as played,
   never arranged. (d) done 2026-11-04:
   each sort is the one the game would show, cards alike (the same key) in the order they sit
   (`model::sort_bounds`; in a hand you rearranged, taken for the game's tie-break: gap 35), so a
   face-down card's bounds and name never say which card alike it is, and whether the hand sits
   in a sort is no longer asked of the real cards; the
   simulated player's draws (`decide_unseen`, its hand mid-round in no sort) read the same bounds.
   Measured (this change against 4428670, 2026-11-04): of 10,391 saved states (the owner's and
   the bot's) 91 hold a face-down card, and the bounds moved on one (IBGHV1IW a2-r5: a face-down
   5♦ beside a face-up 5♦, "4♥ to 10♦" → "4♥ to 5♦"); the snapshot moved only through the
   simulated player's draws (both face-down fixtures with cards alike in their decks; no Best
   play pick). The history check on all 70 saved states in a blind with a face-down card (the
   usual sample holds 4): 6 picks moved, 2 ties, 2 unclear (−9.4% ± 7.6%, −4.4% ± 2.7%), 2
   WORSE (one House hand saved twice, every card face down: throwing the 4♣ for the 3♥, −1.34%
   ± 0.63%), by a judge that shares the simulated player. A placebo says the quick pass's own
   noise: the base code at seeds 43–45 moves 4 or 5 of those 6 picks, its seed-43 pick on
   GA74B7U3 comes out −3.5% ± 2.1% the same way, and on that House hand its seed-44 and 45 picks
   sit 1.14% ± 0.62% and 0.69% ± 0.53% below its seed-42 one (gap 1); (e) the boss's rule is the only cause of a face-down card
   the draw reads: the X-ray Vision challenge's quarter of cards drawn face down
   (cardarea.lua `draw_card_from`, `flipped_cards`) isn't modelled, and where nothing fits all of
   it (a card turned down for another reason under The Mark, a Pareidolia sold or debuffed since)
   the draw drops the boss's rule first, then the
   order, then the bounds (`Hidden::draw`), said as not modelled in the output (`fell_back`), and
   the simulated player's Verdant Leaf sale (`leaf_sale`, outside `decide_unseen`: no boss turns
   cards down under Verdant Leaf) reads a hand X-ray Vision turned down; (f)
   done 2026-11-04: with no round to simulate (a blind screen whose save names no blind: never
   seen in a saved game, as a hand always has a play to race), Best play's fallback takes, of
   every play (Best play's moves, `moves_of`), the one that scores most on average over 64 draws
   (`sim::hidden_hands`), and shows its hands and score range as the look-ahead does (`play.rs`
   `OverDraws`; a face-up play that keeps one held, its score over them); by score alone,
   labelled, with what the draws had to drop, and the analysis' heuristics carry this note, not
   the simulated rounds' one; an exact tie goes to the fewest cards (a card that doesn't score
   isn't thrown), then as the look-ahead's (`tie_key`, by what you see: (h)); (g) in the look-ahead a face-up play that keeps a face-down card
   held shows the stand-in's score and `sure` alone, though the card held moves it (Baron, Raised
   Fist, Steel cards), and `sure` orders the moves tied with the leader (`wins_now`), so one
   draw's can reorder them; under a consumable used first on a face-down card its name and
   order are of the hand before the change (`move_hand`; since 2026-11-06 such a play, or one of
   Cryptid's copies of a face-down card, is shown over the draws, (h)): the fix takes name, dig, score and
   `sure` from the draws whenever the hand holds a face-down card (`OverDraws`, the draws made
   once per start, not per move), a play counted blind when its cards differ across the draws.
   The hands a
   play holding one makes are shown up to 3, likeliest first.
   Fixtures: `house_facedown_spades_flush` (its `best_hand: Flush`
   restored from `pending_expect`), `mark_facedown_spade_kept` (`best_not_cards: ["#1"]`, new;
   since 2026-11-03 narrowed to `best_use_first: The World`, which every pick uses before and
   after, the owner's line in `pending_expect` on gap 1: before, the pick kept the leftmost card
   on seeds 42–44, 152 to 179 moves within 1% of the reference's best and each pick within 0.25%
   of it; after, it throws it on seed 42 and plays it on 43 and 44, 116 to 136 within 1%, each
   within 0.15% ± 0.27%, while the reference's best keeps it on all three by 0.02% or less: Best
   play's budgeted search picks another move of the tie),
   `house_all_face_down_burglar` (BAVANG10: The House's first hand with Burglar, all face down,
   no discard: Best play panicked there with no move until 2026-10-30, then played the highest
   k by the rank sort, one move per count; `best_played` dropped 2026-11-01, `best_size: 5` kept:
   over the draws every blind play of 3 to 5 cards wins 99.0–99.4% and the reference search puts
   the pick 0.3–1.1% below the best with 36 to 45 moves within 1%, so which cards can't be told
   apart; since the simulated player decides over draws too (2026-11-03) every pick is a play of
   five, on the reference's best or within 0.30% ± 0.47% of it with 10 to 12 moves within 1%,
   seeds 42–44).
26. **A joker added to a board goes in one fixed place, so the jokers' order isn't the one you'd
   pick.** Jokers act left to right (state_events.lua `evaluate_play`), so +Mult before ×Mult
   scores more, and you can reorder them for free at any time. Done outside a blind (2026-11-02):
   every board is valued with its jokers as you'd arrange them, by one step (`order_search`, the
   order advice's search on any board; budgets in the register): your own (the analysis runs on
   that order and maps the jokers' list and every sale's place back to where they sit,
   `analyze`), the board each option leaves, a sale's, a swap's, a pack pick's, a joker Wraith,
   The Soul or Ankh makes, the style outlook's (`Ctx::placed`), and the boards projected to Ante
   8 in every screen (`LongRun::fill_slots`, `Ctx::arranged`: the option, the finds and the
   stand-ins each where it scores most). Found by the owner watching the bot (BAVANG23, Ante 4,
   advisor 0b4af1a): a Blueprint picked from a Buffoon pack sat at the right end copying nothing
   and took Joker Stencil's empty slot, so "sell Blueprint" ranked first (0.323 against leaving's
   0.121) while the order advice put it beside Stencil (×1.91); now leaving 0.208, selling it
   0.084 (`shop_blueprint_sold_unarranged`). In a blind too since 2026-12-13, each play Best
   play weighs with its own copy order on top (gap 37). Left: the order
   is worth a hand's score times the hands the blind's start gives it, not the discards a copied
   Burglar takes, a copy's money at the round's end or what a Ceremonial Dagger eats (it and its
   right neighbour are held where they sit, so a joker added to a board whose Dagger is rightmost
   stays after it, eaten in the game; on such a board the others are searched in the slots they
   sit in, so its order is the listing's: the player's own there) (gap 37); each deal's play is
   chosen in one fixed order, the jokers whose place matters sorted by what they are (chosen again
   in the order found, they moved no order on 735 boards: the register), not in each order tried;
   past 6 such jokers the swaps of two climb from two fixed starts, not every order; a copy's
   moments besides the hand scored (gap 37's "What's left"). Done 2026-12-04: the search reads the jokers, never the
   order they're listed in (plays, ties and the swaps' start on the jokers sorted by what they
   are), so the same jokers listed any way are one board (`Found::valued`; the order advice is
   searched again from the order as they sit, on plays chosen in it, so equal orders keep your
   row but for the tie-break the board valued has too, and a move is named only past the 0.5%
   gate) and an arranged board searched again stays put; every board is valued on the order found, the 0.5% gate only the order advice's "keep the
   order" (no step in a board's value); a joker another acts on as it scores (Baseball Card on an
   Uncommon: `place_matters`, `engine::acts_on_joker`) is moved too, where it was taken as
   order-free (run LK1JWUX3's boards were valued 25-150% apart by how they were listed);
   `whatif` outside a blind arranges both boards the same way (`--as-listed` keeps both as given),
   so `tests/shop_playon.rs`'s judge plays boards as the advice values them, the bosses it reads
   chained too (`whatif::chained`, gap 28: each round's row arranged once, on its jokers as the
   chain starts them before any round is played, the same order on every run; since 2026-12-05);
   the growth
   measure's boards (yours and yours with each pool joker, in a blind too: a projection) and the
   long run's find in a let-go joker's place are placed by the search (the find's two places one
   board but beside a held Dagger). With the gate gone from the
   valuation, a joker that pays at only one moment of the round lost its place: each deal was
   scored as the round's first hand, where Card Sharp's ×3 (a hand type played before in the
   round) and Acrobat's (the last hand) never pay, so the sorted start put them before the +Mult
   (bot run BAVANG03's boss 74% -> 54%, the order advice moving Card Sharp left of Spare
   Trousers); each deal is now scored at the round's first hand and its last as well, averaged,
   and equal orders go to the ×Mult jokers after the rest (`engine::TIMES_MULT`, card.lua's
   jokers that return a ×Mult, and since 2026-12-05 a Polychrome edition's ×1.5, which multiplies
   at the joker's turn: never worse there), so one that pays at neither moment (Loyalty
   Card's every 6th hand, a ×1 Canio, Throwback with no skips) goes after the +Mult too (a ×1
   Hit the Road scores nothing now, so it's taken as order-free and valued after the rest). The
   order advice names that move only with one past the gate; below it, "keep the order" while
   the board valued has the ×Mult after (what the deals don't see, Loyalty Card's turn, then
   counted where you didn't move it). Measured 2026-12-05 (cloud, on 564b2ef, the owner's 6,296
   states, 3,949 outside a blind; the scratch measures in the fixtures repo's
   `patches/gap26-measure-2026-12-05.patch`): that "keep the order" on 348 states (the ×Mult
   Photograph 256, Ramen 49, Idol 32, others 11), the order's gain 0 on 315 and under 0.5% on 33, and on the
   12 of them among the 144 judge shops your board plays its rounds the same arranged or as listed
   (1,000 rounds each): naming those moves is worth nothing measured. Your board arranged against
   as listed on the 144 judge shops: the same on 142 (your rows are mostly arranged already or
   differ on a tie, so only 2 differ past one), arranged above on 2 (P4NKP4S7 a4-r10, a5-r11:
   a Polychrome Arrowhead left of a +Mult, 5 blinds past 2 standard errors), below on none. Jokers
   alike but for a sticker: on none of the 3,949. A ×1 Hit the Road: 191 states, 186 of them run
   F67C37FV's, whose rows hold it right of every +Mult on all but 3 of the 149 seen. A Polychrome joker on the deals' tie:
   16 boards, fixed by the tie-break above. The snapshot's rise outside a blind with the search
   (0b5f969) is the arranged boards, not the last-hand moment: shop_negative_rental_swashbuckler_kept's
   next boss 0.948 arranged, 0.867 as listed, the last-hand moment off −0.0004;
   shop_mail_in_sold_rich's reroll's long run 1.078 arranged, 1.015 as listed (its finds placed
   where they score: what the arranged projection is for), which puts the reroll 3.1% above the
   Mail-In sale; P4NKP4S7 a3-r6's Arcana Pack stays above Blue Joker either way (1% arranged, 0.4% as listed);
   drunkard_obelisk_sell_screen skips either way. Cost: in LK1JWUX3 a7-r16's shop (Baseball
   Card's Uncommons, 6 jokers whose place matters on 570 of its boards) the order search was 258 of
   the analysis's 528 thread-seconds (811 searches beside 1,937 cache hits), the order advice's
   second search 0.08 s of its 130 s, and a cache key blind to the listing would have saved 25 of
   810 searches; `FloorAsked` took such a board's search 0.078 → 0.042 s, and three of the run's
   a5 shops 410 → 387 s (−6%; a5-r12 95 → 74 s; `tools/timing.py`, cloud, one run each). `whatif` with a pool
   joker added gives the pool entry's chances within the simulation's noise, rerun on this
   change before its last review fixes, which can't move it (`tests/shop_playon.rs`
   `money_finds`, P4NKP4S7 a3-r6, the 12 best screened gains against the same rerun fresh): this boss +0.060 ± 0.031 → +0.037 ± 0.011, the next ante +0.556 ± 0.016 →
   +0.565 ± 0.007 (the errors unpaired; the selection's bias is what the fresh run tests). What's left
   (the cost's further cuts, the one board the moments' weight moves, Hit the Road on rows still to
   come, and the boards an edition lands on after they're arranged: Wheel of Fortune's on your
   board, advise.rs `odds_at`, and Hone's or Glow Up's on a stand-in after `fill_slots`, valued
   without the order search, so a Polychrome there keeps its slot): the queue's parked "What's left of gap 26". Raised in play 2026-10-11 (run I6XKKH65, Ante 2 shop, outlook to the Ante 4 boss, 32
   rounds each): in the Face cards style, Smiley Face then Photograph reached 0.99 of the target
   and Photograph then Smiley Face 0.74, so the outlook's pair (greedy over the top 3 singles)
   could drop out on where its first joker landed; that order is now chosen, and what's left
   there, 32 rounds that can't tell two pairs 7% apart and picks listed by their odds per shop,
   is gap 27's.
27. **The long run can't see a joker's future partner, so nothing builds toward a combo.**
   *In play:* Photograph is on sale and Hanging Chad would make it great, but you don't have Hanging
   Chad yet. The advice values Photograph as if the partner could never turn up.
   The
   projection fills empty slots with stand-ins of three kinds (`value.rs` `fill_slots`: ×1.5,
   +15 Mult or +60 Chips, in the shares your shop pool offers), and an option is compared with a
   typical find (×1.25) in its slot. A stand-in never works with what you own, so a joker that
   is strong only with a partner (Photograph with Hanging Chad, Sock and Buskin or Pareidolia;
   Baron with Mime; Idol with Sock and Buskin) is worth the same by Ante 8 as if the partner
   could never show up, and a partner you'd buy later is worth only its stand-in's score. A
   partner already on the shop's screen is gap 23's pair option since 2026-12-05 (Photograph and
   Hanging Chad on I6XKKH65 a2-r3); what's left here is a partner in a later shop.
   The style outlook (`archetype_outlook`) is a rough answer kept apart from the valuation: it
   picks pairs within hand-made style groups, greedily from the top 3 single jokers, on 32
   rounds (too few: two pairs 7% apart can't be told apart, gap 26's case), against a fixed
   Ante +2 boss, and lists picks by their odds per shop even when one is on screen. Raised in
   play 2026-10-11 (run I6XKKH65, Photograph + Hanging Chad in the shop, gaps 23 and 26). The
   general fix first named here, the stand-ins drawn from your shop pool's real jokers at their
   odds, was measured 2026-12-05 not to be it (below): a joker drawn at random is weaker than
   the find a player picks. What a partner is worth is its chance of being seen and bought, by
   the ante it would arrive, scored on the projected board with what you own, so an option that
   completes a combo is worth the combo; the outlook could then show which partners lift your
   board most, and their odds, with the groups only as labels.
   Measured 2026-12-05 (base 81242c3, cloud session; the fixtures repo's
   `patches/gap27-partner-diag-2026-12-05.patch` and its `-results.tar.gz`, not committed here):
   on each shop, each joker on offer's Ante 8 board (`long_of`'s, before its `past_cap` and
   once-a-round factors) and the baseline's (the typical find in its slot) were scored again with
   each pool joker in place of one empty slot's stand-in, the same stand-in at the same share
   the money pays on both boards (where none is, no slot: 38 of the owner's 211 offers, 41 of
   the bot's 81, mostly rows with room the money buys no find for, then full rows: so the bot's
   poorer boards are left out); a partner's lift S is the offer's ratio with it over the
   baseline's (Blueprint and Brainstorm left out: every strong joker is their partner; a
   partner the runs use up left out; a partner scored on the board only, at its full Ante 8
   growth, its own money not counted). On the 144 judge shops (173 offers measured) and 60 of
   the bot's first shops of a round, Ante 2-6 (40 offers): (1) a stand-in drawn by its odds
   moves an offer's long ratio by 4.9% on average (|move|), mostly because a random joker is
   weaker than a chosen find (the stand-ins' level; Green Joker +41%, its own Mult worth more
   beside a weaker joker), not by partners: the wrong model of a player who chooses. (2) The best
   partner bought once seen (its chance of showing in two cards a shop, three shops an ante, no
   rerolls or packs, by Ante 8: 4-32%, a quarter at the median): ≥10% on the offer's long ratio
   on 26 of 173 owner offers, ≥25% on 7. Its median, 3.4% (bot 3.7%), is noise and selection, not
   an effect: the same best-of-130 taken downward reads 1.6% (2.2%), and the lift's seed-to-seed
   σ is 0.037 (a second seed on 16 shops, picked toward large lifts; there pairs at S > 1.25 stay
   above 1.10 on 760 of 775, the lift correlates 0.90). It crosses leaving's long ratio (before
   the money past the cap and the sale floor: approximate, not the ranking) on 11 of 173 (none of
   40 bot offers), of which about 5 are combos past noise: Photograph with Hanging Chad (as offer
   or partner; I6XKKH65 a2-r3, S1XKN84L a2-r4, CFWUUN7H a1-r1: S 2.2-2.7, its ratio 0.93-1.12 →
   1.27-1.59; on two other owner shops offering Photograph, S 1.24 and 1.30) and Mime with
   Baron (I6XKKH65 a4-r7, S 2.6; 2.1 on 35K1TYBU a4-r7); the other six are within 4% of
   leaving, one of them (Even Steven, its lift 0.36 → 0.48 on the second seed) the stand-ins'
   level. It swaps two offers' order on 3 of 61 (1 of 12), each a near-tie. Other pairs read
   high: Blackboard with Pareidolia (4.4), Pareidolia with Scary Face or Smiley, Baseball Card
   with an Uncommon offer (about 1.5: the stand-ins have no rarity); Stencil with several (S
   2.0-2.6), likely by the slots each board leaves empty, not traced. Cost: the offers' and the
   baseline's boards with each of the 133-139 pool jokers took 3.9-4.5 s a shop in the cloud
   container against shops of 20-68 s (+6% to +23%, three shops timed), before the pairs, a
   Buffoon pack's jokers and the pool's screen (×136 if it ran there). Not built: what it moves
   lies by Ante 8, past the next ante's boss the shop judge plays to, so neither the snapshot
   tools nor the judge can tell a moved pick better or worse, and it moves a few named combos
   for a sixth more shop time; the parked card "Gap 27: a future partner bought once seen, in
   the long run of a joker on offer" holds it. An eternal on a full row (Mail-In Rebate below)
   leaves no slot a partner could take: it needs the eternal's slot valued as what the run gives
   up for good, not this.
   The deck has the same blind spot. Each change to it is valued alone, on the deck as it is
   (a consumable's targets, D8), so one Death, Strength or Hanged Man that moves the deck a
   step toward a shape (most cards within five ranks for Straights, one suit for Flushes)
   can't be told from no change and shows "no target" (one only a pack offers takes the
   race's leader since 2026-11-14, gap 32, still valued alone), though the steps together are
   the point; and a Standard pack's cards count as nothing in the projection's spending (the
   register: "Standard counted as 0"), though for a Straight deck it's the easiest way to add
   the ranks the shape needs (easier than for Four of a Kind: any rank in the window helps).
   Raised in play 2026-10-11 (Ante 5, The Order, Devious Joker and Card Sharp, a Death in an
   Arcana pack: "no target" next to A♥ K♥ Q♥ J♥ and low cards in hand). The general fix, the
   same as for jokers: the projection draws the deck changes the run is likely to find (the
   tarots, spectrals and Standard pack cards in its pool, at their odds by the ante they'd
   arrive), so a step is worth what it adds to where the deck is heading.
   An eternal's slot is held for good, yet was compared only with the stand-ins (until the Done
   2026-12-11 lines below): fixture
   `shop_mail_in_eternal_full_board` (BAVANG09 a3-r8 at 0b4af1a: Mail-In Rebate, eternal, first
   on its By Ante 8 ×1.59 with three of five slots then eternal; by Ante 5 $87 and the boss 0.00)
   waited on this gap and gap 36 (a) (since 2026-11-18, gap 16's one budget: ×1.35, rank 1.040,
   still first); since 2026-11-22 leaving ranks above it (0.985 against 0.973), its expectation
   restored, but by the next ante's boss read as the game draws it (gap 15: the board no longer
   beats the next ante surely, so Mail-In's weaker board there, 0.75 of yours, counts), not by
   this gap's fix. The same blind spot lifts To the Moon since 2026-12-03 (its interest a rate on
   the money the long run's walk holds, gap 17): on that board's pool at $14 it reads 1.04 →
   1.45, above Golden Joker's 1.35, its extra $5 a round at the $25 line bought as about four
   main-hand levels, while holding the line never competes with buying the scoring jokers the
   board lacks (the walk buys finds only for slots it can change). On the owner's 9 saved shop
   states that offer it (4 shop visits, one below the $25 line: $15-21) it stays out of the
   top three before and after (shop check, 2026-12-04), one data point for the lift; this
   gap's fix (the stand-ins as the jokers an Ante 8 board needs) answers it with Mail-In's
   and Golden's.
   Done 2026-12-11 for an eternal on offer (the slot it holds, not a partner): `LongRun::slot_held`
   reads its By Ante 8 against what a strong Ante 8 board holds in the slot it takes for good,
   as a single, in a pair (`pair_held`: of the two ways its eternals can take the next two slots,
   the one that keeps more, so it reads at least as high as the same two bought one shop apart)
   and in the race of what to sell for it.
   Measured first (cloud session, base 0ab6419): on the owner's late shops (the last Ante 8
   shop of each run that reached one, Ante 7 where none: 13 runs), each sellable joker's worth by
   its own sale option (1 / its By Ante 8: the run with it against the run with it let go its
   better way, a typical find = 1), sorted weakest first on the 5-6 slot boards: medians 1.09,
   1.49, 1.85, 2.18, 2.76 (9, 8, 6, 5 and 2 boards); on the five with at most one eternal 1.0,
   1.31, 1.79, 2.18 (on the 7-10 slot boards the extra slots hold jokers worth about 1.0; the
   second slot is taken from those five: on the others the eternals sit in the weak slots and
   only the stronger sellable jokers are measured). So a row's first slot held for good gives up
   about a typical find, which the long run already charges a sellable joker (its floor), and the
   first eternal is unchanged; each further one gives up more: the k-th eternal that takes a slot and lasts to Ante
   8 keeps r / max(r, W_k) of its sellable twin's By Ante 8, max(r, 1) (a sellable one is held
   while it's the better and replaced after), W_k from `ANTE8_SLOTS` (1.0, 1.3, 1.8, 2.2, 2.7,
   past a 5-slot row's, a Negative's own slot not among them; a row past 5 slots is run only by the
   unit test, no saved state with an eternal on offer has one), in full to Ante 3 and then by the antes left over 5.5 (`ETERNAL_FULL_ANTES`:
   the run's finds still ahead; unmeasured). A heuristic, labelled. Seen before: the 56b00e3
   benchmark's 45 eternal takes in 25 runs, 42 of them ranked first: 9 fall from first on their
   charge (a tenth, BAVANG17 a2-r3's Marble Joker, is Negative and not charged) (estimated at 56b00e3's ranks against the best other option, the antes-left scale
   moving none), the second to fourth weak eternal, all but one at Ante 1-4 (BAVANG13 a2-r5: Fibonacci as the third, ×0.98 By Ante 8, first at rank
   1.209 against Dusk's 1.055, with the scale keeps ×0.54: the shop check puts the Jumbo
   Celestial Pack first, Dusk second); the owner's 12
   third or fourth eternal buys in their history: the advice ranks them first alone or in a
   pair (8, one of them a pair; "third or fourth" counting Negative eternals, which the charge
   doesn't: by its rule The Order and the pair's Mime are the second slot held for good, Lucky
   Cat the third, Wily Joker a Negative and uncharged), most by wide margins, and with the scale none of their singles
   flips (estimated from the base code's ranks, rank × √factor, not run; the closest, BLZMQ7NJ a6-r14's
   Throwback, ×0.89 By Ante 8, the fourth eternal on a row with a Negative, so the third slot
   held for good: keeps ×0.73 of it, against the ×0.426 that would flip it). An
   eternal money joker on a locked row (Rocket, Cloud 9): its money already buys only planets and
   packs there (a find needs a slot the walk can change, `fill_split_with`; the rerolls' pool
   has no By Ante 8 with no sale to make room, `long_mult`), so no change here; one bought into
   your last free slot reads a slot that isn't there past the cap, the queue's top card's H2
   (gap 17), which fixes it there. Left: k counts
   a strong eternal you hold as taking a weak slot (heuristic: placing the offer among them
   needs each held eternal's own By Ante 8, which the long run has only for jokers it can sell,
   `sell_base`);
   the pool's jokers (the dig list, what rerolls and Buffoon packs find) are never eternal
   there though a share of the shop's are at this stake, so the offer is charged for its slot
   and what leaving or a pack would find isn't: a second-order lean toward leaving, its size
   unknown (the fix: the finds at the stake's eternal share, 30% of eternal-compatible jokers
   from stake 4, functions/common_events.lua `create_card`); the shop judge can't see the
   charge's effect (past the next ante's boss), so it is unmeasured over whole runs: the queue's
   "Does keeping a slot open repay the survival it costs?" pairs the charge on and off on the
   seeds it moves; a tag's joker (Uncommon, Rare, Buffoon Tag) is priced at the pool's, never
   eternal, though the Rare and Uncommon Tags' is made in the shop's area and the Buffoon Tag's
   pack rolls too, so each can be eternal (tag.lua);
   a perishable on offer takes its own branch (the game deals a joker one sticker or the other:
   `create_card` reads both from one roll's disjoint bands); a copy of an eternal (Ankh, a
   charged Invisible Joker) keeps the sticker (`copy_card`) but isn't charged, nor labelled.
   Checked (cloud session, on 0ab6419 and again on 955d501 after rebasing onto 4fa069a): 8 of 66
   fixtures' snapshots move, the same on both bases, each an eternal option or a pair holding one
   by its charge (and what follows: Greedy Joker's tied sales, one tie band reordered); top picks
   hold, `shop_mail_in_eternal_full_board`'s Mail-In ×1.35 → ×1.01 falls below leaving, Blank
   and selling Egg; a new fixture, `shop_fibonacci_third_eternal_bavang13`, holds the move. The
   shop check, on 955d501 both sides, on 42 states: the old base's 6 moved, the 12 bot eternal
   takes and 10 owner buys its trimmed list left out, and 14 rows with a Negative the code reaches
   (every second): 11 top picks moved, 7 judged (12 trials a policy) 5 within two standard errors, 2 WORSE to the next ante's
   boss: RB51DNGQ a3-r6's pair → Green Joker alone, −0.175 ± 0.060 (both on offer eternal, the
   pair charged as the second and third slot held for good; with Green Joker alone Half Joker
   stays and The Tribe would need it sold, a pair the advice ranks tied with Green Joker alone,
   so the advice doesn't buy The Tribe next on its own path), and BAVANG17 a1-r2's Joker Stencil →
   leaving, −0.090 ± 0.022, an eternal at Ante 1 with one held (k = 2): both a cost the charge
   puts past the boss the judge plays to, which only whole runs can confirm; 4 open-pack
   picks it can't play
   (BAVANG11 a2-r3's Satellite, BAVANG22's Abstract Joker, Arrowhead and Seeing Double). The
   owner's buys: all 12 hold (the 10 run here, the other 2 on 0ab6419); in RB51DNGQ a3-r6's
   earlier state (one of the old base's 6) the pair Green Joker + The Tribe → Green Joker, after
   which the advice ranks The Tribe first in that shop, as the owner bought them; 892GTHNB a4-r9's
   eternal Even Steven, which the owner passed (one of the rows with a Negative), → a Mega Arcana
   Pack. Every moved pick left the eternal, as the charge means it to (3 to leaving, 3 to a pack,
   RB51DNGQ's to Green Joker alone, the 4 open-pack picks to another joker in the pack): judged
   0 better, 5 within, 2 worse, −0.248 summed (−0.072 without RB51DNGQ). The only judged evidence
   leans against the change at the judge's horizon; that the charge is too strong (1.3, 1.8, the
   antes-left scale) is as open as that its cost lies past it. (On 0ab6419, 99 of the 160 shops of a first list, its after side on the 37 whose
   top three held an eternal option: 6 moved, judged 2 within, 2 WORSE, 2 packs.)
28. **Every blind ahead starts from your board as it is now, not the one the blinds before it
   leave.**
   *In play:* in the shop and at the blind select, the odds for the boss are read on your jokers as
   they are now. An Ice Cream that will have melted by then still counts in full, and a joker that
   will have grown counts at today's size.
   The blind odds, the next-ante horizon and the style outlook each simulate their
   round from the current board (`Board::at_blind_set`, through `Board::new_round`, only resets
   the round), so what a round does to the jokers is undone before the next: within a round the
   engine steps them (`Board::after_hand`), between rounds nothing does (nor what a blind's
   setup makes: Riff-raff's jokers and Marble Joker's Stone card, made again in each round
   ahead). Jokers that run out
   count in full in every round ahead (Seltzer's hands, Ice Cream's Chips, Popcorn's Mult a
   round, a perishable's rounds), and jokers that grow count at their size now (Green Joker,
   Ride the Bus, Runner: an under-count). Raised in play 2026-10-11 (run I6XKKH65, Ante 3 Big
   Blind, Seltzer with 3 hands left, used up by The Wheel): the Ante 4 boss showed 82% with
   Seltzer in every round and 11.5% without it (`whatif`), and Fortune Teller (perishable, 4
   rounds) is debuffed by then. The long-run projection doesn't have this problem for the jokers a
   round changes: it plays rounds one after another (`sim::grown_over`, gap 18), which is this
   fix's step for the jokers' numbers. Since 2026-10-17 Best play's round values what it
   leaves (the jokers' numbers, planets, money, cards worth drawing) in this ante's blinds
   still ahead played one after another (gap 18, `value::Ahead`, `sim::chained_runs`; since
   2026-10-18 measured on your board carrying what the shops before each blind find, sized to
   the shop ranking's own estimate, which stays the boss's alone and unchained): this fix's step for
   Best play, though the blind odds shown, the next-ante horizon and the
   outlook still start from your board as it is. Since 2026-11-17 the shop ranking reads this
   ante's blinds before its hardest round too (gap 7), each from the board an option leaves as
   it is, the chances multiplied, none of the shops' finds before them: a second reading beside
   `Ahead` for now (gap 7's "Left"), which this fix retires with `BEFORE_READ_FLOOR`'s read. The
   general fix: the rounds ahead chained, each starting from the board the simulated round
   before it ends with (its jokers' state, the perishables' rounds, its money), the same step
   the engine takes between hands.
   Measured 2026-12-03 (cloud, on 5178f72 with diagnostics not kept: the fixtures repo's
   `patches/gap28-chained-diag-2026-12-03.patch` and `gap28-pick-diag-2026-12-03.patch`; seed 42,
   2000 runs a board): your board in 191 shops (173 of the owner's: 99 drawn from the 361 of 541
   that hold a joker a round fades or grows, the history's first 37 by run, and gap 7's 55, 18 of
   which are the bot's), this ante's blinds and the next ante's boss each played from the board as
   it is and multiplied, against `sim::chained_through` on the same rounds (which carries what a
   round does inside it, not the round-end steps: Popcorn, Gros Michel, a perishable's rounds, the
   money; it draws The Idol's, Mail-In Rebate's, Ancient Joker's and Castle's targets anew each
   round where the read alone keeps today's, which moved the 11 boards with one by at most 0.015;
   it counts Mr. Bones' save as getting through, which no board sampled holds). Of the owner's
   shops, with no such joker the two agree (30 shops: through this ante -0.001 on average, at most
   0.028; the next ante's boss +0.001). With one, 24 of 143 are off by more than 0.05 through this
   ante and 30 of the 124 with a next ante at its boss; of the 99 drawn, 16 and 24 of 87, so
   roughly 11% and 18% of all the owner's shops. Up to +0.57: 2BTAA2XK's Ante 2 shop with a Green
   Joker just bought reads the boss (The Mouth) 0.38 played alone and 0.95 chained (the owner's
   Green Joker grew +2 a blind), the next ante's boss 0.00 against 0.24. Green Joker shops read
   +0.054 on average through this ante (51 shops) and +0.056 at the next ante's boss; down where
   the chain uses something up: Ice Cream -0.15 at FHEJG3QR's Ante 2 boss, Seltzer. The Pillar's
   drops (M9T2ND47's Ante 2 boss 0.94 alone, 0.52 chained; Q84UC3NR's Ante 3 0.66 against 0.27)
   are mostly the simulated player's, not the chain's: from M9T2ND47's next shop, the owner's own
   Small Blind marked, the boss reads 0.94 against 0.91, so the simulated Small spends the cards
   the owner kept for The Pillar (the parked card "What's left of gap 15: The Pillar's cost read
   per card, and the simulated player steered by it"); chained as they are, Pillar antes would
   read low. Each joker on offer (1500 runs a board), added at the right end, on the first 26 of
   the 50 shops off by more than 0.05 either way (20 offer a joker): what a joker adds over
   leaving moves by more than 0.05 for 8 of the 31 offers, mostly down (-0.021 on average;
   2BTAA2XK's Onyx Agate +0.26 alone, +0.04 chained, where the Green Joker's growth already gets
   you through; Shoot the Moon +0.39 against +0.18), some up (Photograph after Ice Cream fades,
   +0.23 against +0.36); which joker gets you through most often moved nowhere, which says little
   (on 12 of the 20 the row is full and the offer was measured past the slot limit, none sold for
   it; on about 8 every board gets through). The shop's top pick, with each option's survival this
   ante and at the next ante's boss shifted by its own board's chained chance less its chance
   played alone (a second diagnostic, on the ranking as it is: an additive approximation, since
   those survivals already hold the walks' lifts), on 15 of those 50 shops (2BTAA2XK's first 5,
   then one a run, mostly Antes 2-3): it moved on 2, LK1JWUX3's Ante 2 from the next round to the
   Mega Celestial Pack already tied with it, and I6XKKH65's Ante 3 (the Seltzer this gap was
   raised on, 2 hands left) from the Spectral Pack the owner bought to selling Seltzer (not
   judged); one outside a tie in 15, about 1% of the owner's shops from boards holding one (a wide
   interval: up to a few %). A slice that sample leaves out, a joker a round fades or grows on
   offer to a board holding none (66 of the 541 visits, at each visit's first save; the 43 whose
   offer changes inside a round, Antes 1-8): the top pick moved on 5, all the same way, toward the
   grower and away from the fader, 2 outside a tie: 2BTAA2XK's Ante 2 Blue Joker to Green Joker
   (the owner bought both) and 7JR7ZTZ6's Ante 4 Jupiter to Green Joker (the owner used Jupiter);
   inside one, Z1I5TR1A's Ante 1 Buffoon Pack to Green Joker (tied after, by 0.007; the owner
   bought the pack), 73XDXKGR's Ante 1 Ice Cream to a Buffoon Pack and MXW8ATQD's Jumbo Celestial
   Pack to Supernova (tied before). Both slices together, each scaled by its share of the owner's
   shops, the top pick moves outside a tie on about 1.5% of them and on about 3% counting ties,
   all 7 at Antes 1-4, one way (the diagnostic's shift gives that direction by construction):
   the advice as it is under-rates a grower bought early. The card stays open by the owner's
   rule below, as the first sample's move already met it, not because this slice adds much. Which line is better isn't judged: the shop judge (`tests/shop_playon.rs`) reads
   each boss from the board as held (`whatif`), so it has this gap itself. The owner, asked in
   game terms 2026-12-03 whether a wrong chance on the page matters when the pick doesn't move:
   "only if picks move"; they move, so the card stays open, behind a judge that plays the blinds
   before each boss chained (built 2026-12-03, below). The style outlook's plain
   boss two antes ahead: not measured.
   Since 2026-12-03 the shop judge reads each branch's two bosses on the rounds before them
   played one after another on the boards the branch held at each (`whatif::chained`: this
   ante's blinds still to come, its boss, the next ante's Small and Big Blind and its boss; a
   joker kept carries what the rounds did to it, one the shops between bought comes fresh; at
   each round's end Popcorn's and Turtle Bean's shrink, Gros Michel's and Cavendish's roll,
   Campfire's reset after a boss and a perishable's rounds, card.lua `end_of_round`; The Pillar
   reading only the cards the save marks played, not those the simulated rounds played; every
   round played, a lost one too, so a boss's chance is over every run as before), the policy between
   them still picking on each board read alone (it kept a bought Green Joker in all 24 trials
   looked at on 2BTAA2XK, Z1I5TR1A and 7JR7ZTZ6; `BAV_PLAYON_LEGS` prints a branch's jokers
   round by round). On this gap's six moved picks (12 trials a policy, the first save of each
   visit; old pick → the chained diagnostic's pick, alone → chained): 2BTAA2XK a2-r2 Blue Joker →
   Green Joker −0.28 ± 0.07 → −0.17 ± 0.07 (worse either way: Green Joker against leaving +0.05 →
   +0.15, Blue Joker +0.32 both), Z1I5TR1A a1-r1 Buffoon Pack → Green Joker −0.03 ± 0.05 → +0.16
   ± 0.07 (better), 7JR7ZTZ6 a4-r12 Jupiter (held, used) → Green Joker on a full row −0.19 ± 0.02
   → −0.18 ± 0.03 (worse either way), 73XDXKGR a1-r1 Ice Cream → Buffoon Pack −0.03 ± 0.06 →
   +0.02 ± 0.06, MXW8ATQD a1-r2 Jumbo Celestial Pack → Supernova +0.03 ± 0.03 → +0.05 ± 0.03,
   I6XKKH65 a3-r6 Spectral Pack → selling Seltzer (2 hands left) −0.23 ± 0.04 → +0.08 ± 0.04
   (worse → better); summing −0.73 → −0.05, every one toward the grower or away from the fader.
   So the chained pick reads better on 2 of 6 and worse on 2, about even in all (the sum's
   error about ±0.12; and these are the diagnostic's shifted picks, not a fix's): nothing yet
   shows the fix worth building, asked of the owner 2026-12-03: parked on their word 2026-12-04 (the queue's card, now among the parked ones). Five shops whose boards
   and offer no round changes (a joker on offer against leaving: 1RVL49LQ a2-r3 and a4-r8,
   CFWUUN7H a3-r7, F9GB99B7 a3-r6, S1XKN84L a2-r5) read the same both ways, each within one
   standard error of the two readings together (−0.023 to +0.025), the same verdicts. Not
   modelled by the chain: what a round does to the deck (each round dealt from the deck as it is:
   Hiker's Chips, Midas Mask's Gold cards and Vampire's stripped cards don't carry, Marble
   Joker's Stone cards do), what a shop does to a joker (Campfire's growth on a sale, Flash
   Card's on a reroll), the jokers a round makes (Riff-raff's), a perishable sticker on a joker
   the judge draws, the money (each round still paid at the board's own rate). Gap 17's verdicts
   before 2026-12-03 on boards with a joker a round grows or fades were read alone, leaning
   against the grower (on these six by about 0.11 a pick).

29. **Plays that win the round now and are worth the same are shown as one arbitrary pick.**
   When several plays win on the spot and leave the same money, hands and planets, their
   values are equal, and the last tie-break is the cards themselves (`advise/play.rs`: `ck`,
   the canonical card order). The page shows that one as the play, not marked as a tie, so it
   can name a card that does nothing. Raised in play 2026-10-11 (run I6XKKH65, The Plant, 4
   Stones, a debuffed Steel J♥, 4♣, 8♣ and a Steel A♥ in hand): Best play was three Stones, the
   debuffed J♥ and the 4♣ (18,933), with four Stones and the 4♣ (22,943) and three Stones
   and the 4♣ (19,230) listed below it as if worse; any of them wins. Why these aren't
   flagged as ties isn't traced; the likely cause is the Noise stage: a tie is shown only after
   about 300 shared rounds (3 × the largest round value / n ≤ 1%), and before that the budget
   cuts moves of exactly equal value by the cards themselves, so equal plays can leave as
   "budget", not "equal". Not gap 1, which is which of several moves within 1% is picked
   (noise); here the values are exactly equal and the report hides it. The fix: plays that win now with equal value reported as
   one group ("any of these wins"), the highest score shown first, since it is the one that
   still wins if the estimate is off.


30. **Best play trades win chance for money by a dollar's weight that was never measured.** A
   won round is worth 1 + a dollar's weight × its money (`sim::RoundGoals::value`; since
   2026-10-14 a joker's growth is in the same sum, gap 18), the weight
   being what +$10 adds to the long-run projection, a tenth of it a dollar (`play.rs`
   `dollar_gain`, in the register as linear and unmeasured). A lost round is the run's end, so
   every point of win chance should cost a lot of money; when the weight is high, a few dollars
   outbid it. Raised in play 2026-10-11 (run I6XKKH65, Ante 5 Small Blind, a Lucky Gold Seal
   J♣ with Hanging Chad): Best play's discard won 97.2% with $10.35 of round money; another
   won 99.2% with $9.05. Picking the first means a dollar is worth at least 1.8% of a won
   round, +$10 at least 18% of the run's value, on a board the advice gives 5% at the next
   ante's boss. Likely cause, not traced: the projection values money as what it buys by Ante
   8, as if the run gets there (close to gap 13, which is the horizon past the win ante). The
   fix: the dollar's weight measured, from `calibration.jsonl` (what money turned into) or by
   valuing the money on the runs that survive, and checked on states where a move trades win
   chance for money.
31. **Best play says "use Death first" without naming its cards.** A move after a held
   consumable carries only its name (`PlayOption::use_first`); the cards it goes on are the
   ones its target search chose (gap 2: one target per consumable), shown only in the Tarots
   list's note. So Best play's cards are the hand after the use, and you can't tell which card
   changed. The fix: carry the target (`sim::Use::swap`, the cards before and after) to the
   option and say "use Death: 7♣ becomes 4♦ [steel]" in Best play, text and JSON. Raised in
   play 2026-10-12 (Anaglyph Deck, Ante 2 The Head: Best play said Death first, Tarots said
   7♣ → Steel 4♦).
   Done 2026-11-15 (reporting only: no value or pick moves): every tarot or spectral that goes on
   cards and is valued on the hand on screen (one you hold in a blind, an open Arcana or Spectral
   pack's) reports the cards its value was worked out on, the target race's pick itself
   (`TarotValue::targets`: their places in your hand and their labels as the hand shows them,
   debuffs marked; Death's in its order). It has none when not using it is kept (D8: no set worth
   more, as the note says); one only the open pack offers takes its best set even on a tie (used at
   once if picked, gone if not). Best play's "use X first" carries the same set (`use_targets`):
   "Use The Empress on 6♥ 3♥, then discard …", "Use Death: 6♦ becomes 2♠ [steel], then …" (the
   tooltip says to put the copied card to the right: the game copies the rightmost, card.lua
   `Card:use_consumeable`). One valued on hands you'd hold (a shop's, a pack that deals no hand) is
   marked `targets_later`: its cards are chosen in the next blind's hand, where it is valued again.
   The bot picks pack tarots on their cards and uses a held one when Best play says to
   (tools/botrun.py), and so buys none in the shop yet. What's left is gap 2's: a held tarot's own
   cards say using it on them beats never using it, not that now beats later in the blind, and Best
   play's round value doesn't count the deck a use leaves (a destroying use isn't in the round at
   all), so "use X first" shows only when the use helps the blind being played. Of the owner's 264
   blind states holding such a tarot, in the 130 of the first 13 runs by name (2026-11-15, quick
   pass) its own value named cards in 74; Best play said to use one first in 26, by tarot unevenly
   (The Empress in 11 of the 16 holding it, The Hanged Man, The Devil and The Moon in none of 50).
   The bot holds the rest and logs them (queue card "A tarot whose target wins this blind is
   used"); in the shop, a tarot that goes on cards was the advisor's top pick the bot refused in 10
   of its 161 Gold Stake runs (older code: Justice 4, The Hierophant 2, The Moon, The Sun, The
   Magician, Strength).
   Not fixed, as small: a card in hand is matched to the deck by `Card::same_kind`, which ignores a
   perma bonus (Hiker), so with two cards alike but for that bonus in hand the named place can be
   the other twin's (their values differ by the bonus only; none of the 130 blind states above
   holds a perma bonus in hand).
32. **An open pack's "skip" wins ties, even when skipping keeps nothing.** A pick from a pack
   already paid for and "skip the pack" are ranked on the same measure (`rank_options`), and a
   planet for a side hand moves By Ante 8 by less than the noise can show (~1%), so every pick
   ties with the skip and the skip is listed first. Unless a joker grows from a pack skip (Red
   Card), skipping keeps nothing, and a hand level never lowers a score. D8's rule (the status
   quo is kept on a tie only when not acting keeps something) isn't applied to packs. Raised in
   play 2026-10-12 (Anaglyph Deck, Ante 5 after the Big Blind, Planet pack of Earth, Mars, Pluto,
   Saturn, Mercury with no Red Card: skip first, Mercury 1.007, Saturn 0.994, all tied). The fix:
   D8's rule for every race with a status quo, packs included: a skip that keeps nothing loses
   its ties to a pick (the best pick by paired estimate), and a skip that does keep something
   (Red Card's growth, a pick's money held) is measured, not assumed.
   Done 2026-11-14 (`rank_options`, register "Shop ranking"; D8 carried out, not changed): the
   skip no longer wins its ties with the pack's picks. In its tie the picks worth more by value
   go above it, the best estimate first (D8's leader, as a race takes it; two planets by the easier
   hand first, parked below); it stays above the
   shop's buys, a held consumable's use, a pick that leaves less money (Wraith: they spend what
   it keeps) and a pick worth less. Red Card's growth is in the skip's value; a pick valued exactly as
   the skip (a tarot with no target worth it, a card not valued) isn't worth more. A tarot or
   spectral only the pack offers takes its target search's best set (D8: used at once if picked,
   gone if not; it kept "no target" on a tie before; one you hold or the shop sells shares that
   one's value, which keeps: no pack of the owner's 347 shows a copy of one held). A joker picked
   from a pack sells for half its own cost, not $1, and a shop joker a coupon or a tag made free
   for the save's `sell_cost` (39 of 2,025 saved shops), in its floor and in the money walk
   alike (card.lua `Card:set_cost`; `offer_sells`). On 39 of the owner's open-pack states (10
   Tarot, 9 Planet, 9 Buffoon, 6 Standard, 5 Spectral; a 40th sampled, a Standard pack, holds no
   cards in its save; advisor 021f6ec against this change):
   the skip came first on a tie with a pick worth more in 3, now 0; tied picks worth more
   listed below it 28, now 0 (the 28 now above it in their tie include 3 jokers, none eternal, one
   selling a joker to make room: Red Card for Golden Joker); pack tarots and spectrals showing
   "no target" 14, now 4 (in each no set is valued above none, which leads as the race's leader); the first
   option moved in 4: the 2026-10-12 Planet pack's skip to Pluto (the owner took Mercury: the
   planet tie-break below), one run's two Tarot packs' skip to The Hierophant (ante 5) and to
   Temperance (ante 8), both of which the owner skipped, and M9T2ND47's ante 6 Tarot pack's The
   Moon to The Hanged Man, which the owner used. A pick valued below the skip by noise alone, where a pick can't lower a score (a
   planet's level), still lists the skip first: a valuation question, 0 of the 9 Planet packs. Fixtures
   pack_planet_skip_tie, pack_tarot_takes_its_target. Not done: picking a joker only to sell it at once (a free slot, not
   eternal: never worse than skipping by its sale) isn't an option of its own; in the 9 Buffoon
   states one pick is clearly below the skip where it would apply (Banner, a rental), and there
   the first option, Blue Joker, is found better anyway (parked: "What's left of gap 32"). Seen along the
   way: tied planets go by the easier hand first, so in the 2026-10-12 state Pluto (High Card)
   leads Mercury, whose By Ante 8 is +1.3% against Pluto's +0.2% (1 of the 9 Planet packs), and
   that tie-break compares only planets, so with other options in the same tie the order isn't
   a total one (parked: "The shop ranking's planet tie-break: a total order, weighed against
   value"; fixture pack_planet_skip_tie's `pending_expect`: Mercury first). Also left: an eternal pick takes a free slot for good, which skipping keeps, yet goes above the
   skip on a tie when worth more (`rank_options` doesn't see stickers; none of the 28 picks the tie
   rule lifted in the 39 states is eternal); a pick that sells a joker whose value isn't simulated
   (Cartomancer, the "Utility: … not simulated" ones) to make room goes above the skip on a tie
   when worth more, though skipping keeps that joker, unmeasured (D8 would keep the skip: fixture
   burglar_banner_no_discards' Jolly Joker for Cartomancer, its first option unmoved; none of the
   28 lifted picks in the 39 states); a pack's copy of a tarot you hold shares the held one's search, which
   keeps (0 of 347 Tarot and Spectral pack states); a shop joker of the same kind as a pack's is
   labelled a pick too (`from_pack` by key; 0 of 102 Buffoon pack states).
33. **Selling a Negative joker is counted as making room.**
   *In play:* you need a slot, and the joker you'd sell must really free one. A Negative joker
   brought its own slot, so selling it frees nothing. Below it, what a sale leaves in the row.
   A Negative joker's slot goes with
   it (card.lua `Card:remove_from_deck`: the joker limit −1), so selling one to make room frees
   nothing. The sell choices (`advise.rs`, the "sell X for it" note) pick it like any other
   joker, so a pick or buy that needs a slot can be valued on a board the game doesn't allow,
   and the joker you'd really have to sell is never weighed. Raised in play 2026-10-12
   (Anaglyph Deck, Ante 4 Buffoon pack, 7/7 jokers: "pick Runner, sell Mad Joker (Negative,
   perishable, debuffed)" ranked first, By Ante 8 ×1.69; selling a real joker for it, simulated
   with `whatif`: Gluttonous Joker The Window 3% → 10%, Misprint, Gros Michel or Green Joker
   lower than not taking it). Not traced: how much of the ×1.69 is the slot, since Runner's own
   growth is projected from the Straights the simulated player makes on your board now
   (`value::Growths`).
   The fix: a Negative joker is never the joker sold to make room (it still can be sold for
   money, or because it's worth less than nothing), in every caller that makes room: shop,
   packs, rescue list, skip-or-play's Buffoon pack, `whatif`. Done 2026-10-24 for the advice's
   sell choices (`evaluate_candidate`, which the shop, packs, pool and Buffoon packs go
   through, the removal ranks the screen and the outlook read, and the projection's own swap
   and baselines: `LongRun::build`, `sell_base`); left: `whatif` sells what it's told. Since
   2026-10-25 a Negative joker can be let go by the projection (sold outright, its slot gone
   with it: `Fate::Sold`) and sold as a shop option of its own, judged by the shop ranking's
   measure; its slot also goes with it wherever it leaves the projected board (run out, used up),
   and losing one (`joker_worth`) is its slot gone, no find (no sale money: it's destroyed).
   Since 2026-11-03 the same for a sale that puts a joker in the row: a charged Invisible Joker
   (its rounds held, `invis_rounds >= extra`, read from the save) copies another joker as it's
   sold, the row counted with it still in, so a full row copies too (card.lua
   `Card:calculate_joker`, `selling_self`; not when debuffed, alone, or on a row over its
   limit: `Board::sale_copies`): then its slot isn't freed. One engine fact,
   `Board::slots_freed_by_sale` (a Negative's slot gone, a copy's taken: 1, 0 or −1), is the room
   check of every sale made now (the sell choices, the removal ranks, the shop ranking's free
   slots and swaps, the projection's sale baselines `sell_base`, Judgement's "sell X first"; `whatif`'s slot warning
   counts the copy through `sale_copies`). The copy
   itself is the sale's own effect, still said "not modelled" on the option that sells it, and
   only where it's made (`Board::sale_acts`; uncharged, its sale does nothing). Fixture
   `shop_charged_invisible_full_row` (F67C37FV a3-r7: "Zany Joker, sell Invisible Joker for it",
   a buy the game refuses: the copy fills the slot). Left: a sale is a room count, not a step
   that leaves the copy in the row, so the projection's let-go (`Fate`) still treats Invisible
   Joker's slot as any other's (a find in it, or left empty; labelled "not modelled" in the
   long run's assumptions), and the engine never grows `invis_rounds` at a round's end (card.lua
   `end_of_round`), so neither the let-go nor the money's walk (its shops ahead, `owned_in`) sees
   an uncharged one charge. Since 2026-11-27 the projection's keep-or-let-go (`LongRun::build`,
   `Fate`) decides jointly in one ordered greedy pass against the fates already set, sets `round`
   before each pass so hand-size, hands and discards jokers count their Blue Seal planets, and lets
   a joker go only where that is clearly more than keeping it on the 48 paired rounds
   (`compare::clearly_better_ratio`), clamping a kept joker's `joker_worth` loss at ≤ 0: on the 144 owner
   shops (`shop_judge_states.txt`, diagnosed on `127309c`), 10 of 62 let-go calls were within noise
   and 9 differed jointly (16 shops under joint + paired noise); `shop_blueprint_sold_unarranged` no
   longer drops all four jokers at once (Popcorn, Blueprint and Joker Stencil stay kept once
   Fibonacci is sold).
34. **The simulated player never banks a free hand before the hand that wins (measured, closed
   2026-12-03).** The worry: when a spare hand is worth almost nothing (money past the interest
   cap), a strong player plays junk first, a dig that spends no discard, and its points let the
   built hand win alone as the last hand (the hand a Blue Seal's planet comes from, card.lua
   `Card:get_end_of_round_effect`); the policy plays junk only to dig once discards are gone
   (`dig_for`) and to grow jokers at a finish (`growth_play`), and the oracle's moves
   (`oracle_moves`) hold no junk hand either. Seen on fixture `head_keep_spades_and_seal` (run
   99XSP7C7, Ante 6 The Head at $114, Spade Flush board, Blue Seal 3♠ in hand, 4 hands 2
   discards): Best play plays J♠ 9♥ 6♥ 4♠ as a junk hand where the owner discarded K♣ 9♥ 6♥ 5♣
   and kept the Spades. Measured 2026-12-03 at 2808105 as the gap said, the oracle playing the
   rest of the round (`Options::judge`, 400 rounds, by `RoundGoals::value`, quick pass), each
   against Best play's pick on seeds 42-44 (the junk play itself, then J♠ 6♥ 4♠, then J♠ 4♠):
   the owner's discard −0.023 ± 0.006, −0.022 ± 0.005, −0.022 ± 0.007 of a round, the junk play
   0, +0.003 ± 0.005, +0.011 ± 0.007; the discard 0.023, 0.026 and 0.033 below the junk play.
   With junk hands added to the oracle's moves (beside its discards, while 2+ hands are left:
   each structure discard's cards played as a hand; fixtures repo
   `patches/gap34-oracle-junk-plays-2026-12-03.patch`), so the discard's line can bank one
   after it: the discard −0.021 ± 0.004, −0.018 ± 0.006, −0.006 ± 0.005, the junk play 0,
   +0.002 ± 0.003, +0.020 ± 0.005 (on seed 44 the quick pass's J♠ 4♠ measured below the junk
   play); the discard 0.021, 0.020 and 0.027 below it, so the old line still loses. How much
   banking recovers is not measured: the two runs aren't paired (0.003-0.006 between them, noise
   of the same size) and the oracle takes a bank only when clearly better on 24 futures
   (`paired_pick`), so a perfect bank could recover more, at most the banking part of a margin
   the discard's line also pays a discard for. The junk play Best play picks is the better line
   here, the gap's premise doesn't hold on its one fixture, and how much banking is worth on
   other boards is not measured (in the owner's games, 498 of 2,347 saved states in a blind hold
   money past the interest cap with 2+ hands left, in 26 of 52 runs). The owner closed it on
   these numbers (2026-12-03); the fixture keeps "the 3♠ is never played or thrown" and the
   owner's old line is dropped from it. Reopen if a saved state shows a junk hand banked first
   clearly beating the line Best play picks.
35. **Face-down cards named by their place and what the sorts show (done 2026-10-31).** Until
   then `Card::label` named every face-down card "face-down card", in Best play, its
   alternatives and every card list, so with three in hand "discard face-down card, 9♠" didn't say
   which (raised in play 2026-10-15, run Q84UC3NR, The Mark at Ante 4: "discard face-down card,
   face-down card, face-down card, 9♠, 8♠"), and an all-face-down hand's Best play (gap 25's blind
   moves, since replaced) showed five alike. Now `model::hand_labels` names each by its place in your hand and
   what the game's two sorts show of it, from what you can see only: where it lands among the
   face-up cards by rank and by suit (the game's own key, card.lua `Card:get_nominal`: a Stone
   card sorts last in both), as the cards that fit both ("face-down card, 1st from left: ♠ 9 to
   A"; "… ♣ 10 to A or ♦ 10 to A"; "… 2♦ or a Stone card"). In the sort your hand sits in, its
   neighbours are the ones on screen; in the other, the ones that sort would show
   (`model::sort_bounds`), cards alike (the same key) in the order they sit: the game breaks
   that tie by the card's original suit (a suit changed since keeps it), then `unique_val`,
   which isn't in the save (card.lua `Card:get_nominal`), the same way in both sorts, so a hand
   that sits in either shows it. Since 2026-11-04 (gap 25 (d)); before, a face-up card alike
   bounded nothing in the other sort and whether the hand sat in a sort was told by the real
   cards, so the card alike got a wider name than its twin would: a tell. Left: in a hand you
   rearranged (in neither sort), the order they sit is taken for the game's tie-break; where the
   game puts a face-down card on the other side of a face-up card alike, the screen after a sort
   bounds it by the neighbour there (it may then look like a Stone card, say, which the name
   leaves out): the name is the side the order they sit gives, still holding the card but not
   what that screen shows, and the draws don't weigh both sides. Of 10,391 saved states none
   hold such a hand (2026-11-04; the one state whose bounds moved sits in a sort), but the
   simulated player meets it in every round on a deck with cards alike: its mid-round hand
   takes drawn cards at the end (`sim::draw`) where the game sorts the hand after each draw
   (common_events.lua `draw_card`), and `decide_unseen` reads that order (how the snapshot moved
   at gap 25 (d)). The fix: the simulated round sorts its hand after each draw as the game does,
   and the draws weigh which side a card alike lands (`Hidden::draw` over both orders). The names depend on the order
   your cards sit in on purpose (with face-down cards the order is information: ui.rs
   `fingerprint` already re-analyses on a re-sort), so the order-invariance test in `advise.rs`
   compares them with the place taken out, on hands that sit in no sort.
   Where the face-up cards bound it
   nowhere (every card face down) or bound another face-down card the same way, by its order
   among the face-down cards in the rank sort ("the 2nd highest by the rank sort"). Never the
   stand-in or the real card. Best play, its alternatives, the arrange row (`advise/play.rs`
   `shown`), a tarot's targets (`tarot_values`, whose note before then named the real card under
   The House: "Strength on Q♠" from the fresh deck), the owner's logged choices (`choices.rs`) and
   the CLI's hand line use it; moves that differ only in which face-down card they use are no
   longer merged in the alternatives shown (they shared one label); a
   discard lists face-down cards after the rest by place (no longer by their stand-ins' ranks);
   the page shows such a card as "?" with its place and pins (ui.html). Replay fixtures name a
   card by its place with `"#n"` (the nth from the left, through `indices`) in `best_not_cards`,
   `best_not_played` and `best_played`, and `overrides`' candidate fixtures write a face-down
   card so. What the boss says (The Mark: only face cards) isn't in the name (gap 25).
36. **Money past the cap counts in the long run for the shop's options but not for the pool, and
   the race for the joker a buy replaces counts saves at the two bosses only.**
   *In play:* money far past what earns interest still buys rerolls and packs, so a joker that pays
   every round, or a rental that costs, matters even when you're rich. Counted for what's on sale,
   not yet for jokers you might find.
   Since 2026-10-24 the joker a buy replaces is
   chosen by the shop ranking's measure (`shop_measure`), every sale and place raced, ties
   reported, no joker kept out by name, a Negative joker never sold to make room (Moves tried;
   register "The joker a buy replaces"), and the projection's own swap and a sellable option's
   floor are judged with the money (`fates`: the joker's income and rent go with it, the find
   in its best slot; `floor_for`: scored on the board you'd hold). Since 2026-10-25 a joker's
   money is the round's as the game pays it, measured (register "A joker's money"): the money
   a round won pays with it against without it on the same rounds of this ante's plain blinds
   (`LongRun::money_board`: scoring, discards, the engine's round end with every joker's
   `calculate_dollar_bonus`, a hand left at `money_per_hand`), carried as money held every ante
   in the projection (`LongRun::income`: the board the projection holds against yours, and yours
   against it without the jokers the engine pays money for, so a copy counts once), so
   Business Card, Faceless Joker, To Do List, Rough Gem, Reserved Parking, Golden Ticket,
   Trading Card, Satellite and Delayed Gratification count, and a copy (Blueprint,
   Brainstorm) pays as the game pays it (discards and scoring yes, `calculate_dollar_bonus` no).
   The income table (`income_per_ante`) is retired; what a joker pays besides a round's play
   comes from engine facts (Rocket's raises, Egg's sell value; To the Moon's interest, which the walks pay as a rate on the money they hold). Only the
   rounds both boards win count: a lost round ends the run, and what a joker does to the chance
   of winning is counted as that chance; a difference counts once clear of its own error. The
   play side of skip-or-play takes the round's measured money (`round_money_now`) for the old
   hand-set $1 of a hand left plus the table, so To the Moon's interest, counted there twice
   before (the save's interest amount and the table), is counted once; since 2026-11-15 the
   money's walk (gap 17) and the economy vouchers' ante take it too, through one cash-out
   (`LongRun::cashed_out`, an ante of them `LongRun::ante_money`). On 71 of the owner's saved full-slot shops with Business Card,
   Faceless Joker, To Do List, Rough Gem or Reserved Parking (owned or on offer), whatif on
   2,000 rounds: Business Card $0.4–7 a round, Reserved Parking ~$1.4, Faceless Joker $1–1.6;
   the joker a find replaces moved on none (the owned money jokers are still sold, rightly: run
   A7LD1T91's and B43IFPN9's money is past the cap, (a); 41EW553P's Business Card pays $0.36; on
   G1SF8AK5 selling Droll for a find halves The Manacle's odds, fixture
   `shop_faceless_sold_for_a_find`); every money joker on offer rose (Business Card ×0.56 →
   ×0.90 on PSU5PB8E's face-card board, fixture `shop_business_card_face_board`: whatif no odds
   lost and $1.4 a round won more after its rent, still below leaving the shop as an eternal
   rental holding a slot to Ante 8; Faceless ×0.78 → ×0.98 on GA74B7U3, Reserved Parking ×0.78 →
   ×0.87 on I6XKKH65, To Do List ×0.58 → ×0.64, Rough Gem ×0.99 → ×1.04). On the fixtures Best
   play moved on none; two shop orders moved (Grabber above the reroll on
   `shop_golden_kept_by_name`: its hand more pays $1 at a won round's cash-out, $3 an ante; a
   tie inside 1% swapped on `burglar_banner_no_discards`); 2 of 135 saved Best play picks moved,
   both unclear to the oracle (+0.01% ± 1.0%, +3.3% ± 11%; the judge shares this valuation).
   Player bench and parity unchanged. A shop analysis is 8–22% slower (a money board per sale and
   per joker bought). What's left: (a) money past
   the planet-level cap counts in the long run since 2026-11-21 on the boards that change your
   money there, not yet in the pool. In a shop or an open pack where some board the long run
   projects (yours without a joker you could sell, during keep-or-let-go or as it decided; with a joker on offer, with a voucher's round) holds a different
   amount past the cap every ante than yours, in whole dollars (`past_reached`), the long run is
   built a second time once `Spending` is valued (from the pool and the tarots, which the first
   long run values), counting what a board's money past the cap buys against your board's
   (`LongRun::past_cap`; `past_of`: the jokers' money less rent on top of the money you hold
   now, its part past the cap, the same every ante as the projection holds its money;
   `Spending::factor_with`: packs bought from the money held past the cap and the board's whole
   flow, the rerolls' walk paid the difference before each shop, rent in reverse), in the
   keep-or-let-go and in the options whose board's money it moves (`past_moves`: the jokers on
   offer and one picked from an open pack, your jokers' sales, a voucher that changes a round's
   hands, discards or hand size); where the second long run keeps or lets go your jokers
   differently, every option is valued on it again (the pool's draws still against the first
   long run's board, below). No first ranking is made there. An economy
   voucher's money every ante stays the ranking's money held (`extra_money`), not counted again;
   an option's own one-off money past the cap is the ranking's `Spending` factor on what it
   leaves you, as before. On F67C37FV's Ante 3 shop at $60 the projection now keeps Mail-In (its
   ~$8.8 an ante past the cap) and lets only Invisible Joker go, and the shop's Greedy Joker, an
   eternal rental, falls ×0.864 → ×0.751 by its rent past the cap. On 20 of the owner's
   richer shops (Antes 3-8, $35-$153, money held within $20 of the cap or past
   it) it is counted on 11 (on the fixtures the board with every joker kept adds
   `shop_next_ante_hopeless`, its numbers unchanged): the first option and the top by value moved on none; selling Golden Joker fell
   ×0.96 → ×0.87 (A7LD1T91's Ante 5 shop at $62) and other sales moved both ways by up to 0.09
   (Misprint ×0.99 → ×0.91, Mystic Summit ×0.92 → ×1.00, both on N2ELPHBR's Ante 3 shop at $69;
   not traced one by one). Those
   shops' full pass is 7% slower (F67C37FV's Ante 3 shop 19.3 → 23.9 s), the timing set's 1%
   (2026-11-21). The ×0.78 that parked
   the patch of 2026-10-27 (a first pass of the whole analysis, ported and measured: 1.7× the
   time on those shops) was the one buy on offer there, Greedy Joker, a rental that sold Mail-In:
   its rent and Mail-In's money both counted past the cap, as built to, not a bias in the money
   measured. Not counted yet (the queue's "What's left of gap 36"): the pool and what draws from
   it (the dig list, the reroll, Buffoon packs, Judgement, Wraith, the tarot packs that hold them,
   The Fool and The Emperor that read them) and what `Spending` is valued from read the first
   long run, so a pool money joker's money past the cap, and a drawn rental's rent, count nothing
   there; the rescue list; the joker a buy replaces is raced on the first long run; a sellable
   option's floor (`floor_for`) counts its ante of rent and money as one-off money, not through
   `Spending`, as `sold_now`'s round does; a deck change's money (Gold cards, `deck_round`'s
   income) isn't counted past the cap; the rerolls' walk starts from the money past the cap
   alone, so the interest it pays is that money's (and the flow's difference's), not the cap's you
   earn on all you hold, and it pays every round's whole cash-out on top of the levels the same
   money buys (gap 17's two models), so a dollar more past the cap is worth less there than on a
   walk paid only the money past it; a buy that sells one of your jokers is measured against a
   typical find in that joker's slot (`ratio`), so the money the sale gives up counts only in the
   race; (the keep-or-let-go judged jointly and by paired noise: done 2026-11-27, gap 33); where the keep-or-let-go differs on the second long run, the
   pool's draws (the reroll, Buffoon packs, Judgement, Wraith, the skip verdict's Buffoon tag)
   are measured against the first long run's board, not only without the money past the cap;
   one-off money past the cap (the ranking's `Spending::factor` on what an option leaves you, and
   Best play's `dollar_gain`) buys packs from the money held alone, not from one budget with the
   board's money every ante, and an economy voucher's money every ante counts as money held
   (gap 16); Best play in a blind reads a long run with no money past the cap, so its round
   goals (`joker_worth`) can weigh a joker the shop's second long run keeps as let go, which
   waits on `Spending` being valued outside a shop; the second long run measures again the
   money boards the first one measured (none depend on the curve: shared, the cost would
   mostly go). Fixture `shop_mail_in_sold_rich` (selling Mail-In for $2
   above leaving by value) stays pending: the sale leads on its survival (0.49 against 0.465: the
   money's walk counts the sale's $2, not Mail-In's money before the boss, gap 17). Since
   2026-11-27, with the shop's own reroll cap, every option that stays may reroll at $60 and
   leaving ranks below them (0.284), so the fixture expects what it stood for, keeping Mail-In
   above the sale: the buys that keep it lead (Arcana Pack 0.407, Greedy Joker 0.404), keeping
   it while rerolling didn't (0.296 against the sale's 0.302), the sale's lead that same $2 and
   Mail-In's money. Since 2026-12-03 it does (0.298 against 0.290, 3.1%, about the ranking's 3%
   margin; expected again, in `rank_above` in place of the Arcana Pack's, and leaving above the
   sale kept), not by this gap's fix and its cause not traced: with every board outside a blind
   valued on the order found (gap 26) the sale's rank stayed (0.2897 -> 0.2895) while every option
   that keeps Mail-In rose 2-6% (the reroll 0.282 -> 0.298, its long run 1.024 -> 1.078), so
   something about the boards that still hold it moved, not this row's order; the sale still
   leads on survival (0.487 against 0.475), which is this gap's. (b) The money is this
   ante's rate on your board as it is: Satellite's planets and Cloud 9's 9s as they are now,
   Matador's (a boss's rule triggers it; the plain blinds have none) and Gift Card's (every other
   card's sell value) not counted, and an option that sells a joker whose game role is money and
   whose money the engine doesn't pay says "not modelled" (`engine::PAYS_MONEY`: Gift Card,
   Credit Card, Matador; a label only); the empty slots' stand-ins earn no money while a joker
   bought into one earns its hands left; the rounds are played by the simulated player without
   the round's goals (`RoundGoals`, as `value::Growths`' first pass). The plain policy cashes a
   paying discard too (`sim::policy_core`), so the two differ only while a card that pays at
   round end is in hand (a Gold card, a Blue Seal: the plain player then plays the win keeping
   it, `win_keeping_seals`, where the goals player cashes the discard first) and in the finish the
   goals player picks by what it makes (`finish_play`). Measured 2026-11-29 on 0a1b18b and not
   built (D21), with goals of a dollar at 0.01 of the run's value and a hand left, no joker's
   worth or planet (`whatif`'s money, 2,000 rounds, a scratch switch): on 23 of the owner's shops
   with Delayed Gratification, Mail-In Rebate, Faceless Joker or Trading Card owned or on offer
   (one per run, joker and owned or on offer, of 89 such shop visits) a joker's money a round moved
   on 4, all Mail-In or Faceless on offer on decks with Gold cards or Blue Seals, by +$0.2 to +$1.2
   (Mail-In on 7JR7ZTZ6's Ante 6 shop $3.6 → $4.8), the rest within $0.05; on all 22 visits with
   one owned on such a deck, by +$0.05 and +$0.21 (Mail-In, F26FRJ8U), the rest within $0.08
   (Delayed Gratification: no part of the player keeps a discard for it, and a paying discard is
   cashed without netting what it costs it). On the 4 that moved and two more on offer, the full
   analysis kept every shop's top three: Mail-In ×0.876 → ×0.895 (13th either way), every other
   option's rank within 0.6%. Trading Card measured exactly $0 a round, less its rent, on both
   players on its 3 shops: both cash a paying discard only when discarding the whole hand would
   pay (`discard_money` on every card, in `policy_core` and `decide_step_open`), which Trading
   Card's one-card pay never meets unless another joker's discard pays too, or the hand is one
   card (the queue's "Found along the way"). Green Deck's discards left pay in
   the measure and, since 2026-12-05, in the simulated player's round value
   (`RoundGoals::value`, `Outcome::spare_discards` at `per_discard`), and its no interest is read
   (`modifiers.no_interest`, `RunState::interest`: none paid at any rate or cap, To the Moon's
   and Seed Money's included; the key as the reviewer of 260f37c read it in state_events.lua
   `G.FUNCS.evaluate_round`, not checked against the Lua again: no saved state is a Green Deck
   run's; the queue's "Green Deck's no-interest rule read in the Lua"). Not yet on such a deck:
   "Spare money (held above the interest line, each ante)" (the register) still takes the line
   at the interest cap (`LongRun::line`), so the money's
   walk, the planets' and the events' spare money and `Spending` hold back money that earns
   nothing there (the line would be $0 where nothing pays interest), and the page's
   labels (the blind's "+ interest", Seed Money's and Money Tree's "interest cap" note, Best
   play's money shown without the discards left) still read as on any deck (the queue's "What's
   left of gap 36 (a)", (m)-(o)). (c) Mr. Bones' save counts
   in the race only at the two bosses it plays: a save on the rounds between them (this ante's
   Big Blind, the next ante's Small and Big) neither counts nor uses him up there. Since
   2026-10-27 the shop ranking counts it for every option through all of them (`save_lift`,
   register), a save is spent once for each copy (`Board::saves_lost_round`: the first that
   saves dissolves, state_events.lua `end_round`; the race and `swap_measure` leave a second
   copy for the next ante's boss; a Blueprint or Brainstorm copying him spends the same save; a
   Negative one takes its slot), and the ranking's survivals count it (the trouble lines that
   read it too, the shop ranking's and the race's, are gone since 2026-11-19). Not yet: the blinds ahead of Best play (`value::Ahead`) count chances on score
   alone, as the shops' lift added there is measured; a saved round pays no blind reward
   (state_events.lua `evaluate_round`) but the money's walk pays every round's; what the cash-out
   still pays a saved round (Gold cards held, the jokers' round-end money, Blue Seal planets)
   isn't paid in the simulated round;
   fixture `shop_bones_save_counted` (GA74B7U3's Ante 6 shop: Mr. Bones for Gros Michel read at
   The Goad on score alone, 29% against 87% with the save, ranked below Credit Card).
   (e) Invisible Joker's and Cartomancer's worth isn't modelled (gap
   16), so with no other cost to giving them up they go first. (f) A perishable on offer counts
   its income to Ante 8 in `long_of` (only Gros Michel's run-out is valued). Found reviewing PR
   #12, 2026-10-23; narrowed 2026-10-24 and 2026-10-25.
37. **The jokers' order is one order for the board, never chosen for the moment it acts in
   (partly done 2026-12-13: each hand scored with a copy joker beside what it copies for that
   hand, and a blind's board on the order found; left: the order at a discard, the blind's start
   and the round's end, "What's left of gap 37").**
   *In play:* Blueprint copies the joker on its right, and you can move it for free at any moment:
   beside Burglar when the blind starts, beside your best scorer when you play a hand. The advice
   now does the second, not yet the first.
   `order_search` picks one order over a fixed set of deals (gap 26), and Best play scores the
   jokers as they sit; since 2026-11-02 the valuation takes that order outside a blind too (gap
   26), so what a copy would do at a moment the order isn't chosen for is missing from the value
   as well. But the game asks the jokers to act at separate moments (`calculate_joker`'s
   contexts: a blind selected, each hand scored, each discard, the end of the round, leaving the
   shop), and a player rearranges them for free between any two. A copy joker (Blueprint,
   Brainstorm) copies whatever is to its right at that moment (card.lua, Blueprint's
   `calculate_joker` passes the context on), so the best order belongs to the moment: Blueprint
   beside Burglar when the blind is selected (+3 hands), then beside the joker that scores most
   for the hand played; beside Trading Card for a discard, Golden Joker or Rocket at the end of
   the round, Perkeo leaving the shop. Conditional jokers can make the best scoring order differ
   from hand to hand as well. The general fix: the order chosen per context as part of the move
   (Best play's plays and discards, the blind's start, the round's end), on an engine that models
   the copy in each context (the parity tier found `setting_blind` modelled only for Burglar
   itself, D17). Raised by the owner 2026-10-24, while the bot bench's joker order was fixed.
   **Measured 2026-12-10, done 2026-12-13.** Of the owner's 53 runs, 2 held a copy joker (Blueprint
   both times; 271 of 6,535 saved states). On the in-blind states of the one with Card Sharp,
   Vampire and Blueprint (P6TPNC3T), the best order for the hand in hand (`sim::best_play` over
   every order) beat the best one order for the round (chosen knowing every hand) on 17 of 34,
   and on 2 only the hand's own order wins it; the owner moved Blueprint between Vampire and
   Card Sharp from hand to hand themself (a7-r19: copying Vampire on the round's first hand,
   Card Sharp after). On in-blind states without a copy (1,495 with 2-6 jokers whose place can
   change a score), no hand's best order beat the round's best one order (0 of 359 in the 5
   runs where any order beat the row): conditional jokers alone never needed one. But there
   the row as it sat lost to another order on 64 states (12 where only that order wins the
   hand: 11 on LK1JWUX3, whose Baseball Card's ×1.5 lands at each Uncommon's turn, behind three
   Uncommons before Spare Trousers' +40, and 1 on P4NKP4S7), which in a blind was neither
   valued nor advised. So since then: (a) a blind's analysis runs on `order_search`'s order too
   (`analyze`, its option boards by `Ctx::placed`; `whatif` the same), the order advice shown
   there as outside one, but not under Amber Acorn, which turns the jokers face down and
   shuffles them as the blind is set (blind.lua `Blind:set_blind`: `RunState::jokers_seen`,
   and no copy moves there); (b) every hand is scored with the jokers in the order that scores
   it most among the row and each copy joker moved to copy each other joker (`engine::score`'s
   `copy_arrangements`, chosen on the hand's floor pass as the cards' order is, and where a
   joker rolls a chance on its floor and ceiling passes averaged; under The Hook measured on
   the hand without its discard, which averages every pair it could take, then kept only where
   the hand with it floors no lower than the row; kept only with no lower floor, no less money
   and the jokers left the same), so the simulated player, Best play and the order search play
   it too, and Best play names an order for its play where your row scores the play less on
   that measure, or only the order reaches the chips still needed, and never one that doesn't
   surely reach chips still needed your row surely reaches, as it sits or with its copy moves
   (since 2026-12-19: a Misprint's ceiling had the order valued named over a hand your row won
   on any roll; under The Hook "surely" is the engine's `Outcome::sure`, each pair's cards
   arranged again, not yet on the one card order the player holds: the queue's "The Hook: one
   card order for every pair it could take") (`PlayAdvice::jokers`, `joker_indices`; the
   page's "Before playing, set jokers"): the first that scores it as much of your row with its
   copy moves, the order advice's with them, and the order valued with them (not the fewest
   moves: the last two can move jokers that change nothing, "What's left of gap 37"). On the
   two copy runs' 95 in-blind states (2BTAA2XK 61, P6TPNC3T 34) the row with those moves
   reached the best order's score on 91 (measured before the floor rule above); the 4 short
   were 2BTAA2XK rows that weren't the best one order; on all 4 Best play names no order for
   its play now (the row as it sits scores it within 0.5%, after the floor rule; rerun on the final code, 2026-12-14). Fixtures:
   `blind_blueprint_moved_for_the_play` (your row with Blueprint moved) and
   `blind_order_found_for_the_play` (LK1JWUX3 a6-r14: no copy, the order found). The order
   search ranks each order on its hands scored with those moves, times the hands the blind's
   start gives it as the jokers rest (Blueprint resting beside Burglar for its +3 hands, moved
   to the joker worth copying each hand); orders of equal worth (a copy's resting places,
   where no moment besides a hand reads them) go to the one worth most as the jokers rest
   (`score_jokers_as_they_sit`: what a player who doesn't move them plays; the bot moves them
   per play since 2026-12-20, `tools/botrun.py` `play_jokers`), and where your row's hands tie the order found that way, the
   order advice names it by its gain as the jokers rest, said so (the page's "if Blueprint
   isn't moved each hand", `OrderAdvice::as_they_rest`; since 2026-12-16: from 2026-12-13 the tie kept your row, so a
   Blueprint resting at the right end copying nothing was never moved, the bot's included:
   BAVANG01-7 a3-r4, Wrathful Joker, Photograph, The Order, Blueprint, +95% as they rest on
   Wrathful Joker, Blueprint, The Order, Photograph). Ranking on the resting order alone (tried after the second
   review) kept Blueprint copying Joker beside Burglar, 7 hands where 10 were free. The game, read for this: a copy pays nothing at the round's end
   (state_events.lua `G.FUNCS.evaluate_round` calls each joker's own `calculate_dollar_bonus`:
   Golden Joker, Cloud 9, Rocket's payout), and Rocket's raise, Egg, Gift Card and Trading Card
   are under `not context.blueprint` (card.lua `Card:calculate_joker`), so the examples above of
   Trading Card at a discard and Golden Joker or Rocket at the round's end don't hold. A copy
   acts outside a hand at a blind's start (Burglar, Riff-raff, Marble Joker, Cartomancer), the
   first hand drawn (Certificate), a discard (Burnt Joker, Mail-In Rebate, Faceless Joker), the
   round's end (Mime's held cards) and leaving the shop (Perkeo): those read the resting row,
   not an order chosen for the moment (on the owner's copy boards none in a blind: 2BTAA2XK
   a8-r21 held Mail-In Rebate with Blueprint on 21 Tarot Pack states, sold before the blind).
   One copy moved at a
   time, from the row: a budget (the register; two copies' targets aren't searched together).
   The choice weighs the hand's chips alone, not what a copy changes besides (money, a joker's
   own growth: such an order is kept only with no less money and the jokers' own changes as on
   the row, and no lower floor). `tests/joker_order_moments.rs` reruns the measurement (on
   this engine every order's hands already take the copy moves, so on a copy board it measures
   what's left beyond them). The cost: on a copy board each hand is scored once per copy target
   too, and so is every board an option adds a copy joker to (a shop's, a pack's, the pool's
   Blueprint and Brainstorm): timed old against new side by side on timo-PC 2026-12-14 (load
   2.5-25, against 34ff652), on the owner's copy boards a hand in a blind 192.3 → 360.8 s (+88%)
   and a shop 83.8 → 204.0 s (+143%); on the default set (no copy joker) +1% and +7%, but two
   shops without one +14% and +20% (the pool's copy boards, which part not measured). Cutting
   it is the queue's "Copy-joker boards' analysis time". Judged on the owner's Blueprint boards
   (95 in-blind states): 27 Best play picks moved, 8 better, 11 tie, 8 unclear, 0 worse; of 31
   copy shops 3 top picks moved, 1 better (a bot's Ante 8 Luchador → Jupiter), 0 worse; of 174
   shops (the 144 judge shops and 30 offering Blueprint or Brainstorm, whose pool and shelf
   copy boards take the order search's tie-break and the Hook gate too) 2 moved, both a
   Brainstorm you can't afford ranked above the same first affordable pick (BAVANG16 a5-r13).
   **Fixed 2026-12-16** (the outside review of 2026-12-14): a hand's copy order has one rule,
   `engine::score`'s `copy_order` (its fast path `score_arranged_jokers` tested against it, under
   The Hook too), chosen on what the player sees before pressing Play wherever it's chosen (Best
   play, the order search, every simulated round): with a face-down card, on passes where it
   does nothing (`score_seen`, as the cards' order already was) and, played, makes no part of
   the hand (the hand the face-up cards make: the game names it ???? while one is selected,
   cardarea.lua `CardArea:parse_highlighted`), the order then scored on the real cards (it was
   measured on them, so under The House, The Wheel, The Mark and The Fish which joker Blueprint
   copied read what the card was; and, played, the cards' order tried for it read the hand the
   card made, fixed 2026-12-17 by the outside review); in the simulated round set before The
   Hook's discard, the discard made with the jokers so set (Mail-In Rebate copied only where
   Blueprint is set beside it, as Best play counts it; fixed 2026-12-17: the discard had met the
   row as it rests) and what it leaves scored on it (`sim`'s `pressed_and_scored`, and a held
   card's worth under The Hook, `held_value`, the same where the draw pile has cards; with it
   empty no discard is simulated there, as before; it was chosen on the cards the discard left);
   Best play's check whether to name its play's order on the same seen passes, and after a sale
   by which joker is which (`Joker::id`) in your row as it then sits (none was named there; a
   consumable used first in a blind adds or removes no joker, `sim::Use`); no order search or order
   advice for the blind under Amber Acorn (`best_order` named one as a fallback; boards
   projected later in the run are still arranged); and a copy's better resting
   place named again where your row's hands tie (above: 100 of 535 saved copy states outside a
   blind and 17 of the owner's 95 in a blind now name one). Best play's order after a sale had
   also crashed the analysis where your row had more places than the board jokers (2BTAA2XK
   a8-r22, Verdant Leaf). Judged: no Best play pick moved on the copy boards' 95 in-blind
   states (none of the owner's holds Brainstorm) nor on Verdant Leaf's 40, no top pick on 61
   copy shops; the values move only on copy boards meeting face-down cards or The Hook in their
   simulated rounds. The one list top that moved: a face card The Mark turned down now does
   nothing for the copy (`mark_facedown_spade_kept`: Blueprint and Brainstorm beside Photograph
   and Hanging Chad fall from the rescue list's top, Blueprint's chance in this blind 100% →
   92%; before, the copy read the card; the register's joker-order row names what replaces it,
   gap 25 (h)). Left: the queue's "What's left of gap 37".
38. **The shop pool assumes every joker unlocked.** The game offers a locked joker in no shop or
   pack (common_events.lua `get_current_pool`: `unlocked ~= false`, legendaries aside), and
   `shop_pool` doesn't read the profile's unlocks (`meta.jkr`), so on a profile with jokers
   still locked the shops ahead are valued with jokers they can't show. On the owner's profile
   every joker is unlocked; on the bot's profile 35 weren't (13 of the 20 rares) until the
   owner unlocked all on 2026-10-23. The fix: the pool read with the profile's unlocks, as the
   parity tier already reads the profile for the game's own pools.
39. **Skip-or-play on a poor board: the money's walk and the blind it doesn't count (partly done
   2026-11-17: the walk's greedy buy, the next ante's floor, an unvalued tag's verdict; done
   2026-12-02: the Big Blind between, a shop paid for up front never lower; 2026-12-04: the
   shop ranking's measure and ties; 2026-12-05: a Double Tag's copies (gap 21); left: an
   unvalued tag's skip that wins without it, the rest of "What's left of gap 39").**
   *In play:* skip this blind for its tag, or play it for its money and shop? On a weak, poor board
   the two are hard to tell apart, and part of what each side brings isn't counted.
   Found 2026-10-31 by the bot following skip-or-play (3127f3e, BAVANG01-03,
   Anaglyph Deck, Gold Stake): on BAVANG01 (Photograph rental and eternal, Wrathful Joker, $1-7)
   it skipped both blinds of Antes 2 and 3, the skip side's chance through the shops ahead (the
   money's walk: `survive_with`, `next_with`) coming out higher with a shop fewer (the next
   ante's boss 0.081 against 0.155 at Ante 2 Small). Since 2026-11-15 the skip side's shops are
   the play side's at the same point (`Shops::dropped`). Traced walk by walk (2026-11-16):
   - The walk bought any joker that added anything the money paid for, so playing's extra shop
     could spend the money on a weak find and leave too little for a better one after it
     (`a_weak_find_leaves_the_money_for_a_better_one`: 1.26 against 1.45 with that rule). Since
     2026-11-16 a find must add a bar per dollar of its price, chosen with the rerolls
     (`BUY_BARS`, the register's money's walk); on three of the card's states the bar chosen was
     above none in 22 of the 183 times the walk ran (counted on a first version that also walked
     one shop for the Big Blind between). It isn't the whole cause: on
     `shop_blueprint_sold_unarranged` (BAVANG23 a4-r6, Fibonacci rental, $10, a Small Blind
     paying nothing) the skip side's next ante is still 0.209 against play's 0.203 with as much
     money ($10 against $10.08) and a shop fewer, and on `shop_keep_unfaded_ramen` 0.082 against
     0.077, both the same before and after the bar: leaving the extra shop isn't among the
     policies tried (the bars are tried at the fewest rerolls), not traced further.
   - The game's money, not a bend: from Red Stake the Small Blind's own reward is nothing
     (game.lua `no_blind_reward.Small`, zeroed in blind.lua `Blind:set_blind`), though its round
     still pays $1 a hand left and the interest (state_events.lua `G.FUNCS.evaluate_round`), and
     a played round's end charges the rent (card.lua `Card:calculate_rental`), which a skip
     never reaches. So skipping a Small Blind saves money only where the hands left and the
     interest come to less than the rent, as on these $1-7 boards, where playing's extra shop
     has little to spend; the cost counted is that shop's finds at the boss. The owner calls
     the rent a backwards reason to skip: a weak board skipping is "running into losing".
     Counting the Big Blind between doesn't settle it: the version that counted it (tried,
     below) kept every skip lead on the card's states at about the same ratios (Rare Tag
     0.187 / 0.332, Meteor Tag 0.281 / 0.431: one shop with $1-2 buys little), and the only
     runs on these seeds (the play-every-blind series, below) died earlier playing. Whether
     such a skip is wrong is the owner's call on what the advice should value, and runs'.
   - A tag the advice doesn't value got a verdict on what skipping costs alone: since 2026-11-17
     "not modelled" (no verdict; the bot plays; the overrides report grades the owner's choice
     there as no verdict). That is 238 of the owner's 451 saved blind selects with a choice
     (53%: a Juggle Tag valued only on a Big Blind). A next ante's boss neither side gets
     through decided the verdict by noise (0.000 against 0.003): it now counts at least three
     wins in its rounds both ways, as the shop ranking counts it (gap 13), so this ante
     decides; a this ante neither side gets through was still decided by its numbers until
     2026-11-19, when this ante got the same floor, as the shop ranking's survival did
     (`option_value`). The next ante's floor moved no verdict on the states
     measured then (the snapshot, the owner's 60 below, the card's six; this ante's: the Done
     entry of 2026-11-19): on BAVANG01 Ante 3 Small,
     where noise gave skip, this ante gives skip too (0.095 against 0.183: playing carries the
     Small's risk; the Juggle Tag there is now not modelled). Double Tags held were named on the
     tag ("would copy it: not modelled") until 2026-12-05, when they were counted (gap 21).
   On the card's states, base → now (play against skip, the three factors multiplied):
   BAVANG01 Ante 2 Small, Rare Tag, $1: skip (0.134 / 0.255) → skip (0.196 / 0.348), the free
   Rare joker and the game's money; Ante 2 Big, Garbage Tag: skip (0.167 / 0.174) → close
   (0.226 / 0.229); Ante 3 Small, Juggle Tag (+3 hand size for the Big Blind, not valued): skip
   → not modelled. BAVANG03 Ante 2 Small, Meteor Tag, $2, The Needle ahead: skip (0.197 /
   0.335) → skip (0.303 / 0.448), two planet levels for a one-hand boss; Ante 3 Big, Charm Tag:
   play (0.666 / 0.628) → close (0.666 / 0.650); Ante 3 Small, Standard Tag: skip → not
   modelled. Skip-or-play now says skip on two of the six where it said skip on five; the bot,
   which already played a tag the advice doesn't value (`tools/botrun.py` `blind_select`,
   since af03237), skipped three and now two (the Garbage Tag is close). These are the page's
   300 rounds; the bot plays at 100, where the floor is 3 wins in 33.
   On 60 of the owner's blind selects (25 skips), base → now: each of the 33 whose tag is
   valued keeps the base's verdict (28 play or skip, 22 of them the owner's choice; 5 close),
   so the walk's bar and the floor moved none of the owner's; the 27 whose tag isn't valued get
   none now (at the base 20 play, 2 skip, 5 close, the owner's choice in 14; the owner skipped
   11 of them). `skip_or_play_next_ante_hopeless_plays` pins a next ante hopeless both ways
   (the owner's A2LFYPWG Ante 5 Big, Skip Tag: the next ante 0.000 both ways, this ante 20%
   against 0.3%: play, as the owner did); the base said play there too (the next ante 0.00016
   against 0.00014, the products 3.3e-5 against 4.7e-7), so no fixture shows the floor
   deciding.
   Fixtures (the `skip_verdict` key): `skip_or_play_unvalued_tag` (BAVANG03 Ante 3 Small,
   Standard Tag: not modelled, skip at the base); `skip_or_play_weak_board_plays` (the owner's
   GA74B7U3 Ante 3 Big, Investment Tag, $25: play) and `skip_or_play_money_tag_skips` (P4NKP4S7
   Ante 4 Small, Handy Tag: skip), which pin verdicts the base already gave and the owner chose;
   `skip_or_play_next_ante_hopeless_plays` (a hopeless next ante, above; the base gave it too).
   Done 2026-12-02: the blind between the one chosen and the boss (the Big Blind when the Small
   is on offer) counted its money in the walk on both sides and its chance on neither, so the
   shop playing buys before it wasn't credited (and a skip met it with no shop, uncounted).
   Each side's chance through this ante from the blind on offer's end is now the boss's chance
   from that side's money walk (as before) times what the Big Blind does to it (the runs it loses, and what the board grows in it: more
   than 1 where that outweighs its risk, the product at most a sure pass): the Big
   and the boss played one after the other on `value::Ahead`'s chained runs, from your board as
   it is on the play side (what the Small's own round leaves it isn't carried: a joker that
   grows or fades in it, The Pillar's cards) and from the board the skip leaves, each blind carrying what the shops before it find (`Ahead::with_lifts`,
   `Ahead::before_boss`: the chain's chance against the boss's alone on the draws the boss
   has in the chain, `sim::chained_runs_from`, Ancient Joker's suit drawn as the chain draws it,
   both before `AHEAD_FLOOR`; where the boss alone wins under three runs, too few to read a
   ratio from, the chance through the blinds before it alone). Playing, the Big's lift is the play side's walk read after the shop before
   it (`money_value_by_shop`, without a boss reroll in hand: only the boss is rerolled) and the boss's the whole walk; skipping, none before the Big and
   the skip side's walk before the boss. In the shop the shop you're in is both sides' and
   isn't walked, as before. A tag taken at once (a pack's pick, Meteor's
   planets) lifts the Big Blind by what it adds to the boss; a Rare or Uncommon Tag's joker
   and the money tags' money come in the shop after the Big; the Juggle Tags held act at the
   next round played (the Small when played, the Big when skipped), so a Juggle Tag taken on
   the Small Blind is valued at the Big Blind (it gave no verdict). Tried 2026-11-17 and taken
   out before this: the boss's lift from one shop's walk read as a multiplier on the Big's
   scores beside `Ahead`, a second reading of what it measures (the "One source of truth"
   pattern), with the money of the one-shop and the all-shops walks counted twice on the play
   side, and in the shop crediting playing with the shop you're in. The play side's walk is no
   lower than the skip side's from the same money, on the walks its policy is chosen on: a walk
   whose first shop is paid for up front (`Shops::prepaid`), with another shop after it, also
   tries leaving it as it comes (a walk of one shop doesn't, nor one priced for a money card),
   which from there is the skip side's walk (`Shops::dropped`, the same shops' cards) with its
   own policy (register, the money's walk; `money_walks`). Tried first and not kept: leaving
   the first shops after a blind as one more policy of every walk, under the bar and caps
   already chosen (one shop, then one more while that chose better). It still missed the skip
   side's walk on `shop_blueprint_sold_unarranged` (0.133 against 0.146, playing $2 richer:
   the skip side's best was a shop left and a reroll a shop, a pair the play side's caps,
   chosen before leaving, never tried), and it moved every shop's walk (30 of 57 fixtures'
   numbers; `shop_hermit_held_while_poor` lost its hold, gap 16's lean (b): the plan's walk
   left the shop after the Small, so the card paid most as money now after the Big, +$20
   against +$14, where the option's walk then read the next ante 0.788 against 0.826): the
   fixtures repo's `patches/gap39-walk-leave-ladder-2026-12-02.patch`, for the shop judge to
   measure (parked: "What's left of gap 39"). Measured: snapshot 30 of 57 fixtures changed (20 in
   skip-or-play's numbers, 10 in its note's text only) and 1 new, 4 verdicts moved; a 45-state
   sample of the owner's 101 saved Small Blind selects with a valued tag (the fixtures repo's
   `patches/gap39-owner-samples-2026-12-03.txt`; 44 with a base reading; they played 37 of 45),
   8 verdicts moved, all where they played (against them 22 -> 16, with them 10 -> 13), none of
   the 8 they skipped (a shift toward play reads so too: the mean skip lead fell 0.059 -> 0.047);
   30 of their Big Blind selects with a valued tag, 1 moved (skip -> close, they played); 12
   shops after a boss, 3 moved (2 toward their play, the third's choice not saved); their 11
   Juggle Small selects, no verdict before, 9 now with their choice, 1 close, 1 against (35K1TYBU
   Ante 5, hopeless both ways, skip by the long run, where they played). On Gold Stake rental
   boards a Juggle Tag can now skip by the rent as the valued tags do (`shop_rare_tags_free_jokers`,
   BAVANG01 Ante 3, $7: both ways 0.000 this ante, the long run 0.76 against 1.00, not modelled ->
   skip), the owner's call above; `shop_keep_unfaded_ramen` (not modelled -> skip) skips on this
   ante, 0.46 against 0.58: the Small's own risk and the Juggle's hand size at the Big, not the
   rent ($21: playing's interest pays it).
   Done 2026-12-04 (gap 39 (a)): skip-or-play on the shop ranking's measure and ties. Each side
   is `shop_measure`'s survival × the next ante's boss × √(the long run × the strength at the
   next ante's boss), where it multiplied the long run in whole: that strength is what the
   side's money finds in the shops before that boss (`money_value_walks` on `Kept::Weighted`,
   each pool joker's scores there against your board's, as the shop's `next_strength` of an
   option that keeps your board), skipping times what the boards the skip leaves add there
   (Meteor's planets, a joker the skip grows: the boards its next-ante chance is played on), the
   skip side's against the play side's. A tag's pack or joker isn't counted there (it counts this
   ante and in the long run), as its chance there doesn't count it (heuristic): read as the shop reads the same card on offer
   (a Buffoon pack by `reach_draw`, Arcana and Spectral packs by their best card's reach, a
   Rare or Uncommon Tag's joker as its rarity's mean), tried and not kept: it turned the owner's
   sampled Charm, Ethereal, Rare, Uncommon and Buffoon Tags to skip where they played, verdicts
   against their choice 24 → 30 of 75 in the strength alone and 24 → 36 with its chance there
   too (`Scores::chance` of that strength, as the shop reads a card it doesn't simulate), on a
   pack reading the shop judge has found high (BLZMQ7NJ a3-r7's Arcana Pack, P4NKP4S7 a3-r6's);
   the fixtures repo's `patches/gap39a-tag-strength-2026-12-04.patch`.
   Each side carries a `compare::Noise` (this ante's boss rounds by
   the walk's slope and each walk's gain, the blind on offer's own rounds playing, the next
   ante's boss the same, the strength finds' walks), and a verdict is play or skip only when
   clearly better by the shop's test (`clearly_better`: more than two standard errors, the
   error and 1.5% of the larger added in squares, so 3% at least), else close. Measured before it, on the owner's 75 sampled blind selects with a
   valued tag (the fixtures repo's `patches/gap39-owner-samples-2026-12-03.txt`, 45 Small, 30
   Big; 301bb9c, seeds 42 and 7): the verdict differed between the seeds on 15, the lead's
   spread a seed about 3.4% (Small) and 4.9% (Big), median 2.3% between the two, most of it
   this ante's and the next ante's rounds and walks (log sd 0.058 and 0.064; the long run's
   0.019); skip on 31 of the 75 where the owner skipped 11. After it (seed 42; both sides rebased
   on 0ddca1e, the Investment Tag's money below included): verdicts against the owner's choice
   25 → 13 of the 75, every one on a state they played (their plays 25 → 13, their skips 0 →
   0), with it 30 → 37 (their plays 23 → 28, their skips 7 → 9); skip on 22 of the 75 (32
   before) where they skipped 11; 20 moved (Small: 6 skips and 4 closes to close or play, 3
   skips to play, 1 close to skip; Big: 3 skips to close, 2 plays to close, 1 close to skip).
   Their 12 shops after a boss (8 with their choice saved): against them 3 → 2, with them 4 →
   3, 4 moved, all to close; their 11 Juggle Small selects: none moved. No judge reads skip
   verdicts, and the owner plays 85% of these states, so agreement leans toward play by
   itself: their skips are the side to read. Between seeds 42 and 7 (on 301bb9c, before the
   Investment money) the verdict differs on 17 of the 75 (15 before), play against skip on
   none (1 before); the 10 Investment states on 0ddca1e give the same verdict on both seeds
   (the base 7 of 10, one play against skip). The error falls short of what a seed moves the
   lead by (the lead's difference between the two seeds over its error: median about 1.0 to
   1.1 on the Small and 1.1 to 1.2 on the Big, by how it's scaled, 0.67 if it were right; the
   error then the larger of the two directions'), as short on the Big Blind's selects, which
   have no blind between, as on the Small's: so not the Big Blind's chained runs alone; the
   tail is the long run, a tag's own estimate and the next ante's boss near a sure pass
   (2BTAA2XK a3-r5, CFWUUN7H a4-r9), and a verdict near the line still moves between close and
   play by a seed. An Investment Tag's $25, paid at the next boss's cash-out (tag.lua
   `Tag:apply_to_run`, 'eval'), is in the skip side's money for the next ante's shops
   (`Shops::boss_bonus`), where it was in the long run alone: without it, under the square
   root, the measure turned 5 of the owner's sampled Investment skips away from them (BUIGUYZ3
   Ante 1: the next ante 0.75 → 0.94 with it, play → skip). Not in its noise: the
   Big Blind's chained runs, though its lifts come from the walks (`[play_big − p, play_boss −
   p]`), and the rest the shop's leaves out. Since 2026-12-10 each side's walks start from the board it
   leaves with your jokers a find may take the place of (`BoardChange::start`, the shop
   options' walks' constructor): playing, your board; skipping for a Rare, Uncommon or Buffoon
   Tag, your board with the tag's joker added (`BoardChange::buffoon_pick`, priced as the
   pool's mean of its rarity, in a free slot as a shop's Buffoon Pack's pick: none on a full
   row), read at the skip's raised chance where it's above playing's. An Investment Tag you hold already pays its $25 in no walk (only the tag on
   offer sets `boss_bonus`): the queue's gap 39 card. The boss reroll (`BossReroll`, gap 13 (a)) still multiplies the
   long run in whole and closes within 3% (and its reroll's luck). A tag's pack
   isn't counted at the next ante's boss (it counts this ante and in the long run; since 2026-12-10 the tag's joker is on
   the board the skip leaves for this ante's chance, and since 2026-12-12 off the next ante's:
   there both the chance and the strength walk from your board on both sides, since on the
   board without its strength it only takes a slot and charges rent (2026-12-10 to 12 it was on
   the next ante's chance walk, at the skip side's chance and no strength of its own: the
   cross-model review's H3); a Rare or Uncommon Tag's joker only with a shop before this ante's
   boss (after a skipped Big Blind it comes in the shop after it; since 2026-12-12, the review's
   M2, no number moves: no walk of this ante has a shop past that skip). Left (M2's other case):
   the tag's joker is put on the walk at the skip side's chance, `boss_p`, which with Throwback
   held is the larger of the joker's chance and what the skip itself grows (`p_boss`), so a walk
   selling it sells Throwback's growth too where that's the larger; no saved blind select of
   the owner's offers a Rare, Uncommon or Buffoon Tag with Throwback held (27 hold Throwback),
   so not fixed: dividing by the growth read the joker below 1 where it adds nothing)), where the
   same card on offer in the shop counts there by its strength (`next_strength`): this bends
   the design's top, "The same measure ranks shop options, skip-or-play and the best play", for
   now, the same card read two ways, until a judge of skip verdicts says which reading is
   right (the queue's gap 39 card; the shop's own pack reading has its doubts, gap 17). The
   play side's board at the next ante is your board as it is: a played round's Blue Seal
   planets count in its long run only, where Meteor's count in the skip side's chance and
   strength there too (the queue's gap 39 card, with the board the Small leaves). The rent a
   skip saves on a rental board now counts in the strength too, through the skip side's money
   there (its finds: `shop_third_rental_into_debt`'s skip side 1.17 of playing's, not
   modelled; `shop_money_tree_rich` 1.10, skip): the queue's (c), on the owner's word about
   rent.
   Left: a tag not valued (a skip that wins without it
   would win with it, every tag but the Boss Tag only adding, tag.lua `Tag:apply_to_run`: tried
   2026-12-02 and not kept, in the same patch, it turned 4 of 57 fixtures' no verdicts to skip, all on Gold Stake
   rental boards, where skipping saves a round's rent and the Small pays nothing from Red Stake
   (the owner's "running into losing", above), and the bot follows a skip), the Big Blind's multiplier sized on the boss
   (`Ahead`'s find, a heuristic: where the boss is hard for its own rule the Big gets far more
   than one shop gives it, as A7LD1T91 Ante 3 Small, The Club as it is 0: each side's chance
   through the ante 0.90 / 0.95 against 0.66 / 0.70 at the base, play still ahead, 0.055 against
   0.049, on the next ante; on an earlier build the same multiplier read skip, where the owner
   played), the play side's Big Blind from your board as it is (above) (parked: "What's left of
   gap 39"); and whether skipping wins or costs runs: measured
   2026-12-09 at 56b00e3 against the same commit playing every blind, no difference 25 seeds can
   tell (the benchmark paragraph). The bot follows these verdicts (`tools/botrun.py`), so
   its runs show them, as the live page does.
40. **Money held is worth less to the advice than to the owner (closed 2026-11-22 for joker buys
   below the interest line: it isn't).** Found 2026-10-30 (the bot bench paragraph; queue card
   "Money held on boards without rentals"): the bot's rental-free boards held less than the
   owner's at the first shop of a round ($10/$13/$19 at Antes 2-4 against $17/$25/$27, the bot at
   2bd251f), and on the owner's first shops the advisor of 6dd28fa took something where the owner
   kept the money. Measured again at 5d69060 (100 simulations, seed 42) on the owner's 304 first
   shops of a round at Antes 2-4 (the 45 of the 52 saved runs that reach Ante 2; 178 rental-free).
   Under the bot's rule (`worth`: the top option, `beats_keep`), on the rental-free ones whose
   visit reaches the next blind select (4 more stop before it and tell nothing of the owner's
   choice), the advisor takes something about as often as the owner: 75 of 86 against 66 at Ante
   2, 47 of 55 against 53 at Ante 3, 27 of 33 against 30 at Ante 4. It takes something where the
   owner keeps the money on 15 at Ante 2 (7 jokers, 6 packs, 2 rerolls; 13 of the 15 below an
   interest step), 0 at Ante 3 and 3 at Ante 4 (packs), and keeps it where the owner spends on 6,
   6 and 6. Those 18 played on by the shop judge (`shop_playon`, to the next ante's boss, holding
   the interest line after as the owner does, "cap"): the 7 joker buys get through both bosses
   +0.181 more often on average, all ahead, 5 clearly (2 standard errors); the 9 packs +0.059, 4
   clearly ahead, none clearly behind; the 2 rerolls +0.015; with "spend" after, all 18 +0.046.
   The judge keeps a bought perishable joker for good: Abstract Joker and Joker (GA74B7U3,
   MXW8ATQD), bought after a round 3, are debuffed by the next ante's boss, and on this ante's boss
   alone they're still clearly ahead (+0.226 ± 0.040, +0.156 ± 0.023). It shares the engine, not
   the valuation, and sees nothing past the next ante's boss on either side (the joker's or the
   levels' later worth, what the money kept buys later, and its interest): the picks end $2.5
   poorer there on average, four of them $5-10. So a joker buy below the interest line on a
   rental-free board is right where the advice makes it and the owner saves, as far as the judge
   sees, as on 2026-10-24 (gap 17, "Earlier"); a pack or a reroll there is no worse. Left, past
   the judge's horizon (gap 17's judge that plays further, the queue card "What's left of gap 17:
   … past the next ante's boss"): the spends the long run alone carries at a sure win now
   (545MMUWQ a Buffoon Pack at $18, LVZ4W3KB a reroll at $19: the judge −0.001, −0.003), and
   fixture `shop_gluttonous_spent_below_interest` (Gluttonous Joker at $14, a rental held; the
   owner: "I'd rather save the economy"): the advice +0.042 over leaving (1.028 against 0.986),
   the judge a wash to the next ante's boss (−0.006 ± 0.004 holding the cap, +0.008 ± 0.015
   spending; it charged no rent then, on both sides: it does since 2026-11-28, not run on this fixture since), so its `pending_expect` waits on gap 17. Not
   measured: the bot's money by ante on today's code and where it goes (the queue card "The bot's
   money by ante on today's code: a ledger of what comes in and goes out"); one pointer, A7LD1T91
   at 3328b3a (rental-free): $10 → $0, $9 → $1, $9 → $1 at Antes 2-3 in shops where leaving got
   through this ante 0.77, 0.51 and 0.07, 6 of the 9 blinds played there, and next-round income
   $1-13 against the owner's $8-34 on the same seed. Not judged: the 18 shops where the owner
   spent and the advice kept the money.
