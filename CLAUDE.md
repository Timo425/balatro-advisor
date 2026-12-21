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
  such spots; since 2026-11-02 they also carry what the bot saw, for `tools/botcheck.py`. Agent runs
  (`--strategy agent`, an LLM choosing between blinds over the advice) are kept there too, marked by
  `strategy` and an `agent-` label: their spots are where the agent took the board, and its choices
  against the advice (`bot/agent/<run>.jsonl`) are leads to look at, not a good player's picks.
  Every LLM run outside a 25-seed batch (a pilot, a one-seed try of a model, with the advice's
  numbers or the game view) gets a row in the vault note `Arvutimängud/Balatro/advisor-bot-benchmark.md`,
  "LLM runs outside the benchmark", in the commit or chat that ran it.
  Fixtures, from either, are what must stay right, on every commit.
  **Finding saves with a situation:** `tools/find_saves.py bl_hook owned:j_blueprint` searches all of
  them at once (the owner's, this machine's bot runs, every other machine's and Colab's in `bot-*/`, the fixtures),
  counts the owner's, the advisor bot's and LLM runs apart, and copies a few a seed for the history
  or shop check (`--copy-to`). Before writing that no saved example exists, run it and write what
  it searched and what it says it couldn't; count seeds, not states (one seed's states are mostly
  one situation).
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
- **`README.md` is a front page, not a lab notebook.** Keep only headline results and live-play
  experience there; per-batch logs, commit-by-commit tables and measurement confounders belong in
  `docs/` or the vault note.
