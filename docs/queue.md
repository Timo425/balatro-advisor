# balatro-advisor work queue

What to work on, in order of priority. Cards have no numbers and name each other by title. How the
queue came to work this way: docs/decisions.md D21 and D23. Older direction checks, and where the
queue lived before 2026-12-04: [queue-history.md](queue-history.md). Terms like "the money's walk":
`docs/design.md`, "Words used here".

### Taking a card

1. **Read the queue as on origin/main** (`git fetch origin main && git show origin/main:docs/queue.md`;
   your checkout can be behind) and the claims (`python3 tools/claim.py list`).
2. **Take the first card that is free:** above "Found along the way", nobody has claimed it, the card
   its `After:` line names is gone from here, its `Where:` fits your machine, and no claim touches the
   same functions, `docs/design.md` sections or fixtures. A parked card (below "Found along the way")
   only when nothing above is free.
   - `Where: any` runs anywhere, a cloud session too (it has the game's source, the parity tier and
     native bot runs). `Where: local` needs one of the owner's PCs, the reason in brackets: the live
     page, the owner's own game, profile, vault, global rules or sign-ins, timing on a quiet PC.
     Needing the game is no reason for `local`. A card without the line: judge by its text, and add the
     line when you next commit to this file anyway.
   - A cloud session takes only `any` cards. A chat on the owner's PCs takes the first free `local` card
     it can run, and an `any` card only when there is none: nothing else does the local ones.
   - *"Not beside X"* in a card: the two change the same code. Skip it while X is claimed.
3. **Claim it before starting:** `python3 tools/claim.py take "<its title>" <file|->` (`--help` has the
   text to write). If another chat was first, read queue and claims again and pick again. Look at the
   list once more after pushing: if two new claims overlap, the later one releases and picks again.
4. **Keep the claim true.** The card stays here while claimed. Before a proof's heavy runs and before
   committing, run `claim.py list`, read the relays for your machine and `git fetch`. If you now touch another claim's code, design
   section or fixtures, widen yours (`take ... --replace`) and send that chat a relay saying what you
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
  follow-ups (below) and add its title to "Finished since the last direction check"; then
  `claim.py release`. That commit's message has a line `Check-time: <hours> h, claim <slug>`: the hours
  of heavy checks, both sides, on every machine, thrown-away runs included (`tools/checks.py --total
  --since "<when you claimed>"` on each; `0 h` for none). `tools/status.py` shows it beside the card's
  wall time, which also counts sleep and waiting: so a workflow that makes cards slower shows.
- **Stopping without committing:** amend the card with what you learned, then release.
- **The card needs something that isn't there yet:** tell the owner in one line, put the missing piece
  as a card above this one, give this one an `After:` line and what you learned, commit only what is
  proven (its gap names the rest), release and move on. Don't go on testing with a check that can't see
  what the change moves.
- A step you split off and go on doing yourself goes into your claim, not here: a card no claim names is
  free to anyone.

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
- What is left of a gap once its main card is done is one parked card, `What's left of gap N`, amended as
  more turns up, not a row of cards.
- The final report says in one line how many cards you parked and what the biggest is worth. The next
  direction check places them; the owner isn't asked card by card.

**Every edit of this file is a small commit of its own** (`docs: queue, ...`), or part of the commit that
finishes a card, made right before pushing and holding only your edit (`git diff docs/queue.md` first:
another chat's uncommitted edit waits for that chat).

### The direction check

It orders the cards, because the owner doesn't want to: "im also not too interested in micromanaging the
tasks order myself", "just order and dont randomly throw cards at the top", "i'd like to be less involved
in rating cards not more". It runs once five or more titles are under "Finished since the last direction
check", **on the main PC only** (it has both timing budgets and the benchmark note in the vault). Everyone else goes on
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
   - A new batch (`tools/botrun.py --bench`, about 11 hours, overnight; the command is in the note) when a
     fifth or more of the seeds read changed (5 of 25; a heuristic), or, by judgement, when the commits
     moved picks those seeds don't reach (later antes, plays in a blind) on spots the bot meets.
   - `--reanalyse` replays old saved moments, so it can't see a bot change that alters what every run holds
     (as 1c91aa0 did). That calls for a new batch by judgement, read as a new baseline.
   - No new batch: a row "no rerun" in the note, with the seeds read, how many changed and why.
3. **The timing ceiling** (`tools/timing-states.txt`): each group's newest total on the main PC, from the
   commits since the last check (`git log -i --grep=timing`) that name its hostname; with none, one
   `tools/timing.py --new <main's release build>` (5 minutes). A total inside the ceiling counts at any
   load, as load only slows it; one over it at a load above 2 is timed again when the PC is quiet. Over
   the ceiling is the owner's call: raise it, or move a speedup card up (docs/design-history.md H89 and
   H97: what each budget costs and buys).
4. **Order the cards above "Found along the way":** first what the goal needs most, which is where runs are
   lost (what the owner's seeds show the bot missing, how often the benchmark's runs meet it), then what
   makes later cards cheaper, last the owner's gap ratings, an old rough input. A prerequisite goes before
   what needs it.
   - Read each card parked since the revision the last check read (`git log -p` of this file). One whose `Worth:`
     beats a card above moves up, to the place its reason gives, never to the top for being new; the
     reason goes in the commit message. `not measured` is weighed by what step 1 shows of its gap, then
     by the gap's rating.
   - A placed card whose reason is gone goes down to the parked ones.
   - A gap `tools/status.py` lists with `NO CARD`, or that another card names only in passing, still open
     when read: write its card.
   - Each move is one exact cut and insert.
5. **Finish.** Fetch before pushing. Take out only the finished titles you checked. Rewrite the section
   below with the date, the revision you read, how many parked cards you read and which moved. Release the claim
   (`claim.py release direction-check`), also when you stop early. Tell the owner in at most five lines, in
   game terms, what comes next and why, and what moved.

### The last direction check

