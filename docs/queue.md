# balatro-advisor work queue

The order to run the "Balatro advisor decision gaps" chat's work in. This file (`docs/queue.md` in the balatro-advisor repo) is the queue; nothing for it waits as a Desktop task card. To run a card, paste its Background and Prompt into a new Claude Code chat in the repo folder (drop step 0, the detach, outside the Desktop app). A chat puts its follow-ups here, as a new or amended card at the place "Placing a card" below gives it, instead of offering a task card. The file's order is the priority: cards have no numbers and refer to each other by title.

**In short.** What a chat does with this file; the paragraphs below are the rules in full.

1. *Pick:* read this file as on origin/main, run `tools/claim.py list`, take the first card above "Found along the way" that nobody has claimed, whose `After:` card is gone from here, whose `Where:` fits your machine and whose code no other claim touches. On one of the owner's PCs, the first such `Where: local` card comes before any `any` card.
2. *Claim it* before starting (`tools/claim.py take`), and look at the list once more after pushing.
3. *Do it* by the repo's CLAUDE.md. A card's `In play` line says what the player would notice; the rest is for the work.
4. *Finish:* cut the card, add its title under `Finished since the last direction check`, release the claim.
5. *Something new turned up?* It goes under "Found along the way" with what it's worth, not on top.
   A card is what the next chat needs to do the work: what's wrong, what it's worth, what to change, when it's done. The evidence is a link to the report or H number. A change to a card rewrites the sentence it changes; who moved or found it, when and why goes in the commit message, not in the card. The owner's own word on it stays, quoted.
6. *Five finished titles* call for a direction check on the main PC only. Cloud sessions and other PCs keep taking eligible cards.

Older checks and finished steps: [queue-history.md](queue-history.md). Words like "the money's walk" or "the let-go": `docs/design.md`, "Words used here".

**Before 2026-12-04** the queue lived in the owner's Obsidian note, whose copy is now read-only: where to dig for older cards, claims and results is in [queue-history.md](queue-history.md#where-it-lived-before) (why it moved: docs/decisions.md D23).

**Claims and queue edits (2026-12-04; docs/decisions.md D23).** Several chats can run at once, on any machine and in the cloud, when their cards don't overlap. A claim is a file in the private fixtures repo's `claims/`, made only with `tools/claim.py` (`--help`: the commands and the claim's text); every machine and cloud session reaches the same claims, at once, whether or not the main PC is on. To take a card: read the queue as on origin/main (`git fetch origin main && git show origin/main:docs/queue.md`: a checkout can be behind), run `claim.py list`, and take the first free card (on the owner's PCs a `local` one first: "Where a card runs") whose areas (the same functions, the same `docs/design.md` sections, the same fixtures) overlap no claim, with `python3 tools/claim.py take "<its title>" <file|->` (see `--help` for the claim text). If another chat wins, refresh both the queue and claims and pick again. After pushing, check an online `claim.py list` before starting. If two new claims overlap, the later chat in the list releases its claim and picks again. The card stays here while claimed. To keep a reservation during an intentional pause, use `claim.py update <slug> "paused: <reason>"`, then update the state when work resumes. Skip paused claims without asking. For other claims marked stale (unchanged for over a day), ask the owner whether the chat still runs. Never take over a claim silently. Claims are checked again before a proof's heavy runs and before committing (`claim.py list`, and the relay messages for your machine): when what you now touch overlaps another claim's code, `docs/design.md` section or fixtures (a fix that grew counts), widen yours (`take ... --replace`) and send that chat a relay saying what you touch. Before a proof's heavy runs and before committing, `git fetch`: when main moved under files your change touches or calls, rebase and rerun the checks whose inputs moved, so a proof is never of a base that's gone. Heavy jobs (cargo test, the history check, the bench, the shop judge) run one at a time per machine, across all chats on it. Every edit of this file is a small commit of its own (`docs: queue, ...`), made right before committing and pushed at once, holding only your edit (`git diff docs/queue.md` first: another chat's uncommitted edit there waits for that chat); a cloud session edits it the same way. Finishing a card: in the commit that lands its work or the one right after, the card cut, its follow-ups added (one exact-match edit each, placed as "Placing a card" says) and its title added to the list under `Finished since the last direction check`; then `claim.py release`. That commit's message carries a line `Check-time: <hours> h, claim <slug>`: the hours the card's heavy checks ran, both sides, on every machine, runs thrown away included (`tools/checks.py --total --since "<when you claimed>"` on each; `0 h` for none). `tools/status.py` shows it beside the card's wall time from claim to release: the clock counts sleep and waiting, the check hours count work, so a workflow that makes cards slower shows there. A chat that stops without committing amends its card here with what it learned, then releases. A claim whose card is gone from origin/main's queue is finished (`list` says so): its chat releases it. A claim names the fixtures it will change; fixtures go to the fixtures repo with the commit they belong to (the repo's CLAUDE.md, "Private fixtures").

**Prerequisites (2026-10-28).** A card that needs another card's work first says so in a line `After: <card title>` under its title, and sits below that card. A chat inserting a card places it after its prerequisites; a chat picking work skips a card whose `After:` card is still in the queue (claimed or not). When a task turns out halfway to need something not there yet (2026-10-27: gap 17's moved picks went to tarot packs the shop judge can't play): say so to the owner in one line, write the prerequisite as a card placed before this one, amend this card with an `After:` line and what was learned and move it behind that card, commit only what is already proven (the unproven part named in its gap), release your claim and move on. Don't iterate on a proof that can't see where the change moves things. A step you split off your card and go on doing yourself goes into your claim (`take ... --replace`), not into this file: a card here no claim names is free to any chat.

**Bot runs and tests.** Each card says what it changes (the advice, the bot, or both) and which test level it needs, by the repo CLAUDE.md's "Test a card by what it changes"; the rules there aren't repeated here or in the cards.

**Where a card runs (2026-12-04).** Each card has a line `Where:` under its title: `any` (a cloud session too: since 2026-12-21 it has the game's source, the parity tier and native bot runs, `tools/cloud-setup.sh`), or `local` (one of the owner's PCs: the live page, the owner's own game or profile, their vault, global rules or sign-ins, timing on a quiet PC), with the reason in brackets. Needing the game is no reason for `local`. A cloud session takes only `any` cards. A chat on one of the owner's PCs takes the first free `local` card its machine can run, and an `any` card only when there is none: the cloud can do those, and nothing else does the `local` ones (the owner, 2026-12-23). What makes a card free is the same for both: above "Found along the way", its `After:` card gone, no claim on its code. A chat writing or amending a card gives it the line; a chat picking work that meets a card without one decides from its text, and adds the line only in a queue commit it makes anyway (finishing its card, amending one), never in a commit of its own.

**Placing a card (2026-11-10; the repo's `docs/decisions.md` D21).** The file's order is the priority. A chat doesn't decide it by where it inserts; a direction check sets it (below), and the owner can change it by saying so. Cards should run end to end without mid-card owner-approval stops: implement, verify, and let the end-of-task review check the result (ask mid-card only for scope, heavy dependencies, or what the advice should value in play, per `CLAUDE.md`). (1) A card the owner asks for isn't a follow-up and isn't parked: it goes where the owner says, and with no place said, the chat asks in one line (top, or below which card). A follow-up found while working a card is not put on top, nor next to the card that found it. It goes under "Found along the way" near the file's end, with a line `Worth:` under its title: how often its situation comes up in the saved games it is about (states, of how many of their kind) and how far it can move the pick, the chance or a run's money there; `not measured` when it isn't. (2) It moves up from there only at a direction check, on the owner's word, or as a prerequisite: a card above that can't be done without it names it in an `After:` line, and it then sits right above that card. (3) The chat's final report says in one line how many it parked and what the biggest is worth; the next direction check places them, not the owner card by card. (4) What is left of a gap once its main card is done (reads still wrong in the safe direction, ties, the cases the fix didn't reach) is one parked card, `What's left of gap N`, amended as more turns up, not a row of cards. (5) A chat picking work takes the first free card above "Found along the way" (on the owner's PCs a `local` one first); a parked card only when nothing above is free. Cards placed before 2026-11-10 stay where the queue had them until a direction check moves them.

**Direction check (2026-11-11; D21 as amended, last 2026-12-05).** The owner doesn't order cards ("im also not too interested in micromanaging the tasks order myself"; "just order and dont randomly throw cards at the top") or rate them (`docs/owner-view.md`, 2026-12-05: "i'd like to be less involved in rating cards not more"): the check places them. A chat finishing a card adds its title as a line of its own to the list under `Finished since the last direction check` below. At five or more finished titles, only a chat on the main PC (the machine with both budgets in `tools/timing-states.txt` and the benchmark note in the vault) reserves and runs the check. Cloud sessions and other PCs keep taking eligible cards in the current order, even before anyone reserves the check. On the main PC, reserve it with `python3 tools/claim.py take --name direction-check -` (normal claim text on stdin). Only the winner runs the check. Other chats keep taking eligible cards. First refresh origin/main and count again in case a previous check just finished. If fewer than five remain, release and skip the check. Otherwise record the revision and finished titles you are checking. The check, under an hour, no code and no new cards but one for an open gap with none (below): (a) Where things stand: `tools/status.py`, `docs/owner-view.md`, the owner's played benchmark seeds not yet triaged against the bot's (the fixtures repo's `owner-play/`: their notes triaged and the two runs compared, as BAVANG15's), and the bot's runs on recent code (where they end, what advice the bot couldn't carry out); a measurement made on older code is named as that and not read as today's. With them, the bot benchmark (vault `Arvutimängud/Balatro/advisor-bot-benchmark.md`, its last row in `tools/status.py`): first the advice commits since its last batch (`git log --grep=Shop-check --grep=History-check <its commit>..`, their check lines and what the messages say moved): none that moved a pick, no rerun; otherwise `tools/botcheck.py --reanalyse bench-gold-<its commit>` on the main PC (alone; the shortest seeds first, stopped at 50 minutes, so about 7 of the 25, the runs that ended early). A new batch (`tools/botrun.py --bench`, about 11 hours, overnight, the vault note's command) when a fifth or more of the seeds read changed (5 of 25, a heuristic), or, by judgement, when the commits moved picks the read seeds can't reach (later antes' shops, plays in a blind) on spots the bot meets; otherwise the note gets a row "no rerun" with the seeds read, how many changed, and why. A bot change since the batch that changes what every run holds (`tools/botrun.py`, the bot's mods: 1c91aa0, the cash-out paid each round's money a round late) is one `--reanalyse` can't see (it replays the old saved moments): it calls a new batch by judgement, read as a new baseline, its change from the last mixing the bot's fix with the advice's. With them, the timing ceiling (`tools/timing-states.txt`): each group's newest total on the main PC (the timing lines of the advice commits since the last check, `git log -i --grep=timing`, those naming its hostname), or with none there, one `tools/timing.py --new <main's release build>` on the main PC (about 5 minutes). A total inside the ceiling counts at any load (load only slows a run); one over it read at a load over 2 is timed again when the PC is quiet. A group over its ceiling goes into the five lines as the owner's call: raise the ceiling again, or move a speedup card up (docs/design-history.md H89, the depth table, names what to turn down; its first card "By Ante 8's rounds, the joker pool's screen and refine and the look-ahead at half"). (b) The cards above "Found along the way" put in order: first what the goal needs most (where runs are lost: what the owner's seeds show the bot missing, and how often the benchmark's runs meet it; what makes every later card cheaper to do; last, the owner's gap ratings, an old rough input), a prerequisite before what needs it. The cards parked since the last check (`git log -p` of this file since the revision the last check read, or its commit if no revision was recorded) are each read against the cards above: one whose `Worth:` beats a card above moves up, with that reason; a `Worth:` not measured is weighed by what (a) shows of its gap, then by the gap's rating. A gap `tools/status.py`'s gap list shows with `NO CARD`, or named only in passing in another card, read and still open, gets a card (what's wrong, what it changes, which test level), placed by this step like the rest. A parked card comes up only with its reason from (a), written in the commit message, to the place that reason gives it, never to the top because it's new or was just found; a card whose reason is gone goes down to the parked ones. Each move is one exact-match cut and insert. (c) Refresh the queue before pushing. Remove only the finished titles you checked, leaving later completions for next time. Date the heading and record the revision you read, how many newly parked cards you read and which moved up. The next check starts from that revision so it sees follow-ups parked while you worked. Run `python3 tools/claim.py release direction-check` after pushing or if you stop early. Tell the owner in at most five lines, in game terms, what comes next and why, and what moved.

**The last direction check** (2026-12-23, main PC, read at ff33367; [in full](queue-history.md#the-direction-check-of-2026-12-23)): sized for 10-20 cloud sessions at once. Every parked card read, 10 of them new; 31 moved up; no open gap without a card. What it leaves for now:

- *How many can run at once:* 11 cards were claimed and 16 more could start beside them. 9 more open as today's claims land (some then share code with each other); 4 shop judge cards run one after another (`shop_playon.rs`). Past that, what is parked is worth less than a session, so far as anyone has measured.
- *"Not beside X"* in a card: they change the same code. While X is claimed, take the next card; once its claim is released the card is free, whatever is left of X here.
- *Many advice changes land on each other:* before the final checks, `git fetch` and rebase, and run the before side on that base. Cards that measure first don't have this until they find something.
- *The benchmark batch is read* (412d099, 2026-12-23): 4 of 25 won, mean ante 5.76, 14 past Ante 5 (56b00e3: 2, 5.08, 9), in the vault note; one run, BAVANG22, cut by the bot's own 300 s limit at Ante 5, counts by its replay with a longer limit, Ante 6 (5.72 and 13 without it). The new baseline, not a measure of one change. Three of its lost runs died on a last hand the advice shows as a sure win, played in the wrong card order by the bot (fixed after it, 89a30d6), so it reads low; how far those runs would have gone isn't known. The lead asked for: BAVANG23 won again.
- *Old batches can read wrong:* botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl` (counted 2026-12-20) point at folders gone or reused. 56b00e3's are intact; 0e95d7f's and 8faf446's BAVANG23 aren't.
- *Not benchmark evidence:* the LLM runs on BAVANG02, 01b59e6's runs on BAVANG23 with a Blueprint and a Brainstorm added, and the runs set up from saved states for a8cc104 and 57dea21.

Finished since the last direction check:
The workflow's search and record steps name the design archive
The history judge leans to the depth it runs at
What a shop's "shop options" step spends a third of the shop on
Best play's round cap at 3,200
Bot runs on rented Colab machines: the pilot, then a batch split between them and the main PC
Fix-forward after 682b2bc: the hand planets go to by Ante 8 read without this ante's boss; what a price costs by Ante 8 traced (gap 12, gap 17)

## Queue

## The live page says less: every text cut to what the player acts on

Where: any (`crates/cli/src/ui.html` and the texts in `crates/core`; `tools/page_shot.py` draws the page)

_In play: a glance tells you what to do. The page no longer explains itself where you didn't ask._

Worth: moves no pick; the owner reads it on every hand and shop, and asked for it (2026-12-24). After the last rewrite two readers who had never seen the page still failed 22 of 86 and 17 of 62 texts (the fixtures' `reviews/2026-12-22-0745-live-page-texts-read-cold-after.md`, which lists them; `2026-12-22-0620-…` is the round before).

The measure is the owner's own example: "analysing… step 14 of 19, 8 s (a newer state from the game stops it)" becomes "Analysing…". Cut first, reword only what stays. A moving mark can show it's still working; it needs no words.

1. Draw the 13 screens of that file and count the words each shows.
2. For each text ask what the player would do differently for having read it. Nothing: delete it. Something, but only when they wonder why: the tooltip, in one sentence. Something now: the fewest words, in the game's own terms. Aim to halve the words; say where that would cost a decision.
3. What the advice doesn't know stays visible (CLAUDE.md), as a word or a mark with the reason in its tooltip. Don't move the clutter into the tooltips: they get shorter too.
4. Two readers who haven't seen the page read the new pictures cold, as in that file. Fewer texts fail than before, and nobody misses something that was cut.

Test level 1: the snapshot differs only in texts. Done = pushed, with the word counts and each screen before and after as pictures in the fixtures' `reviews/`, for the owner to look at.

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

## A huge hand answered in time: a simpler simulated player past about a dozen cards

Where: any (the saved hands below; no game needed)

_Placed near the top 2026-12-23 on the owner's word ("these seem important"; both this and the card below, this one first), on their idea: a person with a huge hand, some of it face down, doesn't search it all; the bigger picture says what to do, even at some cost in quality._

_In play: Best play answers a huge hand (Juggle Tags) within the page's 30 s, where it now often gives none before you move._

Worth: rare, but there is no answer at all. On the live page 7 of 7 analyses of a 28-card hand (BLZMQ7NJ, The Eye) were stopped by the owner's next move after 27-257 s, none finished; of the 10 of 13-14 cards 6 finished, in 5-63 s (17 of about 4,200 hand analyses in all, `timings.jsonl`, code of 2026-10). In the 412d099 batch 1 of 25 runs was cut: BAVANG22 at The Wheel, 17 cards with 2 face down, past 300 s on an 8-core Colab machine, its boss' blind select just before it too; on timo-PC with no limit that hand's quick pass took 1,415 s and the blind select 332 s.

What there is (docs/design.md gap 20, D10, gap 25): past 12 cards Best play already tries at most 256 plays and the structure's discards, and a face-down hand is decided on 4 draws. What costs is each of those moves' simulated rounds: on a built 14-card face-down hand the simulated player's search for a hand's best play was 85% of the time, the vote over the draws 98% with it.

What it changes: the simulated player's choices in a round dealt far more cards than usual, and Best play's depth there. To try, one at a time: (a) its best play from the structure's strongest few plays instead of every subset of 16 cards; (b) 1 or 2 draws of the face-down cards instead of 4; (c) the look-ahead left out of those decisions (`play_on_instead`, 77% of the rounds on 7JR7ZTZ6's face-down hand); (d) the race stopped once every move left wins almost surely and nothing else tells them apart (a general stop saved 6% and its picks leaned worse, gap 1: only there); (e) fewer candidate moves. A hand of the usual size stays as it is, bit for bit.

Prompt:
```
1. Read gap 20, gap 25 (c), D10 and docs/workflow.md. Baseline: time and pick, quick pass, on the hands in tests/fixtures/private/huge-hands (its README): 13 to 32 cards, 4 real and 13 dealt by the real game with Juggle Tags added, 11 of the 17 with cards face down (The House, The Mark, The Wheel, The Fish), and 2 blind selects before such a hand. Some may run for an hour: start with the 13 to 17-card ones and stop a run at a limit you state.
2. Profile first, then the cuts above one by one: the time each saves, and its pick judged against the full search's by the history judge.
3. Keep a cut where its picks aren't judged worse than a small, stated loss; label it (register, `heuristics`). Stop when the hands answer within 30 s on the main PC, or say what is left.

Done = the saved huge hands answer within 30 s with their loss measured, and every hand of 12 cards or fewer is unchanged (snapshot).
```

## Simulated rounds faster with the same answers: the December profile's plan

Where: any (the timing set; the last timing on timo-PC)

After: Copy-joker boards' analysis time: score a copy's moves only where they can change the hand

_Placed near the top 2026-12-23 on the owner's word, below the card above. It changes `engine/score.rs` and `sim.rs` all through: start it when the cards claimed there have landed, and not beside the card above._

_In play: every answer sooner, on the page and in the bot, none of them different._

Who: Opus 5.6, working from Neon's plan (the owner, 2026-12-24: "see how it does"). If it gains little, Neon may get a bolder try later: say in the commit what each stage gained against the plan's estimate. At the end leave a file in the fixtures' `reviews/owed/` though no advice changes: an outside review scores this beside Neon's speed work.

Worth: nearly all of an analysis is simulated rounds (98.7-99.8% of the CPU on 6 profiled states), so a cut there shortens every hand, shop and batch about as much. The profile of 2026-12-19 on 738e4ef estimates 2.8-4.5x on the standard timing states and 4-8x on a slow hand with face-down cards with every output the same; those are estimates, no part of it is built. Before it, the Neon card's cuts gave a measured 2.35x on shops and 1.93x on hands (09d9fbf).

What it changes: speed only. The plan is `~/.local/share/balatro-advisor/experiments/rollout-floor/738e4ef/report.md` section 6 (timo-PC; elsewhere profile anew), in three stages, each its own commit: (A) work repeated for nothing (a board cloned for every discarded card, The Hook's pairs, `leaf_choice`'s cache key); (B) a `Board` that is cheap to clone, and no small allocations inside a decision (4.25 billion on the face-down hand); (C) fewer scorings where a joker reads the held cards (Blackboard, Raised Fist, Shoot the Moon), kicker rules beyond the one there is.

Prompt:
```
1. Read the report, the `optimize-performance` skill if this machine has it, and docs/workflow.md. Profile again on today's main: which of the plan's parts have landed or moved since 738e4ef (the copy-joker card did some of A and C).
2. One stage at a time, the largest measured share first, in the one engine (no second fast path). After each: the snapshot with zero difference (a budget one too), the parity tier where `engine/` changed, `tests/player.rs` where `sim.rs` did, and old against new timed on tools/timing-states.txt and a slow face-down hand (7JR7ZTZ6 a7-r22).
3. A stage that gains under about 10% is left out, and said so. Stages left when a chat ends stay here as this card.

Done = each stage landed or left out with its number, and README's speed line updated.
```

## An LLM choosing over the advice, as a way to play this repo supports: the comparisons, the 25 seeds, the README

Where: local (bot runs on the benchmark seeds, natively; the agent runs through the owner's Mistral Vibe sign-in)

_The owner, 2026-12-23, on what comes first (step 3): all 25 seeds with **5 Nano at high** choosing over the advice, split three ways like the bot's batch, before the card for every deck. "i merely want to establish a baseline at this point that can be built on later, not some super strict bot vs llm thing": so no bot batch beside it on the same commit, and step 1's comparisons don't hold it up. Read it beside the bot's 4 of 25 (412d099) and say that batch lacked the card-order fix (89a30d6)._

_Ready for it (2026-12-23, d07913f to ee975bd): `python3 tools/bench_split.py --agent-model mistral-5-0-nano` (`--agent-thinking high` is the default; the same command resumes a cut one) plays it on this PC and two Colab machines, labelled `llm-gold-<commit>-mistral-5-0-nano-high`, a row of its own in `tools/status.py --bench`. A run the game crashed on is void and played again. No CLI can open this repo, saved runs, the owner's notes or earlier chats; the internet stays open, so look through the runs' commands (`agent/<run>.jsonl`) for a look-up of this public repo. A move between blinds that wasn't the model's own is told with `!!!`; three decisions in a row without an answer stop the run. Rough size, from Nano's one full run: 5-10 hours, up to about EUR 7 of the Mistral allowance; Colab's part not measured (the bot's batch: 13 units). Tried on BAVANG15 here (the code of f5e7056) and on a v5e machine (d07913f): both played to the end at Ante 1, as the bot does there, both decisions Nano's; no long run on today's code yet. Before the batch: one fresh reviewer on the tool changes (d07913f, ae4931d, f5e7056, ee975bd), which nobody independent has read, and an eye on its first long seed. Ask the owner for the go before starting it._

_Moved to the top 2026-12-18 on the owner's word ("for me its exciting high prio stuff"; "get the llm + advisor more forefront in readme as an option this repo supports"). Asked the same day as a parked card ("a card to the queue for a llm + advisor benchmark, that would also go to readme ... combines with ... the full golden seed benchmark with llm + advisor mode")._

What there is: `tools/botrun.py --strategy agent` with `tools/agent_play.py` (34dab6c to 982c58d): a model in one Mistral Vibe session per run decides the blinds, shops and packs, the advice plays every hand. `--agent-view advisor` (the default) shows it the advice's options and numbers and lets it run `balatro-advisor whatif`; `--agent-view game` shows only what the game shows, the moves in a neutral order. A crashed run goes on with `--resume`. Runs are kept in `bot/shops/` with `strategy: agent` (CLAUDE.md, "which saved data serves what"), each decision with the advice's pick beside it in `bot/agent/<run>.jsonl`; the vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md` ("LLM runs outside the benchmark") has every run so far. The Vibe runner it uses (`vibe_run.py`, `BAV_VIBE_RUN`) and the paths it hides from the agent live in the owner's vault, so today it runs only on the owner's main PC.

_Amended 2026-12-19: since then the agent also runs through Claude Code, Antigravity or Codex (`--agent-cli claude|agy|codex`, `tools/cli_session.py`, 9df7a29 and bef509a), and on rented Colab machines (`tools/colab_run.py`: Vibe and Claude with no sign-in on the machine, Antigravity and Codex with one per machine; `--models cli:model,...` plays a series on one machine, one setup and one sign-in per CLI, each run kept from the others: 07eb227, its `--probe` the check). Twelve one-seed runs on BAVANG02 are in the vault note's LLM table (5 Nano won; Sonnet 5.5 Ante 8; two runs lost a hand the advice read at 100% to the unmoved jokers)._

_Amended 2026-12-21: Claude Code plays as the agent in a cloud session too, on the session's own sign-in and usage (`--agent-cli claude`; `tools/cloud-setup.sh` installs the sandbox). A row for the vault note's LLM table, for a local chat to copy: BAVANG02, Haiku 5.5 at high, the advice's view, cloud session, label `agent-haiku-high-cloud-17d6d15`: lost at Ante 3 (The Needle), 19 decisions, 4 overrides, 0 fallbacks, 7.2 minutes (5.1 analysis, 1.8 the model), 452,905 tokens, $0.017 notional; never ran `whatif`; kept in the fixtures repo's `bot-cloud/`. Before step 2 freezes the setup: the agent can still read this repo's docs, which name a few benchmark seeds' outcomes (this file, `docs/queue-history.md`); the saved runs, the owner's history and the fixtures are hidden (`tools/agent_play.py` `HIDE`, `tests/test_agent_hide.py`; the main PC's mirror of them only since this day, so an earlier run there could have read it)._

Worth: two runs on one seed, a lead and no more. BAVANG02, 5 Flash at high thinking: with the advice's numbers Ante 6 (81 decisions, 19 overrides of the advice's pick, about 70 minutes, about EUR 0.65 of the owner's Mistral Vibe plan's monthly EUR 255 allowance; no pay-as-you-go, so nothing billed past it); in the game view Ante 3 (11 minutes, EUR 0.06); the bot alone reached Ante 2-3 in all ten of its runs there. A 25-seed batch at 5 Flash would be about 25 hours of the main PC and about EUR 16 of the allowance (a run's cost grows faster than its length: each call resends the session).

What it changes: neither the advice nor the bot's own picks; a second way to play the runs, and what the README says the repo offers. Steps:

1. The comparisons, one run each per seed, on BAVANG02 and 3-4 more of the seeds where the bot dies early, with `-v` (every hand logged): the advice's view against the game view (one each done on BAVANG02); a session that starts afresh each ante with a summary of the run's moves and plans (a flag, default off), against one session per run, on time, allowance and play. The model alone (every decision its own, the hands too) is not this card's: the owner runs it as a one-seed curiosity in their balatro-agent repo (`tools/vibe_play.py`), recorded in the vault note, not benchmarked here. Pick the setup by allowance, time and whether the play reads sound to someone who knows the game, not by one seed's ante.
2. Freeze the agent's guide (`agent_play.py` `GUIDE`, `GUIDE_GAME`) and the setup before the batch: one tuned on the 25 seeds' own runs reads better than it is. The seeds used in step 1 stay in the batch, their step 1 runs apart from it.
3. The batch, after the cards "The bot moves its jokers for each play" and "The bot sells at Verdant Leaf when Best play says to" (the owner's word, 2026-12-19): `--bench` with `--strategy agent` (untested together: its skip of seeds already played, its label, `--resume` after a crash, which counts as part of the run, not a restart), in a worktree of one commit as the vault note gives, beside the bot's own batch at that commit (or its last batch, the advice commits since moving no pick). The owner says go before each batch: it holds the main PC's heavy-job slot for about a day and uses a share of the month's allowance. The first batch is 5 Nano at high thinking (the owner, 2026-12-23); another model gets a batch only on the owner's word, after its one-seed try in the vault note.
   _Amended 2026-12-19 (the owner, after the day's Colab runs: "i just dont want to keep remembering what is when written where"): a batch can run on Colab instead of the main PC, and before it does these are needed (2026-12-23: the first two are built for the bot's own batch, `tools/bench_split.py`, and not for the agent's):_
   - **One sweep per machine, the seeds split.** `--bench` plays its seeds in one botrun process, so a machine is set up once and signed in once (Antigravity and Codex; Vibe and Claude need none) for all of its seeds; at most two machines at once, so about 13 and 12 seeds each. Each seed is its own run and its own agent session either way.
   - **Each seed home as it ends.** `colab_run.py`'s `watch()` pulls when a run script's `botrun-exit` count grows, which a `--bench` process prints once, at the very end: it must pull when the run folder grows instead, so a machine Colab takes back loses only the seed in play. _Done: it does since the split batch._
   - **A machine's life.** One left alone lived 117 minutes untouched (longer untried); a sweep of 6-20 hours may pass the plan's longest session (not known). The batch must resume on a new machine with the seeds already played skipped and the one cut off played again from its start (`--bench`'s skip, with `--resume`, untested with `--strategy agent`: above), the cut-off counted as a restart in the vault note, not a loss.
   - **Machine kind, the owner's word for unattended LLM batches: the high-RAM CPU machine** (`--machine cpu`), not `tools/bench_split.py`'s v5e default (that default is for split bot batches while the main PC is awake). The reason, measured: the CPU machine does a unit of work for about 4.7x fewer units (0.26 units/h at 15.5 jobs/s against 3.43 at 43.6), and an unattended batch can take the hours. Not because the runs wait on the model: in the day's runs the advice's analysis was 50-95% of a run's minutes (Sonnet 94 of 99, Helium 20 of 38, GLM 5.3 17 of 21.5), so a CPU sweep takes roughly 2-3x the v5e's hours. Rough size for 25 seeds: about 10 units and 16-20 hours on two CPU machines, against about 55 units and 8 hours on two v5e.
4. A way to play anyone can set up: the Vibe runner moved into the repo (`tools/`, with its sandbox: read-only, the agent's own state copy, no MCP servers, the run's earlier data hidden), no path of the owner's vault left in the code (what to hide from the agent: the advisor's data folder and the repo's fixtures, plus a setting), the model and thinking settings, and the setup in docs/development.md: Mistral Vibe installed and signed in on the person's own account (Vibe's own CLI run headless, never its key or token handed to other software), the game run natively or with a window, one command. Other agents (Claude Code, Codex, Gemini) are not in this card: the owner asks for them if wanted.
5. The README: a short section beside "Benchmark: the advice playing on its own", what the mode is (an LLM decides between blinds, the advice plays the hands, the LLM sees the advice's reading and can test a plan), the one command and what it needs, and one small table with a row per full batch (25 seeds; no pilots, no partial batches): the advice alone, the advice with each model that ran the batch (model and thinking named), and the game view once it has run; wins, runs past Ante 5, the median hours and the allowance per run; date and commit; the owner's own rate stays the context line. The vault note keeps every batch and pilot, with what the agent overrode and why. `tools/status.py --bench` gains the agent batches' rows (its series already name the model and the view).

## Skip-or-play values the Coupon, Orbital and Top-up Tags, and the Meteor Tag's planet odds (gap 21)

Where: any (the owner's saved blind selects)

_Moved up 2026-12-23 as a prerequisite of "Every deck: the advice reads its rules, and the bot plays it", on the owner's worry that a gap on their own deck is harder to notice once the work spreads over all decks. In the 412d099 batch 29 of 277 Small and Big Blind choices had one of the three on offer (Coupon 15, Top-up 12, Orbital 2), 22 of them with a Double Tag held._

_Moved up 2026-12-23 by the direction check: 52 of the owner's 451 saved choices get no verdict, and the edition tags just showed the way (412d099). Not beside "What's left of gap 21" or gap 39's card above (the same block)._

_Amended 2026-12-05 by the owner's BAVANG15 run: the Orbital Tag's hand is no longer random once the tag is shown. The game sets it per ante and blind (tag.lua `Tag:set_ability`, `G.GAME.orbital_choices[ante][blind]`, in the save), so value it on that hand. There it was Full House, tripled by two Double Tags (+9 levels), and the owner won on Full Houses._

_Amended 2026-11-24 by "Planets and Celestial Packs early in a run at about keeping the money: the bot levels its hands late or not at all" (96c908c): the Meteor arm's odds now read the pool the game offers, 5 in 9 until a secret hand is played (`advise::main_planet_share`, also Planet Merchant's and the shop's Celestial pack's). Left of the odds: a planet that exists (held or for sale) is left out of the pool unless you own Showman, so one held and kept never comes; and Telescope puts the main hand's planet first, for the shop's Celestial pack too (gap 10)._

_Found 2026-11-17 by "Skip-or-play on a poor board: find what the money's walk decides, then count every blind (gap 39)" (a289c0d): a tag skip-or-play doesn't value now gives "not modelled" (the bot plays). Three it can value on measures the advice has, each its own small step (tag.lua `Tag:apply_to_run`): Orbital levels a hand by 3 and Top-up gives up to 2 Common jokers at once ('immediate'), beside the Meteor Tag's planets (`value::add_levels`); Coupon makes the next shop's first jokers and packs free ('shop_final_pass'), through the money's walk (`money_value_with`). And the Meteor arm's chance that your main hand's planet is in the pack is a constant 5 in 12, where the game's pack holds 5 distinct planets (card.lua `Card:set_ability` marks each one used, common_events.lua `get_current_pool` leaves used ones out) of the 9 shown until Five of a Kind, Flush House or Flush Five is played (the `softlock` planets, which advise.rs's planet list already leaves out), less the planets you hold, and Telescope puts it first for certain (card.lua, `v_telescope`): the Meteor Tag is undervalued, toward play. The edition tags have their own card; D6, Voucher, Boss and Standard stay "not modelled" (gap 21: the owner never skipped for them). Changes valuation (advise.rs skip-or-play); level 1 with the snapshot and the owner's blind selects (`skip_verdict` fixtures)._

Worth: offered at 52 of the owner's 451 saved blind selects with a choice (Coupon 19, Top-up 17, Orbital 16), skipped at 8 (Coupon 4, Orbital 3, Top-up 1); the Meteor odds reach every Meteor Tag verdict; Telescope owned in 5 of the owner's 92 saved shops where they bought a Celestial pack (all Ante 5+). How far a verdict moves: not measured.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 21 and gap 39, the register's tag rows (Meteor's 5 in 9 since 96c908c); advise.rs the skip-or-play block (the tag `match`: "tag_meteor" with `value::add_levels`), `money_value_with`. Game: tag.lua `Tag:apply_to_run` ('immediate', 'shop_final_pass'), card.lua `Card:set_ability`, the Telescope voucher, common_events.lua `get_current_pool` (softlock).
```

Prompt:
```
1. Read gap 21 and the skip-or-play tag `match`. Finish the Meteor arm's odds: the planets you hold left out of the pool (unless Showman), and Telescope's first card (for the shop's Celestial pack too). Value Orbital (three levels of your main hand, at once) and Top-up (Common jokers into the empty slots, at once) beside Meteor, and Coupon as the next shop's jokers and packs free, through the money's walk. Each step proven before the next; stop after any whose worth turns out small.
2. Prove it per CLAUDE.md step 4 (`skip_verdict` fixtures from the owner's skips on Coupon and Orbital); record in gaps 21 and 39 and the register's tag row.

Done = the owner's Coupon, Orbital and Top-up selects get a verdict, and the Meteor Tag's planet odds are the game's.
```

## Skip-or-play's kept Double Tags: the later tag valued at its ante, its chance from the advice's own verdicts (gap 21)

Where: any (the owner's saved blind selects)

_Moved up 2026-12-23 as a prerequisite of "Every deck: the advice reads its rules, and the bot plays it", on the owner's worry that a gap on their own deck is harder to notice once the work spreads over all decks. The rate matters more on the bot: it skipped 93 of the 412d099 batch's 277 choices (34%), where a later blind's skip is counted at the owner's 15% (the Big Blind's, with the Small on offer, at the owner's rate for its tag)._

_Found 2026-12-06 by "Skip-or-play weighs a Double Tag's copies against the Doubles playing keeps (gap 21)": playing keeps the Doubles for the next tag skipped for, valued on the board as it is as if taken now (a tag at Ante 8 lifts fewer antes than one now) and as often as the owner skips (15% a blind, `TAG_SKIPS`; their Ante 7-8 rate is 12 in 42), in the long run only. Fixture `skip_or_play_double_tags_kept_economy_plays` (A7LD1T91 Ante 7, Economy x6, +$240 at $112: the advice says skip; the owner kept the Doubles, skipped Ante 8's Big Blind for a Charm Tag x7 and won) is pending on gap 13, not on this: there the long run alone decides, and this card's first step lowers the kept copies further. An outside review (2026-12-06) added: the kept copies enter playing's By Ante 8 alone, under the measure's square root, where a money tag's copies on the skip side count in the strength at the next ante's boss too (how much that leaves out isn't measured: on the fixtures the skip side's money moves that strength from about nothing late, +$240 at Ante 7 ×1.001 against ×1.19 in the long run, to a third of the long run's move early, Handy ×4 at Ante 4 ×1.41 against ×2.91, Garbage ×3 at Ante 3 ×1.11 against ×1.33); since 2026-12-06 they're valued as 1 + d copies over 1 (what they add to the copy the later skip takes anyway), a money tag's from the money after this round with nothing spent in the shops between, which reads it high where a shop comes first and lands past the planet-level cap, where `Spending::factor` rises (A2LFYPWG Ante 3: kept ×1.08 -> ×1.16, close -> play: the one fixture verdict that moved rests on this high reading; the owner played there). The fixture `skip_or_play_double_tags_kept_economy_plays` waits for close or play: this card can move it to close by about 3% of playing's value, which isn't gap 13 closing. The base should come from the play side's own walk to that blind (`money_value_by_shop`, what the shop spends)._

Worth: the kept side is in every verdict where a Double is held with a valued tag on offer (161 of the owner's saved blind selects with a choice, 2026-12-05); with it, 14 of 51 sampled verdicts moved, 3 of them against the owner's plays (Economy x6 at Ante 7, Meteor x2 at Ante 2, Garbage x3 at Ante 3). How far this refinement moves them: not measured (it changes the kept factor's size, ×1.04-1.83 in the sample).

What's wrong: gap 21's "Left". Value the kept copies through a `LongRun` from the ante the later skip comes in, and each later blind's chance of a skip from the advice's own skip-or-play there (or the owner's rate by ante); count them where the skip side counts its copies too (this ante's chance for the Big Blind's tag, which acts before the boss, and the next ante's chance and strength), not only in the long run; then rerun the 51 states (`patches/gap21-double-tag-sample-2026-12-05.txt`). Changes valuation (advise.rs skip-or-play's `kept`): CLAUDE.md step 4, `skip_verdict` fixtures; a judge of skip verdicts would settle it (gap 39).

## Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

Where: any (tag.lua, the saved blind selects and shops)

_In play: every skip the deck offers gets an answer, a Double Tag too, and money a skip already won counts in the shops after it._

_Found 2026-12-23 answering the owner: is everything special to Anaglyph Deck covered? Its one rule is a Double Tag at each boss beaten (back.lua `Back:trigger_effect`), so its gaps are all in the tags. The largest, known in gap 21, is being fixed under "What's left of gap 21": at a blind select the advice doesn't count the free jokers that tags you already hold will bring (33 of the 412d099 batch's 137 Big Blind choices, in 17 of 25 runs, held a tag still to act: edition 27, Rare or Uncommon 3, Investment 3; the owner's saves 27 of 219). Not beside that card (the skip-or-play block): start once it has landed, and first check what it covers of (a) and (b)._

Worth: in the same batch 55 of 277 choices got no verdict for one of the tags in (c) and (d), 39 of them with a Double held (Standard 14, D6 14, Double 13, Voucher 8, Boss 6); the bot plays there, as the owner did at every one of their 91 (`TAG_SKIPS`). (a): 3 blind selects and 2 shops of the batch, 5 of the owner's 554 shops. (b): about 12 shops in 7 of the batch's runs, 7 of the owner's in 5. (g): Diet Cola was on offer in 8 of the owner's 53 runs and owned in 1; the bot owned it on 1 seed. (e), (f) and how far any verdict moves: not measured.

What's left:
- (a) An Investment Tag you hold pays its $25 a copy in no walk, in the shop or at a blind select (`Shops::boss_bonus` is set by the tag on offer alone): set it from the held tags where the boss is ahead. Was gap 39 (a5).
- (b) Other tags still waiting: a Coupon, D6 or Voucher Tag held at a blind select, and in a shop an edition tag the first row didn't use up, which gives the next joker without an edition that a reroll shows its edition, free. Coupon and D6 copies act one a shop (tag.lua, `shop_free` and `shop_d6ed`), so Doubles spread them over the shops that follow: the Coupon card above needs that too.
- (c) A Double Tag on offer has no value: skipping for it is one more Double to keep. `kept` prices d Doubles against none, so it needs d + 1 against d. It isn't on gap 21's list of tags left out on purpose either.
- (d) Standard, D6, Voucher and Boss Tags: left out because the owner never skipped for them. With Doubles held a Standard Tag opens that many more Mega Standard Packs. A Boss Tag's copies only roll the boss again, the last one stands, so a Double adds nothing there. Value them from what the advice has (a Standard pack, a reroll's money, a voucher on offer, the boss reroll's value), the cheapest first, and stop where the worth is small.
- (e) The Doubles still to come: `kept` counts those you hold, not the one each later boss gives. Where copies simply add up, holding or spending today's Doubles costs the same either way; Economy's doubling, the best of several packs and jokers past the free slots don't add up. Measure on 20 saved selects before building anything.
- (f) The long run plans no later skip, but for `kept` on skip-or-play's playing side, on a deck where the bot skipped 3.7 times a run (Throwback's growth: gap 39 (ii); the money of a skip straight after a shop: gap 39 (i)). It is the same for most options, so first find where it could turn a pick.
- (g) Diet Cola makes a Double Tag when sold (card.lua): shown as `Utility: ... value not simulated`. Its worth is one more Double, timed before a skip: price it with (c).

Test level 1, by docs/workflow.md: the saved selects and shops above old against new, every moved verdict explained.

Done = every tag has a verdict or a reason on record why not, (e) and (f) measured, and docs/design.md gap 21 with a short list "Anaglyph Deck: what is counted, what isn't".

## Every deck: the advice reads its rules, and the bot plays it

Where: local (short bot runs on each deck; step 1 is the Lua and the code, and runs anywhere)

After: Anaglyph Deck: the rest of what its tags do (gap 21, gap 39 (a5))

_The owner, 2026-12-23: its place isn't pinned. The next direction check is free to move it by what it is worth in play, but Anaglyph Deck's own gaps stay ahead of it wherever it goes ("if we dilute it to all kinds of decks [...] im much less likely to notice such gaps later"): the three cards above, and "What's left of gap 21"._

_Asked for by the owner 2026-12-23, on README's benchmark picture: "i think we should have a card and modifications to play on any pack or whatever these are called"._

_In play: on any of the game's 15 decks the advice counts what that deck does, or says what it leaves out._

Worth: nothing on the runs saved so far, all on Anaglyph Deck: the owner's 53 whose last saves could be read (2026-12-23) and the bot's 363 valid ones. It is for other players, and for the owner on another deck: today nobody knows which decks the advice reads right.

What there is: `tools/botrun.py --deck <NAME> --stake <NAME>` already starts any deck; `--bench` is fixed to Anaglyph Deck at Gold Stake. The advice works from the save, so what a deck changes at the start (cards, hands, discards, slots, money, vouchers) should come with it: not checked. Read by name or rule in the code: Plasma Deck's balance (`engine/board.rs`) and its bigger blinds (`save.rs` `ante_scaling`), Green Deck's money (`save.rs` `no_interest`; its own card, "Green Deck's no-interest rule read in the Lua"), Ghost Deck's Spectral cards in the shop (`save.rs`, `spectral_rate`). `crates/` never mentions Anaglyph Deck: the Double Tags held count in skip-or-play, the one each boss still to come gives (back.lua `Back:trigger_effect`) isn't (the card above, (e)).

Beyond the rules, the yardsticks (read in the code 2026-12-23, no effect on a pick measured): some of the long run's assumptions were made or measured on Anaglyph Deck, and step 1 lists those too. Plasma Deck first: a typical find is a ×1.25 Mult joker (`value.rs` `stand_in`), a steady ×1.25 of score on every other deck, but Plasma Deck averages chips and Mult before multiplying, so there it is about ×1.04 at 200 chips × 20 Mult and ×1.44 at 100 × 400. Every joker on offer is compared with it. Then Black and Painted Deck's slots against `ANTE8_SLOTS` (the owner's boards of 5-6 slots).

What it changes: the advice where a deck's rule is missing, and the bot only where a deck stops it. Steps:

1. A table in docs/design.md, a row per deck: what it does (game.lua `P_CENTERS` `b_*`, back.lua `Back:apply_to_run` and `Back:trigger_effect`, and any other place that names a deck), and for each rule whether the advice reads it, where, or that it's missing. Look past the start of a run too: what the projected shops and later antes assume (a deck without face cards, Checkered Deck's two suits, Erratic Deck's random ranks).
2. One bot run per deck, natively, at Gold Stake, the same seed: it starts, ends without an error, and its plays score what the advice showed. About 15 runs of 15-20 minutes: in parts of 50 minutes, or on Colab. This says the rules are read right, not how well the bot plays a deck.
3. Fix what steps 1 and 2 find, the largest first, by docs/workflow.md; what is left shows as `not modelled` in the text and the JSON.
4. `--bench --deck <NAME>`, labelled so its rows never mix with Anaglyph Deck's in `tools/status.py --bench`, and `tools/bench_image.py` naming the deck from the rows. Whole batches on another deck are the owner's call (about 5 hours and 13 Colab units each). Suggested to the owner 2026-12-24, not decided: BAVANG01-25 on Anaglyph Deck stays as it is, the measure over time, and a second series plays the 15 decks on 2 new seeds each (30 runs, seeds named before the first run and never tuned on). It shows where a deck breaks and whether the advice holds up on seeds it wasn't improved on; 2 runs say nothing about one deck's strength. A deck isn't judged by its losses: each run lost by Ante 2 is read for whether the advice misread a rule of the deck, took a risk it showed, or was unlucky at a high chance.

Not in this card: the Challenge Decks, and other stakes ("The bot at Red Deck White Stake, against balatro-engine-sim").

Done = the table, a clean run on each deck, each missing rule fixed or shown as `not modelled`, and README saying which decks were checked.

## Copy-joker boards' analysis time: score a copy's moves only where they can change the hand

Where: any (the timing set and the copy boards' saved states; no game needed)

_Moved up 2026-12-22 by the direction check, as the card for the Opus 5.6 speed trial the owner has planned. Only cuts that leave every output bit for bit the same, so it waits on no running claim (re-prove on the base it lands on); a cut that would move values becomes its own card. The scoring code it touches is `engine/score.rs`, where Gap 24's claim holds only Marble Joker's Stone._

_Found 2026-12-13 by "The jokers' order chosen per moment" (gap 37), which scores every hand on a board with Blueprint or Brainstorm once more for each joker the copy could copy (`engine::score`'s `copy_arrangements`), on your board and on every board an option adds a copy joker to (a shop's, a pack's, the pool's Blueprint and Brainstorm). Recorded for its own optimisation card on the owner's word, not tuned in gap 37's._

At the end leave a file in the fixtures' `reviews/owed/` though no advice changes: an outside review scores this beside Neon's speed work (the owner, 2026-12-24).

Worth: the time on copy boards, timed old against new side by side on timo-PC (2026-12-14, against 34ff652, load 2.5-25): a hand in a blind 192.3 → 360.8 s (+88%), a shop 83.8 → 204.0 s (+143%); on boards without one (the default set) +1% a hand in a blind and +7% a shop (156.6 of the 165 s budget), but I6XKKH65 a4-r8 +14% and BLZMQ7NJ a4-r10 +20% (shops without a copy joker, slower on every run: the pool's Blueprint and Brainstorm boards, scored with the copy moves and, on an order search's exact tie, again as the jokers rest; which part not measured). Copy boards are 271 of the owner's 6,535 saved states (2 of 53 runs) and 521 of the bot's 11,118 (24 of 281 runs). The slowest seen: 2BTAA2XK a7-r19 (Big Blind, Ante 7) 9 min 3 s against 4 min 38 s on the base; the shop judge on a bot's Ante 8 copy shop (BAVANG09-9 a8-r21) about 100 minutes an option at 12 trials a policy. No pick is meant to move: a cut that leaves every value bit for bit (the snapshot unchanged) costs only the timing and the snapshot.

Evidence added 2026-12-20. On 738e4ef, 2BTAA2XK a7-r20 hand 1791720787745 took 148 s unrestricted. A separate instrumented pass attributed about 397 million of 421 million board clones to `press_with`. After resolving the one-held-order issue under The Hook, test sharing discard effects only where card identity cannot matter. Use `tools/timing.py --states tools/timing-hook.txt` with both builds. At cd57f13 a **different** r20 hand (1791720764286) took 302 s and the r19 shop 291 s (665d931). These are separate examples, not evidence of a doubling.

Independent experiment: P6TPNC3T a8-r21 (Blueprint and Verdant Leaf, `--states tools/timing-leaf.txt`) took 57.8 s at 738e4ef. About 58% of sampled active stacks included `leaf_choice`. Test whether the fixed deals can be reused across changing hands while preserving the ordered cards, board effects, random draws, tie rules and floating-point addition order. Keep the sale policy and bot execution unchanged. For each experiment, verify unchanged depth and outputs on the affected cases and ordinary states. Neither the sample share nor the clone count establishes a speedup.

What it changes: the copy moves scored only where one can change the hand: a target the copy can't copy (the game's `blueprint_compat`, `data/game.json`) or one that gave the hand nothing on the row's own pass (no chips, mult, xmult, money or growth: the engine's trace of what each joker did) skipped; a copy's best target per hand type and cards held cached for the round where nothing the targets read has changed; the order search's orders sharing one scoring of each copy target. Measured first (a scratch counter: the share of a copy board's time in the copy moves, and how many targets each cut leaves), then cut only where the values stay bit for bit, or where a cut that moves values is judged by the history and shop checks on the copy boards (`BAV_HOLDS=j_blueprint,j_brainstorm`, the shop list gap 37 used). Test level 1: the snapshot, the timing (`tools/timing.py --states` on gap 37's copy list), and the checks only if values move. Leads from the outside review of 2026-12-14, not measured: the order search's tie-break scores each tied order as the jokers rest one at a time inside `best_of` (not in parallel), and it permutes a copy joker over every slot though `eval` moves it for each hand anyway.

## A joker's sale as a board step: Invisible Joker's copy in the row, its charge grown (gap 33's "Left", gap 36 (e))

Where: any (the parity tier: `Board::sell_joker`)

_In play: sell a charged Invisible Joker and the game puts a copy of one of your other jokers in its slot. For the antes ahead the advice still counts on a new joker there, or an empty slot; and it plans to sell one that isn't charged yet for room it won't free once it is._

_Found 2026-11-03 by "A charged Invisible Joker sold to make room makes none (gap 33)" and its review: a sale now counts the slots it frees as the game does (`Board::slots_freed_by_sale`: a Negative's slot gone, a charged Invisible Joker's copy takes one), but only as a count. The long run's let-go (`value.rs` `Fate`, `let_go_score`, `sold_now`) still puts a typical find in a charged Invisible's slot, or leaves it empty, where the game leaves a copy of one of your other jokers; and the engine never grows `invis_rounds` at a round's end (card.lua `Card:calculate_joker`, `end_of_round`), so the money's walk (`owned_in`, its shops ahead) and the let-go sell a 1/2 Invisible for room it won't free once charged. Labelled "not modelled" in the long run's assumptions. Rare (Invisible Joker on the board). Changes valuation (the long run, the money's walk) and the engine (`Board::sell_joker`, the round's end); slow checks._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 33 (its "Left") and gap 36 (e). card.lua `Card:calculate_joker` `selling_self`: the copy is `pseudorandom_element` over your other jokers (each 1/(n-1)), made only when `#G.jokers.cards <= card_limit` with the seller still in, a Negative's edition stripped (`copy_card`'s `strip_edition`), `invis_rounds` reset on the copy; a copy of a debuffed Negative joker keeps its `ability.queue_negative_removal` (common_events.lua `copy_card` copies the ability), so it carries no edition yet takes a slot of the limit with it when it leaves (card.lua `Card:remove`): read that flag wherever a joker's slot is said to go with it (`slots_freed_by_sale`, `without`, the projection's `negative(i)`); very rare, so only if the step reads the ability anyway. `Board::sell_joker` (engine/score.rs) is the sale step; `slots_freed_by_sale`, `sale_copies`, `sale_acts` are the facts it would replace.
```

Prompt:
```
1. Read docs/design.md gap 33 and 36 (e), `Board::sell_joker` and its callers, value.rs `Fate`/`let_go_score`/`sold_now`, and advise.rs `owned_in`.
2. Make a sale one engine step that returns the row it leaves (the copy as the game makes it, over each joker it could copy), and grow `invis_rounds` at the round's end; the let-go, `sold_now`, the walk's sales and the room checks read the row, not a count beside it.
3. Prove it per CLAUDE.md step 4 (`shop_charged_invisible_full_row`; a built board with a 1/2 Invisible a round from charged), reviewer, record (gap 33's "Left" gone), commit and push.

Done = no part of the advice gives a charged Invisible Joker's slot to anything but its copy, nor sells one for room it won't free once charged; Invisible's part of gap 36 (e) closed where the copy is valued. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The hands' times played valued (gap 18's rest)

Where: any

_In play: Supernova and Obelisk look at how often you've played each hand this run. Best play doesn't count that playing a hand now changes what they give you later._

Worth: Obelisk owned on 63 of the owner's 6,533 saved states (2 runs of 53, a lead of at most 1 play), Supernova on 277 (6 runs); on the main PC's bot folders, the advisor bot's own states, Obelisk on 20 (1 seed) and Supernova on 81 (5 seeds) (counted 2026-12-22); how far a pick moves: not measured (no per-play worth exists until the projection carries the counts).

_Amended 2026-12-22 by "Fix-forward after 8323e45" (left to this card's claim, whose text it is): the Worth's 81 Supernova states are `bot/`'s alone; every main-PC bot folder holds 155 of the advisor bot's on 5 seeds (`bot` 81, `bot-colab-parity` 14, `bot-eslt0025` 15, `bot-timo_850_g5` 45) and 15 of an LLM run's (`tools/find_saves.py owned:j_supernova`, 2026-12-22); docs/design.md gap 18's "6,298 saved states (2 runs of 52" and "none of the bot's 5,333" want the same refresh when this card writes that text._

_Amended 2026-12-22: the gap 8 card closed with nothing changed (docs/design-history.md H85), so the projection carrying the counts is this card's own first step: `project_as` copies the levels and `add_levels` keeps `played`, so every projected round starts from today's counts._

_The rest of "Counts a round moves that jokers read, valued (gap 18)" (cloud, 62f19d3, 7668358), put back behind its prerequisite. Yorick's count was built; this half was measured and not built (docs/design.md gap 18, "The deck isn't counted"). The growth runs carry the hands' times played, so Obelisk's worth by Ante 8 moves with the lead its board starts from (×2.4 at none, ×3.2 plain / ×5.9 played for at 14 plays), but every projected round starts from today's counts: read through the projection, a play's +1 is a lead every projected round starts from (lead 0 to 1 moves the value of losing Obelisk by 0.29 on one state, against about 0.07-0.12 for its ×0.4 reset), which would build leads at any price; read through the growth runs, one play is within their noise and costs a growth pass per candidate. Supernova's growth isn't projected at all (gap 8). The scratch measurement: the fixtures repo's `patches/gap18-counts-lead-2026-12-03.patch`._

Changes the advice (valuation: `LongRun`, the round's goals); test level 1: snapshot, the history check `BAV_HOLDS=j_obelisk,j_supernova`, `BAV_SAMPLE=0`, the shop check on the shops holding them.

Prompt:
```
1. Read docs/design.md gap 18 ("The deck isn't counted": the hands' times played) and gap 8, `LongRun::planet` (a planet's worth through the projection), `project_as`, `add_levels`, `sim::grown_over`.
2. First the projection carries the counts as its rounds move them (the amendment above). Diagnose with it before fixing (workflow step 2): on the owner's Obelisk and Supernova states, how far a play's count moves Best play's pick and the round's goals.
3. Fix: a play valued by the hands' times played it leaves as a planet is by its level, read through the projection (Supernova's Mult on that hand, Obelisk's lead), not a per-joker formula.
4. Prove it per CLAUDE.md step 4, gap 18 updated, commit with `valuation:` and push.

Done = a play's hands' times played counts by Ante 8 through the projection, or the numbers recorded in gap 18 showing it isn't worth it.
```

## What's left of gap 6: the last hand's reach estimates at one resolution

Where: any (saved shops and blinds, `tests/blind_odds.rs`, bot runs only if path B needs them)

_Moved up 2026-12-23 by the direction check: path A first, its step (a): a blind shown at 10-90% is won about 11 points more often than shown, on 81 of the bot's 287 boss selects and 44 of the owner's 263 logged blinds, so it says whether that misleads shops and skips. A measurement until a pick is shown to move._

_In play: a risky blind is won more often than the page says; why isn't known._

_Amended 2026-12-22 by "Blind odds at risk read low: shown 10-90%, 63% shown and 74% won" and the fix-forward on its reviews (docs/design.md gap 6, "Blinds at risk, 2026-12-22", has every figure). Two separate measurements: blinds shown at 10-90% are won 11.3 ± 4.2 points more often than shown (125 blinds, 51 seeds; standard errors by seed, centered), and on the 106 of them replayed the oracle wins 4.2 ± 0.6 of 100 simulated rounds more than this player (40 rounds a blind for the 15 under a boss that turns cards down). The second is not a share of the first. Best play won 8.5 ± 3.5 points more than this player on the 26 blinds it was replayed on (20 rounds each, on deals of its own), whose games lean 0.9 ± 13. Two leads, looked for after the fact and not diagnosed: the bosses that turn cards down (oracle +8.2 ± 2.0 on 15 blinds, The Fish and The Wheel most, against +3.5 on the rest), and Blackboard (Best play +19 of 100 on 5 blinds of two seeds, mostly at The Psychic; the oracle nothing on the same rounds, +8.5 on all 8 with it held). The tool: `crates/core/tests/blind_odds.rs`; the blinds, outputs and scripts: the fixtures repo's `patches/gap6-blinds-at-risk-2026-12-22/`._

_Found 2026-12-02 by "Simulated player: held_1h3d's loss since the last hand is weighed by reaching the score (gap 6)" (cloud, d0f7636 and 43f76ac) and its reviews._

Worth: the at-risk leads (2026-12-22): 81 of the bot's 287 boss selects (11 of the 81 and 40 of the 287 in LLM runs) and 44 of the owner's 263 logged blinds are shown at 10-90%, where the chance reads about 11 points low; of the 106 replayed, 15 are under a boss that turns cards down and 8 hold Blackboard (owned in 927 of the owner's saved states and 428 of the bot's, on 6 seeds each). How far a pick moves when the chance reads right: not measured. The last hand's resolution: 2,766 of the owner's 6,296 saved states as counted by 2026-12-21 (44%, 24 of 52 runs) hold a board whose score reads held cards (mostly Steel cards), so every round their analysis simulates has such a last hand; 35 of the 88 saved last hands with a discard left are on one. How far what is left moves a pick there: on the bench the boards whose only reader is Steel cards lean slightly lower with 16 draws (enhanced_1h3d −0.3 ± 0.1, trousers_goad_1h3d and enhanced_hook_1h3d −0.1) and a points floor (dropped) took them to +0.3 to +0.4: about that much a one-hand round there; on the owner's saves the commit it comes from moved no Best play pick of 134 blind states and no shop top of 144.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 6, paragraph "The round's last hand, 2026-10-29" and its "held_1h3d's −2.7, located" part; the register row `HELD_DRAWS_LAST` (the floor tried and dropped there). On the round's last hand (sim.rs `policy_core`, `reach`), three reach estimates meet at three resolutions: a plan's completions on 16 held draws (`aim_score`), playing now on 8 rolls (`play_reach`), the hand a dig leaves on 4 draws with its average then checked against the score needed (`left_after`, `reached`), not each draw's reach. On a board with random effects that reads held cards a plan takes one roll a held draw (16), playing now 8. enhanced_1h3d lost 0.3 ± 0.1 with 16 draws (at 32 too): plans that read 0 on 4 draws, and went to points, are chased on small chances whose reach leaves out the held cards a later dig gathers. A floor under which every chase is weighed in points (1/16 of the score needed) offset it and was reverted (no test pinned it, and its gate `score::held_read` also holds for Reserved Parking, money only, and one Steel card in the pile, where its every-board losses would show: straight_easy_1h3d −1.9). `held_read` holding for Reserved Parking also makes those boards pay for 16 held draws that change nothing. The last hand's fallback discard is still unvalued. The policy's estimates of decisions asked (`policy_estimates`, used by `decide_unseen`'s face-down choice) have no points fallback, so they and the decision part on such hands. The held draws are gated on `score::held_read`, which also holds for Reserved Parking (money only): 16 draws there change nothing a score reads but cost, and on random boards a completion takes 16 rolls in place of 8 (split `held_individual` into score and money answers in the engine). An isolated `decide_cards` call didn't reproduce one logged round decision until the board's hands/discards/deck count were set (the test `the_last_hand_keeps_a_two_pair_whose_full_house_reaches_with_the_cards_held` sets them).
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, `tools/status.py`, docs/owner-view.md, gap 6's paragraph and the register row above.
2. The at-risk blinds first (the amendment of 2026-12-22). Choose one path, and say why in one line:
   - Path A, what it moves first (recommended: no pick is known to move, and path B may well end undecided). (a) Measure whether 10-90% blind odds read 5 to 11 points higher move a shop's top pick or a skip-or-play verdict, on saved shops and blind selects that show such a blind (a scratch build that raises the chance; states and seeds counted). When next to nothing moves, record that in gap 6, scoped: a uniform raise tests only a chance read low the same everywhere (overall pessimism, as in the economy, rerolls and skips), not a chance read low on one board and not another (a simulated player's blind spot for a mechanic, such as the Blackboard lead), which it can't rule out; then go to step 3. (b) When picks move, diagnose the two leads on paired deals: the simulated player's moves beside Best play's (`BAV_TRACE` prints Best play's only), the rounds one wins and the other loses (BAVANG10-9 a6-r15 and BAVANG10-10 a6-r17 for Blackboard, and other cards worth holding), the decisions the oracle takes over under The Fish and The Wheel (gap 25 (a) has what was tried). `blind_odds_best_play` serves for paired simulated gaps on the advisor bot's blinds, no more: it can't say why the games were won.
   - Path B, the cause of the 11 points. First say what could tell the causes apart: the outcomes are one win or loss a blind, from three kinds of player (70 the advisor bot's, 25 the owner's, 11 of LLM runs on one seed), and their standard error is 4.6 points over all 106 (by seed). Then carry growing jokers and held consumables in `best_play_round` (`Carried::set` refuses both), and say how each boss it refuses would be played or that it stays out. Of the 80 blinds left out, 9 can be carried as it is and weren't played (BAVANG02-9 a2-r5, BAVANG11-9 a3-r7, BAVANG17-9 a3-r6, BAVANG17-10 a3-r8, BAVANG09-11 a7-r20, BAVANG02 a3-r4, 9UNV6SQ3 a2-r4 and a2-r6, FP6QM8BX a1-r2), 25 are under such a boss (3.7 of the 80's 11.4 wins more than expected); some of the other 55 hold what no simulated round makes or uses (Judgement, The Fool, 8 Ball, Superposition, Madness). Report what is left for each group left out on its own, and end with a verdict: the cause, or not enough evidence and how many blinds would be.
   Before building a rule on either path (the cards held shaped for what the score reads, not one joker), say what it can win and what it costs in time. Judge it on the bench and on boards the leads weren't picked from, or at least another `BAV_SEED`.
3. Then, or if those come to nothing, diagnose before fixing (CLAUDE.md workflow): one budget for the last hand's three reach estimates (or held cards scored exactly over the pile's kinds), `left_after` by each draw's reach, and the reach of a completion counting the held cards a later dig gathers. Measure on the player bench (20,000 rounds a board, paired; BAV_WINS_OUT/BAV_WINS_BEFORE) whether it moves the held-card boards and closes enhanced_1h3d's −0.3, with a `decide_cards` test from a logged enhanced_1h3d last hand. No hand-set floor.
4. Prove it with CLAUDE.md step 4, the reviewer, update gap 6 and the register, commit with the `simulated player:` prefix and push.

Done = path A's measure of what the odds move recorded in gap 6, with the leads fixed or recorded as not worth it, or path B's verdict (the cause, or not enough evidence); and one resolution for the last hand's reach estimates and enhanced_1h3d's −0.3 closed, or measured and recorded there as not worth it.
```

## A check's before-side reused when its code was already run

Where: any (tools and the checks' test files; two cloud VMs or a VM and the main PC for the byte comparison)

_Moved up 2026-12-23 by the direction check: with this many sessions at once, each replays the same base for its before side, and four of the cards finished on 2026-12-22 and 23 spent 10 to 19 hours in checks. Start with (b): whether two cloud VMs write the same snapshot of one commit, byte for byte; then a shared place for them in the fixtures repo._

_Found 2026-11-14 by "The history check and the snapshot on just the states a change can reach" (9a61813), from its review: with the history check filtered to a change's reach, the snapshot in full (every fixture, both sides) is now most of a filtered change's wait, about 16 minutes a side on the main PC (two runs, 1006 s and 952 s, 2026-11-14, under load). Its before, and the history check's (15-30 minutes a side), are replayed in a worktree of the base each time, though chats that start from the same base, or a chat redoing its after on code that didn't change, run the same code on the same states. Changes the checks (tools), not the advice._

Worth: up to one side of the snapshot (about 16 minutes) and of the history check per advice change whose base another run already covered on this machine; how often that happens is not measured (this PC's checks log holds only today's runs, nearly all of them the finding card's own proofs).

_Amended 2026-11-29 (the Windows laptop, "A judge that plays a blind's line on through The Pillar"): two cases the card doesn't cover. (a) A commit that changes no advice (its snapshot identical, said in its message) still voids every other chat's before on the files it touches; such a before could stay valid across it. (b) Across machines: the main PC's after of a commit is the next chat's before on every machine, and the Windows laptop redid it (the snapshot at 277ce8d, about 1.8 hours there, 4x the main PC's time). Never measured: whether two machines (Linux and Windows builds) write byte-identical snapshots of one commit (`f64::ln`/`exp` come from each platform's math library); measure that first (this laptop's before at 277ce8d, `%TEMP%av-pillar-before`, against the main PC's after of the same commit if it's still there), then a shared place for an after (the fixtures repo, or the main PC's Syncthing data folder). Worth (b): about 1.8 hours of the Windows laptop's per advice change whose base the main PC proved._

Background:
```
balatro-advisor (Rust, this folder). Every check logs its start and end, with the library's input hash (`BAV_SOURCE`), the commit and its settings, to `balatro-advisor-checks.tsv` in the temp folder (`crates/core/tests/common/stamp.rs`); `tools/checks.py` reads it. The snapshot writes into `BAV_SNAPSHOT_DIR`, the history picks into `BAV_PICKS`. What a check reads as it runs (the fixtures, the history) isn't stamped.
```

Prompt:
```
1. Read `stamp.rs`, `source_hash.rs`, `tools/checks.py`, `replay.rs` `snapshot`, `history_picks.rs`, and CLAUDE.md step 4. Count, over this machine's checks log since the card was found, the before runs on an input hash and settings another finished run already had.
2. If they're worth it: a finished run's output kept by its input hash, its test sources' hash, its settings and a hash of what it read (the fixtures' or the sampled states' names and sizes), in one folder under the data folder; a `tools/` command that copies a kept before into a new folder when all of these match, and says why not when one doesn't. Never reuse across machines or on a fixture changed since.
3. Try it on one before run twice; CLAUDE.md step 4 points at it. Commit and push.

Done = a before already run on this machine isn't run again, and nothing reused differs from a fresh run. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The shop judge commits full-row Judgement/Wraith/Soul sales instead of peeking

Where: any (shop judge tests only, no live game needed)

_Moved up 2026-12-23 by the direction check: the shop judge decides whether every shop card below was right, and it can't score the full-row Judgement, Wraith and Soul picks, the last batch's most common refusal (Judgement picked with no free slot in 6 of 25 runs). Take the next card, "Fix-forward after 240471b", in the same claim._

_Amended 2026-12-22 by the fix-forward after 68fcaa5: one of these three into a full row that no sale can free is no longer played (`Judge::cant_use`); the peeking below is as it was._

_Found 2026-12-20 while landing "The bot makes room for Judgement and uses The Emperor" (`a8cc104`): `crates/core/tests/shop_playon.rs` `place()` still handles full-row created jokers (`c_judgement`, `c_wraith`, `c_soul`) by peeking at the random joker and swapping only `if a > cur`, instead of committing to selling one slot-freeing joker before seeing the roll (`card.lua:1557-1562`) and wiping cash including sale proceeds to `$0` on `c_wraith` (`card.lua:1462`). In addition, `shop_picks.rs` emits `tarot:<key>:<cost>` without the committed sale identity and records rank-1 across all options even on open pack screens (where an underlying shop action like `reroll` or `Arcana Pack` is unactionable on the pack screen). As a result, `shop_judge` overstates full-row Judgement/Wraith/Soul on strong boards and could not score the 15 full-row creator moves in `a8cc104`'s 103-state targeted shop check._

Worth: 52 full-row Judgement states across 2,802 owner-history shop/pack states and 73–75 across saved bot shops; blocks `shop_judge` from scoring full-row Judgement/Wraith/Soul valuation changes (15 of 16 targeted moves in `a8cc104`). How far it moves a judge verdict on strong boards: not measured. In the 412d099 batch 4 of 25 runs sold a joker for one: Judgement in BAVANG09 and 17, Wraith in BAVANG04 and 16; a Soul was ranked under Death once (BAVANG03).

What it changes: `tests/shop_playon.rs` and `tests/shop_picks.rs` only (no advice or bot change): carry committed-sale identity into the judge input, commit the slot-freeing sale before rolling the created joker in `place()` (matching `card.lua:1557-1562`), drop any `c_wraith` sale proceeds when cash zeroes (`card.lua:1462`), keep a dud sellable for its sell value if it loses to the post-sale board, and filter open-pack judge picks to actionable pack choices. Test level: unit test in `shop_playon.rs` plus `shop_judge` on `a8cc104`'s moved full-row Judgement/Wraith/Soul states.

Also there (found 2026-12-22 fixing a8cc104 forward):

- The judge's packs (`deal`) turn a card into The Soul (Arcana and Spectral packs) or Black Hole (Spectral) 0.3% of the time, as the game does, but take each card's value from the one analysis at the start (`Judge::tarot`), which now values those two only where they're on offer or held (`advise.rs` `tarot_values`), so neither is ever picked. The analysis the judge reads has to value every card `deal` can give.
- The states to judge once it can: the 16 of the 103 full-row ones that moved between b31703f and a8cc104, the same with 99e2c86's change on 7900249 (the packs' lists have changed since, 295eb3a and 9aa1710: take today's picks). 12 leave Judgement for another pick, 2 go to The Soul or Wraith, 1 to Judgement (99e2c86's message has the direction wrong: "15 of them to"). The sixteenth, 545MMUWQ a5-r14's Temperance -> The Fool, isn't a creator's: The Fool copies The Wheel of Fortune, whose score against the next ante's boss (about 55%, your board's 50%) it showed as your board's before a8cc104.

## Fix-forward after 240471b: the shop judge's last illegal uses, and two comparisons that aren't choices (gap 32)

Where: any (`crates/core/tests/shop_playon.rs`, `crates/core/tests/shop_picks.rs`; items 4 and 5 also a line each in `crates/core/src/advise.rs`)

_Moved up 2026-12-23 by the direction check: the same two test files as the card above, best done in one go with it. Not beside it in another chat._

_In play: nothing today. It keeps the judge, which says whether a change of the shop advice was better, from counting what a player can't do or wouldn't notice._

_Parked 2026-12-23 by the three-provider review of 3d949d4 and 240471b (reports: `~/.local/share/balatro-advisor/reviews/2026-12-23-1620-240471b-gap32-*.md`). What that work set out to fix holds; these are what it left. Same code as "The shop judge commits full-row Judgement/Wraith/Soul sales instead of peeking" above: best done in one go with it._

Worth: small. Of 10,055 saved shop and pack states (321 run folders, 2026-12-23), 58 are a Buffoon, Celestial or Standard pack with a held card that needs a hand (item 2; 18 folders, of 1,537 such packs). None has Immolate held where no hand is dealt or sold in the shop (item 1), and none holds a Negative consumable (item 5). Item 3 needs a base from an 11-hour window of 2026-12-22, item 4 a hand of one card: not counted. No verdict already recorded is known to change.

What's wrong (lines at 240471b; 1, 4 and 5 reproduced with a scratch test, 2 and 3 read off the task's own logs):
1. A held card that needs a hand is played after the option's steps (`Judge::as_usable`, shop_playon.rs:577) but before the rest of the same shop (`Visit::Rest`, :1584). Immolate's $20 (:754) can so pay for jokers and rerolls in a shop you've left by the time you can use it; one bought (`tarot:c_immolate`) the same. Pay it once this shop is done, before the next blind's cash. Whether the rest of the shop is picked knowing the card's change to your deck is a modelling choice: a player would know; say which in the module's doc. Test: $0, a $5 reroll, Immolate held: nothing bought or rerolled with its money.
2. Under a pack that deals no hand, using such a card and holding it are the same act: it waits for a blind. The judge still plays "use it in a blind" against "never use it" (892GTHNB a5-r11's Magician) and would count a move between the two rows as better or worse. In the held cards' list on those packs give it no judged option, with the reason said (`shop_picks::judge_option`): the card 3d949d4 finished had asked for such uses to be declined. An Arcana or Spectral pack saved before its hand is dealt does deal one (`Screen::deals_hand`): not among these. On the shop's own screen, where it stands among the shop's rows, it stays judged against a buy or a reroll, but a move between it and leaving is the same non-choice as on those packs (you leave holding the card either way) and isn't to count (added 2026-12-23: Neon's challenge to the frame reached this far, and the review's answer had left it out).
3. For code from 9f586b8 to 9aa1710 the judge can't tell whether a tag pack's held list was led by the skip or by a card, plays it as the skip and counts the difference: `emperor_charm` a2-r3, where The Empress led on both sides, reads "1 better, +0.022" (judge3.log in the task's evidence). Make such a list not judged, and drop what only words it (`STAND_IN`'s use in `side`, `Side::shown` for it, "the skip or, told from nothing, X"). Keep `nothing_there` and `fill_unseen`: the missing list and the money-card guard are right.
4. Familiar, Grim, Incantation and Immolate need more than one card in hand (card.lua `Card:can_use_consumeable`, `#G.hand.cards > 1`). `spectral_value` (advise.rs:7442) asks that of Sigil and Ouija only, so with one card in hand the advice values the other four and the judge plays them. Ask it of all six there; the judge then follows.
5. A Negative consumable (Perkeo's) takes its slot with it when used (card.lua `Card:remove_from_deck`). `Judge::free_slots` (shop_playon.rs:564) counts the slot free: 3 held in 3 with one Negative, that one used, and The Fool is played where the game has 2 in 2. `advise.rs` `emperor_makes` (:1365) has the same slip for a held Negative Emperor; `value.rs` `consumable_slots` already leaves the Negatives out.

Test level 1: `cargo test` with a test for each item, clippy, and the snapshot (expected: nothing moves). No history or shop check unless it does.

Done = the five fixed or, for one not worth its code, said in the module's doc; docs/design.md gap 32's paragraph on legal uses matches; committed and pushed.

## What's left of gap 32

Where: any (the owner's and the bot's saved shops, packs and blind selects)

_Moved up 2026-12-23 by the direction check: the owner's highest-rated gap, and since d816bc2 the bot buys and holds shop tarots, so a held card is weighed wrongly more often. (c) first, then (g), then (a)._

_Found 2026-11-14 by "An open pack's "skip" loses its ties when skipping keeps nothing (gap 32)" (d2f5ef7): an open pack's skip no longer wins its ties: the pack's picks worth more by value go above it, the best estimate leading where skipping keeps nothing. Left, in docs/design.md gap 32's "Not done": the owner's addition, a joker picked from a Buffoon pack only to sell it at once (a free slot, not eternal), isn't an option of its own, so a pick whose kept value is below the skip (a rental's $3 a round, a joker that hurts the board) is ranked by keeping it, never by its sale. Also left: an eternal pick takes a free slot for good, which skipping keeps, yet goes above the skip on a tie when worth more by value (`rank_options` doesn't see an option's stickers; none of the 28 picks the tie rule lifted above the skip in 39 sampled packs is eternal, while 58 of the owner's 102 Buffoon packs hold an eternal); a pick that sells a joker whose value isn't simulated (Cartomancer) to make room goes above the skip on a tie when worth more, though skipping keeps that joker, unmeasured, which D8 would keep (fixture burglar_banner_no_discards: Jolly Joker for Cartomancer, its first option unmoved; none of the 28 lifted picks in the 39 states); a pick valued below the skip by noise alone where a pick can't lower a score (a planet's level) still lists the skip first, a valuation question (0 of 9 sampled Planet packs); and, both unseen in the owner's states, a pack's copy of a tarot you hold shares the held one's target search, which keeps "no target" on a tie (0 of 347 Tarot and Spectral pack states), and a shop joker of the same kind as a pack's is labelled a pick (`from_pack` by key, 0 of 102 Buffoon pack states). Changes the open pack's options (`analyze_as_given`, the "pick" options of a Buffoon pack) and the noise stage's place for them; level 1._

_Amended 2026-12-22 by "An open pack's screen: a shop item ranked among the pack's picks" (9f586b8) and the fix-forward after 295eb3a: the picks, the cards you hold and the shop behind the pack are three lists, each against doing nothing there; a held card has a table of its own on the page (above the picks where a hand is dealt); a tag's pack and a shop bought empty are told apart. Left, the most worth first: (c), (g), (a). (a) what stands beside the pack is valued on your board and money without the pick, so a joker picked into your last free slot isn't weighed against the shop's joker that wants it (the shop is ranked again once the pack closes, but the pick is made by then), and a pick that changes your money (The Hermit, Temperance and Immolate paying, Wraith taking it all) doesn't change what the shop's rows can afford. Worth: 4 of the owner's 459 saved open packs (3 of 49 seeds) are a Buffoon pack with one free slot and a joker in the shop you can pay for, how far the pick moves there not measured; the task's review counted 13 such screens on the bot's and LLM runs (each run's own build), and 5 where The Hermit led with a shop item marked unaffordable (4 of the bot's, 1 of the owner's); Temperance, Immolate and Wraith not counted. (b) selling a joker is an option only once the pack closes; not measured. (c) on the shop's own screen a held card is still told from leaving the shop, not from holding it, so one worth nothing reads as worth the rest of the shop, and there the bot acts on it (`tools/botrun.py` `take` uses a held card that clears leaving; beside a pack it never uses one): BAVANG24-14 a7-r20-093's Mars, ×1.00 by Ante 8, is the first option of the whole shop, its survival in the ranking the reroll's own (0.1007, leaving 0.0267), and BAVANG09-10 a7-r17-105's Venus clears leaving (0.1420 against 0.1342), half of that by staying (the task's review read holding there at 0.1382, and Venus not clear of it). At a blind select a held card stands alone, with nothing to tell it from (BAVANG14-7 a5-r12-045's Judgement). 565 saved shop screens of 7,676 hold a card and, by the review's count, 145 blind selects; how often a first option moves not measured (the review's rough read of the bot's stored advice: 8 of 231 held cards worth nothing clear leaving, in 2 runs; using a free planet costs little). (d) the shop judge plays a joker bought into a full row with a sale of its own choosing where the option names none, and a perishable joker on offer as one that doesn't perish. (e) a held Planet X, Ceres or Eris before its hand was played has no row and isn't said not modelled (`offered_planets`; no saved screen holds one). (f) the bot neither uses a held card before a pack's pick nor writes it to `not_followed` (the item on it in "Fix-forward after a8cc104" is reworded). (g) "hold X" is worth never using the card (its row says so; a Hermit or Temperance is held to a shop ahead): a card that goes on cards isn't weighed as used now against its best on a later hand, as a blind weighs it (`KEEP_NOTE`), so the lean is to use it now; not measured. Also: docs/design.md gap 17 still says shop_picks writes a joker from an open pack as not judged (true until 9f586b8; the section was another chat's claim then)._

Worth: in 9 sampled Buffoon pack states of the owner's (of 102; the other 93 not counted), one pick in a free slot is clearly below the skip (Banner, a rental: sells for $1), and there the first option, Blue Joker, is found better anyway: 0 first options moved. A sale's money is $1-4 for most pack jokers, inside the floor's own noise; how often a pick is clearly below the skip on the bot's boards (full rows, rentals) is not measured.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 32 ("Not done"), the valuation row's sale and the register "Shop ranking"; advise.rs the Buffoon pack's offers ("Shop jokers (and an open Buffoon pack)"), `rank_options`, and a Mega pack's second pick, already valued as at least taken and sold ("A Mega pack's second pick is worth at least its sell value"); tools/botrun.py `open_pack`, `sell_joker`; advise/value.rs `sell_value`, `floor_for`. card.lua `Card:set_cost` (sell value), `Card:can_sell_card`.
```

Prompt:
```
1. Read gap 32 and the code above. On the owner's Buffoon pack states (and the bot's, `BAV_HISTORY` at its shops folder), count the picks in a free slot that are clearly below the skip, by what sinks them (rental, a joker that hurts the board, a debuff).
2. If any first option or tie would move, add "pick X and sell it" as a pack option (its value the skip's board plus the sale's money, `sell_value`), only where the slot is free and the joker can be sold (not eternal), valued as the Mega pack's second pick already is; otherwise record the count in gap 32, leave this option out and go on to step 3, worth more than it. The bot follows the new option only once `open_pack` takes it and sells (else its `not_followed` names it: an After: card for the bot).
3. (c) of the amendment: what keeps you where you are is told from staying, whatever the screen (`Stay::In`, no price). Capture its two shop saves and the blind select as fixtures; on the saved shop screens and blind selects with a held card, count those where the held card clears leaving but not a "hold" row valued as staying (what the open pack's list has since the fix-forward), and how often it's the first option; give both screens the row, and the bot's `take` with it. Seen 2026-12-23 in the bots' stored advice, as each run's own build ranked it: of about 2,730 shop screens, 29 list a held card that can only be used in a blind; it clears leaving on 12 (5 runs) and is the shop's first option on 6 (3 runs), so the page's top line is something you can't do there (BAVANG18-10 a4-r11-041: Justice 0.247 over leaving's 0.066).
   (g): on those and the saved Tarot packs, value holding a card that goes on cards as the blind does (its best on the hands to come), where a first option moves.
4. (a): on the saved Buffoon packs with one free slot and a joker you can pay for behind them, and those where the pick changes your money, value the pick with the shop's best buy after it, and the shop's rows after the pick that leads; keep it only where a first option moves. (b) and (d) only if 3 or 4 meets them.
5. Prove it per CLAUDE.md step 4, reviewer, record (gap 32), commit and push.

Done = a Buffoon pack pick whose sale beats keeping it shows as "pick and sell", or gap 32 says why it never moves a pick; (a), (c) and (g) fixed or their counts in gap 32.
```

## Does keeping a slot open repay the survival it costs? The eternal slot's charge over whole runs (gap 27)

Where: any (bot runs; step 1 needs only the code and the saved games)

_Moved up 2026-12-23 by the direction check: the owner parked it for a direction check to weigh against the other bot-run work, and cloud sessions can play the bot now. The bot took 45 eternals on 20 of 56b00e3's 25 seeds. Its pairs run on two builds of their own, so no other card's change gets into them. Step 1, then step 2's screen, before any run._

_Replaces "The eternal slot's charge read over whole runs, and the game facts it rests on" (6bf73cf). From the three-provider review (Codex Astra host, Opus, Gemini Neon) of 4a5da82~1..6bf73cf, fixtures 2e674b0~1..932771c, kept in the fixtures repo at `reviews/2026-12-12-1023-an-eternal-s-slot-valued-as-what-the-run-gives-up-for-good-*.md` (e09a841; F1-F10 are its synthesis's findings, line numbers at 6bf73cf). Parked by the owner, 2026-12-12: the charge stays provisionally (the review found no high-severity fault in how it runs; F2 and F5 are medium errors in its calibration's description and its measurement's reach), and the next direction check weighs this against the other bot-run work. F1: the old card's comparison against bench-gold-56b00e3 can't isolate the charge (a new batch also crosses 6b33058 and 4fa069a, and a voucher or money choice can fork a run first), and `tools/botcheck.py` stops after five changed seeds or before a seed past 50 minutes (BAVANG10 alone originally took about 69 analysis minutes). Its game-source questions are answered (functions/common_events.lua `create_card`, game.lua's stake modifiers, tag.lua, `copy_card`): from stake 4 a shop's or a pack's joker is dealt eternal when its roll is over 0.7 (30%, eternal-compatible jokers only), perishable from stake 7 in the 0.4-0.7 band of the same roll (never both), rental from stake 8 on a roll of its own; the Rare and Uncommon Tags make their joker in the shop's area, so it can be eternal, and the Buffoon Tag opens a pack, whose jokers roll too; a copy (Ankh, Invisible Joker) keeps the sticker. What follows for the pool, the tags and the copies is in "What's left of gap 27's eternal slot"._

Worth: the shop judge (to the next ante's boss) on 7 moved picks: 0 better, 5 within two standard errors, 2 worse (RB51DNGQ a3-r6's pair → Green Joker alone −0.175 ± 0.060, BAVANG17 a1-r2's Joker Stencil → leaving −0.090 ± 0.022), −0.248 summed; 4 open-pack moves unjudged. In the 56b00e3 benchmark (25 runs) the bot took 45 eternals on 20 seeds, 42 ranked first, 9 of those estimated to fall from first on the charge; with the shop check's moved takes, 7 seeds: BAVANG10, 11, 13, 17, 18, 19, 22. (F7: two of the seven takes the original card cited at 0e95d7f, BAVANG04 a3-r6 Bootstraps and BAVANG25 a5-r10 Abstract Joker, were unaffordable; the 56b00e3 count stands.) Whether the charge wins or loses runs, and whether it is too strong (`ANTE8_SLOTS` 1.3, 1.8; the antes-left scale) or pays past the judge, is unmeasured.

What it changes: no decision until step 3 (step 1 changes notes, labels and docs only); it settles whether 4a5da82 stays, is eased or is reverted.
1. First correct what the review found, and keep per-state manifests, ranked options (ties and sales included), judge trials and build hashes. F2: the calibration sample is the first saved shop at each run's highest sampled ante, not the last (docs/design.md ~5164-71 and value.rs ~351-361 say last); the held jokers change by the last shop in 5 of the 13 runs. Restate it and measure the medians on the first and the last visit, with at most one eternal, with Negatives' sales left out, and with and without the selected-shop and disposal assumptions, before calling `ANTE8_SLOTS` calibrated; count how often the second slot's value actually changes a decision. F3: the charge's ratio compares keeping with the best disposal (proceeds and the empty slot), a buy counts price and rent and may use a sold-board denominator, and the sellable fallback is `floor_for`, not necessarily 1: label the proxy for what it is. F4: maximising two assignments of single values proves only that the factor's order doesn't matter, not the pair's joint board (advise.rs ~4844-54, 4966-68, 5010; design ~5161-62): narrow the claim and measure the charge on real pair boards. F5: the measurement counted Negatives as extra slots and one offered joker, so a pair of eternals bought with no eternal held (8I93CDBG 1792331580427: $7, two jokers held, neither eternal; Photograph and Credit Card on offer eternal at $5 and $1) and Negative shops were missed: recheck them, by effective edition. F6: design ~5219-29 still says the advice won't buy The Tribe after Green Joker on its own path; the next click there is unknown. F8: at an ante's last shop the charge still counts half an ante with no shop left (value.rs ~375-77, 2630-33; gap 13). F9: below a ratio of 1 the note (advise.rs ~4256) reads as keeping r/W of the value; explain the two regions in its tooltip. F10: a plain eternal with a pending Negative from a tag shows the note though its effective edition exempts it (save.rs ~657-58, 822-39; engine/joker.rs ~331-37; advise.rs ~4235).
2. Screen both sides at the same saved moments on the seven seeds (BAVANG17 first for a second eternal, BAVANG11 for a third in an open pack), each seed's first actionable difference confirmed, not cut by the default reanalysis limit. Then run pairs that differ only in the charge: one later build with the charge switched off and on, or 955d501 against 4a5da82, with the same bot, game, profile, advisor seed, work budget and settings, their identical starts checked (from the same seed if the harness can't branch from a save). Count losses before the later chance; log what the bot bought and refused. RB51DNGQ a3-r6 on its own: the Green Joker board with Half Joker kept against the pair, capturing the next advice (the bot's shop loop reanalyses after each buy, botrun.py ~694-736 and `take` ~789-803, so a pair result needs both steps forced in a controlled play-on, or waits for "The bot buys both jokers of a pair").
3. For each confirmed split, follow both choices to the win boss, the continuation policy fixed when testing the first choice (told apart from a policy-wide on/off comparison; the later offers in old saves are leads only, never the estimate): next-boss survival, stronger buys the open slot made possible, money and sales given up, ante reached, wins; each seed counted once; a weaker second-slot arm only on seeds where it decides differently. Repeated early losses not repaid say the charge is too strong; upgrades through the kept slot with a later survival or win edge that covers the early losses say it pays. Add seeds when the outcomes don't separate the two: no fixed seven-seed result guarantees the power.

Test level 3, after step 2's level-1 screen. Done = the matched decisions, exclusions, per-seed outcomes and their uncertainty written in gap 27, and the charge kept, eased or reverted only as far as they support; otherwise marked provisional with the open comparison named.

## Gap 27's deck half: tarots that build toward a hand, valued by where the deck is heading

Where: any (bot runs for the proof)

_Moved up 2026-12-23 by the direction check: what it waited for is done (the bot buys shop tarots that go on cards, d816bc2). The owner takes such a card in 80 of the 232 pack picks that offer one and the advice often ranks it lower. Not beside "The hands' times played valued" (the projection); measure what it can be worth before building._

_In play: one Death or Strength looks like nothing much, though a few of them together make the deck._

_Found 2026-12-21 by "Tarots and spectrals that shape the deck toward one hand: the owner's picks against the advice's": docs/design.md gap 27, "Counted against the owner 2026-12-21". Amended 2026-12-22: not a lead about Straight decks (there: why that split doesn't hold up), and moved below the card it waits on._

Worth: by Ante 8 not measured, and that is all this card is about. What is known: the owner took such a card in 80 of the 232 pack picks that offered one; 34 read more than 3% under the advice's best, 26 of them where skipping ranks 0.05 or more, 9% short at the median (part of it luck: gap 7). Through the next ante's boss the advice's leader mostly does better.

What's wrong: each deck change is valued alone, on the deck as it is. The change: gap 27's general fix, the projection drawing the deck changes the run is likely to find (tarots, spectrals, Standard pack cards at their odds).

Proof: the shop judge stops before the effect shows, so whole runs, on the seeds where the change moves the bot's picks. What the bot must act on first: it picks a pack's tarot or spectral that goes on cards, on the cards the advice names, but leaves a shop's (`tools/botrun.py` `why_not_tarot`), and the projection's finds come from shops too: the card in the `After:` line.

## A joker made or picked for free read at the price a shop asks for it (Judgement, Wraith, Buffoon packs, the joker tags)

Where: any (the snapshot, `shop_picks` and the shop judge on saved states)

_Moved up 2026-12-23 by the direction check: it reaches most shops (every Buffoon pack), always reading them too low. First measure how far it moves Buffoon packs, the number missing so far. Not beside "What's left of gap 21" (the tags' jokers)._

_Found 2026-12-21 by a8cc104's outside review (Astra's finding 2) and measured while fixing it forward: the joker pool's By Ante 8 (`long_mult`) is each joker bought at its shop price, and every reader of a joker you don't pay for uses it: Judgement and Wraith in a free slot and on a full row (`build_row_pool`), a Buffoon pack's draws (`long_draw`, the pack's own price charged on top), the Rare, Uncommon and Buffoon Tags (`take`), and since 2026-12-23 the edition Tags (`take`, at the shop's rarity odds). The Soul's Legendaries are read at $0. Said in the output for full-row creators (`ROW_SALE_NOTE`)._

Worth: on 7 of the 103 full-row creator states (the fastest to analyse, not a random sample), free against priced moved Judgement's By Ante 8 by +0.1%, +0.2%, +0.7%, +0.8%, +2.7%, +3.3% and +15% (BAVANG08-11 a4-r6, $16); under the ranking's square root about half that. Buffoon packs, on most shops, not measured. Reads these options low, never high.

What it changes: the advice (valuation). One pool of By Ante 8 values at $0 beside the priced one, read by every option whose joker is free, never one of them alone (Judgement would gain on a Buffoon pack on the same screen). It costs a projection of each pool joker (0.7-2.3 s a shop measured on the full-row ones): made only where a reader is on screen, timed. Test level 1, with the shop check on the 144 shops (most hold a Buffoon pack).

## What's left of gap 10: Standard packs against the owner's, and one pack valuation

Where: any (the owner's saved shops)

_Moved up 2026-12-23 by the direction check: the owner opened 93 of the 238 Standard packs offered, the advice ranks one clear of keeping the money in none of the 12 fixtures offering one: a place where a better player and the advice part. Step 1 is a measurement._

_Found 2026-11-23 by "A Standard pack in the shop is an option: valued, or shown as not valued" (a9dc446). Every Standard pack in the shop is now an option, valued by its best card by Ante 8 or skipping it (docs/design.md gap 10). Left there: (a) whether that reads them low: the owner opened 93 of the 238 offered, while the advice ranks one clear of keeping the money in none of the 12 fixtures offering one (above leaving but tied in 5), and the register's known errors read low (a card's modifiers not added together, its rank and suit averaged); (b) `Spending` (the money past the cap) counts a Standard pack as 0 (the register's row; "What's left of gap 36 (a)" item (a) also reads `Spending`: whichever runs first takes it); (c) the Standard Tag's pack isn't valued; (d) one pack valuation for shop packs, tags and the open pack (a tag's pack still has its size in code); (e) Hone's and Glow Up's own value counts the editions of shop jokers only, not those of a Standard pack's cards. Changes valuation._

Worth: (a) 238 of the owner's 540 shop visits offer a Standard pack; how often the advice agrees with the owner's opening it: not measured, step 1 measures it. (b)-(e): not measured.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 10 and the register rows "A shop's Standard Pack" and "Spending"; advise.rs `standard_odds`, `standard_pack_kinds`, `standard_pack_draws`, `best_of_drawn`, `pack_value_by`, `pack_size`, STANDARD_NOTE; advise/value.rs `Spending`; choices.rs reads a pack bought in the shop (`Choice::Buy { item: "pack" }`), `balatro-advisor overrides`.
```

Prompt:
```
1. Measure (a) first: on a sample of about 20 of the owner's shops offering a Standard pack (`overrides`, or `analyze --file`), the owner's choice against the advice's rank of the pack and of leaving.
2. If the advice reads them low where the owner opens them, diagnose which assumption does it (CLAUDE.md "Refining the advice"), and fix that stage generally; else record the agreement in gap 10 and take (b)-(e) by their worth.
3. Prove it per CLAUDE.md step 4, reviewer, record (gap 10), commit and push. Amend this card with what's left.

Done = (a) measured and acted on; the rest left here or closed.
```

## What's left of gap 16: rent and debt in the long run's money model, and the money cards held

Where: any (its bot runs on rent-heavy seeds; the rest any)

_Moved up 2026-12-23 by the direction check: step 2 first, a measurement: are the bot's rental buys wrong ones? 3 of 8faf446's 25 runs and 7 of 0e95d7f's ended below $0, every one holding rentals. No code until it says so._

_Seen again 2026-12-05 by the owner's BAVANG15 run: at The Arm with two rentals, the owner sold one during the blind to save its $3 ("whether the advisor should consider such a move too"); Best play's only sale is Verdant Leaf's (`play.rs` `leaf_sales`), so a sale for rent before a round's end isn't tried. Their question on a Negative perishable rental: the game charges rent at every round's end, perished or not (card.lua `Card:calculate_rental` checks no perish); whether the long run charges it past the perish: not checked._

_Seen again 2026-12-07 by the benchmark's 8faf446 batch, the first with each round's money on time (botrun 1c91aa0): 3 of 25 runs ended below $0 (-$3 to -$9: BAVANG03, 08, 21), each holding 1-2 rentals; shops below $0 16 → 11, in 5 runs._

_Seen again 2026-12-05 by the benchmark's 0e95d7f batch: 7 of 25 runs ended below $0 (-$1 to -$17), every one holding 1-3 rentals (0b4af1a: 5, -$1 to -$61); shops below $0 18 → 16._

_Found 2026-11-20 by "The long run's finds paid for with money: rent and debt cost jokers, not only planets (gap 16)", which measured and built nothing it could prove (docs/design.md gap 16, its last paragraph). The bot's non-eternal rentals rank first on the next ante's strength, not on the sell-later floor (9 of the 65 rentals first in the 127 shops where it bought one were the floor's ×1.00), though it keeps them longer than the floor's ante (74 of 182 held 4+ rounds, 96 to the run's end). Left: the sell-later floor's hold (`held_for`: an ante, 3 rounds) against the bot's measured hold (a median of 4 rounds; whether the 9 floor-first rentals were the ones kept longer not measured); (a) the walk never sells a joker to stop its rent; (b) the walk's finds carry no stickers; (d) the let-go choices are made once on your board, not on each option's money (also the way a debt is paid back); (e) the finds stop at none, so past a debt more rent costs nothing; (f) the jokers' money counted past 2 standard errors; (h) whole finds; and the leftover's three reads: (i) money past the line valued at two rates (the walk's spare difference at `levels_per_ante`'s $20 a level, an option's price above the line on `spendable`): reading the spare on `spendable`, summed or each ante from its own money, made rent and prices below the line cheaper (a $1 Mad Joker rental at $7 ×0.61 → ×0.75, rank near leaving's), so the fix is the price on the walk's rate or one curve for both, which rate is right not measured; (ii) an end debt counts as $0: read linearly, it moved nothing where it was written for (the eternal Jolly Joker rental at −$23, BAVANG06 a4-r9, a lost board, stays ×1.33; the other 8 debt boards at ×1.00 not tried), since the planets a debt costs stop at the main hand's level 1: it needs (d); (iii) `saved`'s room read on your board's levels, not the option's (sound, moved none of the states tried)._

Worth: (a)-(f) reach at most 5 of the 38 distinct bot shops with a rental first, each only by cutting its long value by 30% or more ((e) none); (i)-(iii) together moved 5 top picks on 99 rental shops (2 distinct shops: leaving → a Buffoon Pack at $2, selling Scary Face → leaving at $3), 3 fixture decisions (a tie leader, leaving listed first over Gluttonous Joker, a swap at 0.977), and 10 of the owner's 134 in-blind picks (8 ties, 2 unclear leaning better). Whether the bot's rental buys first on the next ante's strength are wrong buys: not measured (a third of its joker buys are $1 rentals against the owner's 14%). The floor's hold: on a count of rentals ranked first (9 of 65), not of distinct shops.

_Money cards held: amended 2026-11-24 by "Money consumables used at their best moment: The Hermit held for a richer shop, Temperance for grown sell values" with what it left out, each named in gap 16:_
- _(a) Of two money cards you hold, only the one worth more held is held in the walks. A shop's card bought to hold leaves yours out of its walks._
- _(b) A held Temperance pays on your board's sell values, not on those of the board an option leaves: a sale's sell value is counted twice, a buy's is missing._
- _(c) Where a card pays most is read on a walk keeping your jokers as they are (`hold_plan`'s `Start::board`), not on the options' walks, which may sell yours._
- _(d) Skip-or-play counts a held one as used either way._
- _(e) The shop judge (`tests/shop_playon.rs`) uses a money card at once, so it can't judge a hold._
- _(f) Using The Hermit before a round's cash-out, for the interest, isn't modelled._
- _(g) The Fool copying a money card takes its pay counted on the money before the Fool's price (`shop_options`' price rule reads only `Pays::of` the card itself): a Fool at $3 with $3 reads a copied Hermit as +$3 when it pays $0. `TarotValue` carrying what it pays (`Pays`), copied by The Fool, would let one test decide everywhere._

_(a)-(g) change `advise.rs` `hold_plan`, `money_card_pays` and skip-or-play's money; level 1, plus (e) for a proof past the next ante's boss. Worth: of the owner's 2,026 shop states, a money card is held in 8, never two at once; the owner used each one they held in the shop they got it in (11 of 11), so holding is unmeasured on their play; how often (b), (d) or (g) come up: not counted._

Changes valuation (`advise/value.rs`'s long run, `advise.rs` `shop_measure`); a rental's cost lies past the next ante's boss, where the snapshot tools and the shop judge stop, so the measure is the owner's choices in like spots, then bot runs on the rent-heavy seeds.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 16 (its last two paragraphs), gap 17 ("Left"), the register rows "The finds by Ante 8 bought with the run's money" and "What the money's walk leaves at the end"; `value.rs` `LongRun::walk`, `fill_split`, `levels_per_ante`, `spendable`, `held_for`, `fates`; `advise.rs` `shop_measure`.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, `tools/status.py`, gap 16's last two paragraphs.
2. Measure first whether the bot's rental buys first on the next ante's strength are wrong: the owner's choices in like spots (their history and `overrides` with a $1 rental on offer, Antes 1-3: how often they take it, against how often the advisor ranks it first there), then bot runs on the rent-heavy seeds if the owner's spots are too few. Only if they are wrong buys, find which stage overvalues them (the sell-later floor's hold among the suspects).
3. Then, by what step 2 shows: (i) one rate for money past the line (measure which on the owner's history: planet and pack buys against the money above the line, the bot's only for spots the owner never reaches); (d) the let-go choices made on each option's money, which (ii) and (e) need.

Done = a rental first in the bot's shops is first because it helps the run, shown on the owner's choices or the bot's runs; and each of the money cards' (a)-(g) fixed where it comes up, or recorded in gap 16 with its count.
```

## What's left of gap 7

Where: any (the saved shops and packs)

_Moved up 2026-12-23 by the direction check: another seed changes the first buy on 7 of 54 saved shops, and which card leads on 5 of 36 packs. Begin with the lead of 2026-12-21 (tarots and spectrals read on 150 rounds)._

_Amended 2026-12-21 by "Tarots and spectrals that shape the deck toward one hand", corrected 2026-12-22: a lead to test, not a fix to build: the odds of a tarot or spectral on offer are read on 150 rounds as they come (advise.rs `tarot_values`, `full` in `TarotBudget`), and their luck moves picks: on 36 of the owner's packs another card led in 5 than at 2,400 rounds, 0.5% of the best rank a pack lost on average. First sort the moved picks by kind (which kind the 5 were isn't known): between a tarot and skipping or a money card, or between two tarots. For the first kind, test pairing this ante's chance as `odds_at` does a screened tarot's: its change on its own 150 rounds against your board's on the same 150, on top of your board's 300 (`base_odds`). It costs next to nothing, but moves every tarot by the same points, so it can't settle two tarots, and the 300-round run, already on your board's rounds, lost 0.4%. Leave the next ante out of it: a tarot there is already read against your board on the same rounds (`reach_now`), and `base_odds` has only 100. For the second kind, more rounds for the close options only (a race) or for all (600: +14% on the one pack timed, over `tools/timing.py`'s 10% limit, so the commit says what it buys). Judge every variant against one reference: many rounds, the same ones for every option, skipping included, on a seed no variant used; the 2,400 of 2026-12-21 were neither. A change of the deck's length (The Hanged Man, Cryptid) doesn't pair (below). Measure the time and the picks on packs, in shops with a tarot or spectral on offer (382 of the owner's 2,104 readable saved shops; 643 with those holding one) and on held ones in a blind (288 of 2,423 hands): they read the same budget. Numbers and what's wrong with them in docs/design.md gap 7, scripts in the fixtures repo's `patches/deck-shaping-count-2026-12-21.py`._

_Amended 2026-11-23 by "A Standard pack in the shop is an option" (a9dc446): gap 7 now also names a deck change of another length (a Standard pack's card, Cryptid, Hanged Man), which isn't paired with your deck (`sim::shuffle` over 53 cards shares no order with 52). The long value has no error term in the ranking's noise (`noise` empty on a Standard pack), and a pack's floor at skipping makes its luck one-sided: under 1% where no card matters (worked out, not measured). Measured on the first, sampled version only: plain cards within 1% of ×1.00 on two boards, 0.98–1.10 on one with rank and suit jokers (part real); the modified kinds, now averaged over 52 fronts, not measured._

_Amended 2026-11-19 by "Money spent in trouble: the shop ranking weighs what it gives up" (b1aa89d): the shop ranking's and the swap race's trouble lines are gone; each round's chance this ante counts at least the chance told from none, 3 wins in its rounds, as the next ante's did. Done from the line below: its "Not this card's" item "the ties in trouble" (ties are shown in every shop now). Closed from it: "the trouble line still reads the hardest round alone" (a blind no option gets through leaves every option at the floor, and a read-off pack whose reading's tail is under it counts the same; a tail above the floor still ranks it above, not measured: docs/design.md gap 7, "A reading's tail above the floor"). New, in the shops a round is lost in (gap 7, "A hopeless round's options told apart on the margin alone"): (1) where an option and leaving are both at the floor in every round this ante, the 3% margin alone tells them apart, on the long run (whose own luck the rank's error doesn't hold) and the next ante's strength where it is read off scores: 1 of the 32 first moves on 34 of the bot's saved trouble shops with $10+ (BAVANG09-5's Ante 5 at $23, a Jumbo Arcana Pack, +9.6%; a reroll and a Celestial Pack there too, +4.7% and +4.5%), and the reroll on 3 of BAVANG09-5's 11 Ante 5 path shops; (2) a leader by value whose own chance's error keeps it from being found better than leaving goes below leaving while an option it beats, read closer, goes above: 3 of the 34, none at the top (BAVANG21-4's Ante 4: Blue Joker at 1.21× leaving below it, The Tower at 1.15× and a reroll at 1.11× above), and at the top in 1 of the owner's 5 trouble shops at 300 simulations (41EW553P's Ante 5 at $20: Venus at 3.2× leaving below it, a reroll at 2.2× first); placing the status quo as a race does (D8: kept when the leader by value can't be told from it) would mend it, in every shop; (3) the rank's noise reads a chance at its floor three ways: the hardest round by the floored survival's slope, a blind before it as a step (none below the floor, its full error just above), the next ante cut off below its floor; one way for all, the slopes of the floored chance; (4) the floor is put on the money's walk's result (`max(walk(p), floor)`, both antes), so a lift the shops ahead give a lost round under 3 wins (a reroll's finds taking a boss from 0 to 2.5%) is erased; flooring the reading the walk starts from (`walk(max(p, floor))`) keeps it; the floor visibly erased a reroll's lead this ante in 1 of the 21 trouble shops where the base rerolled first (BAVANG15-4's Ante 5), leaving's in 2, and 6 read 0 for both at the base, so most of the bot's rerolls first 21 → 2 comes from the order by the score reached gone; (5) the swap race of the joker a buy replaces counts this ante's blinds before its hardest round as one (`SwapRound::before`: a loss at any counted once, `advise.rs` `evaluate_candidate`), where the ranking floors each: at an ante's start with the Big lost for every swap, two sales that leave the Small at 60% and 5% read the same there and 12× apart in the ranking; counting the blinds lost (`now_floor.powi(lost)`) matches it; and the race and `swap_measure` floor a lost round on the mean (`p + (1 − p)·floor`), the ranking by `max(p, floor)`, as for the next ante; (6) no test pins the per-round floor: the new fixture has no option at the floor and `options_rank_by_surviving_times_the_long_run` covers only `option_value`'s fallback; the survival's floored product (`through`, the walk's `survive`), the noise drops, `SwapRound::value` and `swap_measure`'s lost term would revert to one floor on the product unnoticed (skip-or-play's floor is pinned: fixture `skip_or_play_this_ante_lost_both_ways_plays`, the owner's RB51DNGQ Ante 4 Big, play); a unit test of two options apart only at a blind before under a hopeless boss pins the ranking's (left out at the card's time box: it needs the survival pulled out of `analyze_as_given`'s closure, a refactor the snapshot must prove again). Worth: (1) decides 1 of the 34 trouble shops' first moves, (2) none of them and 1 of the owner's 5; where every rank is at the floor the run got through the ante 0 of 44 times in the bot's runs, so what they spend there costs little; (3), (4) and (5) not measured (each needs a reading the analysis doesn't output: the error's spread by seed at the floor, the walk's lift before its floor, the sales' blinds before at an ante's start); (6) guards what this card proved._

_Found 2026-11-13 by "Shop ranking on paired rounds: ties told apart, and this ante's every round read (gap 7)" (29704c3): the shop ranking tells options apart on the rounds and shops they share, with one 3% margin for what no round shows. Left, in docs/design.md gap 7's "Left": the error read short of the spread by seed (luck it doesn't hold: the long run's rounds, the pool's screen, a pack's, a reroll's, a tarot's or a voucher's own estimate); the margin's left-out worth (a joker's later worth the long run leaves out, gaps 33 and 36 (a)), which goes only as those gaps close; so the original card's case is still open: a joker the long run lets go anyway, or a perished rental, differs from leaving by a round's rent and its sale, inside the margin, so keeping your money still comes first shop after shop while the rental keeps costing $3 a round; ranks near zero, where the money's step-shaped estimate still decides (fixture shop_card_sharp_sold_after_buying, pending: Card Sharp's sale a finding on 2 of 3 seeds); a chance of none or all of its rounds read as sure (the rule of three not counted); no more rounds simulated where options are close (rule 6); skip-or-play still in a 3% band; `compare::over`'s one-luck reading a switch, not a blend. Added 2026-11-17 by "Shop ranking: this ante's every round read (gap 7)" (5ed99ea): packs and tarots read off their scores at the blinds before the boss (`BEFORE_READ_FLOOR`; a pack read from its mean chance, above the mean of its cards' readings at an easier blind, measured on single boards only); the trouble line still reads the hardest round alone (a blind no option gets through leaves a read-off pack above every simulated option); two rules for a money card (`money_only` takes Immolate as your board). Not this card's: the jokers' order search's ties (gap 26's card), the ties in trouble ("Money spent in trouble"), the blinds before the boss read beside `Ahead` (the gap 28 card), money jokers' money ("Money jokers played with the money you'd hold at each blind"). Changes the noise stage: level 1 and the 54 shops on 3 seeds (`tools/shops-gap7.txt`, since 5ed99ea)._

Worth: on 54 saved shops on seeds 42-44 (36 the owner's, 18 the bot's), the first take differs by seed in 7: buy or keep in 2 (a Celestial Pack +0.8 to +3.3% over keeping the money, an Arcana Pack +3.5 to +11%), between two options worth taking in 4 (in 3 of them one seed tells the two apart where another lists them the other way), a Spectral Pack against a sale in 1. The error read is about 1.5× short of the spread by seed for jokers and sales and 2-2.5× for packs, vouchers and planets, so a finding's 2 standard errors are fewer than they say. Card Sharp's sale in the bot's BAVANG03 Ante 3 shop (outside the 54) is still a finding on 2 of 3 seeds at 29704c3. The let-go rental's sale: how often it's held back, not counted on these shops. A run's money or chance on any of these: not measured, since one different buy early makes the rest another game (bot runs on the seeds where it shows would). The packs' read at the blinds before the boss: 15 of 55 shops have such a blind under 90%; packs turned toward taking on seeds 42-44 in 5 shops, 4 of them among those 15 (2026-11-17), how many by the read's lean not measured.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 7 ("What it does now", "Measured after", "Left"), the register row "Shop ranking"; advise.rs `clearly_better`, `SHOP_TIE`, `slope_at`, `rank_options`, `money_value_walks`, the noise block in `analyze_as_given`'s `valued` closure; advise/compare.rs `Noise`, `over`. JSON per option: `vs_keep {gap, error_down, error_up}`, `beats_keep`. Fixtures shop_card_sharp_sold_after_buying (pending), shop_mail_in_sold_rich, shop_gluttonous_spent_below_interest.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, gap 7 whole. On the 54 shops (`analyze --file <jkr> --seed <s> --json`, seeds 42-44), measure which Left bullet decides the most picks or buy-or-keep calls by seed; take that one.
2. Diagnose before fixing (CLAUDE.md "Refining the advice"): what luck or left-out worth it is and where the code reads it, or doesn't.
3. Fix that stage generally: luck gets an error of its own and the margin narrows only by what is then read; left-out worth stays in the margin until its gap closes.
4. Prove it per CLAUDE.md step 4 (the 54 shops against the base: the spread-over-error ratios by kind, picks and buy-or-keep by seed), reviewer, record (gap 7), commit with the `noise:` prefix and push. Amend this card with what's left.

Done = one of gap 7's Left bullets closed and proven, the rest left here.
```

## What's left of gap 4: a held tarot kept for the best of several hands, and a use that doesn't turn on the seed

Where: any (the owner's saved in-blind states)

_Moved up 2026-12-23 by the direction check: the bot holds shop tarots into a blind since d816bc2, so use-or-keep now comes up in its runs too; the first use differed by seed on 5 of 13 of the owner's states. Step 1 is a measurement._

_In play: Best play says to use The Magician now; recomputed, it can say to keep it, or put it on another card. The choices are close, but nothing says so, and waiting is counted as one average later hand though you'd see several._

Worth: the situation is 275 of the owner's saved in-blind states (98 blinds, 29 seeds). How far the pick moves by it: on 13 of the 98 first states (every eighth), whether or which tarot is used first differs over seeds 42-44 on 5, only its cards on 3 more. How much of a run that costs: not measured.

_Found 2026-12-22 by "Best play counts what a held tarot's use leaves for the run" and its independent review (fixtures repo, `reviews/2026-12-22-0555-best-play-counts-what-a-held-tarot-s-use-leaves-for-the-run-the-simulated-round.md`, findings 1 and 2). `LongRun::use_or_keep` compares the deck a use now leaves with the average over 4 sampled later hands (`KEPT_HANDS`). Read low: the best of the hands you'd still see. Not counted either: the slot a use frees, which leans the other way. The two standard errors there hold the rounds' and the hands' noise, not the target race's: which cards the tarot goes on changes with the seed too (`TARGET_SCREEN_ROUNDS`, 48 rounds for a later hand's, 128 for yours)._

_Amended 2026-12-22 by "Fix-forward after 5423f8f": step 1 compared only the decks left, which says nothing of keeping (in 4 of the 5 states where use or which turns, use against keep; in the fifth, between two tarots held). Left unfixed there, as never seen: two of one tarot held (Fool, Perkeo, Showman): the second's use would count the first's deck credit again, and the cards worth drawing and the Keep tip go with the first (`sim.rs` `Use::apply`, `advise/play.rs`). Of the 912 owner saves and 328 bot saves here that hold a consumable, none holds two of a kind but planets, which carry neither. Also measured there (H88): racing the moves of both ways to start where the screen can't tell them apart changed the pick in 1 of 11 runs, and nothing was seen lost where it keeps one. It costs +22% on five of those eight hands (75.6 → 92.0 s), a part of their 72% since 5423f8f; the three where one way was kept slowed as much, for a cause not profiled._

_Amended 2026-12-23 by the outside review of 10a1331~1..8a7f22a, the fix-forward after 5423f8f (Astra's report: the main PC's `~/.local/share/balatro-advisor/reviews/2026-12-23-1902-order-of-moves-8a7f22a-astra.md`). The order of moves and the tips hold up. Four small things are left, none shown to move a pick; do them with this card:_
- _`use_or_keep`, with a held tarot on a face-down card: its use leaves up to 8 decks (`TARGET_DRAWS`), and with 8 the 300 rounds give the 4 later hands 80, 76, 72 and 72 rounds, where each had 75 before 10a1331. So what keeping is worth leans to the first hand sampled, by at most 2% of how far the hands lie apart (one hand worth 3.8% more than the other three: keeping reads +1.01% with it first, +0.91% with it last, +0.95% evenly). With n decks, round i taking hand `(i % n + i / n) % 4` gives each 75 again at 8, 4 and 1, and every hand still meets every deck. The test there keeps the same deck from all four hands, so it can't see this. Comes up: 12 of the owner's 2,423 saved states in a hand, on 3 seeds, have a card face down and such a consumable held._
- _"Worth drawing": the number shown is what the card adds by Ante 8 plus what it adds in this ante's blinds ahead (`in_ahead`), and the 1% it's listed by reads that sum; the page's tooltip and `PlayAdvice::worth_drawing` say "by Ante 8" only. Say both. (The sum was there before 10a1331, which changed what the first part is measured against.)_
- _The search reference: a move stopped after 200 rounds can read above one played to the end (BLZMQ7NJ a5-r13, seed 42: a discard at 0.9911 over a play at 0.9755), which D7's last sentence and the name of `compare.rs`'s test rule out. What holds is that it never passes the move that led after those 200 rounds, so the best move isn't touched, nor the pick's gap to it, which has rounds of its own. Word both so._
- _`search_against_reference` with `BAV_REF_STATES` on a folder with no `<seed>/*.jkr` in it measures nothing and passes. Have it fail when it compared no hand._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 4 ("Left") and the register row "Keeping a consumable you hold in a blind". `advise.rs` `kept_decks`, `advise/value.rs` `use_or_keep`, `advise/play.rs` `pays_now` and the tie order.
```

Prompt:
```
1. Measure what a wrong call costs first, on the states where seeds differ, its three kinds apart. (a) Which cards (each seed uses the tarot, on other cards): the decks the sets leave against each other on 3,000 fresh rounds by Ante 8 (`whatif`). (b) Which tarot, two held (F67C37FV a8-r21: The Hierophant or The Empress): as (c), each side keeping the other one. (c) Now or later (one seed uses it, another keeps it): the deck its use now leaves against keeping it, paired hand by hand and round by round on fresh later hands and rounds, each hand's target chosen on other rounds than it's valued on and not using it there among the choices. Never against your deck as it is alone: that counts the tarot still held as worth nothing. The 1% applies to the kind it was measured for: where the most a pick loses is under it, say so in gap 4 and have the page show such a close call as one. Stop only where all three are.
2. For a kind that costs more: waiting as the best of the later hands still to be seen (a stopping rule over the sampled hands, on rounds the targets weren't chosen on, so noise isn't read as gain), and the target race's own error in the comparison.
3. Prove it per CLAUDE.md step 4 (the 98 first and 69 last states H88 names, at seeds 42-44), reviewer, record (gap 4), commit and push.

Done = use or keep differs by seed only where gap 4 shows it costs nothing, or gap 4 says what it costs. Claim it by the queue header's rule; finishing, release the claim.
```

## Gap 30: the dollar's weight in Best play, measured

Where: any

_Moved up 2026-12-23 by the direction check: one unmeasured number sits in every Best play choice between safety and money. Measure it first; beside "The history judge leans" and "Best play's round cap" only while measuring (play.rs)._

_Carded 2026-12-05: docs/design.md gap 30 (raised in play 2026-10-11) had no card since the queue began._

Worth: not measured. The weight sets every Best play trade of win chance for round money (`play.rs` `dollar_gain`, the register's "A dollar in Best play", linear and unmeasured); the gap's I6XKKH65 discard gave up 2 points of a 99% round for $1.30.

What's wrong: gap 30. Measure the weight from what money turned into (`calibration.jsonl`) or on the runs that survive, then check it on saved states where a move trades win chance for money. Changes the advice: CLAUDE.md step 4, the history check on those states.

## The Hook: one card order for every pair it could take (gap 15)

Where: any (unit tests, the snapshot, the history and shop checks; the parity tier only if the engine's scoring changes)

_Moved up 2026-12-23 by the direction check: what Best play calls a sure win can fail there, and The Hook is one of the common bosses in the saves (61 of the owner's saved hands, 16 of 53 runs). Not beside "Copy-joker boards' analysis time" (`press_with`)._

Worth: not measured: how many of the owner's in-blind states under The Hook hold cards whose order changes the score (a +Mult and a ×Mult held effect: Shoot the Moon's Queens beside Baron's Kings or Steel cards), and how far the order shown falls short there over the pairs. Measure first: on those states, each play's fixed-order scores (`score_as_played` with `Given` for each pair, as the scratch test below) against the engine's.

_Found 2026-12-20 by the outside review (gpt-6.3-astra) of the Astra retrospective's fixes (996fc88..cfc4407; `~/.local/share/balatro-advisor/reviews/2026-12-20-1153-astra-retro-findings-astra.md`), verified by a scratch test on cfc4407. Under The Hook the engine scores each pair it could take with the cards left arranged again (`engine::score` `pressed` → `press_with` → `score_arranged`), while the player sets one order before Play (blind.lua `Blind:press_play` discards, then the hand scores in the order held); the order Best play shows is the costliest pair's arrangement with the pair put last (`press_with`'s `held_order`). So under The Hook a play's score, `sure` and chance assume orders the player can't hold, and the order shown can be worse than one good for every pair. AS AH played, KS KH QS QH QC held, your row Joker, Cavendish, Misprint, Baron, Shoot the Moon, the analysis's Misprint first: shown Q♣ K♠ K♥ Q♠ Q♥; by the engine your row surely 3,624 and the analysis's 3,368, held in the order shown 2,064 and 1,808 (where The Hook takes Q♣ and another Queen, both Kings' ×1.5 then come before the last Queen's +13). At 2,000 needed Best play names the analysis's order (its sure gate, 996fc88, reads the engine's `sure`), giving up a win your row holds in the order shown; Queens before Kings would score every pair as the engine does here._

What it changes: the engine's Hook scoring (one held order for every pair, chosen over them, each pair scored on it as played), so Best play's order shown, its score, `sure` and chance and the simulated round's Hook hands; or, narrower, Best play's shown order and its sure gates (`arranged`, `wins_now`) on that one order. Test: level 1 (a unit test from the case above, the snapshot, the history check on `BAV_HOLDS=bl_hook`; the player bench and the parity tier for an engine change).

Done = under The Hook the card order shown is one the player holds for every pair and what Best play calls a sure win is one in that order, or measured and recorded in gap 15 as not worth it.

## The simulated player at The Mouth: 25 points under Best play on one hand

Where: any (the owner's saved states)

_Moved up 2026-12-23 by the direction check: 39 of the owner's saved hands on 10 of 53 runs are played at The Mouth (counted 2026-12-23), and the same player reads the boss in the shops before it. Count first how often its first hand is the wrong one to lock._

_Found 2026-12-05 by the owner's BAVANG15 run (a5-r11, `BAVANG15/1796488622266-a5-r11-SelectingHand.jkr`): The Mouth's row read 64.3% where Best play's Two Pair read 88.9% (the owner: "i wonder which sees the actual chance better"; they won it). After Best play's first move the same simulated player plays both, so the likely 25 points is its own first move, the hand it locks The Mouth on: not checked. The same player plays The Mouth in the shops' survival before it. Changes the simulated player; the player benchmark (D9) and step 4._

Worth: The Mouth in the owner's saved in-blind states: not counted; one state measured, 25 points.

## Gros Michel's break in the long run, and the Cavendish it lets into the shops

Where: any (the owner's and the bot's saved shops)

_Moved up 2026-12-23 by the direction check: a rule of the game the advice ignores on a common joker: owned in 433 of the owner's 6,533 saved states (12 of 53 runs) and 701 of the advisor bot's on the main PC (11 seeds). Not beside "The hands' times played valued" (`grown_over`)._

_Found 2026-11-18 by the owner's question after "Shop ranking: this ante's every round read (gap 7)" (5ed99ea): "is the consideration that expiring gros michel adds cavendish into the shop roster in all these kind of shop etc considerations?" The game destroys Gros Michel at a round's end 1 in 6 (`G.GAME.probabilities.normal / extra.odds`) and then sets `pool_flags.gros_michel_extinct`, which lets Cavendish (common, ×3 Mult, 1 in 1000) into the shops and keeps Gros Michel out (card.lua `Card:calculate_joker`, `context.end_of_round`; game.lua `j_gros_michel` `no_pool_flag`, `j_cavendish` `yes_pool_flag`). The advice counts it in one place: a perishable Gros Michel on offer gets a Cavendish credit on its By Ante 8 (advise.rs, the loop after `long_mult`: the break chance in its perishable rounds × the chance a shop shows Cavendish by Ante 8 × Cavendish's By Ante 8). Not counted: (a) the break itself: `LongRun::lasts` checks only a perishable's rounds, no round-end step breaks him (`sim::chained`, `grown_over`) and `grow_antes` has no entry for him, so a Gros Michel held, one on offer without the perishable sticker and one the shops ahead may show (`pool_after`) are valued as +15 Mult to Ante 8 (bought in Ante 2, he's still there by Ante 8 in (5/6)^18, about 4% of runs), with no label; (b) the Cavendish credit for those three; (c) selling him gives up that Cavendish (only the break sets the flag); (d) the shops ahead (`shop_pool`, the money's walk, the outlook) read today's flags, so Cavendish enters only once he has broken (right from then). docs/design.md's register row "Perishable gone by Ante 8 if its rounds < 3 × antes left; Gros Michel breaks 1 in 6 a round" names `value.rs` `lasts` for both, which holds for the perishable part only. The other jokers the game changes at a round's end are counted in the long run (Popcorn's fade and Campfire's reset in `grow_antes`, Turtle Bean's hand size, Hit the Road's reset, Rocket's raises, Egg's sell value) or labelled not modelled (Gift Card, Invisible Joker); between this ante's blinds none of them is played (the gap 28 card). Changes valuation (the long run in `advise/value.rs`, the shop's Cavendish credit in advise.rs): level 1 with the snapshot and the history check on Gros Michel's states (`BAV_HOLDS=j_gros_michel`)._

Worth: in the owner's 2,025 saved shops (51 runs) Gros Michel is held in 146 (12 runs) and on offer in 16 (7 of them perishable, the only ones with the Cavendish credit); he broke in 6 of those 12 runs, and Cavendish then showed in a shop in 2 (41EW553P Ante 3, P4NKP4S7 Ante 5), both bought by the owner and still held at the last saved shop (Ante 5, Ante 7). How far a pick moves (keeping him over a sale or a swap, buying him early): not measured.

Background:
```
balatro-advisor (Rust, this folder). The long run values Gros Michel as lasting to Ante 8, though the game breaks him 1 in 6 a round and lets Cavendish into the shops then; only a perishable Gros Michel on offer gets a Cavendish credit (advise.rs, after `long_mult`). The queue card's Found line has the code paths and the game source.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, `LongRun::lasts` and its callers (advise/value.rs), the Cavendish credit after `long_mult` in advise.rs, `grow_antes`, `shop_pool`, the register row on perishables in docs/design.md.
2. Diagnose: on the owner's shops that hold or offer Gros Michel (this card's Worth names the runs), what keeping him, selling him and buying him read by Ante 8 now and with the break counted, and which picks that would move.
3. Fix generally: a joker the game destroys at a round's end by chance (card.lua `end_of_round`: Gros Michel, Cavendish, by `extra.odds` and `G.GAME.probabilities.normal`) is valued by its chance to last the rounds left wherever the long run asks whether a joker lasts (held, on offer, the pool), and the joker its end lets into the shops (`yes_pool_flag`) is credited the same way for each, not only for a perishable on offer. Correct the register row.
4. Prove it per CLAUDE.md step 4 (the snapshot; the history check with `BAV_HOLDS=j_gros_michel`), record (docs/design.md: a known gap or its fix, the register), commit with the `valuation:` prefix and push.

Done = a Gros Michel held, on offer or in the pool is valued with his break and the Cavendish it lets in; the register row is true.
```

## The long run's money split decided once per growers, whatever the option's edition (determinism)

Where: any (code and tests)

_Moved up 2026-12-23 by the direction check: small, but if it happens the same save gives two answers, and every before-and-after check rests on it not doing so. Show it first; if no test can, record that and close._

Worth: not measured: read from the code, not reproduced. If it happens, the same save gives different values from run to run, in play and in a check's before and after.

_Found 2026-11-09 by a checker reviewing "Big face-down hands: where the rest of an analysis' time goes" (read from the code, not reproduced): `value.rs` `spare_to_events` caches whether spare money goes events first (`spare_choice`) by the growing jokers' keys and Mult only, but the decision also reads the option (a Negative option brings a joker slot in `fill_split`). It runs inside `par_map` over the shop's offers and the pool (`evaluate_candidate`), so with two options that grow from the same events alike, one Negative and one not (or any option whose board differs beyond the key), whichever thread gets there first decides for both: the same save can give different values from run to run. It was so before 2026-11-09 too (the chunks ran at once); since then `par_map` hands items out one at a time, which changes who's first, not that someone is. Changes valuation (`value.rs`): level 1, the snapshot run twice (the same output both times) and a test with the two options._

Background:
```
balatro-advisor (Rust, this folder). `LongRun::spare_to_events`, `fill_split`, the `spare_choice` cache; docs/design.md's register row on the projection's spare money, if any.
```

Prompt:
```
1. Read `value.rs` `fill_split`, `spare_to_events` and its cache, and who calls them under `par_map`.
2. Show the race (a test: two options alike but for the edition, evaluated in either order), then key the decision on everything it reads of the option, or decide it on one board no option changes; generally, not for Negative alone.
3. Prove it per CLAUDE.md step 4 (the snapshot, twice for determinism), reviewer, record, commit and push.

Done = the same save gives the same values however the threads run. Claim it by the queue header's rule; finishing, delete your claim file.
```

## Your board's baseline on a full row holds a typical find past the slots (`l0`)

Where: any (the code and the owner's saved games; no game needed)

_Moved up 2026-12-23 by the direction check: every full row reads its sales and let-gos against a board with one joker too many. Not beside "A joker's sale as a board step" (`let_go_score`), "What's left of gap 21" (its (d)) or the money split card above (`fill_split`)._

Worth: not measured. It's on every row the long run sees full (the owner's history holds 1,785 full rows across shops, blind selects and packs, a checker's count, 2026-12-12; how many the long run sees full not counted), and it reads a let-go, a sale and anything else read against `l0` there against a board with one joker too many, ×1.25 or so on each of yours (the swap's unit on the money's walk read so until 2026-12-12; how far it moves a pick not measured).

_Found 2026-12-12 by "Money past the cap and skip-or-play as the reviews found them" (its first reviewer's finding 1, two checkers confirming in the code): `LongRun::fill_split_with` pushes the benchmark stand-in (×1.25) whenever there's no option, with no slot check, so on a full row `l0` (your board, the baseline every `ratio` without a sale divides by) holds slots+1 jokers. The money's walk past the cap now reads your jokers on a bought joker's footing (`LongRun::swap_ratios`), so that walk no longer sees it, but by a workaround with a second baseline of its own (the second review's finding 1): each of yours read as a copy bought in its place, kept whatever its fate, where `l0` lets it go where the long run does, so one the long run lets go isn't read as its share of your board (how far apart not measured); until 2026-12-13 the copy was also grown as a pool joker (`grown_by_end`), which the pool holds none of yours for, so a growing joker of yours read flat (the independent review: Green Joker about 4x low), since grown as `l0` grows yours; once `l0` is right, `swap_ratios` is retired for `l0` over `sell_base`. Still read against it: the keep-or-let-go's loss (`value.rs` ~1626, `let_go_score / l0`), a sale's long run (~1038), a pair with no sale (`pair_ratio`), a Negative on offer (`long_of(j, None) / l0`), the round-changing parts (~2283). Some of those compare two boards that both hold the stand-in (it cancels), some don't._

Background:
```
balatro-advisor (Rust, this folder). `value.rs` `fill_split_with` (the benchmark push), `LongRun::new` (`l0`), every reader of `l0`; docs/design.md "the long run" and gap 17.
```

Prompt:
```
1. List each reader of `l0` and say, for a full row, whether the board it's compared with holds the stand-in past the slots too (cancels) or not (reads against one joker too many).
2. For those that don't: measure on the owner's full-row shops (`BAV_SHOP_STATES`) how far a pick or a By Ante 8 moves with the stand-in only where a slot is free, before building anything (CLAUDE.md step 2's worth).
3. If it's worth it, fix it in `fill_split_with` (the benchmark where a slot is free, or each reader against its own footing), generally; prove per CLAUDE.md step 4 (shop check on full rows), reviewer, record, commit and push.

Done = every reader of `l0` on a full row compares like with like, or the gap records why it doesn't matter, with the measurement; `LongRun::swap_ratios` retired for `l0` over `sell_base` (retaining `sold_base` coverage for lasting jokers on perishable full rows where `sell_base` is empty at `value.rs:928`, and measured against it first on a few saved full rows holding a growing joker). Claim it by the queue header's rule; finishing, delete your claim file.
```

## What's left of gap 12: slots, vouchers to come, a tarot's targets in a bigger hand, Wasteful

Where: any (the owner's and the bot's saved shops)

_Moved up 2026-12-23 by the direction check: Crystal Ball first: on sale in 93 of the owner's saved shops and 222 of the bot's, and a slot is worth more since the bot holds tarots. Not beside "Fix-forward after 682b2bc", which is rewriting this card._

_In play: Crystal Ball's extra slot counts only for Blue Seal planets, not for a tarot you'd hold in it; Antimatter's joker slot isn't valued by Ante 8; no voucher is counted before it's on sale; and with Paint Brush bought, the tarots you'd use later still pick their cards from the hand you had before it._

_Left 2026-12-21 when "Paint Brush's hand size reads as nearly nothing" was measured and closed with nothing changed (docs/design-history.md H84: the hand size is counted, its price takes most of it back, and against the best other option the shop judge reads it 2 better, 2 worse, 6 within). Whether that price is read right is the card "A price's interest read along the money's path"._

Worth: not measured. The owner rated gap 12 high (docs/owner-view.md). Crystal Ball is on sale in 93 of the owner's saved shop states (15 seeds) and 222 of the advisor bot's here (9 seeds), Paint Brush or Palette in 54 (13 seeds) and 118 (5 seeds), Antimatter in none of what it read (tools/find_saves.py, 2026-12-21, `offered:<key> --screen shop`; 2026-12-21's counts leave out the other machines' and Colab's bot folders, and it names recorded bot runs whose saves are gone). Wasteful: the owner bought it in 3 of the 7 run-antes they could afford it in, the advice first in none of its 16 states (2026-12-10).

What's wrong: docs/design.md gap 12. By part: a consumable slot's worth besides Blue Seals; a joker slot's worth by Ante 8 (it needs the shops ahead); vouchers to come; a tarot aimed on sampled hands of `run.hand_size` (`sample_hands`), without a hand size bought in the same shop (the card "Sampled hands that aren't the round's" finished 2026-12-22 at ba61986 with no shared source: every site still reads `RunState::hand_size`; left for this card: a size bought in the same shop, and at a blind select the next round's own (`Board::at_blind_set`: the Juggle Tags held, The Manacle coming), which the sampled hands don't take and the output doesn't name: 2 owner states on 1 seed and 10 bot states on 4 hold a Juggle Tag at a blind select); a pack's hand drawn at `run.hand_size` without it (named 2026-12-10, not checked); projected rounds with no target, so a discard more (Wasteful) is worth about nothing and Blue Seals are never kept in hand; a consumable held costs no Blue Seal planets; joker growth and DNA's opening hand read today's round, not the changed one; the economy vouchers valued by their own blocks. Changes valuation. Level 1: measure each part's most first (docs/workflow.md step 2), Crystal Ball first as the commonest; then the shop check on the shops offering it. Open: whether Paint Brush pays past the next ante's boss. The advice's own ×1.075 of mean score by Ante 8 (H84) can't rule it out: it leaves out what a card more does to the chance at a score you reach half the time (up 25 points there), a hand size's use to later packs, held cards and Palette, it was read with the main hand H90 has since corrected and with the price H90 traced and left open, and the shop judge stops at the next boss (1RVL49LQ: every option there reads the same). Read it again once the price card ("A price's interest read along the money's path") is done, then decide on whole runs (level 3).

## What's left of gap 39: one measure with the shop ranking, the Big Blind's multiplier, the board the Small leaves, an unvalued tag's skip, leaving shops in every walk

Where: any (the owner's saved blind selects and shops)

_Moved up 2026-12-23 by the direction check: (j) and (k) only, the rest stays for later: 8 of 56b00e3's 23 lost runs had skipped the last blind they could choose on, two of them at Ante 1 with a win chance given up. Not beside "What's left of gap 21" (the skip-or-play block)._

_Amended 2026-12-05 by the owner's BAVANG15 run: (i) a shop's walks play every blind ahead, so a skip right after the shop isn't in its money (gap 13 names it: "the shop ranking doesn't weigh skipping the next blind"). At a3-r5 ($34) leaving led (Grabber 0.757 under it: the card "Next-ante survival sees a voucher's hand, discard or hand size"), and the owner then skipped for a Handy Tag that paid $39 with two Double Tags ("even more puzzling then why it didnt suggest grabber and all that if i could just go for a skip right after the shop and get all that money"). Worth: shops whose next blind select says skip, not counted. (ii) Throwback: skip-or-play counts the skip on offer (`Board::after` `SkipBlind`), but the long run projects no later skip (value.rs `event_cap`: none for `SkipBlind`), so Throwback's By Ante 8 worth on a run that skips on isn't seen (the owner, a7-r13: "should skip evaluation take into account throwback scaling in case i have it"). Worth: boards with Throwback, not counted._

_Parked 2026-12-02 by "Skip-or-play counts the Big Blind through `Ahead`; playing's walk can leave the shop it paid for (gap 39)" (cloud session, aad3a4a and its review fixes 2808105). Its steps 1 and 2 are done. What's left of its steps 3 and 4, and what its checks found:_

_Amended 2026-12-05 by gap 39 (a) (cloud session, 2c2683b): (a) is done, with an Investment Tag's $25 in the next ante's shops; what's left of it is (a1)-(a5) below._

_Amended 2026-12-23 by "Skip-or-play values the edition tags" (gap 21): the edition tags now get a verdict. On the owner's 78 saved blind selects with one, against their choice 27 times, 14 of them Polychrome Tags they played (the advice skips 14 of their 23; they skipped for a Polychrome Tag 2 times in 25): a lead for the judge of skip verdicts this card's measurements lack, not a known fault (docs/design.md gap 21 has the counts)._

Worth: every blind select skip-or-play shows (451 of the owner's saved blind selects with a choice, 230 with the Small Blind on offer); how far each part moves a verdict is on its line.

What's left:
- (a) Done 2026-12-04 (docs/design.md gap 39, "Done 2026-12-04 (gap 39 (a))"): skip-or-play on `shop_measure` and the shop's ties. An Investment Tag's $25 is in the skip side's money for the next ante's shops too (`Shops::boss_bonus`). What's left of it:
  - (a1) The error is short of what a seed moves the lead by, on the Big Blind's selects (no blind between) as much as on the Small's, so the Big Blind's chained runs the Small's noise leaves out (`value::Ahead`'s runs) aren't the cause alone. The error covers about two thirds of what a seed moves the lead by (the lead's difference between seeds 42 and 7 over its error: median 0.99 on the owner's 45 sampled Small selects, 1.13 on their 30 Big, 0.67 if it were right), so a verdict near the line moves between close and play by a seed (17 of the 75, play against skip on none). Find what leaves it short before building: the Big Blind's chained runs would need each run's outcome out of `Ahead::before_boss`, paired across the two sides; the tail is the long run, a tag's own estimate and the next ante's boss near a sure pass (2BTAA2XK a3-r5, CFWUUN7H a4-r9), which the shop's error leaves out too (docs/design.md gap 7). Worth: the verdicts near the line only; no play against skip seen.
  - (a2) A tag's pack or joker isn't counted at the next ante's boss (it counts this ante and in the long run), where the same card on offer in the shop is (`next_strength`): a bend of docs/design.md's top ("The same measure ranks shop options, skip-or-play and the best play") for now. One function for a card's next-ante strength, used by both, would move them together. Since 2026-12-10 (gap 12) the shop works out an option's own next-ante chance and strength in four places, a joker bought's (`shop_options`, from `evaluate_candidate`'s reach), a sale's (`analyze_as_given`), a pair's (`pair_options`) and a round voucher's (`shop_options`' voucher loop): the one function would take all four. Read there as the shop reads the same card on offer, it turned the owner's sampled pack and joker tags to skip where they played (verdicts against them 24 -> 30 of 75, 24 -> 36 with its chance there too; the fixtures repo's `patches/gap39a-tag-strength-2026-12-04.patch`), on a pack reading the shop judge found high. Which reading is right needs a judge of skip verdicts (none yet). Worth: not measured.
  - (a3) The boss reroll (`BossReroll`, gap 13 (a)) still multiplies the long run whole and closes within 3% and its reroll's luck: through `shop_measure` with strength = finds($ − 10) / finds($), its `apart` the reroll's rounds' part of a `Noise`. Worth: the owner's saved states with a boss reroll on offer, not counted.
  - (a4) The play side's board at the next ante is your board as it is: a played round's Blue Seal planets count in its long run only, where Meteor's count in the skip side's chance and strength there too. Goes with (e). Worth: boards with Blue Seal cards beside a Meteor Tag on offer; not counted.
  - (a5) An Investment Tag you hold pays its $25 in no walk (`Shops::ahead` and the shop's `shops` leave `boss_bonus` at 0; only the tag on offer sets it): the shop ranking's money for the next ante misses a certain $25 after a skip for it, both sides of skip-or-play alike. Set it from the held tags where the boss is ahead. Moved 2026-12-23 to "Anaglyph Deck: the rest of what its tags do", with its counts.
- (b) The Big Blind's multiplier is sized on the boss (`Ahead`'s find, a heuristic). Where the boss is hard for its own rule, the Big gets far more than one shop gives it. A7LD1T91 Ante 3 Small (The Club, 0 as the board is): each side's chance through the ante rose from 0.66 / 0.70 to 0.90 / 0.95 (play / skip), the Big Blind's chained runs above the boss's alone. The verdict there reads play (0.055 against 0.049), as the owner did, but by less than the chance it rests on moved; on an earlier build of this card the same multiplier read skip. Worth: no sampled verdict moves away from the owner's on it with this code; the states where the boss is hard for its own rule: not counted.
- (c) A skip whose tag isn't valued could stand where it wins without the tag (every tag but the Boss Tag only adds: tag.lua `Tag:apply_to_run`; the card's step 3). Tried 2026-12-02 and not kept: it turned 4 of 57 fixtures' no verdicts to skip, all on Gold Stake rental boards (`skip_or_play_unvalued_tag`, `shop_card_sharp_sold_after_buying`, `shop_third_rental_into_debt`, `shop_blueprint_sold_unarranged`). There skipping saves a round's rent and the Small pays nothing from Red Stake, which the owner calls "running into losing" (gap 39), and the bot follows a skip. It needs the owner's word on rent as a reason to skip. Worth: the owner's 129 Small-Blind selects whose tag isn't valued (of 230). Since this card a Juggle Tag on the Small Blind is valued (at the Big), so the same rent can decide it there as it does any valued tag's on these boards: `shop_rare_tags_free_jokers` (BAVANG01 Ante 3, Photograph rental, $7) went not modelled → skip, both ways 0.000 this ante, by the long run (0.76 against 1.00: the rent, and a Small paying nothing). (`shop_keep_unfaded_ramen` went not modelled → skip too, but on this ante, 0.46 against 0.58: the Small's own risk and the Juggle's hand size at the Big; at $21 playing's interest pays the rent.) (the owner's 11 saved Juggle Small selects went from no verdict to 9 with their choice, 1 close and 1 against: 35K1TYBU Ante 5, both ways 0.000 this ante and next, skip by the long run, where they played). Since gap 39 (a) (2026-12-04) the rent a skip saves also counts in its strength at the next ante's boss, through the skip side's money there (`shop_third_rental_into_debt` 1.17 of playing's, not modelled; `shop_money_tree_rich` 1.10, skip). The owner already called the rent a backwards reason to skip (gap 39); the default stays as the advice gives it for every valued tag until their word says otherwise (the skip measurement, docs/design.md's 56b00e3 paragraph, didn't reach it: the bot plays where a tag isn't valued).
- (d) Leaving the first shops after a blind as one more policy of every walk, tried 2026-12-02 and not kept (the fixtures repo's `patches/gap39-walk-leave-ladder-2026-12-02.patch`; Phase::Leave in value.rs). It moved every shop's walk: 30 of 57 fixtures' numbers, e.g. leaving's next ante on `shop_hermit_held_while_poor` 0.686 → 0.753. And it broke that fixture's hold through gap 16's lean (b): the hold plan's walk left the shop after the Small, so the card paid most as money now after the Big, where the option's own walk then read lower (0.788 against 0.826). It also tries leaving only under the bar and caps chosen before it (coordinate-wise), so it missed pairs like a shop left plus a reroll a shop: the same kind of miss as the parked card "The money's walk tries its bar and its reroll caps together", which this can join. Judge it with the shop check and `shop_judge` (it reaches every shop), with gap 16's hold-to choice made by what the walk gets through. Worth: not measured (the shop check was stopped at 20 of 144 when the change was narrowed).
- (e) The play side's Big Blind (and boss) from your board as it is: what the Small's own round leaves the board isn't carried (a joker that grows or fades in it, The Pillar's cards; advise.rs the skip-or-play block, "isn't carried"), as the boss's chance wasn't before this card. Chaining the blind on offer too ([Small, Big, boss] on `Ahead`, no lift before the Small) would carry it on the same runs. Worth: not measured (the boards with a joker that grows in a round).
- (f) In the shop, both sides' walks start in the shop you're in (the card's step 1): not done. A skipped blind with a shop here is refused (`money_walks`' debug_assert); the shop you're in is both sides' and isn't walked, as before.
- (g) A test built in code of the play side's lift before the Big (now guarded only by the fixture `skip_or_play_big_blind_decides`, whose note says gap 21's Double Tags may rightly move it).
- (h) `before_boss` under three wins of the boss alone reads the blinds before it alone (since the review fixes), above it the ratio: where the two sides land either side of the cut-off on a board the Big grows (Green Joker, Space Joker), the growth counts on one side only (n 300: 10 / 3 against 9 / 2 wins parts them 3.3×, by one run); the ratio is noisy at 3-6 boss wins too (before as well). One formula across it: the Big's own chance always, times the growth factor (the chain's wins over the boss alone's on the runs the Big was won) only where the paired runs show it (`compare::better_by`, as `Ahead` gates its shifts). Worth: only where both sides' boss chances are near `three_wins` (mostly floored there); not counted.
- (j) A skip where both sides' chance through this ante is at the floor: the register gives the verdict to the long run (skip-or-play "close": "a round hopeless both ways leaves the rest to decide", tried at the page's 300 rounds), and at the bot's 100 the floor (3 wins in 33) flattens both sides, so the tag's money decides and the shop playing keeps is never counted. The benchmark's 8faf446 batch took 9 such skips in 7 of 25 runs (12 in 8 at 0e95d7f); 2 of the 15 runs got through that ante (at most 0.45 shown), two died with the skip's money unspent ($62, $72). The owner's answer, 2026-12-07 (docs/owner-view.md): play there, keeping the shop. Changing it changes the register's skip-or-play "close" row quoted above; first step: say what the verdict is read on where both sides are at the floor (the shop playing keeps, which neither side's chance counts there), not a rule for this case alone. Worth: about 1 in 6 of the bot's skips; what the shop would have saved: not measured. _Amended 2026-12-09 by "The bot follows skip-or-play: measured" (docs/design.md's 56b00e3 paragraph; counted one verdict per run and ante, its last, the bot folder's `calib3.py`; corrected after an outside review the same day): at the same 3% floor, 3 such skips, none through. This ante's chance read at the ante's last blind select reads about as shown under 10% (32, 0.4 expected, 2 through); read at the Small it got through more often, lifted inside the ante by a skip's packs: Meteor's planets, which the skip side's chance counts on your top hand alone (advise.rs `tag_meteor`, its long run the others too; BAVANG21 Ante 4: the skip side 0.08, then 8 planets on four hands, The Wall 0.02 → 0.48 before any shop), and a later skip's packs the Small's verdict can't hold (BAVANG16 Ante 6: no buy at −$9, Charm's packs at the Big 0.12 → 0.39). The next ante's chance under 10% reads low: 73 verdicts, 1.1 expected (6.6 with each counted at the walk's resolution, 3 in 33 at least), 14 through, 12 of them from a chance this ante of 10% or more. Why isn't measured. Not the walk's 3-win gate (a first reading said so: under 3 wins a find counts by its mean score, value.rs `Scores::ratio_for`, and dropping the gate moves those walks little, per the outside review's replay). What the next ante's walk leaves out, read in the code: packs, planets and tarots (the walk's shops draw jokers only, value.rs `money_value_walks`), and selling your own jokers for a find (skip-or-play's walks start from `Start::board`, no jokers of yours offered: a full board gets one slot), the gap "One estimate of what money buys" is about. First step: on the next-ante verdicts under 10% that got through, what the run did before that boss (packs, sales, planets), against the walk's own buys. In the 412d099 batch 10 such skips in 6 of 25 runs (both sides at 3% or less), and all 6 died in that ante, three with $46, $52 and $127 unspent (BAVANG02, 19, 24; BAVANG24 took a Handy Tag's $123 at Ante 8's Small Blind and skipped the Big too: no shop left to spend it in).
- (k) A tag that pays money (Investment, Economy, Speed, Handy, Garbage) where the skip gives up this ante's chance for money later: BAVANG14 and 15 met the 8faf446 batch's Ante 1 Big Blind screens again in the 56b00e3 batch (their runs replay them: play 0.87 against skip 0.73, and 0.91 against 0.77, skipped for Investment, both dead at that ante's boss with no joker, The Club and The Psychic; on BAVANG14 the bot had passed up Ceremonial Dagger from a Buffoon Pack too); new ones giving up 5 points or more, 3 (BAVANG16 the Ante 1 Big, BAVANG20 the Ante 3 Big, dead at The House, BAVANG24 an Ante 2 Small Economy), 2 through at 2.3 expected: nothing a count can tell yet (docs/design.md's 56b00e3 paragraph). On all four kept screens this ante's chance times the next ante's alone leans to the skip (BAVANG14 0.73 × 0.86 = 0.628 against 0.875 × 0.705 = 0.617; BAVANG15 0.670 against 0.653; BAVANG20 0.205 against 0.190; BAVANG24 0.64 against 0.48), on BAVANG14 and 15 under 3% apart (1.8% and 2.5%), which alone wouldn't clear skip-or-play's "close", at least 3%; on BAVANG14 so is the rest without the next ante's lift (the long run 1.047 → 1.256 for $25 at Ante 1, ×1.095, the strength ×1.101: 1.007), so the skip takes both, the money's lift of the next ante's chance and the long run and strength. Things to check there, each read in the code and not yet measured: the next ante's walk spends the money on jokers only (as (j)'s amendment); the long run takes the $25 that pays after the boss as money held now (advise.rs skip-or-play, `skip_long`'s `Gain::money(held + money + later)`; a review's estimate, not measured: BAVANG14's 1.256 about 1.21, still skip); BAVANG15's screens (the bot's and the owner's) already hold an Investment Tag from the Small, which no walk or long run counts ((a5) above), so its second $25 is read on the steep part of the money's curve; the Double Tags' copies ($75 on BAVANG20, $48 on BAVANG24) go into the skip side's next ante, strength and long run, the Doubles playing keeps into its long run only (gap 21). The owner played BAVANG15's Ante 1 Big (their run, 2026-12-05, won); the advice on their screen says skip, 0.869 against 0.663. First step: on the kept screens (`bot/shops/BAVANG14-10/a1-r1-004-blind.jkr`, `BAVANG15-10/a1-r0-001`, `BAVANG20-10/a3-r7-027`, `BAVANG24-13/a2-r3-007`, the owner's `history/BAVANG15/1796481897837-a1-r0-BlindSelect.jkr`), the next ante's chance with and without the money and with the held tag counted, and this ante's chance on the board the skip leaves against Best play's own play of the same rounds; fixture candidates there once one of these is shown wrong (no judge of skip verdicts says which side is right). Worth: 5 of the batch's 62 skips, 3 of them runs that ended in that ante; not measured past this batch. In the 412d099 batch BAVANG14 and 15 died there again, on the same bosses with no joker (0.73 and 0.77 shown).
- The money's walk against the shop judge with a player buying under the bar (the card's step 4) is step 2 of the parked card "The money's walk on a board with rentals against a judge that spends for rent", not repeated here; that card runs it on the 12 rental shops, so run it on all 25 `money_finds` shops there (the register row's measure).

Changes the advice (valuation: advise.rs skip-or-play, `money_walks`, `value::Ahead`). Test level 1: the snapshot; the owner's Small-Blind selects (there's no judge of skip verdicts, so say so); the shop check where a walk moves.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 39 (its "Done 2026-12-02" and "Left"), gap 16's money cards, the register's money's walk and `value::Ahead` rows; advise.rs the skip-or-play block (`upcoming_spec`, `Ctx::with_ahead`), `hold_plan`/`hold_at`, `shop_measure`, `rank_options`; advise/value.rs `Ahead::with_lifts`, `before_boss`, `money_walks`/`walk_policies`, `money_value_by_shop`; advise/compare.rs `Noise`.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, docs/design.md gap 39 whole.
2. (a) is done but for (a1)-(a4): take them by their Worth lines. (b): size the Big Blind's share of the find for the Big where the boss is hard for its own rule, or say why not (A7LD1T91 a3-r5). (c): only on the owner's word about rent. (d): apply the patch's ladder, choose gap 16's hold-to shop by the walk, run the shop check and shop_judge. (e): chain the blind on offer on the play side. (f): start both sides' walks in the shop you're in. (g): the test. (h): one formula across the cut-off.
3. Prove per CLAUDE.md step 4: the `skip_verdict` fixtures, the owner samples in the fixtures repo's `patches/gap39-owner-samples-2026-12-03.txt` (45 Small Blind selects with a valued tag, 30 Big Blind selects, 12 shops after a boss, 11 Juggle Small selects, each with the owner's choice), the shop check where a walk moves.

Done = (a1)-(a4) done or parked, the Big Blind's lift is sized for the Big, the play side carries what the Small leaves, both sides' walks start in the shop you're in, and (d) is judged.
```

## The bot buys both jokers of a pair

Where: any (a bot run)

_Moved up 2026-12-23 by the direction check: the bot should do what the advice says, and it is small. The refused Negative joker it names (BalatroBot's `buy`) is in the 56b00e3 batch's refusals too._

_Found 2026-12-05 by "Shop combos: jokers bought together and future partners" (e60f13a, cloud session)._

Worth: a pair ranks first on 3 of 34 checked shops that show two jokers the money pays for (about 1 in 11 such screens); how far the bot's second buy moves a run there: not measured (the judge puts the advice's own pair +0.077 and +0.019 above the pick it replaced first on two of the three, gap 23). Until the bot follows it, a run's pair is the first joker bought and whatever the next analysis ranks first: on the three that ranks the second step first on I6XKKH65 a2-r3, first but tied with the Spectral Pack on RB51DNGQ a3-r6, tied with leaving on EH6FFRAK a5-r10 (gap 23, 2026-12-05), so the bot's runs already buy most pairs and this card closes the tied cases.

What's wrong: the analysis's top option can be a pair ("A + B", `then` naming the second joker, its `key`, `cost` and sale `sell_index`/`sell_key`). `tools/botrun.py` `take()` buys the option's `key` and sells its `sell_key`, then analyses again, so it carries out the first step only. It should make the second step too (sell `then.sell_key` if set, buy `then.key`), checking the shop still shows it, and report in `not_followed` when the game refuses.

Test level 2: one bot run of about 20 minutes on a seed where a pair ranks first (I6XKKH65's Ante 2 shop is the owner's; any shop the analysis puts a pair first on), the game's refusals and errors read.

_Seen 2026-12-07 by the benchmark's 8faf446 batch (1 of 25 runs): at BAVANG09 a7-r19 ($55, a full row) the pair Gros Michel (Negative) + Blueprint ranked first (0.461); its sale of Card Sharp went through and the buy of the Negative Gros Michel was refused ("joker slots are full. Current: 5, Limit: 5"); the bot then bought Blueprint into the freed slot, and the Negative Gros Michel, ranked first after that, wasn't tried again in that shop (`shop`'s `failed` set keeps a refused option out). The bot's BalatroBot `buy` counts the slots without the Negative edition, where the game lets a Negative joker into a full row (button_callbacks.lua `G.FUNCS.check_for_buy_space`); its `pack` was patched the same way (tools/botrun.py's docstring). Patch `buy` likewise (the original kept as `.bak`)._

_Seen again 2026-12-23 in the 412d099 batch: 4 Negative jokers the advice ranked first refused on a full row in 3 of 25 runs (The Duo and Droll Joker, BAVANG04; Swashbuckler, BAVANG11; Photograph, BAVANG23), over half of all that batch didn't follow (7 items in 5 runs)._

## The bot leaves out the work it never acts on: the outlook, a blind select with nothing to decide, an open pack's background

Where: any (the bot's kept states; the fields botrun reads)

_Moved up 2026-12-23 by the direction check: it makes every later batch shorter: 1.8 of 15.1 hours measured, the rest unknown._

_Found 2026-12-07 by the outside review of 9578dc9~1..3571c33, on the owner's question for speed "not at the expense of the quality of outcome". From an analysis the bot reads only `options`, `order`, `best_play`, `time_limit` and `shop_tie` (`tools/botrun.py`); never the outlook, and it doesn't reroll the boss ("The bot rerolls the boss where the advice says", parked). In the 8faf446 batch (15.1 hours): the outlook took 1.0 hours over every screen; the 113 boss blind selects 50 minutes (45 without the outlook), where the bot acts on nothing but the joker order; at a blind select the "shop options" and "saves" steps (54 of 167 minutes; 340 of 355 have no options) make the planets' and tarots' values, part of which feeds skip-or-play through `Spending`; an open pack's analysis (192 minutes) values the shop behind it too, which the bot analyses again once the pack closes; a blind's quick pass makes the jokers' shares, the order and the planets on offer before Best play starts (not measured)._

Worth: about 1.8 of the batch's 15.1 hours measured (the outlook and the boss blind selects), the rest not measured; at a budget, the same count buys more of what the bot acts on. No pick moves where a part left out feeds nothing the bot reads; the page keeps every part.

What's wrong: the bot pays for the page's panels. A bot mode (`analyze --bot`, botrun passing it) that leaves out, part by part, what feeds none of the fields botrun reads. Changes the analysis only in that mode (level 1).

Prompt:
```
1. Read tools/botrun.py (every field it reads from an analysis), advise.rs's steps (`lap`) and what each feeds.
2. One part at a time (the outlook first, then a boss blind select's steps past the order, an open pack's shop, the quick pass's steps before Best play): left out under `--bot` only where the fields botrun reads come out the same, checked on every fixture and on the 8faf446 batch's kept states (a script diffing those fields with and without `--bot`); the time saved by `tools/timing.py` on bot states.
3. botrun passes `--bot`; docs/design.md names the mode.

Done = the bot's analyses leave out what it never reads, with the fields it reads unchanged and the time saved measured.
```

## The shop judge's new play checked with the game: Chaos the Clown's rerolls, I6XKKH65's pair, the untested paths, leaving against "then walk out"

Where: any (card.lua read from Balatro.exe; the rest runs anywhere but should follow the read)

_Moved up 2026-12-23 by the direction check: gap 23's pairs can't be judged until it is done. Not beside the other shop judge cards (`shop_playon.rs`)._

_Found 2026-12-04 by "The shop judge plays a pair of jokers, and an option with the rest of its shop" (aad205f, cloud session) and its outside review's points, bundled on the owner's word._

Worth: it decides whether the judge's first two readings on the new play stand (I6XKKH65 a2-r3's pair −0.068 ± 0.028 below the Mega Buffoon Pack, WORSE; P4NKP4S7 a4-r10's Spectral Pack +0.106 ± 0.091 above a reroll, within) and whether gap 23's pairs can be judged by it; how far a judged pick moves: not measured. A tool, no advice change.

What's wrong, four checks on `crates/core/tests/shop_playon.rs` (docs/design.md gap 17's "How the picks were judged"):
1. Chaos the Clown: `next_reroll` gives the shop you're in one free reroll more for each Chaos the Clown bought since the save and one fewer for each sold, as card.lua `Card:add_to_deck` / `Card:remove_from_deck` were remembered in the cloud, not read. Read them (and `calculate_reroll_cost`'s clamp at 0) and fix `next_reroll` if they differ. I6XKKH65's pair sells Chaos the Clown, so its reading depends on this.
2. I6XKKH65 a2-r3: the pair's deficit is mostly the "cap" policy (−0.084 ± 0.030; "spend" −0.051 ± 0.040, within), why not traced. With `BAV_PLAYON_LEGS` at 12 trials, both options, say for each trial when Photograph and Hanging Chad are bought (this shop, after the pack's sales, or drawn again in a later shop) and what "cap" buys instead; then say whether the reading stands.
3. Paths no run exercised: the Credit Card floor (a saved shop holding Credit Card), the new errors (an eternal sale, e.g. `sell:j_order` on P4NKP4S7 a4-r10; a joker not on screen, e.g. `joker:j_blueprint` on I6XKKH65 a2-r3; a full row of eternals), a later step's pack or tarot (`step_seed` with a step past the first), the rest of the shop after a single joker, tarot, planet, voucher, Celestial or Arcana option, a Chaos the Clown bought (its free reroll). A few `BAV_PLAYON` lines at 2 trials each: each plays or errors as the module's doc says.
4. Leaving: it walks out while every option then shops the rest of this shop, so on a move to or from leaving the option is credited with what the policy does after it. Add an "option, then walk out" reading beside each option's (both policies, the same trials), printed and used by `shop_judge` for moves where one side is leaving, or report both; say how many of the 144 judge shops' moved picks have a side that's leaving.

_Amended 2026-12-05 (cloud session, e60f13a): gap 23's pair option landed; on I6XKKH65 a2-r3 the advice's own pair (Photograph + Hanging Chad, selling Marble Joker and Chaos the Clown) reads +0.019 ± 0.045 above the Mega Buffoon Pack (24 trials a policy, within), not yet reliable for the same Chaos rule. This card said the fixture's pending expect (Photograph alone above the pack) stood until it is done; that expect was replaced instead, as the fixture's note planned ("the fix that values the pair as one move names its own option here"), by the pair above the pack, resting on the owner's play of the pair, not on the judge, and leaning on gap 23 (c) (Chaos the Clown's free rerolls counted after it's sold, by how much not measured). If this card reads the pair WORSE, or gap 23 (c)'s fix drops it below the pack, that expect goes back to pending._

Test level 1: `cargo test`, clippy; the readings above rerun at 12 trials once 1 and 4 land; docs/design.md gap 17's paragraph and gap 23 amended with what holds.

## What's left of gap 17: the shop judge plays an option with the rest of its shop, and past the next ante's boss

Where: any (`crates/core/tests/shop_playon.rs`)

_Moved up 2026-12-23 by the direction check: the prompt's step 3 only: the judge stops at the next ante's boss, so it can't see what tarots, vouchers and eternals are for. The other letters stay for later. Not beside the other shop judge cards._

_Amended 2026-12-11 by "One estimate of what money buys: your board's walk with your jokers to swap, for every caller" (done, 4fa069a, cloud session; docs/design.md gap 17), what it left: (l) done 2026-12-12 ("Money past the cap and skip-or-play as the reviews found them", `MoneyCurve` carries your jokers to swap and those that run out): `LongRun::past_cap`'s own `Spending` curve walked your row with none of yours, and on a full row one free slot it doesn't have. (m) the tag's joker on the skip side (a Rare, Uncommon or Buffoon Tag) sells for half the pool's mean price of its rarity, where a joker Judgement, Wraith or The Soul creates sells for the mean of every joker of its rarity: one rule for a joker not seen yet. (n) `long_yours` (your jokers in `Spending`'s walk, since 2026-12-12 `LongRun::swap_ratios`) is measured on the first long run while the options are valued on `past_lr` where it's built: the same jokers, their By Ante 8 read on the other long run, so there an option's joker over the one it takes off (`added / gone`, `Spending::rerolls`) divides one long run's number by the other's and an even swap doesn't read exactly 1 (the second review of 2026-12-12). (o) the money tarots' reach walks start from `reach_now` (the tarots' own next-ante reach), the walk's jokers from `base_odds`' reach (`Yours::reach`): two readings of your board's reach, how far apart not measured. (p) the money tarots' win chance is read since by the shop ranking's own walk (`Kept::Chances`, the third review's finding; it summed each find's gain and with swaps read 1.0001 on a sure board): what's left is `Kept::Weighted`'s summed gains in the walks that still use it (reach, `hold_plan`), their lean with swaps not measured. (q) LVZ4W3KB a4-r9's Constellation (judged −0.021 ± 0.011 on the first after side): its row holds Sly Joker (perishable, 0 rounds left) and Mad Joker (4 left at Ante 4), which run out before Ante 8, so the long run didn't see the row full (`LongRun::full` reads `lasts`, never the let-go fates; written until 2026-12-12 as "let Odd Todd go") and `Spending` had none of your jokers to swap; your row then read the walk's one slot free (`open_slots`' `.max(1)`), Constellation's row with Constellation in it. Fixed 2026-12-12: such a row swaps your jokers that last (`LongRun::swap_ratios`) and reads the perishables' slots free (`Spending::with_running_out`), and no row reads a slot that isn't there; left: those slots read free from the walk's first shop, not when each runs out (heuristic, labelled). (r) the tag's joker is off the skip side's next-ante walks, the strength walk and since 2026-12-12 the chance walk too (its strength isn't counted there, gap 39; on the board at a ratio of 1 it took a slot and charged its rent: a lean against skipping the fourth review found). Counting its strength there (its rarity's pool mean at the horizon, as the long run's `rarity_avg`) is gap 39's. (s) skip-or-play's money past the cap (`gain_long`) reads `Spending::factor` on your row on both sides: the skip side's tag joker not on it (`option_factor` on `tag_joker`'s row would). (t) the Buffoon Tag's joker is priced as the pool's mean over every rarity unweighted, where the pack's jokers come at the shop's rarity odds (`BoardChange::consumable` weights by `RARITY_ODDS`); a Mega Buffoon pack's second pick isn't on the walk's board and isn't labelled. (u) the money tarots' win chance clamps the two walks' difference once (`now + after − before`, then at most 1), where the shop ranking clamps each walk (`survival_with`): apart only on a sure board whose walk crosses 1 with the money. (v) an option's own By Ante 8, which `Spending` reads its joker by, includes its price and floor (`long_of`, a pack's `price`): the joker it puts on reads weaker by its price, as the pool's candidates do; and a Buffoon pick or a tag's joker is always swappable, though some come Eternal (`create_card`'s sticker rolls). (w) `Spending`'s joker an option puts on in a free slot is read at its By Ante 8 over your board, your jokers at theirs over a typical find in their place: two references (heuristic, in the register). (x) Ankh's kept joker in `Spending` (no By Ante 8 of its own, `added` none) reads 1 over its copy (`BoardChange::owned` divides the 1 over the board without those it takes off by the copy's ratio), below 1 wherever the copy beats a typical find, so the walk swaps it first and Ankh's money past the cap reads a little high (the independent review's L2; needs Ankh on offer with a free slot and money past the cap: not counted). (y) the card's (h) and (i): every walk now reads a joker of yours by `owned_share` with none floored, the one way (h) asked, but the patch's tie-break among your jokers alike (sell the one that pays least a round, money less rent) wasn't brought back (it needs its own test and full-row shop check); a find under three wins reads by its mean score on the `Kept::Chances` walks (`Scores::ratio_for`) and on the `Kept::Weighted` ones by what each caller gives it (skip-or-play's `measured_p`: none): whether (i) reads one way, not checked caller by caller. (z) the card's "a test per caller" is met for two of eight: skip-or-play's skip side (`skip_or_play_is_valued_and_told_apart_as_shop_options`, since 2026-12-12 a Rare Tag's `skip_next` and `skip_strength` equal to none's, its `skip_long` above) and `Spending::option_factor` (`money_past_the_cap_walks_the_row_an_option_leaves`, on a `Spending` it builds, so `with_yours` dropped at the caller goes unseen; since 2026-12-12 `money_past_the_cap_reads_a_swap_in_the_long_runs_own_unit` reads your jokers through `swap_yours` and the long run's own `long_mult` formula, and `LongRun::past_cap`'s curve); `Ahead`, the boss reroll's `next`, the play side, the money tarots' reach and `p_win` and `hold_plan` have none that a walk with none of yours would fail (the tests call the walks with their own start): a caller-level test each, on a built `Ctx` with a full row (the independent review's C3). (aa) skip-or-play's noise reads the two sides' slopes on different footings: playing's walk at ratio 1 at every chance (slope about 1), the skip side's re-reading `skip_ratio_at(x)` (`at_x`, `with_x`), so the skip side's error reads lower (ARDZK4QE a1-r0: 0.0206 → 0.0079, the verdict moved by the value, 0.081 apart); and by the review's probe the unclamped skip walk falls as its start chance rises (0.876 at 0.80 to 0.865 at 0.95), hidden in the value by the `.max(p0)` clamp but not in the slope: cause not traced (the independent review's L7). Found on the way: skip verdicts now see money buy swaps of your jokers (on a full row, where the phantom slot capped it, and on a row with a free slot once the walk fills it) (the measured moves: gap 17), with no judge of skip verdicts to say which reading is right (the queue's gap 39 card). (ab) Found 2026-12-12: on a row full now that the long run doesn't see full (a perishable runs out), an option on offer is read with no sale (`long_mult`: `sell` only where the long run sees the row full) while buying it now sells your weakest joker (`evaluate_candidate`'s `sell_index`), which may be one that lasts: its By Ante 8 then counts that joker kept, and the money's walk reads the row without it and the bought one at that By Ante 8 (`Spending::rerolls`); how often a lasting joker is the one sold there, not counted. And `replaced_ratios` gives back a typical find's share (ratio 1) for a pool joker read with no sale on a full row (a Negative), where none was taken off: pool jokers are read without an edition, so not met today. (ac) Found 2026-12-12 (its second review): the slots of your jokers that run out are read free only on a row full now that the long run doesn't see full (`LongRun::runs_out`); on a row with a free slot and a perishable or used-up joker that runs out, the walk reads the free slot alone, and an option bought into the last free slot doesn't switch it on (`runs_out` is your row's): 32 of the owner's shops with money past the cap ($30 over the interest cap) on such rows, 9 visits, 7 runs, 15 with one free slot (a checker's count); freeing them on every row (`from.slots` in `Spending::rerolls`) moves picks there, not measured. (ad) your jokers to swap (`LongRun::swap_ratios`) have no floor where an option's `long_mult` has `floor_for`: where the floor binds, a weak joker of yours and a copy of it on offer read apart (the second review of 2026-12-12; not counted). (ae) Found 2026-12-13 (the independent review, older than this card): the money's walk counts Chaos the Clown's free reroll from your row as it is now (`value.rs` `chaos`, read in every shop ahead) and in the shop you're in (`free_here`, the save's free rerolls left: the repeat outside review, 2026-12-16), so a sale of Chaos, or a swap of it on the walk, keeps its free reroll, where the shop judge takes it away; under N2ELPHBR a4-r12's reroll → sell Chaos the Clown (judged −0.055 ± 0.033 and +0.002 ± 0.023 on its two saves). The walk's start (`Start`, `BoardChange`) would carry the Chaos count it leaves._

_Amended 2026-12-06 by 53ad918's outside review's fixes (ad3602e): (f) done (a joker of yours taken off in next-ante strength costs its share, 1 − 1/x, the unit its give-back and a find's gain are in: `Kept::owned`); (j) done (`per_dollar` reads each joker where the first buy would put it, the joker it replaces counted only where its loss costs); (k) not traced: a found joker the walk replaces now sells (its sale back in the money), which raises the next-boss survival of the options that leave a slot free part of the way back (docs/design.md gap 17, "Done 2026-12-06": Card Sharp's sale on shop_bones_save_counted 0.375 before 53ad918, 0.319 on it, 0.341 now; Wily Joker's least, 0.091 → 0.050 → 0.056); why they fell isn't traced. The bars tried again under the reroll caps chosen raised them above where they were before 53ad918 (0.387), so the policy's budget (the bar chosen before the caps, `walk_policies`) is the likely rest; not kept, as they also lift leaving where money buys most (BLZMQ7NJ a3-r7: 0.443 → 0.495) and the walk already reads the money's lift high (`money_finds`); on the 144 judge shops they moved 8 picks (−0.054) where the kept version moves 5 (+0.055), the same WORSE pick on both. The patch is the fixtures repo's `patches/gap17b-rebars-2026-12-06.patch`. (k) parked, the 2026-12-05 trace step below too: `money_finds` can't settle the bars (their lift on leaving shows on one of its 25 shops, BLZMQ7NJ a3-r7, +0.052, within the judge's noise there; on its 12 full rows a lean under about 0.06 can't be seen), and the judge's 144 shops already put them below this version (the bars' one BETTER pick +0.048, this version's +0.161 a pick they don't move). Reopen when a `shop_judge` run puts an option that sells a joker or frees a slot above the advice's pick on a full row; then the patch, judged on that kind of shop. Against leaving the options with a free slot stay lower (Card Sharp's −0.057 → −0.137 → −0.121), mostly as leaving rose on 53ad918 (a full row's finds counted once). (i) stands, and next-ante strength has its own: `next_strength = own × finds / keep` multiplies a find's gain, read on your board, by the option's strength over yours (a bought joker at ×1.2 replaced by a find at ×1.5 reads 1.6, not 1.5). Not taken: the review's "a second find's give-back counted at ×0.6", kept as the heuristic is written (the give-back is part of that find's own gain, which the further-buy heuristic discounts); but `Kept::together` charges the joker of yours a later find replaces in full, so a swap for a better joker reads as a loss while its gain is under 1/0.6 of that joker's share (there before 53ad918; not measured). Also left: no unit test pins the refund or the bar's unit (a walk with two pool jokers draws them at random, so one needs a fixed draw); only the snapshot shows them. Also left: a swap the sold joker's money alone would pay for isn't bought (the price is checked before the sale; the game lets you sell first), as for your own jokers before._

_Amended 2026-12-05 by "The full-board double count in the money's walk (gap 17 (b))" (done, 53ad918; its review), three leftovers (2026-12-06: (f) and (j) done, (k) not traced, above): (i) the option's own board still multiplies the finds' gains (`Kept::together`'s `from ×`: a find's share of your board's scores counted as a share of the option's; the other unit error gap 17's "Left" names; likely part of `shop_money_tree_rich`'s Arcana Pack rising more than leaving with the give-back, not traced). (f) stands where it stood: the give-back is the replaced joker's share of your board (1 − m) in both kinds, so a find reads its own gain where the walk starts without that joker, and where the walk takes it off again next-ante strength still charges (f)'s (1 − m)²/m (the review caught a first version that gave back in (f)'s unit, x − 1, which read a find over a joker not taken off again that much high). (j) `per_dollar`, the bar's unit, reads each find beside every joker of yours, which a full row can't hold (`walk_policies`), and since this card at its free-slot gain (given back): on full rows it rose (one traced walk, shop_bones_save_counted: 0.00194 → 0.01188), so the bars above 0 got stricter there; build its trial where the buy would go, as the buy loop's `places`. (k) the walk isn't monotone in its finds' readings: on shop_bones_save_counted's sale of Card Sharp the next-ante walk reads its finds a little higher with the give-back (the bars with no rerolls: 244.8 → 247.0 per 1000 walks) but lower in the reroll phases (bar 0 with one reroll ahead 351.6 → 301.3, two 289.4 → 244.4, one in the shop here 317.9 → 258.8); shop_money_tree_rich's options that leave Erosion's slot empty fall too (sell Erosion 0.239 → 0.219, every pool joker's simulation replaced Erosion), where the give-back is exact. Not traced: the buy loop with rerolls (money spent on a find a reroll needed, which find takes the free slot, the bar and caps not tried together); first step: one walk at one reroll ahead traced both ways (buys, money left, the joker each find replaced; the `BAV_T17`/`BAV_NOGB` trace: the fixtures repo's `patches/gap17b-walk-trace-2026-12-05.patch`, on top of this commit). Worth: not measured; on 12 full-row shops the give-back moved leaving's lift ≤ 0.06._

_Amended 2026-12-05 by "Green Deck and the cash-out interest as the game pays them" (67ef701, cloud session), (h) the money paid while a round is played earns no interest: `LongRun::cash_out` pays the interest on the money held before the round, its rent off; the game reads it after the round is played (state_events.lua `end_round` pays Gold cards held with `ease_dollars`, scoring money as it scores, then `G.FUNCS.evaluate_round` reads `G.GAME.dollars`; docs/design.md gap 17). `sim::RoundResult::money` holds that money with the jokers' round-end money (`engine::won_round_money`), paid after the interest as the hands and discards left are. Fix: split it, carry both parts through the round money measure (`plain_round_cash`, `plain_round_cash_dealt`, `deck_income`, `money_board_on`, `money_difference`, `round_money_now`, `money_between`, `BoardChange::money`, `Start::money`, the walk's `round`) and the judge's cash-out (`shop_playon` `cash`), and `cash_out` takes the interest on the money held plus the first part. Only after "The full-board double count in the money's walk (gap 17 (b))", which rebuilds `Start` and `walk_policies`. Worth, a sensitivity on the owner's play, not a bound: on 349 of the owner's rounds with both a hand-select save before the first hand and the round-end save (rounds whose hands differ from the ante's, Burglar's and The Needle's, left out), the round money netted before the cash-out (Gold cards held and the jokers' round-end pay included) was nonzero in 53, and taking it out of that one cash-out's interest changes 28 of them, $30 in all ($0.09 a round; 27 and $31 if one rental gone mid-round, 628NURF2 Ante 1, is its rent); a choice that earns more in a round, and money held on into later cash-outs, can move more. An option's own share: not measured._

_Amended 2026-12-04: its (1), the judge playing an option with the rest of its shop (step 2 below), is its own card now, "The shop judge plays a pair of jokers, and an option with the rest of its shop", placed above "Shop combos" as its prerequisite; what's left here is the horizon (step 3) and the advice leftovers._

_Amended 2026-12-03 by the fixes to 71f96d9 (To the Moon as a rate in the long run), (g): on a board that owns a To the Moon, the money past the planet-level cap counts its interest (`past_money`) while the levels and their room read the jokers' money without it (`top_level`, `base_walk`'s room, the event split's spare and `levels_cap`, the walk's planets), so money an option adds or takes there (a money joker, rent, a sale, a price) can count both as levels and past the cap (at $45 with a joker paying $12 an ante: half a level an ante and $12 past the cap); and the rate's money past the line buys levels only, never events (a joker's money every ante splits between them on a board with Red Card or Flash Card). Fix: one measure of money every ante on `Projected`, the jokers' money plus 3 × (your To the Moons + `rate`) × the interest at your money, read by all of them; `fill_split_with`'s `every` then keeps only the below-the-line part. Tests: a `Spending` curve built (`Spending::new(..).curve()`), selling your To the Moon at $45 valued through `sold_now`; the To Do List offer's `long_mult` through `analyze`. Worth: no saved state, the owner's or the bot's, owns a To the Moon (27 of 10,966 mention one); the owner bought none of the 4 shop visits offering one (13 saved states). The final review also found: `analyze`'s `extra_money` (a held money card's worth, read by `Spending`) is keyed by option label, so two of one joker on offer with a money card held add its worth twice (key it by option index, as `ShopOption::offer`; 0 of 2,025 saved shops have two of one joker on offer); `fill_split_with` walks `without` and `one_off` twice when only the rate differs (same call). The one measure retires `one_off`, the sign-split clamp and `planets`/`saved` together._

_Amended 2026-12-02 by the revert of "One estimate of what money buys: your board's walk with your jokers to swap, for every caller" (d8ad2d3, fc9512b reverted the same day; that card is back, parked behind "The full-board double count in the money's walk (gap 17 (b))", with this amendment's other leftovers), one leftover that was there before it (done 2026-12-06, above): (f) the shop ranking's next-ante strength walk reads a joker of yours a find replaces as losing 1/m − 1 of your board's strength (m: your board's without it over yours, `owned_in(hz, &|_, m| m)`, through the inverting closure), where `Kept::Weighted` takes the whole gain, 1 − m: it charges the swap (1 − m)²/m too much (0.5 at m = 0.5, 0.05 at m = 0.8), consistent with `BoardChange::owned`'s multiplying of an added joker's ratio, which a fix must keep; Worth: every full row's `next_strength`, how far a pick moves: not measured._

_Amended 2026-12-01 by "The money's walk counts the income of the board each option leaves" (99a71d4, a3de62c, and the review's fixes in the same card) and two reviews, (c) the round money the walk still gets wrong (this card's advice half, as (a) and (b)): the walk's finds pay nothing and cost no rent, where the same joker bought as the shop's option pays its measured money (the walk leans toward a money joker now over one a shop later: Golden Joker, Rocket, Cloud 9, Business Card, Egg, a rental at stake 8); a joker of yours the walk sells for a find (or the one the option bought) stops paying what it adds on your board as it is, each past the draws' threshold on its own, so a copy counts twice (Blueprint copying Mail-In Rebate, on "sell Mail-In"); the walk picks the joker of yours a find replaces by its scores alone, not its money (F67C37FV a3-r6: Mail-In Rebate's $2.60 a round goes before Invisible Joker's none); a perishable's money counts past its last round; Rocket's rise at the bosses counted on no board (your own either); To Do List's hand held every round ahead (the game draws another at each round's end); Hieroglyph and Petroglyph not valued (their hand or discard less against the ante back). Already fixed in the card: the offer measured as the shop's or pack's card (edition, To Do List's hand), To the Moon as a change to the interest rate the walk pays on what it holds, a voucher's hands, discards or hand size in its walk's round money. Fix in `LongRun::money_between` (the one measure): the round money of the board the walk holds, the threshold passed once on its net change against yours; a find's round money (`engine::PAYS_MONEY`, measured once per key) and rent; the joker a find replaces the one whose loss costs least, money included. Prove with step 4 (the shop check, `money_finds`). Worth: how often the walk's finds are money jokers: not measured; Hieroglyph on offer in 82 of the owner's 2,025 saved shops (2026-12-01)._

_Amended 2026-11-29 by "One description of what a shop option does to your board" (277ce8d), two advice leftovers that aren't the judge's: (a) the board change an option makes that the walk still doesn't see: an Arcana or Spectral pack bought unopened (Judgement, Wraith, Ankh, Hex among its cards: the pack's option walks your board; an open pack's pick is seen), Ectoplasm's Negative slot (its option is "not valued"), and a full row with none of yours a find may take the place of (all Eternal) read as one slot free (`money_walks`' `open_slots` is at least 1, since ff02159), so Antimatter adds no slot there, and the joker Ankh or Hex keeps read without the scores of a Negative or Eternal joker beside it (the walk carries only the scores of the jokers a find may take the place of: Hex's kept one reads low where a Negative is destroyed with it, Ankh's copy is read as the mean of those, not of every pick); Worth: 35 of the owner's 2,027 saved shops hold Judgement or The Fool, none a readable Wraith, The Soul, Ankh, Hex or Antimatter; 72 of the 347 saved open Arcana and Spectral packs hold Judgement, The Soul, Wraith, Ankh or Hex (so about a fifth of such packs bought); the all-Eternal full row: not counted (the bot's eternal-filled boards more than the owner's). (b) the full-board double count: its own card since 2026-12-02, "The full-board double count in the money's walk (gap 17 (b))" (its text moved there)._

_Amended 2026-11-27 by "The money's walk caps the rerolls of the shop you're in apart from the shops ahead": the advice now credits every option that stays in the shop with this shop's rerolls where they pay, which (1) leaves out wherever an option's walk does reroll here (13 of 38 staying walks on P4NKP4S7 a3-r7). Its 3 moved top picks on the 144 shops aren't such: a trace shows the walks of leaving → The Chariot (1RVL49LQ a4-r8, −0.012 ± 0.033) and leaving → Celestial Pack (P4NKP4S7 a2-r4, −0.033 ± 0.023) reroll none here, so those are judged (both leaning worse, inside two standard errors); a pick that moves because its walk rerolls here would be leaned against by (1)._

_Amended 2026-11-22 by "Money held on boards without rentals" (closed, gap 40): three spends below the interest line on the owner's rental-free boards lead only past the next ante's boss, where this judge stops: fixture `shop_gluttonous_spent_below_interest` (its `pending_expect` now waits on gap 17: the judge a wash, the advice +0.042), 545MMUWQ a2-r4 Buffoon Pack at $18 and LVZ4W3KB a2-r5 reroll at $19 (a sure win now; the judge −0.001, −0.003). The judge also keeps a bought perishable joker for good (`shop_playon.rs`, the bought `Held` carries no perish count)._

_Found 2026-11-20 by "The shop judge plays tarots and tarot packs": the judge (`tests/shop_playon.rs`) now plays tarots, spectrals, Arcana and Spectral packs and Seed Money, and judged gap 17's 17 tarot-related moved picks: 16 within their errors, 1 worse, summing +0.02, inconclusive about the tarot valuation (docs/design.md gap 17). Two limits of the judge keep it from saying more: (1) every option but the money's was played as itself and then leaving the shop (done 2026-12-04 by "The shop judge plays a pair of jokers, and an option with the rest of its shop": the rest of the shop is played after every option; P4NKP4S7 a4-r10's $4 Spectral Pack now +0.106 ± 0.091 above the reroll, within, where it read WORSE on bd53fb5 and within (−0.098 ± 0.074) on the judge just before, about half the swing the frame's (docs/design.md gap 17); the 17 tarot moves not judged again); (2) it stops at the next ante's boss, while the advice values a deck change, a pack's pick and Seed Money by Ante 8, so most of their worth is past what it sees. Also left: 12 trials a policy, errors 0.01-0.13 a move; a tarot held for a better moment, a second deck change on one that destroyed or added cards (left unused). A tool (`tests/shop_playon.rs`), no advice change; the card "The shop judge judges a change's moved top picks end to end" uses the same tool._

Worth: 12 of the 17 tarot moves are a reroll against a pack or a tarot, which (1) leans on wherever the money buys both; how many of the 144 judge shops hold money for both, not measured. (2) touches every deck change, pack pick and voucher the judge plays; how far past the next ante's boss they move a run, not measured. (3) Found 2026-11-25 by "The shop judge judges a change's moved top picks end to end": on today's code (dd89b45) the judge (with every option walking out after itself, before 2026-12-04; not judged again) puts 8I93CDBG a1-r1's Buffoon Pack −0.136 ± 0.038 below Chaos the Clown (Foil), clearly worse, and today's advice still ranks the pack first there; one shop, the judge stopping at the next ante's boss where the pack's pick is valued by Ante 8, so (2)'s limit may be all of it; `shop_judge` (gap 17) judges it in a minute.

Background:

_Amended 2026-12-21 by "Money past the cap after 25e5dac" (done; docs/design.md gap 17), what it leaves of the letters below: (ac) done (a joker that runs out holds its place on the walk of money past the cap until a find takes it or it runs out, on every row). (w) gone (one reading for every joker there: over a typical find in its place, on the board the option leaves). (x) no longer in `Spending` (a joker the long run lets go reads there as a typical find's place). (h) also covers a perishable's money and To the Moon's interest at its last round's end: every walk, `LongRun::round_money_now` and `ante_money` pay them, the game's debuff stops them (state_events.lua `end_round` calls `Card:calculate_perishable` before `evaluate_round` pays). (ab), (ad) and (ae) stand. New, none measured: (af) `Kept::Chances` and next-ante strength (the shop's chances, the tarots', skip-or-play's walks) still mix two units: a joker the option bought in place of yours costs 1 − 1/(its ratio × yours') where a find is given back 1 − 1/yours', so a weaker find can take a stronger bought joker's place. (ag) a Negative rental that runs out or is let go has its rent paid on to Ante 8 on the walk of money past the cap. (ah) a pair's two aren't places a find may take there, and a Buffoon pack's pick is read there with the pack's price in its By Ante 8. (ai) `LongRun::long_of_grown` runs `round_effect_long` on your own joker's copy in `swap_ratios`, which `l0` and `sold_base` don't (only DNA's deck copy differs; no owner's state holds a sellable DNA on a full row past the cap). From its reviews of 2026-12-22, none sized: (aj) a joker the first long run keeps and the second (`past_cap`) lets go isn't stopped on that one's walk (`Spending::rerolls`, `told`): its rent runs to Ante 8 there while the board's own flow has it gone, and its place stays at its first reading. (ak) a joker that's let go or runs out, replaced by an Eternal or a pair, stops its rent and money at once on the option's walk, so such a swap still reads low past the cap (a sale read ×0.96 that way until 2026-12-22). (al) a rental that runs out saves its later rounds' rent when it's sold now, up to $3 a round, counted nowhere; and one Hex or Ankh destroys is paid its sale on the walk. (am) two of your jokers that read alike on the walk go by their order in the row, so with a let-go joker and a running-out rental the sale of one can read a little off your row (with (y)). (an) of the card's "every reachable state": past the cap the shop check ran on all 99 owner's states with a slot free before the win ante, but on samples of the full rows (77 of 265) and the win ante (24 of 100). For (ab): the option's own value is the thing to fix there (`long_mult` with `c.sell_index` on any row full now, over `sold_base`): read over a typical find in the place of the one that runs out it's already in the walk's unit._

```
balatro-advisor (Rust, this folder): tests/shop_playon.rs plays a shop option on against leaving through the shops to the next ante's boss (two policies, spend and cap, paired trials), reporting the two bosses' joint chance; docs/design.md gap 17 ("How the picks were judged", "Left"). Since 2026-12-04 every option's branch shops the rest of this shop after it (`Visit::Rest`); its free rerolls follow the Chaos the Clowns held, a sale or buy changing them, as card.lua `Card:add_to_deck` / `remove_from_deck` were remembered in the cloud, not read (the card "The shop judge's new play checked with the game" reads them).
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, gap 17 whole, tests/shop_playon.rs.
2. Let an option's branch go on shopping this shop after it as the policy does (its rerolls and buys), leaving as before, and check on P4NKP4S7 a4-r10 and two other tarot moves of gap 17 that a cheap pack no longer loses to a reroll by the frame alone.
3. Measure what a horizon to the ante after the next boss (or the run's end on a few states) costs in time and moves on gap 17's 17 tarot moves; keep it if it tells more apart within an hour.
4. Record in gap 17, cargo test exit 0, clippy, commit with the `tools:` prefix and push.

Done = the judge plays an option with the rest of its shop, and its horizon measured.
```

## The money's walk on a board with rentals against a judge that spends for rent

Where: any (the shop judge on saved shops)

_Moved up 2026-12-23 by the direction check: highest-rated gap 17: with a rental the advice expects too much from its money, on 12 of the 25 shops checked. Not beside the other shop judge cards._

Worth: 12 of the 25 `money_finds` shops hold a rental; there the advice's lift from the money reads 0.063 high at the next ante's boss against the judge's "spend8" (mean absolute error 0.093), 0.020 high against the best of its three policies shop by shop (0.067), against 0.006 and −0.017 on the 13 without. Not measured over the history: how many of the owner's shops hold a rental, and how far it moves a pick (the lift is leaving's, which every option is compared against).

_Found 2026-11-28 by "The shop judge charges rent as the game does". Both now charge $3 a rental at each round's end before the interest (the walk: `Start.rent` from `board_rent`, `cashed_out`; the judge: `cash` in crates/core/tests/shop_playon.rs). The judge's next-ante chance fell on all 12 rental shops (median −0.15, EH6FFRAK a2-r2 −0.48). Much of the lean against spend8 is the judge's policy, not the walk: spend8 and spend buy down to $2-3, and the rent then takes the interest (EH6FFRAK a2-r2: cap 0.744, spend8 0.452, the advice 0.648). A lean against every policy stays on 8I93CDBG a3-r6 (the advice 0.245, the judge 0.093 at best), CFWUUN7H a1-r2, BLZMQ7NJ a3-r7, RB51DNGQ a3-r7. Per-shop numbers: the commit that added the judge's rent._

Prompt:
```
1. Read gap 17's money_finds paragraph and the register row "The money's walk".
2. The judge: a policy that plays as the walk chooses, its buy bar and reroll cap picked per shop on trials of their own (not the best of three on the same trials), so the walk is measured against spending that answers rent. Run money_finds (BAV_FINDS_QUICK) on the 12 rental shops with it.
3. What lean is left on the four shops named above: trace a walk and a judge branch there shop by shop (money after rent, what each buys and rerolls) and name where they part. Diagnose by the repo's workflow step 2 (what it can be worth) before any fix; a fix to the walk is an advice change (the full workflow), one to the judge a tool change.

Done = the walk on rental boards measured against a judge that spends for rent, and what's left named, fixed or recorded in gap 17 with its worth.
```

## By Ante 8 against the final bosses: the long run sees the boss the board must beat to win

Where: any (the owner's and the bot's saved shops)

_Moved up 2026-12-23 by the direction check: 3 of 56b00e3's 23 lost runs ended at Ante 8, and 3 of the owner's 10 that got there. Step 2 says what it could be worth before anything is built._

_Amended 2026-12-05 by the owner's BAVANG15 run: at Ante 6 with $72 the shop's top was leaving, and the owner asked "does the advisor show in some way how strong my joker board is for ante 8 boss? because if the eye is 78%, ante 8 must be rough and i should dig a bit more". They also named "win conditions" (a Double Tag on an Orbital Full House, Blackboard): the jumps in the Ante 8 boss's chance a run steers toward. Both are this card's question, the second seen from the page: where the board stands against the boss it must beat._

_Found 2026-11-22 by "The next ante's boss read as the game draws it", from the owner's words of 2026-11-19 ("a better player than me or the bot could already anticipate earlier which of the ante 8 blinds they actually have chance to beat and play these odds and prepare accordingly"). Since that card the next ante's boss is the one the game draws (at Ante 7 a showdown boss, Violet Vessel 1 time in 5), but at Antes 5-6 only the long run (By Ante 8) could see a final boss the board can't beat, and it plays its rounds with no boss and no target (`value.rs` `long_spec`): what it values is strength, not getting through Ante 8's boss. docs/design.md gap 13's general fix (the projection's horizon is the run's end) is the same work (gap 13 (b)). Changes valuation (the long run)._

Worth: 10 of the owner's 52 runs reached Ante 8 (7 won, 3 not: GA74B7U3 lost at Amber Acorn; tools/status.py 2026-11-22); the bot's runs on recent code end there on 2 of 3 seeds (Q815VJET at Violet Vessel). How far a pick at Antes 5-6 moves: not measured.

Prompt:
```
1. Read docs/design.md gap 13 (its general fix and (b)), `value.rs` `LongRun` and `long_spec`, `next_boss_pool` and `Scores::mixed` (the next ante read over the bosses the game can draw).
2. Diagnose first (CLAUDE.md "Refining the advice" step 2): on the owner's and the bot's shops at Antes 5-6, how By Ante 8 ranks options against a projection that must also get through Ante 8's boss (the five showdown bosses, each as likely); say what it can be worth at most before building.
3. If worth it: the long run's horizon is the run's end, its last round Ante 8's boss over the showdown pool, and what's past it counts nothing; prove per step 4 (its effect lies past the next ante's boss: runs on seeds that reach Ante 8).

Done = By Ante 8 values getting through Ante 8's boss, or the card closed with the evidence that it moves nothing. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The money's finds combined on the hands they act on (gap 17)

Where: any (saved shops; the patch is in the fixtures repo)

_Moved up 2026-12-23 by the direction check: highest-rated gap 17, but little room is known (1 of 25 shops moved): stop after step 2 if the two causes can't be told apart. Not beside "Typical hands moved on by the engine's own after-hand step" (step 2 measures with what it changes)._

Worth: every shop the money's walk reads (every shop with money to spend; the 144 judge shops); how far a better combination can move a pick: not measured (the version tried moved the first ranking's top option on 1 of the 25 `money_finds` shops, an Arcana Pack → leaving). On `money_finds` itself there's little room: on the 13 shops without a rental today's adding reads the next ante's boss 0.006 high (mean absolute error 0.045, about the judge's own error a shop), so only picks can show a gain.

_Found 2026-11-29 by "The money's finds combined by what each joker does (gap 17)" (docs/design.md gap 17, "Tried 2026-11-29"). Changes valuation (`Kept::Chances`, the walk's `together`) and the engine's trace (each joker's own steps, in the saved patch); slow shop checks._

Background:
```
balatro-advisor (Rust, this folder): the money's walk (`money_value_with`, `Kept::Chances`) adds the gains of the jokers it finds on your board's scores. Combined as the game puts a score together instead (each joker's Chips, Mult added and ×Mult from its own scoring steps on its board's typical hands; +Chips and +Mult adding within their term, the terms and ×Mult multiplying; a joker with no step of its own multiplying), the walk read the next ante's boss 0.072 high against the money played on where adding reads 0.006 high (the 13 shops without a rental). Why isn't proven, two causes not told apart: each find's gain is measured alone on your typical hands, and jokers acting on different hands may not stack (whatif on S1XKN84L a1-r1's empty board, one pair a case, on the share of the target reached, which a round cuts at the target: Sly + Jolly, both on a Pair, ×4.13 against 4.35 multiplied; Sly + Crazy, a Pair and a Straight, ×2.83 against the better one alone's 2.67; but Jolly + Jolly ×3.97 against 4.8 added within Mult); and the jokers with no scoring step (retriggers, rule changes) multiplied. The tried patch, the engine's parts included (`score::joker_parts`, `sim::typical_hands_parts`, `Parts`, `Owned::combined`, two unit tests), is `tests/fixtures/private/patches/gap17-finds-by-parts-57af726.diff` (the fixtures repo) against 57af726 (it also holds a temporary `BAV_DIAG_PARTS` print to drop); the card "One description of what a shop option does to your board" moves the walk into value.rs, so after it the patch needs porting.
```

Prompt:
```
1. Read docs/design.md gap 17 ("Tried 2026-11-29") and the register row "The money's walk"; apply or port the patch and check it builds and its two unit tests pass.
2. Diagnose first: tell the two causes apart. On the 25 `money_finds` shops, the walk's units (each find's `Scores::ratio_for` multiplier, or the typical hands' mean score, which no target cuts) for pairs the walk buys together, against the same pair simulated together: same hands against different ones (the hand types their typical hands play, `sim::typical_hands_detail`), and the jokers with no step of their own added rather than multiplied.
3. Fix what step 2 shows: the finds combined on the hands they act on (each joker's parts by the hand its typical hands play, the hand a board of them plays the best one), as the game's score combines them on one hand. Measure the advice's lift alone (`analyze --json`, leaving's `survive` and `survive_next` less the board's chances, as `money_finds` reads it: about 50 minutes for the 25) against the judge's numbers from its last run if the judge's leaving hasn't changed since, else `money_finds` in full; then the 144 shop picks and the judge on every moved one.
4. Prove it with step 4 in full, the reviewer, update docs/design.md (gap 17, the register), commit with the `valuation:` prefix and push to main.

Done = the finds combined as the game combines them on the hands they act on, measured and judged, or the numbers recorded in gap 17.
```

## The analysis panics on the save between selecting the boss and its first hand

Where: any (one saved state)

_Moved up 2026-12-23 by the direction check: small: a crash, where the page and the bot get no advice._

_Found 2026-11-22 by "Boss rerolls valued and advised…": `analyze` on GA74B7U3's `1792437998038-a8-r23-BlindSelect.jkr` (screen blind_select, the boss's state already Current, nothing scored) panics at `ctx.specs[key_round]` with no specs (advise.rs, the shop-swap rounds; the base build too, so it predates this). Changes nothing valued: the analysis should give the boss's blind, or skip the save._

Worth: one save of 31 sampled; how many such saves the history holds, and what the live page shows on one, not counted.

## The bot's money by ante on today's code: a ledger of what comes in and goes out

Where: any (the batch's runs, in the data repo)

_Moved up 2026-12-23 by the direction check: the 412d099 batch (done that evening, `tools/status.py --bench`) is its data, so it needs no runs of its own. 12 of 56b00e3's 23 lost runs had a shop with $25 or more._

Worth: not measured. The bot's money at a round's first shop was $10/$13/$19 at Antes 2-4 against the owner's $17/$25/$27 at 2bd251f (2026-10-30, 126 commits ago); on the owner's shops today's advice takes something about as often as the owner and its joker buys below the interest line are right by the shop judge (docs/design.md gap 40, closed 2026-11-22), so whatever gap is left would be in the bot's own boards, skips and spending amounts, which a first-pick comparison can't see. One pointer: A7LD1T91 at 3328b3a, $10 → $0 at Ante 2 buying only Hanging Chad (about $6 more on rerolls or packs), 6 of 9 blinds played at Antes 2-4, next-round income $1-13 against the owner's $8-34. Bot money before 1c91aa0 (2026-12-05) is short: from the second round each shop had the round before's payout in place of its own, a median $4 short at Antes 2-6 in the 0e95d7f batch (this round's total less round 1's), so part of the gap above, how much not measured (the runs diverge after the first short shop).

_Found 2026-11-22 by "Money held on boards without rentals" and its fan-out review: the card's step 2 asked for a money ledger for both sides, round by round to Ante 4 (in: blind rewards, interest, hand money, tags, sales; out: each joker, pack, reroll, voucher, rent, money lost to a buy sold again); built only as money at each shop's start and end (scratch `ledger.py`, not kept), on three bot runs 15-19 commits old. A tools measurement; needs bot runs on today's code._

Prompt:
```
1. Read docs/design.md gap 40 and the bot bench paragraph; tools/botrun.py's log lines (each shop line has the money and options; actions follow).
2. A ledger script (tools/, kept): per round to Ante 4, money in by source and out by kind, for a bot run's saved screens (bot/shops/<run>/) and an owner run's history, side by side for one seed (tools/compare_runs.py may hold most of it).
3. Bot runs on today's code sized to the question (CLAUDE.md level 3: the seeds where the money gap showed), then the ledger: where the bot's money goes against the owner's, by kind. Say which part is skips (docs/design.md's benchmark paragraph, the 56b00e3 skip measurement: `--never-skip` pairs), which is spending, which is a weaker board's income.

Done = the bot's money gap on today's code, measured and split by cause, or shown gone. Claim it by the queue header's rule; finishing, delete your claim file.
```

## What's left of gap 31: a held Aura, a refused use with no move without it, buying with the slots full, a use beside a tag's pack

Where: any (the bot's native game for the last check: `tools/livecheck.py`)

_Moved up 2026-12-23 by the direction check: step 1 counts the refusals in the running batch, the first since the bot buys shop tarots; stop there if they are few._

_In play: nothing on the page; the bot leaves a card the advice would have it take or use._

_What is left of "What's left of gap 31: the bot buys shop tarots that go on cards" (its (a) done 2026-12-22, d816bc2; the letters are that card's). (b) When the game refuses a use Best play names, the bot plays the best listed move without a use, but Best play lists 4 next moves, and in 8 of the 26 states of the owner's where it names one, all 4 use it too ("blind: no move without X listed"). (c) A held Aura, or a shop's, can't be given its card through BalatroBot's `use` (use.lua selects cards only for a consumable with `max_highlighted`). (d) A card in hand is matched to the deck ignoring a perma bonus (docs/design.md gap 31, "Not fixed, as small"). (e) With the consumable slots full the bot can't buy a planet or a tarot it would use at once, where the game's "buy and use" needs no slot (button_callbacks.lua `can_buy_and_use`; BalatroBot's buy.lua refuses); held tarots fill the slots more often since (a). (f) A held tarot the advice would use on the hand a tag's open pack deals stays held: the game allows it there, BalatroBot's `use` only in a blind or a shop (use.lua `requires_state`)._

_Counted 2026-12-23 in the 412d099 batch, the first since d816bc2 (step 1): (e) "consumable slots are full" 0 times, "needs a free consumable slot" 1 (Justice, BAVANG19); (f) "with a pack open" 2, both Justice in one run (BAVANG16). Beside them `blind_cards`: 13 tarots that go on cards bought for a blind in 10 of 25 runs, 18 used, 4 left unused at the end (The Moon three times, The Star). A handful: by step 1 the rest can go back to parked; what the 3 cost isn't measured._

Worth: (b) only after a refused use: none in the live checks of 2026-12-22 and 2026-12-23 or in 2 bot runs of 2026-11-15; (c) none of 130 blind states of the owner's holding a tarot that goes on cards holds an Aura; (d) none of those 130 holds two cards alike but for a perma bonus; (e) not measured: count "consumable slots are full" and "needs a free consumable slot" in `not_followed`, and `blind_cards`, in the first batch after d816bc2; (f) 6 times in the one live check that met a Charm Tag (BAVANG08 a3-r6, 3 Mega Arcana packs, The Empress held and used in the blind after): count "with a pack open" there too.

Background:
```
balatro-advisor (Rust, this folder; the bot is Python). tools/botrun.py `take`, `why_not_tarot`, `tarot_to_use`, `play_hand` (the uses before a move, the move without a use after a refusal), `USE_CANT_SELECT`; BalatroBot's use.lua and buy.lua in the bot's BotMods; docs/design.md gap 31 and the bot bench paragraph; Best play's 4 next moves (advise/play.rs, `alternatives`).
```

Prompt:
```
1. Count (e) and (f) in the first batch after d816bc2 (the Worth line says where). None or a handful that cost nothing: record it in gap 31 and leave the rest parked.
2. Otherwise let the bot buy and use at once with full slots, as the game does; (b) a move without the refused use (Best play's list, or a second analysis); (c) only if BalatroBot's `use` can select Aura's card without a fork of its own.
3. Check per CLAUDE.md "Test a card by what it changes" (tools/botcheck.py, then tools/livecheck.py), record in the bot bench paragraph and gap 31, commit and push.

Done = (e) and (f) counted and, if they matter, fixed; (b)-(d) fixed or said why not in gap 31.
```

## One click on the live page: "this advice looks wrong" saves a fixture

Where: local (the live page)

_Raised by the owner 2026-10-25. Low priority: a convenience for the workflow's capture step, not a better pick. The live page (crates/cli/src/ui.rs, ui.html), not the advice; small._

Background:
```
balatro-advisor (Rust, this folder). The owner works one questionable call at a time (as with failed tests at work: one fully figured out before the next), through CLAUDE.md's "Refining the advice" workflow, whose step 1 is capturing the state as a replay fixture: `tests/fixtures/private/<name>.json` = {"note", "state": <balatro-advisor state --json>, "expect": {...}}. Today that's done by hand, often later, from the history (`balatro-advisor overrides --run SEED` lists a run's choices against the advice with a capture command for each), and the owner's reason at the moment is lost. The page already holds the state it analysed and the analysis it shows (`real` in ui.rs). Whole-session logging and review are parked (the advice changes too fast for a whole run's list to stay current: the "Later: overrides…" cards after this one).
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, read crates/cli/src/ui.rs (`real`, `keep_history`), ui.html and the replay test's `expect` keys (crates/core/tests/replay.rs). If another chat is on a branch or running a heavy job (`git branch --show-current`, `pgrep -af 'cargo|balatro-advisor'`), stop and tell the owner.
2. A "this advice looks wrong" button beside the advice (Best play, the shop ranking), an optional one-line note: it writes the state the page is showing as a fixture in tests/fixtures/private/ (the repo's path: the page needs to know it, e.g. a flag to `ui` or the folder `ui` was started in; never in the history folder), the note as its note with the advice shown and the time, `expect` empty for the fixing chat to fill (the replay test must skip a fixture with no expectation yet, or list it as "to fill", not fail). One click while playing, nothing else asked; it says where it saved it.
3. cargo test exit 0, clippy clean; the owner tries it in a run; README (the page) and docs/design.md if the replay test's rule changed; commit with the `tools:` prefix and push to main.

Done = one click on the page saves the questionable state as a fixture with the owner's note, ready for the workflow.
```

## Found along the way

_Parked follow-ups (the header's "Placing a card"): each waits here until a direction check moves it up by its worth, the owner's word, or an `After:` from a card above. Not a card. Below them, the "Later:" cards._

## Fix-forward after f25c77d: a saved shop a check can't find never counts as checked, and four small things on the walk of money past the cap (gap 17)

Where: any (`crates/core/tests/shop_picks.rs`, `shop_playon.rs`; items 2 to 5 `crates/core/src/advise/value.rs`)

_In play: nothing the player would notice today. It keeps the shop check, which says whether a change of the shop advice was better, from passing shops it never opened._

_Parked 2026-12-23 by the outside review of f25c77d (Astra high, Neon xhigh; reports: `~/.local/share/balatro-advisor/reviews/2026-12-23-2130-f25c77d-money-past-the-cap-*.md`; what was run for it: the fixtures' `reviews/2026-12-23-f25c77d-outside-review-evidence/`). What f25c77d set out to fix holds. Items 2 to 5 change `Spending` and `LongRun::ends`: not beside "A joker's sale as a board step". Item 1 shares its files with the shop judge cards._

Worth: item 1 any shop check on a list that mixes the owner's saves with the bot's, on every machine; in the fixtures' `reviews/` only f25c77d's picks have such rows. Items 2 to 5 small: of 9,418 saved shops and packs (2,800 the owner's, 6,618 the bots'; 2026-12-23) 887 hold more than the interest line + $30. Of those, 199 have a Perishable joker that wears off before Ante 8 (131 the owner's on 10 runs, 68 the bots' on 8; Eternal and Negative ones left out, and jokers used up without the sticker not counted), item 2; 9 have a Popcorn or Ice Cream with exactly 3 rounds left on the sticker (the bots', on 2 runs), item 3 at most; 1 a rental already worn off (Q815VJET a4-r7), item 4. Item 2 tried on 11 shops: 1 option each on 2 of them, by up to 1.3% of its By Ante 8, no order changed. Item 5 tried on 13: under 0.001%.

What's wrong (lines at f25c77d; 1 read off the task's own files, 2 and 5 tried in a scratch build, 3 and 4 read in the code):
1. `shop_picks.rs` looks for a listed state in one folder (`resolve`, :58: `BAV_HISTORY`, else the owner's history) and writes the one it can't find as a row, "not found on this machine" (:434); one it can't load the same. `shop_playon.rs` then counts that row, there on both sides, as a state in both (`both`, :1911). f25c77d's list held 74 of the owner's shops and 7 of the bot's: the 7 were never analysed, and its message and gap 17 count them. Look in the bot's shops folder too, leave such rows out of the count, and name them in the check's last line.
2. An option that buys over a joker that runs out hands that joker's rent, money and sale to the one it buys (`Spending::rerolls`, `left.pop()`, :2873), so they stop when a find replaces the new joker: a weak buy sheds the sold rental's rent sooner than a strong one. That the new joker carries them is a labelled heuristic (gap 17); this effect of it isn't named. `trial.patch` (`pop`) runs them on their own clock.
3. `LongRun::ends` (:941) takes the smaller of (rounds, gone), and `false` sorts first: a joker used up in the same round its sticker runs out is read as worn off and paid its sale, where the game destroys it that round with nothing to sell (card.lua `Card:calculate_joker`).
4. A rental already worn off (0 rounds left) is charged one more round's rent, $3, before the walk sells it: the check for it comes after the first cash-out (:4668-4694).
5. A find's loss counts ×0.6 after the best find like its gain, so beside a good find a joker below ×1 can be replaced by a weaker one for a small gain. `trial.patch` (`neg`) counts a loss in full, one line. Gap 17's "each find after the best counts ×0.6, so needs more" is true only from ×1 up.
6. Texts in gap 17. (a) "86" shops on the final code: 75 have their picks or their verdict on file, 7 were never run, 4 (the evidence's `y.txt`) have none. The 7 have since been run on f25c77d~1 and f25c77d, with three saves the card had named (545MMUWQ a7-r19, two of FIPKWV7K a5-r13): no first option moved on those 10; say that. (b) "past the cap": of the 74 owner's shops 49 were above the line, 4 on it, 21 below. (c) After the reroll the judge holds Blue Joker after the first shop in 3 of 24 trials, at some point in 4. (d) A charged Invisible Joker that is Perishable is named in the long run's note as one a find may replace, though the walk leaves it out: 1 saved shop holds a Perishable Invisible Joker, below the line.

Test level 1: item 1 a unit test with a listed state that isn't there; for 2 to 5 `cargo test` with a test for each one changed, clippy, the snapshot with every move explained, and the shop check on the 199 states (a sample of each run). An item whose code isn't worth it is said in gap 17 instead.

Done = item 1 fixed, 2 to 5 fixed or written down as known, gap 17's texts right; committed and pushed.

## Best play's rounds past 1,024 where no pick parts: the face-down hands' and The Mark's time

Where: any (the owner's face-down hands, `tools/timing.py`, the history check on them)

_In play: a hand with face-down cards gets its advice about a sixth sooner, the pick the same._

_Found 2026-12-23 by "Best play's round cap at 3,200" (gap 1): the cap's extra rounds cost most where they moved nothing._

Worth: the cap at 3,200 (on 8831a43) cost the owner's 32 face-down hands 309 → 355 s (+15%, `tools/timing.py`, two runs each; GA74B7U3 a4-r11's two saves 86 → 117 s, the other 30 +7%) and The Mark's slow state (7JR7ZTZ6 a7-r22) 84 → 97 s (+15%), for 1 pick moved there (unclear) and none on that moment; the timing set's hands paid +3% (within noise), and the 6 moments of the history sample whose pick moved got a pick closer to the best (mean 0.69 points). Not measured: how many face-down hands' races run past 1,024 rounds, and what a stop there would move.

What's wrong: the race spends the same rounds on near-ties whatever the hand, so the boards where a raced round costs most (face-down cards: each decision voted over draws, gap 25) pay most for the depth (gap 20's question, depth that follows the stakes). What it changes: a stop for the race past 1,024 rounds tied to what a round costs or to how far apart the moves still in can be (a heuristic, labelled), first measured on the face-down hands both sides; the history check on `BAV_HOLDS=face_down` and the full sample, the reference on the moved picks. Kept only where no pick reads worse. Test level 1.

## Fix-forward after b86f4db: the history judge's cause told as measured, two distinct seeds for a verdict, three numbers in H89 and H91

Where: any (`crates/core/tests/history.rs` `history_judge`, `history_picks.rs`; docs/design-history.md H89 and H91, docs/decisions.md D12; a scratch program on H91's 58 seed pairs, no game needed)

_In play: nothing directly; a history check's verdict can't come from one seed by a setting, and the next judge card starts from what H91 measured, not more._

_Parked 2026-12-23 by the outside review of b86f4db (Astra high; reports: `~/.local/share/balatro-advisor/reviews/2026-12-23-2347-b86f4db-history-judge-seeds-*.md`). The judge at two seeds of its own holds, and no advice changed. Item 1 bears on the two cards below this one, which were amended for it; item 2 is `history.rs` and `history_picks.rs` only._

Worth: item 1 sets what "The history judge plays each pick's own consumable target" can expect of its placebo: where Best play's joker order differs by seed, fixing the target alone can't make the pairs agree (how many of the 58 pairs: not measured; a scratch program over their states at seeds 42 to 45 answers it in minutes). Item 2 only on a run that sets `BAV_JUDGE_SEEDS` to one seed or one seed twice, or judges picks made with `BAV_SEED` without it set: none in the fixtures' logs. Item 3 texts.

What's wrong (lines at b86f4db):
1. H91 and b86f4db's message name the cause: "the values the judge plays on, worked out at the analysis' seed ... the round's goals and a used consumable's deck value and target". The experiment (`patches/judge-seed-experiments-2026-12-23.patch`) holds the judged rounds' seed and changes the whole analysis seed. That seed also picks the joker order the analysis plays on (`analyze` → `analyze_ordered` → `order_search(.., opts.seed, ..)`, advise.rs:1784, as at 68fcaa5:1766) and screens the first steps (play.rs). What was measured is the analysis' seed against the judged rounds' seed. Say so in H91 (and D12 where it repeats it), keep "the values" as the likely part, and count the pairs whose joker order differs by seed.
2. `BAV_JUDGE_SEEDS` takes one seed or a repeated one (`history.rs`:125-128), and the verdict then reads "every seed gives it" from one: F67C37FV a7-r19 would read WORSE at 44 alone (`committed-judge.log`:19). The guard against the picks' own seed reads `BAV_SEED` at judge time only. Give a verdict only with two distinct seeds (fewer: readings only), and have `history_picks` record the seed it picked at beside its picks, for the judge to check.
3. Texts. (a) "Each judge favours its own side on 32 and the other on 16" (H89, b86f4db's message, the card's Worth): 32 : 16 is the sign of the difference between the two judges over their 51 shared pairs. Alone, the seed-43 judge favours its side 32 : 15 and the seed-42 judge 25 : 21 (`depth-table-2026-12-23/judge/H-seed43.log`, `H-mirror.log`). (b) "Swapping the before and after files only flips the sign" (the amendment to "By Ante 8's rounds…"): the gain is a share of the first named move's value, so a swap also rescales it (+1.005% swaps to about −0.995%). This scale is one of H91's two rounds-only shifts at seed 43's values: LK1JWUX3 a6-r14's +7.54% is +8.15% on R43's yardstick, against R43's +8.19%. The row then reads 1 shift toward 43 (F67C37FV) and 0 toward 42, which supports "not the rounds" more firmly. (c) The Death targets at seeds 42 and 43 on LK1JWUX3 rest on files left on the cloud VM (`lk1-42..45.json`); the fixtures' `picks.tsv` hold no targets. Commit them, or say so where they're cited.

Test level 1: item 2 a unit test of the seed list and the recorded seed; item 1 the scratch program's output under the fixtures' `reviews/`; item 3 against the logs. The advice unchanged (snapshot).

## The history judge plays each pick's own consumable target

Where: any (`tests/history.rs`, `tests/history_picks.rs`, the judge's path in `advise/play.rs` and the tarot values it reads; no game needed)

_In play: nothing directly; a history check's verdict on a pick that uses a tarot first judges the move the pick made, so fewer of those read "unclear"._

_Found 2026-12-23 by "The history judge leans to the depth it runs at" (docs/design-history.md H91, 0fa9b5e and its fix)._

Worth: in H91's 58 seed pairs, 14 use a consumable first, and the committed judge gives none of them a verdict. Of the 51 that the two values-only judges (seed 43's values and seed 42's, on seed 44's rounds) both read, the 7 with a consumable carry most of the judge's lean (5 of 7 shifted by the values' seed, by +1.0% to +14.2%, against 6 of 44 plain pairs). Two effects of the judge's own target: it misjudges a pick made on another target (on LK1JWUX3, rebuilt by position, the old pick plays the 3♥ that seed 44 had made a K♠), and a pick using the consumable against one that doesn't keeps the lean of a target chosen and played on by the same values, at both seeds alike. The rule also costs verdicts: 892GTHNB a2-r5's Devil pair reads +1.69% and +1.56% but is unclear because the Devil went on the 8♠ at one seed and the 7♥ at the other. The judge now calls a pair unclear wherever its two seeds put the consumable on different cards: 5 of the 6 consumable pairs it judged at both seeds (LK1JWUX3 a6-r14, IBGHV1IW a2-r4, 892GTHNB a2-r5, 545MMUWQ a7-r20, 7JR7ZTZ6 a7-r22). How many of a typical check's moved picks use one first: not measured.

What's wrong: `history_picks` records a pick's consumable by name only, and the judge rebuilds it on the target its own analysis chooses at each seed, one target for every move using it (`judge_move`, `targets_of`). That is not the target the pick used. What it changes: record the pick's targets (`PlayAdvice::use_targets`'s places) in `picks.tsv` as a fourth column; old files without it are read as now. Then have the judge build each named move's use on those places, its deck value worked out as the target search's is, with "?" where the cards aren't there. Compare targets by their places, not their labels: two copies of one card read the same (`target_of`, history.rs:98, at b86f4db). It must leave the advice unchanged (snapshot). Placebo: H91's seed pairs, where the consumable pairs should then get verdicts, with no pair clearly opposite at the two seeds and no more pairs differing past 2 standard errors than the plain ones. If it still fails with the targets fixed, the joker order the analysis picks at its seed is the other input the seed moves ("Fix-forward after b86f4db", item 1). Test level 1.

## Best play's tarot target turns on the seed

Where: any (the history's held-tarot hands; `search_against_reference`; no game needed)

_In play: Best play's "use Death first" would put Death on the right card more often where two targets read close._

_Found 2026-12-23 by "The history judge leans to the depth it runs at" (docs/design-history.md H91, on 68fcaa5)._

Worth: on LK1JWUX3 a6-r14, Best play's Death target follows the seed: seeds 42 and 45 make the 8♣ a copy of the K♠, seeds 43 and 44 the 3♥. A play with the 3♥ target reads +7.1% to +7.5% against the default seed's pick at the seeds that choose that target, and about −1% at the others. Each analysis judges by its own deck values, so which is really better isn't settled. On IBGHV1IW a2-r4 (Death), seed 43's pick reads between 3.7% worse and 1.5% better by seed. In H91's seed pairs, the judge's analysis put the consumable on different cards at seeds 44 and 45 in 5 of the 6 pairs that use one and were judged at both: on those states the target is often the seed's call. How many of the history's held-tarot hands change target with the seed: not measured. The deck changes' rounds at 150 moved 10 of 129 picks (H89), so the pick is sensitive there.

What's wrong (hypothesis): the target search (`tarot_values`, its race at 128 rounds, the deck changes' rounds, 300) settles one target a consumable at the analysis' seed. Where two targets are close, the seed decides, and Best play's race then carries that target as fixed. What it changes: first measure on the history's hands holding a tarot that goes on cards: the target at three seeds, and which target is best. `search_against_reference` alone can't say that: Best play builds one use a consumable, on the target `tarot_values` chose, before any race (`uses`, `targets_of`, play.rs:210-226 at b86f4db), so another target never enters the reference; each close target has to be raced as a move of its own on the same rounds (outside review of b86f4db). Then, if it pays, the target's noise counted where two targets are close, or more rounds there (gap 7's "no more rounds where options are close"). Test level 1.

## What's left of gap 21: the edition tags' joker as the shop makes it, one projection for a tag's jokers

Where: any (the owner's and the bot's saved blind selects with an edition, Rare or Uncommon Tag)

_In play: a skip for a Foil, Holographic, Polychrome or Negative Tag weighed for the joker the shop really gives you._

_Found 2026-12-23 by "Skip-or-play values the edition tags" (gap 21) and its reviews: what it reads as the Rare and Uncommon Tags' joker, or leaves labelled._

Worth: (a) none of the owner's 78 saved blind selects with an edition tag holds a Rare or Uncommon Tag; the bot's saves do on 4 seeds (BAVANG06-9 a4-r7, BAVANG08-5 a4-r8, BAVANG08-11 a4-r6, BAVANG12-6 a1-r0, BAVANG23-4 a3-r4; which tag is on offer not checked). (b)-(e) not measured: (b) up to about $1 of a rental's sale (30% of the jokers at Gold Stake), more where a perishable's 5 rounds or an eternal's place counts.

What's left:
- (a) A Rare or Uncommon Tag you hold makes the next shop's first joker, and the edition goes on it (UI_definitions.lua `create_card_for_shop`): the skip then gives an edition on that joker, not a joker of its own. Shown as not modelled on the tag's line. The other way round too: an edition tag you hold puts its edition on a Rare Tag's joker, which the Rare arm doesn't count.
- (b) The tag's joker's stickers: at Gold Stake a shop joker can be eternal, perishable or rental (common_events.lua `create_card`), but the pool reads it plain, the rent alone on the walk; the Rare and Uncommon Tags' joker the same (labelled not modelled in the skip note). `buffoon_pick` sells a rental for half its price where the game gives $1 (card.lua `Card:set_cost`; `value::sell_value` has it right), and a Buffoon pack's pick at half the pack's price, not its own.
- (c) `LongRun::finds_score` repeats `long_of_pair`'s path for k stand-ins (project, `fill_long_with`, `long_score`, `past_cap`), without `project_with`'s income or `grown_by_end`, which a stand-in doesn't have: one projection for n jokers that both call would keep them together.
- (d) The shop ranking reads a Negative bought on a full row with no joker to sell against `l0`, whose benchmark find is pushed past the row (the same baseline the edition tags' Negative had until the task-end review; `finds_score` with no find is the board as it is). Rows it can come up on: the bot's eternal-filled ones (bot/shops/BAVANG13-12 a5-r13, BAVANG22-9 a6-r12: full, nothing to sell; whether a Negative joker is offered there not checked).
- (e) The edition joker's price is the pool's average plus the edition's, rounded; the game adds the edition before the discount and floors each card (card.lua `Card:set_cost`): at most about $1.
- (f) A Negative's joker isn't on the shops' walk this ante (`edition_tag_pick`: `added` None, as a Negative bought), so where its chance at the boss doesn't beat playing's the skip side walks as your board (`skip_on_board`), where a Foil Tag's joker in the same spot is walked at its chance: the same joker read two ways. Found by the task-end review; not measured.

## By Ante 8's rounds, the joker pool's screen and refine and the look-ahead at half, where no pick is judged worse

Where: any (the shop check on the 144 judge shops and on shops beside an open pack, the history check, timing old against new on one machine)

_In play: a shop's advice comes about a sixth sooner, the first ranking sooner too, and a hand's about a twentieth, with picks no worse._

_Found 2026-12-23 by "What each part of the depth buys" (docs/design-history.md H89, on 68fcaa5): of every budget turned alone, these saved the most and moved no pick judged worse (By Ante 8's rounds and the look-ahead read either way round)._

_Amended 2026-12-23 by "The history judge leans to the depth it runs at" (H91): the history judge now names both picks and runs at seeds of its own (44, 45), so swapping the before and after files only flips the sign; "mirrored" below now means running the new judge on the base's code as well as the change's. Its verdicts at the picks' own seed leaned to that side through the values (not the rounds), so H89's readings here carry that lean._

Worth: By Ante 8's rounds, the pool's screen and its refine at half together, the timing set's five shops 81.9 → 68.5 s (−16%) and its five hands −4% (`tools/timing.py` on the cloud VM); alone, By Ante 8's 48 rounds a projected board → 24 hands −5% and shops −7%, the pool's screen 60 → 30 rounds shops −7%, its refine 12 → 6 shops −3%, the look-ahead's 8 futures → 4 hands −5% and shops 0. Picks: 0, 2, 0 and 0 of 48 shops' top options moved (the 2 even by the shop judge); By Ante 8's rounds moved 8 of 129 Best play picks (5 tie, 3 unclear; judged mirrored 6 tie, 2 unclear), the look-ahead 5 (3 tie, 2 unclear, the same mirrored). The screen and refine are work before a shop's first ranking that no deadline stops (gap 20). Not measured: the 144 shops, shops beside an open pack (the 144 hold none), the screen and refine on Best play (its rounds also screen held tarots, `TarotBudget`), the four together on picks, the bot's runs.

What's wrong: those budgets were set by hand (the register) and pay for nothing the checks can see. What it changes: `value.rs` `long_stats_more`'s 48, `Options::default`'s `screen_sims` and `rescue_top`, `sim.rs` `LOOKAHEAD_ROLLOUTS`, each as a register value; the shop check on all 144 judge shops and on saved shops with an open pack (`BAV_SHOP_STATES`), and the history check on the full sample with them together, every moved pick judged twice, as the check runs and mirrored (before = the new code, after = the old: the history judge leans to the depth it runs at, H89); timing old against new. A pick judged worse either way keeps that budget where it is. Test level 1.

## A blind's quick pass works out the odds of planets you don't hold

Where: any (the snapshot, the timing set; no game needed)

_In play: a hand's first advice comes about a seventh sooner; nothing it says should change._

_Found 2026-12-23 by "What a shop's "shop options" step spends a third of the shop on" (docs/design-history.md H89, "The shop options step", on 12f6671)._

Worth: the timing set's hands 24.6 → 21.6 s, −12% (`tools/timing.py` on the cloud VM; its shops +2%, where it changes nothing); the planets' odds are 3.3 of the 3.6 s its five hands spend in the step logged as "shop options" (14% of a hand). With the probe (the fixtures repo's `patches/shop-options-substeps-2026-12-23.patch`, `BAV_DEPTH=heldplanets=1`), 11 of 11 analyses came out the same, times aside: the five timing hands and 6 of the 11 saved hands in a blind holding a planet or a High Priestess (2 a seed of 3 seeds; `tools/find_saves.py owned:c_jupiter,...,owned:c_high_priestess --screen selecting_hand --all` finds 11, and one fixture). The probe is incomplete: it leaves out the last planet used, which a held Fool's value reads (found by the task's review: on N2ELPHBR a1-r3, a Fool held after Uranus, the Fool's value drops from 0.763 to 0.61 and the options and tarots change; 5 of the 6 saved in-blind states with a Fool are after Uranus, one blind of one seed).

What's wrong: `shop_options` works out every planet the game can offer (`offered_planets`: each its round on `Options::sims`, the next ante's boss on half, this ante's earlier blinds) on every pass, where on a blind's quick pass, by the code, only a planet you hold, the last planet used with a Fool held (it copies that one), or all of them with a High Priestess held (her value is the best two), are read; other readers there not ruled out. What it changes: that list on a blind's quick pass (and its full pass, if what reads it there is the same), nothing else; test level 1: the snapshot unchanged on every fixture (meant as a pure speedup), the 11 held-planet hands, the fixture and the Fool states compared field for field, timing old against new.

## Every tarot and spectral that goes on cards is raced for its targets in every shop

Where: any (a profile and the shop check on saved shops; no game needed)

_In play: a shop's advice could come up to a fifth sooner, if a cheaper way to value the tarots you aren't offered moves no pick._

_Found 2026-12-23 by "What a shop's "shop options" step spends a third of the shop on" (docs/design-history.md H89, "The shop options step", on 12f6671)._

Worth: the tarots and spectrals (`tarot_values`) are 27% of the timing set's shops (23.0 of 85.3 s) and 22% of the five slowest bot shops (102 of 469 s, unrestricted); of their CPU on the timing shops, the pool's tarots and spectrals that go on cards (no option takes them as its own value, `valued_singly`), each raced for its targets on one sampled hand, are 67%, and the pool's spectrals that go on none 12%: so about a fifth of a shop. On the 10 rich visits valued twice, the second valuation races every one again (43 s of 454). Halving the screened race's cap or its first batch cut the timing shops' simulated decisions (the analysis' `work`, unmoved by load) by 5.0% and 3.7% only (timed: −3% and 0%, at load 3-4), moving no top option of 48 shops. That the count of races (about 21 a shop) costs more than their rounds is a hypothesis: no run counted each race's rounds or the sets left after each batch (45 of the 112 races have fewer than 10 sets, 45 have 30 or more). What the pool's values move in the picks isn't measured.

What's wrong: every tarot and spectral the game can offer is valued in every shop, the pool's for packs, what money buys (`value::Spending`), The Emperor and the tags' packs, each one that goes on cards by a target race of its own. What it changes: first what those values move (the shop check on the 144 judge shops with them from a cheaper estimate: one race per kind of effect, the previous shop's, or the odds alone), then whichever moves no pick judged worse, and the second valuation reading the first's tarot values where its long run doesn't change them. Test level 1.

## Typical hands moved on by the engine's own after-hand step

Where: any (the parity tier only if `Board::after_hand` itself changes)

_In play: a joker's share of the typical hand (the page's %, and the score gain in the shop's tables) now counts Card Sharp's later hands and Acrobat's last, but Card Sharp still reads about three quarters of what its rounds give it (a 27% share on a board where its rounds without it score 35% less and the boss's chance falls from 48% to 2%), Loyalty Card reads as all or nothing, and Ice Cream's and Green Joker's change over a round isn't counted._

_Left 2026-12-22 by "Sampled hands that aren't the round's: Card Sharp's later hands, the hand size" (its commit names it; the reviews: the fixtures repo's `reviews/2026-12-22-1936-sampled-hands-*.md`)._

Worth: small in picks. That card's change moved none of 194 shops' top three picks (the 144 judge shops and 50 with Card Sharp, Acrobat, Dusk, Supernova or Obelisk owned), and typical reaches no Best play pick; its effect is the page's share and `rank_value`'s ×0.1 term (which jokers of the pool the shop simulates in full: 4 of 76 fixtures swapped one). Card Sharp is owned in 933 of the owner's 6,533 states (9 of 53 seeds), Loyalty Card's pool score gain reads exactly 0 on 38 of the 76 fixtures and exactly 3.0 (its ×4 on every deal) on 5.

What's wrong: `sim::typical_hands_detail` moves its rounds on by hand, copying part of `Board::after_hand` (the hand types' counts, the hands left, `deck_remaining`): (1) the rest of what the game moves isn't counted: the run's `hands_played` (Loyalty Card's turn: every deal at the save's count), Ice Cream's and Seltzer's wear, the growth `engine::CHANGE_IN_ROUND` names (Green Joker, Ride the Bus, Obelisk's), a joker eaten; (2) each deal is dealt fresh from the full deck and its play is the best at a round's first hand, so the deals repeat a type less than the simulated rounds (on FHEJG3QR a3-r4, 49-59% of the later hands there; Card Sharp's typical share is 27% where the simulated rounds, every hand played, score 35% less without it: 5,880 against 3,846 over 2,000 rounds, measured 2026-12-22 at ba61986); (3) the mean is a hand's, so a joker that adds hands moves it only through the jokers that read the round (Burglar added beside Card Sharp gains 0.14-0.20 on 5 fixtures, through Card Sharp's repeats over more hands alone: its 3 hands themselves count nothing there); beside Acrobat or Dusk the other way, by reading only: their ×3 on 1 deal in 7 rather than 1 in 4, so Burglar would read lower, no fixture runs it (Acrobat owned on one bot seed, BAVANG18). The fix: the round moved on by `Board::after_hand` on each deal's scored outcome (its `meta` rebuilt when the jokers change), and the later hands dealt from what the round leaves (the held cards kept, drawn from the shrinking pile) while every board compared still sees the same draws; or measured to be small and recorded in the register row "Typical hands". Changes the valuation; test level 1.

## Fix-forward after ba61986: a sampled hand's size from the round it stands for, and what the typical hand's text gets wrong (gaps 4 and 12)

Where: any (the owner's saves named below; the parity tier for item 2)

After: Typical hands moved on by the engine's own after-hand step

_In play: under The Manacle, or with a Juggle Tag used, "use The Chariot now or keep it" imagines later hands of the usual size, not of the round you're in. Nothing seen so far where that costs you._

_Parked 2026-12-23 by the outside review of ba61986~1..b025e77 (Astra's report: the main PC's `~/.local/share/balatro-advisor/reviews/2026-12-23-1728-b025e77-sampled-hands-gpt-6.3-astra-high.md`). Card Sharp's later hands hold up. The other half of that card, one source for the sampled hand size, was closed without being built: gap 12's card took over the blind select and a size bought in the shop; the kept tarot's hands had no card._

Worth: small. Item 1, of the owner's 6,533 saved states: 53 hands have a size of their own, 3 of them with a held consumable that goes on cards; 14 blind selects have one coming (The Manacle on 12 seeds, 2 of them with such a consumable held; Juggle Tags on 1 seed). With the round's own size put in at b025e77 (scratch build, seed 42): of the 3 hands one changed its first move (EH6FFRAK a4-r10: The Chariot used on the 6♣ → not used), but the seed alone changes it too (seeds 42-46: used on 3 of 5 with the usual size, on 2 of 5 with the round's), so it's a close call, not a mistake shown; at the 3 of those blind selects tried, the held card's ranking value moved by 0.010 and 0.002, and the third has none held. Item 2: Obelisk is owned in 63 of those states and in 240 of about 9,000 of the bot's (2026-12-23, a batch still adding to them), none with one of the three hidden hands ever played. Item 3 is text.

What's wrong (lines at b025e77):
1. `kept_decks` (advise.rs:7759) deals a held tarot's later hands at `run.hand_size`. While the round has hands left after this one they can be this round's, at `RunState::round_hand_size()`; on its last hand they are the next round's, where the usual size is right (BLZMQ7NJ a6-r18, one of the 3 hands). At a blind select `hands_of` (:7650) should take the size the next round starts with (`Board::at_blind_set`: The Manacle's −1, a Juggle Tag's +3). One place that gives the size for the round a sample stands for, built on those two. Best done in one go with "What's left of gap 4", which reworks what keeping is worth; the blind select's half is also named on "What's left of gap 12": whichever lands first takes it off the other.
2. The game shows a hidden hand type once it's played (state_events.lua `G.FUNCS.evaluate_play`), and Obelisk counts only the types shown (card.lua `Card:calculate_joker`). Nothing in the engine sets `Level::visible` after a play, so a later hand misses it, in the simulated rounds and the typical hand alike. Reproduced: Obelisk, two hands, a Flush Five and then Four of a Kind scores 700, where the game's rule gives 840. The fix belongs where the engine counts a hand as played (`make_pass`, score.rs:2945, kept by `after_hand`, :1758; the typical hand's own copy too, if it still has one), for all three hidden types, with a test.
3. The register row "Typical hands", where the card above hasn't rewritten it: (a) its 49%, 59% and 57% of later hands repeating a type leave out hands played to dig, which count and can set off Card Sharp too; over every later hand played it's 47%, 51% and 45% (the same 2,000 rounds, seed 42). (b) Troubadour takes a hand away and adds 2 to the hand size; of the jokers only Burglar adds hands.

Not left: the shop check behind ba61986 names no open pack (its 144 judge shops hold none, its 50 others are described as shops), though the change reaches one through the joker pool. 14 of the owner's 106 open Buffoon packs, each of another seed, were run old against new on 2026-12-23: the first four options and their values are the same on all 14.

What it changes: the advice (item 1), the engine (item 2). Test level 1: a test an item, the snapshot, and Best play old against new on the 3 hands and the 2 blind selects with a consumable held, at seeds 42-46.

Done = both sizes come from the round they stand for, or gap 4 says why not; the hidden hand types shown once played; the row's text right; committed and pushed.

## Fix-forward after 390a87b: the spectrals' new cards are never Stones, and a Stone is matched by what you can see of it (gap 24)

Where: any (`crates/core/src/advise.rs`, `model.rs`, `whatif.rs`, `crates/cli/src/main.rs`; no game needed)

_In play: Familiar, Grim and Incantation are valued on the cards the game can really give; a tarot or spectral named for one of two Stones means the right one._

_Parked 2026-12-23 by the outside review of 390a87b (Astra and Neon; reports: `~/.local/share/balatro-advisor/reviews/2026-12-23-1835-390a87b-stone-cards-*.md`). What 390a87b set out to do holds: the advice and `whatif` no longer read or name a Stone's hidden rank and suit. These are what it left. Item 1 was there before it. "Fix-forward after 240471b", item 4, changes the same three spectrals: not beside it._

Worth: small. Of 16,868 saved states (6,533 the owner's, 10,335 the bots'; 2026-12-23): Familiar, Grim or Incantation held, in the pack or in the shop in 42 (12 the owner's on 10 seeds, 30 the bots' on 22), item 1; two Stones alike but for a bonus or The Pillar's mark in 126 (81 the owner's on 2 seeds, 45 the bots' on 2), with one of them in hand in 26 (one seed), item 2; The Tower held or in the pack with a Stone in the deck in 30 (16 on 5 seeds, 14 on 8), none of them with The Pillar as the ante's boss, item 2's second half; a Stone in an open pack with none in the deck in 29 (15 and 14), 2 of them with a tarot held that would change it, item 4. Items 3 and 5 are commands typed by hand, and no saved state has a Stone with a Vampire. How far any of it moves a pick: not measured.

What's wrong (lines at 390a87b; 3 and 5 reproduced with the installed build, the others read in the code):
1. `random_card` (advise.rs:7381, used by the Familiar, Grim and Incantation arm at :7424) draws a Stone one time in eight. The game takes `m_stone` out of that pool (card.lua `Card:use_consumeable`, `cen_pool`), so it is one of the other seven, each as likely.
2. A card is found again by `Card::same_kind`, which leaves out a bonus and The Pillar's mark but compares rank and suit. With every saved Stone's front now the same, (a) two Stones you can tell apart (a Hiker bonus, played this ante) match each other: `tarot_values`' `hand_idx` (advise.rs:7221) can take the unmarked Stone in the draw pile for the marked one in hand, so a seal put on it also frees it from The Pillar in the simulated round; `whatif --remove-cards` takes the first. Gap 31 accepts this for a bonus alone; it reaches further now. (b) A Stone The Tower makes in a simulated round keeps its old front (`consumable::apply`), so it doesn't match your other Stones: `RoundGoals::played_shift` charges it nothing before The Pillar, `seen_gain` misses it (so before 390a87b too). For both: look for the card itself first (`order_eq`), then its kind, and let two Stones be of one kind whatever their fronts. Don't blank The Tower's front instead: you saw that card, so its front is known if Vampire strips it; and a card found by its kind keeps its own front, not the one it was looked up by.
3. `score --hand` without `--golden` scores the save's own cards. With Vampire the trace names the Stone's hidden front and counts it (one save edited to two fronts: "2♦", 7,438 against "A♠", 8,307). Hide the fronts there; `--golden` and `state --json` keep the save's.
4. The note on what isn't modelled for Stones (`STONE_NOTE`) is left out where the only Stone is in the open pack, and `whatif` never says it. Say too, in the register's row on the stripped front, that a play counts as a sure win on that Ace of Spades (Vampire with Arrowhead: 72 points where a 2♦ gives 7); valuing it over the 52 stays in "What's left of gap 24".
5. `Card::parse` refuses `Stone`, the name the advice now uses ("bad rank in 'Stone'"), so `whatif --remove-cards Stone` needs a made-up front. Read `Stone`, `Stone:holo:gold`, as the hidden one (`Card::stone`).

Test level 1: `cargo test` with a test for each item, clippy, the snapshot with every move explained (item 1 moves the boards that list those spectrals, `pack_hex_pays_nothing` among them), and the shop check on the 42 states of item 1.

Done = the five fixed or, for one not worth its code, said in docs/design.md gap 24; committed and pushed.

## What's left of gap 24: the card a Stone turns back into

Where: any (the owner's saved states)

_Found 2026-12-21 by the card "Gap 24: a Stone card shown as a Stone, its front read only where you saw it", whose step 3 (read `sort_id`, value an unknown front over what it could be) was left out for its worth. A Stone is now named "Stone" everywhere and its hidden rank and suit are read nowhere; a tarot that would turn one into another card isn't put on it, though a player who made that Stone with The Tower knows what comes back. docs/design.md gap 24, "Left", has what building it needs: look-alike Stones, Marble Joker's random ones, a history that lost the card._

Worth: a Stone in hand with a tarot held or in the open pack that would take it off: 35 of 15,643 saved states (28 the owner's, on 5 seeds; 7 the bot's, on 3); a Stone in the deck, none in hand, and such a tarot held, in the pack or in the shop: 201 more. No saved state with a Stone has a Vampire owned or on offer. How far a pick moves there: not measured.

What it changes: the advice (tarots on a Stone; Vampire's strip in the simulated round). Test level: step 4's snapshot, and the history and shop checks on the states above.

## A shop card that goes on cards, listed with no consumable slot free to buy it into

Where: any (the advice's shop rows, on saved shops)

_Parked 2026-12-22 by the fix-forward after 68fcaa5 (gap 32), whose review found it: with your consumable slots full the game doesn't sell you a tarot or spectral that goes on cards (button_callbacks.lua `G.FUNCS.check_for_buy_space`), and you can't use it from the shop either (card.lua `Card:can_use_consumeable`: it needs a hand, `engine::consumable::needs_hand`). The advice lists it all the same, priced and ranked as if you could, and its row doesn't say so, where The Fool's does. The shop judge turns such a buy down since._

Worth: 20 of 9,842 saved shop and pack states, in 8 of 270 run folders (3 of them test runs set up by hand); in the 6 whose advice was kept it stood 3rd to 8th, never first. The bot buying these cards since d816bc2 fills the slots more often: how much, not measured.

What it changes (the advice): `shop_options`' shop tarots say "needs a free consumable slot" and don't rank above leaving, or are priced with the use or sale of a card you hold that frees one. Test level 1. Done = no shop row offers a card the game won't sell you without saying what it needs.

## What's left of gap 8: Ceremonial Dagger's and Madness's destroyed jokers, Fortune Teller, Hiker, Glass Joker, Caino

Where: any (the parity tier: `Board::setting_blind`)

_Before using this card's Dagger, Glass or Glass Joker numbers: "Fix-forward after 1ae0ad1", parked, corrects some of them._

_In play: Ceremonial Dagger and Madness destroy your other jokers and grow by it. The advice doesn't count the jokers you lose to them, and the Dagger, Fortune Teller and a few others are valued as if they never grew again._

_Left 2026-12-22 when "Gap 8: Ceremonial Dagger and unprojected growers" was measured and closed with nothing changed: docs/design-history.md H85. Madness was built as a formula; the patch, its tests, the judge's lines and what the review found wrong with it: the fixtures repo's `patches/gap8-madness-2026-12-22.patch` and `.txt`._

Worth: Madness and Fortune Teller small where measured; the Dagger's growth can move first picks (partly by Mult the probe's settings grant before it's earned), whether for the better not known. The Dagger at the Mult the owner's really reached (H85's correction, a scratch probe; nothing charged for what it eats, its growth past that not counted By Ante 8, the shop judge can't play one): as valued now it is 4th to 10th in all 10 saved shop visits that offered one, though the owner bought it in 4 of their 7; set to +6 (about what theirs had by the next ante) it is first in 1 and higher in 9, at +12 first in 5, three of them the owner's buys; in the 4 open Buffoon Packs first in 1 at +6 and 3 at +12; the settings count that Mult from today, in this ante's blinds still ahead too, for nothing eaten, so part of each move is Mult not yet earned (BAVANG10-5 a5-r13: the Dagger bought passes this ante 1% as valued, 57% at +6, 64% at +12, over leaving's 33%); on the owner's 17 visits with one owned that grew, at the most it had by the next ante's end (counted from the visit too, and hindsight), the first pick moves in 3 (N2ELPHBR a1-r3 and a2-r5, MXW8ATQD a5-r11 on a lost board; at MXW8ATQD a4-r10 selling it falls under leaving, the first pick kept; H85's second correction). Fortune Teller's growth moves no first pick in 22 offers. Madness's growth and loss moved 8 of 46 (2 better, 1 worse, 3 even, 2 on lost boards); the worse one came from counting a Madness on offer's growth to Ante 8, the moves from the jokers it destroys were none worse (+0.095, +0.079, +0.029, +0.001), so their +0.023 sum bounds nothing. Not measured: shops with a Fortune Teller owned (217 of the owner's 6,533 states on 4 seeds; the advisor bot's 25 on 1 seed, B43IFPN9-6, 7 visits; 47 more in `bot/` whose player isn't known, B43IFPN9 and B43IFPN9-4, and 8 in test folders), Hiker (on offer in 47 states, never owned), Glass Joker, Caino; "never owned" is about the folders `tools/find_saves.py` read (H85's correction lists what it couldn't).

A lead cheaper than the whole: only the loss, for what is bought beside a Madness owned and for one bought onto a full row (A7LD1T91 a6-r16: today's advice puts it first; the judge reads the two picks even to the next boss), without the longer growth; the review's findings on the loss still to be settled. For the Dagger, what a fix can be worth needs a judge that plays it: step (3) below first, then the probe's shops judged (H85's correction names them).

What's wrong: docs/design.md gap 8. By step: (1) a joker's loss measured over the growth runs' rounds (`sim::grown_over`) for every joker, not a formula for one; (2) Madness's step in `setting_blind` from the patch, the joker it takes chosen by the joker, not by its place in the row; (3) the Dagger's step, its hold in `PLACE_UNMODELLED` lifted, the order search scoring each order on the board `Board::at_blind_set` returns; (4) the bosses' odds on the row the blinds before them leave: gap 28's chain, parked on the owner's word, or named as not counted. Changes the engine and the valuation; test level 1 and the parity tier (its `SETTING_BLIND` group).

## What the live page can't say yet: whether the hand wins the blind, that keeping every joker was tried

Where: any (`tools/page_shot.py` on saved states: a headless Chrome)

_In play: the page says whether Best play's hand beats the blind or is still short, and that keeping every joker was tried at Verdant Leaf._

_Left 2026-12-22 by "The live page's older texts in the player's words" (its ten worst texts and BAVANG15's text items are rewritten; the readers' lists before and after, texts quoted: the fixtures repo's `reviews/2026-12-22-0620-live-page-texts-read-cold.md` and `2026-12-22-0745-live-page-texts-read-cold-after.md`). Not done of that card: the owner's look at one shop and one blind on the main PC._

Worth: moves no pick. (a)(1) is on every hand played; (a)(2) only at Verdant Leaf. How often the owner is held up by them: not measured, (a) is from their BAVANG15 notes.

What's left:
(a) BAVANG15's items that need the core to say something new, not a text: (1) Best play doesn't say whether the hand wins the blind or is still short ("that would help a lot here"): the page isn't given the chips scored so far; (2) at Verdant Leaf only the sale shows, not that keeping every joker was raced and lost (`play.rs` `leaf_sales`); (3) the Orbital Tag's line says "the hand named on the tag": the save has it (tag.lua `Tag:set_ability`, `G.GAME.orbital_choices`), the state doesn't read it.
(b) What the options' order follows: a reader of LK1JWUX3 a3-r5 (2026-11-23) saw a Standard Pack at ×1.08 6th, under leaving at ×1.00, with every win chance at 100%, and couldn't tell why; it isn't diagnosed (the tie order, the next ante's strength or the money spent). The subtitle now says "best overall first", the measure in its tooltip.
Changes what the page says, not what the advice picks: level 1.

## The calibration log counts a blind as lost when the page sees another run

Where: any (code and a test; the owner's log is in the data repo too)

_In play: nothing changes on the page; its record of how often a shown chance came true counts some won blinds as lost._

_Found 2026-12-22 by "Blind odds at risk read low": `calibration.rs` `Tracker::observe` closes every open blind as lost when the state it's given is another run or none ("the old run ended in that blind"). Three of the owner's logged losses are of runs that went on to later antes: LVZ4W3KB-1-Boss (its last save is at Ante 4), 7JR7ZTZ6-7-Big (Ante 9), 35K1TYBU-3-Small (Ante 5), each shown at 100%. A run whose loss is in doubt too: IBGHV1IW-2-Boss (100%), the log's other loss at 99% and over, whose blind was saved again mid-round 17 hours after it was logged lost. Another, 892GTHNB-5-Small (shown at 97%), was logged lost while its saves already show the Small Blind defeated and the run at that ante's boss; why it was still open then isn't diagnosed._

Worth: 4 of the log's 24 losses, and 3 of its 4 losses at 99% and over, so the log's top band reads worse than it is; none found among its 9 losses at 10-90% (4 of those have no saves left to check). No pick moves (the log is evidence, `balatro-advisor calibration`).

_Amended 2026-12-22 by the fix-forward on "Blind odds at risk read low": leaving such a blind open "unless its run was seen lost" would lose the real losses. The game deletes the save on a loss (game.lua `Game:update_game_over` → `remove_save`), so the page sees no run and closes the blind by the rule above (`crates/cli/src/ui.rs`, `Error::NoRun` → `observe(None, None)`). No history folder holds a `GameOver` save (0 of 6,535 saved states), and none of the 16 logged losses with history ends on one: 15 end on `SelectingHand`, 1 on `RoundEval` (7JR7ZTZ6, a false loss). A blind left open drops out of `report()`, which counts only blinds with an outcome, so the shown chances would look better than they are._

What's wrong: a blind the page lost sight of is written down as lost. It changes the log only, not the advice.

1. Measure first what the end of a run leaves to see: for each logged loss, the last save and what came next (no run, another run, the same run later), and whether anything at that moment tells a loss from the owner leaving to the menu or switching runs (a loss deletes `save.jkr`; read what leaving leaves).
2. Keep three outcomes apart in `calibration.rs`: won, lost (the evidence from step 1), unresolved (the page lost sight of it). An unresolved one closes when its run comes back. `report()` and `balatro-advisor calibration` show how many are unresolved, in each band, beside the won and lost.
3. Write on each new `Prediction` which state it was made on (the save's name or a fingerprint), so a blind can be matched to the save its chance came from: three of the 25 replayed owner blinds were logged after a discard or a consumable the matched save didn't have yet.
4. The four old lines corrected or left out by the reader, and IBGHV1IW's if step 1 shows it was no loss.

Level 1: tests with a run left and returned to, another run opened in between, and a real loss (the save gone), which must still count as lost.

## A crashed LLM run resumes from its newest save, and its folder says who played it

Where: any (a synthetic folder; one short native agent resume)

_Found 2026-12-21 by the review of "Fix-forward after e64096b" (8198538). `tools/botrun.py` `one_run`, `--resume`: `sorted(KEEP_DIR.glob("*.jkr"))[-1]` takes the last save by name, so `a4-r9-…` beats a newer `a4-r10-…`, and `a3-…` a newer `a2-…` after a Hieroglyph: the run goes back a round or more and plays it again, the abandoned saves left among its own. And who played a folder is only inferred afterwards from runs.jsonl (`tools/find_saves.py` `whose`), where a run that was killed leaves no record._

Worth: at 665 saves in 117 of the 256 bot folders here the last by name isn't the newest, so a crash there would resume wrongly. One of the 389 runs recorded was resumed (BAVANG02-5, from its newest save), and only LLM runs resume: rare, and nothing in the advice.

What it changes: the bot only. `--resume` takes the save with the highest number (find_saves.py `order`); `one_run` writes who plays into the folder at the start and at each resume (strategy, label, commit, the save it went on from), which `whose` reads first, the inference kept for older folders. The file goes where `tools/push-data.sh` and `tools/colab_run.py` carry it. Test level: unit tests on a folder past round 9 and one whose ante went down; one agent run stopped past round 9 and resumed.

## A seed played twice: the second play in a history folder of its own

Where: local (the live page's history; the owner's saved games)

_Found 2026-12-18 by the owner's question in the chat that built the bot's agent runs ("when playing the same seed overwrites, i guess that only applied to the human player ones, like me replaying a golden seed"). The live page keeps every state it analyses in `history/<seed>/`, named by the millisecond (crates/cli/src/ui.rs `keep_history`), so a replayed seed overwrites nothing: its states land in the first play's folder, and every reader takes a folder as one run, oldest first (crates/core/src/choices.rs, handlog.rs, overrides.rs, tests/history_picks.rs, `tools/status.py`'s run count), so the first play's last state and the replay's first read as one choice, and the two plays count as one run. The bot already keeps a replay apart (`bot/shops/<seed>-<n>`); for the owner, the vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md` ("The owner on the same 25 seeds") has them rename the folder to `<seed>-misclick` by hand before replaying, so this card is that step made automatic: a forgotten rename merges two plays._

Worth: not measured; none yet: 53 runs in the history, no seed played twice (BAVANG15, the one benchmark seed there, is one sitting). It comes up once the owner replays a seed, as the benchmark's owner comparisons do.

What it changes: `keep_history` starts `history/<seed>-<n>/` when the state it keeps is a new run of a seed already there (a run's start, Ante 1's first blind select, after a later state in that folder); the readers that take the seed from the folder's name take it from the save. Test level: the history check and `overrides` on a seed's two plays kept apart, with the folders as they are unchanged.

## What's left of gap 37

Where: any (the Lua for each copy context; the parity tier if the engine's contexts change)

Worth: not measured past what gap 37 records. None of the owner's copy boards in a blind held a joker a copy acts on outside a hand (2BTAA2XK a8-r21 held Mail-In Rebate beside Blueprint in a Tarot Pack, sold before the blind) (the bot's: Rocket on 100 copy-board states, Marble Joker on 64, both outside a hand or not copied: Rocket's raise is under `not context.blueprint`); two copies together on no owner board.

_Parked 2026-12-13 by gap 37's card, which made each hand's copy order a move (`engine::score`'s `copy_arrangements`) and valued a blind's board on the order found._

Left, each its own measurement first: (a) the order at the moments besides a hand: the blind's start (Burglar, Riff-raff, Marble Joker, Cartomancer read the row as it rests; the order search counts the hands Blueprint beside Burglar gives, but not what Riff-raff's, Marble Joker's or Cartomancer's copy makes), the first hand drawn (Certificate), a discard (Burnt Joker, Mail-In Rebate, Faceless Joker), the round's end (Mime's held cards) and leaving the shop (Perkeo); (b) two copy jokers' targets searched together (one copy moved at a time now, a register budget); (c) the copy's order chosen by the hand's chips alone: an order that changes the money or a joker's own growth is never taken, not weighed against the chips; and what the guard reads is the floor pass, so a copy's chance money (Business Card, Reserved Parking: none on the floor) and Space Joker's level-up aren't guarded at all (the outside review of 2026-12-14, F7; recorded 2026-12-17); (c2) where a roll is asked, the order is chosen on the hand's floor and ceiling averaged (where the floor doesn't fall), which weighs a low chance (a Lucky card's 1 in 5) as a half: by the rolls' odds instead; (d) under The Hook the copy's order is set before pressing Play, in Best play and the simulated round alike (a move between the discard and the scoring not modelled: blind.lua `Blind:press_play` queues the discard first), and measured on the hand without its discard (measuring each order on the average over every pair it could take cost 2BTAA2XK a7-r20 32 min against 5 min), so an order that only pays with the cards The Hook leaves isn't found (one found is kept only where the hand with the discard scores no less than the row), even where The Hook takes every card held (one set: no cost to measure); and `sim::held_value` counts a copy board's held cards by that order (since 2026-12-19), so some of its counts follow this, not what the cards are worth: Blueprint, Shoot the Moon, Joker, a Pair of 2s played with 4 and 3 held, both taken, a Queen in the pile: the order set before Play leaves Blueprint on Shoot the Moon with a Queen held (84 against 140), and Half Joker, Blueprint, Constellation with 5 4 3 held and a Steel Queen in the pile; there `held_value`'s two shortcuts (The Hook taking every card, no held card read) say none worth holding, which an order chosen on what The Hook leaves makes right (the outside review of 2026-12-20, gpt-6.3-astra, and its step-5 review; reach in the saved games none: the owner's 2BTAA2XK Ante 7 and the bot's 33 Hook-and-copy states it scanned hold 8 cards, Raised Fist reads 2BTAA2XK's held cards and none of the bot's holds a Steel card); the discard itself is made with the jokers as set, in both (since 2026-12-17); and a held card's worth under The Hook (`sim::held_value`) simulates no discard where the draw pile is empty; (e) face-down plays (`blind` options) show no joker order; (e2) under Amber Acorn the jokers are valued as they sit, unshuffled (the shuffle isn't simulated) and with no copy moves; (e3) the old in-blind joker places (`evaluate_candidate`'s right end, left and freed slot) now run only with `arrange` off (Amber Acorn's blind, unit tests): retire them if Amber Acorn gets its own model; (f) done 2026-12-20 (01b59e6: the bot sets the order named before each play). Best play's order for a play (`advise/play.rs`, `jokers`; found by the review of 2026-12-14): (g) it is named by chips gained, so a move that changes no outcome is named where your row already wins the hand (`blind_blueprint_moved_for_the_play`, P6TPNC3T a8-r21: the row scores 180,680 against 57,253 needed, every alternative's chance 1.0; the fixture pins that move): one measure on min(score, chips needed), and past the need the chips carried, would replace today's gates (0.5% gain, the need reached only by the order, and since 2026-12-19 no order named that doesn't surely reach chips needed your row surely reaches, as it sits or with its copy moves: Misprint's ceiling had the order valued named over a hand your row won on any roll) and drop it; the gates' mirror case is open too: under The Hook the need gate reads floors averaged over the pairs, so where your row's average reaches the chips needed but not surely and another order surely does, none is named for the win (the outside review of 2026-12-20, read in the code, not run); (h) the order named is the first that scores the play as much of your row with its copy moves, the order advice's and the order valued, not the fewest moves (`blind_order_found_for_the_play` moves Cartomancer and swaps Loyalty Card with Baseball Card besides Spare Trousers): put back each joker whose return doesn't lower the measure; (i) done 2026-12-17 (gap 37's fix-forward: by `Joker::id`); (j) the cards' as-they-sit check runs on the analysis's joker order for the hand, not the order named; (k) done 2026-12-17 (its unit test); (l) the play's shown score and chance, and the moves' race, are on the analysis's row (the order valued over the run), not the order named: where Best play now keeps your row for a hand it surely wins (2026-12-19), it shows the valued order's lower floor and chance, a sure-win play can lose the race to another move, and the order panel's "Better order" (between hands) still names the valued order with no "this hand" note, so a player or bot that sets it before this hand gives the win up (reach in the saved games: none; on the owner's 48 in-hand states the change can reach, 33 with Misprint beside a ×Mult joker in CFWUUN7H a3-a5 and 15 under The Hook in GA74B7U3, F67C37FV and 2BTAA2XK, no order is named either side, and the bot saves no in-hand states but its error saves); and the history check's pick line holds no joker order, so it can't see a change to the order named. (m) Best play's shown score below what its own order scores, seen in the game 2026-12-20 on 01b59e6's test board (BAVANG23 with Blueprint and Brainstorm added at the first shop), 1 of the 6 plays the bot moved, the other 5 scoring exactly as shown: at Ante 2's The Mouth, Q♠ Q♦ 8♦ 2♣ shown at 420 (14 Mult) with Green Joker, Fibonacci, Blueprint, Brainstorm, Turtle Bean named, which the game scored 600 (Blueprint through Brainstorm and Brainstorm both copying Green Joker's +6), and so does `balatro-advisor score` on that state, which arranges the jokers to the same order: the engine counts the chain, Best play's number stops short. 420 isn't your row as it sits (Fibonacci first, both copies on it: 240, the order advice's row there); it is one copy on Green Joker (Blueprint moved beside it, Brainstorm still on Fibonacci), so a lead is (b)'s one copy moved at a time in Best play's own pass, not run. The state, Best play and what the game showed: `~/.local/share/balatro-advisor/bot-joker-order-test/capture/a2-r5-002-hand.*` on the main PC (a fixture first, step 1).

## What's left of gap 27's eternal slot: a strong eternal you hold, the pool's eternals, open-pack picks

Where: any

Worth: not measured. The charge (`LongRun::slot_held`, 2026-12-11) counts every eternal you hold as filling a weak slot: on a row whose held eternals are among its strongest jokers, an eternal on offer is charged as the k-th weakest slot when it would take a weaker one (reads low). The pool's jokers (what rerolls and Buffoon packs find, the dig list) are never eternal, though a share of the shop's are at Gold Stake: the offer is charged for its slot and what leaving or a pack would find isn't, a second-order lean toward leaving of unknown size. Open-pack picks moved 4 times (BAVANG11 a2-r3-014, BAVANG22 a2-r3-013, a2-r3-015, a3-r5-027, each to another joker in the pack) and the shop judge can't play them. In the game a Rare or Uncommon Tag's joker can be eternal (made in the shop's area), and rerolled and Buffoon-pack jokers roll the same share (`create_card`); the advice prices the tag's joker at the pool's, which its model never makes eternal; a copy of an eternal (Ankh, a charged Invisible Joker) keeps the sticker (`copy_card`), so it holds a slot for good, uncharged and unlabelled. The 6-slot path (`past` in `slot_held`) is run only by its unit test: no saved shop with an eternal on offer has a row past 5 slots (an Antimatter or Black Deck run's).

_Counted 2026-12-23: 12 of the 412d099 batch's 25 runs ended with 3 or more eternals, all 4 wins among them and 8 of the 21 losses._

What it changes: place an eternal on offer among the eternals you hold by their own By Ante 8 (the long run has one only for jokers it can sell, `sell_base`: the held eternals need one); the pool's finds carry the stake's eternal share (30% of eternal-compatible jokers from stake 4, as "Does keeping a slot open repay the survival it costs?" records from the game source); an open pack's joker picks judged (the judge plays shop picks only). Test level: snapshots and the shop check.

## Vouchers the shop doesn't value say so

Where: any (the shop's voucher notes)

_Found 2026-12-11 by the outside review of 6b33058: `shop_options`' voucher notes for Hieroglyph, Petroglyph, Observatory and Telescope describe the voucher, but nothing says it isn't valued. `plan::apply_voucher` returns false for them, so their long run stays empty. docs/design.md's register says "Hieroglyph and Petroglyph are not valued, and say so", and CLAUDE.md wants unmodelled effects reported as `not modelled`. Older than 6b33058._

Worth: a label on these 4 of the game's 32 vouchers, and on any other whose note doesn't say it's unvalued (not checked); no pick moves.

What's wrong: a voucher the shop doesn't value reads as valued. Changes the output's notes only. Level 1: the snapshot (notes only).

## The bot at `large`: does a 30 s-sized budget everywhere play as well as no limit

Where: local (the batch's command and its row are in the vault note; step 1 runs anywhere)

_The rest of "The bot's deadline as a fixed amount of work" (finished 2026-12-07, 9578dc9; moved up 2026-12-03 on the owner's word, whose question this is: "was it found that the 30s mode is basically more or less as good as the unlimited one?"). That card's Done asked whether `small` or `large` plays as well as no limit: `small` doesn't (mean ante 4.24 against 4.96, past Ante 5 1 run against 11; the vault note's 9578dc9 row, docs/design.md's register row "The bot's work budgets"). 11 of 25 seeds parted inside the first blind's hands (Best play answering "not decided" with its best so far), 10 at a pack, 4 at a skip: no blind select at `small` reached skip-or-play, and a shop's first ranking leaves packs and rerolls unvalued. `large` wasn't run: a batch of roughly 11 hours (not measured: the kept unlimited states since 2026-12-05 spent 5.5 of their 19.7 hours past 30 s each, most of them in the 8faf446 batch beside WoW and swap, so it reads high; and a shop past the money cap isn't cut at any budget), held back on a misread of the owner's 2026-11-20 words as a rule against night runs; there is none, a batch carries on across a suspend (`docs/owner-view.md`, 2026-12-07). `large` isn't the page's 30 s mode: the page cuts only a blind's quick pass at 30 s and lets a shop's or pack's full pass run on (the register row "The live page's time limit"), so this measures the bot's setting, and the owner's question about the page is the blind hands' part of step 1._

_Amended 2026-12-07 on the owner's idea that a shop is "several things in a trenchcoat" and a budget should give each part its own slot (corrected after the outside review of 9578dc9~1..3571c33): what `small` leaves out is where an answer is held, not one pot spent front to back. A shop holds its first ranking before packs and rerolls are valued, and a blind select holds its answer right after the blinds' chances (`advise.rs`, `blind_select_sink`), before every step skip-or-play is built from (the long run, the shop pool's entries, the planets' and tarots' values; it's valued after "ranking"). Before the first held answer a budget cuts only the pool refine's races (to their first batch); and a shop or pack with more money than the cap (`Spending::starts_at`) makes no first ranking at all, so it runs whole: at `small`, 124 shops and packs held nothing and spent 62 of their 139 minutes after where a first ranking would come. Slices per part don't help where the work before the first answer already passes the whole budget; what would is an answer held with every kind of choice in it at a rough value (packs, rerolls, skip-or-play), one for a shop past the cap too, and steps before it that can stop. The cards on those steps: "What's left of gap 20", "A shop's first ranking at a deadline against its full ranking, judged", "A shop's second ranking". If step 1 shows `large` still cutting a kind of choice, that is the card to write, not slices._

Worth: a batch at `large` would take about a quarter less than one without a limit (the 5.5 of 19.7 hours above; in-blind hands not counted, not measured). Runs without a limit are already the same on any load and machine (D22), so that isn't a gain; paired runs at a limit already work at any budget (9578dc9). How often `large` cuts at all: not measured (step 1).

Prompt:
```
1. The cheap read, no game: the 56 states in docs/design.md's register row "The bot's work budgets" (24 shops, 10 packs, 10 blind selects, 12 hands as the bot's quick pass) and the 8faf446 batch's kept first-blind moments where they replay, each at `analyze --budget large` and with no limit (--sims 100 --seed 42): how many shops still answer with their first ranking (`time_limit.held`), how many run past the budget with none (past the money cap), blind selects without a skip-or-play verdict, hands where Best play answers "not decided", and on each how often the top pick or the play differs. If `large` still cuts a good share of any kind, the vault note says so and the batch isn't run.
2. Otherwise the batch, with the one-line notice before a long run (D19): the vault note's command with `--game native --bench --budget large`, in parts of about 50 minutes (`--max-minutes 50`; the same command resumes, also across a suspend), against an unlimited row on the same code where there is one (otherwise name the commits between and what they can move).
3. The row in the vault note (`tools/status.py --bench`, "at large"), the register row's result, and whether reruns use it.

Done = the note says whether `large` plays as well as no limit, or why the batch wasn't worth running.
```

## The Double Tag facts a cloud session couldn't read in the Lua

Where: any (Balatro.exe's tag.lua)

_Found 2026-12-06 by "Skip-or-play weighs a Double Tag's copies against the Doubles playing keeps (gap 21)", made in a cloud session without the game source: (1) a Double Tag doesn't copy a Double Tag (its description; tag.lua `Tag:apply_to_run` 'tag_add', the check on the tag taken); (2) several Rare or Uncommon Tags against a shop's two joker slots (`store_joker_create`, one tag per card made?); (3) each copy of a pack tag opens its own pack (read for a289c0d on the main PC, and the owner's saves agree: about 10 PlanetPack saves after a Meteor x5 skip; a recheck only). Economy's copies doubling on each other is settled by the owner's saves ($16 with one Double became $64)._

_Read 2026-12-23 on the main PC: (1) holds: a Double Tag copies any tag but `tag_double` (tag.lua `Tag:apply_to_run`, 'tag_add'). (2) One tag per card a shop makes (UI_definitions.lua `create_card_for_shop`), so copies past its slots wait for a reroll or the next shop. (3) holds: each copy opens a pack. Left: (2) in `take`, which the claimed "What's left of gap 21" is changing, and the "not read in the Lua" lines in advise.rs and gap 21._

Worth: (1) changes nothing today (a Double on offer counts no copies either way); (2) moves a Rare or Uncommon Tag's copies (the owner skipped for neither in 36 offers) only where the shop's slots run out; (3) is every pack tag's copies. Small; a Lua read, no code unless one is wrong.

What's wrong: read tag.lua `Tag:apply_to_run` and `store_joker_create` for the three; fix `take` in advise.rs's skip-or-play where one differs, and say it in gap 21.

## Gap 14: a joker you keep, out of every sell choice

Where: local (the live page)

_Carded 2026-12-05: docs/design.md gap 14 (raised in play 2026-10-05 and 10-12, a joker sold before its Gold sticker) had no card since the queue began._

Worth: not measured; the owner's two raised cases, both a joker played for its Gold sticker.

What's wrong: gap 14. A per-joker "keep" on the page, kept with the run, that every sell choice respects as it does eternal (a shop joker replacing one, a pack's joker, the rescue list, skip-or-play's Buffoon pack); valued only through win chance, as the gap says. Changes the advice and the page: step 4, and the page's text by CLAUDE.md's rule for it.

## Gap 11: advise.rs's shop options, tarot valuation and outlook in modules of their own

Where: any

_Carded 2026-12-05: docs/design.md gap 11 had no card since the queue began; `advise.rs` is 12,948 lines (2026-12-05)._

Worth: none to the advice (a restructuring); every card that touches the shop or the tarots reads less. Also check the outlook's heuristics note, which the gap says still claims growth isn't projected.

What's wrong: gap 11. Move them out as Best play went to `advise/play.rs` (c7d5f19). A pure restructuring: the snapshot diff unchanged, `cargo test`, clippy.

## Gap 19: the card order searched where an effect reads a place

Where: any (the parity tier)

_Carded 2026-12-05: docs/design.md gap 19 had no card since the queue began._

Worth: not measured: how many saved hands hold Photograph, Hanging Chad or Raised Fist with a choice of order, and what a better order scores there.

What's wrong: gap 19. The engine proposes one order from its cards' maps (`engine/score.rs` `proposed`) and keeps it if it scores more; for each effect that reads a place, try each candidate for it, the rest arranged by their maps. Changes the engine: step 4 and the parity tier.

## Gap 29: winning plays of equal worth shown as a tie

Where: any

_Carded 2026-12-05: docs/design.md gap 29 (raised in play 2026-10-11, I6XKKH65 at The Plant) had no card since the queue began._

Worth: not measured: how often the owner's saved blinds hold two or more plays that win on the spot.

What's wrong: gap 29. Equal plays can leave Best play's race as "budget" rather than "equal" (`advise/compare.rs`, the budget's cut), so the page shows one as the play. Replay the gap's I6XKKH65 state at The Plant first; then the fix the gap names (one group, the highest score first). Changes the advice and the page's text: step 4, and CLAUDE.md's rule for the page.

## Gap 22: a joker bought or sold in a blind changes that blind's hand size and discards

Where: any

_Carded 2026-12-05: docs/design.md gap 22 had no card since the queue began._

Worth: rare by the gap: the advice sells a joker in a blind only under Verdant Leaf (`advise/play.rs` `leaf_sales`), so count the saved Verdant Leaf states holding Juggler, Troubadour, Turtle Bean, Stuntman, Merry Andy or Drunkard before building.

What's wrong: gap 22. `apply_mods` changes only the rounds ahead (`advise.rs` `odds`, `value.rs`); `leaf_sales` keeps the round's start, so the round in play keeps the old hand size and discards. Changes the advice: step 4 on those states.

## Gap 9: the long run's planets for a board that wants several hands levelled

Where: any

_Carded 2026-12-05: docs/design.md gap 9 was named only in passing in another card (the bot's spread boards)._

Worth: measured in part (gap 9, 2026-11-23 at 3143be3): on spread boards (B43IFPN9, hands about 30% each) a planet or Celestial pack moves the next boss ×0.99-1.02 and ranks below leaving; where one level moves the score it ranks clearly above. Not measured on today's code, nor how often the owner's boards are spread.

What's wrong: gap 9. The projection values the planets of one main hand. Changes the advice: step 4, the shop check on Celestial packs and planets.

## Gap 1: Best play's search misses, the budget's early cuts

Where: any

_Carded 2026-12-05: docs/design.md gap 1 was named only in passing in another card ("What each part of the depth buys"); a fixture waits on it (`mark_facedown_spade_kept`)._

Worth: measured on fixtures (gap 1: picks 1% ± 0.5% below the reference's best, wall_cryptid seed 42); how often it costs in the owner's blinds not measured.

What's wrong: gap 1. The budget ranks moves on few rounds and can cut the best early. `search_against_reference` before and after, judged by how close each pick is to the best (step 4); the fixture's `pending_expect` restored when it holds.

## Gap 3: random effects and DNA in the search

Where: any

_Carded 2026-12-05: docs/design.md gap 3 had no card since the queue began._

Worth: not measured; the owner rated it low. First check what still holds: Aura's outcomes reach the Standard pack's cards with a held consumable (`consumable::card_outcomes`), not shown to reach Best play's moves.

What's wrong: gap 3: Aura's random edition as a Best play move with weights, and DNA's race on the same rounds. Changes the advice: step 4.

## Green Deck's no-interest rule read in the Lua

Where: any (Balatro.exe's Lua)

_Found 2026-12-05 by "Green Deck and the cash-out interest as the game pays them" (67ef701, cloud session, no Balatro.exe)._

Worth: none on the saved games (no Green Deck run in the owner's or the bot's); it settles whether the code since that card reads the game's key.

What's wrong: `RunState::no_interest` reads the save's `modifiers.no_interest` and pays no interest at any rate or cap, as the reviewer of 260f37c read state_events.lua `G.FUNCS.evaluate_round` (docs/design.md gap 36), not read again. Read back.lua `Back:apply_to_run` (the key Green Deck sets) and `evaluate_round` (the skip covers a raised `interest_amount`, To the Moon's); fix `save.rs` and gap 36's line if either differs.

Test level: the read; `cargo test` if the key changes.

## Gap 27: a future partner bought once seen, in the long run of a joker on offer

Where: any (bot runs: what it moves lies by Ante 8, past the next ante's boss the shop judge plays to)

_Found 2026-12-05 (cloud session) by "Gap 27: a joker's future partner the stand-ins can't be, measured": docs/design.md gap 27's "Measured 2026-12-05", the diagnostic in the fixtures repo's `patches/gap27-partner-diag-2026-12-05.patch` (its outputs in `-results.tar.gz`). Whether to build it is the owner's call (gap 27 rated high, "very prone to heavy searching and overhead"): a few named combos against about a sixth more shop time._

Worth: on the owner's 144 judge shops, a partner bought once seen moves a joker on offer's long ratio past leaving's on 11 of 173 offers, about 5 of them combos past noise (Photograph with Hanging Chad on three shops, Mime with Baron), the rest within 4%; ≥25% on 7 offers; two offers swapped on 3 of 61, each a near-tie (the bot's 40 offers: none, 1 of 12). Its median lift (3.4%) is noise and selection, not an effect. How far a run moves: not measured. Cost: +3.9-4.5 s a shop in the cloud container (+6% to +23%) for the offers alone.

What's wrong: the long run fills empty slots with stand-ins that never work with what you own, so Photograph is worth the same by Ante 8 whether Hanging Chad can still come or not (Photograph's ratio 0.93-1.12 → 1.27-1.59 with it, on three owner shops). Measured not to do: stand-ins drawn from the pool by their odds (the fix gap 27 first named): a random joker is weaker than the find a player picks, and that, not partners, moves most offers. The change: a joker on offer (and a pair, a Buffoon pack's jokers) valued with its best partner from the pool in an empty slot's stand-in place, at its chance of showing by Ante 8, the rest of the time as now; partners screened cheaply before the full long score (S within 5% of 1 on about two thirds of pairs), with a margin over the best-of-many bias (the same max taken downward: 1.6%). Changes the advice (valuation: `LongRun::long_of`, `long_of_pair`, `fill_slots`) and needs the bot to carry it out: buy the joker the partner term lifts, buy the partner when a later shop shows it (the term again, now on screen: gap 23's pair or a single), and play them together (a run's `not_followed` says where it couldn't). Test level 1 (the snapshot, the shop check, timing) and level 3 as choices, not wins: bot runs on the seeds whose shops offer Photograph, Hanging Chad, Mime or Baron (I6XKKH65, S1XKN84L, CFWUUN7H), old code against new, read at the first different choice and whether the partner was bought and scored with it; wins over batches can't see a few percent of offers.

Prompt:
```
1. Where we are now: docs/design.md gap 27 whole (its "Measured 2026-12-05"), gap 23, the patch above. The owner's word on building it, if not given yet: ask it in one question in game terms.
2. Build the bought-once-seen term in the one measure (no second valuation), its partner screen within the timing limit; Blueprint, Brainstorm and Baseball Card's rarity read as the measurement notes.
3. Prove by CLAUDE.md step 4 (level 1) and the level 3 choices above.

Done = a joker that needs a partner is worth its partner's chance by Ante 8, and on the combo seeds the bot buys the pair and plays it.
```

## What's left of gap 23: a pair's money, perishables, three jokers, packs, the reroll after the buys

Where: any

_Found 2026-12-05 by "Shop combos: jokers bought together and future partners" (e60f13a, cloud session) and its review._

Worth: a pair ranks first on 3 of the 34 shops checked that show two jokers the money pays for (343 of the owner's 2,027 saved shop screens, 162 visits); each item below reaches a part of those, not measured how far.

What's wrong (docs/design.md gap 23's "What's left"): (a) neither joker of a pair is one the money's walk may later sell for a find (`BoardChange::added` none), so it reads a pair low where a later find would beat one; (b) a swap's money left (`money_after`) leaves out its sale's money, a single swap's as a pair's (overlaps gap 17 (b)'s money's walk: check its claim first); (c) the money's walk counts Chaos the Clown's free reroll from `run.jokers` even on an option that sells it (value.rs `money_value_walks`' `chaos`), I6XKKH65 a2-r3's pair sells it; (d) not tried: a perishable joker in a pair (said `not modelled`), three jokers, a Mega Buffoon Pack's two picks, a reroll or a boss reroll on Credit Card's debt (a pair's buys are since 2026-12-23), Credit Card and a joker bought on its debt as one pair, a shop Judgement or Wraith on a full row whose sale would pay for it (still marked "can't afford"; the bot buys before it sells), a sale before the first buy where a free slot would take it, an over-full row; (e) the reroll after the buys, and a reroll against the shop it throws away; (f) `LongRun::past_reached` counts each joker on offer, not a pair. (g) Unproven paths: `in_your_row`'s remap of the second sale where the order advice rearranges the row; "as if bought" takes a shop joker by key, so with two copies on screen it may buy the one the pair didn't value (as a single's does: the card "Two of one joker on offer"). (h) Heuristics: with both jokers used up by Ante 8 the second's place is an empty slot's stand-in, not the typical find; two DNAs' factors multiplied. (i) The unit test `two_jokers_on_screen_are_one_option_bought_together` runs several full analyses (minutes in debug): `pair_sims` on a built `Ctx` would test the room and sale cases faster.

Test level 1 (the snapshot, the shop check on the states each reaches, `shop_judge` on the moved picks); runs only where the bot follows pairs ("The bot buys both jokers of a pair").

## What's left of gap 5: rolled payouts, round targets

Where: any (the parity tier only if the engine's rolled outcome changes)

_Found 2026-12-03 by "The deck path's money on the round-money measure" (cloud). A deck change's money is now measured as a joker's (`LongRun::deck_income`: the round's money on this ante's plain blinds with the deck against yours, dealt card by card, `money_difference`), which counts a difference only past 2 standard errors of its mean. A payout the game rolls stays under that line: one Lucky card pays about $0.55 a round on a plain Ante 2 board (4 seeds of 96 rounds: $0.18-0.81, standard error $0.23-0.43), so it's mostly counted as nothing, and two only sometimes; a Gold card ($0.53-0.80 a round, standard error ~$0.13) always clears it. The projected rounds the deck path used before read it high instead (up to $7.50 an ante for one Lucky card), so The Magician and a Standard pack's Lucky cards now read their money low where they read it high. The joker path has the same noise on its rolled money (Business Card's 1 in 2, Reserved Parking's 1 in 2, a Lucky card's under Lucky Cat). A smaller one: a deck of another size is dealt paired with yours, but the round's targets (Idol's card, Mail-In Rebate's rank, Castle's suit: `Board::draw_round_targets`, drawn from the dealt order) land on other cards, so on those boards its money is partly unpaired (noise, not bias; the reviewer's finding, not measured). Valuation: (a) the engine's scoring pass adds what a roll pays at its chance beside the roll (`RoundResult` carrying it, `plain_round_cash` reading it; the rolls that steer play stay rolls); (b) the targets picked through the pairing (a place in your deck's order, the changed deck's card paired with it, an added card at its share)._

Worth: (a) The Magician on offer or held in 106 of the owner's 5,479 saved shops, packs and blind states (43 of 306 tarot packs, 33 shops, 29 blind states), Lucky cards in Standard packs (43 of 99 hold a Gold or Lucky card or a Gold Seal); one Lucky card's money about $1.6 an ante, two about $3, against $0 counted now; the joker side (Business Card, Reserved Parking, a Lucky card under Lucky Cat) not counted; (b) the round targets: not measured; how far either moves a pick: not measured.

Prompt:
```
1. Read docs/design.md gap 5 and the register row "A joker's money"; `money_difference`, `deck_income`, `plain_round_cash_dealt`, `sim::RoundResult::money`, and where the engine's scoring pass rolls money (engine/score.rs: a Lucky card's $20, the jokers' rolled dollars).
2. Diagnose first: on the owner's saved states with a Lucky card on offer, or a money joker that rolls, how often the round measure counts the money as nothing; how far counting it right moves the pick (whatif, scratch runs).
3. If it moves picks: (a) a roll's money at its chance in the money measure (one field the scoring pass fills beside the rolled dollars), the rolls that steer play unchanged; (b) the round targets through the pairing; one measure for jokers and decks.
4. Prove it per CLAUDE.md step 4 (the parity tier if the engine's rolled outcome changes), the shop check on states with a Magician, Lucky cards or a Standard pack, record in gap 5 and the register.

Done = a rolled payout's money counted wherever a round's money is measured, and the round targets paired, or each measured and recorded in gap 5 as not worth it.
```


## The shop judge's policy reads a held joker as the rounds left it

_Found 2026-12-03 by "The shop judge plays the blinds before each boss chained (gap 28)" (cloud)._

Worth: not measured past one look: the judge's policy (`tests/shop_playon.rs` `Judge::aim`, `with`) reads every board from your jokers as saved and a bought one at its bought size, so on a full row it can sell a grower the rounds have grown (a Green Joker bought two shops ago reads +0 Mult) or keep a fader that's used up, while the chained scoring counts what the rounds did. In 24 trials looked at (2BTAA2XK a2-r2, Z1I5TR1A a1-r1, 7JR7ZTZ6 a4-r12, `BAV_PLAYON_LEGS`) it never sold the Green Joker bought; boards that fill their row with growers and faders aren't looked at.

Changes: neither the advice nor the bot: a test tool (the shop judge). Test: its verdicts against the current judge on shops with a full row holding a grower or fader (rerun with `BAV_PLAYON_LEGS` first: if the policy never drops one, close it as not needed).

Prompt:
```
1. Read tests/shop_playon.rs (`Judge::aim`, `with`, `bosses`) and whatif.rs `chained`.
2. With `BAV_PLAYON_LEGS`, count on the 144 judge shops' moved picks and gap 28's six how often a branch sells or keeps past its use a joker a round changes (`engine::CHANGE_IN_ROUND`, Popcorn, Turtle Bean); if never or nearly, record that in docs/design.md gap 28 and stop.
3. Else let the policy read a held joker at its mean state after the rounds the branch played (the chained runs so far), and judge both on those shops. Commit with the `tools:` prefix.

Done = how often the policy's blind spot moves a branch, measured, and fixed where it does.
```

## Gap 28: blind odds, shop survival and outlook chained

Where: any

_Parked 2026-12-04 on the owner's word ("park it"), from its place under gap 17's pair in the queue, after the chained shop judge read the diagnostic's six moved picks about even (above)._

Worth: the shop's top pick moves outside a tie on about 1.5% of the owner's shops (about 3% counting ties), all at Antes 1-4, toward a grower bought early; judged chained on those six picks: better on 2, worse on 2, summing -0.05 ± 0.12 (docs/design.md gap 28). Comes back up when a judge shows the moved picks better (first: "The shop judge's policy reads a held joker as the rounds left it", above), or when bot runs lose to a fader or a grower misread at Antes 1-4.

_Amended 2026-12-03 (cloud session; measured, docs/design.md gap 28, the fixtures repo's `patches/gap28-chained-diag-2026-12-03.patch` and `gap28-pick-diag-2026-12-03.patch`): your board's chance through this ante, each blind alone and multiplied against the same blinds chained (`sim::chained_through`), is off by more than 0.05 in roughly 11% of the owner's shops (18% at the next ante's boss), every one a board with a joker a round fades or grows (up to +0.57: a Green Joker board's boss shown at 38% that the chained blinds get through 95% of the time). With each option's survival shifted by its own board's chained difference, the shop's top pick moves outside a tie on about 1.5% of the owner's shops (about 3% counting ties), all at Antes 1-4 and one way, toward a grower bought early (Green Joker, Supernova) and away from Ice Cream; the owner, asked whether wrong odds matter where the pick doesn't move: "only if picks move". Not judged yet: the shop judge has this gap itself (the card above). For the fix: the shop's survival and the next ante's boss on each option's board's chained runs (the pick diagnostic did it as a shift; `save_lift` already runs `sim::chained_through` per option board), then the shown odds; The Pillar's blinds with the cards played left out until gap 15's parked card steers the simulated player there (M9T2ND47's Ante 2 boss 0.94 alone, 0.52 chained, 0.91 with the owner's own Small played); the chain skips the round-end steps (Popcorn, Gros Michel, a perishable's rounds); `Ahead` is now built at the blind select (gap 39, aad3a4a), not in the shop._

_Amended 2026-12-03 (cloud, balatro-advisor 15e7b95): the shop judge now reads each boss on the blinds before it chained (docs/design.md gap 28, its last paragraph). On this card's six moved picks the chained diagnostic's pick reads better on 2 (Z1I5TR1A a1-r1's Green Joker, I6XKKH65 a3-r6's Seltzer sale), worse on 2 (2BTAA2XK a2-r2's and 7JR7ZTZ6 a4-r12's Green Joker: Blue Joker and using Jupiter stay ahead), 2 within, summing -0.05 (read alone -0.73): about even, so building the fix isn't shown worth it by these six (their sum's error about ±0.12; and these were the diagnostic's shifted picks, not a fix's): the owner was asked whether to park it (the cloud report, 2026-12-03). The judge's policy still picks on boards read alone (parked: "The shop judge's policy reads a held joker as the rounds left it")._

_Amended 2026-11-17 by "Shop ranking: this ante's every round read (gap 7)" (5ed99ea): the shop's survival now reads this ante's blinds before its hardest round, each from the board an option leaves as it is, the chances multiplied and none of the shops' finds before them (`Ctx::before`, `before_of` in `analyze_as_given`, `BEFORE_READ_FLOOR`): a second reading beside `value::Ahead`, recorded as a bend of "One source of truth" in gap 7's "Left". It is this card's shop survival, so the chained blinds replace it too, with `BEFORE_READ_FLOOR`'s read. How far the product is from the chained chance is not measured (the game deals each blind anew, so only what a blind leaves the next differs: the jokers it changes, the money): measure that first on the at-risk shops of `tools/shops-gap7.txt` (`sim::chained_through` plays the chain). Where a blind before the boss is at risk it leans toward buying now (by how much: not measured; gap 7's "Left")._

Background:
```
balatro-advisor (Rust, this folder). Best play values what a round leaves in this ante's blinds still ahead through value::Ahead (commits 1b20800, 10ada74, 9e53def, c0dc132): each blind is played from the board the one before leaves (sim::chained_runs). docs/design.md gap 28 says the rest don't: the displayed blind odds, the shop's survival and the archetype outlook still play every blind ahead from your board as it is now, so fading jokers (Seltzer, Ice Cream, Popcorn, perishables) count as lasting and growing ones as never growing, which skews shop buys and skips. It's on the "Next" line of "Where things stand". When this card was written (2026-10-22), five Gemini PRs (#9 to #13) were queued for review in other chats and two newer task cards (shop spending bias, gap 15) were ahead of this one; any of them may have changed valuation code first.
```

Prompt:
```
0. First, detach this session: call `detach_session` with "self" (load `mcp__ccd_session_mgmt__detach_session` via ToolSearch). If the app refuses, say so in one line and carry on.

1. Where we are now (written 2026-10-22, may be stale): run `git log --oneline f02cdca..origin/main` and `gh pr list --state all --limit 8`, read gap 28, gap 17 and "Where things stand" in docs/design.md. If another chat is on a branch or running a heavy job (`git branch --show-current`, `pgrep -af 'cargo|balatro-advisor'`), stop and tell the owner. If gap 28 changed meanwhile, do what's left and say so.

2. Follow CLAUDE.md's "Refining the advice" workflow in full. Diagnose first on the owner's saved shop states (`~/.local/share/balatro-advisor/history/`) with a fading or growing joker: how far the shown blind odds and the shop's survival are from the same blinds chained as Ahead plays them, and whether any shop pick moves. If they barely move, record the numbers in gap 28 and stop. If they do, make the shown odds, the shop survival and the outlook go through the same chained blinds Best play uses (one measure, rule 1), keeping the CPU in budget (measure the quick and full pass on a few states before and after).

3. Prove it in full (cargo test exit 0, clippy, snapshot diff explained, history check judged, `search_against_reference` on fixtures whose Best play moved), the advisor-reviewer, update gap 28 and "Where things stand", commit with the `valuation:` prefix and push to main.

Done = the shop's survival, the next ante's boss and the shown odds read on each option's board's chained blinds, judged by the chained shop judge (better, or recorded as judged no better with numbers).
```

## The bot at Red Deck White Stake, against balatro-engine-sim

After: Where the bot's runs end on current code

_Asked for by the owner 2026-12-03 (main PC), parked for later: "record the numbers and maybe offer some analysis"._

Worth: the one comparison with another bot playing the real game, and a test of whether ours can finish a run at all: it has won none of its 185 valid runs (Anaglyph Deck, Gold Stake, since 2026-10-28; furthest Ante 8, twice, both on the owner's seeds), and it has never played White Stake on valid code (3 Red/White runs, all `void`). Not measured.

The numbers (github.com/Anto640/balatro-engine-sim, a Lua mod with its own simulator, read 2026-12-03, last push 2026-11-22; README and ROADMAP.md): its simulator's figures on Red Deck, White Stake, its one setting (docs/GRAND_AUDIT.md: "single config (red/white)… not tuned per-stake"). Its simulator: 41% (65-66 of 160 seeds, 2026-10-18), on its own model of the rules, which it says is a yardstick, not an in-game rate (6% late September, 1% in August). In the real game, its self-player won 9 of 26 and 4 of 26 on two nights (13 of 52, 25%; deck and stake not stated, Red/White by its single config): the number to compare against. No Black Deck or Black Stake figure anywhere in it (README, ROADMAP, CONTRIBUTING, GRAND_AUDIT, HUMAN_RUNS_REVIEW, 2026-12-03). A strong human's 8 runs: 7 wins. What it found, as leads for us: money binds (+$4 a round doubles its sim win rate, yet every way of earning more it tried measured neutral); a shaped deck is its strongest edge (a free Arcana pack every shop at Antes 1-4: 64 → 140 wins of 160); boards valued as a set (copiers, x-mult, retriggers) are its main open problem; early shop supply binds. White Stake has no stickers, so the rentals that drained our Gold runs (docs/design.md, the bot bench paragraph) don't come up there.

Changes nothing (a reading); test level 3.

Prompt:
```
1. Read tools/botrun.py's docstring and docs/design.md's bot bench paragraph; the sim's README and ROADMAP.md ("What has been established").
2. 25 new seeds named as a set (BAVRW01-25), --deck RED --stake WHITE, the bot as it is, no deadline. First 3 as a pilot (stop and write a bot card on errors or advice the bot can't follow); then the rest (several hours: say so in one line, then start, D19).
3. Wins and antes over the 25 against the sim's live 13 of 52 (not its simulator's 41%). Seed by seed only where runs end and why. Where the leads above match where ours loses, name it.
4. Record in the bot bench paragraph with the numbers above; follow-ups parked here. Commit (`docs:`) and push.

Done = our White Stake win rate beside theirs, and where ours loses.
```

## The bot on the owner's own seeds: where its run leaves the owner's

After: Where the bot's runs end on current code

_Asked for by the owner 2026-12-03 (main PC), parked for later._

Worth: mostly a goalpost reading ("as good as the owner", docs/owner-view.md), not a fix. The owner: of the 37 saved runs that reached Ante 2 at 0.30 or above (51 runs, 2026-10-28, Anaglyph Deck, Gold Stake, older advisors), 6 won and 14 got past Ante 5 (docs/design.md, the restart threshold); `tools/status.py` on 2026-12-03: 52 runs, 7 won, 25 with states at Ante 5 or later, some left unfinished ("left"). The bot: no win in 185 valid runs. It has played 4 of the owner's seeds already (Anaglyph, Gold), an earlier pilot of this card on older code: Q815VJET (`owner-seeds-9bf6ea6`, 2026-11-19) Ante 8, where the owner's states stop at Ante 2; A7LD1T91 Ante 5 at 7bb26cd and Ante 8 at 3328b3a (2026-11-19), the owner's states reach Ante 9; Q84UC3NR Ante 5 on the Windows laptop (`win-laptop-hermit`, 2026-11-24), the owner Ante 6; B43IFPN9 Antes 4, 5, 5 with 10 s and 30 s deadlines (2026-11-23 to 12-03), where the owner's states stop at Ante 5's boss. The bot's two Ante 8 runs, its furthest, are both on the owner's seeds. The owner's choice against the advisor's on their own states is already `overrides`; what this adds is the bot's path after the first choice that differs and how far it gets. Not measured.

Changes nothing (a reading); test level 3.

Prompt:
```
1. Read tools/botrun.py's docstring, docs/design.md's bot bench paragraph, CLAUDE.md "Test a card by what it changes" (how two runs of one seed compare).
2. From ~/.local/share/balatro-advisor/history/ and `tools/status.py`: the owner's seeds with each one's deck and stake (from its states) and how it ended (won, lost at which ante, or left unfinished / saved from mid-run: marked, not counted as losses). Every seed with the deck and stake the bot plays, not picked by how far the owner got (a pick by outcome biases the whole-set comparison); the 4 runs above reused where on current code, else rerun.
3. The bot on those seeds, same deck and stake, no deadline; pilot 3, then the rest (say how long first, D19).
4. As a whole: antes and wins, the bot's against the owner's finished runs on the same seeds. Seed by seed only at the first choice that differs on the same screen, and later where screens match again on the same board and money (CLAUDE.md), on seeds where one side got 2+ antes further: what the owner chose there and what the advisor said.
5. Record in the bot bench paragraph; follow-ups parked here. Commit (`docs:`) and push.

Done = how far the bot gets on the owner's seeds against the owner, and the first differing choices where the owner went further.
```

## What's left of gap 26: the order search's cost on big boards, the moments it doesn't score

Where: any (the history and the timing set; no game needed)

_Found 2026-12-05 by "What's left of gap 26: the jokers' order search's open measurements" (cloud), which measured its (2)-(13) (docs/design.md gap 26, "Measured 2026-12-05")._

Worth: the cost: the order search was 258 of 528 thread-seconds in LK1JWUX3 a7-r16's shop (Baseball Card's Uncommons, six jokers whose place matters on 570 of its boards), one of that run's 9 such shops among the owner's 2,534; with `FloorAsked` three of that run's a5 shops took 387 s against 410 (−6%, cloud); the timing set's shops and hands moved 0-1%. The rest is small: one board in 829 where the first and last hands' equal weight picks an order 6.4% below the round's every hand (P6TPNC3T a8-r21); a ×1 Hit the Road on 191 states, 186 of one run, right of every +Mult on all but 3 of 149 rows.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 26 ("Measured 2026-12-05") and the register row for the jokers' order. `order_search` (advise.rs) scores each of 64 deals at the round's first hand and its last, at the rolls' floor and, where the floor's pass asked a roll, the ceiling (`FloorAsked`). Open: (a) the cost on boards with six jokers whose place matters (720 orders × 64 deals × 2-4 scorings): the last-hand moment scored only where a joker on the board reads what it changes (the hand type played before, no discard left, the hands played: found by what the engine reads, not a list), fewer deals for the boards projected to Ante 8, or the search's orders cut by what a pair of jokers can't change; a cache key blind to the listing saves only 25 of 810 there (measured); (b) the first and last hands' equal weight moved 1 board in 829 (reopen if the hands before the last grow or wear more boards: Ride the Bus, Ice Cream); (c) a ×1 Hit the Road reads as order-free (`order_free`'s `no_score`) though it grows in the round, so it can stay left of a +Mult on a row not yet seen; (d) plays chosen in each order tried: not measured; (e) a board an edition lands on after it's arranged is valued without the order search, so a Polychrome there keeps its slot: Wheel of Fortune's on your board (advise.rs, the Wheel's `odds_at`) and Hone's or Glow Up's on the last stand-in (`fill_slots` arranges first); the general fix builds every board a card changes through `Ctx::placed`/`arranged` as Hex's `sim_board` does (small: the Wheel's Polychrome is 15% of a 1-in-4 hit). (f) `FloorAsked` (advise.rs) beside the engine's own `Asked` (score.rs) are two "did the pass roll" wrappers, differing in whether an averaged pick counts: one engine wrapper with that as a mode. (g) the search's objective against the simulated rounds on boards it rearranges (the card's old (10): drunkard_obelisk_sell_screen's projected board survives 0.8558 arranged against 0.8588 as listed): measured only on the owner's own rows, where 2 of 144 judge shops differ past a tie; measure on projected boards or shuffled listings (as on 2026-11-30). Ceremonial Dagger's boards wait on gap 8's card.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, `tools/status.py`, docs/owner-view.md, gap 26 in docs/design.md.
2. (a) first: `tools/timing.py --states` on LK1JWUX3's a5-a8 shops, the order search's share of each (a scratch counter), then a cut that leaves every value bit for bit (the snapshot unchanged) or one judged by the history and shop checks; (b)-(d) only if the history shows more boards than above.
3. Prove it with CLAUDE.md step 4, the reviewer, update gap 26 and the register, commit with the `valuation:` (or `refactor:` for an exact cut) prefix and push.

Done = (a) cut where the values stay or recorded as not worth it; (e) fixed through the one placement step or recorded; (b)-(d), (f) and (g) recorded or done.
```

## Two of one joker on offer: "as if bought" and the owner's choices tell them apart

Worth: two offers sharing a joker's key (Showman's copies, a shop's joker beside an open pack's) are in 0 of the owner's 2,025 saved shops (counted 2026-12-01); where it comes up, ticking the second copy plans the first one's card (its stickers, its "replace" action) and an owner's buy is graded at the first copy's row. Moves no pick: the advice itself reads each offer by its place since the fixes to 71f96d9 (2026-12-02, `Offer`, `ShopOption::offer`).

_Found 2026-12-02 by the advisor-reviewer of the fixes to 71f96d9. Two readers outside the analysis still find a joker option by its label or key: `plan::apply` (plan.rs: the page's "as if bought" checkbox sends the label, then the candidate and the save's card are found by key) and `overrides::is_choice` (overrides.rs: a `Buy` matched by key and the joker sold). Changes the tools and the page, not the advice; level 1._

Prompt:
```
1. Read plan.rs `apply`, ui.rs `planned_body`, the page's `data-plan` checkbox (ui.html), overrides.rs `is_choice` and how `Choice::Buy` is read from two saves.
2. Plan by the option's offer (`ShopOption::offer` indexes `analyze`'s offers: the shop's jokers first, then the open pack's), the page sending an id that tells two rows of one joker apart; grade an owner's buy by the card the saves show bought (its place in the shop, its stickers and edition), not the key alone.
3. A test with two Eggs on offer, one a rental, for each; cargo test, clippy; a page shot if the page's text changes; commit and push.

Done = ticking or buying either copy of a joker acts on that copy. Claim it by the queue header's rule; finishing, delete your claim file.
```

## Fix-forward after 1ae0ad1: test Glass Joker after the break and clarify the Glass comparisons (gaps 18 and 8)

Where: any (scratch probe and docs, no production advice change)

_Moved down by the direction check of 2026-12-22 (it came in at the top from a review): it would be the fourth round on the Dagger and Glass probes, and the first three changed no advice. Worth: a Glass card's break costs a median 0.4% of the run's worth a hand, on 20 of the owner's saved sure hands (gap 18's card below); Glass Joker's growth after one: not measured. It corrects what the docs claim: do it before building on those numbers._

_In play: If a Glass card breaks, Glass Joker grows for the next hand. How much does that help win the round?_

The review of 1ae0ad1 and fixtures 27d66ec~1..24b7f94 found that the owned test in H86 still misses item 6 of the card at 68fcaa5. Use the private patches/gap8-gap18-probes-2026-12-22b files. Amend H86, docs/design.md and the existing gap 18 and 8 cards in place.

1. In gj2 on 41EW553P a5-r12 the ×1 pick plays the Glass A♦ (3.25% round win chance), the preset ×1.75 pick the Glass 10♦ (29.88%). Both presets apply before the selected play. Withdraw the seven-point estimate for breaking the A♦. Keep these as sensitivity readings. Build a legal synthetic owned row with a second hand to play. Score the same first hand at ×1 in both branches. Keep the Glass on survival, remove it and grow the joker to ×1.75 on destruction. Check the subsequent hand on both states with matched draws, record scores and any change to the round result. Keep the inputs and raw checks in private fixtures.
2. Report the two settled pairwise crossings among 15 sampled rounds. Both moves end the round in those two examples, not throughout the sample (F67C37FV plays on). The probe compares the original pick with one alternative, without rerunning the race. For 7JR7ZTZ6 with The World, distinguish the visible 8♣ alone (candidate 119, −2.21%) from the higher-estimate alternative including a face-down card (135, −2.49%). Keep that moment unsettled.
3. Qualify gap 8's “Not measured” for Glass Joker. Preset multipliers were tested on offers and synthetic rows. Distinguish those tests from growth after a break.
4. Initialize the added joker from its own data. The scratch probe clones the first joker without resetting its sale value. On F67C37FV that copies Cloud 9’s $6 into a row with Swashbuckler, which sums other jokers’ sale values. Recheck any retained claims on this board. BLZMQ7NJ has one hand left and cannot test a subsequent hand this round.
5. Check the five small differences with the production comparison and ordering rules before claiming ties or first picks. On 41EW553P a4-r10 (1791559629946), comparing the discard against the adjusted Two Pair on 512 paired samples gives positive better_by despite a difference below 1% (compare.rs checks this before equality). Discarding the K♠ leaves both Glass aces in hand. Call this unsettled and distinguish pairwise evidence from a full race.
6. Retire the obsolete “2 past” and face-down counts in the earlier gap 18 paragraph. In H85 make “had none yet” explicit. N2ELPHBR a1-r3 and a2-r5 had zero Dagger Mult.

Done when the two-branch check and bounded claims check pass and the docs agree. Analysis only. Leave the production step on the parked gap 18 card.

## What's left of gap 18: the look-ahead's gate

_Before using this card's Dagger, Glass or Glass Joker numbers: "Fix-forward after 1ae0ad1", parked, corrects some of them._

_Found 2026-12-01 by "Simulated player: look-ahead gated on what playing on adds (gap 18)" (cloud, balatro-advisor 2642a81) and its review._

_Amended 2026-12-03 by "Counts a round moves that jokers read, valued (gap 18)" (cloud, 62f19d3): also (e) Yorick's count by Ante 8 is linear over its turn, credited in the last turn before the run's end though no step lands there (gap 13); no saved state reaches it (Yorick owned on 12 of the owner's 6,298 saved states, 1 run)._

_Amended 2026-12-22 by "Glass cards break in the simulated round" (measured, nothing changed; docs/design-history.md H86): also (f) what a play destroys or changes in the deck isn't counted: a scored Glass card breaks 1 time in 4, and Vampire strips enhancements. Glass: 5 to 7 of the owner's saved hands score one with a play as sure beside it, for about 2 points of a later blind at most, through the next boss (the largest of 13 rounds' estimates, no bound); past it, and Vampire's: not measured. Corrected 2026-12-22 (H86's correction, a decided pass on 110 of the 119 hands and `LongRun::deck_value`): 20 sure hands before the run's last boss score one (15 rounds, 10 seeds), a break costing a median 0.4% of the run's worth By Ante 8 a hand (at most 2.4%) counted for how long a Glass lasts (0.9% and 3.4% if it lasted all run); in 5 rounds Best play calls a move that scores none tied with its pick (4 of cards in sight, 1 with a face-down card), the break costing −0.2% to 3.4% there, 2 past the 1% tie margin. Glass Joker on offer (3 saved, each beside one Glass card) moves no first pick at ×1.15, first in all 3 at ×1.75, the run-average of about ×1.4 its break gives by Ante 8 not probed; one owned: none saved, none built. Corrected again 2026-12-22 (H86's second correction; the first pass's projection had no growth and no arranged jokers, its readings one block each, and a tie in the round's chance isn't Best play's): through Best play's own projection, a sure hand's break costs a median 0.4% By Ante 8 (at most 2.1%; 0.8% and 3.2% if it lasted all run), and counted in Best play's own values a move scoring none leads past the 1% tie margin in 2 of the 15 rounds where both moves end the round (LVZ4W3KB a4-r10, 7JR7ZTZ6 a7-r22, by 1.4-2% of the round's worth, all tied before); F67C37FV a7-r17 (−1.35%) and 7JR7ZTZ6's moment with The World aren't settled, the glass-free move playing on with the Glass in hand, which the stand-in doesn't charge; it leans ahead within the margin in 5 more hands. 7JR7ZTZ6's 4 saved hands are 3 moments: 1 lists a play of a card in sight beside the pick, 2 only plays of face-down cards. Glass Joker on offer at ×1.4: 8th, 2nd and 2nd, no first pick moves. One owned, added to 4 saved Glass hands (at ×1.75 the broken card kept and 3 rows a joker past their slots, so high): one break in lifts the blinds after the round (The Mark 1% → 46% on LVZ4W3KB, The Eye 63% → 93% on F67C37FV) and a round not yet won 3.3% → 30% from the hand (41EW553P a5-r12), none of which Best play counts. The step it waits on has landed (5423f8f: the simulated round values the deck it ends with), and it has to agree with `glass_presence`, which already discounts the Glass a choice adds. The step itself: a roll in the hand's pass (`Rolls::chance`), the cards destroyed carried in `Outcome` to `Board::after_hand` (Glass Joker and Caino read them), one path for every such card; the parity tier's `GLASS` group then goes._

Worth: the owner's saved games hold 102 hand states with Loyalty Card or Seltzer (of 6,298 saved states; the gate change moved none of their picks, 2026-12-02), and 21 of the 134 sampled hand states hold a consumable; Ice Cream's states not counted. In `player_values` the gate is reached about 600 times in 9,000 rounds (387 open, 236 shut, every decision the same under the gate before and after). How far a pick moves by what's below: not measured; a wrong opening adds one paired 8-future test behind `paired_pick` (mostly time, an alternative can still be taken on noise), a wrong shut (a) loses the look-ahead's line.

Changes the advice (the simulated player, sim.rs `growth_play`/`playing_on_adds`; the cost of `spare_instead`'s futures); test level 1: snapshot, the history check on the jokers it reaches (`BAV_HOLDS` by key, `BAV_SAMPLE=0`), the shop check on the shops holding a counted joker.

docs/design.md gap 18, "What's left of the look-ahead's gate": (a) one hand deep (the play, then the win): at Loyalty Card's counter 0 it stays shut where two hands more land the ×4; (b) the win after the play is the winning play's cards again, and any drop in a joker's numbers on it is taken as a reset playing on spares, so a fade every hand takes (Ice Cream's −5 Chips) counts as spared; (c) the plays are ranked by `play_growth` from the board as it is and only the top one is gated; (d) the win after the play has no draw before it, so The Hook's discard after the play is missed, and The Eye or The Mouth can refuse it where a different winning hand would do (the gate can shut). Finding the win after the play by `finish_play` on the board it leaves answers (b), ranking by `playing_on_adds` answers (c); (a) stays. Also, since 6ccead5 ("Gap 18: cheaper futures to drop the target test"): the sparing play (`spare_instead`) is weighed also behind the target, in steps of futures, and `ride_the_bus_queens_dig`'s quick pass is +25% (7.4 → 9.3 s, cloud), where the round is far behind and it's weighed nearly every decision. A policy round inside the futures costs about 90 µs there (profiled on the cloud, not logged; `best_play_among` and allocations most of it), so a cheaper simulated round is what would pay it back; fewer futures first lost the gain (docs/design.md, the register's look-ahead row). A play that gives up pace for growth (below the policy's line) still isn't weighed. Worth: 1 of 20 in-blind fixtures slower by more than 3%; no pick moved on the saved games.

## Gap 13's horizon at the win ante's boss: a win that ends the run worth only the win

_Amended 2026-12-22: a held tarot's deck already counts nothing there, used or on a card still to draw (`advise.rs` `run_ends_here`). Step 3 covers it with the rest; the flag then goes._

Worth: Best play at the win ante's boss, 53 of the owner's 2,347 saved in-blind states (Amber Acorn 17, Cerulean Bell 16, Verdant Leaf 17, Crimson Heart 3); how far a pick moves: not measured. At Verdant Leaf it decides which joker a sale costs: a grower the round's goals count is charged its long-run worth when sold, another joker nothing, and with Gold cards or Blue Seals held a sale nothing needs can lead (docs/design.md gap 15's bend of rule 1).

_Found 2026-11-30 by "Gap 15's Verdant Leaf half" and its second review. Winning the win ante's boss wins the run, but the round's goals (`LongRun::round_goals`: a dollar, a planet, a card drawn, the jokers' long parts) still value what a win leaves as if the run went on (gap 13). Verdant Leaf's sale works round it for now: its money is left out in `sim::leaf_sale` and `play.rs` `leaf_sales` (rule 1 bent, named in gap 15). Changes valuation (the round's goals at the win ante's boss); the history check on `BAV_HOLDS=boss` at Ante 8 (`BAV_ONLY=-a8-`), `BAV_SAMPLE=0`._

Prompt:
```
1. Read docs/design.md gap 13 (its general fix), gap 15's Verdant Leaf text (the bend of rule 1), `LongRun::round_goals`, `RoundGoals::value`, `sim::leaf_sale`, `play.rs` `leaf_sales`.
2. Diagnose first (workflow step 2): on the 53 saved states at the win ante's boss, how often Best play's pick moves when the goals' long-run parts count nothing.
3. Fix: `round_goals` told whether winning this round ends the run (the win ante's boss, or any boss past it in endless counted as today), and there every long-run part none; the sale's money back in the round's like any money, no special case in `sim` or `play.rs`.
4. Prove it per CLAUDE.md step 4 (the history check on those states and the judge), gap 13 and gap 15 updated (the bend gone), commit with `valuation:` and push.

Done = a win at the win ante's boss is worth the win alone, and gap 15's bend of rule 1 is gone.
```

## Verdant Leaf: the simulated player's own sale raced, not picked by points

Worth: Verdant Leaf is the boss in 17 of the owner's 2,347 saved in-blind states, 2 with the Leaf still to lift; on 40 Ante 6-9 boards played at the Leaf (2026-10-27) the player's sale by points was 0.012 below the best sale or none on average, 3 boards more than 0.05 below. Since 2026-11-30 Best play races its own first step, so this is the player's later sale (after a kept first move, and the blind's row).

_Split 2026-11-30 from "Gap 15's Verdant Leaf half" (its step 3). Racing each sale on paired rounds inside every simulated round (`sim::leaf_choice`, a decision every keep-all line meets again on a new hand each round) costs about 6 × 32 rounds a decision where the pace costs 9 × 6 paces: not affordable as it stands; a cache per board and hand, or the sale decided once per round start, first. Changes the simulated player; player bench._

Prompt:
```
1. Read docs/design.md gap 15 (Verdant Leaf), `sim::leaf_choice`, `leaf_sale`, `play_round`.
2. Measure how often a simulated round meets the sale with every joker still kept (Best play's keep rows, the blind's row) and what a race per decision would cost; find a shape that fits (once per start, cached).
3. If affordable, the player's sale chosen on paired rounds by the round's measure; prove it per step 4 and the player bench.

Done = the simulated player's Verdant Leaf sale chosen by the round's measure, or the cost recorded in gap 15.
```

## What's left of gap 15: The Pillar's cost read per card, and the simulated player steered by it

Worth: 103 of the owner's 2,347 saved in-blind states are a Small or Big Blind before The Pillar (15 of 52 runs). On today's code (be28571) 38 of 175 picks there moved, judged through The Pillar 4 better, 2 worse (−1.5%, −1.3%) and 32 tie or unclear averaging −0.4% (each within noise, leaning worse together, about −12 points against the four better's +105): this card is about those small moves and the cases the fit can't read yet. How far it moves a pick: the lone Stone card on I6XKKH65's last hand is level with K♣ 2♣ by the reference search (2026-12-22: no longer the pick on any of three seeds); `ride_the_bus_queens_dig` keeps the Queens out on its replay seed only. The rest not measured.

_Found 2026-11-30 by "Gap 15: Best play weighs The Pillar's cards" (be28571, WSL laptop) and its two reviews; docs/design.md gap 15, "Done 2026-11-30", its "Left" (1)-(5). Changes valuation (`value::Ahead::played`, `ridge`) and the simulated player (`play_growth`, `growth_play`, `spare_instead`, `with_fillers`); level 1 with the snapshot and the history check on `BAV_HOLDS=bl_pillar` (`BAV_SAMPLE=0`), judged through The Pillar (`history_judge`, `BAV_JUDGE_CHAIN=8`: about 15 minutes for the picks and 25 for the judge on the WSL laptop). Fixture `pillar_last_hand_keeps_steel_and_stones` holds in full since gap 24's Stone cards (2026-12-22), on its own seed only: another seed still plays one Stone alone._

_Amended 2026-12-01 by "Simulated player: a debuffed joker steers no play" (1255abe): one more case for step 3's fillers against the draw. In P4NKP4S7's Ante 3 shop (a perished Half Joker), the fillers that change turns on moved Blue Joker below an Arcana Pack and, on a second save of that shop, below leaving, inside the tie band. The shop judge calls both worse (0.053 ± 0.019, 0.042 ± 0.018). Blue Joker reads the cards left in the deck, which free fillers cycle (unverified; docs/design.md gap 7)._

Prompt:
```
1. Read docs/design.md gap 15 ("Done 2026-11-30" and its "Left"), `Ahead::played`, `ridge`, `RoundGoals::played_shift`, and `play_growth`, `growth_play`, `spare_instead`, `with_fillers` in sim.rs.
2. Valuation: test each card kind's fitted cost (gᵀw, its standard error from the fit's full covariance) instead of each group's weight; the groups' noise resampled from the runs with the sets' correlation kept; a card made or changed in the round priced by its groups; the groups from the engine's `hand::is_suit` / `card_id`; the sets in batches that stop once nothing shows. Measure each against the judge through The Pillar on the moved picks.
3. Simulated player (rule 3): one `RoundGoals` value for what a played hand changes (the jokers' growth and `played_shift`), used where a play is valued (`play_growth`, the finish, the fillers against the draw they cycle in), and `growth_play` / `spare_instead` open where the goals count anything a play changes. Player bench before and after.
4. Prove it per CLAUDE.md step 4, the reviewer, gap 15 updated, commit and push.

Done = before The Pillar each card's own cost tested and the simulated player playing to it, judged through The Pillar, or measured and recorded in gap 15 as not worth it.
```

## The shop timing set holds shops like the fixtures that grew

Where: any

Worth: the live shop's full pass. 7db2e2f (2026-11-22, the next ante's boss read as the game draws it) added 21-32% to three shop fixtures while its timing on the set read shops -4% (busy PC). a9dc446 (+2-18%) and 1b5b455 (+31% on shop_mail_in_sold_rich) likewise grew rich or late shops more than the set showed (+6%, +7%). How often such shops come up in the owner's history: not measured.

_Found 2026-11-28 measuring why cargo test got slower; each step pinned to its commit on the six slowest fixtures (laptop, single runs). A blind's quick pass answers by 30 s live (`DEFAULT_DEADLINE_S`), so face-down hands need no wait budget; a shop shows its first ranking within seconds and the full pass runs on, which the set's `full` group times._

Prompt:
```
1. On one machine, both sides there: time the set's 5 shops and shop_directors_cut_for_the_final_boss, shop_mail_in_sold_rich and drunkard_obelisk_sell_screen at 1b5b455 and 7db2e2f, and say what the shops that grew have that the set's don't (money, ante, the board, the next ante's boss pool).
2. Add to tools/timing-states.txt two or three of the owner's saved shops that carry it, in the `full` group, so the set stays about as long to run (drop a shop it no longer needs if it grows past ~10%).
3. The ceiling moves with the set: time the old set and the new one on one machine and bring the owner the `full` ceiling scaled by their ratio; the owner sets it.
4. Commit with the `tools:` prefix and push; CLAUDE.md or docs where they describe the timing set.
```

Done = a change that slows shops like these shows in `tools/timing.py`.

## What's left of gap 33: the keep-or-let-go's noise test and its greedy pass

_Parked 2026-11-28 by a Claude review of 5295323 and 479d2ca (done in Antigravity). Changes valuation (`LongRun::build`, `compare.rs`); slow shop checks. (1) `compare::clearly_better_ratio` tests the paired ln-ratios past 2 SE plus "the mean is higher by any amount", while the value is the arithmetic mean (`gain = score / before`): a let-go whose mean gain is noise passes whenever the log test does, and a let-go whose gain sits in a few high rounds fails although the arithmetic difference is clear. The review of 5295323 proposed a paired ratio of means (R = mean(a)/mean(b), SE from d_i = a_i − R·b_i), which handles the heavy-tailed ×c case it was for with SE 0; 479d2ca built the log test instead, unmeasured. The heavy-tail case itself (CV ≥ √48/2 over 48 rounds: one round carrying most of the total) wasn't counted on any saved shop. (2) The greedy pass never re-tests a committed fate: a rental sold in pass 1 because the walk couldn't pay a find stays Sold after pass 2's let-go frees the rent. (3) Up to 5 candidates × 3 ways each get one 48-round test and the largest gain is taken, so a neutral let-go passes more often than 2.3%; rule 6 says simulate more where options are close (`compare::race` with Kept as the status quo, D8). (4) `joker_worth`'s clamp zeroes a positive `gone` but keeps an equally noisy negative one; its test uses an eternal 8 Ball that `round_worths` never reads. (5) When only `Sold` is clearly better than keeping but `Replaced` has the higher mean, the pass commits `Sold` (`best_clear` over `best_way`)._

Worth: small so far. 16 of 144 owner shops moved fates under 5295323's diagnosis, but the shop check of 479d2ca against 2ce0cde on all 144 (2026-11-28, docs/design.md gap 33) moved 0 top picks and 3 second or third options. How far (1)–(5) move picks: not measured.

Prompt:
```
1. Read docs/design.md gap 33 and rule 6, `LongRun::build` in value.rs and `clearly_better`/`clearly_better_ratio` in compare.rs.
2. Count on the 144 judge shops (`shop_judge_states.txt`) how often the linear, the log-ratio and a paired ratio-of-means test disagree on a let-go, and which the judge backs; keep the one that judges the arithmetic gain (one measure), or say why not.
3. Re-test committed fates after the forward pass until nothing changes; take the way with the higher mean once a let-go is clearly better; consider the race for close calls (cost in the timing).
4. Prove it per CLAUDE.md step 4 with a `Shop-check:` line, the reviewer, record in gap 33, commit and push.

Done = one noise test that judges the value's own gain, and the greedy pass's fates re-tested, or the gap records why not.
```

## The money's walk tries its bar and its reroll caps together

_Found 2026-11-27 by "The money's walk caps the rerolls of the shop you're in apart from the shops ahead". The money's walk (`advise.rs` `money_walks`) chooses the bar a find must clear at no rerolls in the shops after a blind, then the caps under that bar (the register's budget: "not the bar and a cap together"). A bar that only pays with rerolls is never tried with them. On P4NKP4S7 a3-r7 (Ante 3, $18), next ante: the reroll option's best was bar 0 at one reroll here and none ahead (615.7 on the walks it's chosen on), while bar 1 at one reroll a shop read 681.3 (the old code tried it, by the one cap's floor of one); leaving's bar 1 at one reroll a shop is never tried. Every option is held alike, so the ranking moves less than the values; a change to the money's walk: level 1 and the shop judge._

Worth: not measured. On that one shop, about 10% of the reroll's walk value; how often a higher bar with rerolls beats the chosen pair, over the 144 judge shops: not counted. Cost: one more pass of the bars at the chosen caps (+2 policies a walk call) or the pairs tried together (+several).

Prompt:
```
1. Read docs/design.md's register row "The money's walk" and `money_walks`' policy search (phases Bars, Ahead, Here, Reserve).
2. Count, on the 144 shops in the shop judge's list, how often a bar tried again at the chosen caps beats the chosen bar on the walks the policy is chosen on (a scratch trace, removed after).
3. If it moves picks: retry the bars once at the chosen caps (or another search inside a stated budget), prove it per CLAUDE.md step 4 with the shop judge on the moved picks, and time it.

Done = the bar and the caps are chosen so a bar that pays only with rerolls is tried with them, or the gap says why the budget stays.
```

## A pack opened at blind select walks a shop that isn't there

_Found 2026-11-27 by "The money's walk caps the rerolls of the shop you're in apart from the shops ahead". `shops_ahead` (`advise.rs`) counts any open pack as being in a shop (`run.screen.in_pack()`), so a pack from a skip tag, opened at blind select, gives its options' money walks a shop you're in with rerolls there. Every option shares it, so the ranking moves little; since 2026-11-27 that shop has its own reroll cap, which the walk now optimises. Tell a pack opened from a shop from one opened from a tag (the save's state before the pack) and walk only the shops there are._

Worth: not measured: how many of the owner's saved pack screens were opened from a tag (a count in the history), and how far a pick moves there.

Prompt:
```
1. Read `shops_ahead` and where a pack screen's run state says what it was opened from (save.rs, the game's G.STATE before the pack: game.lua).
2. Count the owner's pack screens opened at blind select; on a few, compare the picks with the shop you're in dropped.
3. If picks move, fix `shops_ahead` from the game's state and prove it per CLAUDE.md step 4 (snapshot on the pack fixtures).

Done = a pack opened at blind select walks no shop you're in, or the gap records that it moves nothing.
```

## What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_Parked 2026-11-24 by "The steps a deadline can't stop yet" (a blind select now answers with its answer so far, Best play's first batch stops at the rounds every move has). Two steps still run past a deadline and say so: the joker pool's screen and refine before a shop's first ranking (a fixed 60 rounds for each of ~150 pool jokers, then 300 for the top 12; B43IFPN9's 20-card Ante 5 state: 277 s and 59 s), and a held tarot's or spectral's value inside a blind's quick pass (`tarot_values`' fixed-count rounds; Best play's "use X first" reads its targets, so it can't be dropped; 2BTAA2XK's Ante 7 hand at a 30 s limit: 38 s in all, 3 s of it this step, 5 s Best play's first piece of its first batch, on a loaded PC, 2026-11-24). A stop needs either a pool screened in batches every joker gets (as a race samples) or a first ranking that doesn't read the screen, and a tarot value on the rounds it has. Changes the advice's time at a limit, not its picks without one._

Worth: on the live page's timings (2026-10-09..11-13, older code), 10 of 211 shops reached the end of the screen past 30 s (at most 78 s), and the shop-options step of a blind's quick pass ran over 10 s in 6 of 1,691; with botrun's `--deadline 30` those answer within its process limit (S + 120 s), so no run ends there. How often the bot's own boards reach them: not counted.

Background:
```
balatro-advisor (Rust, this folder). An analysis given a deadline (`progress::Progress::with_deadline`, D22, docs/design.md gap 20) answers by it: the races stop with their leader so far (`compare::race_with`, Best play's first batch at the rounds every move has), a shop or pack answers with its first ranking and a blind select with its answer so far (`FirstSink`, `hold_fallback`, `TimeUp`). Before a shop's first ranking, the pool's screen (`evaluate_candidate` on `opts.screen_sims` rounds for every pool joker) and refine (the top `rescue_top` on the full count) can't stop; in a blind's quick pass, the held consumables' values (`tarot_values`, the "shop options" step) can't either.
```

Prompt:
```
1. Read gap 20 and D22, `progress`, the screen and refine in `advise::analyze_as_given`, `evaluate_candidate`, and `tarot_values`' quick path.
2. Make the screen stop as a race does (every pool joker on the same first rounds, more while there's time, what's kept labelled), or hold a shop answer that doesn't read it; give a held tarot's value in a blind the rounds it has at the deadline.
3. Prove: the snapshot unchanged with no deadline; the slowest shops and 2BTAA2XK's hand at `BAV_DEADLINE=30`, judged.

Done = a shop and a blind's quick pass answer by the deadline plus a few seconds. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The live page's best so far, updated while it runs: one answer that grows, not fixed tiers

Where: local (the live page)

After: What's left of gap 20: a shop's pool screen and a held tarot's value in a blind, past the deadline

_Seen 2026-12-05 by the owner's BAVANG15 run (Ante 8, Verdant Leaf): after the sale Best play advised, the page showed the quick pass's discard, then the full pass's, which was the first one again ("seems a bit gappish here"). A quick pick that the full pass overturns is what this card's Worth measures._

_Found 2026-11-24 on the owner's question ("3 timing tiers, 10s, 30s and long [...] or perhaps it could just give an answer in each tier but keep going as long as the user hasnt done anything yet in the game?"). The page already keeps going until your next move (the full pass runs on after the 30 s quick pass and is dropped when the game writes a new state), but between answers it shows nothing new: Best play's race has a leader after every batch, and a shop its first ranking, then nothing until the full ranking. Showing the leader so far after each batch, marked as still checking, gives the 10 s / 30 s / long tiers without a setting: you act when you like. What can't answer early (a shop's pool screen) is the same obstacle as for a deadline, so this sits after that card. Changes the page and the analysis' sinks, not the picks; page text by the CLAUDE.md label rule._

Worth: on the page's timings (2026-10-09..11-13, older code) 293 of 1,691 quick passes in a blind took over 10 s and 50 over 30 s; 174 of 550 full passes over 30 s, 30 over 2 minutes. How often the best so far at 10 s already is the final pick: not measured (the history check at `BAV_DEADLINE=10` against none would say).

Background:
```
balatro-advisor (Rust, this folder). The live page (crates/cli/src/ui.rs, ui.html) runs a blind's quick pass at a 30 s limit, then the full pass, and drops a pass when the game writes a newer state (`progress::Progress::stop`). A shop's first ranking reaches it through `advise::FirstSink`. Best play's race (`advise/compare.rs` `race_with`, called from `advise/play.rs`) has a leader so far after every batch.
```

Prompt:
```
1. Read ui.rs's passes, `FirstSink`, `race_with`'s batches and docs/design.md gap 20.
2. Hand the page Best play's leader so far after each batch (and a shop's ranking as it fills in), shown as still checking until the race ends or your next move; no tier setting unless the history check at 10 s shows early answers often wrong.
3. Prove: the snapshot unchanged; the page drawn (tools/page_shot.py) on a slow saved hand, a reader's check of its labels; the history check at `BAV_DEADLINE=10` against none, judged, says how often the 10 s answer holds.

Done = the page shows the best so far within seconds and refines it until you act. Claim it by the queue header's rule; finishing, delete your claim file.
```

## Timings on a loaded PC read against a speed measured beside them

_Found 2026-11-23 by "An answer by a deadline", on the owner's question the same day (docs/owner-view.md: "i often have the pc on some load (like playing some other game [...]) so i wonder if things can be timed and just consider its load"). `tools/timing.py` already compares two builds under the same load (both on each state, one after the other, the fastest of `--repeat`), so its old-against-new ratios hold on a loaded PC; what doesn't are absolute times read across days (the budget in `tools/timing-states.txt`, a check's "time saved", a deadline's effect: the same 30 s holds fewer rounds under load). A tool change: time a fixed piece of work (`balatro-advisor bench`, a few seconds) before and after each heavy timing, log it with the result, and report times also scaled to the quiet PC's bench. Changes tools only; level 1 (the timing set run quiet and loaded, the scaled times within a few % of each other, or the card closed on that)._

Worth: not measured. Today's load went from about 8 to about 60 and back in minutes while analyses ran (12 threads; the owner's game about 3.5 cores steadily), so the chats' own jobs are the larger and less steady share; how far a scaled time moves a check's verdict isn't known. It decides whether a budget or a deadline result measured on a busy day can be compared with one measured on a quiet day.

Background:
```
balatro-advisor (Rust, this folder). tools/timing.py times two builds on the same saved states one after the other (`tools/timing-states.txt`, its per-machine budget lines); `balatro-advisor bench` measures the machine's speed. A loaded PC (the owner gaming while chats work) slows every absolute time; only the old-against-new ratios hold.
```

Prompt:
```
1. Read tools/timing.py, tools/timing-states.txt's budget lines and `balatro-advisor bench`.
2. Log a bench time beside each timing run (start and end) and print each group's total also scaled to the bench of the machine's quiet reference (recorded once in timing-states.txt).
3. Run the timing set once quiet and once with a load (the owner's game, or `stress`), compare the scaled totals; keep the scaling if they agree within a few %, else close the card with the numbers.

Done = a timing taken on a busy day says what it would be on a quiet one, or the card closed with why it can't.
```

## A shop's first ranking at a deadline against its full ranking, judged

_Found 2026-11-23 by "An answer by a deadline" (its second review): with `--deadline` the bot leaves a shop on its first ranking, which leaves out packs, rerolls and tarots and doesn't weigh leaving against them. How often its top pick differs from the full ranking's, and by how much, isn't measured, so bot runs with a deadline can't be compared with runs without one. Changes nothing until measured (level 1: the saved shops); a floor for botrun's `--deadline` after it is a bot change (level 2)._

Worth: not measured. One bot run at 10 s (B43IFPN9, 2026-11-23): 19 of its 24 answers at the limit were shops answered by their first ranking, and it lost at Ante 4 with one joker where the owner's run reached Ante 5 (one run, not comparable choice by choice). It decides whether botrun's `--deadline` is fit for level-3 runs or only for getting past slow states.

Background:
```
balatro-advisor (Rust, this folder). With a deadline, `advise::analyze` answers a shop or pack past it with the first ranking (`FirstSink`, the `TimeUp` unwind; D22, gap 20): its options final but packs, rerolls and tarots not valued and leaving not weighed against them. tools/botrun.py's `--deadline S` passes it to every analysis. `tests/history_picks.rs` runs blinds only; the shop judge plays a shop's pick on.
```

Prompt:
```
1. Read `analyze`'s deadline wrapper and `FirstSink` (crates/core/src/advise.rs), tools/botrun.py's shop step, `tests/history_picks.rs` (blinds only) and the shop judge.
2. On the bot's saved shops (`BAV_HISTORY` at ~/.local/share/balatro-advisor/bot/shops/), the first ranking's top against the full ranking's on the shops whose full pass takes over 10 and 30 s: how often they differ, each difference judged by the shop judge.
3. Record the numbers in gap 20 and botrun's docstring; if the first ranking's top is often worse, give botrun's `--deadline` a shop floor (the full pass up to a cap) and say so.

Done = the bot's shops at a deadline are measured against waiting. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The bot rerolls the boss where the advice says

After: Boss rerolls valued and advised (Director's Cut, Retcon): this ante's boss and the next ante's, through the money's walk, and when to use one at the blind select

_Found 2026-11-22 by "The next ante's boss read as the game draws it": tools/botrun.py has no `reroll_boss`, so a bot that buys Director's Cut never uses it, and no bot run can show what a reroll is worth. Changes the bot._

Worth: the bot's runs on recent code end at Ante 8 on 2 of 3 of the owner's seeds (Q815VJET at Violet Vessel with $8). How often the bot buys or holds a reroll voucher, and how far a reroll moves its runs: not counted.

Prompt:
```
1. Read tools/botrun.py `blind_select` and the blind select's reroll option (the card above); the game's `G.FUNCS.reroll_boss`; balatro-agent's mod for how the bot calls a button (copy and adapt with attribution, CLAUDE.md "No coupling").
2. Reroll where the boss's row says so (the analysis JSON's `blinds[].reroll.verdict` is "reroll"; "later" means wait for the boss's own blind select); log it; `not_followed` where it can't.
3. Level 2: one bot run on Q815VJET (Violet Vessel at Ante 8).

Done = the bot rerolls the boss when the advice says to. Claim it by the queue header's rule; finishing, delete your claim file.
```

## What's left of gap 13 (a): boss rerolls past the first, in a blind, and the Boss Tag

_Found 2026-11-22 by "Boss rerolls valued and advised (Director's Cut, Retcon)…", which valued one reroll a boss on the money's walk and put a keep-or-reroll line on the boss at the blind select (docs/design.md gap 13 (a)). Left: (a) Retcon's rerolls past the first (one counted); (b) this ante's reroll and the next ante's paid from one walk's money (each walk pays its own $10); (c) in a blind, the boss's chance ahead (`value::Ahead`, what Best play's growth and money are worth) read without a reroll you hold; (d) the bosses' fits a reroll is read on are out of the ranking's error (gap 7), and at the win ante the $10's long-run worth still counts (gap 13's general fix); (e) the Boss Tag's skip is "not valued" though it is a free reroll of this ante's boss (tag.lua `tag_boss`, the same `G.FUNCS.reroll_boss`): skip-or-play could read it on `Scores::with_reroll`; (f) a reroll of this ante's boss draws one more (`bosses_used`), narrowing the next ante's pool, and a pool of one least-drawn boss rerolls into the next tier: neither valued; (g) a find whose simulated gain is beating the boss itself (Chicot, Luchador) read as score with the reroll counted on top (an over-count); (h) Credit Card's debt: the game allows the $10 against `dollars - bankrupt_at`, the advice only at $10 held. The full list: docs/design.md gap 13 (a), "Still left of (a)". Changes valuation (skip-or-play, `Ahead`)._

Worth: the owner held Director's Cut in 3 of 52 runs (169 saved screens holding it and 16 with it on offer, Antes 6-8), Retcon in none, so (a) is worth nothing on the owner's history; (b)-(d) and (f)-(h) not measured; (e): how often a Boss Tag is on offer not counted.

## The Hermit held for a richer shop: hold against use-now proven, and what the owner's play says

_The rest of "Money consumables used at their best moment: The Hermit held for a richer shop, Temperance for grown sell values" (2026-11-24/25), put back behind its prerequisite. What's built: a money card pays on the money its price leaves, and is valued by its money even at $0. A shop one gets "X · hold it" where a shop ahead pays $1 more as money now (`hold_plan`, `HeldMoney::worth`, `Gain::slot_rounds`). A held one's "(you have it)" ranks using it against holding. The bot buys and keeps a "hold it" card. Fixtures: shop_hermit_held_while_poor, shop_hermit_last_dollars_not_used, shop_hermit_capped_used. What isn't proven, and why:_
- _(a) Hold against use-now is tilted by the walk's one reroll cap. Using it now walks in the shop and holding walks out. On Q84UC3NR's shop Hermit (Ante 2, $13), holding read 0.774 against 0.662 for using it now. With the use walked out too, on an earlier build of the same change, it read 0.774 against 0.752. On the held one, 0.756 against 0.732. So the direction held in both stays on these two states, but the margin is the cap's. Since 2026-11-27 the shop you're in has its own reroll cap and every option walks it (the prerequisite, done): the shop Hermit ranks holding 0.774 against 0.752 used now (next-ante survival 0.828 against 0.817; 0.774 against 0.662 above are ranks), the held one (1792084216332) 0.867 held against 0.851 used now (0.762 before). The direction holds on both; what's left of the margin is (b)'s._
- _(b) A held card's later pay is counted as money now, its wait uncharged (less only the interest the pay now would have earned): what money now would buy in the shops before it isn't taken off, which reads holding high. On the bot's $3 shop (the pay now $0, so no interest either; the hold pays five shops on), buying the Hermit with the last $3 to hold ranks first (0.367 against 0.341 for leaving), through the long run alone: this ante's survival is 0.717 against 0.747, next ante's equal._
- _(c) The owner's play: 11 of 11 money cards they held were used in the shop they got them in. Of the 8 Hermits, all but two were at or above its $20 cap (the 3 Temperances paid their jokers' sell values, +$16 to +$21). The two Hermits below it ($10 and $12, Q84UC3NR and 8I93CDBG) were copies The Fool had made. The advice now says hold in those. The owner's words ("buy a hermit but use it later when you have more money (if low)") say hold, and they came after that play: "the hermit idea i learned in reddit after any of my play sessions and it seemed to maek sense a lot" (2026-11-26), so the advice holds (fixture shop_hermit_held_while_poor expects it). Using one now also leaves it as the last tarot used, for The Fool to copy (`G.GAME.last_tarot_planet`), and that isn't modelled._
- _(d) No bot run has yet shown a Hermit bought low and used rich. The one run (Q84UC3NR, Gold Stake, Ante 5, 0 errors, on code before the last fixes) showed Temperance bought to hold for a planned +$7 against +$4 used at once, and used for +$7. Its only Hermit was the $0 fault since fixed._

_Moved down 2026-11-27 by a direction check: its main effect is committed (f454b60) and its prerequisite done (4799be9); what's left is the margin's lean (b), The Fool's copy and a bot run, a parked remainder of gap 16 (see "What's left of gap 16" above)._

Worth: a money card is on offer in 21 of the owner's 2,026 shop states (The Hermit 12, Temperance 9) and held in 8. How often the bot meets one low: not counted.

Prompt:
```
1. Read gap 16's money-card paragraph, `hold_plan`, `money_card_pays`, `HeldMoney`, the three shop_hermit_* fixtures, and the prerequisite's result.
2. Rerun 8I93CDBG's Hermit shops and the bot's Q84UC3NR a2-r3-010 shop on today's code (Q84UC3NR 1792084199882 and 1792084216332: (a)); judge hold against use-now there. Count (b)'s lean: a later pay counted as money now, its wait uncharged (what money now would buy in the shops before it, on the walk).
3. Value The Fool's copy of the last tarot used (the owner's reason to use one now, where a Fool is likely ahead).
4. A ~20-minute bot run on a seed with a shop Hermit at low money (Q84UC3NR), Profile 3.

Done = a Hermit is bought low and used rich where that pays more, shown on the owner's states with the cap fixed and in a bot run; where the fixed cap reads using it now higher, that's recorded in gap 16, not patched.
```

## Money jokers played with the money you'd hold at each blind (Bootstraps, Bull)

_Found 2026-11-17 by "Shop ranking: this ante's every round read (gap 7)" (5ed99ea) and its review: the board an option leaves keeps the run's money (`Board::dollars` is `run.dollars`; `with_joker` and a sale's board don't change it), so a joker that reads money (Bootstraps, Bull: `engine/score.rs` reads `self.dollars + earned`, the game `G.GAME.dollars` in card.lua) is played with the money held before paying for it, and a sale's board without the sale's money, in every round simulated. Since that card the shop ranking reads this ante's blinds before the boss, where it's widest: bot run BAVANG04-3's Ante 3 shop (`~/.local/share/balatro-advisor/bot/shops/BAVANG04-3/a3-r6-012-shop.jkr`, $10, Bootstraps $7, a perished Lusty Joker): your board with Bootstraps played at $10 gets through the Small 97%, the Big 95%, the boss 61%; at the $3 you'd hold, 94%, 56%, 4%, your board's own; Bootstraps reads as the first take on seeds 42-44. docs/design.md gap 7's "Left", second bullet. Changes valuation (the board each option's rounds are played on): level 1 with the snapshot, and gap 7's 55 shops for buy-or-keep._

Worth: a joker that reads money is on offer in 1 of gap 7's 55 shops (`tools/shops-gap7.txt`) and held in 2 (Bull in A7LD1T91 Ante 7, Bootstraps in BAVANG15-4 Ante 5); in the one on offer it decides the bot's first take. Over the owner's whole history: not counted.

Background:
```
balatro-advisor (Rust, this folder). The board each shop option is simulated on keeps the run's money before the price is paid (`Board::dollars`), so Bootstraps and Bull read money the run won't have; since the shop ranking reads this ante's blinds before the boss (5ed99ea), that weighs most at the Big Blind. docs/design.md gap 7's "Left", second bullet.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, gap 7's "Left" in docs/design.md, `with_joker`, `Board::dollars` and what reads it (engine/score.rs), the money's walk (`money_value_walks`: a round's measured money).
2. Diagnose: on BAVANG04-3's shop and the two that hold one, what each blind's money would be (the price off, then each round's reward, interest and the board's money as the walk counts it) and how far the chances move.
3. Fix generally: each simulated round played with the money held then, for every option's board and yours, from the walk's own money by round.
4. Prove it per CLAUDE.md step 4 (the snapshot; the 55 shops of `tools/shops-gap7.txt` on seed 42 for buy-or-keep), record (gap 7, the register), commit with the `valuation:` prefix and push.

Done = a joker that reads money is played with the money you'd hold at each blind; BAVANG04-3's Bootstraps read at $3 at the Small.
```
## The shop ranking's planet tie-break: a total order, weighed against value

_Found 2026-11-14 by "An open pack's "skip" loses its ties when skipping keeps nothing (gap 32)" (d2f5ef7): within a tie, two planets go by the easier hand first (`rank_options` `by_flex`), ahead of value. It compares only planet with planet (Equal otherwise), so with a joker or a pack in the same tie the order can run in a circle (planet A before B by flex, B before the joker by value, the joker before A by value) and then follows the listing; and in the 2026-10-12 Planet pack Pluto (High Card, +0.2% By Ante 8) leads Mercury (Pair, +1.3%), which the owner took. Changes the noise stage's order within a tie; level 1._

Worth: the first pick goes to the planet worth less in 1 of 9 sampled Planet packs of the owner's (of 110; the other 101 not counted), there +1.1% By Ante 8 between the two, inside a tie by definition (the chance now and the money don't move: picks are free); the circle not measured; lists hold at most 12 options there, and Rust's sort can't panic on one under 21 (insertion sort), so it orders by listing, not crashes.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md register "Shop ranking" ("two planets by the easier hand first"), gap 32's "Seen along the way"; advise.rs `rank_options` (`by_flex`, the comparator), `ShopOption::flex` (set for planets only). Fixture pack_planet_skip_tie.
```

Prompt:
```
1. Read the register row and `rank_options`. Find why the easier hand goes first (git log -S by_flex) and whether a +1% By Ante 8 lead should beat it.
2. Make the order total: sort on per-option keys, then reorder only the planets among their own places within each tie (so it no longer depends on the listing); and count, on the owner's Planet pack states, how often the first planet is the one they took with flex before value and with value before flex; keep the order that matches more often, and show the owner the count when the two are within 2 states of each other.
3. Prove it per CLAUDE.md step 4 (a test with two planets of different flex and a joker in one tie, listed both ways), reviewer, record, commit and push.

Done = a test with two planets of different flex and a joker in one tie gives the same order listed both ways, and gap 32's "Seen along the way" records the count from step 2 and the order kept, and pack_planet_skip_tie's `pending_expect` (Mercury first) is restored if value leads, removed if flex stays.
```

## A shop's second ranking: the reroll and the Buffoon packs once the pool's By Ante 8 values are in

_Found 2026-11-12 by "The shop's answer on screen while you're still in the shop": the first ranking (`advise::FirstSink`) holds only the options that read nothing worked out after the offers' By Ante 8 values. On 140 of the owner's saved shop and pack states its top was the finished top in 60 of the 113 made; of the finished tops it lacked, the reroll was 13 and a Buffoon pack (Buffoon, Jumbo, Mega) 14, both reading every pool joker's By Ante 8 value (`long_draw`), and an Arcana pack 13, reading every tarot's (`tarot_values`). Changes the live page's shop display, not the advice: level 1 (the snapshot, the first ranking's test on the saved history)._

Worth: the finished top was the reroll or a Buffoon pack in 27 of the 113 first rankings made on 140 sampled saved shop and pack states (an Arcana pack in 13 more); of the 53 first rankings whose top wasn't the finished top, the shown top's finished value was below half the finished top's in 4 (at worst leaving shown on top where a Mega Buffoon Pack was worth 7 times as much) and 10-50% below in 17; how much sooner than the full ranking a second ranking would come there (after the pool's long values, before `tarot_values` and the money past the cap) is not measured: the pool's By Ante 8 step was about a quarter of a shop pass in the profile of 2026-11-12.

Background:
```
balatro-advisor (Rust, this folder). docs/design.md: the paragraph on the first ranking after the layers paragraph, and [design-history.md H43](design-history.md#h43). advise.rs `analyze_as_given`: the `valued` closure, `FIRST_KINDS`, `first_later`, the laps "first ranking" and "by ante 8"; `long_draw` (reroll, Buffoon packs); `tests/first_ranking.rs` measures it on the saved history.
```

Prompt:
```
1. Read the first ranking's paragraph in docs/design.md, `analyze_as_given` from the "offers by ante 8" lap to "ranking", `shop_options`, `long_draw`, `Spending`.
2. Measure first: on the 140 states `tests/first_ranking.rs` names (`BAV_FIRST_LIST`), the ms from the first ranking to the end of "by ante 8" and to the full ranking; and how often the reroll or a Buffoon pack is the finished top. If a second ranking would come within about a second of the full one at the median, say so and stop.
3. Otherwise: a second hand-over (the same sink, called again) after the pool's By Ante 8 values, adding the options that read only those (the reroll, the Buffoon packs), each with the finished numbers; the first ranking's test (`tests/common/first.rs` `differences`) on both.
4. Prove it per CLAUDE.md step 4 (the snapshot with and without `BAV_SNAPSHOT_FIRST`, the timing, `first_ranking.rs` on the 140 states, the page's server on a saved shop), reviewer, record, commit and push.

Done = on the owner's saved shops, how often a ranking whose top is the finished top is on screen before the next save, against the first ranking alone (say how many), and the full pass says what it said.
```

## The first ranking's later values unavailable, not empty

_Amended 2026-11-19 by "Money spent in trouble: the shop ranking weighs what it gives up" (b1aa89d): the "trouble" rule named below is gone, so no rule reads the first ranking's own best chance any more; the tie bands still follow its own options._

_Found 2026-11-12 by "The shop's answer on screen while you're still in the shop" and its review: in the first pass the values worked out later (every tarot's, the planets not on offer, the pool's By Ante 8, a pack's playing cards) are empty vectors or `None`, and which options may be in it is a list of kinds kept by hand (`FIRST_KINDS`, five `if first` cuts in `shop_options` and `valued`, `first_later`). An option of those kinds that starts reading such a value (Tarot Merchant or Telescope valued from the tarots or planets, an option drawing from the pool's By Ante 8) would read the empty one and show a wrong number under "these options' numbers are final"; the replay test, `tests/first_ranking.rs` and the shop test in `advise.rs` catch it only where a fixture or a saved state holds that option. The first ranking's options are also valued twice (a median 1.7% of a shop pass where one is made, at most 4.7 s of 119 s). Its order follows `rank_options` on the options it holds: the tie bands are measured from its own top and "trouble" is decided from its own best chance, so where a pending option would set either, the first ranking orders by another rule than the finished one (one of 113 saved states put the finished top second). A restructuring of the shop's valuation, the advice unchanged: level 1._

Worth: none of the 140 sampled saved shop and pack states and 40 fixtures holds a first-ranking option that reads a later value today (no difference found; the second review traced every kind), so it moves no pick now; a wrong number, if one came, would show as final for the seconds until the full ranking (a median 3.3 s to 12.3 s on a visit's first shop screen). It guards the next change to a voucher's or a first-ranking option's value, and saves the double valuation (a median 1.7% of a shop pass on the live page where one is made).

Background:
```
balatro-advisor (Rust, this folder). docs/design.md: the paragraph on the first ranking. advise.rs `analyze_as_given` (`valued`, `FIRST_KINDS`, `first_later`, `Valued`), `shop_options(.., first)`.
```

Prompt:
```
1. Read the first ranking's paragraph in docs/design.md and the code it names.
2. Make the later values unavailable to the first pass instead of empty (e.g. an accessor that records the read, or `Option`s), so an option that reads one is left to the full ranking and named as pending by that read, not by its kind; value the first ranking's options once and keep them for the full ranking (equal by construction).
3. Prove it per CLAUDE.md step 4 (the snapshot with and without `BAV_SNAPSHOT_FIRST`, the timing, `tests/first_ranking.rs` on its 140 states: the same options made and pending), reviewer, record, commit and push.

Done = which options a first ranking holds follows from what each reads, `FIRST_KINDS` and `first_later` are gone, and the full pass says what it said.
```

## A shop's later screens: what reads only the board carried across a reroll

_Found 2026-11-12 by "The shop's answer on screen while you're still in the shop" and its review: each click in a shop starts the analysis from the beginning, so on a visit's later screens (after a buy, a sale or a reroll) the owner waits as long as on the first. On 140 of the owner's saved shop and pack states (this laptop), on 70 later screens a first ranking was made before the next save on 19 and one with the finished top on 11 (9 with leaving held back), the whole pass on 9, against 39, 22 and 24 on first screens: the later screens come faster. After a reroll the board, money aside, is the one just analysed: the pool's By Ante 8 values, every tarot's and the growth models read the board, not the offers. Changes the live page's speed, not the advice: level 1 (the snapshot, `tests/first_ranking.rs`, the timing)._

Worth: not measured: how many of a visit's later screens follow a reroll rather than a buy or a sale, and what share of a shop pass the steps reading only the board take there (the pool's By Ante 8 step was about a quarter of a shop pass in the profile of 2026-11-12); step 1 measures both and stops if a reroll is under a fifth of later screens or the steps under a fifth of a pass.

Background:
```
balatro-advisor (Rust, this folder). docs/design.md: the first ranking's paragraph after the layers paragraph, and [design-history.md H43](design-history.md#h43). advise.rs `analyze_as_given` and its laps; crates/cli/src/ui.rs (each new state starts a new analysis); `tests/first_ranking.rs` (`BAV_FIRST_LIST`).
```

Prompt:
```
1. Read the first ranking's paragraph in docs/design.md, `analyze_as_given` with its laps, and how ui.rs starts an analysis on a new state.
2. Measure first: in the owner's saved history (`~/.local/share/balatro-advisor/history/`), of a visit's later shop screens how many follow a reroll (same jokers, consumables and deck, money down by the reroll's cost) against a buy or a sale; on a sample of those after a reroll, the ms of the steps that read only the board. Stop and say so when either is small (Worth line).
3. Otherwise: keep the board-only values of the last analysis, keyed by everything they read (the board, the deck, the run's vouchers and stake, the ante and round), and reuse them when the next state's key matches; the full pass on a reused key says exactly what it says on a fresh one (a test comparing both on saved rerolls).
4. Prove it per CLAUDE.md step 4 (the snapshot, the timing, `tests/first_ranking.rs` on later screens after a reroll), reviewer, record, commit and push.

Done = on the owner's saved later shop screens after a reroll, how often the whole pass is on screen before the next save, against now (say how many), and the full pass says what it said.

## Face-down cards: a face-up play beside a held face-down card, scored over the draws (gap 25 (g))

_Found 2026-11-04 by "Face-down cards: the last reads of the real card (gap 25 (d), (f))" and its second review: in Best play's look-ahead a face-up play that keeps a face-down card held shows the stand-in's score and `sure` alone (`play.rs` `to_opt`'s play branch), though the card held moves them (Baron, Raised Fist, Shoot the Moon, Steel cards), and `sure` orders the moves tied with the leader (`wins_now`), so one draw's can reorder them. Under a consumable used first on a face-down card, the play's name, dig and order are of the hand before the change (`move_hand` adds Cryptid's copies only), while `hidden_hands` applies the change. Best play's fallback already scores such a play over the draws (`OverDraws`). The live page shows a range whenever `score_range` is set (since 2026-11-04). Changes Best play's listing and its tie order (`play.rs`); quick checks plus the history check on the saved states with a face-down card in hand (`BAV_HISTORY` on a folder of them, as that card's check did: 70 states; `BAV_SEED` for a placebo)._

_Amended 2026-11-07 by "Face-down cards: the order a play scores in, Cryptid's copies seen, ties without the stand-ins (gap 25)" (gap 25 (h)): a play now counts as blind by `play.rs` `drawn`, no longer by `move_hand`'s flags. `drawn` covers a face-down card, one a consumable used first changed, Cryptid's copy of one, and the card Death turns into one. Cryptid's copies are now dealt face up. So step 2's "whenever the start holds a face-down card" means "whenever it holds a card `drawn` marks". A copy kept in hand is face up, but the analysis holds a stand-in there, and three places still read it: Best play's arrange row (`arranged`'s held part and its `as_they_sit` check), a move's given order (`sim::all_plays` → `sim::arrange` puts a Glass or Polychrome stand-in last), and a face-up play's score and `sure`. A blind play's score also assumes the engine's face-up arrangement round the face-down card, which the listing doesn't show. Show that arrangement, with the face-down card at its place in your hand. That order depends only on the face-up cards and which cards score; where the draws score different cards, show the order most take, or score every draw in the order shown, so the score is the shown order's._

_Amended 2026-12-20 by the outside review (gemini-4-neon) of the Astra retrospective's fixes: Best play's joker order now reads the masked pass's `sure` (`arranged`'s sure gate, 996fc88), where Raised Fist reads the lowest face-up card held, not a lower face-down one (`score.rs` `RaisedFist`, `shows`): with a 2 held face down and a King face up, the pass says your row surely reaches chips it doesn't, and the order that would reach them isn't named (read in the code, not run; needs Raised Fist, a held face-down card, a roll joker's order and chips needed in a narrow band). Done here when the face-up play's `sure` comes from the draws._

_Amended 2026-11-09 by "Big face-down hands: where the rest of an analysis' time goes": on the built 14-card all-face-down hand the listing's draws per blind play (`to_opt`'s `OverDraws::of` on `hidden_hands`, 64 draws for each of 256 plays) took 0.04 s of the quick pass's thread time (an instrumented profile of that pass on the Windows laptop, a scratch build not committed), so drawing them once per start is for one set of draws across the listing, not for time._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 25 (g). `OverDraws::of` scores a play over `sim::hidden_hands`; `to_opt` runs for every candidate and each use-first start, so the draws should be made once per start, not per move.
```

Prompt:
```
1. Read docs/design.md gap 25 (g), `play.rs` `to_opt`, `OverDraws`, `move_hand`, `wins_now` and `sim::hidden_hands`, `deal_hidden`.
2. Whenever the start holds a card `drawn` marks, take a play's name, dig, score and `sure` from the draws (made once per start); a copy kept in hand read over the draws too in the arrange row, a move's given order and a face-up play's score (the amendment above); show a blind play's arrangement with the face-down card at its place.
3. Prove it per CLAUDE.md step 4 (a test with Baron and a face-down card that may be a King, in a blind in progress; one with Strength on a face-down and a face-up card; the snapshot; the history check on the face-down states with a seed placebo; the analysis' time on a big face-down hand), reviewer, record (gap 25 (g)), commit and push.

Done = no score, `sure`, name, order or arrange row Best play lists reads one draw of a face-down card held or of a copy of one. Claim it by the queue header's rule; finishing, delete your claim file.
```

## Face-down cards: what you know of one places it, the tarot race ties by place, Cryptid's copies show it (gap 25 (h)'s rest)

_Found 2026-11-07 by "Face-down cards: the order a play scores in, Cryptid's copies seen, ties without the stand-ins (gap 25)" and its review. Three reads of a face-down card are still wrong, each in the safe direction or by a tie. (1) The engine arranges a play as if a face-down card did nothing (`engine/score.rs` `Ops::best_order`, `Pass::mask_down`; heuristic, on the retire list). Under The Mark it is a face card, so a player would put it where Photograph or Hanging Chad pays most. (2) The tarot target race keeps one of two equal sets of face-down targets by the first draw's keys (`advise.rs`, the face-down target race: `TARGET_DRAWS`), not by place. (3) After Cryptid the face-up copies show what the face-down card is, but the analysis still draws it as unknown (`advise.rs` `face_down_drawn`, `sim::Hidden`). Changes the engine's arrangement over the draws (or by what the boss tells), the race's tie-break, and what Cryptid makes known. Level 1: tests where only the face-down card's real self differs; the snapshot; the history check on the saved face-down states (`BAV_HISTORY` on a folder of them: 70 states)._

_Amended 2026-12-17 by gap 37's fix-forward (3e17326): a copy joker's order for a hand now takes the same "doing nothing" (`engine::score` `score_seen`, `seen_hand`), so (1) reaches Blueprint and Brainstorm too, the other way from before (it had read the real card). On `mark_facedown_spade_kept` (Photograph, Hanging Chad, Droll Joker) Blueprint fell from the rescue list's top, its chance in this blind 100% → 92%, Ancient Joker first; no Best play or top shop pick moved on the owner's copy boards (95 in a blind, 61 copy shops). The fix here chooses the copy's order over the same draws as the cards'. A cheaper first step the outside review of 2026-12-17 named: the masked pass reads what the boss makes known, under The Mark a face-down card is a face card (`engine::score` `Pass::face`, beside Pareidolia's), for the cards' order and the copy's alike. And the cards' order alone still reads the real hand a played face-down card makes (`score_arranged_core_order`: its base pass, its gate on two face-up scoring cards and each proposal it tries in `kept_order`, `seen` off), as the copy's measure did until that review: the same fix (`seen_hand` on all three, as `seen_core_order` does) applies there; how far it moves Best play on face-down hands is not measured (its history check, `BAV_HOLDS=face_down,...`)._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 25 (h)'s "Not yet". The engine's arrangement takes a face-down card as doing nothing (retire list); `score_arranged` chooses wholly on masked passes.
```

Prompt:
```
1. Read docs/design.md gap 25 (h), `engine::score` `score_arranged` and `Pass::mask_down`, the face-down target race in `advise.rs` (`TARGET_DRAWS`), `advise.rs` `face_down_drawn` and `sim::Hidden`.
2. Place a face-down card by what you know of it (the boss's rule, or one order chosen over the draws); break the race's tie by place; count a face-down card as known once Cryptid's copies show it.
3. Prove it per CLAUDE.md step 4, reviewer, record (gap 25), commit and push.

Done = what you know of a face-down card is used, and nothing you don't know decides. Claim it by the queue header's rule; finishing, delete your claim file.
```

## Face-down cards a dig draws: the dig odds by what the sorts show of them (gap 25)

_Found 2026-11-08 by "Face-down cards a boss turns down: the policy's estimates and a short hand's top-up (gap 25)": the simulated player's dig odds (`sim::chase`, `aim_odds`, `flush_odds`, `draw_odds`) count every card a dig draws as seen, face down or not. Counting only the cards the round deals face up (each dig's chance by blind.lua `Blind:stay_flipped` right after a discard and right after a play, The Mark's face cards never, The Wheel an expectation over its rolls) was tried and lost on 8,000 paired rounds of the player bench's boss boards: The Mark 8.4 to 8.7 points of round wins, The Fish 5.2 (4 hands, 3 discards) and 20.4 (4 and 1), The Wheel within 0.2 (docs/design.md gap 25; the try's patch isn't kept). The likely reason, not measured (step 2 tests it): a face-down card shows where it falls in both sorts among the face-up cards, and the player decides over what it could be (`sim::Hidden`, `decide_unseen`), so much of it is seen; how much depends on the face-up cards bounding it (The Mark says it's a face card), and the reason is weakest where the loss was largest (The Fish with one discard: a junk hand's 5 face-down cards beside 3 face-up ones). Unmeasured: how much of the boss boards' gap to the oracle (+6.4 points on average, 98d7f26, 2026-11-07) the dig odds are. `playing_on` doesn't see The Fish's face-down draw after a play either (it stands the cards held in for the ones drawn; unmeasured): the same question for its later hands. Also here, from the dropped card "Face-down cards: the choice valued by the round's goals" (2026-11-09): in the face-down choice's estimates (`policy_estimates`), a dig another draw made is credited the draws of each plan's full dig however few cards it throws (`chase` draws as many each dig), and a fallback discard's draw isn't valued (gap 25 (a)); where it's cheap, count a dig's own draws on its first dig. Changes the advice (the simulated player, `sim.rs`): level 1 with the player bench's boss boards (paired, `BAV_WINS_OUT`/`BAV_WINS_BEFORE`) and their gap to the oracle._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 25 (the 2026-11-08 sentences on the policy's estimates). `sim::Hidden` holds the bounds the sorts give a face-down card (`model::sort_bounds`); `chase` asks `aim_odds` dig by dig.
```

Prompt:
```
1. Read docs/design.md gap 25, `sim::Hidden` (its bounds), `chase`, `aim_odds`, `flush_odds`, `draw_odds`.
2. First measure what the dig odds cost: on the boss boards, the oracle's choices where the policy chased or didn't against a dig's face-down cards (or the policy with the odds made exact by its own draws of them, as a ceiling), and the same for `playing_on`'s later hands under The Fish. Only if that shows a share worth taking: count a dug fit by the chance the sorts pin it (a cheap estimate from the face-up cards it would sit among), at about today's cost.
3. Prove it per CLAUDE.md step 4 (the boss boards, paired, and their gap to the oracle), reviewer, record (gap 25), commit and push.

Done = the dig odds' share of the face-down gap is measured, and taken where it pays, or the tries are recorded. Claim it by the queue header's rule; finishing, delete your claim file.
```

## A consumable that destroys cards in hand during a blind: its odds on the hand it leaves (gap 25)

_Amended 2026-12-22 by "Best play counts what a held tarot's use leaves for the run: the simulated round values the deck it ends with (gap 4, gap 2's general fix)": The Hanged Man is a Best play move now (`sim::Use::remove`, the hand short of its cards until the next draw, not beside a face-down card), so step 2's second half is done for it. Left: the odds in the Tarots list (`simulate_sized`), still a fresh round's, and the four on random cards, which are no move. Its use should also grow Glass Joker and Caino in the round (card.lua `Card:calculate_joker`), which it doesn't._

_Found 2026-11-08 by the review of "Face-down cards a boss turns down: the policy's estimates and a short hand's top-up (gap 25)": the consumables that destroy cards in your hand (card.lua `Card:use_consumeable`: The Hanged Man on its targets; Immolate, Familiar, Grim and Incantation on random ones, the last three adding cards) have their odds this blind as a fresh round with the deck they leave (`advise.rs` `tarot_values`: `simulate_sized` filters `CardEffect::Destroy` out to the fresh round, the random ones call `simulate(decks[0], None, ..)`; docs/design.md gap 25, "Every card effect on your hand but those that destroy cards in it"), while the save after you use one is played as the hand it leaves, short until its next draw (`sim::RoundStart::short`, since 2026-11-08). So their rows value a full fresh deal where Best play then plays the hand left (The Hanged Man on 2 of 8: 6 cards; Immolate: 3; Familiar's 1 out and 3 in: over the hand size, nothing short). The general fix: the cards taken out at their places in the round's hand (and those added put in), then `RoundStart::dealt`, the path every other card effect on your hand takes; perhaps a destroying `sim::Use` too, so using one first becomes a Best play move (none of them is one now). Changes the valuation and maybe the moves tried (`advise.rs` `tarot_values`, `simulate_sized`, `sim::Use`): quick checks plus the history check on saved states holding one of them in a blind._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 25 (The Hanged Man's this-blind odds) and gap 2. `simulate_sized` in `advise.rs` puts every other effect on the live start's hand (`sim::effect_on`); `effect_on` refuses `Destroy`.
```

Prompt:
```
1. Read `advise.rs` `tarot_values` and `simulate_sized`, `sim::effect_on`, `sim::Use::apply`, `RoundStart::dealt`, and how Best play's uses are built (the `use_effect` block).
2. Value every consumable that destroys cards in your hand this blind on the round's hand it leaves (the cards taken out at their places, those it adds put in, the hand then short until its next draw where it is), one path for all five, and decide whether a destroying use belongs among Best play's moves.
3. Prove it per CLAUDE.md step 4 (tests: The Hanged Man on two cards of an 8-card hand in a blind, its odds those of the 6-card hand; Immolate's 5 leaving 3; Familiar's hand over the size, nothing short; the snapshot; the history check on the states holding one), reviewer, record (gap 25), commit and push.

Done = a consumable that destroys cards in hand during a blind is valued on the hand it leaves, as the game plays it. Claim it by the queue header's rule; finishing, delete your claim file.
```

## The installed `balatro-advisor` says when it's older than the checkout

_Found 2026-11-10 by a review of the check guard (`tools/checks.py`, commits 7819308, c3623c5). The test programs refuse to run on older code, but the installed binary (`whatif`, `analyze`, `overrides`, the live page, the bot's advice: `tools/botrun.py` calls `balatro-advisor` from the PATH) is whatever was last installed on the machine. On the main PC on 2026-11-10 it was the build of 2026-11-07 while main held the laptop's commits of 2026-11-10: a pull installs nothing. A `whatif` or a bot run on it measures older advice and nothing says so. Changes the CLI and the bot's log (tools), not the advice: `cargo test` and one run of each command._

Worth: every measurement made through the installed binary after a pull or an edit; how often that happened is not measured (a bot run logs the checkout's commit, not the binary's).

Background:
```
balatro-advisor (Rust, this folder). `crates/core/build.rs` stamps a hash of the library's inputs into every program built from the crate (`BAV_SOURCE`, `tests/common/source_hash.rs`); `stamp.rs` recomputes it from the tree when a check starts.
```

Prompt:
```
1. Read `crates/core/build.rs`, `tests/common/source_hash.rs`, `stamp.rs`, `tools/checks.py`, how `tools/botrun.py` calls the advisor and what it logs as the code a run was on.
2. The binary carries the hash it was built from and its checkout's path; when that checkout still exists and its inputs hash otherwise, one line on stderr says so and how to fix it (`cargo install --path crates/cli`); `balatro-advisor --version` prints the hash. `tools/botrun.py` logs the binary's hash with each run and `tools/status.py` marks a series run on a binary older than its checkout. Say what the check costs at a command's start (hashing about 1 MB of source), and keep it off the live page's analysis path.
3. `cargo test`, clippy, try it (change a source line, run `balatro-advisor state`), commit and push, `cargo install`.

Done = a stale installed binary can't be used without a line saying so, and a bot series names the build it ran on. Claim it by the queue header's rule; finishing, delete your claim file.
```

## `whatif` builds the round in progress as the analysis does (one constructor)

Worth: not measured: `whatif`'s "now" against the page's "This blind" on one save, and hands of 17 or more cards.

_Found 2026-11-07 by the review of "Face-down cards: the order a play scores in, Cryptid's copies seen, ties without the stand-ins (gap 25)": `whatif`'s round in progress (`crates/core/src/whatif.rs`, the current-blind path and the "now" odds) takes the hand as it sits (`order = 0..hand.len()`) and the draw pile unsorted (`run.draw_pile`). The analysis takes the hand in `model::fixed_order` and the pile sorted by `Card::order_key` (`advise.rs`, the comments on why: the same save gives the same advice however it's listed). So for one save, whatif's "now" can differ from the analysis' "This blind" by noise alone, and in a hand of 17 or more the simulated player's first-16-cards cut (`sim::SUBSETS_MAX`) sees other cards. Best play's fallback passes the unsorted pile too (`play.rs`, its `face_down_drawn` call): with a face-down card held `sim::deal` sorts its pool, but with none the round deals from the pile as the save lists it (check whether the fallback simulates on it). The same state builder should serve all three. The stale docs go with it: `sim.rs`'s `SUBSETS_MAX` doc says `order_key` order, and the analysis' big-hand note says "its 16 highest cards" (both true only while every card is face up: `model::fixed_order` places a face-down card by the sorts). Changes `whatif` and the analysis' state setup (no advice change for the analysis itself). Level 1: `whatif` on a face-down fixture and a fixture with 17+ cards, before and after; the snapshot unchanged._

_Amended 2026-11-08 by "Face-down cards a boss turns down: the policy's estimates and a short hand's top-up (gap 25)": a round in progress from a save is now marked as dealt (`sim::RoundStart::dealt`: a hand short since its last draw waits for the next play or discard), in all three builders (`advise.rs`'s "This blind", `whatif.rs`'s current blind, `tests/player.rs`'s live rounds); `RoundStart::default()` means a draw is owed, so a builder that forgets `.dealt()` fills the hand again with no test to catch it. The one constructor must do `.dealt()` and be the only builder of a round in progress from a save._

Background:
```
balatro-advisor (Rust, this folder). `advise.rs` builds the in-progress RoundStart (`hand_order` via `model::fixed_order`, the pile sorted, `face_down_drawn`); `whatif.rs` builds its own.
```

Prompt:
```
1. Read `advise.rs` where the round in progress is built (`hand_order`, the sorted pile, `face_down_drawn`), `whatif.rs`'s current-blind path and "now" odds, and `play.rs`'s fallback call of `face_down_drawn`.
2. One constructor for the round in progress, used by all three; fix the two stale docs.
3. Prove it per CLAUDE.md step 4 (the snapshot unchanged; `whatif` the same however the save lists the pile), reviewer, commit and push.

Done = whatif and the analysis build the same round from one save. Claim it by the queue header's rule; finishing, delete your claim file.
```

## A tarot whose target wins this blind is used: the target race weighs the blind it's used in (gap 2)

_Amended 2026-12-22: gap 4's fix is in (Best play counts the deck a use leaves), so Best play can take several target sets as separate uses and tell them apart by both the blind and the deck; each set is one more way to start, screened first (`play.rs` `USE_SCREEN_MAX`)._

Worth: in the owner's 52 saved runs, about 2 points of one blind's chance: the one blind Best play loses among those analysed (EH6FFRAK, Ante 7's Big Blind at 2.8%) reaches 4.8% with Justice's best Glass (`whatif`, 400 rounds), its boss next at 0.2%. Of 23 of the 91 blinds holding a consumable it reaches (each one's last state holding it: the 13 left with 2 hands or fewer, 2 of the 3 a run's history ends in, 8 more), the quick pass wins 17 at 100% without it, uses it in 4 (two at 88%) and plays one at 99.7% without it; the third run's end (LVZ4W3KB, Ante 4) isn't this case, its race target already the blind's best (docs/design.md gap 2). The bot holds none in a blind (it uses a pack's at once, buys no shop one: gap 31), none of its 161 saved blind selects holds one.

_Parked 2026-11-21 by the Windows laptop (CLAUDE.md step 2: small, on a gap the owner rated medium). The case reproduces at 8208304 as a test: both passes say "no target in your hand makes your run worth more now" and Best play plays A♦ at 0% (the first sighting's 1% no longer shows: the tarot's chance is now not using it). A fix compiles, unproven: in a blind, on the hand on screen, the target race weighs each round's projection by whether the blind in progress is won on that round with the set used (the round `simulate_sized` plays, factored out as `round_after`; a round lost outright; not for a destroying effect), with the case as a scratch test: `tests/fixtures/private/patches/gap2-target-race-weighs-the-blind-2026-11-21.patch` (the fixtures repo). Its cost in a blind's time: not measured (a live round per set and race round), and the patch is only on the Windows laptop. "What's left of gap 31" waited on this card for Best play to name a held tarot whose use pays later; this card doesn't give that (Best play still races a use by this round's value), so it now waits on the gap 4 card below it, which does. Separately, a held consumable's own chance in a blind (`TarotValue::p_win`) is far from Best play's in 4 of those 23 states (Death 0% at PKWV7K Ante 6, where Best play wins without it at 100%; Justice 13% at ZMQ7NJ Ante 6, where Best play wins using it), not read why._

_Found 2026-11-05 by "A card a consumable changes takes the boss's debuff again": a held The Star in a blind with one hand left, K♣ A♦ Q♦ 9♦ 7♦ 5♥ 4♠ 3♠, Joker, 640 to score (Small Blind, no boss): The Star on K♣ makes a Flush of 656, a sure win; nothing else wins. The quick pass (the live page's first) says "no target in your hand makes your run worth more now", and Best play offers no "use The Star first" move (its pick plays A♦, a 0% chance); the full pass picks K♣ 5♥ 3♠ (which makes the 656 Flush) but gives the tarot a 1% chance this blind (unexplained: not yet read whether `TarotValue::p_win` is this blind's live round there), and its Best play doesn't use The Star either. The target race picks by the Ante 8 projection, and no target is kept when it's as good as the best (register row "A consumable's targets", D8), so a set whose value is the blind it wins loses to not using it. docs/design.md gap 2 names it ("Targets that win this blind but leave a weaker deck aren't tried") and puts its general fix (the race's best sets to Best play as separate uses) after gap 4's, a simulated round that values the deck it leaves; weighing this blind's odds in the race needs neither, since the race already projects the deck each set leaves and `tarot_values` already simulates a set's odds this blind. Changes the moves tried and the valuation (`advise.rs` target race, `tarot_values`, Best play's uses); quick checks plus the history check._

_Seen again 2026-11-15 by "Tarots and spectrals with targets: the advisor names the cards (gap 31), the bot uses them", on the bot's game: seed BAVSMOKE1 (Anaglyph Deck, Gold Stake), the Ante 1 Small Blind with The Star and Death added and one hand left (BalatroBot's `add` and `set`), A♦ Q♥ 10♥ 10♣ 8♥ 7♦ 6♦ 4♠, no jokers, 300 to score. The Star's own value names Q♥ 10♥ 10♣ (A♦ Q♦ 10♦ 10♦ 7♦ is then a Flush of 332, a sure win); the quick pass's Best play discards A♦ 7♦ 6♦ 4♠ without it (69.5%). The bot follows Best play there._

Background:
```
balatro-advisor (Rust, this folder), docs/design.md gap 2 and the register row "A consumable's targets". The scratch case above built as `advise.rs`'s `a_card_the_star_turns_from_a_club_is_freed_under_the_club` builds its state (shop_run, `r.hands_left`, `r.current_blind`), with `j_joker` and target 640.
```

Prompt:
```
1. Read docs/design.md gap 2, the target race (`advise.rs` `target_race_priced`, `tarot_values`: where a held tarot's `use_effect` comes from) and what `TarotValue::p_win` is in a blind; rebuild the case above as a test.
2. Find why the full pass's pick has a 1% chance this blind, then let a target set's value in a blind count the blind it's used in (its chance to get through times the long-run value it leaves, docs/design.md top), so a set that wins the blind isn't tied with not using it; the race's best sets to Best play as uses where that's what gap 2's general fix needs.
3. Prove it per CLAUDE.md step 4 (the case above: Best play uses The Star on K♣ and wins; the snapshot; the history check), reviewer, record (gap 2), commit and push.

Done = in a blind, a held tarot whose target wins it is offered as a move and valued by the blind it wins. Claim it by the queue header's rule; finishing, delete your claim file.
```

## A price's interest read along the money's path (`LongRun::once`)

Worth: not measured. Every option's price and every sale goes through it, so it can move picks in any shop; it reads wrong only where the money's path crosses an interest step or the cap within the ante differently from three flat rounds (a round's money takes you to the cap sooner, rent pulls you under a step): a board near $25 meets that every shop, a poor one rarely.

_Amended 2026-12-21 by gap 12's Paint Brush measurement (docs/design-history.md H84): states to start from. The owner bought it in all 10 run-antes they could afford it; its price takes back most of what its card adds by Ante 8, on W3VJ9L1D/1792253777735-a3-r6-Shop.jkr ($22) ×0.68 for $10, 2.25 fewer Full House levels on the projected board (by the hand's chips, its `level` field is rounded: 2.75 bought ahead without the price, 0.5 with it), on 1RVL49LQ/1791731156584-a2-r5-Shop.jkr ($14) 1.65 fewer Flush levels (3.25 → 1.6). Whether that is right isn't known; no pick was judged for it._

_Amended 2026-12-23 by "Fix-forward after 682b2bc" (docs/design-history.md H90, its table): this is now the card's main part. On the walk as it is, a $10 price costs ×0.68 of W3VJ9L1D's score by Ante 8 with $22 held, ×0.65 with $10, ×0.82 with $35, ×0.98 with $60 (past its $50 line); on BLZMQ7NJ, with rent and Flush at level 1, nothing at $15. On W3VJ9L1D paying $10 of $22 leaves 10,738, holding $12 reads 15,814. The interest a price loses is mostly the game's arithmetic; the levels it is taken from (`top_level`) leave out the money the same walk saves past the line, and past the line money held counts every ante where a price counts once. Counting that saved money in the base as it stands (the probe's `SCRATCH_WALK=own`) moves the first pick on 2 of 16 of the owner's shop visits drawn at random and lowers a Celestial or Standard Pack under leaving on 4, not judged: the reading reaches picks, and that way of mending it may cheapen planets again, as the first try did. Done for this part = the levels with nothing bought and the levels a price takes come from one walk (or the numbers recorded showing why not), and on W3VJ9L1D/1792253777735-a3-r6, 1RVL49LQ/1791731156584-a2-r5 and both BLZMQ7NJ a3-r7 saves, at $4 to $60 held (the fixtures repo's `patches/h90-price-walk-2026-12-23.patch` prints it): the score by Ante 8 never falls as the money held rises, a $10 price leaves the score holding $10 less reads, with no jump at the line or at level 1 that the walk itself doesn't make, a planet on the main hand is still worth what it was before the change on the snapshot's boards (the earlier try halved it), and the shop check judges the moved picks. The comparison with the old `LongRun::once` alone doesn't finish the card._

_Amended 2026-11-19 by "The long run's finds paid for with money" (9bf6ea6): `LongRun::once` is gone. One-off money below the interest line is now on the money's walk (`split_once`, `walk`), its interest read along the money's path; above the line it's spent once (`spent_above`). Left of this card: its step 2 on the owner's saved shops (`overrides --only shop` on both builds: how often a price's interest differs by over $1 and what that moves); if that shows nothing worse, that part is finished._

_Found 2026-11-15 by the review of "One round's money for the shops ahead". Changes valuation (`value.rs` `LongRun::once`, every option's money); slow checks._

Background:
```
balatro-advisor (Rust, this folder). A price or a sale below the interest line is on the money's walk (`value.rs` `split_once`, `walk`): each ante's cash-out reads the money with it, so it costs or earns interest until the walk is back at the line. What the walk leaves more or less than your board's (`left_base`, `Walk::spare`) then buys or costs main-hand levels (`fill_split_with`), on top of levels read off the money held now (`top_level`, `levels_per_ante`). docs/design-history.md H90 has the numbers. The old `LongRun::once` (three flat rounds of interest) is gone since 9bf6ea6.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, `tools/status.py`, docs/design-history.md H90, docs/design.md gap 17 ("Left"), gap 40, the register rows "A one-off amount's interest", "What the money's walk leaves" (why counting the leftover in every board's levels was dropped) and "Planet levels from money held".
2. Diagnose first (docs/workflow.md): the fixtures repo's `patches/h90-price-walk-2026-12-23.patch` prints a saved shop at other amounts held and prices, scores included. On the owner's saved shops, how often a price's cost by Ante 8 and what holding that much less would cost differ by more than the shop ranking's 3% margin, and what that moves in the rank.
3. Fix generally: the levels with nothing bought and the levels a price takes from one walk, without making a planet worth less than it is now.
4. Prove it per docs/workflow.md step 4 (every option's money goes through it), the reviewer, update docs/design.md (the register rows, gap 17, gap 40 if `shop_gluttonous_spent_below_interest` moves), commit with the `valuation:` prefix and push to main.

Done = the criterion in the amendment of 2026-12-23 above, proven or recorded with the numbers showing why not.
```

## What's left of gap 36 (a): money past the cap for the pool, the race, the floor and one-off money

Where: any (the owner's saved shops)

_Amended 2026-12-05 by the owner's BAVANG15 run: two shops past the cap where leaving led a tie and the owner spent. a3-r6 at $76: leaving 0.979, a reroll 1.002 and Castle 0.996 in its tie, leaving first by D8; the owner rerolled into Half Joker and Earth ("okay why does it tell to do next round at 76$? this seems like a huge plunder"). a6-r11 at $72: leaving 0.246, a reroll 0.246, Hone 0.236; the owner bought Hone and rerolled, and found nothing ("right, these rerolls were a waste"). The owner's reads on one run, not judged._

_Amended 2026-12-05 by "Green Deck and the cash-out interest as the game pays them" (67ef701, cloud session), Green Deck's readers left as they were (no saved state is a Green Deck run: worth none on the saved games): (m) its no interest is read (`RunState::interest`) but the interest line is still the cap (`LongRun::line`), so the walk, the planets' and events' spare money and `Spending` hold back money that earns nothing there (gap 36: a known gap; the line would be $0 where nothing pays interest); (n) the page on such a run: the blind's "+ interest", Seed Money's and Money Tree's "interest cap" note, the interest tooltip, Best play's money (`ui.html` `money`, `PlayOption::round_money`) without the discards left; (o) the simulated player's discards the win doesn't need (the burn, a paying discard) don't net the $1 a discard left pays there: the same gap as Delayed Gratification's, measured 2026-11-29 and not built (gap 36's paragraph on round money, "a paying discard is cashed without netting what it costs it")._

_Found 2026-11-21 by "Money past the cap in the long run (gap 36 (a))" (1b5b455). In a shop or an open pack where some option can reach past the planet-level cap (the interest line + $30), the long run is now built a second time and counts what a board's money past the cap every ante buys in rerolls and packs (`LongRun::past_cap`, `Spending::factor_with`), for the jokers on offer, your jokers' sales, round-changing vouchers and the keep-or-let-go. Still read on the first long run, so a money joker's income past the cap counts nothing there and a rental's rent costs nothing: (a) the pool and what draws from it (the dig list, the reroll, Buffoon packs, Judgement, Wraith, the tarot packs that hold them, The Fool and The Emperor) and what `Spending` itself is valued from; (b) the rescue list; (c) the joker a buy replaces, raced on the first long run. Counted differently: (d) a sellable option's floor (`floor_for`) counts its ante of rent and money as one-off money, not through `Spending`; (e) a deck change's money (Gold cards, `deck_round`'s income) isn't counted past the cap; (f) the rerolls' walk starts from the money past the cap alone (its interest isn't the cap's) and pays every round's whole cash-out on top (gap 17's two models), so a dollar past the cap is worth less there than on a walk paid only that dollar; (g) the keep-or-let-go weighs each joker on a board holding the others (selling Mail-In ×1.011 on F67C37FV's Ante 3 shop though the projection keeps it: "The projection's keep-or-let-go judged jointly and by its noise"); (h) where the second long run keeps or lets go your jokers differently, (a)'s draws are measured against the first long run's board, not only without the money past the cap; (i) one-off money past the cap (the ranking's `Spending::factor` on what an option leaves you, Best play's `dollar_gain`) buys packs from the money held alone, not from one budget with the board's money every ante, and an economy voucher's money every ante counts as money held (gap 16); (j) Best play in a blind reads a long run without money past the cap, so its round goals can weigh as let go a joker the shop keeps (waits on `Spending` valued outside a shop). Cost: (k) the second long run measures again the money boards the first measured (none depend on the curve; shared, most of the time would go); (l) where it's counted, the quick first ranking isn't made (its numbers must equal the finished ranking's). Changes valuation (the shop's long run; (i) and (j) Best play's in a blind too); level 1: the snapshot, the history check where (i) or (j) reach Best play, the timing on the rich shops._

Worth: 300 of the owner's 2,025 saved shops hold money past the cap (the interest line + $30); on 20 of them (a pilot, Antes 3-8, $35-$153) the second long run was counted on 11, and the first option and the top by value moved on none. How far (a)-(j) move a pick: not measured. (l): of the 10 pilot shops at or below the cap ($35-$47), 2 lost the quick first ranking (A7LD1T91's Ante 4 shop at $38, $17 below the $55 cap, its board's money crossing it); how many of the 1,725 saved shops at or below the cap do: not measured.

Background:
```
balatro-advisor (Rust, this folder): docs/design.md gap 36 (a) ("Not counted yet") and the register row "Money a board's jokers pay every ante past the cap"; advise/value.rs `LongRun::past_cap`, `past_of`, `past_reached`, `set_past_base`, `Spending::factor_with`, `MoneyCurve`; advise.rs the `past_counted` block after `Spending::new` (`past_lr`, `past_moves`), the pool's `long_mult` loop, the dig list and the rescue list.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, docs/design.md gap 36 (a), the code named above. Check the cards above for overlap ("The projection's keep-or-let-go judged jointly and by its noise", "The money's walk counts the income of the board each option leaves", "What's left of gap 17"): if one has landed, re-measure first.
2. Diagnose: on the owner's rich shops (this card's Worth), which of (a)-(l) moves a pick or a By Ante 8 by more than its noise, or costs time: the pool's money jokers and rentals valued on the second long run (built once from a first `Spending`, then `Spending` valued again on it, not to a fixed point), the floor through `Spending`, the race on the second long run.
3. Fix generally what moves something: everything the shop analysis values reads one long run once `Spending` is known (docs/design.md's "One source of truth" pattern); keep the advice's time inside tools/timing.py's limit on the rich shops.
4. Prove it per CLAUDE.md step 4 (the snapshot, `shop_mail_in_sold_rich`, `shop_money_tree_rich`; the history check for (i) and (j), which reach Best play in a blind), record in gap 36 (a) and the register, commit with the `valuation:` prefix and push.

Done = the pool, the race, the floor and one-off money read money past the cap as the shop's options do, on one long run, or the numbers recorded in gap 36 (a) where it doesn't pay.
```

## The long value's monotonicity in a hand's levels: Planet Merchant's long value fell with more main-hand levels

_Found 2026-11-23 by "Planets and Celestial Packs early in a run at about keeping the money: the bot levels its hands late or not at all" (96c908c): Planet Merchant now gives your main hand 1 in 9 of its extra planets, not 1 in 12, and its long value by Ante 8 fell on both fixtures offering it (shop_keep_unfaded_ramen 0.9717 → 0.9686, shop_negative_rental_joker_big_blind 0.9916 → 0.9909). The long run's rounds are paired (the same seed and rounds: `long_score_more`, `odds_one`), the Constellation count is unchanged and `add_levels` is monotone, but the 48 simulated rounds' paths part after a changed choice (a discard), so luck isn't ruled out (not the race of "The long run's money split decided once per growers…": two runs gave the same values); if it isn't luck, the long value itself falls with a stronger hand. If the long value isn't non-decreasing in a hand's levels, every planet's and level's value (`lr.planet`, `Gain::planets`) carries it. Changes the simulated player or the long run; level 1._

Worth: how often the owner's saved shops offer Planet Merchant: not measured; on the 2 of 2 fixtures offering it, −0.07% and −0.3% of its long value (ranks unchanged); on the other planet and pack valuations: not measured.

Prompt:
```
1. On shop_keep_unfaded_ramen (a scratch test), read `lr.value(&Gain { planets: vec![(top, x)], .. })` for x = 0, 0.25, ..., 2 and whole levels 0..4, at the long run's 48 rounds and at about 500: non-decreasing, or not, and is the fall inside the 48 rounds' spread?
2. If not: find where the simulated player's choice turns (the hand it plays at the higher level) and name the stage (CLAUDE.md workflow).

Done = the long value's monotonicity in a hand's levels measured, and fixed or recorded.
```

## The bot's early boards spread over several hands, so a level doesn't pay: where its picks leave the owner's main hand

_Found 2026-11-23 by "Planets and Celestial Packs early in a run at about keeping the money: the bot levels its hands late or not at all" (96c908c): the planet valuation isn't what keeps the bot's levels low. On the same shop (B43IFPN9 Ante 3, round 5) the owner's board ranks a Celestial pack clearly above leaving (×1.055 on the next boss's score, 0.961 against 0.916) and the bot's below it (×1.001, 0.705 against 0.768): the bot's board plays Two Pair 33%, Straight 16%, Flush 15%, the owner's Two Pair 41%. Which earlier choices (jokers, discards toward a hand) built the owner's main hand and not the bot's, and whether the advice values a board's leaning on one hand (gap 9: a board wanting several hands levelled is valued as if it wanted one) isn't known. Changes the advice where its picks leave a spread board, or nothing if the spread is the seed's; level 1 on the bot's and the owner's shops of the same seeds, level 3 if the effect lies past the next ante's boss._

Worth: one shop pair (B43IFPN9 Ante 3); how often the bot's Antes 2-4 boards have no hand above 35% against the owner's on the same seeds: not measured.

Prompt:
```
1. On the seeds both the bot and the owner played (B43IFPN9, A7LD1T91, the owner's history and the bot's shops), each Ante 2-4 shop's main hand share (`analyze --json`'s `hand_mix`, the next boss's; the hand planets go to is `run_hand`) for the bot and the owner, and the choices before it where they parted (`overrides --run`, the bot's run log).
2. Name what makes the bot's boards spread (its joker picks, Best play's hands, the seed) and the stage, or close the card with the numbers.

Done = why the bot's early boards have no main hand where the owner's do, with evidence; fixed, queued or closed.
```

## Simulated player: a discard that pays only as one card is never cashed

Worth: Trading Card is in 9 of the owner's 2,025 saved shop states (3 runs, 3 shop visits, all on offer); its money measured exactly $0 a round there on both the plain and the goals player (`whatif`, 2,000 rounds), against the game's $3 for a round's first discard of one card (and that card destroyed: deck thinning, not valued either). How far it moves a pick: not measured (on those 3 shops it ranks as a joker that only costs its slot).

_Found 2026-11-29 by "A joker's money measured by the player that plays for it" (docs/design.md gap 36 (b), measured and not built). Both players cash a paying discard only when `discard_money` on the whole hand pays (the policy's paying discards, `sim::policy_core`, and the goals player's with a win on the table, `sim::decide_step_open`), which Trading Card's one-card rule (engine score.rs `discard_money`, `discarded.len() == 1`) never meets unless another joker's discard pays too (Mail-In, Faceless) or the hand is one card. Related, same code: a paying discard is cashed without netting what it costs Delayed Gratification (its pay needs no discard used). Changes the simulated player (sim.rs); level 1 with the player bench._

Prompt:
```
1. Read docs/design.md gap 36 (b) and gap 6, `sim::policy_core` and `sim::decide_step_open` (the paying-discard tests) and engine `discard_money`.
2. Diagnose first (CLAUDE.md "Refining the advice", in full): on the 3 shops (EH6FFRAK a3-r6, IBGHV1IW a2-r4, LK1JWUX3 a4-r9) what a paying-discard test asked of the discards the policy already enumerates (up to 5 cards), not the whole hand, would pay and cost the player's time; and how often a paying discard spends Delayed Gratification's pay on the owner's boards that hold both.
3. Fix generally: the paying-discard test asks what the discards the policy would consider pay, net of the round-end money they give up, so a rule on the discard's size or its cards is met alike; no joker named.
4. Prove it per step 4 (the player bench, the snapshot), commit with the `simulated player:` prefix and push.

Done = a discard that pays only at one card is cashed where the round stays safe, or the numbers recorded in gap 36 (b) if it doesn't pay.
```

## The shop pool read with the profile's unlocks (gap 38)

Where: local (a game profile's unlocks)

_Parked at the direction check of 2026-12-05 (cloud): the owner rates gap 38 low ("white stakes and not finished profiles are low prio for now")._

_Small. Found 2026-10-24: the bot's profile had 35 jokers locked. Changes valuation's inputs only; the owner's own profile has every joker unlocked, so it moves nothing in the owner's play: low priority._

Background:
```
balatro-advisor (Rust, this folder). The game offers a locked joker in no shop or pack (common_events.lua `get_current_pool`: `v.unlocked ~= false or v.rarity == 4`), but advise.rs `shop_pool` doesn't read the profile's unlocks (`<profile>/meta.jkr`, its `unlocked` table, over the defaults in game.lua's `P_CENTERS` where `unlocked = false`), so on a profile with jokers locked the shops ahead are valued with jokers they can't show (13 of the 20 rares were locked on the bot's profile 3 until the owner unlocked all on 2026-10-23). Recorded as known gap 38. The parity tier (D17) already reads the profile in place for the game's own pools; save.rs reads the run's save, gold.rs reads profile.jkr. Never commit the owner's profile files.
```

Prompt:
```
1. Where we are now (written 2026-10-24, may be stale): run `git log --oneline 5ece69d..origin/main`, read gap 38 in docs/design.md and `shop_pool` in advise.rs. If another chat is on a branch or running a heavy job (`git branch --show-current`, `pgrep -af 'cargo|balatro-advisor'`), stop and tell the owner.

2. Read the unlocks from the profile the save belongs to (missing profile: every joker unlocked, as now, and said in the caveats) and cull `shop_pool` by them as the game does, legendaries aside. Tests that build a pool with jokers locked in code. Step 4 of CLAUDE.md's workflow in its first tier (cargo test exit 0, clippy, the snapshot diff: on the owner's fully unlocked profile it should be unchanged; explain any difference). Update gap 38, commit with the `valuation:` prefix and push to main.

Done = the shop pool matches the game's on any profile, proven, and gap 38 closed.
```

## Later: overrides, the choices the saves don't show yet

_Low priority, parked by the owner 2026-10-25: it doesn't make the advice pick better by itself, and it pays once the advice changes slowly enough that a whole run's list stays current. Step 1 of the overrides chain, finished. Doesn't change the advice; small._

Background:
```
balatro-advisor (Rust, this folder). The overrides chain (the owner's aim, 2026-10-25): the advisor learns from every time a person goes against it, the owner or a top player, to get better where it's wrong, Gold Stake the goal. 1. see every override (`balatro-advisor overrides`, built 2026-10-25), 2. capture it as it happens with the reason, 3. say how much it mattered, 4. turn it into fixes, 5. the same with a top player's run. The cards run in that order; each builds on the one before. `choices::step` reads a choice between two saves in a row (plays, discards, buys, sales, rerolls, leaving, Buffoon and Celestial pack picks and skips, playing or skipping a blind, the jokers' order); `overrides.rs` grades it. What it can't read yet, counted as unreadable (`choices::Unclear`): a consumable used (a tarot on which cards, a planet; Best play's `use_first` says some of it), a card taken from a Tarot, Spectral or Standard pack (what it changed isn't followed), the round-winning hand (the save after it has no cards: the parity tier infers them, `won_hand` in crates/core/tests/parity.rs, one set of cards of the hand type whose count went up that reaches what the blind needed).
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, read `choices.rs`, `overrides.rs`, the overrides paragraph in docs/design.md, `won_hand` in tests/parity.rs. If another chat is on a branch or running a heavy job (`git branch --show-current`, `pgrep -af 'cargo|balatro-advisor'`), stop and tell the owner.
2. Read each of the three from the saves where the saves show it (`balatro-advisor overrides --count --runs 50` before and after: how many more choices read), grade it against what the advice says of it where the advice says something (Best play's `use_first`, the pack's `pick` options), and leave what the saves can't show counted and named. `won_hand` moves to the core (handlog) so parity and choices share one inference.
3. cargo test exit 0, clippy clean, the parity tier's summary unchanged (D17: moving `won_hand` must not change its jobs), docs/design.md's overrides paragraph; commit with the `tools:` prefix and push to main.

Do the whole card in one chat. If it can't be finished, stop at a working, tested point, say what's left, and amend this card to hold only that: never leave a piece half-built.

Done = consumable use, pack cards and the winning hand read and graded where the saves show them, the rest counted.
```

## Later: overrides logged as they happen, the advice shown beside your choice and reason

Where: local (the live page)

_Seen 2026-12-05: playing BAVANG15 blind, the owner wrote each override and its reason by hand as they went (the fixtures repo's `owner-play/BAVANG15-2026-12-05.md`, its states in their history `BAVANG15/`), about 25 in one run: what this card would log, a sample to shape it on._

_Low priority, parked by the owner 2026-10-25: it doesn't make the advice pick better by itself, and it pays once the advice changes slowly enough that a whole run's list stays current. Step 2 of the overrides chain. The live page (crates/cli/src/ui.rs), not the advice._

Background:
```
balatro-advisor (Rust, this folder). The overrides chain (the owner's aim, 2026-10-25): the advisor learns from every time a person goes against it, the owner or a top player, to get better where it's wrong, Gold Stake the goal. 1. see every override (`balatro-advisor overrides`, built 2026-10-25), 2. capture it as it happens with the reason, 3. say how much it mattered, 4. turn it into fixes, 5. the same with a top player's run. The cards run in that order; each builds on the one before. Today `overrides` replays today's code on the saved states, so it grades against advice the owner may never have seen (the page keeps no analyses), and the owner's reason is lost. The owner's idea (2026-10-25): note why at the moment of going against the advice. The page already holds the analysis it showed for the state before a choice (`real` in ui.rs) and pairs saves in a thread of its own (the hands log's `Logger`), so logging the choice beside the advice shown costs nothing on the analysis' path. Pieces: (a) a log (`choices.jsonl` next to `calibration.jsonl`, backed up with it: Proton Drive, Sundays) of each choice `choices::step` reads, with what the page showed for that state (Best play's pick, the shop ranking's top and its tie band, the order advice, skip or play's call) and whether they agree; (b) the one-click "this advice looks wrong" capture (its own card, before these) widened to flag any choice as a deliberate override, with its optional note; (c) a short recap after a shop and after a round: the overrides only, each with a place for the reason while it's fresh, never worded as the owner's mistake (calibrated words), ties counted not listed; no judging on the page (a judged move costs two more analyses: it doesn't fit next to the page's own). `overrides` then reads the log first (graded against what was shown) and the history only for older runs.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, read `choices.rs`, `overrides.rs`, crates/cli/src/ui.rs (`real`, the hands log's thread, `keep_history`) and crates/cli/src/ui.html. If another chat is on a branch or running a heavy job, stop and tell the owner.
2. Build (a), then (b) and (c) on the page, with the owner trying them in a run: the button and the recap must not get in the way of play (the owner says what's too much). `overrides` reads the log, the note shown with each override and carried into the capture command's fixture note.
3. cargo test exit 0, clippy clean; the page tried in a real run by the owner; docs/design.md (the overrides paragraph) and README; commit with the `tools:` prefix and push to main.

Do the whole card in one chat. If it can't be finished, stop at a working, tested point, say what's left, and amend this card to hold only that: never leave a piece half-built.

Done = each choice logged beside the advice the owner saw, a reason recordable at the moment or in the recap, and `overrides` grading against what was shown.
```

## Later: overrides, how much each one mattered

_Low priority, parked by the owner 2026-10-25: it doesn't make the advice pick better by itself, and it pays once the advice changes slowly enough that a whole run's list stays current. Step 3 of the overrides chain. Tooling around the advice's own measures; doesn't change the advice._

Background:
```
balatro-advisor (Rust, this folder). The overrides chain (the owner's aim, 2026-10-25): the advisor learns from every time a person goes against it, the owner or a top player, to get better where it's wrong, Gold Stake the goal. 1. see every override (`balatro-advisor overrides`, built 2026-10-25), 2. capture it as it happens with the reason, 3. say how much it mattered, 4. turn it into fixes, 5. the same with a top player's run. The cards run in that order; each builds on the one before. Plays and discards are judged (`Options::judge`, the oracle playing the round on, D12: the advice judging itself). Shop, pack, skip-or-play and joker-order overrides are graded by agreement only: nothing judges a shop choice (D12's limits), and "ranked below" is a fixed 3% band, not noise-aware (gap 7). A first play-on for shop choices exists: `tests/shop_playon.rs` (an option played on against leaving the shop, a fixed policy through the shops to the next ante's boss, the boss's chances by `whatif`). The run's outcome after an override (survived the boss, how far it got: the history's later states) is weak evidence beside it. A disagreement is a question, not a verdict.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, read `overrides.rs`, `tests/shop_playon.rs`, gap 7 and gap 17 in docs/design.md, D12. If another chat is on a branch or running a heavy job, stop and tell the owner.
2. For shop overrides: the owner's choice and the ranking's top each played on with `shop_playon`'s branches (made callable from the core if `overrides` needs it), the difference with its noise, worded as the advice's own measure; the run's outcome after it beside every override. The shop ranking's noise-aware ties landed in 29704c3 (each option's `tied`, `vs_keep`, `beats_keep`): use them for "tied".
3. cargo test exit 0, clippy clean; docs/design.md; commit with the `tools:` prefix and push to main.

Do the whole card in one chat. If it can't be finished, stop at a working, tested point, say what's left, and amend this card to hold only that: never leave a piece half-built.

Done = every override shown with how much it mattered where something can measure it, and the run's outcome beside it, labelled as the advice's own measure.
```

## Later: overrides into fixes, grouped by kind, reviewed, captured

_Low priority, parked by the owner 2026-10-25: it doesn't make the advice pick better by itself, and it pays once the advice changes slowly enough that a whole run's list stays current. Step 4 of the overrides chain. Doesn't change the advice itself; it feeds the "Refining the advice" workflow._

Background:
```
balatro-advisor (Rust, this folder). The overrides chain (the owner's aim, 2026-10-25): the advisor learns from every time a person goes against it, the owner or a top player, to get better where it's wrong, Gold Stake the goal. 1. see every override (`balatro-advisor overrides`, built 2026-10-25), 2. capture it as it happens with the reason, 3. say how much it mattered, 4. turn it into fixes, 5. the same with a top player's run. The cards run in that order; each builds on the one before. `overrides` lists candidate fixtures per run, each with a capture command (CLAUDE.md workflow step 1). Over many runs that's too many to read one by one, and a single override proves little: the useful signal is where the advice parts from the owner (or a strong player) often, in one kind of decision and situation. The known gaps in docs/design.md are the map to check that against.
```

Prompt:
```
1. Where we are now: `git log --oneline -15 origin/main`, read `overrides.rs`, the overrides paragraph and the known gaps in docs/design.md. If another chat is on a branch or running a heavy job, stop and tell the owner.
2. Group the overrides over all runs by kind (play, discard, buy, sale, reroll, skip, joker order…) and situation (ante, money band, slots full, the round in trouble…), counted, each group with its reasons (step 2's notes), its measures (step 3) and the known gap it matches, if any; a short review list for the owner to pick from. For the group the owner picks: capture its fixtures (with the go-ahead) and hand it to the workflow as a card of its own.
3. cargo test exit 0, clippy clean; docs/design.md; commit with the `tools:` prefix and push to main.

Do the whole card in one chat. If it can't be finished, stop at a working, tested point, say what's left, and amend this card to hold only that: never leave a piece half-built.

Done = the owner can see where the advice is most often overridden, by kind and situation, pick one and get fixtures from it.
```

## Later: a top player's run replayed as overrides, with their reasons

_Low priority, parked by the owner 2026-10-25: it doesn't make the advice pick better by itself, and it pays once the advice changes slowly enough that a whole run's list stays current. Step 5 of the overrides chain; raised by the owner 2026-10-25, for later. Builds on `balatro-advisor overrides` (the commit that added `choices.rs` / `overrides.rs`). Doesn't change the advice; finds where to improve it._

Background:
```
balatro-advisor (Rust, this folder). `balatro-advisor overrides` reads the owner's choices from the saved history (`choices::step`: plays, discards, buys, sales, rerolls, leaving, pack picks, skip or play) and sets each beside the advice on the state it was made from: plays and discards judged against Best play (`Options::judge`, the advice judging itself, D12), shop choices by agreement only. The owner's idea (2026-10-25): watch a recording of a top player on a known seed, play the same seed with the live page on and make the player's choices, so the history holds the advice next to a strong player's decision at every step; the overrides then show where the advice and the strong player part. The choices alone don't say why, but matching a transcript's lines to moves is a lot of manual work (a transcript's timestamps don't say which move they're about), so the reasons are wanted only where the advice and the player part: the tool lists those by ante, round and screen, and the owner looks up just those moments in the recording. How many there are is unknown (a top player wins Gold Stake almost every run; the bot hasn't won it yet), so the listing groups them by kind (shop buys, sales, skips, plays) and the owner starts with one kind, the shop's first: the gap there is likeliest (gaps 17, 28). Limits: following the player exactly keeps the seed's shops and draws the player's; a slip (a misclick, one reroll more) shifts what follows, which `overrides` would show as the shops no longer matching; the player's deck, stake and unlocks must match the owner's profile; Balatro's version should match. A disagreement is a question, not a verdict (the owner, 2026-10-25): the player isn't always right, the advice sometimes sees a better path, and the best play is often unclear. Ways to judge one, none complete: (a) branch from that saved state and play both lines on to a fixed horizon (the end of the ante, the next boss), comparing outcomes there (survived, money, board strength), not move by move, since the lines diverge at once: plays already have this (`Options::judge`, the oracle playing the round on) and shop choices a first version (`tests/shop_playon.rs`: an option played on against leaving, a fixed policy for the shops after); (b) the parity harness (D17) runs the game's own Lua from a saved state, so a line could be played on in the real game with the seed's real future, one sample per line (exact for that run, noisy as evidence); (c) over many disagreements, group them by kind and situation (shop buys at Ante 2, skips, discards for a flush…) and count: where the advice parts from strong players most often, and where the play-on supports the player, is where to dig, one kind at a time (the known gaps in docs/design.md are the map to check them against).
```

Prompt:
```
1. Where we are now: run `git log --oneline -15 origin/main`, read `crates/core/src/choices.rs`, `overrides.rs` and the overrides paragraph in docs/design.md. If another chat is on a branch or running a heavy job (`git branch --show-current`, `pgrep -af 'cargo|balatro-advisor'`), stop and tell the owner.
2. With the owner: pick a recording (seed, deck, stake shown) and get its transcript; the owner plays the seed making the player's choices with the live page on. Check how far the run stays on the player's line (shops and draws matching the recording).
3. Measure first: run `overrides` on that run and list where the advice and the player part, by ante, round and screen, so the owner can find those moments in the recording; then, only if it helps, a way to put the owner's notes of the player's reasons beside them (e.g. `overrides --notes FILE`, a line per ante/round/screen); group the disagreements by kind and situation (Background (c)) and, for the kind the owner picks, play both lines on where a tool exists (Background (a)); candidate fixtures for the owner, none captured without the go-ahead.
4. cargo test exit 0, clippy clean; docs/design.md's overrides paragraph; commit with the tool prefix and push to main.

Do the whole card in one chat. If it can't be finished, stop at a working, tested point, say what's left, and amend this card to hold only that: never leave a piece half-built.

Done = one top player's run replayed as overrides, each disagreement listed with the player's reason, and the candidate fixtures named for the owner.
```
