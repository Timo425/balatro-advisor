# Refining the advice (required workflow)

For queued work, check `Where:` and any `Who:` before claiming the card
([Taking a card](queue.md#taking-a-card)). A model preference applies only to that card.

Before changing what the advice says, read in `docs/design.md`: the question, the four stages, the
patterns and rules, the retire list, what strong play does, "Where things stand" and the gaps your card
names. The assumption register is a lookup table for the values your change touches; look the rest up as
you meet it. Every change to how the advice decides or values things follows these steps, in order:

1. **Capture.** When the owner says a suggestion is wrong, save that state as a replay fixture before
   touching code: `tests/fixtures/private/<name>.json` = `{"note", "state": <balatro-advisor state
   --json>, "expect": {...}}`, committed in the fixtures repo (D18). Keys of `expect`:
   - Best play: `best_action`, `best_hand`, `best_use_first`, `best_size`, `best_not_cards`: [..],
     `best_not_played`: [..], `best_played`: [..] (label, or `"#n"`: nth from left), `best_jokers_beside`:
     ["A", "B"] (its jokers put A directly left of B);
   - options: `top_option`, `above`: ["A", "B"], `rank_above`: ["A", "B"] (by value, not tie-band order),
     `share_below`: {"Joker": x}, `sells`: {"j_key": "Joker"}, `sells_not`, `can_pay` / `cannot_pay`: [labels];
   - `top_hand`, `run_hand` (the hand the planets ahead go to), `skip_verdict` ("play", "skip", "close" or
     "not modelled", or a list any of which holds).

   When a known gap stops a fix meeting an expectation, narrow `expect` to what holds and move the rest to
   `"pending_expect"` with `"pending_gap": "gap N"` (the gap names the fixture; the note says why). The
   replay test fails once it holds, so the fix closing the gap restores it (D14).
2. **Diagnose before fixing.**
   - *Find out why* by reading the code and simulating the state (`whatif`, scratch programs), not by
     guessing. Name the stage that failed.
   - *Was it worked on before?* `git log --oneline | grep -i '<stage>'` (older commits than d8c27ef have no
     prefix: read the recent log too); if it was fixed before, change how the stage works for every case
     instead of adding a rule. Search the mechanic's own words too (eternal, rental, a joker's or boss's
     name): `git log -i --grep`, `docs/queue.md`, the gaps, `docs/design-history.md` (tried and dropped),
     `docs/design-2026-12-25.md`, `ls tests/fixtures/private | grep -i`. Name what turns up only where it
     changes the diagnosis, in one line.
   - *What can the fix be worth at most,* said before building it: how often the situation comes up in the
     saved games it is about ("Which saved data serves what"; states and seeds, of how many of their kind,
     by `tools/find_saves.py`; shop rankings only from finished analyses, `pending` empty: at `--budget small`
     most shops answer before packs, rerolls and tarots are valued), and how far the pick, the chance or a
     run's money can move there, a small lean that repeats every shop counted over the run (measured, or "not
     measured" and why). When that is small and the owner hasn't rated the gap high or
     above, record it in the gap, tell the owner in one line and take the next card (D21). Fixing forward what a
     review found in committed work is weighed the same way, against reverting, before building it. A rating the owner gave unsure ("not sure i
     understood", `docs/owner-view.md`) doesn't close a gap: ask them first, one question in game terms, what
     they'd see and what it changes.
3. **Fix the stage, generally.** Ask what the case is an example of and where the game (or the simulation)
   already defines that group. A fix that only makes sense for one joker, suit, hand or card is the wrong
   fix. New hand-set numbers go in the register.
4. **Prove it**, in two tiers (D12); bot runs only as CLAUDE.md's "Test a card by what it changes" says.
   Always:
   - **Tests:** `cargo test` (not `--release`: the test profile keeps overflow checks, D13) exits 0 (check
     the exit status), replay fixtures included; `cargo clippy --release --all-targets` has no warnings from
     your change.
   - **Snapshot diff,** first and on every fixture: `BAV_SNAPSHOT_DIR=/tmp/before cargo test --release --test
     replay -- --ignored snapshot` before; after, the `cargo test` above run with
     `BAV_SNAPSHOT_DIR=/tmp/after`; `diff -r`. A pure restructuring leaves it unchanged; a behaviour change
     explains every difference.
   - **A before side may already exist:** pull the fixtures, then `tools/kept.py get <base> snapshot
     /tmp/before` copies what another chat ran on the same code and names what is still to run (`shop_picks`
     too, `--for` your list of states; for `history_picks` run `get` again `--for` your after side's picks).
     Where it warns that a shop side is from another version of `shop_picks.rs`, run that side yourself.
     A before side you do run: `tools/kept.py keep` and push as soon as it's done. Your after sides the same
     way once their code is pushed.
   - **History check:** `tests/history_picks.rs` before (in a `git worktree` of the base, started while you
     work) and after, then `history_judge` in `tests/history.rs` (each moved pick against the old one, the
     oracle playing on, at two seeds, a verdict where both give it: H91, H114; on a pick that uses a consumable on
     cards even that can be luck: read more seeds before leaning on it). Explain or fix every WORSE,
     unclear, ? and LOST pick. The judge shares the valuation and engine: a change to those half judges
     itself, so say so.
     - *Which states:* those the change can reach, told by what its code does and widened to every kind of
       state the snapshot moved, a kind taken as the quick pass plays it: into the round's later draws and
       the ante's blinds ahead (`tests/common/filter.rs`). Drawn face-down cards:
       `BAV_HOLDS=face_down,bl_house,bl_wheel,bl_fish,bl_mark`; a boss's rule `bl_<its key>` (`boss`: only
       code about the blind being played); a joker by its key; `hand:N` a big hand; `BAV_ONLY=a,b` by name. A
       rare kind over the whole history with `BAV_SAMPLE=0` (past an hour, say so first).
     - *In full* (350 saved states, 15-30 min a side) when every state's analysis runs through the change
       (how the valuation, the engine, the simulated player or the search work for every board, not for one kind
       of card or blind), and every fourth check, once the last three ran filtered: that one's before runs, today, in a
       worktree of the last full one's commit, so it also catches the picks the filters since left out
       (explain those moved outside them; up to an hour a side, and the judge).
     - *Skipped,* saying why, when the change can't reach Best play's quick pass in a blind (it counts no
       shops: tell by what the quick pass runs, not by the file), unless the snapshot moves a Best play pick.
     - The commit message has a line of its own: `History-check: full`, `History-check: BAV_HOLDS=face_down
       (5 in a blind)` or `History-check: skipped`. `tools/status.py` counts them.
   - **Shop check,** for a change that can move a shop's top pick: `shop_picks` on each side, on the states
     the change can reach, told as the history check's (open packs too: the ranking runs on them, and the
     default 144 judge shops hold none: `BAV_SHOP_STATES` for others), then
     `shop_judge` on the moved picks (commands in gap 17), every WORSE or unclear pick explained or fixed. A
     line of its own: `Shop-check: 144 shops, 3 moved (0 worse)` or `Shop-check: skipped (why)`.
   - **Measure once.** Before sides run on the base while you work; after sides once, on the code you mean to
     commit, after the first review's fixes (step 5).
     - *Something tried on top, not yet kept,* is probed on the fixtures it's meant for; once kept it's a
       later fix.
     - *After every later fix:* cargo test (its snapshot diffed against the last one's) and clippy; a check,
       the shop judge included, reruns only on the states the fix reaches, told by its code and that diff. A
       run it can't reach stands, its commit named in the check line.
     - *A path the change alters that no check ran on* is run on the states that reach it, however few
       (`tools/find_saves.py`; "none saved" names what it searched). A claim past what the change is
       committed for that no run measured is written as not measured.
     - *A rebase onto commits that touch code yours touches or calls:* cargo test, clippy and the snapshot
       both sides on the new base, your snapshot moves compared with the old base's. The history and shop
       checks rerun both sides there only on the states your change moved on the old base and those where the
       snapshot shows it moving a different pick or a value past its tie margin (numbers a shared change
       shifts everywhere don't count). The rest stand, the check line naming both bases; a pick only the two
       changes together move is left to the next full history check. A run is never cut for a rebase: it
       finishes on its base first. *Onto other commits:* the snapshot diff as after a fix.
     - Checks refuse a test program older than the code (run them through `cargo test`). `tools/checks.py
       <after folders>` names runs on other code and what changed since: a question, not a rerun order.
   - **The advice's time:** `tools/timing.py --old <the base's build> --new <yours>` (about 10 minutes; `cargo
     build --release` in both). Inside its limit, nothing to say. Over it, the commit says what the time buys,
     with the evidence there is (picks judged better, a fixture restored, or an effect past what the judges
     see, named as that), or it's fixed or dropped. The commit names the machine (`hostname`), the load, each group's totals in seconds, and whether the card crosses the
     machine's ceiling (`tools/timing-states.txt`, printed as its budget), which judges no card: the queue's
     direction check reads it. States the set doesn't hold (face-down cards, a big hand) are timed too,
     `--slow` or your own list (D21). For performance work use the shared `optimize-performance` skill:
     profile before editing, preserve depth and outputs, record costs and how to reproduce them on the card;
     `--states tools/timing-hook.txt` or `tools/timing-leaf.txt` for those paths only (minutes a save). The
     live page's deadline and stopped passes are in `tools/status.py`.

   Where it applies:
   - *Simulated player or simulated game* (the engine, what a round simulates): `cargo test --release --test
     player -- --ignored --nocapture` before and after: win rates (explain every board that gets worse) and
     the gap to the oracle on the boards touched (D9; after a change to the game only the gap judges the
     player).
   - *Something remembered between decisions, hands or threads* (`known.rs`, `engine/floors.rs`): the same build many times at once on
     one save, `tools/repeat.py` (5-10 min): one outcome. A value left for another decision can move some runs only, which a
     snapshot run once misses (H136).
   - *Engine* (`engine/`) or a `Board` step a simulated round plays on (`after_hand`, `discard`,
     `at_blind_set`), and after a game update: the parity tier (D17), `BAV_PARITY_DIR=/tmp/before nice -n 19
     cargo test --release --test parity -- --ignored parity --nocapture` (~15 min) before and after, then
     `diff` the two `summary.txt`: every new difference explained or fixed.
   - *Best play's search or the noise stage:* `cargo test --release --test replay -- --ignored
     search_against_reference --nocapture` before and after (slow: split with `BAV_ONLY`/`BAV_SEEDS`), judged
     by how close each pick is to the best, not by which fixture flips; other changes run it on the fixtures
     whose Best play moved in the snapshot diff.
   - *Without the fixtures and the history* (a cloud session outside the data environment): prove values with
     tests that build the state in code and say in the PR which checks weren't run; they run here before
     merging.
5. **Review.** Spawn a fresh `advisor-reviewer` (in Codex or Antigravity, a native agent told to read
   `.claude/agents/advisor-reviewer.md` and act as it) on the change, with the commit message as you'd write
   it now, as claims to check: it hasn't seen how you got there. Skip only for changes that don't touch how
   advice is decided or valued.
   - *The first* reads the diff, the message and the original card at its revision (or the owner's request),
     for its scope question, before step 4's after sides, told the checks are still to come (nothing heavy of
     its own). It decides whether narrow checkers are needed, writes their checks, starts them and verifies
     what they find.
   - *Check its claims in the code,* the checker findings it dropped included, and apply what holds up.
   - *The second,* a new agent (not a message to the first), reads the fixes, the message as it then stands
     and the raw outputs' paths (each check's folder or log, `tools/timing.py`'s and `tools/checks.py`'s
     printout), not a summary of them; it starts checkers only for the message's counts and verdicts.
   - *You start only the reviewer,* and as `advisor-checker` (in Codex or Antigravity, as the reviewer's file says) the checks it lists as not run. Return raw results
     to it if it can resume, otherwise verify them yourself (D11).
   - *Code changed after the last review,* the task-end one included, gets one more fresh `advisor-reviewer`
     before the push, on the diff since the revision that review read, with what each change answers; then
     only its own findings are fixed, each with its test, and the report says so. Docs and message fixes don't
     need it.
   - Both rounds stay local to the host; the task-end fan-out is the cross-provider review. `cargo install`
     once, at the end.
6. **Record.** The commit message starts with the stage (`valuation: …`, `simulated player: …`, `moves
   tried: …`, `noise: …`; `refactor`/`docs` otherwise). Update `docs/design.md` when a stage, rule, register
   entry or known gap changed, and its "Where things stand" when the work moves on. It says what is true now:
   rewrite the sentence your change made untrue instead of adding one beside it. How it was found, the counts
   and what was tried go to `docs/design-history.md` under the next H number: its line in that file's index,
   its conclusion and link in the gap. What no later change will need stays in the commit message. Then commit
   and push.

**When the rules don't fit the fix.** First ask whether the fix brings the advice closer to the question
every piece of advice answers (`docs/design.md`, top). If so, it carries out the design. Only when a correct
fix makes a sentence of the stages, patterns or numbered rules untrue, quote it and say why it can't stay
true; no silent exception in code or docs. Then:
- **For now** (keeping it true needs work not there yet): name the bend in its known gap with the quoted
  sentence and what replaces it (a queue card), and label it in the output if it's a heuristic. No entry; the
  owner isn't asked.
- **For good:** widen or replace the rule in `docs/design.md`, explained by how it serves that question and
  which other situations it covers, and record it in `docs/decisions.md` (what, why, what would make us
  revisit). A rule only one case needs, or an exception, is rejected; a rule change without an entry doesn't
  count, and the reviewer flags it.

**What needs a decision.** A `docs/decisions.md` entry is needed only when a change makes a sentence untrue in
`docs/design.md`'s stages, patterns or numbered rules, in this workflow, or in a project-wide choice
(language, dependencies, scope): quote the sentence. With none, it's `docs/design.md` work however large. A
change to an existing decision amends it in place, dated. This is the one definition; the reviewer and
`docs/decisions.md` point here.

The owner approves only scope, new dependencies, what the advice should value in play, and this workflow; a
technical rule changed for good gets one line in the final report, in game terms.

**Example.** The simulated round spent a 3♠ Blue Seal in a Flush. Wrong: "keep Blue Seal cards in hand while on
pace" (named after the card on screen). Right: "cards that pay at the round's end while held", a group the game
defines (card.lua `get_end_of_round_effect`), so Gold cards were covered too.
