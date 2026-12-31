//! **Best play**: the move to make now in a blind. Every move (every play, every discard, for
//! your hand as it is and after each held consumable) is screened in stages, and the best are
//! played out by the simulated player over many rounds on the same draws, compared on one
//! measure (`sim::RoundGoals`) until the best is clear.

use super::*;
use super::value::{self, Gain, LongRun, Spending};

/// The draws of the face-down cards a play holding one is shown over (its hands and score
/// range): the first simulated rounds' (`sim::hidden_hands`). A budget: it shows, it doesn't rank.
const SHOWN_DRAWS: usize = 64;

/// Best play's tip on a hand holding a face-down card (the page marks its chance with ~ instead),
/// how it's worked out in the analysis' heuristics (`FACE_DOWN_NOTE`)
pub(super) const FACE_DOWN_TIP: &str = "Face-down cards: rough";

/// `FACE_DOWN_TIP` where no round was simulated (`FACE_DOWN_FALLBACK_NOTE`)
pub(super) const FACE_DOWN_FALLBACK_TIP: &str = "Face-down cards: by average score alone, rough";

/// The analysis' note on a hand holding a face-down card
pub(super) const FACE_DOWN_NOTE: &str = "Face-down cards: every play and discard with them (in a hand of up to 12 cards; in a bigger one the plays and discards its structure gives on 4 draws of them and every play holding one, each play screened by its mean score over up to 128 draws, fewer the more plays there are to rank (past 28 cards all face down, or fewer face down in a bigger hand; 4 at the least), and where even 16 draws can't rank every play holding one (past 42 cards all face down) the structure's plays only: a budget) and a tarot on them is tried, valued over what they could be (which of them it goes on too), drawn anew in each simulated round from the unseen cards (the draw pile and themselves) as both sorts and the boss allow (their order among themselves included; drawn card by card, then each redrawn 16 times given the others: close to every set that fits being as likely, a budget); a play holding one shows the hands it makes (up to 3, likeliest first) and its lowest to highest score over 64 of those draws. A card a tarot flips face up while changing it counts as seen (the game shows it). After the first move the simulated player can't see them either: it decides on 4 draws of what they could be by what the sorts show then: the consumable most of them use first is used and what's next decided again on the cards it shows, else, of those using none, where they disagree and not every one has a sure win, the action the policy's own estimates of the round's points value most summed over them (heuristic: ranked in points, not by what else the round is worth, such as money or growth), else the action most of them make (the first draw's on a tie); 4 draws is a budget; a consumable held for a face-down card goes, in each of those draws, on the card that draw put in its place; the cards it draws later in the round are dealt face down where the boss turns them down (The Mark's face cards, The Wheel's 1 in 7, The Fish's draw after a hand) and decided on the same way; a play's face-up cards are arranged round a face-down card, which keeps its place and is taken as doing nothing (heuristic); a play holding one is scored in that order but still listed as your hand holds it (not yet shown)";

/// Best play's fallback (no round simulated) with a face-down card in hand
pub(super) const FACE_DOWN_FALLBACK_NOTE: &str = "Face-down cards: no round was simulated here, so this play is the one that scores the most on average over 64 draws of what they could be, by score alone (heuristic); a play holding one shows the hands it makes and its lowest to highest score over them, a play keeping one held its lowest score over them (a range where it moves); its face-up cards arranged round a face-down card, which keeps its place and is taken as doing nothing (heuristic), scored in that order but still listed as your hand holds it (not yet shown)";

/// What a card drawn is worth with a held consumable on it, `gain` over its target in hand (your
/// run worth `now` with it used there, `kept` with it kept for a later hand): over keeping it, as
/// the round counts a use (`sim::Use::long`), and over the better of the two, what the page shows
/// ("worth more than anything in your hand, or kept for later")
fn drawn_over(now: f64, gain: f64, kept: f64) -> (f64, f64) {
    let on_it = now + gain;
    (on_it / kept - 1.0, on_it / kept.max(now) - 1.0)
}

/// A consumable to keep as the tip names it: a close call where the rounds find using it now as
/// good (`even`). That's told against using none only: beside another used first, or with a card
/// still to draw for it, just its name.
fn kept_as(name: &str, even: &[String], another_used: bool, worth_drawing: &[(String, String, f64)]) -> String {
    let close = even.iter().any(|n| n == name) && !another_used && !worth_drawing.iter().any(|w| w.1 == name);
    if close { format!("{name} (close call)") } else { name.to_string() }
}

/// A move of the group as good as the leader, by what its order reads (`group_keys`)
struct Near {
    /// Shown as good as the leader (or the leader), not only undecided at the round cap
    shown: bool,
    /// A consumable used first
    uses: bool,
    /// By its own first use, 2: one to use now; 0: one a later hand's cards are worth more on;
    /// 1: none, or one nothing is gained by keeping (a planet)
    kind: u8,
    /// A play that wins the round right now, no joker sold for it
    wins: bool,
    /// Its value on the race's rounds, and its estimate (the leader's plus their paired difference)
    values: Vec<f64>,
    estimate: f64,
}

