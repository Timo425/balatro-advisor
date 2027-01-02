# balatro-advisor: queue history

Closed text moved out of [queue.md](queue.md) on 2026-12-21, word for word, so the queue holds what the
next chat needs. Nothing here is a card or a rule; a finished card itself is in the queue's git log.
"Above" and "below" are as they were written, in the queue's order then.

## Where it lived before

**Where it lived before (for digging).** Until 2026-12-04 the queue was the owner's Obsidian note `Arvutimängud/Balatro/advisor-queue.md` (started 2026-10-22; every edit is in the vault's git backup, vault note `Linux/Linux Mint/obsidian-git-setup.md`), with local chats' claims as files in the vault's `Arvutimängud/Balatro/advisor-active/` and cloud sessions' claims and finished-card results in the private fixtures repo's `cloud-outbox/` (its git log). A card cut before then, and the claims and results of that time, are found there, not in this repo's history. The Obsidian note is now a read-only copy of this file (`tools/queue-copy.sh`). Why it moved: docs/decisions.md D23.

## The direction check of 2027-01-02

Main PC, read at 83e8a65. The 7 titles finished since the check of 29 December follow below.

**Gold Stake, all 15 decks.** The first batch (`6ebb82f`, BAVALL01-45) won 5 of 45. Of the 40 losses 1 ended at Ante 1, 10 at
Antes 2-4, 27 at Antes 5-7 and 2 at Ante 8. By the chance shown before the ante they died in, 30 had a weak board, 3 met the wrong
boss and 6 fit neither (the Ante 1 loss is left out), so a stronger board still comes first. 6 runs met a last boss and 5 of them won.
The bot didn't follow 14 pieces of advice: 7 buys with the consumable slots full, 3 skips under its own 3% line, 3 held
cards beside an open pack and 1 pick without a target. It also can't reroll a boss, which no count shows: BAVALL30 bought
Director's Cut for The Eye, at 0% there, and died to it with $14. The owner has recorded no new benchmark play.

**A new batch recommended,** on the same 45 seeds. Since the last one only the tags' worth in skip-or-play was seen to move a pick
(a6b43f3, f804957); the faster rounds moved none (9d0196a). Two readings on f804957's advice, both of saved moments:

- All 171 skip choices that had no verdict in the batch (of 490, on 44 seeds) asked again: skip 48, close 50, play 73. The bot played all
  171, so 48 moves change, on 31 of 45 seeds: Coupon 14, D6 12, Orbital 7, Standard 6, Voucher 3, Double 3, Top-up 2, Boss 1.
  By ante, 1 to 7: 8, 10, 9, 10, 5, 3, 3. Choices after a run's first changed one are on the old run's path.
- The standard check, `botcheck.py --reanalyse`, on the 12 shortest seeds, each up to its first change (33, 25, 04, 40, 27, 10, 37, 31, 24, 09, 21, 06): 9 change, each
  first at one of those skip choices; 33, 40 and 09 give the same moves at all their 85 kept moments. No shop or pack choice moved before a run's first
  change. Hands in a blind are not replayed.

The batch skipped 93 times, so today's bot skips about half as often again. Nothing says yet that this wins more, and one batch's wins can't: the
ante reached spreads by about 1.8 from run to run, so a batch's mean is good to about 0.3. Not asked again outside the 12 seeds: the 319 choices that had
a verdict, and shops with a Diet Cola (6 seeds). The same seeds, since
what the last batch showed isn't fixed yet. Both readings ran as three processes of four threads each; the answers don't depend on threads (ee26d9c).

**Time.** No new run: at ee26d9c on timo-PC, at load 12, the five hands took 4.6 s of 40 and the five shops 25.0 s of 165. f804957
added about 1% to the shops on a cloud machine.

**Order.** One yardstick for the cards this time: how often each one's spot came up in the 45 runs (1,777 shop screens, 574 packs,
722 blind selects). It says how common a spot is, not what it costs. Four parked cards moved up, three placed ones down.

