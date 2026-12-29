# balatro-advisor

**The goal** (the owner's words: `docs/owner-view.md`): advice that beats Gold Stake, then a bot
that plays a run through on it, then playing better and faster by learning from better players.
Judge a task's effort, and what it adds to the advice's time, by how far it moves that.

## Where to look

- **What to work on:** `docs/queue.md` as on origin/main; its header has picking and claiming
  (`tools/claim.py`). Follow-ups become cards there. `tools/status.py` and `docs/owner-view.md` show
  where things stand: read both before picking work or judging a gap.
- **Any change under `crates/` or `data/`, and diagnosing or measuring the advice:** read
  `docs/workflow.md` first, and again after a compaction. It is the way from a reported mistake to a
  proven fix; "Refining the advice" and "CLAUDE.md step N" anywhere mean it. `docs/design.md` is the
  architecture.
- **In a cloud session**, or handling one's work: `docs/cloud-sessions.md` first.
- **Running a benchmark batch, bot or LLM, or asked about its seeds:** `docs/development.md`, "What a
  full batch teaches", first, and again after a compaction.
- **Building, testing, the bot, finding saves:** `docs/development.md`. Each tool in `tools/`
  explains itself in its docstring.
- **"What if I…" questions:** `balatro-advisor whatif --help`. Spotting the line is your part.

## What holds everywhere

- **Ground truth is the game source**, read in place: `unzip -p
  ~/.steam/debian-installation/steamapps/common/Balatro/Balatro.exe functions/state_events.lua`.
  Cite file and function. Joker numbers come from `data/game.json`; the game's `effect` strings
  mislead.
- **This repo is public.** Saves (`*.jkr`) and their snapshots belong in the private fixtures repo;
  game source stays out of both.
- **Say what the advice doesn't know:** unmodelled things show as `not modelled`, heuristics are
  labelled, in text and JSON.
- **A measurement is not its cause.** Say what you measured (with its commit), what it suggests and
  what is still open; a cause the evidence can't single out is a hypothesis. "The discrepancy is
  confirmed, the cause is open" is a finished investigation.
- **The live page's text is for a player mid-game:** short labels in the game's words (`Best so far
  · still checking`), reasons in the tooltip. Look at it drawn (`tools/page_shot.py`) and let
  someone who hasn't seen the change say what it tells them.
- **README is the front page:** headline results; measurements go in `docs/` or the vault note.
- **The repo stands alone** (No coupling): copy and adapt from other projects with attribution.
- **Commit and push** once the change's checks passed. Heavy dependencies and changes of scope are
  the owner's call; how the code is built and checked is yours.

## Test a card by what it changes

Pick the check that answers the card's question:

1. *Did something that worked break?* Snapshots of saved moments, old code against new, every
   changed decision explained: the workflow's step 4 for the advice, `tools/botcheck.py` for the
   bot. Before every commit.
2. *Does it work in the real game?* For a bot change: `tools/livecheck.py`, the bot acting on a saved
   shop or blind select that holds the case (minutes; that the action works, not what it does to the
   win rate), then one run of about 20 minutes where a seed brings the change up.
3. *What does it do over whole runs?* Many bot runs, when the first two can't show the effect, on
   the seeds where it shows and sized to what the card expects. The bot must act on the advice being
   tested (`not_followed` in a run says where it didn't). Two runs of one seed compare choice by
   choice only where screen, board and money match; how far one pair got settles nothing.

**Which saved data serves what.** The owner's games show how a good player's spots look; the bot's
(`bot/shops/`; `BAV_HISTORY` points a check there) hold spots only the advice gets into, such as
debt or eternal-filled boards. An LLM's runs (`agent-` label) give leads. `tools/find_saves.py
bl_hook owned:j_blueprint` searches them all; run it before writing that no example exists, and
count seeds, since one seed's states are mostly one situation.

**Shelve on a missing prerequisite.** When the proof needs something that isn't there yet, commit
what is proven, queue the missing piece ahead of the rest and move on. Otherwise finish the card in
one chat: what is left becomes its own card when it needs other checks and is worth one (`docs/queue.md`,
"Which follow-up gets a card").

## Review the crucial steps

Before a task's final report, one reviewer who hasn't seen your reasoning reads the work, the report
and any verdict written to docs or the queue (`fan-out-review` §0). Give it the original card,
`docs/owner-view.md`, `docs/design.md` (the parts `docs/workflow.md` names) and the raw outputs; for
work the workflow's reviewer didn't see, also checks 7 and 10-13 of
`.claude/agents/advisor-reviewer.md`. Verify what it finds. Reports stay in
`~/.local/share/balatro-advisor/reviews/`.

Work that changed the advice, a judge or check, or a verdict later cards rely on also gets the
skill's outside review. Its §0 says who reviews: an analysis, or work Claude didn't write, goes to the
families that didn't write it. When that can't run here (a cloud session, or every
outside family is out) or a finding stays unsettled, finish and push as usual and leave a file in
`tests/fixtures/private/reviews/owed/`, marked `soon` or `later`; its README says how to leave one
and how to do the next. End the report with `Outside review: soon` or `later`, why
and the file, or `Outside review: no, <why>`. A diagnosis, number or verdict committed to docs or the
queue outside a task gets one checker who re-derives it.

## Working on the owner's PC

- **Shared checkout, no branches:** others commit to main here. Check `git log`, commit your own
  files by name.
- **Heavy jobs** (tests, snapshot, history check, judges, timing) run one at a time per PC, under
  `nice -n 19`, in parts of up to about 50 minutes (`BAV_ONLY`, `BAV_SEEDS`: the prompt cache lasts
  an hour; `tools/checks.py --times` has the last durations). Before a run over an hour, say how
  long it takes and why a shorter check won't do, then start it.
- **After code changes**, yours or pulled: `cargo install --path crates/cli`; the owner restarts
  `ui`.
- **The owner's game:** the bot plays on Profile 3 only; Profile 1 is the owner's. Normal play runs
  Lovely with `Mods/advisor-live` alone, because Steamodded turns achievements off
  (`balatro-agent/tools/mods.sh bot|play` switches).
- **The bot's game runs one of three ways**, `tools/botrun.py --game steam|native|windows`;
  "headless" means `native`. `tools/colab_run.py` plays any bot run on a rented machine, not only a
  benchmark's: choose it when this PC's heavy slot is taken or the PC will sleep (`--machine cpu` takes
  about half a compute unit and 1.5 hours a run, on pushed code; `colab usage` shows what's left). One
  Claude account per task. An LLM run outside a batch gets a row in the vault's
  `Arvutimängud/Balatro/advisor-bot-benchmark.md`.
- **A cloud session's PR** is reviewed and checked against the fixtures here, then rebased onto main
  and fast-forwarded; its branch goes once merged.

## Private fixtures

`tests/fixtures/private/` is its own repo, `Timo425/balatro-advisor-fixtures`, pulled at each chat's
start (`tools/pull-fixtures.sh`). Push a fixture in the same sitting as its advisor commit and name
that commit; one named in a claim is that claim's until it's done. A change tried and dropped goes
to its `patches/`, pushed too. Every state the live page analysed is in
`~/.local/share/balatro-advisor/history/<seed>/`, beside `calibration.jsonl` and `timings.jsonl`:
capture reported advice from there with `state --file <jkr> --json`. New machine: vault
`Arvutimängud/Balatro/advisor-second-machine.md`.

## Cloud sessions

`docs/cloud-sessions.md` has their rules.