/// How each move of the group is ordered before its estimate: a play that wins now and uses no
/// consumable it doesn't need, then by its use (`Near::kind`). One to use now counts as such only
/// where its move doesn't read below the best of the others, however little (a consumable used
/// can't be taken back): the best of those shown as good, else of those undecided. A move only
/// undecided (a blind nearly lost: a third fewer wins can be undecided at the cap) goes by its
/// own use too, never the leader's, but no higher than the best kind shown as good, so what comes
/// first of a kind reads no lower than one shown as good; its consumable is never named first for
/// winning now, as only a use shown as good as keeping it is taken (D8).
fn group_keys(near: &[Near]) -> Vec<(bool, u8)> {
    let best_other = |shown: bool| near.iter().filter(|n| n.shown == shown && n.kind == 1).max_by(|x, y| x.estimate.total_cmp(&y.estimate));
    let other = best_other(true).or_else(|| best_other(false));
    let kinds: Vec<u8> = near.iter().map(|n| if n.kind == 2 && other.is_some_and(|o| compare::dips_below(&n.values, &o.values)) { 1 } else { n.kind }).collect();
    let top = near.iter().zip(&kinds).filter(|(n, _)| n.shown).map(|(_, k)| *k).max().unwrap_or(1);
    near.iter().zip(&kinds).map(|(n, &k)| (n.wins && (!n.uses || n.shown && k == 2), if n.shown { k } else { k.min(top) })).collect()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn best_play(ctx: &Ctx, lr: &LongRun, spending: &Spending, tarots: &[TarotValue], hand_order: &[usize], ahead: Option<&value::Ahead>, places: Option<&[usize]>, advised: Option<&[usize]>) -> Option<PlayAdvice> {
    let (run, data) = (ctx.run, ctx.data);
    if !(run.screen.in_blind() && !run.hand.is_empty()) {
        return None;
    }
    // the cards Cerulean Bell keeps selected, by their places in your hand: in every move
    let forced = run.forced_cards();
    // your jokers as the analysis holds them (arranged as you'd arrange them: `analyze`), each
    // by its name and its place in your row
    let row = JokerRow { data, names: run.jokers.iter().map(|j| data.name(&j.key).to_string()).collect(), places: places.map_or_else(|| (0..run.jokers.len()).collect(), <[usize]>::to_vec), advised: advised.map(<[usize]>::to_vec), need: run.blind_in_play().map(|c| c.target - c.scored) };
    let row = &row;
    let mut b = ctx.base.clone();
    // each card of your hand by what you can see of it (a face-down one by its place and the
    // sorts: `model::hand_labels`)
    let names = crate::model::hand_labels(&run.hand);
    let names = &names[..];
    // A planet from a Blue Seal held at round end is the planet of the hand played last
    // (card.lua): that hand +1 level and Constellation ×0.1, as its gain in the same
    // long-run projection everything else is valued by. One value per hand type.
    let has_seals = run.hand.iter().chain(&run.draw_pile).any(|c| c.seal == Some(crate::model::Seal::Blue));
    // A dollar won this round, in the same long-run measure: what +$10 does, spent once and
    // held (rerolls and packs, `Spending`)
    let dollar_gain = ((lr.value(&Gain::money(10.0)) * spending.ratio(lr, run.dollars + 10.0, run.dollars) - 1.0) / 10.0).max(0.0);
    b.deck_remaining = run.draw_pile.len() as i64;
    // What each consumable you hold that goes on cards leaves the run by Ante 8 used now, beside
    // keeping it for a later hand (`TarotValue::kept`, `LongRun::use_or_keep`). Heuristic: a later hand is one you'd be dealt, its best targets there;
    // the better of several hands you'd see isn't counted, nor what a deck changed sooner does in
    // this ante's blinds ahead. A round that uses it is worth that much more, where the
    // rounds show it (`sim::Use::long`).
    // None: nothing goes on cards, or the run ends with this blind (`tarot_values`)
    let keeping: Vec<Option<value::UseOrKeep>> = par_map(tarots, |t| {
        (!t.kept.is_empty()).then(|| {
            let now: Vec<Vec<Card>> = if t.decks.is_empty() { vec![t.deck.clone().unwrap_or_else(|| ctx.fresh_deck.clone())] } else { t.decks.iter().map(|d| d.1.clone()).collect() };
            lr.use_or_keep(&now, &t.kept)
        })
    });
    let keeping_of = |key: &str| tarots.iter().zip(&keeping).find(|(t, _)| t.key == key).and_then(|(_, k)| *k);
    // One to use now on its targets in hand: its deck worth more than yours as it is (over
    // `EQUAL`; its target race found the set better too), and by the estimate at least what a later
    // hand's cards would leave on average. The best of several later hands isn't counted, so
    // below that average it's kept; above it, waiting on could bring more or never find a card
    let pays_now = |t: &TarotValue| t.use_effect.is_some() && t.targets.is_some() && t.long_mult.unwrap_or(1.0) - 1.0 > compare::EQUAL && keeping_of(&t.key).is_some_and(|k| k.ratio >= 0.0);
    // Cards worth drawing this round: for each consumable you hold that goes on one card, how
    // much more your run is worth with it used on a card in the draw pile than on its target in
    // your hand (the one its search chose: `tarot_values`), by `LongRun::deck_value` (quick
    // projection, then the full one; Blue Seal planets counted). A
    // simulated round that draws one is worth that much more (`RoundGoals::seen`).
    // (and whether any counted something in the blinds still ahead)
    // (and beside each what the page shows for it: how much more than the better of its target in
    // hand and keeping it, `over_both`)
    let (seen, over_both, seen_ahead): (Vec<(String, Card, f64)>, Vec<f64>, bool) = {
        use crate::engine::consumable;
        let deck = &ctx.fresh_deck;
        let idx_of = |c: &Card| deck.iter().position(|d| d.same_kind(c));
        // the cards still to come as the game counts them: the draw pile and the face-down cards
        // in hand (UI_definitions.lua `G.UIDEF.view_deck`), never which of them is face down
        let mut kinds: Vec<Card> = vec![];
        for c in run.draw_pile.iter().chain(run.hand.iter().filter(|c| c.face_down)).map(|c| Card { face_down: false, ..*c }) {
            if !kinds.iter().any(|k| k.same_kind(&c)) {
                kinds.push(c);
            }
        }
        let mut out: Vec<(String, Card, f64)> = vec![];
        let mut over_both: Vec<f64> = vec![];
        let mut any_ahead = false;
        for held in run.consumables.iter().filter(|_| !super::run_ends_here(run)) {
            if out.iter().any(|(k, _, _)| k == &held.key) {
                continue;
            }
            let Some((effect, 1, 1)) = data.center(&held.key).and_then(|x| consumable::card_effect(&held.key, &x.config)) else { continue };
            // (a Stone card in the draw pile only where you can tell what it would become)
            let kinds: Vec<Card> = kinds.iter().filter(|k| consumable::outcome_shown(effect, k)).copied().collect();
            let val = |card: &Card, rounds: usize| idx_of(card).map(|i| lr.deck_value(&consumable::apply(effect, deck, &[i]), 0.0, rounds));
            // its searched target, not the best of noisy values; never below not using it
            // (1.0: your deck as it is, exact on the same rounds); on a face-down card, the decks
            // of what it could be (`decks`)
            let searched = tarots.iter().find(|t| t.key == held.key);
            let target = searched.and_then(|t| t.deck.clone());
            let now = |rounds: usize| searched.and_then(|t| t.deck_long(lr, 0.0, rounds)).unwrap_or(1.0).max(1.0);
            // a quick screen, then what clears the noise margin on the full projection; the
            // screen and the target it's compared with on the money the effect earns over all
            // the kinds it changes (one measure, 96 rounds: each kind's own would be 96 rounds a kind against the
            // screen's 48), what passes it with its own (`deck_value`)
            let changed: Vec<(f64, Vec<Card>)> = kinds.iter().filter_map(|k| idx_of(k).map(|i| consumable::apply(effect, deck, &[i]))).filter(|d| d != deck).map(|d| (1.0, d)).collect();
            let earns = lr.deck_income(changed, (0, 0, 0));
            let now_q = searched.and_then(|t| t.deck_long_earning(lr, 0.0, TARGET_SCREEN_ROUNDS, Some(earns))).unwrap_or(1.0).max(1.0);
            let now_f = now(value::TAROT_ROUNDS);
            let quick = par_map(&kinds, |k| idx_of(k).map_or(0.0, |i| lr.deck_value_earning(&consumable::apply(effect, deck, &[i]), 0.0, TARGET_SCREEN_ROUNDS, earns)) - now_q);
            let likely: Vec<Card> = kinds.iter().zip(&quick).filter(|(_, g)| **g > compare::EQUAL).map(|(k, _)| *k).collect();
            let full = par_map(&likely, |k| val(k, value::TAROT_ROUNDS).unwrap_or(0.0) - now_f);
            // and in the blinds still ahead in this ante (`value::Ahead::deck`), for the cards
            // whose Ante 8 worth passed (a budget: the screen is by that worth), against the same
            // deck the Ante 8 part is (its target, or your deck as it is when that's worth more)
            // (a pick of several decks, a random effect or one on a face-down card: your deck)
            let than = target.clone().filter(|_| now_f > 1.0).unwrap_or_else(|| deck.clone());
            let against = ahead.filter(|_| !likely.is_empty()).map(|a| a.deck_runs(&than));
            let in_ahead = |k: &Card| ahead.zip(idx_of(k)).zip(against.as_ref()).map_or(0.0, |((a, i), r)| a.deck(&consumable::apply(effect, deck, &[i]), r));
            // (and worth more on it than kept for a later hand, by which the round counts it: what
            // it adds over keeping it, as a use on its target in hand is counted, `kept`)
            let later = keeping_of(&held.key).map_or(1.0, |k| k.kept);
            for (k, g) in likely.into_iter().zip(full) {
                let (over, shown) = drawn_over(now_f, g, later);
                if g > compare::EQUAL && over > compare::EQUAL {
                    let a = in_ahead(&k);
                    any_ahead |= a > 0.0;
                    out.push((held.key.clone(), k, over + a));
                    // (what the blinds ahead gain is against the target in hand already: a use
                    // there counts nothing of its own in them, so a card drawn is worth only what
                    // it adds past that)
                    over_both.push(shown + a);
                }
            }
        }
        (out, over_both, any_ahead)
    };
    // What the jokers a round changes (Square, Green Joker, Ice Cream, …) are left with at its
    // end, in the same long-run measure: per Mult, ×Mult and Chip, and used up
    // (`LongRun::joker_worth`). A move that grows one is worth that much more. Each goal also
    // counts what it does in the blinds still ahead in this ante (`ahead`, `value::Ahead`).
    // The round's goals: those and the planets, a dollar and a hand left (`LongRun::round_goals`)
    // (and the cards in hand by what playing them does in the blinds ahead: The Pillar)
    let cards = ctx.specs.iter().find(|x| x.in_progress()).map_or((&[][..], &[][..]), |x| (&x.start.hand[..], &x.start.deck[..]));
    let goals = sim::RoundGoals { seen: seen.clone(), ..lr.round_goals(has_seals, dollar_gain, true, ahead, &ctx.base, cards) };
    let counts_ahead = goals.dollar_ahead > 0.0 || goals.planet_ahead.iter().any(|&x| x > 0.0) || seen_ahead || goals.jokers.iter().any(|w| w.ahead.counts()) || !goals.played_ahead.is_empty();
    // one more of each, by what it adds to a won round in both parts (`RoundGoals::value`)
    let one_more = |w: &sim::JokerWorth, f: usize| goals.value(&sim::Outcome { won: 1.0, grown: sim::Grown { long: (1.0 + w.per[f]).ln(), ahead: w.ahead.up[f], used: 0.0 }, ..Default::default() }) - 1.0;
    let grows: Vec<(String, [f64; 3])> = goals.jokers.iter().map(|w| (data.name(&w.key).to_string(), std::array::from_fn(|f| one_more(w, f)))).collect();
    let worth_drawing: Vec<(String, String, f64)> = seen
        .iter()
        .zip(&over_both)
        .filter(|(_, g)| **g > compare::EQUAL)
        .map(|((k, c, _), g)| (c.label(), run.consumables.iter().find(|x| &x.key == k).map_or(k.clone(), |x| x.name.clone()), *g))
        .collect();
    // Look-ahead: each candidate first move is simulated through the rest of the round.
    let look = ctx.specs.iter().find(|x| x.in_progress()).map(|spec| {
        let mut bb = b.clone();
        // The simulated player plays toward the same measure the advice ranks by
        bb.goals = Some(goals.clone());
        let start = spec.start.clone();
        let seed = ctx.opts.seed;
        // Consumables you hold, as the round can use them: tarots and spectral cards by
        // what they do to your hand, planets by the level they add. Every move is simulated
        // with them still held (used as the simulated player decides: `sim::use_if_better`, `sim::finish_with_uses`), and each
        // gets a row of its own: use it now, then the best move after it.
        let uses: Vec<sim::Use> = run
            .consumables
            .iter()
            .filter_map(|c| {
                if let Some(t) = tarots.iter().find(|t| t.key == c.key) {
                    return t.use_effect.clone().map(|u| sim::Use { long: keeping_of(&t.key).map_or(0.0, |k| k.shown), ..u });
                }
                let center = data.center(&c.key).filter(|x| x.set == "Planet")?;
                let h = center.config.get("hand_type")?.as_str().and_then(crate::engine::HandType::from_name)?;
                let mut levels = [0; 12];
                levels[h as usize] = 1;
                Some(sim::Use { name: center.name.clone(), key: c.key.clone(), levels, planet: true, ..Default::default() })
            })
            .collect();
        // a consumable used first: the cards its value chose (`TarotValue::targets`, whose use
        // this is: `uses` above); a planet goes on none
        let targets_of = |name: &str| tarots.iter().find(|t| t.name == name && t.use_effect.is_some()).and_then(|t| t.targets.clone());
        // `hand_order`: each card's place in your hand, those a consumable used first destroyed
        // left out (`order_of`)
        let to_opt = |m: &sim::Move, st: &RoundStart, board: &Board, hand_order: &[usize], (p, mean, spare, cash, planets, grown): (f64, f64, f64, f64, f64, f64), use_first: Option<String>| {
            let full = move_hand(st, board);
            let hand = &full[..];
            // A play is shown in the order to play it; a discard by rank (order doesn't matter),
            // face-down cards after the rest by their place (their stand-ins' ranks aren't theirs)
            let sorted_discard;
            let (action, idx) = match m {
                sim::Move::Play(v) => ("play", v),
                sim::Move::Discard(v) => {
                    let mut v = v.clone();
                    v.sort_by_key(|&i| match drawn(st, i) {
                        // (Stone cards last, as the game sorts them)
                        false => (false, std::cmp::Reverse(if hand[i].is_stone() { 0 } else { hand[i].rank.0 }), hand[i].suit as u8, 0),
                        true => (true, std::cmp::Reverse(0), 0, hand_order.get(i).copied().unwrap_or(usize::MAX)),
                    });
                    sorted_discard = v;
                    ("discard", &sorted_discard)
                }
            };
            let mut idx = idx.clone();
            // each card as you see it; Cryptid's copies, and a card Death copies a face-down card
            // onto, named by the card they copy, as what the analysis holds there is a stand-in's
            // (`drawn`)
            let label = |i: usize| match copy_source(st, i).filter(|&p| i >= st.hand.len() || drawn(st, p)) {
                Some(p) => format!("copy of {}", shown(hand, p, hand_order, names)),
                None => shown(hand, i, hand_order, names),
            };
            // a play holding a face-down card shows its hand and score over what the card could
            // be (the draws the first simulated rounds meet, `sim::hidden_hands`), never the
            // stand-in's alone: the hands it makes, likeliest first, and its lowest to highest
            // score (what it surely scores: the lowest of each draw's)
            let blind = action == "play" && idx.iter().any(|&i| drawn(st, i));
            let mut range = None;
            let (name, score, sure, dig, arrange, jokers) = if blind {
                let d = OverDraws::of(board, &sim::hidden_hands(board, st, seed, SHOWN_DRAWS), &idx);
                range = Some((d.lo, d.hi));
                (d.name, d.lo, d.sure, d.dig, (vec![], vec![]), (vec![], vec![]))
            } else if action == "play" {
                let (order, arrange, jokers, o) = arranged(board, hand, &idx, hand_order, &label, row);
                let dig = idx.len().saturating_sub(o.scoring.len());
                idx = order;
                (o.hand.name().to_string(), o.score, o.sure, dig, arrange, jokers)
            } else {
                (String::new(), 0.0, 0.0, 0, (vec![], vec![]), (vec![], vec![]))
            };
            let cards: Vec<String> = idx.iter().map(|&i| label(i)).collect();
            // cards a consumable added aren't in your hand yet: no position
            let indices = idx.iter().filter(|&&i| i < hand_order.len()).map(|&i| hand_order[i]).collect();
            PlayOption { spare_hands: spare, round_money: cash, action: action.into(), cards, indices, dig, hand: name, score, score_range: range, sure, p_win: p, mean_total: mean, use_targets: use_first.as_ref().and_then(|n| targets_of(n)), use_first, sell_first: None, sell_index: None, sell_key: None, planets, grown, deck_left: 0.0, tie: false, blind, then: None, arrange: arrange.0, arrange_indices: arrange.1, jokers: jokers.0, joker_indices: jokers.1 }
        };
        // your hand's places as the analysis' order has them (`hand_order`)
        let ordered = |places: &[usize]| -> Vec<usize> { places.iter().filter_map(|p| hand_order.iter().position(|h| h == p)).collect() };
        // where a consumable used first goes, in that order: the cards it names (`Use::apply_on`)
        let on_of = |name: &str| targets_of(name).map_or(vec![], |t| ordered(&t.places));
        // your hand's places after the consumable used first (one that destroys cards takes its
        // own away)
        let order_of = |use_first: Option<&str>, st: &RoundStart| -> Vec<usize> {
            let gone = use_first.and_then(|n| uses.iter().find(|u| u.name == n)).map_or(vec![], |u| u.removed_from(&st.hand, &on_of(&u.name)));
            hand_order.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, &p)| p).collect()
        };
        // Exact ties are broken by the cards themselves as you see them (`tie_key`), so neither
        // the order your hand is sorted in nor what a face-down card is changes the advice
        let canon = |m: &sim::Move, st: &RoundStart, hand: &[Card]| {
            let (kind, idx) = match m {
                sim::Move::Play(v) => (0, v),
                sim::Move::Discard(v) => (1, v),
            };
            (kind, tie_key(st, hand, idx))
        };
        // Every move: every play and every discard, for your hand as it is and after each
        // held consumable (used first). No move needs a rule to be considered. A hand of
        // more than `sim::ALL_MOVES_MAX` cards gives far more than a race can take: its moves
        // come from its structure, over every card (`moves_of`, `sim::big_hand_moves`), with its
        // face-down cards drawn on seeds the race never plays.
        // Verdant Leaf (every card debuffed until a joker is sold: blind.lua `Blind:debuff_card`,
        // card.lua `Card:sell_card`): selling each joker that can be sold is a first step of its
        // own, as a consumable's use is, its moves played and shown on the board the sale leaves
        // (the blind lifted, every card's debuff set again: `Board::sell_joker`,
        // `Board::debuff_cards`), all raced against keeping them all, whose first move is played
        // with every card debuffed (the round's later hands weigh a sale again, `sim::leaf_sale`)
        // The first steps are narrowed down by simulation before every move after them is tried
        // (a budget: (1 + the jokers sellable) × every move didn't fit the live page's time limit,
        // 2026-11-30): each step, keeping them all or a sale, with the simulated player playing
        // the round on from it (`sim::outcomes_played`; kept, its first hand decided with every
        // joker kept, `RoundStart::keep_jokers`), on the race's own rounds and measure;
        // a step clearly worse than the leader is dropped, the rest (as good, or still in at
        // `STEP_SCREEN_MAX` rounds) get every move
        let (sales, keep_in) = {
            let all = leaf_sales(&bb, &start, data, row);
            if all.is_empty() {
                (all, true)
            } else {
                let kept = RoundStart { keep_jokers: true, ..start.clone() };
                let steps: Vec<(&Board, &RoundStart)> = std::iter::once((&bb, &kept)).chain(all.iter().map(|x| (&x.board, &x.start))).collect();
                let screen = compare::race_by_round(
                    steps.len(),
                    SEARCH_FIRST,
                    STEP_SCREEN_MAX,
                    |_| steps.len(),
                    |c, i| sim::outcomes_played(steps[c].0, steps[c].1, i..i + 1, seed, &uses).remove(0),
                    |o| goals.value(o),
                    |o| (1.0 - o.won) * (o.total / start.target.max(1.0)).min(1.0),
                    |x, y| y.cmp(&x),
                    true,
                );
                let out = |c: usize| matches!(screen.left[c], Some((_, "worse")));
                let kept: Vec<LeafSale> = all.into_iter().enumerate().filter(|(k, _)| !out(k + 1)).map(|(_, x)| x).collect();
                (kept, !out(0))
            }
        };
        // a first use of one to use now (`pays_now`): of moves as good it goes before one without
        // it, so it's named while its cards are in hand (in the race's exact ties too: in an easy
        // blind most moves are)
        let use_now = |used: &Option<String>| used.as_ref().and_then(|n| tarots.iter().find(|t| &t.name == n)).filter(|t| pays_now(t));
        type Cand = (sim::Move, Board, RoundStart, Vec<sim::Use>, Option<String>, Option<usize>);
        let mut cands: Vec<Cand> = vec![];
        // the moves of the ways to start the screen below drops, never raced: the reference plays
        // them too (`Options::reference`), so what the screen loses is in the pick's gap
        let mut dropped: Vec<Cand> = vec![];
        // the consumables worth using here that the screen below finds as good used now as kept,
        // either way (a difference in the decks they leave the rounds don't show counts nothing in it,
        // `sim::Use::long`; one still undecided at its cap isn't among them): a close call, which another
        // seed can turn (docs/design.md gap 4), said in the tip
        let mut even: Vec<String> = vec![];
        let firsts = std::iter::once((None, &bb, &start)).filter(|_| keep_in).chain(sales.iter().enumerate().map(|(s, x)| (Some(s), &x.board, &x.start)));
        for (sale, bb, start) in firsts {
            // the ways to start: no consumable used first, or each of them (the board and hand it
            // leaves, the ones still held after it)
            type Step = (Option<String>, Board, RoundStart, Vec<sim::Use>);
            let mut steps: Vec<Step> = vec![(None, bb.clone(), start.clone(), uses.clone())];
            for (k, u) in uses.iter().enumerate() {
                if uses[..k].iter().any(|x| x.name == u.name) {
                    continue;
                }
                // (one on cards you pick goes on the forced card too: its targets were chosen with
                // it, `tarot_values`; a planet goes on none)
                if targets_of(&u.name).is_some_and(|t| forced.iter().any(|i| !t.places.contains(i))) {
                    continue;
                }
                let Some((b2, s2)) = used_first(u, bb, start, &on_of(&u.name)) else { continue };
                let rest: Vec<sim::Use> = uses.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, x)| x.clone()).collect();
                steps.push((Some(u.name.clone()), b2, s2, rest));
            }
            // Those of the consumables weighed against keeping them, and none used, are narrowed
            // down as the sales are, before every move after them is tried: the simulated player
            // plays the round on from each (its first hand with no other used,
            // `RoundStart::keep_uses`); one clearly worse than the leader is dropped, and of those
            // shown as good as each other one is kept: one to use now (`use_now`, the most by
            // Ante 8 first) that doesn't read below none used, else none used (D8). One still undecided at `USE_SCREEN_MAX` rounds
            // stays too, as do the others held (a planet, Black Hole: nothing gained by waiting)
            let screened: Vec<usize> = (0..steps.len()).filter(|&c| steps[c].0.as_ref().is_none_or(|n| tarots.iter().any(|t| &t.name == n && keeping_of(&t.key).is_some()))).collect();
            let mut keep = vec![true; steps.len()];
            if screened.len() > 1 {
                let starts: Vec<RoundStart> = screened.iter().map(|&c| RoundStart { keep_uses: true, ..steps[c].2.clone() }).collect();
                let step = |c: usize| &steps[screened[c]];
                // `Greater`: x first
                let prefer = |x: usize, y: usize| {
                    let worth = |c: usize| use_now(&step(c).0).map_or(0.0, |t| t.long_mult.unwrap_or(1.0));
                    worth(x).total_cmp(&worth(y)).then_with(|| step(y).0.cmp(&step(x).0))
                };
                let screen = compare::race_by_round(
                    screened.len(),
                    SEARCH_FIRST,
                    USE_SCREEN_MAX,
                    |_| screened.len(),
                    |c, i| sim::outcomes_played(&step(c).1, &starts[c], i..i + 1, seed, &step(c).3).remove(0),
                    |o| goals.value(o),
                    |o| (1.0 - o.won) * (o.total / start.target.max(1.0)).min(1.0),
                    prefer,
                    true,
                );
                let as_good = |c: usize| c == screen.leader || screen.tied[c];
                let value = |c: usize| screen.samples[c].iter().map(|o| goals.value(o)).collect::<Vec<f64>>();
                let none = (0..screened.len()).find(|&c| as_good(c) && step(c).0.is_none()).map(value);
                let one = (0..screened.len()).filter(|&c| as_good(c) && (step(c).0.is_none() || !none.as_ref().is_some_and(|n| compare::dips_below(&value(c), n)))).max_by(|&x, &y| prefer(x, y));
                if let Some(n) = none.as_ref().filter(|_| sale.is_none()) {
                    let worth_it = |t: &&TarotValue| t.long_mult.unwrap_or(1.0) - 1.0 > compare::EQUAL;
                    let close = (0..screened.len()).filter(|&c| as_good(c) && !compare::dips_below(&value(c), n) && !compare::dips_below(n, &value(c))).filter_map(|c| step(c).0.as_ref());
                    even.extend(close.filter(|u| tarots.iter().find(|t| &&t.name == u).filter(worth_it).is_some()).cloned());
                }
                for (c, &at) in screened.iter().enumerate() {
                    keep[at] = Some(c) == one || (!as_good(c) && screen.left[c].is_none());
                }
            }
            for ((used, b2, s2, rest), kept) in steps.into_iter().zip(keep) {
                if kept || ctx.opts.reference {
                    let into = if kept { &mut cands } else { &mut dropped };
                    // (their places in the hand this start leaves; none where the use destroyed one)
                    let on = used.as_deref().and_then(|n| Some((uses.iter().find(|u| u.name == n)?, targets_of(n)?)));
                    let forced = on.map_or(forced.clone(), |(u, t)| forced_after(&forced, &t.places, data, &u.key));
                    let left = order_of(used.as_deref(), start);
                    let forced: Vec<usize> = forced.iter().filter_map(|i| left.iter().position(|p| p == i)).collect();
                    into.extend(moves_of(&s2, &b2, seed, &forced).into_iter().map(|m| (m, b2.clone(), s2.clone(), rest.clone(), used.clone(), sale)));
                }
            }
        }
        let outcomes = |c: &Cand, range: std::ops::Range<usize>| -> Vec<sim::Outcome> {
            let (m, b, st, u, ..) = c;
            sim::outcomes_after(b, st, m, range, seed, u)
        };
        // a hand the game allows a move from always has one; none means nothing to race: the fallback below (the best play of your hand, if any) instead of
        // ranking an empty field
        if cands.is_empty() {
            return (vec![], vec![], None, vec![], None, vec![]);
        }
        // All compared in one race (see `compare`), on one measure per simulated round, as
        // the shop ranking does: winning it, times the long-run value of what it leaves you
        // (the planets Blue Seals held at the end make, and its money: hands left over at cash
        // out and what it pays as you go, each by its gain in the long-run projection). A lost
        // round counts 0; how close a lost round came to the target orders what the value
        // can't separate (a round you nearly always lose). Points past the target count for
        // nothing, so a won round adds nothing there.
        let utility = |o: &sim::Outcome| goals.value(o);
        let progress = |o: &sim::Outcome| (1.0 - o.won) * (o.total / start.target.max(1.0)).min(1.0);
        let mean_u = |v: &[sim::Outcome]| v.iter().map(utility).sum::<f64>() / v.len().max(1) as f64;
        let keys: Vec<_> = cands.iter().chain(&dropped).map(|c| (c.5, use_now(&c.4).is_none(), c.4.clone(), canon(&c.0, &c.2, &move_hand(&c.2, &c.1)))).collect();
        let ck = |c: usize| &keys[c];
        // the budget, halving many moves (`compare::halving`)
        let budget = compare::halving(SEARCH_BUDGET, SEARCH_FIRST, cands.len());
        let race = compare::race_by_round(
            cands.len(),
            SEARCH_FIRST,
            compare::MAX,
            budget,
            |c, i| outcomes(&cands[c], i..i + 1).remove(0),
            utility,
            progress,
            |x, y| ck(y).cmp(ck(x)),
            // a lost round counts 0
            true,
        );
        // as good as the leader: shown equal, or still undecided at the round cap (`compare::MAX` rounds
        // couldn't tell them apart); a move still in at the analysis' deadline is neither: not
        // decided, ranked below the leader by its estimate
        let tied: Vec<bool> = race.tied.iter().zip(&race.undecided).map(|(t, u)| *t || *u).collect();
        race.note_time_up("Best play");
        let time_limit = race.timed_out.map(|n| {
            let still = race.still.iter().filter(|u| **u).count();
            format!("stopped at {} after {n} rounds: the best so far, not decided{}", crate::progress::limit_words(), if still > 0 { format!(" ({still} other move{} still in, not told apart from it yet)", if still == 1 { "" } else { "s" }) } else { String::new() })
        });
        // how each move left the race, for the reference (`Options::reference`)
        let fate: Vec<String> = (0..cands.len() + dropped.len())
            .map(|c| match race.left.get(c).copied().flatten() {
                _ if c >= cands.len() => "its way to start screened out".to_string(),
                _ if c == race.leader => "the race's leader".to_string(),
                Some((n, "equal")) if !race.tied[c] => format!("equal after {n} rounds to a move later found worse"),
                Some((n, why)) => format!("{why} after {n} rounds"),
                None if race.timed_out.is_some() => format!("still in at {}", crate::progress::limit_words()),
                None => "undecided at the cap".to_string(),
            })
            .collect();
        let (outs, leader) = (race.samples, race.leader);
        // the yardstick for the search itself (`Options::reference`): every move on rounds of
        // its own, as many as the race's most, those of the ways to start screened out too; one
        // that can't be the best on the first `REFERENCE_FIRST` stops there (`means_stopping`)
        let all: Vec<&Cand> = cands.iter().chain(&dropped).collect();
        let (reference, stopped) = if ctx.opts.reference {
            let from = compare::MAX;
            compare::means_stopping(all.len(), REFERENCE_FIRST, from, |c, r| outcomes(all[c], from + r.start..from + r.end).iter().map(utility).collect())
        } else {
            (vec![], vec![])
        };
        let mut opts: Vec<PlayOption> = (0..cands.len())
            .map(|c| {
                let v = &outs[c];
                let k = v.len().max(1) as f64;
                let avg = |f: fn(&sim::Outcome) -> f64| v.iter().map(f).sum::<f64>() / k;
                let (m, b, st, _, use_first, sale) = &cands[c];
                // what the jokers' numbers add to the round's value (`RoundGoals::value` with them
                // against without), a lost round nothing; and what the consumables used add to it
                let without = |g: fn(sim::Grown) -> sim::Grown| v.iter().map(|o| goals.value(o) - goals.value(&sim::Outcome { grown: g(o.grown), ..*o })).sum::<f64>() / k;
                let grown = without(|g| sim::Grown { used: g.used, ..Default::default() });
                let deck_left = without(|g| sim::Grown { used: 0.0, ..g });
                let order = order_of(use_first.as_deref(), sale.map_or(&start, |s| &sales[s].start));
                let mut o = to_opt(m, st, b, &order, (avg(|o| o.won), avg(|o| o.total), avg(|o| o.spare), avg(|o| o.cash), avg(|o| o.planets), grown), use_first.clone());
                o.tie = tied[c];
                o.deck_left = deck_left;
                if let Some(s) = sale.map(|s| &sales[s]) {
                    (o.sell_first, o.sell_index, o.sell_key) = (Some(s.name.clone()), Some(s.index), Some(s.key.clone()));
                }
                if matches!(m, sim::Move::Discard(_)) {
                    let mut by: std::collections::HashMap<crate::engine::HandType, (usize, f64)> = std::collections::HashMap::new();
                    for (h, sc) in v.iter().filter_map(|o| o.next) {
                        let e = by.entry(h).or_insert((0, 0.0));
                        e.0 += 1;
                        e.1 += sc;
                    }
                    o.then = by.into_iter().max_by_key(|(h, (n, _))| (*n, *h as u8)).map(|(h, (n, sum))| (h.name().to_string(), sum / n as f64, n as f64 / k));
                }
                o
            })
            .collect();
        let score_of = |c: usize| mean_u(&outs[c]);
        let mut order: Vec<usize> = (0..cands.len()).collect();
        // the leader, then its ties, then the rest by their measure
        order.sort_by(|&x, &y| (y == leader).cmp(&(x == leader)).then(tied[y].cmp(&tied[x])).then(score_of(y).total_cmp(&score_of(x))).then(ck(x).cmp(ck(y))));
        // Moves as good as the leader are equal as far as can be told: among them a play that
        // wins the round right now goes first (nothing to gain by waiting) that uses no consumable
        // and sells no joker it doesn't need, one to use now (`use_now`) first; then the other
        // moves that first use one of those, then the best
        // estimate, then how close lost rounds came, then by the cards themselves. The estimate
        // is paired: the leader's value plus each one's difference to it on the rounds both
        // were sampled on (ties stop early; their own averages are over fewer, other rounds).
        let need = start.target - start.scored;
        // one a later hand's cards are worth more on goes after the moves as good without it
        // (`group_keys`)
        let use_order = |o: &PlayOption| match &o.use_first {
            Some(_) if use_now(&o.use_first).is_some() => 2,
            Some(n) if tarots.iter().any(|t| &t.name == n && keeping_of(&t.key).is_some()) => 0,
            _ => 1,
        };
        let group = order.iter().take_while(|&&c| c == leader || tied[c]).count();
        let prog = |c: usize| outs[c].iter().map(progress).sum::<f64>() / outs[c].len().max(1) as f64;
        let estimate = |c: usize| {
            let k = outs[c].len().min(outs[leader].len());
            score_of(leader) + mean_u(&outs[c][..k]) - mean_u(&outs[leader][..k])
        };
        let near: Vec<Near> = order[..group]
            .iter()
            .map(|&c| Near {
                shown: c == leader || race.tied[c],
                uses: opts[c].use_first.is_some(),
                kind: use_order(&opts[c]),
                // (nothing sold that it doesn't need, D8)
                wins: opts[c].action == "play" && opts[c].sell_first.is_none() && opts[c].sure >= need,
                values: outs[c].iter().map(utility).collect(),
                estimate: estimate(c),
            })
            .collect();
        let mut in_group: Vec<(usize, (bool, u8))> = order[..group].iter().copied().zip(group_keys(&near)).collect();
        in_group.sort_by(|&(x, kx), &(y, ky)| ky.cmp(&kx).then(estimate(y).total_cmp(&estimate(x))).then(prog(y).total_cmp(&prog(x))).then(ck(x).cmp(ck(y))));
        for (at, (c, _)) in in_group.into_iter().enumerate() {
            order[at] = c;
        }
        let first = order[0];
        for &c in &order {
            opts[c].tie = c != first && (c == leader || tied[c]);
        }
        // the pick against the reference's best, on a block of rounds neither was chosen on
        let gap = (!reference.is_empty()).then(|| {
            let best = (0..reference.len()).max_by(|&x, &y| reference[x].total_cmp(&reference[y]).then(ck(y).cmp(ck(x)))).unwrap_or(0);
            let block = |c: usize| -> Vec<f64> { outcomes(all[c], 2 * compare::MAX..3 * compare::MAX).iter().map(utility).collect() };
            let (p, q) = (block(first), block(best));
            let d: Vec<f64> = q.iter().zip(&p).map(|(x, y)| x - y).collect();
            let k = d.len() as f64;
            let m = d.iter().sum::<f64>() / k;
            let se = (d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (k - 1.0).max(1.0) / k).sqrt();
            let scale = q.iter().sum::<f64>() / k;
            (m / scale.max(1e-9), se / scale.max(1e-9))
        });
        let label = |o: &PlayOption| format!("{} {} [{}]", o.action, o.cards.join(" "), o.first_steps());
        // (one never raced: named as it would be shown)
        let label_dropped = |c: usize| {
            let (m, b, st, _, use_first, sale) = &all[c];
            let order = order_of(use_first.as_deref(), sale.map_or(&start, |s| &sales[s].start));
            let mut o = to_opt(m, st, b, &order, (0.0, 0.0, 0.0, 0.0, 0.0, 0.0), use_first.clone());
            o.sell_first = sale.map(|s| sales[s].name.clone());
            label(&o)
        };
        // the yardstick for a pick a change moved (`Options::judge`): each named move against
        // the pick on rounds the race and the reference didn't use, paired, with the oracle on
        // in each worker (thread-local): it makes the policy's decisions that aren't a win on
        // the table; the finish, consumables and valuation stay the code's own. With
        // `Options::judge_chain`, a won round is valued without its goals' shift in the blinds
        // still ahead from the jokers (`Grown::ahead`), the board it ends on played through them
        // instead (`value::Ahead::through`, on chained runs from a seed of the round's own, so
        // both moves of a pair meet the same draws there); its long-run value by Ante 8 and the
        // shifts its money and planets give the blinds ahead stay the round goals' (the played
        // runs carry neither into the shops before them)
        let chain = ctx.opts.judge_chain;
        // the yardstick: the first move named (through the ante, or asked), else the pick
        let first_named = chain > 0 || ctx.opts.judge_first;
        let rounds_ahead = ahead.filter(|_| chain > 0 && ctx.opts.judge_rounds > 0).map(|a| a.through_rounds());
        let through = |o: &sim::Outcome, end: Option<&Board>, i: usize| -> f64 {
            let Some(end) = end else { return 0.0 };
            let rest = goals.value(&sim::Outcome { grown: sim::Grown { ahead: 0.0, ..o.grown }, ..*o });
            let s = seed ^ (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x7468_726f;
            rest * rounds_ahead.as_ref().map_or(1.0, |r| value::Ahead::through(end, r, chain, s))
        };
        // each round's value and, through the ante, the cards a won round's board has marked
        // played this ante (sorted: which The Pillar debuffs ahead)
        type Block = (Vec<f64>, Vec<Option<Vec<String>>>);
        let oracle_block = |m: &sim::Move, b: &Board, st: &RoundStart, u: &[sim::Use]| -> Block {
            let from = 3 * compare::MAX;
            let n = ctx.opts.judge_rounds;
            let chunks: Vec<usize> = (0..n.div_ceil(8)).collect();
            let parts = par_map(&chunks, |&k| {
                let range = from + 8 * k..from + (8 * k + 8).min(n);
                let oracle_guard = sim::with_oracle_guard(JUDGE_ROLLOUTS);
                if chain == 0 {
                    sim::outcomes_after(b, st, m, range, seed, u).iter().map(|o| (utility(o), None)).collect::<Vec<_>>()
                } else {
                    let played = sim::outcomes_and_boards_after(b, st, m, range.clone(), seed, u);
                    // the blinds ahead by the simulated player, as `value::Ahead` plays them
                    drop(oracle_guard);
                    let marks = |e: &Board| {
                        let mut v: Vec<String> = e.played_ante.iter().map(|c| format!("{c:?}")).collect();
                        v.sort();
                        v
                    };
                    played.iter().zip(range).map(|((o, end), i)| (through(o, end.as_ref(), i), end.as_ref().map(marks))).collect()
                }
            });
            parts.into_iter().flatten().unzip()
        };
        // a judged move by your hand's positions (`NamedMove`): a consumable used first on the
        // cards it names, built on them (`judged_use`), whatever cards this analysis chose for it;
        // else one of the moves considered (with a joker sold or a consumable used first, by its
        // name: what it changes or adds is today's choice), else, when it takes no first step and
        // is a move the game allows, played as it is (the moves tried may have changed)
        type Judged = (sim::Move, Board, RoundStart, Vec<sim::Use>);
        let judge_move = |j: &str| -> Option<Judged> {
            let named = NamedMove::read(j)?;
            let NamedMove { action, pos, first, .. } = &named;
            if let (Some(name), Some((places, added))) = (named.used, &named.on) {
                // (the joker sold first, among all that can be: the screen above may have dropped it)
                let sold = leaf_sales(&bb, &start, data, row);
                let (bb, start) = match named.sold {
                    Some(n) => match sold.iter().filter(|x| x.name == n).collect::<Vec<_>>()[..] {
                        [x] => (&x.board, &x.start),
                        _ => return None,
                    },
                    None => (&bb, &start),
                };
                let u = judged_use(ctx, lr, tarots, name, places)?;
                let on = ordered(places);
                let (b2, s2) = used_first(&u, bb, start, &on)?;
                // (the others held: this one's own use, on the cards this analysis chose, goes)
                let at = uses.iter().position(|x| x.name == name);
                let rest: Vec<sim::Use> = uses.iter().enumerate().filter(|(k, _)| Some(*k) != at).map(|(_, x)| x.clone()).collect();
                // your cards by their places in the hand it leaves, then the cards it added, at its end
                let gone = u.removed_from(&start.hand, &on);
                let left = start.hand.len() - gone.len();
                let in_left = |p: &usize| -> Option<usize> {
                    let i = hand_order.iter().position(|h| h == p)?;
                    (!gone.contains(&i)).then(|| i - gone.iter().filter(|&&g| g < i).count())
                };
                let mut idx: Vec<usize> = pos.iter().map(in_left).collect::<Option<_>>()?;
                idx.sort();
                idx.extend(left..left + added);
                let holds = move_hand(&s2, &b2).len();
                // (the cards the boss keeps selected: among those it goes on, and in the move after)
                let with_forced = forced.iter().all(|f| places.contains(f)) && forced_after(&forced, places, data, &u.key).iter().all(|f| in_left(f).is_none_or(|i| idx.contains(&i)));
                let allowed = with_forced && (1..=5).contains(&idx.len()) && idx.windows(2).all(|w| w[0] != w[1]) && left + added <= holds && (action == &"play" || action == &"discard" && s2.discards > 0);
                let m = if action == &"play" { sim::Move::Play(idx) } else { sim::Move::Discard(idx) };
                return allowed.then_some((m, b2, s2, rest));
            }
            let same = |c: usize| {
                let mut ix = opts[c].indices.clone();
                ix.sort();
                opts[c].action == *action && ix == *pos && opts[c].first_steps() == *first
            };
            let found: Vec<usize> = (0..cands.len()).filter(|&c| same(c)).collect();
            let allowed = matches!(*action, "play" | "discard") && (1..=5).contains(&pos.len()) && pos.windows(2).all(|w| w[0] != w[1]) && (*action == "play" || start.discards > 0) && forced.iter().all(|f| pos.contains(f));
            match (found.as_slice(), first.is_empty() && allowed) {
                ([c], _) => Some((cands[*c].0.clone(), cands[*c].1.clone(), cands[*c].2.clone(), cands[*c].3.clone())),
                ([], true) => {
                    let idx: Vec<usize> = pos.iter().map(|p| hand_order.iter().position(|h| h == p)).collect::<Option<_>>()?;
                    let m = if *action == "play" { sim::Move::Play(idx) } else { sim::Move::Discard(idx) };
                    Some((m, bb.clone(), start.clone(), uses.clone()))
                }
                _ => None,
            }
        };
        let to_judge: Vec<(String, Option<Judged>)> = ctx.opts.judge.iter().map(|j| (j.clone(), judge_move(j))).collect();
        let (pick_block, pick_marks) = if ctx.opts.judge_rounds == 0 || to_judge.iter().all(|t| t.1.is_none()) {
            (vec![], vec![])
        } else if first_named {
            to_judge[0].1.as_ref().map_or((vec![], vec![]), |(m, b, st, u)| oracle_block(m, b, st, u))
        } else {
            let (m, b, st, u, ..) = &cands[first];
            oracle_block(m, b, st, u)
        };
        // through the ante, of the paired rounds both won, the share whose boards marked
        // different cards for The Pillar: where none, the verdict can't speak to their cost
        let apart = |marks: &[Option<Vec<String>>]| -> Option<f64> {
            let both: Vec<bool> = marks.iter().zip(&pick_marks).filter_map(|(a, b)| Some(a.as_ref()? != b.as_ref()?)).collect();
            (chain > 0 && !both.is_empty()).then(|| both.iter().filter(|&&x| x).count() as f64 / both.len() as f64)
        };
        let judged: Vec<JudgedMove> = to_judge
            .into_iter()
            .enumerate()
            .map(|(n, (j, mv))| {
                if first_named && n == 0 {
                    let r = mv.filter(|_| !pick_block.is_empty()).map(|_| (0.0, 0.0));
                    return (j, r, r.and(apart(&pick_marks)));
                }
                let mut marks_apart = None;
                let r = mv.filter(|_| !pick_block.is_empty()).map(|(m, b, st, u)| {
                    let (q, marks) = oracle_block(&m, &b, &st, &u);
                    marks_apart = apart(&marks);
                    let d: Vec<f64> = q.iter().zip(&pick_block).map(|(x, y)| x - y).collect();
                    let k = d.len() as f64;
                    let mean = d.iter().sum::<f64>() / k;
                    let se = (d.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / (k - 1.0).max(1.0) / k).sqrt();
                    let scale = pick_block.iter().sum::<f64>() / k;
                    (mean / scale.max(1e-9), se / scale.max(1e-9))
                });
                (j, r, marks_apart)
            })
            .collect();
        // exact ties by the cards themselves (`ck`, as the race), not by the labels, which say a
        // face-down card's place
        let mut by_value: Vec<usize> = (0..reference.len()).collect();
        by_value.sort_by(|&x, &y| reference[y].total_cmp(&reference[x]).then_with(|| ck(x).cmp(ck(y))));
        let fate = |c: usize| format!("{}{}", fate[c], if stopped[c] { "; can't be the best, by its first rounds here" } else { "" });
        let reference: Vec<(String, f64, String)> = by_value.into_iter().map(|c| (opts.get(c).map_or_else(|| label_dropped(c), &label), reference[c], fate(c))).collect();
        let mut sorted: Vec<PlayOption> = order.into_iter().map(|c| opts[c].clone()).collect();
        sorted.dedup_by(|a, b| a.action == b.action && a.cards == b.cards && a.use_first == b.use_first && a.sell_index == b.sell_index);
        (sorted, reference, gap, judged, time_limit, even)
    });
    let reference = look.as_ref().map_or(vec![], |l| l.1.clone());
    let reference_gap = look.as_ref().and_then(|l| l.2);
    let judged = look.as_ref().map_or(vec![], |l| l.3.clone());
    let time_limit = look.as_ref().and_then(|l| l.4.clone());
    let even = look.as_ref().map_or(vec![], |l| l.5.clone());
    match look.map(|l| l.0).filter(|o| !o.is_empty()) {
        Some(mut opts) => {
            let best = opts.remove(0);
            opts.truncate(4);
            // the one used first is gone, and what a card drawn for it is worth with it
            // (`sim::Use::apply`)
            let worth_drawing: Vec<_> = worth_drawing.iter().filter(|(_, n, _)| best.use_first.as_ref() != Some(n)).cloned().collect();
            // Held consumables the look-ahead can't use: say so; those to keep: one whose effect it
            // plays that Best play doesn't use first, where a later hand's cards would add more than
            // `EQUAL`; and one with no target worth it in this hand, whose worth in a later hand is
            // small or wasn't worked out (one that goes on two or more cards: it costs up to twice
            // the hand's quick pass, for this tip alone). Neither where the run ends with this blind
            let modelled = |key: &str| {
                let usable = |e| ctx.specs.iter().find(|x| x.in_progress()).is_none_or(|s| super::usable_in(e, &s.start));
                data.center(key).and_then(|x| crate::engine::consumable::card_effect(key, &x.config)).is_some_and(|(e, ..)| usable(e)) && tarots.iter().any(|t| t.key == key && t.simulated)
            };
            let keep = |key: &str| tarots.iter().any(|t| t.key == key && best.use_first.as_ref() != Some(&t.name)) && keeping_of(key).is_some_and(|k| k.kept - 1.0 > compare::EQUAL);
            let mut keeps: Vec<String> = vec![];
            let mut missing: Vec<&str> = vec![];
            let mut no_cards: Vec<&str> = vec![];
            for c in run.consumables.iter().filter(|c| data.center(&c.key).is_none_or(|x| x.set != "Planet")) {
                if keep(&c.key) {
                    keeps.push(kept_as(&c.name, &even, best.use_first.is_some(), &worth_drawing));
                } else if !tarots.iter().any(|t| t.key == c.key && (t.use_effect.is_some() || t.targets.is_none() && modelled(&c.key))) {
                    missing.push(&c.name);
                } else if !super::run_ends_here(run) && tarots.iter().any(|t| t.key == c.key && t.targets.is_none() && modelled(&c.key)) {
                    no_cards.push(&c.name);
                }
            }
            let mut tips: Vec<String> = vec![];
            if !missing.is_empty() {
                tips.push(format!("Not modelled on this hand: {}", missing.join(", ")));
            }
            if let Some(u) = best.use_first.as_ref().filter(|u| even.contains(u) && best.sell_first.is_none()) {
                tips.push(format!("{u} now or later: close call"));
            }
            if !keeps.is_empty() {
                tips.push(format!("Keep for later: {}", keeps.join(", ")));
            }
            if !no_cards.is_empty() {
                tips.push(format!("No good cards now for {}", no_cards.join(", ")));
            }
            // a joker whose sale does something in the round (a charged Invisible Joker's copy,
            // `Board::sale_copies`), sold first by a move shown: not in its value (Diet Cola's
            // Double Tag comes after the run's last round: the Leaf is a win ante's boss)
            let acting: Vec<String> = std::iter::once(&best.sell_index)
                .chain(opts.iter().map(|o| &o.sell_index))
                .filter_map(|i| *i)
                .filter_map(|i| b.jokers.iter().position(|j| j.id as usize == i + 1).filter(|&j| b.sale_copies(j)).map(|j| data.name(&b.jokers[j].key).to_string()))
                .fold(vec![], |mut v, n| {
                    if !v.contains(&n) {
                        v.push(n);
                    }
                    v
                });
            if !acting.is_empty() {
                tips.push(format!("Not modelled: the joker {} copies as it's sold", acting.join(", ")));
            }
            if run.hand.iter().any(|c| c.face_down) {
                tips.push(FACE_DOWN_TIP.into());
                // what the draws had to drop, if anything
                tips.extend(ctx.specs.iter().find(|x| x.in_progress()).and_then(|s| s.start.hidden.as_deref()).and_then(sim::Hidden::fell_back_note));
            }
            let tip = (!tips.is_empty()).then(|| tips.join(". "));
            Some(PlayAdvice { reference, reference_gap, judged, worth_drawing, grows: grows.clone(), counts_ahead, grown: best.grown, deck_left: best.deck_left, then: best.then.clone(), ties: opts.iter().filter(|o| o.tie).count(), planets: Some(best.planets), sell_first: best.sell_first, sell_index: best.sell_index, sell_key: best.sell_key, use_first: best.use_first, use_targets: best.use_targets, spare_hands: Some(best.spare_hands), round_money: Some(best.round_money), action: best.action, cards: best.cards, arrange: best.arrange, arrange_indices: best.arrange_indices, jokers: best.jokers, joker_indices: best.joker_indices, dig: best.dig, indices: best.indices, hand: best.hand, score: best.score, score_range: best.score_range, blind: best.blind, p_win: Some(best.p_win), alternatives: opts, tip, time_limit })
        }
        None => {
            // your hand as the round has it (a face-down card its stand-in), and what's known of
            // its face-down cards
            let start: RoundStart = match ctx.specs.iter().find(|x| x.in_progress()) {
                Some(s) => s.start.clone(),
                None => {
                    let (hand, deck, hidden) = face_down_drawn(run, &ctx.base, &run.hand, hand_order, &run.draw_pile, ctx.opts.seed);
                    RoundStart { hand, deck, hidden, ..Default::default() }
                }
            };
            let hand = &start.hand;
            let blind_hand = hand.iter().any(|c| c.face_down);
            // with a face-down card in hand, the play is picked over what they could be (the draws
            // the first simulated rounds meet, `sim::hidden_hands`), never on one draw: of every
            // play (Best play's moves, `moves_of`, and so where the boss keeps a card selected,
            // face down or not), the
            // one that scores the most on average over them; an exact tie goes to the fewest
            // cards played, then the cards as you see them, as the look-ahead's `canon` breaks it
            // (`tie_key`)
            let mut plain: Option<String> = None;
            let forced: Vec<usize> = forced.iter().filter_map(|i| hand_order.iter().position(|p| p == i)).collect();
            let pick: Option<(Vec<usize>, Option<OverDraws>)> = if blind_hand || !forced.is_empty() {
                let hands = if blind_hand { sim::hidden_hands(&b, &start, ctx.opts.seed, SHOWN_DRAWS) } else { vec![hand.clone()] };
                moves_of(&start, &b, ctx.opts.seed, &forced)
                    .into_iter()
                    .filter_map(|m| match m {
                        sim::Move::Play(c) => Some(c),
                        sim::Move::Discard(_) => None,
                    })
                    .map(|c| {
                        let d = OverDraws::of(&b, &hands, &c);
                        (c, d)
                    })
                    .fold(None, |best: Option<(Vec<usize>, OverDraws)>, x| {
                        // fewer cards first (a card that doesn't score isn't thrown with it),
                        // then the cards themselves
                        let key = |c: &[usize]| (c.len(), tie_key(&start, hand, c));
                        match best {
                            Some(y) if y.1.mean > x.1.mean || (y.1.mean == x.1.mean && key(&y.0) <= key(&x.0)) => Some(y),
                            _ => Some(x),
                        }
                    })
                    .map(|(c, d)| (c, Some(d)))
            } else {
                // with none face down, the play's hand as `sim::best_play` gives it
                sim::best_play(&b, hand).map(|p| {
                    plain = Some(p.hand.name().to_string());
                    (p.cards, None)
                })
            };
            pick.map(|(cards, over)| {
            // a play holding a face-down card: in the order its draws hold it, its hands and
            // score over them; else arranged as it's best played, its score over the draws all
            // the same where one is held (Raised Fist, Baron, Steel cards: a range when it moves)
            let blind = cards.iter().any(|&i| hand[i].face_down);
            let (order, (arrange, arrange_indices), (jokers, joker_indices), o) = arranged(&b, hand, &cards, hand_order, &|i| shown(hand, i, hand_order, names), row);
            let (order, arrange, arrange_indices, jokers, joker_indices) = if blind { (cards.clone(), vec![], vec![], vec![], vec![]) } else { (order, arrange, arrange_indices, jokers, joker_indices) };
            PlayAdvice {
            time_limit: None,
            sell_first: None,
            sell_index: None,
            sell_key: None,
            use_first: None,
            use_targets: None,
            reference: vec![],
            reference_gap: None,
            judged: vec![],
            worth_drawing: worth_drawing.clone(),
            grows: grows.clone(),
            counts_ahead,
            grown: 0.0,
            deck_left: 0.0,
            planets: None,
            then: None,
            ties: 0,
            spare_hands: None,
            round_money: None,
            action: "play".into(),
            cards: order.iter().map(|&i| shown(hand, i, hand_order, names)).collect(),
            arrange,
            arrange_indices,
            jokers,
            joker_indices,
            dig: match (&over, &plain) {
                (Some(d), _) if blind => d.dig,
                (Some(_), _) => cards.len().saturating_sub(o.scoring.len()),
                _ => 0,
            },
            indices: order.iter().map(|&i| hand_order[i]).collect(),
            hand: match (&over, &plain) {
                (Some(d), _) if blind => d.name.clone(),
                (_, Some(h)) => h.clone(),
                _ => o.hand.name().to_string(),
            },
            score: match (&over, &plain) {
                (Some(d), _) => d.lo,
                _ => o.score,
            },
            score_range: over.as_ref().filter(|d| blind || d.lo < d.hi).map(|d| (d.lo, d.hi)),
            blind,
            p_win: None,
            alternatives: vec![],
            // with what the draws had to drop, if anything
            tip: blind_hand.then(|| std::iter::once(FACE_DOWN_FALLBACK_TIP.to_string()).chain(start.hidden.as_deref().and_then(sim::Hidden::fell_back_note)).collect::<Vec<_>>().join(". ")),
            }
            })
        }
    }
}