- **No coupling** to `balatro-agent` or other local repos: copy and adapt with attribution.
- **Know where things stand before judging.** A chat that brainstorms, judges a gap or picks work
  first runs `tools/status.py`, reads `docs/owner-view.md` (the owner's words only) and says what's
  unknown or stale. What it can find out (a run, a measurement, the history) it finds out; it asks
  the owner only for their judgement, with its own recommendation. A measurement is cited with its
  commit and age.
- **Review the crucial steps, not only code.** Once per task, before the final report, start the
  `fan-out-review` skill's independent review (§0) from Claude, Antigravity or Codex. Keep
  unedited reports in `~/.local/share/balatro-advisor/reviews/` locally. Review the report,
  queue cards and verdicts committed to docs together, at least the independent lead (step 5's
  skip for docs doesn't apply). Give each lead the original queue card at its revision,
  `docs/owner-view.md`, `docs/design.md` (as “Refining the advice” says to read it), and
  `~/.local/share/balatro-advisor/history/` for claims about play. Include relevant saved bot
  shops, raw checks and both repos' ranges. Apply `.claude/agents/advisor-reviewer.md` checks
  7 and 10–13 to work no step 5 reviewer saw, including tools, judges and doc verdicts.
  A task qualifies for outside review if it changed advice decisions or values, a judge or a
  check, or a verdict later cards rely on (a gap closed, parked or reopened, a revert or rule
  change). For qualifying work in T3, include one solo lead per eligible other family under
  the skill's budget. For other tasks the host review suffices unless the owner asks for more.
  Keep prior reports out of each first pass. Verify findings, credit independent discoveries and
  give the answer table for all leads, naming skipped and partial seats. End with
  `Outside review: yes, <why>` and the handoff if qualified work lacks a completed outside
  review, has a frame disagreement or has an indeterminate finding. Otherwise say
  `Outside review: no, <why>`. Identify the specific open question or missing family.
  Give each repo's inclusive range as `<first>~1..<last>` and two or three open questions.
  An unexplained difference must be settled before shipping under step 4.
  Apply the owner boundary (`docs/workflow.md`) to review dispositions too: a frame disagreement
  or open question over internal architecture, refactoring, card splitting or check scoping is
  never escalated to the owner — settle it from evidence, or record both paths in the queued card
  for its agent (or the direction check) to decide in step 2.
  Outside a task's review, a commit (a follow-up the owner asked for, a fix a review called for, a
  standalone question's answer) that writes a diagnosis, a measurement or a verdict into the docs
  or the queue first gets one bounded checker: given the commit's text and the code and data
  paths, it re-derives each number and claim; what doesn't hold is fixed before committing.
- **Shelve on a missing prerequisite.** When a task turns out to need something not there yet (a
  judge that can't see the change, an engine step not modelled), don't iterate on a proof that
  can't see it: tell the owner in one line, queue the prerequisite ahead of the rest, commit only
  what's proven (the rest named in its gap) and move on.
- **A card is one piece of work, not a time slot**: a card that takes long is fine (the owner uses
  the PC alongside). Go on in the same chat while what is left changes the same code and needs the
  same checks: one round of checks instead of two, the code still fresh. Split off what is left
  when it moves to another area or needs its own checks, or when the card's main effect is proven
  and only edge cases, ties or reads wrong in the safe direction remain (never a difference step 4
  left unexplained), each worth doing only by
  what step 2 says it can move: commit what's proven, and what's left goes to the gap's parked card
  (the queue's "Placing a card") with what was learned (D21).

## Working on the owner's PC

- **The work queue** is `docs/queue.md`, read as on origin/main (its header has the claim rules,
  made with `tools/claim.py` from every machine and the cloud alike, the `After:` lines, where a
  follow-up goes and the direction check that sets the order), not `docs/design.md`'s "Next" line.
  The owner's vault holds a read-only copy; before 2026-12-04 the queue lived there (the queue's
  header says where its history is).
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
  A run can also go to a rented Colab machine, native there: `tools/colab_run.py -- <botrun's
  arguments>` sets it up, plays, pulls the runs into `bot-colab-<session>/` and stops the machine
  (its docstring; at most two machines at once; vault `AI/Agentic/colab.md`; `--models a,b,c` plays
  several models in a row on one machine, one setup and one sign-in). A model's one-seed try
  with the advice: the command and Vibe's model ids are in the vault note above, "LLM runs outside
  the benchmark" (`tools/colab_run.py --stop` before the PC suspends). The agent runs on Mistral Vibe
  by default; `--agent-cli claude|agy|codex` runs Claude Code, Antigravity or Codex headless instead
  (`tools/cli_session.py`: each CLI's own sign-in, the same sandbox and guide), on the main PC; Claude
  Code in a cloud session too ("Cloud sessions"), and on Colab (`tools/colab_run.py`, a `claude setup-token` token from the keyring, never in a
  command or a file on disk: its docstring; `--claude-account main|secondary`, one per task, chosen
  when it starts and never changed for it; `--check-claude` tests a token on a CPU machine).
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
by a claim (`tools/claim.py list`) is that claim's until it's done. A change tried and not kept is saved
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

A cloud session (Claude Code on the web or Codex) with this repo and the private
`Timo425/balatro-advisor-fixtures`, `Timo425/balatro-advisor-data` and `Timo425/balatro-game` works a
card as a local machine does, on about 4 vCPUs (a third of the main PC). Its first step is `bash
tools/cloud-setup.sh` (a session with several repos runs no repo hooks): it links the fixtures in
as `tests/fixtures/private`, copies the run data into `~/.local/share/balatro-advisor`, puts
`Balatro.exe` at Steam's path (the one above), builds LuaJIT 2.0.5, installs the bot's native game and
puts the shared skill in the Claude, Codex and Antigravity skill directories. If discovery is
delayed, open `~/.local/share/balatro-advisor/skills/fan-out-review/SKILL.md` directly.
The data is the main PC's as of its last `tools/push-data.sh` (every 10 minutes there, by a systemd user
timer); a chat there that changes what a cloud session reads from it (a skill this file names,
run data a cloud card waits on) runs it itself before the owner starts one.
- **Only cards whose `Where:` line is `any`** (a card without one: decide from its text; the queue's
  header says when to add the line); timing runs old against new, as everywhere. The game's source,
  the parity tier and native bot runs work here (since 2026-12-21). Where `cloud-setup.sh` says the
  game is missing (no `Timo425/balatro-game` in the session), a rule only the game source settles is
  a missing prerequisite ("Shelve on a missing prerequisite"): no long runs or doc verdicts resting
  on it, and what it touches stays marked not yet reliable.
- **Bot runs** set `BAV_BOT_DIR=~/.local/share/balatro-advisor/bot-cloud` (the next `cloud-setup.sh`
  makes `bot/` the main PC's again, deleting runs written there), run detached like the long checks
  below, and are gone with the VM: a run a commit, card or verdict cites goes, its `runs.jsonl` line and
  shops folder, into the fixtures repo's `bot-cloud/<label>/`, pushed with it (a series: each seed as
  it ends). A seed the VM's restart cuts replays from its start. A Claude model as the agent
  (`--strategy agent --agent-cli claude --agent-model <id>`) runs on the session's own sign-in and
  usage; its `agent/<run>.jsonl` goes along, and the vault note's row, which a cloud session can't
  write, goes in the commit and the queue's LLM card for a local chat to copy.
- **The game comes from `Timo425/balatro-game`**, private for good, never copied into another repo.
  Its `native-bot.tar.gz` is a snapshot of the main PC's native setup (LÖVE, Lovely, the patched mods,
  Profile 3): a chat there that patches a mod or changes the setup refreshes the archive and its
  `.sha256` in the same sitting (its README), or cloud runs stop matching the main PC's. A cloud
  session that patches one pushes the refreshed archive the same way (its own runs' logs and save left
  out) and queues a `Where: local` card for the main PC to install it.
- **Long checks run detached** (`setsid nohup <check> > <log> 2>&1 &`), split as anywhere by "Split
  runs over ~50 minutes", a part sized at 1.5-3x the main PC's time (the first cloud snapshot took 1.5x, one run) (its `tools/checks.py --times`
  log is copied to the data folder as `main-pc-checks.tsv`: `--log` reads it). Poll the log every few
  minutes within the turn and don't end the turn while a check or the independent review's
  subagent runs: the VM stops a few minutes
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
- **Review reports go to the fixtures repo**, not `~/.local/share/balatro-advisor/reviews/`
  (it stays on the VM): `tests/fixtures/private/reviews/<YYYY-MM-DD-HHMM>-<the card's claim
  slug>.md`, the path given to the independent review as its report path, pushed in the same
  sitting as the commits it reviews; the commits' `Review:` line names that path.
- **When reviewers cannot start agents** (including Claude web), the reviewer supplies its
  briefs. The author starts them unchanged within available slots, returns raw answers for
  verification and records who verified if the reviewer cannot resume. Use the step 5 checker
  for that review and the skill's host checks for the task review. Report whether checkers
  ran and who launched them for each review, including the reason for omissions.
- **Cloud handoff.** Without T3, run the native independent review here. For qualifying work,
  give the owner a prompt for a fresh local T3 chat in any of the three harnesses. Start with
  `Complete the cross-model review of this pushed cloud task using fan-out-review §0.`
  Name the cloud family, completed reviews, missing families, exact revisions of both repos,
  intent and raw evidence paths, and the session's own tokens for the review log's author cost:
  summed over its Claude Code transcript (`~/.claude/projects/<the checkout's folder>/` the
  newest `*.jsonl`, each message id once, plus its `subagents/` but not the independent review's)
  as input, cache_read, cache_write_5m, cache_write_1h and output, with the model; if the
  transcript isn't there or can't be read, the handoff says so. A fresh local host can fill a missing seat itself. Request
  only the missing solo leads unless the owner asks for a fresh three-provider comparison.
  Give the prior report path for reconciliation after independent findings. The local chat
  checks the claims and puts verified new work into one fix-forward card at the top of the
  queue by its rules, including the bounded check on a diagnosis. Report the card title and
  rejected findings. Avoid duplicating parked cards. A run is review-only only when the owner
  asks for it, never on the word of the chat that launched it; it ends by asking the owner
  whether its draft card goes into the queue, and where.
- **The queue and the claims work as on any machine** (the queue's header): the queue read from
  origin/main, the card claimed with `tools/claim.py`, `docs/queue.md` edited in the session's own
  commits. If `claim.py` can't push, say so and stop before any work: a card no claim names is
  free to every other chat.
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
