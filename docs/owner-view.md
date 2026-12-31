# The owner's view

The owner's own judgement of where the advisor stands and which gaps matter. Only the owner's
words go here, quoted or relayed, each dated; a chat edits it only to write down what the owner
said, briefly and wherever they said it: a direction decided in another chat comes here before it's
paraphrased into a card or a skill. `tools/status.py` reads the ratings below; CLAUDE.md says when to read this file.

## The goal, in the owner's words

- **2026-11-02** "in the long run i'd like the advisor to be as good as me or better. and if we
  manage to hit that point, maybe we can learn from better players". On the bot: it's a work in
  progress, ironed out so it plays end to end; "bot running is proportional to the task and to
  the bot's current state".
- **2026-11-10** "the goal is to have a repo that [...] can beat gold stake (and then as an extra
  has enough architecture and design to keep improving it, by analyzing actually good players";
  "beating gold stake was the original goal (advisor being at that level and also later -
  independent botrunner) then later the idea that ofc we would want it to play even better and
  not take a whole day to beat it once". Goalposts like "as good as me" are "for now, then lets
  take it from there if we manage to do it". On learning from better players: "idk what would
  be the best way to get step by step from a youtube video and i doubt a transscript would do
  it so i probably need to manually play equal to them to get it recoded" ("i have some stuff
  setup for it already").
- **2026-11-11** "I Just created this repo to have a balatro advisor, something that can help me
  beat gold stakes more easily. while i can beat it sometimes, a pro player can beat it more
  often than not, so there is definitely a lot of hidden potential there"; the bot, added later,
  "should also be able to beat gold stake and in a reasonable time not like run for 3 days or
  something per session". "i dont like micromanaging the repo much deeper than that like
  ordering or judging cards and stuff like that, but i try to keep tabs on what an agent is
  doing because sometimes at least opus tends to tunnel vision on specific problems too much
  and lose the big picture".

## Speed and priority, in the owner's words

- **2026-11-10** On how long the advice may take: "it should be a balance thing, wouldnt want a
  shop to take 20 mins when a 30 second shop can do most of the same kind of thing"; and the
  worry that the advisor may be "at my level or better" only when it isn't "relatively fast
  (like not 8 mins slow)". On the logged times of October: "the times you are comparing against
  is when the advisor was weaker and simpler, i havent played since".
- **2026-11-10** On priority: "i've struggled with priority a couple of times"; against "the
  queue being stacked on a task and then spawning many subtasks for it as the work continues,
  which could end up claude spending weeks on edge cases before returning to main cards that
  actually affect things most of the time".
- **2026-11-11** On the work's own speed: "developing the repo is already quite slow, like hours
  or sometimes almost a day for a single task, so if we add optimization tasks there we are
  just getting nowhere"; the wish: "not blindly spend time on results when a much quicker but
  more or less same result can happen". On comparing with October: "shop was likely much faster
  before because it was also considerably more basic, something that claude agents seem to miss
  when conmparing to past state". On the queue's order: "queue order by my rating happened
  because at one point if felt like claude kept working on some less important tasks for days
  and not getting to the juicy ones, but im also not too interested in micromanaging the tasks
  order myself, i barely understand most of them at this stage".
- **2026-11-11** On a direction check ordering the queue, a time box for a card and checks sized
  to a change: "order without me is better yes, but just order and dont randomly throw cards at
  the top. ok with all 3". On parking: "parking a card - isnt that just MORE time in the end?".
  On the bot's logged runs: "its not like these 212 runs or whatever were done on the current
  state of the tool, so who knows what they were failing on at the time, but it was pretty basic
  stuff like bot not selling or opening a pack and just skipping it". On the shop: "anything to
  make the shop reasonably smoother instead of 'redo everything from the beginning all the way
  to the very end on every click'", asking whether that would "just add more total runtime in
  the end".
- **2026-11-19** On waiting for the page's advice: "i wait sometimes and obviously the better the
  advisor is the more i would respect it, but of course waiting a long time all the time would
  suck too".
