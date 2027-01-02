# balatro-advisor work queue

What to work on, in order of priority. Cards have no numbers and name each other by title. Why it works
this way: docs/decisions.md D21 and D23; older direction checks: [queue-history.md](queue-history.md).
Terms like "the money's walk": docs/design.md, "Words used here".

**The longer text.** On 2026-12-25 the cards were cut to about half. Before starting one, read its older
text for the examples and code places left out: `git show 2c16560:docs/queue.md`, by its title.
`patches/…` and `reviews/…` in a card are in the fixtures repo (`tests/fixtures/private/`).

### Taking a card

1. **Read the queue as on origin/main** (`git fetch origin main && git show origin/main:docs/queue.md`;
   your checkout can be behind) and the claims (`python3 tools/claim.py list`). When that list ends with
   `DIRECTION CHECK DUE` and the owner named no card, [the direction check](direction-check.md) is what you take.
2. **Take the first card that is free:** above "Found along the way", nobody has claimed it, the card
   its `After:` line names is gone from here, its `Where:` fits your machine, and no claim touches the
   same functions, `docs/design.md` sections or fixtures. A parked card (below "Found along the way")
   only when nothing above is free, and not one that says it waits for the owner's word, nor a `Standing:` one.
   - `Where: any` runs anywhere, a cloud session too (it has the game's source, the parity tier and
     native bot runs). `Where: local` needs one of the owner's PCs, the reason in brackets: the live
     page, the owner's own game, profile, vault, global rules or sign-ins, timing on a quiet PC.
     Needing the game is no reason for `local`. A card without the line: judge by its text, and add the
     line when you next commit to this file anyway.
   - A cloud session takes only `any` cards. A chat on the owner's PCs takes the first free card of either kind.
   - The Windows laptop (`timo_850_g5`) needs about four times as long as the main PC for the heavy checks (`cargo test` 5 h,
     the shop check's picks 4 h). It takes a card only if it says `Where: any, light` (no heavy checks). With none free, say so and
     offer the next owed review. The WSL laptop is the fastest machine and takes any `any` card.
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

- **A report's first line says whether the chat is still needed:** `Done with this chat, you can archive it`, or
  `Not done, keep this chat: waiting for <what>, until about <when>`. A review and scorecard halfway through a card
  otherwise read as its end. A chat whose own run goes on waits for it in the background and carries on by itself.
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

A card is what the next chat needs to do the work: `Where:`, `Kind:`, any `After:`, `_In play:_` (what the player would
notice), `Worth:`, what's wrong, what to change, whether that is the advice, the bot or both, the test level
(CLAUDE.md, "Test a card by what it changes") and when it's done.

- `Kind:` is what the work is, for the owner's overview page: `change` (what the advice says), `tools` (the bot, the
  page, checks, setup), `analysis` (the answer is the product, a fix may follow), `performance`, `benchmark` or `review`.
  A `performance` card names one number to reach, set near the top of what looks possible, and leaves the way there open: work stops about where the number is.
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