/// A move the judge is given (`Options::judge`): "action p,q,r [first steps]", by your hand's
/// positions, and after it, for a consumable used first that goes on cards you pick, " on 1,4":
/// the places in your hand it goes on (`Targets::places`), "4>1" where their order matters (Death:
/// the first becomes a copy of the second), and "+n" where n of the cards the move plays or
/// discards are ones it added (Cryptid's copies, which have no place in your hand yet)
pub(super) struct NamedMove<'a> {
    pub action: &'a str,
    /// Sorted
    pub pos: Vec<usize>,
    /// As `first_steps` names them
    pub first: &'a str,
    pub sold: Option<&'a str>,
    pub used: Option<&'a str>,
    pub on: Option<(Vec<usize>, usize)>,
}

impl<'a> NamedMove<'a> {
    pub fn read(j: &'a str) -> Option<NamedMove<'a>> {
        let (action, rest) = j.split_once(' ')?;
        let (pos, rest) = rest.split_once(" [")?;
        let (first, on) = rest.rsplit_once(']')?;
        let places = |s: &str, by: &[char]| -> Option<Vec<usize>> { s.split(by).filter(|x| !x.is_empty()).map(|x| x.parse().ok()).collect() };
        let mut pos = places(pos, &[','])?;
        pos.sort();
        let on = match on.strip_prefix(" on ") {
            None if on.is_empty() => None,
            None => return None,
            Some(on) => {
                let (at, added) = on.split_once(" +").map_or((on, Some(0)), |(at, n)| (at, n.parse().ok()));
                Some((places(at, &[',', '>'])?, added?))
            }
        };
        let (sold, used) = match first.strip_prefix("sell ") {
            Some(s) => s.split_once(", ").map_or((Some(s), None), |(s, u)| (Some(s), Some(u))),
            None => (None, Some(first).filter(|f| !f.is_empty())),
        };
        Some(NamedMove { action, pos, first, sold, used, on })
    }
}

/// The board and round a consumable used first leaves, on the cards at `on` in the round's hand
fn used_first(u: &sim::Use, b: &Board, start: &RoundStart, on: &[usize]) -> Option<(Board, RoundStart)> {
    let (b2, mut h2) = u.apply_on(b, &start.hand, on)?;
    // one that goes on a face-down card: done in each round, on what that round deals there
    // (`RoundStart::changes`), so the move is valued over what the card could be; its
    // moves are those of the hand it leaves (Cryptid's copies at its end), as they're named
    // (`move_hand`)
    let mut changes = vec![];
    if start.hidden.is_some() && !u.at.is_empty() && u.swap.is_empty() && u.add.is_empty() {
        h2 = start.hand.clone();
        changes = u.at.clone();
    }
    let mut s2 = RoundStart { hand: h2, changes, ..start.clone() };
    if !u.remove.is_empty() {
        // short of the cards destroyed until the draw after the move
        s2 = s2.dealt();
    }
    Some((b2, s2))
}

/// A held consumable used on the cards the judge names (`NamedMove::on`), its deck worth by
/// Ante 8 beside keeping it (`sim::Use::long`) worked out on them as the analysis works out its
/// own target's: on this analysis' rounds, which didn't choose those cards
fn judged_use(ctx: &Ctx, lr: &LongRun, tarots: &[TarotValue], name: &str, places: &[usize]) -> Option<sim::Use> {
    let live = ctx.specs.iter().find(|x| x.in_progress())?;
    let t = tarots.iter().find(|t| t.name == name)?;
    let held = ctx.run.consumables.iter().find(|c| c.key == t.key)?;
    let (u, decks) = super::use_on(ctx, live, held, places)?;
    let long = if t.kept.is_empty() { 0.0 } else { lr.use_or_keep(&decks, &t.kept).shown };
    Some(sim::Use { long, ..u })
}

/// A play of a hand holding face-down cards, over draws of what they could be (one hand per
/// draw, the play `idx` in each): the hands it makes, its score's range and what it surely
/// scores, as Best play shows it
struct OverDraws {
    /// The hands it makes, likeliest first (up to 3), "Flush or Pair"
    name: String,
    /// Its lowest and highest score (each with nothing random rolling its way, `engine::Unlucky`)
    lo: f64,
    hi: f64,
    /// Its mean score
    mean: f64,
    /// What it surely scores: the lowest of each draw's
    sure: f64,
    /// The cards played that don't score, when every draw agrees (else 0)
    dig: usize,
}

impl OverDraws {
    fn of(board: &Board, hands: &[Vec<Card>], idx: &[usize]) -> OverDraws {
        let outs: Vec<crate::engine::Outcome> = hands
            .iter()
            .map(|h| {
                let rest: Vec<Card> = (0..h.len()).filter(|i| !idx.contains(i)).map(|i| h[i]).collect();
                crate::engine::score(board, &idx.iter().map(|&i| h[i]).collect::<Vec<_>>(), &rest, &mut crate::engine::Unlucky, false)
            })
            .collect();
        let lo = outs.iter().map(|o| o.score).fold(f64::INFINITY, f64::min);
        let hi = outs.iter().map(|o| o.score).fold(f64::NEG_INFINITY, f64::max);
        let mean = outs.iter().map(|o| o.score).sum::<f64>() / outs.len().max(1) as f64;
        let sure = outs.iter().map(|o| o.sure).fold(f64::INFINITY, f64::min);
        let mut kinds: Vec<(crate::engine::HandType, usize)> = vec![];
        for o in &outs {
            match kinds.iter_mut().find(|k| k.0 == o.hand) {
                Some(k) => k.1 += 1,
                None => kinds.push((o.hand, 1)),
            }
        }
        kinds.sort_by(|a, b| b.1.cmp(&a.1).then((b.0 as u8).cmp(&(a.0 as u8))));
        let name = kinds.iter().take(3).map(|k| k.0.name()).collect::<Vec<_>>().join(" or ");
        let digs: Vec<usize> = outs.iter().map(|o| idx.len().saturating_sub(o.scoring.len())).collect();
        let dig = if digs.windows(2).all(|w| w[0] == w[1]) { digs.first().copied().unwrap_or(0) } else { 0 };
        OverDraws { name, lo, hi, mean, sure, dig }
    }
}

/// The most rounds Best play's screen of the consumables it could use first gives each (a
/// budget): enough to show two as good (about 300, `compare::paired`), so one of them is kept
const USE_SCREEN_MAX: usize = 512;

/// The rounds every move gets in the reference before those that can't be the best stop there
/// (`Options::reference`, a budget: `compare::means_stopping`)
const REFERENCE_FIRST: usize = 200;

/// The most rounds Best play's screen of its first steps gives each (a budget: a step still in
/// then gets every move, `best_play`)
const STEP_SCREEN_MAX: usize = 256;

/// A joker sold under Verdant Leaf before Best play's move (`leaf_sales`)
struct LeafSale {
    /// By name (with its place, 1 = leftmost, when another of yours has the same name), its
    /// place in your joker row (the save's order) and its key
    name: String,
    index: usize,
    key: String,
    /// The board and the round's start it leaves
    board: Board,
    start: RoundStart,
}

/// Each joker you can sell (not an eternal one) while a sale lifts the blind (Verdant Leaf:
/// `Board::sale_lifts_blind`), sold: the board and the round it leaves (the blind lifted, every
/// card's debuff set again). A sale is worth only what it does to the round, as the simulated
/// player's own sale (`sim` `leaf_sale`): the Leaf comes only at the win ante's showdown or past
/// it, where winning the round wins the run, so its money and what the joker would leave the run
/// after the round lie past the run's end (gap 15, gap 13)
fn leaf_sales(bb: &Board, start: &RoundStart, data: &crate::data::GameData, row: &JokerRow) -> Vec<LeafSale> {
    if !bb.sale_lifts_blind() {
        return vec![];
    }
    // (`Joker::id`: its place on your board, 1 = leftmost)
    let place = |j: usize| (bb.jokers[j].id as usize).checked_sub(1).unwrap_or(j);
    (0..bb.jokers.len())
        .filter(|&j| !bb.jokers[j].eternal)
        .map(|j| {
            let mut board = bb.clone();
            board.sell_joker(j, None);
            let mut start = start.clone();
            board.debuff_cards(&mut start.hand, &mut start.deck);
            let key = bb.jokers[j].key.clone();
            let mut name = data.name(&key).to_string();
            // two alike told apart by the place in your row (the analysis's is the arranged one:
            // `index`, which `in_your_row` maps)
            if bb.jokers.iter().filter(|x| data.name(&x.key) == name).count() > 1 {
                name = format!("{name} #{}", row.places.get(place(j)).copied().unwrap_or(place(j)) + 1);
            }
            LeafSale { name, index: place(j), key, board, start }
        })
        .collect()
}

/// Your jokers as the analysis holds them: each one's name, and its place in your row (the
/// analysis runs on them as you'd arrange them: `analyze`)
pub(super) struct JokerRow<'a> {
    /// (a joker's name, for one a consumable made)
    data: &'a crate::data::GameData,
    names: Vec<String>,
    places: Vec<usize>,
    /// The order advice's order (places in your row), where it moves them
    advised: Option<Vec<usize>>,
    /// The blind's chips still needed
    need: Option<f64>,
}