- The money's walk on a board with rentals goes up from 14th to 6th, and the parked card on rentals that fade behind it. A rental was held on 1,082
  shop screens (42 seeds); 30 of the 40 losing runs ended with one, and 2 of the 5 wins. That the advice leans to them isn't shown: they led 77 of the
  287 screens with a joker first, where a blind draw gives 81.
- The simulated player that loses rounds by digging for a levelled hand goes before the card that counts on levels for the next boss:
  the same player would read those levels. The case itself is narrow (about 40 selects on 8 seeds).
- The High Priestess goes up behind gap 7: in packs on 18 seeds, and in 19 of 31 ranked like skipping the pack.
- The 3% rule, the baseline on a full row and the finds combined keep their order among themselves; the first is the owner's word. A shop card the
  game won't sell you goes up behind them: small, and it came first on 3 seeds.
- Crimson Heart goes down: 1 of 45 runs met it, and won. The two Double Tag cards go down too: a Double was held on 5 of 45 seeds,
  3 of them Anaglyph, and the owner put all decks ahead of the Anaglyph cards (2026-12-28). They stay placed: any deck can skip for a Double Tag, which the advice now values.
- The boss reroll stays 5th. Few runs own it (2 of 45), but its own count over the Gold batches is what holds it there: with the voucher owned about 2.3 of 64 lost runs would have been
  saved, counting only those with the $10. BAVALL30 had both.
- The judge of skip verdicts stays a part of gap 39's parked card, though skips come up in every run: no verdict has been shown wrong (H125), it is a
  big build, and the next batch's new skips, read on their saves, say first whether it's needed.

Thirteen cards gained a line with their count from the batch, a `Kind:` line or both; the numbers say how common, not how costly.

**Standing cards.** The tough-boss table already had this batch: 3 to the wrong boss against 30 weak, so not yet. Ten times faster is
asked from the second all-decks batch on. Word counts updated. "Does the design still fit?" got a row for what a rental costs. No open gap needs a new card.

Counts and scripts: timo-PC, `~/.local/share/balatro-advisor/reviews/direction-2027-01-02/`.

**Finished titles**

- Green Deck's no-interest rule read in the Lua
- The outside reviews still owed: four worth doing, one a chat
- Every deck: the advice reads its rules, and the bot plays it
- Skip-or-play values the Coupon, Orbital and Top-up Tags, and the Meteor Tag's planet odds (gap 21)
- The shop check misses a moved choice behind an option the run can't pay for (gap 17)
- Simulated rounds faster with the same answers: the December profile's plan
- Skip-or-play values the Standard, D6, Boss, Voucher and Double Tags (gap 21)

## The direction check of 2026-12-29

Main PC, read at 78a97b5. The 46 titles finished since the check of 24 December follow below.

**Gold Stake, Anaglyph Deck.** The bot at e5a7232 won 2 of 25, BAVANG09 and 23. Two runs ended
at Ante 1, 17 at Antes 3–7 and four at Ante 8. Of the 21 losses from Ante 2 on, 17 had at most
a 30% estimate against the possible bosses before the ante began, two went from at least 60% to at
most 30% once the boss was known and two fit neither group. This rough split includes runs
lost before the boss. It points first to building a stronger board. It can't tell us which
choice cost a run.

The bot logged 18 warnings about advice it couldn't follow. Seventeen were messages
about using a held tarot with a pack open on 07, 16 and 19 (gap 31). The other was The Devil
without a target on 21. The owner's only recorded benchmark play, BAVANG15, was already compared.

**No rerun.** The seven shortest seeds of e5a7232 (14, 10, 04, 01, 08, 06, 11) gave the same
bot actions at all 256 saved shops, packs and blind selects on 78a97b5. The replay resumed
after three seeds with a 45-minute cap for the rest. It doesn't replay hands in a blind.
The play changes since e5a7232 concern skip decisions (124f299, f95494f). Only two of 13 valued
tag choices with playing below 3% through the ante were in these seven seeds, so the bot's
second look could still change later skips elsewhere. With no change seen and the move to all
decks coming, save the next batch for the new benchmark.

**Time.** At 78a97b5 on timo-PC, starting load 2.6, the five hands took 15.3 s of 40 and the
five shops 73.5 s of 165. Both are inside the ceilings.

