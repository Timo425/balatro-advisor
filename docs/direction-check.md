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
     50 minutes: about 7 of the seeds, the ones that ended early.
   - Recommend a new batch (`tools/bench_split.py`) when a
     fifth or more of the seeds read changed (a heuristic), or, by judgement, when the commits
     moved picks those seeds don't reach (later antes, plays in a blind) on spots the bot meets.
   - `--reanalyse` replays old saved moments, so it can't see a bot change that alters what every run holds
     (as 1c91aa0 did). That calls for a new batch by judgement, read as a new baseline.
   - Play a batch on the owner's request and follow “What a full batch teaches” in [development.md](development.md).
   - No new batch: a row "no rerun" in the note, with the seeds read, how many changed and why.
   - The all-decks benchmark (first batch: `6ebb82f`, 2027-01-01) is the one read here. A batch is only recommended;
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
   - A placed card whose reason is gone goes down to the parked ones. One that moves up gets its `Kind:` line and an `_In play:_` line
     in plain words if it has none: the owner's overview page shows both.
   - A gap `tools/status.py` lists with `NO CARD`, or that another card names only in passing, still open
     when read: write its card.
   - Each move is one exact cut and insert.
5. **Finish.** Fetch before pushing. Take out only the finished titles you checked. Rewrite the queue's
   "The last direction check" with the date, the revision you read, how many parked cards you read and which moved. Release the claim
   (`claim.py release direction-check`), also when you stop early. Tell the owner in at most five lines, in
   game terms, what comes next and why, and what moved.

## Finished since the last direction check

A chat adds its card's title here in the commit that finishes it.

- Green Deck's no-interest rule read in the Lua
- The outside reviews still owed: four worth doing, one a chat
- Every deck: the advice reads its rules, and the bot plays it
- Skip-or-play values the Coupon, Orbital and Top-up Tags, and the Meteor Tag's planet odds (gap 21)
- The shop check misses a moved choice behind an option the run can't pay for (gap 17)
- Simulated rounds faster with the same answers: the December profile's plan
- Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags (gap 21)
