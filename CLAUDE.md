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
- **The bot's game runs one of three ways**, `tools/botrun.py --game`: `steam` (the main PC's
  default, through Steam and Proton, bot.sh start first), `native` (no Steam, Proton or window;
  the WSL laptop's default, and on the main PC beside WoW or another Proton game), `windows` (the
  Windows laptop). A card or the owner naming one ("native mode", "headless") means that flag;
  everything else (`--deadline`, `--restart-game`, `BALATROBOT_MINIMIZED`) is a setting on one of
  them. Its docstring has the rest; runs.jsonl's `game` says which ran (since 2026-12-03).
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
  exactly, pushed with its fixtures. A local chat about to pick a card from the queue (asked for
  the next card, or going on after one) first pulls `tests/fixtures/private` and takes the results
  waiting there, as a claim: `git rm` the file, commit and push; only if that push goes through
  does it apply the edits (from `git show HEAD~1:<file>`), by the queue's rules. Any other chat
  leaves them: the startup hook's line about them is a report, so they reach the chat that works
  the queue.
- **Both repos push to main** (`git fetch`, rebase, `git push origin HEAD:main`), with no PR, also
  when the session was started on a branch of its own. Work that landed on another branch
  anyway is merged as "A cloud session's PR" says.

## Refining the advice (required workflow)

This section (steps 1-6, "When the rules don't fit the fix", "What needs a decision", the
Example) is `docs/workflow.md`, imported below: "CLAUDE.md step N" or those headings anywhere mean
it, and a rule about changing the advice goes there. It's its own file so Antigravity, which reads
a rule file only up to 24,000 bytes, gets it whole: `AGENTS.md` includes it as `GEMINI.md`
includes this file.

@docs/workflow.md
