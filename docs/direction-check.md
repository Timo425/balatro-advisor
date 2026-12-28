# The direction check

The queue's cards put in order again: docs/queue.md is the queue, this is how its order is made.

It orders the cards, because the owner doesn't want to: "im also not too interested in micromanaging the
tasks order myself", "just order and dont randomly throw cards at the top", "i'd like to be less involved
in rating cards not more". It runs whenever five or more titles are under "Finished since the last
direction check" (the end of this file), **on the main PC only** (it has both timing budgets and the benchmark note in the vault). Everyone else goes on
taking cards in the current order.

Reserve it: `python3 tools/claim.py take --name direction-check -`; only the winner runs it. Fetch and
count again: under five left, release and stop. Write down the revision and the titles you check. It
takes under an hour: no code, and no new card except for an open gap that has none.

1. **Where things stand.** `tools/status.py`, `docs/owner-view.md`, and the bot's runs on recent code
   (where they end, what advice the bot couldn't carry out). A number measured on older code is named as
   that. Benchmark seeds the owner played that nobody has compared with the bot's yet (the fixtures
   repo's `owner-play/`): sort their notes and compare the two runs, as was done for BAVANG15.
2. **The bot's benchmark** (vault `Arvutimängud/Balatro/advisor-bot-benchmark.md`; its last row is in
   `tools/status.py`). Read the advice commits since its last batch (`git log --grep=Shop-check
   --grep=History-check <its commit>..`).
   - None moved a pick: no rerun.
   - Otherwise `tools/botcheck.py --reanalyse bench-gold-<its commit>`, alone on the main PC, stopped at
     50 minutes: about 7 of the 25 seeds, the ones that ended early.
   - Recommend a new batch (`tools/bench_split.py`) when a
     fifth or more of the seeds read changed (5 of 25; a heuristic), or, by judgement, when the commits
     moved picks those seeds don't reach (later antes, plays in a blind) on spots the bot meets.
   - `--reanalyse` replays old saved moments, so it can't see a bot change that alters what every run holds
     (as 1c91aa0 did). That calls for a new batch by judgement, read as a new baseline.
   - Play a batch on the owner's request and follow “What a full batch teaches” in [development.md](development.md).
   - No new batch: a row "no rerun" in the note, with the seeds read, how many changed and why.
   - Once the all-decks benchmark has its first batch (the queue's "Every deck" card), it is the one read here. A batch is only recommended;
     the owner says go. Recommend 45 new seeds (BAVALL46-90, and so on) instead of the same ones when the causes the last batch showed are fixed, or
     after a couple of rounds of fixes on the same seeds. The first batch on new seeds
     plays the same commit as the last one on the old. If it does clearly worse, the fixes were tuned to the old seeds or the new ones are harder: an old commit
     played on the new seeds tells which.
3. **The timing ceiling** (`tools/timing-states.txt`): each group's newest total on the main PC, from the
   commits since the last check (`git log -i --grep=timing`) that name its hostname; with none, one
   `tools/timing.py --new <main's release build>` (5 minutes). A total inside the ceiling counts at any
   load, as load only slows it; one over it at a load above 2 is timed again when the PC is quiet. Over
   the ceiling is the owner's call: raise it, or move a speedup card up (docs/design-history.md H89 and
   H97: what each budget costs and buys).
4. **Order the queue's cards above "Found along the way":** first what the goal needs most, which is where runs are
   lost (what the owner's seeds show the bot missing, how often the benchmark's runs meet it), then what
   makes later cards cheaper, last the owner's gap ratings, an old rough input. A prerequisite goes before
   what needs it.
   - Read each card parked since the revision the last check read (`git log -p docs/queue.md`). One whose `Worth:`
     beats a card above moves up, to the place its reason gives, never to the top for being new; the
     reason goes in the commit message. `not measured` is weighed by what step 1 shows of its gap, then
     by the gap's rating.
   - Read every `Standing:` card at every check, however long it has been parked: after a new batch add its count, and
     see whether what the card waits for has come. Then its next step becomes a card.
   - A placed card whose reason is gone goes down to the parked ones.
   - A gap `tools/status.py` lists with `NO CARD`, or that another card names only in passing, still open
     when read: write its card.
   - Each move is one exact cut and insert.