- **2026-11-23** On the page's time limit (an answer by a deadline, "let it finish" to run on): "ok
  go with 30s". On timing while chats work on the advisor: "perhaps not when im playing balatro
  with advisor up, but at least when working on the advisor itself in claude, i often have the
  pc on some load (like playing some other game, today im playing all day for some example). i
  guess at least when its under load its usually stably under similar load? so i wonder if
  things can be timed and just consider its load or thats tii variable."
- **2026-11-28** On the tests' own time (`cargo test` 97 min on 2026-10-31, 4 h 24 min on the
  Windows laptop): "im sure ive brought it up several times that runs specifically can take too
  long, not just the advisor itself"; against a time line on it: "i also dont think setting a time
  limit on a task makes much sense, unless that really is a best way to avoid overrrunning things.
  but i suspect tasks get longer and longer as the work gets deeper"; on choosing what runs: "by
  cutting things our or cutting them shorter we miss missing regression, by running too many
  things, the run times get lower and lower".
- **2026-12-01** On the card's time box coming back after that: "i dont even understand the
  distinction, this comes off as lawyering to me. the rule upgrade seems sensible rather than some
  random 8 hour scissors" (the upgrade: a card goes on in the same chat while what is left is the
  same code and the same checks, and splits where the work changes).
- **2026-12-04** On the timing budget (130 s for the five shops, tripped by cards that added
  nothing): "I definitely want to drop the per-card machine budget gate (so +0% cards stop
  tripping it and cards aren't forced to Where: local) and rely on the per-card 10% old-vs-new
  delta check"; "current speed feels fine, and I want full headroom"; against pinning an old
  build: "more machinery and extra runs than this problem needs", instead "raise the shop
  ceiling to something with real headroom (like 160–165 s), and simply glance at the latest
  logged main-PC quiet timings during the direction check".
- **2026-12-05** On rating cards and gaps, after two findings they'd have placed higher sat
  parked: "rating cards was what i did once and i was not particularly a fan of the process,
  overall i'd like to be less involved in rating cards not more"; "me rating cards has the same
  issue as when i played through BAVANG15, like i didnt have good awareness of where i was doing
  better than bot [...] but that process of comparing my plays with my comments to bot plays i
  think is much more productive then me just sitting down and ranking cards as if i know what is
  going to benefit the outcome of the advisor better for the most part".
- **2026-12-31** On how far to push speed with the same answers: aim high, "so it gets further than
  'make it faster'"; "ask it to 8x so it gets to 7.5x and is sorry it doesnt make it all [the] way when
  in reality it did amazingly". They had raised it on 2026-12-13 in another chat; from there, relayed
  2026-12-19: "Faster is always better here because analysis speed compounds across live-page waits,
  bot runs, and multi-hour check suites". ("Current speed feels fine", 2026-12-04, was about the timing
  budget. A shallower default for speed's sake stays "too risky", 2026-12-07 below.)

## The state, in the owner's words

- **2026-10-27** "I don't think the advisor can beat ante 8 as is."
- **2026-10-28** The last bot test skipped every booster pack (thought fixed since) and its joker
  buy evaluations seemed off (days of work done on them since). (Relayed from a brainstorm.)
- **2026-10-28** Restarts at Ante 1 when the jokers look weak, by judgement and not always
  perfectly: "at times I play a not very hopeful joker out a bit."
- **2026-10-30** How they buy: "when i buy jokers, early i just buy jokers that truly help me,
  like money is more important"; "buying jokers is more about 'what is worth buying and keeps me
  afloat' and not 'what will this combine with', other than chips and mult combining better
  than just 2 mults or 2 chips and then xmult is better and better the later ante [...] i just
  buy things that boost my score, its rarely about the combos because most jokers are not even
  good enough on their own."
- **2026-10-30** On the bot (seeing three rentals held with little money): "nowhere close to
  probably desperate enough to need all these AND they all are chips anyway so dont scale that
  much"; it "doesnt seem to have any strategy on mind when it comes to building joker set and
  economy properly".
