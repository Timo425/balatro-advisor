# Cloud sessions

A cloud session (Claude Code on the web or Codex) with this repo and the private
`Timo425/balatro-advisor-fixtures`, `Timo425/balatro-advisor-data` and `Timo425/balatro-game` works a
card as a local machine does, on about 4 vCPUs (a third of the main PC). Its first step is `bash
tools/cloud-setup.sh` (a session with several repos runs no repo hooks): it links the fixtures in
as `tests/fixtures/private`, copies the run data into `~/.local/share/balatro-advisor`, puts
`Balatro.exe` at Steam's path (CLAUDE.md, "Ground truth"), builds LuaJIT 2.0.5, installs the bot's native game and
puts the shared skills in the Claude, Codex and Antigravity skill directories. If discovery is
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
  it ends). A seed the VM's restart cuts replays from its start.
- **The game comes from `Timo425/balatro-game`**, private for good, never copied into another repo.
  Its `native-bot.tar.gz` is a snapshot of the main PC's native setup (LÖVE, Lovely, the patched mods,
  Profile 3): a chat there that patches a mod or changes the setup refreshes the archive and its
  `.sha256` in the same sitting (its README), or cloud runs stop matching the main PC's. A cloud
  session that patches one pushes the refreshed archive the same way (its own runs' logs and save left
  out) and queues a `Where: local` card for the main PC to install it.
- **Long checks run detached** (`setsid nohup <check> > <log> 2>&1 &`), split as CLAUDE.md's
  "Heavy jobs" says, a part sized at 1.5-3x the main PC's time (the first cloud snapshot took 1.5x, one run) (its `tools/checks.py --times`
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
- **Before sides are shared** (docs/workflow.md step 4): try `tools/kept.py get` before building a
  worktree of the base (a full snapshot is about 40 minutes here).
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
  leave the review as a file in `tests/fixtures/private/reviews/owed/`, marked `soon` or `later`
  (its README: which is which, and how a local chat does it), push it, and end the report with
  `Outside review: soon` or `later`, why and the file's name. The owner needs no prompt to carry.
  In the file: the cloud family, reviews done, exact revisions of both repos,
  intent, raw evidence paths, the author's model and effort (`echo $CLAUDE_EFFORT`; if empty, say
  so), each reviewer's own (ask for the same command in its brief) and the revision it read, and author usage. For Claude Code, sum the newest `*.jsonl` in
  `~/.claude/projects/<the checkout's folder>/` plus its `subagents/`: the author's work as one sum, each
  independent reviewer's own transcript as another. Count each message ID once. For each sum give
  the model, input, cache_read, cache_write_5m, cache_write_1h and output, or say the transcript
  was unavailable.
  The review here stands as Claude's: the local chat adds only the outside
  reviewers `fan-out-review` §0 still wants, verifies every finding and queues what holds.
- **One card per cloud session; claims work as on any machine** (queue header): read the queue on
  origin/main, claim with `tools/claim.py` (if it can't push, stop first: unclaimed cards stay
  free), edit `docs/queue.md` in your own commits. After pushing, leaving the owed review's
  file and releasing the claim, stop — don't start another card or ask for more work unless the owner asks.
- **Both repos push to main** (`git fetch`, rebase, `git push origin HEAD:main`), no PR, even if
  started on a branch. Anything that landed on a branch merges as "A cloud session's PR" says.
  The session's own `claude/*` branch may stay behind: a local chat's start deletes it once every
  commit is in main and the last is a day old (`tools/prune-branches.sh`). One with unmerged commits
  stays, so docs cite commits on main, never a branch's.