2026-12-24, main PC, read at 602081d ([in full](queue-history.md#the-direction-check-of-2026-12-24)): 13
newly parked cards read, 4 of them moved up; 5 placed cards further up, 1 back to parked. What still holds:

- The skip cards (down to Anaglyph Deck's tags) change the same code and run one after another; so do the
  shop judge cards (`shop_playon.rs`). Other cards may share a file but not a function: read the claims'
  `changes:`.
- Advice changes land on each other often: rebase before the final checks and run the before side on that
  base. A card that measures first doesn't need this until it finds something.
- **The bot's benchmark:** no rerun. The last batch, 412d099, won 4 of 25 (mean ante 5.76); of its 7
  shortest seeds 1 played differently on 602081d. A new batch is worth its hours once the advice cards
  claimed on 2026-12-24 have landed; first install the patched `buy` (parked: "The bot's patched `buy` on
  the main PC"). Read it as a new baseline: it also has the bot's card-order fix (89a30d6), and 3 of
  412d099's lost runs died on a hand played in the wrong order.
- **Old batches can read wrong:** botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl`
  (counted 2026-12-20) point at folders gone or reused. 56b00e3's are intact; 0e95d7f's and 8faf446's
  BAVANG23 aren't.
- **Not the bot's benchmark:** the LLM runs, 01b59e6's runs on BAVANG23 with a Blueprint and a Brainstorm
  added, and the runs set up from saved states for a8cc104 and 57dea21.

Finished since the last direction check:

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

## Queue

## The docs and this queue, much shorter, in ordinary words

Where: any (docs only)

Not before: every claim taken on 2026-12-23 is off `tools/claim.py list` (they edit the same files). Until then, skip this card.

_In play: nothing. Every chat reads less before it can start, and the owner can follow a card._

Worth: how much it speeds a card isn't measured. The owner asked for it on 2026-12-12 and again on 2026-12-24; the pass of 2026-12-21 added a glossary and moved finished work out, and the two files have grown back past their size before it. What a finishing chat may add was tightened first (docs/workflow.md step 6, this header's item 5).

1. Measure: `wc -w` on docs/design.md, docs/queue.md and docs/workflow.md, and how often each term in design.md's glossary is used.
2. This file: every card cut to what item 5 of the header asks for, its history lines dropped (git has them), its evidence a link. Then the header: each rule said once, in one place, with its reason in a clause (a bare order gets explained away when something odd happens). Cards keep their title, order, `After:` and `Where:`.
3. docs/design.md: how something was found or measured moves to docs/design-history.md; what is true now stays.
4. The project's own terms ("the money's walk", "the let-go", "the slot's charge") replaced by the decision or cost they stand for, until the glossary holds only what the code itself is named after.
5. docs/workflow.md: the same, no step lost. Step numbers and headings other files name stay (`grep -rn "step [1-6]"`), and rules that lean on each other stay together: the rebase rule's reruns on every fourth history check running in full; claims on the queue read as on origin/main; a cloud session's pick on `Where:`. Reasons for decisions stay in docs/decisions.md.

One section per commit, named in the claim, so other chats can go on beside it. A fresh reviewer lists each rule, open question and number in the old text and finds it in the new text, the archive or a named cut. Rules that cost each card more than they catch go to the owner as a short list, each with what could go wrong without it.

Done = both files at most half as long with every rule that holds still there, a reader who hasn't seen the project explains one card and one design section back correctly, and the new sizes are in the last commit's message.

## Simulated rounds faster with the same answers: the December profile's plan

Where: any (the timing set; the last timing on timo-PC)

Not beside "The docs and this queue, much shorter". It changes `engine/score.rs` and `sim.rs` all through: start it when the cards claimed there have landed.

_In play: every answer sooner, on the page and in the bot, none of them different._

Who: Opus 5.6, working from Neon's plan (the owner, 2026-12-24: "see how it does"). If it gains little, Neon may get a bolder try later, so the commits say what each stage gained against the plan's estimate. At the end leave an owed outside review though no advice changes: it scores this beside Neon's speed work.

Worth: 98.7-99.8% of an analysis' CPU is simulated rounds (6 profiled states), so a cut there shortens every hand, shop and batch about as much. The profile (2026-12-19, 738e4ef) estimates 2.8-4.5x on the standard timing states and 4-8x on a slow hand with face-down cards, every output the same; estimates, nothing built. The earlier Neon card measured 2.35x on shops and 1.93x on hands (09d9fbf).

The plan: `~/.local/share/balatro-advisor/experiments/rollout-floor/738e4ef/report.md` section 6 (timo-PC; elsewhere profile anew). Three stages, each its own commit:
- (A) Work repeated for nothing: a board cloned for every discarded card, The Hook's pairs, `leaf_choice`'s cache key.
- (B) A `Board` that is cheap to clone, and no small allocations inside a decision (4.25 billion on the face-down hand).
- (C) Fewer scorings where a joker reads the held cards (Blackboard, Raised Fist, Shoot the Moon); kicker rules beyond the one there is.

Already landed of A and C by the copy-joker card (docs/design-history.md H94): The Hook's pairs that leave the same cards read, scored once; a copy joker's moves listed once a row; `leaf_choice`'s deals shared by a start's rounds (not its cache key). Left there, none measured:
- a copy joker's target skipped where it can't change the hand (its move also shifts the other jokers' places and its own edition);
- its best target remembered per hand type and cards held;
- the order search trying a copy in every slot though each hand moves it anyway, and its tie-break scored one order at a time.

On an ordinary Blueprint hand the moves' cards are 18% of the instructions, the main phase 23%, the row's own included. Time with the fixtures' `reviews/copy-board-speed-2026-12-23/four.py`: four builds at once, a second copy of the base as control (on the cloud VM equal runs one after the other differ by 10-20%), a 10-joker row among the boards (the copy card's first version ran it slower with fewer instructions).

1. Read the report, the `optimize-performance` skill if this machine has it, and docs/workflow.md. Profile again on today's main: which parts have landed or moved since 738e4ef.
2. One stage at a time, the largest measured share first, in the one engine (no second fast path). After each: the snapshot with zero difference (a budget one too), the parity tier where `engine/` changed, `tests/player.rs` where `sim.rs` did, and old against new timed on tools/timing-states.txt and a slow face-down hand (7JR7ZTZ6 a7-r22).
3. A stage that gains under about 10% is left out, and said so. Stages left when a chat ends stay here as this card.

Done = each stage landed or left out with its number, and README's speed line updated.

## An LLM choosing over the advice, as a way to play this repo supports: the comparisons, the 25 seeds, the README

Where: local (bot runs on the benchmark seeds, natively; the agent runs through the owner's Mistral Vibe sign-in)

_The owner asked for it ("for me its exciting high prio stuff"; "get the llm + advisor more forefront in readme as an option this repo supports"). On the batches: "i merely want to establish a baseline at this point that can be built on later, not some super strict bot vs llm thing". So each model's batch plays the newest advice, none is replayed to match another, and that the versions differ needs no saying ("if i wanted fair comparison i would pause work", 2026-12-25). The comparisons of step 1 don't hold a batch up._

What there is: `tools/botrun.py --strategy agent` with `tools/agent_play.py`: a model decides the blinds, shops and packs, one session a run, and the advice plays every hand.
- `--agent-view advisor` (the default) shows it the advice's options and numbers and lets it run `balatro-advisor whatif`; `--agent-view game` only what the game shows, the moves in a neutral order. `--resume` goes on with a crashed run.
- It runs through Mistral Vibe, Claude Code, Antigravity or Codex (`--agent-cli`, `tools/cli_session.py`), in a cloud session too (Claude Code), and on rented Colab machines (`tools/colab_run.py`; `--models cli:model,...` plays a series on one machine, `--probe` checks it).
- Runs are in `bot/shops/` with `strategy: agent`, each decision beside the advice's pick in `bot/agent/<run>.jsonl`. The vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md` has every run so far.
- The Vibe runner (`vibe_run.py`, `BAV_VIBE_RUN`) and the list of paths hidden from the agent live in the owner's vault, so Vibe runs only on the owner's main PC.

Where it stands:
- *5 Nano at high, 25 seeds, cd39904:* 2 won, mean ante 5.36, beside the bot's 4 and 5.76 (412d099): no difference 25 seeds can tell. Nano skipped 41 of the 122 blinds the advice called "close" or "not modelled"; the bot plays all of those. Whether that helps isn't known: a lead for step 1. No more of Nano.
- *Sonnet 5.5 at high, 27ad520, now playing* on the owner's word: on the main PC alone (`--colab none`), on the secondary account, that of the chat that started it. It goes on only from a chat on that account (the tools refuse another). Colab's machines may join: stop `bench_split.py` by its PID (the run in play goes on by itself), then start it again; it finds the batch and its seeds.
- *For the vault's LLM table, a local chat to copy:* BAVANG02, Haiku 5.5 at high, the advice's view, cloud session, label `agent-haiku-high-cloud-17d6d15`: lost at Ante 3 (The Needle), 19 decisions, 4 overrides, 0 fallbacks, 7.2 minutes (5.1 analysis, 1.8 the model), 452,905 tokens, $0.017 notional, never ran `whatif`; kept in the fixtures' `bot-cloud/`.

Worth: one seed so far says the advice's view matters. BAVANG02, 5 Flash at high: with the advice's numbers Ante 6 (81 decisions, 19 overrides, 70 minutes, about EUR 0.65 of the Vibe plan's monthly EUR 255 allowance; nothing billed past it), in the game view Ante 3 (11 minutes, EUR 0.06); the bot alone Ante 2-3 in all ten runs there. A 25-seed batch at 5 Flash: about 25 hours of the main PC and EUR 16 (each call resends the session, so cost grows faster than a run's length).

What it changes: neither the advice nor the bot's own picks.

1. **The comparisons**, one run each a seed, on BAVANG02 and 3-4 more seeds where the bot dies early, with `-v`: the advice's view against the game view; a session that starts afresh each ante with a summary of the run's moves and plans (a flag, default off) against one session per run, on time, allowance and play. Pick by allowance, time and whether the play reads sound to someone who knows the game, not by one seed's ante. (The model deciding everything, hands too, is the owner's own curiosity in their balatro-agent repo, not this card's.)
2. **Freeze the agent's guide** (`agent_play.py` `GUIDE`, `GUIDE_GAME`) and the setup before a batch: one tuned on the 25 seeds' own runs reads better than it is. The seeds used in step 1 stay in the batch, their step 1 runs apart. The agent can still read this repo's docs, which name a few benchmark seeds' outcomes (this file, `docs/queue-history.md`); saved runs, the owner's history and the fixtures are hidden (`HIDE`, `tests/test_agent_hide.py`; on the main PC only since 2026-12-21).
3. **More batches** (`tools/bench_split.py` plays Claude since c83742b and 33097c4): the owner says go before each, as it holds the main PC's heavy-job slot for about a day and uses the month's allowance; a new model only after a one-seed try in the vault note. In a worktree of one commit, as the note gives.
   On Colab instead of the main PC, still needed: `--bench`'s skip of played seeds and `--resume` with `--strategy agent` (untested; a machine left alone lived 117 minutes, longer untried, so a batch must go on on a new one; the seed cut off starts over and counts as a restart, not a loss). At most two machines, 13 and 12 seeds. For an unattended LLM batch use the high-RAM CPU machine (`--machine cpu`, the owner's word), not `bench_split.py`'s v5e: it does the same work for about 4.7x fewer units (0.26 units/h at 15.5 jobs/s against 3.43 at 43.6) and the hours don't matter then. For 25 seeds about 10 units and 16-20 hours on two CPU machines, against 55 units and 8 hours on two v5e.
4. **A way to play anyone can set up:** the Vibe runner moved into `tools/` with its sandbox (read-only, the agent's own copy of the state, no MCP servers, the run's earlier data hidden), no path of the owner's vault left in the code (what to hide: the advisor's data folder and the fixtures, plus a setting), the model and thinking settings, and in docs/development.md the setup: Mistral Vibe installed and signed in on the person's own account (its own CLI run headless, never its key handed to other software), the game native or with a window, one command. Other agents only if the owner asks.
5. **The README:** the results are done (the bot has the picture, each model with a full batch a row in the table under it; "less is more"; `tools/bench_image.py` adds a batch, `status.py` says when one is missing). Left, with step 4: the one command that plays this way and what it needs.

## Skip both blinds to keep the Juggle Tags for the boss: the advice only counts them on the next blind (gap 39)

Where: any (saved blind selects; no game needed)

Not beside the other skip cards (the same skip-or-play code).

_In play: before a boss you can't beat, skipping the Small Blind for a Juggle Tag and then the Big Blind too gives you the extra cards against the boss. The advice never looks at that line: where it was the winning one, it called the Small Blind close, or said play._

Worth: the owner's 11 saved Small-Blind selects with a Juggle Tag on offer; 16 of the bot's with a skip verdict on 5 seeds (repeats included), 4 of them before a boss the advice gave no chance (3 seeds). Selects where you already hold one aren't counted. One run was won this way; how many more it would turn: not measured.

The case: BAVANG17 Ante 8 (LLM batch cd39904), `bot/shops/BAVANG17-7/a8-r13-077-blind.jkr` (Small), `-078-` (Big), `-079-` (Violet Vessel, 1,200,000). A Double Tag is held and the Small's tag is a Juggle: skipping it gives +6 hand size for the next round played. As the board is, the boss reads 0.00. At the Small the advice read 0.030 either way, "close"; today 0.040 against 0.020, "play". After both skips, same board and money, it reads the boss at 1.00. The model skipped both and won, not by plan: it wanted the cards for the Big Blind, then skipped that on its numbers (0.030 against 1.000).

What's wrong: with the Small on offer, the skip side always plays the Big Blind (`advise.rs` skip-or-play, `between` and `through`), so the Juggles are spent there. In the game they wait for the next round played (tag.lua `round_start_bonus`, fired from game.lua `Game:update_draw_to_hand`), the boss if the Big is skipped too. At the Big Blind the chance is counted, but where its tag isn't valued there is no verdict and the bot plays, stopping halfway: (c) in "What's left of gap 39".

1. Measure first (scratch build): on the saved Small selects with a Juggle on offer or held, the skip side's chance through the ante with the Big skipped too (no shop before the boss, the Big's reward and tag left out) beside today's. How many verdicts move, and are they right by simulation?
2. If it pays: the skip side takes the better of the two lines, and its text says which ("then skip the Big Blind too: +6 hand size against Violet Vessel").
3. With it, the narrow part of (c): at a Big Blind with an unvalued tag, say skip where skipping is far ahead on this ante's chance without the tag, and not where only the rent saved puts it ahead (the four rental fixtures there stay as they are).

Changes skip-or-play's verdicts and the bot, which follows them. Test level 1 with step 1's selects old against new; level 2 on the two saves above. Done = both saves say skip, no other verdict moves unexplained, a fixture for each; or the measurement says it isn't worth it.

## Skipping blind after blind: does the advice count what the missed shops cost the build? (an analysis)

Where: any (saved blind selects; the runs' logs are in the fixtures repo's `reviews/skip-chains-2026-12-25/batch-logs.tgz`; no game needed)

Fine beside the other skip cards: it changes no advice code, its answer is written.

_In play: each skip looks fine by itself, but after many of them the board has hardly grown and the late bosses are out of reach._

The problem. A skipped blind gives a tag and gives up a shop. One skip for a good tag is often right, more so with Double Tags. But jokers and deck are built in shops, and a run that keeps skipping can live through the ante in front of it and still arrive at Ante 7 or 8 with nothing that beats it. Does the advice's own number say so?

Not wanted: a rule or factor for "you have skipped a lot lately" (the owner, 2026-12-25: "some hardcoded magical bs modifier anyway, because the numbers should say something like this by themselves, right?"). If a missed shop is priced right, a board that has fallen behind makes the next skip look worse without one.

What the advice counts today (read at d07ab02): a skip has one shop fewer before this ante's boss and one fewer before the next ante's (`after_skip` in the skip-or-play block), in both chances and in the strength at the next ante's boss. By Ante 8 doesn't have it: there the sides differ by money, the tag, Blue Seals' planets, the Double Tags kept and what grows from a skip (`play_long`, `skip_long`), and money past the cap buys over the same number of shops on both. So what the shop would add past the next ante is left out, but for what that strength stands in for. The walks' shops also sell jokers only ("What's left of gap 39" (j)), which may read a shop low.

What the numbers say (medians on 556 blind selects with a valued tag in three 25-seed batches: 412d099, cd39904, 27ad520 without BAVANG02; the same seeds, so not independent; `reviews/skip-chains-2026-12-25/`):
- Skipping for a pack or joker tag costs 2-5% of the next ante's chance and lifts By Ante 8 by about 15%. For a money tag the next ante's chance is even or better; on 136 of the 268 skip verdicts it reads no lower than playing's.
- Skipped, of the blinds with a choice: the bot 93 of 276, Nano 133 of 264, Sonnet 124 of 265, the owner about 15%.
- The chance at the next ante's boss, shown at an ante's last skip-or-play, on the runs that got through that ante (Antes 2 to 7):

| skipped of the last 4 | cases | expected through by the advice | got through the ante |
|---|---|---|---|
| 0 | 31 | 23.1 | 25 |
| 1 | 95 | 61.6 | 70 |
| 2 | 79 | 58.9 | 66 |
| 3 or 4 | 59 | 37.3 | 47 |

One ante ahead, then, the advice is too gloomy after many skips, as elsewhere; if skips in a row cost more than it says, it's further on. From Ante 4 the chance shown is lower after 3 or 4 skips (0.31 on average, 29 cases on 11 seeds, against 0.56 after none to two): those boards are weaker, whether from the skips or because weak boards get told to skip.
- Whether skipping wins or costs runs isn't known: at 56b00e3 the bot following its skips came out slightly ahead of the bot playing every blind, no difference 25 seeds can tell (`--never-skip`). Nano won BAVANG17 with 10 skips, though Ante 8's rested on two Juggle Tags.

The case: Sonnet over the advice at 27ad520, BAVANG03 (`bot/shops/BAVANG03-5`), skipped 11 blinds, all six Small and Big Blinds of Antes 5 to 7 among them, and lost to The Serpent at Ante 7 on its Ante 4 board plus Walkie Talkie. The advice said skip on five, close on three, nothing on three (tag not valued), its value for skipping the higher on all 11. None of Sonnet's reasons named the shop given up. At Ante 5 the next ante's chance said skip (0.11 playing, 0.20 skipping) with the missed shop counted: a Small that pays nothing, two rentals charging rent. The bot (412d099), about as poor there on a somewhat stronger board, was told to play the Small, found a free Negative Cavendish in the shop after it (a Negative Tag its kept Double Tags had left) and reached Ante 8. 

A second: BAVANG16 (`bot/shops/BAVANG16-9`), 11 skips, ten of them the advice's own verdicts (the other had none: tag not valued). It lost to The Head at Ante 7, 177,367 of 220,000 before a last hand forecast at 6,553, in debt from Ante 5 until Ante 7's Garbage Tag. The bot (`bot-colab-split-412d099-b2/shops/BAVANG16`), the same up to Ante 3's first shop, skipped 8 of the 11 and played the Small Blinds of Antes 4, 5 and 6. Both got The Family from Ante 5's Buffoon Tag; the bot also found Brainstorm after Ante 5's Small to copy it, and lost at Ante 8's Small. Sonnet was told to skip that Small (`a5-r7-047-blind`; the bot's is `a5-r8-057-blind`), but at -$3 with three rentals it couldn't have paid Brainstorm's $10 anyway: the pair shows a board and money already behind by then, not what that skip cost. Two pairs, not a proof.

Is a missed shop priced at what it's worth to the build, and if not, where does the number lose it? Leads, not steps:
- Where it's counted it costs little, less than a round's rent on some poor boards. Is that right, or are the walk's shops too poor (jokers only)?
- What is one more shop worth past the next ante, on boards that still need jokers and on full ones? About nothing may be right on a finished board.
- Price the runs' long chains with that counted: does the verdict turn by itself as the board falls behind, and at which skip?
- What did the chains that worked have: tags that built the board (a Negative, a Rare), or money?

The trap: few runs, and a chain is as much a sign of a weak board as its cause, so comparing runs that skipped a lot with runs that didn't proves little. No judge reads skip verdicts yet; the owner's choices at saved blind selects are the nearest thing. "The numbers already say it" and "it can't be told" are fine answers.

Related: "What's left of gap 39" ((j), and (c) on the rent), "Skip-or-play's kept Double Tags".

Worth: every blind select skip-or-play shows; how many verdicts it would move isn't measured.

Done = a short written answer: what a missed shop is worth, whether the advice leaves it out where it matters, and how many saved verdicts that would turn. What's worth building becomes a card of its own; the rest is closed with the reason.

## Skip-or-play values the Coupon, Orbital and Top-up Tags, and the Meteor Tag's planet odds (gap 21)

Where: any (the owner's saved blind selects)

Not beside the other skip cards.

Worth: on offer at 52 of the owner's 451 saved blind selects with a choice (Coupon 19, Top-up 17, Orbital 16), skipped at 8 (Coupon 4, Orbital 3, Top-up 1); in the 412d099 batch 29 of 277 (Coupon 15, Top-up 12, Orbital 2), 22 of them with a Double Tag held. All read "not modelled", and the bot plays. The Meteor odds reach every Meteor verdict; Telescope was owned in 5 of the owner's 92 shops where they bought a Celestial Pack (all Ante 5+). How far a verdict moves: not measured.

What to value, each on a measure the advice already has, each its own step (tag.lua `Tag:apply_to_run`):
- **Orbital:** +3 levels at once ('immediate'), beside the Meteor Tag's planets (`value::add_levels`), on the hand the tag names: the game sets it per ante and blind and the save has it (`Tag:set_ability`, `G.GAME.orbital_choices[ante][blind]`). In the owner's BAVANG15 it was Full House, tripled by two Double Tags (+9 levels), and they won on Full Houses.
- **Top-up:** up to 2 Common jokers into empty slots at once.
- **Coupon:** the next shop's first jokers and packs free ('shop_final_pass'), through the money's walk (`money_value_with`). Copies act one a shop, so Doubles spread them over the shops that follow.
- **Meteor's odds** read the pool the game offers, 5 in 9 until a secret hand is played (`advise::main_planet_share`). Left: a planet you hold or that is for sale is out of the pool unless you own Showman (card.lua `Card:set_ability`, common_events.lua `get_current_pool`), and Telescope puts the main hand's planet first (card.lua, `v_telescope`), for the shop's Celestial Pack too (gap 10). So Meteor is undervalued, toward play.

D6, Voucher, Boss and Standard are "Anaglyph Deck: the rest of what its tags do" (d).

1. Read gaps 21 and 39 and the skip-or-play tag `match` in advise.rs. Finish the Meteor odds, then Orbital, Top-up, Coupon, each proven before the next; stop after any whose worth turns out small.
2. Prove it by the workflow (level 1; `skip_verdict` fixtures from the owner's skips on Coupon and Orbital); record in gaps 21 and 39 and the register's tag row.

Done = the owner's Coupon, Orbital and Top-up selects get a verdict, and the Meteor Tag's planet odds are the game's.

## Skip-or-play's kept Double Tags: the later tag valued at its ante, its chance from the advice's own verdicts (gap 21)

Where: any (the owner's saved blind selects)

Not beside the other skip cards.

Worth: the kept side is in every verdict where a Double is held with a valued tag on offer (161 of the owner's saved selects with a choice). Counting it moved 14 of 51 sampled verdicts, 3 of them against the owner's plays (Economy x6 at Ante 7, Meteor x2 at Ante 2, Garbage x3 at Ante 3). How far this refinement moves them: not measured (the kept factor was ×1.04-1.83 in the sample). On two of the bot's skips for money with a Double held (BAVANG20 Ante 3, BAVANG24 Ante 2), by rough arithmetic, at most about 9% on playing's value, twice that at the bot's skip rate, against skips that lead by 48% and 57%.

What's wrong (gap 21's "Left"): playing keeps the Doubles for the next tag skipped for, and that later tag is
- valued on the board as it is, as if taken now: a tag at Ante 8 lifts fewer antes than one now;
- counted as often as the owner skips, 15% a blind (`TAG_SKIPS`), but 12 in 42 at Antes 7-8, and the bot skips 34% (93 of the batch's 277);
- in playing's By Ante 8 alone, under the measure's square root, where the skip side's copies of a money tag count in the strength at the next ante's boss too. There they are from almost nothing late (+$240 at Ante 7: ×1.001 against ×1.19 in the long run) to a third of the long run's move early (Handy ×4 at Ante 4 ×1.41 against ×2.91; Garbage ×3 at Ante 3 ×1.11 against ×1.33);
- for a money tag, valued on the money after this round with nothing spent in the shops between: high where a shop comes first and the money lands past the planet-level cap, where `Spending::factor` rises. A2LFYPWG Ante 3 went close → play on this (kept ×1.08 → ×1.16; the owner played). The base should come from the play side's own walk to that blind (`money_value_by_shop`).

Value the kept copies through a `LongRun` from the ante the later skip comes in, and each later blind's chance of a skip from the advice's own skip-or-play there (or the owner's rate by ante). Count them where the skip side counts its copies too: this ante's chance for the Big Blind's tag, which acts before the boss, and the next ante's chance and strength. Then rerun the 51 states (`patches/gap21-double-tag-sample-2026-12-05.txt`).

Watch the fixture `skip_or_play_double_tags_kept_economy_plays` (A7LD1T91 Ante 7, Economy x6, +$240 at $112; the owner kept the Doubles, skipped Ante 8's Big Blind for a Charm Tag x7 and won): it expects close or play and is close by about 2% (×1.027 against ×1.05, H122), and lowering the kept copies can turn it to skip.

Changes valuation (`kept`): docs/workflow.md step 4, `skip_verdict` fixtures; only a judge of skip verdicts would settle it (gap 39).

## Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

Where: any (tag.lua, the saved blind selects and shops)

Not beside the other skip cards.

_In play: every skip the deck offers gets an answer, a Double Tag too, and money a skip already won counts in the shops after it._

The deck's one rule is a Double Tag at each boss beaten (back.lua `Back:trigger_effect`), so its gaps are all in the tags. Counted already: held Rare, Uncommon and edition Tags at a blind select, and a held Investment Tag.

Worth: in the 412d099 batch 55 of 277 choices got no verdict for one of the tags in (c) and (d), 39 with a Double held (Standard 14, D6 14, Double 13, Voucher 8, Boss 6); the bot plays there, as the owner did at every one of their 91. (b): about 12 shops in 7 of the batch's runs, 7 of the owner's in 5. (g): Diet Cola was on offer in 8 of the owner's 53 runs and owned in 1; the bot owned it on 1 seed. (e), (f) and how far any verdict moves: not measured.

- (b) Tags still waiting that nothing reads: a held Coupon, D6 or Voucher Tag at a blind select, and in a shop an edition tag the first row didn't use up, which gives the next joker without an edition that a reroll shows its edition, free ((f) of "What's left of a skip tag's jokers"). Coupon and D6 copies act one a shop (tag.lua `shop_free`, `shop_d6ed`).
- (c) A Double Tag on offer has no value: skipping for it is one more Double to keep. `kept` prices d Doubles against none; this needs d + 1 against d.
- (d) Standard, D6, Voucher and Boss Tags, left out because the owner never skipped for them. With Doubles a Standard Tag opens that many more Mega Standard Packs; a Boss Tag's copies only roll the boss again, so a Double adds nothing. Value them from what the advice has (a Standard pack, a reroll's money, a voucher on offer, the boss reroll's value), the cheapest first; stop where the worth is small.
- (e) The Doubles still to come: `kept` counts those you hold, not the one each later boss gives. Where copies simply add up, holding or spending today's costs the same either way; Economy's doubling, the best of several packs and jokers past the free slots don't. Measure on 20 saved selects before building.
- (f) The long run plans no later skip (but `kept`), on a deck where the bot skipped 3.7 times a run (Throwback's growth: gap 39 (ii); money of a skip straight after a shop: gap 39 (i)). It is the same for most options: first find where it could turn a pick.
- (g) Diet Cola makes a Double Tag when sold (card.lua), shown as `Utility: ... value not simulated`. Its worth is one more Double, timed before a skip: price it with (c).

Test level 1: the saved selects and shops above old against new, every moved verdict explained. Done = every tag has a verdict or a reason on record why not, (e) and (f) measured, and gap 21 holds a short list "Anaglyph Deck: what is counted, what isn't".

## Every deck: the advice reads its rules, and the bot plays it

Where: local (short bot runs on each deck; step 1 is the Lua and the code, and runs anywhere)

After: Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

_Asked for by the owner 2026-12-23 ("i think we should have a card and modifications to play on any pack or whatever these are called"). A direction check may move it by its worth, but Anaglyph Deck's own gaps, the three cards above, stay ahead of it ("if we dilute it to all kinds of decks [...] im much less likely to notice such gaps later")._

_In play: on any of the game's 15 decks the advice counts what that deck does, or says what it leaves out._

Worth: nothing on the runs saved so far, all on Anaglyph Deck (the owner's 53, the bot's 363). It is for other players, and the owner on another deck: today nobody knows which decks the advice reads right.

What there is: `tools/botrun.py --deck <NAME> --stake <NAME>` starts any deck; `--bench` is fixed to Anaglyph Deck at Gold Stake. The advice works from the save, so what a deck changes at the start (cards, hands, discards, slots, money, vouchers) should come with it: not checked. Read by name or rule in the code: Plasma Deck's balance (`engine/board.rs`) and bigger blinds (`save.rs` `ante_scaling`), Green Deck's money (`no_interest`; its own card), Ghost Deck's Spectral cards in the shop (`spectral_rate`).

Some of the long run's yardsticks were made on Anaglyph Deck; step 1 lists those too (no effect on a pick measured). Plasma Deck first: every joker on offer is compared with a typical find, a ×1.25 Mult joker (`value.rs` `stand_in`), a steady ×1.25 of score on other decks. Plasma averages chips and Mult before multiplying, so there it is about ×1.04 at 200 chips × 20 Mult and ×1.44 at 100 × 400. Then Black and Painted Deck's slots against `ANTE8_SLOTS` (from boards of 5-6 slots).

1. A table in docs/design.md, a row per deck: what it does (game.lua `P_CENTERS` `b_*`, back.lua `Back:apply_to_run` and `Back:trigger_effect`, any other place that names a deck), and whether and where the advice reads each rule. Look past the start of a run too: what the projected shops and later antes assume (no face cards, Checkered Deck's two suits, Erratic Deck's random ranks).
2. One bot run per deck, natively, at Gold Stake, the same seed: it starts, ends without an error, and its plays score what the advice showed. About 15 runs of 15-20 minutes, in parts of 50 minutes, or on Colab. This says the rules are read right, not how well the bot plays.
3. Fix what steps 1 and 2 find, the largest first, by docs/workflow.md; what is left shows as `not modelled` in the text and the JSON.
4. `--bench --deck <NAME>`, labelled so its rows never mix with Anaglyph Deck's in `tools/status.py --bench`, and `tools/bench_image.py` naming the deck from the rows. Whole batches on another deck are the owner's call (about 5 hours and 13 Colab units each). Suggested 2026-12-24, not decided: BAVANG01-25 stays the measure over time, and a second series plays the 15 decks on 2 new seeds each (named before the first run, never tuned on). Two runs say nothing about a deck's strength, so each run lost by Ante 2 is read for whether the advice misread a rule, took a risk it showed, or was unlucky at a high chance.

Not in this card: the Challenge Decks, and other stakes ("The bot at Red Deck White Stake, against balatro-engine-sim").

Done = the table, a clean run on each deck, each missing rule fixed or shown as `not modelled`, and README saying which decks were checked.

## What's left of gap 7

Where: any (the saved shops and packs)

_In play: which of two close options comes first, or whether to buy at all, sometimes hangs on the simulation's luck._

Worth: on 54 saved shops (36 the owner's, 18 the bot's) at seeds 42-44 the first take differs by seed in 7: buy or keep in 2, between two options worth taking in 4, a Spectral Pack against a sale in 1. On 5 of 36 of the owner's packs another card led than at 2,400 rounds, 0.5% of rank lost on average. The 3% margin alone held back an option ranked above leaving in 115 of 673 of the bot's shop visits, 2.1 a run (69 rerolls, 13 Celestial, 9 Standard Packs, 24 others), up to 5.3% of rank a run if every gap were real (an upper reading: the best of several near-ties is biased up; the fixtures' `patches/gap10-standard-2026-12-24/margin_cost.py`). A run's money or chance: not measured.

What's wrong, in docs/design.md gap 7 ("Left"), each its own step:

(a) **Begin here, a lead to test: a tarot's or spectral's odds are read on 150 rounds** (`tarot_values`, `full` in `TarotBudget`), and their luck moves picks. Sort the moved picks first; which kind the 5 were isn't known.
   - Between a tarot and skipping or a money card: pair this ante's chance as `odds_at` does a screened tarot's, its change on its own 150 rounds against your board's on the same 150, on top of your board's 300 (`base_odds`). Almost free, but it moves every tarot alike, so it can't settle two tarots; and the 300-round run, already on your board's rounds, lost 0.4%.
   - Between two tarots: more rounds for the close ones (a race) or for all (600: +14% on the one pack timed, over the 10% limit).
   - Leave the next ante out: a tarot there is already read against your board on the same rounds (`reach_now`), and `base_odds` has only 100.
   - Judge every variant against one reference: many rounds, the same for every option and skipping, on a seed no variant used (the 2,400 above were neither). Measure time and picks on packs, on shops with a tarot or spectral on offer (382 of the owner's 2,104; 643 with those holding one) and on held ones in a blind (288 of 2,423 hands): one budget. Scripts: `patches/deck-shaping-count-2026-12-21.py`.
(b) **The joker pool** (read beside your board since H120): at the bot's 100 simulations every board plays the next ante's boss on 33 rounds, and a chance under 3 wins in them (9%) reads as none; 60 there is untried (`spec_rounds`; time included). A board that won every one of the screen's rounds (98% shops) gives a joker nothing to be read against.
(c) **The error is read short** of the spread by seed: about 1.5× for jokers and sales, 2-2.5× for packs, vouchers and planets, because it leaves out the long run's rounds, the pool's screen, and a pack's, reroll's, tarot's or voucher's own estimate. The long value has no error term (`noise` is empty on a Standard pack), a pack's floor at skipping makes its luck one-sided, and a deck change of another length (a Standard pack's card, Cryptid, The Hanged Man) isn't paired with your deck (`sim::shuffle`). BAVANG10-9 a4-r11's Standard Pack stood −11.6% to +16.1% on six seeds, its error read at 3-7% down and 4-13% up.
(d) **The 3% margin's left-out worth:** a joker the long run lets go anyway, or a perished rental, differs from leaving by a round's rent and its sale, inside the margin, so keeping your money comes first shop after shop while the rental costs $3 a round. Closes only with gaps 33 and 36 (a).
(e) **Ranks near zero:** the money's step-shaped estimate still decides. Card Sharp's sale in the bot's BAVANG03 Ante 3 shop is a finding on 2 of 3 seeds (fixture `shop_card_sharp_sold_after_buying`, pending).
(f) **Smaller:** a chance of none or all of its rounds read as sure (the rule of three not counted); no more rounds where options are close (rule 6); skip-or-play still in a 3% band; `compare::over`'s one-luck reading a switch, not a blend; packs at the blinds before the boss read from their mean chance, above the mean of their cards' readings at an easier blind (15 of 55 shops have such a blind under 90%); two rules for a money card (`money_only` takes Immolate as your board).
(g) **A shop where a round is nearly lost** (docs/design.md gap 7, "A hopeless round's options told apart on the margin alone"). Low worth: where every rank is at the floor, the bot got through the ante 0 of 44 times.
   1. Option and leaving both at the floor in every round this ante: the margin tells them apart on the long run and the next ante's read-off strength alone. The first move in 1 of 34 of the bot's trouble shops (BAVANG09-5's Ante 5 at $23).
   2. A leader by value whose own chance's error keeps it from being found better than leaving goes below leaving, while an option it beats goes above: 3 of the 34 (none at the top), and at the top in 1 of the owner's 5 (41EW553P's Ante 5 at $20: Venus at 3.2× leaving below it, a reroll at 2.2× first). Placing leaving as a race does (D8: kept when the leader can't be told from it) would mend it in every shop.
   3. The noise reads a chance at its floor three ways (the hardest round by the floored survival's slope, a blind before it as a step, the next ante cut off): one way for all, the slopes of the floored chance.
   4. The floor is put on the walk's result (`max(walk(p), floor)`), which erases a lift the shops ahead give a lost round under 3 wins; `walk(max(p, floor))` keeps it. It erased a reroll's lead this ante in 1 of 21 shops, leaving's in 2.
   5. The swap race counts this ante's blinds before its hardest round as one (`SwapRound::before`, `evaluate_candidate`) where the ranking floors each: with the Big lost for every swap, two sales leaving the Small at 60% and 5% read the same there and 12× apart in the ranking. `now_floor.powi(lost)` matches it. And the race and `swap_measure` floor on the mean (`p + (1 − p)·floor`), the ranking by `max(p, floor)`.
   6. No test pins the per-round floor in the ranking, so one floor on the product could come back unnoticed. A unit test of two options apart only at a blind before, under a hopeless boss, needs the survival pulled out of `analyze_as_given`'s closure.

1. On the 54 shops (`tools/shops-gap7.txt`; `analyze --file <jkr> --seed <s> --json`, seeds 42-44) and (a)'s packs, measure which letter decides the most picks or buy-or-keep calls by seed. Take that one.
2. Diagnose what luck or left-out worth it is and where the code reads it, or doesn't. Then fix that stage generally: luck gets an error of its own and the margin narrows only by what is then read; left-out worth stays in the margin until its gap closes.
3. Prove it by docs/workflow.md (level 1; the 54 shops against the base: spread over error by kind, picks and buy-or-keep by seed), record in gap 7, commit as `noise:`. Amend this card with what's left.

Code: advise.rs `clearly_better`, `SHOP_TIE`, `slope_at`, `rank_options`, the noise block in `analyze_as_given`'s `valued` closure; advise/compare.rs `Noise`, `over`. JSON per option: `vs_keep {gap, error_down, error_up}`, `beats_keep`. Fixtures also: shop_mail_in_sold_rich, shop_gluttonous_spent_below_interest.

Done = one letter closed and proven, the rest left here.

## The simulated player at The Mouth: 25 points under Best play on one hand

Where: any (the owner's saved states)

_Moved up 2026-12-23 by the direction check: 39 of the owner's saved hands on 10 of 53 runs are played at The Mouth (counted 2026-12-23), and the same player reads the boss in the shops before it. Count first how often its first hand is the wrong one to lock._

_Found 2026-12-05 by the owner's BAVANG15 run (a5-r11, `BAVANG15/1796488622266-a5-r11-SelectingHand.jkr`): The Mouth's row read 64.3% where Best play's Two Pair read 88.9% (the owner: "i wonder which sees the actual chance better"; they won it). After Best play's first move the same simulated player plays both, so the likely 25 points is its own first move, the hand it locks The Mouth on: not checked. The same player plays The Mouth in the shops' survival before it. Changes the simulated player; the player benchmark (D9) and step 4._

Worth: The Mouth in the owner's saved in-blind states: not counted; one state measured, 25 points.

## Your board's baseline on a full row holds a typical find past the slots (`l0`)

Where: any (the code and the owner's saved games)

_In play: with every joker slot full, selling or letting a joker go is judged against a board with one joker too many._

Worth: it's on every row the long run sees full (the owner's history holds 1,785 full rows across shops, blind selects and packs). A let-go, a sale and anything else read against `l0` there meets a board about ×1.25 too strong. How far it moves a pick: not measured.

What's wrong: `LongRun::fill_split_with` adds a stand-in for a typical find (×1.25) whenever there is no option, without checking for a free slot, so on a full row `l0` (your board, the baseline every `ratio` without a sale divides by) holds one joker more than the slots. Readers: the keep-or-let-go's loss (`let_go_score / l0`), a sale's long run, a pair with no sale (`pair_ratio`), a Negative on offer (`long_of(j, None) / l0`; also one bought on a full row with nothing to sell, 0 of 80 saved shops with a Negative), the round-changing parts. Some compare two boards that both hold the stand-in, so it cancels; some don't.

The money's walk past the cap avoids it by a second baseline (`LongRun::swap_ratios`): each of yours read as a copy bought in its place, kept whatever its fate, where `l0` lets it go where the long run does (how far apart: not measured). Once `l0` is right, `swap_ratios` goes, for `l0` over `sell_base`.

1. List each reader of `l0`: on a full row, does the board it's compared with hold the stand-in too?
2. For those where it doesn't: measure on the owner's full-row shops (`BAV_SHOP_STATES`) how far a pick or a By Ante 8 moves with the stand-in only where a slot is free, before building anything.
3. If it's worth it, fix it in `fill_split_with`, or each reader against its own footing; prove by docs/workflow.md (shop check on full rows).

Done = every reader compares like with like, or gap 17 records why it doesn't matter, with the measurement; `swap_ratios` retired (keeping `sold_base` for lasting jokers on perishable full rows, where `sell_base` is empty, and measured first on a few full rows holding a growing joker).

## The money's walk on a board with rentals against a judge that spends for rent

Where: any (the shop judge on saved shops)

Not beside the other shop judge cards.

_In play: with a rental joker the advice expects too much from its money._

Worth: 12 of the 25 `money_finds` shops hold a rental. There the lift the advice expects from its money reads 0.063 high at the next ante's boss against the judge's "spend8" policy (mean absolute error 0.093) and 0.020 high against the best of its three policies shop by shop (0.067), against 0.006 and −0.017 on the 13 without. How many of the owner's shops hold a rental, and how far it moves a pick: not measured (the lift is leaving's, which every option is compared with).

Both sides charge $3 a rental at each round's end before the interest. Much of the lean is the judge's policy, not the walk: spend8 and spend buy down to $2-3, and the rent then takes the interest (EH6FFRAK a2-r2: cap 0.744, spend8 0.452, the advice 0.648). A lean against every policy stays on 8I93CDBG a3-r6 (the advice 0.245, the judge at best 0.093), CFWUUN7H a1-r2, BLZMQ7NJ a3-r7 and RB51DNGQ a3-r7.

1. Read gap 17's money_finds paragraph and the register row "The money's walk".
2. Give the judge a policy that plays as the walk chooses, its buy bar and reroll cap picked per shop on trials of their own (not the best of three on the same trials). Run money_finds (`BAV_FINDS_QUICK`) on the 12 rental shops with it.
3. On the four shops above, follow a walk and a judge branch shop by shop (money after rent, what each buys and rerolls) and name where they part. Say what a fix can be worth before making one: a fix to the walk is an advice change, one to the judge a tool change.

Done = the walk on rental boards measured against a judge that spends for rent, and what's left fixed or recorded in gap 17 with its worth.

## The money's finds combined on the hands they act on (gap 17)

Where: any (saved shops; the patch is in the fixtures repo)

_In play: how much the shops ahead are expected to help, when the money buys more than one joker._

Worth: it reaches every shop with money to spend, but little room is known. The version tried moved the first option on 1 of the 25 `money_finds` shops (an Arcana Pack → leaving), and on the 13 without a rental today's adding reads the next ante's boss only 0.006 high (mean absolute error 0.045, about the judge's own). Only picks can show a gain. Stop after step 2 if the two causes can't be told apart.

The walk (`money_value_with`, `Kept::Chances`) adds the gains of the jokers it finds. Combined as the game puts a score together instead (Chips and +Mult adding within their term, the terms and ×Mult multiplying), it read that boss 0.072 high (docs/design.md gap 17, "Tried 2026-11-29"). Two possible causes, not told apart:
- each find's gain is measured alone on your typical hands, and jokers acting on different hands may not stack. On S1XKN84L a1-r1's empty board, on the share of the target reached: Sly + Jolly, both on a Pair, ×4.13 against 4.35 multiplied; Sly + Crazy, a Pair and a Straight, ×2.83 against the better one alone's 2.67; but Jolly + Jolly ×3.97 against 4.8 added within Mult;
- jokers with no scoring step (retriggers, rule changes) were multiplied.

The patch: `patches/gap17-finds-by-parts-57af726.diff` (`score::joker_parts`, `sim::typical_hands_parts`, `Parts`, `Owned::combined`, two unit tests; drop its `BAV_DIAG_PARTS` print). The walk has moved into value.rs since: port it.

1. Port the patch; its two unit tests pass.
2. Tell the causes apart: on the 25 shops, the walk's units (each find's `Scores::ratio_for`, or the typical hands' mean score, which no target cuts) for pairs the walk buys together, against the same pair simulated together: same hands against different ones (`sim::typical_hands_detail`), and the jokers with no step of their own added rather than multiplied.
3. Fix what that shows: finds combined on the hands they act on, as the game's score combines them on one hand. Measure the advice's lift (`analyze --json`: leaving's `survive` and `survive_next` less the board's chances; about 50 minutes for the 25) against the judge's last numbers if its leaving hasn't changed since, else `money_finds` in full; then the 144 shop picks and the judge on every moved one.
4. Prove it by docs/workflow.md in full; record in gap 17 and the register.

Done = the finds combined as the game combines them, measured and judged, or the numbers recorded in gap 17.

## What the live page can't say yet: whether the hand wins the blind, that keeping every joker was tried

Where: any (`tools/page_shot.py` on saved states: a headless Chrome)

_In play: the page says whether Best play's hand beats the blind or is still short, and that keeping every joker was tried at Verdant Leaf._

Worth: moves no pick. (a)(1) is on every hand played, and the owner asked for it ("that would help a lot here"); (a)(2) only at Verdant Leaf. How often the owner is held up: not measured.

(a) What the core must say first: (1) whether Best play's hand wins the blind or is still short (the page isn't given the chips scored so far); (2) at Verdant Leaf, that keeping every joker was tried and lost (`play.rs` `leaf_sales`), where only the sale shows; (3) the Orbital Tag's hand, which the page calls "the hand named on the tag": the save has it (`G.GAME.orbital_choices`), the state doesn't read it.
(b) What the options' order follows. The table's win chance is your board against the boss as each row leaves it; the ranking also counts what the shops ahead still buy (`survive`). On BAVANG15's Ante 2 shop a reroll shows 73% and Ante 8 score +10%, below "next round" at 46% and ±0%, marked too close to call: by the ranking's own chance they are 62.4% and 62.6%. Both cold readers stumbled on it (`reviews/2026-12-24-live-page-says-less/`). To try: show the ranking's chance in that column. Not diagnosed: a Standard Pack at ×1.08 6th, under leaving at ×1.00, with every win chance at 100% (LK1JWUX3 a3-r5).
(c) "Left" leaves out what the joker sold to make room pays when a joker is bought (`money_after` counts only a sale a tarot needs, `committed_sale`): a Certificate at $1 with Green Joker's $2 sale shows $51 of $52, not $53. Whether the ranking misses it too: not looked at.
(d) How strong the board is for Ante 8's boss (the owner: "does the advisor show in some way how strong my joker board is for ante 8 boss?"). The projection can't be shown as it is: from Ante 5 it reads about a quarter of what boards reach (docs/design-history.md H100), so a number needs that put right and its spread said.

Also not done yet: the owner's look at one shop and one blind on the main PC after the texts were rewritten. Changes what the page says: level 1.

## One click on the live page: "this advice looks wrong" saves a fixture

Where: local (the live page)

_Raised by the owner 2026-10-25._

_In play: one click while playing keeps a questionable call, with your reason, for a later fix._

Worth: a convenience for the workflow's first step, not a better pick. Today a state is captured by hand, often later, from the history (`balatro-advisor overrides --run SEED` lists the choices against the advice with a capture command each), and the owner's reason at the moment is lost.

A "this advice looks wrong" button beside Best play and the shop ranking, with an optional one-line note. It writes the state the page shows (`real` in crates/cli/src/ui.rs) as a fixture in `tests/fixtures/private/` (the page has to know the path: a flag to `ui`, or the folder it was started in; never the history folder), the note with the advice shown and the time in it, `expect` empty for the fixing chat to fill. The replay test must skip or list such a fixture, not fail. Nothing else is asked; the page says where it saved it.

Done = that works, `cargo test` and clippy clean, the owner has tried it in a run, README's page section and docs/design.md (if the replay test's rule changed) updated, committed as `tools:`.

## Boards that meet a boss that doesn't suit them: how could the advice handle it better? (an analysis)

Where: any (saved shops and blinds; the runs' logs are in the fixtures repo's `reviews/skip-chains-2026-12-25/batch-logs.tgz`; no game needed)

_In play: a board that looks strong meets a boss whose rule takes away what it lives on, and there's little left to change._

The problem. The advice builds toward a strong board, which mostly works against any boss. But bosses differ in what they take away (discards, short hands, a suit, face cards, all but one hand) or only ask for far more points (The Wall, Violet Vessel), and which one comes is known only when its ante starts. Half Joker does nothing under The Psychic, which scores only 5-card hands; its short plays leave The Pillar fewer cards to debuff. A good player keeps room to adjust: a slot that can change, a second way to score, money or a reroll. How well the advice does that, and where doing better would pay, isn't known.

The trap (the owner, 2026-12-25): "trying to plan too much around different situations, when sometimes the[] answer is just playing a bit better or doing certain things a bit better". Strength given up for a boss that may never come is paid in every other round. "Leave it as it is" is a fine answer.

Three cases, Sonnet over the advice at 27ad520 (`bot-colab-split-27ad520-b2/shops/`):
- BAVANG04: Obelisk and Half Joker, both eternal, taken at Ante 2 on the advice, beside an eternal Burglar: three slots that could never change. Read at 94% over the bosses Ante 5 could have; it was The Psychic, and the read fell to 0. Skipping the Small for a Foil Tag brought Swashbuckler and about 76%; it lost. The bot (412d099) met the same boss with a full row and three eternals too (Bootstraps, Swashbuckler, Burglar), ones that work there, and Card Sharp, which Sonnet's run had sold for Ramen that ante on the advice; it won with two Pairs. So what was in the slots mattered, not only how many were stuck.
- BAVANG24: a board built on The Order and levelled Straights met The Water (no discards) at 66% and played no Straight in four hands.
- BAVANG17 Ante 8, Violet Vessel: just too many points. Nano got there with two Juggle Tags' cards ("Skip both blinds to keep the Juggle Tags for the boss").

How common, in three batches (412d099, cd39904, 27ad520 with 21 seeds; `reviews/boss-fit-2026-12-25/`, script and rows):

| the read of the next boss, on the ante before | antes | the run died in that ante |
|---|---|---|
| 80% or better | 163 | 7 |
| between | 92 | 11 |
| 20% or less | 73 | 38 |

Of the 163, 11 (on 7 seeds) fell to 20% or less once the boss was drawn, and 5 of the 7 deaths are among them; five of the 11 only met a bigger target, and one lost a perishable Blueprint. So falling from safe is rare, but it's most of how safe-looking runs die; most runs die already weak. Not checked: 7 lost runs that fell to 20% or less from 21-79%; matches that cost a run less visibly; what strength was passed up for the bosses' mix.

What the advice does today: the next ante's boss is read as a mix of all it can be, each with its target and, but for a few, its rule (docs/design.md gap 15); once the boss is known, shops, skips and the boss reroll are read against it. Past the next ante no boss's rule counts (`LongRun`'s `long_spec`).

Leads, not steps:
- What did the runs that got through a bad match have: money, a slot that could change, jokers that happened to suit, a tag, a reroll, or just better hands?
- When the wrong boss shows, does the advice find the best way out in the shops left, or is there a line it doesn't look at?
- Is an eternal that some bosses switch off priced as the slot it costs? ("What's left of gap 27's eternal slot")
- Would counting every boss still to come, the good matches with the bad, change what it buys?
- Could Best play have won these blinds more often than it did?

Related: "What's left of gap 13 (a)" and "The bot rerolls the boss where the advice says" (Director's Cut). By Ante 8 read against the final bosses was measured and not built (H100).

Worth: not measured beyond the count above.

Done = a short written answer: what separates these runs, which of it the advice could do better, each with how often it comes up and what it might be worth. What's worth building becomes a card of its own; the rest is closed with the reason. No rule for a single joker or boss.

## Found along the way

_Parked follow-ups ("Where it goes" above): each waits here until a direction check moves it up by its worth, the owner's word, or an `After:` from a card above. Not a card. Below them, the "Later:" cards._

## The huge hands timed at the page's 30 s on a main PC

Where: local (timing on a quiet PC)

_In play: whether a hand of 17 or more cards really gets its answer within 30 s on your PC._

Worth: H118's time rests on 90 s on the cloud VM standing for 30 s there, never checked on such a hand. About 10 minutes.

On the installed advisor, `balatro-advisor analyze --quick --json --sims 300 --seed 42 --deadline 30 --file <it>` on each save of tests/fixtures/private/huge-hands (17 hands, 2 blind selects), one at a time: `elapsed_ms`, `time_limit`. At 90 s on the VM 15 hands answered within 91 s, fish-26 and house-32 at 90 to 119 s. See too what real-32 gets: on the VM it was cut on five 8s, about 4% of the round's value under the old pick by the history judge.

Done = docs/design.md gap 20 gives the main PC's times. Where more hands run past the limit, that goes into "What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline".

## The Ox takes the money the shops ahead count on

Where: any (saved shops and blinds)

_In play: with $100 before The Ox the advice says "next round", you play your most played hand, and the $100 is gone._

Worth: of the saved runs that met The Ox holding over $10, the bot came out with $1-7 in 5 of 6 (3 seeds; $18 to $176 before), the owner with about what they had in 2 of 2. What the money would have bought: not measured; 3 rerolls a shop before it read +0.10 and +0.06 ± 0.04 over none in BAVANG24's two shops, −0.01 to +0.02 in BAVANG23's three.

What's wrong: a hand of your most played type sets your money to $0 (blind.lua `Blind:debuff_hand`; `engine/score.rs` plays it). The shop ranking's walk seems to carry the money past it, and whether Best play weighs the money against another hand isn't known; neither was read in code. The shop judge's money for the shops ahead doesn't lose by it (docs/design-history.md H116).

1. Read what the walk (`money_value_with`) and Best play (`value::Ahead`, the round's money) count of The Ox, and how the 5 runs lost the money: could the blind be won without the most played hand? BAVANG24 a7-r14, BAVANG23-8 a7-r16, BAVANG23-9 a7-r17, BAVANG19 a6-r11, BAVANG19-6 a6-r15 (`reviews/rich-tie-2026-12-25/ox.txt`).
2. Fix the side that is wrong: the hand played there, or the money the shop before it keeps. docs/workflow.md step 4.

Done = the money The Ox takes is counted where the shop and the hand are chosen, or closed with the numbers.

## A planet you hold ties with holding it

Where: any (saved shops)

_In play: you hold Mercury, using it is free and clearly better, and the page doesn't put using it first._

Worth: one case, BAVANG17-6 a7-r14: using it ranks 0.645 against 0.524 for holding (`beats_keep` false), the shop judge reads it +0.15 to +0.16 over leaving, and the bot still held it at Ante 8's first shop. Of 15 held planets on H116's screens 11 were found better used, 3 no better, this one tied. How often elsewhere: not counted.

What's wrong: a planet is told from holding by the rounds' noise (`error_down` 0.188 on a gap of 0.121 there; why so wide isn't known) and a tie goes to holding, as for a card you could use better later. A planet gains nothing by waiting (but with Observatory, or for what reads the consumables you hold), so by D8 its tie should go to the better estimate: a hypothesis, not shown.

1. Count the held planets that rank above holding and aren't found better, on the owner's and the bot's saved shops; find why the error is that wide here.
2. If it's more than this case: on a tie a held planet goes to the better estimate where nothing you hold reads it held. docs/workflow.md step 4.

Done = built, or closed with the count.

## What the bot's analyses still work out that no choice of its reads: the tarots' values first

Where: any (the bot's kept states)

Not beside a card that changes `tarot_values`.

_In play: nothing. The bot's runs take less time._

Worth: at most about a fifth of a batch's analysis time: the tarots' values were 20-24% of the time of shops, packs and blind selects you can skip (3 kept moments of 412d099 each). How much of that the bot reads: not measured.

What's wrong: `analyze --bot` (docs/design.md, "For the bot"; H115) leaves out whole panels, but `tarot_values` still values every tarot the shops can offer: chance and reach with its best targets, and By Ante 8. The By Ante 8 values feed what money buys (`Spending`) on every screen; whether the chance and reach of a tarot no option takes feed anything the bot reads wasn't traced. In a blind the bot reads a held tarot's `targets`. The jokers' shares in a blind's quick pass (`contrib`, 3%) are untraced too; the `jokers` list is read (`row_moved`).

1. Trace what reads each part of a tarot's value (`tarot_values`, `Spending`, the options, `tarots[].targets`), and time the parts on the bot's kept shops, packs and skip-or-play selects.
2. Under `Options::bot` only, leave out the parts nothing the bot reads needs. `tests/bot_mode.rs` on every fixture and the kept moments: only those parts may differ.

Done = left out with the time saved measured, or closed with what reads them.

## Reroll Surplus owned: the shops ahead still priced at $5 a reroll

Where: any (saved shops)

_In play: with Reroll Surplus or Reroll Glut bought, the advice prices later shops' rerolls $2 or $4 too dear, so money kept for them is worth less than it should be._

Worth: 260 of the owner's 2,105 saved shop screens own one, on 5 of 53 runs; 36 of the bot's on 1 seed. How far a pick moves: not measured.

What's wrong: the vouchers lower `round_resets.reroll_cost` (card.lua `Card:apply_to_run`), what a shop's first reroll costs. `save.rs` reads `base_reroll_cost` for that, which stays 5 (the owner's A7LD1T91 a8-r21: 5 there, 3 in `round_resets`). Reading the 5: the shops ahead (`value.rs` `money_value_walks`), the joker growth that counts rerolls (`RunEvent::Reroll`), the shop judge, and the shop you're in when a free reroll is left there (its saved price is $0, and the paid ones after it start from the 5: `money_value_walks`, `shop_playon.rs` `reroll_start`). "As if bought" (`plan.rs` `apply_voucher`) does take $2 off, so the discount counts until the voucher is really bought.

Fix: read `round_resets.reroll_cost`, the old field where it's missing. Keep out a D6 Tag's free first reroll (`temp_reroll_cost`), which is that shop's alone. docs/workflow.md step 4 on the shops that own one (`tools/find_saves.py owned:v_reroll_surplus --screen shop`).

Done = the shops ahead cost what the game asks, and every moved pick is explained.

## What's left of gap 39: one measure with the shop ranking, the Big Blind's multiplier, the board the Small leaves, an unvalued tag's skip, leaving shops in every walk

Where: any (the owner's saved blind selects and shops)

Not beside the other skip cards.

_In play: whether to skip a blind, where the two sides are close or the board is nearly lost._

Worth: every blind select skip-or-play shows (451 of the owner's with a choice, 230 with the Small on offer); how far each part moves a verdict is on its line. No judge reads skip verdicts yet. A lead for one: on the owner's 78 selects with an edition tag the advice goes against their choice 27 times, 14 of them Polychrome Tags they played.

(a) What's left of skip-or-play on the shop's measure:
   - (a1) *The error is short:* it covers about two thirds of what a seed moves the lead by (the lead's difference between seeds 42 and 7 over its error: median 0.99 on 45 sampled Small selects, 1.13 on 30 Big ones, 0.67 if it were right), so 17 of the 75 verdicts move between close and play by seed, none between play and skip. On the Big Blind as much as on the Small, so the chained runs the Small's noise leaves out (`value::Ahead`) aren't the cause alone. Find the cause first; pairing those runs needs each run's outcome out of `Ahead::before_boss`. The rest is the long run, a tag's own estimate, and a next boss near a sure pass (2BTAA2XK a3-r5, CFWUUN7H a4-r9), which the shop's error leaves out too (gap 7).
   - (a2) *A tag's pack or joker isn't counted at the next ante's boss,* where the same card in the shop is (`next_strength`). One function for a card's next-ante strength would serve both and the four places the shop has (a joker bought, a sale, a pair, a round voucher). Read as the shop reads it, it turned sampled pack and joker tags to skip where the owner played (against them 24 → 30 of 75; `patches/gap39a-tag-strength-2026-12-04.patch`), on a pack reading the shop judge found high. Which is right needs a judge. Not measured further.
   - (a3) *The boss reroll* (`BossReroll`, gap 13 (a)) still multiplies the long run whole and closes within 3% and its own luck: put it through `shop_measure` with strength = finds($ − 10) / finds($), its `apart` the reroll's rounds' part of a `Noise`. States with one on offer: not counted.
   - (a4) *The play side's board at the next ante is your board as it is:* a played round's Blue Seal planets count in its long run only, where Meteor's count in the skip side's chance and strength there too. Goes with (e). Boards with Blue Seals beside a Meteor Tag: not counted.
(b) *The Big Blind's multiplier is sized on the boss* (`Ahead`'s find, a heuristic). Where the boss is hard for its own rule, the Big gets far more than one shop gives it: A7LD1T91 Ante 3 Small (The Club, 0 as the board is) rose from 0.66 / 0.70 to 0.90 / 0.95 (play / skip). It still reads play, as the owner did, by less than that moved. No sampled verdict turns against the owner on it.
(c) *A skip whose tag isn't valued could stand where it wins without the tag* (every tag but the Boss Tag only adds). Worth: 129 of the owner's 230 Small selects.
   - Tried and not kept: it turned 4 of 57 fixtures to skip, all Gold Stake rental boards (`skip_or_play_unvalued_tag`, `shop_card_sharp_sold_after_buying`, `shop_third_rental_into_debt`, `shop_blueprint_sold_unarranged`), where skipping saves a round's rent and the Small pays nothing. The owner calls that a backwards reason, "running into losing". So it waits for their word on rent as a reason to skip. For a valued tag the rent already counts, in the long run and in the strength at the next ante's boss.
   - The part decided by this ante's chance instead, BAVANG17's Ante 8 Big Blind (0.030 against 1.000, no verdict), is step 3 of "Skip both blinds to keep the Juggle Tags for the boss". Of the bot's 84 selects with an unvalued tag at 412d099, skipping was ahead by more than its ± in 8, all played.
(d) *Leaving the first shops after a blind as one more policy of every walk:* tried, not kept (`patches/gap39-walk-leave-ladder-2026-12-02.patch`, `Phase::Leave`). It moved 30 of 57 fixtures' numbers and broke `shop_hermit_held_while_poor`'s hold: the hold plan's walk left the shop after the Small, so the card paid most as money after the Big, where the option's own walk read lower. It also tries leaving only under bar and caps chosen before it, the miss "The money's walk tries its bar and its reroll caps together" is about, which this can join. Needs the shop check and judge, with gap 16's hold-to choice made by what the walk gets through. Not measured.
(e) *The play side's Big Blind and boss are played from your board as it is:* what the Small's round leaves isn't carried (a joker that grows or fades, The Pillar's cards). Chaining the blind on offer too ([Small, Big, boss] on `Ahead`, no lift before the Small) would carry it. Not measured.
(f) *In the shop, both sides' walks should start in the shop you're in:* a skipped blind with a shop here is refused (`money_walks`' debug_assert), so that shop isn't walked.
(g) *A test in code* of the play side's lift before the Big: only the fixture `skip_or_play_big_blind_decides` guards it, and gap 21 may rightly move that.
(h) *`before_boss` has two formulas:* under three wins of the boss alone it reads the blinds before it, above it the ratio. Where the two sides fall either side of the cut-off on a board the Big grows, the growth counts on one side only (300 rounds: 10 / 3 against 9 / 2 wins parts them 3.3×, by one run). One formula: the Big's own chance always, times the growth factor (the chain's wins over the boss alone's on the runs the Big was won) only where the paired runs show it (`compare::better_by`). Only where both boss chances are near `three_wins`; not counted.
(i) *A shop's walks play every blind ahead,* so a skip right after the shop isn't in its money. The owner (BAVANG15 a3-r5, $34) skipped for a Handy Tag that paid $39 with two Double Tags after the shop put leaving over Grabber: "why it didnt suggest grabber and all that if i could just go for a skip right after the shop and get all that money". Shops whose next select says skip: not counted.
(ii) *Throwback:* the long run projects no later skip (value.rs `event_cap`: none for `SkipBlind`), so its growth on a run that skips on isn't seen (the owner: "should skip evaluation take into account throwback scaling in case i have it"). Not counted.
(j) *The next ante's chance under 10% reads low:* of 73 such verdicts at 56b00e3, 1.1 expected through (6.6 at the walk's resolution), 14 got through, 12 of them from a chance this ante of 10% or more. Why isn't measured; dropping the walk's 3-win gate changes little. Left out of the walk, by the code: packs, planets and tarots (its shops sell jokers only, `money_value_walks`), and selling your own jokers for a find (`Start::board`). First step: what those 14 runs did before that boss, against the walk's own buys. At the Small Blind this ante's chance is low too where a skip's packs lift it (Meteor's planets count on your top hand alone, `tag_meteor`; a later skip's packs aren't there).

Start with (a1)-(a4) by their worth, then (b) (size the Big Blind's share for the Big, or say why not), (e), (f), (h), (d); (c) only on the owner's word. "The money's walk on a board with rentals against a judge that spends for rent" runs a judge policy on 12 rental shops: run it on all 25 `money_finds` shops there.

Changes the advice (advise.rs skip-or-play, `money_walks`, `value::Ahead`). Test level 1: the snapshot; the owner's samples with their choices (`patches/gap39-owner-samples-2026-12-03.txt`: 45 Small, 30 Big, 12 shops after a boss, 11 Juggle Small selects); the shop check where a walk moves. Code: `upcoming_spec`, `Ctx::with_ahead`, `hold_plan`/`hold_at`, `shop_measure`, `rank_options`; `Ahead::with_lifts`, `walk_policies`, `money_value_by_shop`; `Noise`.

Done = (a1)-(a4) done or parked, the Big Blind's lift sized for the Big, the play side carries what the Small leaves, both sides' walks start in the shop you're in, and (d) is judged.

## What's left of gap 30: what $10 buys before this ante's boss, read high where you're poor

Where: any (the owner's saved hands and shops)

_In play: with little money and a blind still ahead, Best play's full answer can give up win chance now for a few dollars, counting on what they buy before the boss._

Worth: small in count. On the raised blind (I6XKKH65 a5-r11, $7) it decides 2 of 6 positions, up to 4.5 points for $4, and one more inside the tie margin; none of the other 76 hands with a blind ahead (docs/design-history.md H107), of which 19 could have. The shop ranking uses the same reading (the shops' lift for $10 more).

(a) First: `value::Ahead::dollar` reads $10 there as +12% to +15% through the ante's blinds; the shop judge finds 0% to 4% at the boss from the shop after. Not traced. The setups differ: money held ($7 in the blind, $28 in the shop), shops before the boss (two, one), dollars taken away rather than added. Play leaving that shop on with $4 and $10 less, then with the walk's money and shops matched (`patches/gap30-dollar-weight-2026-12-24/`, `gap30_judge`), before changing anything. On 10 other shops the ranking's lift for $10 matched the judge's "spend" policy and was over three times its "cap".
(b) Neither pass counts what money does at the next ante's boss, where the judge found most of its worth. If (a) comes down, this may have to go in with it: the two errors cancel on the raised blind.
(c) The quick pass counts only the part by Ante 8. Don't give it the near part before (a): where compared, its pick was the likelier one.
(d) Moves shown beside the pick that were dropped early show their chance on fewer rounds, so a worse move can read 100% beside a 94% pick (GA74B7U3 a5-r12, quick pass): leave the number out, or play those moves on. The page's text only.

(a)-(c) change Best play's goals. Test level 1.

## What's left of gap 17: small misreads of what money buys, none of them sized

Where: any

Not beside a card that changes the money's walk (`Spending`, `LongRun::past_cap`).

_In play: which shop option comes first where the money left after it is what decides._

Worth: each letter says its own; most aren't measured. The shop judge can't settle what a letter moves after the next ante's boss (docs/design-history.md H121). "Past the cap" is money over the planet-level cap (`Spending`). Letters keep their old names, as docs and code point to them; the missing ones are done.

*What a walk's board or money leaves out*
- (a) Board changes the walk doesn't see: an Arcana or Spectral Pack bought unopened (Judgement, Wraith, Ankh or Hex may be in it; about a fifth of the owner's 347 saved open packs held one), Ectoplasm's Negative slot, and a full row that is all Eternal, read as one slot free (`money_walks`' `open_slots` is at least 1), so Antimatter adds nothing there. The joker Ankh or Hex keeps is read without a Negative or Eternal beside it. 35 of the owner's 2,027 saved shops hold Judgement or The Fool; the all-Eternal row: not counted.
- (c) Round money: the walk's finds pay nothing and cost no rent, where the same joker bought in the shop pays its measured money (so a money joker now leans over one a shop later). A joker the walk sells stops paying what it adds on your board, each past the noise threshold on its own, so a copy counts twice (Blueprint on Mail-In Rebate). The joker a find replaces is picked by score alone, not its money (F67C37FV a3-r6). Rocket's rise at the bosses is counted nowhere; To Do List's hand is held every round; Hieroglyph and Petroglyph aren't valued (Hieroglyph on offer in 82 of 2,025 shops). Fix in `LongRun::money_between`: the threshold passed once on the net change; a find's round money (`engine::PAYS_MONEY`) and rent; the replaced joker the one whose loss costs least, money included.
- (h) Money paid while a round is played earns no interest: `cash_out` pays interest on the money before the round, the game after it (state_events.lua `end_round`, `evaluate_round`). Split `sim::RoundResult::money` and carry both parts through the round-money measures and the judge's `cash`. On 349 of the owner's rounds it changes 28 cash-outs, $30 in all. Also: a perishable's money and To the Moon's interest at its last round's end are paid by every walk, where the game's debuff stops them (`Card:calculate_perishable` runs before the pay).
- (g) To the Moon owned: past the cap its interest counts, but the levels and their room read the jokers' money without it, so $12 an ante can count as half a level and again past the cap; and the rate's money buys levels only, never events. One measure on `Projected`: the jokers' money plus 3 × (your To the Moons + `rate`) × the interest. It retires `one_off`, the sign-split clamp and `planets`/`saved`. No saved state owns one. Also: `extra_money` is keyed by option label, so two of one joker on offer with a money card held add its worth twice (0 of 2,025 shops).
- (ae) Chaos the Clown's free reroll is counted from your row as it is now, so selling or swapping it keeps the free reroll, where the shop judge takes it away; under N2ELPHBR a4-r12's reroll → sell Chaos (−0.055 ± 0.033, +0.002 ± 0.023). `Start` / `BoardChange` would carry the count.
- (af) `Kept::Chances` and next-ante strength mix two units: a joker bought in place of yours costs 1 − 1/(its ratio × yours') where a find is given back 1 − 1/yours', so a weaker find can take a stronger bought joker's place.
- (i) The option's own board still multiplies the finds' gains (`Kept::together`'s `from ×`; likely part of `shop_money_tree_rich`'s Arcana Pack rising more than leaving, not traced). `next_strength = own × finds / keep` does the same (a bought joker at ×1.2 replaced by a find at ×1.5 reads 1.6, not 1.5). And `Kept::together` charges the joker a later find replaces in full, so a swap for a better joker reads as a loss while its gain is under 1/0.6 of that joker's share.
- (k) The walk isn't monotone in its finds' readings: options that leave a slot free fell when finds were given back in full (Card Sharp's sale on shop_bones_save_counted 0.375 → 0.319, now 0.341), why isn't traced; likely the policy's budget, the bar chosen before the reroll caps (`walk_policies`). Choosing the bars again under the caps lifted leaving and moved 8 picks of 144 shops for −0.054 (`patches/gap17b-rebars-2026-12-06.patch`), so not kept. Parked: `money_finds` can't settle it. Reopen when the shop judge puts an option that sells a joker or frees a slot above the pick on a full row. A trace to start from: `patches/gap17b-walk-trace-2026-12-05.patch`. Also: no unit test pins the refund or the bar's unit; and a swap only the sold joker's money would pay for isn't bought, though the game lets you sell first.

*Past the cap* (`Spending`, `LongRun::swap_ratios`)
- (ab) A row full now that the long run doesn't see full (a perishable runs out): an option is read with no sale (`long_mult`), while buying it sells your weakest joker (`evaluate_candidate`'s `sell_index`), maybe one that lasts. Fix the option's own value: `long_mult` with that `sell_index`, over `sold_base`. A pool joker without a sale there is given back a typical find's share where none was taken off (needs an edition: not met today).
- (ad) Your jokers to swap have no floor where an option has `floor_for`, so a weak joker of yours and a copy on offer read apart.
- (ag) A Negative rental that runs out or is let go has its rent paid on to Ante 8.
- (ah) A pair's two aren't places a find may take, and a Buffoon pack's pick has the pack's price in its By Ante 8.
- (ai) `long_of_grown` runs `round_effect_long` on your own joker's copy, which `l0` and `sold_base` don't (only DNA's deck copy differs; no saved state holds the case).
- (aj) A joker the first long run keeps and the second (`past_cap`) lets go isn't stopped there: its rent runs to Ante 8 and its place keeps its first reading.
- (ak) A joker that's let go or runs out, replaced by an Eternal or a pair, stops its rent and money at once on the option's walk, so such a swap reads low.
- (al) A rental that runs out saves its later rounds' rent when sold now, up to $3 a round, counted nowhere; one Hex or Ankh destroys is paid its sale.
- (am) Two of your jokers that read alike go by their order in the row, so the sale of one can read a little off (with (y)).
- (an) The shop check past the cap ran on samples only of the full rows (77 of 265) and the win ante (24 of 100).
- (q) The slots of your jokers that run out are read free from the walk's first shop, not when each runs out (heuristic, labelled).
- (v) An option's By Ante 8, which `Spending` reads its joker by, has its price and floor in it, so the joker reads weaker by its price; and a Buffoon pick or a tag's joker is always swappable, though some come Eternal.

*Skip-or-play and the money tarots*
- (m) A tag's joker sells for half the pool's mean price of its rarity, one Judgement, Wraith or The Soul creates for the mean of every joker of its rarity: one rule for a joker not seen yet.
- (n) Where the second long run is built, your jokers' ratios are measured on the first, so an even swap doesn't read exactly 1.
- (o) The money tarots' reach walks start from `reach_now`, the walk's jokers from `base_odds`' reach: two readings of your board, how far apart not measured. (p) `Kept::Weighted`'s summed gains remain in the reach walks and `hold_plan`; their lean with swaps: not measured. (u) The money tarots clamp the two walks' difference once, the shop ranking each walk: apart only on a sure board.
- (r) A tag's joker is off the skip side's next-ante walks; counting its strength there is gap 39's (a2). (s) Its money past the cap reads `Spending::factor` on your row without that joker.
- (t) The Buffoon Tag's joker is priced as the pool's mean over every rarity unweighted, where the pack's come at the shop's rarity odds; a Mega pack's second pick isn't on the walk's board, nor labelled.
- (aa) Skip-or-play's noise reads the two sides' slopes on different footings, so the skip side's error reads lower (ARDZK4QE a1-r0: 0.0206 → 0.0079); and the unclamped skip walk falls as its start chance rises (0.876 at 0.80, 0.865 at 0.95), hidden by the `.max(p0)` clamp: not traced.

*Checks*
- (y) The tie-break among your jokers alike (sell the one that pays least a round, rent taken off) wasn't brought back; it needs its own test and a full-row shop check. Whether a find under three wins reads one way on every walk (`Scores::ratio_for` on `Kept::Chances`; what each caller gives on `Kept::Weighted`): not checked caller by caller.
- (z) A caller-level test that a walk with none of yours would fail exists for two of eight callers; missing: `Ahead`, the boss reroll's `next`, the play side, the money tarots' reach and `p_win`, `hold_plan`.

1. Read docs/design.md gap 17 and check the letters against the code: cut those already done.
2. Size what is left on the 144 judge shops and the owner's: how many hold the case, and how far it moves an option's value.
3. Fix those that move a first pick, by docs/workflow.md; close the rest with their numbers.

Done = every letter fixed, or closed with what it was worth.

## A hand for Green Joker, or the dollar it pays left over: does Best play weigh the two right?

Where: any

_In play: on a blind as good as won, playing another weak hand grows Green Joker by +1 Mult and costs $1 at the cash-out; when you're nearly broke that dollar may be worth more._

Worth: not measured. A question from one seed, not a shown mistake. Shops with a Green Joker held: the owner's on 11 seeds, the bot's on 6, LLM runs' on 4.

The example, BAVANG17 (10 hands a blind from Burglar and a rental Blueprint). Sonnet's run (27ad520, `bot/shops/BAVANG17-8`) and the bot's (412d099, `BAVANG17-6`) came to Ante 4's The Manacle with the same jokers, Green Joker at +24 Mult and $1; the advice picked every hand in both, each at a 1.0 chance to win. Sonnet's run left 0 hands over (Green Joker +34, $3 after), the bot's 5 (+29, $8). Sonnet's was in debt from Ante 6 and lost at Ante 8's boss, the bot's won. That isn't shown to come from the hands: the decks differed by about nine cards of 58, Sonnet's run also bought a pack against the advice that gave it another rental, and Nano's run left 1 hand there and won.

A won round's value weighs the two (`RoundGoals::value`, sim.rs: `per_hand` times the dollar's weight, against `grown.long` and `grown.ahead`). H107 measured win chance given up for money, not this. "What's left of gap 30" (a) doubts the same dollar from the other side: where you're poor it may read too *high*, which would make Best play finish too early. Read it first, and don't change the dollar in both cards at once.

1. Is it a choice? A faster win may not have been there. Play such blinds on from the saves at their blind select and count how often Best play passes up a hand that wins sooner at the same chance (needs code of its own; `tools/livecheck.py` can replay the blind in the game).
2. Is it the right choice? From the shop after such a blind, play on with the same simulated rounds twice: as saved, and with k dollars more and Green Joker k Mult smaller (k = the hands that could have been left over). `gap30_judge` (`patches/gap30-dollar-weight-2026-12-24/`) already adds money; it needs the Mult lowered too. Growth pays late, so read it past the next ante's boss: `patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`, measured and not kept as its error a single buy was 0.017 on average, 0.042 where a chance was left (H121): size the difference first. The judge's own play has limits with growers ("The shop judge's policy reads a held joker as the rounds left it").
3. Shops from several seeds, short of money (under $5, rent to pay) and comfortable, with and without a copy of Green Joker, early and late: does the answer turn with the money?

Done = both sides measured on several seeds, with what Best play reads for them. If it's wrong one way past the noise, name the part and fix it by docs/workflow.md; if the noise hides it, say how large it could still be and close the card.

## What's left of gap 10: one pack valuation

Where: any

_In play: a pack is worth the same whether you see it in the shop, get it from a tag or have it open._

Worth: not measured as picks moved; (a) and (b) are the likeliest to move one. The owner: "we dont want to value them in 2 places?"

- (a) A card picked from an open Standard Pack counts at this ante's blinds and By Ante 8, not at the next ante's boss, where the same card in the shop's pack does (docs/design-history.md H119): a pack can be bought for a card its open list doesn't put first. At this ante's blinds it's also played without counting it for Steel Joker, Stone Joker, Erosion, Driver's License or Hologram (`with_card`; `added_card_rounds` does both). By Ante 8 neither counts what a card adds to Hologram (`grow_antes`). One function for both, with the shop's.
- (b) An Arcana, Spectral or Celestial Pack's chance at the next ante's boss is read off its scores there, which for one playing card came out 0.3 to 4.5 times its size (H119; not measured for these packs), and its best card is picked and valued on the same rounds. Measure it on their cards first.
- (c) A shop pack, a tag's pack and an open one valued by one function (a tag's still has its size in code; the Standard Tag's isn't valued: "Anaglyph Deck" (d)).
- (d) `Spending` counts a Standard Pack as 0: counted, no first pick moved on 12 shops holding $58-169; money still flowing in below the cap not measured.
- (e) Hone's and Glow Up's value leaves out a Standard Pack's cards' editions: payable in 25 of the bot's shops, never clear of leaving, within 5% in 7.
- (f) The shop judge can't play a Standard Pack, so H119's moved picks have no verdict.

Scripts: `patches/gap10-standard-2026-12-24/`. Test level 1.

## Packs at Ante 8: the owner opens them, the advice leaves

Where: any (Ante 8 shops)

_In play: in the last shops of the run, whether to put the money left into packs._

Worth: a lead, not a diagnosis. The owner opened 43 of the 50 packs they could pay for at Ante 8 (11 runs); the bot's advice put leaving first on all 21 of its saved Ante 8 visits (8 runs), 15 with a pack it could pay for.

Most of those bot boards stood above 90%, where little more is needed; 4 of the 15 under 30%, one holding $103 at 3%. Look at those first: does the pack's best card, at the win ante's own rounds, lift the chance by more than the advice says (H119)? Money has no later use there. Scripts: `patches/gap10-standard-2026-12-24/ante8.py`. Test level 1, then 3.

## The tip "Use Immolate before The Hermit" where Immolate can't be used

Where: any (`order_tips` in `crates/core/src/advise.rs`)

_In play: the page no longer tells you to use Immolate first in a shop, or with one card in hand, where the game doesn't let you._

Worth: small. No saved shop or pack holds Immolate where no hand is dealt; a hand with it held wasn't counted.

The tip looks only for Immolate held and The Hermit held or on offer. Immolate needs two cards in hand (card.lua `Card:can_use_consumeable`): show it only where a hand of two or more is dealt, or word it for the blind. Its unit test (`order_tips_spot_plays_where_order_matters`) checks it in a shop. Test level 1.

## The long run's text says Gros Michel is read as lasting to Ante 8

Where: any (the text and `cargo test`)

Worth: no pick moves. The owner held him in 147 of 2,105 saved shops (12 of 53 runs), and nothing says the advice reads him as never breaking (H104).

A few words in the long run's assumptions (`long_text` in `crates/core/src/advise.rs`), shown when you hold him or he is on offer without the perishable sticker. Do it with the next change to that text, not in a chat of its own.

## The bot's patched `buy` on the main PC: a Negative joker into full slots

Where: local (the main PC's own bot setup: BotMods and the native one)

_In play: nothing on the page. The bot buys a Negative joker with a full row, as the game lets you._

Worth: 4 jokers the advice ranked first, in 3 of the 412d099 batch's 25 runs, were refused; the LLM batch meets it too (BAVANG10). Until it's done, a batch on the main PC doesn't match a cloud run on the same seed.

Cloud sessions have it since 2026-12-24 (`Timo425/balatro-game`'s `native-bot.tar.gz`: only BalatroBot's `buy.lua`, its joker slot check, differs). With no batch running:
1. The native setup's `BotMods` is a link to the Steam one (check with `readlink -f`): one copy. Back up its `Balatrobot/src/lua/endpoints/buy.lua` as `buy.lua.bak`, `diff` it with the archive's, copy the archive's over it. `tools/colab_run.py` sends it on to the rented machines.
2. The Windows laptop's `BotMods` the same way, when the bot next plays there.

Done = `tools/livecheck.py ~/.local/share/balatro-advisor/bot/shops/BAVANG23-8/a4-r6-027-shop.jkr` buys the Negative Photograph with 5 of 5 slots full.

## What's left of gap 32

Where: any (the owner's and the bot's saved packs and blind selects)

_In play: whether a card you hold is used, held or left to fill a slot._

Worth: small, by what has been counted (docs/design.md gap 32 "Left", docs/design-history.md H105).

- (a) Holding is charged nothing for the consumable slot it fills, and a full slot stops the bot buying a planet or tarot: it now keeps a planet worth nothing that it used before. 75 of its 406 stored shop screens with a card hold two or more; what a freed slot is worth: not measured.
- (b) A held card that goes on cards, beside an open pack that deals a hand, is told from never using it, where a blind weighs it against its best on a later hand (`LongRun::use_or_keep`, `kept_decks`). 80 saved packs in 24 runs hold one; of 14 with a target worth it, keeping was better on 2 (3% and 14% by Ante 8), using on 1, and the advice holds the 2 only by its 3% margin. Only the page shows it: the bot uses no held card beside a pack.
- (c) The shop judge plays no "hold X" with no pack open (`shop_picks.rs` `judge_option`).
- (d) Picking a joker from a Buffoon Pack only to sell it isn't an option: it would lead on 5 of the bots' 299 packs, for $1-4. The bot would need to follow it (`open_pack`).
- (e) The judge plays a joker bought into a full row with a sale of its own choosing where the option names none, and a perishable joker on offer as one that doesn't perish.
- (f) A held Planet X, Ceres or Eris before its hand was played has no row and isn't said not modelled (no saved screen holds one).

1. (a): on the bot's shops where a held card isn't worth using and the slots are full, count where a planet or tarot on offer ranks above leaving, and what it adds. Charge holding for the slot, or give a planet worth nothing its use, only where a first option moves.
2. (b): value holding beside a Tarot or Spectral Pack as the blind does; keep it only where the held cards' first row moves on the 80 packs.
3. (c) to (f) only where 1 or 2 meets them.

Done = (a) and (b) fixed, or their counts in gap 32 with why not.

## What's left of gap 6: why risky blinds are won more often than shown, on the boards the leads name

Where: any (saved blinds, `tests/blind_odds.rs`)

_In play: a risky blind is won more often than the page says; why isn't known._

Worth: small if every board reads low alike: raised by about 5 and 10 points, the at-risk blinds clearly move 4 and 6 of 95 shops' top picks and no skip verdict (docs/design-history.md H110). What a chance read low only on some boards moves: not measured. At risk: 81 of the bot's 287 boss selects, 44 of the owner's 263 logged blinds.

What's wrong (gap 6, "Blinds at risk"): blinds shown at 10-90% are won 11.3 ± 4.2 points more often than shown. Two leads, found after the fact: the bosses that turn cards down (the oracle +8.2 ± 2.0 over the simulated player on 15 blinds, The Fish and The Wheel most) and Blackboard (Best play +19 of 100 rounds on 5 blinds of two seeds, the oracle nothing there).

Put the simulated player's moves beside Best play's on the same deals, in the rounds one wins and the other loses (BAVANG10-9 a6-r15 and BAVANG10-10 a6-r17 for Blackboard), and the decisions the oracle takes over under The Fish and The Wheel (gap 25 (a) has what was tried). A fix is a rule for what the score reads, not for one joker, judged on boards the leads weren't picked from. The earlier paths in full: `reviews/last-hand-reach-2026-12-24/card.md`.

Before the next change to `play_reach`, add a bench board with a held-card reader and Banner or Mystic Summit: the only boards where the last hand's new estimates moved a saved pick (2 of 9 such hands).

Done = each lead explained by the moves that lose the rounds, with a fix or its worth, or recorded as noise on fresh blinds.

## What's left of gap 31: a held Aura, a refused use with no move without it, buying with the slots full, a use beside a tag's pack

Where: any (the bot's native game for the last check: `tools/livecheck.py`)

_In play: nothing on the page; the bot leaves a card the advice would have it take or use._

Worth: small. In the 412d099 batch (e) and (f) came to 3 refusals in 2 of 25 runs; what they cost isn't measured. In the same batch 13 tarots that go on cards were bought for a blind in 10 runs, 18 used, 4 left unused at the end.

- (b) When the game refuses a use Best play names, the bot plays the best listed move without a use, but Best play lists 4 next moves, and in 8 of the owner's 26 states where it names one, all 4 use it too ("blind: no move without X listed"). None met since in two live checks and 2 bot runs.
- (c) A held Aura, or a shop's, can't be given its card through BalatroBot's `use` (use.lua selects cards only for a consumable with `max_highlighted`). None of 130 blind states of the owner's holding a tarot that goes on cards holds an Aura.
- (d) A card in hand is matched to the deck ignoring a perma bonus and whether it was played this ante, so of two alike but for that, "use X first" can name the wrong one: 9 of the owner's 275 such states have the played one on the left, none differ by a perma bonus. Fix in `HandInDeck::new` (advise.rs): match on what `sim::find_card` compares first, then by kind.
- (e) With the consumable slots full the bot can't buy a planet or tarot it would use at once, where the game's "buy and use" needs no slot (button_callbacks.lua `can_buy_and_use`; BalatroBot's buy.lua refuses).
- (f) A held tarot the advice would use on the hand a tag's open pack deals stays held: the game allows it, BalatroBot's `use` only in a blind or a shop (use.lua `requires_state`).

To do it: let the bot buy and use at once with full slots; for (b) a move without the refused use (Best play's list, or a second analysis); (c) only if `use` can select Aura's card without a fork. Code: tools/botrun.py `take`, `why_not_tarot`, `tarot_to_use`, `play_hand`, `USE_CANT_SELECT`; advise/play.rs `alternatives`. Check with tools/botcheck.py, then tools/livecheck.py.

Done = each fixed, or said why not in gap 31.

## Fix-forward after 12f6671: the joker to sell is picked before checking its sale pays, and the shop judge's Credit Card never runs out (gap 23)

Where: any (`crates/core/src/advise.rs` `evaluate_candidate`, `pair_sims`, `shop_hold_plans`, `debt_notes`; `crates/core/src/plan.rs`; `crates/core/tests/shop_playon.rs`)

Not beside the shop judge cards.

_In play: a joker you could pay for by selling one of yours isn't greyed as "can't afford" because the advice picked another one to sell; ticking two jokers "as if bought" never shows six in five slots._

Worth, counted from the screens of 2,106 shop saves of the owner's and 5,375 of the bot's. Item 2: 7 (4 seeds) and 53 (19 seeds) have a full row and a joker on offer that some sales pay for and others don't; how often the advice picks a wrong one: not measured. Item 4: 324 and 810 can show it. Item 1: 14 and 43, one seed each. Item 5: 43 and 69. Item 3: at most 1 and 17. Item 6: none.

Evidence, the judge's patch and reproductions: `reviews/2026-12-24-12f6671-outside-review-evidence/`; items 8 to 12: `reviews/0625b26-outside-review-evidence/`. Lines are at 12f6671 for 1-7, at 891e47f for 8-12.

1. The shop judge lets a Perishable Credit Card lend after its rounds run out (`Judge::debt_floor`, shop_playon.rs:483: `Held` has no rounds left), and a debuffed one sold still counts against a working one. With it running out, 35K1TYBU a2-r2's and a2-r3's figures move by up to 0.24, no sign changed. `judge-switches.patch` (`BAV_X1`) is the fix in small.
2. The joker sold for a buy is raced, or forced when one has perished, without asking whether its sale pays (`evaluate_candidate`, advise.rs:5005-5014, :5151); "can't afford" is then read off that one sale (:6532). Race the sales that pay, the tied ones it names too; if none does, "can't afford" as now.
3. A pair's two sales are made in one order, the dearer first (`pair_sims`' `steps`, :5248), so with Credit Card first the pair can be missing. Try both.
4. `plan::apply` (plan.rs:75-101) adds a joker without checking for room when the one it was to sell is already gone: 6 jokers in 5 slots.
5. The judge sells a joker on screen for half its price now, a free one for $1 (:1263); the save's `sell_value` is right (card.lua `Card:set_cost` runs before the coupon), as `shop_sells` reads it. On 2 shops tried only the money moved, up to $0.5.
6. `shop_hold_plans` (:8982) wants cash left, so a Hermit or Temperance bought on Credit Card, or free in debt, is never offered to hold. Use `can_pay`.
7. Two "not modelled" notes stay silent: Credit Card on offer and a joker only its credit would pay for (`PAIR_NOTE` shows only with a pair made), and an open pack with the shop behind it (`debt_notes` wants `Screen::Shop`).
8. Item 2's flaw in the judge, for a card that makes a joker: `Judge::make_room` (:616) picks the sale without asking whether the card can then be paid for. At $1, Judgement at $3 and jokers that sell for $1 and $3, it sells the $1 one and refuses; at −$5 it sells the Credit Card. Only where nobody named the sale.
9. `sale_made_before` (:992) sees a sale named twice only where the second is for a card that makes a joker. Before a `pick:` or `joker:` step it misses it (a held Judgement and a Buffoon Pack's joker that name the same sale), so the option is refused, or with two copies of that joker the other copy is sold in silence. Count only a sale named on both sides of the pick (`BESIDE_PLACE`): a shop pair may rightly sell two copies under one name. Also missed: a held planet used before a Fool that would have copied Judgement still sells the joker the copy needed gone. No saved case known: fix, or name in the module's doc.
10. docs/design.md gap 17, beside its warning on verdicts before 2026-12-04: those on Judgement, Wraith or The Soul into a full row from before 0625b26 came from a judge that saw the joker before it sold, and can have the wrong sign (BAVANG17-6 a3-r4 +0.008 to −0.332, BAVANG23-9 a6-r14 +0.025 to −0.170). Say there too that a side naming no sale gets the judge's own best one, which leans against newer code; and that "used at once" isn't so for a bought card that needs a hand.
11. `Judge::waits` (:695) takes a card at $0 for the open pack's, so a shop card a Coupon Tag made free, with the same card in the pack (needs Showman), is used at once and needs no slot. Tell them apart by the step's place.
12. `emperor_makes` (advise.rs:1404) rounds a tray over its limit up to 0 free slots before it adds The Emperor's own: with 3 cards in 2 slots it says 1 tarot where the game makes none (card.lua `Card:use_consumeable`). Add `held` before the clamp. No saved state has a Negative consumable.

Test level 1: a unit test for each, the snapshot with every move explained, the shop check on item 2's 60 states.

Done = 1 to 5, 8, 10 and 12 fixed, 6 and 7 fixed or named in gap 23 (d), 9 and 11 fixed or named in the judge's doc.

## Fix-forward after 0ed5f85: a Negative's copy at half its price, and the places that still give a charged Invisible Joker's slot away (gap 33)

Where: any (`engine/joker.rs` `Joker::copied`; `shop_playon.rs` `Judge::sell`, `Held::spec`; advise.rs `add_to`; value.rs `Spending::rerolls`, `money_walks`, `open_slots`, `per_dollar`, `LongRun::copy_of`)

Not beside the shop judge cards (item 1) nor "An Invisible Joker on offer is worth the copy it becomes" (item 5).

_In play: with an Invisible Joker you hold, the style outlook can name it as the joker a find replaces, and the money's walk can trade it away at the shop where it's charged, though by then its sale frees no slot._

Worth: an Invisible Joker is held on 1 of the owner's 53 seeds (36 states, F67C37FV), 1 of the bot's (2 states) and one LLM run; each item needs a rarer board on top (a Negative to copy, a full row of Eternals, To the Moon). How far a pick moves: not measured. Lines at 0ed5f85.

1. A Negative's copy sells for half its price, not $1 (common_events.lua `copy_card` → `Card:set_seal` → `Card:set_cost`). Wrong in `Joker::copied` (engine/joker.rs:572), the judge's `sell` (shop_playon.rs:451) and the engine test that expects $1 (engine/tests.rs:874). The judge also scores the copy with the Negative edition and sell value back and the first joker of that key's numbers (`Held::spec` names it by key alone; whatif's `from_owned_or_new` clones the owned joker).
2. The style outlook (`add_to`, advise.rs:9400) puts a find in place of the joker `removal_rank` ranks lowest, using today's room, so it can replace a 1/2 Invisible Joker the next shop will see charged. Use `makes_room(ctx, i, first_shop(run).max(1))`, as `weakest_swappable` does.
3. The money's walk loses the charge deadline twice: `Spending::rerolls` (value.rs:3104) builds the joker it adds without the `AddedJoker`'s `locks`, so past the cap a bought one can be replaced after it's charged; and the walk that leaves a paid-for shop untouched (`money_walks`, `Shops { dropped + 1 }`) counts that blind as skipped, so `played` is one round short for `locks` (and `ends`).
4. Selling a charged Negative Invisible Joker from a full row leaves 6 jokers in 5 slots, rightly. `open_slots` (value.rs:4780) clamps that to no free slot and then trades one joker for another, which the game refuses (button_callbacks.lua `G.FUNCS.check_for_buy_space`). And on a full row where every place is locked, `per_dollar`'s `swap` is `None` (:4847), and the find is measured as if it had a free slot.
5. `LongRun::copy_of` (:1017) lets a joker the option sells now be the copy, when the projection would let it go anyway. Pick from the jokers left, or label it as the heuristic it is; gap 33's "the long run asks which are left" overstates it.
6. No test goes through skip-or-play's `first_shop(run).max(1)` (advise.rs:3973), a hand in play, or `sold_now` outside a shop.

Also seen, older: Oops! All 6s works from the save's `probability_normal`, which no joker added or removed changes, so its "simulated" note holds only for one already held.

Test level 1: a unit test each, and the snapshot with every move explained. Done = 1 to 4 and 6 fixed, 5 fixed or labelled in gap 33.

## Fix-forward after b94c926: `kept.py`'s needless refusals, a file overwritten between two parts, and what it says

Where: any (`tools/kept.py`, `tests/test_kept.py`, docs/workflow.md step 4, docs/decisions.md D12; item 1 also `crates/core/tests/common/stamp.rs` and `tools/checks.py`)

_In play: nothing. A chat's finished check is kept for the others a little more often._

Worth: small; how often isn't measured. No wrong side was found among the real packs. Evidence: `reviews/2026-12-24-b94c926-outside-review-evidence/`.

1. `keep` leaves out what it needn't: a list, save or fixture written in the same second the run started counts as newer (log an exact start in a field of its own, as `checks.read_log` reads the first as a whole number; don't round the file's time down), and a shop two bot saves in the list share a name for, though `BAV_ONLY` ran just one (`keep_kind`).
2. A snapshot file overwritten between a killed run and the one that carried it on is kept (`snapshot_items`): the log has each item's own time, which `checks.read_log` drops. `test_an_output_edited_between_parts_stays_out` edits after the next run's start, so it misses this. Likewise a carried-on picks run's Cargo files and Rust are held against the last start, not the first (`why_not`).
3. `keep` on a folder of another check says nothing and succeeds; `get` with no fixtures at all succeeds. docs/workflow.md's two-step for `history_picks` needs a second new folder: `get` refuses the first one.
4. `code_key` leaves out `crates/core/tests/common/` and `crates/core/build.rs`, while `why_not` refuses uncommitted edits there. Nothing there changes an answer today: say so beside it (adding one to the key hides every pack kept). D12 says the before side has no first ranking; one kept from an after side has.
5. The docstring's "finished" should say that a failed replay run's files are kept once a later part passes: the test fails on what an analysis says, after making it, so the file is what that code writes.

Another way, if a wrong side ever turns up or 1 and 2 come out longer than it: the checks write what they read, the Rust and game they saw and each output's hash, and `keep` trusts that instead of file times. It also closes the known hole (a run given another `BALATRO_EXE` by hand).

Watch: the first day's four packs are 2.4 MB, and the fixtures repo's history (58 MB) keeps them.

Changes tools, no advice. Test level 1: a test for each item. Done = 1 and 2 fixed or named in kept.py's docstring, 3 fixed, 4 and 5 said.

## What's left of gap 16: rentals that fade, and small reads of rent and money cards

Where: any

_In play: the page likes a $1 perishable, Popcorn or Ice Cream rental the owner would leave._

Worth: (1) at Antes 1-3 the advice puts 15 of the 37 fading rentals on offer in the owner's shops first, the owner bought 2; 10 of the bot's 16 rentals first there fade, all bought (docs/design-history.md H103). What a wrong one costs a run: not measured; to the next ante's boss the shop judge has the ones turned down about even with leaving. The rest is small, on its line.

1. **Why fading rentals rank first.** Gap 28 (its parked card) accounts for 4 of the 12 tested. For the others read what each stage gives them: the next ante's strength counts in full for a joker gone soon after; the rent and short life in By Ante 8 (`by_stickers`, `held_for`); a held one that runs out costs the long run no rent (`owned_rent`). The same joker with and without its rental sticker on H103's states shows what the rent takes off its rank. Change a stage only if the evidence singles it out.
2. **The money's walk:** it never sells a joker to stop its rent; which jokers it lets go is decided once on your board, not on each option's money; its finds carry no stickers and are bought whole; the jokers' money counts only past 2 standard errors; once a board can buy no find, more rent costs nothing; the plan of selling a joker later holds it one ante, where the bot held its rentals a median of 4 rounds. At most 5 of 38 bot shops with a rental first, and 5 first picks on 99 rental shops.
3. **Money past the interest line** is valued at two rates, a debt at the end counts as $0, and `saved` reads its room on your board's levels. Local fixes were tried and not kept (docs/design.md gap 16 has the numbers).
4. **A held Hermit or Temperance** (8 of 2,104 owner shop states, 34 of 6,653 bot ones): a shop's bought to hold leaves yours out of its walks; Temperance pays on your board's sell values, not the option's (1 owner state, 9 bot ones); where a card pays most is read on a walk that keeps your jokers; skip-or-play counts a held one as used either way (0 owner selects, 11 bot ones); The Fool copying a money card takes its pay before the Fool's price. The shop judge uses one at once, so it can't judge a hold; The Hermit used before a cash-out isn't modelled.
5. **A rental sold in a blind to save its $3,** the owner's own move at The Arm ("whether the advisor should consider such a move too", 2026-12-05): Best play's only sale is Verdant Leaf's (`play.rs` `leaf_sales`). Count first how often a rental isn't needed for the winning hand.

Done = (1)'s stage named and fixed, or its cause recorded as open with what was ruled out; the rest only where one is shown to move a pick that matters.

## Fix-forward after f25c77d: a saved shop a check can't find never counts as checked, and four small things on the walk of money past the cap (gap 17)

Where: any (`shop_picks.rs`, `shop_playon.rs`; items 2 to 5 `crates/core/src/advise/value.rs`)

Not beside the shop judge cards (item 1).

_In play: nothing the player would notice today. It keeps the shop check, which says whether a change of the shop advice was better, from passing shops it never opened._

Worth: item 1, any shop check on a list that mixes the owner's saves with the bot's. Items 2 to 5 small: of 9,418 saved shops and packs 887 hold more than the interest line + $30; of those 199 have a Perishable joker that wears off before Ante 8 (item 2), 9 a Popcorn or Ice Cream with exactly 3 rounds left on the sticker (item 3, at most), 1 a rental already worn off (item 4). Item 2 tried on 11 shops: 1 option each on 2, by up to 1.3% of its By Ante 8, no order changed. Item 5 on 13: under 0.001%. Evidence and `trial.patch`: `reviews/2026-12-23-f25c77d-outside-review-evidence/`. Lines at f25c77d.

1. `shop_picks.rs` looks for a listed state in one folder (`resolve`, :58) and writes one it can't find or load as a row, "not found on this machine" (:434); `shop_playon.rs` then counts that row as a state in both (`both`, :1911). f25c77d counts 7 bot shops that were never analysed. Look in the bot's shops folder too, leave such rows out of the count, and name them in the check's last line.
2. An option that buys over a joker that runs out hands that joker's rent, money and sale to the one it buys (`Spending::rerolls`, `left.pop()`, :2873), so they stop when a find replaces the new joker: a weak buy sheds the sold rental's rent sooner than a strong one. `trial.patch` (`pop`) runs them on their own clock.
3. `LongRun::ends` (:941) takes the smaller of (rounds, gone), and `false` sorts first: a joker used up in the same round its sticker runs out is paid its sale, where the game destroys it with nothing to sell (card.lua `Card:calculate_joker`).
4. A rental already worn off is charged one more round's rent before the walk sells it (:4668-4694).
5. A find's loss counts ×0.6 after the best find like its gain, so beside a good find a joker below ×1 can be replaced by a weaker one for a small gain. `trial.patch` (`neg`) counts a loss in full. Gap 17's "each find after the best counts ×0.6, so needs more" is true only from ×1 up.
6. Texts in gap 17: (a) "86" shops on the final code: 75 have picks or a verdict on file, 7 were run since with three saves the card had named (no first option moved on those 10), 4 (`y.txt`) have none; (b) "past the cap": of the 74 owner's shops 49 were above the line, 4 on it, 21 below; (c) after the reroll the judge holds Blue Joker after the first shop in 3 of 24 trials, at some point in 4; (d) a charged Invisible Joker that is Perishable is named in the long run's note as one a find may replace, though the walk leaves it out (1 saved shop, below the line).

Test level 1: item 1 a unit test with a listed state that isn't there; 2 to 5 a test each, the snapshot with every move explained, and the shop check on a sample of the 199 states.

Done = item 1 fixed, 2 to 5 fixed or written down in gap 17 as known, gap 17's texts right.

## Best play's rounds past 1,024 where no pick parts: the face-down hands' and The Mark's time

Where: any (the owner's face-down hands, `tools/timing.py`, the history check on them)

_In play: a hand with face-down cards gets its advice about a sixth sooner, the pick the same._

Worth: the cap at 3,200 rounds (8831a43) cost the owner's 32 face-down hands 309 → 355 s (+15%; GA74B7U3 a4-r11's two saves 86 → 117 s, the other 30 +7%) and The Mark's slow state (7JR7ZTZ6 a7-r22) 84 → 97 s, for 1 pick moved (unclear); the timing set's hands paid +3%, and the 6 moments whose pick moved got a pick closer to the best (mean 0.69 points). Not measured: how many face-down races run past 1,024 rounds, and what a stop there would move.

What's wrong: the race spends the same rounds on near-ties whatever the hand, so the boards where a round costs most (face-down cards: each decision voted over draws, gap 25) pay most for the depth. What it changes: a stop past 1,024 rounds tied to what a round costs or to how far apart the moves still in can be (a heuristic, labelled), first measured on the face-down hands both sides; the history check on `BAV_HOLDS=face_down` and the full sample, the reference on the moved picks. Kept only where no pick reads worse. Test level 1.

## What a play leaves Supernova, counted in Best play and judged by real growth

Where: any (`tests/history.rs`, `advise/play.rs` `judge_chain`; then `LongRun::round_worths`, `sim::RoundGoals`)

_In play: with a Supernova, playing your main hand makes it stronger for the rest of the run. Best play doesn't count that yet._

Worth: Supernova is owned on 277 of the owner's 6,533 saved states (6 of 53 runs; 102 of them hands) and 155 of the bot's (5 seeds). As built once, it moved 21 of the 102 picks, not shown better (docs/design-history.md H92).

What's wrong: every judge scores what a round leaves by the code's own By Ante 8, so it can't tell whether a play is worth what the credit says. First the judge: a pick played on past this ante and scored on rounds won alone, both picks on the same draws. Then Best play, only if that judge shows the credit right. Settle first how the antes ahead are played without shops (`sim::grown_over` plays them on your board as it is). The same judge would test the other jokers' credit by Ante 8 (`joker_worth`: Green Joker, Runner).

The part and its tests: `patches/gap18-supernova-best-play-2026-12-23.patch`; the 21 pairs: `reviews/the-hands-times-played-2026-12-23/`.

Done = the 21 pairs' reading in the docs with its noise, and the part kept or dropped by it. Drop the card if the noise hides anything under 2% of a won round.

## Fix-forward after b86f4db and 2fe614a: the history judge's BETTER or WORSE on a pick that uses a consumable can be luck, two distinct seeds for a verdict, texts of H89, H91 and H114

Where: any (`history.rs` `history_judge`, `history_picks.rs`; advise.rs `use_on`, play.rs `NamedMove::read`; docs/design-history.md H89, H91, H114, docs/decisions.md D12, docs/workflow.md step 4)

_In play: nothing directly; a history check says when its BETTER or WORSE on a pick that uses a tarot may be luck, and the next judge card starts from what H91 measured, not more._

Worth: item 4 first, before a history check next leans on a pick that uses a consumable: of 41 such pairs 3 read clearly opposite at the two seeds, and of the 5 that got BETTER or WORSE 2 are clear on four fresh seeds. Item 8 the same. Item 2 only on a run that sets one seed (none in the logs). Item 1: how many of H91's 58 pairs change joker order by seed isn't measured (a scratch program answers it in minutes). Evidence for 4 to 7: `reviews/2fe614a-outside-review-evidence/synthesis.md`. Lines at b86f4db.

1. H91 names the cause as "the values the judge plays on, worked out at the analysis' seed". The experiment (`patches/judge-seed-experiments-2026-12-23.patch`) changes the whole analysis seed, which also picks the joker order (`order_search`, advise.rs:1784) and screens the first steps (play.rs). Say in H91 (and D12) that what was measured is the analysis' seed against the judged rounds' seed, keep "the values" as the likely part, and count the pairs whose joker order differs.
2. `BAV_JUDGE_SEEDS` takes one seed or a repeated one (history.rs:125-128), and the verdict then reads "every seed gives it" from one; the guard against the picks' own seed reads `BAV_SEED` at judge time only. Give a verdict only with two distinct seeds (fewer: readings only), and have `history_picks` record its seed beside its picks for the judge to check.
3. Texts. (a) "Each judge favours its own side on 32 and the other on 16" (H89): 32 : 16 is the sign of the difference between the two judges over 51 shared pairs; alone, the seed-43 judge favours its side 32 : 15 and the seed-42 judge 25 : 21. (b) "Swapping the before and after files only flips the sign": the gain is a share of the first named move's value, so a swap also rescales it (+1.005% to about −0.995%). That scale is one of H91's two rounds-only shifts at seed 43's values (LK1JWUX3 a6-r14: +7.54% is +8.15% on R43's yardstick, against R43's +8.19%), so the row reads 1 shift toward 43 (F67C37FV) and 0 toward 42. (c) The Death targets on LK1JWUX3 rest on files left on a cloud VM (`lk1-42..45.json`): commit them, or say so where they're cited.
4. A pick that uses a consumable on cards gets a verdict its ± can't back, and only the header of history.rs and design.md's H114 line warn.
   - The ± leaves out the luck in what the consumable's deck is worth by Ante 8 (`LongRun::use_or_keep`, 300 projected rounds). LVZ4W3KB a2-r5 reads +3.6%, −3.0%, +3.0%, +0.2%, +0.6%, +0.3% at seeds 44 to 49, each ± 0.05% or less; 41EW553P a4-r10 spreads by 1.1% over eight seeds at ± 0.00%. A step in it (`UseOrKeep::shown`: 0 until the deck is clearly apart from keeping the card) can add to that (41EW553P a2-r3).
   - Six seeds, the header's remedy, are read by the same rule, every seed clear by itself, so more seeds make a true verdict rarer: a true loss of 2.7% at ± 1.0% a seed is WORSE 57% of the time at two seeds, 19% at six.
   - H114's five verdicts, mean of seeds 44 to 49 ± from the spread: 1RVL49LQ a5-r14 −10.8 ± 0.8, P6TPNC3T a8-r22 −2.7 ± 0.5, 892GTHNB a5-r12 +3.1 ± 0.8, BLZMQ7NJ a5-r13 −5.4 ± 2.9, MXW8ATQD a3-r6 (1791571370444) −2.3 ± 1.1. On 46 to 49 alone (44 and 45 picked them out) the first two stay clear, 892GTHNB doesn't.

   Likely fix: read the mean over the seeds with the error from the spread between them (few seeds: Student's t); from two seeds print the readings and how many more it needs, no verdict. Say it in the row, workflow step 4 and D12. Whether plain pairs need the same isn't known.
5. H114's texts. (a) 2fe614a's message lays the four verdicts not given at all six seeds to the deck's luck; P6TPNC3T a8-r22 is Ante 8's boss, where no deck worth is counted: there it is item 4's rule. (b) "Both seeds use the same one first in 31" is 30, with 3 different and 25 only one (58); "27 more of those 58" means the 58 of the 77. (c) history.rs's header: "neither side's target was chosen on the values it's judged by" isn't so for a pick that keeps the consumable, which can use it later on the judge's own cards (15 of the 41 pairs, no lean shown).
6. A named use: (a) `use_on` takes the first of two cards alike only when no card in hand is face down, so with an unrelated one face down one move reads two ways (4 of 275 saved hands, one blind). (b) Medium named on a card is judged as a seal that does nothing, 0.00%, instead of "?" (`consumable::modelled` isn't asked). (c) `NamedMove::read` lets "play 3 [] on 1" through, cards with no consumable.
7. `target_of` still names cards by label: with a picks file from before 2026-12-24, two seeds that put a consumable on two cards alike but for one played this ante read as the same move. Compare the places.
8. A pick that keeps its consumable is judged with the use the judge would make of it, on the judge's own target; where that target is a card the pick plays, it never uses it and reads far worse (H122). LK1JWUX3 a6-r14 (save 1792352000676), Death first against a hand first: −22%, −30% and −31% at seeds 44, 45 and 47, each with its target among the cards played, −4.9% at 46, where it wasn't. Say it in the row, or read that seed "?".

Test level 1: item 4 the seven pairs' readings in `reviews/judge-own-targets-2026-12-24/` by the new rule, no new runs; items 2 and 6 unit tests; item 1 the scratch program's output under `reviews/`; item 3 against the logs. The advice unchanged (snapshot).

## Best play's tarot target turns on the seed

Where: any (the history's held-tarot hands; `search_against_reference`; no game needed)

_In play: Best play's "use Death first" would put Death on the right card more often where two targets read close._

Worth: on 28 of the owner's hands where the seeds differ, the set used is 0.33% under the best the three seeds named, 6 of 62 uses over 1% (Death's up to 3.2%), and 4 more picks find no target where another seed's is 1.2-3.8% better: most of what the seed costs a held tarot. In 45 first in-blind states with such a tarot the seed changes only the target on 10 (docs/design-history.md H112, H91).

What's wrong (a hypothesis): the target search (`tarot_values`, its race at 128 rounds, the deck changes' at 300) settles one target a consumable at the analysis' seed, and Best play's race carries it as fixed. LK1JWUX3 a6-r14: Death makes the 8♣ a K♠ at seeds 42 and 45, the 3♥ at 43 and 44; read closely the 3♥ is 0.9% ± 0.5% better. The deck changes' rounds at 150 moved 10 of 129 picks (H89).

1. On the history's hands holding a tarot that goes on cards: the target at three seeds, and which is best. `search_against_reference` can't say that, as another target never enters it (`uses`, `targets_of`, play.rs:210-226 at b86f4db): race each close target as a move of its own on the same rounds.
2. If it pays: count the target's noise where two are close, or run more rounds there. Test level 1.

## Fix-forward after 412d099: on a full row, a skip tag's joker counts the joker you'd keep (gap 21)

Where: any (`crates/core/src/advise.rs` skip-or-play: `one_more_long`, `made`, `edition_now`, `jokers_boss`; `measured_p`'s fallback)

Not beside "What's left of a skip tag's jokers".

_In play: with a full row whose weakest joker is still a good one, skipping for a Foil, Holographic, Polychrome or Negative Tag looks better than it is._

Worth: 34 of the owner's 78 saved blind selects with an edition tag have a full row with a joker to sell, 10 of the 23 Polychrome Tags they played among them. By how much each reads high: by the code, up to your weakest sellable joker's worth by Ante 8 over a typical find's ×1.25. Run on a probe (four eternal Jokers and a fifth, Ante 4, $15, a Negative Tag; `reviews/69fb3b5-outside-review-evidence/`): skip's By Ante 8 ×4.20 with a sellable Cavendish fifth, ×1.25 with it eternal, ×1.40 with a sellable Joker; a Foil Tag ×1.94 with the Cavendish.

`s` is your weakest joker you can sell:
1. **By Ante 8:** a pool joker's own value (`pool_own`) is your row with it in `s`'s place over your row with a typical find there (`LongRun::ratio`, `sell_base`), not over the row you have. A Negative takes no place, but `one_more_long(&[], Negative)` divides a row that keeps `s` by one that lost it, so `s`'s whole worth lands on the tag. A Foil, Holographic or Polychrome joker is never held against keeping `s`: a dead Polychrome one reads ×1.2 where you'd turn it down. The Rare and Uncommon Tags' joker has this too. `LongRun::replace_base` is the measure against your row as it is.
2. **This ante's boss:** where a pool joker in `s`'s place wins under 3 rounds of the screen's (`measured_p`), it gets your board's chance, which means keeping `s`; `jokers_boss` then multiplies by the edition (`edition_now`), so the jokers that fit worst gain the full edition.
3. `one_more_long` takes `s` off by `weakest_swappable` even where the long run has a slot coming free (`full` false), while `pool_own` keeps `s` there.
4. The same reaches the tags you hold, on both sides, and two more places: with a Negative and another tag, `jokers_long` reads `one_more_long` once with `s` kept and once without, so their order matters; `rent_long` sells `s` for a Negative too.
5. No test or fixture has a full row with a joker to sell, nor a Polychrome Tag.
6. Small: a shop joker that already has an edition (about 4%) is passed over by the tag (tag.lua `Tag:apply_to_run`): not modelled, not said.

First a scratch build on those 34 selects and the bot's: which verdicts move with the tag's joker held against your row as it is. Then fix 1 to 4 at one place: what a tag's joker adds to the row you have, `s` kept unless the joker is worth more. A unit test on a full row with a strong weakest joker (a dead Negative adds nothing; a dead Polychrome is turned down) and a Polychrome fixture. Test level 1.

Done = 1 to 5 fixed, 6 said in the note.

## What's left of a skip tag's jokers: the cards they take in the shop, one projection for them, the walk's eternals (gap 21)

Where: any (the code; the owner's saved blind selects with a joker tag)

_In play: skip-or-play leans a little too far to playing the Big Blind while you hold a joker tag and have money for more._

Worth: (h) is the largest. With the tags' jokers taking the whole shop, the most it can be, skip over play rises ×1.01 in the median of the owner's 19 Big Blind selects with a joker tag held (×1.23 at most, no verdict moved) and ×1.11 of the bot's 15 (×12.5 at most, BAVANG10-9 Ante 8 from a chance of 0.012, the one verdict moved, play to skip): `reviews/skip-tag-jokers-2026-12-23/bound.tsv`. Small Blinds not measured. (b): 0 of 3 selects moved. (f): 52 saved shops. The rest: not measured; (d) about $1 at most.

- (h) A tag's jokers come on top of a full shop: the walk's first shop still draws every card, though they take some of them. Tell the walk how many, on both sides.
- (b) A Negative Tag's joker isn't on this ante's walks (`skip_on_board`, `play_on_board`), where a Foil's is; of several tags' jokers only the first is.
- (c) On the shops' walks a tag's joker can always be sold, an eternal too (`made_pick`), so a skip reads high; by Ante 8 several eternal ones are each charged as your first (`slot_held`'s `more`).
- (d) What a tag's joker sells for leaves out a discount held (Clearance Sale; card.lua `Card:set_cost`). A Buffoon Tag's second pick is a flat $2.50. An Invisible Joker among them frees its slot at once when sold there (`made_pick`'s `locks`).
- (e) Past the money's cap a pool joker's own value is the first long run's (`pool_own`), the plans and editions it's weighed with the second's.
- (f) In a shop the jokers of the tags you hold aren't in this ante's chances, and the page says so. Goes with (b) of "Anaglyph Deck: the rest of what its tags do".
- (g) This ante's boss counts the best of the tags' jokers that come, where you could keep several (three Negatives read low), and after the Small Blind only the first shop's.
- (a) No wrong value known: `LongRun::finds_score` repeats `long_of_pair`'s path for several stand-ins. One projection for n jokers would keep them together. Not beside a claim on `project_with`.

Test level 1: snapshots, the owner's joker-tag selects old against new (docs/design-history.md H99).

## Fix-forward after 69fb3b5: a tag's rental read cheaper than a plain joker, four slow tests, a note on a joker with no place (gap 21)

Where: any (`crates/core/src/advise.rs`: skip-or-play's `rent_long`, `offer_longs`, the tag tests; the bot's saved shops named below)

Not beside "Fix-forward after 412d099" or "What's left of a skip tag's jokers".

_In play: at Gold Stake late in a run, the chance that a Rare, Uncommon or edition Tag's free joker comes as a rental makes skipping for it look a little better, not worse._

Worth: item 1 on a probe (a Rare Tag, Ante 8, $15, two Jokers): skip's By Ante 8 ×1.2431 at Orange Stake, ×1.2550 at Gold. Item 2: 478 s of tests one at a time on a loaded PC. The rest small. Reports: `reviews/69fb3b5-outside-review-evidence/`. Lines at 70f59f1.

1. `rent_long` (advise.rs:4174) divides a rental bought at $1 (`value::shop_price`) by a plain joker at its full price, though the tag makes both free (card.lua `Card:set_cost`), so a rental reads cheaper by the price less $1, more than its rent late in a run. Measure both at the price `pool_own` reads. `made`'s `held_money` has the same split, and its cost leaves out the edition's extra cost that its sale counts.
2. The commit's four whole-analysis tests took 234, 139, 41 and 64 s for 32 states. Move what a helper can show to helper-level tests (the pairing and `held_note`'s texts, `jokers_long` on a `with_long_run`; `made_in_one_shop` has one) and keep one or two.
3. `offer_longs` (:2649): a perishable on offer with no place (a full row, nothing to sell) gets no By Ante 8, yet a perishable Gros Michel there still gets its Cavendish note. Skip the note where `long_mult` is `None`. No fixture reaches the path; about 24 of the bot's shops do (BAVANG22-4 `a5-r9-041-shop.jkr`, BAVANG22-9 `a6-r12-072-shop.jkr`, …): run them 69fb3b5~1 against new and say which picks move.
4. `with_the_small_blind_on_offer_both_sides_get_your_tags_joker` asserts a held Rare Tag with Charm's pack above the pack alone, never above the held Rare alone: add that.
5. Text: advise.rs:4191 still says a Double Tag not copying a Double is "not read in the Lua here" (it has been); `takes` names one edition for several Rare or Uncommon copies; `SKIP_NOTE` says that a tag's Buffoon Pack reads the stake's stickers, not that the shop's own reads plain ones (`long_draw`).
6. In a shop the pool's jokers are read selling `c.sell_index` with `after = first_shop(run)` (0), while skip-or-play's `sold` uses `.max(1)`: on a full row whose weakest is an Invisible Joker one round from its copy, `pool_own` and `finds_score` take off different jokers.

Test level 1: the snapshot. Done = 1 to 5 done, 6 done or said in gap 21.

## Every tarot and spectral that goes on cards is raced for its targets in every shop

Where: any (a profile and the shop check on saved shops; no game needed)

_In play: a shop's advice could come up to a fifth sooner, if a cheaper way to value the tarots you aren't offered moves no pick._

Worth: the tarots and spectrals (`tarot_values`) are 27% of the timing set's shops and 22% of the five slowest bot shops; 67% of that is the pool's that go on cards, which no option takes as its own value (`valued_singly`), each raced for its targets on one sampled hand: about a fifth of a shop. On 10 rich visits valued twice, the second valuation races every one again (43 s of 454). Halving the race's cap or first batch cut a shop's decisions by 5.0% and 3.7% only and moved no top option of 48 shops; that the count of races (about 21 a shop) costs more than their rounds is a hypothesis (docs/design-history.md H89, "The shop options step"). What the pool's values move in the picks: not measured.

What's wrong: every tarot and spectral the game can offer is valued in every shop, for packs, what money buys (`value::Spending`), The Emperor and the tags' packs. First what those values move: the shop check on the 144 judge shops with them from a cheaper estimate (one race per kind of effect, the previous shop's, or the odds alone). Then take whichever moves no pick judged worse, and let the second valuation read the first's where its long run doesn't change them. Test level 1.

## Fix-forward after ba61986: a sampled hand's size from the round it stands for, and what the typical hand's text gets wrong (gaps 4 and 12)

Where: any (the owner's saves named below; the parity tier for item 2)

_In play: under The Manacle, or with a Juggle Tag used, "use The Chariot now or keep it" imagines later hands of the usual size, not of the round you're in. Nothing seen so far where that costs you._

Worth: small. Item 1: of the owner's 6,533 states 3 hands and 2 blind selects hold a consumable that goes on cards with a hand size of the round's own; put right, 1 of the 3 hands changed its first move (EH6FFRAK a4-r10), which the seed alone changes too. Item 2: Obelisk is owned in 63 of those states and 240 of the bot's, none with one of the three hidden hands ever played. Item 4: Card Sharp is owned in 933 of the owner's states (9 of 53 seeds); no top pick of 184 shops moved. Item 5: 15 to 18 deals in 100 where 16.7 is even. Lines at b025e77.

1. `kept_decks` (advise.rs:7759) deals a held tarot's later hands at `run.hand_size`. While the round has hands left after this one they can be this round's (`RunState::round_hand_size()`); on its last hand they are the next round's, where the usual size is right. At a blind select `hands_of` (:7650) should take the size the next round starts with (`Board::at_blind_set`: The Manacle's −1, a Juggle Tag's +3). One place that gives the size, built on those two. The blind select's half is also on "What's left of gap 12": whichever lands first takes it off the other.
2. The game shows a hidden hand type once it's played (state_events.lua `G.FUNCS.evaluate_play`), and Obelisk counts only the types shown (card.lua `Card:calculate_joker`). Nothing sets `Level::visible` after a play, so a later hand misses it: Obelisk, a Flush Five and then Four of a Kind scores 700, by the game's rule 840. Fix where the engine counts a hand as played (`make_pass`, score.rs:2945, kept by `after_hand`, :1758), for all three types, with a test.
4. Card Sharp's share and score gain read too high (sim.rs `typical_hands_detail`, `best_play(&at, hand)`): each hand is chosen with its ×3 already counted, so half of all deals repeat a type, against a third to two fifths with each hand chosen on the round's first board and scored on its own. Its error against the simulated rounds, chosen so and as committed: 0.060 and 0.089 on 12 owned, 0.071 and 0.095 on 34 jokers, 0.072 and 0.117 on 12 shops; the others the same either way. H93 keeps it, because no player picks a hand as if the ×3 weren't there, so the closer reading likely makes up for something else the deals leave out (the discards?). Take it (with the run's hands played as they stand, for Loyalty Card's turn), or say in the register row that Card Sharp reads high for this. Evidence: `reviews/b4cb593-outside-review-evidence/`.
5. "Loyalty Card pays on one hand in six, whatever its count is now" holds at whole cycles only: use a deal count that is a whole cycle, or say it in the row.
6. Text: the register row "Typical hands" names Ride the Bus, Square Joker and Card Sharp as reading high when offered; Banner (×1.65 where the rounds say ×0.99), Blue Joker (×1.88, ×1.53) and Burglar (×1.02, ×0.86) read higher still. H93: the owned gain is mostly 4 Loyalty Card rows on 2 seeds, and the table's held-cards row counts Loyalty Card's turn the older way.

Test level 1: a test an item, the snapshot, `patches/typical-hands-probe-2026-12-23.patch` again for item 4, Best play old against new on item 1's 5 states at seeds 42-46.

Done = both sizes from the round they stand for, or gap 4 says why not; the hidden types shown once played; Card Sharp no further from the rounds than before aa46454, or H93 says why not; the row's text right.

## Fix-forward after 390a87b: the spectrals' new cards are never Stones, and a Stone is matched by what you can see of it (gap 24)

Where: any (`crates/core/src/advise.rs`, `model.rs`, `whatif.rs`, `crates/cli/src/main.rs`; no game needed)

_In play: Familiar, Grim and Incantation are valued on the cards the game can really give; a tarot or spectral named for one of two Stones means the right one._

Worth: small. Of 16,868 saved states: item 1 in 42 (12 the owner's); item 2: two Stones alike but for a bonus or The Pillar's mark in 126, one of them in hand in 26 (one seed), The Tower beside a Stone in 30, none under The Pillar; item 4: 29. Items 3 and 5 are commands typed by hand. How far any moves a pick: not measured. Lines at 390a87b.

1. `random_card` (advise.rs:7381, Familiar, Grim and Incantation at :7424) draws a Stone one time in eight. The game takes `m_stone` out of that pool (card.lua `Card:use_consumeable`, `cen_pool`): one of the other seven, each as likely.
2. A card is found again by `Card::same_kind`, which leaves out a bonus and The Pillar's mark but compares rank and suit. (a) Two Stones you can tell apart (a Hiker bonus, played this ante) match each other: `tarot_values`' `hand_idx` (:7221) can take the one in the draw pile for the one in hand, so a seal put on it also frees it from The Pillar in the simulated round; `whatif --remove-cards` takes the first. (b) A Stone The Tower makes in a simulated round keeps its old front (`consumable::apply`), so it doesn't match your other Stones: `RoundGoals::played_shift` charges it nothing before The Pillar, `seen_gain` misses it. For both: look for the card itself first (`order_eq`), then its kind, and let two Stones be of one kind whatever their fronts. Don't blank The Tower's front: you saw that card, so it's known if Vampire strips it.
3. `score --hand` without `--golden` scores the save's own cards; with Vampire the trace names the Stone's hidden front and counts it. Hide the fronts there; `--golden` and `state --json` keep the save's.
4. The note on what isn't modelled for Stones (`STONE_NOTE`) is left out where the only Stone is in the open pack, and `whatif` never says it. Say too, in the register's row on the stripped front, that a play counts as a sure win on that Ace of Spades (Vampire with Arrowhead: 72 points where a 2♦ gives 7).
5. `Card::parse` refuses `Stone`, the name the advice now uses, so `whatif --remove-cards Stone` needs a made-up front. Read `Stone`, `Stone:holo:gold`, as the hidden one (`Card::stone`).

Test level 1: a test each, the snapshot with every move explained (item 1 moves `pack_hex_pays_nothing` among others), the shop check on item 1's 42 states. Done = the five fixed or, for one not worth its code, said in gap 24.

## Fix-forward after 82f7c1c: the shop judge never opens a pack after an option, so a pack against a joker leans to the pack (gaps 17 and 23)

Where: any (`crates/core/tests/shop_playon.rs`; the judge shops and the main PC's judge cache)

_In play: nothing directly. The shop judge, which says whether a change to the shop advice was better, can lean toward a pack whenever a pack is set against a joker or a reroll, and doesn't say so._

Worth: 5 of the 24 moves in the main PC's judge cache set a pack against a joker or a reroll; how far the lean moves them: not measured. Evidence: `reviews/82f7c1c-outside-review-evidence/`. Lines at 82f7c1c.

1. After an option, the rest of the shop (`shop`, `Visit::Rest`, shop_playon.rs:1811-1857) buys jokers and rerolls but never opens a pack: after a pack the branch can still buy the joker, after the joker it can't open the pack. `shop_judge` prints the walk-out reading only for a move to or from leaving, or where a side takes several things (`takes_several`), and nothing says which reading a verdict goes by when they differ. Choose one on I6XKKH65 a2-r3 and P4NKP4S7 a3-r8 (Arcana Pack $4 against Turtle Bean $6, $20 held), and say in gap 17 which reading counts:
   - an order question where the money pays, A then B against B then A, so both sides are offered the same (options can take `…+joker:j_hanging_chad+pack:4:8:2`); walking out for moves to or from leaving;
   - or walk-out for every move with a pack on one side.
2. I6XKKH65 a2-r3, the owner's pair: +0.001 ± 0.044 rests on trial 21, where the pack deals Popcorn and Turtle Bean and both policies keep them to the boss; without it −0.035 ± 0.026. The docs (H111, gap 17) read it as even: say it leans to the pack but for one trial.
3. docs/design.md gap 23 still gives that pair over the pack as +0.019 ± 0.045, from before 82f7c1c; gap 17 has +0.048 ± 0.041. Use gap 17's.
4. Counts: the cache holds 24 distinct moves, 9 to or from leaving, 10 on the judge shops with 3 to or from leaving; H111 and gap 17 say 26, 10 and 11. H111's 9 states and P4NKP4S7 ran on a draft judge never pushed (66b3523), which only the evidence's README says.
5. Small, in no saved shop: a Judgement or Wraith on a full row can sell a Chaos the Clown whose reroll is used and draw another in one step, and `Here::row_now` gives no free reroll where the game does; `Judge::there` leaves out the jokers of an open Buffoon Pack, which the game won't deal again while it's open (card.lua `Card:set_ability`), so `held:c_judgement+@pick:j_x` can deal `j_x` twice; `BAV_PLAYON_LEGS` prints 0 rerolls for the `money` option.
6. The judge doesn't pay an Investment Tag you hold at the boss's cash-out, which the advice counts (H122). BLZMQ7NJ a3-r7, three held: Arcana → Celestial Pack reads −0.072 ± 0.031 without it, +0.033 ± 0.034 with it. Ten lines: `patches/gap39k-2026-12-25/judge-held-tags-70f59f1.patch`.

The judge only, no advice. Test level 1: a test for item 1's reading; its two shops at 12 trials, old against new.

Done = 1 measured and decided; 2 to 4 in the docs; 5 and 6 fixed or said in the module's doc.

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
- *The Dagger's growth* can move first picks; whether for the better isn't known. As valued now it is 4th to 10th in all 10 shop visits that offered one, though the owner bought it in 4 of their 7; set to +6 Mult (about what theirs had by the next ante) it is first in 1, at +12 in 5, three of them the owner's buys; in 4 open Buffoon Packs first in 1 and 3. Part of each move is Mult not yet earned, as the settings count it from today. On the owner's 17 visits with one owned that grew, the first pick moves in 3.
- *Fortune Teller's* moves no first pick in 22 offers; shops with one owned not measured (217 of the owner's states on 4 seeds).
- *Madness's* growth and loss moved 8 of 46 (2 better, 1 worse, 3 even, 2 on lost boards); the worse one came from counting growth to Ante 8 for one on offer, the moves from the jokers it destroys were none worse.
- Not measured: Hiker (on offer in 47 states, never owned), Glass Joker, Caino.

A lead cheaper than the whole: only Madness's loss, for what is bought beside one owned and for one bought onto a full row (A7LD1T91 a6-r16: today's advice puts it first, the judge reads the two picks even). The patch, its tests and what the review found wrong with it: `patches/gap8-madness-2026-12-22.patch` and `.txt`. For the Dagger, a fix's worth needs a judge that plays it: step 3 first, then the probe's shops judged.

1. A joker's loss measured over the growth runs' rounds (`sim::grown_over`) for every joker, not a formula for one.
2. Madness's step in `setting_blind` from the patch, the joker it takes chosen by the joker, not by its place in the row.
3. The Dagger's step, its hold in `PLACE_UNMODELLED` lifted, the order search scoring each order on the board `Board::at_blind_set` returns.
4. The bosses' odds on the row the blinds before them leave: gap 28's chain, parked on the owner's word, or named as not counted.

Changes the engine and the valuation; test level 1 and the parity tier (its `SETTING_BLIND` group).

## The calibration log counts a blind as lost when the page sees another run

Where: any (code and a test; the owner's log is in the data repo too)

_In play: nothing changes on the page; its record of how often a shown chance came true counts some won blinds as lost._

Worth: 4 of the log's 24 losses, 3 of them among its 4 losses at 99% and over, so its top band reads worse than it is; none found among its 9 losses at 10-90%. No pick moves.

What's wrong: `calibration.rs` `Tracker::observe` closes every open blind as lost when the state it's given is another run or none. Three logged losses are of runs that went on: LVZ4W3KB-1-Boss, 7JR7ZTZ6-7-Big, 35K1TYBU-3-Small, each shown at 100%. In doubt too: IBGHV1IW-2-Boss (100%, saved again mid-round 17 hours after), and 892GTHNB-5-Small (97%), logged lost while its saves already show it defeated; why isn't diagnosed. Leaving such a blind open "unless its run was seen lost" would lose the real losses: the game deletes the save on a loss (game.lua `Game:update_game_over` → `remove_save`), so the page sees no run then (`ui.rs`, `Error::NoRun` → `observe(None, None)`), and a blind left open drops out of `report()`.

1. Measure what the end of a run leaves to see: for each logged loss, the last save and what came next (no run, another run, the same run later), and whether anything tells a loss from leaving to the menu or switching runs.
2. Keep won, lost (the evidence from step 1) and unresolved apart. An unresolved one closes when its run comes back. `report()` and `balatro-advisor calibration` show how many are unresolved in each band.
3. Write on each new `Prediction` which state it was made on (the save's name or a fingerprint): three of 25 replayed blinds were logged after a discard or a consumable the matched save didn't have yet.
4. The old wrong lines corrected or left out by the reader, IBGHV1IW's if step 1 shows it was no loss.

Level 1: tests with a run left and returned to, another run opened in between, and a real loss (the save gone), which must still count as lost.

## A crashed LLM run resumes from its newest save, and its folder says who played it

Where: any (a synthetic folder; one short native agent resume)

_In play: nothing; a crashed LLM run goes on where it stopped._

Worth: rare. At 665 saves in 117 of the 256 bot folders the last by name isn't the newest, so a crash there would resume wrongly; one of 389 runs was resumed, rightly, and only LLM runs resume.

What's wrong: `tools/botrun.py` `one_run`, `--resume` takes the last save by name, so `a4-r9-…` beats a newer `a4-r10-…`, and `a3-…` a newer `a2-…` after a Hieroglyph. And who played a folder is inferred afterwards from runs.jsonl (`tools/find_saves.py` `whose`), where a killed run leaves no record.

`--resume` takes the save with the highest number (find_saves.py `order`). `one_run` writes who plays into the folder at the start and at each resume (strategy, label, commit, the save it went on from), which `whose` reads first, the inference kept for older folders; `tools/push-data.sh` and `tools/colab_run.py` carry the file. Test: a folder past round 9, one whose ante went down, one agent run stopped past round 9 and resumed.

## A seed played twice: the second play in a history folder of its own

Where: local (the live page's history; the owner's saved games)

_In play: nothing on the page; replaying a seed keeps your two games apart in the history._

Worth: not measured; none yet (53 runs, no seed played twice). It comes up once the owner replays a seed, as the benchmark's comparisons do; until then they rename the folder by hand, and a forgotten rename merges two plays.

What's wrong: the page keeps every state in `history/<seed>/`, named by the millisecond (ui.rs `keep_history`), so a replay overwrites nothing but lands in the first play's folder, and every reader takes a folder as one run (choices.rs, handlog.rs, overrides.rs, tests/history_picks.rs, `tools/status.py`). The bot already keeps a replay apart (`bot/shops/<seed>-<n>`).

`keep_history` starts `history/<seed>-<n>/` when the state is a new run of a seed already there (Ante 1's first blind select, after a later state in that folder); the readers that take the seed from the folder's name take it from the save. Test: the history check and `overrides` on a seed's two plays, with the folders as they are unchanged.

## What's left of gap 37

Where: any (the Lua for each copy context; the parity tier if the engine's contexts change)

_In play: the order Blueprint and Brainstorm stand in, at the moments besides a plain hand._

Worth: not measured past what gap 37 records. None of the owner's copy boards in a blind held a joker a copy acts on outside a hand; two copies together on no owner board. Letters keep their names; the missing ones are done.

- (a) The order at the moments besides a hand: the blind's start (Riff-raff, Marble Joker, Cartomancer read the row as it rests; the hands Blueprint beside Burglar gives are counted), the first hand drawn (Certificate), a discard (Burnt Joker, Mail-In Rebate, Faceless Joker), the round's end (Mime's held cards), leaving the shop (Perkeo).
- (b) Two copy jokers' targets searched together: one is moved at a time now (a register budget).
- (c) The copy's order is chosen by the hand's chips alone: one that changes the money or a joker's growth is never taken, not weighed. The guard reads the floor pass, so a copy's chance money (Business Card, Reserved Parking) and Space Joker's level-up aren't guarded at all. (c2) Where a roll is asked, floor and ceiling are averaged, which weighs a Lucky card's 1 in 5 as a half: use the odds.
- (d) Under The Hook the copy's order is set before Play and measured on the hand without its discard, so an order that only pays with the cards The Hook leaves isn't found, even where it takes every card held (one set: no cost to measure). Measuring each order over every pair it could take cost 32 min against 5 on 2BTAA2XK a7-r20. `sim::held_value` counts held cards by that order, so some of its counts follow this: Blueprint, Shoot the Moon, Joker, a Pair of 2s with 4 and 3 held, a Queen in the pile leaves Blueprint on Shoot the Moon with a Queen held (84 against 140). An order chosen on what The Hook leaves makes them right. It also simulates no discard where the draw pile is empty. Reach in the saved games: none.
- (e) Face-down plays (`blind` options) show no joker order. (e2) Under Amber Acorn the jokers are valued as they sit, unshuffled, with no copy moves. (e3) The old in-blind joker places (`evaluate_candidate`'s right end, left and freed slot) run only with `arrange` off (Amber Acorn, unit tests): retire them if it gets its own model.
- Best play's order for a play (`advise/play.rs`, `jokers`):
  - (g) It is named by chips gained, so a move that changes no outcome is named where your row already wins the hand (fixture `blind_blueprint_moved_for_the_play` pins one). One measure on min(score, chips needed), and past the need the chips carried, would replace today's gates (0.5% gain, the need reached only by the order, no order that doesn't surely reach what your row surely reaches). The mirror case is open too: under The Hook the need gate reads floors averaged over the pairs, so where your row reaches the need on average but not surely and another order surely does, none is named.
  - (h) The order named is the first that scores as much, not the fewest moves (`blind_order_found_for_the_play` moves two jokers for nothing): put back each joker whose return doesn't lower the measure.
  - (j) The cards' as-they-sit check runs on the analysis's joker order, not the one named.
  - (l) The play's shown score and chance, and the moves' race, are on the analysis's row, not the order named: where Best play keeps your row for a hand it surely wins it shows the valued order's lower floor, a sure-win play can lose the race, and the order panel's "Better order" still names the valued order with no "this hand" note. Reach in the saved games: none. The history check's pick line holds no joker order, so it can't see a change to it.
  - (m) Best play's shown score stops below what its own order scores, 1 of 6 plays the bot moved: Ante 2's The Mouth, Q♠ Q♦ 8♦ 2♣ shown at 420 with Green Joker, Fibonacci, Blueprint, Brainstorm, Turtle Bean; the game and `balatro-advisor score` give 600 (both copying Green Joker). 420 is one copy on Green Joker, so (b)'s one copy at a time is a lead, not run. The state: `~/.local/share/balatro-advisor/bot-joker-order-test/capture/a2-r5-002-hand.*` on the main PC (a fixture first).

Done = each letter measured, then fixed or closed with its number in gap 37.

## What's left of gap 27's eternal slot: a strong eternal you hold, the pool's eternals, open-pack picks

Where: any

_In play: how much an eternal joker on offer is marked down for the slot it holds for good._

Worth: the charge for that slot changed what the bot does on 24 of the 65 moments where it could, on 11 seeds; six played on from the same save: further with it on 4, a win lost on 1, level on 1, so whether it pays, and how strong it should be, is open (docs/design-history.md H113). 12 of the 412d099 batch's 25 runs ended with 3 or more eternals, all 4 wins and 8 of the 21 losses among them. The parts below: not measured.

(a) The pool's jokers (rerolls, Buffoon Packs, the dig list, the walks' finds) are never eternal or perishable, and rentals only pay rent on the walk, though a share of the game's are at Gold Stake (30% of eternal-compatible jokers from stake 4, common_events.lua `create_card`; H80): they likely read high there, and leaning to leaving. A skip tag's joker carries the stake's stickers already (`sticker_mix`, `LongRun::by_stickers`), which took 0% to 6% off skip over play on 37 of the owner's selects. The shop judge deals plain jokers too, so it can't prove the change until it deals them with stickers: that comes first.
(b) The charge (`LongRun::slot_held`) counts every eternal you hold as filling a weak slot: where they are among your strongest jokers, an eternal on offer is charged as the k-th weakest slot when it would take a weaker one (reads low). Place it among the eternals you hold by their own By Ante 8, which the long run has only for jokers it can sell (`sell_base`). RB51DNGQ a3-r6 is a spot it likely reads wrong: Arrowhead held, Green Joker then The Tribe, which the owner bought.
(c) The second slot's weight is the unsure one: 1.3 in use, 1.5 on the owner's last late shops. First how many of H113's moments 1.5 moves. More pairs of runs (8 hours or more in the cloud) only beside a change to the charge.
(d) Open-pack picks moved 4 times (BAVANG11 a2-r3-014, BAVANG22 a2-r3-013, a2-r3-015, a3-r5-027), and the judge can't play them.
(e) A copy of an eternal (Ankh, a charged Invisible Joker) keeps the sticker (`copy_card`) and holds a slot for good, uncharged and unlabelled. A Buffoon Pack's pick sells for half the pack's price (`buffoon_pick`), not its own. The path past 5 slots (`past` in `slot_held`) is run only by its unit test.

The owner's word waits here: fixture `shop_splash_eternal_rental_half_renting` (BAVANG07 a2-r5), leaving above an eternal rental Splash, is pending: its chance at the next ante's boss puts it above on 4 of 5 seeds in spite of ×0.76 By Ante 8 (H120).

Test level: snapshots and the shop check.

## Vouchers the shop doesn't value say so

Where: any (the shop's voucher notes)

Worth: a label on Hieroglyph, Petroglyph, Observatory and Telescope, and on any other whose note doesn't say it's unvalued (not checked); no pick moves.

`shop_options`' notes describe these vouchers but don't say they aren't valued (`plan::apply_voucher` returns false for them, so their long run stays empty), against docs/design.md's register and CLAUDE.md's "say what the advice doesn't know". The output's notes only. Level 1: the snapshot.

## The bot at `large`: does a 30 s-sized budget everywhere play as well as no limit

Where: local (the batch's command and its row are in the vault note; step 1 runs anywhere)

_The owner's question (2026-12-03): "was it found that the 30s mode is basically more or less as good as the unlimited one?"_

Worth: a batch at `large` would take about a quarter less time (not measured). Runs without a limit are already the same on any load and machine (D22).

`small` plays worse than no limit: mean ante 4.24 against 4.96, 1 run past Ante 5 against 11 (docs/design.md's register row "The bot's work budgets"). It leaves packs, rerolls and skip-or-play unvalued, because the first answer it holds comes before them (`blind_select_sink`; a shop with money past the cap holds none and runs whole), so slices of time per part don't help; an answer held with every kind of choice at a rough value would. `large` isn't the page's 30 s mode: the page cuts only a blind's quick pass (the row "The live page's time limit"), so the owner's question is the blind hands' part of step 1.

1. No game: the 56 states of that register row and the 8faf446 batch's kept first-blind moments, each at `analyze --budget large` and with no limit (--sims 100 --seed 42): shops that still answer with their first ranking (`time_limit.held`) or run past the budget with none, blind selects without a skip verdict, hands where Best play answers "not decided", and how often the pick differs. If `large` still cuts a good share of any kind, the vault note says so, the batch isn't run, and that kind of choice is the next card.
2. Otherwise the batch (about 11 hours, with a one-line notice): the vault note's command with `--game native --bench --budget large --max-minutes 50` (the same command resumes, also across a suspend), against an unlimited row on the same code where there is one.
3. The row in the vault note (`tools/status.py --bench`), the register row's result, and whether reruns use it.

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

Worth: with Photograph, Hanging Chad and Joker the Flush K A A Q J scores 3,852 with the King first, 1,308 as the engine orders it (H118). How many saved hands hold Photograph, Hanging Chad or Raised Fist with a choice of order: not measured.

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

Worth: on spread boards (B43IFPN9, hands about 30% each) a planet or Celestial Pack moves the next boss ×0.99-1.02 and ranks below leaving; where one level moves the score it ranks clearly above (at 3143be3). Not measured on today's code, nor how often the owner's boards are spread.

The projection values the planets of one main hand (gap 9). Step 4, the shop check on Celestial Packs and planets.

## Gap 1: Best play's search misses, the budget's early cuts

Where: any

Worth: on fixtures picks are 1% ± 0.5% below the reference's best (wall_cryptid seed 42); in the owner's blinds not measured. Fixture `mark_facedown_spade_kept` waits on it.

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

Worth: on the owner's 144 judge shops a partner bought once seen moves a joker on offer past leaving on 11 of 173 offers, about 5 of them real combos (Photograph with Hanging Chad on three shops, Mime with Baron), the rest within 4%; two offers swapped on 3 of 61, each a near-tie; the bot's 40 offers: none. How far a run moves: not measured. Cost: +3.9-4.5 s a shop (+6% to +23%).

What's wrong: the long run fills empty slots with stand-ins that never work with what you own, so Photograph is worth the same whether Hanging Chad can still come or not (0.93-1.12 → 1.27-1.59 with it). Stand-ins drawn from the pool by their odds don't do: a random joker is weaker than the find a player picks. The change: a joker on offer (a pair's, a Buffoon Pack's too) valued with its best partner from the pool in an empty slot's place, at its chance of showing by Ante 8; partners screened cheaply first, with a margin over the best-of-many bias (1.6%). The diagnostic: `patches/gap27-partner-diag-2026-12-05.patch`.

1. Ask the owner's word in one question in game terms, if not given. Read gap 27's "Measured 2026-12-05" and gap 23.
2. Build the term in the one measure (`LongRun::long_of`, `long_of_pair`, `fill_slots`), the screen within the timing limit; Blueprint, Brainstorm and Baseball Card's rarity as the measurement notes.
3. Prove at level 1, and at level 3 as choices, not wins: the bot, old against new, on seeds whose shops offer Photograph, Hanging Chad, Mime or Baron (I6XKKH65, S1XKN84L, CFWUUN7H): does it buy the joker, buy the partner when a later shop shows it, and play them together?

Done = a joker that needs a partner is worth its partner's chance by Ante 8, and on the combo seeds the bot buys the pair and plays it.

## What's left of gap 23: a pair's money, perishables, three jokers, packs, the reroll after the buys

Where: any

_In play: two jokers on screen bought together, read as one choice._

Worth: a pair ranks first on 3 of 34 shops checked that show two jokers the money pays for (343 of the owner's 2,027 shop screens); each item reaches a part of those, not measured how far.

- (a) Neither joker of a pair is one the money's walk may later sell for a find (`BoardChange::added` none), so it reads low where a later find would beat one.
- (b) A swap's money left (`money_after`) leaves out its sale's money, a single swap's as a pair's.
- (c) The walk counts Chaos the Clown's free reroll even on an option that sells it (`money_value_walks`' `chaos`; I6XKKH65 a2-r3's pair).
- (d) Not tried: a perishable in a pair (said `not modelled`), three jokers, a Mega Buffoon Pack's two picks, a reroll or boss reroll on Credit Card's debt, Credit Card and a joker bought on its debt as one pair, a shop Judgement or Wraith on a full row whose sale would pay for it (marked "can't afford"; the bot buys before it sells), a sale before the first buy where a free slot would take it, an over-full row.
- (e) The reroll after the buys, and a reroll against the shop it throws away.
- (f) `LongRun::past_reached` counts each joker on offer, not a pair.
- (g) Unproven paths: `in_your_row`'s remap of the second sale where the order advice rearranges the row; "as if bought" takes a shop joker by key, so with two copies on screen it may buy the wrong one ("Two of one joker on offer").
- (h) Heuristics: with both used up by Ante 8 the second's place is an empty slot's stand-in, not the typical find; two DNAs' factors multiplied.
- (i) `two_jokers_on_screen_are_one_option_bought_together` runs several full analyses (minutes in debug): test `pair_sims` on a built `Ctx`.
- (j) Ranked again after a pair's first buy, the second isn't always first: not on 4 of 21 bot shops (BAVANG03 a1-r1, BAVANG05 a1-r1, BAVANG12 a4-r11, BAVANG08 a3-r7), why isn't known. On the two Ante 1 shops the judge can't tell first joker + pack from the pair. The bot buys both without asking again. Raw: `reviews/2026-12-24-pair-both-jokers-evidence/`.

Test level 1 (the shop check on the states each reaches, `shop_judge` on the moved picks). Done = each fixed, or closed with its number in gap 23.

## What's left of gap 5: rolled payouts, round targets

Where: any (the parity tier only if the engine's rolled outcome changes)

_In play: the money The Magician's Lucky cards, Business Card and the like are expected to bring._

Worth: money read once on 96 rounds can be as much luck as pay (docs/design-history.md H112): Lucky on two cards read $0 or $4.48 an ante for about $3 (+3.6% or +26% By Ante 8 for about +18%), one Gold card $1.25 to $2.62 by the seed; a dollar an ante is worth 0-5% By Ante 8. The Magician is on offer or held in 106 of the owner's 5,479 saved shops, packs and blinds; 43 of 99 Standard Packs hold a Gold or Lucky card or a Gold Seal. How far a pick moves: not measured, nor (b).

What's wrong: a deck change's money counts only past 2 standard errors of its mean (`LongRun::deck_income`, `money_difference`), and a payout the game rolls stays under that: one Lucky card's $0.55 a round (seeds $0.18-0.81, error $0.23-0.43) mostly counts as nothing, where a Gold card ($0.53-0.80, error about $0.13) clears it. The jokers' rolled money (Business Card, Reserved Parking, a Lucky card under Lucky Cat) has the same noise. More rounds, or the error counted where decks are compared, belong with it.

1. On the owner's states with a Lucky card on offer or a money joker that rolls: how often the money counts as nothing, and how far counting it right moves the pick.
2. If it moves picks: (a) the engine's scoring pass adds what a roll pays at its chance beside the roll (`RoundResult` carrying it, `plain_round_cash` reading it), the rolls that steer play unchanged; one measure for jokers and decks. (b) With a deck of another size the round's targets (Idol's card, Mail-In Rebate's rank, Castle's suit: `Board::draw_round_targets`) land on other cards than in yours: pick them through the pairing (noise, not bias).
3. Step 4 (the parity tier if the rolled outcome changes), the shop check on states with a Magician, Lucky cards or a Standard Pack.

Done = a rolled payout's money counted wherever a round's money is measured, and the round targets paired, or each recorded in gap 5 as not worth it.

## What's left of gap 4: a held tarot used only where it reads clearly above keeping

Where: any (the owner's saved in-blind states)
After: What's left of gap 5: rolled payouts, round targets

_In play: "use The Magician" or "keep it" would change less often when the page works it out again._

Worth: small. Where the seeds differ, using or keeping turned on the seed for 15 of 29 tarots. A use only where it reads 1% or 2% above keeping: 7 or 5, and 0.07-0.18% less lost a call (H112, chosen after seeing those states).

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

What's wrong: the judge's policy (`tests/shop_playon.rs` `Judge::aim`, `with`) reads your jokers as saved and a bought one at its bought size, so on a full row it can sell a Green Joker the rounds have grown or keep a Popcorn that's used up, while the chained scoring counts what the rounds did. Also not played by it: a tarot held for a better moment, a second deck change on one that destroyed or added cards; a perishable bought is kept for good.

1. With `BAV_PLAYON_LEGS`, on the 144 judge shops' moved picks and gap 28's six: how often a branch sells, or keeps past its use, a joker a round changes (`engine::CHANGE_IN_ROUND`, Popcorn, Turtle Bean). If nearly never, record it in gap 28 and close.
2. Else read a held joker at its mean state after the rounds the branch played, and judge both on those shops.

Done = how often the blind spot moves a branch, measured, and fixed where it does.

## Gap 28: blind odds, shop survival and outlook chained

Where: any

_In play: the page's odds for the blinds ahead read your jokers as they are now, though Green Joker grows and Ice Cream melts on the way there._

Parked on the owner's word (2026-12-03: "only if picks move"). Comes back when a judge shows the moved picks better, or when bot runs lose to such a misread at Antes 1-4; whether H103 meets that for the round's end alone is the next direction check's or the owner's call.

Worth:
- *Growers and what a round itself uses up* (Green Joker, Ice Cream): this ante's chance is off by more than 0.05 in about 11% of the owner's shops, 18% at the next ante's boss (0.15 on average on 139 boards with a Loyalty Card, 0.03 on the 25 where nothing grows or fades). The top pick moves outside a tie on about 1.5%, all at Antes 1-4, toward a grower bought early and away from Ice Cream; the judge has six such picks about even (2 better, 2 worse, 2 within, −0.05 ± 0.12).
- *What a round's end takes* (Popcorn's Mult, a perishable's rounds): the first pick changed in 10 of 36 owner shops at Antes 1-3 with such a joker first, the judge leaning to the new picks, +1.00 ± 0.33 in all, half from one shop, none clearly worse (docs/design-history.md H103). On five Ante 7 shops of BAVANG07 and BAVANG24, both lost at Ante 8, the chance at the next boss goes from 0.36-0.76 to 0.00 with the perishables' rounds counted, 3 of 5 first picks move; not judged (H116). A perishable of yours runs out by the next ante's boss on 148 of the owner's 551 shop visits and 106 of the bot's 219.

What's wrong: Best play plays each blind ahead from the board the one before leaves (`value::Ahead`, `sim::chained_runs`); the shown blind odds, the shop's survival (`Ctx::before`, `before_of`, `BEFORE_READ_FLOOR`) and the outlook play each from your board as it is now. The shop judge chains already; its policy doesn't ("The shop judge's policy reads a held joker as the rounds left it").

1. The round's end first, by itself: each joker a round's end shrinks or debuffs (`whatif::round_end` lists them) read at the bosses ahead as it will be by then. A start: `patches/gap16-rentals-2026-12-24/fade-scratch.patch`, its limits in the README there.
2. The whole: the shop's survival and the next ante's boss on each option's board's chained runs (one measure, rule 1), then the shown odds and the outlook. It replaces `sim::Later` (Loyalty Card's count, H117) and `BEFORE_READ_FLOOR`; first measure how far the product of the blinds' chances is from the chained chance on `tools/shops-gap7.txt`. The Pillar's blinds stay out until gap 15's card steers the player there (M9T2ND47's Ante 2 boss 0.94 alone, 0.52 chained). The chain skips the round-end steps today. The diagnostics: `patches/gap28-chained-diag-2026-12-03.patch`, `gap28-pick-diag-2026-12-03.patch`.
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

Worth: mostly a goalpost reading ("as good as the owner"), not a fix. `overrides` already sets the owner's choices against the advisor's on their own states; this adds the bot's path after the first choice that differs. The owner: 52 runs, 7 won, 25 with states at Ante 5 or later (2026-12-03). A pilot on older code: Q815VJET Ante 8 (the owner's states stop at Ante 2), A7LD1T91 Antes 5 and 8 (the owner Ante 9), Q84UC3NR Ante 5 (the owner 6), B43IFPN9 Antes 4, 5, 5 with short deadlines (the owner Ante 5's boss).

1. From `~/.local/share/balatro-advisor/history/` and `tools/status.py`: every one of the owner's seeds with the deck and stake the bot plays, not picked by how far the owner got (a pick by outcome biases the comparison), and how it ended; one left unfinished isn't a loss.
2. The bot on those, same deck and stake, no deadline: pilot 3, then the rest (say how long first).
3. As a whole: antes and wins against the owner's finished runs. Seed by seed only at the first choice that differs on the same screen, or where screens match again on the same board and money, on seeds where one side got 2+ antes further: what the owner chose and what the advisor said. Record in the bot bench paragraph.

Changes nothing (a reading); test level 3. Done = how far the bot gets on the owner's seeds against the owner, and the first differing choices where the owner went further.

## What's left of gap 26: the order search's cost on big boards, the moments it doesn't score

Where: any (the history and the timing set; no game needed)

_In play: how long a shop takes when many of your jokers care about their place._

Worth: the search was 258 of 528 thread-seconds in LK1JWUX3 a7-r16's shop (six jokers whose place matters on 570 of its boards), one of that run's 9 such shops among the owner's 2,534; the timing set moved 0-1%. The rest is small (docs/design.md gap 26, "Measured 2026-12-05").

`order_search` (advise.rs) scores each of 64 deals at the round's first hand and its last, at the rolls' floor and, where asked, the ceiling (`FloorAsked`).
- (a) The cost with six such jokers (720 orders × 64 deals × 2-4 scorings): the last hand scored only where a joker reads what it changes (found by what the engine reads, not a list), fewer deals for boards projected to Ante 8, or orders cut by what a pair of jokers can't change. A cache key blind to the listing saves only 25 of 810.
- (b) The first and last hands' equal weight moved 1 board in 829 (P6TPNC3T a8-r21, 6.4% below): reopen if the hands before the last grow or wear more boards (Ride the Bus, Ice Cream).
- (c) A ×1 Hit the Road reads as order-free (`order_free`'s `no_score`) though it grows in the round, so it can stay left of a +Mult.
- (d) Plays chosen in each order tried: not measured.
- (e) A board an edition lands on after it's arranged keeps its order, so a Polychrome keeps its slot: Wheel of Fortune's on your board, Hone's or Glow Up's on the last stand-in (`fill_slots`). Build every board a card changes through `Ctx::placed`/`arranged`, as Hex's `sim_board` does.
- (f) `FloorAsked` and the engine's `Asked` are two "did the pass roll" wrappers: one, with the averaged pick as a mode.
- (g) The search's objective against the simulated rounds was measured only on the owner's own rows (2 of 144 shops differ past a tie): measure on projected boards or shuffled listings.
Ceremonial Dagger's boards wait on gap 8's card.

(a) first: `tools/timing.py --states` on LK1JWUX3's a5-a8 shops, the search's share of each, then a cut that leaves every value bit for bit, or one judged by the history and shop checks. (b)-(d) only if the history shows more boards.

Done = (a) cut or recorded as not worth it; (e) fixed through the one placement step or recorded; the rest recorded or done.

## Two of one joker on offer: "as if bought" and the owner's choices tell them apart

Worth: 0 of the owner's 2,025 saved shops hold two offers sharing a joker's key (Showman's copies, a shop's joker beside an open pack's). Moves no pick: the advice reads each offer by its place.

Two readers outside the analysis find a joker option by label or key: `plan::apply` (the page's "as if bought" checkbox), so ticking the second copy plans the first one's card, and `overrides::is_choice`, so an owner's buy is graded at the first copy's row. Plan by the option's offer (`ShopOption::offer`), the page sending an id; grade a buy by the card the saves show bought. A test with two Eggs on offer, one a rental, for each. Level 1.

Done = ticking or buying either copy acts on that copy.

## Fix-forward after 1ae0ad1: test Glass Joker after the break and clarify the Glass comparisons (gaps 18 and 8)

Where: any (scratch probe and docs, no production advice change)

_In play: if a Glass card breaks, Glass Joker grows for the next hand. How much does that help win the round?_

Worth: a fourth round on the Dagger and Glass probes, the first three changing no advice. A Glass card's break costs a median 0.4% of the run's worth a hand on 20 of the owner's sure hands; Glass Joker's growth after one: not measured. It corrects what the docs claim: do it before building on those numbers.

Files: `patches/gap8-gap18-probes-2026-12-22b`. Amend H86, H85, docs/design.md and the gap 18 and 8 cards in place.
1. In gj2 on 41EW553P a5-r12 the ×1 pick plays the Glass A♦ (3.25% round win chance), the preset ×1.75 pick the Glass 10♦ (29.88%); both presets apply before the selected play. Withdraw the seven-point estimate for breaking the A♦; keep these as sensitivity readings. Build a legal synthetic owned row with a second hand to play; score the same first hand at ×1 in both branches, the Glass kept on survival, removed and the joker at ×1.75 on destruction; then the next hand on both with matched draws.
2. Report the two settled pairwise crossings among 15 sampled rounds; both moves end the round in those two only (F67C37FV plays on), and the probe compares the pick with one alternative without rerunning the race. For 7JR7ZTZ6 with The World tell the visible 8♣ alone (candidate 119, −2.21%) from the alternative with a face-down card (135, −2.49%): unsettled.
3. Gap 8's "Not measured" for Glass Joker: preset multipliers were tested on offers and synthetic rows; growth after a break wasn't.
4. The probe clones the first joker without resetting its sale value, which on F67C37FV copies Cloud 9's $6 into a row with Swashbuckler: start the added joker from its own data and recheck claims on that board. BLZMQ7NJ has one hand left and can't test a next hand.
5. Check the five small differences with the production comparison and ordering rules before claiming ties or first picks. On 41EW553P a4-r10 (1791559629946) the discard against the adjusted Two Pair gives positive `better_by` on 512 paired samples despite a difference below 1%; discarding the K♠ leaves both Glass aces in hand: unsettled.
6. Retire the "2 past" and face-down counts in the earlier gap 18 paragraph. In H85 make "had none yet" explicit: N2ELPHBR a1-r3 and a2-r5 had zero Dagger Mult.

Done = the two-branch check and the claims check pass and the docs agree.

## What's left of gap 18: the look-ahead's gate

_In play: whether the simulated player spends a spare hand on something that only pays later (a Loyalty Card's count, a Seltzer)._

Before using this card's Dagger, Glass or Glass Joker numbers: "Fix-forward after 1ae0ad1" corrects some of them.

Worth: not measured as picks moved. The owner's saved games hold 102 hands with Loyalty Card or Seltzer; the last gate change moved none of their picks. A wrong opening adds one 8-future test (mostly time), a wrong shut loses the look-ahead's line.

*The gate* (sim.rs `growth_play`, `playing_on_adds`, `spare_instead`; docs/design.md gap 18):
- (a) It looks one hand deep, so at Loyalty Card's counter 0 it stays shut where two hands more land the ×4.
- (b) The win after the play is the winning play's cards again, and any drop in a joker's numbers on it is taken as a reset playing on spares, so a fade every hand takes (Ice Cream) counts as spared. Finding that win by `finish_play` on the board it leaves answers it.
- (c) Plays are ranked by `play_growth` from the board as it is and only the top one is gated: rank by `playing_on_adds`.
- (d) The win after the play has no draw before it, so The Hook's discard is missed, and The Eye or The Mouth can refuse it where another winning hand would do.
- Cost: `ride_the_bus_queens_dig`'s quick pass is +25% since the sparing play is weighed behind the target too; a cheaper simulated round would pay it back, fewer futures lost the gain. A play that gives up pace for growth still isn't weighed.

*What a play leaves that isn't counted:*
- (e) Yorick's count by Ante 8 is linear over its turn, credited in the run's last turn though no step lands there (gap 13; 12 saved states, 1 run).
- (f) What a play destroys or changes in the deck: a scored Glass card breaks 1 time in 4, Vampire strips enhancements. On 20 sure hands a break costs a median 0.4% By Ante 8 (at most 2.1%); counted, a move scoring none leads past the 1% tie margin in 2 of 15 rounds. Glass Joker on offer moves no first pick at ×1.4; one owned, one break in lifts the blinds after the round (The Mark 1% → 46% on LVZ4W3KB), which Best play doesn't count (docs/design-history.md H86). The step: a roll in the hand's pass (`Rolls::chance`), the cards destroyed carried in `Outcome` to `Board::after_hand` (Glass Joker and Caino read them), agreeing with `glass_presence`; the parity tier's `GLASS` group then goes.
- (g) Obelisk's hands played aren't carried to Ante 8 or counted for a play; which hand leads is a threshold, so it needs the runs' own leads apart (their mean was tried, not kept). 63 of the owner's states (2 runs).
- (h) A Supernova the shop could still offer is read on today's count, and says so.
- (i) Best play's quick pass counts no shop ahead, so a joker's change can read far too much in this ante's blinds ahead: a play for Supernova +157% of the run there, +9% on the full pass; Ride the Bus's +1 Mult 25% against 10% (GA74B7U3 a5-r12); Obelisk on FHEJG3QR a3-r5 (H114). How often: not measured.
- (j) Growth bought with win chance: GA74B7U3 a6-r16 (Ride the Bus, 4.5 to 4.9 points) and Q84UC3NR a3-r7 (3.9, quick pass), of 40 hands at risk (H107). Whether it pays back: play both moves on through the next ante's boss.

Test level 1: snapshot, the history check on the jokers it reaches (`BAV_HOLDS` by key, `BAV_SAMPLE=0`), the shop check on shops holding a counted joker.

## Gap 13's horizon at the win ante's boss: a win that ends the run worth only the win

_In play: at Ante 8's boss, which joker a Verdant Leaf sale should cost, and whether a hand is saved for money you'll never use._

Worth: 53 of the owner's 2,347 in-blind states (Amber Acorn 17, Cerulean Bell 16, Verdant Leaf 17, Crimson Heart 3); how far a pick moves: not measured.

What's wrong: winning there wins the run, but the round's goals (`LongRun::round_goals`: a dollar, a planet, a card drawn, the jokers' long parts) still value what a win leaves. At Verdant Leaf a grower is charged its long-run worth when sold, another joker nothing. The sale's money is left out by a special case (`sim::leaf_sale`, `play.rs` `leaf_sales`), gap 15's bend of rule 1; a held tarot's deck counts nothing there by `run_ends_here`.

1. On the 53 states: how often Best play's pick moves when the goals' long-run parts count nothing.
2. `round_goals` told whether winning this round ends the run, and there every long-run part none; the special cases go. Any boss past it in endless counts as today.
3. The history check on `BAV_HOLDS=boss`, `BAV_ONLY=-a8-`, `BAV_SAMPLE=0`; gaps 13 and 15 updated.

Done = a win at the win ante's boss is worth the win alone, and gap 15's bend of rule 1 is gone.

## Verdant Leaf: the simulated player's own sale raced, not picked by points

_In play: the odds shown at Verdant Leaf._

Worth: 17 of the owner's 2,347 in-blind states, 2 with the Leaf still to lift; on 40 Ante 6-9 boards the player's sale by points was 0.012 below the best on average, 3 boards more than 0.05 below. Best play races its own first step, so this is the player's later sale and the blind's row.

Racing each sale inside every simulated round (`sim::leaf_choice`) costs about 6 × 32 rounds a decision where the pace costs 9 × 6 paces: not affordable as it stands. Measure how often a round meets the sale with every joker kept, find a shape that fits (once per start, cached), then prove it by step 4 and the player bench.

Done = the sale chosen by the round's measure, or the cost recorded in gap 15.

## What's left of gap 15: The Pillar's cost read per card, and the simulated player steered by it

_In play: which cards to keep off the table before The Pillar, which debuffs the ones you played._

Worth: 103 of the owner's 2,347 in-blind states are a Small or Big Blind before The Pillar (15 of 52 runs). Of 175 picks there 38 moved when the cards were first weighed: 4 better, 2 worse, 32 tie or unclear leaning worse together (about −12 points against the better's +105). This card is those small moves and what the fit can't read yet. Fixture `pillar_last_hand_keeps_steel_and_stones` holds on its own seed only, `ride_the_bus_queens_dig` too.

1. **Valuation** (`Ahead::played`, `ridge`, `RoundGoals::played_shift`; gap 15 "Left"): test each card kind's fitted cost (gᵀw, its standard error from the fit's full covariance) instead of each group's weight; the groups' noise resampled with the sets' correlation kept; a card made or changed in the round priced by its groups; the groups from the engine's `hand::is_suit` / `card_id`; the sets in batches that stop once nothing shows.
2. **Simulated player** (rule 3): one `RoundGoals` value for what a played hand changes (the jokers' growth and `played_shift`), used wherever a play is valued (`play_growth`, the finish, `with_fillers` against the draw they cycle in), and `growth_play` / `spare_instead` open where the goals count anything a play changes. A case for the fillers: P4NKP4S7's Ante 3 shop, where they moved Blue Joker below an Arcana Pack and, on a second save, below leaving; the judge calls both worse (0.053 ± 0.019, 0.042 ± 0.018). Blue Joker reads the cards left in the deck, which free fillers cycle (unverified).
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

Worth: small so far: the last change here moved fates on 16 of 144 owner shops, 0 top picks and 3 second or third options. How far these move picks: not measured. (`LongRun::build` in value.rs, `compare.rs`.)

1. `compare::clearly_better_ratio` tests the paired ln-ratios past 2 SE, while the value is the arithmetic mean: a let-go whose mean gain is noise passes whenever the log test does, one whose gain sits in a few high rounds fails. A paired ratio of means (R = mean(a)/mean(b), SE from d_i = a_i − R·b_i) was proposed. Count on the 144 judge shops how often they disagree and which the judge backs; keep the one that judges the arithmetic gain.
2. The greedy pass never re-tests a committed fate: a rental sold in pass 1 because the walk couldn't pay a find stays sold after pass 2 frees the rent. Re-test until nothing changes.
3. Up to 5 candidates × 3 ways each get one 48-round test and the largest gain is taken, so a neutral let-go passes more often than 2.3%: race close calls (`compare::race`, Kept as the status quo), cost in the timing.
4. `joker_worth`'s clamp zeroes a positive `gone` but keeps an equally noisy negative one; its test uses an eternal 8 Ball that `round_worths` never reads.
5. When only `Sold` is clearly better than keeping but `Replaced` has the higher mean, the pass commits `Sold`.

Done = one noise test that judges the value's own gain, and the fates re-tested, or gap 33 records why not (with a `Shop-check:` line).

## The money's walk tries its bar and its reroll caps together

Worth: on P4NKP4S7 a3-r7 about 10% of the reroll's walk value; every option is held alike, so the ranking moves less. How often over the 144 judge shops: not counted. Cost: +2 policies a walk call, or more.

`money_walks` chooses the bar a find must clear with no rerolls ahead, then the caps under that bar, so a bar that only pays with rerolls is never tried with them. Count on the 144 shops how often a bar tried again at the chosen caps beats the chosen one (a scratch trace); if it moves picks, retry the bars once at the chosen caps, prove by step 4 with the shop judge, and time it. (Tried once inside gap 17: its letter (k).)

Done = the bar and caps are chosen so such a bar is tried, or the gap says why the budget stays.

## A pack opened at blind select walks a shop that isn't there

Worth: not measured: how many of the owner's saved pack screens were opened from a tag, and how far a pick moves. Every option shares it.

`shops_ahead` (advise.rs) counts any open pack as being in a shop (`run.screen.in_pack()`), so a skip tag's pack gives its options' money walks a shop you're in, with rerolls. Count those screens, compare a few picks with that shop dropped; if they move, tell the two apart by the save's state before the pack (save.rs; game.lua's G.STATE) and prove by step 4.

Done = a pack opened at blind select walks no shop you're in, or the gap records that it moves nothing.

## What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_In play: a few shops and huge hands take longer than the page's 30 s to answer at all._

Worth: on the live page (older code) 10 of 211 shops reached the end of the screen past 30 s (at most 78 s), and this step of a blind's quick pass ran over 10 s in 6 of 1,691. Huge hands on the cloud VM at 90 s (H118): fish-26 answers at 90 to 116 s, house-32 at 100 to 119 s.

What can't stop: before a shop's first ranking, the pool's screen (`evaluate_candidate` on `opts.screen_sims` rounds for ~150 jokers) and refine (the top `rescue_top` in full); in a blind's quick pass, the held consumables' values (`tarot_values`: Best play's "use X first" reads its targets) and, in a huge hand, what each joker adds ("contributions"), both before Best play's first batch.

1. Let the screen stop as a race does (every pool joker on the same first rounds, more while there's time, what's kept labelled), or hold a shop answer that doesn't read it; give a held tarot's value the rounds it has at the deadline; in a huge hand keep time for Best play's first batch.
2. The snapshot unchanged with no deadline; the slowest shops, 2BTAA2XK's Ante 7 hand, B43IFPN9's 20-card Ante 5 state, fish-26 and house-32 at `BAV_DEADLINE=30` (90 on the cloud VM), judged. (`progress::Progress`, `compare::race_with`, `FirstSink`, `hold_fallback`; D22, gap 20.)

Done = a shop and a blind's quick pass answer by the deadline plus a few seconds.

## The live page's best so far, updated while it runs: one answer that grows, not fixed tiers

Where: local (the live page)

After: What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_The owner (2026-11-24): "3 timing tiers, 10s, 30s and long [...] or perhaps it could just give an answer in each tier but keep going as long as the user hasnt done anything yet in the game?"_

Worth: on the page's timings (older code) 293 of 1,691 quick passes in a blind took over 10 s and 50 over 30 s; 174 of 550 full passes over 30 s. How often the best so far at 10 s is already the final pick: not measured. A quick pick the full pass overturns looked "a bit gappish" to the owner (BAVANG15, Ante 8).

The page keeps going until your next move, but between answers shows nothing new, though Best play's race has a leader after every batch (`race_with`) and a shop its first ranking (`FirstSink`). Show the leader so far after each batch, and a shop's ranking as it fills in, marked as still checking until the race ends or your next move; no tier setting unless the check below shows early answers often wrong. Changes the page and the sinks, not the picks (ui.rs, ui.html).

Prove: the snapshot unchanged; the page drawn on a slow saved hand, with a reader's check of its labels; the history check at `BAV_DEADLINE=10` against none, judged.

Done = the page shows the best so far within seconds and refines it until you act.

## Timings on a loaded PC read against a speed measured beside them

_The owner: "i often have the pc on some load [...] so i wonder if things can be timed and just consider its load"._

Worth: not measured. Old-against-new ratios hold on a loaded PC (`tools/timing.py` runs both on each state in turn); absolute times read across days don't (the budget in tools/timing-states.txt, a deadline's effect).

Log a `balatro-advisor bench` time beside each timing run (start and end) and print each group's total also scaled to the machine's quiet reference, recorded once in timing-states.txt. Run the set once quiet and once loaded: keep the scaling if they agree within a few %, else close the card with the numbers.

Done = a timing taken on a busy day says what it would be on a quiet one, or why it can't.

## A shop's first ranking at a deadline against its full ranking, judged

Worth: not measured. It decides whether botrun's `--deadline` is fit for level-3 runs or only for getting past slow states. One bot run at 10 s: 19 of its 24 answers at the limit were shops on their first ranking, lost at Ante 4 with one joker.

With a deadline a shop answers with its first ranking (`FirstSink`, `TimeUp`), which leaves out packs, rerolls and tarots and doesn't weigh leaving against them. On the bot's saved shops whose full pass takes over 10 and 30 s: how often the first ranking's top differs from the full one's, each difference judged by the shop judge. Record in gap 20 and botrun's docstring; if it's often worse, give `--deadline` a shop floor (the full pass up to a cap) and say so.

Done = the bot's shops at a deadline are measured against waiting.

## The bot rerolls the boss where the advice says

After: Boss rerolls valued and advised (Director's Cut, Retcon): this ante's boss and the next ante's, through the money's walk, and when to use one at the blind select

_In play: nothing on the page; the bot uses the Director's Cut it bought._

Worth: how often the bot buys or holds a reroll voucher, and how far a reroll moves its runs: not counted.

`tools/botrun.py` has no `reroll_boss`, so no bot run can show what a reroll is worth. First let the reroll back in for the bot: at a blind you can't skip, `analyze --bot` answers before it's worked out (`Options::bot`, H115). Then reroll where `blinds[].reroll.verdict` is "reroll" ("later" means wait for the boss's own blind select); log it, `not_followed` where it can't. The game's `G.FUNCS.reroll_boss`; balatro-agent's mod for how the bot calls a button (copy with attribution). Level 2: a bot run on Q815VJET (Violet Vessel at Ante 8).

Done = the bot rerolls the boss when the advice says to.

## What's left of gap 13 (b): money past the run's end in shops and skips, and the owner's "win conditions"

Where: any (the owner's and the bot's saved shops and blind selects)

_In play: near the end of the run, money kept or spent as if there were an Ante 9._

Worth: not measured. (a) is every shop and skip near the end; (b) has one example, BAVANG15's Double Tag on an Orbital Full House.

(a) By Ante 8 counts money, rerolls and packs as if the run went on past Ante 8's boss: skips read low and spending high for a board that already beats the bosses ahead. In the last shop it also helps hold a better chance down to a tie with leaving (BAVANG02 a8-r17-100, $71: leaving first at 0.890, a Bull on offer 0.975; on 54 other last shops ordering those ties by the chance moved nothing by over 0.3 points, H116). Fixture `skip_or_play_double_tags_kept_economy_plays` reads close by another fault since H122; this still lifts its skip. Best play's half: "Gap 13's horizon at the win ante's boss".
(b) The owner, 2026-12-05: "every game has like 'win conditions' [...] or if not win conditions, strong jumps in ante 8 boss chances". Turning By Ante 8 into the chance against Ante 8's boss moves few picks at Antes 5-6 (H100); whether the projection sees such a jump (a combination that multiplies) wasn't looked at.

1. (a): on saved shops and blind selects at Antes 7-8, how often the top pick or verdict moves when money left after Ante 8's boss counts nothing (H100's scripts read a rank again without a new analysis).
2. (b): on BAVANG15's Orbital and Double Tag states, what By Ante 8 reads for the jump against what the later board scored.
3. Build only what moves picks; step 4.

Done = (a) and (b) measured, and built or closed with the numbers.

## What's left of gap 13 (a): boss rerolls past the first, in a blind, and the Boss Tag

_In play: when to pay $10 to change the boss._

Worth: the owner held Director's Cut in 3 of 52 runs (Antes 6-8), Retcon in none, so (a) is worth nothing on their history; the rest not measured, nor how often a Boss Tag is on offer (e).

(a) Retcon's rerolls past the first. (b) This ante's reroll and the next ante's paid from one walk's money (each pays its own $10). (c) In a blind, the boss's chance ahead (`value::Ahead`) read without a reroll you hold. (d) The bosses' fits a reroll is read on are out of the ranking's error (gap 7), and at the win ante the $10's long-run worth still counts. (e) The Boss Tag's skip is "not valued" though it's a free reroll of this ante's boss (tag.lua `tag_boss`): skip-or-play could read it on `Scores::with_reroll`. (f) A reroll draws one more boss (`bosses_used`), narrowing the next ante's pool, and a pool of one least-drawn boss rerolls into the next tier. (g) A find that beats the boss itself (Chicot, Luchador) read as score with the reroll counted on top. (h) Credit Card's debt: the game allows the $10 against `dollars - bankrupt_at`, the advice only at $10 held.

Changes valuation (skip-or-play, `Ahead`). The full list: docs/design.md gap 13 (a), "Still left of (a)".

## The Hermit held for a richer shop: hold against use-now proven, and what the owner's play says

_In play: "The Hermit · hold it" in a poor shop, used later when it pays more._

Worth: a money card is on offer in 21 of the owner's 2,026 shop states (The Hermit 12, Temperance 9) and held in 8. How often the bot meets one low: not counted.

It's built (docs/design.md gap 16, the money cards; `hold_plan`, `HeldMoney`, `money_card_pays`; fixtures shop_hermit_*). Not proven:
- (b) A held card's later pay is counted as money now, its wait uncharged but for the interest: what money now would buy in the shops before it isn't taken off, so holding reads high. On the bot's $3 shop (Q84UC3NR a2-r3-010) buying The Hermit with the last $3 to hold ranks first (0.367 against 0.341 for leaving). On the owner's two (Q84UC3NR 1792084199882, 1792084216332) holding leads 0.774 to 0.752 and 0.867 to 0.851.
- (c) The owner used 11 of 11 money cards in the shop they got them; two Hermits were below the $20 cap, copies The Fool had made. Their word is to hold ("buy a hermit but use it later when you have more money (if low)", an idea from after that play), so the advice holds. Using one now also leaves it for The Fool to copy (`G.GAME.last_tarot_planet`): not modelled.
- (d) No bot run has yet shown a Hermit bought low and used rich; one showed Temperance held for +$7 against +$4.

1. On 8I93CDBG's Hermit shops and the three states above: hold against use-now on today's code, and (b)'s lean counted on the walk.
2. Value The Fool's copy of the last tarot used, where a Fool is likely ahead.
3. A ~20-minute bot run on Q84UC3NR (a shop Hermit at low money).

Done = a Hermit is bought low and used rich where that pays more, shown on the owner's states and in a bot run; where using it now reads higher, recorded in gap 16.

## Money jokers played with the money you'd hold at each blind (Bootstraps, Bull)

_In play: buying Bootstraps with your last dollars reads its Mult from the dollars you've just spent._

Worth: such a joker is on offer in 1 of gap 7's 55 shops, where it decides the bot's first take, and held in 2 (A7LD1T91 Ante 7, BAVANG15-4 Ante 5). Over the owner's history: not counted.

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

Worth: on 140 of the owner's saved shops and packs the first ranking's top was the finished top in 60 of 113; where it wasn't, the finished top was the reroll or a Buffoon Pack in 27, an Arcana Pack in 13. The shown top's finished value was below half the finished top's in 4 of the 53. How much sooner a second ranking would come: not measured.

The first ranking (`advise::FirstSink`) holds only options that read nothing worked out after the offers' By Ante 8 values; the reroll and Buffoon Packs read every pool joker's (`long_draw`), an Arcana Pack every tarot's.

1. On `tests/first_ranking.rs`' 140 states (`BAV_FIRST_LIST`): the ms from the first ranking to the end of "by ante 8" and to the full ranking. If a second would come within about a second of the full one at the median, say so and stop.
2. Otherwise the same sink called again after the pool's By Ante 8 values, adding the reroll and the Buffoon Packs with their finished numbers; the first ranking's test on both.

Changes the page's shop display, not the advice (docs/design.md's first-ranking paragraph, H43). Level 1, with and without `BAV_SNAPSHOT_FIRST`.

Done = how often a ranking whose top is the finished top is on screen before the next save, against the first ranking alone, and the full pass says what it said.

## The first ranking's later values unavailable, not empty

Worth: no pick moves today (none of 140 saved states and 40 fixtures holds such an option). It guards the next change to a voucher's or a first-ranking option's value, and saves valuing those options twice (a median 1.7% of a shop pass).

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

What's wrong (docs/design.md gap 25 (g)): in Best play's list a face-up play that keeps a face-down card held shows one stand-in's score and `sure` (`play.rs` `to_opt`), though the card held moves them, and `sure` orders the moves tied with the leader (`wins_now`). Under a consumable used first on a face-down card, the play's name, dig and order are of the hand before the change. A copy kept in hand is face up but still a stand-in, read by the arrange row (`arranged`), a move's given order (`sim::all_plays` → `arrange`) and a face-up play's score. The joker order reads the masked pass's `sure`, where Raised Fist takes the lowest face-up card held, not a lower face-down one. A blind play's score assumes an arrangement the listing doesn't show.

1. Whenever the start holds a card `drawn` marks, take a play's name, dig, score and `sure` from the draws, made once per start (`OverDraws::of` on `sim::hidden_hands`); a copy kept in hand over the draws too. Show a blind play's arrangement with the face-down card at its place; where the draws score different cards, the order most take, or every draw scored in the order shown.
2. Tests: Baron with a face-down card that may be a King; Strength on a face-down and a face-up card. The history check on the 70 states with a seed placebo; the time on a big face-down hand.

Done = no score, `sure`, name, order or arrange row Best play lists reads one draw of a face-down card held or of a copy of one.

## Face-down cards: what you know of one places it, the tarot race ties by place, Cryptid's copies show it (gap 25 (h)'s rest)

_In play: under The Mark a face-down card is a face card, and the page doesn't use that when it orders your hand._

Worth: not measured; each leans the safe way or decides a tie. On `mark_facedown_spade_kept` Blueprint fell from the rescue list's top (100% → 92%); no pick moved on the owner's copy boards.

1. The engine arranges a play as if a face-down card did nothing (`Ops::best_order`, `Pass::mask_down`), for the cards' order and a copy joker's alike (`score_seen`, `seen_hand`). Place it by what you know: first the cheap step, under The Mark it's a face card (`Pass::face`, beside Pareidolia's); else one order chosen over the draws. The cards' order still reads the real hand such a card makes (`score_arranged_core_order`: its base pass, its gate and each proposal in `kept_order`): use `seen_hand` on all three, as `seen_core_order` does.
2. The tarot target race keeps one of two equal sets of face-down targets by the first draw's keys (`TARGET_DRAWS`): break the tie by place.
3. After Cryptid the face-up copies show what the face-down card is, but the analysis still draws it as unknown (`face_down_drawn`, `sim::Hidden`).

Level 1: tests where only the face-down card's real self differs; the history check on the face-down states.

Done = what you know of a face-down card is used, and nothing you don't know decides.

## Face-down cards a dig draws: the dig odds by what the sorts show of them (gap 25)

_In play: the odds shown under The Mark, The Fish and The Wheel._

Worth: not measured: how much of the boss boards' gap to the oracle (+6.4 points on average) the dig odds are.

The simulated player's dig odds (`sim::chase`, `aim_odds`, `flush_odds`, `draw_odds`) count every card a dig draws as seen, face down or not. Counting only those dealt face up lost 8.4 to 8.7 points of round wins under The Mark and 5.2 and 20.4 under The Fish, likely because a face-down card shows where it falls in both sorts (`sim::Hidden`; not measured). `playing_on` doesn't see The Fish's face-down draw after a play either. And in the face-down choice's estimates (`policy_estimates`) a dig another draw made is credited each plan's full dig however few cards it throws, and a fallback discard's draw isn't valued.

1. Measure what the dig odds cost: on the boss boards the oracle's choices where the policy chased or didn't against a dig's face-down cards (or the policy with exact odds, as a ceiling), and the same for `playing_on` under The Fish.
2. Only if that's worth taking: count a dug fit by the chance the sorts pin it, at about today's cost; count a dig's own draws on its first dig where it's cheap.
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

The binary carries the hash it was built from (`BAV_SOURCE`, `crates/core/build.rs`, `tests/common/source_hash.rs`) and its checkout's path. When that checkout exists and its inputs hash otherwise, one line on stderr says so and how to fix it; `--version` prints the hash. `tools/botrun.py` logs the binary's hash with each run, and `tools/status.py` marks a series run on an older one. Say what it costs at a command's start, and keep it off the live page's analysis. Tools only: `cargo test`, one run of each command.

Done = a stale installed binary can't be used without a line saying so, and a bot series names its build.

## `whatif` builds the round in progress as the analysis does (one constructor)

Worth: not measured: `whatif`'s "now" against the page's "This blind" on one save, and hands of 17 or more cards.

`whatif`'s round in progress takes the hand as it sits and the draw pile unsorted, where the analysis takes `model::fixed_order` and the pile by `Card::order_key`, so one save can give two answers by noise, and in a hand of 33 or more the simulated player's first-32-cards cut (`sim::MASK_MAX`) sees other cards. Best play's fallback passes the unsorted pile too (`play.rs`, `face_down_drawn`). One constructor for `advise.rs`, `whatif.rs`, `play.rs` and `tests/player.rs`; it must do `.dealt()`, as a builder that forgets fills the hand again with no test to catch it. The snapshot unchanged; `whatif` the same however the save lists the pile.

Done = whatif and the analysis build the same round from one save.

## A tarot whose target wins this blind is used: the target race weighs the blind it's used in (gap 2)

_In play: one hand left, nothing wins, but The Star on the K♣ would make a winning Flush, and the page doesn't say so._

Worth: small: in the owner's 52 runs about 2 points of one blind's chance (EH6FFRAK, Ante 7's Big Blind, 2.8% → 4.8% with Justice). Of 23 blinds holding a consumable it reaches, the quick pass wins 17 at 100% without it. The bot's blinds held none when this was counted.

What's wrong: the target race picks by the Ante 8 projection, and no target is kept when it's as good as the best (D8), so a set whose value is the blind it wins loses to not using it, and Best play isn't given it. Two cases: K♣ A♦ Q♦ 9♦ 7♦ 5♥ 4♠ 3♠ with Joker, 640 to score, one hand left (The Star on K♣: a Flush of 656); and A♦ Q♥ 10♥ 10♣ 8♥ 7♦ 6♦ 4♠, 300 to score, where the tarot's own value names the winning cards and Best play discards without it (69.5%). Not read why: `TarotValue::p_win` is far from Best play's in 4 of those 23 states (Death 0% at FIPKWV7K Ante 6, where Best play wins without it; Justice 13% at BLZMQ7NJ Ante 6, where Best play wins using it).

1. The first case as a test (built like `a_card_the_star_turns_from_a_club_is_freed_under_the_club`). An unproven fix: each round's projection weighed by whether the blind in progress is won on it with the set used (`patches/gap2-target-race-weighs-the-blind-2026-11-21.patch`); its cost in time isn't measured.
2. Let a target set's value in a blind count the blind it's used in, and give Best play the race's best sets as separate uses, now that it counts the deck a use leaves (`play.rs` `USE_SCREEN_MAX`).
3. Step 4: the case, the snapshot, the history check.

Done = in a blind, a held tarot whose target wins it is offered as a move and valued by the blind it wins.

## A price's interest read along the money's path (`LongRun::once`)

_In play: how much a $10 buy at $22 costs you by Ante 8 in planets and interest._

Worth: every option's price and every sale goes through it. How often it moves a pick: not measured; one way of mending it moved the first pick on 2 of 16 owner shops drawn at random and put a Celestial or Standard Pack under leaving on 4, not judged.

What's wrong (docs/design-history.md H90, H84): a $10 price costs ×0.68 of W3VJ9L1D's score by Ante 8 with $22 held, ×0.82 with $35, ×0.98 with $60: paying $10 of $22 leaves 10,738, holding $12 reads 15,814. The interest lost is mostly the game's arithmetic; but the levels the price is taken from (`top_level`) leave out the money the same walk saves past the line, and past the line money held counts every ante where a price counts once. `LongRun::once` itself is gone; the code is `split_once`, `walk`, `left_base`, `Walk::spare`, `fill_split_with`, `levels_per_ante`.

1. On the owner's saved shops: how often a price's cost by Ante 8 and what holding that much less would cost differ by more than the 3% margin, and what that moves in the rank (`patches/h90-price-walk-2026-12-23.patch` prints it). Also from before: how often a price's interest differs by over $1 between the two builds (`overrides --only shop`).
2. The levels with nothing bought and the levels a price takes from one walk, without making a planet worth less than now (an earlier try halved it). Read gap 17 "Left", gap 40 and the register rows on one-off money, the walk's leftover and planet levels first.
3. docs/workflow.md step 4.

Done = on W3VJ9L1D/1792253777735-a3-r6, 1RVL49LQ/1791731156584-a2-r5 and both BLZMQ7NJ a3-r7 saves, at $4 to $60 held: the score by Ante 8 never falls as the money held rises; a $10 price leaves the score holding $10 less reads; no jump at the line or at level 1 that the walk itself doesn't make; a planet on the main hand worth what it was on the snapshot's boards; the shop check judges the moved picks. Or the numbers recorded showing why not.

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

Worth: 300 of the owner's 2,025 saved shops hold money past the cap (the interest line + $30). On 20 of them the second long run was counted on 11 and moved no first option. How far (a)-(j) move a pick: not measured. That tie played both ways: H116.

There the long run is built a second time and counts what a board's money past the cap buys every ante (`LongRun::past_cap`, `Spending::factor_with`), for the jokers on offer, your jokers' sales, round-changing vouchers and the keep-or-let-go.
- *Still read on the first long run,* so a money joker's income past the cap counts nothing and a rental's rent costs nothing: (a) the pool and what draws from it (the dig list, the reroll, Buffoon Packs, Judgement, Wraith, the tarot packs, The Fool, The Emperor) and what `Spending` is valued from; (b) the rescue list; (c) the joker a buy replaces.
- *Counted differently:* (d) a sellable option's floor (`floor_for`) counts its rent and money as one-off; (e) a deck change's money (`deck_round`) isn't counted past the cap; (f) the rerolls' walk starts from the money past the cap alone and pays every round's whole cash-out on top, so a dollar there is worth less than on a walk paid only that dollar; (g) the keep-or-let-go weighs each joker on a board holding the others; (h) where the second long run keeps other jokers, (a)'s draws are measured against the first's board; (i) one-off money past the cap buys packs from the money held alone, and an economy voucher's money counts as money held; (j) Best play in a blind reads a long run without it, so its goals can let go a joker the shop keeps; (n) a tarot that pays and changes the deck (Immolate) gets no factor for its money past the cap, as The Hermit does (`t.deck.is_none()`; read in a blind and by The Fool's tip).
- *Cost:* (k) the second long run measures the first's money boards again; (l) where it's counted, the quick first ranking isn't made (2 of 10 pilot shops at or below the cap lost it).
- *Green Deck* (no saved run): (m) the interest line is still the cap (`LongRun::line`), so money that earns nothing is held back; (m2) the page's "+ interest", the "interest cap" notes and Best play's money without the discards left; (o) discards the win doesn't need don't net the $1 each left pays there.

1. On the rich shops: which moves a pick or a By Ante 8 past its noise, or costs time. Check "What's left of gap 17" for overlap.
2. Fix what moves something: everything the shop values reads one long run once `Spending` is known (built once from a first `Spending`, valued again on it, not to a fixed point), inside tools/timing.py's limit.
3. Step 4 (`shop_mail_in_sold_rich`, `shop_money_tree_rich`; the history check for (i) and (j)).

Done = the pool, the race, the floor and one-off money read money past the cap as the shop's options do, or the numbers recorded in gap 36 (a) where it doesn't pay.

## The long value's monotonicity in a hand's levels: Planet Merchant's long value fell with more main-hand levels

Worth: on the 2 fixtures offering Planet Merchant −0.07% and −0.3% of its long value, ranks unchanged; elsewhere not measured.

Given more of its extra planets on the main hand (1 in 9, not 1 in 12), Planet Merchant's By Ante 8 fell (shop_keep_unfaded_ramen 0.9717 → 0.9686, shop_negative_rental_joker_big_blind 0.9916 → 0.9909). The 48 rounds are paired but part after a changed choice, so it may be luck; if it isn't, the long value falls with a stronger hand, and every planet's value carries that. On shop_keep_unfaded_ramen read `lr.value(&Gain { planets: vec![(top, x)], .. })` for x = 0 to 2 by 0.25 and whole levels 0..4, at 48 rounds and about 500. If it does fall, find the choice that turns and name the stage.

Done = measured, and fixed or recorded.

## The bot's early boards spread over several hands, so a level doesn't pay: where its picks leave the owner's main hand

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

What's wrong: one you hold is valued as the copy it's sold for (gap 33, H95); one on offer, in a pack or in the pool reads as a joker that does nothing (`LongRun::grown_by_end`) or its resale (`held_for`). The same measure for both (`LongRun::copies_by_end`'s average; `value::CopyMade` on the money's walk), its rounds in the slot doing nothing counted. The judge first: `shop_playon.rs` doesn't charge one as it plays on (`Held::copies`). With it, where the same code does them, gap 33's "Left" (the copy under Verdant Leaf and in `whatif --sell`; the walk's copy averaged over the jokers an option leaves). Test level 1.

Done = one on offer and one held read alike, its moved picks judged.

## A Hermit in an open pack passed for a level or a card: is $20 now worth less than the advice's pick?

Where: any

_In play: with $28-30 at Ante 3 and a Hermit in the pack (+$20), the advice picks Justice or The Star._

Worth: at 412d099 the bot's packs showed a Hermit 6 times before Ante 4 and it took 2, giving up $52 ($2.6 a run; it enters Ante 4 about $12 short of the owner, H101). On the owner's 7 the advice takes 6 (the owner all 7). Whether the picks are wrong isn't judged.

First why The Hermit doesn't even beat skipping on BAVANG07 a3-r6 at $30, though its next-ante strength is above Justice's (1.05 against 1.02). Then judge the four picks (`BAV_PLAYON` in shop_playon.rs plays an open pack: `tarot:<key>:0`, `skip`) and fix if they're wrong. That judge stops at the next ante's boss; one it can't settle waits on gap 17. The states, in balatro-advisor-data: `bot-colab-split-412d099-a3/shops/BAVANG07/a3-r6-026-pack.jkr`, `bot/shops/BAVANG19-6/a3-r6-030-pack.jkr`, `bot-colab-split-412d099-b2/shops/BAVANG13/a2-r2-007-pack.jkr`, `bot/shops/BAVANG09-6/a3-r7-022-pack.jkr`.

Done = the four picks shown right, or the Hermit's value in a pack fixed, or the unsettled ones named here.

## Spending at $10-19 or saving past $20: what the money left earns past the next ante's boss

Where: any

_In play: with $10-19 the advice spends in 59 of the owner's 70 such shops at Antes 2-3, where the owner left with all the money in 29._

Worth: 29% of the bot's shops before Ante 4 are entered with $10-19. It spends $6.7 there against the owner's $3.3 and enters the next shop with $14.7 against $21.2 (H101). How much of its $12 less by Ante 4 comes from this, and whether it costs wins: not measured.

What's wrong: maybe nothing. The shop judge found such joker buys right, but stops at the next ante's boss (gap 40). Played one ante further (H121) it can't tell a single buy from leaving, but its player gets further when it pays for no rerolls below the interest cap: +0.048 ± 0.017 through the next ante's boss, +0.028 ± 0.013 one further (17 shops, looked for afterwards); refusing buys under 5 points there too cost 0.029 ± 0.010 and gained nothing further. So the rerolls first, the buys second. Fixture `shop_gluttonous_spent_below_interest` waits here. A lead on packs: P4NKP4S7 a2-r4 ($17), a $4 Celestial Pack first where the judge has leaving well ahead (0.176 ± 0.032, H120).

1. gaps 40 and 17, H101, `reviews/money-ledger-2026-12-24/README.md` (mid.json: the owner's states, recheck.txt: the bot's shops).
2. The judge one ante further (`patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`) on fresh shops of those, on its policies: rerolls below the cap or not, each with the 5-point bar on buys or not (`judge-antes-aim-2026-12-25.patch`: "nobar", `BAV_PLAYON_ONLY`). How many of the advice's first picks there are rerolls.
3. If saving wins: which rerolls and buys it would refuse and what the advice misses there, then the fix. If the horizon can't tell: paired bot runs with a scratch switch that keeps $20 at Antes 2-3 unless the next boss is in doubt, sized first by what a pair of runs can show.

Done = the advice's spending at $10-19 shown right, or fixed; or what it would take to tell, written in gap 40.

## A blind's quick pass gives The Fool nothing when he copies a tarot you don't hold

Where: any (one saved state)

Worth: small: the full pass has it right moments later. 1 of the 6 saved hands holding him in a blind (545MMUWQ a7-r20).

The quick pass values only the tarots you hold (`tarot_values`' first filter), and The Fool reads the last tarot used from that list, so he shows ×1.00; `order_tips` too, so "Use The Chariot before The Fool" can show where the last one is worth more. Filter by `valued_singly`, which counts the tarot he copies; with The High Priestess that tarot, `planets_read` has to list every planet. Test level 1: the quick pass's Fool and tips against the full pass's on that state.

## Later: overrides, the choices the saves don't show yet

The overrides chain, five cards in this order: see every time a person goes against the advice (`balatro-advisor overrides`, built), read the choices it can't yet (this card), log them as they happen with the reason, say how much each mattered, turn them into fixes, do the same with a top player's run. The owner parked it (2026-10-25): it pays once the advice changes slowly enough that a whole run's list stays current. A disagreement is a question, not a verdict.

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

One override proves little; the signal is where the advice parts from the owner often, in one kind of decision and situation. Group them over all runs by kind (play, buy, sale, reroll, skip, joker order…) and situation (ante, money, slots full, the round in trouble…), counted, each with its reasons, its measures and the known gap it matches; a short list for the owner to pick from. For the group picked: capture its fixtures (with the go-ahead) and hand it to the workflow as a card.

Done = the owner can see where the advice is most often overridden, pick one and get fixtures from it.

## Later: a top player's run replayed as overrides, with their reasons

_The owner's idea (2026-10-25): watch a recording of a top player on a known seed, play the same seed with the live page on and make the player's choices, so the history holds the advice next to a strong player's decision at every step._

The choices don't say why, and matching a transcript to moves is a lot of manual work, so the reasons are wanted only where the advice and the player part: the tool lists those by ante, round and screen, grouped by kind, and the owner looks up just those moments, the shop's first. Limits: a slip (one reroll more) shifts the seed's shops and draws; deck, stake, unlocks and game version must match. The player isn't always right. Ways to judge one, none complete: both lines played on from the saved state to a fixed horizon (`Options::judge`, `tests/shop_playon.rs`); the parity harness (D17), the real game's Lua with the seed's real future, one sample a line; and counting over many, where the advice parts from strong players most often.

1. With the owner: a recording (seed, deck, stake shown) and its transcript; the owner plays the seed making the player's choices. Check how far the run stays on the player's line.
2. `overrides` on it: where they part, for the owner to find in the recording; if it helps, the owner's notes beside them (e.g. `overrides --notes FILE`). For the kind the owner picks, play both lines on where a tool exists; candidate fixtures, none captured without the go-ahead.

Done = one top player's run replayed as overrides, each disagreement listed with the player's reason, and the candidate fixtures named for the owner.