2027-01-02, main PC, read at 83e8a65 ([in full](queue-history.md#the-direction-check-of-2027-01-02)).
7 cards finished. Read the 9 parked cards new since 78a97b5 whole, and the title and `Worth:` of all 113. Four moved up: rentals
that fade, the levelled hand, The High Priestess, and a shop card the game won't sell you. Of the placed ones the rentals' walk went up; the boss
reroll stayed where it was; Crimson Heart and the two Double Tag cards went down, as few runs on all 15 decks meet them.

- **A new bot batch is due**, on the same seeds BAVALL01-45: today's advice skips at 48 choices the last batch played, on 31 of
  its 45 seeds. As far as the replays reach, nothing else since moves a pick. Not replayed: most choices that had a verdict already,
  shops with a Diet Cola, hands in a blind. The owner starts it by asking.
- **Read that batch's new skips** by tag and ante on their saved blind selects, not by its wins or mean ante: 45 seeds can't show a small
  effect (the owner, 2026-12-08: pairs are "a diagnostic filter"). The judge that would settle
  them, and the edition tags' too, is parked: "A judge of skip verdicts: the same blind select played on both ways (gap 39)". Weigh it at the
  next check whatever the batch shows; if a tag's verdicts look wrong there, it goes ahead of the other skip cards.
- Run the skip cards one at a time, and likewise the shop judge cards.
- Advice changes land on each other often: rebase before the final checks and run the before side on that
  base. A card that measures first doesn't need this until it finds something.
- **Old batches can read wrong:** botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl`
  point at folders gone or reused.
- **Not the bot's benchmark:** the LLM runs, 01b59e6's BAVANG23 runs with copy jokers added, a8cc104's and
  57dea21's from saved states.

## Queue

## The shop judge's known misreadings: it leans to packs, and counts shops it never opened (gaps 17 and 23)

Where: any (`crates/core/tests/shop_playon.rs`, `shop_picks.rs`; item 3 `whatif.rs` `chained`; the judge shops and the main PC's judge cache)
Kind: tools

Not beside the other shop judge cards.

_In play: nothing directly. The shop judge says whether a change to the shop advice was better; these make it say so wrongly._

Worth: item 1, any shop check on a list that mixes the owner's saves with the bot's. Item 2, 5 of the 24 moves in the main PC's judge cache; how far the lean moves them isn't measured. Items 3 to 5 moved single states by 0.03 to 0.24, no sign changed but where said. Reports in the fixtures repo, `reviews/<name>`: 1 `2026-12-23-f25c77d-outside-review-evidence`; 2 and 7 `82f7c1c-outside-review-evidence`; 3 `9c4c22a-outside-review-evidence` (F1); 4 and 6 `2026-12-24-12f6671-outside-review-evidence` and `0625b26-outside-review-evidence`; 5 H122 and the patch named.

1. `shop_picks.rs` looks for a listed state in one folder (`resolve`) and writes one it can't find as a row, which `shop_playon.rs` counts as a state in both (`both`): f25c77d counts 7 bot shops never analysed. Look in the bot's shops folder too, leave such rows out of the count, name them in the check's last line.
2. After an option the rest of the shop (`shop`, `Visit::Rest`) buys jokers and rerolls but never opens a pack, so a pack set against a joker or a reroll leans to the pack, and nothing says whether a verdict goes by that or by walking out. Choose on I6XKKH65 a2-r3 and P4NKP4S7 a3-r8 (Arcana Pack $4 against Turtle Bean $6, $20 held), at 12 trials old against new, and say it in gap 17: either an order question where the money pays, A then B against B then A, and walking out for moves to or from leaving; or walk-out for every move with a pack on one side.
3. `whatif::chained` makes each round's deals before any round is played, so a Loyalty Card added later counts from another hand than in the runs: at The Mouth 59.0% where 75.6% is right (1RVL49LQ a2-r3), 4.0 and 3.5 points on two more of 9. Read the ×4 by the card's own count (`hands_played_at_create`). The same deals keep a Turtle Bean's hand size and a perishable's effect from before the rounds between: no difference on the one state tried.
4. A Perishable Credit Card lends after its rounds run out (`Judge::debt_floor`), and a debuffed one sold still counts against a working one: 35K1TYBU a2-r2 and a2-r3 move by up to 0.24. `BAV_X1` in 12f6671's `judge-switches.patch` is the fix in small.
5. An Investment Tag you hold isn't paid at the boss's cash-out, which the advice counts (H122). BLZMQ7NJ a3-r7, three held: Arcana → Celestial Pack −0.072 ± 0.031 without it, +0.033 ± 0.034 with it. Ten lines: `patches/gap39k-2026-12-25/judge-held-tags-70f59f1.patch`.
6. Sales and slots, each small: a joker on screen is sold for half its price now, a free one for $1 (the save's `sell_value` is right); a card that makes a joker (`Judge::make_room`) takes a sale that may not pay for it, where nobody named one; `sale_made_before` misses a sale named twice before a `pick:` or `joker:` step (count only one named on both sides of the pick, `BESIDE_PLACE`: a shop pair may rightly sell two copies), and a held planet used before a Fool that would have copied Judgement; `Judge::waits` takes a card at $0 for the open pack's, so a shop card a Coupon Tag made free, with the same card in the pack, is used at once: tell them apart by the step's place; a Negative's copy is scored as Negative again (`Held::spec`) and sold for $1, not half its price (`Judge::sell`; `reviews/fix-forward-cards-2026-12-27/`, 0ed5f85's).
7. In no saved shop: a Judgement or Wraith on a full row can sell a Chaos the Clown whose reroll is used and draw another in one step (`Here::row_now` gives no free reroll where the game does); `Judge::there` leaves out an open Buffoon Pack's jokers, which the game won't deal again; `BAV_PLAYON_LEGS` prints 0 rerolls for `money`.

8. [H131](design-history.md#h131) counted surviving every blind on each chain, Mr. Bones saves included and Ante 8 once. Compare that with multiplying marginal boss wins after earlier losses and squaring Ante 8. Check verdicts both ways on saved moves. On BAVANG13 a4-r7 and a4-r8 counting saves reversed two gains this ante in block B. Check the buying policy too, which ignores saves and can sell a used-up Mr. Bones.

9. `shop_picks.rs`'s test `an_option_the_run_cant_pay_for_is_no_pick` leaves the reroll payable behind its open pack: mark every option there but leaving, and check the list stays, led by leaving.

The judge only. Change the cache's code string (`judge_code`) first, or old verdicts are read back. Test level 1: a test for each fixed. Done = 1 and 9 fixed, 2 measured and decided, 3 to 5 fixed, 6 and 7 fixed or said in the module's doc, 8 measured and decided.

## Leave the shop or keep rerolling: rich boards, and the weak boards where Opus kept looking (D8, H116)

Where: local (Opus's saved shops are on the owner's PCs; `crates/core/tests/shop_playon.rs`)
Kind: change
After: The shop judge's known misreadings: it leans to packs, and counts shops it never opened (gaps 17 and 23)

_In play: when the board is weak, or the money past $70 has no other use, whether to look at one more shop or go on to the next round._

_The owner, 2026-12-25: "playing yourself into a tight spot by saving excess money seems like an obvious misplay. it makes me ask if the advisor truly thinks there is just an infinite 'later' as if its a supermarket with infinite shelves"; "what if you rely on economy jokers?"._

The owner, 2026-12-31, on moving it up from the parked cards: "if the parked card is more likely to improve the advisor than the actual top cards then it should be got out of there indeed".

Worth: Opus's clearest difference from the advice, on 25 seeds where it won 10 and the bot 2; whether it's what won them is what this card finds out. It rerolled 1.12 times a shop, the bot about 0.5, and did something else on 220 of the 446 screens where the advice said to leave. On 249 screens (21 seeds) leaving led though a reroll ranked higher, and it rerolled on 106. With under 50% through the ante if leaving it rerolled on 102 of 300 opportunities (15 of 18 seeds), where the advice said to on 34; Sonnet on 45 of 184, Nano on 29 of 151. It did so in lost runs too (79 of 227, against 23 of 73 in won ones). Local report `~/.local/share/balatro-advisor/reviews/opus-7f1ada3/report.md`.
The rich side: unmeasured cleanly. H116's 1-point verdict rested on fixed-budget `reserve: $0` policies that forced 8 rerolls/shop after this ante's boss (never testing repeated leaving on ties), burned cash on sure wins (`max_a - now <= 0.005`), collapsed 14/29 `ahead == 0` starts into single shops, left Bull/Bootstraps at starting dollars, and missed the owner's two `$76`/`$72` BAVANG15 saves. Stratifying H116's logs on `$70+` shops (14 shops, 7 seeds) shows `money(cap) − leave(cap)` (3 rerolls/shop keeping `>= $25`) at +0.033 ± 0.011 (14/14 positive, 6/7 seeds up >0.002, 0 down; Ante 7 6 seeds +0.027 ± 0.011), vs +0.0005 ± 0.0045 under `$70` — confounded by shared 24-trial shop RNG across seeds and smaller `reroll(cap) − leave(cap)`.

BAVALL at `6ebb82f` — At $25+ with zero shown for leaving on the option round, leave led on 12 of 71 screens (8 of 18 exposed seeds). Five were last shops before losses, with $31–50 left. All five rerolls were affordable but failed to beat keeping beyond noise. Compare matched play-ons.

1. The judge first: what is still open of these after the card above, or leave out the shops they touch: branch money in `Judge::run_for` for Bull/Bootstraps ("The shop judge's policy reads a held joker as the rounds left it"), stopping paid rerolls when `max_a - now <= 0.005`, disjoint shop RNG streams per seed (H131), and joint through-survival ("The shop judge's known misreadings", item 8).
2. From each run's first eligible rich tie (`$70+` / Ante 6–7, plus the two actual BAVANG15 saves `1796484626131-a3-r6` at `$76` and `1796489464102-a6-r11` at `$72`), compare leaving on every tie against spending excess money above the interest cap (and the best playable tied option via `shop_picks.rs`, fixing H116's `celestial:4:4` and missed `2BTAA2XK` Jumbo Celestial Pack), stratifying by Bull/Bootstraps, Director's Cut/rent reserves, and sure/lost boards.
3. Opus's weak boards: from saves among the 300 (a few a seed, those where it left as well as those where it rerolled), play leaving and rerolling both onward. Keep near-ties apart from the screens where the advice ranked leaving clearly higher, and rerolling instead of a pack apart from rerolling instead of leaving.
4. Build a rule only if paired runs or the fixed judge show a clear gain past the noise; else record the clean numbers in H116 and close. Test level 1 (then 3 if a rule changes ties).

**What a great result is:** the advice itself keeps shopping where that wins more runs, so the bot gets part of what Opus gained without a model choosing.

Done = leaving against rerolling measured on both kinds of board without H116's confounds, and either a rule built or the question cleanly closed in H116.

## A pick from an open pack is valued with what the money and slots left buy in the shop behind it (gap 32)

Where: any (the owner's and the bot's saved packs)
Kind: change

_In play: the advice doesn't take Wraith, and with it all your money, when the shop behind the pack sells what wins the run._

Worth: rare, but it can cost a won run. In the three Gold batches (412d099, cd39904, 27ad520) Wraith was first on 5 of the 12 pack screens offering it, 1 of them with something on offer behind it that the money could pay for. The other way round, The Hermit or Temperance was on offer on 97 of 1,010 pack screens and first on 48, and what their money could buy behind the pack isn't in their value: not counted how often that would move the pick. Nor a pick that fills the slot a shop joker needs, nor the owner's packs.

What's wrong (gap 32 "Left" (a)): a pick and the shop behind the pack are valued each on its own. "Skip the pack" is your board with nothing bought, not the best you could still buy, so a pick has only that to beat.

The case: the bot's BAVANG03 at 412d099, Ante 8, $90, Violet Vessel at 0% (`bot-colab-split-412d099-b2/shops/BAVANG03`). In the shop (a8-r18-074) a Jumbo Spectral Pack was first and Director's Cut second. In the pack (a8-r18-075, $84) Wraith was first, and took the $84. At e5a7232 still so: Wraith 20% through the ante, skipping 15%, Director's Cut in the same list 77%. The bot couldn't have used it (next card); a player told the same could. The 77% reads somewhat high: most final bosses' rules aren't simulated.

Value a pick, and the skip, with the best single buy its money and slots leave; start with the picks that change the money or fill the last slot. The advice, and the bot: `analyze --bot` leaves out the shop behind an open pack (docs/design.md, what the bot never reads), so it needs back what this reads there. Level 1: every moved pick explained; the fixture is a8-r18-075.

The shop check reads the same flag: behind an open pack `rows_of` (`shop_picks.rs`) leaves out what only the pack's pick pays for (P6TPNC3T a8-r21, $0: Temperance, then the $4 Celestial Pack; H137), so tell `unaffordable` there on the money the first pick leaves, or the check hides this card's own moves.

Done = that pack's first pick leaves the money for Director's Cut, and gap 32's "Left" (a) says what is still valued apart.

## Why Best play spends minutes on a discard when the blind looks safe

Where: local (bot saves, native replay and profiling on one machine)
Kind: analysis

_In play: the bot can spend over twenty minutes choosing a discard in a round it expects to win._

Worth: BAVALL22 alone took 394 of that batch's 1,378 analysis minutes, before the rounds got 3× faster (H136), so time it again first. On Gold `6ebb82f`, 35 of 45 slow in-blind calls followed by a printed move showed 1.0.
BAVALL22 alone had 27 of those, 9,270 s on Colab CPU. Its Ante 4 Small Blind discards took
1,280 and 1,109 s. Only 1/45 seeds showed Brainstorm with a hand limit of at least ten at select.
Time recoverable without changing a pick is unknown. Local report
`~/.local/share/balatro-advisor/reviews/bench-gold-6ebb82f/report.md`, timing.json beside it.

1. Reproduce from BAVALL22 a4-r7-033-blind and a6-r14-064-blind. The hands were not saved.
   Check the deal, board, money and moves against the log. Label any substitute and its differences.
2. On the same build and machine, include BAVALL42 a5-r13-075 (Blueprint and Square Joker,
   hand limit eight) and 29 a4-r8-053 (Turtle Bean, limit twelve, neither joker). Vary one factor at
   a time. Profile candidates, race rounds and time per round, including copy targets. Check what
   still separates moves that win, including money and growth. A printed 1.0 alone justifies no cut.
3. Level 1 measurement only. Done when a repeatable profile or a documented reproduction limit
   says what remains after the speed work and whether an exact shortcut merits a card. Leave
   depth and advice unchanged.

## The bot and the LLM players reroll the boss where the advice says (gap 13)

Where: any (native bot runs)
Kind: tools

_In play: nothing on the page; the bot uses the Director's Cut it bought._

Worth: in the three Gold batches 5 of 64 lost runs ended at Violet Vessel (six times the base score, the other final bosses twice). 3 of the 5 boards read 66-100% on average against the other four, too high as most of their rules aren't simulated; one of the 3 was offered Director's Cut (BAVANG03, the card above). 4 of 75 runs bought it, 3 of them LLM runs, and none could use it: Nano bought BAVANG03's to reroll The Tooth, and Retcon after it. Summed over the 45 deaths at a boss (the others' mean chance less the drawn boss's), a free reroll would have saved about 2.4 runs at Ante 8 and 2.0 before it, where the boards that died were mostly weak against the other bosses too (H124); counting only those holding $10 at the boss, 0.8 and 1.5. None of the 3 at Violet Vessel had both the voucher and the $10. Counts: the fixtures repo's `reviews/boss-reroll-2026-12-26/`.

BAVALL at `6ebb82f` — Director's Cut was on offer on 12 of 45 seeds and bought on two. BAVALL30 bought it at $24 for Ante 6's The Eye, which its board read 0% against (first at .014, leaving .003), stood at the boss with $14, could only play it, and lost; the reroll read 15% to get through that ante against 3%. BAVALL38 owned it from Ante 4 and won.

`tools/botrun.py` and `tools/agent_play.py` have no boss reroll. First let the reroll back in for the bot: at a blind you can't skip, `analyze --bot` answers before it's worked out (`Options::bot`, H115). Then reroll where `blinds[].reroll.verdict` is "reroll" ("later" means wait for the boss's own blind select), and give an LLM player the choice with that verdict; log it, `not_followed` where it can't. The game's `G.FUNCS.reroll_boss`; balatro-agent's mod for how the bot calls a button (copy with attribution). Level 2: `tools/livecheck.py` on a saved boss select, then a bot run on Q815VJET (Violet Vessel at Ante 8).

Done = the bot rerolls the boss when the advice says to, and an LLM player can.

## The money's walk on a board with rentals against a judge that spends for rent

Where: any (the shop judge on saved shops)
Kind: analysis

Not beside the other shop judge cards.

_In play: with a rental joker the advice expects too much from its money._

Worth: 12 of the 25 `money_finds` shops hold a rental. There the lift the advice expects from its money reads 0.063 high at the next ante's boss against the judge's "spend8" policy (mean absolute error 0.093) and 0.020 high against the best of its three policies shop by shop (0.067), against 0.006 and −0.017 on the 13 without. How far it moves a pick: not measured.

BAVALL at `6ebb82f` — Rentals appeared on 1,082/1,777 shop screens across 42/45 seeds. Fourteen of 15 screens below $0 held one. Keep debt separate when testing the walk. Of the 40 losing runs 30 ended holding a rental, 14 at least two; of the 5 wins 2 did. That is how common they are, not what lost the runs.

Both sides charge $3 a rental at each round's end before the interest. Much of the lean is the judge's policy, not the walk: spend8 and spend buy down to $2-3, and the rent then takes the interest. A lean against every policy stays on 8I93CDBG a3-r6 (the advice 0.245, the judge at best 0.093), CFWUUN7H a1-r2, BLZMQ7NJ a3-r7 and RB51DNGQ a3-r7.

1. Read gap 17's money_finds paragraph and the register row "The money's walk".
2. Give the judge a policy that plays as the walk chooses, its buy bar and reroll cap picked per shop on trials of their own (not the best of three on the same trials). Run money_finds (`BAV_FINDS_QUICK`) on all 25 shops with it, the 12 rental ones read apart (gap 39 needs the 25).
3. On the four shops above, follow a walk and a judge branch shop by shop (money after rent, what each buys and rerolls) and name where they part. Say what a fix can be worth before making one: a fix to the walk is an advice change, one to the judge a tool change.

Done = the walk on rental boards measured against a judge that spends for rent, and what's left fixed or recorded in gap 17 with its worth, and a line on whether the fading rentals of the next card ("What's left of gap 16") share the cause.

## What's left of gap 16: rentals that fade, and small reads of rent and money cards

Where: any (saved shops)
Kind: analysis

_In play: the page likes a $1 perishable, Popcorn or Ice Cream rental the owner would leave._

Worth: at Antes 1-3 the owner bought 2 of 15 fading rentals ranked first. At $1, 7 of the bot's 11 rental first picks fade, all bought ([H103](design-history.md#h103)). The judge had the 13 the owner passed about even with leaving through the next ante's boss. Their cost over a run is open.

BAVALL at `6ebb82f` — Debt on 15/1,777 shop screens in 8 seeds. Seven last blind selects below $0, six with rent. On BAVALL22 a6-r15-070/071 a $1 perishable rental was sold immediately (gap 7 (e)). A rental led 77 of the 287 shop screens with a joker first (38 seeds), one that fades 24 (19 seeds), 14 of those at Antes 1-3. That is no lean by itself: 670 of the 2,115 jokers on offer were rentals, and one joker drawn blind on each of those screens would be a rental on 81 and a fading one on 27.

1. **Why fading rentals rank first.** Compare both groups when each offer first appears, including free offers and credit. Check later buys with $1–3 left separately. Counting round ends changed 4 of 12 declined first picks. Separate the offer's expiry from the held jokers' expiry (MXW8ATQD has both). Check the weight of next ante's strength for a joker gone soon after. Trace rent and lifetime in By Ante 8 for a new buy (`by_stickers`, `held_for`) and a held joker (`owned_rent`), including the owner's Negative perishable example. Compare the same joker with and without rent on H103's states. Change a stage only if the evidence singles it out.
2. **The money's walk** never sells a joker to stop its rent; which jokers it lets go is decided once on your board; its finds carry no stickers; once a board can buy no find, more rent costs nothing; the plan of selling a joker later holds it one ante, where the bot held its rentals a median of 4 rounds. At most 5 of 38 bot shops with a rental first, and 5 first picks on 99 rental shops.
3. **Money past the interest line** is valued at two rates, a debt at the end counts as $0, and `saved` reads its room on your board's levels. Local fixes were tried and not kept (gap 16 has the numbers).
4. **A held Hermit or Temperance** (8 of 2,104 owner shop states, 34 of 6,653 bot ones): a shop's bought to hold leaves yours out of its walks; Temperance pays on your board's sell values, not the option's; where a card pays most is read on a walk that keeps your jokers; skip-or-play counts a held one as used either way (11 bot selects); The Fool copying a money card takes its pay before the Fool's price. The shop judge can't judge a hold; The Hermit used before a cash-out isn't modelled.
5. **A rental sold in a blind to save its $3,** the owner's own move at The Arm ("whether the advisor should consider such a move too"): Best play's only sale is Verdant Leaf's (`play.rs` `leaf_sales`). Count first how often a rental isn't needed for the winning hand.

Done = (1)'s stage named and fixed, or its cause recorded as open with what was ruled out; the rest only where one is shown to move a pick that matters.

## The simulated player digs for a levelled hand it seldom makes, and loses rounds it would win (gaps 6 and 21)

Where: any (`crates/core/src/sim.rs` `aims`, `chase`; `tests/player.rs`)
Kind: change

_In play: levels on Straight Flush, from an Orbital Tag or planets, can make a blind look less likely to be won than without them._

Worth: seen on one test board (H135): 0.847 of 300 rounds won without the levels, 0.680 with 3 levels on Straight Flush, at a target the plain play often reaches. Straight Flush was the hand on 3 of the owner's 14 Orbital offers. How often another off-main hand is levelled high enough: not measured.

BAVALL at `6ebb82f` — at 126 of 722 blind selects (20 of 45 seeds) a hand stood two or more levels above the most played one: Straight 49, Two Pair 37, Flush 17, Full House 16, Straight Flush 5, High Card 2. This card's case is narrower: the hand was under a tenth of those played at about 40 (8 seeds), and Straight Flush, the one measured, is one seed (BAVALL17). On 57 the levelled hand is the one the advice builds on (`run_hand`). What the dig costs there: not measured.

More levels can't hurt a player who ignores them, so the choice between digging and playing on is off there: whether the expected points of the dig (a mean a rare big hand lifts) are weighed where the chance to reach the target should be, is the first thing to check. Skip-or-play floors these levels at none meanwhile.

1. Rebuild the board from H135, find which rule picks the dig (`aims`' expected points against playing on).
2. Fix it for every hand, or record why not. Test level 1: `tests/player.rs` before and after, the snapshot, the history check on hands with a levelled hand you seldom play.

Done = the levelled board wins at least as often as the plain one there, or the gap says why not.

## The next ante's boss is beaten far more often than shown: test what hand levels can be gained before it (gaps 17 and 39)

Where: any (saved runs, the shop check and judge)
Kind: change

_In play: before a shop or a skip, the chance at the next ante's boss allows for the levels the run can still add to the hands it plays._

Worth: [H132](design-history.md#h132). In hindsight, restoring hand levels adds 3.8 points per next-ante start on e5a7232 and 3.9 on 412d099. Excluding every window with a Meteor skip leaves +2.6 and +4.0. These are Anaglyph runs with frequent skips. The predictable part and how many picks it moves are open. Carrying growing and fading jokers between rounds stays parked under gap 28.

1. Test projecting hand levels in the valuation of the next boss using only what is known at the choice. Account for what the money could buy instead, the hands played and which planets already count (Meteor, Blue Seals, By Ante 8). One projection for every reader, no factor on the chance.
2. Compare with unchanged advice on the same starts and draws. Include other decks when available. Reserve seeds before tuning and say which were already used here. Keep losses before the boss in the through-both count, report boss arrivals separately and keep plays and skips apart. Check the drift from the Small to the Big and the remaining miss by level (adapt H132 and the older batch filters in `drift2.py`, `split.py`, `levels.py` in the fixtures repo's `reviews/skip-chains-2026-12-25/measure/`). A better average alone doesn't show better choices.
3. Keep only a supported change, with docs/workflow.md step 4 including the shop check and judge. Done when gap 17 says how far the change helped and what remains, or why it isn't worth keeping.

## What's left of gap 7

Where: any (the saved shops and packs)
Kind: change

_In play: which of two close options comes first, or whether to buy at all, sometimes hangs on the simulation's luck._

Worth: on 54 saved shops at seeds 42-44 the first take differs by seed in 7: buy or keep in 2, between two options worth taking in 4, a Spectral Pack against a sale in 1; on 5 of 36 of the owner's packs another card led than at 2,400 rounds, 0.5% of rank lost on average. The 3% margin alone held back an option ranked above leaving in 115 of 673 of the bot's shop visits, up to 5.3% of rank a run if every gap were real (an upper reading; `patches/gap10-standard-2026-12-24/margin_cost.py`). A run's money or chance: not measured.

BAVALL at `6ebb82f` — For (e), BAVALL22 a6-r15-070/071 bought Sixth Sense then sold it for the same $1. Both choices tied with reroll. On 072 the row and cash were restored but the offer was gone. For (g), BAVALL07 a6-r11-064 put leaving (.00015) ahead of Uranus (.00044, did not beat keeping).

What's wrong (docs/design.md gap 7, "Left"), each its own step:

(a) **Begin here, a lead to test: a tarot's or spectral's odds are read on 150 rounds** (`tarot_values`, `full` in `TarotBudget`). Sort the 5 moved picks first:
   - between a tarot and skipping or a money card: pair this ante's chance as `odds_at` does a screened tarot's, on its own 150 rounds against your board's same 150, on top of your board's 300 (`base_odds`). Almost free, but it can't settle two tarots; the 300-round run lost 0.4%;
   - between two tarots: more rounds for the close ones (a race) or for all (600: +14% on the one pack timed, over the 10% limit).
   Leave the next ante out (already paired). Judge every variant against one reference: many rounds, the same for every option and skipping, on a seed no variant used. Measure time and picks on packs, shops with a tarot or spectral (382 of the owner's 2,104) and held ones in a blind (288 of 2,423 hands). Script: `patches/deck-shaping-count-2026-12-21.py`. The screened ones, on 60 rounds (`screen_sims`), come after: against a deep reference an Arcana or Spectral Pack's rank is off by 15% at the 90th percentile, other options' by 9% (29 and 249 options of 35 shops, H97).
(b) **The joker pool:** at the bot's 100 simulations every board plays the next ante's boss on 33 rounds, and a chance under 3 wins in them (9%) reads as none; 60 there is untried (`spec_rounds`). A board that won every round of the screen (98% shops) gives a joker nothing to be read against.
(c) **The error is read short** of the spread by seed: about 1.5× for jokers and sales, 2-2.5× for packs, vouchers and planets, because it leaves out the long run's rounds, the pool's screen, and a pack's, reroll's, tarot's or voucher's own estimate. The long value has no error term, a pack's floor at skipping makes its luck one-sided, and a deck change of another length isn't paired with your deck (`sim::shuffle`): BAVANG10-9 a4-r11's Standard Pack stood −11.6% to +16.1% on six seeds, its error read at 3-7% down, 4-13% up.
(d) **The 3% margin's left-out worth:** a joker the long run lets go anyway, or a perished rental, differs from leaving by a round's rent and its sale, inside the margin, so keeping your money comes first shop after shop while the rental costs $3 a round. Closes only with gaps 33 and 36 (a). Separate the fixed margin from sampling error. In Opus's 7f1ada3 shops, leaving led with a higher-ranked playable reroll on 249 screens (21 seeds). Only the fixed part would suffice on 129, only sampling on 28, either on 78 and only the combination on 14. See gap 13 (b) for the last shop.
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

## The High Priestess, Hex and Ankh have no worth By Ante 8 (gap 16)

Where: any (saved shops and packs)
Kind: change

_In play: The High Priestess, Hex and Ankh rank by this ante alone, and say `By Ante 8 not modelled`._

Worth: The High Priestess is held or on offer in 65 of the owner's 6,533 saved states (20 of 53 runs) and 122 of the bot's 11,270; Hex in 6 and 17, Ankh in 12 and 2. By Ante 8 each counts ×1.00. How far a pick moves: not measured. A person reads the label; the bot takes the top option, so it can only rank them too low.

BAVALL at `6ebb82f` — The High Priestess was in 31 open packs on 18 of 45 seeds: first in 2, and in 19 (12 seeds) ranked within 0.5% of skipping the pack. Hex was in 6 (5 seeds) and Ankh in 4 (3 seeds), never first.

1. The High Priestess: the average of `LongRun::planet` over the planets offered, raised to how many there is room for (`cards_made`), as The Emperor's in `tarot_long`. Read what it moves first.
2. Hex and Ankh: the run on the jokers they leave (a random one made Polychrome or doubled, the others gone), averaged over which one, eternals kept (card.lua `Card:use_consumeable`). `LongRun` already values a row without some jokers; if the average costs too much time, stop at 1 and keep the label.

Done = 1 valued, 2 valued or its cost written in gap 16. Test level 1.

## Spending at $10-19 or saving past $20: what the money left earns past the next ante's boss

Where: any
Kind: analysis

_In play: with $10-19 the advice spends in 59 of the owner's 70 such shops at Antes 2-3, where the owner left with all the money in 29._

Worth: 29% of the bot's shops before Ante 4 are entered with $10-19. It spends $6.7 there against the owner's $3.3 and enters the next shop with $14.7 against $21.2; over all money bands at equal money, overall overspending isn't shown on 412d099 ($7.2 against $6.4 a shop; +$4.7 [−4.1, +12.4] gross, +$0.3 [−8.2, +7.8] net of sales a run, H101). Whether that costs wins: not measured.

A separate check once the judge plays Standard Packs (gap 10 f): below $25 with at least 90% through this ante if leaving, Opus 7f1ada3 left instead of buying a recommended Standard Pack 14 of 22 times (12 of 16 seeds), Sonnet 0/19, Nano 2/17 on their own paths. Try both choices from each save, including the times Opus bought. See the local batch report under “Later: overrides, how much each one mattered”.

What's wrong: maybe nothing. The shop judge found such joker buys right, but stops at the next ante's boss (gap 40). Played one ante further (H121) it can't tell the three waiting shops' choices (pack, reroll, joker) from leaving, while its player got further without paid rerolls below the interest cap on one option side (+0.048 ± 0.017 through the next ante's boss, +0.028 ± 0.013 one further, 17 shops, looked for afterwards; +0.019 ± 0.017 tarot side and +0.027 ± 0.015 leaving at the next boss, +0.031 ± 0.016 by seed one further, and confounded by `spend` rerolling at sure wins and by the patch's $0 round-money bug past the next boss); adding the 5-point buy bar without those rerolls cost 0.029 ± 0.010 through the next ante's boss and was unresolved one further (fourth factorial cell untested). Fixture `shop_gluttonous_spent_below_interest` waits here. A lead on packs: P4NKP4S7 a2-r4 ($17), a $4 Celestial Pack first where the judge has leaving well ahead (0.176 ± 0.032, H120).

1. gaps 40 and 17, H101, `reviews/money-ledger-2026-12-24/README.md`.
2. The judge one ante further (`patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`) on fresh shops of those: rerolls below the cap or not, each with the 5-point bar on buys or not (`judge-antes-aim-2026-12-25.patch`: "nobar", `BAV_PLAYON_ONLY`). Before reusing those patches: fix `Judge::round_money` past `past >= 1` (it drops to $0 when the starting board can't beat the later ante's plain blinds), split `Policy.reserve` into separate reroll and buy reserves so the fourth cell (paid rerolls below cap + 5-point buy bar) exists, stop `spend` from rerolling when `max_a - now <= 0.005`, and if calling `shop_judge` fix `kept` (`Trials`), `judge_code()`, and `per_trial()`. How many of the advice's first picks there are rerolls.
3. If saving wins: which rerolls and buys it would refuse, what the advice misses there, then the fix. If the horizon can't tell: paired bot runs with a scratch switch that keeps $20 at Antes 2-3 unless the next boss is in doubt, sized first.

Done = the advice's spending at $10-19 shown right, or fixed; or what it would take to tell, written in gap 40.

## Skip a blind only on a 3% chance through the ante, on the page as the bot does; and the bot tools' faults from f95494f (gap 39)

Where: any (`crates/core/src/advise.rs` `told` beside `skip_verdict`'s call, `SKIP_NOTE`; `tools/botrun.py` `on_more_rounds`, `by_own_line`; `tools/botcheck.py` `replay`, `reanalyse`)
Kind: change

Not beside the other skip cards.

_In play: with the ante nearly lost, the page says skip on a 1.5% chance of getting through it, where the bot plays the blind for its shop._

Worth: small. Of 43 of the bot's low-chance selects read on 300 rounds the page and the bot part on three (skipping gets through 1.5%, 1.7% and 2.4%, playing none). The faults in 2 to 4: one older run in 35 to 50, or not seen. Evidence: H129; the fixtures repo's `reviews/f95494f-outside-review-evidence/` (`synthesis.md`, `tools_check.py`).

BAVALL at `6ebb82f` — The bot refused 3 of 96 skip calls (3 of 38 seeds with a skip call), all Small with both sides below 3% (BAVALL11, 17, 32).

1. The owner, 2026-12-27, asked 1% (the page) or 3% (the bot) as "no real chance", on our recommendation: 3%, "go both" (docs/owner-view.md). So a side's chance through this ante is told from none at three wins in its rounds and never under 3%, for the verdict and `lost`; what a side's value is read at least at (`now_floor`) stays three wins. Then the bot needs no line of its own: `by_own_line` and the refused skip go, the second reading stays. The page's and `SKIP_NOTE`'s words, design.md and H129 say so.
2. `reanalyse` counts a refused skip's note as a changed move and stops reading that seed: gone with 1. Check it with a test.
3. `replay` takes a kept answer on more than 100 rounds (`sims`) for a second reading, so a `--sims 300` run crashes at a Boss select. With 1 it needs no such case: a kept answer is replayed as it is, on its own rounds (`reanalyse`'s new answer has no `sims`: give it the run's).
4. `on_more_rounds` falls back on a `RuntimeError` only, so a save the game doesn't answer (`RpcError`) sends the whole select round again. Fall back there too.

Test level 1 (the snapshot; the three selects as cases, BAVANG12 a6-r12-072, BAVANG14-7 a6-r14-064, BAVANG14-11 a5-r12-049; unit tests for 3 and 4). Done = page and bot give one verdict on those three, play, and 2 to 4 tested.

## Your board's baseline on a full row holds a typical find past the slots (`l0`)

Where: any (the code and the owner's saved games)
Kind: change

_In play: with every joker slot full, selling or letting a joker go is judged against a board with one joker too many._

Worth: it's on every row the long run sees full (the owner's history holds 1,785 full rows across shops, blind selects and packs). Whatever is read against `l0` there meets a board about ×1.25 too strong, so keeping your jokers looks better than it is, a Negative on offer worse. How far it moves a pick: not measured.

BAVALL at `6ebb82f` — the row was full on 1,017 of 1,777 shop screens, on 40 of 45 seeds.

What's wrong: `LongRun::fill_split_with` adds a stand-in for a typical find (×1.25) whenever there is no option, without checking for a free slot, so on a full row `l0` (your board, the baseline every `ratio` without a sale divides by) holds one joker more than the slots. Readers: what letting a joker go loses by Ante 8 (`let_go_score / l0`), selling one, a pair with no sale (`pair_ratio`), a Negative on offer (`long_of(j, None) / l0`), the round-changing parts.

The money's walk past the cap avoids it by a second baseline (`LongRun::swap_ratios`): each of your jokers read as if just bought in its own place and kept to the end, where `l0` drops those the long run drops (how far apart: not measured). Once `l0` is right it can go: a joker's worth is then `l0` over your board without it (`sell_base`).

1. List each reader of `l0`: on a full row, does the board it's compared with hold the stand-in too?
2. For those where it doesn't: measure on the owner's full-row shops (`BAV_SHOP_STATES`) how far a pick or a By Ante 8 moves with the stand-in only where a slot is free, before building anything.
3. The other way round: a joker bought in place of one of yours is read over a typical find in that place (`sell_base`), leaving as ×1, so where the joker sold is worth more than a find by Ante 8 the swap reads high by the difference: a shop's swaps, and the finds of its Buffoon Packs and rerolls (`long_draw`, at least ×1). Judgement, Wraith, The Soul and a skip tag's joker are read over keeping yours (`LongRun::over_kept`, H128), so one Buffoon pack reads differently from a tag and from the shop. Measure on the same shops how far it moves a pick.
4. If it's worth it, fix it in `fill_split_with`, or give each reader the board it should be compared with; prove by docs/workflow.md (shop check on full rows).

Done = every reader compares like with like, or gap 17 records why it doesn't matter, with the measurement; `swap_ratios` retired (keeping `sold_base` for lasting jokers on perishable full rows).

## The money's finds combined on the hands they act on (gap 17)

Where: any (saved shops; the patch is in the fixtures repo)
Kind: change

_In play: how much the shops ahead are expected to help, when the money buys more than one joker._

Worth: it reaches every shop with money to spend, but little room is known: the version tried moved the first option on 1 of the 25 `money_finds` shops, and on the 13 without a rental today's adding reads the next ante's boss only 0.006 high (mean absolute error 0.045, about the judge's own). Only picks can show a gain.

The walk (`money_value_with`, `Kept::Chances`) adds the gains of the jokers it finds. Combined as the game scores (Chips and +Mult adding within their term, the terms and ×Mult multiplying) it read that boss 0.072 high (docs/design.md gap 17, "Tried 2026-11-29"). Two possible causes, not told apart:
- each find's gain is measured alone on your typical hands, and jokers acting on different hands may not stack. On S1XKN84L a1-r1's empty board: Sly + Jolly, both on a Pair, ×4.13 against 4.35 multiplied; Sly + Crazy, a Pair and a Straight, ×2.83 against the better one alone's 2.67; but Jolly + Jolly ×3.97 against 4.8 added within Mult;
- jokers with no scoring step (retriggers, rule changes) were multiplied.

1. Port `patches/gap17-finds-by-parts-57af726.diff` (`score::joker_parts`, `sim::typical_hands_parts`, `Parts`, `Owned::combined`; the walk is in value.rs now; drop its `BAV_DIAG_PARTS` print); its two unit tests pass.
2. Tell the causes apart: on the 25 shops, for pairs the walk buys together, its units (each find's `Scores::ratio_for`, or the typical hands' mean score) against the pair simulated together, same hands against different ones; and the jokers with no step added rather than multiplied. Stop here if they can't be told apart.
3. Fix what that shows; measure leaving's `survive` and `survive_next` less the board's chances (`analyze --json`, about 50 minutes for the 25) against the judge's last numbers if its leaving hasn't changed, else `money_finds` in full; then the 144 shop picks and the judge on every moved one.

Done = the finds combined as the game combines them, measured and judged, or the numbers recorded in gap 17.

## A shop card that goes on cards, listed with no consumable slot free to buy it into

Where: any (the advice's shop rows, on saved shops)
Kind: change

_In play: with your consumable slots full, the page ranks a tarot the game won't sell you._

Worth: 20 of 9,842 saved shop and pack states, in 8 of 270 run folders; where the advice was kept it stood 3rd to 8th, never first. Since d816bc2 the bot buys tarots to hold for a blind.

BAVALL at `6ebb82f` — A tarot needing a hand led on 4 of 27 full-slot screens with an affordable one (3 of 10 exposed seeds). All four beat leaving and were blocked. BAVALL28 a5-r10-060 The World, 29 a8-r19-120 The Lovers, 43 a5-r13-079 The Empress and 080 Strength.

With the slots full the game doesn't sell you a tarot or spectral that goes on cards (button_callbacks.lua `G.FUNCS.check_for_buy_space`), nor can you use it from the shop (it needs a hand, `engine::consumable::needs_hand`). The advice lists it priced and ranked as if you could, and doesn't say so, where The Fool's row does. The shop judge turns such a buy down.

`shop_options`' shop tarots say "needs a free consumable slot" and don't rank above leaving, or are priced with the use or sale of a held card that frees one. Test level 1. Done = no shop row offers a card the game won't sell you without saying what it needs.

## Crimson Heart: the joker it has disabled stays disabled for the whole simulated round (gap 15)

Where: any
Kind: change

_In play: at Ante 8's Crimson Heart the page shows about 0% with a board that wins, and picks its plays from that._

Worth: 1 of the 5 last bosses, so about 1 in 5 of the runs that reach Ante 8. In the three Gold batches one seed met it, BAVANG06, 3 times: 79-100% before the blind, 0% at the first move, won each time (H124). Two older bot runs (A7LD1T91, BAVANG05) lost to it. Whether a play chosen on the wrong number loses such a blind: not measured. Opus 7f1ada3 met it in 5 of 25 runs and won 4, including BAVANG16, 18 and 22 from 17–21% at the first move.

BAVALL at `6ebb82f` — 6 of 45 runs met a last boss, one of them Crimson Heart (BAVALL29, won).

What's wrong, a hypothesis: the game disables one joker at random and after each hand re-enables it and picks another (blind.lua `Blind:press_play`, `Blind:drawn_to_hand`). Nothing in the engine or `sim.rs` names `bl_final_heart`, so the joker the save shows disabled would stay so all round. Without Photograph or Hanging Chad BAVANG06's two saved boards read 0-5%, without another joker 11-100%; which was disabled there isn't saved, and Nano's board, also at 0%, ended with neither.

1. Show it: the owner's three hands there (A7LD1T91 a8-r22) have Swashbuckler, then Bull, then Business Card disabled; read each with the saved joker disabled, with another and with none. For a board that reads 0%, a native run on BAVANG06.
2. Then its rule in the simulated round, as docs/design.md gap 15 sets out for the press-play step: one joker disabled, another after each hand, the parity tier's known difference gone.

Test level: docs/workflow.md step 4, on the states that meet it.

Done = the rule simulated, or the cause found to be another and written in gap 15.

## Skip-or-play's kept Double Tags: the later tag valued at its ante, its chance from the advice's own verdicts (gap 21)

Where: any (the owner's saved blind selects)
Kind: change

Not beside the other skip cards.

_In play: holding Double Tags, whether to skip now or keep them for a better tag later._

Worth: the kept side is in every verdict where a Double is held with a valued tag on offer (161 of the owner's selects with a choice). Counting it moved 14 of 51 sampled verdicts, 3 against the owner's plays. How far this refinement moves them: not measured. On 7f1ada3, Opus played instead of taking the advised Small skip with copies, then spent the Doubles on the Big three times in 52 chances across 22 seeds (BAVANG03 Rare, 08 Polychrome, 13 Negative).

BAVALL at `6ebb82f` — a Double Tag was held at 33 of 722 blind selects, on 5 of 45 seeds: the three Anaglyph ones, BAVALL13 and 21.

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
Kind: change

Not beside the other skip cards.

_In play: what a tag you already hold gives counts in the choices after it._

The deck's one rule is a Double Tag at each boss beaten (back.lua `Back:trigger_effect`), so its gaps are all in the tags. Counted already: held Rare, Uncommon and edition Tags at a blind select, and a held Investment Tag.

Worth: (b): about 12 shops in 7 of the 412d099 batch's runs, 7 of the owner's in 5. How far any verdict moves: not measured.

BAVALL at `6ebb82f` — Anaglyph is 3 of the 45 runs. For (b), no shop or blind select held a Coupon or Voucher Tag, which the bot never skipped for then; 10 shop screens held an edition tag. Over all 45 runs f804957 would skip for a Coupon 14 times and for a Voucher Tag 3 times (Anaglyph's own: 3 and 0), so (b) will come up more.

- (b) Tags still waiting that nothing reads: a held Voucher Tag at a blind select (a held Coupon and, since H138, D6 count there on the walks, not By Ante 8); in a shop a Coupon for the next shop, and an edition tag the first row didn't use up, which gives the next joker a reroll shows its edition, free ((f) of "What's left of a skip tag's jokers"). Coupon and D6 copies act one a shop.
- (e) The Doubles still to come: `kept` counts those you hold, not the one each later boss gives. It matters only where copies don't simply add up (Economy's doubling, the best of several packs, jokers past the free slots). Measure on 20 saved selects before building.
- (f) The long run plans no later skip (but `kept`), on a deck where the bot skipped 3.7 times a run (gap 39 (i) and (ii)). First find where it could turn a pick.

Test level 1: every moved verdict explained. Done = (b) counted, (e) and (f) measured, and gap 21 holds a short list "Anaglyph Deck: what is counted, what isn't".

## An LLM choosing over the advice, as a way to play this repo supports: the setup and the README

Where: local (bot runs natively; the agent runs through the owner's Mistral Vibe sign-in)
Kind: tools

_The owner asked for it ("get the llm + advisor more forefront in readme as an option this repo supports")._

What there is: `tools/botrun.py --strategy agent` with `tools/agent_play.py`: a model decides the blinds, shops and packs, one session a run, and the advice plays every hand.
- It runs through Mistral Vibe, Claude Code, Antigravity or Codex (`--agent-cli`), in a cloud session (Claude Code) and on Colab (`tools/colab_run.py`; `--models`, `--probe`). The Vibe runner (`vibe_run.py`, `BAV_VIBE_RUN`) and the list of paths hidden from the agent live in the owner's vault, so Vibe runs only on the main PC.
- Three models have played the 25 seeds; README has the results, the vault's `Arvutimängud/Balatro/advisor-bot-benchmark.md` the rest. Another batch only when the owner asks, a new model after a one-seed try: docs/development.md, "What a full batch teaches". The guide the model gets (`agent_play.py` `GUIDE`) isn't tuned on single runs of those seeds.

1. **A way to play anyone can set up:** the Vibe runner in `tools/` with its sandbox (read-only, the agent's own copy of the state, no MCP servers, earlier data hidden), no vault path left in the code, the model and thinking settings, and in docs/development.md the setup: Mistral Vibe signed in on the person's own account (its own CLI, never its key handed to other software), the game native or with a window, one command. Other agents only if the owner asks.
2. **The README:** the one command that plays this way and what it needs.

## What the live page can't say yet: whether the hand wins the blind, that keeping every joker was tried

Where: any (`tools/page_shot.py` on saved states: a headless Chrome)
Kind: tools

_In play: the page says whether Best play's hand beats the blind or is still short, and that keeping every joker was tried at Verdant Leaf._

Worth: moves no pick. (a)(1) is on every hand played, and the owner asked for it ("that would help a lot here"). How often the owner is held up: not measured.

(a) What the core must say first: (1) whether Best play's hand wins the blind or is still short (the page isn't given the chips scored so far); (2) at Verdant Leaf, that keeping every joker was tried and lost (`play.rs` `leaf_sales`), true only once it is tried past the first hand ("Gap 13's horizon at the win ante's boss"); (3) the Orbital Tag's hand, which the save has (`G.GAME.orbital_choices`) and the state doesn't read.
(b) What the options' order follows. The table's win chance is your board against the boss as each row leaves it; the ranking also counts what the shops ahead still buy (`survive`). On BAVANG15's Ante 2 shop a reroll shows 73%, below "next round" at 46%; by the ranking's own chance they are 62.4% and 62.6%. Both cold readers stumbled on it (`reviews/2026-12-24-live-page-says-less/`). To try: show the ranking's chance in that column. Not diagnosed: a Standard Pack at ×1.08 6th, under leaving, with every win chance at 100% (LK1JWUX3 a3-r5).
(c) "Left" leaves out what the joker sold to make room pays when a joker is bought (`money_after`; `committed_sale` counts only a tarot's). Whether the ranking misses it too: not looked at.
(d) How strong the board is for Ante 8's boss (the owner: "does the advisor show in some way how strong my joker board is for ante 8 boss?"). From Ante 5 the projection reads about a quarter of what boards reach (H100), so a number needs that put right and its spread said; not by one factor, since the weaker projections caught up more, and only runs that reached Ante 8 were counted.

Also open: the owner's look at one shop and one blind on the main PC after the texts were rewritten. Test level 1.

## One click on the live page: "this advice looks wrong" saves a fixture

Where: local (the live page)
Kind: tools

_Raised by the owner 2026-10-25._

_In play: one click while playing keeps a questionable call, with your reason, for a later fix._

Worth: a convenience for the workflow's first step, not a better pick. Today a state is captured by hand, often later (`balatro-advisor overrides --run SEED`), and the owner's reason at the moment is lost.

A "this advice looks wrong" button beside Best play and the shop ranking, with an optional one-line note. It writes the state the page shows (`real` in crates/cli/src/ui.rs) as a fixture in `tests/fixtures/private/` (the page has to know the path: a flag to `ui`, or the folder it was started in; never the history folder), the note with the advice shown and the time in it, `expect` empty for the fixing chat to fill. The replay test must skip or list such a fixture, not fail. The page says where it saved it.

Done = that works, `cargo test` and clippy clean, the owner has tried it in a run, README's page section and docs/design.md (if the replay test's rule changed) updated, committed as `tools:`.

## Found along the way

_Parked follow-ups ("Where it goes" above): each waits here until a direction check moves it up by its worth, the owner's word, or an `After:` from a card above. Not a card. Below them, the "Later:" cards._

## A judge of skip verdicts: the same blind select played on both ways (gap 39)

Where: any
Kind: tools

After: The shop judge's known misreadings: it leans to packs, and counts shops it never opened (gaps 17 and 23)

Not beside the other shop judge cards or skip cards.

_In play: nothing directly. It says whether the advice skips too much or too little for a tag, which nothing can say today._

Worth: two changes to how often the advice skips wait on it, in opposite directions:
- Edition tags, less: on the bot's Anaglyph batches the verdict was skip on 39 of 60 offers at 412d099 and on 20 of 60 at e5a7232 (69fb3b5, 4e40d92 and 7f53362 lie between). Mean ante 5.76 and 5.72, so the batches can't tell; H130's ten pairs couldn't either. A weak lead that it may now skip too little early: over four batches the runs that skipped an edition tag went further than those that played it, by 0.6 antes at Ante 1 (11 tags) and 2.7 at Ante 2 (5 tags), with players and versions mixed. Both BAVALL batches are after this change, so they don't show it.
- The eight tags valued last, more: f804957 skips at 48 choices 6ebb82f's BAVALL batch played, on 31 of 45 seeds.
How far either moves a run isn't measured.

A skip's worth may depend on how the rest is played. The owner, 2027-01-02: "could [it] also be a playstyle differnece, like skipping more works but only if you value some other things a bit differently". Opus at 7f1ada3 (10 of 25 won, the bot's e5a7232 2) skipped at 70 of the 244 selects where the advice wouldn't (36 of its 70 close calls) and played 6 of the 95 it would skip; it also rerolled 1.12 times a shop, the bot about 0.5. Which of these helped it, if any, isn't known. One policy on both sides only answers for that policy, so play each pair on twice: shopping as the advice does, and looking further for jokers as Opus did. If the lean differs between them, skipping and shopping belong in one card for the advice.

What to build: from the same blind select, both sides played on by one policy, the skip with its tag (a joker tag's joker in the next shop, copies by the Double Tags held), the play with its round's money and its shop, through the next ante's boss at least, its shops and packs bought alike, the same shops and rounds for both. The shop judge (`shop_playon.rs`) has the shops and the paired rounds; it lacks the tags, the blind before the first shop and packs in the shops ahead. The noise: runs not played both ways leave ±0.10 on the difference (508 blinds). The shop judge's own, for one pick against leaving, was up to 0.10 a shop at 12 trials (0.02 at the median), so about 0.01 over 30 selects before the selects' own spread; the lean looked for is at most a few points. Further than that boss it tells fewer choices apart (H121), so what a skip costs at Ante 8 stays out of its reach. Where to look first: in the three Gold batches' shops from Ante 3 the advice's first pick read ×1.31 over leaving with a free joker slot (49 shops, 13 seeds) and ×1.14 on a full row (126, 21 seeds), medians that read high as the best of several (`measure/out-shopworth2.txt`): a skipped shop likely costs more on a board that still needs jokers, and the charge of about 1% (H125) wasn't split that way.

Which starts: [H130](design-history.md#h130) played early edition calls both ways in the native game. Use more independent starts with a real risk of losing, including close calls with Double Tags held (only the reverse control had one). Use native saves or first check loading vanilla saves under Steamodded (2BTAA2XK failed on missing `play_limit`).

Start with the edition tags at Antes 1 and 2, the BAVALL selects where the eight tags newly read skip, and the 15 selects (11 seeds) where Opus skipped against a clear "play": 11 held Double Tags, ten of them for joker or Buffoon tags, and on four seeds it also wanted to keep a fading joker active (`~/.local/share/balatro-advisor/reviews/opus-7f1ada3/report.md`, "Tags"). Test level 1: a tool, no advice changes here.

Done = each of the two groups reads skips too much, too little, or can't be told at the size reached (say the size). A lean found gets a card for the advice.

## A Diet Cola bought and sold at once: its own option, not a kept one with the Double added (gap 21)

Where: any (`crates/core/src/advise.rs`, the end of skip-or-play; the saved shops with a Diet Cola)
Kind: change

Not beside the other skip cards.

_In play: a Diet Cola that costs $1 and sells for $1 is a free Double Tag, and the advice says to leave it._

Worth: on 2 of the 30 saved shops with one on offer leaving is first where the Cola should be: CFWUUN7H a3-r8 by 10%, `bot-eslt0025` BAVANG13 a1-r1-003 by 4%. By arithmetic, not run (the rank without the Cola × √ of what its sale adds By Ante 8), also a free Polychrome rental one (`7f1ada3-b6` BAVANG13 a1-r1-004, 0.945 × √1.08: 4% over leaving) and, as a pair, 3L1TV9BZ a3-r7 (Cola + Hanging Chad, 0.914 × √1.066: 3% over Hanging Chad alone, where it now reads 50% under). What a Double is worth in won runs: not measured.

What's wrong: the option is simulated as a Cola you keep, and only its By Ante 8 (`at_once`) is changed afterwards. Its chances, strength, rounds, error and money stay the kept one's: a slot filled, $3 rent a round, Baseball Card or Abstract Joker counting it, Joker Stencil losing by it. So:
- all 6 saved $1 rentals with a free slot (5 different shops) rank below leaving;
- a pair is given a joker to sell where the Cola's own sale frees the slot (3L1TV9BZ: "sell Gluttonous Joker"), and keeps its rent (`steps`, `long_of_pair`);
- one with an edition is never sold at once (`plain`), a free rental one too;
- a free one sells for $3 whatever it is (`sells`), not `Offer.sells` ($1 a rental's, $2 with a discount);
- which joker of yours a swap sells is raced before your own Cola's Double is counted (`evaluate_candidate`, `pair_sims`).

The reviewer's way: make the sale an option of its own before `valued`: your board as it is (or with the swapped joker gone and its slot free), the money less the price plus the sale, the Double on its long run. `diet_cola` doesn't need the options, so it can come first. Keeping it stays an option beside it. Then `first_ranking` may need no exception. The `s` switch of `reviews/f804957-outside-review-evidence/scratch.patch` shows the free-slot case.

Test level 1: the 43 states of `reviews/h138-last-five-tags/first-ranking.txt` old against new, `shop_judge` on the moved picks if it can read a Double (else say so). `shop_diet_cola_sold_for_a_double` then expects the Cola above leaving.

## Hieroglyph and Petroglyph: what an extra ante buys for a hand or discard every round

Where: local (the saved purchases and native game branches)

_In play: can I afford one fewer hand or discard every round for another ante to build my board?_

Worth: Opus at 7f1ada3 could buy Hieroglyph on 32 of 1,605 shop screens in seven seeds. It bought it on BAVANG06, 07, 18 and 22, and Petroglyph on 07 (15 affordable screens there). Each cost $10 and led to a repeated ante number at a boss. Two runs won, two lost. What the trade earned is unmeasured. Local report `~/.local/share/balatro-advisor/reviews/opus-7f1ada3/report.md`.

BAVALL at `6ebb82f` — one of the two was on offer on 89 of 1,777 shop screens (9 of 45 seeds), with the money for it on 61 (4 seeds). Never first, never bought.

The shop describes the cost but `plan::apply_voucher` handles neither. Trace `card.lua` `Card:apply_to_run` through the next blinds, shops and boss draw. From the same shop compare buying with the best other line through the same future ante, counting earlier deaths, skips and the lost hand or discard. Include 06 before the Polychrome reroll and 22 before the extra Buffoon packs. A repeated ante needn't give three shops.

Test levels 1 and 2, then 3 if needed. Check both resulting round counts against the game. A judge that never steps back an ante cannot decide the trade. Done when the advice values both sides with the workflow's checks, or gap 12 records the measured limit and the shop says what it leaves out.

## Best play with Mr. Bones: make a quarter of the blind when the full score is out of reach

Where: any (build the in-blind cases from the rule, the saved selects and logs are local)

_In play: when I can still save the run with Mr. Bones, Best play weighs that chance as well as beating the blind outright._

Worth: held at 15 of 348 played blinds in two of Opus's 25 runs (7f1ada3). On BAVANG13 at The Psychic, 12,000/120,000 with two hands left, three cards scored zero, then a Straight scored 11,000. The save needed 30,000. No in-blind save shows whether the missing 7,000 was possible. Local report `~/.local/share/balatro-advisor/reviews/opus-7f1ada3/report.md`.

`Card:calculate_joker` checks a quarter at game over. `sim::play_round` reports a save separately, but Best play's last-hand path and the outcome after playing on count only full wins. Trace both through the ranking and the board it carries forward. Keep an outright win that preserves the Joker distinct from spending him. Check the last boss too. The Ante 8 shop has its own card.

Level 1, including a hand where only one choice reaches a quarter, one where a full win is possible, and a disabled Joker. Check the likely saves on Sonnet 27ad520 BAVANG20 at The Eye and bot e5a7232 BAVANG13 at Ante 4 Big. Done when Best play can choose the save on the last hand and on earlier draws, and the shown chances say which result they count.

## Cerulean Bell: the simulated player plays without the card it selects (gap 15)

Where: any (the owner's Bell hands; `reviews/decks-229b15d/bell-states/` in the fixtures repo)

_In play: the chance shown at Cerulean Bell, and before it, doesn't count what the forced card costs._

Worth: the owner's saves hold 16 hands at this boss on 4 seeds; the bot met it on 5 of 15 decks' runs ([H134](design-history.md#h134)). Best play's moves for the hand on screen hold the card since 2026-12-30 ([H133](design-history.md#h133)). How far the chance reads high is unmeasured.

After each draw the game picks one card of the hand at random, unless one still there is marked (blind.lua `Blind:drawn_to_hand`), and every play and discard takes it. Best play's quick choice of which held tarot to use first (`USE_SCREEN_MAX`, play.rs) plays the hand on screen by that player too, so it can drop a use the kept card makes good; it lost nothing on the two saves where a tarot goes first, against the reference, which tries them all. In a simulated round: mark one after each draw while the boss isn't disabled, and have the player's plays, discards and Death hold it (`oracle_moves` too, so the judge plays by the rule). Then `round_unmodelled`'s line goes.

Done = the simulated hands at this boss play the marked card, with tests for a later draw, a discard and a disabled boss. Test level 1, with the player check and the parity tier.

## What the advice only estimates of a deck's rules (gaps 27 and 36)

Where: any (saved shops of the 15 deck runs, `reviews/decks-229b15d/`)

_In play: on Ghost, Zodiac, Nebula, Plasma and Painted Deck some prices come from runs on other decks. The page says which._

Worth: the 15 runs show how often each came up, one run each ([H134](design-history.md#h134)): Ghost 1 Spectral card in 12 shops, Zodiac 23 Tarots and planets of 45 shop cards (27 of 69 on Nebula and Plasma, which add none), eternal jokers offered 4 on Painted. What they cost a pick: not measured. The first all-decks batch (`6ebb82f`, 45 runs) gives more runs to count.

- Ghost: a Spectral card bought in a later shop counts nothing (`spectral_rate` only makes jokers rarer).
- Zodiac (Tarot and Planet Merchant): the extra Tarots and planets in later shops, the same.
- Nebula and Zodiac: what a planet level costs (`LEVEL_ONCE`, `LEVEL_BELOW_LINE`) comes from runs without Telescope or Planet Merchant.
- Plasma: the typical find By Ante 8 compares with comes from decks that don't balance chips and mult.
- Painted (4 joker slots): an eternal joker is priced as on 5 (`LongRun::slot_held`'s `past` stops at 0), so your first costs no slot and your fourth reads as the fourth of five.
- Painted with a Juggle Tag, and any deck's hand past 12 cards: the big hand's shorter move list (gap 20).

After the batch, take the one that came up most, and see on its saved shops whether a better number moves a pick. Leave the rest labelled.

## Mr. Bones at Ante 8: the shop works out his save, then drops it

Where: any (build a case or use the local Opus shops)

_In play: in an Ante 8 shop with Mr. Bones on the board or on offer, the options' chances leave out the lost round he saves, and there a save at the boss wins the run (state_events.lua `end_round`)._

Worth: Opus 7f1ada3 held him on 6 of 169 Ante 8 shop screens (BAVANG05 a8-r17-140 to -142 and 23 a8-r15-127, -129 and a8-r16-131). He was affordable on three more on 05. No pick effect measured.

What's wrong, read in the code and not run: `save_lift` (advise.rs) works out the last ante's share on purpose, but the block that applies it skips every option without a next-ante chance (`let (Some(s), Some(n)) = (o.survive, o.survive_next) else { continue }`), which is every option at Ante 8. The share still reaches the tie's width (`saved`).

What to change (the advice): apply this ante's share where there is no next ante. A fixture like `shop_bones_save_counted` at Ante 8 with a boss the board often loses; docs/workflow.md step 4.

Done = that fixture's options count the save, or closed with why not.

## The Ox takes the money the shops ahead count on

Where: any (saved shops and blinds)

_In play: with $100 before The Ox the advice says "next round", you play your most played hand, and the $100 is gone._

Worth: of the saved runs that met The Ox holding over $10, 4 of 4 advisor-bot runs (3 seeds; $18 to $176 before) came out with $1-7, 1 of 2 Mistral 5 Nano LLM runs did (cd39904: BAVANG19 $78 -> $4, BAVANG23 $112 -> $141), and the owner lost money in 1 of 3 (P4NKP4S7 $27 -> $0 in-blind, $12 next shop; missed by `ox.py` overwriting entry money) while keeping it in 2 of 3 (FIPKWV7K $56 -> $64, P6TPNC3T $26 -> $36 at next shop; H116). What the money would have bought: 3 rerolls a shop before it read +0.10 and +0.06 ± 0.04 over none in BAVANG24's two shops, −0.01 to +0.02 in BAVANG23's three.

What's wrong: a hand of your most played type sets your money to $0 (blind.lua `Blind:debuff_hand`; `engine/score.rs` plays it). The shop ranking's walk seems to carry the money past it, and whether Best play weighs the money against another hand isn't known; neither was read in code. The shop judge's money for the shops ahead doesn't lose by it (H116).

1. Read what the walk (`money_value_with`) and Best play (`value::Ahead`, the round's money) count of The Ox, and how the 5 runs lost the money: could the blind be won without the most played hand? BAVANG24 a7-r14, BAVANG23-8 a7-r16, BAVANG23-9 a7-r17, BAVANG19 a6-r11 (cd39904 Nano LLM, Best play hands), BAVANG19-6 a6-r15 (`reviews/rich-tie-2026-12-25/ox.txt`), plus owner P4NKP4S7 a6-r17.
2. Fix the side that is wrong: the hand played there, or the money the shop before it keeps. docs/workflow.md step 4.

Done = the money The Ox takes is counted where the shop and the hand are chosen, or closed with the numbers.

## A planet you hold ties with holding it

Where: any (saved shops)

_In play: you hold Mercury, using it is free and clearly better, and the page doesn't put using it first._

Worth: one case, BAVANG17-6 a7-r14: using it ranks 0.645 against 0.524 for holding (`beats_keep` false), the shop judge reads it +0.15 to +0.16 over leaving. Of 15 held planets on H116's screens 11 were found better used, 3 no better, this one tied. In the bot's stored advice since 981ebab (each run's own build), 30 of 82 held planets (42 situations, 11 runs) aren't told better used: 25 of them rank above holding (15 situations, 6 runs), 10 by over 5% (8 situations, 4 runs; the fixtures repo's `reviews/981ebab-outside-review-evidence/held-planets.txt`). The owner's: not counted.

BAVALL at `6ebb82f` — of the 211 times a shop screen listed a planet you hold (15 of 45 seeds), 41 (9 seeds) weren't told better than holding it and stood below leaving, 35 of them (8 seeds) with the higher `rank`.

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

## What's left of gap 39: one measure with the shop ranking, the Big Blind's multiplier, the board the Small leaves, an unvalued tag's skip, leaving shops in every walk

Where: any (the owner's saved blind selects and shops)

Not beside the other skip cards.

_In play: whether to skip a blind, where the two sides are close or the board is nearly lost._

Worth: every blind select skip-or-play shows (451 of the owner's with a choice, 230 with the Small on offer). The [native pilot](design-history.md#h130) found no losses either way through the following ante's boss on eight known benchmark survivors and two fresh starts. One boss further, playing lost 04 and skipping lost none. A general judge is still missing. A lead for one: on the owner's 78 selects with an edition tag the advice goes against their choice 27 times, 14 of them Polychrome Tags they played.

BAVALL at `6ebb82f` — the bot skipped 93 of 490 choices. 171 had no verdict and were played; f804957 skips at 48 of them (31 of 45 seeds), plays 73 and calls 50 close. Whether that much more skipping wins more isn't known, and one batch's wins can't tell. Read those skips by tag and ante on their saved blind selects; (l) is the check that would judge them.

(a) Skip-or-play on the shop's measure:
   - (a1) *The error is short:* about two thirds of what a seed moves the lead by, so 17 of 75 sampled verdicts move between close and play by seed, none between play and skip. On the Big Blind as much as on the Small. In a separate bot sample two unchanged skips did move to play (BAVANG06 and 08 Ante 1 Small on 378ffc7, [H130](design-history.md#h130)). Start with this ante's factor there. A lead: likely what the error leaves out, as `compare::over` itself reads the lead's spread right on made-up rounds of two bosses (1.01 of it at the median, a port without shop walks; the review of f95494f). One part is known: at the Big Blind with Juggle Tags held (or a Throwback) the boss's chance is simulated with them but the error reads the rounds without (`odds_one`), so it is up to 4 times too small, and 0 where your board never wins; `juggles_decide` rests on it. No saved verdict moved with it mended, at 100 rounds (12 selects). Keep that simulation's rounds: `reviews/1863504-outside-review-evidence/` (F2).
   - (a2) *A tag's pack or joker isn't counted at the next ante's boss,* where the same card in the shop is (`next_strength`). One function would serve both and the shop's four places. Tried, it turned sampled tags to skip where the owner played (against them 24 → 30 of 75; `patches/gap39a-tag-strength-2026-12-04.patch`): which is right needs a judge.
   - (a3) *The boss reroll* (`BossReroll`, gap 13 (a)) still multiplies the long run whole and closes within 3%: put it through `shop_measure`. Not counted.
   - (a4) *The play side's board at the next ante is your board as it is:* a played round's Blue Seal planets count in its long run only, where Meteor's count in the skip side's chance and strength too. Goes with (e). Not counted.
(b) *The Big Blind's multiplier is sized on the boss* (`Ahead`'s find, a heuristic), so where the boss is hard for its own rule the Big gets far more than one shop gives it: A7LD1T91 Ante 3 Small (The Club) 0.66 / 0.70 → 0.90 / 0.95 (play / skip). No sampled verdict turns against the owner on it.
(c) *A skip whose tag isn't valued could stand where it wins without the tag:* only a mod's tag since H138. What it waited for is still open, now that every tag has a value: a round skipped charges no rent and the Small pays nothing on Gold Stake, which the owner calls "running into losing". On `skip_or_play_standard_tag_weak_board` ($3, a rental Odd Todd) skipping led by 20% before its tag counted for anything, by 37% with it. Of the 31 skips in H138's 153 choices 2 would lead without their tag (a run nearly lost both ways, and one with Throwback at Ante 8). It waits for their word on rent as a reason to skip.
(d) *Leaving the first shops after a blind as one more policy of every walk:* tried, not kept (`patches/gap39-walk-leave-ladder-2026-12-02.patch`): it moved 30 of 57 fixtures' numbers and broke `shop_hermit_held_while_poor`'s hold. Apply it with gap 16's hold-to shop chosen by the walk (its lean (b) broke the hold), then the shop check and judge.
(e) *The play side's Big Blind and boss are played from your board as it is:* what the Small's round leaves isn't carried (a joker that grows or fades, The Pillar's cards). Chaining the blind on offer too ([Small, Big, boss] on `Ahead`) would carry it. Not measured. The line that plays the Small and skips the Big carries it since H126, so at The Pillar playing every blind reads high beside it.
(f) *In the shop, both sides' walks should start in the shop you're in* (`money_walks`' debug_assert refuses a skipped blind with a shop here).
(g) *A test in code* of the play side's lift before the Big: only fixture `skip_or_play_big_blind_decides` guards it.
(h) *`before_boss` has two formulas,* under three wins of the boss alone and above; where the two sides fall either side of it on a board the Big grows, the growth counts on one side only. One formula: the Big's own chance always, times the growth factor only where the paired runs show it (`compare::better_by`).
(i) *A shop's walks play every blind ahead,* so a skip right after the shop isn't in its money. The owner (BAVANG15 a3-r5) skipped for a Handy Tag that paid $39: "why it didnt suggest grabber and all that if i could just go for a skip right after the shop and get all that money". Not counted.
(ii) *Throwback's skips at the next ante's boss* are counted one too few when both blinds are skipped, and not at all when the Small is played and the Big skipped: BLZMQ7NJ Ante 6, the only one of 34 saved selects with Juggle Tags that holds a Throwback, reads playing 4 to 5 times too low on two seeds of three, and "skip both" turns to "close" on one. Count the skips each line makes, in chance and strength; `reviews/1863504-outside-review-evidence/` (F1, `probe.patch`). Also: the long run projects no later skip (`event_cap`: none for `SkipBlind`), so its growth isn't seen ("should skip evaluation take into account throwback scaling in case i have it"). Not counted.
(j) *The next ante's chance reads low:* measured in [H132](design-history.md#h132). The parked next-boss card tests hand levels. See (a2) for the tags.
(l) *The judge of skip verdicts* (which (a2), (c), the kept Double Tags and H125's open question wait on) is a card of its own, "A judge of skip verdicts: the same blind select played on both ways (gap 39)".
(m) *At the Big Blind with Juggle Tags held,* the skip side's boss still counts the Big Blind's hands before it (`RoundStart::later`, read by Loyalty Card), and its chance is floored at your board's own, which held cards can break (Blackboard). Not counted. There the Big's own cards aren't charged at the boss either ((e)), so after a Small's "skip both" the Big can say play before The Pillar and the bot stops halfway: 1 of 8 built from saves (BAVANG01 Ante 3, $12: the Big read at 0.74 there, 0.47 from the Small; H126).
(n) *The bot reads a blind select on 100 rounds,* the page on 300. On six nearly lost ones 300 took 10-22% longer (H129), as most of the time is elsewhere, so every select on 300 may be cheap. Not timed on ordinary selects, nor how many verdicts it moves.
(o) *An Investment Tag's $25 adds half as much by Ante 8 when you skip the Small for it as when you skip the Big:* the walk gives it only the room left below the interest line after the ante's cash-outs, before the finds are bought from them (`LongRun::walk`). One line: give it the room money in hand gets, the line less what the walk starts from. It moves a Small skip's lead by about 4%; of 8 selects run it turned one verdict, already at the edge of close. On offer at the Small in 9 of the owner's 471 selects with a choice (8 seeds) and 22 of the bot's 1,572 (4 seeds). Test: $25 at the boss from the Small is worth nearly what it is from the Big; `a_held_investment_tags_money_is_on_every_walk_and_a_second_one_adds_less` passes with it. Don't pay the whole sum before the finds (tried and dropped, H122). Second, up to 5% and no pick: past the planet-level cap its money buys packs in shops before it is paid. Both built as switches (`M1`, `M3`); with a blind behind, `ratio_later` still pays it a shop late (read, not run). Two smaller ones, one on To the Moon (`M4`), are in the report: `reviews/2c16560-outside-review-evidence/` (`synthesis.md`, `probe.patch`).

Start with (a1)-(a4) by their worth, then (b), (e), (f), (h), (d); (c) only on the owner's word. Test level 1: the snapshot; the owner's samples with their choices (`patches/gap39-owner-samples-2026-12-03.txt`); the shop check where a walk moves. Code: advise.rs `upcoming_spec`, `Ctx::with_ahead`, `hold_plan`, `shop_measure`, `rank_options`; value.rs `Ahead::with_lifts`, `walk_policies`, `money_value_by_shop`.

Done = (a1)-(a4) done or parked, the Big Blind's lift sized for the Big, the play side carries what the Small leaves, both sides' walks start in the shop you're in, and (d) is judged.

## What's left of gap 30: is a dollar priced right in this ante's blinds ahead?

Where: any (the owner's saved hands and shops)

_In play: with little money and a blind still ahead, Best play's full answer can give up win chance now for a few dollars, counting on what they buy before the boss._

Worth: not measured. On the raised blind (I6XKKH65 a5-r11, $7) it decides 2 of 6 positions, up to 4.5 points for $4. The 76 other hands sampled with a blind ahead can't say: none had a likelier move for over $0.11 less (H107). The shop ranking uses the same reading.

(a) First, is `value::Ahead::dollar` (+12% to +15% for $10 at those trades) right? Not shown either way: the judge's 0% to 4% is the boss's chance alone, from $28 and one shop; the near part's is through the Big Blind and the boss, from $7 and two (H107 lists the differences). Cheapest check: the ranking's own `leave` on the shop after that blind at $28 and $38 (`gap30_shop` in `patches/gap30-dollar-weight-2026-12-24/`, never run there), which parts the money's reading from the setup. Then play both moves of a trade on from the boards and money they leave, The Pillar's marks kept, through both shops, and count the runs that win both blinds. `gap30_judge` doesn't do that as it is: its `leave` buys nothing in the first shop, "spend" stops at 3 rerolls, and `whatif::chained` reads each blind apart. On four poor shops with one shop before the boss the reading agreed with "spend".
(b) Neither pass counts what money does at the next ante's boss, where the judge found most of its worth. If (a) shows the near part high, this may have to go in with it.
(c) The quick pass counts only the part by Ante 8. Give it the near part only after (a).
(d) Moves beside the pick that were dropped early show their chance on fewer rounds, so a worse move can read 100% beside a 94% pick (GA74B7U3 a5-r12, quick pass): leave the number out, or play those moves on. The page's text only.
(e) How often does the choice come up? Before changing the price, look through the owner's saved hands with a blind ahead for a likelier move that pays less: Lucky and Gold cards and money jokers (`tools/find_saves.py`), Gold Seals (a search of its own).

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
- (i) The option's own board still multiplies the finds' gains (`Kept::together`: a bought ×1.2 replaced by a find at ×1.5 reads 1.6), and a joker a later find replaces is charged in full. Check the same buy before and after: Opus 7f1ada3 BAVANG11 a6-r9-079 to -080, Bull for Luchador shows 60.4% through the ante, then leaving shows 33.1% before any round passes. Cause open.
- (ao) This ante's boss and the next ante's are walked apart, from the same money left and the same row (`survival_with`), and the two chances multiplied: the same dollars, and one joker's place, can go to one find at the first and another at the second. (The boss reroll's $10 is one such case: "This ante's reroll and the next ante's paid from one walk's money".) What it moves: not measured. Where it was noticed, which doesn't show it moving a pick: the bot's BAVANG18 at e5a7232, a6-r13-084 (`bot-colab-split-e5a7232-a7/shops/BAVANG18`; $92, a full row, three of its five Eternal). Loyalty Card over Wrathful Joker came first, though its ×4, on the 6th hand, can't fire at the boss that was next with 5 hands: 52% → 1% there, 55% with the finds, 67% by rerolling instead. That lead was luck: 2 wins in 33 rounds at the next ante's boss; on three other seeds, with none, it came 5th. The next ante's boss read 25% with it and 13% on the screen after the buy, on the same two wins and about the same money. That fall isn't (ao)'s, whose walks are as separate there; (i), which acts only before the buy, is the likely cause, not traced. Rare: of 232 single jokers bought with a next ante ahead (the 412d099 batch and the first 15 seeds home of e5a7232's), 2 cut this ante's chance before finds by 10 points or more.
- (k) Finds read a little better can make the walk worth less, likely as its bar is chosen before how often it rerolls (`walk_policies`). Choosing the bar again after moved 8 picks of 144 shops, −0.054 of a chance to get through in all. Parked: reopen when the shop judge puts an option that sells a joker or frees a slot above the pick on a full row (`patches/gap17b-*`).

- A find that only the replaced joker's sale would pay for isn't bought on the walk (the price is checked before the sale; the game lets you sell first).

*Past the cap* (`Spending`, `LongRun::swap_ratios`)
- (ab) A row full now that the long run doesn't see full: an option is read with no sale (`long_mult`), while buying it sells your weakest joker, maybe one that lasts. Use `evaluate_candidate`'s `sell_index` there, over `sold_base`. A skip tag's joker is read the same way since H128 (`TagFinds::gone`): of 67 full rows at a blind select, a place comes free on 36 and 7 leave something uncharged.
- (ad) A joker on offer is worth at least what selling it later gives (`floor_for`); yours to swap have no such floor. (ag) A Negative rental that runs out or is let go has its rent paid on to Ante 8. (ah) A pair's two aren't places a find may take. (ai) Your own DNA's copied card counts in `long_of_grown`, not in the boards it's compared with (`l0`, `sold_base`).
- (aj) A joker only the second long run lets go keeps its rent to Ante 8. (ak) One let go or run out, replaced by an Eternal or a pair, stops its rent and money at once, so such a swap reads low. (al) A rental that runs out saves its later rent when sold now, up to $3 a round, counted nowhere; one Hex or Ankh destroys is paid its sale.
- (am) Two of your jokers that read alike go by their order in the row (with (y)). (an) The shop check past the cap ran on samples only of the full rows (77 of 265) and the win ante (24 of 100).
- (q) The slots of your jokers that run out are read free from the walk's first shop. (v) An option's By Ante 8, which `Spending` reads its joker by, has its price and floor in it; a Buffoon pick or a tag's joker is always swappable, though some come Eternal.
- (ap) Four on jokers that run out, sized by the outside review of f25c77d: 199 of 9,418 saved shops and packs can show the first, by at most 1.3% of By Ante 8, no order changed. An option that buys over a joker that runs out hands that joker's rent, money and sale to the one it buys (`Spending::rerolls`, `left.pop()`); `LongRun::ends` pays a sale for a joker used up in the same round its sticker runs out, where the game destroys it (9 saved); a rental already worn off is charged one more round's rent before the walk sells it (1 saved); a find's loss counts ×0.6 after the best find like its gain, so a joker below ×1 can be replaced by a weaker one. The first and last are built as switches (`pop`, `neg`): `reviews/2026-12-23-f25c77d-outside-review-evidence/` (`trial.patch`).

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

A won round's value weighs the two (`RoundGoals::value`: `per_hand` times the dollar's weight, against `grown.long` and `grown.ahead`). "What's left of gap 30" (a) asks whether the same dollar is priced right in this ante's blinds ahead: read it first, and don't change the dollar in both.

1. Is it a choice? Play such blinds on from their blind selects and count how often Best play passes up a hand that wins sooner at the same chance.
2. Is it the right one? From the shop after, play on with the same rounds twice: as saved, and with k dollars more and Green Joker k Mult smaller (`gap30_judge` in `patches/gap30-dollar-weight-2026-12-24/` adds money; the Mult is new). Growth pays late, so read past the next ante's boss (`patches/judge-antes-2026-12-25.patch`, `BAV_PLAYON_ANTES=2`; fix its `$0` `Judge::round_money` bug past `past >= 1` first, H121); its error on a single buy was 0.017 to 0.042 (H121), so size the difference first.
3. Shops from several seeds, short of money and comfortable, with and without a copy of Green Joker, early and late: does the answer turn with the money?

Done = both sides measured on several seeds, with what Best play reads for them. If it's wrong one way past the noise, fix the part; if the noise hides it, say how large it could still be and close the card.

## What's left of gap 10: one pack valuation

Where: any

_In play: a pack is worth the same whether you see it in the shop, get it from a tag or have it open._

Worth: not measured as picks moved; (a) and (b) are the likeliest to move one. The owner: "we dont want to value them in 2 places?"

- (a) A card picked from an open Standard Pack counts at this ante's blinds and By Ante 8, not at the next ante's boss, where the same card in the shop's pack does (docs/design-history.md H119): a pack can be bought for a card its open list doesn't put first. At this ante's blinds it's also played without counting it for Steel Joker, Stone Joker, Erosion, Driver's License or Hologram (`with_card`; `added_card_rounds` does both, Hologram by its name in the valuation, which design rule 5 keeps to the engine). The shop's pack leaves Hologram's growth out at this ante's blinds before its hardest (they stood at 96 and 97% on the two shops read). By Ante 8 neither counts what a card adds to Hologram (`grow_antes`). One function for both, with the shop's.
- (b) An Arcana, Spectral or Celestial Pack's chance at the next ante's boss is read off its scores there, which for one playing card came out 0.3 to 4.5 times its size (H119; not measured for these packs), and its best card is picked and valued on the same rounds. Measure it on their cards first.
- (c) A shop pack, a tag's pack and an open one valued by one function (a tag's still has its size in code; the Standard Tag's is valued as a shop's since H138).
- (d) `Spending` counts a Standard Pack as 0: counted, no first pick moved on 12 shops holding $58-169.
- (e) Hone's and Glow Up's value leaves out a Standard Pack's cards' editions: payable in 25 of the bot's shops, never clear of leaving, within 5% in 7.
- (f) The shop judge can't play a Standard Pack, so H119's moved picks have no verdict. A test set for adding it: the 22 recommendations on the spending card, including BAVANG08 at $6 before Ante 2's Small Blind (Opus 7f1ada3 left, e5a7232 opened Jumbo Standard).
- (g) The bot plays out a shop's Standard Pack behind an open pack for nothing: `analyze --bot` simulates it, then drops the row, 1.7 to 2.0 s of 10 to 14 on three states, the same options without. 214 of the advisor bot's saved open packs have one behind them. Leave it out there, its By Ante 8 rounds too; `tests/bot_mode.rs` stays the same. In the same report: no test fails when the card's luck at the next boss is left out of the ranking's error, and the finds in this ante's shops read a pack's strength off chances from different rounds (0.3 points of rank, no pick; ×1.16 at 100 simulations, ×1.11 at 1,000, on BAVANG24-14 a2-r3). Its card's average score is only ×1.04 there, so whether a find should go by its chance or its average is open, for every option told by its chance. `reviews/36b74e1-outside-review-evidence/` (`synthesis.md`, `probe.patch`).
- (h) `Spending` weighs the pack kinds by a hand-typed table of the small packs (4, 4, 1.2, 0.6, 4), a Coupon Tag's shops by the game's weights of all 32 (`pack_odds`, data/game.json): one table. It moves shop rankings past the money cap, so it needs the shop check.
- (i) The money's walk offers no Buffoon Pack at its price in any shop, only one a Coupon Tag makes free (H135), so a Coupon reads high at the bosses where the pack was payable. Offered at its price in every shop, it moves every shop's walk: the shop check and judge.

Scripts: `patches/gap10-standard-2026-12-24/`. Test level 1.

## Packs at Ante 8: the owner opens them, the advice leaves

Where: any (Ante 8 shops)

_In play: in the last shops of the run, whether to put the money left into packs._

Worth: a lead, not a diagnosis. The owner opened 43 of the 50 packs they could pay for at Ante 8 (11 runs); the bot's advice put leaving first on all 21 of its saved Ante 8 visits (8 runs), 15 with a pack it could pay for.

BAVALL at `6ebb82f` — On 4 of 57 Ante 8 screens with an affordable pack (2 of 7 seeds), leave led at $25+ with zero shown for leaving. On BAVALL32 a8-r21-112 both Celestial packs ranked above .03000 but neither beat keeping beyond noise.

Most of those bot boards stood above 90%, where little more is needed; 4 of the 15 under 30%, one holding $103 at 3%. Look at those first: does the pack's best card, at the win ante's own rounds, lift the chance by more than the advice says (H119)? Money has no later use there. Script: `patches/gap10-standard-2026-12-24/ante8.py`. Test level 1, then 3. Check the last-shop rerolls on gap 13 (b) alongside packs, including boards where the money itself scores.

## The simulated player at The Mouth, what's left: up to 13 points under a careful player

Where: any (the player benchmark's `_mouth` boards)

_In play: The Mouth reads harder than it is on some boards, in the blind and in the shops before it._

Worth: a slow, careful player (the oracle) wins 13.0 ± 2.8 points more on the Pair board with 1 discard, 12.5 ± 3.5 on Card Sharp's with 3, 4.5 or less on the other 4-hand ones. On the owner's saved hands the blind's row still reads 20 points under Best play on V7Q6FBFM a2-r6, 12 on 35K1TYBU a3-r7.

1. Start here: read each later hand as what a play of the type leaves, not as a whole new deal. Now the player locks High Card too often (-20.5 on BAVANG17-6 a2, -13.0 on BAVANG09 a4). H123 tried it and lost a third of the gain to a slip: where the type wasn't made again, the discard or junk hand after it read the hand from before the play, so it always found it. With that corrected the gain over the old player is +3.60 ± 0.09 points on the owner's boards and +2.89 ± 0.04 on the bot's (now +3.75 and +2.81) at about the same time a round, and those two boards win 31 and 16 points more than now. Not every board: 19 of the owner's are clearly worse than now and 6 better (worst -8.2, MXW8ATQD a4), 55 and 32 of the bot's (worst -6.5). Built as `BAV_LOCK=afterfix` in the fixtures repo's `reviews/9c4c22a-outside-review-evidence/probe.patch`; not run: the player benchmark, the oracle, picks. If it is built, H123's "Tried" says so.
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

## What's left of gap 32

Where: any (the owner's and the bot's saved packs and blind selects)

_In play: whether a card you hold is used, held or left to fill a slot._

Worth: small, by what has been counted (gap 32 "Left", docs/design-history.md H105).

BAVALL at `6ebb82f` — For (a), slots were full on 114/1,777 shop screens (12 seeds), 69 with consumables on offer. The bot could not make seven top-ranked tarot purchases across six seeds. On BAVALL23, 29 and 32 a card occupying a slot at that point also appears by name in `blind_cards.left`.

- (a) Holding is charged nothing for the consumable slot it fills, and a full slot stops the bot buying a planet or tarot. 75 of its 406 shop screens with a card hold two or more. On the bot's shops with full slots and a held card not worth using, count where a planet or tarot on offer ranks above leaving; charge holding, or give a planet worth nothing its use (or its sale, $1 and the slot, which is no option today), only where a first option moves.
- (b) A held card that goes on cards, beside an open pack that deals a hand, is told from never using it, where a blind weighs it against its best on a later hand (`LongRun::use_or_keep`, `kept_decks`). Of 14 of 80 saved packs with a target worth it, keeping was better on 2 (3% and 14% by Ante 8), which the advice holds only by its 3% margin. Value it as the blind does; keep that only where a first row moves. The bot uses no held card beside a pack.
- Only where those meet them: (c) the shop judge plays no "hold X" with no pack open (`judge_option`); (d) a Buffoon Pack's joker picked only to sell isn't an option (it would lead on 5 of the bots' 299 packs, for $1-4); (e) the judge plays a joker bought into a full row with a sale of its own choosing where the option names none, and a perishable on offer as one that doesn't perish; (f) a held Planet X, Ceres or Eris before its hand was played has no row and isn't said not modelled. (g) moved up: "A pick from an open pack is valued with what the money and slots left buy in the shop behind it". For (d), Opus 7f1ada3 BAVANG06 a6-r12-108 took Half Joker over skipping to sell it.
- (h) With Observatory, using a held planet keeps its ×1.5 (`planets_held`), so the page says to use one worth more held: on a made-up shop (Mercury held, Pair at level 8) using it reads 15% above holding while the typical hand falls from 4275 to 3430. Take that one out, in the chances, the next ante's strength and By Ante 8. No saved game owns Observatory: do it when one does, or with (a). Not beside "A planet you hold ties with holding it". Smaller, in the same report: `rank_on_screen` can give a card clearly worse than holding the "≈" of the card above it; the page's first ranking has no row for holding beside a tarot and a planet (2 of the owner's 2,105 saved shops); a planet with no clear gain still says "use it before the blind" to an LLM player; fixture `blind_select_held_judgement` passes without a row for holding, and the bot's "hold" lines have no test. `reviews/981ebab-outside-review-evidence/` (`synthesis.md`, `probe.patch`).

Done = (a) and (b) fixed, or their counts in gap 32 with why not.

## What's left of gap 6: why risky blinds are won more often than shown, on the boards the leads name

Where: any (saved blinds, `tests/blind_odds.rs`)

_In play: a risky blind is won more often than the page says; why isn't known._

Worth: small if every board reads low alike: raised by about 5 and 10 points, the at-risk blinds clearly move 6 and 9 of 95 shops' top picks (H110 says 4 and 6: miscounted) and no skip verdict (docs/design-history.md H110). What a chance read low only on some boards moves: not measured.

BAVALL at `6ebb82f` — Best play on the first move gave 187.7 expected Big Blind wins against 196/205 actual. Ante 5 Big alone had 24/27 against 19.49. The marks overlap.

What's wrong (gap 6, "Blinds at risk"): blinds shown at 10-90% are won 11.3 ± 4.2 points more often than shown. Two leads, found after the fact: the bosses that turn cards down (the oracle +8.2 ± 2.0 over the simulated player on 15 blinds, The Fish and The Wheel most) and Blackboard (Best play +19 of 100 rounds on 5 blinds of two seeds, the oracle nothing there).

[H132](design-history.md#h132) adds 26 risky next-boss arrivals, 15 seeds, picked after seeing the aggregate. The bot beat the simulation by 27.6 points there. The oracle gained 2.4 [−1.0, 5.7]. Use these for diagnosis only (`reviews/next-boss-2026-12-28/bosses.tsv`, 10–90% over 256 rounds).

Put the simulated player's moves beside Best play's on the same deals, in the rounds one wins and the other loses (BAVANG10-9 a6-r15 and BAVANG10-10 a6-r17 for Blackboard), and the decisions the oracle takes over under The Fish and The Wheel (gap 25 (a) has what was tried). A fix is a rule for what the score reads, not for one joker, judged on boards the leads weren't picked from.

Before the next change to `play_reach`, add bench boards with a held-card reader and Banner or Mystic Summit: none has both. Five are in the fixtures repo's `reviews/91889e2-outside-review-evidence/probe.patch`.

Done = each lead explained by the moves that lose the rounds, with a fix or its worth, or recorded as noise on fresh blinds.

## On the last hand under The Hook, a play that wins only on average counts as a sure win (gaps 6 and 15)

Where: any (`crates/core/src/sim.rs` `play_reach`, `policy_core`'s `ChaseRound::now`; `engine/score.rs` `ScoreEval`, `pressed`; docs/design.md gaps 6 and 15)

_In play: at The Hook with Baron, Blackboard or another joker that reads the cards you hold, the win chance reads low: the simulated rounds play a last hand that The Hook can break, with discards left to look for a safe one._

Worth: on the player bench, counting only what surely reaches wins +7.6 ± 0.3 points on held_hook_1h3d (74.1 to 81.7%), and with four hands and 3 discards +1.1 ± 0.2 there and +0.5 ± 0.2 with Blackboard; boards without a held-card reader don't move. The owner's saves have a hand at The Hook in 16 of 53 runs, 3 of them with such a joker; no pick or chance moved on the three hands tried (all near sure). Report: `reviews/91889e2-outside-review-evidence/` (`synthesis.md` F1, `runs.txt`, `probe.patch`).

1. Playing now, and the hand a dig leaves, count the share of the cards The Hook could take with which the score reaches, in place of all or nothing by the average. `pressed` scores every such set already. Counted as half, an average that reaches won 6.0 ± 0.5 and lost on none of 15 boards; as nothing, the most, but Blackboard's one hand read −0.2 ± 0.2. Not the plans' completions by what's sure: tried, no better.
2. Add the bench boards xblackhook and xsteelhook (`probe.patch`), and cut the sentence in gap 15's "Left" this closes.

Test level 1, and the player bench with the oracle's gap on the Hook boards. Done = 1 in with a test that fails today and no Hook board worse, or closed with the numbers.

## At The Mouth the hand to lock is picked with the last round's Ancient Joker suit (gap 6)

Where: any (`crates/core/src/sim.rs` `with_lock_deals`, `Dealt::plays`, `lock_instead`, `with_fillers`)

_In play: with Ancient Joker, a shop's chance through The Mouth can read low._

Worth: small in count, large where it hits: 22 and 12 points (two seeds) on one of the bot's 47 boards with Ancient Joker or The Idol (BAVANG09-8 a4), 5 or less on the rest, none on the owner's 5. Report: `reviews/9c4c22a-outside-review-evidence/` (`synthesis.md` F2, F6; `runs.txt`, `probe.patch`).

1. Rounds played one after another draw a new suit for Ancient Joker and a new card for The Idol, but the 64 hands were scored on the old ones (`lock_instead` only takes them out of `by`). Score them on the round's own: once for each suit or card drawn, as `Dealt::at` does for Loyalty Card's places.
2. `with_fillers` can top a High Card up into a Pair of the same score (5♥ 5♦ 4♣ 3♠ 2♦, High Card at level 2: both 40), and The Mouth can lock on the Pair: keep the hand type while the next hand locks.

The same report's Loyalty Card fault is in "The shop judge's known misreadings". Test level 1, and the player benchmark unchanged. Done = 1 and 2 with a test each that fails today.

## At The Psychic with 15 cards or more, the simulated player fills a play up into a worse hand (gap 20)

Where: any (`crates/core/src/sim.rs` `strong_plays`, `best_play_strong`, `in_more_suits`; `advise.rs` `starts_big`)

_In play: with Juggle Tags at The Psychic, a chance shown too low and a pick made on it, most of all with Blackboard._

Worth: rare, large where it hits. 16 cards at The Psychic, made-up boards, against trying every play: −13 and −23 points of a round's chance with Blackboard on a mostly black deck and a level 8 High Card or Pair, 0 to −3 on a normal deck or without it. None of the 8 hands of 15 cards or more saved from play (2 seeds) is at The Psychic. Report: `reviews/d03c47d-outside-review-evidence/` (`synthesis.md` F1-F5, `runs.txt`; `probe.patch` has each fix as a `BAV_FIX` switch).

1. Where every card counts, `strong_plays` fills a play up to 5 with the cards least worth keeping, whatever hand that makes: a level 8 Three of a Kind becomes a level 1 Full House. Add the fill that leaves the hand as it is, and fill up the plays that hold every card outside some suits too; giving no free places to a play that scores 0 only saves time. Tried: −1.8 ± 1.1 and −2.3 ± 0.9 on the two bad boards, +2.0 and −1.4 (± 0.8) without Blackboard, a round no slower. Left: on the black deck about 1 in 10 random hands with a level 8 Pair still misses its best play.
2. Flower Pot counts a debuffed card's suit (card.lua `Card:calculate_joker`), `in_more_suits` doesn't: 29 of 400 random 17-card hands missed under The Head, 3 with it let in. Seeing Double doesn't count them. One Wild card can also be taken for two places there.
3. `a_big_hands_strongest_plays_hold_its_best_play` never levels a hand, so it can't see 1: give it levelled hands, The Psychic with Blackboard, and Flower Pot under a boss that debuffs a suit.
4. `starts_big` gives the Juggle Tags to every round listed; only the next one played has them. A note's text, no number. The comment on `SUBSETS_MAX_KICKED` leaves out Raised Fist, Hiker, and Square Joker with a copy joker or The Tooth.

A lead on time, not measured: the search sets the board and the hand's masks up anew in each of its up to 11 passes.

Test level 1; hands of 14 cards or fewer unchanged. Done = 1, 2 and 4 with a test each that fails today.

## What's left of gap 31: a held Aura, a refused use with no move without it, buying with the slots full, a use beside a tag's pack

Where: any (the bot's native game for the last check: `tools/livecheck.py`)

_In play: nothing on the page; the bot leaves a card the advice would have it take or use._

Worth: small. In the 412d099 batch (e) and (f) came to 3 refusals in 2 of 25 runs. On e5a7232, (f) logged 17 warnings across four Charm Tag skips in 3 of 25 runs (BAVANG07, 16, 19 twice). Each tarot was used later. What the delay cost isn't measured.

BAVALL at `6ebb82f` — For (e), a tarot needing no hand led on 3 of 17 full-slot screens offering one (3 of 6 seeds). Planets (34 full-slot screens) and Ankh (5) never led on those offers. For (f), held Saturn once and Justice twice were blocked beside tag packs on two seeds. For (g), BAVALL38 a8-r17-120 put The Tower first without targets by a rounding difference.

- (b) When the game refuses a use Best play names, the bot plays the best of its 4 listed moves without a use; in 8 of the owner's 26 such states all 4 use it. Give it a move without the use (the list, or a second analysis).
- (c) A held Aura can't be given its card through BalatroBot's `use` (use.lua). None in 130 of the owner's blind states. Only if it needs no fork.
- (d) Done for the cards in hand ([H134](design-history.md#h134)). Left: a card worth drawing (advise/play.rs, `same_kind`) and what a face-down card could be (`HandInDeck::new`'s `down_draws`) are still matched to the deck by kind alone, so one with bonus chips or played this ante can be valued as its twin. How often: not counted. One helper for the three: the card itself first, then one of its kind.
- (e) With the consumable slots full the bot can't buy a planet or tarot it would use at once, where the game's "buy and use" needs no slot (button_callbacks.lua `can_buy_and_use`; BalatroBot's buy.lua refuses).
- (f) A held tarot the advice would use on the hand a tag's open pack deals stays held: BalatroBot's `use` works only in a blind or a shop (use.lua `requires_state`).
- (g) Check e5a7232 BAVANG21 a6-r13-073: The Devil has no good target and none named, but edges skipping by rounding and the bot reports a missed pick. One such warning in 25 runs. Check how a pick without a legal target gets above skipping.

Code: tools/botrun.py `take`, `why_not_tarot`, `tarot_to_use`, `play_hand`, `USE_CANT_SELECT`; advise/play.rs `alternatives`. Check with tools/botcheck.py, then tools/livecheck.py. Done = each fixed, or said why not in gap 31.

## The joker to sell is picked before checking its sale pays (gap 23)

Where: any (`crates/core/src/advise.rs` `evaluate_candidate`, `pair_sims`, `shop_hold_plans`, `debt_notes`, `emperor_makes`; `crates/core/src/plan.rs`)

_In play: a joker you could pay for by selling one of yours reads "can't afford" because the advice picked another one to sell; ticking two jokers "as if bought" can show six in five slots._

Worth, of 2,106 shop saves of the owner's and 5,375 of the bot's: item 1, 7 and 53 have a full row and a joker on offer that some sales pay for and others don't; item 3, 324 and 810 can show it; items 2 and 5, at most 43 and 69; item 4, none. How far a pick moves: not measured. Reports: `reviews/2026-12-24-12f6671-outside-review-evidence/` (items 1 to 5, its lines at 12f6671), `reviews/0625b26-outside-review-evidence/` (item 6, at 891e47f).

1. The joker sold for a buy is raced, or forced when one has perished, without asking whether its sale pays (`evaluate_candidate`); "can't afford" is read off that one sale. Race the sales that pay; if none does, "can't afford" as now.
2. A pair's two sales are made in one order, the dearer first (`pair_sims`' `steps`), so with Credit Card first the pair can be missing. Try both.
3. `plan::apply` adds a joker without checking for room when the one it was to sell is already gone.
4. `shop_hold_plans` wants cash left, so a Hermit or Temperance bought on Credit Card, or free in debt, is never offered to hold. Use `can_pay`.
5. Two "not modelled" notes stay silent: Credit Card on offer and a joker only its credit would pay for (`PAIR_NOTE`), and an open pack with the shop behind it (`debt_notes`).
6. `emperor_makes` with 3 cards in 2 slots says The Emperor makes 1 tarot where the game makes none: add `held` before the clamp. No saved state.

The same reports' faults in the shop judge are in "The shop judge's known misreadings". Test level 1: a unit test for each, the shop check on item 1's 60 states. Done = 1 to 3 and 6 fixed, 4 and 5 fixed or named in gap 23 (d).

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

## The history judge's BETTER or WORSE on a pick that uses a consumable can be luck

Where: any (`crates/core/tests/history.rs` `history_judge`, `history_picks.rs`; advise.rs `use_on`, play.rs `NamedMove::read`; docs/design-history.md H91 and H114, docs/decisions.md D12, docs/workflow.md step 4)

_In play: nothing directly; a history check says when its verdict on a pick that uses a tarot may be luck._

Worth: items 1 and 2 first, before a history check next leans on a pick that uses or keeps a consumable: of 41 such pairs 3 read clearly opposite at the two seeds, and of the 5 that got BETTER or WORSE 2 are clear on four fresh seeds. No check has rested a decision on one yet. Reports: `reviews/2fe614a-outside-review-evidence/synthesis.md`, and for 3 and 4 `reviews/fix-forward-cards-2026-12-27/` (b86f4db's).

1. A pick that uses a consumable on cards gets a verdict its ± can't back. The ± leaves out the luck in what its deck is worth by Ante 8 (`LongRun::use_or_keep`, 300 projected rounds): LVZ4W3KB a2-r5 reads +3.6% to −3.0% over six seeds, each ± 0.05%. Six seeds, the header's remedy, are read by the same rule, every seed clear by itself, so a real loss is called less often the more seeds run (a true −2.7% at ± 1.0%: 57% of the time at two seeds, 19% at six). Likely fix: the mean over the seeds with the error from the spread between them (few seeds: Student's t); from two seeds print the readings and how many more it needs, no verdict. Say it in the row, workflow step 4 and D12; put H114's five verdicts right by it. Whether plain pairs need the same isn't known.
2. A pick that keeps its consumable is judged with the use the judge would make of it; where that is a card the pick plays, it never uses it and reads far worse (H122): LK1JWUX3 a6-r14 (save 1792352000676), −22%, −30% and −31% at the three seeds where it was, −4.9% where it wasn't. Say it in the row, or read that seed "?". And history.rs's header says neither side's target was chosen on the values it's judged by: not so for a pick that keeps the consumable (15 of the 41 pairs, no lean shown).
3. `BAV_JUDGE_SEEDS` takes one seed or a repeated one, and the verdict then reads "every seed gives it". A verdict only with two distinct seeds, and `history_picks` records its seed beside its picks for the judge to check.
4. H91's experiment (`patches/judge-seed-experiments-2026-12-23.patch`) changed the whole analysis seed, which also picks the joker order: count how many of its 58 pairs change joker order by seed, output under `reviews/`.
5. A named use: (a) `use_on` takes the first of two cards alike only when no card in hand is face down, so one move can read two ways (4 of 275 saved hands). (b) Medium named on a card is judged as a seal that does nothing, instead of "?". (c) `NamedMove::read` lets "play 3 [] on 1" through. (d) `target_of` names cards by label: with an old picks file, two seeds that use a consumable on two cards alike but for one played this ante read as the same move. Compare the places.

Test level 1: item 1 on the readings in `reviews/judge-own-targets-2026-12-24/`, no new runs; items 3 and 5 unit tests. The advice unchanged (snapshot).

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
- (j) A Negative Tag beside a joker that gives hand size, or an Abstract Joker (55 saved selects, 12 the owner's; on the 25 run with both fixes no verdict moved, two values by ×1.006 and ×1.011; on small made-up rows 6 points of the ante's chance, and ×1.25 for ×1.52 By Ante 8): `find_there` and `edition_now` take the joker you'd sell off the board but not its hand size, hands or discards off the round (`apply_mods`, as `Ctx::odds` does); `finds_score(&[])` puts a ×1 stand-in on the full row that Abstract Joker and Swashbuckler count, so leave the option out instead (`fill_later`). Tests, and two smaller points (a Buffoon Tag on a full row with nothing to sell; `SKIP_NOTE`'s text): `reviews/7f53362-outside-review-evidence/` (`synthesis.md`, `scratch.patch`).
- (k) A tag's rental reads cheaper than a plain joker: `rent_long` divides a rental bought at $1 by a plain joker at its full price, though the tag makes both free (card.lua `Card:set_cost`), so a skip reads ×1.2550 By Ante 8 at Gold Stake and ×1.2431 at Orange on one probe. Measure both at the price `pool_own` reads. In the same report: `offer_longs` gives a perishable Gros Michel with no place its Cavendish note (about 24 of the bot's shops reach the path); `pool_own` and `finds_score` can take off different jokers beside an Invisible Joker one round from its copy; three texts; `made`'s `held_money` splits a rental's price the same way. `reviews/69fb3b5-outside-review-evidence/`.
- (l) A Top-up Tag with a Rare, Uncommon or edition Tag held: the held joker's lift this ante is in the skip's chance, but not its slot or sale on the walk's board, where only the Commons are (1 of the owner's 16 Top-up selects). A Coupon's and a Top-up's jokers are read free, the other tags' at shop price (H102): one reading for all.
- (m) Small faults of the Coupon, Orbital, Top-up and Meteor Tags, from a6b43f3's outside review; none moved a verdict on the seven saves tried (`reviews/a6b43f3-outside-review-evidence/`: runs, `scratch.patch`). A Coupon's paid side (`coupons_worth`) ignores Credit Card's debt, and nothing says so at a blind select (35K1TYBU a1-r1: By Ante 8 ×1.27, ×1.15 with it; 1 seed has both). A Meteor Tag with your main hand's planet held counts it as used first (`celestial_share`): count the pack without it, or play the use on both sides and tell the player and the bot (BAVDECK1-11 a7-r19: skip 11% behind, 14% without it; a planet held with a Meteor Tag on offer: 2 of the bot's seeds, none of the owner's). With Showman a pack can show that planet twice, counted once (1 seed). An Orbital's levels reach the Big Blind only where the boss's simulated chance rises (`own`'s gate): drop the gate after "The simulated player digs for a levelled hand", not before. A Top-up's Negative makes room for one more (0.3% each). `deck_notes` says later Spectrals, Tarots and Planets aren't modelled, where a Coupon counts them.
- (n) Small faults of the Voucher, Boss and D6 Tags, from f804957's outside review; none moved a verdict on the saves tried (`reviews/f804957-outside-review-evidence/`: runs, `scratch.patch` with a switch each). A Voucher Tag's price comes off the money before the cash-out ahead of its shop (`skip_money`): up to $5 of interest, and a paid boss reroll when the Big is skipped (no saved select holds Director's Cut or Retcon there; 9 selects, at most 0.2 points). `at` leaves out an Investment Tag's $25 after the boss (no saved select) and Credit Card's debt. `vouchers_to_come` counts the ante's own unsold voucher at a Small select: the save has it (`current_round.voucher`), the comment says it isn't known (1 of about 16; 8 saved selects). `bosses_on` reads one roll whatever the copies: past the bosses drawn least the shown one can come again (1 of 36: GA74B7U3 a8-r20, six rolls over four bosses, 24% behind, 19% with it). `places` counts a Negative's place, which goes with it (`sale_frees_slot`; F67C37FV a7-r17, 8 for 4: nothing moved). The Boss Tag's walks read the pool's jokers and yours against the boss shown. Skipping for a D6 Tag reads ×0.94 By Ante 8 on GA74B7U3 a6-r14 (four shops; `skip_long`, the only one of 32 under ×1; still skip): `rerolled_shops` buys whatever is worth anything and can't leave the free reroll, and `soon`'s interest is counted again.
- (a) No wrong value known: `LongRun::finds_score` repeats `long_of_pair`'s path for several stand-ins: one projection for n jokers. Not beside a claim on `project_with`.

Test level 1: snapshots, the owner's joker-tag selects old against new (docs/design-history.md H99).

## Five slow tests: about nine minutes of test time in every full run

Where: any (the tag tests and `a_pool_joker_that_does_nothing_reads_your_own_chance` in `crates/core/src/advise.rs`)

_In play: nothing. Every card that runs the whole test suite is done sooner._

Worth: 478 s in four whole-analysis tests of 69fb3b5 (234, 139, 41 and 64 s) and about 40 s more in H128's, on a cloud VM; how much of the suite's wall time that is, as tests run side by side, isn't measured: measure it first. Reports: `reviews/69fb3b5-outside-review-evidence/`, `reviews/41f5f49-outside-review-evidence/` (F3).

1. 69fb3b5's four tests, and H128's `a_skip_tag_on_a_full_row_counts_what_beats_the_joker_you_can_sell`: move what a helper can show to helper-level tests, keep one or two whole.
2. `a_pool_joker_that_does_nothing_reads_your_own_chance` analyses the whole pool twice to read Credit Card: ban the other jokers (`banned_keys`), if it still fails without the pairing.
3. While there: `with_the_small_blind_on_offer_both_sides_get_your_tags_joker` never asserts a held Rare Tag with Charm's pack above the held Rare alone: add it.

Done = the suite's time before and after, and each moved test still failing with its fix taken out.

## Every tarot and spectral that goes on cards is raced for its targets in every shop

Where: any (a profile and the shop check on saved shops; no game needed)

_In play: a shop's advice could come up to a fifth sooner, if a cheaper way to value the tarots you aren't offered moves no pick._

Worth: the tarots and spectrals (`tarot_values`) are 27% of the timing set's shops; 67% of that is the pool's that go on cards, which no option takes as its own value, each raced for its targets on one sampled hand: about a fifth of a shop (18%, before what a cheaper way costs). On ten rich shops valued twice the second valuation was 138 of 395 s: these tarots and spectrals again 43 s, the "saves" step again 35 s (their By Ante 8 is part of it, not split), the full-row sale's pool again 31 s (on 4 of the ten). Halving the race's cap or first batch saved only 4-5% (docs/design-history.md H89, "The shop options step"). What the pool's values move in the picks: not measured.

What's wrong: every tarot and spectral the game can offer is valued in every shop, for packs, what money buys (`value::Spending`), The Emperor and the tags' packs. First what those values move: the shop check on the 144 judge shops with them from a cheaper estimate (one race per kind of effect, or a target picked by a rule and its odds alone; the previous shop's is "A shop's later screens"' card, and a saved shop has none). A pick that moves to or from one the judge can't play needs its own verdict. Then take whichever moves no pick judged worse. For the second valuation, reading the first's is an estimate too, never the same values: it runs only where your jokers' keep-or-let-go differs (`same_fates`), and every race is played on the board that leaves, so it needs the same check. The money a deck earns (`deck_income`) is about a fifth of the races' time, another place to save. Test level 1.

## The split batch can stop a Colab machine that isn't its own, and a voided seed stays done (the bot's tools)

Where: any (`tools/bench_split.py` `stop_strays`, `Colab.rent`, `Split.again`; `tests/test_bench_split.py`)

_In play: nothing. A Colab notebook of the owner's own could be stopped while a batch runs._

Worth: small. 1 hasn't happened; it needs an unnamed machine of the kind the batch just asked for and didn't get: a notebook open in the browser, or one rented from another PC. An open one also takes one of the plan's two places, which is what gets the batch refused. 2 came up once, in 412d099 (BAVANG22), and its replay was run by hand. Evidence: the fixtures repo's `reviews/d0290bb-outside-review-evidence/` (`synthesis.md`, `probe.py`, `void.py`).

1. For an hour after a machine asked for never came, `stop_strays` stops every machine Colab lists without a session name ("?") of that kind. Keep the unnamed ones already there when the split asks for its machine, and never stop those. One that turns up later may be the split's own: say how sure that is before stopping it, or only report it. `test_bench_split.py` expects today's stop: change it.
2. A run marked `void` after it came home leaves its seed `done`, so a resumed batch neither plays it again nor takes in its replay, and `--status` shows the void run. Let `again` take the accepted run from `runs.jsonl`, or hand the seed out again when there is none.

Test level: `tests/test_bench_split.py`, no machine rented. Done = both cases tested, failing on today's code.

## What's left of gap 24: the card a Stone turns back into

Where: any (the owner's saved states)

Worth: a Stone in hand with a tarot held or in the open pack that would take it off: 35 of 15,643 saved states (28 the owner's, on 5 seeds); a Stone in the deck and such a tarot held or on offer: 201 more. None with a Vampire owned or on offer. How far a pick moves: not measured.

A tarot that would turn a Stone into another card isn't put on it, though a player who made that Stone with The Tower knows what comes back. docs/design.md gap 24, "Left", has what building it needs: read `sort_id`, value an unknown front over what it could be; look-alike Stones, Marble Joker's random ones, a history that lost the card.

Small and separate from that (the outside review of 390a87b, `reviews/fix-forward-cards-2026-12-27/`; how far any moves a pick: not measured):
- `random_card` draws a Stone one time in eight for Familiar, Grim and Incantation; the game takes `m_stone` out of that pool (card.lua `Card:use_consumeable`, `cen_pool`): one of the other seven. 42 of 16,868 saved states (12 the owner's); moves the fixture `pack_hex_pays_nothing`.
- `Card::same_kind` leaves out a bonus and The Pillar's mark but compares rank and suit, so a tarot named for one of two Stones you can tell apart can go on the other, and one The Tower makes in a simulated round doesn't match your others. At most 126 states. Look for the card itself first (`order_eq`), then its kind, any two Stones being of one kind. Don't blank The Tower's front: you saw that card, and Vampire can strip it.
- `STONE_NOTE` is left out where the only Stone is in the open pack (29 states). By hand only: `score --hand` with Vampire names a Stone's hidden front; `Card::parse` refuses `Stone`.

Changes the advice (tarots on a Stone; Vampire's strip in the simulated round): step 4's snapshot, and the history and shop checks on the states above.

## What's left of gap 8: Ceremonial Dagger's and Madness's destroyed jokers, Fortune Teller, Hiker, Glass Joker, Caino

Where: any (the parity tier: `Board::setting_blind`)

_In play: Ceremonial Dagger and Madness destroy your other jokers and grow by it. The advice doesn't count the jokers you lose to them, and the Dagger, Fortune Teller and a few others are valued as if they never grew again._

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
5. Glass Joker after a break, before building on H86's numbers: its probe set the joker's ×1 or ×1.75 before the play, so what a break adds to the next hand was never measured. A legal made-up row with a second hand to play: the same first hand at ×1 in both branches, the Glass kept, or removed and the joker at ×1.75, then the next hand on both with matched draws. The probe also cloned the first joker with its sale value (F67C37FV), so start the added one from its own data; and its five small differences (41EW553P a4-r10, 1791559629946: ahead by less than 1%) were never put through the production comparison. Files: `patches/gap8-gap18-probes-2026-12-22b.patch`, `.txt`, `-raw.tar.gz`; report `reviews/fix-forward-cards-2026-12-27/` (1ae0ad1's).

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

Worth: the charge changed what the bot does on 24 of the 65 moments where it could; of six pairs played on, further with it on 4, a win lost on 1, level on 1, so whether it pays, and how strong it should be, is open (docs/design-history.md H113). The bot that played those bought only the first joker of a pair and no Negative into a full row, which touches the win (BAVANG24) and the level one (BAVANG11): a few more pairs of the same charge can't settle it, so play them beside a change to it, on today's bot, those two first. 12 of the 412d099 batch's 25 runs ended with 3 or more eternals, all 4 wins among them. The parts below: not measured. Opus at 7f1ada3 ended with three or more on 10 of 25 seeds, including five wins. Check BAVANG09's first Half Joker and 17's Negative Marble Joker alongside 24's choice between two eternals (Hanging Chad over Mail-In Rebate). A different first move can still buy the eternal later.

BAVALL at `6ebb82f` — Seven of 45 last blind selects held at least three eternals (four losses and three wins). None filled every slot with eternals. No estimate of the charge's effect.

(a) The pool's jokers (rerolls, Buffoon Packs, the dig list, the walks' finds) are never eternal or perishable, and rentals only pay rent on the walk, though at Gold Stake a share of the game's are (common_events.lua `create_card`; H80): they likely read high there. A skip tag's joker carries the stickers already (`sticker_mix`, `LongRun::by_stickers`; 0% to 6% off skip on 37 of the owner's selects). The shop judge deals plain jokers too: it deals them with stickers first.
(b) The charge (`LongRun::slot_held`) counts every eternal you hold as filling a weak slot, so where they are among your strongest jokers one on offer is charged as a later slot than it would take (reads low). Place it among them by their own By Ante 8, which the long run has only for jokers it can sell (`sell_base`). RB51DNGQ a3-r6, Arrowhead held: Green Joker + The Tribe falls behind Green Joker alone, which the judge reads 0.175 ± 0.060 worse (on the owner's own board the advice still buys both, one after the other: H113).
(c) F67C37FV a3-r6 at $52, an eternal Card Sharp held: Greedy Joker, an eternal rental, ranks over leaving, judged worse (−0.106 ± 0.043, H95); which part of the ranking does it isn't known. (The trial of 1.5 for the second slot is dropped: that number left an empty slot out, and with it the same shops read 1.28, H113.)
(d) Open-pack picks moved 4 times (BAVANG11 a2-r3-014, BAVANG22 a2-r3-013, a2-r3-015, a3-r5-027), and the judge can't play them.
(e) A copy of an eternal (Ankh, a charged Invisible Joker) keeps the sticker (`copy_card`), uncharged and unlabelled. A Buffoon Pack's pick sells for half the pack's price (`buffoon_pick`), not its own.

The owner's word waits here: fixture `shop_splash_eternal_rental_half_renting` (BAVANG07 a2-r5), leaving above an eternal rental Splash, holds by the tie margin only, on 4 of 5 seeds (`reviews/bot-bosses-met-2026-12-25/splash-seeds.txt`): its chance at the next ante's boss still ranks it near leaving in spite of ×0.76 By Ante 8 (H120).

Test level: snapshots and the shop check.

## Vouchers the shop doesn't value say so

Where: any (the shop's voucher notes)

Worth: a label on Hieroglyph, Petroglyph, Observatory and Telescope, and on any other whose note doesn't say it's unvalued (not checked); no pick moves. Opus 7f1ada3 bought Telescope on BAVANG05, 07 and 11 (46 affordable screens in five seeds). The ante vouchers now have a separate valuation card.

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

Under The Hook the order shown can give up a sure win for a few chips, and the search can go round for ever: rare, written down in H108's last point with its report. Take them in if this is built.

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

Read in the same place, from the outside reviews of ba61986 and b4cb593 (`reviews/fix-forward-cards-2026-12-27/`):
- *The hands a held tarot is weighed on* are dealt at `run.hand_size` (`kept_decks`), not this round's (The Manacle, a Juggle Tag used): 5 of the owner's 6,533 states, 1 first move changed (EH6FFRAK a4-r10), which the seed alone changes too. Use `RunState::round_hand_size()` while the round has hands left; at a blind select `hands_of` the size the next round starts with (`Board::at_blind_set`).
- *Card Sharp reads too high in the typical hand* (`typical_hands_detail`), each hand being chosen with its ×3 already counted: ×1.72 where the simulated rounds say ×1.65. Owned in 933 of the owner's states; no top pick of 184 shops moved. Chosen as at a first hand it reads closer (0.060 for 0.089 off); H93 says why it was kept.
- *A hidden hand type* is shown once played (state_events.lua `G.FUNCS.evaluate_play`) and Obelisk counts only the types shown, but nothing sets `Level::visible` after a play (a Flush Five, then Four of a Kind: 700, by the game's rule 840). Fix in `make_pass` (kept by `after_hand`), with that as its test. Obelisk owned in 63 states, none with a hidden hand ever played.

## The shop judge's player buys nothing where no joker wins a round

Where: any (`crates/core/tests/shop_playon.rs`; not beside another card on it)

_In play: nothing directly; the judge's verdicts on weak boards._

Worth: with the aim changed, its player's chance through the next ante's boss rose by 0.019 ± 0.007 on average on 17 judge shops (0.27 to 0.37 and 0.03 to 0.10 on two); 5 choices told apart, not 3, no verdict turned round (docs/design-history.md H121).

Before this boss too ([H131](design-history.md#h131)). On 362 of 1,056 paid rolls on risky ties the board and every feasible buy had zero aim. Even with wins the 0.005 bar can take over 25 points at this boss when the next looks lost (BAVANG11 a4-r7, Popcorn). At Ante 8 the policy counts the same boss twice. Check zero aims and gains below the bar separately here and in the shops ahead. Compare gains and losses through each boss on the same deals.

What's wrong: after this ante's boss the policy aims at the next boss's chance alone (`Judge::aim_if`). Where no joker for sale wins any of its 150 rounds every gain is 0 and it buys nothing: "cap" keeps its money to the end, "spend" loses it on rerolls.

1. `patches/judge-antes-aim-2026-12-25.patch`, `BAV_PLAYON_REACH=all`: the aim is the chance + 0.2 × (1 − chance) × the share of the target reached. The 0.2 is a first guess: try others, and one that counts only where the chance is 0. "cap" buys below the interest cap only for 5 points, so scale its bar with the term. At the win ante the patch stores the raised value as this boss's chance (`next_boss_on`): store the plain one.
2. `shop_judge` before and after on saved moved picks, every changed verdict explained. Change the cache's code string (`judge_code`) first to include `BAV_PLAYON_REACH`, `BAV_PLAYON_ONLY` and `BAV_PLAYON_NOWALK` (and widen `per_trial` beyond `spend`/`cap` if judging `nobar`), or old verdicts are read back / dropped. Keep it if the player gets further on more shops than it falls back on and no verdict turns round without a cause.
3. Say in gap 17 from which date verdicts aren't comparable.

Done = the judge's player spends on weak boards too, or the reason it shouldn't recorded.

## The shop judge's policy reads a held joker as the rounds left it

Where: any (`crates/core/tests/shop_playon.rs`, not beside another card on it)

_In play: nothing directly; the judge's verdicts on rows with growing or fading jokers._

Worth: in 24 trials on three shops the policy never sold the Green Joker it bought. On 7 of 22 risky ties a held perishable would expire by this boss ([H131](design-history.md#h131), e.g. The Duo on BAVANG15 a7-r16). How often that changes a decision is open.

What's wrong: the judge's policy (`tests/shop_playon.rs` `Judge::aim`, `with`) reads your jokers as saved and a bought one at its bought size, so on a full row it can sell a Green Joker the rounds have grown or keep a Popcorn that's used up, while the chained scoring counts what the rounds did. A Loyalty Card it finds in a later shop it reads as if bought in the first one, with the blinds between already played on it, where the scoring counts it from that shop (read in the code, how often it buys one not counted). Also not played by it: a tarot held for a better moment, a second deck change on one that destroyed or added cards; a perishable bought is kept for good.

1. With `BAV_PLAYON_LEGS`, on the 144 judge shops' moved picks, gap 28's six and H103's ten (especially GA74B7U3's Abstract Joker): how often a branch sells, or keeps past its use, a joker a round changes (`engine::CHANGE_IN_ROUND`, Popcorn, Turtle Bean). If nearly never, record it in gap 28 and close.
2. Else read a held joker at its mean state after the rounds the branch played, and judge both on those shops.

Count perishables too (including bought perishables kept for good), and size or explicitly dispose of the two tarot limits above (a held tarot waited for a better moment, and a second deck change after a deck-size change) rather than closing without checking them. Separately, `Judge::run_for` uses saved money for Bull and Bootstraps even as the shopping balance changes (H116's four Bull/Bootstraps shops, H131's Bootstraps on three BAVANG15 ties). Check the policy and the scoring against the branch's money, spending and income included. Measure how often this moves a verdict and which way. Change `judge_code` before using cached verdicts with a changed judge.

Done = how often the blind spot moves a branch, measured, and fixed where it does, and the transferred tarot/perishable limits sized or disposed of.

## Gap 28: blind odds, shop survival and outlook chained

Where: any

_In play: the page's odds for the blinds ahead read your jokers as they are now, though Green Joker grows and Ice Cream melts on the way there._

Parked on the owner's word (2026-12-03: "only if picks move"). Comes back when bot runs lose to such a misread at Antes 1-4 or a judge shows the moved picks better. For the judge route, first finish "The shop judge's policy reads a held joker as the rounds left it" above. H103 alone leaves the effect of that policy open.

[H132](design-history.md#h132) adds a hindsight comparison. Restoring final joker counters on arrivals adds 7.9 points per next-ante start on e5a7232, 3.1 on 412d099 (one seed carries the latter). No new evidence of picks helped. If reopened, check the counters `sim::grown_over` predicts against saved counters. A growth test on the starting row alone misses the effect beside later finds.

Worth:
- *Growers and what a round uses up* (Green Joker, Ice Cream): this ante's chance is off by more than 0.05 in about 11% of the owner's shops, 18% at the next ante's boss. The top pick moves outside a tie on about 1.5%, all at Antes 1-4; the judge has six such picks about even (−0.05 ± 0.12).
- *What a round's end takes* (Popcorn's Mult, a perishable's rounds): 10 of 36 sampled first picks changed at Antes 1-3. The judge leaned to the new picks (+1.00 summed, rough unpaired error ±0.33, half from one shop, H103). Recheck with the exact sales the advice names, including Ride the Bus for Popcorn on Q84UC3NR. On five Ante 7 shops of two runs lost at Ante 8 the chance at the next boss goes from 0.36-0.76 to 0.00 with it counted (H116). A perishable of yours runs out by the next ante's boss on 148 of the owner's 551 shop visits and 106 of the bot's 219. In the three Gold batches the board stood 30 points or more weaker at an ante's first shop than just before it, against the same boss, in 6 of 259 antes: 3 with a perishable run out, 2 with Gros Michel broken, 1 with Popcorn and Ice Cream a step weaker; one died there, at Ante 8 (H124). Opus 7f1ada3 BAVANG11 a6-r9-079 through a6-r10-084: Swashbuckler had one round left before Big and expired before The Eye. Compare the same forecast with and without expiry. The 59% through the ante on skipping Small and 3% in the shop after Big include different future buys.

What's wrong: Best play plays each blind ahead from the board the one before leaves (`value::Ahead`, `sim::chained_runs`); the shown blind odds, the shop's survival (`Ctx::before`, `before_of`, `BEFORE_READ_FLOOR`) and the outlook play each from your board as it is now. The shop judge chains; its policy doesn't.

1. The round's end first, by itself: each joker a round's end shrinks or debuffs (`whatif::round_end` lists them) read at the bosses ahead as it will be by then. A start: `patches/gap16-rentals-2026-12-24/fade-scratch.patch`.
2. The whole: the shop's survival and the next ante's boss on each option's board's chained runs (one measure, rule 1), then the shown odds and the outlook. It replaces `sim::Later` (H117) and `BEFORE_READ_FLOOR`; first measure how far the product of the blinds' chances is from the chained chance on `tools/shops-gap7.txt`. The Pillar's blinds stay out until gap 15's card steers the player there (M9T2ND47's Ante 2 boss 0.94 alone, 0.52 chained). The chain skips the round-end steps today. Diagnostics: `patches/gap28-*-diag-2026-12-03.patch`.
   What `sim::Later` gets wrong meanwhile, no shown chance or pick moved on the 6 saved hands where it applies (all 99% or more): in the blinds played before a round the boss in play has none of its cards debuffed, nor The Pillar this ante; the Juggle Tags meant for the round enlarge the hands before it too; Ancient Joker's suit and The Idol's card stay today's; a Standard Pack's card (`added_card_rounds`) comes in one set order in each of them, not a fresh shuffle (0.3 points at most on 4 shops, no pick); the same blinds are played again for each boss, part of the +18% three shops with the card took. The chain should not carry these over; if it isn't built, they are a small card of their own: `reviews/a37dcff-outside-review-evidence/` (`synthesis.md`, `probe.patch`).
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

## What's left of gap 18: the look-ahead's gate

_In play: whether the simulated player spends a spare hand on something that only pays later (a Loyalty Card's count, a Seltzer)._

Before using this card's Glass Joker numbers: step 5 of "What's left of gap 8" says what they don't show.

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

**Also at Verdant Leaf: keeping every joker the whole blind is never tried.** Best play's "keep" step holds them for the first hand only (`RoundStart::keep_jokers`); before each later hand the simulated player weighs a sale again by its pace over 8 deals (`sim.rs` `leaf_choice`), so "keep" mostly means "sell a hand later". The owner asked at BAVANG15 a8-r15 (1796493155112: The Trio, Flower Pot, Throwback, a high Full House): "after all the cards not debuffed beats having trio 3x? is that really true?" There the advice sells The Trio at 0.89; with the jokers made unsellable in a copy of the save, the same position reads 0.91, higher on all 9 seeds (+0.006 to +0.032; installed build, 2026-12-31). On 2BTAA2XK a8-r22 the sale is right by far (0.60 against 0). That the later weighing is the cause is a hypothesis; "Verdant Leaf: the simulated player's own sale raced" is about that same weighing. Next: a keep step that holds to the blind's end, raced beside the others, on one opening hand per saved Verdant Leaf run (`tools/find_saves.py playing:bl_final_leaf`). Script: the fixtures repo's `patches/leaf-keep-2026-12-31.py`.

Done = a win at the win ante's boss is worth the win alone, and gap 15's bend of rule 1 is gone; keeping every joker to the end is one of the lines tried.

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

Worth: on the live page (older code) 10 of 211 shops reached the end of the screen past 30 s (at most 78 s), and this step of a blind's quick pass ran over 10 s in 6 of 1,691. Huge hands on the cloud VM at 90 s (H118): fish-26 answers at 90 to 116 s, house-32 at 100 to 119 s. On timo-PC at 30 s, after the faster rounds (33277ad): house-32 finishes in 15 s, fish-26 is cut at 30.4 s after 160 rounds of Best play (8 before).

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
| the bot, 412d099 | 14 | 2 | 3 |
| the bot, e5a7232 | 17 | 2 | 2 |
| the bot at 412d099, Nano cd39904 and Sonnet 27ad520 together | 45 (20 seeds) | 7 (5 seeds) | 5 |
| Opus 7f1ada3 | 10 | 0 | 3 |
| all five BAVANG batches | 72 (22 seeds) | 9 (6 seeds) | 10 (6 seeds) |
| the bot, 6ebb82f (BAVALL01–45, separate series) | 30 | 3 | 6 |

Of the three BAVALL losses marked as the wrong boss, 06 and 42 also had a perishable expire.
42 died at the Small Blind. The one Ante 1 loss is outside the table.

The 412d099 counts include BAVANG22's local replay (`bot/shops/BAVANG22-6`), one weak loss missing from the split. Pair forecasts in time order when an ante repeats. On Opus 07 the two Ante 4 visits went 24% to 20% and 94% to 92%. Mixing visits invents a bad matchup but changes no death here. See the local Opus report's chronological recount.

**When it's worth more work:** the wrong boss ends about as many of a bot batch's runs as a weak board does. Then an analysis card: which ways out were there and not taken.

**Ways out,** and where each stands:
- boss rerolls (Director's Cut, Retcon): "The bot and the LLM players reroll the boss where the advice says"; gap 13 (a) and "What's left of gap 13 (a)"
- the Boss Tag: in skip-or-play since H138
- Juggle Tags kept for the boss: H126; gap 39
- an eternal some bosses switch off: rare (1 ante of 259, H124); whether its price should count that wasn't looked at
- a better buy once the boss is known (H124: no better listed line found, unlisted lines unchecked); valuing every boss still to come (H124: 0 of 48 at `--budget small` with 44 unfinished and Ante 7 `1e300` mean scores, full-ranking effect unmeasured; By Ante 8 against the final bosses: H100)
- Luchador, Chicot: gap 15; (g) of "What's left of gap 13 (a)"
- money kept until the boss is known: it didn't part the runs that got through from those that died, on 8 antes (H124)
- a slot kept free until then: no card, not looked at

**Next step:** the boss reroll card.

## Standing: about the same advice, ten times faster

Where: nowhere. Not to be taken, and never cut without the owner's word: its next step is always a card of its own. A direction check reads it and sees whether what it waits for has come.

_In play: a shop or a hard hand answers in a few seconds, and the pick is as good as today's nearly every time._

The owner, 2026-12-31: "im just wondering if the advisor could retain all or most of its quality but be 10x faster, but its probably impossible without cutting some corners"; "a very late stage thing because its dangerous to try before hitting a wall with how well the advisor does".

**What a great result is:** 10x on the timing set, with whole bot runs ending as far as before. The advice may change here, unlike in "Simulated rounds faster with the same answers"; it may not get noticeably worse.

**What it waits for:** the owner's yes. The direction check after each all-decks benchmark from the second on asks for it, in one line of its report: what the last batches gained, and whether it would start this now. It doesn't wait for the results to stop improving: they are too noisy to show that cleanly. The reason to wait at all: while the advice still makes clear mistakes, a pick made worse by a shortcut can't be told from them.

**Known so far:**
- Fewer rounds alone won't do it: three of the budgets at half together saved 4% on hands and 16% on shops ([H89](design-history.md#h89), [H97](design-history.md#h97)). Two draws of face-down cards for four halved those hands' time, but one of 32 picks got 12% worse. So 10x needs another way to decide, such as settling the clear choices cheaply and spending the time on the close ones.
- **Look here first, before any trained model:** the advice is meant to stop early on clear choices already (`compare::race`), so where does it still spend rounds on them? Three places to begin:
  - The shop's ranking has no race: every option gets the same fixed rounds, however far behind it is (docs/design.md, `compare::Noise`). What a race there would save isn't measured; the ranking is only part of a shop's time.
  - Moves that all win: on the owner's slowest face-down hand nearly all the time was Best play telling such moves apart, 82% of its rounds before 512 (2026-11-09, on older code). The cost there is the many moves tried early, not the late rounds.
  - Stopping the late rounds sooner was tried ([H46](design-history.md#h46)): 6% fewer rounds, and 4 of the 6 picks that moved leaned worse. Another late stop is unlikely to be the answer.
- **Where the time goes after the speed card** ([H136](design-history.md#h136), timo-PC, 2027-01-01: the timing set's hands 4.6 s, its shops 25.0 s, the slow hand 16.5 s, each the faster of two runs): on shops no one place. A shop makes 560,000 to 700,000 simulated decisions, most of them new; the largest function has 5-7% of the time (11% on one shop). So start from the number of decisions.
- **Left there with the same answers** (H136 has each with its numbers): what a winning hand leaves, 37% of the slow face-down hand's time and little elsewhere; Flower Pot and Seeing Double scored in parts, 13-61% on boards with them; compiling with a recorded profile of the advisor's own runs, 1.06×, at the price of making that profile again as the code changes (the owner's call). A bolder try at the same answers, which the owner had in mind for Neon, would first have to measure what a decision must cost at least: the December plan guessed 10-19 µs, a one-joker shop takes 34.
- **Profile again** after a change all through `engine/` or `sim.rs`, or when a direction check finds a timing group over those numbers on timo-PC and the build of this card, timed beside today's, is at least 15% faster (alone the numbers prove nothing: the same build's hands took 4.6 and 5.6 s on one day).
- It worked where the full search couldn't finish: huge hands play from their strongest few plays (H118), in 0.2 to 0.5 of the time and better than before. A case like that needn't wait for this card.
- The owner asked about a GPU too (2026-12-31). Not measured, a judgement: moving the engine there is a second engine to keep right, for rounds that each branch their own way, which a GPU does badly. A likelier use: a small model trained on the advisor's own answers that guesses which choices are clear, with the full search kept for the close ones. It needs training again when the advice changes, and it's a heavy dependency, so the owner's call.
- The judges play on with the same simulated player, so they can't see a play the shortcut never finds. Compare with the full search as it was, and with whole runs.

**Next step, once it has come:** a read-only investigation (the `optimize-performance` skill, "When the known fixes run out"): is 10x possible, which corners cost least, and what would show the loss? It ends with go or no-go. A go becomes a build card with its own goal.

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
| 27 December, the 23 cards from reviews made 8 | 31,594 | 42,248 | 131 | 25 |
| 29 December, before the direction check (78a97b5) | 32,369 | 42,632 | 130 | 24 |
| 2 January, before the direction check (83e8a65) | 35,644 | 46,238 | 133 | 23 |

**What grew:** the number of cards, not their length: 26 new against 8 finished in two days, 13 of the new ones fix-forward cards from reviews, half the new words. Since 27 December a finding gets a card only if it's worth one ("Which follow-up gets a card").

**When it's worth more work:** when the owner or a fresh reader stumbles on the words. The sizes above are there to look at, not a limit: the queue's follows how many cards come in, which shortening text doesn't change.

**Left:** the terms in design.md's "Words used here", which a reader still has to look up. A chat that rewrites a paragraph says the thing in ordinary words there.

**Next step:** none.

## Standing: does the design still fit? Cards that share one cause

Where: nowhere. Not to be taken, and never cut without the owner's word: its next step is always a card of its own. A direction check reads it and brings the list up to date.

_In play: the same pack, joker or dollar is worth the same wherever the advice meets it._

Each card mends its own corner, and none asks whether one change to the design would mend several. Design rule 1 (docs/design.md, "Rules for changing the advice") says every value goes through one measure; these are places where it doesn't yet.

**The list:** a cause, the cards that share it, what is known. That they share it is read off the cards, not shown.

| One thing, read in two ways | Cards | Known so far |
|---|---|---|
| A pack: in the shop, from a tag, opened | "What's left of gap 10"; "A pick from an open pack is valued with what the money and slots left buy in the shop behind it" | not measured as picks moved |
| Skipping a blind against buying in the shop | "What's left of gap 39" (a); "What's left of a skip tag's jokers"; "What's left of gap 17" (m), (r) to (t) | the shop's measure for a tag's pack or joker, tried, went against the owner's choice more often (24 to 30 of 75), and no judge reads skips yet |
| Your board in the blinds ahead: as it is now, or as the blinds before leave it | "Gap 28"; "What's left of gap 39" (e); "What's left of gap 8", step 4 | gap 28 has the counts; its six moved picks judged about even. [H132](design-history.md#h132) adds no new pick evidence |
| A rental's cost: its rent in the money's walk, its rent and lifetime By Ante 8 | "The money's walk on a board with rentals"; "What's left of gap 16" 1 and 2; "What's left of gap 17" (c), (ag), (al); "What's left of gap 27's eternal slot" (a) | the walk reads 0.020 to 0.063 high on rental boards, by the judge's policy; why fading rentals rank first isn't known |

**When it's worth more work:** when a direction check sees two or more cards that share a cause coming up to be worked on, and each would fix it separately. Then one bounded analysis card goes before them (Astra 6.3 high or the newest Opus on xhigh preferred), not an open redesign: is it one cause, what one change would fix it, which of the cards would that close, and what would show it wrong before it's built.

**What it isn't:** a reason to tidy. The scoring and the simulation keep their shape unless a measurement says otherwise, and a big file isn't one (splitting `advise.rs` has its own card, "Gap 11").

**Next step:** the rentals' row: "The money's walk on a board with rentals" is an analysis, comes first and says whether gap 16's fading rentals share its cause.

## What's left of gap 13 (b): money past the run's end in shops and skips, and the owner's "win conditions"

Where: any (the owner's and the bot's saved shops and blind selects)

_In play: near the end of the run, money kept or spent as if there were an Ante 9._

Worth: not measured. (a) is every shop and skip near the end; (b) has one example, BAVANG15's Double Tag on an Orbital Full House.

BAVALL at `6ebb82f` — For (a), 4 of the 12 $25+ zero-chance screens with leaving first were at Ante 8, three on BAVALL32 and one on 41. At the last shop on 32 ($32), reroll ranked .03090 against .03000 for leaving, inside the tie.

(a) By Ante 8 counts money, rerolls and packs as if the run went on past Ante 8's boss: skips read low and spending high for a board that already beats the bosses ahead. In the last shop it helps hold a better chance down to a tie with leaving (BAVANG02 a8-r17-100, $71: leaving first at 0.890, a Bull on offer 0.975 priced at the pre-purchase $71; 50 direct last-shop comparisons of 54 analysed moved by at most 0.3 points, H116). It also lifts the skip in fixture `skip_or_play_double_tags_kept_economy_plays`. Best play's half: "Gap 13's horizon at the win ante's boss". Opus 7f1ada3 before the final boss: 5 of 47 screens with a playable reroll (3 of 4 seeds) put leaving above a higher-ranked reroll. The 3% margin alone suffices on BAVANG04 ($31, found Seltzer) and 16 ($29, $22, $14, at most 0.5 points shown over leaving, $24 spent with no buy). On 07 ($23) sampling error suffices. Separate the tie from the planets and tarots rerolls can find. Revisit after the judge fixes or with more seeds ([H131](design-history.md#h131)).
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

(a) Retcon's rerolls past the first. (b) This ante's reroll and the next ante's paid from one walk's money (each pays its own $10). (c) In a blind, the boss's chance ahead (`value::Ahead`) read without a reroll you hold. (d) The bosses' fits a reroll is read on are out of the ranking's error (gap 7), and at the win ante the $10's long-run worth still counts. (e) done: H138. (f) A reroll draws one more boss (`bosses_used`), narrowing the next ante's pool, and a pool of one least-drawn boss rerolls into the next tier. (g) A find that beats the boss itself (Chicot, Luchador) read as score with the reroll counted on top. (h) Credit Card's debt: the game allows the $10 against `dollars - bankrupt_at`, the advice only at $10 held.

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

What's wrong: the board an option leaves keeps the run's money (`Board::dollars`; `with_joker` and a sale's board don't change it), so Bootstraps and Bull are played with the money held before paying, in every round simulated. BAVANG04-3's Ante 3 shop (`bot/shops/BAVANG04-3/a3-r6-012-shop.jkr`, $10, Bootstraps $7): at $10 it gets through the Small 97%, the Big 95%, the boss 61%; at the $3 you'd hold 94%, 56%, 4%, your board's own. Skip-or-play money tags hit the same omission (H125 outside review: `nano BAVANG23 a6` Bull +$79 Economy Tag drifted +0.370; `bot56 BAVANG04 a4` Bootstraps +$22 Handy Tag drifted +0.264).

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

Where: any (the owner's shop history and timings)

_In play: after a reroll the page would answer sooner._

Worth: not measured. On 70 later screens of the owner's shop visits the whole pass finished before the next save on 9, against 24 of 70 first screens. How many later screens follow a reroll, and what share of a pass reads only the board: step 1.

BAVALL at `6ebb82f` — BAVALL32 a7-r18-097 to 099 on Colab v5e took 96, 95 and 97 s with rerolls between them. The .75 chance held as money fell from $62 to $51. Reusable time is unmeasured.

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

Worth: the owner rated gap 12 high. (a) entering a shop with $20 or more, the owner buys a voucher in 30 of 62, the bot in 4 of 31 (H101); what that costs isn't measured. (b) in 29 of the owner's 68 shops with a hand, discard or hand-size voucher there's a joker that grows with play; its By Ante 8 moves over 3% in 9 of 22 (×0.87-1.18), no first pick (H109).

- (a) Whether Paint Brush, and vouchers as a whole, pay past the next ante's boss, where the shop judge stops: once the price card is done, read Paint Brush again (H84), then decide on whole runs (test level 3).
- (b) `value::Growths` measures growth on today's round, not the one the voucher leaves (the fixtures repo's `reviews/98169fd-outside-review-evidence/growth-only-probe.patch` measures it again with the hand the planets go to held still, which the first probe also moved). Look once more at the prices the card above leaves; build it if a check finds a voucher picked or lost by a little beside such a joker.
- (c) Not measured: Crystal Ball where a joker or seal makes cards (the owner bought it in 5 of 11 where the advice has leaving over it); Antimatter's slot, and Blank as the way to it; projected rounds with no target, so a discard more is worth about nothing and Blue Seals are never kept in hand; the economy vouchers, valued by their own blocks; sampled hands at a blind select without the next round's own size (Juggle Tags held, The Manacle coming); a tarot's targets with Paint Brush bought in the same shop (H109's hand-size edit moved the options that pick no cards as much: compare the same dealt hands with one card more, the rest held still).

Done = (a) answered on whole runs, (b) built or left with its reason, each part of (c) measured, given its own card or closed in gap 12 with the reason.

## What's left of gap 36 (a): money past the cap for the pool, the race, the floor and one-off money

Where: any (the owner's saved shops)

_In play: rich shops, where leaving, a reroll and a buy tie (the owner at $76: "okay why does it tell to do next round at 76$? this seems like a huge plunder"; rerolls at $72 found nothing: "right, these rerolls were a waste")._

Worth: 300 of the owner's 2,025 saved shops hold money past the cap (the interest line + $30); on 20 of them the second long run was counted on 11 and moved no first option. The tie itself: H116 (confounded, re-test under "Leave the shop or keep rerolling"). How far the letters move a pick: not measured.

There the long run is built a second time and counts what money past the cap buys every ante (`LongRun::past_cap`, `Spending::factor_with`), for the jokers on offer, your jokers' sales, round-changing vouchers and the choice to keep or let a joker go.
- *Still read on the first long run,* so a money joker's income past the cap counts nothing and a rental's rent costs nothing: (a) the pool and what draws from it (the dig list, the reroll, Buffoon Packs, Judgement, Wraith, the tarot packs, The Fool, The Emperor) and what `Spending` is valued from; (b) the rescue list; (c) the joker a buy replaces.
- *Counted differently:* (d) a sellable option's floor (`floor_for`) counts its rent and money as one-off; (e) a deck change's money (`deck_round`) isn't counted; (f) the rerolls' walk pays every round's whole cash-out on top of the money past the cap, so a dollar there is worth less; (g) the choice to keep or let a joker go weighs each on a board holding the others; (h) where the second long run keeps other jokers, (a)'s draws are measured against the first's board; (i) one-off money buys packs from the money held alone, and an economy voucher's counts as money held; (j) Best play in a blind reads a long run without it, so its goals can let go a joker the shop keeps; (n) a tarot that pays and changes the deck (Immolate) gets no factor for its money.
- *Cost:* (k) the second long run measures the first's money boards again; (l) where it's counted, the quick first ranking isn't made.
- *Green Deck* (BAVDECK1-2): (m) the interest line is still the cap (`LongRun::line`), so money that earns nothing is held back; (m2) the money beside Best play's moves leaves out the discards left; (o) discards the win doesn't need don't net the $1 each left pays there.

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

In the same code, from the outside review of 0ed5f85 (`reviews/fix-forward-cards-2026-12-27/`). Each needs a rarer board on top of a held Invisible Joker, held on 1 of the owner's 53 seeds (F67C37FV) and 1 of the bot's: the walk can trade a charged one away at the shop where it's charged, though its sale frees no slot by then (`Spending::rerolls` adds a joker without `locks`; `Shops { dropped + 1 }` counts a blind played as skipped); after a charged Negative one is sold from a full row `open_slots` trades one joker for another, which the game refuses (`G.FUNCS.check_for_buy_space`), and where every place is locked `per_dollar` measures a find as if it had a slot; the style outlook (`add_to`) can replace a 1/2 one the next shop will see charged; `copy_of` lets a joker the option sells now be the copy; a Negative's copy sells for half its price, not $1 (common_events.lua `copy_card`; `Joker::copied`). No test goes through skip-or-play's `first_shop(run).max(1)`, a hand in play, or `sold_now` outside a shop. Older: Oops! All 6s's "simulated" note holds only for one already held (`probability_normal`).

Done = one on offer and one held read alike, its moved picks judged.

## A Hermit in an open pack passed for a level or a card: is $20 now worth less than the advice's pick?

Where: any

_In play: with $28-30 at Ante 3 and a Hermit in the pack (+$20), the advice picks Justice or The Star._

Worth: at 412d099 the bot's packs showed a Hermit 6 times before Ante 4 and it took 2, giving up $52 ($2.6 a run; it enters Ante 4 about $12 short of the owner, though three of the four passed Hermits — $44 of $52 — come in Ante 3 after most of the gap already opened in Ante 2, H101). On the owner's 7 the advice takes 6 (the owner all 7). Whether the picks are wrong isn't judged.

First why The Hermit doesn't even beat skipping on BAVANG07 a3-r6 at $30, though its next-ante strength is above Justice's (1.05 against 1.02). Then judge the four picks (`BAV_PLAYON` in shop_playon.rs plays an open pack: `tarot:<key>:0`, `skip`) and fix if they're wrong. The states, in balatro-advisor-data: `bot-colab-split-412d099-a3/shops/BAVANG07/a3-r6-026-pack.jkr`, `bot/shops/BAVANG19-6/a3-r6-030-pack.jkr`, `bot-colab-split-412d099-b2/shops/BAVANG13/a2-r2-007-pack.jkr`, `bot/shops/BAVANG09-6/a3-r7-023-pack.jkr` (`022-pack.jkr` is a Mega Arcana Pack with 2 picks left that took Justice and kept The Hermit available; `023-pack.jkr` is the actual Death-over-Hermit refusal, which 69fb3b5 wasn't re-run on).

Done = the four picks shown right, or the Hermit's value in a pack fixed, or the unsettled ones named here.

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

For model choices use the offered moves and reasons. In Opus 7f1ada3, 17 of 110 single-Joker buys naming a sale (13 of 21 seeds) became the same buy after a different sale. Compare both completed swaps. Its rerolls against leaving are on "Leave the shop or keep rerolling". Local report `~/.local/share/balatro-advisor/reviews/opus-7f1ada3/report.md`. Keep buying a pack vs rerolling separate from leaving. With a reroll offered, Opus chose it over 35 of 116 advised Standard Packs and 25 of 127 Celestial Packs. In packs, five picks of The Hermit in five seeds went against a clear lead, including Death on 09 and 21.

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