/// The play `idx` from `hand` (in the analysis' order, `model::fixed_order`; `hand_order`: each card's place in
/// your hand, cards a consumable added have none) in the order to play it; your hand left to
/// right as it should sit (the cards played in that order, then the cards kept), as labels
/// (`label`: each card as the move's listing names it) and
/// as the places they're in now, when the hand as it sits scores less (the game plays the
/// selected cards in the order they sit: state_events.lua `G.FUNCS.play_cards_from_highlighted`),
/// else none; your jokers left to right as they should sit for it, as names and as their places
/// in your row (`row`), when your row as it sits scores it less by over `ORDER_GAIN`, or only the order reaches the chips still needed, or your row as it sits doesn't surely reach chips still needed that it surely reaches with its copy moves, but never one that doesn't surely reach chips still needed your row surely reaches, as it sits or with its copy moves (the game scores the jokers in
/// the order they sit, state_events.lua `G.FUNCS.evaluate_play`, and you can move them for free
/// before playing: `engine::score`'s order for the hand, gap 37), else none (on a board whose
/// jokers aren't your row's, a sale or a consumable before the move, by your row as it then
/// sits: each joker by which it is, `Joker::id`); and the play's outcome. The
/// engine arranges the cards (`engine::score`), from the cards in a fixed order, so how your
/// hand is sorted never changes the score. Under The Hook the cards kept get one order for
/// whichever of them it takes, and the outcome's score and sure score are that order's
/// (`engine::held_for_every_set`, gap 15).
#[allow(clippy::type_complexity)]
fn arranged(board: &Board, hand: &[Card], idx: &[usize], hand_order: &[usize], label: &dyn Fn(usize) -> String, row: &JokerRow) -> (Vec<usize>, (Vec<String>, Vec<usize>), (Vec<String>, Vec<usize>), crate::engine::Outcome) {
    use crate::engine::{held_for_every_set, score, score_as_played, score_seen_as_they_sit, Lucky, Unlucky};
    let rest: Vec<usize> = (0..hand.len()).filter(|i| !idx.contains(i)).collect();
    let cards = |v: &[usize]| v.iter().map(|&i| hand[i]).collect::<Vec<Card>>();
    // (under The Hook, one order for whichever cards it takes, and what the play scores in it)
    let o = held_for_every_set(board, &cards(idx), &cards(&rest), score(board, &cards(idx), &cards(&rest), &mut Unlucky, false));
    let pick = |v: &[usize], order: &Option<Vec<usize>>| order.as_ref().map_or(v.to_vec(), |o| o.iter().map(|&k| v[k]).collect());
    let (play, keep) = (pick(idx, &o.played_order), pick(&rest, &o.held_order));
    let on_screen = |v: &[usize]| {
        let mut v = v.to_vec();
        v.sort_by_key(|&i| hand_order.get(i).copied().unwrap_or(usize::MAX));
        v
    };
    // the jokers in the order chosen for the hand (as the board holds them with none)
    let n = board.jokers.len();
    let jokers_now: Vec<usize> = o.joker_order.clone().unwrap_or_else(|| (0..n).collect());
    let in_hand_order = Board { jokers: jokers_now.iter().map(|&k| board.jokers[k].clone()).collect(), ..board.clone() };
    // the cards as they sit, on the same measure and the same jokers (The Hook's pick averaged
    // over every set: gap 15)
    let as_they_sit = score_as_played(&in_hand_order, &cards(&on_screen(idx)), &cards(&on_screen(&rest)), &mut Unlucky, false).score;
    let arrange = if as_they_sit < o.score {
        let all: Vec<usize> = play.iter().chain(&keep).copied().collect();
        (all.iter().map(|&i| label(i)).collect(), all.iter().filter_map(|&i| hand_order.get(i).copied()).collect())
    } else {
        (vec![], vec![])
    };
    // your row as it sits, the cards arranged: shown only where it scores the play less by more
    // than the order advice's bar (`ORDER_GAIN`, so the two never disagree on a hair), on the
    // measure the engine chooses the jokers' order on (the floor and the ceiling averaged:
    // `engine::score`'s `jokers_arranged`), or where your row's floor falls short of the chips
    // still needed and the order's reaches them (the play wins on that order alone); each on
    // what you see before playing (`score_seen_as_they_sit`: a face-down card held doing
    // nothing, as the order is chosen, `engine::score`'s `copy_order`), so whether an order is
    // named reads no card you can't see either
    let (pl, kp) = (cards(&play), cards(&keep));
    // (under The Hook, the cards in the one order they're held in, as played)
    let one_order = crate::engine::hook_takes(board, kp.len()) > 0 && !hand.iter().any(|c| c.face_down);
    let seen = |b: &Board, rolls: &mut dyn crate::engine::Rolls| if one_order { score_as_played(b, &pl, &kp, rolls, false) } else { score_seen_as_they_sit(b, &pl, &kp, rolls) };
    let sit = |b: &Board, rolls: &mut dyn crate::engine::Rolls| seen(b, rolls).score;
    // `b` in the order the engine sets for the play (as it sits with none)
    let set = |b: &Board| -> Board {
        match score(b, &pl, &kp, &mut Unlucky, false).joker_order {
            Some(o) => Board { jokers: o.iter().map(|&k| b.jokers[k].clone()).collect(), ..b.clone() },
            None => b.clone(),
        }
    };
    let measure = |b: &Board, moved: bool| -> f64 {
        let b = if moved { set(b) } else { b.clone() };
        (sit(&b, &mut Unlucky) + sit(&b, &mut Lucky)) / 2.0
    };
    // each of the board's jokers by its place in your row as it sits for the play (`after`): the
    // analysis's jokers by which each is (`Joker::id`, its place in the analysis's row, 1 =
    // leftmost; `JokerRow::places` maps it to yours), so after a sale your row without the joker
    // sold, and a joker the analysis's row doesn't hold (no place yet, or a copy of one already
    // placed) at its right end, as the game adds one (`CardArea:emplace`; no consumable used
    // first in a blind adds one today, `sim::Use`)
    let from: Vec<Option<usize>> = {
        let mut taken = vec![];
        board
            .jokers
            .iter()
            .map(|j| {
                let a = (j.id as usize).checked_sub(1).filter(|a| *a < row.places.len() && !taken.contains(a))?;
                taken.push(a);
                Some(a)
            })
            .collect()
    };
    let after: Vec<usize> = {
        let mut by: Vec<usize> = (0..n).collect();
        by.sort_by_key(|&k| (from[k].is_none(), from[k].map_or(k, |a| row.places[a])));
        let mut at = vec![0; n];
        for (p, &k) in by.iter().enumerate() {
            at[k] = p;
        }
        at
    };
    // a board of your jokers in `order` (places in your row as it sits for the play)
    let in_row = |order: &[usize]| -> Board {
        let mut at: Vec<Option<&crate::engine::Joker>> = vec![None; n];
        for (k, jk) in board.jokers.iter().enumerate() {
            at[after[k]] = Some(jk);
        }
        Board { jokers: order.iter().filter_map(|&p| at[p].cloned()).collect(), ..board.clone() }
    };
    // (one joker or none: no order to name, none of what follows scored)
    if n < 2 {
        return (play, arrange, (vec![], vec![]), o);
    }
    let mine = in_row(&(0..n).collect::<Vec<_>>());
    let target = measure(board, true);
    // the floors of your row as it sits, of your row with its copy moves and of the analysis's
    // row with its own: each its score with every roll failing (under The Hook averaged over the
    // cards it could take) and what it surely scores (`Outcome::sure`: under The Hook the cards
    // that cost most)
    let (floor, moved_floor, valued_floor) = (seen(&mine, &mut Unlucky), seen(&set(&mine), &mut Unlucky), seen(&set(board), &mut Unlucky));
    // the chips still needed, where only the order's floor reaches them: the order named must
    // reach them on its floor too
    let need = row.need.filter(|&need| valued_floor.score >= need && floor.score < need);
    // the chips still needed, where your row surely reaches them, as it sits or with its copy
    // moves: the order named must surely reach them too, so a sure win isn't traded for a
    // likelier score (Misprint's ceiling: `copy_order`'s floor rule guards the analysis's row,
    // which is the order the advice values over the run, not yours), and an order is named
    // where your row as it sits doesn't
    let sure = row.need.filter(|&need| floor.sure.max(moved_floor.sure) >= need);
    let short = need.is_some() || sure.is_some_and(|need| floor.sure < need);
    let jokers = if short || target > measure(&mine, false) * (1.0 + ORDER_GAIN) {
        let mut name_at = vec![String::new(); n];
        for (k, jk) in board.jokers.iter().enumerate() {
            name_at[after[k]] = from[k].and_then(|a| row.names.get(a).cloned()).unwrap_or_else(|| row.data.name(&jk.key).to_string());
        }
        // the order advice's (places in your row now) in your row as it sits for the play, where
        // it names every joker there
        let advised: Option<Vec<usize>> = row.advised.as_ref().and_then(|a| {
            let v: Vec<usize> = a.iter().filter_map(|&p| (0..n).find(|&k| from[k].is_some_and(|f| row.places[f] == p)).map(|k| after[k])).collect();
            (v.len() == n).then_some(v)
        });
        // `from` with the moves the engine sets for the play
        let moved = |from: &[usize]| -> Vec<usize> { score(&in_row(from), &pl, &kp, &mut Unlucky, false).joker_order.map_or(from.to_vec(), |m| m.iter().map(|&k| from[k]).collect()) };
        // the fewest moves from your row that score the play as much (and reach the chips still
        // needed where they decide it, on the floor or surely): your row with its copy moves,
        // then the order advice's (`JokerRow::advised`) with them, else the analysis's, but
        // where that doesn't surely reach chips your row surely reaches, your row as it sits
        // where it does (no move), else your row with its copy moves
        let tried = |from: Vec<usize>| -> Option<Vec<usize>> {
            let b = in_row(&from);
            let o = seen(&set(&b), &mut Unlucky);
            (measure(&b, true) >= target * (1.0 - 1e-9) && need.is_none_or(|need| o.score >= need) && sure.is_none_or(|need| o.sure >= need)).then(|| moved(&from))
        };
        let places = tried((0..n).collect()).or_else(|| advised.and_then(tried)).unwrap_or_else(|| match sure {
            Some(need) if valued_floor.sure < need && floor.sure >= need => (0..n).collect(),
            Some(need) if valued_floor.sure < need => moved(&(0..n).collect::<Vec<_>>()),
            _ => jokers_now.iter().map(|&k| after[k]).collect(),
        });
        // (your row as it sits named as no move: the ceiling's pass alone moved a copy there)
        if places.iter().enumerate().all(|(k, &p)| k == p) {
            (vec![], vec![])
        } else {
            (places.iter().map(|&p| name_at[p].clone()).collect(), places)
        }
    } else {
        (vec![], vec![])
    };
    (play, arrange, jokers, o)
}

