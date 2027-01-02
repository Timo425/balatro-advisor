# Development

How the advisor is built, tested and checked against the game. The design itself (how the advice
decides, its known gaps) is [design.md](design.md); the decisions behind it are
[decisions.md](decisions.md).

## Layout

- `crates/core`: the engine (a port of the game's scoring and round rules), the simulated player
  and the advice; its tests are in `crates/core/tests`.
- `crates/cli`: the `balatro-advisor` command and the advisor window (`ui`).
- `mod/advisor-live`: the optional Lovely mod that writes the run's state twice a second.
- `data/game.json`: the joker, blind and tag numbers, generated from your own install (below).
- `tools/`: the bot (`botrun.py`), the parity tier's Lua side (`parity/`), screenshots of the
  window (`page_shot.py`) and the measuring scripts.

## Tests

`cargo test` runs the engine's tests (not `--release`: the test profile is optimised and keeps
overflow checks). The replay tests (a saved moment, the advice it should give) run on real runs,
which this repo never holds: they live in a private fixtures repo checked out at
`tests/fixtures/private`. Without it the replay tests have nothing to run and pass empty.

**Golden tests:** while `ui` runs, every hand you play is scored on the engine and logged
beside the score the game gave (`hands.jsonl`). `balatro-advisor hands` lists the mismatches
(`--history` pairs the saved history instead), and `hands --capture N --name NAME` saves one to
`tests/golden/`, which `cargo test` keeps checking. By hand: `score --hand 1,2,5 --golden name`
before playing, `golden set name <score the game showed>` after.

**Overrides:** `balatro-advisor overrides` reads the choices you made in a saved run (the
newest by default; `--run SEED`, `--runs N`), joker order included, and sets each beside the
advice on the state you made it from. Plays and discards are judged against Best play's pick (by
the advice's own measure), and shop, pack and skip-or-play choices by agreement only. It lists the
overrides worth capturing as replay fixtures, each with a ready command. `--count` only reads the
choices. Slow: `--only blind|shop`, `--limit N`.