- **2026-11-19** On the bot against their own runs of three of their seeds, side by side: "i mean
  "clearly better" is a stretch, its not like i knew that one path lead to scary face and other
  to stuntman (vastly superior)"; "over multiple games it probably does say who plays better, but
  thats hardly an indicator in a single game"; on bosses: "a better player than me or the bot
  could already anticipate earlier which of the ante 8 blinds they actually have chance to beat
  and play these odds and prepare accordingly". Whether that comparison becomes a regular way to
  find gaps: "i dont know - proababky too early still?"; "the comparison seems like an useful
  method".
- **2026-11-20** On the card's time box counting the checks' waits on a loaded PC: "thats my normal
  means of operation, have you do your thing all day while i may or may not be doing something
  else with the pc which causes load, and its fine if you take long. the task times are not really
  about wall clock time but just doing them in manageable pieces"; a way to take the load into
  account, "but not turn this into its own math".
- **2026-11-20** On asking before a run over an hour: "i dont get that ask rule, i dont play
  balatro when working on this ,whats the point? balatro with an advisor running would completely
  destroy your times anyway"; "there are not overnight runs, the pc is too noisy"; to dropping the
  ask for a one-line notice: "yes".
- **2026-11-26** On The Hermit (their saved games use every one at once, even below its cap;
  their words "buy a hermit but use it later when you have more money (if low)"): "yes the
  hermit idea i learned in reddit after any of my play sessions and it seemed to maek sense a
  lot".
- **2026-12-04** On gap 28 (the shop's odds read with fading and growing jokers as the blinds
  before the boss leave them; the fix moves the top pick in about 1.5% of their shops, judged
  about even), asked in two chats whether to park it: "park it"; and in the other, which named
  "Shop combos" next, chose "Park it, do combos".
- **2026-12-04** While the bot benchmark ran ("great to see at least one seed is getting
  further"): "it was getting depressing seeing that i had crunched for 3 weeks at tasks and only
  performing worse on some seeds this far".
- **2026-12-05** Their suspicions on the benchmark's runs: skips "might need further tuning [...]
  in some cases at least they seem to lead the bot to a weaker path", and "playing itself into a
  corner with eternals that together are just not strong enough for end game". On the batch's
  eternal pattern: "I'm leaning toward rating eternals locking the board high".
- **2026-12-05** Playing the benchmark's 25 seeds themself, blind (not looking at the bot's
  runs), with the page, following it only where they agree; BAVANG15 won. Their notes as they
  played are in the fixtures repo's `owner-play/BAVANG15-2026-12-05.md`, each point triaged there.
  The judgements in them: Grabber and Nacho Tong "seem undervalued by advisor"; "The advisor
  seems to undervalue death a lot"; on Strength for a third Full House rank, "i think thats a
  bit stronger than just noise play?"; on Ouija, "see ouija was not bad idea at all unlike what
  the advisor thought right?"; on the face-down cards' tip, "nobody in their mind would read this"; the skip
  lines "should bring up the skip tag doublings special to this deck because i keep forgetting
  them"; "every game has like 'win conditions' and landing on a double tag full house combo is
  one of them. maybe the advisor should be more aware of win conditions? [...] or if not win
  conditions, strong jumps in ante 8 boss chances"; and "does the advisor show in some way how
  strong my joker board is for ante 8 boss?".