/// The cards the boss keeps selected (`forced`, by their places in your hand) once the
/// consumable `key` goes on the cards at `places`: the same, and the card Death makes a copy of one
/// (its first place, of the second: `RunState::forced_cards`)
fn forced_after(forced: &[usize], places: &[usize], data: &GameData, key: &str) -> Vec<usize> {
    use crate::engine::consumable::{card_outcomes, CardEffect};
    let copies = data.center(key).and_then(|c| card_outcomes(key, &c.config)).is_some_and(|(o, ..)| o.iter().any(|x| x.1 == CardEffect::CopyLeftToRight));
    let mut out = forced.to_vec();
    if let ([to, from], true) = (places, copies) && forced.contains(from) && !forced.contains(to) {
        out.push(*to);
    }
    out
}

/// Best play's moves from `st` on `b`, listed on the hand they're named on (`move_hand`): every
/// play and discard of a hand of up to `sim::ALL_MOVES_MAX` cards, a bigger one's from its
/// structure (`sim::big_hand_moves`) with its face-down cards as simulated rounds draw them
/// (`sim::hidden_hands`, a consumable used first done to each draw), on seeds of their own (the
/// race's rounds use `seed`'s). `forced`: the cards the boss keeps selected (`RunState::forced_cards`),
/// by their places in that hand, in every move: the game plays or throws them whatever else is
/// picked
pub(super) fn moves_of(st: &RoundStart, b: &Board, seed: u64, forced: &[usize]) -> Vec<sim::Move> {
    let hand = move_hand(st, b);
    if hand.len() > sim::ALL_MOVES_MAX {
        let draws = if st.hand.iter().any(|c| c.face_down) { sim::hidden_hands_par(b, st, seed ^ 0x6269_675f_6861_6e64, sim::BIG_HAND_RANK_DRAWS) } else { vec![hand.into_owned()] };
        debug_assert!(draws.iter().all(|h| h.len() == move_hand(st, b).len()));
        return sim::big_hand_moves(b, &draws, &st.deck, st.discards, forced);
    }
    let mut v = sim::all_plays(&hand);
    v.extend(sim::all_discards(&hand, st.discards));
    v.retain(|m| matches!(m, sim::Move::Play(c) | sim::Move::Discard(c) if forced.iter().all(|i| c.contains(i))));
    v
}