**Order.** All 113 parked cards reviewed. Comparing headings below “Found along the way”
with 602081d gives 44 additions, including moves and retitles. Seven moved up.
The simulation speed trial and the running LLM comparison stay in place.

- Every deck moves ahead of the tag work. The owner wants all 15 at Gold Stake and the next
  benchmark needs their rules checked. Both groups of missing tags stay together, Coupon first.
  At e5a7232, 27 choices on 16 seeds lacked a verdict for Coupon, Orbital or Top-up and 57 on
  24 seeds for the other five. Count the last select per seed, ante and blind.
- Bring up both shop checks before valuing a pack pick with the shop behind it. The first
  option was unaffordable on 81 of 986 saved shop screens with a finished ranking at e5a7232
  (22 seeds, including repeated visits within a shop). The check can miss a change in the first
  affordable choice. The judge also leaves out packs after a buy. The cost in wins is unknown.
- Bring up the test of hand levels before the next boss. Restoring the levels actually gained
  added about four percentage points at both e5a7232 and 412d099 ([H132](design-history.md#h132)).
  How much can be predicted at the shop is open. Move gap 7 ahead of the remaining Double Tag
  work too. The first take varied with simulation seed in 7 of 54 shops.
- Bring up the four owed reviews as one card before the spending test. They include the check
  of how far the shop judge can see. Spending at $10–19 moves up too. Of 115 shops before Ante 4 in
  the 412d099 runs that reached it, 33 opened with that much (see [H101](design-history.md#h101)
  and `reviews/money-ledger-2026-12-24/spent-by-money.txt` in the fixtures repo).
  Whether saving more wins is open. This card already covers gap 40's open question and its waiting fixture.
  No open gap needs a new card.
- Bring up Crimson Heart after the broader work. On e5a7232, BAVANG05 lost there after the
  first play showed 88% and the second 0%. The cause is open. Bring up the owner's 3% rule
  alongside the fix to the replay check, which can count a refused skip's log entry as a move.
  The page and bot disagreed on three of 43 low-chance choices ([H129](design-history.md#h129)).

**Standing cards.** The tough-boss table already has e5a7232. Its two cases fall well short
of 17 weak boards. Updated the word counts. The Standard Tag needs a price for an unopened
pack, while an open pack needs the value of the buys still possible after a pick. They need
different calculations, so no shared design study yet.

**Finished titles**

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
- The simulated player at The Mouth: 25 points under Best play on one hand
- The docs and this queue, much shorter, in ordinary words
- Boards that meet a boss that doesn't suit them: how could the advice handle it better? (measured, left as it is; The Serpent's draw is a card)
- Skipping blind after blind: does the advice count what the missed shops cost the build? (measured, nothing built)
- Before the next LLM batch: the next ante's chance on the board as it is reads like a forecast
- Skip both blinds to keep the Juggle Tags for the boss: the advice only counts them on the next blind (gap 39)
- The bot's saves: bosses it has already met stay in the pool the next ante's boss is drawn from
- The Serpent draws 3 cards after every play or discard: the advice plays it as if the hand refilled (gap 15)
- The huge hands timed at the page's 30 s on a main PC
- Fix-forward after 412d099: on a full row, a skip tag's joker counts the joker you'd keep (gap 21)
- The bot's patched `buy` on the main PC: a Negative joker into full slots
- Fix-forward after 4e40d92: a skip-or-play lead on exactly three wins reads as sure, and an LLM player is told a Boss Tag can't save the ante (gap 39)
- Early edition tags: when the advice says close, does playing cost the run? (analysis, gaps 21 and 39)
- Leaving a risky shop with cash: would one more reroll help? (analysis, gaps 7 and 17)
- The next ante's boss is beaten far more often than shown: do the shops ahead find more than the advice expects? (analysis, gaps 17 and 39)

## The direction check of 2026-12-24

Main PC, read at 602081d. 13 titles finished since 2026-12-23:

- The workflow's search and record steps name the design archive
- The history judge leans to the depth it runs at
- What a shop's "shop options" step spends a third of the shop on
- Best play's round cap at 3,200
- Bot runs on rented Colab machines: the pilot, then a batch split between them and the main PC
- Fix-forward after 682b2bc: the hand planets go to by Ante 8 read without this ante's boss; what a price costs by Ante 8 traced (gap 12, gap 17)
- The hands' times played valued (gap 18's rest)
- Typical hands moved on by the engine's own after-hand step
- The live page says less: every text cut to what the player acts on
- Copy-joker boards' analysis time: score a copy's moves only where they can change the hand
- A joker's sale as a board step: Invisible Joker's copy in the row, its charge grown (gap 33's "Left", gap 36 (e))
- A check's before-side reused when its code was already run
- By Ante 8's rounds, the joker pool's screen and refine and the look-ahead at half, where no pick is judged worse

**Benchmark.** no rerun (2026-12-24). The last batch, 412d099 (4 of 25 won, mean ante 5.76), was replayed on 602081d's advice for its 7 shortest seeds: 1 plays differently (BAVANG04, one reroll fewer at Ante 2). Later antes and hands inside a blind weren't replayed; the commits since moved few picks there by their own checks. A new batch is worth its hours once the advice cards claimed on 2026-12-24 have landed. Read it then as a new baseline: it also has the bot's card-order fix (89a30d6), and 3 of 412d099's lost runs died on a hand played in the wrong order.

**Timing.** On timo-PC at 602081d, with other work running (load 11.7 at the start): hands 20.4 of 40 s, shops 68.4 of 165 s, both inside the ceilings (17.9 and 65.3 s at 99e2c86).

**The owner's play.** None since BAVANG15 (triaged).

**Moved up, from parked:** Loyalty Card's turn (a joker on sale read as nearly worthless in all 45 saved states offering it); the history judge on each pick's own target (above gap 4's card, whose picks it can't judge today); a blind's quick pass without the planets you don't hold (hands 12% sooner on the cloud VM); what the live page can't say yet (the owner's own ask).

**Moved up, already placed:** gap 39 (j) and then (k), ahead of the other skip cards (10 near-hopeless skips in 6 of the batch's 25 runs, all 6 dead that ante; 2 more runs dead at Ante 1 after a skip for money); By Ante 8 against the final bosses (9 of 25 runs reached Ante 8, 5 lost there); the bot's money by ante; the bot's refused Negative jokers (4 in 3 of 25 runs).

**Down:** what's left of gap 31: its count is done, 3 refusals in 2 of 25 runs.

**Left where they are.** The other nine newly parked cards: rare (an Invisible Joker on offer; the fix-forwards after ba61986, 390a87b and f25c77d), not shown better (Supernova in Best play), texts (after b86f4db), covered by gap 4's card first (Best play's tarot target), or speed to look at again once the simulated rounds are faster (the tarots raced in every shop, the rounds past 1,024). "Every deck" keeps its place: it waits for Anaglyph Deck's tags wherever it stands. Claimed cards weren't moved.

## The direction check of 2026-12-23

Main PC, read at ff33367, on the owner's word: is the queue ready for 10-20 cloud sessions at once? It wasn't: above "Found along the way" no card a cloud session could take was free. 10 titles finished since 2026-12-22:

- Fix-forward after 68fcaa5: shop_judge consumable legality & stand-ins, ui.html holdLeave & handless-pack held-card label, and gap 32 queue stop guard (gap 32)
- Sampled hands that aren't the round's: Card Sharp's later hands, the hand size
- Gap 24: a Stone card shown as a Stone, its front read only where you saw it
- Fix-forward after 5423f8f: undecided uses_first/wins_now bug, post-screen reference blind spot, Keep/missing tip gaps, H88 evidence, and gap 4/31 card wording (gap 4, gap 2, gap 31)
- Money past the cap after 25e5dac: free-slot Eternal/pair lockout, Kept::Weighted swap inversion, expiring rentals and proof gaps (gap 17, gap 39)
- What each part of the depth buys: time against picks moved
- In debt, a card that costs nothing is marked as one you can't afford
- The bot's face-down draws at 2
- Skip-or-play values the edition tags: Foil, Holographic, Polychrome, Negative (gap 21)
- What's left of gap 31: the bot buys shop tarots that go on cards

**Benchmark.** The batch at 412d099 started 2026-12-23 15:50 (this PC and two Colab machines), so nothing was replayed. Read instead: 56b00e3's 25 runs (2 won). The 23 lost ended at Ante 1 (2), 2 (1), 3 (3), 4 (3), 5 (7), 6 (3), 7 (1) and 8 (3); 8 of them had skipped the last blind they could choose on (BAVANG02, 03, 10, 14, 15, 19, 20, 21). The most common thing the bot couldn't do: Judgement picked with no free joker slot (6 runs).

**Timing.** No main-PC timing since 99e2c86 (hands 17.9 of 40 s, shops 65.3 of 165 s), and none taken: the batch holds the PC. On the cloud VMs the changes since moved hands by -8% to +3% and shops by at most +5% (10a1331; 412d099 +4%): nothing near the ceilings.

**The owner's play.** None since BAVANG15 (triaged).

**Moved.** 31 up, each with its reason under its title, in this order of reasons: whether the shown chances mislead; what makes later cards cheaper or surer (reused before sides, the shop judge); what the bot buys and holds, where the last batch's boards grew too weak; Best play and the bosses; the skips; the bot; then what is small or has little known room. Two of them got an `After:` line (both read the running batch), and those without a `Where:` line got one. A checker re-derived the batch's figures and the overlaps; the other figures are the cards' own. None down. Claimed cards weren't moved, so six claimed ones still stand under "Found along the way".

**Left parked on purpose.** Gap 27's future partner (whether to build it is the owner's call), Red Deck White Stake and the owner's own seeds (parked by the owner), gap 11's split of `advise.rs` (it would collide with nearly every session), gap 36 (a) (moved no pick on 20 rich shops), gap 33 (0 of 144 top picks), the bot's boss rerolls (it has held Director's Cut in one run).

**What was left in the header by the check before:**

**The last direction check** (2026-12-22, main PC, read at ba0b371; [in full](queue-history.md#the-direction-check-of-2026-12-22)): 11 newly parked cards read, one moved up; every open gap has a card. What it leaves for now:

- *The benchmark batch is still due*, not started: none since 56b00e3 (2026-12-09). It waits for two things, in order: the fix to the order Best play suggests ("Fix-forward after 5423f8f"), then the bot buying the shop tarots that go on cards.
- *The cards from reviews that came in at the top* now sit by what they are worth: the Glass Joker one parked, the price one after the money card. The cards claimed that day weren't moved.
- *Old batches can read wrong:* botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl` (counted 2026-12-20) point at folders gone or reused. 56b00e3's are intact; 0e95d7f's and 8faf446's BAVANG23 aren't.
- *Not benchmark evidence:* the LLM runs on BAVANG02, 01b59e6's runs on BAVANG23 with a Blueprint and a Brainstorm added, and the runs set up from saved states for a8cc104 and 57dea21.
- *A lead for the batch to read:* BAVANG23, won at 56b00e3, lost at Ante 4 in 01b59e6's natural run (no jokers added); the cause isn't known. The first split in the logs is the shop at a3-r7, entered with $6 against $7, where Hanging Chad was bought in Matador's place.

## The direction check of 2026-12-22

Main PC, read at ba0b371, by the Claude chat that took the orchestration over from the Astra chat that day. 23 titles finished since 2026-12-20, 8 of them fix-forwards from reviews:

- The bot sells at Verdant Leaf when Best play says to
- The bot makes room for Judgement and uses The Emperor
- Explain the advice in plain English and separate closed history from active guidance
- Find relevant saves across player history, local bots and Colab before ruling a case out
- Bot runs in Claude cloud sessions: the native game from the private game repo
- A Claude model as the agent beside Mistral Vibe (`--strategy agent`)
- Fix-forward after e64096b: show gaps in save searches and uncertainty about who played
- What's left of gap 12: Paint Brush's hand size reads as nearly nothing at the next ante and by Ante 8
- Tarots and spectrals that shape the deck toward one hand: the owner's picks against the advice's
- Gap 8: Ceremonial Dagger and unprojected growers
- Blind odds at risk read low: shown 10-90%, 63% shown and 74% won
- Glass cards break in the simulated round (card.lua `Card:shatter`)
- An open pack's screen: a shop item ranked among the pack's picks, and judged as if instead of them
- The live page's older texts in the player's words
- Fix-forward after 8e4ccc6: deck-shaping count docs, Gap 7's 600-round lead, and Gap 27's Straight framing (gaps 2, 7, 27)
- Best play counts what a held tarot's use leaves for the run: the simulated round values the deck it ends with (gap 4, gap 2's general fix)
- A held Death for face-up cards needs its right card in hand (gap 25 (a)'s rule on the face-up path)
- Fix-forward after d4e1031: blind-odds attribution, best_play_round harness, gap 6 step 2, and calibration-loss guard (gap 6)
- Fix-forward after 0c41ef9: Trading Card board parity, centered calibration SEs, oracle-residual wording, own_matches.py paths, and Path A scope (gap 6)
- Fix-forward after 8323e45: Gap 8 Dagger/Madness bounds, Gap 18 Glass run-cost and Glass Joker checks, and save-count wording (gap 8, gap 18)
- Fix-forward after 295eb3a: open-pack held-card baseline, empty-row/tag-pack detection, and shop_judge pack fidelity (gap 32)
- Fix-forward after c8b77fd: Glass probe growth/arrangement & reranking, owned Dagger RoundEval bug, 7JR7ZTZ6/queue.md counts, and Glass Joker checks (gap 8, gap 18)
- Fix-forward after a8cc104: hidden c_soul pool blowup, Hex/Ankh sale_back, botrun guards, full 144 shop_picks and quiet timing

**Benchmark.** Due since 2026-12-20 (5 of 10 seeds read changed), so no `--reanalyse` was run. Since then a8cc104, 5423f8f and 99e2c86 moved picks too, and 7297f2b, a8cc104, 57dea21 and 99849e8 changed what the bot carries out.

**What the bot couldn't carry out** (`not_followed` in `bot/runs.jsonl`, "would hold it until Best play uses it"): a shop tarot that goes on cards in 3 of 0e95d7f's 25 runs (5 times), 9 of 8faf446's (10 times) and 8 of 56b00e3's (9 times: The Hierophant, The Moon and The Chariot twice each, Strength, Death and Justice once; BAVANG05, 09, 10, 18, 19, 22, 23, 24). A count of refusals, not of what they cost.

**Timing.** The main PC's newest, 99e2c86: hands 17.9 of 40 s, shops 65.3 of 165 s. Copy-joker boards aren't in the timing set.

**The owner's play.** None since BAVANG15 (triaged).

**Moved.** Up: the bot's shop tarots (gap 31 (a)), before the batch; "In debt, a card that costs nothing…". Down: "Fix-forward after 1ae0ad1" to the parked cards, "Fix-forward after 682b2bc" to after the money card. Of the 11 newly parked cards only the debt card moved (the parked rules card was only cut and retitled). "A joker made or picked for free…" stays parked though it reaches most shops: what it moves on Buffoon Packs isn't measured, and that measurement is what would bring it up.

**What was left in the header by the check before:**

**The last direction check** (2026-12-20, main PC, commit 820336c; [in full](queue-history.md#the-direction-check-of-2026-12-20)): 5 newly parked cards read, none moved up; every open gap has a card. What it leaves for now:

- *A new benchmark batch is due.* 5 of the 10 seeds read from the last one (56b00e3) now play differently, and the bot plays its jokers in Best play's order since. It runs on the revision the Colab card names, after that card's `After:`.
- *The order:* the bot's fixes before the batch, so it reads them together; the docs and search cards change no advice; the money card is no edge case (12 of the batch's 23 lost runs had a shop at $25 or more).
- *Old batches can read wrong:* botrun reuses a run's folder, so 67 of 277 rows in `bot/runs.jsonl` point at folders gone or reused. 56b00e3's are intact; 0e95d7f's and 8faf446's BAVANG23 aren't.
- *Not benchmark evidence:* the LLM runs on BAVANG02, and 01b59e6's runs on BAVANG23 with a Blueprint and a Brainstorm added.
- *A lead for the batch to read:* BAVANG23, won at 56b00e3, lost at Ante 4 in 01b59e6's natural run (no jokers added); the cause isn't known. The first split in the logs is the shop at a3-r7, entered with $6 against $7, where Hanging Chad was bought in Matador's place.

## The direction check of 2026-12-20

Finished since the last direction check (2026-12-20, main PC: 5 newly parked cards read, none moved up; two bot cards moved to the top, above the Colab card, so the benchmark batch now due reads the bot's fixes together: "The bot sells at Verdant Leaf when Best play says to" (the owner put it before the LLM card's batch; small, at most 2 seeds' Ante 8 boss) and "The bot makes room for Judgement and uses The Emperor" (the advice the bot most often couldn't carry out in each of the last three batches: Judgement or The Emperor not followed in 7 of 56b00e3's 25 runs, BAVANG04, 08, 09, 13, 19, 23, 24, 5 of them lost; a bot change `--reanalyse` can't see, like 01b59e6). The benchmark: a new batch is due, not started here. Advice commits since 56b00e3 moved shop picks and skip verdicts (6b33058, 4fa069a, 4a5da82, 25a9fb7, 9aab97f; 9aab97f also Best play picks on Blueprint boards), and `tools/botcheck.py --reanalyse bench-gold-56b00e3` on the installed advisor (a clean `cargo install` of bdce32d gives the same binary) read 10 seeds in about 25 minutes and stopped at 5 changed: BAVANG02 (Ante 1 Small Blind skip → play), 17 (a1-r2 a buy → leave), 08 (Ante 3 skip → play), 25 (Ante 3 play → skip), 11 (a1 pack pick → skip); 01, 06, 14, 15, 20 the same. Past that, 01b59e6 changes the bot's plays in a blind wherever Best play names an order, which the replay can't see; and BAVANG23, a 56b00e3 win, lost at Ante 4 in 01b59e6's natural test run (665d931 with 01b59e6, no budget, no jokers added, no copy joker held; cause not separated): its first logged split a shop at a3-r7, $6 against $7, Hanging Chad bought in Matador's place where the old run left; the old run came to Ante 4's first shop with $38 against $5 and took Blueprint from its Buffoon Pack. One seed, a lead the batch reads. Updated 2026-12-21. Both the Colab split and the overnight main PC run use the corrected revision specified on the Colab card. Not benchmark evidence: the LLM runs on BAVANG02 (12 with the advice's view, 1 in the game view) and 01b59e6's runs on BAVANG23 with a Blueprint and a Brainstorm added (`bot-joker-order-test/`). Timing: the main PC's newest, 665d931 (cd57f13's build, load 1.7), 17.5 of 40 s and 68.8 of 165 s; copy boards, which the timing set doesn't hold, not re-measured since 8ddab98's speedup. No owner play since BAVANG15 (triaged). Every open gap has a card. The order above "Found along the way" otherwise stands: the cloud-session, saved-state search and plain-English docs cards (the docs the owner's priority; less for every chat to read) change no advice, so the bot batch stays the baseline the LLM batch runs beside; the money card's fix-forward changes the advice (its predecessor took 36.7 h and 24.9 h of checks), though it is no edge case: 12 of 56b00e3's 23 lost runs had a shop at $25 or more, and its H1 regression is in the advice the batch plays. The parked ones stay: none has a measured `Worth:` past a card above; the `l0` card is the money card's step 2 to decide. To fix before the batch is read: `tools/status.py` and `tools/botcheck.py` stop on `bot-colab-bavprobe/runs.jsonl` (`colab_run.py`'s probe writes lines that aren't JSON; read around here, not fixed); and botrun reuses a run's state folder, so 67 of 277 `bot/runs.jsonl` rows point at folders gone or reused (0e95d7f's and 8faf446's BAVANG23 folders now hold the 01b59e6 tests; 56b00e3's intact): a `--reanalyse` of an older batch reads wrong moments. The LLM card's claim is stale (45 h): the owner to be asked whether its chat still runs. Before it, the 2026-12-12 check (gap 12's Paint Brush, an open pack's screen and the at-risk blind odds up) and its five titles, from "Money past the cap and skip-or-play as the reviews found them" to "The bot moves its jokers for each play"):

## The Colab pilot

Step 1 of the card "Bot runs on rented Colab machines: the pilot, then a batch split between them and the main PC".

_Done 2026-12-18 (the claim's chat): `tools/colab_run.py` (one command: set up, play, pull into `bot-colab-<session>/`, stop; `--attach`, `--stop`). Run on Colab: 5 Nano with the advice on BAVANG02 (v5e, by hand before the tool, d8b1884): won, 90 minutes, of them 40 the advice's analysis and 12 the model's; the bot alone on BAVANG02 (the high-RAM CPU machine, through the tool, 4a86ec0): Ante 3 as on the main PC, 21.7 minutes, of them 7.9 analysis. **The game itself is slow there**: about 14 of 22 minutes and 38 of 90 went to neither the analysis nor the model (the main PC's BAVANG02 runs spend almost all their time in analysis): the cause isn't found: a guess is the missing GPU (Mesa draws in software there; on the main PC native still uses the GPU, and the WoW clash it avoids was Steam and Proton, not the GPU); "LONG DT" lines in game.log prove nothing (the main PC's native log has 811k of them). The test: the main PC's BAVANG02 run once more with `LIBGL_ALWAYS_SOFTWARE=1`; if it gets Colab's extra minutes, that's the cause. Probes 2026-12-19 (high-RAM CPU machine, BAVANG02 `--budget small`, folders `bot-colab-probe`, `-probe2`): 11.0 minutes there against 1.0 on the main PC, 0.8 of it analysis; between analyses the game's main thread runs one core at 100%, and gdb found it in `PHYSFS_readBytes` (reading and inflating a file from a zip, likely `Balatro.exe`) in 29 of 30 samples, never in Mesa: drawing isn't the cause (BalatroBot's headless mode already draws nothing) and a GPU machine wouldn't help (Colab's GPUs have no graphics libraries anyway: vault `AI/Agentic/colab.md`). **The move-for-move match, done 2026-12-19:** the main PC's BAVANG02 `--budget small` run with 2c172eb's advisor played what Colab's did (`bot-colab-probe4`): the same log, shop money, jokers and skips, and all 18 saved analyses the same but their timings; the installed 857e433 (the shop judge's speedup) the same again. **Found and fixed (2c172eb):** Colab has no sound device (game.log: "Could not open device"), so the game's music never "played" and each frame the game restarted every music track, reading and decoding them from `Balatro.exe` (MODULATE, functions/misc_functions.lua; strace: ~70 opens, 96 MB in 4 s). botrun now gives the native game OpenAL's silent device (`ALSOFT_DRIVERS=null`): the same probe took 1.4 minutes, 1.3 of them analysis (`bot-colab-probe4`), against 11.0 before, with the same 26 plays and discards and every shop choice the same. The earlier runs' extra minutes (14 of 22, 38 of 90) were this. A Colab hiccup seen once: the tool's unpack step hung (`colab exec` never ran it, 10-minute limit); the steps were started by hand and `--attach` finished the run. To find and cut before a split batch pays (an idea: BalatroBot's `--fast`, or frames skipped). Units: 600 to 593.4 for the evening's tests and both runs. **2026-12-19:** a machine left alone lives on: a plain CPU machine kept writing the time for 117 minutes nobody touched it (the last hour not even listed), so a run outlives a suspended main PC for at least that long (longer untried); pull afterwards with `--attach`. The tool's Vibe path ran end to end: four models with the advice on BAVANG02 (vault note's LLM table), after two pull fixes (a hung `colab` command retried, 7b35bbd; a run's Vibe-home links left out, 53b5ba9). v5e machines were twice not free (the series fell back to the high-RAM CPU one). Units 593.4 to 589.6. Left of this card: step 2, the split batch._