**Parity tier:** the engine's steps checked against the game's own Lua, run headless from your
install with [LuaJIT](https://luajit.org/) and a stand-in for LÖVE (`tools/parity/`), on your saved
history: `BAV_PARITY_DIR=/tmp/before nice -n 19 cargo test --release --test parity -- --ignored
parity --nocapture` (about 5 minutes; the game's code is read from `Balatro.exe` in place, never
copied). Use the game's own LuaJIT, 2.0.5: `git clone --branch v2.0 --single-branch
https://github.com/LuaJIT/LuaJIT.git lj && cd lj && git checkout 0bf80b0 && make`, then
`BAV_LUAJIT=/absolute/path/to/lj/src/luajit`. The packaged 2.1 (`sudo apt install luajit`;
`winget install DEVCOM.LuaJIT`) runs too, with a warning: it orders a `pairs()` list anew at each
launch, so a pick the game makes from one (To Do List's hand) isn't the game's. Windows also needs
an `unzip.exe` on PATH (e.g. Git for Windows' `usr\bin`).

## Game data

`data/game.json` (joker/blind/tag numbers) is generated from a local install:
`unzip -p .../Balatro.exe game.lua > /tmp/game.lua && cargo run -- extract-data /tmp/game.lua`.

## The bot

`tools/botrun.py` plays whole runs with the advisor making every choice; the README's benchmark
comes from it. It drives the game through the BalatroBot mod on Lovely, and needs a game set up
for it (natively under LÖVE, through Steam, or on Windows: its docstring has the details). That
setup isn't packaged in this repo.

`--strategy agent` puts an LLM agent over the advisor (`tools/agent_play.py`, since 2026-12-18, an
experiment the owner asked for): one Mistral Vibe conversation a run decides blinds, shops and packs
from the advisor's options, with `balatro-advisor whatif` to test a plan, while the advisor still plays
every hand. `--agent-view game` shows the agent only what the game shows, its moves in a neutral order and no advisor to run, to measure what the advice's reading adds. Each decision, with the advisor's own pick beside it, goes to `bot/agent/<seed>.jsonl`;
the run's `agent` field in runs.jsonl counts its overrides and fallbacks. Whichever CLI plays, it can't open
this repo, its other checkouts, saved runs, the owner's notes or earlier chats (`HIDE`, `cli_session.HIDE_ALL`):
they name what happened on the benchmark's seeds. For Vibe and Claude Code the whole home folder and drives are
closed and only what it needs is opened (`CLOSED`); Antigravity and Codex still go by the list. The internet stays open to
it: the CLIs need it; every tool it uses besides commands is in the run's `agent/<run>.jsonl` (`tools`). Mistral Vibe needs the owner's
setup and the vault's `vibe_run.py` (`BAV_VIBE_RUN`): the main PC, or a Colab machine it sets up
(`tools/colab_run.py`). `--agent-cli claude` runs Claude Code in its place (`tools/cli_session.py`), on
both of those and in a Claude Code cloud session, on the session's own sign-in (`tools/cloud-setup.sh`
installs the sandbox's `bwrap`; since 2026-12-21; what a cited run leaves, `agent/<run>.jsonl` included, goes
where CLAUDE.md's "Cloud sessions" sends a bot run, and the vault note's row into the commit and the
queue's LLM card). It plays with `--game native` (the owner's choice after the game crashed under Proton
in the first agent run, 2026-12-18): no window; the agent's decisions show in its console output. A run
the game crashes out of keeps its record ("game crashed") and goes on with `--resume bot/shops/<run>`.

**The live check:** `tools/livecheck.py <state.jkr>` loads a saved shop or blind select into the real
game (native, no window) and lets the bot act on it, each call it made to the game printed with what it
changed; `--blinds N` plays on, `--add c_death` puts a card in first. Use it for a bot change that needs
the game's answer (a buy, a sale, cards selected), after `tools/botcheck.py`, which shows what the
bot would choose without the game: a natural run may never reach the spot. It says the action works, not
what it does to the win rate. Its output has a folder of its own, outside `runs.jsonl`, and the bot's
Profile 3 is put back afterwards; the game takes one bot at a time, so it stops when another plays.

`tools/bench_split.py` plays the benchmark batch on the main PC and two rented Colab machines at once: one list
of seeds, the longest first, each machine taking the next when it is free, each run home as it ends and a lost
one handed out again. `--pilot BAVANG15` plays a seed on every machine and compares the runs move by move;
`--status` shows where a batch stands; the same command resumes a cut one; `--drain-colab` beside a running batch lets
its Colab machines end their seeds and stops them, while this PC plays on (so does resuming it with `--colab none`). `--colab-only` starts no seed on
this PC. `--overnight` beside a running batch, before this PC sleeps, gives its machines the seeds left to play by themselves
(Claude's only end the seed they play); the runs come home once it is awake. `--agent-model
mistral-5-0-nano` has an LLM choose over the advice instead of the bot, a batch of its own (`llm-gold-...`)
that never counts as the bot's, on the high-RAM CPU machines unless `--colab` says otherwise. When the model can't be
reached (allowance, network), the seeds wait 15 minutes at a time and the batch stops after 8 such waits with no run
home; the same command goes on, failed seeds included. A `claude-...` model plays through Claude Code on the
plan of the chat that starts the batch, the same from start to end (a chat that names the other account is refused): a run in
play waits at 90% of the plan's 5-hour window for it to open again and then goes on; this PC starts seeds up to there,
a Colab machine only with room for a long seed of that model, both less half a seed for each in play beside it
(`RUN_TAKES`; Sonnet on Colab: up to 82%, 78% beside one, 74% beside two; waiting costs units), and in the window's last
hour with room only for what the seeds can still use before it opens again. A seed starts only while
the week has room before 97% for it and all in play (Sonnet, this PC alone: up to 95%); with room for none the batch stops.
It works from a worktree of the
batch's commit, never from the shared checkout. `tools/colab_run.py` is the single rented machine under it.

**What a full batch teaches, bot or LLM, is read by two chats.** Play a batch when the owner asks for one,
with `tools/bench_split.py` (its docstring first); `tools/botrun.py --bench`, this PC alone, only when they ask for that.
The main PC already backs up `~/.local/share/balatro-advisor/` (runs, reasons, leads) to its other disk, Proton Drive and
Google Drive: vault `Linux/Linux Mint/proton-drive-sync.md`.

1. The running chat answers single-run questions. Keep leads in
   `~/.local/share/balatro-advisor/split/<label>/leads.md` (create the folder for a direct run if needed),
   each written along with the answer it came from. Beside them, what the owner noticed, asked or disagreed with,
   gains too, in their words and with what is already known about it. Before the handoff read the owner's messages
   since the batch began (`t3_thread_read`, not memory: the chat gets compacted) and add what is missing.
   Record results only in the vault table and README, and once the batch is done cut the queue's `A new bot batch is due`
   (its last direction check; the owner's overview page shows it while it's there). Leave conclusions and cards to the analyst.
2. Before reporting a full batch, check the last lines of `tools/botrun.py --bench` or `tools/bench_split.py`.
   Both use `tools/bench_data.py` (`machine_records`, then `select_series`) across machines. For the exact label,
   each of BAVALL01–45 needs a latest non-void result ending in a win or game over without an analysis timeout.
   Check retries against the kept runs, including local replays of failed split attempts. Count each seed once.
   Resolve missing or broken results before publishing or handing off, even if all split tasks say `done`.
3. The running chat starts one fresh thread per completed batch (`t3_thread_launch`, Astra 6.3 high, or Neon xhigh
   on the Antigravity subscription if Astra is unavailable) and gives the owner its link. On resume, reuse that
   link if already started. Supply the exact labels, data paths and leads path without quoting any leads. Use this prompt:

   > Compare the whole batches. Write down your findings before reading the running chat's leads or conclusions.
   > Check the canonical 45 (three seeds on each of the 15 decks) and retries for each label. Read it whole: what ended the
   > runs, counted across decks, the commonest causes first. Three runs say nothing about one deck's strength, and one
   > seed's better or worse end is no evidence. BAVANG01–25 (Anaglyph Deck) is the benchmark before it: never mix their rows. Check the anomaly ticker against the kept runs, including
   > `not_followed` and model fallbacks. Examine gains and regressions. Count how many seeds had the opportunity
   > for each decision and compare choices only where screen, board and money match. Separate recurring decisions
   > from outcome variance. Say where the thinking time went: `analysis_minutes` in each run's record, and the
   > "a slow analysis" lines (over a minute each) in the split's logs, printed before the choice they belong to. Name the
   > slowest choices and what they share, and how many were already safe; compare times within one kind of machine only.
   > Then read the leads, reconcile them with your findings and recommend which existing
   > cards to extend, promote or deprioritize and which new cards are worth adding. Save that as a report in
   > `~/.local/share/balatro-advisor/reviews/`, with a line on what became of each point the owner raised. Then, without being asked, have it reviewed by the `fan-out-review`
   > skill: §0's author's chat, by the two model families that didn't write it. Correct what holds and record the scorecard as kind
   > `analysis`. If no outside reviewer can run, leave an owed file (CLAUDE.md, "Review the crucial steps").
   > Then write the cards yourself, by the queue's "Which follow-up gets a card": add to the cards there are, park the
   > new ones for the next direction check without asking which, and tell the owner in a line each what you parked and why.

   The analyst's counting and ranking procedure is “How a batch is read” in the vault's
   `Arvutimängud/Balatro/advisor-bot-benchmark.md`. Pass just that section for the first look, without batch commentary.

`tools/money_ledger.py --bench bench-gold-<commit>` says where the bot's money comes from and goes against
the owner's runs, kind by kind, up to its first shop of each ante; with `--against <label>` against another
batch, with a seed or `--run <folder>` one run round by round. It reads saves only (half a minute a batch).

**Benchmark dashboard:** main-local `tools/botrun.py --bench` and `tools/bench_split.py` start a separate,
read-only loopback sidecar by default; `tools/colab_run.py` starts one when a benchmark record is pulled home.
`--no-dash` opts out, and `--dash-port N` chooses the preferred port (a busy port falls back to an ephemeral
one). Per-attempt and remote commands set `BAV_DASH_AUTO=0` (so older pinned commits need no new flag); pilots do not auto-start. The clickable URL is
printed only to terminal stdout, never through `split.log` or batch metadata. Its first `/?token=...` visit
sets an HttpOnly, `SameSite=Strict` cookie named for the actual bound port and redirects to `/`, so reloads,
static files and `/api/data` need no second token. `tools/bench_dash.py list` prints running URLs;
`tools/bench_dash.py stop --label LABEL` signals only the verified dashboard PID.

Attach to an already-running or finished batch without changing it:

```sh
tools/bench_dash.py attach --split ~/.local/share/balatro-advisor/split/LABEL
tools/bench_dash.py attach --label bench-gold-COMMIT --baseline SAVED_LABEL
tools/bench_dash.py attach --label LABEL --directory /path/to/bot --baseline none
```

One URL is enough: the page finds the finished runs on disk itself (the newest of the bot and of each model at
each setting that has the whole bench, under the same settings and after the documented comparison breaks) and calls them by short name, Bot or Nano. "Compare with" picks the one that colours the Seed board and
fills Head-to-head; the buttons in the chart's legend draw any of them as ghost lines, Bot always grey. The
browser remembers both. `--baseline LABEL` adds one more run by its exact label and shows it first (an older bot,
another setting), `none` hides them all. The token is shared and lasting, and a new dashboard takes the port from
one whose batch has ended, so a bookmark goes on to the next batch. A second batch at the same time, or
`--baseline` for a batch already on show, gets another port. Runtime state is under
`~/.cache/balatro-advisor-dash` (directory `0700`, token `0600`), outside the batch and hidden from agents.
The dashboard has no third-party Python or browser dependencies and never writes batch data.

Charts use additive structured `progress` records first: `bot/shops/<run>/progress.jsonl` while live and the
run's final `progress` array in `runs.jsonl`/split result JSON. Old `-v` stdout is a labelled fallback with
coverage reported; action logs are never treated as win-chance series, and unavailable metrics say so. A
remote active worker exposes heartbeat/staleness only until its files come home. In a split a
wait for the plan's limit on this PC shows as a pause (on the seed and in the ticker), a Colab machine's once its
log is home. On this PC 20 minutes without a word are a stall: a hang or, rarely, a very slow analysis; a direct
`botrun --bench` has no log to read, so there a wait shows as a stall too. Spend uses per-turn notional
USD when reported, then tokens, otherwise an explicitly approximate shared Mistral account-window EUR delta
(overlapping runs are never summed); the card is hidden when no honest metric exists.

## Before sides already run

`tools/kept.py get <commit> snapshot <new folder>` copies a check's output at that commit from a run
some machine already did, and names what is still to run; `keep` adds yours, `list` shows what there
is (docs/workflow.md step 4). The copies are in the fixtures repo's `kept/`, dropped from the tree after 3 days.

## Finding saved games

`tools/find_saves.py` finds the saves that hold a situation: `tools/find_saves.py bl_hook
owned:j_blueprint,owned:j_brainstorm` is The Hook this ante with a copy joker you own. It reads the
live page's history, every bot folder (`bot/shops/`, `bot-*/shops/`: other PCs, Colab) and the
private fixtures, with the
checks' own terms (`BAV_HOLDS`) plus where a key must be, and reports states and seeds for each
folder, whose choices they are (a bot folder's inferred from its run records, the doubtful ones
named) and, whatever it found, what it couldn't read or left out (a test's `capture/`, `state.jkr`). `--copy-to <new folder>` hands a few a
seed to the history or shop check and prints the commands. The first search reads every save (20
seconds on 4 cores for 15,600), later ones only what's new. Its docstring has the rest.

## Working rules

Most of the code is written by AI coding agents. Their rules are `CLAUDE.md` (`GEMINI.md`
includes it; `AGENTS.md` points to it) and [workflow.md](workflow.md); the work queue is
[queue.md](queue.md).