/// The hand a move is named and ordered on: the round's, with the cards a consumable used first
/// on a face-down card adds at its end (`RoundStart::changes`: Cryptid's copies), face up as the
/// game deals them (card.lua `Card:use_consumeable`, common_events.lua `copy_card` doesn't copy
/// `facing`, and `CardArea:emplace` turns nothing down), though what they are is what each
/// simulated round deals at the card they copy (`drawn`)
pub(super) fn move_hand<'a>(st: &'a RoundStart, b: &Board) -> std::borrow::Cow<'a, [Card]> {
    if st.changes.is_empty() {
        return std::borrow::Cow::Borrowed(&st.hand);
    }
    let mut h = st.hand.clone();
    for (e, places) in &st.changes {
        let added: Vec<Card> = sim::effect_on(b, &h, *e, places).into_iter().skip(h.len()).collect();
        h.extend(added);
    }
    std::borrow::Cow::Owned(h)
}

/// The place card `i` of the hand a move is named on (`move_hand` of `st`) was copied from by a
/// consumable used first: Cryptid's copies (the cards added after the hand) the card used on,
/// the card Death changes its right card ("the first becomes a copy of the second")
fn copy_source(st: &RoundStart, i: usize) -> Option<usize> {
    use crate::engine::consumable::CardEffect;
    st.changes.iter().rev().find_map(|(e, places)| match e {
        CardEffect::Copies(_) if i >= st.hand.len() => places.first().copied(),
        CardEffect::CopyLeftToRight if places.first() == Some(&i) => places.get(1).copied(),
        _ => None,
    })
}