- **2026-12-07** Asked whether, where both sides of skip-or-play show about 0% for the ante (the
  bot skipped 9 times there in 7 of the 8faf446 batch's 25 runs), the advice should play and keep
  the shop: "Yes, play there".
- **2026-12-07** On a chat reading their 2026-11-20 "there are not overnight runs" as a rule not
  to run at night: "why is there a 'not running at night' rule? i can suspend the pc, wake it up
  in the morning and the run continues. the only reason to split a task i can think of right now
  would be to not do too much in one sweep".
- **2026-12-07** On speeding up the advisor by giving each kind of work its own depth (after the
  `small` benchmark): "maybe if we have a decent idea how far we generally want to go on a
  specific work, we can go harder in some cases and softer in some, or is that too difficult and
  messy to figure out?"; and its priority: "I do think it's too risky to make this default for the
  advisor however, at least in current stage - for now I want to go all out on making the advisor
  give as good advice as it can, especially as it doesn't seem to play as well as me yet".
- **2026-12-08** On reading the skip measurement (bot runs skipping as advised against the same
  seeds playing every blind): "Drop the "per time" / restart framing and keep the verdict strictly
  per-run. Even if I restart ugly seeds
  when playing myself, the benchmark measures per-run decision quality on purpose, so Ante 1
  losses should count as full losses"; and "Be careful not to read individual pair outcomes as
  proof of whether a skip was right [...] Treat the pairs as a diagnostic filter rather than a
  noisy win-rate verdict: group divergences by tag and ante, and inspect the actual blind-select
  states to see whether the valuation or survival odds [...] are genuinely miscalibrated, so we
  come away with actionable failure patterns and fixture candidates."
- **2026-12-27** Asked how small a chance through the ante counts as "no real chance" for a skip,
  1% (the page) or 3% (the bot), with 3% for both recommended: "I don't fully understand the open
  question. seems you and every AI is suggesting 3% so go both for a follow-up".
- **2026-12-28** On which decks the advisor and its benchmark are for: "i remember it being more from moving to all decks and not
  being anaglyph specific"; "this advisor should be for all decks at gold stake so it would make sense to focus just on that, even
  though i did keep playing on anaglyph just to grind out some more gold stickers". On the order: "yes, all decks ahead of the
  anaglyph cards". On keeping some seeds unread: "not looking might mean we have less of an idea why sometimes the result seems to
  worsen". On README: "not just latest benchmark but some kind of longer visualization, in a visually nice way?"; "lets ensure this
  doesnt fall between the cracks".

## Each gap's impact

The gap's number and title are `docs/design.md`'s "Known gaps". Impact: high, medium, low or ?
(not rated yet), with the owner's one-line reason. On rating more: 2026-12-05, above.

| Gap | Title                                                                                                                                                                                                                                     | Impact    | Why                                                                                                                                           |
| ---:| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| 1   | Best play's search still misses sometimes                                                                                                                                                                                                 | low       | seems like low impact finetuning                                                                                                              |
| 2   | Best play and the simulated round try one target per consumable                                                                                                                                                                           | medium    | i think consumable targets need better support but idk how much of that this is                                                               |
| 3   | Random effects and DNA reach only part of the search                                                                                                                                                                                      | low       | seems like an edge case, depending on what random effects are                                                                                 |
| 4   | The simulated round only reports planets, money, hands left and the best card it drew for a held consumable (seen)                                                                                                                        | medium    | you said gap 2 and tarots so seems at least medium                                                                                            |
| 5   | Valuation is still split                                                                                                                                                                                                                  | high      | I don't like things being split, but does forcing unification work everywhere?                                                                |
| 6   | The simulated player's policy (decide_cards) is still partly a rulebook                                                                                                                                                                   | high      | i dont like relying on hardcoded rules where reasonable                                                                                       |
| 7   | Shop ranking and skip-or-play aren't confidence-based                                                                                                                                                                                     | high      | this probably should be aligned with best play?                                                                                               |
| 8   | The policy weighs what a discard does to the jokers only in this round's points, and only in its digs                                                                                                                                     | medium    | seems important                                                                                                                               |
| 9   | The long-run projection spends money on your main hand's planets                                                                                                                                                                          | medium    | idk what the issue is here but long run projections are important i think                                                                     |
| 10  | Packs are valued in two places, sized by their label                                                                                                                                                                                      | high      | seems like we  dont want to value them in 2 places?                                                                                           |
| 11  | advise.rs still holds the shop options, tarot valuation and outlook inline                                                                                                                                                                | high      | something to clean up then                                                                                                                    |
| 12  | Consumable slots, hands, discards and hand size grow only by a voucher bought now, and a slot only counts for Blue Seals                                                                                                                  | high      |                                                                                                                                               |
| 13  | The long run doesn't know the run ends                                                                                                                                                                                                    | high      |                                                                                                                                               |
| 14  | You can't keep a joker out of the sell choices                                                                                                                                                                                            | high      |                                                                                                                                               |
| 15  | Bosses whose rule isn't in the simulated round are played as plain blinds                                                                                                                                                                 | high      |                                                                                                                                               |
| 16  | What isn't valued ranks as worth nothing, and an empty slot counts as filled                                                                                                                                                              | high      |                                                                                                                                               |
| 17  | The money's finds add every joker's gain and count a full board's swaps in two units                                                                                                                                                      | highest   | i recall this being an annoyance in one of the tasks, took 3 days to do the task and it kept telling me how the judge doesnt do this and that |
| 18  | Growth is played for at Best play's own move, the simulated player's finish and its plays that cost no pace, in its digs only as this round's points (gap 8), and a joker the projection replaces counts only in this ante's blinds ahead | high      |                                                                                                                                               |
| 19  | The card order tried is one proposal, checked, not a search                                                                                                                                                                               | medium?   |                                                                                                                                               |
| 20  | Big hands: moves from the structure, screened by their score now                                                                                                                                                                          | medium    |                                                                                                                                               |
| 21  | Of the tags you hold only the Juggle Tag is read, and a tag's effect on a later blind is valued only in one case                                                                                                                          | high      |                                                                                                                                               |
| 22  | A joker bought or sold during a blind doesn't change that blind's hand size or discards                                                                                                                                                   | medium    |                                                                                                                                               |
| 23  | Shop options are ranked as alternatives, and a reroll doesn't count the shop it replaces                                                                                                                                                  | high      |                                                                                                                                               |
| 24  | A Stone card's rank and suit are shown and used, though the game hides them                                                                                                                                                               | medium    |                                                                                                                                               |
| 25  | After the first move, the simulated player knows the face-down cards                                                                                                                                                                      | high      | 2026-11-02, on what is left: every read of a face-down card high ((a) look-ahead, (b) tarot targets, (d) names, (f) fallback): "the advisor tool seeing things i dont see seems important"; (c) big hands, (e) low |
| 26  | A joker added to a board goes in one fixed place, so the jokers' order isn't the one you'd pick                                                                                                                                           | very high | is this botrunner or advisor? advisor rearranges. seems important                                                                             |
| 27  | The long run can't see a joker's future partner, so nothing builds toward a combo                                                                                                                                                         | high      | this seems very important but also.. very prone to heavy searching and overhead                                                               |
| 28  | Every blind ahead starts from your board as it is now, not the one the blinds before it leave                                                                                                                                             | medium    | not sure i understood                                                                                                                         |
| 29  | Plays that win the round now and are worth the same are shown as one arbitrary pick                                                                                                                                                       | medium    | which is the issue here? is this about seals etc?                                                                                             |
| 30  | Best play trades win chance for money by a dollar's weight that was never measured                                                                                                                                                        | high      | best play doing win/money/tarot etc considerations well is important                                                                          |
| 31  | Best play says "use Death first" without naming its cards                                                                                                                                                                                 | high      |                                                                                                                                               |
| 32  | An open pack's "skip" wins ties, even when skipping keeps nothing                                                                                                                                                                         | highest   | also how about taking just to sell for money consideration                                                                                    |
| 33  | Selling a Negative joker is counted as making room                                                                                                                                                                                        | very high | fix                                                                                                                                           |
| 34  | The simulated player never banks a free hand before the hand that wins                                                                                                                                                                    | medium    | i donbt understand this one; 2026-12-03, shown the measurement in game terms, chose to close it                                                |
| 35  | Every face-down card is named "face-down card", so the page can't say which to throw                                                                                                                                                      | high      | same as the other face up card one? or similar, adjacent.                                                                                     |
| 36  | Money past the cap buys nothing in the long run, and the race for the joker a buy replaces counts saves at the two bosses only                                                                                                            | high      | seems important for the economy or shop                                                                                                       |
| 37  | The jokers' order is one order for the board, never chosen for the moment it acts in                                                                                                                                                      | high      | order may need consideration at every action in specific situations, like copy or duplicationg consumables etc                                |
| 38  | The shop pool assumes every joker unlocked                                                                                                                                                                                                | low       | white stakes and not finished profiles are low prio for now                                                                                   |
