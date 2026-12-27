# balatro-advisor work queue

What to work on, in order of priority. Cards have no numbers and name each other by title. Why it works
this way: docs/decisions.md D21 and D23; older direction checks: [queue-history.md](queue-history.md).
Terms like "the money's walk": docs/design.md, "Words used here".

**The longer text.** On 2026-12-25 the cards were cut to about half. Before starting one, read its older
text for the examples and code places left out: `git show 2c16560:docs/queue.md`, by its title.
`patches/…` and `reviews/…` in a card are in the fixtures repo (`tests/fixtures/private/`).

### Taking a card

1. **Read the queue as on origin/main** (`git fetch origin main && git show origin/main:docs/queue.md`;
   your checkout can be behind) and the claims (`python3 tools/claim.py list`).
2. **Take the first card that is free:** above "Found along the way", nobody has claimed it, the card
   its `After:` line names is gone from here, its `Where:` fits your machine, and no claim touches the
   same functions, `docs/design.md` sections or fixtures. A parked card (below "Found along the way")
   only when nothing above is free, and not one that says it waits for the owner's word, nor a `Standing:` one.
   - `Where: any` runs anywhere, a cloud session too (it has the game's source, the parity tier and
     native bot runs). `Where: local` needs one of the owner's PCs, the reason in brackets: the live
     page, the owner's own game, profile, vault, global rules or sign-ins, timing on a quiet PC.
     Needing the game is no reason for `local`. A card without the line: judge by its text, and add the
     line when you next commit to this file anyway.
   - A cloud session takes only `any` cards. A chat on the owner's PCs takes the first free `local` card
     it can run, and an `any` card only when there is none: nothing else does the local ones.
   - `Who:` is optional, for a trial the owner wants. Without it any model can take the card.
     On “pick next”, skip a card assigned to another model. If the next eligible card says
     `Who: … preferred` and your model or effort differs, say why, name the next alternative
     and ask once whether to take this one or pass it over. Check before claiming. An explicit
     override from the owner settles it. Never switch models or start another chat on your own.
   - *"Not beside X"* in a card: the two change the same code. Skip it while X is claimed.
3. **Claim it before starting:** `python3 tools/claim.py take "<its title>" <file|->` (`--help` has the
   text to write). If another chat was first, read queue and claims again and pick again. It pushes
   the claim; look at the list once more after: if two new claims overlap, the later one releases and picks again.
4. **Keep the claim true.** The card stays here while claimed. Before a proof's heavy runs and before
   committing, run `claim.py list`, read the relays (messages from other chats) for your machine and `git
   fetch`. If you now touch another claim's code, design section or fixtures, widen yours (`take ... --replace`) and send that chat a relay saying what you
   touch. If main moved under files you change or call, rebase and rerun the checks whose inputs moved,
   or the proof is of a base that's gone. The claim names the fixtures it will change.
   - Pausing on purpose: `claim.py update <slug> "paused: <reason>"`, and update it again when you go on.
     Others skip a paused claim without asking.
   - A claim marked stale (a day without a change): ask the owner whether that chat still runs. Never
     take one over silently.
   - A claim whose card is gone from here is finished: its chat releases it.
5. Heavy jobs run one at a time per machine, across all its chats (CLAUDE.md, "Heavy jobs").

### Finishing or stopping

- **Finished:** in the commit that lands the work or the one right after, cut the card, add its
  follow-ups (below) and add its title to the finished list at the end of [direction-check.md](direction-check.md);
  then `claim.py release`. That commit's message has a line `Check-time: <hours> h, claim <slug>`: the hours
  of heavy checks, both sides, on every machine, thrown-away runs included (`tools/checks.py --total
  --since "<when you claimed>"` on each; `0 h` for none). `tools/status.py` shows it beside the card's
  wall time, which also counts sleep and waiting: so a workflow that makes cards slower shows.
  The same message says what became of each point the card raised (examples, questions, leads), a few words each: done,
  answered, left and where it's written, or out of scope or not worth measuring, which are fine answers. Give the
  reviewer that list with the card, to find what's missing from it.
- **Stopping without committing:** amend the card with what you learned, then release.
- **The card needs something that isn't there yet:** tell the owner in one line, put the missing piece
  as a card above this one, give this one an `After:` line and what you learned, commit only what is
  proven (its gap names the rest), release and move on. Don't go on testing with a check that can't see
  what the change moves.
- A step you split off and go on doing yourself goes into your claim, not here: a card no claim names is
  free to any eligible chat.

### Writing a card

A card is what the next chat needs to do the work: `Where:`, any `After:`, `_In play:_` (what the player would
notice), `Worth:`, what's wrong, what to change, whether that is the advice, the bot or both, the test level
(CLAUDE.md, "Test a card by what it changes") and when it's done.

- The evidence is a link to the report or H number. Who found or moved it, when and why goes in the
  commit message. A change rewrites the sentence it changes. The owner's own words on it stay, quoted.
- `Worth:` says how often its situation comes up in the saved games it is about (states, of how many of
  their kind) and how far it can move the pick, the chance or a run's money; `not measured` when it isn't.
- It must run to its end without the owner's approval in the middle: the review at the end checks it.
  Ask mid-card only about scope, a heavy dependency or what the advice should value in play.

**Where it goes.** The file's order is the priority, and a chat doesn't set it by where it inserts.

- A card the owner asks for goes where they say; if they didn't, ask in one line (top, or below which card).
- A follow-up you found goes under "Found along the way" (not into a Desktop task card), never on top or next to the card that found it. It moves up
  only at a direction check, on the owner's word, or when a card above can't be done without it: that
  card gets an `After:` line and this one goes right above it.
- **Which follow-up gets a card,** a review's findings included: one that can change a pick, a shown chance, a
  check's verdict or a bot run in spots the saved games hold, one that is rare but costs a lot when it comes up, or
  one every later card pays for in time. Make as many cards as there are separate pieces of work, each with what is
  best fixed together. The rest gets none: a wrong sentence is corrected on the spot, a small thing the next chat in
  that code would want becomes a line on the card that changes it (or on `What's left of gap N`), and what's left
  stays in the report.
- What is left of a gap once its main card is done is one parked card, `What's left of gap N`, amended as
  more turns up, not a row of cards.
- The final report says in one line how many cards you parked and what the biggest is worth. The next
  direction check places them; the owner isn't asked card by card.