/// Whether card `i` of the hand a move is named on (`move_hand` of `st`) is one each simulated
/// round deals anew, so the analysis' card there is a stand-in: a card face down in the round's
/// hand (changed by a consumable used first or not: `move_hand` adds what a change adds, but
/// leaves the cards changed in place as they were), or a copy of one (`copy_source`: Cryptid's,
/// Death's)
fn drawn(st: &RoundStart, i: usize) -> bool {
    let down = |p: usize| st.hand.get(p).is_some_and(|c| c.face_down);
    down(i) || copy_source(st, i).is_some_and(down)
}

/// The key exact ties between moves are broken by (`best_play`'s `canon`, its fallback): the
/// cards played or thrown, each by what you can see of it, so neither how your hand is sorted
/// nor what a face-down card really is changes the advice: a face-up card by `Card::order_key`,
/// one the rounds deal anew (`drawn`) by its place in the analysis' hand (`model::fixed_order`:
/// what the sorts show), never by its stand-in
type CardKey = (bool, usize, (std::cmp::Reverse<u8>, u8, String));

fn tie_key(st: &RoundStart, hand: &[Card], idx: &[usize]) -> Vec<CardKey> {
    let mut k: Vec<CardKey> = idx.iter().map(|&i| if drawn(st, i) { (true, i, (std::cmp::Reverse(0), 0, String::new())) } else { (false, 0, hand[i].order_key()) }).collect();
    k.sort();
    k
}