5. **Finish.** Fetch before pushing. Take out only the finished titles you checked. Rewrite the queue's
   "The last direction check" with the date, the revision you read, how many parked cards you read and which moved. Release the claim
   (`claim.py release direction-check`), also when you stop early. Tell the owner in at most five lines, in
   game terms, what comes next and why, and what moved.

## Finished since the last direction check

A chat adds its card's title here in the commit that finishes it.

- What's left of gap 21: the edition tags' joker as the shop makes it, one projection for a tag's jokers
- Gap 27's deck half: tarots that build toward a hand, valued by where the deck is heading
- The bot buys both jokers of a pair
- By Ante 8 against the final bosses: the long run sees the boss the board must beat to win
- The bot's money by ante on today's code: a ledger of what comes in and goes out
- A joker made or picked for free read at the price a shop asks for it: measured, nothing built
- What's left of gap 16: rent and debt in the long run's money model, and the money cards held
- The shop judge commits full-row Judgement/Wraith/Soul sales instead of peeking
- Fix-forward after 240471b: the shop judge's last illegal uses, and two comparisons that aren't choices (gap 32)
- Gros Michel's break in the long run, and the Cavendish it lets into the shops: measured, nothing built
- What's left of gap 10: Standard packs against the owner's, and one pack valuation
- What's left of gap 32: a card you hold told from holding it, in the shop and at a blind select
- Gap 39 (j): a skip with the ante nearly lost either way (it plays, keeping the shop)
- Gap 30: the dollar's weight in Best play, measured
- The Hook: one card order for every pair it could take
- The long run's money split decided once per growers, whatever the option's edition (determinism)
- What's left of gap 12: slots, vouchers to come, a tarot's targets in a bigger hand, Wasteful (measured, nothing built)
- What's left of gap 6: the last hand's reach estimates at one resolution
- The shop judge's new play checked with the game: the pack that "beat" the pair was buying the pair too
- The analysis panics on the save between selecting the boss and its first hand (with its parked double)
- What's left of gap 4: a held tarot kept for the best of several hands, and a use that doesn't turn on the seed: measured, the tip says a close call
- Does keeping a slot open repay the survival it costs? The eternal slot's charge over whole runs (gap 27)
- The history judge plays each pick's own consumable target
- Rich, a tie goes to leaving the shop: played both ways it costs about a point in all, so it stays (measured, nothing built)
- The bot leaves out the work it never acts on: the outlook, a blind select with nothing to decide, an open pack's background
- A blind's quick pass works out the odds of planets you don't hold
- Loyalty Card's turn in the rounds ahead: its ×4 counts where the blinds before leave it
- A huge hand answered in time: a simpler simulated player past about a dozen cards
- Gap 7's joker pool: a joker the shops may still show, read against your board on the same rounds
- What's left of gap 17: the shop judge plays an option with the rest of its shop, and past the next ante's boss
- Skip for money now, or live through this ante: is the $25 worth what the skip gives up? (gap 39 (k))
- The simulated player at The Mouth: 25 points under Best play on one hand
- The docs and this queue, much shorter, in ordinary words
- Boards that meet a boss that doesn't suit them: how could the advice handle it better? (measured, left as it is; The Serpent's draw is a card)
- Skipping blind after blind: does the advice count what the missed shops cost the build? (measured, nothing built)
- Before the next LLM batch: the next ante's chance on the board as it is reads like a forecast
- Skip both blinds to keep the Juggle Tags for the boss: the advice only counts them on the next blind (gap 39)
- The bot's saves: bosses it has already met stay in the pool the next ante's boss is drawn from
- The Serpent draws 3 cards after every play or discard: the advice plays it as if the hand refilled (gap 15)
- The huge hands timed at the page's 30 s on a main PC
- Fix-forward after 412d099: on a full row, a skip tag's joker counts the joker you'd keep (gap 21)
- The bot's patched `buy` on the main PC: a Negative joker into full slots
- Fix-forward after 4e40d92: a skip-or-play lead on exactly three wins reads as sure, and an LLM player is told a Boss Tag can't save the ante (gap 39)
- Early edition tags: when the advice says close, does playing cost the run? (analysis, gaps 21 and 39)
- Leaving a risky shop with cash: would one more reroll help? (analysis, gaps 7 and 17)
- The next ante's boss is beaten far more often than shown: do the shops ahead find more than the advice expects? (analysis, gaps 17 and 39)