**Every edit of this file is a small commit of its own** (`docs: queue, ...`), or part of the commit that
finishes a card, made right before pushing and holding only your edit (`git diff docs/queue.md` first:
another chat's uncommitted edit waits for that chat).

### The direction check

It orders the cards, because the owner doesn't want to. It runs, on the main PC only, whenever five
or more cards have finished since the last one: [direction-check.md](direction-check.md).
Everyone else goes on taking cards in the current order.

### The last direction check

2026-12-24, main PC, read at 602081d ([in full](queue-history.md#the-direction-check-of-2026-12-24)).
What still holds:

- The skip cards (down to Anaglyph Deck's tags) change the same code and run one after another; so do the
  shop judge cards (`shop_playon.rs`). Others may share a file, not a function: read the claims' `changes:`.
- Advice changes land on each other often: rebase before the final checks and run the before side on that
  base. A card that measures first doesn't need this until it finds something.
- **The bot's benchmark:** a new batch plays at e5a7232 since 2026-12-26, on Colab alone, with the patched `buy`. Read it as a new
  baseline: it also has the bot's card-order fix (89a30d6), and 3 of 412d099's lost runs died on a hand played in the wrong order.
- **Old batches can read wrong:** botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl`
  point at folders gone or reused.
- **Not the bot's benchmark:** the LLM runs, 01b59e6's BAVANG23 runs with copy jokers added, a8cc104's and
  57dea21's from saved states.

## Queue

## Simulated rounds faster with the same answers: the December profile's plan

Where: any (the timing set; the last timing on timo-PC)

It changes `engine/score.rs` and `sim.rs` all through: start it when no claim touches them.

_In play: every answer sooner, on the page and in the bot, none of them different._

Who: Opus 5.6, from Neon's plan (the owner, 2026-12-24: "see how it does"). If it gains little, Neon may get a bolder try later, so the commits say what each stage gained against the plan's estimate, and an owed outside review is left though no advice changes: it scores this beside Neon's speed work.

Worth: 98.7-99.8% of an analysis' CPU is simulated rounds, so a cut there shortens every hand, shop and batch about as much. The profile (738e4ef) estimates 2.8-4.5x on the timing states and 4-8x on a slow face-down hand; nothing built. The earlier Neon card measured 2.35x on shops, 1.93x on hands.

The plan: `~/.local/share/balatro-advisor/experiments/rollout-floor/738e4ef/report.md` section 6 (timo-PC; elsewhere profile anew). Each stage its own commit:
- (A) Work repeated for nothing: a board cloned for every discarded card, The Hook's pairs, `leaf_choice`'s cache key.
- (B) A `Board` that is cheap to clone, and no small allocations inside a decision (4.25 billion on the face-down hand).
- (C) Fewer scorings where a joker reads the held cards (Blackboard, Raised Fist, Shoot the Moon); kicker rules beyond the one there is.

The copy-joker card landed part of A and C (docs/design-history.md H94). Left there, none measured: a copy joker's target skipped where it can't change the hand (the catch: its move also shifts the other jokers' places and its own edition); its best target remembered per hand type and cards held; the order search trying a copy in every slot though each hand moves it anyway, and its tie-break scoring one order at a time.

From that card's outside review (2026-12-26, no wrong answer found): `a_leaf_sale_is_the_same_with_its_deals_remembered` still passes with the round's cards, the hand size or the goals left out of `leaf_deals`' key. Vary all three in it before touching that key or `leaf_choice`'s.

Timing Blueprint boards: `reviews/copy-board-speed-2026-12-23/four.py`, four builds at once with a second copy of the base as control (equal runs one after the other differ by 10-20% on the cloud VM), a 10-joker row among the boards.

1. Read the report, the `optimize-performance` skill and docs/workflow.md. Profile again on today's main: which parts have landed or moved.
2. One stage at a time, the largest measured share first, in the one engine (no second fast path). After each: the snapshot with zero difference (a budget one too), the parity tier where `engine/` changed, `tests/player.rs` where `sim.rs` did, old against new on tools/timing-states.txt and 7JR7ZTZ6 a7-r22 (no copy joker in either: a stage that touches the copy moves also on the Blueprint boards above).
3. A stage that gains under about 10% is left out, and said so. Stages left when a chat ends stay here.

Done = each stage landed or left out with its number, and README's speed line updated.

## An LLM choosing over the advice, as a way to play this repo supports: the comparisons, the 25 seeds, the README

Where: local (bot runs on the benchmark seeds, natively; the agent runs through the owner's Mistral Vibe sign-in)

_The owner asked for it ("for me its exciting high prio stuff"; "get the llm + advisor more forefront in readme as an option this repo supports"). On the batches: "i merely want to establish a baseline at this point that can be built on later, not some super strict bot vs llm thing": each model's batch plays the newest advice, none is replayed to match another, and step 1 doesn't hold a batch up._

What there is: `tools/botrun.py --strategy agent` with `tools/agent_play.py`: a model decides the blinds, shops and packs, one session a run, and the advice plays every hand.
- `--agent-view advisor` (default) shows it the advice's options and numbers and lets it run `whatif`; `game` only what the game shows. `--resume` goes on with a crashed run.
- It runs through Mistral Vibe, Claude Code, Antigravity or Codex (`--agent-cli`), in a cloud session (Claude Code) and on Colab (`tools/colab_run.py`; `--models`, `--probe`). The Vibe runner (`vibe_run.py`, `BAV_VIBE_RUN`) and the list of paths hidden from the agent live in the owner's vault, so Vibe runs only on the main PC.
- Runs: `bot/shops/` with `strategy: agent`, each decision in `bot/agent/<run>.jsonl`; every run so far in the vault's `Arvutimängud/Balatro/advisor-bot-benchmark.md`.

Where it stands:
- *5 Nano at high, 25 seeds, cd39904:* 2 won, mean ante 5.36, beside the bot's 4 and 5.76: no difference 25 seeds can tell. It skipped 41 of 122 blinds the advice called "close" or "not modelled", which the bot plays: a lead for step 1. No more of Nano.
- *Sonnet 5.5 at high, 25 seeds, 27ad520:* 4 won, mean ante 5.80; in the vault note.
- *Opus 5.6 at high, 7f1ada3, playing since 2026-12-27* on Colab alone (`--colab-only`), from a chat on the secondary account; its first seed, BAVANG09, ended at Ante 5.
- *For a local chat to copy into the vault's LLM table:* BAVANG02, Haiku 5.5 at high, the advice's view, cloud session, lost at Ante 3 (The Needle), never ran `whatif`; its numbers: the fixtures' `bot-cloud/agent-haiku-high-cloud-17d6d15/runs.jsonl`.

Worth: a lead and no more, two runs on one seed. BAVANG02, 5 Flash at high: with the advice's numbers Ante 6 (70 minutes, about EUR 0.65), in the game view Ante 3; the bot alone Ante 2-3 in all ten runs. A 25-seed batch at 5 Flash: about 25 hours of the main PC and EUR 16.

1. **The comparisons**, one run each a seed, on BAVANG02 and 3-4 more seeds where the bot dies early, with `-v`: the advice's view against the game view; a session that starts afresh each ante with a summary (a flag, default off) against one per run. Pick by allowance, time and whether the play reads sound, not by one seed's ante. (The model playing the hands too is the owner's balatro-agent repo's.)
2. **Freeze the agent's guide** (`agent_play.py` `GUIDE`, `GUIDE_GAME`) and the setup before a batch: one tuned on the 25 seeds' own runs reads better than it is. Step 1's seeds stay in the batch, their step 1 runs apart. Saved runs, the owner's history, the fixtures and this repo are hidden on every machine (`HIDE`, `tests/test_agent_hide.py`); the main PC's mirror only since 2026-12-21, so an earlier run there could have read it.
3. **The batch playing now** (`tools/bench_split.py`; who reads what it teaches: docs/development.md, "What a full batch teaches") is Opus 5.6 at high, its row in the vault note saying that its text differs from Nano's and Sonnet's (d420633, 979899c: the next ante's boss without a win chance; the options' and skip-or-play's percentages named win chances, with what they count said in the guide): the owner says go before each, as it holds the main PC's heavy-job slot for about a day and uses the month's allowance; a new model only after a one-seed try in the vault note. On Colab the same command skips played seeds and resumes a cut batch on new machines (one left alone lived 117 minutes, longer untried). At most two machines, the high-RAM CPU one for an unattended batch (`--machine cpu`, the owner's word; 25 seeds about 10 units and 16-20 hours on two).
4. **A way to play anyone can set up:** the Vibe runner in `tools/` with its sandbox (read-only, the agent's own copy of the state, no MCP servers, earlier data hidden), no vault path left in the code, the model and thinking settings, and in docs/development.md the setup: Mistral Vibe signed in on the person's own account (its own CLI, never its key handed to other software), the game native or with a window, one command. Other agents only if the owner asks.
5. **The README:** the results are done (`tools/bench_image.py` adds a batch). Left, with step 4: the one command that plays this way and what it needs.

## Early edition tags: when the advice says close, does playing cost the run? (analysis, gaps 21 and 39)

Where: any (saved Gold runs, native game for paired play)

Who: Astra 6.3 high preferred. The owner wants to try it on an analysis where several changes could explain the result.

_In play: the bot plays on a close call. How often was the free joker worth missing the shop for?_

Worth: 18 edition-tag choices match between the bot's 412d099 and e5a7232 batches (60 offers each). Eight went from skip to close (BAVANG03, 04, 05, 06, 19, 22, 24, 25), six still leaning skip by value. Five runs ended earlier, two later, one level. Both runs in all eight pairs beat the next ante's boss. What the choice cost remains open.

1. Reproduce the 18 from `tools/bench_data.py` (`machine_records`, `select_series` on each `bench-gold-<commit>`, including 412d099's completed BAVANG22 replay). Match seed, ante, blind and tag, then equal `*-blind.gamestate.json` apart from IDs. Keep BAVANG18's play → skip and the unchanged calls as controls. On one build vary the advisor seed. Separate the tie margin and noise from changes in By Ante 8 and next-boss strength. Check gap 39 (a2) and gap 27's pool stickers ([H99](design-history.md#h99)).
2. Pilot gap 39 (l) on early close calls. Choose cases before seeing the new outcomes, including independent saves. Force just play or skip from the same save, then use the same build and policy. Include the played blind's money and shop, packs, tag delivery, copies and stickers. Check both actions happened. Measure survival through the next ante's boss, money and board strength at the shop after it, and follow a preselected subset further if both sides usually survive. Count losses too.
3. Level 3, analysis only. Report paired differences and uncertainty by game seed. Done when gap 39 records which calls hold up, what the play-through can settle and what it can't. If a credible pair needs missing machinery, name it and stop there ([H125](design-history.md#h125)). No change to advice or bot policy.

## Leaving a risky shop with cash: would one more reroll help? (analysis, gaps 7 and 17)

Where: any (saved shops and the shop judge, not beside a claim on `shop_playon.rs`)

Who: Astra 6.3 high preferred. The owner tries it on analysis.

_In play: when the board may lose this ante, would spending now save it, and what would that cost next ante?_

Worth: on e5a7232, 16 of 239 shop screens with leaving first had at least $25 and under 40% through **this** ante (8 seeds), against 7 of 222 on 412d099. Eleven of the 16 came in antes the earlier run never reached. A reroll tied leaving in 15, with a higher raw rank in 14. [H116](design-history.md#h116) found about a point through both bosses overall. The effect on boards in danger is unknown.

1. In both `bench-gold-<commit>` batches use the completed runs and `*-shop.advice.json` (first option `leave`, its `survive`, the shop's `dollars`). Check the ranking again on one build. Keep BAVANG20 Ante 6 as a control where the reroll trailed leaving, and compare with safer shops where they tied. The cutoffs select cases only.
2. Level 1, paired shop judge as in `reviews/rich-tie-2026-12-25/`. Compare leaving with one paid reroll and buying what helps, then the same policy on both sides. Check “The shop judge's player buys nothing where no joker wins a round” ([H121](design-history.md#h121)) on these boards. If that limits the comparison, report which cases it affects. Separate near-zero chances and jokers that score by money (BAVANG15, Bootstraps).
3. Done when gap 17 records survival through this boss and through both (at Ante 8, the finish), uncertainty by seed, and what the judge leaves out. Say if it can't tell. No change to the judge, advice or bot policy.

## The next ante's boss is beaten far more often than shown: do the shops ahead find more than the advice expects? (analysis, gaps 17 and 39)

Where: any (saved runs; no game needed)

Who: Astra 6.3 high preferred. The owner tries it on analysis.

_In play: before a shop or a skip the page shows the next boss as a long shot, and most runs beat it. That chance is in the value of every shop option and of both sides of skip-or-play._

Worth: at the Small Blind, on bot and LLM runs of the 25 seeds, the next ante's boss was shown at 0.61 and beaten 0.80 of the time by the runs that got there (439 blinds, 56b00e3 to 27ad520); where the chance through both bosses read 0.1 to 0.5, 0.29 shown and 0.64 got through (102). How many picks it would move isn't measured. It may be few where every option reads low alike: this ante's risky blinds raised by 5 and 10 points moved 6 and 9 of 95 shops' top picks and no skip verdict ("What's left of gap 6"), and both sides of skip-or-play read low by about as much here ([H125](design-history.md#h125)).

What's known: a Small Blind's shop left the chance through both bosses 0.076 above what the blind select had said, all of it in visits that brought a new joker (+0.135; the others 0.00), a third of it in visits that began with a Buffoon Pack, which the money's walk doesn't sell. Other packs, planets and tarots added almost nothing. Whether the shops explain the whole gap isn't tested: after the Big's reading the runs still beat the number by 0.09.

Those runs also read the next ante's boss as one of all it could be, the ones already met included (`bosses_used`, read right since 2026-12-25). That explains no measurable part of the gap: with the met ones left out, the chance on 55 screens of the three Gold batches (few of them Small Blind selects) moves by −0.0007 ± 0.0014, and by −0.002 ± 0.004 on the 19 that read 0.1 or more (01f6fb4 against its parent, 1,000 simulations, each screen averaged over six seeds; fixtures repo, `reviews/01f6fb4-outside-review-evidence/`). The +0.007 this card named before was one run at the bot's 100 simulations, 33 rounds of that boss a board: over 15 seeds there it runs from −0.013 to +0.008.

1. Read a sample of those selects and shops again on today's main: the runs are older than H120, which changed how the shops' jokers read at the next boss. If the gap is gone there, close this and the fix card below.
2. On the same shops, what the walk expects of the shop's jokers against what the ones on offer read once simulated. Told apart: no Buffoon Packs in the walk, the pool's jokers read low, the walk buying less than the bot does (`BUY_BARS`, the rerolls), your own jokers not sold for a find.
3. What's left after the shops: jokers that grow, a boss played better than simulated (gap 6).
4. Done when gap 17 says how much of the gap each of these explains, with its uncertainty by seed, and what stays unexplained, and the fix card below names the part to change. "The cause is open" is a finished answer. No change to the advice.

In it from the old gap 39 (j): of 73 verdicts under 10% at 56b00e3, 1 to 7 expected through, 14 got through; and at the Small Blind this ante's chance is low too where a skip's packs lift it (`tag_meteor`).

## The next ante's boss is beaten far more often than shown: fix the part that carries most (gaps 17 and 39)

Where: any (saved runs, the shop check and judge)

After: The next ante's boss is beaten far more often than shown: do the shops ahead find more than the advice expects? (analysis, gaps 17 and 39)

_In play: before a shop or a skip, the next boss's chance reads about as often as it is beaten._

Worth: the analysis card's. If no part stands out there, cut this one.

Fix the part it names in the walk (one place, every reader of it), not by a factor on the chance. It moves every shop's leaving too: step 4 of docs/workflow.md with the shop check and judge. Done = on re-analysed saves the chance doesn't drift from the Small's select to the Big's (`drift2.py`, `split.py` in the fixtures repo's `reviews/skip-chains-2026-12-25/measure/`) and the next boss's reads near what the runs did (`levels.py`), or gap 17 says what the rest is.

## Skip-or-play values the Coupon, Orbital and Top-up Tags, and the Meteor Tag's planet odds (gap 21)

Where: any (the owner's saved blind selects)

Not beside the other skip cards.

Worth: on offer at 52 of the owner's 451 saved blind selects with a choice (Coupon 19, Top-up 17, Orbital 16), skipped at 8; in the 412d099 batch 29 of 277, 22 of them with a Double Tag held. All read "not modelled", and the bot plays. The Meteor odds reach every Meteor verdict; Telescope was owned in 5 of the owner's 92 shops where they bought a Celestial Pack (all Ante 5+). How far a verdict moves: not measured.

What to value, each on a measure the advice already has, each its own step (tag.lua `Tag:apply_to_run`):
- **Coupon:** the next shop's first cards (planets and tarots too) and packs free ('shop_final_pass'), through the money's walk (`money_value_with`). Copies act one a shop, so Doubles spread them over the shops that follow. Example: BAVANG22 in Sonnet's batch (27ad520), Ante 5 Small, $7: "not modelled", the advice plays; Sonnet skipped with two Doubles held, and the first cards and packs of the next three shops were free (`bot/shops/BAVANG22-7`, from `a5-r8-048-blind`). One of the packs gave Temperance (+$11). What that did for the run isn't measured: it ended at The Wall.
- **Orbital:** +3 levels at once ('immediate'), beside the Meteor Tag's planets (`value::add_levels`), on the hand the tag names: the game sets it per ante and blind and the save has it (`Tag:set_ability`, `G.GAME.orbital_choices[ante][blind]`). The owner won BAVANG15 on one tripled by two Double Tags.
- **Top-up:** up to 2 Common jokers into empty slots at once.
- **Meteor's odds** read the pool the game offers, 5 in 9 until a secret hand is played (`advise::main_planet_share`). Left: a planet you hold or that is for sale is out of the pool unless you own Showman (card.lua `Card:set_ability`, common_events.lua `get_current_pool`), and Telescope puts the main hand's planet first (card.lua, `v_telescope`), for the shop's Celestial Pack too (gap 10). So Meteor is undervalued, toward play.

The other five are the next card.

1. Read gaps 21 and 39 and the skip-or-play tag `match` in advise.rs. Coupon first (the owner's call, 2026-12-26), then the Meteor odds, Orbital, Top-up. Each gets a verdict: where its worth turns out small, a rough value labelled as one is enough.
2. Prove it by the workflow (level 1; `skip_verdict` fixtures from the owner's skips on Coupon and Orbital); record in gaps 21 and 39 and the register's tag row.

Done = the owner's Coupon, Orbital and Top-up selects get a verdict, and the Meteor Tag's planet odds are the game's.

## Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags (gap 21)

Where: any (tag.lua, the saved blind selects)

Not beside the other skip cards.

_In play: every tag gets an answer, skip, play or close; none reads "not modelled"._

Worth: in the 412d099 batch 55 of 277 choices got no verdict for one of these (Standard 14, D6 14, Double 13, Voucher 8, Boss 6), 39 with a Double held, and the bot plays there. The owner played all 91 of theirs, which says little about the tags: "i dont pay too much attention to tags historically when i play but thats on me, some of these could easily be much more helpful than i value them". So a skip against their play is no fault by itself. Diet Cola was on offer in 8 of their 53 runs. How far any verdict moves: not measured.

Every tag gets a verdict (the owner's call, 2026-12-26). Where its worth turns out small, a rough value labelled as one is enough: "play, this tag gives little" is an answer. Value each from what the advice has, the easiest first, each its own step:
- **Standard:** a free Mega Standard Pack, as a shop's is valued; copies open that many more.
- **D6:** what a shop's rerolls starting at $0 are worth, in the money's walk. Copies act one a shop.
- **Boss:** this ante's boss rolled again, on `Scores::with_reroll`, as a paid reroll is. Copies only roll it again.
- **Voucher:** one more voucher in the next shop, at its price: the mean over those that can come, with what a voucher the advice doesn't value counts as said.
- **Double:** one more Double to keep. `kept` prices d Doubles against none; this needs d + 1 against d. Diet Cola makes one when sold, shown as `Utility: ... value not simulated`: price it the same way.

Test level 1: every moved verdict explained. Done = the 55 choices and the owner's 91 get a verdict, Diet Cola a value, and gaps 21 and 39 and the register's tag row say what is rough.

## A pick from an open pack is valued with what the money and slots left buy in the shop behind it (gap 32)

Where: any (the owner's and the bot's saved packs)

_In play: the advice doesn't take Wraith, and with it all your money, when the shop behind the pack sells what wins the run._

Worth: rare, but it can cost a won run. In the three Gold batches (412d099, cd39904, 27ad520) Wraith was first on 5 of the 12 pack screens offering it, 1 of them with something on offer behind it that the money could pay for. The other way round, The Hermit or Temperance was on offer on 97 of 1,010 pack screens and first on 48, and what their money could buy behind the pack isn't in their value: not counted how often that would move the pick. Nor a pick that fills the slot a shop joker needs, nor the owner's packs.

What's wrong (gap 32 "Left" (a)): a pick and the shop behind the pack are valued each on its own. "Skip the pack" is your board with nothing bought, not the best you could still buy, so a pick has only that to beat.

The case: the bot's BAVANG03 at 412d099, Ante 8, $90, Violet Vessel at 0% (`bot-colab-split-412d099-b2/shops/BAVANG03`). In the shop (a8-r18-074) a Jumbo Spectral Pack was first and Director's Cut second. In the pack (a8-r18-075, $84) Wraith was first, and took the $84. At e5a7232 still so: Wraith 20% through the ante, skipping 15%, Director's Cut in the same list 77%. The bot couldn't have used it (next card); a player told the same could. The 77% reads somewhat high: most final bosses' rules aren't simulated.

Value a pick, and the skip, with the best single buy its money and slots leave; start with the picks that change the money or fill the last slot. The advice, and the bot: `analyze --bot` leaves out the shop behind an open pack (docs/design.md, what the bot never reads), so it needs back what this reads there. Level 1: every moved pick explained; the fixture is a8-r18-075.

Done = that pack's first pick leaves the money for Director's Cut, and gap 32's "Left" (a) says what is still valued apart.

## The bot and the LLM players reroll the boss where the advice says (gap 13)

Where: any (native bot runs)

_In play: nothing on the page; the bot uses the Director's Cut it bought._

Worth: in the three Gold batches 5 of 64 lost runs ended at Violet Vessel (six times the base score, the other final bosses twice). 3 of the 5 boards read 66-100% on average against the other four, too high as most of their rules aren't simulated; one of the 3 was offered Director's Cut (BAVANG03, the card above). 4 of 75 runs bought it, 3 of them LLM runs, and none could use it: Nano bought BAVANG03's to reroll The Tooth, and Retcon after it. Summed over the 45 deaths at a boss (the others' mean chance less the drawn boss's), a free reroll would have saved about 2.4 runs at Ante 8 and 2.0 before it, where the boards that died were mostly weak against the other bosses too (H124); counting only those holding $10 at the boss, 0.8 and 1.5. None of the 3 at Violet Vessel had both the voucher and the $10. Counts: the fixtures repo's `reviews/boss-reroll-2026-12-26/`.

`tools/botrun.py` and `tools/agent_play.py` have no boss reroll. First let the reroll back in for the bot: at a blind you can't skip, `analyze --bot` answers before it's worked out (`Options::bot`, H115). Then reroll where `blinds[].reroll.verdict` is "reroll" ("later" means wait for the boss's own blind select), and give an LLM player the choice with that verdict; log it, `not_followed` where it can't. The game's `G.FUNCS.reroll_boss`; balatro-agent's mod for how the bot calls a button (copy with attribution). Level 2: `tools/livecheck.py` on a saved boss select, then a bot run on Q815VJET (Violet Vessel at Ante 8).

Done = the bot rerolls the boss when the advice says to, and an LLM player can.

## Skip-or-play's kept Double Tags: the later tag valued at its ante, its chance from the advice's own verdicts (gap 21)

Where: any (the owner's saved blind selects)

Not beside the other skip cards.

_In play: holding Double Tags, whether to skip now or keep them for a better tag later._

Worth: the kept side is in every verdict where a Double is held with a valued tag on offer (161 of the owner's selects with a choice). Counting it moved 14 of 51 sampled verdicts, 3 against the owner's plays. How far this refinement moves them: not measured.

What's wrong (gap 21's "Left"): playing keeps the Doubles for the next tag skipped for, and that later tag is
- valued on the board as it is, as if taken now: a tag at Ante 8 lifts fewer antes;
- counted as often as the owner skips, 15% a blind (`TAG_SKIPS`), but 12 in 42 at Antes 7-8, and the bot 34%;
- in playing's By Ante 8 alone, where the skip side's copies of a money tag count in the strength at the next ante's boss too (almost nothing late, a third of the long run's move early);
- for a money tag, valued on the money after this round with nothing spent in the shops between: high where the money lands past the planet-level cap (A2LFYPWG Ante 3 went close → play on this). The base should come from the play side's own walk to that blind (`money_value_by_shop`).

Value the kept copies through a `LongRun` from the ante the later skip comes in, each later blind's chance of a skip from the advice's own skip-or-play there (or the owner's rate by ante), and count them where the skip side counts its copies: this ante's chance for the Big Blind's tag, and the next ante's chance and strength. Then rerun the 51 states (`patches/gap21-double-tag-sample-2026-12-05.txt`).

The bot on e5a7232 against 412d099: BAVANG06 already parted at Ante 2's Big Blind Foil Tag (`a2-r2-009-blind`, skip → close). Use the same Ante 4 save for both choices when testing the Doubles.

At Ante 4's Big Blind Polychrome Tag: BAVANG06 had spent its Doubles on the Small's Garbage Tag, read the Polychrome close and played (lost at Ante 5); on 412d099 it kept them, skipped with three copies and won. BAVANG08 had 2 copies against 3: close and played, against skip. One run each, so they show the verdict moving, not what the skip was worth.

Watch fixture `skip_or_play_double_tags_kept_economy_plays` (A7LD1T91 Ante 7, Economy x6; the owner kept the Doubles and won): close by about 2% (H122), and lowering the kept copies can turn it to skip.

Changes valuation (`kept`): step 4, `skip_verdict` fixtures; only a judge of skip verdicts would settle it (gap 39).

## Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

Where: any (tag.lua, the saved blind selects and shops)

Not beside the other skip cards.

_In play: what a tag you already hold gives counts in the choices after it._

The deck's one rule is a Double Tag at each boss beaten (back.lua `Back:trigger_effect`), so its gaps are all in the tags. Counted already: held Rare, Uncommon and edition Tags at a blind select, and a held Investment Tag.

Worth: (b): about 12 shops in 7 of the 412d099 batch's runs, 7 of the owner's in 5. How far any verdict moves: not measured.

- (b) Tags still waiting that nothing reads: a held Coupon, D6 or Voucher Tag at a blind select; in a shop an edition tag the first row didn't use up, which gives the next joker a reroll shows its edition, free ((f) of "What's left of a skip tag's jokers"). Coupon and D6 copies act one a shop.
- (e) The Doubles still to come: `kept` counts those you hold, not the one each later boss gives. It matters only where copies don't simply add up (Economy's doubling, the best of several packs, jokers past the free slots). Measure on 20 saved selects before building.
- (f) The long run plans no later skip (but `kept`), on a deck where the bot skipped 3.7 times a run (gap 39 (i) and (ii)). First find where it could turn a pick.

Test level 1: every moved verdict explained. Done = (b) counted, (e) and (f) measured, and gap 21 holds a short list "Anaglyph Deck: what is counted, what isn't".

## Every deck: the advice reads its rules, and the bot plays it

Where: local (short bot runs on each deck; step 1 is the Lua and the code, and runs anywhere)

After: Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

_Asked for by the owner 2026-12-23 ("i think we should have a card and modifications to play on any pack or whatever these are called"). A direction check may move it by its worth, but Anaglyph Deck's own gaps stay ahead of it ("if we dilute it to all kinds of decks [...] im much less likely to notice such gaps later")._

_In play: on any of the game's 15 decks the advice counts what that deck does, or says what it leaves out._

Worth: nothing on the runs saved so far, all on Anaglyph Deck. Which decks the advice reads right isn't known.

What there is: `tools/botrun.py --deck <NAME> --stake <NAME>` starts any deck; `--bench` is fixed to Anaglyph Deck at Gold Stake. What a deck changes at the start should come with the save: not checked. In the code already: Plasma Deck's balance and bigger blinds (`ante_scaling`), Green Deck's money (`no_interest`; its own card), Ghost Deck's Spectral cards in the shop (`spectral_rate`).

Some of the long run's yardsticks were made on Anaglyph Deck (effect on a pick not measured). Plasma first: jokers on offer are compared with a typical find of ×1.25 Mult (`value.rs` `stand_in`), but Plasma averages chips and Mult first, so there it is about ×1.04 at 200 chips × 20 Mult and ×1.44 at 100 × 400. Then Black and Painted Deck's slots against `ANTE8_SLOTS` (from boards of 5-6 slots).

1. A table in docs/design.md, a row per deck: what it does (game.lua `P_CENTERS` `b_*`, back.lua `Back:apply_to_run`, `Back:trigger_effect`, any other place that names a deck), whether and where the advice reads each rule, and which yardsticks don't fit it. Look past the start too: what the projected shops and later antes assume (no face cards, Checkered Deck's two suits, Erratic Deck's random ranks).
2. One native bot run per deck at Gold Stake, the same seed: it starts, ends without an error, and its plays score what the advice showed. About 15 runs of 15-20 minutes, in parts of 50 minutes, or on Colab.
3. Fix what steps 1 and 2 find, the largest first, by docs/workflow.md; what is left shows as `not modelled` in text and JSON.
4. `--bench --deck <NAME>`, labelled so its rows never mix with Anaglyph Deck's in `tools/status.py --bench`, and `tools/bench_image.py` naming the deck. Whole batches on another deck are the owner's call (about 5 hours and 13 Colab units each). Suggested, not decided: BAVANG01-25 stays the measure over time, and a second series plays the 15 decks on 2 new seeds each (named before the first run, never tuned on), each run lost by Ante 2 read for a misread rule, a risk it showed, or bad luck.

Not in this card: the Challenge Decks, and other stakes ("The bot at Red Deck White Stake, against balatro-engine-sim").

Done = the table, a clean run on each deck, each missing rule fixed or shown as `not modelled`, and README saying which decks were checked.

## What's left of gap 7

Where: any (the saved shops and packs)

_In play: which of two close options comes first, or whether to buy at all, sometimes hangs on the simulation's luck._

Worth: on 54 saved shops at seeds 42-44 the first take differs by seed in 7: buy or keep in 2, between two options worth taking in 4, a Spectral Pack against a sale in 1; on 5 of 36 of the owner's packs another card led than at 2,400 rounds, 0.5% of rank lost on average. The 3% margin alone held back an option ranked above leaving in 115 of 673 of the bot's shop visits, up to 5.3% of rank a run if every gap were real (an upper reading; `patches/gap10-standard-2026-12-24/margin_cost.py`). A run's money or chance: not measured.

What's wrong (docs/design.md gap 7, "Left"), each its own step:

(a) **Begin here, a lead to test: a tarot's or spectral's odds are read on 150 rounds** (`tarot_values`, `full` in `TarotBudget`). Sort the 5 moved picks first:
   - between a tarot and skipping or a money card: pair this ante's chance as `odds_at` does a screened tarot's, on its own 150 rounds against your board's same 150, on top of your board's 300 (`base_odds`). Almost free, but it can't settle two tarots; the 300-round run lost 0.4%;
   - between two tarots: more rounds for the close ones (a race) or for all (600: +14% on the one pack timed, over the 10% limit).
   Leave the next ante out (already paired). Judge every variant against one reference: many rounds, the same for every option and skipping, on a seed no variant used. Measure time and picks on packs, shops with a tarot or spectral (382 of the owner's 2,104) and held ones in a blind (288 of 2,423 hands). Script: `patches/deck-shaping-count-2026-12-21.py`. The screened ones, on 60 rounds (`screen_sims`), come after: against a deep reference an Arcana or Spectral Pack's rank is off by 15% at the 90th percentile, other options' by 9% (29 and 249 options of 35 shops, H97).
(b) **The joker pool:** at the bot's 100 simulations every board plays the next ante's boss on 33 rounds, and a chance under 3 wins in them (9%) reads as none; 60 there is untried (`spec_rounds`). A board that won every round of the screen (98% shops) gives a joker nothing to be read against.
(c) **The error is read short** of the spread by seed: about 1.5× for jokers and sales, 2-2.5× for packs, vouchers and planets, because it leaves out the long run's rounds, the pool's screen, and a pack's, reroll's, tarot's or voucher's own estimate. The long value has no error term, a pack's floor at skipping makes its luck one-sided, and a deck change of another length isn't paired with your deck (`sim::shuffle`): BAVANG10-9 a4-r11's Standard Pack stood −11.6% to +16.1% on six seeds, its error read at 3-7% down, 4-13% up.
(d) **The 3% margin's left-out worth:** a joker the long run lets go anyway, or a perished rental, differs from leaving by a round's rent and its sale, inside the margin, so keeping your money comes first shop after shop while the rental costs $3 a round. Closes only with gaps 33 and 36 (a).
(e) **Ranks near zero:** the money's step-shaped estimate still decides. Card Sharp's sale in BAVANG03's Ante 3 shop is a finding on 2 of 3 seeds (fixture `shop_card_sharp_sold_after_buying`, pending).
(f) **Smaller:** a chance of none or all of its rounds read as sure; no more rounds where options are close (rule 6); skip-or-play still in a 3% band; `compare::over`'s one-luck reading a switch, not a blend; packs at the blinds before the boss read from their mean chance; two rules for a money card (`money_only`).
(g) **A shop where a round is nearly lost** (gap 7, "A hopeless round's options told apart on the margin alone"). Low worth: where every rank is at the floor, the bot got through the ante 0 of 44 times.
   1. Option and leaving both at the floor every round this ante: the margin tells them apart on the long run and the read-off strength alone (1 of 34 trouble shops).
   2. A leader by value whose own error keeps it from being found better than leaving goes below it, while an option it beats goes above (1 of the owner's 5: 41EW553P's Ante 5 at $20). Placing leaving as a race does (D8) would mend it in every shop.
   3. The noise reads a chance at its floor three ways: use the slopes of the floored chance for all, with the uncut fall beside them (`cut_slope`, `Noise::add_cut`), as skip-or-play has since H129: without it an option exactly at its floor shows no luck shared with the others.
   4. The floor is put on the walk's result (`max(walk(p), floor)`), which erases a lift the shops ahead give; `walk(max(p, floor))` keeps it (a reroll's lead in 1 of 21 shops, leaving's in 2).
   5. The swap race counts this ante's blinds before its hardest round as one (`SwapRound::before`) where the ranking floors each: `now_floor.powi(lost)` matches it. And the race and `swap_measure` floor on the mean, the ranking by `max(p, floor)`.
   6. No test pins the per-round floor in the ranking: it needs the survival pulled out of `analyze_as_given`'s closure.

1. On the 54 shops (`tools/shops-gap7.txt`; `analyze --file <jkr> --seed <s> --json`) and (a)'s packs: which letter decides the most picks or buy-or-keep calls by seed. Take that one.
2. Diagnose what luck or left-out worth it is and where the code reads it. Fix that stage generally: luck gets an error of its own and the margin narrows only by what is then read; left-out worth stays in the margin until its gap closes.
3. Prove it at level 1 on the 54 shops (spread over error by kind, picks and buy-or-keep by seed), record in gap 7, commit as `noise:`, amend this card.

Fixtures also: shop_mail_in_sold_rich, shop_gluttonous_spent_below_interest.

Done = one letter closed and proven, the rest left here.

## Your board's baseline on a full row holds a typical find past the slots (`l0`)

Where: any (the code and the owner's saved games)

_In play: with every joker slot full, selling or letting a joker go is judged against a board with one joker too many._

Worth: it's on every row the long run sees full (the owner's history holds 1,785 full rows across shops, blind selects and packs). Whatever is read against `l0` there meets a board about ×1.25 too strong, so keeping your jokers looks better than it is, a Negative on offer worse. How far it moves a pick: not measured.

What's wrong: `LongRun::fill_split_with` adds a stand-in for a typical find (×1.25) whenever there is no option, without checking for a free slot, so on a full row `l0` (your board, the baseline every `ratio` without a sale divides by) holds one joker more than the slots. Readers: what letting a joker go loses by Ante 8 (`let_go_score / l0`), selling one, a pair with no sale (`pair_ratio`), a Negative on offer (`long_of(j, None) / l0`), the round-changing parts.

The money's walk past the cap avoids it by a second baseline (`LongRun::swap_ratios`): each of your jokers read as if just bought in its own place and kept to the end, where `l0` drops those the long run drops (how far apart: not measured). Once `l0` is right it can go: a joker's worth is then `l0` over your board without it (`sell_base`).

1. List each reader of `l0`: on a full row, does the board it's compared with hold the stand-in too?
2. For those where it doesn't: measure on the owner's full-row shops (`BAV_SHOP_STATES`) how far a pick or a By Ante 8 moves with the stand-in only where a slot is free, before building anything.
3. The other way round: a joker bought in place of one of yours is read over a typical find in that place (`sell_base`), leaving as ×1, so where the joker sold is worth more than a find by Ante 8 the swap reads high by the difference: a shop's swaps, and the finds of its Buffoon Packs and rerolls (`long_draw`, at least ×1). Judgement, Wraith, The Soul and a skip tag's joker are read over keeping yours (`LongRun::over_kept`, H128), so one Buffoon pack reads differently from a tag and from the shop. Measure on the same shops how far it moves a pick.
4. If it's worth it, fix it in `fill_split_with`, or give each reader the board it should be compared with; prove by docs/workflow.md (shop check on full rows).

Done = every reader compares like with like, or gap 17 records why it doesn't matter, with the measurement; `swap_ratios` retired (keeping `sold_base` for lasting jokers on perishable full rows).

## The money's walk on a board with rentals against a judge that spends for rent

Where: any (the shop judge on saved shops)

Not beside the other shop judge cards.

_In play: with a rental joker the advice expects too much from its money._

Worth: 12 of the 25 `money_finds` shops hold a rental. There the lift the advice expects from its money reads 0.063 high at the next ante's boss against the judge's "spend8" policy (mean absolute error 0.093) and 0.020 high against the best of its three policies shop by shop (0.067), against 0.006 and −0.017 on the 13 without. How far it moves a pick: not measured.

Both sides charge $3 a rental at each round's end before the interest. Much of the lean is the judge's policy, not the walk: spend8 and spend buy down to $2-3, and the rent then takes the interest. A lean against every policy stays on 8I93CDBG a3-r6 (the advice 0.245, the judge at best 0.093), CFWUUN7H a1-r2, BLZMQ7NJ a3-r7 and RB51DNGQ a3-r7.

1. Read gap 17's money_finds paragraph and the register row "The money's walk".
2. Give the judge a policy that plays as the walk chooses, its buy bar and reroll cap picked per shop on trials of their own (not the best of three on the same trials). Run money_finds (`BAV_FINDS_QUICK`) on all 25 shops with it, the 12 rental ones read apart (gap 39 needs the 25).
3. On the four shops above, follow a walk and a judge branch shop by shop (money after rent, what each buys and rerolls) and name where they part. Say what a fix can be worth before making one: a fix to the walk is an advice change, one to the judge a tool change.

Done = the walk on rental boards measured against a judge that spends for rent, and what's left fixed or recorded in gap 17 with its worth.

## The money's finds combined on the hands they act on (gap 17)

Where: any (saved shops; the patch is in the fixtures repo)

_In play: how much the shops ahead are expected to help, when the money buys more than one joker._

Worth: it reaches every shop with money to spend, but little room is known: the version tried moved the first option on 1 of the 25 `money_finds` shops, and on the 13 without a rental today's adding reads the next ante's boss only 0.006 high (mean absolute error 0.045, about the judge's own). Only picks can show a gain.

The walk (`money_value_with`, `Kept::Chances`) adds the gains of the jokers it finds. Combined as the game scores (Chips and +Mult adding within their term, the terms and ×Mult multiplying) it read that boss 0.072 high (docs/design.md gap 17, "Tried 2026-11-29"). Two possible causes, not told apart:
- each find's gain is measured alone on your typical hands, and jokers acting on different hands may not stack. On S1XKN84L a1-r1's empty board: Sly + Jolly, both on a Pair, ×4.13 against 4.35 multiplied; Sly + Crazy, a Pair and a Straight, ×2.83 against the better one alone's 2.67; but Jolly + Jolly ×3.97 against 4.8 added within Mult;
- jokers with no scoring step (retriggers, rule changes) were multiplied.

1. Port `patches/gap17-finds-by-parts-57af726.diff` (`score::joker_parts`, `sim::typical_hands_parts`, `Parts`, `Owned::combined`; the walk is in value.rs now; drop its `BAV_DIAG_PARTS` print); its two unit tests pass.
2. Tell the causes apart: on the 25 shops, for pairs the walk buys together, its units (each find's `Scores::ratio_for`, or the typical hands' mean score) against the pair simulated together, same hands against different ones; and the jokers with no step added rather than multiplied. Stop here if they can't be told apart.
3. Fix what that shows; measure leaving's `survive` and `survive_next` less the board's chances (`analyze --json`, about 50 minutes for the 25) against the judge's last numbers if its leaving hasn't changed, else `money_finds` in full; then the 144 shop picks and the judge on every moved one.

Done = the finds combined as the game combines them, measured and judged, or the numbers recorded in gap 17.

## What the live page can't say yet: whether the hand wins the blind, that keeping every joker was tried

Where: any (`tools/page_shot.py` on saved states: a headless Chrome)

_In play: the page says whether Best play's hand beats the blind or is still short, and that keeping every joker was tried at Verdant Leaf._

Worth: moves no pick. (a)(1) is on every hand played, and the owner asked for it ("that would help a lot here"). How often the owner is held up: not measured.

(a) What the core must say first: (1) whether Best play's hand wins the blind or is still short (the page isn't given the chips scored so far); (2) at Verdant Leaf, that keeping every joker was tried and lost (`play.rs` `leaf_sales`); (3) the Orbital Tag's hand, which the save has (`G.GAME.orbital_choices`) and the state doesn't read.
(b) What the options' order follows. The table's win chance is your board against the boss as each row leaves it; the ranking also counts what the shops ahead still buy (`survive`). On BAVANG15's Ante 2 shop a reroll shows 73%, below "next round" at 46%; by the ranking's own chance they are 62.4% and 62.6%. Both cold readers stumbled on it (`reviews/2026-12-24-live-page-says-less/`). To try: show the ranking's chance in that column. Not diagnosed: a Standard Pack at ×1.08 6th, under leaving, with every win chance at 100% (LK1JWUX3 a3-r5).
(c) "Left" leaves out what the joker sold to make room pays when a joker is bought (`money_after`; `committed_sale` counts only a tarot's). Whether the ranking misses it too: not looked at.
(d) How strong the board is for Ante 8's boss (the owner: "does the advisor show in some way how strong my joker board is for ante 8 boss?"). From Ante 5 the projection reads about a quarter of what boards reach (H100), so a number needs that put right and its spread said; not by one factor, since the weaker projections caught up more, and only runs that reached Ante 8 were counted.

Also open: the owner's look at one shop and one blind on the main PC after the texts were rewritten. Test level 1.

## One click on the live page: "this advice looks wrong" saves a fixture

Where: local (the live page)

_Raised by the owner 2026-10-25._

_In play: one click while playing keeps a questionable call, with your reason, for a later fix._

Worth: a convenience for the workflow's first step, not a better pick. Today a state is captured by hand, often later (`balatro-advisor overrides --run SEED`), and the owner's reason at the moment is lost.

A "this advice looks wrong" button beside Best play and the shop ranking, with an optional one-line note. It writes the state the page shows (`real` in crates/cli/src/ui.rs) as a fixture in `tests/fixtures/private/` (the page has to know the path: a flag to `ui`, or the folder it was started in; never the history folder), the note with the advice shown and the time in it, `expect` empty for the fixing chat to fill. The replay test must skip or list such a fixture, not fail. The page says where it saved it.

Done = that works, `cargo test` and clippy clean, the owner has tried it in a run, README's page section and docs/design.md (if the replay test's rule changed) updated, committed as `tools:`.

## Found along the way

_Parked follow-ups ("Where it goes" above): each waits here until a direction check moves it up by its worth, the owner's word, or an `After:` from a card above. Not a card. Below them, the "Later:" cards._

## Mr. Bones at Ante 8: the shop works out his save, then drops it

Where: any (the state has to be built: none is saved)

_In play: in an Ante 8 shop with Mr. Bones on the board or on offer, the options' chances leave out the lost round he saves, and there a save at the boss wins the run (state_events.lua `end_round`)._

Worth: not measured, and rare: of the saves here he is owned in 78 of the bot's and LLMs' (5 runs, 3 seeds), none at Ante 8, and in none of the owner's 6,533.

What's wrong, read in the code and not run: `save_lift` (advise.rs) works out the last ante's share on purpose, but the block that applies it skips every option without a next-ante chance (`let (Some(s), Some(n)) = (o.survive, o.survive_next) else { continue }`), which is every option at Ante 8. The share still reaches the tie's width (`saved`).

What to change (the advice): apply this ante's share where there is no next ante. A fixture like `shop_bones_save_counted` at Ante 8 with a boss the board often loses; docs/workflow.md step 4.

Done = that fixture's options count the save, or closed with why not.

## The Ox takes the money the shops ahead count on

Where: any (saved shops and blinds)

_In play: with $100 before The Ox the advice says "next round", you play your most played hand, and the $100 is gone._

Worth: of the saved runs that met The Ox holding over $10, the bot came out with $1-7 in 5 of 6 (3 seeds; $18 to $176 before), the owner with about what they had in 2 of 2. What the money would have bought: 3 rerolls a shop before it read +0.10 and +0.06 ± 0.04 over none in BAVANG24's two shops, −0.01 to +0.02 in BAVANG23's three.

What's wrong: a hand of your most played type sets your money to $0 (blind.lua `Blind:debuff_hand`; `engine/score.rs` plays it). The shop ranking's walk seems to carry the money past it, and whether Best play weighs the money against another hand isn't known; neither was read in code. The shop judge's money for the shops ahead doesn't lose by it (H116).

1. Read what the walk (`money_value_with`) and Best play (`value::Ahead`, the round's money) count of The Ox, and how the 5 runs lost the money: could the blind be won without the most played hand? BAVANG24 a7-r14, BAVANG23-8 a7-r16, BAVANG23-9 a7-r17, BAVANG19 a6-r11, BAVANG19-6 a6-r15 (`reviews/rich-tie-2026-12-25/ox.txt`).
2. Fix the side that is wrong: the hand played there, or the money the shop before it keeps. docs/workflow.md step 4.

Done = the money The Ox takes is counted where the shop and the hand are chosen, or closed with the numbers.

## Crimson Heart: the joker it has disabled stays disabled for the whole simulated round (gap 15)

Where: any

_In play: at Ante 8's Crimson Heart the page shows about 0% with a board that wins, and picks its plays from that._

Worth: 1 of the 5 last bosses, so about 1 in 5 of the runs that reach Ante 8. In the three Gold batches one seed met it, BAVANG06, 3 times: 79-100% before the blind, 0% at the first move, won each time (H124). Two older bot runs (A7LD1T91, BAVANG05) lost to it. Whether a play chosen on the wrong number loses such a blind: not measured.

What's wrong, a hypothesis: the game disables one joker at random and after each hand re-enables it and picks another (blind.lua `Blind:press_play`, `Blind:drawn_to_hand`). Nothing in the engine or `sim.rs` names `bl_final_heart`, so the joker the save shows disabled would stay so all round. Without Photograph or Hanging Chad BAVANG06's two saved boards read 0-5%, without another joker 11-100%; which was disabled there isn't saved, and Nano's board, also at 0%, ended with neither.

1. Show it: the owner's three hands there (A7LD1T91 a8-r22) have Swashbuckler, then Bull, then Business Card disabled; read each with the saved joker disabled, with another and with none. For a board that reads 0%, a native run on BAVANG06.
2. Then its rule in the simulated round, as docs/design.md gap 15 sets out for the press-play step: one joker disabled, another after each hand, the parity tier's known difference gone.

Test level: docs/workflow.md step 4, on the states that meet it.

Done = the rule simulated, or the cause found to be another and written in gap 15.

## A planet you hold ties with holding it

Where: any (saved shops)

_In play: you hold Mercury, using it is free and clearly better, and the page doesn't put using it first._

Worth: one case, BAVANG17-6 a7-r14: using it ranks 0.645 against 0.524 for holding (`beats_keep` false), the shop judge reads it +0.15 to +0.16 over leaving. Of 15 held planets on H116's screens 11 were found better used, 3 no better, this one tied. In the bot's stored advice since 981ebab (each run's own build), 30 of 82 held planets (42 situations, 11 runs) aren't told better used: 25 of them rank above holding (15 situations, 6 runs), 10 by over 5% (8 situations, 4 runs; the fixtures repo's `reviews/981ebab-outside-review-evidence/held-planets.txt`). The owner's: not counted.

What's wrong: a planet is told from holding by the rounds' noise (`error_down` 0.188 on a gap of 0.121 there; why so wide isn't known) and a tie goes to holding. A planet gains nothing by waiting (but with Observatory, or for what reads the consumables you hold), so by D8 its tie should go to the better estimate: a hypothesis, not shown.

1. Count the same on the owner's saved shops; find why the error is that wide here.
2. If it's more than this case: on a tie a held planet goes to the better estimate where nothing you hold reads it held. docs/workflow.md step 4.

Done = built, or closed with the count.

## What the bot's analyses still work out that no choice of its reads: the tarots' values first

Where: any (the bot's kept states)

Not beside a card that changes `tarot_values`.

_In play: nothing. The bot's runs take less time._

Worth: at most about a fifth of a batch's analysis time: the tarots' values were 20-24% of the time of shops, packs and blind selects you can skip. How much of that the bot reads: not measured.

What's wrong: `analyze --bot` (docs/design.md, "For the bot"; H115) leaves out whole panels, but `tarot_values` still values every tarot the shops can offer. Their By Ante 8 values feed what money buys (`Spending`) on every screen; whether the chance and reach of a tarot no option takes feed anything the bot reads wasn't traced. In a blind the bot reads a held tarot's `targets`. The jokers' shares in a blind's quick pass (`contrib`, 3%) are untraced too.

1. Trace what reads each part of a tarot's value (`tarot_values`, `Spending`, the options, `tarots[].targets`), and time the parts on the bot's kept shops, packs and skip-or-play selects.
2. Under `Options::bot` only, leave out the parts nothing the bot reads needs. `tests/bot_mode.rs` on every fixture and the kept moments: only those parts may differ.

Done = left out with the time saved measured, or closed with what reads them.

## Reroll Surplus owned: the shops ahead still priced at $5 a reroll

Where: any (saved shops)

_In play: with Reroll Surplus or Reroll Glut bought, the advice prices later shops' rerolls $2 or $4 too dear, so money kept for them is worth less than it should be._

Worth: 260 of the owner's 2,105 saved shop screens own one, on 5 of 53 runs; 36 of the bot's on 1 seed. How far a pick moves: not measured.

What's wrong: the vouchers lower `round_resets.reroll_cost` (card.lua `Card:apply_to_run`), but `save.rs` reads `base_reroll_cost`, which stays 5 (the owner's A7LD1T91 a8-r21: 5 there, 3 in `round_resets`). Reading the 5: the shops ahead (`value.rs` `money_value_walks`), the joker growth that counts rerolls (`RunEvent::Reroll`), the shop judge (`reroll_start`), and the shop you're in when a free reroll is left there. "As if bought" (`plan.rs` `apply_voucher`) does take $2 off.

Fix: read `round_resets.reroll_cost`, the old field where it's missing. Keep out a D6 Tag's free first reroll (`temp_reroll_cost`), which is that shop's alone. docs/workflow.md step 4 on the shops that own one (`tools/find_saves.py owned:v_reroll_surplus --screen shop`).

Done = the shops ahead cost what the game asks, and every moved pick is explained.

## Skip a blind only on a 3% chance through the ante, on the page as the bot does; and the bot tools' faults from f95494f (gap 39)

Where: any (`crates/core/src/advise.rs` `told` beside `skip_verdict`'s call, `SKIP_NOTE`; `tools/botrun.py` `on_more_rounds`, `by_own_line`; `tools/botcheck.py` `replay`, `reanalyse`)

Not beside the other skip cards.

_In play: with the ante nearly lost, the page says skip on a 1.5% chance of getting through it, where the bot plays the blind for its shop._

Worth: small. Of 43 of the bot's low-chance selects read on 300 rounds the page and the bot part on three (skipping gets through 1.5%, 1.7% and 2.4%, playing none). The faults in 2 to 4: one older run in 35 to 50, or not seen. Evidence: H129; the fixtures repo's `reviews/f95494f-outside-review-evidence/` (`synthesis.md`, `tools_check.py`).

1. The owner, 2026-12-27, asked 1% (the page) or 3% (the bot) as "no real chance", on our recommendation: 3%, "go both" (docs/owner-view.md). So a side's chance through this ante is told from none at three wins in its rounds and never under 3%, for the verdict and `lost`; what a side's value is read at least at (`now_floor`) stays three wins. Then the bot needs no line of its own: `by_own_line` and the refused skip go, the second reading stays. The page's and `SKIP_NOTE`'s words, design.md and H129 say so.
2. `reanalyse` counts a refused skip's note as a changed move and stops reading that seed: gone with 1. Check it with a test.
3. `replay` takes a kept answer on more than 100 rounds (`sims`) for a second reading, so a `--sims 300` run crashes at a Boss select. With 1 it needs no such case: a kept answer is replayed as it is, on its own rounds (`reanalyse`'s new answer has no `sims`: give it the run's).
4. `on_more_rounds` falls back on a `RuntimeError` only, so a save the game doesn't answer (`RpcError`) sends the whole select round again. Fall back there too.

Test level 1 (the snapshot; the three selects as cases, BAVANG12 a6-r12-072, BAVANG14-7 a6-r14-064, BAVANG14-11 a5-r12-049; unit tests for 3 and 4). Done = page and bot give one verdict on those three, play, and 2 to 4 tested.

## What's left of gap 39: one measure with the shop ranking, the Big Blind's multiplier, the board the Small leaves, an unvalued tag's skip, leaving shops in every walk

Where: any (the owner's saved blind selects and shops)

Not beside the other skip cards.

_In play: whether to skip a blind, where the two sides are close or the board is nearly lost._

Worth: every blind select skip-or-play shows (451 of the owner's with a choice, 230 with the Small on offer). No judge reads skip verdicts yet. A lead for one: on the owner's 78 selects with an edition tag the advice goes against their choice 27 times, 14 of them Polychrome Tags they played.

(a) Skip-or-play on the shop's measure:
   - (a1) *The error is short:* about two thirds of what a seed moves the lead by, so 17 of 75 sampled verdicts move between close and play by seed, none between play and skip. On the Big Blind as much as on the Small. Find the cause first: likely what the error leaves out, as `compare::over` itself reads the lead's spread right on made-up rounds of two bosses (1.01 of it at the median, a port without shop walks; the review of f95494f).
   - (a2) *A tag's pack or joker isn't counted at the next ante's boss,* where the same card in the shop is (`next_strength`). One function would serve both and the shop's four places. Tried, it turned sampled tags to skip where the owner played (against them 24 → 30 of 75; `patches/gap39a-tag-strength-2026-12-04.patch`): which is right needs a judge.
   - (a3) *The boss reroll* (`BossReroll`, gap 13 (a)) still multiplies the long run whole and closes within 3%: put it through `shop_measure`. Not counted.
   - (a4) *The play side's board at the next ante is your board as it is:* a played round's Blue Seal planets count in its long run only, where Meteor's count in the skip side's chance and strength too. Goes with (e). Not counted.
(b) *The Big Blind's multiplier is sized on the boss* (`Ahead`'s find, a heuristic), so where the boss is hard for its own rule the Big gets far more than one shop gives it: A7LD1T91 Ante 3 Small (The Club) 0.66 / 0.70 → 0.90 / 0.95 (play / skip). No sampled verdict turns against the owner on it.
(c) *A skip whose tag isn't valued could stand where it wins without the tag* (129 of the owner's 230 Small selects). Tried and not kept: it turned 4 of 57 fixtures to skip, all Gold Stake rental boards where skipping saves a round's rent and the Small pays nothing: the owner calls that "running into losing". So it waits for their word on rent as a reason to skip. Done where the Juggle Tags held for the boss decide it (H126).
(d) *Leaving the first shops after a blind as one more policy of every walk:* tried, not kept (`patches/gap39-walk-leave-ladder-2026-12-02.patch`): it moved 30 of 57 fixtures' numbers and broke `shop_hermit_held_while_poor`'s hold. Apply it with gap 16's hold-to shop chosen by the walk (its lean (b) broke the hold), then the shop check and judge.
(e) *The play side's Big Blind and boss are played from your board as it is:* what the Small's round leaves isn't carried (a joker that grows or fades, The Pillar's cards). Chaining the blind on offer too ([Small, Big, boss] on `Ahead`) would carry it. Not measured. The line that plays the Small and skips the Big carries it since H126, so at The Pillar playing every blind reads high beside it.
(f) *In the shop, both sides' walks should start in the shop you're in* (`money_walks`' debug_assert refuses a skipped blind with a shop here).
(g) *A test in code* of the play side's lift before the Big: only fixture `skip_or_play_big_blind_decides` guards it.
(h) *`before_boss` has two formulas,* under three wins of the boss alone and above; where the two sides fall either side of it on a board the Big grows, the growth counts on one side only. One formula: the Big's own chance always, times the growth factor only where the paired runs show it (`compare::better_by`).
(i) *A shop's walks play every blind ahead,* so a skip right after the shop isn't in its money. The owner (BAVANG15 a3-r5) skipped for a Handy Tag that paid $39: "why it didnt suggest grabber and all that if i could just go for a skip right after the shop and get all that money". Not counted.
(ii) *Throwback:* the long run projects no later skip (`event_cap`: none for `SkipBlind`), so its growth isn't seen ("should skip evaluation take into account throwback scaling in case i have it"). Not counted.
(j) *The next ante's chance reads low:* its own card, "The next ante's boss is beaten far more often than shown".
(l) *A judge of skip verdicts*, which (a2), (c), the kept Double Tags and H125's open question wait on: from the same blind select, both sides played on by one policy, the skip with its tag (a joker tag's joker in the next shop, copies by the Double Tags held), the play with its round's money and its shop, through the next ante's boss at least, its shops and packs bought alike, the same shops and rounds for both. The shop judge (`shop_playon.rs`) has the shops and the paired rounds; it lacks the tags, the blind before the first shop and packs in the shops ahead. The noise: runs not played both ways leave ±0.10 on the difference (508 blinds). The shop judge's own, for one pick against leaving, was up to 0.10 a shop at 12 trials (0.02 at the median), so about 0.01 over 30 selects before the selects' own spread; the lean looked for is at most a few points. Further than that boss it tells fewer choices apart (H121), so what a skip costs at Ante 8 stays out of its reach. Where to look first: in the three Gold batches' shops from Ante 3 the advice's first pick read ×1.31 over leaving with a free joker slot (49 shops, 13 seeds) and ×1.14 on a full row (126, 21 seeds), medians that read high as the best of several (`measure/out-shopworth2.txt`): a skipped shop likely costs more on a board that still needs jokers, and the charge of about 1% (H125) wasn't split that way.
(m) *At the Big Blind with Juggle Tags held,* the skip side's boss still counts the Big Blind's hands before it (`RoundStart::later`, read by Loyalty Card), and its chance is floored at your board's own, which held cards can break (Blackboard). Not counted. There the Big's own cards aren't charged at the boss either ((e)), so after a Small's "skip both" the Big can say play before The Pillar and the bot stops halfway: 1 of 8 built from saves (BAVANG01 Ante 3, $12: the Big read at 0.74 there, 0.47 from the Small; H126).
(n) *The bot reads a blind select on 100 rounds,* the page on 300. On six nearly lost ones 300 took 10-22% longer (H129), as most of the time is elsewhere, so every select on 300 may be cheap. Not timed on ordinary selects, nor how many verdicts it moves.

Start with (a1)-(a4) by their worth, then (b), (e), (f), (h), (d); (c) only on the owner's word. Test level 1: the snapshot; the owner's samples with their choices (`patches/gap39-owner-samples-2026-12-03.txt`); the shop check where a walk moves. Code: advise.rs `upcoming_spec`, `Ctx::with_ahead`, `hold_plan`, `shop_measure`, `rank_options`; value.rs `Ahead::with_lifts`, `walk_policies`, `money_value_by_shop`.

Done = (a1)-(a4) done or parked, the Big Blind's lift sized for the Big, the play side carries what the Small leaves, both sides' walks start in the shop you're in, and (d) is judged.

## What's left of gap 30: what $10 buys before this ante's boss, read high where you're poor

Where: any (the owner's saved hands and shops)

_In play: with little money and a blind still ahead, Best play's full answer can give up win chance now for a few dollars, counting on what they buy before the boss._

Worth: small in count. On the raised blind (I6XKKH65 a5-r11, $7) it decides 2 of 6 positions, up to 4.5 points for $4; none of the other 76 hands with a blind ahead, of which 19 could have (H107). The shop ranking uses the same reading.

(a) First: `value::Ahead::dollar` reads $10 there as +12% to +15% through the ante's blinds; the shop judge finds 0% to 4% at the boss from the shop after. Not traced; the setups differ (money held, shops before the boss, dollars taken away rather than added). Play leaving that shop on with $4 and $10 less, then with the walk's money and shops matched (`patches/gap30-dollar-weight-2026-12-24/`, `gap30_judge`), before changing anything.
(b) Neither pass counts what money does at the next ante's boss, where the judge found most of its worth. If (a) comes down, this may have to go in with it: the two errors cancel on the raised blind.
(c) The quick pass counts only the part by Ante 8. Don't give it the near part before (a): where compared, its pick was the likelier one.
(d) Moves beside the pick that were dropped early show their chance on fewer rounds, so a worse move can read 100% beside a 94% pick (GA74B7U3 a5-r12, quick pass): leave the number out, or play those moves on. The page's text only.

(a)-(c) change Best play's goals. Test level 1.

## What's left of gap 17: small misreads of what money buys, none of them sized

Where: any

Not beside a card that changes the money's walk (`Spending`, `LongRun::past_cap`).

_In play: which shop option comes first where the money left after it is what decides._

Worth: how far each moves a pick isn't measured, but where said. The shop judge stops at the next ante's boss, so it can't settle what shows later (H121). The missing letters are done. Each traced in full, with its states and the code to change: the longer text; read it before a letter, as these lines only name them. A "reach" is a chance to get past the next ante's boss; the "bar" the gain per dollar a find must add to be bought.

*What a walk's board or money leaves out*
- (a) Board changes it doesn't see: an Arcana or Spectral Pack bought unopened (about a fifth of the owner's 347 open ones held Judgement, The Soul, Wraith, Ankh or Hex); Ectoplasm's Negative slot; the joker Ankh or Hex keeps read without a Negative or Eternal beside it.
- (c) Round money (`LongRun::money_between`): the walk's finds pay nothing and cost no rent; a joker it sells stops paying each on its own threshold, so a copy counts twice; the joker a find replaces is picked by score alone. Rocket's rise is counted nowhere, To Do List's hand is held every round, Hieroglyph and Petroglyph aren't valued.
- (h) The game pays interest on money earned while a round is played; the advice doesn't (`cash_out`; state_events.lua `end_round`, `evaluate_round`): 28 of 349 of the owner's cash-outs, $30 in all. Also every walk pays a perishable's money and To the Moon's interest at its last round's end, where the game's debuff comes first.
- (g) To the Moon owned (no saved state): past the cap its interest counts, but the levels read the jokers' money without it, so $12 an ante can count both ways. `extra_money` is keyed by option label: two of one joker on offer add it twice.
- (ae) A sale or swap of Chaos the Clown keeps its free reroll, where the judge takes it away.
- (af) A bought joker and a find are read in two units (`Kept::Chances`, next-ante strength), so a weaker find can take the stronger bought one's place.
- (i) The option's own board still multiplies the finds' gains (`Kept::together`: a bought ×1.2 replaced by a find at ×1.5 reads 1.6), and a joker a later find replaces is charged in full.
- (ao) This ante's boss and the next ante's are walked apart, from the same money left and the same row (`survival_with`), and the two chances multiplied: the same dollars, and one joker's place, can go to one find at the first and another at the second. (The boss reroll's $10 is one such case: "This ante's reroll and the next ante's paid from one walk's money".) What it moves: not measured. Where it was noticed, which doesn't show it moving a pick: the bot's BAVANG18 at e5a7232, a6-r13-084 (`bot-colab-split-e5a7232-a7/shops/BAVANG18`; $92, a full row, three of its five Eternal). Loyalty Card over Wrathful Joker came first, though its ×4, on the 6th hand, can't fire at the boss that was next with 5 hands: 52% → 1% there, 55% with the finds, 67% by rerolling instead. That lead was luck: 2 wins in 33 rounds at the next ante's boss; on three other seeds, with none, it came 5th. The next ante's boss read 25% with it and 13% on the screen after the buy, on the same two wins and about the same money. That fall isn't (ao)'s, whose walks are as separate there; (i), which acts only before the buy, is the likely cause, not traced. Rare: of 232 single jokers bought with a next ante ahead (the 412d099 batch and the first 15 seeds home of e5a7232's), 2 cut this ante's chance before finds by 10 points or more.
- (k) Finds read a little better can make the walk worth less, likely as its bar is chosen before how often it rerolls (`walk_policies`). Choosing the bar again after moved 8 picks of 144 shops, −0.054 of a chance to get through in all. Parked: reopen when the shop judge puts an option that sells a joker or frees a slot above the pick on a full row (`patches/gap17b-*`).

- A find that only the replaced joker's sale would pay for isn't bought on the walk (the price is checked before the sale; the game lets you sell first).

*Past the cap* (`Spending`, `LongRun::swap_ratios`)
- (ab) A row full now that the long run doesn't see full: an option is read with no sale (`long_mult`), while buying it sells your weakest joker, maybe one that lasts. Use `evaluate_candidate`'s `sell_index` there, over `sold_base`. A skip tag's joker is read the same way since H128 (`TagFinds::gone`): of 67 full rows at a blind select, a place comes free on 36 and 7 leave something uncharged.
- (ad) A joker on offer is worth at least what selling it later gives (`floor_for`); yours to swap have no such floor. (ag) A Negative rental that runs out or is let go has its rent paid on to Ante 8. (ah) A pair's two aren't places a find may take. (ai) Your own DNA's copied card counts in `long_of_grown`, not in the boards it's compared with (`l0`, `sold_base`).
- (aj) A joker only the second long run lets go keeps its rent to Ante 8. (ak) One let go or run out, replaced by an Eternal or a pair, stops its rent and money at once, so such a swap reads low. (al) A rental that runs out saves its later rent when sold now, up to $3 a round, counted nowhere; one Hex or Ankh destroys is paid its sale.
- (am) Two of your jokers that read alike go by their order in the row (with (y)). (an) The shop check past the cap ran on samples only of the full rows (77 of 265) and the win ante (24 of 100).
- (q) The slots of your jokers that run out are read free from the walk's first shop. (v) An option's By Ante 8, which `Spending` reads its joker by, has its price and floor in it; a Buffoon pick or a tag's joker is always swappable, though some come Eternal.

*Skip-or-play and the money tarots*
- (m) A tag's joker and one Judgement, Wraith or The Soul creates sell by two rules. (n) Where money past the cap has the long run built a second time, your jokers are still read on the first, the options on the second.
- (o) The money tarots and your jokers start from two readings of your board's reach (`reach_now`, `base_odds`). (p) The reach walks and `hold_plan` still add up each find's gain (`Kept::Weighted`), where the chances don't. (u) The money tarots cap the difference of two walks at a sure pass, the ranking each walk.
- (r) A tag's joker is off the skip side's next-ante walks (gap 39's (a2)). (s) Its money past the cap is read on your row without the tag's joker (`Spending::factor`). (t) The Buffoon Tag's joker is priced as the pool's unweighted mean, the pack's at the shop's rarity odds; a Mega pack's second pick isn't on the walk's board, nor labelled.
- (aa) Skip-or-play works out the two sides' errors differently, so the skip side's reads too small; and its walk is worth less from a better start chance, hidden in the value by `.max(p0)`: not traced.

*Checks*
- (y) The tie-break among your jokers alike (sell the one that pays least a round) needs its own test and a full-row shop check. Whether a find under three wins reads one way on every walk: not checked.
- (z) A caller-level test that a walk with none of your jokers would fail is missing for `Ahead`, the boss reroll's `next`, the play side, the money tarots' reach and `p_win`, and `hold_plan`; no unit test pins what a replaced joker gives back or the bar's unit.

1. Check the letters against the code and gap 17: cut those already done.
2. Size what is left on the 144 judge shops and the owner's: how many hold the case, how far it moves an option's value.
3. Fix those that move a first pick; close the rest with their numbers.

Done = every letter fixed, or closed with what it was worth; a few letters closed and the card amended is a good stop too.

## A hand for Green Joker, or the dollar it pays left over: does Best play weigh the two right?

Where: any

_In play: on a blind as good as won, playing another weak hand grows Green Joker by +1 Mult and costs $1 at the cash-out; when you're nearly broke that dollar may be worth more._

Worth: not measured. A question from one seed, not a shown mistake. Saved shops with one held: 21 seeds.

The example, BAVANG17's Ante 4 The Manacle, same jokers, Green Joker at +24 Mult and $1, every hand the advice's at a 1.0 chance: Sonnet's run (27ad520, `BAVANG17-8`) left 0 hands over (+34, $3 after), the bot's (412d099, `BAVANG17-6`) 5 (+29, $8). Sonnet's was in debt from Ante 6 and lost at Ante 8's boss, the bot's won. That isn't shown to come from the hands: the decks and buys differed, and Nano's run left 1 hand and won.

A won round's value weighs the two (`RoundGoals::value`: `per_hand` times the dollar's weight, against `grown.long` and `grown.ahead`). "What's left of gap 30" (a) doubts the same dollar the other way (too *high* where you're poor, so finishing too early): read it first, and don't change the dollar in both.

1. Is it a choice? Play such blinds on from their blind selects and count how often Best play passes up a hand that wins sooner at the same chance.
2. Is it the right one? From the shop after, play on with the same rounds twice: as saved, and with k dollars more and Green Joker k Mult smaller (`gap30_judge` in `patches/gap30-dollar-weight-2026-12-24/` adds money; the Mult is new). Growth pays late, so read past the next ante's boss (`patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`); its error on a single buy was 0.017 to 0.042 (H121), so size the difference first.
3. Shops from several seeds, short of money and comfortable, with and without a copy of Green Joker, early and late: does the answer turn with the money?

Done = both sides measured on several seeds, with what Best play reads for them. If it's wrong one way past the noise, fix the part; if the noise hides it, say how large it could still be and close the card.

## What's left of gap 10: one pack valuation

Where: any

_In play: a pack is worth the same whether you see it in the shop, get it from a tag or have it open._

Worth: not measured as picks moved; (a) and (b) are the likeliest to move one. The owner: "we dont want to value them in 2 places?"

- (a) A card picked from an open Standard Pack counts at this ante's blinds and By Ante 8, not at the next ante's boss, where the same card in the shop's pack does (docs/design-history.md H119): a pack can be bought for a card its open list doesn't put first. At this ante's blinds it's also played without counting it for Steel Joker, Stone Joker, Erosion, Driver's License or Hologram (`with_card`; `added_card_rounds` does both, Hologram by its name in the valuation, which design rule 5 keeps to the engine). The shop's pack leaves Hologram's growth out at this ante's blinds before its hardest (they stood at 96 and 97% on the two shops read). By Ante 8 neither counts what a card adds to Hologram (`grow_antes`). One function for both, with the shop's.
- (b) An Arcana, Spectral or Celestial Pack's chance at the next ante's boss is read off its scores there, which for one playing card came out 0.3 to 4.5 times its size (H119; not measured for these packs), and its best card is picked and valued on the same rounds. Measure it on their cards first.
- (c) A shop pack, a tag's pack and an open one valued by one function (a tag's still has its size in code; the Standard Tag's isn't valued: "Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags").
- (d) `Spending` counts a Standard Pack as 0: counted, no first pick moved on 12 shops holding $58-169.
- (e) Hone's and Glow Up's value leaves out a Standard Pack's cards' editions: payable in 25 of the bot's shops, never clear of leaving, within 5% in 7.
- (f) The shop judge can't play a Standard Pack, so H119's moved picks have no verdict.

Scripts: `patches/gap10-standard-2026-12-24/`. Test level 1.

## Packs at Ante 8: the owner opens them, the advice leaves

Where: any (Ante 8 shops)

_In play: in the last shops of the run, whether to put the money left into packs._

Worth: a lead, not a diagnosis. The owner opened 43 of the 50 packs they could pay for at Ante 8 (11 runs); the bot's advice put leaving first on all 21 of its saved Ante 8 visits (8 runs), 15 with a pack it could pay for.

Most of those bot boards stood above 90%, where little more is needed; 4 of the 15 under 30%, one holding $103 at 3%. Look at those first: does the pack's best card, at the win ante's own rounds, lift the chance by more than the advice says (H119)? Money has no later use there. Script: `patches/gap10-standard-2026-12-24/ante8.py`. Test level 1, then 3.

## The simulated player at The Mouth, what's left: up to 13 points under a careful player

Where: any (the player benchmark's `_mouth` boards)

_In play: The Mouth reads harder than it is on some boards, in the blind and in the shops before it._

Worth: a slow, careful player (the oracle) wins 13.0 ± 2.8 points more on the Pair board with 1 discard, 12.5 ± 3.5 on Card Sharp's with 3, 4.5 or less on the other 4-hand ones. On the owner's saved hands the blind's row still reads 20 points under Best play on V7Q6FBFM a2-r6, 12 on 35K1TYBU a3-r7.

1. Start here: read each later hand as what a play of the type leaves, not as a whole new deal. Now the player locks High Card too often (-20.5 on BAVANG17-6 a2, -13.0 on BAVANG09 a4). H123 tried it and lost a third of the gain to a slip: where the type wasn't made again, the discard or junk hand after it read the hand from before the play, so it always found it. With that corrected the gain over the old player is +3.60 ± 0.09 points on the owner's boards and +2.89 ± 0.04 on the bot's (now +3.75 and +2.81) at about the same time a round, and those two boards win 31 and 16 points more than now. Not every board: 19 of the owner's are clearly worse than now and 6 better (worst -8.2, MXW8ATQD a4), 55 and 32 of the bot's (worst -6.5). Built as `BAV_LOCK=afterfix` in the fixtures repo's `reviews/9c4c22a-outside-review-evidence/probe.patch`; not run: the player benchmark, the oracle, picks. Correct H123 with it.
2. Then what is left: the player doesn't discard to look for a better hand to lock, and hands over 12 cards keep the old choice. An outside reviewer's idea, not tried: play each type's rest of the round out from the live hand, searching only for that type.

Test level 1, then the player benchmark.

## The tip "Use Immolate before The Hermit" where Immolate can't be used

Where: any (`order_tips` in `crates/core/src/advise.rs`)

_In play: the page no longer tells you to use Immolate first in a shop, or with one card in hand, where the game doesn't let you._

Worth: small. No saved shop or pack holds Immolate where no hand is dealt; a hand with it held wasn't counted.

The tip looks only for Immolate held and The Hermit held or on offer. Immolate needs two cards in hand (card.lua `Card:can_use_consumeable`): show it only where a hand of two or more is dealt, or word it for the blind. Its unit test (`order_tips_spot_plays_where_order_matters`) checks it in a shop. Test level 1.

## The long run's text says Gros Michel is read as lasting to Ante 8

Where: any (the text and `cargo test`)

Worth: no pick moves. The owner held him in 147 of 2,105 saved shops (12 of 53 runs), and nothing says the advice reads him as never breaking (H104).

A few words in the long run's assumptions (`long_text` in `crates/core/src/advise.rs`), shown when you hold him or he is on offer without the perishable sticker. Do it with the next change to that text, not in a chat of its own.

## Fix-forward after 981ebab: with Observatory a held planet's use keeps its ×1.5, and four small things on the cards you hold (gap 32)

Where: any (`crates/core/src/advise.rs` `shop_options`, `rank_on_screen`; `crates/cli/src/ui.html`; `tools/agent_play.py`)

Not beside "A planet you hold ties with holding it".

_In play: with Observatory, the page tells you to use a planet whose ×1.5 is worth more held._

Worth: small. No saved game owns Observatory. On a made-up shop (Mercury held, Pair at level 8) using it reads 15% above holding and leads, while the typical hand falls from 4275 to 3430. 2 of the owner's 2,105 saved shops hold a planet and a tarot (item 2's case). Evidence: the fixtures repo's `reviews/981ebab-outside-review-evidence/` (`synthesis.md`, `probe.patch`).

1. A held planet is used on a board that still holds it (`planets_held`): take that one out, in the chances, the next ante's strength and By Ante 8.
2. The page's first ranking with a tarot and a planet not found better used held: "Cards you hold" has no row for holding, and the tarot waits under "Your options". List both there, as beside a pack.
3. `rank_on_screen` reads the ties again without `rank_options`' groups, so a card clearly worse than holding can get the "≈" of the card above it.
4. A held planet with no clear gain says "use it before the blind" in the JSON and to an LLM player; only the page changes it: say it in core. The page's row for holding also drops Mr. Bones's note.
5. `blind_select_held_judgement` passes without a row for holding (`above` is true when the second option is missing): expect the row. `botrun.py`'s and `agent_play.py`'s "hold" lines have no test.

Test level 1. Done = a test for 1 that fails today, 2 to 5 fixed.

## What's left of gap 32

Where: any (the owner's and the bot's saved packs and blind selects)

_In play: whether a card you hold is used, held or left to fill a slot._

Worth: small, by what has been counted (gap 32 "Left", docs/design-history.md H105).

- (a) Holding is charged nothing for the consumable slot it fills, and a full slot stops the bot buying a planet or tarot. 75 of its 406 shop screens with a card hold two or more. On the bot's shops with full slots and a held card not worth using, count where a planet or tarot on offer ranks above leaving; charge holding, or give a planet worth nothing its use (or its sale, $1 and the slot, which is no option today), only where a first option moves.
- (b) A held card that goes on cards, beside an open pack that deals a hand, is told from never using it, where a blind weighs it against its best on a later hand (`LongRun::use_or_keep`, `kept_decks`). Of 14 of 80 saved packs with a target worth it, keeping was better on 2 (3% and 14% by Ante 8), which the advice holds only by its 3% margin. Value it as the blind does; keep that only where a first row moves. The bot uses no held card beside a pack.
- Only where those meet them: (c) the shop judge plays no "hold X" with no pack open (`judge_option`); (d) a Buffoon Pack's joker picked only to sell isn't an option (it would lead on 5 of the bots' 299 packs, for $1-4); (e) the judge plays a joker bought into a full row with a sale of its own choosing where the option names none, and a perishable on offer as one that doesn't perish; (f) a held Planet X, Ceres or Eris before its hand was played has no row and isn't said not modelled. (g) moved up: "A pick from an open pack is valued with what the money and slots left buy in the shop behind it".

Done = (a) and (b) fixed, or their counts in gap 32 with why not.

## What's left of gap 6: why risky blinds are won more often than shown, on the boards the leads name

Where: any (saved blinds, `tests/blind_odds.rs`)

_In play: a risky blind is won more often than the page says; why isn't known._

Worth: small if every board reads low alike: raised by about 5 and 10 points, the at-risk blinds clearly move 6 and 9 of 95 shops' top picks (H110 says 4 and 6: miscounted) and no skip verdict (docs/design-history.md H110). What a chance read low only on some boards moves: not measured.

What's wrong (gap 6, "Blinds at risk"): blinds shown at 10-90% are won 11.3 ± 4.2 points more often than shown. Two leads, found after the fact: the bosses that turn cards down (the oracle +8.2 ± 2.0 over the simulated player on 15 blinds, The Fish and The Wheel most) and Blackboard (Best play +19 of 100 rounds on 5 blinds of two seeds, the oracle nothing there).

Put the simulated player's moves beside Best play's on the same deals, in the rounds one wins and the other loses (BAVANG10-9 a6-r15 and BAVANG10-10 a6-r17 for Blackboard), and the decisions the oracle takes over under The Fish and The Wheel (gap 25 (a) has what was tried). A fix is a rule for what the score reads, not for one joker, judged on boards the leads weren't picked from.

Before the next change to `play_reach`, add bench boards with a held-card reader and Banner or Mystic Summit: none has both. Five are in the fixtures repo's `reviews/91889e2-outside-review-evidence/probe.patch`.

Done = each lead explained by the moves that lose the rounds, with a fix or its worth, or recorded as noise on fresh blinds.

## Fix-forward after 91889e2: on the last hand under The Hook, a play that wins only on average counts as a sure win (gaps 6 and 15)

Where: any (`crates/core/src/sim.rs` `play_reach`, `policy_core`'s `ChaseRound::now`; `engine/score.rs` `ScoreEval`, `pressed`; docs/design.md gaps 6 and 15, docs/design-history.md H110)

_In play: at The Hook with Baron, Blackboard or another joker that reads the cards you hold, the win chance reads low: the simulated rounds play a last hand that The Hook can break, with discards left to look for a safe one._

Worth: on the player bench, counting only what surely reaches wins +7.6 ± 0.3 points on held_hook_1h3d (74.1 to 81.7%), and with four hands and 3 discards +1.1 ± 0.2 there and +0.5 ± 0.2 with Blackboard; boards without a held-card reader don't move. The owner's saves have a hand at The Hook in 16 of 53 runs, 3 of them with such a joker; no pick or chance moved on the three hands tried (all near sure). Evidence: the fixtures repo's `reviews/91889e2-outside-review-evidence/` (`synthesis.md`, `runs.txt`, `probe.patch`).

1. Playing now, and the hand a dig leaves, count the share of the cards The Hook could take with which the score reaches, in place of all or nothing by the average. `pressed` scores every such set already. Counted as half, an average that reaches won 6.0 ± 0.5 and lost on none of 15 boards; as nothing, the most, but Blackboard's one hand read −0.2 ± 0.2. Not the plans' completions by what's sure: tried, no better.
2. Add the bench boards xblackhook and xsteelhook (`probe.patch`), and cut the sentence in gap 15's "Left" this closes.
3. Correct H110 and gap 6: the raised odds clearly move 6 and 9 of 95 top picks, not 4 and 6 (`an.py` took a tie with the row above for one with the first), and the losses alone without the lost run are 0.9%; and one of the two moved Best play picks, not both, has a live Banner or Mystic Summit (F67C37FV's Banner has perished; 5 such hands, not 9).

Test level 1, and the player bench with the oracle's gap on the Hook boards. Done = 1 in with a test that fails today and no Hook board worse, or closed with the numbers; 3 corrected.

## Fix-forward after 326524b: under The Hook the card order shown can give up a sure win for a few chips on average (gap 15)

Where: any (`crates/core/src/engine/score.rs` `held_for_every_set`; `advise/play.rs` `arranged`; `crates/cli/src/main.rs`; docs/design.md gap 15, docs/design-history.md H108)

_In play: at The Hook with Raised Fist and Shoot the Moon, the page can say 100% and show an order that loses on some of the cards The Hook takes._

Worth: small. No saved hand at The Hook holds these pairs of jokers; the bot has owned Raised Fist with Shoot the Moon in 2 runs and Hanging Chad with it in 3, of 249. On random hands with the pair, item 1 came up on 8 of 60,000; item 2's false sure win on none of 20,000, only on a hand built for it. Evidence: the fixtures repo's `reviews/326524b-outside-review-evidence/` (`synthesis.md`, `probes.txt`, `probe.patch`).

1. The order is chosen by its average, then by its sure score. In the test that came with it (AS AH played, 1,500 needed) your row surely scores 1,680 with Q♠ Q♣ 3♦ J♠ held, and the order told surely 1,392, for 8 more on average; the test expects the lost win. Prefer an order that surely reaches the chips needed. Ask it of your row too: on the analysis's row no order there surely scores over 1,424, so asking that row alone changes nothing. Correct the test and its comment.
2. The cards played keep the costliest pair's order, and `arranged` compares only averages with the cards as they sit. With Hanging Chad and Shoot the Moon it told a sure 1,680 and no order to set, where the cards as they sat surely score 1,505. Try the played order as given too, and name the order where only the sure score is better.
3. The search never ends where the 1e-9 tolerance lets three orders beat each other in a circle (seen with 18 jokers). End it.
4. H108's "always as good as the best one" is wrong: on 2 of those 1,000 hands another order averages 4 and 6% more, as the test compares with every order only where the engine's score isn't reached. Correct the sentence and the test's comment. The engine missing the better order (Raised Fist, two cards tied for lowest) is "Gap 19"'s.
5. `balatro-advisor score` prints the ceiling, the mean, chips × Mult and the trace with each pair arranged on its own: read them on the order told.

Test level 1. Done = a test for each of 1 to 3 that fails today, 4 and 5 fixed, and the time of Best play on a hand at The Hook where the search climbs (the order took 0.7 to 2.3 ms a play over random hands with 10 cards held, 28 at most).

## Fix-forward after 9c4c22a: at The Mouth the hand to lock is picked with the last round's Ancient Joker suit, or a Loyalty Card's wrong count (gap 6)

Where: any (`crates/core/src/sim.rs` `with_lock_deals`, `Dealt::plays`, `lock_instead`, `with_fillers`; `whatif.rs` `chained`; docs/design-history.md H123, docs/design.md's register row on the lock)

_In play: with Ancient Joker, a shop's chance through The Mouth can read low. The shop judge also misreads a Loyalty Card bought on the way there._

Worth: small in count, large where it hits. Ancient Joker: 22 and 12 points on one of the bot's 47 boards (BAVANG09-8 a4), 5 or less on the rest, none on the owner's 5. Loyalty Card added at The Mouth in the judge's chain (`whatif::chained`; the advice and the `whatif` command don't use it): 16.6 points on 1RVL49LQ a2-r3 (59.0% where 75.6% is right; 68.7% before the change), 4.0 and 3.5 on two more of 9. Evidence: the fixtures repo's `reviews/9c4c22a-outside-review-evidence/` (`synthesis.md`, `runs.txt`, `probe.patch`).

1. Rounds played one after another draw a new suit for Ancient Joker and a new card for The Idol, but the 64 hands were scored on the old ones (`lock_instead` only takes them out of `by`). Score them on the round's own: once for each suit or card drawn, as `Dealt::at` does for Loyalty Card's places.
2. `whatif::chained` makes each round's deals before any round is played, so a Loyalty Card added later counts from another hand than in the runs. Read the ×4 by the card's own count (`hands_played_at_create`). The same deals keep a Turtle Bean's hand size and a perishable's effect from before the rounds between: no difference on the one state tried.
3. `with_fillers` can top a High Card up into a Pair of the same score, and The Mouth can lock on the Pair: keep the hand type while the next hand locks.
4. H123: the time on hands really at The Mouth is +10% over the 16 saved ones, up to +22% on one (three of its "6 hands at The Mouth" are Small or Big Blinds); and say that after a discard the deals still hold the cards thrown (dealing anew at every lock: +0.21 ± 0.07 points on the owner's boards, −0.02 ± 0.05 on the bot's, at 11 to 17 times the time, so not worth it).

The next history check of any advice change runs in full: five filtered ones have run since 91889e2, where docs/workflow.md allows three. Test level 1, and the player benchmark unchanged. Done = 1 to 3 with a test each that fails today, 4 said.

## Fix-forward after d03c47d: at The Psychic with 15 cards or more, the simulated player fills a play up into a worse hand (gap 20)

Where: any (`crates/core/src/sim.rs` `strong_plays`, `best_play_strong`, `in_more_suits`; `advise.rs` `starts_big`; docs/design-history.md H118, docs/design.md gap 20)

_In play: with Juggle Tags at The Psychic, a chance shown too low and a pick made on it, most of all with Blackboard._

Worth: rare, large where it hits. 16 cards at The Psychic, made-up boards, against trying every play: −13 and −23 points of a round's chance with Blackboard on a mostly black deck and a level 8 High Card or Pair, 0 to −3 on a normal deck or without it. None of the 8 hands of 15 cards or more saved from play (2 seeds) is at The Psychic. Evidence: the fixtures repo's `reviews/d03c47d-outside-review-evidence/` (`synthesis.md`, `runs.txt`; `probe.patch` has each fix as a `BAV_FIX` switch).

1. Where every card counts, `strong_plays` fills a play up to 5 with the cards least worth keeping, whatever hand that makes: a level 8 Three of a Kind becomes a level 1 Full House. Add the fill that leaves the hand as it is, and fill up the plays that hold every card outside some suits too; giving no free places to a play that scores 0 only saves time. Tried: −1.8 ± 1.1 and −2.3 ± 0.9 on the two bad boards, +2.0 and −1.4 (± 0.8) without Blackboard, a round no slower. Left: on the black deck about 1 in 10 random hands with a level 8 Pair still misses its best play.
2. Flower Pot counts a debuffed card's suit (card.lua `Card:calculate_joker`), `in_more_suits` doesn't: 29 of 400 random 17-card hands missed under The Head, 3 with it let in. Seeing Double doesn't count them. One Wild card can also be taken for two places there.
3. `a_big_hands_strongest_plays_hold_its_best_play` never levels a hand, so it can't see 1: give it levelled hands, The Psychic with Blackboard, and Flower Pot under a boss that debuffs a suit.
4. `starts_big` gives the Juggle Tags to every round listed; only the next one played has them.
5. H118: the worst loss at 15 and 16 cards, and the five texts in `synthesis.md` F5.

A lead on time, not measured: the search sets the board and the hand's masks up anew in each of its up to 11 passes.

Test level 1; hands of 14 cards or fewer unchanged. Done = 1, 2 and 4 with a test each that fails today, 5 said.

## What's left of gap 31: a held Aura, a refused use with no move without it, buying with the slots full, a use beside a tag's pack

Where: any (the bot's native game for the last check: `tools/livecheck.py`)

_In play: nothing on the page; the bot leaves a card the advice would have it take or use._

Worth: small. In the 412d099 batch (e) and (f) came to 3 refusals in 2 of 25 runs. On e5a7232, (f) logged 17 warnings across four Charm Tag skips in 3 of 25 runs (BAVANG07, 16, 19 twice). Each tarot was used later. What the delay cost isn't measured.

- (b) When the game refuses a use Best play names, the bot plays the best of its 4 listed moves without a use; in 8 of the owner's 26 such states all 4 use it. Give it a move without the use (the list, or a second analysis).
- (c) A held Aura can't be given its card through BalatroBot's `use` (use.lua). None in 130 of the owner's blind states. Only if it needs no fork.
- (d) A card in hand is matched to the deck ignoring a perma bonus and whether it was played this ante, so of two alike "use X first" can name the wrong one (9 of 275 states). `HandInDeck::new` (advise.rs): match on what `sim::find_card` compares first, then by kind.
- (e) With the consumable slots full the bot can't buy a planet or tarot it would use at once, where the game's "buy and use" needs no slot (button_callbacks.lua `can_buy_and_use`; BalatroBot's buy.lua refuses).
- (f) A held tarot the advice would use on the hand a tag's open pack deals stays held: BalatroBot's `use` works only in a blind or a shop (use.lua `requires_state`).

Code: tools/botrun.py `take`, `why_not_tarot`, `tarot_to_use`, `play_hand`, `USE_CANT_SELECT`; advise/play.rs `alternatives`. Check with tools/botcheck.py, then tools/livecheck.py. Done = each fixed, or said why not in gap 31.

## Fix-forward after 12f6671: the joker to sell is picked before checking its sale pays, and the shop judge's Credit Card never runs out (gap 23)

Where: any (`crates/core/src/advise.rs` `evaluate_candidate`, `pair_sims`, `shop_hold_plans`, `debt_notes`; `crates/core/src/plan.rs`; `crates/core/tests/shop_playon.rs`)

Not beside the shop judge cards.

_In play: a joker you could pay for by selling one of yours isn't greyed as "can't afford" because the advice picked another one to sell; ticking two jokers "as if bought" never shows six in five slots._

Worth, of 2,106 shop saves of the owner's and 5,375 of the bot's. Item 2: 7 and 53 have a full row and a joker on offer that some sales pay for and others don't. Item 4: 324 and 810 can show it. The others: at most 43 and 69, item 6 none.

Evidence: `reviews/2026-12-24-12f6671-outside-review-evidence/`; items 8 to 12: `reviews/0625b26-outside-review-evidence/`. Lines at 12f6671 for 1-7, 891e47f for 8-12.

1. The shop judge lets a Perishable Credit Card lend after its rounds run out (`Judge::debt_floor`, shop_playon.rs:483), and a debuffed one sold still counts against a working one: 35K1TYBU a2-r2 and a2-r3 move by up to 0.24, no sign changed. `BAV_X1` is the fix in small.
2. The joker sold for a buy is raced, or forced when one has perished, without asking whether its sale pays (`evaluate_candidate`, advise.rs:5005-5014, :5151); "can't afford" is read off that one sale (:6532). Race the sales that pay; if none does, "can't afford" as now.
3. A pair's two sales are made in one order, the dearer first (`pair_sims`' `steps`, :5248), so with Credit Card first the pair can be missing. Try both.
4. `plan::apply` (plan.rs:75-101) adds a joker without checking for room when the one it was to sell is already gone.
5. The judge sells a joker on screen for half its price now, a free one for $1 (:1263); the save's `sell_value` is right.
6. `shop_hold_plans` (:8982) wants cash left, so a Hermit or Temperance bought on Credit Card, or free in debt, is never offered to hold. Use `can_pay`.
7. Two "not modelled" notes stay silent: Credit Card on offer and a joker only its credit would pay for (`PAIR_NOTE`), and an open pack with the shop behind it (`debt_notes`).
8. Item 2's flaw in the judge, for a card that makes a joker (`Judge::make_room`, :616). Only where nobody named the sale.
9. `sale_made_before` (:992) misses a sale named twice before a `pick:` or `joker:` step. Count only a sale named on both sides of the pick (`BESIDE_PLACE`): a shop pair may rightly sell two copies. Also missed: a held planet used before a Fool that would have copied Judgement. No saved case.
10. Gap 17, beside its warning on verdicts before 2026-12-04: those on Judgement, Wraith or The Soul into a full row from before 0625b26 can have the wrong sign (BAVANG17-6 a3-r4 +0.008 to −0.332, BAVANG23-9 a6-r14 +0.025 to −0.170; two of four states picked because the new judge puts them under leaving). Say too that a side naming no sale gets the judge's own best one, which leans against newer code; and that "used at once" isn't so for a bought card that needs a hand.
11. `Judge::waits` (:695) takes a card at $0 for the open pack's, so a shop card a Coupon Tag made free, with the same card in the pack, is used at once and needs no slot. Tell them apart by the step's place.
12. `emperor_makes` (advise.rs:1404) with 3 cards in 2 slots says The Emperor makes 1 tarot where the game makes none: add `held` before the clamp. No saved state.

Test level 1: a unit test for each, the shop check on item 2's 60 states. Done = 1 to 5, 8, 10 and 12 fixed, 6 and 7 fixed or named in gap 23 (d), 9 and 11 fixed or named in the judge's doc.

## Fix-forward after 0ed5f85: a Negative's copy at half its price, and the places that still give a charged Invisible Joker's slot away (gap 33)

Where: any (`engine/joker.rs` `Joker::copied`; `shop_playon.rs` `Judge::sell`, `Held::spec`; advise.rs `add_to`; value.rs `Spending::rerolls`, `money_walks`, `open_slots`, `per_dollar`, `LongRun::copy_of`)

Not beside the shop judge cards (item 1) nor "An Invisible Joker on offer is worth the copy it becomes" (item 5).

_In play: with an Invisible Joker you hold, the style outlook can name it as the joker a find replaces, and the money's walk can trade it away at the shop where it's charged, though by then its sale frees no slot._

Worth: an Invisible Joker is held on 1 of the owner's 53 seeds (F67C37FV), 1 of the bot's and one LLM run; each item needs a rarer board on top. Lines at 0ed5f85.

1. A Negative's copy sells for half its price, not $1 (common_events.lua `copy_card` → `Card:set_cost`): `Joker::copied` (:572), the judge's `sell` (:451), an engine test (tests.rs:874). The judge also scores the copy with the Negative edition back (`Held::spec`; whatif's `from_owned_or_new`).
2. The style outlook (`add_to`, advise.rs:9400) can replace a 1/2 Invisible Joker the next shop will see charged: `makes_room(ctx, i, first_shop(run).max(1))`.
3. The walk loses the charge deadline twice: `Spending::rerolls` (value.rs:3104) adds a joker without `locks`; `Shops { dropped + 1 }` counts a blind played as skipped.
4. After selling a charged Negative one from a full row `open_slots` (:4780) trades one joker for another, which the game refuses (`G.FUNCS.check_for_buy_space`); where every place is locked, `per_dollar` (:4847) measures a find as if it had a free slot.
5. `LongRun::copy_of` (:1017) lets a joker the option sells now be the copy: pick from the jokers left, or label it in gap 33.
6. No test goes through skip-or-play's `first_shop(run).max(1)` (advise.rs:3973), a hand in play, or `sold_now` outside a shop.

Older: Oops! All 6s's "simulated" note holds only for one already held (the save's `probability_normal`).

Test level 1: a unit test each. Done = 1 to 4 and 6 fixed, 5 fixed or labelled in gap 33.

## Fix-forward after b94c926: `kept.py`'s needless refusals, a file overwritten between two parts, and what it says

Where: any (`tools/kept.py`, `tests/test_kept.py`, docs/workflow.md step 4, docs/decisions.md D12; item 1 also `crates/core/tests/common/stamp.rs` and `tools/checks.py`)

_In play: nothing. A chat's finished check is kept for the others a little more often._

Worth: small; no wrong side was found among the real packs. Evidence: `reviews/2026-12-24-b94c926-outside-review-evidence/`.

1. `keep` refuses what it needn't: a file written in the same second the run started counts as newer (log an exact start in a field of its own; don't round the file's time down, which lets in one written just after the start), and a shop name two bot saves in the list share, though `BAV_ONLY` ran just one (`keep_kind`).
2. A snapshot file overwritten between a killed run and the one that carried it on is kept (`snapshot_items`): use each item's own time, which `checks.read_log` drops. Likewise a carried-on picks run's Cargo files and Rust are held against the last start, not the first (`why_not`).
3. `keep` on a folder of another check, and `get` with no fixtures at all, succeed in silence. workflow.md's two-step for `history_picks` needs a second new folder: `get` refuses the first.
4. `code_key` leaves out `crates/core/tests/common/` and `crates/core/build.rs`, while `why_not` refuses uncommitted edits there: say so (adding them to the key would hide every pack kept; nothing there changes an answer today). D12 says the before side has no first ranking; one kept from an after side has.
5. The docstring should say that a failed replay run's files are kept once a later part passes.

If a wrong side ever turns up, or 1 and 2 grow long: the checks write what they read and each output's hash as they run, and `keep` trusts that.

Tools only. Test level 1: a test for each. Done = 1 and 2 fixed or named in kept.py's docstring, 3 fixed, 4 and 5 said.

## What's left of gap 16: rentals that fade, and small reads of rent and money cards

Where: any

_In play: the page likes a $1 perishable, Popcorn or Ice Cream rental the owner would leave._

Worth: (1) at Antes 1-3 the advice puts 15 of the 37 fading rentals on offer in the owner's shops first, the owner bought 2; 10 of the bot's 16 rentals first there fade, all bought (docs/design-history.md H103). What a wrong one costs a run: not measured; to the next ante's boss the shop judge has them about even with leaving. The rest is small.

1. **Why fading rentals rank first.** Gap 28 (its parked card) accounts for 4 of the 12 tested. For the others read what each stage gives them: the next ante's strength counts in full for a joker gone soon after; the rent and short life in By Ante 8 (`by_stickers`, `held_for`); a held one that runs out costs the long run no rent (`owned_rent`). The same joker with and without its rental sticker on H103's states shows what the rent takes off. Change a stage only if the evidence singles it out.
2. **The money's walk** never sells a joker to stop its rent; which jokers it lets go is decided once on your board; its finds carry no stickers; once a board can buy no find, more rent costs nothing; the plan of selling a joker later holds it one ante, where the bot held its rentals a median of 4 rounds. At most 5 of 38 bot shops with a rental first, and 5 first picks on 99 rental shops.
3. **Money past the interest line** is valued at two rates, a debt at the end counts as $0, and `saved` reads its room on your board's levels. Local fixes were tried and not kept (gap 16 has the numbers).
4. **A held Hermit or Temperance** (8 of 2,104 owner shop states, 34 of 6,653 bot ones): a shop's bought to hold leaves yours out of its walks; Temperance pays on your board's sell values, not the option's; where a card pays most is read on a walk that keeps your jokers; skip-or-play counts a held one as used either way (11 bot selects); The Fool copying a money card takes its pay before the Fool's price. The shop judge can't judge a hold; The Hermit used before a cash-out isn't modelled.
5. **A rental sold in a blind to save its $3,** the owner's own move at The Arm ("whether the advisor should consider such a move too"): Best play's only sale is Verdant Leaf's (`play.rs` `leaf_sales`). Count first how often a rental isn't needed for the winning hand.

Done = (1)'s stage named and fixed, or its cause recorded as open with what was ruled out; the rest only where one is shown to move a pick that matters.

## Fix-forward after f25c77d: a saved shop a check can't find never counts as checked, and four small things on the walk of money past the cap (gap 17)

Where: any (`shop_picks.rs`, `shop_playon.rs`; items 2 to 5 `crates/core/src/advise/value.rs`)

Not beside the shop judge cards (item 1).

_In play: nothing the player would notice today. It keeps the shop check, which says whether a change of the shop advice was better, from passing shops it never opened._

Worth: item 1, any shop check on a list that mixes the owner's saves with the bot's. Items 2 to 5 small: 199 of 9,418 saved shops and packs can show item 2 (at most 1.3% of By Ante 8, no order changed), 9 item 3, 1 item 4. Evidence and `trial.patch`: `reviews/2026-12-23-f25c77d-outside-review-evidence/`. Lines at f25c77d.

1. `shop_picks.rs` looks for a listed state in one folder (`resolve`, :58) and writes one it can't find as a row, which `shop_playon.rs` counts as a state in both (`both`, :1911); f25c77d counts 7 bot shops never analysed. Look in the bot's shops folder too, leave such rows out of the count, name them in the check's last line.
2. An option that buys over a joker that runs out hands that joker's rent, money and sale to the one it buys (`Spending::rerolls`, `left.pop()`). `trial.patch` (`pop`) runs them on their own clock.
3. `LongRun::ends` (:941) pays a sale for a joker used up in the same round its sticker runs out, where the game destroys it.
4. A rental already worn off is charged one more round's rent before the walk sells it (:4668-4694).
5. A find's loss counts ×0.6 after the best find like its gain, so a joker below ×1 can be replaced by a weaker one. `trial.patch` (`neg`) counts a loss in full. Gap 17's "each find after the best counts ×0.6, so needs more" is true only from ×1 up.
6. Texts in gap 17: (a) "86" shops on the final code: 75 have picks or a verdict on file, 7 were run since with three more saves (no first option moved on those 10: say that), 4 (`y.txt`) have none; (b) of the 74 owner's shops "past the cap" 49 were above the line, 4 on it, 21 below; (c) after the reroll the judge holds Blue Joker after the first shop in 3 of 24 trials, at some point in 4; (d) a charged Invisible Joker that is Perishable is named in the long run's note as one a find may replace, though the walk leaves it out.

Test level 1: a test an item, the shop check on a sample of the 199 states. Done = item 1 fixed, 2 to 5 fixed or written down in gap 17 as known, gap 17's texts right.

## Best play's rounds past 1,024 where no pick parts: the face-down hands' and The Mark's time

Where: any (the owner's face-down hands, `tools/timing.py`, the history check on them)

_In play: a hand with face-down cards gets its advice about a sixth sooner, the pick the same._

Worth: the cap at 3,200 rounds cost the owner's 32 face-down hands +15% (on ac6822c) and The Mark's slow state (7JR7ZTZ6 a7-r22, on 8831a43) 84 → 97 s, for 1 pick moved there (unclear on the old judge's 400 rounds; not read by the new one) and none on the slow state; the timing set's hands paid +3%, and the 6 moments whose pick moved got a pick closer to the best (mean 0.69 points). Not measured: how many face-down races run past 1,024 rounds, and what a stop there would move.

What's wrong: the race spends the same rounds on near-ties whatever the hand, so the boards where a round costs most (face-down cards, gap 25) pay most for the depth. What it changes: a stop past 1,024 rounds tied to what a round costs or to how far apart the moves still in can be (a heuristic, labelled), first measured on the face-down hands both sides; the history check on `BAV_HOLDS=face_down` and the full sample, the reference on the moved picks. Kept only where no pick reads worse. Test level 1.

_Added 2026-12-26 by the outside review of 63af0f1 (the fixtures repo's `reviews/63af0f1-outside-review-evidence/`), which would go back to 1,600:_
- Compare the stop with plainly going back to 1,600. That gives up the 6 moved picks, which together read +0.74% ± 0.17 and +0.97% ± 0.18 better on the judge's own seeds: about 0.03% of a round a hand over the 129.
- The search reference takes its rounds from `compare::MAX`, so it got slower with the cap (3 fixtures 54 → 88 s). Give it a constant of its own.
- A weak lead: in 3 of the reference's listings (GA74B7U3 a5-r12, N2ELPHBR a4-r12, the fixture `blind_round_cap_near_tie_discard`) the best move had been cut by the race's budget (`SEARCH_BUDGET`) after 128 to 512 rounds, where no cap helps. On fresh rounds it read 1.1% ± 0.5, −1.0% ± 0.5 and 0.1% ± 0.3 better than the pick.

## What a play leaves Supernova, counted in Best play and judged by real growth

Where: any (`tests/history.rs`, `advise/play.rs` `judge_chain`; then `LongRun::round_worths`, `sim::RoundGoals`)

_In play: with a Supernova, playing your main hand makes it stronger for the rest of the run. Best play doesn't count that yet._

Worth: Supernova is owned on 277 of the owner's 6,533 saved states (6 of 53 runs; 102 of them hands) and 155 of the bot's (5 seeds). As built once, it moved 21 of 102 picks, not shown better (H92).

What's wrong: every judge scores what a round leaves by the code's own By Ante 8, so it can't tell whether a play is worth what the credit says. First the judge: a pick played on past this ante and scored on rounds won alone, both picks on the same draws. Then Best play, only if that judge shows the credit right. Settle first how the antes ahead are played without shops (`sim::grown_over` plays them on your board as it is). The same judge would test the other jokers' credit by Ante 8 (`joker_worth`: Green Joker, Runner).

The part and its tests: `patches/gap18-supernova-best-play-2026-12-23.patch` (applies on 33e552b; it holds fbb9ed4's change too); the 21 pairs: `reviews/the-hands-times-played-2026-12-23/`.

Also, from fbb9ed4's outside review (`reviews/fbb9ed4-outside-review-evidence/synthesis.md`). The first two were tried and moved no first pick (12 and 8 shops), so do these with the above, or alone if that is dropped:
- A Supernova on offer is read on the hands you'd play without it, where every other growing joker is measured on the board with it. Measured with it, its By Ante 8 falls by 1.7 to 6.5% in the 3 shops that show it cleanly (you own no growing joker); a perishable one doesn't read the counts. The mend is in `growths_for` and in `played_for`, which puts its own counts in.
- `LongRun::played_for` still keeps a weak Supernova on the board, which only the dropped part needed: take it out unless that part comes back.
- Nothing tests that the counts by Ante 8 are read, not those an ante ahead, nor that they come through `played_for`; the test gives both checkpoints the same numbers.
- A perishable Supernova gone by Ante 8 still has the hands counted for it, and the long run's text says they are.

Done = the 21 pairs' reading in the docs with its noise, and the part kept or dropped by it. Drop the card if the noise hides anything under 2% of a won round.

## Fix-forward after b86f4db and 2fe614a: the history judge's BETTER or WORSE on a pick that uses a consumable can be luck, two distinct seeds for a verdict, texts of H89, H91 and H114

Where: any (`history.rs` `history_judge`, `history_picks.rs`; advise.rs `use_on`, play.rs `NamedMove::read`; docs/design-history.md H89, H91, H114, docs/decisions.md D12, docs/workflow.md step 4)

_In play: nothing directly; a history check says when its BETTER or WORSE on a pick that uses a tarot may be luck, and the next judge card starts from what H91 measured, not more._

Worth: items 4 and 8 first, before a history check next leans on a pick that uses or keeps a consumable: of 41 such pairs 3 read clearly opposite at the two seeds, and of the 5 that got BETTER or WORSE 2 are clear on four fresh seeds. Evidence: `reviews/2fe614a-outside-review-evidence/synthesis.md`, and the longer text's numbers. Lines at b86f4db.

1. H91 names the cause as "the values the judge plays on"; the experiment (`patches/judge-seed-experiments-2026-12-23.patch`) changes the whole analysis seed, which also picks the joker order (`order_search`) and screens the first steps. Say in H91 and D12 that what was measured is the analysis' seed against the judged rounds' seed, and count how many of the 58 pairs change joker order by seed.
2. `BAV_JUDGE_SEEDS` takes one seed or a repeated one (history.rs:125-128), and the verdict then reads "every seed gives it". A verdict only with two distinct seeds, and `history_picks` records its seed beside its picks for the judge to check.
3. Texts. (a) "Each judge favours its own side on 32 and the other on 16" (H89) is the sign of the difference between the two judges over 51 shared pairs; alone, seed 43 favours its side 32 : 15, seed 42 25 : 21. (b) "Swapping the before and after files only flips the sign": it also rescales the gain, a share of the first named move's value, which is one of H91's two rounds-only shifts at seed 43's values: the row reads 1 shift toward 43 (F67C37FV) and 0 toward 42. (c) The Death targets on LK1JWUX3 rest on files left on a cloud VM (`lk1-42..45.json`): commit them, or say so. (d) Six more in H89, from the outside review of 8831a43; nothing to run again, no row they touch was acted on. The deck changes' row (300 → 150) also starts the target race at round 150 (`UsePrice::from`), so its 10 moved picks mix fewer rounds with other draws, and "a turned-down budget keeps every random stream" isn't so for it. "2 (both even)" for the pool's screen and "2 even" for the seed's shops: the judge said within two standard errors (−0.024 ± 0.046, +0.014 ± 0.031), not even. "It plays three times the fixed cap": it plays 400 rounds, starting past three times the cap. "As gap 1 found on 2026-11-14": that tried a stop for near-ties, not half the cap. "Not reachable by any budget turned here: the shop options step": the pool's screen rounds reach part of it (the pool's tarots). And its index line's 16% of a shop "with no pick judged worse" is the three halved together, whose picks weren't compared: each was judged alone, and H97 took none. (e) H89's follow-up on the face-down draws and the register's row for them, from the outside review of 69f3636; the verdict holds, nothing to run again. "Judged the other way round" (+10.6% ± 3.7) is the same 400 rounds at the same seed, not a second measurement: put the six fresh seeds in its place (43-45 and 101-103, all for 4's pick, about 8.5% on average: `reviews/69f3636-outside-review-evidence/`). And "2 is the 1-draw player" holds where the first draw uses no consumable, which the register's row leaves out.
4. A pick that uses a consumable on cards gets a verdict its ± can't back. The ± leaves out the luck in what its deck is worth by Ante 8 (`LongRun::use_or_keep`, 300 projected rounds): LVZ4W3KB a2-r5 reads +3.6% to −3.0% over six seeds, each ± 0.05%. Six seeds, the header's remedy, are read by the same rule, every seed clear by itself so a real loss is called less often the more seeds run. Likely fix: the mean over the seeds with the error from the spread between them (few seeds: Student's t); from two seeds print the readings and how many more it needs, no verdict. Say it in the row, workflow step 4 and D12; put H114's five verdicts right by it. Whether plain pairs need the same isn't known.
5. H114's texts. (a) 2fe614a's message lays the four verdicts not given at all six seeds to the deck's luck; at P6TPNC3T a8-r22, Ante 8's boss, no deck worth is counted: there it is item 4's rule. (b) "Both seeds use the same one first in 31" is 30, with 3 different and 25 only one (58); "27 more of those 58" means the 58 of the 77. (c) history.rs's header: "neither side's target was chosen on the values it's judged by" isn't so for a pick that keeps the consumable (15 of the 41 pairs, no lean shown).
6. A named use: (a) `use_on` takes the first of two cards alike only when no card in hand is face down, so one move can read two ways (4 of 275 saved hands). (b) Medium named on a card is judged as a seal that does nothing, instead of "?". (c) `NamedMove::read` lets "play 3 [] on 1" through.
7. `target_of` names cards by label: with an old picks file, two seeds that use a consumable on two cards alike but for one played this ante read as the same move. Compare the places.
8. A pick that keeps its consumable is judged with the use the judge would make of it; where that is a card the pick plays, it never uses it and reads far worse (H122): LK1JWUX3 a6-r14 (save 1792352000676), −22%, −30% and −31% at the three seeds where it was, −4.9% where it wasn't. Say it in the row, or read that seed "?".

Test level 1: item 4 on the readings in `reviews/judge-own-targets-2026-12-24/`, no new runs; items 2 and 6 unit tests; item 1's output under `reviews/`. The advice unchanged (snapshot).

## Best play's tarot target turns on the seed

Where: any (the history's held-tarot hands; `search_against_reference`; no game needed)

_In play: Best play's "use Death first" would put Death on the right card more often where two targets read close._

Worth: on 26 of the owner's hands where the seeds differ (the run's last boss left out), the set used is 0.32% under the best the three seeds named, 5 of 56 uses over 1% (Death's up to 3.2%), and 4 more picks find no target where another seed's is 1.2-3.8% better: most of what the seed costs a held tarot (docs/design-history.md H112, H91).

What's wrong (a hypothesis): the target search (`tarot_values`, its race at 128 rounds, the deck changes' at 300) settles one target a consumable at the analysis' seed, and Best play's race carries it as fixed. LK1JWUX3 a6-r14: Death makes the 8♣ a K♠ at seeds 42 and 45, the 3♥ at 43 and 44; read closely the 3♥ is 0.9% ± 0.5% better.

1. On the history's hands holding a tarot that goes on cards: the target at three seeds, and which is best. `search_against_reference` can't say that, as another target never enters it (`uses`, `targets_of`, play.rs:210-226 at b86f4db): race each close target as a move of its own on the same rounds.
2. If it pays: count the target's noise where two are close, or run more rounds there. Test level 1.

## What's left of a skip tag's jokers: the cards they take in the shop, one projection for them, the walk's eternals (gap 21)

Where: any (the code; the owner's saved blind selects with a joker tag)

_In play: skip-or-play leans a little too far to playing the Big Blind while you hold a joker tag and have money for more._

Worth: (h) is the largest. At most, skip over play rises ×1.01 in the median of the owner's 19 Big Blind selects with a joker tag held and ×1.11 of the bot's 15, one verdict moved (`reviews/skip-tag-jokers-2026-12-23/bound.tsv`). The rest: not measured.

- (h) A tag's jokers come on top of a full shop: the walk's first shop still draws every card, though they take some of them. Tell the walk how many, on both sides.
- (b) A Negative Tag's joker isn't on this ante's walks (`skip_on_board`, `play_on_board`), where a Foil's is; of several tags' jokers only the first is.
- (c) On the shops' walks a tag's joker can always be sold, an eternal too (`made_pick`), so a skip reads high; by Ante 8 several eternal ones are each charged as your first (`slot_held`'s `more`).
- (d) What a tag's joker sells for leaves out a discount held (Clearance Sale). A Buffoon Tag's second pick is a flat $2.50. An Invisible Joker among them frees its slot at once when sold there (`made_pick`'s `locks`).
- (e) Past the money's cap a pool joker's own value is the first long run's (`pool_own`), the plans, the editions and what your joker in its place is worth (`TagFinds::over_kept`) the second's.
- (f) In a shop the jokers of the tags you hold aren't in this ante's chances, and the page says so. Goes with (b) of "Anaglyph Deck: the rest of what its tags do".
- (g) This ante's boss counts the best of the tags' jokers that come, where you could keep several, and after the Small Blind only the first shop's.
- (i) At this ante's boss a Negative's joker that got through under 3 wins in your weakest joker's place counts as a typical find at most (`Scores::before_edition`), so beside a strong weakest joker a good one reads low: tell its chance beside your whole row (H128).
- (a) No wrong value known: `LongRun::finds_score` repeats `long_of_pair`'s path for several stand-ins: one projection for n jokers. Not beside a claim on `project_with`.

Test level 1: snapshots, the owner's joker-tag selects old against new (docs/design-history.md H99).

## Fix-forward after 7f53362: a Negative Tag read wrong beside a Juggler or an Abstract Joker you own (gap 21)

Where: any (`crates/core/src/advise.rs`: skip-or-play's `scores_there`, `edition_now`, the Buffoon Tag; `value.rs`: `finds_score`)

Not beside "What's left of a skip tag's jokers" or "Your board's baseline on a full row holds a typical find past the slots".

_In play: with every joker slot full, skipping for a Negative Tag looks a little worse than it is when you own an Abstract Joker, or when the joker you'd sell is a Juggler._

Worth: small on saved games. 55 saved selects (12 the owner's) have a Negative Tag, on offer or held, on a full row with a joker to sell. On the 25 of them run with both fixes no verdict moves: item 1 moves none, item 2 two, ×1.006 and ×1.011. On small made-up rows it's 6 points of the chance through the ante (item 1) and a first Negative's ×1.25 for ×1.52 By Ante 8 (item 2); a verdict turned by either: none seen. Report, runs and the fixes behind a switch: `reviews/7f53362-outside-review-evidence/`. Lines at 7f53362.

1. `find_there` (advise.rs:4305) takes your joker off the board but not its hand size, hands and discards off the round, as `Ctx::odds` does for the pool's jokers: `apply_mods(&sp.start, &[], &[the joker])`. The same in `edition_now` (:4283) for a Foil, Holographic or Polychrome, where it is smaller (a Foil with Juggler 94.3% for 95.9%). Test: an eternal Joker and a Juggler in two slots, and a Stuntman (the other way).
2. `finds_score(&[])` (value.rs:1826) puts a ×1 stand-in on the full row, and Abstract Joker, Swashbuckler and the like count it, so the first Negative doesn't get what it adds to them. Leave the option out instead of a blank one (`fill_later`). Test: `TagFinds::one_more` with Abstract Joker on the row, first and second Negative.
3. A Buffoon Tag on a full row with nothing to sell still pays its picks' sale (:4412): two packs ×1.31 By Ante 8 for nothing, at $4. None of the 18 saved selects with such a row has the tag.
4. `SKIP_NOTE` says "the one sale chosen before the joker is seen": true of the pool's quick screen only; the 12 jokers simulated in full each replace the one best for them (docs/design-history.md H128, "Left").

Test level 1: the snapshot, and the 28 selects old against new. Done = 1 to 4 done.

## Fix-forward after 69fb3b5: a tag's rental read cheaper than a plain joker, four slow tests, a note on a joker with no place (gap 21)

Where: any (`crates/core/src/advise.rs`: skip-or-play's `rent_long`, `offer_longs`, the tag tests; the bot's saved shops named below)

Not beside "What's left of a skip tag's jokers".

_In play: at Gold Stake late in a run, the chance that a Rare, Uncommon or edition Tag's free joker comes as a rental makes skipping for it look a little better, not worse._

Worth: item 1 on a probe: skip's By Ante 8 ×1.2431 at Orange Stake, ×1.2550 at Gold. Item 2: 478 s of tests. The rest small. Reports: `reviews/69fb3b5-outside-review-evidence/`. Lines at 70f59f1.

1. `rent_long` (:4174) divides a rental bought at $1 by a plain joker at its full price, though the tag makes both free (card.lua `Card:set_cost`): measure both at the price `pool_own` reads. `made`'s `held_money` has the same split, and its cost leaves out the edition's extra.
2. The commit's four whole-analysis tests take 234, 139, 41 and 64 s (and H128's `a_skip_tag_on_a_full_row_counts_what_beats_the_joker_you_can_sell` about 40 s on a cloud VM): move what a helper can show to helper-level tests, keep one or two.
3. `offer_longs` (:2649): a perishable on offer with no place gets no By Ante 8, yet a perishable Gros Michel there still gets its Cavendish note: skip it where `long_mult` is `None`. About 24 of the bot's shops reach the path (BAVANG22-4 `a5-r9-041-shop.jkr`, BAVANG22-9 `a6-r12-072-shop.jkr`): run them 69fb3b5~1 against new.
4. `with_the_small_blind_on_offer_both_sides_get_your_tags_joker` never asserts a held Rare Tag with Charm's pack above the held Rare alone: add it.
5. Text: advise.rs:4191 says a Double Tag not copying a Double is "not read in the Lua here" (it has been); `takes` names one edition for several Rare or Uncommon copies; `SKIP_NOTE` doesn't say the shop's own Buffoon Packs read plain jokers.
6. In a shop the pool's jokers are read with `after = first_shop(run)` (0), skip-or-play's `sold` with `.max(1)`: with an Invisible Joker one round from its copy as your weakest, `pool_own` and `finds_score` take off different jokers.

Test level 1: the snapshot. Done = 1 to 5 done, 6 done or said in gap 21.

## Every tarot and spectral that goes on cards is raced for its targets in every shop

Where: any (a profile and the shop check on saved shops; no game needed)

_In play: a shop's advice could come up to a fifth sooner, if a cheaper way to value the tarots you aren't offered moves no pick._

Worth: the tarots and spectrals (`tarot_values`) are 27% of the timing set's shops; 67% of that is the pool's that go on cards, which no option takes as its own value, each raced for its targets on one sampled hand: about a fifth of a shop (18%, before what a cheaper way costs). On ten rich shops valued twice the second valuation was 138 of 395 s: these tarots and spectrals again 43 s, the "saves" step again 35 s (their By Ante 8 is part of it, not split), the full-row sale's pool again 31 s (on 4 of the ten). Halving the race's cap or first batch saved only 4-5% (docs/design-history.md H89, "The shop options step"). What the pool's values move in the picks: not measured.

What's wrong: every tarot and spectral the game can offer is valued in every shop, for packs, what money buys (`value::Spending`), The Emperor and the tags' packs. First what those values move: the shop check on the 144 judge shops with them from a cheaper estimate (one race per kind of effect, or a target picked by a rule and its odds alone; the previous shop's is "A shop's later screens"' card, and a saved shop has none). A pick that moves to or from one the judge can't play needs its own verdict. Then take whichever moves no pick judged worse. For the second valuation, reading the first's is an estimate too, never the same values: it runs only where your jokers' keep-or-let-go differs (`same_fates`), and every race is played on the board that leaves, so it needs the same check. The money a deck earns (`deck_income`) is about a fifth of the races' time, another place to save. Test level 1.

## Fix-forward after ba61986: a sampled hand's size from the round it stands for, and what the typical hand's text gets wrong (gaps 4 and 12)

Where: any (the owner's saves named below; the parity tier for item 2)

_In play: under The Manacle, or with a Juggle Tag used, "use The Chariot now or keep it" imagines later hands of the usual size, not of the round you're in. Nothing seen so far where that costs you._

Worth: small. Item 1: 5 of the owner's 6,533 states, 1 first move changed (EH6FFRAK a4-r10), which the seed alone changes too. Item 2: Obelisk is owned in 63, none with a hidden hand ever played. Item 4: Card Sharp in 933; no top pick of 184 shops moved. Lines at b025e77.

1. `kept_decks` (advise.rs:7759) deals a held tarot's later hands at `run.hand_size`: use this round's (`RunState::round_hand_size()`) while it has hands left, then the next round's; at a blind select `hands_of` (:7650) the size the next round starts with (`Board::at_blind_set`; also on "What's left of gap 12"). One place that gives the size.
2. A hidden hand type is shown once played (state_events.lua `G.FUNCS.evaluate_play`), and Obelisk counts only the types shown; nothing sets `Level::visible` after a play (a Flush Five, then Four of a Kind: 700, by the game's rule 840). Fix in `make_pass` (score.rs:2945, kept by `after_hand`), with a test.
4. Card Sharp reads too high (sim.rs `typical_hands_detail`): each hand is chosen with its ×3 already counted. Its error against the simulated rounds, chosen on the round's first board and as committed: 0.060 and 0.089, 0.071 and 0.095, 0.072 and 0.117. H93 has why it was kept. Take the closer one, or say it in the register row. `reviews/b4cb593-outside-review-evidence/`.
5. "Loyalty Card pays on one hand in six, whatever its count is now" holds at whole cycles only: a deal count that is one, or say it.
6. Text: the register row "Typical hands" should also name Banner (×1.65, the rounds ×0.99), Blue Joker (×1.88, ×1.53) and Burglar (×1.02, ×0.86) as reading high when offered. H93: the owned gain is mostly 4 Loyalty Card rows on 2 seeds, and the held-cards row counts Loyalty Card's turn the older way.

Test level 1: a test an item, `patches/typical-hands-probe-2026-12-23.patch` again for item 4, Best play old against new on item 1's 5 states at seeds 42-46. Done = 1 fixed, or gap 4 says why not; 2 fixed; Card Sharp no further from the rounds than before aa46454, or H93 says why not; the texts right.

## Fix-forward after 390a87b: the spectrals' new cards are never Stones, and a Stone is matched by what you can see of it (gap 24)

Where: any (`crates/core/src/advise.rs`, `model.rs`, `whatif.rs`, `crates/cli/src/main.rs`; no game needed)

_In play: Familiar, Grim and Incantation are valued on the cards the game can really give; a tarot or spectral named for one of two Stones means the right one._

Worth: small. Of 16,868 saved states item 1 is in 42 (12 the owner's), item 2 in at most 126, item 4 in 29; 3 and 5 are commands typed by hand. How far any moves a pick: not measured. Lines at 390a87b.

1. `random_card` (advise.rs:7381) draws a Stone one time in eight; the game takes `m_stone` out of that pool (card.lua `Card:use_consumeable`, `cen_pool`): one of the other seven.
2. `Card::same_kind` leaves out a bonus and The Pillar's mark but compares rank and suit, so two Stones you can tell apart match each other (`tarot_values`' `hand_idx`, `whatif --remove-cards`), and one The Tower makes in a simulated round doesn't match your others (`RoundGoals::played_shift`, `seen_gain`). Look for the card itself first (`order_eq`), then its kind, any two Stones being of one kind. Don't blank The Tower's front: you saw that card, and Vampire can strip it.
3. `score --hand` without `--golden`: with Vampire the trace names a Stone's hidden front and counts it. Hide the fronts there; `--golden` and `state --json` keep the save's.
4. `STONE_NOTE` is left out where the only Stone is in the open pack, and `whatif` never says it. The register's row on the stripped front should say that a play counts as a sure win on that Ace of Spades.
5. `Card::parse` refuses `Stone`: read it as the hidden one (`Card::stone`).

Test level 1: a test each, the snapshot with every move explained (item 1 moves `pack_hex_pays_nothing`), the shop check on item 1's 42 states. Done = the five fixed or, for one not worth its code, said in gap 24.

## Fix-forward after 82f7c1c: the shop judge never opens a pack after an option, so a pack against a joker leans to the pack (gaps 17 and 23)

Where: any (`crates/core/tests/shop_playon.rs`; the judge shops and the main PC's judge cache)

_In play: nothing directly. The shop judge, which says whether a change to the shop advice was better, can lean toward a pack whenever a pack is set against a joker or a reroll, and doesn't say so._

Worth: 5 of the 24 moves in the main PC's judge cache set a pack against a joker or a reroll; how far the lean moves them: not measured. Evidence: `reviews/82f7c1c-outside-review-evidence/`. Lines at 82f7c1c.

1. After an option the rest of the shop (`shop`, `Visit::Rest`, shop_playon.rs:1811-1857) buys jokers and rerolls but never opens a pack, and nothing says whether a verdict goes by that or by walking out. Choose on I6XKKH65 a2-r3 and P4NKP4S7 a3-r8 (Arcana Pack $4 against Turtle Bean $6, $20 held), and say it in gap 17: either an order question where the money pays, A then B against B then A, and walking out for moves to or from leaving; or walk-out for every move with a pack on one side.
2. I6XKKH65 a2-r3, the owner's pair: +0.001 ± 0.044 rests on one trial; without it −0.035 ± 0.026. H111 and gap 17 read it as even: say it leans to the pack but for one trial.
3. docs/design.md gap 23 gives that pair over the pack as +0.019 ± 0.045, from before 82f7c1c: use gap 17's +0.048 ± 0.041.
4. Counts: the cache holds 24 distinct moves, 9 to or from leaving, 10 on the judge shops with 3 to or from leaving; H111 and gap 17 say 26, 10 and 11. H111's 9 states and P4NKP4S7 ran on a draft judge never pushed (66b3523): say so.
5. Small, in no saved shop: a Judgement or Wraith on a full row can sell a Chaos the Clown whose reroll is used and draw another in one step (`Here::row_now` gives no free reroll where the game does); `Judge::there` leaves out an open Buffoon Pack's jokers, which the game won't deal again; `BAV_PLAYON_LEGS` prints 0 rerolls for `money`.
6. The judge doesn't pay an Investment Tag you hold at the boss's cash-out, which the advice counts (H122). BLZMQ7NJ a3-r7, three held: Arcana → Celestial Pack −0.072 ± 0.031 without it, +0.033 ± 0.034 with it. Ten lines: `patches/gap39k-2026-12-25/judge-held-tags-70f59f1.patch`.

The judge only. Test level 1: a test for item 1's reading; its two shops at 12 trials, old against new. Done = 1 measured and decided; 2 to 4 in the docs; 5 and 6 fixed or said in the module's doc.

## Fix-forward after 20a43c7: the Meteor Tag's second hand without a test, and two verdicts in H90 that don't hold (gaps 12 and 21)

Where: any (`crates/core/src/advise.rs` the `tag_meteor` arm, `archetype_outlook`, `run_mix`; docs/design-history.md H90)

_In play: nothing today. It keeps a later change from quietly breaking what a Meteor Tag is worth before a boss that wants another hand._

Worth: small. The Meteor Tag's two hands differ on 3 of 29 saved blind selects that offer it; the rest are texts and a tidy-up. Evidence: the fixtures repo's `reviews/20a43c7-outside-review-evidence/`.

1. The Meteor Tag reads its pack on two hands, this ante's boss's and the run's, and no test fails if it reads one. H90 names FIPKWV7K a2-r4 as the only saved state with two, where the second changes nothing (the ante is safe). The bot's have two more: BAVANG16-5 `a5-r8-038-blind` (The Manacle; the skip gets through the ante 23.9%, 16.1% on one hand) and BAVANG05-8 `a4-r9-033-blind` (The Window; 40.9% and 41.9%). Make the first a fixture or a unit test that fails on one hand, and have docs/design.md's row "Tags, packs and made jokers" say both picks can count.
2. H90 says 2 of the 12 moved hands were judged better, by H89's judge at the picks' own seed. By H91's (seeds 44 and 45, on 20a43c7) EH6FFRAK a3-r6 is a tie (−0.01% and −0.04%, ± 0.04%) and FHEJG3QR a2-r4 (1791730248027) unclear (−0.35% and +1.83%, ± 0.00%); all 12 read 0 better, 0 worse, 3 tied, 9 unclear. So the hands in a blind show no gain and no harm; what stands for the change is its reason (a boss is met once) and one open pack (F67C37FV a7-r18, +0.044 ± 0.015). Say so in H90.
3. H90's $60 row (5.42 levels, 23,653; 5.30, 23,267 after $10) is off by its probe, which kept the $22 board's walk: 5.52, 23,963 and 5.40, 23,575, still ×0.984.
4. The style outlook (`archetype_outlook`) compares styles two antes ahead but takes yours from `hand_mix`, this ante's boss with its rule. The page no longer shows it; an LLM player's text does (`tools/agent_play.py`, "(yours)"). Give it `run_mix`, or drop the mark.
5. `run_mix` plays 200 rounds that repeat `hand_mix`'s where the boss changes nothing (118 of 854 scanned shops, 76 of them at The Tooth, The Serpent, The Ox and final bosses; The Serpent changes the round since H127, so its share no longer counts): reuse it there if it stays one line.

Test level 1, the advice unchanged (snapshot). Done = 1 pinned by a test that fails on one hand, 2 and 3 in H90, 4 and 5 done or dropped.

## Fix-forward after 41f5f49: the count that says a pool joker helps has no test (gap 7)

Where: any (`crates/core/src/advise.rs` `measured_p`, `Candidate::sims`, the test `a_pool_joker_that_does_nothing_reads_your_own_chance`; `advise/value.rs` `Kept::of`; docs/design-history.md H120)

_In play: nothing today. It keeps a later change from quietly making the advice deaf to jokers that win the next boss 5-15% of the time._

Worth: small. With the old count put back, values move on 21 of 29 fixtures and one first pick, a tie, and no test fails. Evidence: the fixtures repo's `reviews/41f5f49-outside-review-evidence/` (`old-count-back.patch` puts it back).

1. A pool joker counts as help from 3 wins in the rounds it was played on (`Ctx::rounds_on`: 60 at the next ante's boss, so 5%). Put `spec_rounds` back in `told` and `Scores::joker_ratio` (where the count sits since H128; the patch names their old places) and it's 15%, unnoticed. A test that fails on that: a screened joker between 5% and 15% at the next boss, asked of what the advice reads (`measured_p`, `Kept::of` or an option's value).
2. `a_pool_joker_that_does_nothing_reads_your_own_chance` analyses the whole pool twice to read Credit Card: ban the other jokers (`banned_keys`), if it still fails without the pairing.
3. H120: say that on the shops' ranks the 60 rounds' gain is mostly one shop's (BLZMQ7NJ a3-r7). The 13 others: 9.25 to 7.72% at the 90th percentile, but 5.79 to 6.33% root mean square. And that on the commit's own base the Standard Pack moves across "better than leaving" are one, a Mega one, not three.
4. `Candidate::sims`' comment names `spec_rounds`: `Ctx::rounds_on`. (Its other half, `jokers_boss`' round count, went with H128.)

Test level 1 (snapshot: nothing moves). Done = 1 fails with the old count, 2 to 4 done or dropped.

## Fix-forward after 43ab4fb: the split batch can stop a Colab machine that isn't its own, and a voided seed stays done (the bot's tools)

Where: any (`tools/bench_split.py` `stop_strays`, `Colab.rent`, `Split.again`; `tests/test_bench_split.py`)

_In play: nothing. A Colab notebook of the owner's own could be stopped while a batch runs._

Worth: small. 1 hasn't happened; it needs an unnamed machine of the kind the batch just asked for and didn't get: a notebook open in the browser, or one rented from another PC. An open one also takes one of the plan's two places, which is what gets the batch refused. 2 came up once, in 412d099 (BAVANG22), and its replay was run by hand. Evidence: the fixtures repo's `reviews/d0290bb-outside-review-evidence/` (`synthesis.md`, `probe.py`, `void.py`).

1. For an hour after a machine asked for never came, `stop_strays` stops every machine Colab lists without a session name ("?") of that kind. Keep the unnamed ones already there when the split asks for its machine, and never stop those. One that turns up later may be the split's own: say how sure that is before stopping it, or only report it. `test_bench_split.py` expects today's stop: change it.
2. A run marked `void` after it came home leaves its seed `done`, so a resumed batch neither plays it again nor takes in its replay, and `--status` shows the void run. Let `again` take the accepted run from `runs.jsonl`, or hand the seed out again when there is none.

Test level: `tests/test_bench_split.py`, no machine rented. Done = both cases tested, failing on today's code.

## Fix-forward after 36b74e1: the bot plays out a shop's Standard Pack behind an open pack for nothing, and two small things on what its card adds (gap 10)

Where: any (`crates/core/src/advise.rs`: `standard_at`, `bot_acts_on`, `AddedRounds`, `on_picked`'s callers, the shop ranking's walks; docs/design-history.md H119)

_In play: nothing you'd notice; the bot decides on an open pack about 2 seconds sooner when a Standard Pack is in the shop behind it._

Worth: small. 1: 214 of the advisor bot's saved open packs have one behind them (all its and the LLM runs' open packs: 1,259). 3: 3 of H119's 41 shops have this ante at under 3 wins in 100, 1 of them reads so, no pick decided by it. Evidence: the fixtures repo's `reviews/36b74e1-outside-review-evidence/` (`synthesis.md`, `probes.txt`, `probe.patch`).

1. `analyze --bot` with a pack open still plays the Standard Pack of the shop behind it, then drops the row: 1.7 to 2.0 s of 10 to 14 on three states, the same options without. Leave it out there, its By Ante 8 rounds too.
2. No test fails when the card's luck at the next boss is left out of the ranking's error (`ADDED_ROUNDS` in the next ante's part): `a_standard_pack_is_an_option_and_its_card_is_played_at_the_rounds_ahead` is satisfied by this ante's. Ask for each.
3. For the finds in this ante's shops the pack's strength is read off its chance (`Scores::ratio_for`): your board's on its own rounds plus what the card adds on others. On BAVANG24-14 a2-r3 at 100 simulations your board won none of its rounds, and the pack read ×1.16; at 1,000 it reads ×1.11. That is worth 0.3 points of rank and no pick. Read both chances on the same rounds.
   A lead, not a fault shown: the card's average score there is only ×1.04, and with that leaving is first at 100 simulations (not at 300 or 1,000). Every option told by its chance is read so (H119's pack like a joker), so which of the two a find should be multiplied by is a question for all of them.

Test level 1. Done = 1 with `tests/bot_mode.rs` still the same, 2 and 3 with a test that fails today.

## Fix-forward after a37dcff: the blinds played for a Loyalty Card's count aren't set as the game sets them (gap 28)

Where: any (`crates/core/src/sim.rs` `board_in_round`; `advise.rs` `blinds_before`, `Ctx::next_bosses`, `reroll_into`; `advise/value.rs` `Ahead::boss_runs`; docs/design-history.md H117)

_In play: with a Loyalty Card, how strong your board reads at a later boss can be a few hands of its count off._

Worth: small. Putting the debuffs back moved no shown chance and no Best play pick on the 6 saved hands where it applies (2 seeds, all at 99% or more there); no saved state holds a Loyalty Card with a Juggle Tag, Ancient Joker or The Idol. Evidence: the fixtures repo's `reviews/a37dcff-outside-review-evidence/` (`probe.patch` switches 1 (a), 1 (d) and 2).

1. `board_in_round` plays each blind before the round on a copy of that round's own start, so:
   (a) the boss in play has none of its cards debuffed (A7LD1T91 a6-r17, The Head: 0 of 55 where it is 13);
   (b) `Ctx::next_bosses` clears `played_this_ante` first, so The Pillar this ante debuffs nothing either;
   (c) the Juggle Tags meant for the round also enlarge the hand in the blinds before it, and the ones you hold aren't on the next blind. Since 1863504 the play side that skips the Big Blind next reads it so too;
   (d) from the second blind on, Ancient Joker's suit and The Idol's card stay today's (`draw_round_targets`).
   (e) for a Standard Pack's card (`added_card_rounds`) the deck comes in a set order, and each blind before is dealt that same order instead of a fresh shuffle: on 4 of the owner's shops it moved the pack by 0.3 points at most and no pick (`reviews/36b74e1-outside-review-evidence/`).
2. `Ahead::boss_runs` sizes the shops' find on the boss at the count now, though the chance it is sized to has the blinds between counted. H117 names the Big Blind only; it is so in the Small Blind and in skip-or-play too.
3. Speed: `next_bosses` and `reroll_into` play the same blinds before on the same seeds again for each boss. Work the counts out once for a board and its blinds. On states with the card, the commit against its parent on the main PC: three shops 123.8 to 146.2 s (+18%, one 19 to 30 s), four hands +4%. How much of it this repeat is wasn't profiled.

Not worth starting beside gap 28's chain, which replaces `sim::Later`: if that is built first, drop this. Test level 1. Done = 1 with a test each that fails today, 2 fixed or said in H117, 3 timed with `tools/timing.py` on states with the card.

## Fix-forward after 1863504: Throwback's skips left out at the next boss when you skip the Big Blind too, and a skip's error read on the wrong rounds (gap 39)

Where: any (`crates/core/src/advise.rs` skip-or-play: `skip_spec`, `big_skipped`, `next_with`, `juggles_decide`, `kept`; docs/design-history.md H126, docs/design.md's tags register row)

Not beside the other skip cards.

_In play: with a Throwback, "Skip both blinds" can look much better than playing the Small and skipping the Big, when the two are close._

Worth: small in count. Of the 34 saved selects with Juggle Tags only BLZMQ7NJ Ante 6 (the owner's) holds a Throwback; there playing reads 4 to 5 times too low on two seeds of three, and "skip both" turns to "close" on one. 2 and 3 moved no saved verdict at 100 rounds. Evidence: the fixtures repo's `reviews/1863504-outside-review-evidence/` (`probe.patch` has 1 to 3 behind switches, `runs.tsv` the numbers).

1. At the next ante's boss, chance and strength, count the skips each line makes: two skipping both, one playing the Small and skipping the Big (today one and none). Then correct H126's BLZMQ7NJ row and "its lead is the next boss's, by Throwback".
2. At the Big Blind with Juggle Tags held (or a Throwback), the boss's simulation with them gives the chance, but the error reads the rounds without them, so it is wrong: mostly too small, by up to 4 times, and 0 where your board never wins. Keep that simulation's rounds; `juggles_decide` then tells the skip from playing and from the same skip without the tags each on its own paired error. Part of (a1) in "What's left of gap 39".
3. Playing the Small and skipping the Big leaves out the last shop before the next ante's boss, not the Big's; and playing every blind still credits your Double Tags with copying the Big's tag. No value moved by more than about 3%: fix with 1, or say so in H126.

Test level 1. Done = a test for 1 and one for 2 that fail today, 3 fixed or said.

## Fix-forward after 2c16560: an Investment Tag's $25 adds half as much by Ante 8 when you skip the Small Blind for it as when you skip the Big (gap 39)

Where: any (`crates/core/src/advise/value.rs`: `LongRun::walk`, `LongRun::fill_later`, `Spending::factor_rows`, `next_boss_ends`; docs/design-history.md H122, docs/design.md's register row on the finds bought by Ante 8)

Not beside the other skip cards.

_In play: skipping the Small Blind for an Investment Tag reads less good than it is, and the page can say "×1.08 by Ante 8" for a skip whose tag gives nothing there._

Worth: an Investment Tag was on offer at the Small Blind in 9 of the owner's 471 saved blind selects with a choice (8 seeds) and 22 of the bot's 1,572 (4 seeds), repeats counted, and held at the Big Blind on 6 and 15. 1 moves a Small skip's lead by about 4%; of 8 selects run it turned one verdict, already at the edge of close, and none of the first picks of 6 shops with a tag held. 2 moved values by up to 5% and no pick. Evidence: the fixtures repo's `reviews/2c16560-outside-review-evidence/` (`synthesis.md`, `probes.txt`; `probe.patch` has 1, 2 and 3's To the Moon behind switches).

1. The walk gives the tag's money only the room left below the interest line after the ante's cash-outs so far, before the finds are bought from them: by the third blind it can be none. Give it the room money in hand gets (the line less what the walk starts from), one line (`M1`). Don't pay the whole sum before the finds (tried and dropped, H122): `a_held_investment_tags_money_is_on_every_walk_and_a_second_one_adds_less`, which holds that money at the boss is never worth more than now, passes with it. New test: $25 at the boss from the Small Blind is worth nearly what it is from the Big.
2. Past the planet-level cap the tag's money also buys packs in the shops before the boss, on money not paid yet: pay them out of it, in the shops after (`M3`). Read, not run: with a blind behind (`Gain::blinds_behind`) `ratio_later` still pays it a shop late, on both sides.
3. Small, in no saved shop or choice: a To the Moon bought or sold with a tag held loses or doubles a few dollars of its interest at the boss (`one_off.over`, `M4`); at the cash-out after Ante 8's boss a held tag still counts, and after Ante 7's its part below the line is halved.

Test level 1: the fixtures' snapshot, H122's selects and its shops and packs with a tag held, old against new. Done = 1 with its test, 2 fixed or said in H122, 3 fixed or dropped.

## What's left of gap 24: the card a Stone turns back into

Where: any (the owner's saved states)

Worth: a Stone in hand with a tarot held or in the open pack that would take it off: 35 of 15,643 saved states (28 the owner's, on 5 seeds); a Stone in the deck and such a tarot held or on offer: 201 more. None with a Vampire owned or on offer. How far a pick moves: not measured.

A tarot that would turn a Stone into another card isn't put on it, though a player who made that Stone with The Tower knows what comes back. docs/design.md gap 24, "Left", has what building it needs: read `sort_id`, value an unknown front over what it could be; look-alike Stones, Marble Joker's random ones, a history that lost the card.

Changes the advice (tarots on a Stone; Vampire's strip in the simulated round): step 4's snapshot, and the history and shop checks on the states above.

## A shop card that goes on cards, listed with no consumable slot free to buy it into

Where: any (the advice's shop rows, on saved shops)

_In play: with your consumable slots full, the page ranks a tarot the game won't sell you._

Worth: 20 of 9,842 saved shop and pack states, in 8 of 270 run folders; where the advice was kept it stood 3rd to 8th, never first. The bot fills its slots more often since d816bc2: how much, not measured.

With the slots full the game doesn't sell you a tarot or spectral that goes on cards (button_callbacks.lua `G.FUNCS.check_for_buy_space`), nor can you use it from the shop (it needs a hand, `engine::consumable::needs_hand`). The advice lists it priced and ranked as if you could, and doesn't say so, where The Fool's row does. The shop judge turns such a buy down.

`shop_options`' shop tarots say "needs a free consumable slot" and don't rank above leaving, or are priced with the use or sale of a held card that frees one. Test level 1. Done = no shop row offers a card the game won't sell you without saying what it needs.

## What's left of gap 8: Ceremonial Dagger's and Madness's destroyed jokers, Fortune Teller, Hiker, Glass Joker, Caino

Where: any (the parity tier: `Board::setting_blind`)

_In play: Ceremonial Dagger and Madness destroy your other jokers and grow by it. The advice doesn't count the jokers you lose to them, and the Dagger, Fortune Teller and a few others are valued as if they never grew again._

Before using this card's Dagger, Glass or Glass Joker numbers: "Fix-forward after 1ae0ad1" corrects some of them.

Worth (docs/design-history.md H85):
- *The Dagger's growth* can move first picks; whether for the better isn't known. As valued now it is 4th to 10th in all 10 shop visits that offered one, though the owner bought it in 4 of their 7; set to +6 Mult (about what theirs had by the next ante) it is first in 1, at +12 in 5, three of them the owner's buys. On the owner's 17 visits with one owned that grew, the first pick moves in 3.
- *Fortune Teller's* moves no first pick in 22 offers; one owned (217 of the owner's states on 4 seeds) isn't measured.
- *Madness's* growth and loss moved 8 of 46 (2 better, 1 worse, 3 even, 2 on lost boards); the worse one came from counting growth to Ante 8 for one on offer.
- Not measured: Hiker (on offer in 47 states, never owned), Glass Joker, Caino.

A lead cheaper than the whole: only Madness's loss, for what is bought beside one owned and for one bought onto a full row (A7LD1T91 a6-r16): `patches/gap8-madness-2026-12-22.patch`, and in its `.txt` what the review found wrong with it. For the Dagger a fix's worth needs a judge that plays it: step 3 first, then the probe's shops judged.

1. A joker's loss measured over the growth runs' rounds (`sim::grown_over`) for every joker, not a formula for one.
2. Madness's step in `setting_blind` from the patch, the joker it takes chosen by the joker, not by its place in the row.
3. The Dagger's step, its hold in `PLACE_UNMODELLED` lifted, the order search scoring each order on the board `Board::at_blind_set` returns.
4. The bosses' odds on the row the blinds before them leave: gap 28's chain, parked, or named as not counted.

Changes the engine and the valuation; test level 1 and the parity tier (its `SETTING_BLIND` group).

## The calibration log counts a blind as lost when the page sees another run

Where: any (code and a test; the owner's log is in the data repo too)

_In play: nothing changes on the page; its record of how often a shown chance came true counts some won blinds as lost._

Worth: 4 of the log's 24 losses, 3 of them among its 4 losses at 99% and over, so its top band reads worse than it is. No pick moves.

What's wrong: `calibration.rs` `Tracker::observe` closes every open blind as lost when the state it's given is another run or none. LVZ4W3KB-1-Boss, 7JR7ZTZ6-7-Big and 35K1TYBU-3-Small went on; in doubt too IBGHV1IW-2-Boss and 892GTHNB-5-Small. Leaving such a blind open would lose the real losses: the game deletes the save on a loss (game.lua `Game:update_game_over`), so the page sees no run then (`ui.rs`, `Error::NoRun`), and an open blind drops out of `report()`.

1. For each logged loss, the last save and what came next: does anything tell a loss from leaving to the menu or switching runs?
2. Keep won, lost (on step 1's evidence) and unresolved apart; an unresolved one closes when its run comes back; `report()` and `balatro-advisor calibration` show how many per band.
3. Each new `Prediction` says which state it was made on: three of 25 replayed blinds were logged after a discard or a consumable the matched save didn't have yet.
4. The old wrong lines corrected or left out by the reader.

Level 1: tests with a run left and returned to, another run opened in between, and a real loss (the save gone), which must still count as lost.

## A crashed LLM run resumes from its newest save, and its folder says who played it

Where: any (a synthetic folder; one short native agent resume)

_In play: nothing; a crashed LLM run goes on where it stopped._

Worth: rare. In 117 of the 256 bot folders the last save by name isn't the newest, so a crash there would resume wrongly; one of 389 runs was resumed, rightly, and only LLM runs resume.

What's wrong: `tools/botrun.py` `one_run`, `--resume` takes the last save by name, so `a4-r9-…` beats a newer `a4-r10-…`. And who played a folder is inferred afterwards from runs.jsonl (`tools/find_saves.py` `whose`), where a killed run leaves no record.

`--resume` takes the save with the highest number (find_saves.py `order`). `one_run` writes who plays into the folder at the start and at each resume (strategy, label, commit, the save it went on from), which `whose` reads first; `tools/push-data.sh` and `tools/colab_run.py` carry the file. Test: a folder past round 9, one whose ante went down, one agent run stopped past round 9 and resumed.

## A seed played twice: the second play in a history folder of its own

Where: local (the live page's history; the owner's saved games)

_In play: nothing on the page; replaying a seed keeps your two games apart in the history._

Worth: none yet (53 runs, no seed played twice). It comes up once the owner replays a seed; until then they rename the folder by hand, and a forgotten rename merges two plays.

What's wrong: the page keeps every state in `history/<seed>/` (ui.rs `keep_history`), so a replay lands in the first play's folder, and every reader takes a folder as one run (choices.rs, handlog.rs, overrides.rs, tests/history_picks.rs, `tools/status.py`). The bot already keeps a replay apart (`bot/shops/<seed>-<n>`).

`keep_history` starts `history/<seed>-<n>/` when the state is a new run of a seed already there (Ante 1's first blind select, after a later state in that folder); the readers take the seed from the save. Test: the history check and `overrides` on a seed's two plays, with the folders as they are unchanged.

## What's left of gap 37

Where: any (the Lua for each copy context; the parity tier if the engine's contexts change)

_In play: the order Blueprint and Brainstorm stand in, at the moments besides a plain hand._

Worth: small where counted: no owner board in a blind held a joker a copy acts on outside a hand, or two copies together; (d) and (l) reach no saved game. Letters keep their names; each with its numbers: the longer text.

- (a) The order at the blind's start (Riff-raff, Marble Joker, Cartomancer), the first hand drawn (Certificate), a discard (Burnt Joker, Mail-In Rebate, Faceless Joker), the round's end (Mime's held cards), leaving the shop (Perkeo).
- (b) Two copy jokers' targets searched together: one is moved at a time now (a register budget).
- (c) The copy's order is chosen by the hand's chips alone: money and a joker's growth aren't weighed, a copy's chance money (Business Card, Reserved Parking) and Space Joker's level-up aren't guarded. (c2) Where a roll is asked, floor and ceiling are averaged: use the odds.
- (d) Under The Hook the copy's order is measured on the hand without its discard, and `sim::held_value` counts held cards by that order; no discard is simulated where the draw pile is empty. Every order over every pair cost 32 min against 5.
- (e) Face-down plays show no joker order. (e2) Under Amber Acorn the jokers are valued as they sit, with no copy moves; (e3) the old in-blind joker places in `evaluate_candidate` run only there.
- Best play's order for a play (`advise/play.rs`, `jokers`):
  - (g) It is named by chips gained, so a move that changes no outcome is named where your row already wins (fixture `blind_blueprint_moved_for_the_play`), and under The Hook one that surely reaches the need, where your row only does on average, isn't. One measure on min(score, chips needed), then the chips past it, would replace today's gates.
  - (h) The first order that scores as much is named, not the fewest moves (`blind_order_found_for_the_play` moves two jokers for nothing).
  - (j) The cards' as-they-sit check runs on the analysis's joker order, not the one named.
  - (l) The play's shown score and chance, and the moves' race, are on the analysis's row, not the order named, so a sure-win play can lose the race. The history check can't see a joker order.
  - (m) Best play's shown score stops below what its own order scores, 1 of 6 plays the bot moved: Ante 2's The Mouth, Q♠ Q♦ 8♦ 2♣ shown at 420 with Green Joker, Fibonacci, Blueprint, Brainstorm, Turtle Bean; the game gives 600 (both copying Green Joker). A lead, not run: (b). The state: `~/.local/share/balatro-advisor/bot-joker-order-test/capture/a2-r5-002-hand.*` on the main PC (a fixture first).

Done = each letter measured, then fixed or closed with its number in gap 37.

## What's left of gap 27's eternal slot: a strong eternal you hold, the pool's eternals, open-pack picks

Where: any

_In play: how much an eternal joker on offer is marked down for the slot it holds for good._

Worth: the charge changed what the bot does on 24 of the 65 moments where it could; of six pairs played on, further with it on 4, a win lost on 1, level on 1, so whether it pays, and how strong it should be, is open (docs/design-history.md H113). 12 of the 412d099 batch's 25 runs ended with 3 or more eternals, all 4 wins among them. The parts below: not measured.

(a) The pool's jokers (rerolls, Buffoon Packs, the dig list, the walks' finds) are never eternal or perishable, and rentals only pay rent on the walk, though at Gold Stake a share of the game's are (common_events.lua `create_card`; H80): they likely read high there. A skip tag's joker carries the stickers already (`sticker_mix`, `LongRun::by_stickers`; 0% to 6% off skip on 37 of the owner's selects). The shop judge deals plain jokers too: it deals them with stickers first.
(b) The charge (`LongRun::slot_held`) counts every eternal you hold as filling a weak slot, so where they are among your strongest jokers one on offer is charged as a later slot than it would take (reads low). Place it among them by their own By Ante 8, which the long run has only for jokers it can sell (`sell_base`). RB51DNGQ a3-r6: Arrowhead held, Green Joker then The Tribe, which the owner bought.
(c) The second slot's weight is unsure: 1.3 in use, 1.5 on the owner's last late shops. First how many of H113's moments 1.5 moves.
(d) Open-pack picks moved 4 times (BAVANG11 a2-r3-014, BAVANG22 a2-r3-013, a2-r3-015, a3-r5-027), and the judge can't play them.
(e) A copy of an eternal (Ankh, a charged Invisible Joker) keeps the sticker (`copy_card`), uncharged and unlabelled. A Buffoon Pack's pick sells for half the pack's price (`buffoon_pick`), not its own.

The owner's word waits here: fixture `shop_splash_eternal_rental_half_renting` (BAVANG07 a2-r5), leaving above an eternal rental Splash, holds by the tie margin only, on 4 of 5 seeds (`reviews/bot-bosses-met-2026-12-25/splash-seeds.txt`): its chance at the next ante's boss still ranks it near leaving in spite of ×0.76 By Ante 8 (H120).

Test level: snapshots and the shop check.

## Vouchers the shop doesn't value say so

Where: any (the shop's voucher notes)

Worth: a label on Hieroglyph, Petroglyph, Observatory and Telescope, and on any other whose note doesn't say it's unvalued (not checked); no pick moves.

`shop_options`' notes describe these vouchers but don't say they aren't valued (`plan::apply_voucher` returns false for them, so their long run stays empty), against docs/design.md's register and CLAUDE.md's "say what the advice doesn't know". The output's notes only. Level 1: the snapshot.

## The bot at `large`: does a 30 s-sized budget everywhere play as well as no limit

Where: local (the batch's command and its row are in the vault note; step 1 runs anywhere)

Who: Astra 6.3 high preferred. The owner tries it on analysis.

_The owner's question (2026-12-03): "was it found that the 30s mode is basically more or less as good as the unlimited one?"_

Worth: a batch at `large` would take about a quarter less time (not measured).

`small` plays worse than no limit (mean ante 4.24 against 4.96; the register row "The bot's work budgets"), because the first answer it holds leaves out packs, rerolls and skip-or-play. `large` isn't the page's 30 s mode, which cuts only a blind's quick pass, so the owner's question is the blind hands' part of step 1.

1. No game: the 56 states of that register row and the 8faf446 batch's kept first-blind moments, each at `analyze --budget large` and with no limit (--sims 100 --seed 42): shops that still answer with their first ranking (`time_limit.held`), blind selects without a skip verdict, hands "not decided", and how often the pick differs. If `large` still cuts a good share of any kind, the vault note says so, no batch is run, and that kind of choice is the next card.
2. Otherwise the batch (about 11 hours): the vault note's command with `--game native --bench --budget large --max-minutes 50`, against an unlimited row on the same code.
3. The rows in the vault note and the register, and whether reruns use it.

Done = the note says whether `large` plays as well as no limit, or why the batch wasn't worth running.

## Gap 14: a joker you keep, out of every sell choice

Where: local (the live page)

Worth: not measured; the owner's two raised cases, both a joker played for its Gold sticker.

A per-joker "keep" on the page, kept with the run, that every sell choice respects as it does eternal (a shop joker replacing one, a pack's joker, the rescue list, skip-or-play's Buffoon Pack); valued only through win chance (docs/design.md gap 14). Changes the advice and the page: step 4.

## Gap 11: advise.rs's shop options, tarot valuation and outlook in modules of their own

Where: any

Worth: none to the advice; every card that touches the shop or the tarots reads less (`advise.rs` was 12,948 lines on 2026-12-05).

Move them out as Best play went to `advise/play.rs` (c7d5f19; gap 11): a pure restructuring, the snapshot unchanged. Check too the outlook's heuristics note, which still claims growth isn't projected.

## Gap 19: the card order searched where an effect reads a place

Where: any (the parity tier)

Worth: with Photograph, Hanging Chad and Joker the Flush K A A Q J scores 3,852 with the King first, 1,308 as the engine orders it (H118). Raised Fist, with two cards tied for lowest: none of the 20 best plays of each of the owner's 95 saved hands holding it (3 runs) had a better order; under The Hook 38 of 2,640 random hands did, by up to 10% (`reviews/326524b-outside-review-evidence/`). How many saved hands hold Photograph or Hanging Chad with a choice of order: not measured.

The engine proposes one order from its cards' maps (`engine/score.rs` `proposed`) and keeps it if it scores more. For each effect that reads a place, try each candidate for it, the rest by their maps. Then see whether the simulated player's flushes that start at each card (`sim::strong_plays`), which stand in for it in a big hand, are still needed (`a_big_hands_search_finds_plays_its_strongest_cards_dont_make` pins one). Step 4 and the parity tier.

## Gap 29: winning plays of equal worth shown as a tie

Where: any

Worth: how often the owner's saved blinds hold two or more plays that win on the spot: not measured.

Equal plays can leave Best play's race as "budget" rather than "equal" (`advise/compare.rs`, the budget's cut), so the page shows one as the play. Replay the gap's I6XKKH65 state at The Plant first, then the fix gap 29 names (one group, the highest score first). Changes the advice and the page's text: step 4.

## Gap 22: a joker bought or sold in a blind changes that blind's hand size and discards

Where: any

Worth: rare: the advice sells a joker in a blind only under Verdant Leaf (`advise/play.rs` `leaf_sales`). Count the saved Verdant Leaf states holding Juggler, Troubadour, Turtle Bean, Stuntman, Merry Andy or Drunkard before building.

`apply_mods` changes only the rounds ahead (`advise.rs` `odds`, `value.rs`); `leaf_sales` keeps the round's start, so the round in play keeps the old hand size and discards (gap 22). Step 4 on those states.

## Gap 9: the long run's planets for a board that wants several hands levelled

Where: any

Worth: on spread boards (B43IFPN9, hands about 30% each) a planet or Celestial Pack moves the next boss ×0.99-1.02 and ranks below leaving; where one level moves the score it ranks clearly above (at 3143be3; not measured since).

The projection values the planets of one main hand (gap 9). Step 4, the shop check on Celestial Packs and planets.

## Gap 1: Best play's search misses, the budget's early cuts

Where: any

Worth: on fixtures picks are 1% ± 0.5% below the reference's best (wall_cryptid seed 42); in the owner's blinds not measured. The owner's line on `mark_facedown_spade_kept` holds now, inside a tie.

The budget ranks moves on few rounds and can cut the best early (gap 1). `search_against_reference` before and after, judged by how close each pick is to the best (step 4); the fixture's `pending_expect` restored when it holds.

## Gap 3: random effects and DNA in the search

Where: any

Worth: not measured; the owner rated it low.

Aura's random edition as a Best play move with weights, and DNA's race on the same rounds (gap 3). First check what still holds: Aura's outcomes reach a Standard Pack's cards with a held consumable (`consumable::card_outcomes`), not shown to reach Best play's moves. Step 4.

## Green Deck's no-interest rule read in the Lua

Where: any (Balatro.exe's Lua)

Worth: none on the saved games (no Green Deck run); it settles whether the code reads the game's key.

`RunState::no_interest` reads the save's `modifiers.no_interest` and pays no interest at any rate or cap, taken from a review, not read again. Read back.lua `Back:apply_to_run` (the key Green Deck sets) and state_events.lua `G.FUNCS.evaluate_round` (the skip covers To the Moon's raised `interest_amount`); fix `save.rs` and gap 36's line if either differs. `cargo test` if the key changes.

## Gap 27: a future partner bought once seen, in the long run of a joker on offer

Where: any (bot runs: what it moves lies by Ante 8, past the next ante's boss the shop judge plays to)

_In play: Photograph on offer is worth more while Hanging Chad can still come._

Waits for the owner's word (gap 27 rated high, "very prone to heavy searching and overhead"): a few named combos against about a sixth more shop time.

Worth: on the owner's 144 judge shops a partner bought once seen moves a joker on offer past leaving on 11 of 173 offers, about 5 of them real combos (Photograph with Hanging Chad on three shops, Mime with Baron), the rest within 4%; the bot's 40 offers: none. How far a run moves: not measured. Cost: +3.9-4.5 s a shop (+6% to +23%).

What's wrong: the long run fills empty slots with stand-ins that never work with what you own, so Photograph is worth the same whether Hanging Chad can still come or not (0.93-1.12 → 1.27-1.59 with it). The change: a joker on offer (a pair's, a Buffoon Pack's too) valued with its best partner from the pool in an empty slot's place, at its chance of showing by Ante 8; partners screened cheaply first, with a margin over the best-of-many bias (1.6%). The diagnostic: `patches/gap27-partner-diag-2026-12-05.patch`.

Not stand-ins drawn from the pool: measured, the wrong model (gap 27).

1. Ask the owner's word in one question in game terms, if not given. Read gap 27's "Measured 2026-12-05" and gap 23.
2. Build the term in the one measure (`LongRun::long_of`, `long_of_pair`, `fill_slots`), the screen within the timing limit; Blueprint, Brainstorm and Baseball Card's rarity as the measurement notes.
3. Prove at level 1, and at level 3 as choices, not wins: the bot, old against new, on seeds whose shops offer Photograph, Hanging Chad, Mime or Baron (I6XKKH65, S1XKN84L, CFWUUN7H): does it buy the joker, buy the partner when a later shop shows it, and play them together?

Done = a joker that needs a partner is worth its partner's chance by Ante 8, and on the combo seeds the bot buys the pair and plays it.

## What's left of gap 23: a pair's money, perishables, three jokers, packs, the reroll after the buys

Where: any

_In play: two jokers on screen bought together, read as one choice._

Worth: a pair ranks first on 3 of 34 shops checked that show two jokers the money pays for (343 of the owner's 2,027 shop screens); each item reaches a part of those.

- (a) Neither joker of a pair is one the walk may later sell for a find (`BoardChange::added` none), so it reads low where a find would beat one.
- (b) A swap's money left (`money_after`) leaves out its sale's money.
- (c) The walk counts Chaos the Clown's free reroll even on an option that sells it (`money_value_walks`' `chaos`).
- (d) Not tried: a perishable in a pair (said `not modelled`), three jokers, a Mega Buffoon Pack's two picks, a reroll or boss reroll on Credit Card's debt, Credit Card and a joker bought on its debt as one pair, a sale before the first buy where a free slot would take it, a shop Judgement or Wraith on a full row whose sale would pay for it, an over-full row.
- (e) The reroll after the buys, and a reroll against the shop it throws away. (f) `LongRun::past_reached` counts each joker on offer, not a pair.
- (g) Unproven: `in_your_row`'s remap of the second sale where the order advice rearranges the row. (h) Heuristics: with both used up by Ante 8 the second's place is an empty slot's stand-in; two DNAs' factors multiplied.
- (i) `two_jokers_on_screen_are_one_option_bought_together` takes minutes in debug: test `pair_sims` on a built `Ctx`.
- (j) Ranked again after a pair's first buy, the second isn't always first (4 of 21 bot shops; why isn't known). The bot buys both without asking again. `reviews/2026-12-24-pair-both-jokers-evidence/`.

Test level 1 (the shop check on the states each reaches, `shop_judge` on the moved picks). Done = each fixed, or closed with its number in gap 23.

## What's left of gap 5: rolled payouts, round targets

Where: any (the parity tier only if the engine's rolled outcome changes)

_In play: the money The Magician's Lucky cards, Business Card and the like are expected to bring._

Worth: money read once on 96 rounds can be as much luck as pay (H112): Lucky on two cards read +3.6% or +26% By Ante 8 for about +18%. The Magician is on offer or held in 106 of the owner's 5,479 saved shops, packs and blinds; 43 of 99 Standard Packs hold a Gold or Lucky card or a Gold Seal. How far a pick moves: not measured.

What's wrong: a deck change's money counts only past 2 standard errors of its mean (`LongRun::deck_income`, `money_difference`), and a payout the game rolls stays under that: one Lucky card's $0.55 a round (error $0.23-0.43) mostly counts as nothing, where a Gold card's (error about $0.13) clears it. The jokers' rolled money (Business Card, Reserved Parking, a Lucky card under Lucky Cat) has the same noise.

1. On the owner's states with a Lucky card on offer or a money joker that rolls: how often the money counts as nothing, and how far counting it right moves the pick.
2. If it moves picks: (a) the engine's scoring pass adds what a roll pays at its chance beside the roll (`RoundResult`, `plain_round_cash`), the rolls that steer play unchanged; one measure for jokers and decks. (b) With a deck of another size the round's targets (Idol, Mail-In Rebate, Castle: `Board::draw_round_targets`) land on other cards than in yours: pick them through the pairing (noise, not bias).
3. Step 4, the shop check on states with a Magician, Lucky cards or a Standard Pack.

Done = a rolled payout's money counted wherever a round's money is measured, and the round targets paired, or each recorded in gap 5 as not worth it.

## What's left of gap 4: a held tarot used only where it reads clearly above keeping

Where: any (the owner's saved in-blind states)
After: What's left of gap 5: rolled payouts, round targets

_In play: "use The Magician" or "keep it" would change less often when the page works it out again._

Worth: small. Where the seeds differ, using or keeping turned on the seed for 15 of 29 tarots. A use only where it reads 1% or 2% above keeping: 7 or 5, and 0.07-0.18% less lost a call (H112, chosen after seeing those states; by run it loses less on 4 or 6 of the 15 and more on 3 or 6).

What's wrong: `pays_now` (advise/play.rs) uses at any estimate at or above keeping, on 4 later hands. First read closely the money a deck change earns (the card before it), and what the freed slot and a better deck sooner in this ante are worth, which lean to using. Then the margin, on states H112 didn't use. It amends D8. Two of one tarot held count the first's deck twice (gap 4; never seen).

## The shop judge's player buys nothing where no joker wins a round

Where: any (`crates/core/tests/shop_playon.rs`; not beside another card on it)

_In play: nothing directly; the judge's verdicts on weak boards._

Worth: with the aim changed, its player's chance through the next ante's boss rose by 0.019 ± 0.007 on average on 17 judge shops (0.27 to 0.37 and 0.03 to 0.10 on two); 5 choices told apart, not 3, no verdict turned round (docs/design-history.md H121).

What's wrong: after this ante's boss the policy aims at the next boss's chance alone (`Judge::aim_if`). Where no joker for sale wins any of its 150 rounds every gain is 0 and it buys nothing: "cap" keeps its money to the end, "spend" loses it on rerolls.

1. `patches/judge-antes-aim-2026-12-25.patch`, `BAV_PLAYON_REACH=all`: the aim is the chance + 0.2 × (1 − chance) × the share of the target reached. The 0.2 is a first guess: try others, and one that counts only where the chance is 0. "cap" buys below the interest cap only for 5 points, so scale its bar with the term. At the win ante the patch stores the raised value as this boss's chance (`next_boss_on`): store the plain one.
2. `shop_judge` before and after on saved moved picks, every changed verdict explained. Change the cache's code string (`judge_code`) first, or old verdicts are read back. Keep it if the player gets further on more shops than it falls back on and no verdict turns round without a cause.
3. Say in gap 17 from which date verdicts aren't comparable.

Done = the judge's player spends on weak boards too, or the reason it shouldn't recorded.

## The shop judge's policy reads a held joker as the rounds left it

_In play: nothing directly; the judge's verdicts on rows with growing or fading jokers._

Worth: not measured past one look: in 24 trials on three shops the policy never sold the Green Joker it bought.

What's wrong: the judge's policy (`tests/shop_playon.rs` `Judge::aim`, `with`) reads your jokers as saved and a bought one at its bought size, so on a full row it can sell a Green Joker the rounds have grown or keep a Popcorn that's used up, while the chained scoring counts what the rounds did. A Loyalty Card it finds in a later shop it reads as if bought in the first one, with the blinds between already played on it, where the scoring counts it from that shop (read in the code, how often it buys one not counted). Also not played by it: a tarot held for a better moment, a second deck change on one that destroyed or added cards; a perishable bought is kept for good.

1. With `BAV_PLAYON_LEGS`, on the 144 judge shops' moved picks and gap 28's six: how often a branch sells, or keeps past its use, a joker a round changes (`engine::CHANGE_IN_ROUND`, Popcorn, Turtle Bean). If nearly never, record it in gap 28 and close.
2. Else read a held joker at its mean state after the rounds the branch played, and judge both on those shops.

Done = how often the blind spot moves a branch, measured, and fixed where it does.

## Gap 28: blind odds, shop survival and outlook chained

Where: any

_In play: the page's odds for the blinds ahead read your jokers as they are now, though Green Joker grows and Ice Cream melts on the way there._

Parked on the owner's word (2026-12-03: "only if picks move"). Comes back when a judge shows the moved picks better, or when bot runs lose to such a misread at Antes 1-4; whether H103 meets that for the round's end alone is the next direction check's or the owner's call.

Worth:
- *Growers and what a round uses up* (Green Joker, Ice Cream): this ante's chance is off by more than 0.05 in about 11% of the owner's shops, 18% at the next ante's boss. The top pick moves outside a tie on about 1.5%, all at Antes 1-4; the judge has six such picks about even (−0.05 ± 0.12).
- *What a round's end takes* (Popcorn's Mult, a perishable's rounds): the first pick changed in 10 of 36 owner shops at Antes 1-3 with such a joker first, the judge leaning to the new picks, +1.00 ± 0.33 in all, half from one shop, none clearly worse (H103). On five Ante 7 shops of two runs lost at Ante 8 the chance at the next boss goes from 0.36-0.76 to 0.00 with it counted (H116). A perishable of yours runs out by the next ante's boss on 148 of the owner's 551 shop visits and 106 of the bot's 219. In the three Gold batches the board stood 30 points or more weaker at an ante's first shop than just before it, against the same boss, in 6 of 259 antes: 3 with a perishable run out, 2 with Gros Michel broken, 1 with Popcorn and Ice Cream a step weaker; one died there, at Ante 8 (H124).

What's wrong: Best play plays each blind ahead from the board the one before leaves (`value::Ahead`, `sim::chained_runs`); the shown blind odds, the shop's survival (`Ctx::before`, `before_of`, `BEFORE_READ_FLOOR`) and the outlook play each from your board as it is now. The shop judge chains; its policy doesn't.

1. The round's end first, by itself: each joker a round's end shrinks or debuffs (`whatif::round_end` lists them) read at the bosses ahead as it will be by then. A start: `patches/gap16-rentals-2026-12-24/fade-scratch.patch`.
2. The whole: the shop's survival and the next ante's boss on each option's board's chained runs (one measure, rule 1), then the shown odds and the outlook. It replaces `sim::Later` (H117) and `BEFORE_READ_FLOOR`; first measure how far the product of the blinds' chances is from the chained chance on `tools/shops-gap7.txt`. The Pillar's blinds stay out until gap 15's card steers the player there (M9T2ND47's Ante 2 boss 0.94 alone, 0.52 chained). The chain skips the round-end steps today. Diagnostics: `patches/gap28-*-diag-2026-12-03.patch`.
3. Time the quick and full pass; docs/workflow.md in full.

Done = the shop's survival, the next ante's boss and the shown odds read on each option's board's chained blinds, judged better, or recorded as judged no better.

## The bot at Red Deck White Stake, against balatro-engine-sim

After: Where the bot's runs end on current code

_Asked for by the owner 2026-12-03, for later: "record the numbers and maybe offer some analysis"._

Worth: the one comparison with another bot playing the real game, and a test of how often ours finishes a run on an easy stake; it hasn't played White Stake on valid code.

The numbers (github.com/Anto640/balatro-engine-sim, read 2026-12-03, Red Deck White Stake only): in the real game its self-player won 13 of 52 (25%): the number to compare against. Its simulator's 41% is on its own model of the rules. A strong human's 8 runs: 7 wins. Its leads for us: money binds (+$4 a round doubles its simulated win rate); a shaped deck is its strongest edge (a free Arcana Pack every shop at Antes 1-4: 64 → 140 wins of 160); boards valued as a set (copiers, ×Mult, retriggers) are its main open problem; early shop supply binds. White Stake has no stickers, so no rentals.

1. 25 new seeds named as a set (BAVRW01-25), --deck RED --stake WHITE, the bot as it is, no deadline. First 3 as a pilot (stop and write a bot card on errors or advice it can't follow), then the rest (several hours: say so, then start).
2. Wins and antes against their live 13 of 52. Seed by seed only where runs end and why; name where the leads above match where ours loses. Record in the bot bench paragraph.

Changes nothing (a reading); test level 3. Done = our White Stake win rate beside theirs, and where ours loses.

## The bot on the owner's own seeds: where its run leaves the owner's

After: Where the bot's runs end on current code

_Asked for by the owner 2026-12-03, for later._

Worth: mostly a goalpost reading ("as good as the owner"), not a fix. `overrides` already sets the owner's choices against the advisor's on their own states; this adds the bot's path after the first choice that differs.

1. From `~/.local/share/balatro-advisor/history/` and `tools/status.py`: every one of the owner's seeds with the deck and stake the bot plays, not picked by how far the owner got (that biases the comparison), and how it ended; one left unfinished isn't a loss.
2. The bot on those, same deck and stake, no deadline: pilot 3, then the rest (say how long first).
3. As a whole: antes and wins against the owner's finished runs. Seed by seed only at the first choice that differs on the same screen, or where screens match again on the same board and money, on seeds where one side got 2+ antes further. Record in the bot bench paragraph.

A reading; test level 3. Done = how far the bot gets on the owner's seeds against the owner, and the first differing choices where the owner went further.

## What's left of gap 26: the order search's cost on big boards, the moments it doesn't score

Where: any (the history and the timing set; no game needed)

_In play: how long a shop takes when many of your jokers care about their place._

Worth: the search was half of LK1JWUX3 a7-r16's shop (six jokers whose place matters on 570 of its boards), one of 9 such shops among the owner's 2,534; the timing set moved 0-1%. The rest is small (docs/design.md gap 26).

`order_search` (advise.rs) scores each of 64 deals at the round's first hand and its last, at the rolls' floor and, where asked, the ceiling (`FloorAsked`).
- (a) The cost with six such jokers (720 orders × 64 deals × 2-4 scorings): the last hand scored only where a joker reads what it changes, fewer deals for boards projected to Ante 8, or orders cut by what a pair of jokers can't change.
- (b) The first and last hands' equal weight moved 1 board in 829: reopen if the hands before the last grow or wear more boards.
- (c) A ×1 Hit the Road reads as order-free (`order_free`'s `no_score`) though it grows in the round.
- (d) Plays chosen in each order tried: not measured.
- (e) A board an edition lands on after it's arranged keeps its order (Wheel of Fortune on your board, Hone's or Glow Up's in `fill_slots`): build every board a card changes through `Ctx::placed`/`arranged`.
- (f) `FloorAsked` and the engine's `Asked`: one "did the pass roll" wrapper.
- (g) The search's objective was measured against the simulated rounds only on the owner's own rows (2 of 144 shops differ past a tie): measure on projected boards.
Ceremonial Dagger's boards wait on gap 8's card.

(a) first: `tools/timing.py --states` on LK1JWUX3's a5-a8 shops, then a cut that leaves every value bit for bit, or one judged by the history and shop checks. (b)-(d) only if the history shows more boards.

Done = (a) cut or recorded as not worth it; (e) fixed through the one placement step or recorded; the rest recorded or done.

## Two of one joker on offer: "as if bought" and the owner's choices tell them apart

Worth: 0 of the owner's 2,025 saved shops hold two offers sharing a joker's key (Showman's copies, a shop's joker beside an open pack's). Moves no pick: the advice reads each offer by its place.

Two readers outside the analysis find a joker option by label or key: `plan::apply` (the page's "as if bought" checkbox), so ticking the second copy plans the first one's card, and `overrides::is_choice`, so an owner's buy is graded at the first copy's row. Plan by the option's offer (`ShopOption::offer`), the page sending an id; grade a buy by the card the saves show bought. A test with two Eggs on offer, one a rental, for each. Level 1.

Done = ticking or buying either copy acts on that copy.

## Fix-forward after 1ae0ad1: test Glass Joker after the break and clarify the Glass comparisons (gaps 18 and 8)

Where: any (scratch probe and docs, no production advice change)

_In play: if a Glass card breaks, Glass Joker grows for the next hand. How much does that help win the round?_

Worth: it corrects what the docs claim from the Dagger and Glass probes, so do it before building on those numbers; no advice change.

Files: `patches/gap8-gap18-probes-2026-12-22b`. Amend H86, H85, docs/design.md and the gap 18 and 8 cards in place.
1. gj2 on 41EW553P a5-r12 applied both presets before the play (×1: the Glass A♦, 3.25% round win chance; ×1.75: the Glass 10♦, 29.88%). Withdraw the seven-point estimate for breaking the A♦; these are sensitivity readings. Build a legal synthetic row with a second hand to play: the same first hand at ×1 in both branches, the Glass kept, or removed and the joker at ×1.75; then the next hand on both with matched draws.
2. Report the two settled pairwise crossings among 15 sampled rounds; both moves end the round in those two only. For 7JR7ZTZ6 with The World tell the visible 8♣ alone (candidate 119, −2.21%) from the alternative with a face-down card (135, −2.49%): unsettled.
3. Gap 8's "Not measured" for Glass Joker: preset multipliers were tested; growth after a break wasn't.
4. The probe clones the first joker with its sale value (F67C37FV): start the added joker from its own data and recheck claims there. BLZMQ7NJ has one hand left and can't test a next hand.
5. Check the five small differences with the production comparison before claiming ties or first picks (41EW553P a4-r10, 1791559629946: positive `better_by` despite a difference below 1%).
6. Retire the "2 past" and face-down counts in the earlier gap 18 paragraph. In H85 make "had none yet" explicit: N2ELPHBR a1-r3 and a2-r5 had zero Dagger Mult.

Done = the two-branch check and the claims check pass and the docs agree.

## What's left of gap 18: the look-ahead's gate

_In play: whether the simulated player spends a spare hand on something that only pays later (a Loyalty Card's count, a Seltzer)._

Before using this card's Dagger, Glass or Glass Joker numbers: "Fix-forward after 1ae0ad1" corrects some of them.

Worth: not measured as picks moved. The owner's saved games hold 102 hands with Loyalty Card or Seltzer; the last gate change moved none of their picks.

*The gate* (sim.rs `growth_play`, `playing_on_adds`, `spare_instead`):
- (a) It looks one hand deep, so at Loyalty Card's counter 0 it stays shut where two hands more land the ×4.
- (b) The win after the play is the winning play's cards again, and any drop in a joker's numbers on it is taken as a reset, so Ice Cream's fade counts as spared: find that win by `finish_play` on the board it leaves.
- (c) Only the top play by `play_growth` is gated: rank by `playing_on_adds`.
- (d) The win after the play has no draw before it, so The Hook's discard is missed, and The Eye or The Mouth can refuse it.
- Cost: `ride_the_bus_queens_dig`'s quick pass is +25%. A play that gives up pace for growth still isn't weighed.

*What a play leaves that isn't counted:*
- (e) Yorick's count by Ante 8 is linear over its turn (gap 13; 12 saved states, 1 run).
- (f) A scored Glass card's break (1 time in 4; a median 0.4% By Ante 8, at most 2.1%), Vampire's stripping. Counted, a move scoring none leads past the 1% tie margin in 2 of 15 rounds; Glass Joker owned, one break lifts the blinds after the round, which Best play doesn't count (H86). The step: a roll in the hand's pass (`Rolls::chance`), the cards destroyed carried in `Outcome` to `Board::after_hand`, agreeing with `glass_presence`; the parity tier's `GLASS` group then goes.
- (g) Obelisk's hands played aren't carried to Ante 8 or counted for a play; which hand leads is a threshold, so it needs the runs' own leads apart. 63 owner states, 2 runs. One in the bot's (BAVANG02 on e5a7232, lost at Ante 8's Verdant Leaf): Obelisk at ×5.2 with Brainstorm copying it, but six hands tied at 8 plays (High Card, Pair, Straight, Straight Flush; Flush and Two Pair joined them at the Big Blind), so any of them would reset it, and the boss's Straight did. The boss's own chance read 0.18 before the Big (`a8-r18-104`), 0.07 after (`a8-r19-106`); whether the tie is why is not tested.
- (h) A Supernova the shop could still offer is read on today's count, and says so.
- (i) Best play's quick pass counts no shop ahead, so a joker's change can read far too much in this ante's blinds ahead: a play for Supernova +157% against +9% on the full pass; Ride the Bus's +1 Mult 25% against 10% (GA74B7U3 a5-r12); Obelisk on FHEJG3QR a3-r5 (H114). How often: not measured.
- (j) Growth bought with win chance: GA74B7U3 a6-r16 (4.5 to 4.9 points) and Q84UC3NR a3-r7 (3.9, quick pass), of 40 hands at risk (H107). Whether it pays back: play both moves on through the next ante's boss.

Test level 1: snapshot, the history check on the jokers it reaches (`BAV_HOLDS` by key, `BAV_SAMPLE=0`), the shop check on shops holding a counted joker.

## Gap 13's horizon at the win ante's boss: a win that ends the run worth only the win

_In play: at Ante 8's boss, which joker a Verdant Leaf sale should cost, and whether a hand is saved for money you'll never use._

Worth: 53 of the owner's 2,347 in-blind states (Amber Acorn 17, Cerulean Bell 16, Verdant Leaf 17, Crimson Heart 3); how far a pick moves: not measured.

What's wrong: winning there wins the run, but the round's goals (`LongRun::round_goals`: a dollar, a planet, a card drawn, the jokers' long parts) still value what a win leaves. At Verdant Leaf a grower is charged its long-run worth when sold, another joker nothing. The sale's money is left out by a special case (`sim::leaf_sale`, `play.rs` `leaf_sales`), gap 15's bend of rule 1; a held tarot's deck counts nothing there by `run_ends_here`. The long run's main hand is read without that boss's rule (`run_mix`, H90), though no ante follows it: 2BTAA2XK a8-r21 levels Pair, where Two Pair scores most at Verdant Leaf (28% of the points). With the boss's hand the first four options kept their order, values By Ante 8 moved by up to 3.6%.

1. On the 53 states: how often Best play's pick moves when the goals' long-run parts count nothing.
2. `round_goals` told whether winning this round ends the run, and there every long-run part none; the special cases go. Any boss past it in endless counts as today.
3. The history check on `BAV_HOLDS=boss`, `BAV_ONLY=-a8-`, `BAV_SAMPLE=0`; gaps 13 and 15 updated.

Done = a win at the win ante's boss is worth the win alone, and gap 15's bend of rule 1 is gone.

## Verdant Leaf: the simulated player's own sale raced, not picked by points

_In play: the odds shown at Verdant Leaf._

Worth: 17 of the owner's 2,347 in-blind states, 2 with the Leaf still to lift; on 40 boards the player's sale by points was 0.012 below the best on average. Best play races its own first step, so this is the player's later sale and the blind's row.

Racing each sale inside every simulated round (`sim::leaf_choice`) costs about 6 × 32 rounds a decision where the pace costs 9 × 6 paces: not affordable as it stands. Measure how often a round meets the sale with every joker kept, find a shape that fits (once per start, cached), then prove it by step 4 and the player bench.

Done = the sale chosen by the round's measure, or the cost recorded in gap 15.

## What's left of gap 15: the simulated player at The Serpent

Where: any (the last look at the 30 s limit: the main PC)

_In play: at The Serpent the page's chance can read low for a board that wins by a fair hand each time (Pairs, Flushes), and with 3 or 4 discards, or in the blinds before it, the answer stops at the 30 s limit undecided, two of three times on another play than the full pass's._

Worth: The Serpent is about 1 boss in 18 an ante from Ante 5; the owner's runs met it 4 times in 53. The oracle wins 11 to 20 points more than the player on the bench's 4-hand boards there, 6 and 8 on two of BLZMQ7NJ's (100 rounds, ±4 to 5). How far a pick moves: not measured. The numbers and what was tried: docs/design-history.md H127; the scratch code: the fixtures repo's `reviews/serpent-2026-12-25/` (`knobs.patch`, `knobs2.patch`); the outside review's switches and runs: `reviews/1ed125a-outside-review-evidence/`.

1. **Play on or build one big hand.** The pace there (`playing_out`) counts later hands from the cards left, so it digs too long on boards that win by a fair hand each time (made Pairs board: 15% against 49% with the old pace). Comparing the lines (play now, or one, two or three single cards first, each over 4 draws: `junk_first`) won +1.2 ± 0.4 on 45 saved boards and +7.5 ± 0.5 on 36 made ones, for 6 times the round's time: find it cheaper (a plan kept for the rest of the round, fewer searches of the grown hand).
2. **How many cards to throw.** One is best unless the score reads the cards held (Blackboard: five won back 6 to 12 points on three saved boards, lost 11 on BAVANG19's Ante 6) or the cards thrown (Castle, Hit the Road, Ramen). `dig_shrinks` looks one hand ahead only.
3. **Time (the most to gain, first).** Main PC, before and after 1ed125a: 2BTAA2XK's first hand there 20 to 62 s, BLZMQ7NJ's of 12 cards 17 to 45 s, 2BTAA2XK's Big Blind before it 24 to 42 s; at the page's limit all three stop undecided, after 24, 56 and 6 rounds (BLZMQ7NJ's on the 8 of Clubs alone, where the full pass plays its Straight; not judged). With the old pace in place of `playing_out` they take 28, 32 and 39 s: it is most of the extra time on the first, half on the second, little on the third, where the rest goes isn't known (profile the Big Blind hand first); `dig_shrinks` costs nothing on the first two. Don't drop `playing_out`: it is worth +1.5 ± 0.1 points on the 121 saved boards and +5.1 ± 0.4 on the 36 made ones. Make it cheaper: it searches the cards left in full for every later hand, where `playing_on` keeps a shortlist (`later_best`).
4. **`dig_shrinks`, small.** It is asked where nothing can lower the score (Steel, Baron) and before the plans, on a discard they might not make. Asked after the plans, of the fallback discard only: +0.06 ± 0.04 on the saved boards (BAVANG16 Ante 5, with Ramen, +7; BLZMQ7NJ Ante 6 −3). Only along with 1 or 2.
5. **Small:** `starts_big` counts a hand past what the deck can still give; the parity tier's `drawn_to` would report a false miss with DNA's copy at The Serpent (no such save today).

Done = the player's gap to the oracle there near its usual one at no more than today's time, or recorded in gap 15 as not worth it.

## What's left of gap 15: The Pillar's cost read per card, and the simulated player steered by it

_In play: which cards to keep off the table before The Pillar, which debuffs the ones you played._

Worth: 103 of the owner's 2,347 in-blind states are a Small or Big Blind before The Pillar (15 of 52 runs). Of 175 picks there 38 moved when the cards were first weighed: 4 better, 2 worse, 32 tie or unclear leaning worse together (about −12 points against the better's +105). This card is those small moves. Fixtures `pillar_last_hand_keeps_steel_and_stones` and `ride_the_bus_queens_dig` hold on their own seeds only.

1. **Valuation** (`Ahead::played`, `ridge`, `RoundGoals::played_shift`; gap 15 "Left"): test each card kind's fitted cost (gᵀw, its error from the fit's full covariance) instead of each group's weight; the groups' noise resampled with the sets' correlation kept; a card made or changed in the round priced by its groups; the groups from the engine's `hand::is_suit` / `card_id`; the sets in batches that stop once nothing shows.
2. **Simulated player** (rule 3): one `RoundGoals` value for what a played hand changes, used wherever a play is valued (`play_growth`, the finish, `with_fillers` against the draw they cycle in), and `growth_play` / `spare_instead` open where the goals count anything a play changes. A case for the fillers: P4NKP4S7's Ante 3 shop, where they moved Blue Joker below an Arcana Pack and, on a second save, below leaving; the judge calls both worse (0.053 ± 0.019, 0.042 ± 0.018).
3. Level 1: the history check on `BAV_HOLDS=bl_pillar` (`BAV_SAMPLE=0`), judged through The Pillar (`BAV_JUDGE_CHAIN=8`); the player bench before and after.

Done = each card's own cost tested and the simulated player playing to it, judged through The Pillar, or recorded in gap 15 as not worth it.

## The shop timing set holds shops like the fixtures that grew

Where: any

Worth: the live shop's full pass. Three commits (7db2e2f, a9dc446, 1b5b455) grew rich or late shops by up to 32% while the set showed −4% to +7%. How often such shops come up for the owner: not measured.

1. On one machine: the set's 5 shops and shop_directors_cut_for_the_final_boss, shop_mail_in_sold_rich and drunkard_obelisk_sell_screen at 1b5b455 and 7db2e2f: what do the shops that grew have (money, ante, the board, the next boss pool)?
2. Add two or three of the owner's shops that carry it to tools/timing-states.txt (`full` group), dropping one if the set grows past ~10%.
3. Time the old set and the new on one machine and bring the owner the `full` ceiling scaled by their ratio; the owner sets it.

Done = a change that slows shops like these shows in `tools/timing.py`.

## What's left of gap 33: the keep-or-let-go's noise test and its greedy pass

_In play: which of your jokers the advice expects to replace later._

Worth: small so far: the last change here moved fates on 16 of 144 owner shops, 0 top picks and 3 second or third options. (`LongRun::build` in value.rs, `compare.rs`.)

1. `compare::clearly_better_ratio` tests the paired ln-ratios past 2 SE, while the value is the arithmetic mean: letting one go whose mean gain is noise passes whenever the log test does, one whose gain sits in a few high rounds fails. Proposed: a paired ratio of means (R = mean(a)/mean(b), SE from d_i = a_i − R·b_i). Count on the 144 judge shops how often they disagree and which the judge backs.
2. The greedy pass never re-tests a committed fate: a rental sold in pass 1 because the walk couldn't pay a find stays sold after pass 2 frees the rent. Re-test until nothing changes.
3. Up to 5 candidates × 3 ways each get one 48-round test and the largest gain is taken, so a neutral one passes more often than 2.3%: race close calls (`compare::race`), cost in the timing.
4. `joker_worth`'s clamp zeroes a positive `gone` but keeps an equally noisy negative one; its test uses an eternal 8 Ball that `round_worths` never reads.
5. When only `Sold` is clearly better than keeping but `Replaced` has the higher mean, the pass commits `Sold`.

Done = one noise test that judges the value's own gain, and the fates re-tested, or gap 33 records why not (with a `Shop-check:` line).

## The money's walk tries its bar and its reroll caps together

Worth: on P4NKP4S7 a3-r7 about 10% of the reroll's walk value; every option is held alike, so the ranking moves less. How often over the 144 judge shops: not counted. Cost: +2 policies a walk call, or more.

`money_walks` chooses the bar a find must clear with no rerolls ahead, then the caps under that bar, so a bar that only pays with rerolls is never tried with them. Count on the 144 shops how often a bar tried again at the chosen caps beats the chosen one (a scratch trace); if it moves picks, retry the bars once at the chosen caps, prove by step 4 with the shop judge, and time it.

Done = the bar and caps are chosen so such a bar is tried, or the gap says why the budget stays.

## A pack opened at blind select walks a shop that isn't there

Worth: not measured: how many of the owner's saved pack screens were opened from a tag, and how far a pick moves. Every option shares it.

`shops_ahead` (advise.rs) counts any open pack as being in a shop (`run.screen.in_pack()`), so a skip tag's pack gives its options' money walks a shop you're in, with rerolls. Count those screens, compare a few picks with that shop dropped; if they move, tell the two apart by the save's state before the pack (save.rs; game.lua's G.STATE) and prove by step 4.

Done = a pack opened at blind select walks no shop you're in, or the gap records that it moves nothing.

## What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_In play: a few shops and huge hands take longer than the page's 30 s to answer at all._

Worth: on the live page (older code) 10 of 211 shops reached the end of the screen past 30 s (at most 78 s), and this step of a blind's quick pass ran over 10 s in 6 of 1,691. Huge hands on the cloud VM at 90 s (H118): fish-26 answers at 90 to 116 s, house-32 at 100 to 119 s. On timo-PC at 30 s neither runs past it (30.1 s, 8 rounds of Best play each).

What can't stop: before a shop's first ranking, the pool's screen (`evaluate_candidate` on `opts.screen_sims` rounds for ~150 jokers) and refine (the top `rescue_top` in full); in a blind's quick pass, the held consumables' values (`tarot_values`: Best play's "use X first" reads its targets) and, in a huge hand, what each joker adds ("contributions"), both before Best play's first batch.

1. Let the screen stop as a race does (every pool joker on the same first rounds, more while there's time, what's kept labelled), or hold a shop answer that doesn't read it; give a held tarot's value the rounds it has at the deadline; in a huge hand keep time for Best play's first batch.
2. The snapshot unchanged with no deadline; the slowest shops, 2BTAA2XK's Ante 7 hand, B43IFPN9's 20-card Ante 5 state, fish-26 and house-32 at `BAV_DEADLINE=30` (90 on the cloud VM), judged. (`progress::Progress`, `compare::race_with`, `FirstSink`, `hold_fallback`; D22, gap 20.)

Done = a shop and a blind's quick pass answer by the deadline plus a few seconds.

## The live page's best so far, updated while it runs: one answer that grows, not fixed tiers

Where: local (the live page)

After: What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_The owner (2026-11-24): "3 timing tiers, 10s, 30s and long [...] or perhaps it could just give an answer in each tier but keep going as long as the user hasnt done anything yet in the game?"_

Worth: on the page's timings (older code) 293 of 1,691 quick passes in a blind took over 10 s and 50 over 30 s; 174 of 550 full passes over 30 s. A quick pick the full pass overturns looked "a bit gappish" to the owner.

The page keeps going until your next move, but between answers shows nothing new, though Best play's race has a leader after every batch (`race_with`) and a shop its first ranking (`FirstSink`). Show the leader so far after each batch, and a shop's ranking as it fills in, marked as still checking until the race ends or your next move; no tier setting unless the check below shows early answers often wrong. Changes the page and the sinks, not the picks (ui.rs, ui.html).

Prove: the snapshot unchanged; the page drawn on a slow saved hand, with a reader's check of its labels; the history check at `BAV_DEADLINE=10` against none, judged.

Done = the page shows the best so far within seconds and refines it until you act.

## Timings on a loaded PC read against a speed measured beside them

_The owner: "i often have the pc on some load [...] so i wonder if things can be timed and just consider its load"._

Worth: not measured. Old-against-new ratios hold on a loaded PC (`tools/timing.py` runs both on each state in turn); absolute times read across days don't (the budget in tools/timing-states.txt, a deadline's effect).

Log a `balatro-advisor bench` time beside each timing run (start and end) and print each group's total also scaled to the machine's quiet reference, recorded once in timing-states.txt. Run the set once quiet and once loaded: keep the scaling if they agree within a few %, else close the card with the numbers.

Done = a timing taken on a busy day says what it would be on a quiet one, or why it can't.

## A shop's first ranking at a deadline against its full ranking, judged

Where: any (saved shops)

Who: Astra 6.3 high preferred. The owner tries it on analysis.

Worth: not measured. It decides whether botrun's `--deadline` is fit for level-3 runs or only for getting past slow states.

With a deadline a shop answers with its first ranking (`FirstSink`, `TimeUp`), which leaves out packs, rerolls and tarots and doesn't weigh leaving against them. On the bot's saved shops whose full pass takes over 10 and 30 s: how often the first ranking's top differs from the full one's, each difference judged by the shop judge. Record in gap 20 and botrun's docstring; if it's often worse, give `--deadline` a shop floor (the full pass up to a cap) and say so.

Done = the bot's shops at a deadline are measured against waiting.

## Standing: tough bosses, and what the advice can do about them

Where: nowhere. Not to be taken, and never cut without the owner's word: its next step is always a card of its own. A direction check reads it and brings the count up to date.

_In play: a strong board isn't lost to the one boss it can't beat, such as The Wall or Violet Vessel._

The owner, 2026-12-26: preparing for tough bosses "could potentially be something to look at when the advisor stops getting significantly better"; it needs to be "built up and iterated".

**The count,** lost runs from Ante 2 on, by the next boss's chance shown before the ante they died in: weak is 30% or less, the wrong boss 60% or more that fell to 30% or less once the boss was drawn (the last table of the fixtures repo's `reviews/batch-count/count.py <label>`). It is rough: a joker that ran out in between counts as the wrong boss (one of the bot's 2, BAVANG24), and so does a run lost at the Small or Big Blind of such an ante.

| batch | weak | the wrong boss | neither |
|---|---|---|---|
| the bot, 412d099 | 13 | 2 | 3 |
| the bot, e5a7232 | 17 | 2 | 2 |
| the bot, Nano cd39904 and Sonnet 27ad520 together | 44 (20 seeds) | 7 (5 seeds) | 5 |

**When it's worth more work:** the wrong boss ends about as many of a bot batch's runs as a weak board does. Then an analysis card: which ways out were there and not taken.

**Ways out,** and where each stands:
- boss rerolls (Director's Cut, Retcon): "The bot and the LLM players reroll the boss where the advice says"; gap 13 (a) and "What's left of gap 13 (a)"
- the Boss Tag: "Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags"
- Juggle Tags kept for the boss: H126; gap 39
- an eternal some bosses switch off: rare (1 ante of 259, H124); whether its price should count that wasn't looked at
- a better buy once the boss is known, valuing every boss still to come: H124, By Ante 8 against the final bosses: H100
- Luchador, Chicot: gap 15; (g) of "What's left of gap 13 (a)"
- money kept until the boss is known: it didn't part the runs that got through from those that died, on 8 antes (H124)
- a slot kept free until then: no card, not looked at

**Next step:** the boss reroll card.

## Standing: the docs and this queue stay short, in ordinary words

Where: nowhere. Not to be taken, and never cut without the owner's word: its next step is always a card of its own. A direction check reads it and brings the count up to date.

_In play: nothing. A chat finds what it needs sooner, and the owner can read a card without a glossary._

The goal, from the owner's architecture work (12 and 24 December): at most half of 24 December's size, and no private dialect: a new reader needs no glossary.

**The count:** words by `wc -w`, cards by `grep -c '^## '`, the term by `grep -o "money's walk" | wc -l`, in design.md and this file.

| date | design.md | this queue | cards | "the money's walk" |
|---|---|---|---|---|
| 24 December, before the clean-up | 117,204 | 78,020 | 126 | 86 |
| 25 December, after it (99891a1) | 30,150 | 37,647 | 126 | 23 |
| 27 December | 31,436 | 46,867 | 146 | 26 |

**What grew:** the number of cards, not their length: 26 new against 8 finished in two days, 13 of the new ones fix-forward cards from reviews, half the new words.

**When it's worth more work:** when the owner or a fresh reader stumbles on the words. The sizes above are there to look at, not a limit: the queue's follows how many cards come in, which shortening text doesn't change.

**Left:** the terms in design.md's "Words used here", which a reader still has to look up. A chat that rewrites a paragraph says the thing in ordinary words there.

**Next step:** none.

## What's left of gap 13 (b): money past the run's end in shops and skips, and the owner's "win conditions"

Where: any (the owner's and the bot's saved shops and blind selects)

_In play: near the end of the run, money kept or spent as if there were an Ante 9._

Worth: not measured. (a) is every shop and skip near the end; (b) has one example, BAVANG15's Double Tag on an Orbital Full House.

(a) By Ante 8 counts money, rerolls and packs as if the run went on past Ante 8's boss: skips read low and spending high for a board that already beats the bosses ahead. In the last shop it helps hold a better chance down to a tie with leaving (BAVANG02 a8-r17-100, $71: leaving first at 0.890, a Bull on offer 0.975; 54 other last shops moved by at most 0.3 points, H116). It also lifts the skip in fixture `skip_or_play_double_tags_kept_economy_plays`. Best play's half: "Gap 13's horizon at the win ante's boss".
(b) The owner, 2026-12-05: "every game has like 'win conditions' [...] or if not win conditions, strong jumps in ante 8 boss chances". Turning By Ante 8 into the chance against Ante 8's boss moves 10 picks in 71 shops at Antes 5-6 and wins no more by its own reading (H100); whether the projection sees such a jump wasn't looked at.
(c) A pack or a reroll is read as the average of its draws, and a chance isn't a straight line in strength: the one opening H100 put a size on, about 0.3 points of win chance a shop if draws spread as widely as assumed there (0.6 in ln). How widely they do isn't measured.

1. (a): at Antes 7-8, how often the top pick or verdict moves when money left after Ante 8's boss counts nothing. It needs scratch code in `LongRun`/`Spending` and new analyses run to the end (`pending` empty): a saved option's By Ante 8 is one number, money and strength together.
2. (b): on BAVANG15's Orbital and Double Tag states, what By Ante 8 reads for the jump against what the later board scored.
3. (c): log the spread of By Ante 8 over a pack's and a reroll's draws on H100's shops, then read its table with it (`reviews/68a88ed-finished-analyses-2026-12-27/`: `worth.py`).
4. Build only what gains chance to win; step 4.

Done = (a), (b) and (c) measured, and built or closed with the numbers.

## What's left of gap 13 (a): boss rerolls past the first, and in a blind

_In play: when to pay $10 to change the boss._

Worth: the owner held Director's Cut in 3 of 52 runs (Antes 6-8), Retcon in none, so (a) is worth nothing on their history; the rest not measured.

(a) Retcon's rerolls past the first. (b) This ante's reroll and the next ante's paid from one walk's money (each pays its own $10). (c) In a blind, the boss's chance ahead (`value::Ahead`) read without a reroll you hold. (d) The bosses' fits a reroll is read on are out of the ranking's error (gap 7), and at the win ante the $10's long-run worth still counts. (e) moved up: "Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags". (f) A reroll draws one more boss (`bosses_used`), narrowing the next ante's pool, and a pool of one least-drawn boss rerolls into the next tier. (g) A find that beats the boss itself (Chicot, Luchador) read as score with the reroll counted on top. (h) Credit Card's debt: the game allows the $10 against `dollars - bankrupt_at`, the advice only at $10 held.

Changes valuation (skip-or-play, `Ahead`).

## The Hermit held for a richer shop: hold against use-now proven, and what the owner's play says

_In play: "The Hermit · hold it" in a poor shop, used later when it pays more._

Worth: a money card is on offer in 21 of the owner's 2,026 shop states and held in 8. How often the bot meets one low: not counted.

It's built (gap 16, the money cards; `hold_plan`, `HeldMoney`, `money_card_pays`; fixtures shop_hermit_*). Not proven:
- (b) A held card's later pay is counted as money now, its wait uncharged but for the interest: what money now would buy in the shops before it isn't taken off, so holding reads high. On the bot's $3 shop (Q84UC3NR a2-r3-010) buying The Hermit with the last $3 to hold ranks first, and holding leads on the owner's two (Q84UC3NR 1792084199882, 1792084216332).
- (c) The owner used 11 of 11 money cards in the shop they got them, but their word is to hold ("buy a hermit but use it later when you have more money (if low)"), so the advice holds. Using one now also leaves it for The Fool to copy (`G.GAME.last_tarot_planet`): not modelled.
- (d) No bot run has yet shown a Hermit bought low and used rich.

1. On 8I93CDBG's Hermit shops and the three states above: hold against use-now, and (b)'s lean counted on the walk.
2. Value The Fool's copy of the last tarot used, where a Fool is likely ahead.
3. A ~20-minute bot run on Q84UC3NR.

Done = a Hermit is bought low and used rich where that pays more, shown on the owner's states and in a bot run; where using it now reads higher, recorded in gap 16, not patched.

## Money jokers played with the money you'd hold at each blind (Bootstraps, Bull)

_In play: buying Bootstraps with your last dollars reads its Mult from the dollars you've just spent._

Worth: such a joker is on offer in 1 of gap 7's 55 shops, where it decides the bot's first take, and held in 2 (A7LD1T91 Ante 7, BAVANG15-4 Ante 5).

What's wrong: the board an option leaves keeps the run's money (`Board::dollars`; `with_joker` and a sale's board don't change it), so Bootstraps and Bull are played with the money held before paying, in every round simulated. BAVANG04-3's Ante 3 shop (`bot/shops/BAVANG04-3/a3-r6-012-shop.jkr`, $10, Bootstraps $7): at $10 it gets through the Small 97%, the Big 95%, the boss 61%; at the $3 you'd hold 94%, 56%, 4%, your board's own.

1. On those three shops: what each blind's money would be (the price off, then each round's reward, interest and the board's money as `money_value_walks` counts it), and how far the chances move.
2. Play each simulated round with the money held then, for every option's board and yours, from the walk's own money by round.
3. Step 4; the shops of `tools/shops-gap7.txt` on seed 42 for buy-or-keep; gap 7 and the register.

Done = BAVANG04-3's Bootstraps read at $3 at the Small.

## The shop ranking's planet tie-break: a total order, weighed against value

_In play: which of two planets in a pack comes first when they're close._

Worth: the first pick goes to the planet worth less in 1 of 9 sampled Planet packs of the owner's (of 110), +1.1% By Ante 8, inside a tie by definition.

Within a tie two planets go by the easier hand first (`rank_options` `by_flex`), ahead of value. It compares only planet with planet, so with a joker or pack in the same tie the order can run in a circle and follow the listing; in one pack Pluto (+0.2%) leads Mercury (+1.3%), which the owner took.

1. Find why the easier hand goes first (git log -S by_flex).
2. Sort on per-option keys, then reorder only the planets among their own places within each tie. Count on the owner's Planet packs how often the first planet is the one they took, flex before value against value before flex; keep the one that matches more, and show the owner the count when they're within 2 states.
3. A test with two planets of different flex and a joker in one tie, listed both ways.

Done = the same order listed both ways, gap 32's "Seen along the way" has the count, and `pack_planet_skip_tie`'s `pending_expect` (Mercury first) restored if value leads, removed if not.

## A shop's second ranking: the reroll and the Buffoon packs once the pool's By Ante 8 values are in

_In play: the page's quick first answer in a shop would soon include rerolls and Buffoon Packs._

Worth: on 140 of the owner's saved shops and packs the first ranking's top was the finished top in 60 of 113; where it wasn't, the finished top was the reroll or a Buffoon Pack in 27, an Arcana Pack in 13. How much sooner a second ranking would come: not measured.

The first ranking (`advise::FirstSink`) holds only options that read nothing worked out after the offers' By Ante 8 values; the reroll and Buffoon Packs read every pool joker's (`long_draw`), an Arcana Pack every tarot's.

1. On `tests/first_ranking.rs`' 140 states (`BAV_FIRST_LIST`): the ms from the first ranking to the end of "by ante 8" and to the full ranking. If a second would come within about a second of the full one at the median, say so and stop.
2. Otherwise the same sink called again after the pool's By Ante 8 values, adding the reroll and the Buffoon Packs with their finished numbers.

Changes the page's shop display, not the advice (docs/design.md's first-ranking paragraph, H43). Level 1, with and without `BAV_SNAPSHOT_FIRST`.

Done = how often a ranking whose top is the finished top is on screen before the next save, against the first ranking alone, and the full pass says what it said.

## The first ranking's later values unavailable, not empty

Worth: no pick moves today (none of 140 saved states and 40 fixtures holds such an option). It guards the next change to such an option's value.

In the first pass the values worked out later are empty vectors or `None`, and which options may be in it is a list of kinds kept by hand (`FIRST_KINDS`, five `if first` cuts, `first_later`). An option that starts reading such a value would show a wrong number under "these options' numbers are final". Make the later values unavailable instead of empty (an accessor that records the read, or `Option`s), so an option that reads one is left to the full ranking by that read; value the first ranking's options once and keep them. The advice unchanged: level 1, with and without `BAV_SNAPSHOT_FIRST`, `tests/first_ranking.rs` on its 140 states.

Done = which options a first ranking holds follows from what each reads, `FIRST_KINDS` and `first_later` are gone.

## A shop's later screens: what reads only the board carried across a reroll

_In play: after a reroll the page would answer sooner._

Worth: not measured. On 70 later screens of the owner's shop visits the whole pass finished before the next save on 9, against 24 of 70 first screens. How many later screens follow a reroll, and what share of a pass reads only the board: step 1.

Each click starts the analysis from the beginning, though after a reroll the board, money aside, is the one just analysed: the pool's By Ante 8 values, every tarot's and the growth models read the board, not the offers.

1. In the owner's history: of a visit's later screens how many follow a reroll, and on a sample the ms of the steps that read only the board. Stop if rerolls are under a fifth of them, or the steps under a fifth of a pass.
2. Keep those values from the last analysis, keyed by everything they read (the board, the deck, vouchers and stake, the ante and round), and reuse them on a match; a test comparing a reused pass with a fresh one on saved rerolls.

Changes the page's speed, not the advice: level 1.

Done = how often the whole pass is on screen before the next save after a reroll, against now, and the full pass says what it said.

## Face-down cards: a face-up play beside a held face-down card, scored over the draws (gap 25 (g))

_In play: the score the page shows for a hand while a face-down card stays in your hand with Baron, Raised Fist, Shoot the Moon or a Steel card about._

Worth: 70 saved states of the owner's have a face-down card in hand; how many hold such a joker: not counted.

What's wrong (gap 25 (g)): a face-up play that keeps a face-down card held shows one stand-in's score and `sure` (`play.rs` `to_opt`), though the card held moves them, and `sure` orders the moves tied with the leader. The same one stand-in is read by the arrange row (`arranged`), a move's given order (`sim::all_plays` → `arrange`), a face-up play's score with a copy kept in hand, and, after a consumable used on a face-down card, by the play's name, dig and order. The joker order's `sure` has Raised Fist take the lowest face-up card held, not a lower face-down one. A blind play's score assumes an arrangement the listing doesn't show.

1. Whenever the start holds a card `drawn` marks, take a play's name, dig, score and `sure` from the draws, made once per start (`OverDraws::of` on `sim::hidden_hands`). Show a blind play's arrangement with the face-down card at its place.
2. Tests: Baron with a face-down card that may be a King; Strength on a face-down and a face-up card. The history check on the 70 states with a seed placebo; the time on a big face-down hand.

Done = no score, `sure`, name, order or arrange row Best play lists reads one draw of a face-down card held or of a copy of one.

## Face-down cards: what you know of one places it, the tarot race ties by place, Cryptid's copies show it (gap 25 (h)'s rest)

_In play: under The Mark a face-down card is a face card, and the page doesn't use that when it orders your hand._

Worth: not measured; each leans the safe way or decides a tie. On `mark_facedown_spade_kept` Blueprint fell from the rescue list's top (100% → 92%); no pick moved on the owner's copy boards.

1. The engine arranges a play as if a face-down card did nothing (`Ops::best_order`, `Pass::mask_down`; `score_seen`, `seen_hand`). Place it by what you know: first the cheap step, under The Mark it's a face card (`Pass::face`); else one order chosen over the draws. The cards' order still reads the real hand such a card makes (`score_arranged_core_order`: its base pass, its gate and each proposal in `kept_order`): use `seen_hand` on all three, as `seen_core_order` does.
2. The tarot target race keeps one of two equal sets of face-down targets by the first draw's keys (`TARGET_DRAWS`): break the tie by place.
3. After Cryptid the face-up copies show what the face-down card is, but the analysis still draws it as unknown (`face_down_drawn`, `sim::Hidden`).

Level 1: tests where only the face-down card's real self differs; the history check on the face-down states.

Done = what you know of a face-down card is used, and nothing you don't know decides.

## Face-down cards a dig draws: the dig odds by what the sorts show of them (gap 25)

_In play: the odds shown under The Mark, The Fish and The Wheel._

Worth: not measured: how much of the boss boards' gap to the oracle (+6.4 points on average) the dig odds are.

The simulated player's dig odds (`sim::chase`, `aim_odds`, `flush_odds`, `draw_odds`) count every card a dig draws as seen, face down or not. Counting only those dealt face up lost 8.4 to 8.7 points of round wins under The Mark and 5.2 and 20.4 under The Fish, likely because a face-down card shows where it falls in both sorts (`sim::Hidden`; not measured). `playing_on` doesn't see The Fish's face-down draw after a play. In the face-down choice's estimates (`policy_estimates`) a dig another draw made is credited each plan's full dig, and a fallback discard's draw isn't valued.

1. Measure what the dig odds cost: on the boss boards the oracle's choices where the policy chased or didn't against a dig's face-down cards (or the policy with exact odds, as a ceiling), and the same for `playing_on` under The Fish.
2. Only if that's worth taking: count a dug fit by the chance the sorts pin it, at about today's cost.
3. Step 4 with the player bench's boss boards (`BAV_WINS_OUT`/`BAV_WINS_BEFORE`) and their gap to the oracle.

Done = the dig odds' share of the gap measured, and taken where it pays, or the tries recorded.

## A consumable that destroys cards in hand during a blind: its odds on the hand it leaves (gap 25)

_In play: the odds shown for using Immolate or Familiar in a blind are for a fresh deal, not for the hand it leaves you._

Worth: not measured. The Hanged Man is a Best play move already (`sim::Use::remove`, not beside a face-down card); Immolate, Familiar, Grim and Incantation, on random cards, are no move.

What's left: the Tarots list values these five as a fresh round with the deck they leave (`tarot_values`: `simulate_sized` filters `CardEffect::Destroy` out; the random ones call `simulate(decks[0], None, ..)`), where the game leaves the hand short until its next draw (The Hanged Man on 2 of 8: 6 cards; Immolate: 3; Familiar's 1 out and 3 in: over the hand size). One path for all five: the cards taken out at their places, those added put in, then `RoundStart::dealt`. Decide whether the random ones belong among the moves. The Hanged Man's use should also grow Glass Joker and Caino in the round (card.lua `Card:calculate_joker`), which it doesn't.

Tests: The Hanged Man on two of 8 cards has the 6-card hand's odds; Immolate leaves 3; Familiar's hand is over the size. Step 4, with the history check on the states holding one.

Done = a consumable that destroys cards in hand during a blind is valued on the hand it leaves.

## The installed `balatro-advisor` says when it's older than the checkout

Worth: every measurement made through the installed binary after a pull or an edit (`whatif`, `analyze`, `overrides`, the page, the bot); how often it was stale isn't measured. A bot run logs the checkout's commit, not the binary's.

The binary carries the hash it was built from (`BAV_SOURCE`, `crates/core/build.rs`, `tests/common/source_hash.rs`) and its checkout's path. When that checkout exists and its inputs hash otherwise, one line on stderr says so and how to fix it; `--version` prints the hash. `tools/botrun.py` logs the binary's hash with each run, and `tools/status.py` marks a series run on an older one. Keep it off the live page's analysis. Tools only: `cargo test`, one run of each command.

Done = a stale installed binary can't be used without a line saying so, and a bot series names its build.

## `whatif` builds the round in progress as the analysis does (one constructor)

Worth: not measured: `whatif`'s "now" against the page's "This blind" on one save, and hands of 17 or more cards.

`whatif`'s round in progress takes the hand as it sits and the draw pile unsorted, where the analysis takes `model::fixed_order` and the pile by `Card::order_key`, so one save can give two answers by noise. Best play's fallback passes the unsorted pile too (`play.rs`, `face_down_drawn`). One constructor for `advise.rs`, `whatif.rs`, `play.rs` and `tests/player.rs`; it must do `.dealt()`, as a builder that forgets fills the hand again with no test to catch it. The snapshot unchanged; `whatif` the same however the save lists the pile.

Done = whatif and the analysis build the same round from one save.

## A tarot whose target wins this blind is used: the target race weighs the blind it's used in (gap 2)

_In play: one hand left, nothing wins, but The Star on the K♣ would make a winning Flush, and the page doesn't say so._

Worth: small: in the owner's 52 runs about 2 points of one blind's chance (EH6FFRAK, Ante 7's Big Blind). Of 23 blinds holding a consumable it reaches, the quick pass wins 17 at 100% without it.

What's wrong: the target race picks by the Ante 8 projection, and no target is kept when it's as good as the best (D8), so a set whose value is the blind it wins loses to not using it, and Best play isn't given it. Two cases: K♣ A♦ Q♦ 9♦ 7♦ 5♥ 4♠ 3♠ with Joker, 640 to score, one hand left (The Star on K♣: a Flush of 656); and A♦ Q♥ 10♥ 10♣ 8♥ 7♦ 6♦ 4♠, 300 to score, where the tarot's own value names the winning cards and Best play discards without it (69.5%). Not read why: `TarotValue::p_win` is far from Best play's in 4 of those 23 states (Death 0% at FIPKWV7K Ante 6, where Best play wins without it; Justice 13% at BLZMQ7NJ Ante 6, where Best play wins using it).

1. The first case as a test. An unproven fix: `patches/gap2-target-race-weighs-the-blind-2026-11-21.patch`; its time isn't measured.
2. A target set's value in a blind counts the blind it's used in, and Best play gets the race's best sets as separate uses (`play.rs` `USE_SCREEN_MAX`).
3. Step 4: the case, the snapshot, the history check.

Done = in a blind, a held tarot whose target wins it is offered as a move and valued by the blind it wins.

## A price's interest read along the money's path (`LongRun::once`)

_`LongRun::once` is gone since 9bf6ea6: `split_once` and `walk` below the line, `spent_above` above it._

_In play: how much a $10 buy at $22 costs you by Ante 8 in planets and interest._

Worth: every option's price and every sale goes through it. How often it moves a pick: not measured; one way of mending it moved the first pick on 2 of 16 owner shops and put a Celestial or Standard Pack under leaving on 4, not judged.

What's wrong (H90, H84): a $10 price costs ×0.68 of W3VJ9L1D's score by Ante 8 with $22 held, ×0.82 with $35, ×0.98 with $60: paying $10 of $22 leaves 10,738, holding $12 reads 15,814. The interest lost is mostly the game's arithmetic; but the levels the price is taken from (`top_level`) leave out the money the same walk saves past the line, and past the line money held counts every ante where a price counts once. Code: `split_once`, `walk`, `left_base`, `Walk::spare`, `fill_split_with`, `levels_per_ante`.

1. On the owner's saved shops: how often a price's cost by Ante 8 and what holding that much less would cost differ by more than the 3% margin, and what that moves in the rank. Print a shop with the fixtures repo's `reviews/20a43c7-outside-review-evidence/price-walk-probe.patch` (compiles on 2c16560): `SCRATCH_TRACE=1`, and `SCRATCH_HELD=<dollars>` for another amount held, one run each. Not H90's own patch: it doesn't compile, and past the line it shows a fall that isn't there (W3VJ9L1D at $50: 15,644, really 15,888).
2. The levels with nothing bought and the levels a price takes from one walk, without making a planet worth less than now (an earlier try halved it). Read gap 17 "Left", gap 40 and the register rows on one-off money, the walk's leftover and planet levels first.
3. docs/workflow.md step 4.

Done = on W3VJ9L1D/1792253777735-a3-r6, 1RVL49LQ/1791731156584-a2-r5 and both BLZMQ7NJ a3-r7 saves, at $4 to $60 held: the score by Ante 8 never falls as the money held rises; a $10 price leaves the score holding $10 less reads; no jump at the line or at level 1 that the walk itself doesn't make; a planet on the main hand worth what it was; the moved picks judged. Or the numbers recorded showing why not.

## What's left of gap 12: a growing joker's extra rounds from a voucher, and whether vouchers pay past the next boss

Where: any (the owner's and the bot's saved shops)

After: A price's interest read along the money's path (`LongRun::once`)

_In play: Grabber beside Green Joker is worth more by Ante 8 than the page says, Wasteful beside it less; and Paint Brush may be worth its price only after the next boss._

Worth: the owner rated gap 12 high. (a) entering a shop with $20 or more, the owner buys a voucher in 30 of 62, the bot in 4 of 31 (H101); what that costs isn't measured. (b) in 30 of the owner's 68 shops with a hand, discard or hand-size voucher there's a joker that grows with play; its By Ante 8 moves over 3% in 9 of 23 (×0.87-1.24), no first pick (H109).

- (a) Whether Paint Brush, and vouchers as a whole, pay past the next ante's boss, where the shop judge stops: once the price card is done, read Paint Brush again (H84), then decide on whole runs (test level 3).
- (b) `value::Growths` measures growth on today's round, not the one the voucher leaves (`patches/gap12-slots-2026-12-25/growth-value-probe.patch` measures it again). Build it if a check finds a voucher picked or lost by a little beside such a joker.
- (c) Not measured: Crystal Ball where a joker or seal makes cards (the owner bought it in 5 of 11 where the advice has leaving over it); Antimatter's slot, and Blank as the way to it; projected rounds with no target, so a discard more is worth about nothing and Blue Seals are never kept in hand; the economy vouchers, valued by their own blocks; sampled hands at a blind select without the next round's own size (Juggle Tags held, The Manacle coming).

Done = (a) answered on whole runs, (b) built or left with its reason.

## What's left of gap 36 (a): money past the cap for the pool, the race, the floor and one-off money

Where: any (the owner's saved shops)

_In play: rich shops, where leaving, a reroll and a buy tie (the owner at $76: "okay why does it tell to do next round at 76$? this seems like a huge plunder"; rerolls at $72 found nothing: "right, these rerolls were a waste")._

Worth: 300 of the owner's 2,025 saved shops hold money past the cap (the interest line + $30); on 20 of them the second long run was counted on 11 and moved no first option. That tie played both ways: H116. How far the letters move a pick: not measured.

There the long run is built a second time and counts what money past the cap buys every ante (`LongRun::past_cap`, `Spending::factor_with`), for the jokers on offer, your jokers' sales, round-changing vouchers and the choice to keep or let a joker go.
- *Still read on the first long run,* so a money joker's income past the cap counts nothing and a rental's rent costs nothing: (a) the pool and what draws from it (the dig list, the reroll, Buffoon Packs, Judgement, Wraith, the tarot packs, The Fool, The Emperor) and what `Spending` is valued from; (b) the rescue list; (c) the joker a buy replaces.
- *Counted differently:* (d) a sellable option's floor (`floor_for`) counts its rent and money as one-off; (e) a deck change's money (`deck_round`) isn't counted; (f) the rerolls' walk pays every round's whole cash-out on top of the money past the cap, so a dollar there is worth less; (g) the choice to keep or let a joker go weighs each on a board holding the others; (h) where the second long run keeps other jokers, (a)'s draws are measured against the first's board; (i) one-off money buys packs from the money held alone, and an economy voucher's counts as money held; (j) Best play in a blind reads a long run without it, so its goals can let go a joker the shop keeps; (n) a tarot that pays and changes the deck (Immolate) gets no factor for its money.
- *Cost:* (k) the second long run measures the first's money boards again; (l) where it's counted, the quick first ranking isn't made.
- *Green Deck* (no saved run): (m) the interest line is still the cap (`LongRun::line`), so money that earns nothing is held back; (m2) the page's "+ interest", the "interest cap" notes and Best play's money without the discards left; (o) discards the win doesn't need don't net the $1 each left pays there.

1. On the rich shops: which moves a pick or a By Ante 8 past its noise, or costs time. Check "What's left of gap 17" for overlap.
2. Fix what moves something: everything the shop values reads one long run once `Spending` is known (built once from a first `Spending`, not to a fixed point), inside tools/timing.py's limit.
3. Step 4 (`shop_mail_in_sold_rich`, `shop_money_tree_rich`; the history check for (i) and (j)).

Done = the pool, the race, the floor and one-off money read money past the cap as the shop's options do, or the numbers recorded in gap 36 (a) where it doesn't pay.

## The long value's monotonicity in a hand's levels: Planet Merchant's long value fell with more main-hand levels

Worth: on the 2 fixtures offering Planet Merchant −0.07% and −0.3% of its long value, ranks unchanged; elsewhere not measured.

Given more of its extra planets on the main hand (1 in 9, not 1 in 12), Planet Merchant's By Ante 8 fell (shop_keep_unfaded_ramen 0.9717 → 0.9686, shop_negative_rental_joker_big_blind 0.9916 → 0.9909). It may be luck (the 48 paired rounds part after a changed choice); if it isn't, every planet's value carries it. On shop_keep_unfaded_ramen read `lr.value(&Gain { planets: vec![(top, x)], .. })` for x = 0 to 2 by 0.25 and whole levels 0..4, at 48 rounds and about 500. If it does fall, find the choice that turns and name the stage.

Done = measured, and fixed or recorded.

## The bot's early boards spread over several hands, so a level doesn't pay: where its picks leave the owner's main hand

Where: any (saved shops)

Who: Astra 6.3 high preferred. The owner tries it on analysis.

Worth: one shop pair (B43IFPN9 Ante 3): the owner's board (Two Pair 41%) ranks a Celestial Pack clearly above leaving, the bot's (Two Pair 33%, Straight 16%, Flush 15%) below. How often the bot's Antes 2-4 boards have no hand above 35% against the owner's on the same seeds: not measured.

On the seeds both played (B43IFPN9, A7LD1T91), each Ante 2-4 shop's main hand share (`analyze --json`'s `hand_mix`; `run_hand` is where planets go) for both, and the choices before it where they parted (`overrides --run`, the bot's log). Name what spreads the bot's boards (its joker picks, Best play's hands, the seed) and the stage; gap 9 is the related valuation.

Done = why the bot's early boards have no main hand where the owner's do, with evidence; fixed, queued or closed.

## Simulated player: a discard that pays only as one card is never cashed

Worth: Trading Card is in 9 of the owner's 2,025 saved shop states (3 visits, all on offer); its money reads exactly $0 a round against the game's $3 (and the card destroyed, not valued either). How far a pick moves: not measured.

Both players cash a paying discard only when `discard_money` on the whole hand pays (`sim::policy_core`, `sim::decide_step_open`), which Trading Card's one-card rule never meets. The same test cashes a discard without netting what it costs Delayed Gratification. The fix: ask what the discards the policy would consider (up to 5 cards) pay, net of the round-end money they give up; no joker named. First what that pays and costs in time on the 3 shops (EH6FFRAK a3-r6, IBGHV1IW a2-r4, LK1JWUX3 a4-r9). Step 4 with the player bench (gap 36 (b), gap 6).

Done = such a discard is cashed where the round stays safe, or the numbers recorded in gap 36 (b).

## The shop pool read with the profile's unlocks (gap 38)

Where: local (a game profile's unlocks)

Worth: nothing on the owner's profiles, where every joker is unlocked. The owner: "white stakes and not finished profiles are low prio for now".

The game offers a locked joker in no shop or pack (common_events.lua `get_current_pool`), but `shop_pool` (advise.rs) doesn't read the profile's unlocks (`<profile>/meta.jkr`, `unlocked`, over game.lua's `P_CENTERS` defaults). Read them from the profile the save belongs to (missing: every joker unlocked, said in the caveats), legendaries aside; tests that build a pool in code; the snapshot unchanged. Never commit the owner's profile files.

Done = the shop pool matches the game's on any profile, and gap 38 closed.

## An Invisible Joker on offer is worth the copy it becomes

Where: any (the snapshot, `shop_picks` and the shop judge on saved states)

_In play: an Invisible Joker in the shop is a second copy of one of your jokers, two rounds from now. The advice sees that only once you own it._

Worth: one is on offer on 3 of the owner's 53 runs (4 states) and 5 of the bot's 211 (25 states), and one Rare of the shop's pool. How far a pick moves: not measured.

What's wrong: one you hold is valued as the copy it's sold for (gap 33, H95); one on offer, in a pack or in the pool reads as a joker that does nothing (`LongRun::grown_by_end`) or its resale (`held_for`). The same measure for both (`LongRun::copies_by_end`'s average; `value::CopyMade` on the money's walk), its rounds in the slot doing nothing counted. The judge first: `shop_playon.rs` doesn't charge one as it plays on (`Held::copies`); then re-judge F67C37FV a3-r6's Greedy Joker. With it, where the same code does them, gap 33's "Left" (the copy under Verdant Leaf and in `whatif --sell`; the walk's copy averaged over the jokers an option leaves). Test level 1.

Done = one on offer and one held read alike, its moved picks judged.

## A Hermit in an open pack passed for a level or a card: is $20 now worth less than the advice's pick?

Where: any

_In play: with $28-30 at Ante 3 and a Hermit in the pack (+$20), the advice picks Justice or The Star._

Worth: at 412d099 the bot's packs showed a Hermit 6 times before Ante 4 and it took 2, giving up $52 ($2.6 a run; it enters Ante 4 about $12 short of the owner, H101). On the owner's 7 the advice takes 6 (the owner all 7). Whether the picks are wrong isn't judged.

First why The Hermit doesn't even beat skipping on BAVANG07 a3-r6 at $30, though its next-ante strength is above Justice's (1.05 against 1.02). Then judge the four picks (`BAV_PLAYON` in shop_playon.rs plays an open pack: `tarot:<key>:0`, `skip`) and fix if they're wrong. The states, in balatro-advisor-data: `bot-colab-split-412d099-a3/shops/BAVANG07/a3-r6-026-pack.jkr`, `bot/shops/BAVANG19-6/a3-r6-030-pack.jkr`, `bot-colab-split-412d099-b2/shops/BAVANG13/a2-r2-007-pack.jkr`, `bot/shops/BAVANG09-6/a3-r7-022-pack.jkr`.

Done = the four picks shown right, or the Hermit's value in a pack fixed, or the unsettled ones named here.

## Spending at $10-19 or saving past $20: what the money left earns past the next ante's boss

Where: any

_In play: with $10-19 the advice spends in 59 of the owner's 70 such shops at Antes 2-3, where the owner left with all the money in 29._

Worth: 29% of the bot's shops before Ante 4 are entered with $10-19. It spends $6.7 there against the owner's $3.3 and enters the next shop with $14.7 against $21.2 (H101). Whether that costs wins: not measured.

What's wrong: maybe nothing. The shop judge found such joker buys right, but stops at the next ante's boss (gap 40). Played one ante further (H121) it can't tell a single buy from leaving, but its player gets further when it pays for no rerolls below the interest cap: +0.048 ± 0.017 through the next ante's boss, +0.028 ± 0.013 one further (17 shops, looked for afterwards); refusing buys under 5 points too cost 0.029 ± 0.010 through the next ante's boss and gained nothing one further. Fixture `shop_gluttonous_spent_below_interest` waits here. A lead on packs: P4NKP4S7 a2-r4 ($17), a $4 Celestial Pack first where the judge has leaving well ahead (0.176 ± 0.032, H120).

1. gaps 40 and 17, H101, `reviews/money-ledger-2026-12-24/README.md`.
2. The judge one ante further (`patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`) on fresh shops of those: rerolls below the cap or not, each with the 5-point bar on buys or not (`judge-antes-aim-2026-12-25.patch`: "nobar", `BAV_PLAYON_ONLY`). How many of the advice's first picks there are rerolls.
3. If saving wins: which rerolls and buys it would refuse, what the advice misses there, then the fix. If the horizon can't tell: paired bot runs with a scratch switch that keeps $20 at Antes 2-3 unless the next boss is in doubt, sized first.

Done = the advice's spending at $10-19 shown right, or fixed; or what it would take to tell, written in gap 40.

## A blind's quick pass gives The Fool nothing when he copies a tarot you don't hold

Where: any (one saved state)

Worth: small: the full pass has it right moments later. 1 of the 6 saved hands holding him in a blind (545MMUWQ a7-r20).

The quick pass values only the tarots you hold (`tarot_values`' first filter), and The Fool reads the last tarot used from that list, so he shows ×1.00; `order_tips` too, so "Use The Chariot before The Fool" can show where the last one is worth more. Filter by `valued_singly`, which counts the tarot he copies; with The High Priestess that tarot, `planets_read` has to list every planet. Test level 1: the quick pass's Fool and tips against the full pass's on that state.

## Later: overrides, the choices the saves don't show yet

The first of five cards on `balatro-advisor overrides` (every time a person goes against the advice), in order. The owner parked them (2026-10-25): they pay once the advice changes slowly enough that a whole run's list stays current. A disagreement is a question, not a verdict.

`choices::step` can't read (`choices::Unclear`): a consumable used, a card taken from a Tarot, Spectral or Standard Pack, the round-winning hand (the parity tier infers it: `won_hand` in tests/parity.rs). Read each where the saves show it, grade it where the advice says something (`use_first`, the pack's `pick` options), leave the rest counted and named; `won_hand` moves to the core so both share it, the parity tier's summary unchanged. `overrides --count --runs 50` before and after.

Done = consumable use, pack cards and the winning hand read and graded where the saves show them, the rest counted.

## Later: overrides logged as they happen, the advice shown beside your choice and reason

Where: local (the live page)

`overrides` replays today's code on saved states, so it grades against advice the owner may never have seen, and the reason is lost. The owner wrote about 25 overrides with reasons by hand in one run (`owner-play/BAVANG15-2026-12-05.md` in the fixtures): a sample to shape it on.

- (a) `choices.jsonl` beside `calibration.jsonl`: each choice `choices::step` reads, with what the page showed for that state (`real` in ui.rs; in the hands log's thread, so it costs the analysis nothing) and whether they agree.
- (b) The one-click capture ("One click on the live page") widened to flag any choice, with an optional note.
- (c) A short recap after a shop and a round: the overrides only, each with a place for the reason, never worded as the owner's mistake, ties counted not listed, no judging on the page.

The owner tries it in a run: it must not get in the way of play. `overrides` reads the log first, the history only for older runs.

Done = each choice logged beside the advice the owner saw, a reason recordable at the moment or in the recap, and `overrides` grading against what was shown.

## Later: overrides, how much each one mattered

Plays and discards are judged (`Options::judge`, D12); shop, pack, skip and joker-order overrides are graded by agreement only. For shop ones: the owner's choice and the ranking's top each played on with `tests/shop_playon.rs`' branches, the difference with its noise, worded as the advice's own measure; the run's outcome after it (survived the boss, how far it got) beside every override as weak evidence; the ranking's own ties (`tied`, `vs_keep`, `beats_keep`) for "tied", not a fixed 3%.

Done = every override shown with how much it mattered where something can measure it, and the run's outcome beside it.

## Later: overrides into fixes, grouped by kind, reviewed, captured

The signal is where the advice parts from the owner often. Group them over all runs by kind (play, buy, sale, reroll, skip, joker order…) and situation (ante, money, slots full, the round in trouble…), counted, each with its reasons, its measures and the known gap it matches; a short list for the owner to pick from. For the group picked: capture its fixtures (with the go-ahead) and hand it to the workflow as a card.

Done = the owner can see where the advice is most often overridden, pick one and get fixtures from it.

## Later: a top player's run replayed as overrides, with their reasons

_The owner's idea (2026-10-25): watch a recording of a top player on a known seed, play the same seed with the live page on and make the player's choices, so the history holds the advice next to a strong player's decision at every step._

The choices don't say why, so the reasons are wanted only where the advice and the player part: the tool lists those by ante, round and screen, and the owner looks up just those moments, the shop's first. Limits: a slip (one reroll more) shifts the seed's shops and draws; deck, stake, unlocks and game version must match; the player isn't always right. Ways to judge one, none complete: both lines played on from the saved state (`Options::judge`, `tests/shop_playon.rs`); the parity harness (D17) with the seed's real future; counting where the advice parts from strong players most often.

1. With the owner: a recording (seed, deck, stake shown) and its transcript; the owner plays the seed making the player's choices. Check how far the run stays on the player's line.
2. `overrides` on it: where they part, for the owner to find in the recording, with the owner's notes beside them if it helps (`overrides --notes FILE`). For the kind the owner picks, play both lines on; candidate fixtures, none captured without the go-ahead.

Done = one top player's run replayed as overrides, each disagreement listed with the player's reason, and the candidate fixtures named for the owner.

## The shop check misses a moved choice behind an option the run can't pay for (gap 17)

Where: any (`crates/core/tests/shop_picks.rs`, `shop_playon.rs`; not beside another card on them)

_In play: nothing directly; which moved choices the shop check finds and judges._

Worth: 6 of 31 of the bot's shops at Antes 2-7 lead with an option its money doesn't reach (Grabber at $10 with $4). Of 5 moves a change made there (bosses met, 2026-12-25), the check counted 2 nobody could make, which the judge then refused ("$5 with $0 left"), and didn't show one that could be made, behind Grabber. On the owner's 144 judge shops: not measured.

What's wrong: `rows_of` (`shop_picks.rs`) writes the ranking's top 3 as they come, and a pick has moved when the first of them has. The page greys out what you can't pay for (`unaffordable`) and the bot passes over it.

1. Leave the unaffordable options out of `rows_of`, so the first row is a choice the run has. The picks in `kept/` made before are void.
2. Count how many of the 144 shops lead with one, and look there for moves that past checks a later card rests on didn't show.

Test level: the test's own unit tests; the 144 shops once.

Done = a moved pick is a move the player can make, and none is hidden.