/// Card `i` of `hand` (in the analysis' order, `model::fixed_order`; `hand_order`: each card's place in your hand)
/// as you'd name it: a face-down card by its place and what the sorts show (`names`, from
/// `model::hand_labels` of your hand), never by the stand-in the advisor picked for it; any
/// other card (and one a consumable added) by its `Card::label`.
fn shown(hand: &[Card], i: usize, hand_order: &[usize], names: &[String]) -> String {
    match hand_order.get(i).and_then(|&p| names.get(p)) {
        Some(n) if hand[i].face_down => n.clone(),
        _ => hand[i].label(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::engine::consumable::CardEffect;
    use crate::engine::Joker;

    /// The analysis's row of `names` (your row in the same places), with the chips still needed
    fn row_of(names: &[&str], need: Option<f64>) -> JokerRow<'static> {
        JokerRow { data: GameData::bundled(), names: names.iter().map(|n| n.to_string()).collect(), places: (0..names.len()).collect(), advised: None, need }
    }

    /// A joker of the analysis's row at `id` (1 = leftmost; 0: one it doesn't hold)
    fn jk(key: &str, id: u32) -> Joker {
        Joker { id, ..Joker::from_key(key, GameData::bundled()).unwrap() }
    }

    #[test]
    fn the_bosss_forced_card_is_in_every_move_of_any_hand() {
        // up to 12 cards: every move that holds it, and no other. Past them the moves come from the
        // hand's structure, worked out with it in: whichever card it is, high or low, there are
        // plays and discards of five with it, a Flush with a Heart, and no move twice
        let b = Board::empty();
        let cards = |m: &sim::Move| {
            let (play, mut v) = match m {
                sim::Move::Play(v) => (true, v.clone()),
                sim::Move::Discard(v) => (false, v.clone()),
            };
            v.sort_unstable();
            (play, v)
        };
        for hand in ["AS AH KS KH 9C 7D 4H 2C", "AS AH KS KH 9H 9D 7S 6H 5C 4D 3S 2H QC JD"] {
            let hand = Card::parse_list(hand).unwrap();
            let n = hand.len();
            let hearts: Vec<usize> = (0..n).filter(|&i| hand[i].suit == crate::model::Suit::Hearts).collect();
            let st = RoundStart { hand_size: n as i64, hand, deck: crate::bench::standard_deck(), hands: 3, discards: 2, target: 1000.0, ..Default::default() };
            let moves = |forced: &[usize]| -> Vec<(bool, Vec<usize>)> { moves_of(&st, &b, 7, forced).iter().map(cards).collect() };
            let all = moves(&[]);
            for forced in (0..n).map(|i| vec![i]).chain([vec![0, 5]]) {
                let legal = moves(&forced);
                assert!(legal.iter().all(|(_, v)| forced.iter().all(|i| v.contains(i)) && (1..=5).contains(&v.len())));
                assert!((1..legal.len()).all(|i| !legal[..i].contains(&legal[i])));
                assert!(legal.contains(&(true, forced.clone())));
                if n <= sim::ALL_MOVES_MAX {
                    assert_eq!(legal, all.iter().filter(|(_, v)| forced.iter().all(|i| v.contains(i))).cloned().collect::<Vec<_>>());
                    continue;
                }
                for play in [true, false] {
                    assert!(legal.iter().any(|(p, v)| *p == play && v.len() == 5), "{forced:?}");
                }
                if forced.iter().all(|i| hearts.contains(i)) {
                    assert!(legal.iter().any(|(p, v)| *p && v.len() == 5 && v.iter().all(|i| hearts.contains(i))), "{forced:?}");
                }
            }
        }
    }

    #[test]
    fn a_copy_of_the_forced_card_is_forced_too() {
        // Death turns its first card into a copy of the second, the boss's mark with it; the other
        // way round, and any other card's use, the mark stays where it was
        let data = GameData::bundled();
        assert_eq!(forced_after(&[4], &[1, 4], data, "c_death"), [4, 1]);
        assert_eq!(forced_after(&[1], &[1, 4], data, "c_death"), [1]);
        assert_eq!(forced_after(&[4], &[1, 4], data, "c_strength"), [4]);
        assert_eq!(forced_after(&[], &[1, 4], data, "c_death"), [0usize; 0]);
    }

    #[test]
    fn best_plays_card_order_under_the_hook_holds_for_every_pair() {
        // Baron's Kings (×1.5) and Shoot the Moon's Queens (+13) held under The Hook: the hand
        // shown keeps the Queens left of the Kings, whichever 2 cards it takes, and the play's
        // score and sure score are what that hand scores (gap 15). Fails where it shows the order
        // of the costliest pair, with that pair at the right end
        let row = row_of(&["Joker", "Cavendish", "Misprint", "Baron", "Shoot the Moon"], Some(2000.0));
        let mut b = Board { jokers: ["j_joker", "j_cavendish", "j_misprint", "j_baron", "j_shoot_the_moon"].iter().zip(1..).map(|(k, id)| jk(k, id)).collect(), ..Board::empty() };
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("AS AH KS KH QS QH QC").unwrap();
        let (_, (_, places), _, o) = arranged(&b, &hand, &[0, 1], &[0, 1, 2, 3, 4, 5, 6], &|i| hand[i].label(), &row);
        assert_eq!(places, vec![0, 1, 4, 5, 6, 2, 3]);
        let held: Vec<Card> = places[2..].iter().map(|&i| hand[i]).collect();
        let shown = crate::engine::score_as_played(&b, &hand[..2], &held, &mut crate::engine::Unlucky, false);
        assert_eq!((o.score, o.sure), (shown.score, shown.sure));
        assert!(o.sure >= 2000.0, "{}", o.sure);
    }

    #[test]
    fn best_plays_card_order_with_raised_fist_under_the_hook_keeps_the_steel_card_last() {
        // The owner's 2BTAA2XK, Ante 7 (Raised Fist, a Steel Ace held at the left): the +Mult goes
        // on the lowest card left, whichever 2 The Hook takes, so the Steel Ace's ×1.5 belongs
        // after every other card. Fails where the order shown is the costliest pair's (the Ace
        // left where it was)
        let row = row_of(&["Raised Fist"], None);
        let mut b = Board { jokers: vec![jk("j_raised_fist", 1)], ..Board::empty() };
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("10H 10D 5D 5D AS:steel KS JC 9S:glass").unwrap();
        let (_, (_, places), _, o) = arranged(&b, &hand, &[0, 1, 2, 3], &[0, 1, 2, 3, 4, 5, 6, 7], &|i| hand[i].label(), &row);
        assert_eq!(places.last(), Some(&4), "{places:?}");
        let put = |at: &[usize]| at.iter().map(|&i| hand[i]).collect::<Vec<Card>>();
        let shown = |held: &[usize]| crate::engine::score_as_played(&b, &put(&places[..4]), &put(held), &mut crate::engine::Unlucky, false).score;
        assert_eq!(o.score, shown(&places[4..]));
        assert!(shown(&[4, 5, 6, 7]) < o.score);
    }

    #[test]
    fn best_plays_joker_order_after_a_sale_or_a_new_joker_is_your_rows() {
        // The analysis's row Joker, Cavendish, Blueprint. A move that sells Cavendish first
        // (Verdant Leaf) plays on Joker and Blueprint, which copies nothing at the right end:
        // Blueprint is set before Joker for the play, named in your row as it then sits (Joker
        // at 0, Blueprint at 1); with a joker a consumable made (Greedy Joker, nothing on a
        // Pair of Aces) at its right end, the same move in a row of three. Fails while Best
        // play names no order on a board whose jokers aren't your row's (gap 37's review, R5)
        let row = row_of(&["Joker", "Cavendish", "Blueprint"], None);
        let hand = Card::parse_list("AS AH 5C").unwrap();
        let named = |jokers: Vec<Joker>| {
            let b = Board { jokers, ..Board::empty() };
            let (_, _, jokers, _) = arranged(&b, &hand, &[0, 1], &[0, 1, 2], &|i| hand[i].label(), &row);
            jokers
        };
        assert_eq!(named(vec![jk("j_joker", 1), jk("j_blueprint", 3)]), (vec!["Blueprint".to_string(), "Joker".to_string()], vec![1, 0]));
        assert_eq!(
            named(vec![jk("j_blueprint", 3), jk("j_greedy_joker", 0), jk("j_joker", 1)]),
            (vec!["Blueprint".to_string(), "Joker".to_string(), "Greedy Joker".to_string()], vec![1, 0, 2])
        );
        // The analysis's row in another order than yours: your row Cavendish, Joker, Blueprint,
        // the analysis's Joker, Blueprint, Cavendish (places 1, 2, 0). Selling Cavendish leaves
        // your row Joker, Blueprint: the same move, by your places after the sale (f65e826
        // indexed its two jokers by your row's places before it and panicked, 2BTAA2XK a8-r22)
        let mut row = row_of(&["Joker", "Blueprint", "Cavendish"], None);
        row.places = vec![1, 2, 0];
        let b = Board { jokers: vec![jk("j_joker", 1), jk("j_blueprint", 2)], ..Board::empty() };
        let (_, _, jokers, _) = arranged(&b, &hand, &[0, 1], &[0, 1, 2], &|i| hand[i].label(), &row);
        assert_eq!(jokers, (vec!["Blueprint".to_string(), "Joker".to_string()], vec![1, 0]));
    }

    #[test]
    fn best_play_names_an_order_where_only_it_reaches_the_chips_still_needed() {
        // Joker (+4) and Blueprint at the right end, a Pair at 2,000 Mult: Blueprint moved before
        // Joker scores the Pair of Aces 32 x 2,008 = 64,256 against the row's 32 x 2,004 =
        // 64,128, 0.2%, under the 0.5% bar (`ORDER_GAIN`): no order named, but with 64,200 chips
        // still needed only the move wins the hand, and it's named; with 64,000 needed the row
        // wins too and none is (gap 37's "What's left" (k): no saved state reaches it)
        let hand = Card::parse_list("AS AH 5C").unwrap();
        let mut b = Board { jokers: vec![jk("j_joker", 1), jk("j_blueprint", 2)], ..Board::empty() };
        b.levels[crate::engine::HandType::Pair as usize].mult = 2000.0;
        let named = |need: Option<f64>| arranged(&b, &hand, &[0, 1], &[0, 1, 2], &|i| hand[i].label(), &row_of(&["Joker", "Blueprint"], need));
        let (_, _, jokers, o) = named(Some(64_200.0));
        assert_eq!(o.score, 32.0 * 2008.0);
        assert_eq!(jokers, (vec!["Blueprint".to_string(), "Joker".to_string()], vec![1, 0]));
        for need in [None, Some(64_000.0)] {
            assert!(named(need).2 .0.is_empty(), "{need:?}");
        }
    }

    #[test]
    fn best_play_names_no_order_that_drops_a_win_your_row_is_sure_of() {
        // Your row Joker (+4), Cavendish (x3), Misprint (+0 to +23 Mult); the analysis's
        // (the order the advice values, places 2, 1, 0) Misprint, Cavendish, Joker. A Pair of
        // Aces (32 chips, 2 Mult): your row floors 32 x 18 = 576 and reaches 32 x 41; the
        // analysis's floors 32 x 10 = 320 and reaches 32 x 79, so it averages more and is
        // named with no chips still needed, but with 500 needed your row wins the hand on any
        // roll and the analysis's only on Misprint's, so none is named. Fails while an order
        // named trades a sure win for a likelier score (no copy joker to guard it in the
        // engine: `copy_order`)
        let hand = Card::parse_list("AS AH 5C").unwrap();
        let b = Board { jokers: vec![jk("j_misprint", 1), jk("j_cavendish", 2), jk("j_joker", 3)], ..Board::empty() };
        let named = |need: Option<f64>| {
            let mut row = row_of(&["Misprint", "Cavendish", "Joker"], need);
            row.places = vec![2, 1, 0];
            arranged(&b, &hand, &[0, 1], &[0, 1, 2], &|i| hand[i].label(), &row).2
        };
        assert_eq!(named(None), (vec!["Misprint".to_string(), "Cavendish".to_string(), "Joker".to_string()], vec![2, 1, 0]));
        assert!(named(Some(500.0)).0.is_empty());
        // 600 needed: neither surely reaches it, the average decides as before (your row reaches
        // it on 23 of Misprint's 24 rolls, the valued order on 21: a chance the average doesn't
        // weigh, for the queue's "What's left of gap 37" (g) to settle)
        assert_eq!(named(Some(600.0)).1, vec![2, 1, 0]);
        // Your row Joker, Cavendish, Blueprint (copying Misprint), Misprint floors 32 x 18 = 576;
        // with Blueprint moved to copy Cavendish 32 x 54 = 1,728; the analysis's Misprint,
        // Blueprint, Cavendish, Joker 32 x 22 = 704, but averages most on Misprint's ceiling. With
        // 1,000 needed only your row's copy move reaches it on the floor: that move is named
        let b = Board { jokers: vec![jk("j_misprint", 1), jk("j_blueprint", 2), jk("j_cavendish", 3), jk("j_joker", 4)], ..Board::empty() };
        let named = |need: Option<f64>| {
            let mut row = row_of(&["Misprint", "Blueprint", "Cavendish", "Joker"], need);
            row.places = vec![3, 2, 1, 0];
            arranged(&b, &hand, &[0, 1], &[0, 1, 2], &|i| hand[i].label(), &row).2
        };
        assert_eq!(named(None).1, vec![3, 2, 1, 0]);
        assert_eq!(named(Some(1000.0)), (vec!["Joker".to_string(), "Blueprint".to_string(), "Cavendish".to_string(), "Misprint".to_string()], vec![0, 2, 1, 3]));
        // Under The Hook (2 of K, 2, 3 held taken) with Baron (x1.5 a King held, before the
        // jokers: state_events.lua `evaluate_play` scores held cards first): your row Joker,
        // Cavendish, Misprint, Baron floors 32 x 21 = 672 where the King stays (1 set in 3), else
        // 32 x 18 = 576: 608 on average, 576 surely; the analysis's Misprint, Cavendish, Joker,
        // Baron 416 or 320. With 600 needed your row's average reaches it but not surely: no
        // sure win to keep, the average decides as with none needed (your row wins more often,
        // which the average doesn't weigh: (g) as above); with 500 your row wins on any set and
        // roll, and none is named
        let hand = Card::parse_list("AS AH KD 2C 3S").unwrap();
        let mut b = Board { jokers: vec![jk("j_misprint", 1), jk("j_cavendish", 2), jk("j_joker", 3), jk("j_baron", 4)], ..Board::empty() };
        b.blind.key = "bl_hook".into();
        let named = |need: Option<f64>| {
            let mut row = row_of(&["Misprint", "Cavendish", "Joker", "Baron"], need);
            row.places = vec![2, 1, 0, 3];
            arranged(&b, &hand, &[0, 1], &[0, 1, 2, 3, 4], &|i| hand[i].label(), &row).2
        };
        assert_eq!(named(None).1, vec![2, 1, 0, 3]);
        assert_eq!(named(Some(600.0)).1, vec![2, 1, 0, 3]);
        assert!(named(Some(500.0)).0.is_empty());
        // ... a win on any set is read on the one order the cards are held in: with Raised Fist
        // and Shoot the Moon no order suits every pair left of these, so your row Joker,
        // Cavendish, Misprint surely scores 1,392 as held (1,680 with each pair arranged on its
        // own), the analysis's Misprint, Cavendish, Joker less but more on average over its rolls.
        // With 1,500 needed there's no sure win to keep and the analysis's is named (fails where
        // each pair is arranged on its own); with 1,300 there is, and none is
        let hand = Card::parse_list("AS AH JS:steel QC:steel 3D:steel QS").unwrap();
        let mut b = Board { jokers: vec![jk("j_misprint", 1), jk("j_cavendish", 2), jk("j_joker", 3), jk("j_raised_fist", 4), jk("j_shoot_the_moon", 5)], ..Board::empty() };
        b.blind.key = "bl_hook".into();
        let named = |need: f64| {
            let mut row = row_of(&["Misprint", "Cavendish", "Joker", "Raised Fist", "Shoot the Moon"], Some(need));
            row.places = vec![2, 1, 0, 3, 4];
            arranged(&b, &hand, &[0, 1], &[0, 1, 2, 3, 4, 5], &|i| hand[i].label(), &row).2
        };
        assert_eq!(named(1500.0).1, vec![2, 1, 0, 3, 4]);
        assert!(named(1300.0).0.is_empty());
    }

    #[test]
    fn copies_of_a_face_down_card_are_drawn_and_cryptids_dealt_face_up_and_tied_by_place() {
        // Cryptid used first on a face-down card (place 1): the game deals its copies face up
        // (card.lua `Card:use_consumeable`, common_events.lua `copy_card`), so they're listed
        // face up, while what they are is what each simulated round deals at the card they
        // copy (`drawn`). A tie between moves reads where those cards sit, never the stand-in:
        // two starts with different stand-ins there give the same keys. Fails if the copies are
        // dealt face down again or a tie reads a stand-in's key.
        let start = |down: &str| {
            let mut hand = Card::parse_list(&format!("AS {down} 7D 4H")).unwrap();
            hand[1].face_down = true;
            RoundStart { hand, changes: vec![(CardEffect::Copies(2), vec![1])], ..Default::default() }
        };
        let b = Board::empty();
        let (a, c) = (start("9S"), start("8C"));
        let h = move_hand(&a, &b);
        assert_eq!(h.len(), 6);
        assert!(h[4..].iter().all(|x| !x.face_down && x.rank == h[1].rank && x.suit == h[1].suit), "{h:?}");
        assert!(h[1].face_down);
        assert_eq!((0..6).map(|i| drawn(&a, i)).collect::<Vec<_>>(), vec![false, true, false, false, true, true]);
        let hc = move_hand(&c, &b);
        for idx in [vec![1, 4], vec![0, 5], vec![1, 2, 3]] {
            assert_eq!(tie_key(&a, &h, &idx), tie_key(&c, &hc, &idx), "{idx:?}");
        }
        // a face-up card still by what it is
        assert_ne!(tie_key(&a, &h, &[0]), tie_key(&a, &h, &[2]));
        // with no change on a face-down card, nothing it adds is drawn
        let plain = RoundStart { hand: Card::parse_list("AS 9S 7D").unwrap(), changes: vec![(CardEffect::Copies(2), vec![1])], ..Default::default() };
        assert!(!(0..5).any(|i| drawn(&plain, i)));
        // Death used first on a face-up card and a face-down one: the first becomes a copy of
        // the second, so what it is too is each round's draw; on two face-up cards, neither
        let mut hand = Card::parse_list("AS 9S 7D").unwrap();
        hand[1].face_down = true;
        let death = RoundStart { hand, changes: vec![(CardEffect::CopyLeftToRight, vec![0, 1])], ..Default::default() };
        assert_eq!((0..3).map(|i| drawn(&death, i)).collect::<Vec<_>>(), vec![true, true, false]);
        let seen = RoundStart { hand: Card::parse_list("AS 9S 7D").unwrap(), changes: vec![(CardEffect::CopyLeftToRight, vec![0, 1])], ..Default::default() };
        assert!(!(0..3).any(|i| drawn(&seen, i)));
        // a face-down card Death turns into a copy of a face-up one: still each round's card
        // (the hand Best play names holds its stand-in there, unchanged: gap 25 (g))
        let mut hand = Card::parse_list("AS 9S 7D").unwrap();
        hand[0].face_down = true;
        let known = RoundStart { hand, changes: vec![(CardEffect::CopyLeftToRight, vec![0, 1])], ..Default::default() };
        assert_eq!((0..3).map(|i| drawn(&known, i)).collect::<Vec<_>>(), vec![true, false, false]);
    }

    #[test]
    fn a_consumable_to_keep_is_a_close_call_only_against_using_none() {
        let even = vec!["Death".to_string()];
        let draw = |by: &str| vec![("K♠".to_string(), by.to_string(), 0.02)];
        assert_eq!(kept_as("Death", &even, false, &draw("The Chariot")), "Death (close call)");
        assert_eq!(kept_as("Death", &even, false, &draw("Death")), "Death");
        assert_eq!(kept_as("Death", &even, true, &[]), "Death");
        assert_eq!(kept_as("The Star", &even, false, &[]), "The Star");
    }

    #[test]
    fn a_card_worth_drawing_shows_what_it_adds_over_the_better_of_hand_and_later() {
        // Your target in hand is worth ×1.20, a later hand's ×1.05 on average, the card to draw
        // ×1.26: the round counts it over keeping (+20%), the page over your hand's (+5%)
        let (round, shown) = drawn_over(1.2, 0.06, 1.05);
        assert!((round - 0.2).abs() < 1e-9 && (shown - 0.05).abs() < 1e-9, "{round} {shown}");
        // kept worth more than your hand's target: both over keeping
        let (round, shown) = drawn_over(1.0, 0.26, 1.2);
        assert!((round - 0.05).abs() < 1e-9 && (shown - round).abs() < 1e-12, "{round} {shown}");
    }

    #[test]
    fn a_move_only_undecided_goes_by_its_own_use_not_the_leaders() {
        // each move worth `v` on every round but one in ten, where it's worth nothing
        let m = |shown: bool, uses: bool, kind: u8, wins: bool, v: f64| Near { shown, uses, kind, wins, values: (0..200).map(|i| if i % 10 == 0 { 0.0 } else { v }).collect(), estimate: v };
        let first = |v: &[Near]| {
            let k = group_keys(v);
            (0..v.len()).max_by(|&a, &b| k[a].cmp(&k[b]).then(v[a].estimate.total_cmp(&v[b].estimate))).unwrap()
        };
        // The leader uses one now and wins at once. Undecided beside it: a winning play after one
        // better kept, and one after a planet it doesn't need. Neither is named for winning now.
        let v = [m(true, true, 2, true, 1.0), m(false, true, 0, true, 0.9), m(false, true, 1, true, 0.9)];
        assert_eq!(group_keys(&v), vec![(true, 2), (false, 0), (false, 1)]);
        // An undecided use of one better kept goes after a move shown as good that uses none
        let v = [m(true, true, 2, false, 1.0), m(true, false, 1, false, 0.992), m(false, true, 0, false, 0.999)];
        assert!(group_keys(&v)[2] < group_keys(&v)[1]);
        // The leader uses one better kept, a move without it is shown as good, and one undecided
        // without it reads higher than that: the higher of the two comes first
        let near = |und: f64| [m(true, true, 0, false, 1.0), m(true, false, 1, false, 0.992), m(false, false, 1, false, und)];
        assert_eq!((first(&near(0.995)), first(&near(0.7))), (2, 1));
        // with none shown as good without it, an undecided one goes by its estimate alone (a
        // third fewer wins can be undecided at the cap)
        assert_eq!(first(&[m(true, true, 0, false, 1.0), m(false, false, 1, false, 0.7)]), 0);
        // a use only undecided is never above the best kind shown as good, winning now or not
        assert_eq!(group_keys(&[m(true, false, 1, false, 1.0), m(false, true, 2, true, 1.0)]), vec![(false, 1), (false, 1)]);
        // a winning play that uses nothing goes first, undecided too
        assert_eq!(first(&[m(true, true, 2, false, 1.0), m(false, false, 1, true, 0.99)]), 1);
        // A use shown as good that reads a steady 0.5% below a move without it isn't one to use
        // now; where no move without one is shown as good, the best undecided is what it's held to
        let v = |shown: bool| [m(true, true, 0, false, 1.0), m(true, true, 2, false, 0.99), m(shown, false, 1, false, 0.995)];
        assert_eq!((group_keys(&v(true))[1], group_keys(&v(false))[1]), ((false, 1), (false, 1)));
    }
}
