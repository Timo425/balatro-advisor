# balatro-advisor: working rules

**The goal** (the owner, `docs/owner-view.md`): advice that beats Gold Stake, first with the
advisor at that level, later with the bot playing a run through on its own; then playing better
and faster, learning from better players. "As good as the owner" is a goalpost on the way. Every
task serves that; judge its effort by it, and its cost in the advice's time by what it moves
(steps 2 and 4 below).

- **Commit and push** each change once its checks passed (for changes to the advice: step 4 below,
  and the reviewer ran on the fixes). **Ask first** only before heavy dependencies or a change of
  scope (D6).
- **Test a card by what it changes, not by what it's called.** A card can change the advice (what
  the advisor recommends: `crates/`, `data/`), the bot (how the bot carries the advice out:
  `tools/botrun.py`, the bot's mods), or both. There are three levels of test, each for its own
  question:
  1. Did something that worked break? Snapshots, before every commit: old and new code decide on
     the same saved moments and every changed decision is explained. For the advice, step 4's
     tests and history check on the owner's games. For the bot, `tools/botcheck.py` on the
     moments a bot run kept.
  2. Does it work in the real game? For a bot change only: one bot run of about 20 minutes on a
     seed where the change comes up (the game's refusals, errors, the bot's actions inside a
     blind).
  3. What does it do over whole runs? Many bot runs: wins, antes, money by ante. Only when the
     levels above can't show the card's effect (an advice change whose effect lies past the next
     ante's boss, where the snapshot tools stop), on the seeds where it shows, sized to what the
     card expects to move. Never "25 seeds before and after" by habit. Runs measure an effect
     over many seeds. Two runs of one seed (old and new code, or the bot and the owner) compare
     choice by choice only where they stand on the same screen: at their first different choice,
     and later where the screens match again (the shop's draws restart each ante, common_events.lua
     `get_current_pool`) but only on the same board and money. How far one pair got doesn't say
     which played better; how far many got does.

  A card that wants runs names what it needs the bot to do: the bot must act on the advice the
  card changes (a run's `not_followed` says what it couldn't). Where the bot doesn't yet, the card
  gets an `After:` on the card that makes it (written and queued first if missing): "Shelve on a
  missing prerequisite" below, applied to the bot. When a bot run shows the bot faithfully
  following bad advice, that's an advice card, not a bot fault.

  Which saved data serves what. The owner's saved games are how a good player's spots look: the
  advice's history check, `overrides` (the owner's choice against the advisor's on each moment),
  fixtures. The bot's saved games (`~/.local/share/balatro-advisor/bot/shops/`) hold spots the
  owner never reached, where the advice took the bot (debt, rentals, eternal-filled boards):
  fixtures from them, and the history check pointed at them (`BAV_HISTORY`) when a change is about
  such spots; since 2026-11-02 they also carry what the bot saw, for `tools/botcheck.py`.
  Fixtures, from either, are what must stay right, on every commit.
- **Never commit real game files** to this public repo (`*.jkr`, snapshots of them, extracted game source; the private fixtures and data repos hold saves, never game source). Read them
  in place. Private fixtures go in `tests/fixtures/private/` ("Private fixtures").
- **Ground truth is the game source.** `Balatro.exe` is a zip: `unzip -p
  ~/.steam/debian-installation/steamapps/common/Balatro/Balatro.exe functions/state_events.lua`.
  Cite the file and function in comments; never copy Lua into the repo.
- **Joker facts live in `data/`**, not in logic: `config` numbers from `data/game.json` (`balatro-advisor
  extract-data`). Don't trust the game's `effect` strings.
- **Unmodelled is reported as `not modelled`**, never silently ignored; **heuristics are labelled**
  in every output (text and JSON). Code, comments and docs in English (D4).
- **The live page's text is for the owner mid-game**, who reads neither the code nor the docs
  (chats write those for chats: no model for it). Each new text is a label, not a sentence: a few
  words saying what they're looking at or what to do (`Best so far · still checking`), in the
  game's words and the page's existing ones, placed on the thing it's about (a row, a cell); every
  reason and condition goes in its tooltip. Before committing new or changed
  page text, look at it drawn (`tools/page_shot.py <saved state>`: screenshots of the page in
  headless Chrome, a shop's first ranking and the full analysis), and a reader that hasn't seen
  the change (an agent given only the screenshot) says what each text tells it; what it gets
  wrong is rewritten, still as a label.
- **No coupling** to `balatro-agent` or other local repos: copy and adapt with attribution.
- **Know where things stand before judging.** A chat that brainstorms, judges a gap or picks work
  first runs `tools/status.py`, reads `docs/owner-view.md` (the owner's words only) and says what's
  unknown or stale. What it can find out (a run, a measurement, the history) it finds out; it asks
  the owner only for their judgement, with its own recommendation. A measurement is cited with its
  commit and age.
- **Review the crucial steps, not only code.** Once per task, before the final report, run
  `/fan-out-review` (at least the Opus lead; step 5's skip for docs doesn't apply) on the report,
  the queue cards written from it and any verdict committed to docs, together. Give it the raw results and, as paths it reads itself: the
  queue card, `docs/owner-view.md`, `docs/design.md` (as "Refining the advice" says to read it), and
  the owner's history
  (`~/.local/share/balatro-advisor/history/`) when the result is about play. Act on what holds up.
- **Shelve on a missing prerequisite.** When a task turns out to need something not there yet (a
  judge that can't see the change, an engine step not modelled), don't iterate on a proof that
  can't see it: tell the owner in one line, queue the prerequisite ahead of the rest, commit only
  what's proven (the rest named in its gap) and move on.
- **A card is one piece of work, not a time slot**: a card that takes long is fine (the owner uses
  the PC alongside). Go on in the same chat while what is left changes the same code and needs the
  same checks: one round of checks instead of two, the code still fresh. Split off what is left
  when it moves to another area or needs its own checks, or when the card's main effect is proven
  and only edge cases, ties or reads wrong in the safe direction remain, each worth doing only by
  what step 2 says it can move: commit what's proven, and what's left goes to the gap's parked card
  (the queue's "Placing a card") with what was learned (D21).

## Working on the owner's PC

- **The work queue** is `Arvutimängud/Balatro/advisor-queue.md` in the owner's vault (its header
  has the claim rules, the `After:` lines, where a follow-up goes and the direction check that
  sets the order), not `docs/design.md`'s "Next" line.
  A follow-up from work in this repo goes into the queue as a card, by its header's rules, not as
  a task card (the owner's choice for this project, over the global task-card rule). A card holds
  only what is its own (what's wrong, what it changes, which test level, done); the rules in this
  file apply to every card without being copied into it.
- **Shared checkout, no branches.** Other chats commit to main here: commit only your files by name,
  and check `git log` before committing and when a diff looks unexplained.
- **Heavy jobs** (cargo test, the snapshot, the history check, the bench, the shop judge, the timing) run one at
  a time per PC across all chats, under `nice -n 19`. When load is high, check your own jobs first
  (a launcher in `ps` doesn't mean the owner is playing).
- **Split runs over ~50 minutes** into parts (`BAV_ONLY`, `BAV_SEEDS`): the prompt cache lasts an
  hour by the clock, so on a busy PC size a part by how long the last one took (`tools/checks.py
  --times`: each check's last run on this machine; with a check named, the fixtures that grew).
  **Before a run over an hour**, say in one line how long it takes and why a shorter check (above:
  "Test a card by what it changes") won't answer the card, then start it: the owner doesn't play
  Balatro while chats work here (D19).
- **After code changes**, your own or pulled, `cargo install --path crates/cli` (the owner restarts
  `ui`): the installed `balatro-advisor` is whatever was last installed on this machine. The bot plays
  only on Profile 3, never the owner's Profile 1.
- **Normal play runs Lovely with only `Mods/advisor-live`.** Never put Steamodded back (it turns
  achievements off); `balatro-agent/tools/mods.sh bot|play` switches.
- **A cloud session's PR** (one outside the data environment, "Cloud sessions") is reviewed and its
  fixture checks run here, then merged by rebasing onto main and a fast-forward push, never a
  force-push; delete the agent's branches once merged.

## Private fixtures

`tests/fixtures/private/` is its own git repo, the private `Timo425/balatro-advisor-fixtures`, which
every machine pulls and pushes. New machine: `gh repo clone Timo425/balatro-advisor-fixtures
tests/fixtures/private` (a folder that already has fixtures: vault
`Arvutimängud/Balatro/advisor-second-machine.md`). `tools/pull-fixtures.sh` pulls it at each chat's
start (SessionStart hook in `.claude/settings.json`; needs `bash`, Git Bash on Windows) and, in the
background, the main PC's run data (history, bot runs, calibration) from its live data folder that
Syncthing brings (WSL mounts its Windows side's copy read-only). Bot runs go back through a
send-only Syncthing folder `bot-<machine>/` (`BAV_BOT_DIR`). A captured or changed fixture is pushed
to its repo in the same sitting as its advisor commit, its message naming that commit. A fixture named
by a claim in `advisor-active/` is that claim's until it's done. A change tried and not kept is saved
as a patch in its `patches/` and pushed with the commit that records it, never only on one machine. A
cloud session gets the fixtures and the run data through `tools/cloud-setup.sh` ("Cloud sessions").

Local data in `~/.local/share/balatro-advisor/` (from the live page): `calibration.jsonl` (predicted
vs actual blinds, every shop: evidence for replacing a register entry), `timings.jsonl`, and
`history/<seed>/<ms>-a<ante>-r<round>-<screen>.jkr` (every state analysed, the newest runs up to 500 MB):
capture reported advice from there (`state --file <jkr> --json`; `analyze --file <jkr>` replays it).

**"What if I…" questions:** use `balatro-advisor whatif` (not scratch programs): a named plan
against the blinds ahead, next to the board as it is; `--help` for the flags (`--jokers a,b,b`,
`--sell`, `--add`, `--card "OLD=NEW"`, `--add-cards`, `--remove-cards`, `--json`). Spotting the line
is your part.

## Cloud sessions

A cloud session (Claude Code on the web) in the environment that clones this repo, the private
`Timo425/balatro-advisor-fixtures` and the private `Timo425/balatro-advisor-data` works a card as a
local machine does, on about 4 vCPUs (a third of the main PC). Its first step is `bash
tools/cloud-setup.sh` (a session with several repos runs no repo hooks): it links the fixtures in
as `tests/fixtures/private`, copies the run data into `~/.local/share/balatro-advisor` and puts
the skills this file names (`/fan-out-review`) in `~/.claude/skills`, which a cloud session
otherwise lacks; a skill not in the session's list after that is run by reading its `SKILL.md`
there. The data
is the main PC's as of its last `tools/push-data.sh` (every 10 minutes there, by a systemd user
timer), with the work queue and its claims, read-only, in that folder's `vault/`.
- **Any card but one that needs bot runs or the parity tier** (both need the game, which stays off
  GitHub; `tools/botcheck.py` needs neither); timing runs old against new, but the cloud has no
  budget line of the owner's.
- **Long checks run detached** (`setsid nohup <check> > <log> 2>&1 &`), split as anywhere by "Split
  runs over ~50 minutes", a part sized at 1.5-3x the main PC's time (the first cloud snapshot took 1.5x, one run) (its `tools/checks.py --times`
  log is copied to the data folder as `main-pc-checks.tsv`: `--log` reads it). Poll the log every few
  minutes within the turn and don't end the turn while a check runs: the VM stops a few minutes
  after a turn ends (2026-12-01: a run went on 4 minutes past the turn's end, then nothing until
  the next message), so a question to the owner mid-check stops the checks, and says so. The VM can
  also be replaced mid-turn (2026-12-01: 64 and 35 minutes after boot), every process killed, the
  disk kept. The snapshot, the history check and the shop check carry on where they stopped when
  the same command runs again (`common/stamp.rs` `Partial`); `cargo test` doesn't, so its replay
  fixtures run in parts by `BAV_ONLY` (`cargo test -- --skip replayed_states_give_the_expected_advice`
  for the rest). What worked: one script running the steps in order, each leaving a done marker,
  rerun as it is after a restart (finished steps skipped, the cut one carried on). A before-side
  `git worktree` needs `tests/fixtures/private` linked by hand (`cloud-setup.sh` links only the
  checkout), and on an older base the checks' test files copied in (`history_picks.rs`,
  `shop_picks.rs`, `common/`). The final report says how long the checks took and what stopped
  one, so this section can be corrected.
- **The vault is out of reach, so the claims go through the fixtures repo.** Asked for the next
  card, the session picks it by the queue's header from the `vault/` copy (say its age), counting
  as taken also every `cloud-outbox/claim-<card>.md` in `tests/fixtures/private` (pulled first),
  and as done every card a `cloud-outbox/<date>-<card>.md` there cuts (its results wait for a
  local chat, so the queue still holds it).
  Before any work it claims the card there: `cloud-outbox/claim-<card>.md` (a short slug of the
  title), holding the claim and the card as the header says, committed and pushed alone. A rejected
  push means another session pushed first: pull, read the claims again, and pick again if one now
  takes the card or overlaps it (never just rebase and push). The main
  PC copies each such file into the vault's `advisor-active/` as `cloud-<card>.md` within 10
  minutes and removes it once the file is gone, so local chats see the card as taken. The header's
  re-checks of the claims (before heavy runs, before committing) rerun `tools/cloud-setup.sh`
  first; a widened claim is the same file, changed and pushed. Finishing, the session deletes its
  claim file and writes `cloud-outbox/<date>-<card>.md` with the vault edits a finishing chat makes
  (the card cut from the queue, follow-up cards, the `Finished since` line, a relay), each given
  exactly, pushed with its fixtures. A local chat whose start reports cloud results waiting takes
  them first, as a claim: `git rm` the file, commit and push; only if that push goes through does
  it apply the edits (from `git show HEAD~1:<file>`), by the queue's rules.
- **Both repos push to main** (`git fetch`, rebase, `git push origin HEAD:main`), with no PR, also
  when the session was started on a branch of its own. Work that landed on another branch
  anyway is merged as "A cloud session's PR" says.

## Refining the advice (required workflow)

`docs/design.md` is the architecture: the four stages every piece of advice goes through (moves
tried, simulated player, valuation, noise), the patterns and rules, the register of hand-set values
and the retire list. Before changing what the advice says, read its top (to "Known gaps"), that
section's "Where things stand" and the gaps your card names; the rest by search when you meet it.
Every change to how the advice
decides or values things follows these steps, in order:

1. **Capture.** When the owner says a suggestion is wrong, save that state as a replay fixture before
   touching code: `tests/fixtures/private/<name>.json` = `{"note", "state": <balatro-advisor state
   --json>, "expect": {...}}` (keys: `best_action`, `best_hand`, `best_use_first`, `best_size`,
   `best_not_cards`: [..], `best_not_played`: [..], `best_played`: [..] (label, or `"#n"`: nth from
   left), `top_option`, `above`: ["A", "B"], `rank_above`: ["A", "B"] (by value, not tie-band order),
   `top_hand`, `share_below`: {"Joker": x}, `sells`: {"j_key": "Joker"}, `sells_not`: {"j_key": "Joker"}, `skip_verdict`: the blind on offer's "play", "skip", "close" or
   "not modelled"), committed in the fixtures
   repo (D18). When a known gap stops a fix meeting an expectation, narrow `expect` to what holds and
   move the rest to `"pending_expect"` with `"pending_gap": "gap N"` (the gap names the fixture; the
   note says why). The replay test fails once it holds, so the fix closing the gap restores it (D14).
2. **Diagnose before fixing.** Find out why by reading the code and simulating the state (`whatif`
   or scratch programs), not by guessing. Name the stage that failed and run `git log --oneline |
   grep -i '<stage>'` (commits before d8c27ef aren't prefixed: read the recent log too); if it was
   fixed before, change how the stage works for every case instead of adding a rule to it.
   Then say what the fix can be worth at most, before building it: how often the situation comes
   up in the saved games it is about (the owner's, or the bot's for spots only the bot reaches:
   "Which saved data serves what"; states, of how many of their kind), and how far the pick, the
   chance or a run's money can move there, a small lean that repeats every shop counted over the
   run (measured, or "not measured" and why). When that is small and the owner hasn't rated the
   gap high or above, record it in the gap, tell the owner in one line and take the next card:
   an edge case fixed is paid for by every analysis it slows and every card that waits (D21).
3. **Fix the stage, generally.** Ask what the case is an example of and where the game (or the
   simulation) already defines that group. A fix that only makes sense for one joker, suit, hand or
   card is the wrong fix. New hand-set numbers go in the register.
4. **Prove it**, in two tiers (D12); bot runs only as the top's "Test a card by what it changes" says.
   Always:
   - `cargo test` (not `--release`: the test profile is optimised and keeps overflow checks, D13)
     exits 0 (check the exit status), replay fixtures included; `cargo clippy --release
     --all-targets` reports no warnings from your change.
   - Snapshot diff, first and on every fixture: `BAV_SNAPSHOT_DIR=/tmp/before cargo test
     --release --test replay -- --ignored snapshot` before; after, the `cargo test` above run with
     `BAV_SNAPSHOT_DIR=/tmp/after` writes the same files (D12); `diff -r`. A pure restructuring
     leaves it unchanged; a behaviour change explains every difference.
   - History check: `tests/history_picks.rs` before (in a `git worktree` of the base commit, started
     while you work) and after, then
     `history_judge` in `tests/history.rs` (each moved pick against the old one, the oracle playing
     on). Explain or fix every WORSE, unclear, ? and LOST pick (the
     judge shares the valuation and engine: a change to those half judges itself, so say so).
     It runs on the states the change can reach, told by what its code does and widened to every
     kind of state the snapshot moved, a kind taken as the quick pass plays it: past the screen,
     into the round's later draws and the ante's blinds ahead (`tests/common/filter.rs`). A change
     to drawn face-down cards is `BAV_HOLDS=face_down,bl_house,bl_wheel,bl_fish,bl_mark`, a boss's
     rule `bl_<its key>`, `boss` only code about the blind being played; a joker by its key,
     `hand:N` a big hand, `BAV_ONLY=a,b` states by name. A rare kind runs over the whole history
     with `BAV_SAMPLE=0`; a reach of the slowest states can take hours (97 face-down hands in a
     blind, 3 h 23 min a side on the Windows laptop, 2026-11-09): past an hour, say so first.
     On the full sample (350 saved states, 15-30 min a side) when every state's analysis runs
     through the change (how the valuation, the engine, the simulated player or the search work
     for every board, not for one kind of card or blind). Every fourth check runs in full too,
     once the last three ran filtered: its before runs, today, in a worktree of the last full
     one's commit, so it also catches the picks the filters since left out (explain those moved
     outside them; up to an hour a side, and the judge). The commit message names the check in a
     line of its own, `History-check: full`, `History-check: BAV_HOLDS=face_down (5 in a blind)`
     or `History-check: skipped`; `tools/status.py` shows the last full one and how many ran
     filtered since.
     Skipped, saying why, when the change can't reach Best play's quick pass in a blind (it counts
     no shops: tell by what the quick pass runs, not by the file), unless the snapshot moves a Best
     play pick (D12).
   - Shop check, for a change that can move a shop's top pick (the history check counts no
     shops): `shop_picks` on each side, on the states the change can reach told as the history
     check's (an open pack is one the ranking runs on; the default 144 judge shops hold none:
     `BAV_SHOP_STATES` for others), then `shop_judge` on the moved picks (commands in gap 17),
     every WORSE or unclear pick explained or fixed. The commit message names it in a line of its
     own, `Shop-check: 144 shops, 3 moved (0 worse)` or `Shop-check: skipped (why)`;
     `tools/status.py` lists the stage commits since the last one that name none.
   - Each check refuses to start on a test program older than the code (run it through `cargo
     test`). Before comparing results or committing, `tools/checks.py <after folders>` tells
     whether every run in them finished on the code you commit; one on older code names what
     changed since (step 5 says what to run again).
   - The advice's time: `tools/timing.py --old <the base's build> --new <yours>` (about 10
     minutes; `cargo build --release` in both) times both on the same saved states, one after the
     other. Inside its limit, nothing to say. Over the limit, the commit says what the time buys,
     with the evidence there is (picks moved and judged better, a fixture restored, or an effect
     past what the judges see, named as that); with nothing to say for it, it's fixed or dropped.
     Over this machine's budget (the owner's numbers, `tools/timing-states.txt`), ask the owner
     before committing: only they move it. A change about states the set doesn't hold (face-down
     cards, a big hand) times those too, `--slow` or its own list (D21).

   Where it applies:
   - Simulated player or simulated game (the engine, what a round simulates): `cargo test --release
     --test player -- --ignored --nocapture` before and after: win rates (explain every board that
     gets worse) and the gap to the oracle on the boards touched (D9; after a change to the game only
     the gap judges the player).
   - Engine (`engine/`) or a `Board` step a simulated round plays on (`after_hand`, `discard`,
     `at_blind_set`), and after a game update: the parity tier (D17), `BAV_PARITY_DIR=/tmp/before
     nice -n 19 cargo test --release --test parity -- --ignored parity --nocapture` (~15 min) before
     and after, then `diff` the two `summary.txt`: every new difference explained or fixed.
   - Best play's search or the noise stage: `cargo test --release --test replay -- --ignored
     search_against_reference --nocapture` before and after (slow: split with `BAV_ONLY`/`BAV_SEEDS`),
     judged by how close each pick is to the best, not by which fixture flips; other changes run it on
     the fixtures whose Best play moved in the snapshot diff.
   - Without the fixtures and the history (a cloud session outside the data environment), prove values with tests that build the
     state in code and say in the PR which checks weren't run; they run here before merging.
5. **Review.** Spawn the `advisor-reviewer` agent on the change, with the commit message as you'd
   write it now, as claims to check (it hasn't seen how you got there); after its fixes, the
   message as it then stands.
   Check its claims in the code, apply what holds up, then run it once more on the fixes. Step 4's
   checks run once before the first review, except for a change that gets Haiku checkers (below):
   there the first review and its checkers run on the diff and the message while the base side
   runs, told the checks are still to come (nothing heavy of their own), then cargo test and clippy,
   then the rest of step 4, and a review after them judges their results with any fixes; after its
   fixes, cargo test, clippy and only the checks
   whose inputs the fixes changed (the diff or their snapshot says which); `cargo install` once, at
   the end. Skip only
   for changes that don't touch how advice is decided or valued. A change touching many places also
   gets 4–8 Haiku checkers with the first review (same agent, `model: haiku`, effort high), each with
   ONE bounded check and the files it may read (game fidelity, readers reached, determinism, edge
   cases, tests that fail without the change, docs and labels); findings need file:line, a failing
   scenario, severity, confidence and evidence, and each is verified before acting (D11).
6. **Record.** The commit message starts with the stage (`valuation: …`, `simulated player: …`,
   `moves tried: …`, `noise: …`; `refactor`/`docs` otherwise). Update `docs/design.md` when a stage,
   rule, register entry or known gap changed, and its "Where things stand" lines when the work moves
   on. Then commit and push.

**When the rules don't fit the fix.** First ask whether the fix brings the advice closer to the
question every piece of advice answers (`docs/design.md`, top: a choice is worth its chance to get
through, times the long-run value of what it leaves you). If so, it carries out the design. Only when
a correct fix makes a sentence of the stages, patterns or numbered rules untrue, quote it and say why
it can't stay true; no silent exception in code or docs. Then:
- **For now** (keeping it true needs work not there yet): name the bend in its known gap with the
  quoted sentence and what replaces it (a queue card), and label it in the output if it's a
  heuristic. No entry; the owner isn't asked.
- **For good** (the rule should change): widen or replace it in `docs/design.md`, explained by how it
  serves that question and which other situations it covers, and record it in `docs/decisions.md`
  (what, why, what would make us revisit). A rule only one case needs, or an exception, is rejected;
  a rule change without an entry doesn't count, and the reviewer flags it.

**What needs a decision.** A `docs/decisions.md` entry is needed only when a change makes a sentence
untrue in `docs/design.md`'s stages, patterns or numbered rules, in this workflow, or in a
project-wide choice (language, dependencies, scope): quote the sentence. With none, it's
`docs/design.md` work however large (carrying out a rule, a stage, a register value, a retire-list
item, a known gap). A change to an existing decision amends it in place, marked with the date. This
is the one definition; the reviewer and `docs/decisions.md` point here.

The owner approves only scope, new dependencies, what the advice should value in play, and this
workflow; a technical rule changed for good gets one line in the final report, in game terms.

**Example.** The simulated round spent a 3♠ Blue Seal in a Flush. Wrong: "keep Blue Seal cards in
hand while on pace" (named after the card on screen). Right: "cards that pay at the round's end while
held", a group the game defines (card.lua `get_end_of_round_effect`), so Gold cards were covered too.
