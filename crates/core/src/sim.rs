//! Monte Carlo on top of the scoring engine: best play for a hand, and whole-round
//! simulations for "chance to beat this blind".
//!
//! The discard policy is a heuristic (labelled as such in every output): the game has
//! no "right" discard, and a perfect one would need a search far beyond a 1 s budget.

use crate::engine::hand::{self, HandType};
use crate::engine::floors::{Cards, Floor, Held, ReadAs, Row, Scorer, Tally, card_code};
use crate::engine::score::{self, Board, HandLeft};
use crate::engine::{Joker, Rng, Rolls, Unlucky};
use crate::engine::consumable::CardEffect;
use crate::model::{Card, Edition, Enhancement, Suit};

/// Best play found for one hand.
#[derive(Debug, Clone)]
pub struct Play {
    /// Indices into the hand, in the order to play them.
    pub cards: Vec<usize>,
    pub hand: HandType,
    /// Score with every random roll failing, and a pick of cards (The Hook's) averaged over what
    /// it could take (gap 15): what a play is chosen by.
    pub floor: f64,
    /// Score with every roll failing and the pick that costs most (`Outcome::sure`): whether the
    /// play surely wins. The floor when nothing is picked.
    pub sure: f64,
    /// The most any play the search tried surely scores (`sure`): whether the round can be won
    /// surely now, by this play or another (`surely_winning`). The floor when nothing is picked.
    pub surest: f64,
    /// Average score over the random rolls (Misprint, Lucky cards, …): what the play is
    /// expected to add, the measure for pace and for comparing it with a chase. The floor
    /// when nothing in it is random.
    pub mean: f64,
}

/// Rolls averaged for `Play::mean`
const MEAN_ROLLS: usize = 8;

/// `Play::mean` of `play` (cards of `hand`) whose floor is `floor`.
fn mean_score(b: &Board, hand: &[Card], play: &[usize], floor: f64) -> f64 {
    mean_scored(b, &Scorer::of(b), hand, play, floor)
}

/// `mean_score` (`scorer`: `b`'s)
fn mean_scored(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize], floor: f64) -> f64 {
    let played: Vec<Card> = play.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !play.contains(i)).map(|i| hand[i]).collect();
    // the hand detected once for every roll
    let info = scorer.detect(&played);
    if scorer.on(b, &played, &held, info, &mut crate::engine::Lucky) <= floor {
        return floor;
    }
    let mut rolls = Rng::new(0x6d65616e);
    (0..MEAN_ROLLS).map(|_| scorer.on(b, &played, &held, info, &mut rolls)).sum::<f64>() / MEAN_ROLLS as f64
}

/// Whether the board has jokers, or a boss, that care about unscored kickers (so kicker choices
/// matter): only the ones that act this round (`Board::has`, `BlindRules::active`): a debuffed
/// joker (perished; a boss's only for the hand in play, Crimson Heart not modelled) or a
/// disabled Psychic does nothing in the game, so it neither widens the plays tried nor stops a
/// play's fillers
fn kickers_matter(b: &Board) -> bool {
    score::kicker_rule(b) != score::KickerRule::None
}

/// Order a play the way a player would: +Chips/+Mult cards first, ×Mult cards (Glass,
/// Polychrome) last, so multipliers apply to everything before them; a face-down card by what
/// you can see of it, nothing (gap 25). Heuristic, on the retire list: the engine arranges the
/// cards itself (`engine::score`) and keeps this order only when its arrangement doesn't score
/// more as played.
fn arrange(hand: &[Card], idx: &mut [usize]) {
    let xmult = |c: &Card| !c.face_down && (c.enhancement == Some(Enhancement::Glass) || c.edition == Some(Edition::Polychrome));
    idx.sort_by_key(|&i| (xmult(&hand[i]), i));
}

/// Tries every 1–5 card subset of `hand` and returns the highest-scoring play.
/// Subsets with unscored kickers are skipped unless a joker or the boss cares about them.
pub fn best_play(b: &Board, hand: &[Card]) -> Option<Play> {
    best_play_with(b, hand, true)
}

/// `best_play`; `prefilter`: skip the plays `could_all_score` rules out before detecting them
fn best_play_with(b: &Board, hand: &[Card], prefilter: bool) -> Option<Play> {
    let n = hand.len().min(MASK_MAX);
    best_play_of(b, hand, first_cards(n), prefilter).map(|(mut p, rolled)| {
        // a floor that rolled nothing is every roll's score (with the same cards held: the
        // whole hand, unless it's more than `MASK_MAX` cards)
        p.mean = if rolled || n < hand.len() { mean_score(b, hand, &p.cards, p.floor) } else { p.floor };
        p
    })
}

/// The most cards a play's mask holds (`best_play_of`): a bigger hand's best play is among the
/// first 32 it holds (the opening hand's highest first, then the cards drawn since: `draw`). A
/// cut, not a finding (gap 20); a hand of up to 14 or 16 cards has every subset of them tried
/// (`tries_every`), a bigger one the strongest plays of each hand (`best_play_strong`).
const MASK_MAX: usize = hand::MASK_MAX;

/// The most cards the simulated player's best play tries every subset of (`tries_every`); a
/// bigger hand's best play comes from its structure (`best_play_strong`). A cut, not a finding
/// (the register), where it was before there was a structure's search: on normal boards that
/// one takes as long at 15 and 16 cards, and can lose a few points of a round's chance (docs/design.md
/// gap 20).
pub const SUBSETS_MAX: usize = 16;

/// `SUBSETS_MAX` where every card played or held can count (`KickerRule::Any`: Splash, Half
/// Joker, Blackboard, The Psychic): each subset is then a play to score, and the structure's
/// search is about 3 and 6 times as fast at 15 and 16 cards, and loses 2 points of a round's chance
/// with Photograph and Hanging Chad, 5.5 at worst (docs/design.md gap 20). A cut, not a finding (the
/// register)
pub const SUBSETS_MAX_KICKED: usize = 14;

/// Whether the simulated player's best play in a hand of `n` cards on `b` tries every subset
pub fn tries_every(b: &Board, n: usize) -> bool {
    n <= SUBSETS_MAX_KICKED || n <= SUBSETS_MAX && score::kicker_rule(b) != score::KickerRule::Any
}

/// The mask of a hand's first `n` cards (up to `MASK_MAX`)
fn first_cards(n: usize) -> u32 {
    if n == 0 { 0 } else { u32::MAX >> (32 - n.min(32)) }
}

/// The most cards Best play tries every play and every discard of (`all_plays`,
/// `all_discards`); a bigger hand's come from its structure (`big_hand_moves`)
pub const ALL_MOVES_MAX: usize = 12;

/// The plays of a hand of more than `ALL_MOVES_MAX` cards that Best play races: the best by
/// their score now (`big_hand_moves`). A budget, not a finding: an 8-card hand has 218 plays.
const BIG_HAND_PLAYS: usize = 256;

/// Every play of `hand` (bit masks, ascending) whose cards could all score: Stone cards with
/// any play (they always score: state_events.lua `G.FUNCS.evaluate_play`), the rest only as
/// poker hands make them, where every part of a play that could all score could too: one rank
/// or two, one suit as flushes count it (`hand::is_suit`: Wild cards, Smeared Joker), distinct
/// ranks within one straight's run (`straight_runs`, Shortcut's gaps, the Ace low or high);
/// with Four Fingers one card may fall outside the suit or repeat a rank in the run. Built card
/// by card: a set that can't be part of such a play is dropped with every set containing it, so
/// a 32-card hand gives thousands, not every 5-card subset. A superset (`hand::detect`
/// decides), except with Splash, where every card scores: then only the plays a poker hand
/// makes, and the extra cards are `with_kickers`' (the highest few: a heuristic). Every card is
/// read as it is: give it a draw of the face-down cards, never their stand-ins
/// (`big_hand_moves`); the first 64 cards, the first 10 Stone cards.
pub fn scoring_plays(hand: &[Card], f: hand::RuleFlags) -> Vec<u64> {
    let n = hand.len().min(64);
    let stone = |i: usize| hand[i].enhancement == Some(Enhancement::Stone);
    let stones: Vec<usize> = (0..n).filter(|&i| stone(i)).take(10).collect();
    let rest: Vec<usize> = (0..n).filter(|&i| !stone(i)).collect();
    let runs = straight_runs(5, f.shortcut);
    let slack = usize::from(f.four_fingers);
    let could = |q: &[usize]| {
        if q.len() <= 1 {
            return true;
        }
        let mut ids: Vec<i32> = q.iter().map(|&i| i32::from(hand[i].rank.0)).collect();
        ids.sort_unstable();
        let mut distinct = ids.clone();
        distinct.dedup();
        if distinct.len() <= 2 {
            return true;
        }
        let off_suit = |s: Suit| q.iter().filter(|&&i| !hand::is_suit(&hand[i], s, false, true, f.smeared)).count();
        if Suit::ALL.into_iter().any(|s| off_suit(s) <= slack) {
            return true;
        }
        ids.len() - distinct.len() <= slack && runs.iter().any(|run| distinct.iter().all(|&r| run.contains(&r) || (r == 14 && run.contains(&1))))
    };
    fn grow(rest: &[usize], from: usize, q: &mut Vec<usize>, could: &dyn Fn(&[usize]) -> bool, out: &mut Vec<Vec<usize>>) {
        out.push(q.clone());
        if q.len() == 5 {
            return;
        }
        for k in from..rest.len() {
            q.push(rest[k]);
            if could(q) {
                grow(rest, k + 1, q, could, out);
            }
            q.pop();
        }
    }
    let mut cores = vec![];
    grow(&rest, 0, &mut vec![], &could, &mut cores);
    // each with every set of Stone cards that fits
    let mut out = vec![];
    for core in cores {
        let m: u64 = core.iter().fold(0, |m, &i| m | 1 << i);
        let room = 5 - core.len();
        for s in 0u64..(1 << stones.len()) {
            if s.count_ones() as usize <= room && (m != 0 || s != 0) {
                out.push((0..stones.len()).filter(|k| s & (1 << k) != 0).fold(m, |m, k| m | 1 << stones[k]));
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// The cards of a play's mask
fn mask_cards(m: u64) -> Vec<usize> {
    (0..64).filter(|i| m & (1 << i) != 0).collect()
}

/// A play's cards topped up from the cards outside it (up to 5 of the lowest, `junk_order`;
/// with Splash, where every card scores, the 5 highest): every set of them that fits. Unscored cards count only through what they leave
/// in hand (Raised Fist, Blackboard, Baron…), how many cards are played (Square, Half Joker,
/// The Psychic) and the cards a play cycles out (a dig): the lowest are what a player plays
/// away. A heuristic, for hands too big for every subset.
fn with_kickers(hand: &[Card], m: u64, splash: bool) -> Vec<u64> {
    let mut low: Vec<usize> = (0..hand.len().min(64)).filter(|&i| m & (1 << i) == 0).collect();
    junk_order(hand, &mut low);
    if splash {
        low.reverse();
    }
    low.truncate(5);
    let room = 5usize.saturating_sub(m.count_ones() as usize);
    (1u32..(1 << low.len())).filter(|s| s.count_ones() as usize <= room).map(|s| (0..low.len()).filter(|k| s & (1 << k) != 0).fold(m, |m, k| m | 1 << low[k])).collect()
}

/// Cards least worth keeping first: plain or debuffed ones (no enhancement, edition or seal
/// that counts) before the rest, then by chips, then position
fn junk_order(hand: &[Card], idx: &mut [usize]) {
    let plain = |c: &Card| c.debuff || (c.enhancement.is_none() && c.edition.is_none() && c.seal.is_none());
    idx.sort_by(|&a, &c| plain(&hand[c]).cmp(&plain(&hand[a])).then(hand[a].own_chips().total_cmp(&hand[c].own_chips())).then(a.cmp(&c)));
}

/// Of each kind of play (its hand and how many cards it plays), the best this many by score
/// now go into a big hand's race first (`big_hand_moves`), so the budget isn't all one hand
const BIG_HAND_PER_KIND: usize = 8;

/// The draws of a big hand's face-down cards its structure is read from (`big_hand_moves`): the
/// first of `BIG_HAND_RANK_DRAWS`. A budget, not a finding (the register).
pub const BIG_HAND_DRAWS: usize = 4;

/// The most draws of a big hand's face-down cards its plays are ranked on (`big_hand_moves`), on
/// seeds of their own the race never plays (`play.rs` `moves_of`): a play worth its occasional
/// Flush or Straight ranks by its mean only over many (gap 25 (c)). A budget, not a finding (the
/// register).
pub const BIG_HAND_RANK_DRAWS: usize = 128;

/// The scores a big hand's ranking may take (`big_hand_moves`: its plays times the draws they're
/// ranked on, at least `BIG_HAND_DRAWS` of them), on every core: 128 draws up to 28 cards all
/// face down, about 1.6–1.8 s on 16 threads at the full budget. A budget, not a finding (the
/// register).
const BIG_HAND_RANK_SCORES: usize = 16_000_000;

/// The fewest draws every play holding a face-down card is listed for (`big_hand_moves`): such a
/// play is worth what it may make, which fewer draws rank only by luck (the suited 16-card hand's
/// best passed on 0–1 of 8 seeds at 4 draws, 5 at 16, every one at 128: gap 25 (c)); past it
/// (over 42 cards all face down) the structure alone. A budget, not a finding (the register).
const BIG_HAND_LIST_DRAWS: usize = 16;

/// How many plays of 1 to 5 of `n` cards there are
fn plays_of(n: usize) -> usize {
    (1..=5.min(n)).map(|k| (0..k).fold(1usize, |a, i| a * (n - i) / (i + 1))).sum()
}

/// Best play's moves for a hand of more than `ALL_MOVES_MAX` cards, where every play and
/// discard would be far more than a race can take (32 cards: 242,824 plays): the plays the
/// hand's structure gives over every card (`scoring_plays`), each also topped up with the
/// lowest cards outside it (`with_kickers`: as kickers, or junk played to dig), the best
/// `BIG_HAND_PLAYS` by their score now (with every roll failing); and the discards the
/// hand's structure gives (`structure_discards`). Each play in the order to play it.
/// `draws`: the hand with its face-down cards drawn `BIG_HAND_RANK_DRAWS` times (`hidden_hands`,
/// on seeds the race doesn't play, so the
/// screen doesn't pick the plays its first rounds favour), or just the hand when it holds none.
/// The moves are the union of the first `BIG_HAND_DRAWS` draws' structure and every play holding
/// a face-down card (while they can be ranked on `BIG_HAND_LIST_DRAWS`), a play's score now its
/// mean over as many draws as `BIG_HAND_RANK_SCORES` allows (128 up to 28 cards all face down, 65
/// at 32) and its kind the hand most of them make, so no move reads a face-down card's stand-in,
/// a play isn't listed for what a few draws happened to make it, and a hand of only them is one
/// more case (gap 25 (c)). The cards' order is the first draw's (`arrange`; the engine orders
/// them anyway, by what each round dealt: gap 25). `forced`: the cards the boss keeps selected
/// (`RunState::forced_cards`), in every move: the plays are ranked and cut with them in.
pub fn big_hand_moves(b: &Board, draws: &[Vec<Card>], deck: &[Card], discards: i64, forced: &[usize]) -> Vec<Move> {
    // a play scored on the draws it's ranked on: its mean score, mask, the hand most of them make
    // (the first draw's on a tie), its score on each of the structure's draws
    type Scored = (f64, u64, HandType, [f64; BIG_HAND_DRAWS]);
    let Some(hand) = draws.first() else { return vec![] };
    debug_assert!(draws.iter().all(|h| h.len() == hand.len()));
    let flags = b.rule_flags();
    let structure = &draws[..draws.len().min(BIG_HAND_DRAWS)];
    // each draw's structure, its face-down cards as drawn, and its lowest cards as kickers
    let mut masks: Vec<u64> = vec![];
    for h in structure {
        let plays = scoring_plays(h, flags);
        masks.extend(plays.iter().flat_map(|&m| with_kickers(h, m, flags.splash)));
        masks.extend(plays);
    }
    // and every play holding a face-down card: what it's worth lies in what it may make, which a
    // few draws' structure finds only when one of them happens to make it
    let n = hand.len().min(64);
    let down: u64 = (0..n).filter(|&i| hand[i].face_down).fold(0, |m, i| m | 1 << i);
    // (while everything ranked can be on `BIG_HAND_LIST_DRAWS`: the structure's plays as well)
    masks.sort_unstable();
    masks.dedup();
    let listed = plays_of(n) - plays_of(n - down.count_ones() as usize);
    let unlisted = masks.iter().filter(|&&m| m & down == 0).count();
    if down != 0 && (listed + unlisted) * BIG_HAND_LIST_DRAWS <= BIG_HAND_RANK_SCORES {
        fn grow(n: usize, from: usize, m: u64, down: u64, out: &mut Vec<u64>) {
            if m & down != 0 {
                out.push(m);
            }
            if m.count_ones() < 5 {
                for i in from..n {
                    grow(n, i + 1, m | 1 << i, down, out);
                }
            }
        }
        grow(n, 0, 0, down, &mut masks);
    }
    if !forced.is_empty() {
        let with = forced.iter().filter(|&&i| i < n).fold(0, |m, &i| m | 1 << i);
        masks.push(with);
        masks.iter_mut().for_each(|m| *m |= with);
        masks.retain(|m| m.count_ones() <= 5);
    }
    masks.sort_unstable();
    masks.dedup();
    // each play in the order to play it
    let ordered = |m: u64| {
        let mut idx = mask_cards(m);
        arrange(hand, &mut idx);
        idx
    };
    // ranked on as many draws as the budget allows, on every core
    let rank = &draws[..(BIG_HAND_RANK_SCORES / masks.len().max(1)).clamp(structure.len(), draws.len())];
    let mut scored: Vec<Scored> = crate::progress::par_map(&masks, |&m| {
        let idx = ordered(m);
        let mut sum = 0.0;
        let mut first = [0.0; BIG_HAND_DRAWS];
        let mut kinds: Vec<(HandType, usize)> = vec![];
        for (d, h) in rank.iter().enumerate() {
            let played: Vec<Card> = idx.iter().map(|&i| h[i]).collect();
            let held: Vec<Card> = (0..h.len()).filter(|i| !idx.contains(i)).map(|i| h[i]).collect();
            let o = score::score(b, &played, &held, &mut Unlucky, false);
            sum += o.score;
            if d < BIG_HAND_DRAWS {
                first[d] = o.score;
            }
            match kinds.iter_mut().find(|k| k.0 == o.hand) {
                Some(k) => k.1 += 1,
                None => kinds.push((o.hand, 1)),
            }
        }
        let kind = kinds.iter().fold(kinds[0], |a, &k| if k.1 > a.1 { k } else { a }).0;
        (sum / rank.len() as f64, m, kind, first)
    });
    // the best first; on a tie, fewer cards (a play topped up scores the same), then the mask
    scored.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.count_ones().cmp(&y.1.count_ones())).then(x.1.cmp(&y.1)));
    // the best few of each kind (hand, cards played: a dig with junk is a kind of its own),
    // then the best of the rest, up to the budget
    let mut per_kind: std::collections::HashMap<(HandType, u32), usize> = std::collections::HashMap::new();
    let (mut first, mut rest): (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    for (k, x) in scored.iter().enumerate() {
        let n = per_kind.entry((x.2, x.1.count_ones())).or_insert(0);
        *n += 1;
        if *n <= BIG_HAND_PER_KIND { first.push(k) } else { rest.push(k) }
    }
    first.truncate(BIG_HAND_PLAYS);
    let room = BIG_HAND_PLAYS - first.len();
    first.extend(rest.into_iter().take(room));
    first.sort_unstable();
    let mut out: Vec<Move> = first.iter().map(|&k| Move::Play(ordered(scored[k].1))).collect();
    // each draw's best play over every card (the first of the best on it): what the structure's
    // discards of that draw keep first (draw 0's all, as a hand without face-down cards always
    // had them); a later draw adds only discards not given yet
    let plays = out.len();
    let same = |x: &Move, y: &Move| match (x, y) {
        (Move::Discard(x), Move::Discard(y)) => x.len() == y.len() && x.iter().all(|i| y.contains(i)),
        _ => false,
    };
    for (d, h) in structure.iter().enumerate() {
        let Some(best) = scored.iter().fold(None::<&Scored>, |a, x| match a {
            Some(a) if a.3[d] >= x.3[d] => Some(a),
            _ => Some(x),
        }) else {
            break;
        };
        for m in structure_discards(b, h, deck, discards, ordered(best.1), forced) {
            if d == 0 && forced.is_empty() || !out[plays..].iter().any(|x| same(x, &m)) {
                out.push(m);
            }
        }
    }
    // every card alone, played or thrown, where that draws as many as five (`score::fixed_draw`)
    if dig_most(b) == 1 {
        let one = (0..hand.len()).map(|i| vec![i]);
        let thrown = one.clone().map(Move::Discard).filter(|_| discards > 0 && !deck.is_empty());
        let more: Vec<Move> = one.map(Move::Play).chain(thrown).filter(|m| !out.contains(m)).collect();
        out.extend(more);
    }
    if !forced.is_empty() {
        out.retain(|m| matches!(m, Move::Play(v) | Move::Discard(v) if forced.iter().all(|i| v.contains(i))));
    }
    out
}

/// `best_play_with` of the cards `part` (a mask over `hand`'s first `MASK_MAX`), without its mean: the
/// play's cards are indices into `hand`, and whether its floor asked for a roll (`Floor::asked`).
fn best_play_of(b: &Board, hand: &[Card], part: u32, prefilter: bool) -> Option<(Play, bool)> {
    if !tries_every(b, part.count_ones() as usize) {
        return best_play_strong(b, hand, part, None);
    }
    best_play_among(b, hand, part, prefilter, None, None, false)
}

/// The most cards of a part of a big hand (the cards a discard keeps, a junk play's leftovers)
/// whose every play is tried; a bigger part's best play is searched among the strongest
/// (`best_play_strong`). A budget, not a finding (the register).
const BIG_PART_MAX: usize = 8;

/// How far `best_play_strong` looks past the plays it starts from (`strong_plays`). Budgets, not
/// findings (the register): how many of the best get their free places filled by score, and of
/// how many hands (the best few by their best play) that play is tried with one card changed,
/// fewer where kickers matter and so every change is a play to score.
const STRONG_FILLED: usize = 4;
const STRONG_CHANGED: usize = 5;
const STRONG_CHANGED_KICKED: usize = 2;

/// `best_play_among` of a big part (more cards than `BIG_PART_MAX` of a hand too big for
/// `tries_every`), without trying every subset: the strongest few plays of each hand its cards
/// make (`strong_plays`), then what those leave out: the best play of each hand, and each Two
/// Pair, straight and Full House, in as many suits as its ranks can hold (`in_more_suits`); the
/// best `STRONG_FILLED` with free places filled up with the cards that score most beside them; and
/// the best play of each of the best few hands with one card changed, as what a card is worth in
/// the play (a Steel card held beside a Flush, the suits Seeing Double wants) isn't what it scores
/// alone. Each play is scored by the engine, so a play found is worth what it says; a better one
/// can be missed (a heuristic): two cards changed at once, or one in a play that isn't its
/// hand's best.
/// `scored`: the plays tried, by mask.
fn best_play_strong(b: &Board, hand: &[Card], part: u32, scored: Option<&mut Vec<Scored>>) -> Option<(Play, bool)> {
    let kicked = kickers_matter(b);
    let mut tried: Vec<Scored> = vec![];
    let mut best = None;
    // scores the plays not tried yet
    let mut try_all = |plays: &mut Vec<u32>, tried: &mut Vec<Scored>| {
        plays.sort_unstable();
        plays.dedup();
        plays.retain(|m| tried.iter().all(|s| s.0 != *m));
        if !plays.is_empty() {
            let mut found = vec![];
            best = better_of(best.take(), best_play_among(b, hand, part, true, Some(plays), Some(&mut found), false));
            // (each search numbers its own)
            found.iter_mut().for_each(|s: &mut Scored| s.6 = ALONE);
            tried.extend(found);
        }
    };
    let best_first = |tried: &[Scored]| {
        let mut v = tried.to_vec();
        v.sort_by(|x, y| y.4.total_cmp(&x.4).then(x.0.cmp(&y.0)));
        v
    };
    let cards = |m: u32| (0..hand.len().min(MASK_MAX)).filter(move |&i| m & (1 << i) != 0);
    // the best play of each of the best `most` hands, best first
    let best_of_each = |tried: &[Scored], most: usize| {
        let mut hands: Vec<HandType> = vec![];
        best_first(tried).into_iter().filter(|s| { let new = !hands.contains(&s.1); if new { hands.push(s.1) }; new }).map(|s| s.0).take(most).collect::<Vec<u32>>()
    };
    try_all(&mut strong_plays(b, hand, part, kicked), &mut tried);
    let mut suits = best_of_each(&tried, usize::MAX);
    suits.extend(tried.iter().filter(|s| matches!(s.1, HandType::TwoPair | HandType::Straight | HandType::FullHouse)).map(|s| s.0));
    suits.iter_mut().for_each(|m| *m = in_more_suits(hand, part, *m, b.rule_flags().smeared));
    try_all(&mut suits, &mut tried);
    for (play, ..) in best_first(&tried).into_iter().filter(|s| s.0.count_ones() < 5).take(STRONG_FILLED) {
        // each other card beside it (where no kicker matters, one that joins the hand: a fifth
        // card of a Four Fingers run), then the best of those together
        try_all(&mut cards(part & !play).map(|i| play | 1 << i).collect(), &mut tried);
        let n = play.count_ones();
        let beside = best_first(&tried).into_iter().map(|s| s.0).filter(|m| m & play == play && m.count_ones() == n + 1);
        let mut filled = play;
        let mut plays: Vec<u32> = beside.take(5 - n as usize).map(|m| { filled |= m; filled }).collect();
        try_all(&mut plays, &mut tried);
    }
    // the best play of each of the best few hands, with each card changed for each other (one that
    // breaks the hand isn't scored: `HandMasks::could_all_score`)
    let mut changed = vec![];
    for m in best_of_each(&tried, if kicked { STRONG_CHANGED_KICKED } else { STRONG_CHANGED }) {
        changed.extend(cards(m).flat_map(|i| cards(part & !m).map(move |k| m & !(1 << i) | 1 << k)));
    }
    try_all(&mut changed, &mut tried);
    if let Some(out) = scored {
        tried.sort_by_key(|s| s.0);
        *out = tried;
    }
    best
}

/// The play `m` of 4 or 5 cards with cards of the same ranks (from `part`) in as many suits as they
/// can hold, `m` itself where its own cards hold as many: what one card changed at a time doesn't
/// reach (a joker that wants every suit). A Stone card stays: it has no rank to match.
fn in_more_suits(hand: &[Card], part: u32, m: u32, smeared: bool) -> u32 {
    let own: Vec<usize> = (0..MASK_MAX.min(hand.len())).filter(|&i| m & (1 << i) != 0).collect();
    if own.len() < 4 {
        return m;
    }
    // for each suit, the place it's played in and the card it's played as (a matching of suits
    // to places: first the places' own cards alone, then with the others)
    let of = |s: Suit, i: usize, k: usize| part & (1 << k) != 0 && !hand[i].is_stone() && hand[k].rank == hand[i].rank && hand::is_suit(&hand[k], s, false, false, smeared);
    let its_own = |s: Suit, i: usize| of(s, i, i).then_some(i);
    let fits = |s: Suit, i: usize| its_own(s, i).or_else(|| (0..MASK_MAX.min(hand.len())).find(|&k| m & (1 << k) == 0 && of(s, i, k)));
    fn place(s: usize, own: &[usize], fits: &dyn Fn(Suit, usize) -> Option<usize>, at: &mut [Option<usize>], seen: &mut u32) -> bool {
        // (a place no suit needs yet first: a card already where it's wanted stays)
        for free in [true, false] {
            for (p, &i) in own.iter().enumerate() {
                if at[p].is_none() == free && *seen & (1 << p) == 0 && fits(Suit::ALL[s], i).is_some() {
                    *seen |= 1 << p;
                    if at[p].is_none_or(|t| place(t, own, fits, at, seen)) {
                        at[p] = Some(s);
                        return true;
                    }
                }
            }
        }
        false
    }
    let mut at = vec![None; own.len()];
    for s in 0..Suit::ALL.len() {
        place(s, &own, &its_own, &mut at, &mut 0);
    }
    for s in 0..Suit::ALL.len() {
        if !at.contains(&Some(s)) {
            place(s, &own, &fits, &mut at, &mut 0);
        }
    }
    let new = own.iter().zip(&at).fold(0u32, |new, (&i, s)| new | 1 << s.and_then(|s| fits(Suit::ALL[s], i)).unwrap_or(i));
    // (a Wild card taken for two places)
    if new.count_ones() == m.count_ones() { new } else { m }
}

/// The better of two searches' best plays of one hand: the higher floor, the earlier mask on a tie
fn better_of(x: Option<(Play, bool)>, y: Option<(Play, bool)>) -> Option<(Play, bool)> {
    match (x, y) {
        (Some(x), Some(y)) => {
            let surest = x.0.surest.max(y.0.surest);
            let mask = |p: &Play| p.cards.iter().fold(0u32, |m, &i| m | 1 << i);
            let (mut p, asked) = if y.0.floor > x.0.floor || (y.0.floor == x.0.floor && mask(&y.0) < mask(&x.0)) { y } else { x };
            p.surest = surest;
            Some((p, asked))
        }
        (x, y) => x.or(y),
    }
}

/// How many of each hand `strong_plays` gives: Full Houses of this many best Three of a Kinds (each
/// with every pair), the best straights. Budgets, not findings (the register).
const STRONG_TRIPS: usize = 3;
const STRONG_STRAIGHTS: usize = 10;

/// The strongest few plays of each poker hand the cards of `part` make (masks): of each rank its
/// best 1 to 5 cards, every Two Pair, Full Houses of the best ranks, each suit's best flush and its
/// best that starts at each card, the best straights, and the same within a suit (straight flushes, flush houses, flush fives), by
/// the game's hand rules on this board (Four Fingers, Shortcut, Smeared Joker, Wild cards); each
/// also topped up with Stone cards. The best cards are those that score most played alone with
/// the others held, on a Flush's Chips and Mult (the engine's score, so what a joker, an
/// enhancement or holding the card does counts), or as if the boss were off where it scores no
/// single card. With `kicked` (kickers
/// matter), each also filled up to 5 with the cards least worth keeping (Splash: the best), and
/// with every card outside one, two or three suits where those fit (cards held all of some suits).
fn strong_plays(b: &Board, hand: &[Card], part: u32, kicked: bool) -> Vec<u32> {
    let f = b.rule_flags();
    let idx: Vec<usize> = (0..hand.len().min(MASK_MAX)).filter(|i| part & (1 << i) != 0).collect();
    let worth = |b: &Board| {
        let scorer = Scorer::of(b);
        let mut worth = [0.0f64; MASK_MAX];
        let mut held: Vec<Card> = Vec::with_capacity(idx.len());
        for &i in &idx {
            held.clear();
            held.extend(idx.iter().filter(|&&k| k != i).map(|&k| hand[k]));
            let played = [hand[i]];
            // (on a Flush's Chips and Mult: a Glass card's ×2 is worth little on a High Card's)
            let info = hand::HandInfo { hand: HandType::Flush, ..hand::detect(&played, f) };
            worth[i] = scorer.score(b, &played, &held, info).score;
        }
        worth
    };
    let mut alone = worth(b);
    if alone.iter().all(|&x| x <= 0.0) {
        // The Psychic, The Eye, The Mouth
        let mut off = b.clone();
        off.blind.disabled = true;
        alone = worth(&off);
    }
    let mut order = idx.clone();
    order.sort_by(|&x, &y| alone[y].total_cmp(&alone[x]).then(hand[y].own_chips().total_cmp(&hand[x].own_chips())).then(x.cmp(&y)));
    let (mut stones, rest): (Vec<usize>, Vec<usize>) = order.iter().copied().partition(|&i| hand[i].is_stone());
    stones.truncate(5);
    let need = if f.four_fingers { 4 } else { 5 };
    let runs = straight_runs(need, f.shortcut);
    let mask = |v: &[usize]| v.iter().fold(0u32, |m, &i| m | 1 << i);
    let mut out: Vec<u32> = vec![];
    // the plays of `cards` (best first by `worth`) of at least `least` cards
    let plays = |cards: &[usize], least: usize, worth: &[f64; MASK_MAX], out: &mut Vec<u32>| {
        let sum = |v: &[usize]| v.iter().map(|&i| worth[i]).sum::<f64>();
        let mut ranks: [Vec<usize>; 15] = Default::default();
        for &i in cards {
            ranks[(hand[i].rank.0 as usize).min(14)].push(i);
        }
        for g in &ranks {
            out.extend((least..=g.len().min(5)).map(|k| mask(&g[..k])));
        }
        // the ranks with `k` cards or more, by their best `k`
        let sets = |k: usize| {
            let mut v: Vec<&Vec<usize>> = ranks.iter().filter(|g| g.len() >= k).collect();
            v.sort_by(|x, y| sum(&y[..k]).total_cmp(&sum(&x[..k])).then(x[0].cmp(&y[0])));
            v
        };
        let pairs = sets(2);
        if least <= 4 {
            for (k, x) in pairs.iter().enumerate() {
                out.extend(pairs.iter().skip(k + 1).map(|y| mask(&x[..2]) | mask(&y[..2])));
            }
        }
        for t in sets(3).into_iter().take(STRONG_TRIPS) {
            out.extend(pairs.iter().filter(|p| p[0] != t[0]).map(|p| mask(&t[..3]) | mask(&p[..2])));
        }
        let mut straights: Vec<(f64, u32)> = runs
            .iter()
            .filter_map(|run| run.iter().map(|&r| ranks[if r == 1 { 14 } else { r as usize }].first().copied()).collect::<Option<Vec<usize>>>())
            .map(|v| (sum(&v), mask(&v)))
            .collect();
        straights.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
        out.extend(straights.iter().take(STRONG_STRAIGHTS).map(|s| s.1));
    };
    plays(&rest, 1, &alone, &mut out);
    for s in Suit::ALL {
        let suited: Vec<usize> = rest.iter().copied().filter(|&i| hand::is_suit(&hand[i], s, false, true, f.smeared)).collect();
        if suited.len() >= need {
            out.push(mask(&suited[..need]));
            out.push(mask(&suited[..suited.len().min(5)]));
            plays(&suited, need, &alone, &mut out);
            // the best flush that starts at each card, as what scores first can count for more (a
            // King before the Aces: Photograph with Hanging Chad; the engine doesn't try him first
            // in a play that holds them, design.md gap 19: with that mended, look if these are needed)
            out.extend(suited.iter().filter_map(|&i| {
                let after: Vec<usize> = suited.iter().copied().filter(|&k| k > i).take(4).collect();
                (after.len() + 1 >= need).then(|| mask(&after) | 1 << i)
            }));
        }
        // a Flush holding a Pair or Three of a Kind (a joker that wants one: `contains`)
        for k in [2, 3] {
            let of = |i: usize| suited.iter().copied().filter(move |&x| hand[x].rank == hand[i].rank);
            if suited.len() >= need && let Some(&i) = suited.iter().find(|&&i| of(i).count() >= k) {
                let same: Vec<usize> = of(i).take(k).collect();
                let others = suited.iter().copied().filter(|x| !same.contains(x)).take(5 - k);
                out.push(same.iter().copied().chain(others).fold(0, |m, i| m | 1 << i));
            }
        }
        // Four Fingers: one card of the 5 may be off the suit or off the run, so the plays of
        // every card, the suit's first, a run of 4 with the suit's best card beside it
        if f.four_fingers && suited.len() >= need {
            let most = alone.iter().sum::<f64>() + 1.0;
            let mut first = alone;
            suited.iter().for_each(|&i| first[i] += most);
            let off = rest.iter().copied().filter(|i| !suited.contains(i));
            let mut fit = vec![];
            plays(&suited.iter().copied().chain(off).collect::<Vec<usize>>(), need, &first, &mut fit);
            out.extend(fit.iter().map(|&m| if m.count_ones() == 4 { suited.iter().find(|&&i| m & (1 << i) == 0).map_or(m, |&i| m | 1 << i) } else { m }));
            out.extend(fit);
        }
    }
    let room = |m: u32| 5usize.saturating_sub(m.count_ones() as usize);
    if !stones.is_empty() {
        let topped: Vec<u32> = out.iter().map(|&m| m | mask(&stones[..room(m).min(stones.len())])).collect();
        out.extend(topped);
        out.extend((1..=stones.len()).map(|k| mask(&stones[..k])));
    }
    if kicked {
        let order_all = order.clone();
        let mut low = idx;
        if f.splash { low = order } else { junk_order(hand, &mut low) }
        let mut filled: Vec<u32> = out.iter().map(|&m| low.iter().filter(|&&i| m & (1 << i) == 0).take(room(m)).fold(m, |m, &i| m | 1 << i)).collect();
        for keep in 1..15u32 {
            let of = |i: usize| Suit::ALL.iter().enumerate().any(|(k, &s)| keep & (1 << k) != 0 && hand::is_suit(&hand[i], s, false, true, f.smeared));
            let outside: Vec<usize> = order_all.iter().copied().filter(|&i| !of(i)).collect();
            if outside.is_empty() || outside.len() > 5 {
                continue;
            }
            // the plays of every card, those outside first: a Pair of them leaves the most room
            let most = alone.iter().sum::<f64>() + 1.0;
            let mut first = alone;
            outside.iter().for_each(|&i| first[i] += most);
            let mut fit = vec![0];
            let inside = rest.iter().copied().filter(|&i| of(i));
            plays(&outside.iter().copied().filter(|&i| !hand[i].is_stone()).chain(inside).collect::<Vec<usize>>(), 1, &first, &mut fit);
            let gone = mask(&outside);
            filled.extend(out.iter().chain(&fit).map(|m| m | gone).filter(|m| m.count_ones() <= 5));
        }
        out.extend(filled);
    }
    out
}

/// Precomputed bitmasks over a hand's first `n` (up to `MASK_MAX`) cards for `best_play_among`:
/// enables O(1) bitwise `could_all_score`, branch-free card ordering (`xmult_mask`), and hands told
/// without copying their cards (`hand::HandCards`)
struct HandMasks {
    cards: hand::HandCards,
    /// the cards played last, for their ×Mult (`arrange`)
    xmult_mask: u32,
}

impl HandMasks {
    #[inline]
    fn of(hand: &[Card], n: usize, flags: hand::RuleFlags) -> Self {
        let xmult = |c: &Card| !c.face_down && (c.enhancement == Some(Enhancement::Glass) || c.edition == Some(Edition::Polychrome));
        let xmult_mask = hand[..n].iter().enumerate().fold(0, |m, (i, c)| m | u32::from(xmult(c)) << i);
        HandMasks { cards: hand::HandCards::of(&hand[..n], flags), xmult_mask }
    }

    #[inline]
    fn could_all_score(&self, mask: u32, flags: hand::RuleFlags) -> bool {
        if flags.splash {
            return true;
        }
        let m = mask & !self.cards.stones;
        let k = m.count_ones();
        if k <= 1 {
            return true;
        }
        // the cards of the first one's rank, and the rest: none, or all of one rank too
        let one = m & self.cards.alike(m.trailing_zeros() as usize);
        let rest = m & !one;
        let alike = || rest == 0 || rest & !self.cards.alike(rest.trailing_zeros() as usize) == 0;
        match k {
            2 | 3 => rest == 0,
            4 if !flags.four_fingers => rest == 0 || (one.count_ones() == 2 && alike()),
            5 if !flags.four_fingers => {
                rest == 0
                    || (matches!(one.count_ones(), 2 | 3) && alike())
                    || self.cards.suits.iter().any(|&s| m & s == m)
                    || {
                        let ranks = self.cards.ranks(m);
                        ranks.count_ones() == 5 && (flags.shortcut || ranks == 0x403c || (ranks >> ranks.trailing_zeros()) == 0x1f)
                    }
            }
            _ => true,
        }
    }

    /// The plays of 1 to 5 of the cards `part` that `could_all_score` lets through, ascending, made from
    /// the ranks and suits rather than by trying every subset, with every play of `also` cards; none
    /// under a rule that lets more hands through than these (Splash, Four Fingers, Shortcut)
    fn all_could_score(&self, part: u32, flags: hand::RuleFlags, also: Option<usize>, out: &mut Vec<u32>) -> bool {
        if flags.splash || flags.four_fingers || flags.shortcut {
            return false;
        }
        out.clear();
        let stones = part & self.cards.stones;
        // each rank's cards in the part (a rank's first card tells it)
        let (mut ranks, mut n) = ([0u32; MASK_MAX], 0);
        // the lowest card of each rank from Ace to Ace (the Ace at 1 too)
        let mut by_rank = [0u32; 15];
        let mut rest = part & !stones;
        while rest != 0 {
            let i = rest.trailing_zeros() as usize;
            let same = self.cards.alike(i) & rest;
            (ranks[n], n) = (same, n + 1);
            by_rank[self.cards.ranks(1 << i).trailing_zeros() as usize % 15] = same;
            rest &= !same;
        }
        let ranks = &ranks[..n];
        for (k, &r) in ranks.iter().enumerate() {
            each_of(r, 1, |m| out.push(m));
            let c = r.count_ones();
            if c < 2 {
                continue;
            }
            for size in 2..=c.min(5) {
                each_of(r, size, |m| out.push(m));
            }
            for &q in &ranks[k + 1..] {
                let d = q.count_ones();
                if d < 2 {
                    continue;
                }
                each_of(r, 2, |x| each_of(q, 2, |y| out.push(x | y)));
                each_of(r, 3, |x| each_of(q, 2, |y| out.push(x | y)));
                each_of(r, 2, |x| each_of(q, 3, |y| out.push(x | y)));
            }
        }
        if part.count_ones() >= 5 {
            for &s in &self.cards.suits {
                each_of(s & part, 5, |m| out.push(m));
            }
            by_rank[1] = by_rank[14];
            for run in by_rank[1..].windows(5).filter(|r| r.iter().all(|&m| m != 0)) {
                each_of(run[0], 1, |a| each_of(run[1], 1, |b| each_of(run[2], 1, |c| each_of(run[3], 1, |d| each_of(run[4], 1, |e| out.push(a | b | c | d | e))))));
            }
        }
        if stones != 0 {
            // (and Stone cards beside any of them, or alone)
            let alone = out.len();
            for k in 0..=alone {
                let m = if k < alone { out[k] } else { 0 };
                for size in 1..=(5 - m.count_ones()).min(stones.count_ones()) {
                    each_of(stones, size, |x| out.push(m | x));
                }
            }
        }
        if let Some(k) = also {
            each_of(part, k as u32, |m| out.push(m));
        }
        out.sort_unstable();
        out.dedup();
        true
    }
}

/// Each `k` of the cards `of` (masks)
#[inline(always)]
fn each_of(of: u32, k: u32, mut f: impl FnMut(u32)) {
    let c = of.count_ones();
    if c <= k {
        if c == k {
            f(of);
        }
        return;
    }
    if k == 1 {
        let mut rest = of;
        while rest != 0 {
            f(rest & rest.wrapping_neg());
            rest &= rest - 1;
        }
        return;
    }
    let mut m = 0u32;
    loop {
        m = m.wrapping_sub(of) & of;
        if m == 0 {
            return;
        }
        if m.count_ones() == k {
            f(m);
        }
    }
}

/// `best_play_of`, searching only the plays `only` (masks, ascending) when given, and noting
/// every play it scores in `scored` (its mask, hand, and chips and Mult with every roll failing,
/// before the deck balances them: `Outcome::unbalanced`; and its floor)
fn best_play_among(b: &Board, hand: &[Card], part: u32, prefilter: bool, only: Option<&[u32]>, scored: Option<&mut Vec<Scored>>, keep_all_scored: bool) -> Option<(Play, bool)> {
    let rule = if only.is_none() { exact_kickers(b, hand, prefilter && !keep_all_scored) } else { None };
    let mut plays = HandPlays::of(b, std::rc::Rc::new(Scorer::of(b)), hand, part, prefilter, only, rule);
    let best = plays.best(b, hand, part, rule, scored);
    plays.give_back();
    best
}

/// The one length of play whose unscored cards can matter in `hand` on `b`, where a search needn't
/// score the others with theirs (`pruned`: its caller doesn't want every play scored). When the
/// only kicker-sensitive rule requires an exact played length (e.g., Square Joker's 4-card trigger,
/// without Four Fingers, Hook or Tooth):
/// - plays of size k != exact_len cannot trigger the exact-length rule, so unscored kickers
///   cannot beat their scoring core;
/// - plays of size k == exact_len when no held card affects score depend only on their scoring
///   core, so duplicate kicker completions of the same scoring core score identically.
fn exact_kickers(b: &Board, hand: &[Card], pruned: bool) -> Option<usize> {
    match score::kicker_rule(b) {
        score::KickerRule::ExactLen(len) if pruned && !b.rule_flags().four_fingers && score::hook_takes(b, hand.len().min(MASK_MAX)) == 0 => Some(len),
        _ => None,
    }
}

/// A play of a hand as the searches of its parts walk it (`HandPlays`)
#[derive(Clone, Copy)]
pub(crate) struct HandPlay {
    mask: u32,
    /// its cards' places in the order to play them (`arrange`): the first `len`
    at: [u8; 5],
    len: u8,
    /// whether its cards could all score, read only where a search leaves out some that can't
    could: bool,
    info: hand::HandInfo,
    /// the cards of it that score, by their places in the hand
    core: u32,
    /// the first play it scores the same as with the same held cards read (its place among them;
    /// its own: none before it): one of the same scoring cards and hand, where the others only
    /// leave the hand (`score::counts_played`)
    like: u32,
    /// the first of the floors scored for it (`HandPlays::floors`), where it is that first play
    floors: u32,
}

/// The plays a hand's searches try, by ascending mask, each put in order and its hand detected
/// once for every part of the hand it's in, with what scoring them reads of the board made once
struct HandPlays {
    scorer: std::rc::Rc<Scorer>,
    plays: Vec<HandPlay>,
    /// the rule they were left out by (`exact_kickers`)
    rule: Option<usize>,
    /// whether plays with cards that don't score are tried
    kickers: bool,
    /// whether a score can read the cards held (`reads_held`)
    reads_held: bool,
    /// which of the hand's cards a score reads where held; none where it may read more than this
    /// tells (`HeldReads::of`, The Hook's discard)
    reads: Option<score::HeldReads>,
    /// the floors scored so far (`HandPlay::floors`)
    floors: Vec<SeenFloor>,
    /// what each card of the hand adds to a play, once one is scored; none where that can't be told
    cards: std::cell::OnceCell<Option<Cards>>,
}

thread_local! {
    /// `HandPlays::plays` buffers reused from one hand to the next
    static SPARE_PLAYS: std::cell::RefCell<Vec<(Vec<HandPlay>, Vec<SeenFloor>)>> = const { std::cell::RefCell::new(Vec::new()) };
    /// and `HandMasks::all_could_score`'s
    static SPARE_MASKS: std::cell::Cell<Vec<u32>> = const { std::cell::Cell::new(Vec::new()) };
}

fn spare_plays() -> (Vec<HandPlay>, Vec<SeenFloor>) {
    SPARE_PLAYS.with(|v| v.borrow_mut().pop()).unwrap_or_default()
}

/// Which of the cards of `hand` a score on `b` reads where held (`HandPlays::reads`)
fn held_reads(b: &Board, hand: &[Card]) -> Option<score::HeldReads> {
    if score::hook_takes(b, hand.len()) > 0 { None } else { score::HeldReads::of(b, &[], hand) }
}

/// Whether a score on `b` can read which of `hand` (a search's: up to `MASK_MAX` cards) are held: a
/// held card's effect, the press-play step's discard, or one face down
fn reads_held(b: &Board, hand: &[Card]) -> bool {
    score::hook_takes(b, hand.len()) > 0 || score::held_read(b, hand) || hand.iter().any(|c| c.face_down)
}

impl HandPlays {
    /// The plays of 1 to 5 of the cards `part` (or those of them in `only`, ascending) that a search
    /// by `rule` tries; `prefilter`: skip those `could_all_score` rules out before detecting them
    /// (`scorer`: `b`'s)
    fn of(b: &Board, scorer: std::rc::Rc<Scorer>, hand: &[Card], part: u32, prefilter: bool, only: Option<&[u32]>, rule: Option<usize>) -> HandPlays {
        let n = hand.len().min(MASK_MAX);
        let meta = scorer.meta;
        let hm = HandMasks::of(hand, n, meta.flags);
        let kicker = score::kicker_rule(b);
        let kickers = kicker != score::KickerRule::None;
        // whether a later search may leave out plays this one keeps (`exact_kickers`)
        let narrows = rule.is_none() && matches!(kicker, score::KickerRule::ExactLen(_));
        let (plays, floors) = spare_plays();
        let mut all = HandPlays { scorer, plays, rule, kickers, reads_held: reads_held(b, &hand[..n]), reads: held_reads(b, &hand[..n]), floors, cards: Default::default() };
        // the first play of each scoring cards and hand, by a few bits of those cards (two that
        // meet there: the later one shares with none before it)
        let mut first = [ALONE; 256];
        let shares = kickers && all.reads.is_some() && !score::counts_played(b);
        // the same for every board that reads the hand's cards so
        let known = (only.is_none() && n > 5 && part == first_cards(n)).then(|| crate::progress::decisions(|d| d.plays.clone())).flatten().map(|known| {
            let key = crate::known::key(|k| {
                k.cards(&hand[..n]);
                k.word(meta.flags.bits() | (kickers as u64) << 8 | (narrows as u64) << 9 | (prefilter as u64) << 10 | (shares as u64) << 11 | rule.map_or(0xff, |r| r as u64) << 16);
            });
            (known, key)
        });
        if let Some(plays) = known.as_ref().and_then(|(known, key)| known.get(*key)) {
            all.plays.extend_from_slice(&plays);
            return all;
        }
        // every play within the part (or of `only`, or where only those whose cards all score are
        // tried, the ones that could), in increasing order of its mask
        let mut mask = 0u32;
        let mut some = SPARE_MASKS.take();
        let direct = only.is_none() && (!kickers || rule.is_some()) && hm.all_could_score(part, meta.flags, rule, &mut some);
        let mut only = if direct { Some(some.iter()) } else { only.map(|o| o.iter()) };
        loop {
            mask = match only.as_mut() {
                Some(o) => match o.next() {
                    Some(&m) => m,
                    None => break,
                },
                None => mask.wrapping_sub(part) & part,
            };
            if mask == 0 {
                break;
            }
            let k = mask.count_ones() as usize;
            if k > 5 {
                continue;
            }
            let scoring_only = !kickers || rule.is_some_and(|len| k != len);
            let could = direct || !(prefilter && (scoring_only || narrows)) || hm.could_all_score(mask, meta.flags);
            if scoring_only && !could {
                continue;
            }
            // in `arrange` order (non-xmult ascending, then xmult ascending) with zero sorting
            let (mut at, mut len) = ([0u8; 5], 0usize);
            for mut some in [mask & !hm.xmult_mask, mask & hm.xmult_mask] {
                while some != 0 {
                    let i = some.trailing_zeros() as usize;
                    at[len] = i as u8;
                    len += 1;
                    some &= some - 1;
                }
            }
            // the hand depends only on the cards played (and the rules), not on the cards held
            let own = all.plays.len() as u32;
            let (kind, contains, core) = hm.cards.detect(mask, hm.xmult_mask, meta.flags);
            let scoring_mask = if core == mask { (1 << len) - 1 } else { (0..len).fold(0, |m, k| m | (core >> at[k] & 1) << k) };
            let mut play = HandPlay { mask, at, len: len as u8, could, info: hand::HandInfo { hand: kind, contains, scoring_mask }, core, like: own, floors: ALONE };
            if scoring_only && !play.all_score(rule) {
                continue;
            }
            if shares {
                let core = play.core;
                let place = &mut first[(core.wrapping_mul(0x9e37_79b1) >> 24) as usize];
                match all.plays.get(*place as usize) {
                    Some(p) if p.core == core && (p.info.hand, p.info.contains) == (play.info.hand, play.info.contains) => play.like = *place,
                    Some(_) => {}
                    None => *place = own,
                }
            }
            all.plays.push(play);
        }
        SPARE_MASKS.set(some);
        if let Some((known, key)) = known {
            known.keep(key, all.plays.clone().into());
        }
        all
    }

    /// The best of the plays within `part` that a search by `rule` tries, and whether its floor asked
    /// for a roll (`best_play_among`)
    fn best(&mut self, b: &Board, hand: &[Card], part: u32, rule: Option<usize>, mut scored: Option<&mut Vec<Scored>>) -> Option<(Play, bool)> {
        let n = hand.len().min(MASK_MAX);
        debug_assert!(self.rule.is_none() || self.rule == rule, "a search of plays another rule left out");
        // plays that rule leaves out, where they were kept for one that doesn't
        let narrower = rule != self.rule;
        let exact_dedup = rule.is_some() && !score::held_read(b, &hand[..n]);
        let mut seen_exact: Vec<u32> = Vec::new();
        // (the best play's place among them, hand, floor and what it surely scores, and whether it asked)
        let mut best: Option<(usize, HandType, f64, f64, bool)> = None;
        let mut surest = f64::NEG_INFINITY;
        for k in 0..self.plays.len() {
            let p = self.plays[k];
            if p.mask & !part != 0 {
                continue;
            }
            let len = p.len as usize;
            if narrower && (!self.kickers || rule.is_some_and(|l| l != len)) && !(p.could && p.all_score(rule)) {
                continue;
            }
            if exact_dedup && rule == Some(len) && p.info.scoring_len() < len {
                let core = p.core;
                if seen_exact.contains(&core) {
                    continue;
                }
                if seen_exact.len() < 64 {
                    seen_exact.push(core);
                }
            }
            let held_mask = part & !p.mask;
            let left = self.reads.as_ref().map_or((held_mask as u64, true), |r| r.among(held_mask as u64));
            let mut at = self.plays[p.like as usize].floors;
            while let Some(f) = self.floors.get(at as usize) {
                // the cards read the same, or where that isn't told, a floor scored with these cards
                // held or more, none of them taking part
                if if self.reads.is_some() { f.left == left } else { left.0 & !f.left.0 == 0 } {
                    break;
                }
                at = f.next;
            }
            if at == ALONE {
                let kept = if self.reads_held { held_mask } else { 0 };
                let cards = self.cards.get_or_init(|| self.scorer.cards(b, &hand[..n]));
                let o = cards.as_ref().and_then(|c| self.scorer.score_of(b, hand, c, &p.at[..len], kept, p.info)).unwrap_or_else(|| {
                    let played: Vec<Card> = p.at[..len].iter().map(|&i| hand[i as usize]).collect();
                    let held: Vec<Card> = places(kept as u64).map(|i| hand[i]).collect();
                    self.scorer.score_apart(b, &played, &held, p.info)
                });
                // (where the cards read aren't told, the first one no held card took part in: under The
                // Hook the order the jokers are put in reads the cards held)
                let next = self.plays[p.like as usize].floors;
                at = self.floors.len() as u32;
                if self.reads.is_some() || next == ALONE && !o.held_used {
                    self.plays[p.like as usize].floors = at;
                }
                self.floors.push(SeenFloor { left, next, score: o.score, sure: o.sure, hand: o.hand, asked: o.asked, parts: o.unbalanced });
            }
            let f = self.floors[at as usize];
            if let Some(v) = scored.as_deref_mut() {
                v.push((p.mask, f.hand, f.parts.0, f.parts.1, f.score, f.sure, at));
            }
            surest = surest.max(f.sure);
            if best.is_none_or(|x| f.score > x.2) {
                best = Some((k, f.hand, f.score, f.sure, f.asked));
            }
        }
        best.map(|(k, hand, floor, sure, asked)| {
            let p = &self.plays[k];
            (Play { cards: p.at[..p.len as usize].iter().map(|&i| i as usize).collect(), hand, floor, sure, surest, mean: floor }, asked)
        })
    }

    /// The plays of the hand `cards`, those at `free` (ascending) of the hand these are the plays of
    fn within(&self, b: &Board, free: &[usize], cards: &[Card]) -> HandPlays {
        let part = free.iter().fold(0u32, |m, &i| m | 1 << i);
        // each place in the hand's as one of `cards`
        let mut to = [0u8; MASK_MAX];
        free.iter().enumerate().for_each(|(k, &i)| to[i] = k as u8);
        let moved = |mut m: u32| {
            let mut out = 0u32;
            while m != 0 {
                out |= 1 << to[m.trailing_zeros() as usize];
                m &= m - 1;
            }
            out
        };
        let (plays, floors) = spare_plays();
        let mut all = HandPlays { scorer: self.scorer.clone(), plays, rule: self.rule, kickers: self.kickers, reads_held: reads_held(b, cards), reads: held_reads(b, cards), floors, cards: Default::default() };
        // where the first of the plays each scores the same as went
        let mut went = vec![ALONE; self.plays.len()];
        for p in self.plays.iter().filter(|p| p.mask & !part == 0) {
            let own = all.plays.len() as u32;
            let like = &mut went[p.like as usize];
            if *like == ALONE {
                *like = own;
            }
            all.plays.push(HandPlay { mask: moved(p.mask), core: moved(p.core), at: std::array::from_fn(|k| if k < p.len as usize { to[p.at[k] as usize] } else { 0 }), like: *like, floors: ALONE, ..*p });
        }
        // the floors found, those on cards read that stayed in the hand (none where the cards read
        // aren't told)
        let told = self.reads.is_some() && all.reads.is_some();
        for (p, &like) in self.plays.iter().zip(&went).filter(|(_, l)| told && **l != ALONE) {
            let mut at = p.floors;
            while let Some(f) = self.floors.get(at as usize) {
                at = f.next;
                let kept = f.left.0 as u32 & part;
                if kept as u64 != f.left.0 {
                    continue;
                }
                let next = std::mem::replace(&mut all.plays[like as usize].floors, all.floors.len() as u32);
                all.floors.push(SeenFloor { left: (moved(kept) as u64, f.left.1), next, ..*f });
            }
        }
        all
    }

    /// Its buffer, for the next hand's plays
    fn give_back(self) {
        let (mut v, mut floors) = (self.plays, self.floors);
        v.clear();
        floors.clear();
        SPARE_PLAYS.with(|pool| {
            let mut pool = pool.borrow_mut();
            if pool.len() < 4 && v.capacity() <= 4096 {
                pool.push((v, floors));
            }
        });
    }
}

impl HandPlay {
    /// Whether every card of it scores, or a search by `rule` tries it as it holds a Flush
    fn all_score(&self, rule: Option<usize>) -> bool {
        self.info.scoring_len() == self.len as usize || rule.is_some() && self.info.contains(HandType::Flush)
    }
}

/// A play a search scored (`best_play_among`): its mask, hand, and chips and Mult with every
/// roll failing, before a deck balances them, its floor and what it surely scores (`Play::sure`), and
/// a number those scored as one share (`HandPlay::like`): what the hand does to the board too is the
/// same for each (`ALONE`: not told)
type Scored = (u32, HandType, f64, f64, f64, f64, u32);

/// No such play or floor (`HandPlay::floors`, `SeenFloor::next`, `Scored`)
const ALONE: u32 = u32::MAX;

/// A play's floor as it was scored (`HandPlays::floors`)
#[derive(Clone, Copy)]
struct SeenFloor {
    /// what was held of the cards a score reads (`HeldReads::among`); where that isn't told, every
    /// card held, none of them taking part: the same with any of them held
    left: score::HeldLeft,
    /// the next one of the same play
    next: u32,
    score: f64,
    sure: f64,
    hand: HandType,
    asked: bool,
    /// its chips and Mult before a deck balances them (`Outcome::unbalanced`)
    parts: (f64, f64),
}

/// The best plays of parts of one hand (a decision's: the hand each plan's dig leaves, the
/// cards a junk hand is made of), each part worked out once, each play's hand detected once
/// for every part it's in, and its floor scored once for every part it's in when no held card
/// takes part. The same results as `best_play` of the part's cards, but in a hand too big for
/// `tries_every`, where a part of more than `BIG_PART_MAX` is searched as a big one
/// (`best_play_strong`).
struct HandParts<'a> {
    b: &'a Board,
    hand: &'a [Card],
    /// the hand's plays, once a part was searched (none for a hand too big for `tries_every`)
    tried: std::cell::RefCell<Option<HandPlays>>,
    done: std::cell::RefCell<Vec<(u32, Option<Play>)>>,
    /// in a hand of more than `MASK_MAX` cards, each part's best play (`best_play` of its
    /// cards, searched once), by the places asked for
    big: std::cell::RefCell<Vec<(Vec<usize>, Option<Play>)>>,
    /// the whole hand's plays as its search scored them (`best_play_among`; a hand of up to
    /// `MASK_MAX` cards): their front (`front_of`) is where `playing_on`'s later hands start
    /// (up to `PARTS_MAX` cards)
    scored: std::cell::RefCell<Option<std::rc::Rc<Vec<Scored>>>>,
    /// whether `scored` was collected with exact-length kicker pruning (`shortlist()` is still
    /// exact, while `plays()` must return the full `plays_tried` set)
    scored_pruned: std::cell::Cell<bool>,
    /// the board each card's discard alone leaves, by card, when they're not all alike
    /// (`card_discards`)
    discards: std::cell::OnceCell<Option<Vec<Board>>>,
    /// the board's scorer, once anything is scored on it (`HandParts::scorer`)
    scorer: std::cell::OnceCell<std::rc::Rc<Scorer>>,
}

/// What a hand's searches found (`HandParts`), handed on to a later search of the same hand on
/// the same board (`HandParts::with`): `decide_unseen` values each draw's decision on the hand
/// and board it was decided on, whose parts that decision already searched
#[derive(Default)]
struct Searched {
    /// the hand searched
    hand: Vec<Card>,
    tried: Option<HandPlays>,
    done: Vec<(u32, Option<Play>)>,
    big: Vec<(Vec<usize>, Option<Play>)>,
    scored: Option<std::rc::Rc<Vec<Scored>>>,
    scored_pruned: bool,
    discards: std::cell::OnceCell<Option<Vec<Board>>>,
    scorer: std::cell::OnceCell<std::rc::Rc<Scorer>>,
}

/// The largest hand whose decision's own search seeds playing on's shortlist
/// (`HandParts::shortlist`); a bigger one's first later hand searches afresh: seeding it there
/// would move playing on's totals in the cases the shortlist misses (the register), unmeasured
/// on hands that big
const PARTS_MAX: usize = 12;

impl Drop for HandParts<'_> {
    fn drop(&mut self) {
        if let Some(plays) = self.tried.take() {
            plays.give_back();
        }
    }
}

impl<'a> HandParts<'a> {
    fn new(b: &'a Board, hand: &'a [Card]) -> Self {
        Self::with(b, hand, Searched::default())
    }

    /// `new`, knowing what an earlier search of the same hand on the same board found (`found`:
    /// its `searched`); the same results, as each is what that search would work out again. Of
    /// another hand nothing is kept (the board isn't checked: the caller's to keep the same)
    fn with(b: &'a Board, hand: &'a [Card], found: Searched) -> Self {
        let found = if found.hand.as_slice() == hand { found } else { Searched::default() };
        HandParts { b, hand, tried: found.tried.into(), done: found.done.into(), big: found.big.into(), scored: found.scored.into(), scored_pruned: found.scored_pruned.into(), discards: found.discards, scorer: found.scorer }
    }

    /// What scores hands on its board, one for all of a decision's
    fn scorer(&self) -> &std::rc::Rc<Scorer> {
        self.scorer.get_or_init(|| std::rc::Rc::new(Scorer::of(self.b)))
    }

    /// The parts of the hand `cards`, those of this one at `free` (in order) on the same board: what's
    /// known of the plays they make kept
    fn within<'c>(&self, free: &[usize], cards: &'c [Card]) -> HandParts<'c>
    where
        'a: 'c,
    {
        let tried = self.tried.borrow().as_ref().filter(|_| tries_every(self.b, self.hand.len())).map(|t| t.within(self.b, free, cards));
        HandParts::with(self.b, cards, Searched { hand: cards.to_vec(), tried, scorer: self.scorer().clone().into(), ..Default::default() })
    }

    /// What its searches found, to hand on (`with`)
    fn searched(mut self) -> Searched {
        let (discards, scorer) = (std::mem::take(&mut self.discards), std::mem::take(&mut self.scorer));
        Searched { hand: self.hand.to_vec(), tried: self.tried.take(), done: self.done.take(), big: self.big.take(), scored: self.scored.take(), scored_pruned: self.scored_pruned.get(), discards, scorer }
    }

    /// The board each card's discard alone leaves (the engine's step, `Board::discard`), by
    /// card; `None` when every card's leaves the same jokers, levels, deck size and money (no
    /// joker reads which card was thrown: Green Joker, Ramen, Yorick count any card alike)
    fn card_discards(&self) -> Option<&Vec<Board>> {
        self.discards
            .get_or_init(|| {
                if !score::discard_reads_cards(self.b, 1) {
                    return None;
                }
                let boards: Vec<Board> = self
                    .hand
                    .iter()
                    .map(|c| {
                        // the count of discards put back: the same for every card, it orders
                        // none of them
                        let mut a = self.b.clone();
                        let _ = a.discard(&[*c]);
                        a.discards_left = self.b.discards_left;
                        a.discards_used = self.b.discards_used;
                        a
                    })
                    .collect();
                let alike = |x: &Board, y: &Board| x.jokers == y.jokers && x.levels == y.levels && x.playing_cards == y.playing_cards && x.dollars == y.dollars;
                boards.iter().any(|x| !alike(x, &boards[0])).then_some(boards)
            })
            .as_ref()
    }

    /// The whole hand's unbeaten plays (`front_of`), once its best play was worked out: the
    /// shortlist `playing_on` starts from (none for a hand of more than `PARTS_MAX` cards)
    fn shortlist(&self) -> Option<Shortlist> {
        self.scored.borrow().as_ref().filter(|_| self.hand.len() <= PARTS_MAX && front_holds(self.b, self.hand)).map(|v| Shortlist { plays: front_of(v), stale: false })
    }

    /// The whole hand's plays as `best_play` tries them, with their floors (`plays_tried`): its
    /// search's, once the whole hand's best play was worked out without kicker pruning, else
    /// searched now
    fn plays(&self) -> std::rc::Rc<Vec<Scored>> {
        if !self.scored_pruned.get()
            && let Some(v) = self.scored.borrow().clone()
        {
            return v;
        }
        plays_tried(self.b, self.hand).into()
    }

    /// `best_play` of the cards at `idx` (indices into the hand, in order): the play's cards
    /// as indices into the hand
    fn best(&self, idx: &[usize]) -> Option<Play> {
        // (in order: a part searched by mask, as up to `MASK_MAX` cards are, comes out in the
        // hand's order, which is the order asked only then)
        debug_assert!(idx.windows(2).all(|w| w[0] < w[1]), "parts are asked in the hand's order: {idx:?}");
        let (b, hand) = (self.b, self.hand);
        if hand.len() > MASK_MAX {
            if let Some((_, p)) = self.big.borrow().iter().find(|e| e.0 == idx) {
                return p.clone();
            }
            let rest: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
            let p = best_play(b, &rest).map(|mut p| {
                p.cards = p.cards.iter().map(|&k| idx[k]).collect();
                p
            });
            self.big.borrow_mut().push((idx.to_vec(), p.clone()));
            return p;
        }
        self.best_in(idx.iter().fold(0, |m, &i| m | 1 << i))
    }

    /// `best` of the cards `part`, a bit for each place (of a hand of up to `MASK_MAX`)
    fn best_in(&self, part: u32) -> Option<Play> {
        let (b, hand) = (self.b, self.hand);
        if let Some((_, p)) = self.done.borrow().iter().find(|e| e.0 == part) {
            return p.clone();
        }
        // the whole hand's search notes its plays' chips and Mult for its front
        let whole = part.count_ones() as usize == hand.len();
        let keep_all_scored = whole && b.goals.is_some();
        let mut scored = Vec::new();
        let found = if !tries_every(b, hand.len()) && part.count_ones() as usize > BIG_PART_MAX {
            best_play_strong(b, hand, part, whole.then_some(&mut scored))
        } else if !tries_every(b, hand.len()) {
            best_play_among(b, hand, part, true, None, None, false)
        } else {
            let rule = exact_kickers(b, hand, !keep_all_scored);
            let mut tried = self.tried.borrow_mut();
            // the plays of the whole hand, whichever part is asked first (again where they were
            // found by a rule that leaves out some this search tries)
            if tried.as_ref().is_some_and(|t| t.rule.is_some() && t.rule != rule) {
                *tried = None;
            }
            let plays = tried.get_or_insert_with(|| HandPlays::of(b, self.scorer().clone(), hand, first_cards(hand.len()), true, None, rule));
            if whole {
                scored.reserve(plays.plays.len());
            }
            plays.best(b, hand, part, rule, whole.then_some(&mut scored))
        };
        if whole {
            *self.scored.borrow_mut() = Some(scored.into());
            self.scored_pruned.set(!keep_all_scored && matches!(score::kicker_rule(b), score::KickerRule::ExactLen(_)));
        }
        let p = found.map(|(mut p, rolled)| {
            // as `best_play_with`: a floor that rolled nothing (the part's other cards held) is
            // its average
            if rolled {
                let idx: Vec<usize> = places(part as u64).collect();
                let rest: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
                let rel: Vec<usize> = p.cards.iter().map(|c| idx.iter().position(|i| i == c).unwrap()).collect();
                p.mean = mean_scored(b, self.scorer(), &rest, &rel, p.floor);
            }
            p
        });
        self.done.borrow_mut().push((part, p.clone()));
        p
    }
}

/// A play of fewer than 5 cards topped up with junk from the hand, as a free discard (the
/// extra cards don't score, so they cycle out for new draws). Only when kickers can't
/// matter (no Half Joker, Square, Psychic, held-card jokers…), never cards worth holding
/// (Steel, Gold, seals, editions, the suit you hold most of, ranks that pair with another
/// held card, a card a blind ahead charges for playing: The Pillar), lowest first, and only
/// fillers that leave the score unchanged. None where no card is drawn for them (`score::fixed_draw`).
pub fn with_fillers(b: &Board, hand: &[Card], play: &[usize]) -> Vec<usize> {
    fillers_with(b, &Scorer::of(b), hand, play)
}

/// `with_fillers` (`scorer`: `b`'s)
fn fillers_with(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize]) -> Vec<usize> {
    let mut out = play.to_vec();
    if out.len() >= 5 || kickers_matter(b) || score::fixed_draw(b).is_some() {
        return out;
    }
    let held: Vec<usize> = (0..hand.len()).filter(|i| !out.contains(i)).collect();
    // (a Stone card has no suit or rank: card.lua `Card:is_suit`, `Card:get_id`)
    let suit_count = |s: Suit| held.iter().filter(|&&i| hand[i].suit == s && !hand[i].is_stone()).count();
    let flush_suit = Suit::ALL.into_iter().max_by_key(|&s| suit_count(s)).filter(|&s| suit_count(s) >= 3);
    let pairs = |i: usize| held.iter().any(|&k| k != i && hand[k].rank == hand[i].rank && !hand[k].is_stone());
    let mut junk: Vec<usize> = held
        .iter()
        .copied()
        .filter(|&i| {
            let c = &hand[i];
            // (and free where a blind ahead reads what was played: no cost there, The Pillar's
            // `RoundGoals::played_shift`)
            c.enhancement.is_none() && c.seal.is_none() && c.edition.is_none() && !c.debuff && Some(c.suit) != flush_suit && !pairs(i) && b.goals.as_ref().is_none_or(|g| g.played_shift(std::slice::from_ref(c)) >= 0.0)
        })
        .collect();
    junk.sort_by(|&a, &c| hand[a].rank.chips().total_cmp(&hand[c].rank.chips()));
    let score_of = |idx: &[usize]| {
        let played: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
        let held: Vec<Card> = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
        scorer.score(b, &played, &held, scorer.detect(&played)).score
    };
    let base = score_of(&out);
    for i in junk {
        if out.len() >= 5 {
            break;
        }
        let mut with = out.clone();
        with.push(i);
        if (score_of(&with) - base).abs() < 1e-6 {
            out = with;
        }
    }
    out
}

/// A first move in a round, for the look-ahead in "Best play".
#[derive(Debug, Clone, PartialEq)]
pub enum Move {
    Play(Vec<usize>),
    Discard(Vec<usize>),
}

/// Every play of 1 to 5 cards, each in the order to play it, face-down cards included: a play
/// holding one is valued over what the card could be, drawn anew in every simulated round
/// (`deal_hidden`), so a play that rests on what the sorts pin (the suit for a Flush) comes out
/// sure and one that hopes for a rank is averaged. Of the first `ALL_MOVES_MAX` cards: a bigger
/// hand's moves are `big_hand_moves`.
pub fn all_plays(hand: &[Card]) -> Vec<Move> {
    let n = hand.len().min(ALL_MOVES_MAX);
    (1u32..(1 << n))
        .filter(|m| m.count_ones() <= 5)
        .map(|m| {
            let mut idx: Vec<usize> = (0..n).filter(|i| m & (1 << i) != 0).collect();
            arrange(hand, &mut idx);
            Move::Play(idx)
        })
        .collect()
}

/// Whether every card in `hand` is face down (and there is one): The House's first hand, The
/// Mark with Pareidolia, or by chance The Wheel or The Fish (blind.lua `Blind:stay_flipped`). The game still allows a play (and
/// a discard) of them, blind.
pub fn all_face_down(hand: &[Card]) -> bool {
    !hand.is_empty() && hand.iter().all(|c| c.face_down)
}

/// Every discard of 1 to 5 cards from the hand (none without a discard left), for screening
/// all of them instead of guessing which are worth simulating. Of the first `ALL_MOVES_MAX`
/// cards, as `all_plays`.
pub fn all_discards(hand: &[Card], discards: i64) -> Vec<Move> {
    if discards <= 0 {
        return vec![];
    }
    let n = hand.len().min(ALL_MOVES_MAX);
    (1u32..(1 << n)).filter(|m| m.count_ones() <= 5).map(|m| Move::Discard((0..n).filter(|i| m & (1 << i) != 0).collect())).collect()
}

/// One simulated round after a first move. `won` is 0 or 1; hands left over and planets count
/// only in a won round.
#[derive(Debug, Clone, Copy, Default)]
pub struct Outcome {
    pub won: f64,
    pub total: f64,
    /// Hands left over in a won round (each pays `RoundGoals::per_hand` at the cash-out)
    pub spare: f64,
    /// Discards left over in a won round (each pays `RoundGoals::per_discard` at the cash-out:
    /// Green Deck's)
    pub spare_discards: f64,
    pub cash: f64,
    pub planets: f64,
    /// The first hand played for points after a discard (not a junk hand played to dig)
    pub next: Option<(HandType, f64)>,
    /// The most a card drawn this round adds (`RoundGoals::seen`)
    pub seen: f64,
    /// The hand played last in a won round: a Blue Seal's planet is that hand's
    /// (card.lua Card:get_end_of_round_effect, G.GAME.last_hand_played)
    pub last: Option<HandType>,
    /// What the round's hands and discards changed on the jokers, in the round's value
    /// (`RoundGoals::grown`)
    pub grown: Grown,
}

/// What a round's hands and discards changed on the jokers its goals count, in two parts that
/// add up over a round's steps (`RoundGoals::grown`) and combine in its value
/// (`RoundGoals::value`): `long`, the log of the factor they leave the run's value by Ante 8 at
/// (each joker's own factor, multiplied: `JokerWorth::of`), and `ahead`, the shift they give the
/// log-odds of getting through this ante's blinds still ahead (each joker's, added: odds
/// multiply, so the chance stays between none and a sure pass); and `used`, apart from the
/// jokers', what the consumables used leave the run by their deck changes (`RoundGoals::used`), a
/// log like `long`
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Grown {
    pub long: f64,
    pub ahead: f64,
    pub used: f64,
}

impl std::ops::Add for Grown {
    type Output = Grown;
    fn add(self, o: Grown) -> Grown {
        Grown { long: self.long + o.long, ahead: self.ahead + o.ahead, used: self.used + o.used }
    }
}

impl std::ops::Sub for Grown {
    type Output = Grown;
    fn sub(self, o: Grown) -> Grown {
        Grown { long: self.long - o.long, ahead: self.ahead - o.ahead, used: self.used - o.used }
    }
}

impl std::ops::AddAssign for Grown {
    fn add_assign(&mut self, o: Grown) {
        *self = *self + o;
    }
}

/// The log-odds of chance `p` (`ln(p / (1 − p))`), for a chance measured on `n` runs or rounds:
/// none and all are taken half a run in, so a shift stays finite and a measured chance of none
/// or all isn't taken as certain
pub fn log_odds(p: f64, n: usize) -> f64 {
    let e = 0.5 / n.max(1) as f64;
    let p = p.clamp(e, 1.0 - e);
    (p / (1.0 - p)).ln()
}

/// The chance at log-odds `x` (`log_odds`' inverse)
pub fn chance_at(x: f64) -> f64 {
    1.0 / (1.0 + (-x).exp())
}

/// The chance at log-odds `base` shifted by `by` against shifted by `from` (between none and
/// what a sure pass gives): what a goal's shifts in the blinds still ahead multiply a round by
/// (`RoundGoals::value`, `value::Ahead::share`)
pub fn chance_ratio(base: f64, by: f64, from: f64) -> f64 {
    if by == from {
        return 1.0;
    }
    chance_at(base + by) / chance_at(base + from)
}

/// The rounds numbered `range` after `first` (round i always draws the same cards, whatever
/// the move, so moves compare on the same draws and more rounds can be added later).
pub fn outcomes_after(b: &Board, start: &RoundStart, first: &Move, range: std::ops::Range<usize>, seed: u64, uses: &[Use]) -> Vec<Outcome> {
    let b: &Board = &before_move(b, start, first);
    range.map(|i| round_after(b, start, Some(first), i, seed, uses, false).0).collect()
}

/// `outcomes_after` with the simulated player making the first move too: the round as the player
/// plays it from `start` on the same draws (round i as `outcomes_after`'s round i), for comparing
/// boards a step before the move leaves (Best play's first steps, `advise/play.rs`)
pub fn outcomes_played(b: &Board, start: &RoundStart, range: std::ops::Range<usize>, seed: u64, uses: &[Use]) -> Vec<Outcome> {
    let b: &Board = &with_lock_deals(b, std::slice::from_ref(start));
    range.map(|i| round_after(b, start, None, i, seed, uses, false).0).collect()
}

/// `outcomes_after`, each won round with the board it ends on (its jokers as the round left
/// them, the cards it played this ante in `Board::played_ante`, a boss beaten ending the ante:
/// `Board::won_round`, as `play_round` leaves it); a lost round's board is none
pub fn outcomes_and_boards_after(b: &Board, start: &RoundStart, first: &Move, range: std::ops::Range<usize>, seed: u64, uses: &[Use]) -> Vec<(Outcome, Option<Board>)> {
    let b: &Board = &before_move(b, start, first);
    range.map(|i| round_after(b, start, Some(first), i, seed, uses, true)).collect()
}

/// `b` with The Mouth's deals (`with_lock_deals`) when the hand to lock is still open after `first`
fn before_move<'a>(b: &'a Board, start: &RoundStart, first: &Move) -> std::borrow::Cow<'a, Board> {
    match first {
        Move::Play(_) => std::borrow::Cow::Borrowed(b),
        _ => with_lock_deals(b, std::slice::from_ref(start)),
    }
}

/// Round `i` of `outcomes_after`, with the board a won round ends on when `keep`; with no
/// `first` move, the simulated player makes it (`outcomes_played`)
fn round_after(b: &Board, start: &RoundStart, first: Option<&Move>, i: usize, seed: u64, uses: &[Use], keep: bool) -> (Outcome, Option<Board>) {
    let mut rng = Rng::new(seed.wrapping_add(i as u64 * 7919));
    // the face-down cards drawn anew for this round (the same for every move on it)
    let dealt = deal_hidden(b, start, &rng);
    let start = dealt.as_ref().unwrap_or(start);
    // the consumables held, on the cards this round dealt
    let uses = &uses_on(b, uses, &start.hand);
    // a fresh round's blind set per round (its random part drawn from the round's own)
    let set;
    let given = (b, start);
    let (b, start) = if start.fresh {
        set = b.at_blind_set_drawn(start, set_seed(&rng));
        (&set.0, &set.1)
    } else {
        (b, start)
    };
    let size = start.hand_size.max(1) as usize;
    let (hands, discards) = (start.hands, start.discards);
    let mut deck = start.deck.clone();
    shuffle(&mut deck, &mut rng);
    let mut hand = start.hand.clone();
    let mut bb = b.clone();
    // The Mouth's deals from the cards the round has before the move: a discard keeps the lock open
    if bb.next_hand_locks() && bb.lock_deals.is_none() && !matches!(first, Some(Move::Play(_))) {
        bb.lock_deals = Some(LockDeals::of(given.0, given.1));
    }
    // the draw owed before the first move (`RoundStart::first_fill`): a hand short since
    // its last draw plays as it is, and the draw after the move fills it
    let fill = start.first_fill(&hand, size);
    draw(&mut bb, &mut hand, &mut deck, fill, &mut flip_stream(&rng));
    bb.hands_left = hands;
    bb.discards_left = discards;
    bb.deck_remaining = deck.len() as i64;
    // valued against the analysis start: the jokers' numbers as the round so far left them
    let mut o = Outcome { grown: bb.goals.as_ref().map_or(Grown::default(), |g| g.at(&bb)), ..Default::default() };
    // the first move is played on the board as given: under Verdant Leaf a sale before it is a
    // step of its own that Best play races (`advise/play.rs`, the board handed in already sold),
    // and a round's later hands weigh one again (`play_round`'s `leaf_sale`)
    let next = match first {
        // (a hand short since its last draw still is: `RoundStart::short`)
        None => RoundStart { hand, deck, hands, discards, fresh: false, hidden: None, changes: vec![], ..start.clone() },
        Some(Move::Play(idx)) => {
            let played: Vec<Card> = idx.iter().filter_map(|&k| hand.get(k).copied()).collect();
            let mut held: Vec<Card> = (0..hand.len()).filter(|k| !idx.contains(k)).map(|k| hand[k]).collect();
            let was = jokers_now(&bb);
            let seed = rng.clone();
            let s = pressed_and_scored(&mut bb, &played, &mut held, &seed, &mut rng, &mut o.cash);
            o.cash += s.dollars;
            let total = start.scored + s.score;
            let _ = bb.after_hand(&s);
            o.grown += grown_since(&bb, &was) + played_grown(&bb, &played);
            // the cards played this ante, as `play_round` marks them
            if keep {
                bb.played_ante.extend(played.iter().filter(|c| !c.played_this_ante).map(|c| Card { played_this_ante: true, debuff: false, ..*c }));
            }
            if total >= start.target || hands <= 1 {
                let mut end = None;
                if total >= start.target {
                    o.won = 1.0;
                    o.spare = (hands - 1) as f64;
                    o.spare_discards = discards as f64;
                    o.last = Some(s.hand);
                    o.seen = bb.goals.as_ref().map_or(0.0, |g| g.seen_gain(&hand).max(g.carried.iter().map(|e| e.1).fold(0.0, f64::max)));
                    o.planets = seal_planets(&bb, &held);
                    o.cash += won_money(&bb, &held);
                    if keep {
                        // the round ends here: no draw owed (`BlindRules::prepped`)
                        bb.blind.prepped = false;
                        bb.won_round();
                        end = Some(bb);
                    }
                }
                o.total = total;
                return (o, end);
            }
            RoundStart { hand: held, deck, hands: hands - 1, discards, scored: total, fresh: false, hidden: None, changes: vec![], short: 0, keep_jokers: false, keep_uses: false, ..start.clone() }
        }
        Some(Move::Discard(idx)) => {
            let was = jokers_now(&bb);
            o.cash += bb.discard(&picked(&hand, idx));
            o.grown += grown_since(&bb, &was);
            let kept: Vec<Card> = (0..hand.len()).filter(|k| !idx.contains(k)).map(|k| hand[k]).collect();
            RoundStart { hand: kept, deck, hands, discards: (discards - 1).max(0), fresh: false, hidden: None, changes: vec![], short: 0, keep_jokers: false, keep_uses: false, ..start.clone() }
        }
    };
    let mut next = next;
    if first.is_some() && score::fixed_draw(&bb).is_some() {
        // the draw after the move isn't up to the hand size (The Serpent): made here, on the shuffle
        // the rest of the round would start with (so the cards are those `play_round` deals after the
        // same move of its own), and the round goes on from the hand it leaves, as any in progress does
        shuffle(&mut next.deck, &mut rng);
        let to = score::refilled(&bb, next.hand.len(), size);
        draw(&mut bb, &mut next.hand, &mut next.deck, to, &mut flip_stream(&rng));
        next = RoundStart { ordered: true, ..next.dealt() };
    }
    // the rest of the round plays on the board the first move left
    let (r, end) = play_round(&bb, &next, &mut rng, uses);
    o.won = r.won as u8 as f64;
    if r.won {
        o.spare = r.hands_left as f64;
        o.spare_discards = r.discards_left as f64;
    }
    o.cash += r.money;
    o.total = r.total;
    o.planets = r.planets;
    o.next = r.plays.iter().find(|p| !p.2).map(|p| (p.0, p.1));
    o.last = r.plays.last().map(|p| p.0);
    o.seen = r.seen;
    o.grown += r.grown;
    (o, (keep && r.won).then_some(end))
}

/// What the boss does to the cards held once the played ones have left your hand, before the
/// hand scores: The Hook discards 2 of them at random (blind.lua `Blind:press_play`: one
/// when only one is held), through the board's discard step, using no discard
/// (`Board::discard_by`). The money that discard pays.
///
/// Each held card gets a random key from a seed of its own (the round's stream, not drawn from,
/// and the hands left, so each play picks anew) and the card itself; the 2 lowest go. Any two of
/// n are as likely as the game's two picks, the round's draws are left as a discard leaves them,
/// and moves compared on the same round that hold the same cards keep or lose them alike, however
/// the cards sit.
/// The seed a round's setup draws its random picks from (`Board::at_blind_set_drawn`: Madness's
/// victim, Riff-raff's jokers): the round's stream, not drawn from, so its deals stay the same
fn set_seed(rng: &Rng) -> u64 {
    rng.clone().next_u64() ^ 0x626c_696e_6400
}

/// A play pressed and scored in the simulated round: the jokers' order set for it before Play is
/// pressed (`score::joker_order_before_press`: on the hand before The Hook's discard, which comes
/// after, blind.lua `Blind:press_play`), the boss's press-play step (`boss_takes_held`, its money
/// added to `money`), made with the jokers so set, then the hand scored on what it leaves in that
/// order (`score::score_pressed_in`). Without a press-play
/// discard, `score::score_pressed` (the order chosen on the hand as it is, which is what's seen).
fn pressed_and_scored(b: &mut Board, played: &[Card], held: &mut Vec<Card>, seed: &Rng, rolls: &mut Rng, money: &mut f64) -> score::Outcome {
    if score::hook_takes(b, held.len()) == 0 {
        *money += boss_takes_held(b, held, seed).0;
        return score::score_pressed(b, played, held, rolls, false);
    }
    let order = score::joker_order_before_press(b, played, held);
    debug_assert!(order.as_ref().is_none_or(|o| o.len() == b.jokers.len() && (0..o.len()).all(|i| o.contains(&i))), "{order:?}");
    let (cash, eaten) = match &order {
        None => boss_takes_held(b, held, seed),
        // the discard with the jokers as set for the play, as Best play's `pressed` makes it (a
        // copy copies what it's set beside then, not where it rests), the jokers left back in
        // their places in the row
        Some(o) => {
            let mut set = Board { jokers: o.iter().map(|&i| b.jokers[i].clone()).collect(), ..b.clone() };
            let (cash, gone) = boss_takes_held(&mut set, held, seed);
            let mut left: Vec<Option<Joker>> = vec![None; b.jokers.len()];
            let mut kept = std::mem::take(&mut set.jokers).into_iter();
            for (k, &i) in o.iter().enumerate() {
                if !gone.contains(&k) {
                    left[i] = kept.next();
                }
            }
            *b = Board { jokers: left.into_iter().flatten().collect(), ..set };
            let mut eaten: Vec<usize> = gone.iter().map(|&k| o[k]).collect();
            eaten.sort_unstable();
            (cash, eaten)
        }
    };
    *money += cash;
    // the order by the jokers left (Ramen eaten by the discard gone from it)
    let order = order.map(|o| o.iter().filter(|i| !eaten.contains(i)).map(|&i| i - eaten.iter().filter(|&&e| e < i).count()).collect::<Vec<usize>>());
    score::score_pressed_in(b, order.as_deref(), played, held, rolls, false)
}

/// The Hook's discard (`hook_pick`), its money and the places of the jokers it ate (Ramen)
fn boss_takes_held(b: &mut Board, held: &mut Vec<Card>, rng: &Rng) -> (f64, Vec<usize>) {
    if !b.blind.active("bl_hook") {
        return (0.0, vec![]);
    }
    let seed = rng.clone().next_u64() ^ 0x484f_4f4b ^ (b.hands_left as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    // a card's key: the seed, the card (`order_key`: every field) and which copy of it this is
    let mut keyed: Vec<(u64, usize)> = held
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let copy = held[..i].iter().filter(|x| *x == c).count();
            let (r, s, rest) = c.order_key();
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            for byte in [r.0, s].into_iter().chain(rest.bytes()).chain((copy as u64).to_le_bytes()) {
                h = (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
            (Rng::new(seed ^ h).next_u64(), i)
        })
        .collect();
    keyed.sort_unstable();
    let mut gone: Vec<usize> = keyed.iter().take(2).map(|k| k.1).collect();
    if gone.is_empty() {
        return (0.0, vec![]);
    }
    gone.sort_unstable();
    let out: Vec<Card> = gone.iter().rev().map(|&i| held.remove(i)).collect();
    b.discard_eating(&out, true)
}

/// Planets the Blue Seal cards still in hand at the end of a won round make: one each while
/// a consumable slot is free (card.lua Card:get_end_of_round_effect: the consumable limit check).
pub fn seal_planets(b: &Board, held: &[Card]) -> f64 {
    let n = held.iter().filter(|c| c.seal == Some(crate::model::Seal::Blue) && !c.debuff).count() as i64;
    n.min(b.planet_slots.max(0)) as f64
}

/// Cards that pay at the end of a won round while still in hand (card.lua
/// Card:get_end_of_round_effect): a Blue Seal's planet while a consumable slot is free, and a
/// Gold card's $3 (`h_dollars`). Blue Seals first, as many as there are free slots.
pub fn pays_at_end(b: &Board, hand: &[Card]) -> Vec<usize> {
    let mut v: Vec<usize> = (0..hand.len())
        .filter(|&i| hand[i].seal == Some(crate::model::Seal::Blue) && !hand[i].debuff)
        .take(b.planet_slots.max(0) as usize)
        .collect();
    let gold: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].enhancement == Some(Enhancement::Gold) && !hand[i].debuff && !v.contains(&i)).collect();
    v.extend(gold);
    v
}

/// The money Gold cards still in hand pay at the end of a won round ($3 each).
pub fn held_dollars(held: &[Card]) -> f64 {
    3.0 * held.iter().filter(|c| c.enhancement == Some(Enhancement::Gold) && !c.debuff).count() as f64
}

/// A play that wins the round now while keeping as many of the cards that pay at round end
/// in hand as it can (none kept: the usual policy decides).
fn win_keeping_seals(parts: &HandParts, need: f64) -> Option<Vec<usize>> {
    let (b, hand) = (parts.b, parts.hand);
    let keep = pays_at_end(b, hand);
    for r in (1..=keep.len()).rev() {
        let free: Vec<usize> = (0..hand.len()).filter(|i| !keep[..r].contains(i)).collect();
        // (a hand's parts are searched as their cards alone are only where it tries every play)
        if tries_every(b, hand.len()) {
            match parts.best(&free) {
                Some(p) if p.surest >= need && p.sure >= need => return Some(p.cards),
                Some(p) if p.surest >= need => {}
                _ => continue,
            }
        }
        let cards: Vec<Card> = free.iter().map(|&i| hand[i]).collect();
        if let Some(p) = best_play(b, &cards).filter(|p| p.surest >= need) {
            let v = if p.sure >= need { p.cards } else { surely_winning(&cards, &plays_tried(b, &cards), need)? };
            return Some(v.iter().map(|&j| free[j]).collect());
        }
    }
    None
}

/// The plays `best_play` tries in `hand`, each with its floor (`Scored`)
fn plays_tried(b: &Board, hand: &[Card]) -> Vec<Scored> {
    let n = hand.len().min(MASK_MAX);
    let mut v = Vec::new();
    if !tries_every(b, n) {
        best_play_strong(b, hand, first_cards(n), Some(&mut v));
    } else {
        best_play_among(b, hand, first_cards(n), true, None, Some(&mut v), true);
    }
    v
}

/// The play `mask` (of `hand`'s first `MASK_MAX`) in the order the search plays it (`arrange`)
fn play_of(hand: &[Card], mask: u32) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..hand.len().min(MASK_MAX)).filter(|i| mask & (1 << i) != 0).collect();
    arrange(hand, &mut idx);
    idx
}

/// The finish when the round can be won now: of the plays `best_play` tries that surely win it
/// (`Play::sure` ≥ `need`), the one worth most by the round's goals (`finish_value`: the Blue Seals and
/// Gold cards it leaves in hand, the money it makes, what it leaves the jokers a round changes),
/// the highest floor on a tie. None when no play surely wins.
fn finish_play(b: &Board, g: &RoundGoals, hand: &[Card], need: f64, hands: i64) -> Option<Vec<usize>> {
    finish_among(b, &Scorer::of(b), g, hand, need, hands, &plays_tried(b, hand))
}

/// `finish_play` among `plays` (the hand's plays as `plays_tried` gives them)
fn finish_among(b: &Board, scorer: &Scorer, g: &RoundGoals, hand: &[Card], need: f64, hands: i64, plays: &[Scored]) -> Option<Vec<usize>> {
    let mut best: Option<(f64, f64, Vec<usize>)> = None;
    for &(mask, _, _, _, floor, ..) in plays.iter().filter(|s| s.5 >= need) {
        let idx = play_of(hand, mask);
        // the same `seen` credit and hands left whichever play wins
        let v = finish_value(b, scorer, g, hand, &idx, hands, 0.0);
        if best.as_ref().is_none_or(|(bv, bf, _)| v > bv + 1e-12 || (v >= bv - 1e-12 && floor > *bf)) {
            best = Some((v, floor, idx));
        }
    }
    best.map(|x| x.2)
}

/// Of `plays` (the hand's plays as `plays_tried` gives them), the one with the highest floor that
/// surely wins (`Play::sure` ≥ `need`): the finish without the round's goals when the best play
/// by its floor doesn't surely win (The Hook may take the cards it holds for: gap 15)
fn surely_winning(hand: &[Card], plays: &[Scored], need: f64) -> Option<Vec<usize>> {
    let mut best: Option<&Scored> = None;
    for s in plays.iter().filter(|s| s.5 >= need) {
        if best.is_none_or(|b| s.4 > b.4) {
            best = Some(s);
        }
    }
    best.map(|s| play_of(hand, s.0))
}

/// The cards at `idx` in `hand`, in hand order (the game discards them left to right).
fn picked(hand: &[Card], idx: &[usize]) -> Vec<Card> {
    let mut idx = idx.to_vec();
    idx.sort_unstable();
    idx.iter().filter_map(|&i| hand.get(i).copied()).collect()
}

/// Money discarding `idx` from `hand` pays (the engine's discard effects).
pub fn discard_money(b: &Board, hand: &[Card], idx: &[usize]) -> f64 {
    crate::engine::discard_money(b, &picked(hand, idx))
}

/// Money a won round pays at its end for how it was played: Gold cards still in hand
/// (`held_dollars`) and the jokers' (`engine::won_round_money`: Golden Joker, Rocket, Cloud 9,
/// Satellite, Delayed Gratification). The hands left are counted apart (`RoundResult::cash`,
/// `RoundGoals::per_hand`).
fn won_money(b: &Board, held: &[Card]) -> f64 {
    held_dollars(held) + crate::engine::won_round_money(b)
}

/// How often each poker hand can be made at all from a fresh deal of your deck: deal
/// `hand_size` cards, try every 5-card subset, and note every hand it contains. High Card
/// always can; a Straight rarely does without deck-building. Indexed like the hand levels.
pub fn hand_reachability(b: &Board, deck: &[Card], hand_size: usize, samples: usize, seed: u64) -> [f64; 12] {
    let flags = b.rule_flags();
    let mut rng = Rng::new(seed ^ 0x7ea4);
    let mut counts = [0usize; 12];
    let n = hand_size.min(deck.len()).min(10);
    for _ in 0..samples {
        let mut d = deck.to_vec();
        shuffle(&mut d, &mut rng);
        let hand = &d[..n];
        let mut seen: u16 = 0;
        for mask in 1u32..(1 << n) {
            if mask.count_ones() > 5 {
                continue;
            }
            let played: Vec<Card> = (0..n).filter(|i| mask & (1 << i) != 0).map(|i| hand[i]).collect();
            seen |= hand::detect(&played, flags).contains;
        }
        for (h, c) in counts.iter_mut().enumerate() {
            if seen & (1 << h) != 0 {
                *c += 1;
            }
        }
    }
    counts.map(|c| c as f64 / samples.max(1) as f64)
}

/// Fisher–Yates.
pub fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        let j = rng.below(i + 1);
        v.swap(i, j);
    }
}

/// Where a round starts.
#[derive(Debug, Clone, Default)]
pub struct RoundStart {
    /// Cards already in hand (empty for a fresh round).
    pub hand: Vec<Card>,
    /// The draw pile (shuffled by the simulation).
    pub deck: Vec<Card>,
    pub hand_size: i64,
    /// Hands and discards left; a fresh round's before its blind is set (the run's
    /// `round_resets` and what jokers added or removed change there: `at_blind_set` sets the rest)
    pub hands: i64,
    pub discards: i64,
    pub scored: f64,
    pub target: f64,
    /// The round hasn't started: its blind is set as it's played (`Board::at_blind_set`). A round in
    /// progress had it set when it started, its hand empty or not (the save's while the first
    /// cards are dealt).
    pub fresh: bool,
    /// The round's blind (its key; none: a round with no boss rule), set on a fresh round's
    /// board as it's played; a round in progress has it on its board already
    pub blind: String,
    /// That blind disabled (the save's: Chicot's `setting_blind`, Luchador's sale)
    pub disabled: bool,
    /// Juggle Tags held as a fresh round starts (tag.lua `Tag:apply_to_run`, `round_start_bonus`:
    /// each adds its `h_size` for that round and is used up), set by `at_blind_set`: the next
    /// round played's only (`RunState::round_start_tags`)
    pub juggle: i64,
    /// What's known of the face-down cards in `hand`, drawn anew in each simulated round
    /// (`deal_hidden`); none: they stay as they are
    pub hidden: Option<std::sync::Arc<Hidden>>,
    /// A consumable used first on cards that include face-down ones: its effect and the places
    /// in `hand` it goes on, done to the cards each round deals there (`effect_on`, in
    /// `deal_hidden`)
    pub changes: Vec<(CardEffect, Vec<usize>)>,
    /// The cards `hand` lacks of `hand_size` that no draw is owed for before its next play or
    /// discard (`RoundStart::dealt`): a hand the round's last draw left, cards taken from it
    /// since (a consumable that destroys them). The game draws only after a play or a discard
    /// (game.lua `Game:update_hand_played`, state_events.lua
    /// `G.FUNCS.discard_cards_from_highlighted`: both go to the draw-to-hand state, whose
    /// `G.FUNCS.draw_from_deck_to_hand` fills the hand), at once only into an empty hand (game.lua
    /// `Game:update`, the hand-selecting state) or for a hand size raised (cardarea.lua
    /// `CardArea:change_size`: those cards). None: the hand is filled as the round starts (a
    /// fresh round's first deal, or the draw after the move before).
    pub short: usize,
    /// Under Verdant Leaf, the first hand decided with every joker kept, no sale before it (Best
    /// play's step of keeping them all, screened against its sales: `outcomes_played`); a sale is
    /// weighed again before the hands after it (`leaf_sale`)
    pub keep_jokers: bool,
    /// The first hand decided with the consumables held as they are, none used before it (Best
    /// play's first steps, screened against each other: `outcomes_played`); the player weighs
    /// using them again before the hands after it
    pub keep_uses: bool,
    /// A fresh round whose boss isn't drawn yet (the next ante's, or this one's rolled again by a Boss Tag
    /// before a card of the ante is played: nothing counts as played in it): the bosses the game can draw
    /// there, each as likely (common_events.lua `get_new_boss`: `pseudorandom_element` over the
    /// least drawn), each with its target; each simulated round plays one, picked from its
    /// setup's seed (`Board::at_blind_set_drawn`), so round i meets the same boss on every board.
    /// `blind` and `target` hold a plain boss's, for what reads the round's size (its reach)
    /// and a setup with no seed (`Board::at_blind_set`)
    pub pool: Option<std::sync::Arc<[(String, f64)]>>,
    /// The draw pile is dealt in the order it's given, not shuffled: a measure that arranges each
    /// round's deal itself, so two decks are dealt the same cards where they hold them
    /// (`advise::plain_round_cash_dealt`: a fresh round's, the cards its blind's set adds put at
    /// drawn places), or a round whose first draw was made already (`round_after` under The Serpent)
    pub ordered: bool,
    /// The round stands for a blind the run reaches after others (every one but the round in play,
    /// or outside one the next): where a Loyalty Card's count stands by then (`board_in_round`).
    /// `None`: the run's hands played as the board has them
    pub later: Option<Later>,
}

/// The hands the run plays before a round it reaches later (`RoundStart::later`)
#[derive(Debug, Clone, Default)]
pub struct Later {
    /// The blinds played before it, in order, where they're known: this ante's still to come (the
    /// one in play first), the next ante's Small and Big before its boss. None: any blind of the
    /// antes ahead, reached after any number of hands
    pub blinds: std::sync::Arc<[Before]>,
    /// The round's number counts on from this one: 0 but where a caller deals the rounds from `n`
    /// on by the seed
    pub first: usize,
}

/// A blind played before a round reached later (`Later::blinds`)
#[derive(Debug, Clone)]
pub struct Before {
    pub key: String,
    /// The points it needs (the one in play: still)
    pub target: f64,
    /// The one in play, its rules on the board already: the hands and discards left in it and its
    /// hand size
    pub left: Option<(i64, i64, i64)>,
}

/// `b` as simulated round `i` of `start` (its cards dealt by `seed`) finds it: as it is, or, for a
/// round reached later (`RoundStart::later`), with the run's hands played further on. The game never
/// resets that count and only Loyalty Card reads it (card.lua `Card:calculate_joker`,
/// `Joker::hands_cycle`), so only a board with one is moved on. Where the blinds before it are known
/// they are played, one after another, each from `b` as it is but for that count (what else a blind
/// leaves the board isn't carried: docs/design.md gap 28), with `start`'s deck, hand size, hands and
/// discards. How many hands they take isn't luck: a board that wins a blind with its ×4 starts the
/// next at the cycle's first hand, and four hands later has had none. Else every six rounds start
/// once at each place of the cycle, in an order drawn from the seed. Both by the round's number and
/// seed, so two boards compared round by round are dealt alike in the blinds before too.
pub(crate) fn board_in_round<'b>(b: &'b Board, start: &RoundStart, i: usize, seed: u64) -> std::borrow::Cow<'b, Board> {
    let cycle = b.jokers.iter().find_map(Joker::hands_cycle);
    let (Some(later), Some(n)) = (&start.later, cycle) else { return std::borrow::Cow::Borrowed(b) };
    // (the round's number and seed as where the rounds are dealt from the first)
    let (i, seed) = (later.first + i, seed.wrapping_sub(later.first as u64 * 7919));
    let mut at = Board { goals: None, ..b.clone() };
    if later.blinds.is_empty() {
        let mut places: Vec<i64> = (0..n).collect();
        shuffle(&mut places, &mut Rng::new((seed ^ 0x0063_7963_6c65).wrapping_add((i / n as usize) as u64 * 0x9e37_79b9)));
        at.hands_played += places[i % n as usize];
    } else {
        for (k, x) in later.blinds.iter().enumerate() {
            let mut before = RoundStart { blind: x.key.clone(), target: x.target, pool: None, later: None, ..start.clone() };
            if let Some((hands, discards, hand_size)) = x.left {
                before = RoundStart { hands, discards, hand_size, fresh: false, ..before };
            }
            at.hands_played = play_round(&at, &before, &mut round_rng(seed ^ 0x6265_666f_7265, i, k), &[]).1.hands_played;
        }
    }
    at.goals = b.goals.clone();
    std::borrow::Cow::Owned(at)
}

/// `hand` with a consumable's card effect done on the cards at `places` (`consumable::apply`) on
/// board `b`, each card's debuff what it is after (`debuff_after`); the cards at `places` seen where the game flips them
/// face up and back (card.lua `Card:use_consumeable`: a tarot that sets their enhancement, rank
/// or suit, and Sigil and Ouija on the whole hand, showing you what they became, and `Card:flip`
/// clears the mark of one drawn flipped: seen, as the save reads it; not a seal, an edition or
/// Cryptid's original), the cards it adds face up (`CardArea:emplace`), the rest as they were:
/// what it does to the cards each simulated round dealt there (gap 25). Not one that
/// destroys cards (its move takes them from the hand, `Use::remove`), nor one a card there can't
/// take (Aura on a card with an edition: the game doesn't let it be used, card.lua
/// `Card:can_use_consumeable`): the hand as it is.
pub fn effect_on(b: &Board, hand: &[Card], effect: CardEffect, places: &[usize]) -> Vec<Card> {
    // never one that takes cards away: each card keeps its own place's flags
    if matches!(effect, CardEffect::Destroy) || places.iter().any(|&p| hand.get(p).is_some_and(|c| !crate::engine::consumable::can_target(effect, c))) {
        return hand.to_vec();
    }
    let mut new = crate::engine::consumable::apply(effect, hand, places);
    let flips = !matches!(effect, CardEffect::Seal(_) | CardEffect::Edition(_) | CardEffect::Copies(_));
    for (i, c) in new.iter_mut().enumerate() {
        match hand.get(i) {
            Some(was) => *c = Card { face_down: was.face_down && !(flips && places.contains(&i)), ..debuff_after(b, was, *c, i) },
            None => c.face_down = false,
        }
    }
    new
}

/// Card `to`, which a consumable made of `was` (at place `i` in hand, on board `b`), with the
/// debuff it has after: where what the boss's rule reads changed (its suit, rank or enhancement,
/// or whether it was played this ante: an enhancement set clears that, `consumable::apply`), the
/// boss's set again on what it became (card.lua `Card:set_base`, `Card:set_ability` call
/// blind.lua `Blind:debuff_card`: The Star's diamonds free under The Club, The Lovers' Wild card
/// debuffed under The Goad, The Tower's Stone card freed under The Plant, any enhancement on a
/// card The Pillar debuffs frees it); a copy (Death, common_events.lua `copy_card`) gets the
/// copied card's, which is that rule on the same card; a seal or an edition alone (`set_seal`,
/// `set_edition`) leaves the one it had
pub fn debuff_after(b: &Board, was: &Card, mut to: Card, i: usize) -> Card {
    if (was.suit, was.rank, was.enhancement, was.played_this_ante) != (to.suit, to.rank, to.enhancement, to.played_this_ante) {
        b.debuff_card(&mut to, i);
    } else {
        to.debuff = was.debuff;
    }
    to
}

/// `uses` with each effect on places (`Use::at`, in the round's starting `hand`) turned into
/// changes of the cards that round dealt there (and the cards it adds), so it still finds them
/// once the hand has moved on; the effect kept beside them (`Placed`), so a draw of the face-down
/// cards puts it on the cards that draw has there (`Use::unplaced`)
fn uses_on(b: &Board, uses: &[Use], hand: &[Card]) -> Vec<Use> {
    uses.iter()
        .map(|u| {
            let mut u = u.clone();
            for (effect, places) in std::mem::take(&mut u.at) {
                u.placed.push(Placed::new(b, hand, effect, &places));
            }
            u
        })
        .collect()
}

/// What you can tell of the face-down cards of a round in progress, for drawing what they could
/// be (gap 25): each one's bounds among the face-up cards in the game's two sorts
/// (`model::sort_bounds`), the face-down cards' order among themselves in both sorts (the game
/// sorts them by their real key, cardarea.lua `CardArea:sort`, card.lua `Card:get_nominal`, and
/// only reorders: a card raised before a switch stays raised, so each can be followed from one
/// sort to the other), and the boss's rule (The Mark turns down only face cards: blind.lua
/// `Blind:stay_flipped`, card.lua `Card:is_face`, every card a face card with Pareidolia). The
/// cards they could be are the unseen ones: the draw pile and the face-down cards themselves.
#[derive(Debug)]
pub struct Hidden {
    /// Each face-down card's place in the round's hand
    pub pos: Vec<usize>,
    /// Its bounds, keys of `Card::sort_nominal`: `[rank sort, suit sort]`, both ends included
    pub bounds: Vec<[(f64, f64); 2]>,
    /// Its place among the face-down cards in each sort, highest first (cards alike in both
    /// keys take their places in the hand's order, the same in both sorts as the game's
    /// tie-break, `unique_val`, is)
    pub place: Vec<[usize; 2]>,
    /// Only a face card can be face down (The Mark without Pareidolia)
    pub face_only: bool,
    /// The cards the analysis drew for them (`advise.rs`): where a hand no longer holds its
    /// one (a consumable used on it without `RoundStart::changes`), that card stays as it is
    pub stand: Vec<Card>,
    /// Each simulated round's draw (by its seed, the cards drawn and the deck it leaves), worked
    /// out once and met by every move tried on that round
    pub drawn: std::sync::Mutex<std::collections::HashMap<DrawKey, Drawn>>,
    /// The furthest `draw` fell back (0 none; 1 without the boss's rule, 2 without their
    /// order too, 3 without any bound), reported as not modelled (`fell_back_note`, in Best
    /// play's tip)
    pub fell_back: std::sync::atomic::AtomicU8,
}

/// A set of the pool's cards, by index (`Hidden::draw`)
#[derive(Clone, Copy)]
struct PoolSet<const W: usize>([u64; W]);

impl<const W: usize> PoolSet<W> {
    const EMPTY: Self = PoolSet([0; W]);
    fn of(n: usize, holds: impl Fn(usize) -> bool) -> Self {
        let mut s = Self::EMPTY;
        (0..n).filter(|&j| holds(j)).for_each(|j| s.add(j));
        s
    }
    fn add(&mut self, j: usize) {
        self.0[j / 64] |= 1 << (j % 64);
    }
    fn drop(&mut self, j: usize) {
        self.0[j / 64] &= !(1 << (j % 64));
    }
    fn has(&self, j: usize) -> bool {
        self.0[j / 64] & (1 << (j % 64)) != 0
    }
    fn and(&self, o: &Self) -> Self {
        PoolSet(std::array::from_fn(|w| self.0[w] & o.0[w]))
    }
    fn without(&self, o: &Self) -> Self {
        PoolSet(std::array::from_fn(|w| self.0[w] & !o.0[w]))
    }
    fn is_empty(&self) -> bool {
        self.0.iter().all(|&w| w == 0)
    }
    fn len(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    /// its cards, by index
    fn cards(&self) -> impl Iterator<Item = usize> + '_ {
        self.0.iter().enumerate().flat_map(|(k, &w)| std::iter::successors((w != 0).then_some(w), |w| Some(w & (w - 1)).filter(|&w| w != 0)).map(move |w| 64 * k + w.trailing_zeros() as usize))
    }
}

/// What a draw of the face-down cards reads (`Hidden::draw`), worked out once
struct DrawFrom<'a, const W: usize> {
    /// each face-down card's place in both sorts (`Hidden::place`)
    place: &'a [[usize; 2]],
    /// whether the cards drawn keep the face-down cards' order among themselves
    ordered: bool,
    /// the pool cards each face-down card could be, the others left aside
    fits: Vec<PoolSet<W>>,
    /// each pool card's value in both sorts
    nom: &'a [[f64; 2]],
    /// for each pool card drawn so far, in each sort, the pool cards at or below it and those at
    /// or above it
    beside: &'a [std::cell::OnceCell<[[PoolSet<W>; 2]; 2]>],
}

impl<const W: usize> DrawFrom<'_, W> {
    /// `left`, the pool cards face-down card `k` could be, less those out of its order with
    /// pool card `d` drawn for face-down card `o`: in each sort at or above every card drawn below
    /// it, and at or below every one drawn above it
    fn keep(&self, left: PoolSet<W>, k: usize, o: usize, d: usize) -> PoolSet<W> {
        if !self.ordered {
            return left;
        }
        let beside = self.beside[d].get_or_init(|| {
            std::array::from_fn(|s| {
                let at = self.nom[d][s];
                [PoolSet::of(self.nom.len(), |j| self.nom[j][s] <= at), PoolSet::of(self.nom.len(), |j| self.nom[j][s] >= at)]
            })
        });
        (0..2).fold(left, |left, s| left.and(&beside[s][usize::from(self.place[o][s] > self.place[k][s])]))
    }
}

/// A round's draw of the face-down cards (`deal_hidden`): its seed and which were drawn
type DrawKey = (u64, Vec<bool>);

/// That draw from each deck it was made from: the deck, the cards drawn (one per face-down
/// card) and the deck it leaves
type Drawn = Vec<(Vec<Card>, Vec<Card>, Vec<Card>)>;

/// The most choices a draw of the face-down cards tries before it drops a constraint
/// (`Hidden::draw`): a budget, not a finding; a draw that keeps every constraint always exists
/// (the real cards), and is found in far fewer
const HIDDEN_TRIES: usize = 4096;

/// How many times a draw of the face-down cards redraws each card given the others
/// (`Hidden::draw`): its first pass, card by card, favours what the first cards drawn leave room
/// for; each sweep brings it closer to every assignment that fits being as likely. A budget:
/// on four face-down cards in a chain of orders (K♠ 9♥ 7♣ 4♦, every card face down), the share
/// of draws whose highest card is a Q or better was 0.27 with none, 0.56 with 4, 0.66 with 16
/// and 32 (and 0.64 with 100), measured 2026-11-01 on a copy of the draw.
const HIDDEN_SWEEPS: usize = 16;

impl Hidden {
    /// What's known of the face-down cards of `hand` (the real cards, as the save has them; the
    /// sorts show where each goes, never what it is): those at `slots`, at places `pos` in the
    /// round's hand; `face_only` the boss's rule. `stand` is filled in once the analysis draws.
    pub fn new(hand: &[Card], slots: &[usize], pos: Vec<usize>, face_only: bool) -> Hidden {
        let all = crate::model::sort_bounds(hand);
        let bounds = slots.iter().map(|&i| all[i]).collect();
        let mut place = vec![[0; 2]; slots.len()];
        for (s, p) in [false, true].into_iter().zip(0..2) {
            let mut by: Vec<usize> = (0..slots.len()).collect();
            by.sort_by(|&a, &b| hand[slots[b]].sort_nominal(s).total_cmp(&hand[slots[a]].sort_nominal(s)).then(slots[a].cmp(&slots[b])));
            for (k, &x) in by.iter().enumerate() {
                place[x][p] = k;
            }
        }
        Hidden { pos, bounds, place, face_only, stand: vec![], drawn: Default::default(), fell_back: Default::default() }
    }

    /// What the draws dropped (`fell_back`), said as not modelled; none when nothing was
    pub fn fell_back_note(&self) -> Option<String> {
        let what = match self.fell_back.load(std::sync::atomic::Ordering::Relaxed) {
            0 => return None,
            1 => "the boss's rule",
            2 if self.face_only => "the boss's rule or their order among themselves",
            2 => "their order among themselves",
            _ => "anything known of them",
        };
        Some(format!(
            "Not modelled: a face-down card no card fits as the sorts{} show it (one turned down for another reason than the boss, as in the X-ray Vision challenge, or a Pareidolia sold or debuffed since), so they were drawn without {what} (gap 25)",
            if self.face_only { " and the boss's rule" } else { "" }
        ))
    }

    /// Whether card `c` could be face-down card `k` by its bounds in the sorts
    fn fits(&self, k: usize, c: &Card) -> bool {
        (0..2).all(|s| {
            let (lo, hi) = self.bounds[k][s];
            let x = c.sort_nominal(s == 1);
            lo <= x && x <= hi
        })
    }

    /// Whether card `c` keeps the boss's rule (a face card under The Mark: `Card:is_face(true)`)
    fn boss_allows(&self, c: &Card) -> bool {
        !self.face_only || crate::engine::hand::is_face(c, 0, false, true)
    }

    /// A draw of what the face-down cards marked `live` could be, from `pool` (each card used
    /// once): the cards of `pool` for them, by index. Drawn card by card in the rank sort's
    /// order, each among the cards that fit with those before it (backtracking where none
    /// does), then redrawn one at a time given the others (`HIDDEN_SWEEPS`). Within
    /// `HIDDEN_TRIES` choices: else without the boss's rule (a card turned down for another
    /// reason, as the X-ray Vision challenge's; a Pareidolia sold or debuffed since; the sorts
    /// show the card as it is),
    /// else without their order among themselves too, and else without any bound, so a draw
    /// always comes out.
    /// (`pool` in `Card::order_cmp`'s order, up to 4,096 cards.)
    fn draw(&self, live: &[bool], pool: &[Card], rng: &mut Rng) -> Vec<usize> {
        match pool.len() {
            0..=64 => self.draw_sets::<1>(live, pool, rng),
            65..=128 => self.draw_sets::<2>(live, pool, rng),
            129..=256 => self.draw_sets::<4>(live, pool, rng),
            _ => self.draw_sets::<64>(live, pool, rng),
        }
    }

    /// `draw`, the pool cards each face-down card could be as sets of `W` words
    fn draw_sets<const W: usize>(&self, live: &[bool], pool: &[Card], rng: &mut Rng) -> Vec<usize> {
        let mut seq: Vec<usize> = (0..self.pos.len()).filter(|&k| live[k]).collect();
        seq.sort_by_key(|&k| self.place[k][0]);
        let nom: Vec<[f64; 2]> = pool.iter().map(|c| [c.sort_nominal(false), c.sort_nominal(true)]).collect();
        let beside = vec![std::cell::OnceCell::new(); pool.len()];
        for level in 0..4 {
            // with no boss's rule in force, level 1 is level 0 again
            if level == 1 && !self.face_only {
                continue;
            }
            let fits = (0..self.pos.len())
                .map(|k| {
                    PoolSet::of(pool.len(), |j| match level {
                        0 => self.fits(k, &pool[j]) && self.boss_allows(&pool[j]),
                        1 | 2 => self.fits(k, &pool[j]),
                        _ => true,
                    })
                })
                .collect();
            let from = DrawFrom { place: &self.place, ordered: level < 2, fits, nom: &nom, beside: &beside };
            let mut pick = vec![usize::MAX; self.pos.len()];
            let mut used = PoolSet::<W>::EMPTY;
            let mut budget = HIDDEN_TRIES;
            // `left`: the pool cards each face-down card still to draw could be, by those drawn
            #[allow(clippy::too_many_arguments)]
            fn dfs<const W: usize>(from: &DrawFrom<W>, pool: &[Card], seq: &[usize], left: &[PoolSet<W>], pick: &mut [usize], used: &mut PoolSet<W>, budget: &mut usize, rng: &mut Rng) -> bool {
                let Some((&k, rest)) = seq.split_first() else { return true };
                let mut cands: Vec<usize> = left[k].without(used).cards().collect();
                shuffle(&mut cands, rng);
                // each kind of card once (a kind with more copies is the likelier first pick)
                let mut tried = PoolSet::<W>::EMPTY;
                let mut next = left.to_vec();
                for j in cands {
                    if *budget == 0 {
                        return false;
                    }
                    if tried.has(j) {
                        continue;
                    }
                    // (the pool is in `Card::order_cmp`'s order: the cards alike are next to it)
                    let alike = |k: &usize| pool[*k].order_eq(&pool[j]);
                    (0..j).rev().take_while(alike).chain((j..pool.len()).take_while(alike)).for_each(|k| tried.add(k));
                    *budget -= 1;
                    used.add(j);
                    pick[k] = j;
                    // every card still to draw keeps a card it could be (else this pick is a
                    // dead end, found now rather than deep in the search)
                    let open = rest.iter().all(|&r| {
                        next[r] = from.keep(left[r], r, k, j);
                        !next[r].without(used).is_empty()
                    });
                    if open && dfs(from, pool, rest, &next, pick, used, budget, rng) {
                        return true;
                    }
                    used.drop(j);
                }
                false
            }
            if !dfs(&from, pool, &seq, &from.fits, &mut pick, &mut used, &mut budget, rng) {
                continue;
            }
            self.fell_back.fetch_max(level as u8, std::sync::atomic::Ordering::Relaxed);
            for _ in 0..HIDDEN_SWEEPS {
                for &k in &seq {
                    used.drop(pick[k]);
                    let left = seq.iter().filter(|&&o| o != k).fold(from.fits[k], |left, &o| from.keep(left, k, o, pick[o])).without(&used);
                    pick[k] = left.cards().nth(rng.below(left.len())).expect("the card it is fits");
                    used.add(pick[k]);
                }
            }
            return pick;
        }
        unreachable!("a draw without bounds always comes out")
    }

    /// `hand` with its face-down cards marked `live` drawn anew (`draw`) from `deck` and
    /// themselves, and the deck left: the cards drawn out, the face-down cards' old ones in
    pub fn deal(&self, hand: &[Card], deck: &[Card], live: &[bool], rng: &mut Rng) -> (Vec<Card>, Vec<Card>) {
        debug_assert_eq!(live.len(), self.pos.len());
        let mut pool: Vec<Card> = deck.to_vec();
        for (k, &p) in self.pos.iter().enumerate() {
            if live[k] {
                pool.push(Card { face_down: false, ..hand[p] });
            }
        }
        // in a fixed order, so how the pile happens to be listed never changes the draw
        pool.sort_by(Card::order_cmp);
        let pick = self.draw(live, &pool, rng);
        let mut hand = hand.to_vec();
        let mut taken = vec![false; pool.len()];
        for (k, &p) in self.pos.iter().enumerate() {
            if live[k] {
                hand[p] = Card { face_down: true, ..pool[pick[k]] };
                taken[pick[k]] = true;
            }
        }
        let deck = pool.into_iter().zip(taken).filter(|(_, t)| !t).map(|(c, _)| c).collect();
        (hand, deck)
    }
}

/// The hands the first `n` simulated rounds from `start` meet (`outcomes_after`'s rounds with
/// `seed`): its face-down cards as each draws them (`deal_hidden`)
pub fn hidden_hands(b: &Board, start: &RoundStart, seed: u64, n: usize) -> Vec<Vec<Card>> {
    (0..n).map(|i| hidden_hand(b, start, seed, i)).collect()
}

/// `hidden_hands` drawn on every core: the same hands (a big hand's screen, `BIG_HAND_RANK_DRAWS`)
pub fn hidden_hands_par(b: &Board, start: &RoundStart, seed: u64, n: usize) -> Vec<Vec<Card>> {
    crate::progress::par_map(&(0..n).collect::<Vec<_>>(), |&i| hidden_hand(b, start, seed, i))
}

/// The hand simulated round `i` from `start` meets (`hidden_hands`)
fn hidden_hand(b: &Board, start: &RoundStart, seed: u64, i: usize) -> Vec<Card> {
    deal_hidden(b, start, &Rng::new(seed.wrapping_add(i as u64 * 7919))).map_or_else(|| start.hand.clone(), |s| s.hand)
}

/// `start` with its face-down cards drawn anew (`Hidden`) for one simulated round, from a seed of
/// the round's own (`rng` isn't drawn from, so the round's deals stay as they were and every move
/// tried on round i meets the same cards: drawn once, `Hidden::drawn`); none when it has none
/// to draw. A consumable used first (`RoundStart::changes`) is done to what the round drew, on
/// board `b` (the round's: the boss's debuff set again on what it changes, `debuff_after`).
pub fn deal_hidden(b: &Board, start: &RoundStart, rng: &Rng) -> Option<RoundStart> {
    let h = start.hidden.as_deref()?;
    debug_assert_eq!(h.stand.len(), h.pos.len());
    let live: Vec<bool> = h.pos.iter().zip(&h.stand).map(|(&p, s)| start.hand.get(p).is_some_and(|c| c.order_eq(s))).collect();
    if !live.contains(&true) {
        // nothing to draw: a consumable used first still done, on the hand as it is
        return (!start.changes.is_empty()).then(|| {
            let hand = start.changes.iter().fold(start.hand.clone(), |h, (effect, places)| effect_on(b, &h, *effect, places));
            RoundStart { hand, hidden: None, changes: vec![], ..start.clone() }
        });
    }
    let seed = rng.clone().next_u64() ^ 0x6869_6464_656e;
    let key = (seed, live.clone());
    // the same deck (every move on a round shares it), card for card
    let cached = h.drawn.lock().ok().and_then(|m| m.get(&key).and_then(|v| v.iter().find(|x| x.0 == start.deck).map(|x| (x.1.clone(), x.2.clone()))));
    let (cards, deck) = match cached {
        Some(x) => x,
        None => {
            let _u = crate::progress::uncounted();
            let (hand, deck) = h.deal(&start.hand, &start.deck, &live, &mut Rng::new(seed));
            let cards: Vec<Card> = h.pos.iter().map(|&p| hand[p]).collect();
            if let Ok(mut m) = h.drawn.lock() {
                m.entry(key).or_default().push((start.deck.clone(), cards.clone(), deck.clone()));
            }
            (cards, deck)
        }
    };
    let mut hand = start.hand.clone();
    for (k, &p) in h.pos.iter().enumerate() {
        if live[k] {
            hand[p] = cards[k];
        }
    }
    // a consumable used first, done to what the round drew
    for (effect, places) in &start.changes {
        hand = effect_on(b, &hand, *effect, places);
    }
    Some(RoundStart { hand, deck, hidden: None, changes: vec![], ..start.clone() })
}

impl RoundStart {
    /// This round in progress with its hand as the round's last draw left it: the cards it lacks
    /// of its hand size wait for the draw after its next play or discard (`short`); an empty
    /// hand is filled at once, and so is a fresh round's (its first deal, state_events.lua
    /// `new_round`)
    pub fn dealt(self) -> RoundStart {
        let short = if self.hand.is_empty() || self.fresh { 0 } else { (self.hand_size.max(1) as usize).saturating_sub(self.hand.len()) };
        RoundStart { short, ..self }
    }

    /// The round in progress at a simulated decision on `hand` (as the round's last draw left
    /// it, `dealt`)
    fn at_decision(hand: &[Card], deck: &[Card], size: usize, hands: i64, discards: i64, scored: f64, target: f64) -> RoundStart {
        RoundStart { hand: hand.to_vec(), deck: deck.to_vec(), hand_size: size as i64, hands, discards, scored, target, fresh: false, ..Default::default() }.dealt()
    }

    /// How many cards the round's first draw fills `hand` to, of `size` (`short`): all of them
    /// into an empty hand
    fn first_fill(&self, hand: &[Card], size: usize) -> usize {
        if hand.is_empty() { size } else { size.saturating_sub(self.short) }
    }

    /// The hands and discards the round is played with on `b`: a fresh round's as its blind is
    /// set on it (`Board::at_blind_set`: the boss's, then Burglar's), a
    /// round in progress its own, set when it started.
    pub fn hands_on(&self, b: &Board) -> (i64, i64) {
        let (_, s) = b.at_blind_set(self);
        (s.hands, s.discards)
    }
}

#[derive(Debug, Clone)]
pub struct RoundResult {
    pub total: f64,
    /// Beaten on score (Mr. Bones' save not counted).
    pub won: bool,
    /// Lost, but Mr. Bones would save it (one save, then he's gone).
    pub saved: bool,
    pub best_hand: f64,
    /// Hands played (type, score, whether it was a junk hand played to dig).
    pub plays: Vec<(HandType, f64, bool)>,
    /// Money earned while scoring (Lucky cards, gold seals, …).
    pub money: f64,
    /// Hands not used when it was won (each pays at cash out).
    pub hands_left: i64,
    /// Discards not used when it was won (a deck that pays for them, Green Deck, pays at cash out)
    pub discards_left: i64,
    /// Planets from Blue Seal cards held at the end of a won round.
    pub planets: f64,
    /// The most a card drawn this round adds (`RoundGoals::seen`)
    pub seen: f64,
    /// What its hands and discards changed on the jokers (`RoundGoals::grown`)
    pub grown: Grown,
}

impl RoundResult {
    /// What the round pays for how it was played, as the game pays it: its `money` (scoring,
    /// discards, the round's end: Gold cards held, the jokers' `calculate_dollar_bonus`) and, won,
    /// `per_hand` for each hand left and `per_discard` for each discard left (state_events.lua
    /// `G.FUNCS.evaluate_round`, `modifiers.money_per_hand` and `money_per_discard`). The blind's
    /// reward and interest aren't how it was played.
    pub fn cash(&self, per_hand: f64, per_discard: f64) -> f64 {
        self.money + if self.won { self.hands_left as f64 * per_hand + self.discards_left as f64 * per_discard } else { 0.0 }
    }
}

/// Cards drawn from the top of `deck` until `hand` holds `size`, each face down where the boss
/// on `b` turns it down (`Board::stays_flipped`: The House's first deal and The Fish's after a
/// play read from the board's round state; The Wheel's rolls on `flips`), else as the deck has it
/// (face up). Then `BlindRules::prepped` cleared, as blind.lua `Blind:drawn_to_hand` does after
/// every draw to hand.
fn draw(b: &mut Board, hand: &mut Vec<Card>, deck: &mut Vec<Card>, size: usize, flips: &mut Rng) {
    while hand.len() < size {
        match deck.pop() {
            Some(mut c) => {
                if b.stays_flipped(&c, hand.len(), flips) {
                    c.face_down = true;
                }
                hand.push(c);
            }
            None => break,
        }
    }
    b.blind.prepped = false;
}

/// The most cards a dig throws: 5, each drawn anew; 1 where the draw is the same however many are
/// thrown (`score::fixed_draw`), as every card more leaves the hand smaller (not weighed: what a score
/// makes of fewer cards held, Blackboard, or of the cards thrown, Castle)
fn dig_most(b: &Board) -> usize {
    if score::fixed_draw(b).is_some() { 1 } else { 5 }
}

/// The stream The Wheel's rolls on a round's draws come from (`draw`): the round's own, not drawn
/// from (as `deal_hidden`'s), so its deals, rolls and The Hook's picks stay as they were
fn flip_stream(rng: &Rng) -> Rng {
    Rng::new(rng.clone().next_u64() ^ 0x7768_6565_6c66)
}

/// Chance of holding `need` cards of a suit after `draws` digs, each replacing up to 5
/// off-suit cards (a discard, or a junk hand played to dig). Exact hypergeometric DP
/// over (held, suited left in deck, deck size); adapted from balatro-agent's
/// `tools/balatro_state.py::flush_odds`.
pub fn flush_odds(hold: usize, deck_suit: usize, deck_size: usize, hand_size: usize, need: usize, draws: usize) -> f64 {
    let make = || flush_odds_uncached(hold, deck_suit, deck_size, hand_size, need, draws);
    if hold.max(hand_size).max(need).max(draws) > 0xff || deck_suit.max(deck_size) > 0x3ff {
        return make();
    }
    let key = [(deck_suit, 10), (deck_size, 10), (hand_size, 8), (need, 8), (draws, 8)].iter().fold(hold as u64, |k, &(x, bits)| k << bits | x as u64);
    odds_seen(key | 1 << 63, make)
}

/// The odds `key` stands for: the same draws recur constantly across plans and simulations, so each
/// thread keeps them
fn odds_seen(key: u64, make: impl FnOnce() -> f64) -> f64 {
    type Seen = std::collections::HashMap<u64, f64, std::hash::BuildHasherDefault<OneWord>>;
    thread_local! {
        static SEEN: std::cell::RefCell<Seen> = std::cell::RefCell::new(Seen::default());
    }
    if let Some(p) = SEEN.with(|s| s.borrow().get(&key).copied()) {
        return p;
    }
    let p = make();
    SEEN.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() > 400_000 {
            s.clear();
        }
        s.insert(key, p);
    });
    p
}

/// A hasher for keys that are one number (`odds_seen`): a multiply, no more
#[derive(Default)]
struct OneWord(u64);

impl std::hash::Hasher for OneWord {
    fn finish(&self) -> u64 {
        // the product's high bits mix every bit of the key; fold them into the low ones
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &x in bytes {
            self.0 = (self.0.rotate_left(8) ^ x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0 ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    }
}

/// The number of ways to choose `k` of `n` (0 when `k > n`)
fn comb(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    (0..k).fold(1.0, |acc, i| acc * (n - i) as f64 / (i + 1) as f64)
}

fn flush_odds_uncached(hold: usize, deck_suit: usize, deck_size: usize, hand_size: usize, need: usize, draws: usize) -> f64 {
    // a BTreeMap: the sum below in a fixed order, so the odds are the same to the last bit
    // every time (a HashMap's order differs per map, and near-ties between plans flipped)
    use std::collections::BTreeMap;
    let mut dist: BTreeMap<(usize, usize, usize), f64> = BTreeMap::from([((hold, deck_suit, deck_size), 1.0)]);
    for _ in 0..draws {
        let mut next: BTreeMap<(usize, usize, usize), f64> = BTreeMap::new();
        for (&(h, s, d), &pr) in &dist {
            let k = 5.min(hand_size.saturating_sub(h)).min(d);
            if h >= need || k == 0 {
                *next.entry((h, s, d)).or_default() += pr;
                continue;
            }
            let total = comb(d, k);
            for x in 0..=k.min(s) {
                let q = comb(s, x) * comb(d - s, k - x) / total;
                if q > 0.0 {
                    *next.entry((h + x, s - x, d - k)).or_default() += pr * q;
                }
            }
        }
        dist = next;
    }
    dist.iter().filter(|((h, _, _), _)| *h >= need).map(|(_, p)| p).sum()
}

/// What the round simulation decided to do with the current hand.
#[derive(Debug, Clone)]
enum Action {
    /// cards, and whether this is a junk hand played only to dig
    Play(Vec<usize>, bool),
    Discard(Vec<usize>),
}

/// Cards that pay at the end of the round while held (`pays_at_end`) stay out of play as long
/// as the rest of the hand keeps you on pace for the target; then the usual policy decides
/// with the rest. Under The Mouth, the first hand it plays is the one worth locking
/// (`lock_instead`).
fn decide(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize) -> Action {
    decide_with(b, hand, deck, hands, discards, need, size, None)
}

/// `decide`, with the whole hand's search when it was already made (`HandParts` of `hand`)
#[allow(clippy::too_many_arguments)]
fn decide_with(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize, parts: Option<&HandParts>) -> Action {
    // every simulated decision: counted, and where an analysis asked to stop does (`progress`)
    crate::progress::decision();
    let keep = pays_at_end(b, hand);
    if !keep.is_empty() && hands > 1 {
        let free: Vec<usize> = (0..hand.len()).filter(|i| !keep.contains(i)).collect();
        let cards: Vec<Card> = free.iter().map(|&i| hand[i]).collect();
        // their search shared by the pace and the decision
        let rest = parts.map_or_else(|| HandParts::new(b, &cards), |p| p.within(&free, &cards));
        let every: Vec<usize> = (0..cards.len()).collect();
        if rest.best(&every).is_some_and(|p| playing_on(b, &cards, &p, hands) >= need) {
            let act = decide_cards_with(b, &cards, deck, hands, discards, need, size.saturating_sub(keep.len()).max(1), true, Some(&rest), true);
            return match lock_instead(b, &cards, hands, discards, need, act) {
                Action::Play(v, d) => Action::Play(v.into_iter().map(|k| free[k]).collect(), d),
                Action::Discard(v) => Action::Discard(v.into_iter().map(|k| free[k]).collect()),
            };
        }
    }
    let act = decide_cards_with(b, hand, deck, hands, discards, need, size, true, parts, true);
    lock_instead(b, hand, hands, discards, need, act)
}

/// The deals `lock_deals` scores each hand type on: a budget (32 won 0.2 points of rounds less on
/// average, 128 the same, 2026-12-24)
const LOCK_DEALS: usize = 64;

/// The rests of a round `lock_instead` puts together from those deals for each hand type: a budget
const LOCK_ROUNDS: usize = 256;

/// What coming near the score needed counts for beside reaching it in `lock_instead` (a share of
/// a won round): it only orders the hands where none is likely to win (heuristic)
const LOCK_NEAR: f64 = 0.05;

/// The hands a round of The Mouth is read on (`lock_deals`), dealt when a simulated round first
/// comes to lock its hand there: most rounds whose boss could be The Mouth meet another
pub struct LockDeals {
    given: (Board, RoundStart),
    dealt: std::sync::OnceLock<Option<std::sync::Arc<Dealt>>>,
}

impl LockDeals {
    fn of(b: &Board, start: &RoundStart) -> std::sync::Arc<LockDeals> {
        std::sync::Arc::new(LockDeals { given: (Board { lock_deals: None, ..b.clone() }, start.clone()), dealt: Default::default() })
    }

    fn dealt(&self) -> Option<&Dealt> {
        self.dealt.get_or_init(|| lock_deals_of(&self.given.0, &self.given.1)).as_deref()
    }
}

/// For each deal, each hand type's (`HandType as usize`) best play as dealt and after one discard
/// toward it: its average over the rolls (0: it can't be made)
type DealtPlays = Vec<[[f64; 2]; 12]>;

/// What each hand type scores on hands dealt from a round's cards (`lock_deals`)
struct Dealt {
    /// the board they're scored on: the round's as it starts
    board: Board,
    pile: Vec<Card>,
    size: usize,
    /// at each place of the cycle a joker counts the run's hands by (`Joker::hands_cycle`: Loyalty
    /// Card), by the run's hands played modulo the cycle; one without such a joker
    at: Vec<std::sync::OnceLock<DealtPlays>>,
}

impl Dealt {
    /// The deals as the hand made after `hands_played` hands of the run scores them
    fn plays(&self, hands_played: i64) -> &DealtPlays {
        let place = hands_played.rem_euclid(self.at.len() as i64);
        self.at[place as usize].get_or_init(|| {
            let mut later = Board { hands_played: place, ..self.board.clone() };
            // a later hand repeats the type locked (Card Sharp pays on it)
            for l in &mut later.levels {
                l.played_this_round = l.played_this_round.max(1);
            }
            lock_plays(&later, &self.pile, self.size)
        })
    }
}

/// Named only: what a board is told apart by (`leaf_deals`) doesn't read them
impl std::fmt::Debug for LockDeals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LockDeals")
    }
}

/// Each hand type's best play of `hand` (of up to `ALL_MOVES_MAX` cards): its score with every
/// roll failing (0: it can't be made) and its cards, as a mask
fn type_plays(b: &Board, hand: &[Card]) -> [(f64, u32); 12] {
    let mut scored = Vec::new();
    best_play_among(b, hand, (1 << hand.len()) - 1, true, None, Some(&mut scored), false);
    let mut out = [(0.0, 0); 12];
    for (mask, h, _, _, floor, ..) in scored {
        if floor > out[h as usize].0 {
            out[h as usize] = (floor, mask);
        }
    }
    out
}

/// `LOCK_DEALS` hands of `start`'s size dealt from all its cards (hand and pile, in a fixed order,
/// on a seed of their own), each hand type's best score on each: as dealt, and after one dig that
/// keeps the cards toward it (the ranks held twice or more, else the highest card; the suit held
/// most; the straight's run held most) and draws up to 5 others anew. `b`, `start`: the round with
/// its blind set. They don't read the hand held, so every round of a start shares them:
/// remembered by all that goes in. None where The Mouth isn't being played with no hand locked, or
/// the hand is too big to search so often.
fn lock_deals(b: &Board, start: &RoundStart) -> Option<std::sync::Arc<Dealt>> {
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    use std::sync::{Arc, LazyLock, Mutex, OnceLock};
    type Cache = Mutex<HashMap<u64, Arc<Dealt>>>;
    static CACHE: LazyLock<Cache> = LazyLock::new(Default::default);
    let size = start.hand_size.max(1) as usize;
    if !b.next_hand_locks() || start.hands <= 1 || size > ALL_MOVES_MAX {
        return None;
    }
    let mut pile: Vec<Card> = start.hand.iter().chain(start.deck.iter()).copied().collect();
    pile.sort_by(Card::order_cmp);
    // (the hands played so far left out: `Dealt::plays` is asked at a count)
    let places = b.jokers.iter().find_map(Joker::hands_cycle).unwrap_or(1);
    let board = Board { hands_left: start.hands, discards_left: start.discards, hands_played: 0, goals: None, lock_deals: None, ..b.clone() };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (serde_json::to_string(&board).unwrap_or_default(), size).hash(&mut h);
    for c in &pile {
        c.order_key().hash(&mut h);
    }
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() > 1024 {
        cache.clear();
    }
    Some(cache.entry(h.finish()).or_insert_with(|| {
        Arc::new(Dealt { board, pile, size, at: (0..places).map(|_| OnceLock::new()).collect() })
    }).clone())
}

/// `lock_deals` of a round as it's given: a fresh one with its blind set, the random part left out,
/// The Mouth among the bosses it can be (`RoundStart::pool`) taken as drawn
fn lock_deals_of(b: &Board, start: &RoundStart) -> Option<std::sync::Arc<Dealt>> {
    if !start.fresh {
        return lock_deals(b, start);
    }
    let (b, start) = b.at_blind_set(&RoundStart { blind: "bl_mouth".into(), pool: None, ..start.clone() });
    lock_deals(&b, &start)
}

/// `b` with The Mouth's deals of the first of `rounds` played there (`LockDeals`): found once
/// for the rounds simulated from them, and shared by those chained one after another, where each
/// run reaches The Mouth on a board of its own that would deal anew (`lock_instead` reads the
/// deals by what the board has become since). A round under way keeps the ones its board carries
pub(crate) fn with_lock_deals<'a>(b: &'a Board, rounds: &[RoundStart]) -> std::borrow::Cow<'a, Board> {
    use std::borrow::Cow;
    let mouth = |r: &&RoundStart| if r.fresh { r.blind == "bl_mouth" || r.pool.as_ref().is_some_and(|p| p.iter().any(|x| x.0 == "bl_mouth")) } else { b.next_hand_locks() };
    match rounds.iter().find(mouth) {
        Some(r) if r.fresh || b.lock_deals.is_none() => Cow::Owned(Board { lock_deals: Some(LockDeals::of(b, r)), ..b.clone() }),
        _ => Cow::Borrowed(b),
    }
}

/// `mean_score` of `play`, in one scoring pass where it asks for no roll
fn lock_score(b: &Board, hand: &[Card], play: &[usize]) -> f64 {
    let meta = score::BoardMeta::of(b);
    let played: Vec<Card> = play.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !play.contains(i)).map(|i| hand[i]).collect();
    let info = hand::detect(&played, meta.flags);
    let mut probe = score::Probe { asked: false };
    let score = score::score_eval_with_meta(b, &meta, &played, &held, info, &mut probe).score;
    if probe.asked { mean_score(b, hand, play, f64::NEG_INFINITY) } else { score }
}

/// `lock_deals`' plays, dealt from `pile`
fn lock_plays(b: &Board, pile: &[Card], size: usize) -> Vec<[[f64; 2]; 12]> {
    let f = b.rule_flags();
    let runs = straight_runs(if f.four_fingers { 4 } else { 5 }, f.shortcut);
    let suited = |h: HandType| matches!(h, HandType::Flush | HandType::StraightFlush | HandType::FlushHouse | HandType::FlushFive);
    let mut rng = Rng::new(0x6d_6f75_7468);
    let mut order: Vec<usize> = (0..pile.len()).collect();
    // each type's best play of the cards at `at`
    let plays_at = |at: &[usize]| -> [f64; 12] {
        let hand: Vec<Card> = at.iter().map(|&i| pile[i]).collect();
        type_plays(b, &hand).map(|(floor, mask)| {
            if floor > 0.0 { lock_score(b, &hand, &mask_cards(mask as u64)) } else { 0.0 }
        })
    };
    (0..LOCK_DEALS)
        .map(|_| {
            shuffle(&mut order, &mut rng);
            let (at, rest) = order.split_at(size.min(pile.len()));
            let hand: Vec<Card> = at.iter().map(|&i| pile[i]).collect();
            let mut out = plays_at(at).map(|p| [p; 2]);
            let ids: Vec<i32> = (0..hand.len()).map(|i| hand::card_id(&hand[i], i)).collect();
            let mut sets: Vec<usize> = (0..hand.len()).filter(|&i| ids.iter().filter(|&&x| x == ids[i]).count() >= 2).collect();
            if sets.is_empty() {
                sets.extend((0..hand.len()).max_by_key(|&i| ids[i]));
            }
            let suit = Suit::ALL.iter().map(|&s| (0..hand.len()).filter(|&i| hand::is_suit(&hand[i], s, false, true, f.smeared)).collect::<Vec<_>>()).max_by_key(Vec::len);
            let run = runs.iter().map(|run| run.iter().filter_map(|&r| ids.iter().position(|&x| x == if r == 1 { 14 } else { r })).collect::<Vec<_>>()).max_by_key(Vec::len);
            // each kept set, and the hands it's kept toward
            let straight = |h: HandType| h == HandType::Straight;
            for (keep, aim) in [(sets, 0), (suit.unwrap_or_default(), 1), (run.unwrap_or_default(), 2)] {
                let mut toss: Vec<usize> = (0..hand.len()).filter(|i| !keep.contains(i)).collect();
                toss.sort_by(|&x, &y| hand[x].own_chips().total_cmp(&hand[y].own_chips()).then(x.cmp(&y)));
                let mut dug = at.to_vec();
                for (&i, &c) in toss.iter().take(5).zip(rest) {
                    dug[i] = c;
                }
                let plays = plays_at(&dug);
                for h in HandType::ALL.into_iter().filter(|&h| aim == if suited(h) { 1 } else if straight(h) { 2 } else { 0 }).map(|h| h as usize) {
                    if plays[h] > out[h][1] {
                        out[h][1] = plays[h];
                    }
                }
            }
            out
        })
        .collect()
}

/// Under The Mouth with no hand locked yet, the hand to lock in place of the play `act` the policy
/// chose by its points: the round's later hands score only as the type played first, so what
/// counts is how often it can be made again. Each type's best play now, then `LOCK_ROUNDS` rests
/// of the round put together from the round's deals (`lock_deals`: each later hand one deal's best
/// play of that type, a discard spent where it can't be made, and where it still can't, a junk
/// hand played that keeps the cards toward it), the same deals for every type: the one that
/// reaches `need` most often (then nearest, `LOCK_NEAR`), the policy's own on a tie. A deal's score
/// is taken by what the play made now scores against the round's first board (its rolls on average,
/// the jokers as the round's discards left them). A heuristic: each later hand is a whole new deal
/// (what a play leaves is weaker, so High Card reads too well, most on rounds of many hands), the
/// jokers' growth over the later hands isn't counted, nor what pays by the hands or discards left (Acrobat, Dusk, Banner, Mystic Summit), nor
/// whether to discard first (the policy's own choice).
fn lock_instead(b: &Board, hand: &[Card], hands: i64, discards: i64, need: f64, act: Action) -> Action {
    let (Action::Play(own, _), Some(deals)) = (&act, &b.lock_deals) else { return act };
    if own.is_empty() || !b.next_hand_locks() || hands <= 1 || hand.len() > ALL_MOVES_MAX {
        return act;
    }
    let Some(deals) = deals.dealt() else { return act };
    // each later hand's deals, at its own count of hands played
    let later: Vec<&DealtPlays> = (1..hands).map(|k| deals.plays(b.hands_played + k)).collect();
    let own_hand = hand::detect(&picked(hand, own), b.rule_flags()).hand;
    let now = type_plays(b, hand);
    // (the round's own targets, drawn anew each round of a chain: Ancient Joker's suit, The Idol's
    // card; and where a later round's hands played stand, `board_in_round`: Loyalty Card's ×4 on the
    // hand made now pays on no other; so `by` below holds what the round changed)
    let start = Board { hands_played: b.hands_played, idol: b.idol, mail_rank: b.mail_rank, ancient_suit: b.ancient_suit, castle_suit: b.castle_suit, ..deals.board.clone() };
    // the deals the later hands get in each rest, the same for every type
    let n = LOCK_DEALS;
    let mut rng = Rng::new(0x6c6f_636b);
    let drawn: Vec<usize> = (0..LOCK_ROUNDS * (hands - 1) as usize).map(|_| rng.below(n)).collect();
    let worth = |h: HandType, play: &[usize]| -> f64 {
        let mean = lock_score(b, hand, play);
        let first = lock_score(&start, hand, play);
        let by = if first > 0.0 { mean / first } else { 1.0 };
        let round = |rest: &[usize]| {
            let (mut total, mut digs, mut kept) = (mean, discards, false);
            for (&deal, plays) in rest.iter().zip(&later) {
                let mut at = deal;
                let mut score = plays[at][h as usize][kept as usize];
                while score <= 0.0 && digs > 0 {
                    // (another deal for a second discard: one dig more on the cards kept)
                    at = if kept { (at + 1) % n } else { at };
                    (digs, kept) = (digs - 1, true);
                    score = plays[at][h as usize][1];
                }
                kept = score <= 0.0;
                total += by * score;
            }
            (total >= need) as u8 as f64 + LOCK_NEAR * (total / need).min(1.0)
        };
        drawn.chunks(hands as usize - 1).map(round).sum()
    };
    let most: f64 = (0..LOCK_ROUNDS).map(|_| 1.0 + LOCK_NEAR).sum();
    let mut best = (worth(own_hand, own), None);
    for h in HandType::ALL.into_iter().filter(|&h| now[h as usize].0 > 0.0) {
        // (the score reached in every rest: none does better)
        if best.0 >= most {
            break;
        }
        let play = with_fillers(b, hand, &mask_cards(now[h as usize].1 as u64));
        let w = worth(h, &play);
        if w > best.0 {
            best = (w, Some(play));
        }
    }
    best.1.map_or(act, |play| Action::Play(play, false))
}

/// Whether the best play in `hand` scores more with no discards left than with the board's
/// discards (jokers that pay by discards left, scored by the engine; e.g. Mystic Summit pays
/// with none left, Banner per discard kept).
pub fn scores_more_without_discards(b: &Board, hand: &[Card]) -> bool {
    best_play(b, hand).is_some_and(|p| burn_pays(b, &Scorer::of(b), hand, &p.cards))
}

/// Whether `play` (cards of `hand`) scores more with no discards left than with the board's:
/// two scoring passes, cheap enough for every decision.
fn burn_pays(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize]) -> bool {
    burn_scores(b, scorer, hand, play).is_some_and(|(now, none)| none > now * 1.001)
}

/// Whether `play` (cards of `hand`) scores differently with no discards left than with the
/// board's (a joker reads the count: Banner, Mystic Summit)
fn burn_reads(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize]) -> bool {
    burn_scores(b, scorer, hand, play).is_some_and(|(now, none)| none != now)
}

/// `play` (cards of `hand`) scored with the board's discards left and with none (every roll
/// failing); None with no discards left, nothing played or no joker that reads the count
fn burn_scores(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize]) -> Option<(f64, f64)> {
    if b.discards_left <= 0 || play.is_empty() || !score::discards_left_read(b) {
        return None;
    }
    let (none, burnt) = none_left(b, scorer, true)?;
    let played: Vec<Card> = play.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !play.contains(i)).map(|i| hand[i]).collect();
    let info = scorer.detect(&played);
    let now = scorer.score(b, &played, &held, info).score;
    Some((now, burnt.score(&none, &played, &held, info).score))
}

/// What the hand a dig leaves counts in a chase (`chase`). On the round's last hand: `sure`, the
/// share of the cards drawn beside it with which it surely reaches the score needed (seen before
/// the next decision, which then plays it; a draw that also makes the plan counts in both, which
/// moves nothing measurable: gap 6), and `rest`, what it counts with the others (the score
/// needed times the rolls that reach it, unknown until it's played). In points, `sure` is 0 and
/// `rest` its average.
#[derive(Clone, Copy)]
struct Left {
    sure: f64,
    rest: f64,
}

impl Left {
    /// what it counts where the chase, with cards that don't surely reach, is worth `rest`
    fn or(self, rest: f64, last: Option<f64>) -> f64 {
        last.map_or(rest, |need| self.sure * need + (1.0 - self.sure) * rest)
    }

    /// what it counts played
    fn played(self, last: Option<f64>) -> f64 {
        self.or(self.rest, last)
    }
}

/// `b` with none of its discards left, where `burns` and there are some: what a play scores once they
/// are burned (`scorer`: `b`'s)
fn none_left(b: &Board, scorer: &Scorer, burns: bool) -> Option<(Board, Scorer)> {
    (burns && b.discards_left > 0).then(|| {
        let mut z = b.clone();
        z.discards_left = 0;
        let s = Scorer::with(&z, scorer.meta, false);
        (z, s)
    })
}

/// On the round's last hand, what playing `played` beside `held` counts (`reached`): the share of
/// its samples (`reach_samples`) that reach `need`, each at the better of the discards left and
/// none where `burns` (as a plan's completions, `aim_score`). Surely (`Left::sure`): by what the
/// play surely scores (`ScoreEval::sure`), whatever is rolled and whichever cards The Hook takes;
/// a Hook's average that reaches counts in `Left::rest`. Playing now holds only cards it knows; the
/// hand a dig leaves also `fill` cards drawn from the pile (`ends`: the score reads held cards), a
/// draw each sample. One sample is enough with neither a roll nor a card to draw.
#[allow(clippy::too_many_arguments)]
fn play_reach(b: &Board, scorer: &Scorer, played: &[Card], held: &[Card], need: f64, burns: bool, ends: Option<&Ends>, fill: usize) -> Left {
    let info = scorer.detect(played);
    let none = none_left(b, scorer, burns);
    // what the play surely scores on one of the boards, and its floor (under The Hook its average)
    let floor = |z: &(Board, Scorer), with: &[Card]| {
        let x = z.1.score(&z.0, played, with, info);
        (x.sure, x.score)
    };
    let now = scorer.score(b, played, held, info);
    let first = (now.sure, now.score);
    // rolls that can't raise the score (they pay money) aren't sampled
    let random = now.asked && scorer.on(b, played, held, info, &mut crate::engine::Lucky) > first.1;
    let draws = ends.filter(|_| fill > 0);
    let n = if random || draws.is_some() { reach_samples(ends) } else { 1 };
    let mut rolls = Rng::new(0x6d65616e);
    let mut with = Vec::with_capacity(held.len() + fill);
    with.extend_from_slice(held);
    // (the board as it is, no roll to sample: the cards drawn aren't listed)
    let told = draws.filter(|_| !random && none.is_none()).map(|e| DrawnBeside::of(b, scorer, played, info, held, e));
    // samples that reach whatever is rolled, and those that reach on their roll
    let (mut sure, mut hits) = (0, 0);
    // the two boards' floors, worked out once where no card is drawn
    let mut floors = (first, none.as_ref().map(|z| floor(z, held)));
    for s in 0..n {
        if let Some(d) = &told {
            let now = d.score(fill, s);
            floors.0 = (now.sure, now.score);
        } else if let Some(e) = draws {
            with.truncate(held.len());
            e.draw_into(&[], fill, s, &mut with);
            let now = scorer.score(b, played, &with, info);
            floors = ((now.sure, now.score), none.as_ref().map(|z| floor(z, &with)));
        }
        let (now, burnt) = floors;
        // the better of the two boards, on the same roll
        let mut same = rolls.clone();
        let rolled = |z: &Board, on: &Scorer, r: &mut Rng| on.on(z, played, &with, info, r);
        let x = if random { rolled(b, scorer, &mut rolls) } else { now.1 };
        if now.0 >= need || burnt.is_some_and(|y| y.0 >= need) {
            sure += 1;
        } else if x >= need || none.as_ref().zip(burnt).is_some_and(|(z, y)| (if random { rolled(&z.0, &z.1, &mut same) } else { y.1 }) >= need) {
            hits += 1;
        }
    }
    Left { sure: sure as f64 / n as f64, rest: if sure < n { need * hits as f64 / (n - sure) as f64 } else { 0.0 } }
}

/// The heuristic play/discard policy (labelled as a heuristic everywhere it shows):
/// - while safe, cash the discard that pays most (`discard_money`); the last discard right
///   before the round ends;
/// - with discards left and a best play that scores more with none left, discard first;
/// - play the best hand if it surely wins, if it's the last hand and no discard is left, or if
///   playing on keeps pace (`playing_on`: its average now, then the best play of the same
///   cards each hand after, on the board the hand before leaves);
/// - otherwise, if digging for a hand (`aims`: a flush, a straight, a straight flush, one
///   more of a rank, a Full House) is worth more than playing on (`chase`: the round's
///   expected points, dig by dig as this policy plays it; on the round's last hand its chance
///   to reach the score still needed), throw away the cards outside it:
///   with a discard, or by playing them as a junk hand once discards are gone;
/// - otherwise discard the cards outside the best play and hope to improve it.
///
/// Cards that add to the best play while held (`held_value`) are never thrown away.
/// `burn`: whether to check if burning discards pays (off inside that check itself, which digs
/// whatever the pace and cashes no paying discard).
#[allow(clippy::too_many_arguments)]
fn decide_cards(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize, burn: bool) -> Action {
    decide_cards_with(b, hand, deck, hands, discards, need, size, burn, None, true)
}

/// `decide_cards`, with the best plays of `hand` and its parts already worked out (`given`);
/// `reach`: on the round's last hand, whether plans are weighed by reaching the score needed
/// (`chase`), else in points
#[allow(clippy::too_many_arguments)]
fn decide_cards_with(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize, burn: bool, given: Option<&HandParts>, reach: bool) -> Action {
    match policy_core(b, hand, deck, hands, discards, need, size, burn, given, reach, None) {
        PolicyOut::Act(a) => a,
        PolicyOut::Values(_) => unreachable!("asked for no values"),
    }
}

/// What the policy's own estimates make of each of `acts` on `hand` (`policy_core`'s values):
/// the round's expected points from here (on its last hand, the score still needed times the
/// chance to reach it; with `reach` off, in points there too, as the policy weighs it where
/// nothing reaches), as its decision weighs playing on against a plan's chase. A heuristic
/// (the policy's), labelled where it decides: the face-down choice (`decide_unseen`).
#[allow(clippy::too_many_arguments)]
fn policy_estimates(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize, given: Option<&HandParts>, reach: bool, acts: &[Action]) -> Vec<f64> {
    match policy_core(b, hand, deck, hands, discards, need, size, true, given, reach, Some(acts)) {
        PolicyOut::Values(v) => v,
        PolicyOut::Act(_) => unreachable!("asked for values"),
    }
}

/// The policy's decision (`decide_cards_with`), or with `ask` its estimate of each decision asked
/// (`policy_estimates`)
enum PolicyOut {
    Act(Action),
    Values(Vec<f64>),
}

/// `decide_cards_with`'s body; `ask`: the decisions to value instead of deciding (`policy_estimates`)
#[allow(clippy::too_many_arguments)]
fn policy_core(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, need: f64, size: usize, burn: bool, given: Option<&HandParts>, reach: bool, ask: Option<&[Action]>) -> PolicyOut {
    use PolicyOut::Act;
    // where every draw is as many cards whatever the hand holds, the hand a dig leaves is one card
    // less (`dig_most`) and those drawn, not its size
    let fixed = score::fixed_draw(b);
    let size = fixed.map_or(size, |n| (hand.len() + n).saturating_sub(dig_most(b)));
    // the best plays of this hand and of its parts (`HandParts`)
    let own;
    let parts = match given {
        Some(p) => p,
        None => {
            own = HandParts::new(b, hand);
            &own
        }
    };
    let whole: Vec<usize> = (0..hand.len()).collect();
    // every card here is read as seen: a round's face-down cards come as one draw of what they
    // could be (`decide_unseen`, gap 25 (a))
    let scorer: &Scorer = parts.scorer();
    let Some(best) = parts.best(&whole) else { return ask.map_or(Act(Action::Play(vec![], false)), |a| PolicyOut::Values(vec![0.0; a.len()])) };
    // (its fillers are searched only where it's what the policy does)
    let play_best = || Action::Play(fillers_with(b, scorer, hand, &best.cards), false);
    // Discards that pay money (`discard_money`, the engine's discard effects): while the
    // round is safe (on pace with this hand), cash the discard that pays most among those
    // whose remaining hand still keeps you on pace (held cards count too: Steel, Baron's
    // Kings). With one discard left, cash it right before the winning hand (or the last
    // one): more paying cards may come by then. A threshold, not yet weighed against the
    // round's value (`RoundGoals`): see the register in design.md.
    // playing on (`playing_on`): what the best play scores this hand and the best play of the
    // same cards each hand after, on the board the one before leaves; worked out once, when needed
    let on_cell = std::cell::OnceCell::new();
    let on = || *on_cell.get_or_init(|| playing_on_with(b, hand, &best, hands, true, true, parts.shortlist()));
    let all: Vec<usize> = (0..hand.len()).collect();
    let now = discards > 1 || best.surest >= need || hands <= 1;
    // the decisions below that aren't weighed by the round's points are made only when deciding
    let deciding = ask.is_none();
    if deciding && burn && now && discards > 0 && discard_money(b, hand, &all) > 0.0 && on() >= need {
        let n = hand.len().min(12);
        let key = |v: &[usize]| {
            let mut k: Vec<_> = v.iter().map(|&i| hand[i].order_key()).collect();
            k.sort();
            k
        };
        // every discard of up to 5 cards that pays, and in which every card adds money (a card
        // that pays nothing only thins your hand): most money first, fewer cards on a tie,
        // then a fixed order
        let mut paying: Vec<(Vec<usize>, f64)> = (1u32..(1 << n))
            .filter(|m| m.count_ones() <= 5)
            .filter_map(|m| {
                let v: Vec<usize> = (0..n).filter(|i| m & (1 << i) != 0).collect();
                let money = discard_money(b, hand, &v);
                let all_pay = || (0..v.len()).all(|k| {
                    let less: Vec<usize> = v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, &i)| i).collect();
                    discard_money(b, hand, &less) < money
                });
                (money > 0.0 && all_pay()).then_some((v, money))
            })
            .collect();
        paying.sort_by(|x, y| y.1.total_cmp(&x.1).then(x.0.len().cmp(&y.0.len())).then_with(|| key(&x.0).cmp(&key(&y.0))));
        let keeps_pace = |v: &[usize]| {
            let rest: Vec<Card> = (0..hand.len()).filter(|i| !v.contains(i)).map(|i| hand[i]).collect();
            keeps_pace(b, &rest, hands, need)
        };
        if let Some((v, _)) = paying.into_iter().take(16).find(|(v, _)| keeps_pace(v)) {
            return Act(Action::Discard(v));
        }
    }
    // the last hand is played now only when no discard is left: a discard is allowed with one
    // hand left (button_callbacks.lua `G.FUNCS.can_discard`: discards left and cards picked)
    // and draws back to hand size (`G.FUNCS.draw_from_deck_to_hand`), so throwing cards
    // outside the best play can only add to it; a hand that can't win yet digs first
    if deciding && best.surest >= need {
        // the winning play worth most by the round's goals, when it has goals (`finish_play`);
        // else the best play, or when it doesn't surely win, the best that does
        return Act(match b.goals.as_ref().and_then(|g| finish_among(b, parts.scorer(), g, hand, need, hands, &parts.plays())) {
            Some(v) => Action::Play(v, false),
            None if best.sure >= need => play_best(),
            None => surely_winning(hand, &parts.plays(), need).map_or_else(play_best, |v| Action::Play(v, false)),
        });
    }
    if deciding && ((hands <= 1 && discards <= 0) || deck.is_empty()) {
        return Act(play_best());
    }
    // When your best play scores more with no discards left (the engine knows which jokers
    // pay that way), discard before playing. Which cards: what the policy digs with when it's
    // behind (a flush chase when the odds are there, else what's outside the best play). The
    // discards are spent anyway, so keeping a draw costs nothing; being on pace only decides
    // whether to spend a discard, which the burn already has (inside it the policy digs whatever
    // the pace, toward the score still needed). Nothing to throw: play.
    if deciding && burn && discards > 0 && burn_pays(b, scorer, hand, &best.cards) {
        if let Action::Discard(v) = decide_cards(b, hand, deck, hands, discards, need, size, false) {
            return Act(Action::Discard(v));
        }
        return Act(play_best());
    }
    // Dig plans (`aims`): every hand you could dig for, each chased dig by dig as this policy
    // would (`chase`): the one whose chase is worth most, when that beats playing on (a later
    // hand played on is worth its average, `later`).
    // inside the burn's dig (`burn` off) the discards are spent anyway: never on pace
    let on_pace = burn && on() >= need;
    // where every dig grows the hand, it can score less for it (`dig_shrinks`): Blackboard's ×3 is
    // gone with a red card held, Green Joker loses Mult to the discard. Off pace, a discard is made only
    // where the best play after it averages more than the best play now (one hand ahead, heuristic:
    // weighed over the rest of the round instead, it won less, docs/design-history.md H127)
    if let Some(n) = fixed.filter(|_| deciding && burn && !on_pace && discards > 0 && hands > 1)
        && let Some((toss, false)) = dig_for(parts, best.cards.iter().fold(0, |m, &i| m | 1 << i), held_value(b, scorer, hand, &best.cards, deck).as_slice(), discards)
        && dig_shrinks(b, scorer, hand, deck, &toss, &best, n)
    {
        return Act(play_best());
    }
    let later = if hands > 1 { (on() - best.mean) / (hands - 1) as f64 } else { best.mean };
    // the cards worth holding (`held_value`), worked out only when needed
    let held_cell = std::cell::OnceCell::new();
    let held_keep = || held_cell.get_or_init(|| held_value(b, scorer, hand, &best.cards, deck));
    // When on pace, a hand is only chased if it's one card away and the best hand would spend
    // 2+ of its cards (playing it would break the draw); then only if clearly better
    // (`ON_PACE_MARGIN`).
    let eligible = |a: &Aim| {
        let breaks_draw = best.hand != a.hand && best.cards.iter().filter(|&&i| a.kept >> i & 1 != 0).count() >= 2;
        let one_away = a.groups().iter().map(|g| g.need).sum::<usize>() == 1;
        !on_pace || (breaks_draw && one_away)
    };
    // on the round's last hand only reaching the score needed counts (`chase`, `reached`); a
    // decision asked as if behind by any amount (an unbounded `need`: playing on's alternative)
    // has no score to reach and weighs points
    let last = (reach && hands <= 1 && need.is_finite()).then_some(need);
    // on the last hand a made hand is played after the discards left are burned when that scores
    // more (the burn above), as no later hand needs them: where a joker reads the count
    // (`burn_reads`), a plan's completions are scored so
    let burns = last.is_some() && burn_reads(b, scorer, hand, &best.cards);
    let plans = Plans::known(hand, deck, b.rule_flags(), last.is_some());
    let (pile, all) = (&plans.pile, &plans.aims);
    // When the score reads held cards (a card's own held effect, a joker on held cards,
    // Blackboard; the pile's cards too, as they may be drawn), what a plan's completion and the
    // hand its dig leaves hold beside them counts: the cards the dig leaves and those drawn into
    // the rest (`Ends`, `held_beside`)
    let ends_val = (!deck.is_empty() && (score::held_read(b, hand) || score::held_read(b, deck))).then(|| Ends::new(plans.draws(), size));
    let ends = ends_val.as_ref();
    let best_played: Vec<Card> = best.cards.iter().map(|&i| hand[i]).collect();
    let best_held: Vec<Card> = (0..hand.len()).filter(|i| !best.cards.contains(i)).map(|i| hand[i]).collect();
    let dug = Digs::new(b, scorer, hand, &best.cards, (&best_played, &best_held));
    // the policy's own discard when no chase goes, off pace with a discard left (`fallback_toss`;
    // none on pace or with none left), worked out once, when needed
    let toss_cell = std::cell::OnceCell::new();
    let toss = || toss_cell.get_or_init(|| if on_pace || discards <= 0 { vec![] } else { fallback_toss(parts, &best.cards, held_keep()) });
    // what that move spends, charged to playing on (`ChaseRound::spent`): the engine's whole step
    // for its discard (`dig_board`), as a dig's is charged to the chase
    let spent_cell = std::cell::OnceCell::new();
    let spent = || *spent_cell.get_or_init(|| spent_by(&dug, toss()));
    let round = ChaseRound { pile: deck.len(), size, fixed, hands, discards, need, best: best.mean, later, on_pace, takes: score::hook_takes(b, size), stays: 0, lift: 1.0, spent: 1.0, last, now: last.map_or(0.0, |n| play_reach(b, scorer, &best_played, &best_held, n, burns, ends, 0).played(last)) };
    // the first dig for each plan (`dig_for`), and the hand it leaves (its best play: what a
    // failed chase is left with)
    type Dig = Option<(Vec<usize>, bool)>;
    let digs: Vec<std::cell::OnceCell<Dig>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let dig_of = |k: usize| digs[k].get_or_init(|| dig_for(parts, all[k].kept, held_keep(), discards));
    // what a plan keeping `keep` holds beside its completion after a dig throwing `thrown`: with
    // `ends`, every card the dig leaves in hand, else the cards worth holding it leaves (the
    // policy's own digs never throw them)
    // (the cards worth holding first: a dig never throws them, `held_beside`)
    let order_cell = std::cell::OnceCell::new();
    let kept_order = || order_cell.get_or_init(|| -> Vec<usize> {
        let hk = held_keep();
        hk.iter().copied().chain((0..hand.len()).filter(|i| !hk.contains(i))).collect()
    });
    let kept_after = |keep: u64, thrown: &[usize]| -> Vec<usize> {
        let gone = Places::of(thrown);
        match ends {
            Some(_) => kept_order().iter().copied().filter(|&i| keep >> i & 1 == 0 && !gone.has(i)).collect(),
            None => held_keep().iter().copied().filter(|&i| !gone.has(i)).collect(),
        }
    };
    let kept_cells: Vec<std::cell::OnceCell<Vec<usize>>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let kept_of = |k: usize| kept_cells[k].get_or_init(|| kept_after(all[k].kept, dig_of(k).as_ref().map_or(&[][..], |d| &d.0[..])));
    // the board a plan's first dig leaves when it discards (`dig_board`): every hand of its
    // chase after that dig is scored there; `b` where the discard changes nothing a score reads
    let boards: Vec<std::cell::OnceCell<Option<std::rc::Rc<Dug>>>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let after_of = |k: usize| -> Option<&Dug> {
        boards[k]
            .get_or_init(|| match dig_of(k) {
                Some((v, false)) => dug.after(v),
                _ => None,
            })
            .as_deref()
    };
    let board_of = |k: usize| dug.on(after_of(k));
    // a plan's score, on its middle completion (the screen) or all of them (`aim_score`),
    // worked out once each
    let quick: Vec<std::cell::OnceCell<f64>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let full: Vec<std::cell::OnceCell<f64>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let full_of = |k: usize| *full[k].get_or_init(|| aim_score(board_of(k), &plans, k, hand, kept_of(k), ends, last, burns));
    // the screen: there every plan gets the full estimate, as one completion can't tell its share
    let quick_of = |k: usize| if last.is_some() { full_of(k) } else { *quick[k].get_or_init(|| aim_quick(board_of(k), &plans, k, hand, kept_of(k), ends)) };
    // the hand a dig throwing `thrown` leaves, played: its best play's average on the board the
    // dig leaves (`after`; none: `b`), or on the last hand its share that reaches the score
    // needed (`play_reach`), as the plans and playing now are counted there
    let left_after = |thrown: &[usize], after: Option<&Dug>| -> Left {
        let gone = Places::of(thrown);
        let rest = hand.len() - thrown.len();
        // the cards left but for those a play takes
        let beside = |play: &[usize]| -> Vec<Card> {
            let out = Places::of(play);
            hand.iter().enumerate().filter(|(i, _)| !gone.has(*i) && !out.has(*i)).map(|(_, c)| *c).collect()
        };
        // (one card thrown from a hand that grows, and with it the search: the best play, where the
        // dig leaves it, is taken as still the best, at what it scores without that card held; exact
        // where nothing reads the cards held)
        let kept = fixed.is_some() && !thrown.iter().any(|i| best.cards.contains(i));
        let p = if kept {
            let held = beside(&best.cards);
            let now = if ends.is_none() || thrown.is_empty() { 1.0 } else { held_ratio(b, scorer, &best_played, &best_held, &held) };
            Some(Play { mean: best.mean * now, ..best.clone() })
        } else if hand.len() <= MASK_MAX {
            parts.best_in(first_cards(hand.len()) & !gone.0 as u32)
        } else {
            parts.best(&(0..hand.len()).filter(|&i| !gone.has(i)).collect::<Vec<_>>())
        };
        p.map_or(Left { sure: 0.0, rest: 0.0 }, |p| {
            let played: Vec<Card> = p.cards.iter().map(|&i| hand[i]).collect();
            let held = beside(&p.cards);
            if let Some(need) = last {
                let fill = if thrown.is_empty() { 0 } else { size.saturating_sub(rest) };
                let (on, scorer) = dug.on(after);
                return play_reach(on, scorer, &played, &held, need, burns, ends, fill);
            }
            // its average on the board the dig leaves: the search's, by what that board's
            // score of it is to this one's
            let mean = after.map_or(p.mean, |d| p.mean * ratio((b, scorer), d, &played, &held));
            let rest = match ends {
                // the cards drawn after the dig held beside its play, on `HELD_DRAWS` draws
                Some(e) if !thrown.is_empty() => {
                    let count = e.size.saturating_sub(rest);
                    let (on, scorer) = dug.on(after);
                    let info = scorer.detect(&played);
                    let own = scorer.score(on, &played, &held, info).score;
                    let drawn = DrawnBeside::of(on, scorer, &played, info, &held, e);
                    let drawn = (0..HELD_DRAWS)
                        .map(|s| drawn.score(count, s).score)
                        .sum::<f64>()
                        / HELD_DRAWS as f64;
                    mean + drawn - own
                }
                _ => mean,
            };
            Left { sure: 0.0, rest }
        })
    };
    let left: Vec<std::cell::OnceCell<Left>> = all.iter().map(|_| std::cell::OnceCell::new()).collect();
    let left_of = |k: usize| *left[k].get_or_init(|| left_after(dig_of(k).as_ref().map_or(&[][..], |d| &d.0[..]), after_of(k)));
    // each plan's chase (`chase`): with the lesser plans it keeps alive (a lesser hand whose
    // cards it keeps), always on their full estimate (a middle completion can be far off: a
    // flush draw's may be a straight flush), and the hand it leaves
    // a lesser plan made inside plan `k`'s chase, in the hand `k`'s dig leaves (with `ends`): its
    // completion beside `k`'s other kept cards and what `k`'s dig leaves
    let in_chase: std::cell::RefCell<Vec<((usize, usize), f64)>> = Default::default();
    let lesser_of = |k: usize, j: usize| -> f64 {
        // its own estimate where its board is `k`'s (the boards are each plan's dig's)
        if ends.is_none() && std::ptr::eq(board_of(k).0, board_of(j).0) {
            return full_of(j);
        }
        if let Some(e) = in_chase.borrow().iter().find(|e| e.0 == (k, j)) {
            return e.1;
        }
        // `k`'s own cards first, then what its dig leaves (`held_beside` keeps them in that order);
        // on the board `k`'s dig leaves
        let kept: Vec<usize> = match ends {
            Some(_) => all[k].keep.iter().filter(|i| all[j].kept >> i & 1 == 0).chain(kept_of(k).iter().copied()).collect(),
            None => kept_of(j).clone(),
        };
        let v = aim_score(board_of(k), &plans, j, hand, &kept, ends, last, burns);
        in_chase.borrow_mut().push(((k, j), v));
        v
    };
    // a later hand played on after the dig: playing on's, by what the board the dig leaves
    // makes of the best play now against this board (`ratio`)
    let lift_of = |k: usize| after_of(k).map_or(1.0, |d| dug.lift(d));
    let run = |k: usize, score: &dyn Fn(usize) -> f64| {
        let lesser: Vec<(&Aim, f64)> = (0..all.len())
            .filter(|&j| (all[j].hand as usize) > (all[k].hand as usize) && all[k].keeps_all_of(&all[j]))
            .map(|j| (&all[j], lesser_of(k, j)))
            .collect();
        let stays = held_keep().iter().filter(|&&i| all[k].kept >> i & 1 == 0).count();
        chase(&all[k], score(k), left_of(k), &lesser, &ChaseRound { stays, lift: lift_of(k), spent: spent(), ..round }, pile)
    };
    if let Some(acts) = ask {
        // a play: its own cards' average now, as played (`mean_score`), then a later hand played
        // on each hand after, as playing on counts them: the same for every play, the cards held
        // standing in for the ones drawn (on the round's last hand, its share of rolls that
        // reach the score needed, `play_reach`)
        let play_value = |v: &[usize]| -> f64 {
            if v.is_empty() {
                return 0.0;
            }
            match last {
                Some(n) => {
                    let played: Vec<Card> = v.iter().map(|&i| hand[i]).collect();
                    let held: Vec<Card> = (0..hand.len()).filter(|i| !v.contains(i)).map(|i| hand[i]).collect();
                    play_reach(b, scorer, &played, &held, n, burns, ends, 0).played(last)
                }
                None => mean_score(b, hand, v, f64::NEG_INFINITY) + (hands - 1).max(0) as f64 * later,
            }
        };
        // a dig (a discard, or a junk hand once they're gone): the better of playing on from the
        // hand it leaves and the plans it keeps whole, chased from that dig (`chase`, the cards
        // held for their value beside the plan held back: `ChaseRound::stays`), on the board it
        // leaves, screened as the decision screens them (the best of a family, the finalists).
        // Not the decision's on-pace rules (`eligible`, `ON_PACE_MARGIN`): they decide whether
        // to start a dig, not what a dig made is worth (applying them lost 1.0 to 1.3 points of
        // round wins on the bench's Mark boards and won 0.4 and 0.5 on two 4-hand, 3-discard boss
        // boards, 2026-11-07). So on a hand it sees, the policy's
        // own decision is valued at least as high as playing its best play
        let dig_value = |v: &[usize], junk: bool| -> f64 {
            let after = if junk { None } else { dug.after(v) };
            let on = dug.on(after.as_deref());
            let lift = after.as_ref().map_or(1.0, |d| dug.lift(d));
            let left = left_after(v, after.as_deref());
            let rest: Vec<usize> = (0..hand.len()).filter(|i| !v.contains(i)).collect();
            let h = if junk { hands - 1 } else { hands };
            // a junk hand on the round's last (not made: the policy plays its best there) is a play
            if h <= 0 {
                return play_value(v);
            }
            let stay = left.played(last) + (h - 1) as f64 * later * lift;
            if v.is_empty() {
                return stay;
            }
            let chase_of = |k: usize, full: bool| {
                let kept = kept_after(all[k].kept, v);
                let score = if full || last.is_some() { aim_score(on, &plans, k, hand, &kept, ends, last, burns) } else { aim_quick(on, &plans, k, hand, &kept, ends) };
                let lesser: Vec<(&Aim, f64)> = (0..all.len())
                    .filter(|&j| (all[j].hand as usize) > (all[k].hand as usize) && all[k].keeps_all_of(&all[j]))
                    .map(|j| {
                        let kj: Vec<usize> = match ends {
                            Some(_) => all[k].keep.iter().filter(|i| all[j].kept >> i & 1 == 0).chain(kept.iter().copied()).collect(),
                            None => kept_after(all[j].kept, v),
                        };
                        (&all[j], aim_score(on, &plans, j, hand, &kj, ends, last, burns))
                    })
                    .collect();
                let stays = held_keep().iter().filter(|&&i| rest.contains(&i) && all[k].kept >> i & 1 == 0).count();
                // playing on's charge (`spent`) only decides `go`, which isn't read here
                chase(&all[k], score, left, &lesser, &ChaseRound { stays, lift, spent: 1.0, ..round }, pile)
            };
            // screened on one completion each, the best few on the full estimate (as deciding)
            let mut fit: Vec<(usize, f64)> = (0..all.len()).filter(|&k| all[k].keep.iter().all(|i| rest.contains(&i))).map(|k| (k, chase_of(k, false).value)).collect();
            fit.sort_by(|a, c| c.1.total_cmp(&a.1));
            let mut families: Vec<(HandType, i32)> = vec![];
            fit.retain(|(k, _)| match all[*k].family {
                Some(f) if families.contains(&(all[*k].hand, f)) => false,
                Some(f) => {
                    families.push((all[*k].hand, f));
                    true
                }
                None => true,
            });
            fit.truncate(AIM_FINALISTS);
            fit.into_iter().map(|(k, _)| chase_of(k, true)).map(|c| c.value).fold(stay, f64::max)
        };
        return PolicyOut::Values(
            acts.iter()
                .map(|a| match a {
                    Action::Play(v, false) => play_value(v),
                    Action::Play(v, true) => dig_value(v, true),
                    Action::Discard(v) => dig_value(v, false),
                })
                .collect(),
        );
    }
    // screened on one completion each; the best few get the full estimate
    // (a plan with nothing to throw can't be chased)
    let mut plan = (0..all.len()).filter(|&k| eligible(&all[k]) && dig_of(k).is_some()).map(|k| (k, run(k, &quick_of))).collect::<Vec<_>>();
    plan.sort_by(|a, c| c.1.value.total_cmp(&a.1.value));
    // the best of a family only (`Aim::family`): its variants mustn't take every slot
    let mut families: Vec<(HandType, i32)> = vec![];
    plan.retain(|(k, _)| match all[*k].family {
        Some(f) if families.contains(&(all[*k].hand, f)) => false,
        Some(f) => {
            families.push((all[*k].hand, f));
            true
        }
        None => true,
    });
    plan.truncate(AIM_FINALISTS);
    let plan: Vec<(usize, Chase)> = plan.into_iter().map(|(k, _)| (k, run(k, &full_of))).collect();
    // on the last hand, where neither playing now nor any plan reaches the score needed on its
    // estimate, the estimates can't tell the plans apart, though the round still can be won (a
    // completion counts only its plan's own hand, not a pair among the cards drawn or the cards
    // held a later dig gathers, and the policy's fallback discard isn't valued, gap 6): they are
    // weighed in points, which say which comes nearest
    if last.is_some() && round.now <= 0.0 && !plan.is_empty() && plan.iter().all(|(_, c)| c.value <= 0.0) {
        return Act(decide_cards_with(b, hand, deck, hands, discards, need, size, burn, Some(parts), false));
    }
    let plan = plan
        .into_iter()
        .filter(|(_, c)| c.go)
        .max_by(|a, c| a.1.value.total_cmp(&c.1.value));
    if let Some((k, _)) = plan
        && let Some((v, junk)) = dig_of(k).clone()
    {
        return Act(if junk { Action::Play(v, true) } else { Action::Discard(v) });
    }
    if on_pace {
        return Act(play_best());
    }
    if !toss().is_empty() {
        return Act(Action::Discard(toss().clone()));
    }
    Act(play_best())
}

/// Whether `hand`'s best play keeps you on pace for `need` over `hands` hands (`playing_on`):
/// the one pace every decision uses
fn keeps_pace(b: &Board, hand: &[Card], hands: i64, need: f64) -> bool {
    best_play(b, hand).is_some_and(|p| playing_on(b, hand, &p, hands) >= need)
}

/// What playing on scores over `hands` hands from now: the best play now, then each later hand
/// the best play of the same cards again (taken to come back; among the plays the last full
/// search left unbeaten, `later_best`) on the board the hand before
/// leaves (`Board::after_hand`, the game's own step: what the jokers grow or fade by, Spare
/// Trousers, Green Joker, Ice Cream; the hand's level, The Arm; the round's memory of it, Card
/// Sharp, Obelisk; the hands left, Acrobat; The Mouth's lock, not The Eye's ban), each at its average
/// (`Play::mean`). The policy's pace and its "playing on" (`chase`); with nothing changing,
/// the best play times the hands, as before. A card a joker changes (Vampire, Hiker) comes back
/// as it was. Where a play's cards aren't drawn anew (`score::fixed_draw`), the later hands are
/// those the cards left make (`playing_out`).
fn playing_on(b: &Board, hand: &[Card], best: &Play, hands: i64) -> f64 {
    playing_on_with(b, hand, best, hands, true, true, None)
}


/// `playing_on`, `shortcut`: whether a play whose jokers and score didn't move is taken to stay
/// the best without searching again (off only to test that it changes nothing); `shortlist`:
/// whether a later hand searches only the plays the last full search left unbeaten
/// (`later_best`; off only to test it); `start`: the plays this hand's own search left unbeaten
/// on `b` (`HandParts::shortlist`), where they begin (else the first later hand searches in full)
fn playing_on_with(b: &Board, hand: &[Card], best: &Play, hands: i64, shortcut: bool, shortlist: bool, start: Option<Shortlist>) -> f64 {
    if hands <= 1 {
        return best.mean;
    }
    if score::fixed_draw(b).is_some() {
        return playing_out(b, hand, best, hands);
    }
    let fill_cards = |play: &[usize], played: &mut Vec<Card>, held: &mut Vec<Card>| {
        played.clear();
        held.clear();
        for &i in play {
            played.push(hand[i]);
        }
        for (i, &c) in hand.iter().enumerate() {
            if !play.contains(&i) {
                held.push(c);
            }
        }
    };
    let (mut total, mut last) = (best.mean, best.mean);
    // a start found on a board with other hands left than the round's (Dusk, Acrobat) is redone
    let mut short: Option<Shortlist> = if shortlist { start.map(|s| Shortlist { stale: s.stale || b.hands_left != hands, ..s }) } else { None };
    let mut board = b.clone();
    // the round counts down from `hands` (Acrobat and Dusk read it), as the round's own loop sets it
    board.hands_left = hands;
    let mut played = Vec::with_capacity(5);
    let mut held = Vec::with_capacity(hand.len());
    fill_cards(&best.cards, &mut played, &mut held);
    let mut o = score::score(&board, &played, &held, &mut Unlucky, false);
    for i in 1..hands {
        // The Eye's ban on the hands played this round isn't carried: the cards held stand in for
        // the ones drawn, which make other hands, and the real decision at that hand sees them
        // (with it, every later hand under The Eye was a lesser one of these cards and the player
        // dug where it should play, 8-9 points lower on the benchmark); without it a growth The
        // Eye would stop is counted. The Mouth's lock is carried: it holds whatever is drawn.
        let eye = board.blind.eye_seen;
        let (apart, jokers_changed) = board.after_hand_tracking_jokers(&o);
        board.blind.eye_seen = eye;
        if let Some(s) = short.as_mut() {
            s.stale |= apart;
        }
        // (nor when the hand moved nothing a score reads: every hand after it is the same)
        if shortcut && !jokers_changed && !score::reads_hands_played(&board) {
            debug_assert_eq!(score::score(&board, &played, &held, &mut Unlucky, false).score, o.score, "{:?}", board.jokers);
            return (i..hands).fold(total, |t, _| t + last);
        }
        // the same play again when nothing it scores by moved (the jokers as they were, and it
        // scores as it did: what The Eye or The Arm do to it would show): it stays the best,
        // without searching again
        let again = score::score(&board, &played, &held, &mut Unlucky, false);
        if shortcut && !jokers_changed && again.score == o.score {
            total += last;
            o = again;
            continue;
        }
        let next = if shortlist { later_best(&board, hand, &mut short) } else { best_play(&board, hand) };
        let Some(next) = next else { break };
        (total, last) = (total + next.mean, next.mean);
        fill_cards(&next.cards, &mut played, &mut held);
        o = score::score(&board, &played, &held, &mut Unlucky, false);
    }
    total
}

/// Where a dig draws `n` cards whatever it throws (`score::fixed_draw`), whether the hand it grows
/// scores no more than `best`, the best play now: the best play once `toss` is discarded and `n` cards are
/// drawn, on average over `HELD_DRAWS` draws of `deck`, on the board the discard leaves. Asked only
/// where a bigger hand can score less, as a score reads the cards held (`score::held_read`), or the
/// discard costs one (`dig_board`)
fn dig_shrinks(b: &Board, scorer: &Scorer, hand: &[Card], deck: &[Card], toss: &[usize], best: &Play, n: usize) -> bool {
    let after = dig_board(b, scorer, hand, toss, &best.cards);
    if after.is_none() && !score::held_read(b, hand) && !score::held_read(b, deck) {
        return false;
    }
    let on = after.as_ref().map_or(b, |d| &d.b);
    let mut pile = deck.to_vec();
    pile.sort_by(|p, q| p.order_cmp(q));
    let draws = Draws::of(pile);
    let ends = Ends::new(&draws, hand.len());
    let rest: Vec<Card> = (0..hand.len()).filter(|i| !toss.contains(i)).map(|i| hand[i]).collect();
    // the best play now is still in every one of these hands (it's never thrown): each scores at least what
    // that play does with the cards drawn held beside it. A hand is searched only while that
    // doesn't settle it: the search is what a grown hand costs
    let places: Vec<usize> = best.cards.iter().map(|&i| i - toss.iter().filter(|&&t| t < i).count()).collect();
    let hands: Vec<(Vec<Card>, f64)> = (0..HELD_DRAWS)
        .map(|s| {
            let mut h = rest.clone();
            ends.draw_into(&[], n, s, &mut h);
            let least = mean_score(on, &h, &places, f64::NEG_INFINITY);
            (h, least)
        })
        .collect();
    let now = best.mean * HELD_DRAWS as f64;
    let mut total: f64 = hands.iter().map(|h| h.1).sum();
    for (h, least) in &hands {
        if total > now {
            return false;
        }
        total += best_play(on, h).map_or(0.0, |p| p.mean) - least;
    }
    total <= now
}

/// `playing_on` where a play isn't drawn anew (`score::fixed_draw`: The Serpent draws 3 for the 5
/// played): each later hand the best play of the cards the hands before left, the cards drawn
/// meanwhile not counted (heuristic: low, where 3 cards a hand turn into one worth playing)
fn playing_out(b: &Board, hand: &[Card], best: &Play, hands: i64) -> f64 {
    let (mut board, mut hand, mut play) = (b.clone(), hand.to_vec(), best.clone());
    board.hands_left = hands;
    let mut total = best.mean;
    for _ in 1..hands {
        let held: Vec<Card> = (0..hand.len()).filter(|i| !play.cards.contains(i)).map(|i| hand[i]).collect();
        let o = score::score(&board, &picked(&hand, &play.cards), &held, &mut Unlucky, false);
        let _ = board.after_hand(&o);
        hand = held;
        let Some(next) = best_play(&board, &hand) else { break };
        total += next.mean;
        play = next;
    }
    total
}

/// Whether a play's score follows its chips and Mult (`front_of`): not when The Hook's pick
/// changes it, which an estimate averages (gap 15) while the chips and Mult are one pick's; then
/// every later hand searches in full
fn front_holds(b: &Board, hand: &[Card]) -> bool {
    !score::hook_pick_matters(b, hand)
}

/// Of each hand type, the plays (masks, ascending) no other play of it beats in both chips and
/// Mult, from a search's `scored` plays (of two alike in both, the earlier mask: the one the
/// search keeps on a tie)
fn front_of(scored: &[Scored]) -> Vec<u32> {
    let mut front: Vec<&Scored> = Vec::with_capacity(16);
    for s in scored {
        // (each play here is the hand, chips and Mult of one no other so far beats)
        let beats = |x: &Scored, y: &Scored| x.1 == y.1 && x.2 >= y.2 && x.3 >= y.3 && (x.2 > y.2 || x.3 > y.3 || x.0 <= y.0);
        if front.iter().any(|f| beats(f, s)) {
            continue;
        }
        front.retain(|f| !beats(s, f));
        front.push(s);
    }
    let mut plays: Vec<u32> = front.iter().map(|s| s.0).collect();
    plays.sort_unstable();
    plays
}

/// The plays a later hand in `playing_on` searches (masks, ascending), and whether the board
/// moved plays of one hand apart since they were found (`Board::after_hand`): then the next
/// later hand searches in full again
struct Shortlist {
    plays: Vec<u32>,
    stale: bool,
}

/// `best_play` of a later hand in `playing_on`, among the plays the last full search left
/// unbeaten: of each hand type, those no other play of it beats in both chips and Mult (the
/// pareto front). The board one hand on adds the same to every play (its jokers' growth or
/// fading: +Chips, +Mult, ×Mult; a hand type's level, The Arm, Card Sharp, Obelisk, Supernova
/// to every play of it), which keeps a beaten play beaten (chips and Mult before a deck balances
/// them: Plasma Deck). Searched in full again when a hand's step changed the board in more than
/// that (`Board::after_hand`: a hand's level, The Arm; a joker gone; the last hand with a joker
/// that retriggers played cards). Still missed: a joker effect that differs by play scored after
/// a joker whose numbers moved, unless both add (a ×Mult that differs by play after a growing
/// +Mult: Flower Pot, Seeing Double, The Duo to The Tribe; a +Mult that differs by play after a
/// growing ×Mult: Jolly to Crafty, Half Joker after Obelisk, Vampire, Loyalty Card): a budget,
/// not a finding (register).
fn later_best(b: &Board, hand: &[Card], short: &mut Option<Shortlist>) -> Option<Play> {
    let n = hand.len().min(MASK_MAX);
    if short.as_ref().is_some_and(|s| s.stale) {
        *short = None;
    }
    let mut scored = Vec::new();
    let found = match short.as_ref() {
        Some(s) => best_play_among(b, hand, first_cards(n), true, Some(&s.plays), None, false),
        None if !tries_every(b, n) => best_play_strong(b, hand, first_cards(n), Some(&mut scored)),
        None => best_play_among(b, hand, first_cards(n), true, None, Some(&mut scored), false),
    };
    if short.is_none() && front_holds(b, hand) {
        *short = Some(Shortlist { plays: front_of(&scored), stale: false });
    }
    // its mean as `best_play_with` works it out
    found.map(|(mut p, rolled)| {
        p.mean = if rolled || n < hand.len() { mean_score(b, hand, &p.cards, p.floor) } else { p.floor };
        p
    })
}

/// The first dig for a plan keeping `keep` (a bit for each place in the hand): up to 5 of the cards outside it, never those worth
/// holding (`held`), thrown with a discard (in `throw_order`: what their discard leaves the
/// round's later hands first, then the lowest); once discards are gone, played as a junk hand:
/// the best hand the cards it may throw make (so it still scores), topped up with the lowest of
/// them to 5. Where a dig draws the same whatever it throws, 1 card either way (`dig_most`). The
/// cards it removes from the hand, and whether it's a junk hand; none when there's nothing to throw.
fn dig_for(parts: &HandParts, keep: u64, held: &[usize], discards: i64) -> Option<(Vec<usize>, bool)> {
    let hand = parts.hand;
    let free: Vec<usize> = (0..hand.len()).filter(|i| keep >> i & 1 == 0 && !held.contains(i)).collect();
    if free.is_empty() {
        return None;
    }
    if discards > 0 {
        let mut toss = throw_order(parts, &free);
        toss.truncate(dig_most(parts.b));
        return Some((toss, false));
    }
    if dig_most(parts.b) == 1 {
        return free.into_iter().min_by(|&a, &c| lowest(&hand[a], &hand[c])).map(|i| (vec![i], true));
    }
    let mut toss = free.clone();
    toss.sort_by(|&a, &c| hand[a].own_chips().total_cmp(&hand[c].own_chips()));
    toss.truncate(5);
    let mut dig: Vec<usize> = parts.best(&free).map(|p| p.cards).unwrap_or_default();
    for i in toss {
        if dig.len() >= 5 {
            break;
        }
        if !dig.contains(&i) {
            dig.push(i);
        }
    }
    Some((dig, true))
}

/// The cards `free` (of `parts.hand`) in the order a discard throws them: the lowest first,
/// except where which card is thrown changes what a score reads (`HandParts::card_discards`:
/// the jokers' `discard` context, card.lua `Card:calculate_joker`, e.g. Hit the Road's ×Mult
/// for a Jack, Castle's Chips for its suit); there first the cards whose discard alone leaves
/// the best play of the cards that stay (those outside `free`, with the rest of them held)
/// scoring most, so an effect every card has alike (Green Joker's) changes nothing; then the
/// lowest.
fn throw_order(parts: &HandParts, free: &[usize]) -> Vec<usize> {
    let hand = parts.hand;
    let mut out = free.to_vec();
    if dig_most(parts.b) == 1 {
        out.sort_by(|&a, &c| lowest(&hand[a], &hand[c]));
    } else {
        out.sort_by(|a, c| hand[*a].own_chips().total_cmp(&hand[*c].own_chips()));
    }
    let Some(after) = parts.card_discards() else { return out };
    let stay: Vec<usize> = (0..hand.len()).filter(|i| !free.contains(i)).collect();
    let Some(r) = (!stay.is_empty()).then(|| parts.best(&stay)).flatten() else { return out };
    let played: Vec<Card> = r.cards.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = stay.iter().filter(|i| !r.cards.contains(i)).map(|&i| hand[i]).collect();
    // each board scored once (Hit the Road: a Jack's and the rest's)
    let mut seen: Vec<(usize, f64)> = vec![];
    let mut value = |i: usize| match seen.iter().find(|(j, _)| after[*j].jokers == after[i].jokers && after[*j].levels == after[i].levels && after[*j].dollars == after[i].dollars) {
        Some(&(_, v)) => v,
        None => {
            let v = score::score(&after[i], &played, &held, &mut Unlucky, false).score;
            seen.push((i, v));
            v
        }
    };
    let values: Vec<(usize, f64)> = out.iter().map(|&i| (i, value(i))).collect();
    let at = |i: &usize| values.iter().find(|v| v.0 == *i).map_or(0.0, |v| v.1);
    out.sort_by(|a, c| at(c).total_cmp(&at(a)));
    out
}

/// The board discarding `thrown` (of `hand`) leaves, for the hands after it: what the engine's
/// step (`Board::discard`) does to the board's state (the jokers' `discard` context, card.lua
/// `Card:calculate_joker`: Hit the Road, Castle, Green Joker's Mult; Burnt Joker's level; the
/// money it pays; the count of discards left, which Banner's Chips and Mystic Summit's Mult
/// read). Off pace with a discard left, the policy's alternative to a dig is a discard too when
/// it has something to throw, charged the same way (`spent_by`, `ChaseRound::spent`): charging
/// the dig's side alone cost the `discards` board (Banner, Mystic Summit) 2.5 to 16 points
/// (design.md gap 8). `None` where the cards change nothing a score reads (the jokers, levels and deck size the same, and
/// `probe`, a play of `hand`, scoring the same on it).
fn dig_board(b: &Board, scorer: &Scorer, hand: &[Card], thrown: &[usize], probe: &[usize]) -> Option<Dug> {
    let thrown = picked(hand, thrown);
    if !score::discard_moves_score(b, &thrown) {
        return None;
    }
    let mut after = b.clone();
    let _ = after.discard(&thrown);
    if after.jokers != b.jokers || after.levels != b.levels || after.playing_cards != b.playing_cards {
        return Some(Dug::new(after));
    }
    if after.dollars == b.dollars && after.discards_left == b.discards_left {
        return None;
    }
    let played: Vec<Card> = probe.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !probe.contains(i)).map(|i| hand[i]).collect();
    let after = Dug::new(after);
    let lift = ratio((b, scorer), &after, &played, &held);
    let _ = after.lift.set(lift);
    (lift != 1.0).then_some(after)
}

/// The boards a decision's discards leave (`dig_board`), each made once: the same one for any as many
/// cards, where nothing reads which cards they are
struct Digs<'a> {
    b: &'a Board,
    scorer: &'a Scorer,
    hand: &'a [Card],
    /// the best play now, its cards' places, and as played beside those held
    probe: &'a [usize],
    best: (&'a [Card], &'a [Card]),
    /// a board is told by how many cards were thrown
    by_count: bool,
    made: std::cell::RefCell<Vec<(u64, Option<std::rc::Rc<Dug>>)>>,
}

impl<'a> Digs<'a> {
    fn new(b: &'a Board, scorer: &'a Scorer, hand: &'a [Card], probe: &'a [usize], best: (&'a [Card], &'a [Card])) -> Self {
        // (Burnt Joker levels the hand the round's first discard makes)
        let by_count = !score::discard_reads_cards(b, 5) && (b.discards_used > 0 || b.jokers.iter().all(|j| j.key != "j_burnt"));
        Digs { b, scorer, hand, probe, best, by_count, made: Default::default() }
    }

    /// The board throwing `thrown` leaves; none where nothing a score reads changes
    fn after(&self, thrown: &[usize]) -> Option<std::rc::Rc<Dug>> {
        let of = if self.by_count { thrown.len() as u64 } else { thrown.iter().fold(0, |m, &i| m | 1 << (i & 63)) };
        // (places past the 64th have no bit of their own)
        let told = self.by_count || self.hand.len() <= 64;
        if told && let Some(d) = self.made.borrow().iter().find(|d| d.0 == of) {
            return d.1.clone();
        }
        let d = dig_board(self.b, self.scorer, self.hand, thrown, self.probe).map(std::rc::Rc::new);
        if told {
            self.made.borrow_mut().push((of, d.clone()));
        }
        d
    }

    /// The board hands are scored on after a discard that left `after` (none: the board before it), and
    /// what scores them
    fn on<'d>(&'d self, after: Option<&'d Dug>) -> (&'d Board, &'d Scorer) {
        after.map_or((self.b, self.scorer), |d| (&d.b, &d.scorer))
    }

    /// What the best play now makes on `on` against here (`ratio`)
    fn lift(&self, on: &Dug) -> f64 {
        *on.lift.get_or_init(|| ratio((self.b, self.scorer), on, self.best.0, self.best.1))
    }
}

/// The policy's discard when no chase goes (its caller checks it's off pace with a discard
/// left): the cards outside `best` (the best play) and `keep` (those worth holding), in the order
/// a discard throws them (`throw_order`), up to 5 (`dig_most`). Empty: it plays the best play and
/// keeps its discards.
fn fallback_toss(parts: &HandParts, best: &[usize], keep: &[usize]) -> Vec<usize> {
    let free: Vec<usize> = (0..parts.hand.len()).filter(|i| !best.contains(i) && !keep.contains(i)).collect();
    let mut v = throw_order(parts, &free);
    v.truncate(dig_most(parts.b));
    v
}

/// What discarding `toss` (none: no discard) does to the best play now (`Digs::probe`): the
/// board it leaves (`dig_board`, the engine's whole step) against `b`, as a factor (`ratio`); 1
/// where it changes nothing a score reads. The policy's fallback discard, charged to playing on
/// as a dig's discard is charged to its chase (`ChaseRound::spent`).
fn spent_by(digs: &Digs, toss: &[usize]) -> f64 {
    if toss.is_empty() {
        return 1.0;
    }
    digs.after(toss).map_or(1.0, |after| {
        // (the best play's cards in the hand's order)
        let (played, held) = (picked(digs.hand, digs.probe), digs.best.1);
        if played == digs.best.0 { digs.lift(&after) } else { ratio((digs.b, digs.scorer), &after, &played, held) }
    })
}

/// What a play (`played`) scores with `then` held against with `held`, on `b`, as a factor (1 where it
/// scores nothing with `held`)
fn held_ratio(b: &Board, scorer: &Scorer, played: &[Card], held: &[Card], then: &[Card]) -> f64 {
    let info = scorer.detect(played);
    let of = |held: &[Card]| scorer.score(b, played, held, info).score;
    let now = of(held);
    if now > 0.0 { of(then) / now } else { 1.0 }
}

/// The board a discard leaves (`dig_board`), as hands are scored on it
struct Dug {
    b: Board,
    scorer: Scorer,
    /// what it makes of the best play now (`dig_board`'s `probe`) against the board before the
    /// discard (`ratio`), once asked
    lift: std::cell::OnceCell<f64>,
}

impl Dug {
    fn new(b: Board) -> Dug {
        let scorer = Scorer::of(&b);
        Dug { b, scorer, lift: std::cell::OnceCell::new() }
    }
}

/// What board `on` makes of a play (`played`, with `held`) against board `b`, as a factor (1
/// where `b` scores it nothing)
fn ratio((b, was): (&Board, &Scorer), on: &Dug, played: &[Card], held: &[Card]) -> f64 {
    let info = was.detect(played);
    let now = was.score(b, played, held, info).score;
    if now <= 0.0 {
        return 1.0;
    }
    let is = &on.scorer;
    let info = if is.meta.flags == was.meta.flags { info } else { is.detect(played) };
    is.score(&on.b, played, held, info).score / now
}

thread_local! {
    /// Futures per alternative for the oracle player (0: off, the default)
    static ORACLE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// In futures played by the policy alone (`policy_outcomes`): the oracle stays out
    static IN_ROLLOUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Decisions the oracle made in this thread (tests)
    #[cfg(test)]
    static ORACLE_DECISIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Decisions made with a face-down card in hand in this thread (`decide_unseen`; tests)
    #[cfg(test)]
    static UNSEEN_DECISIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Latest valuation `decide_unseen` made in this thread (tests; kept O(1) on persistent workers)
    #[cfg(test)]
    static UNSEEN_VALUED: std::cell::RefCell<Option<UnseenValued>> = const { std::cell::RefCell::new(None) };
}

/// One valuation `decide_unseen` made (tests): the draws' actions, each draw's hand and pile,
/// every action's summed estimate, the vote's ranking and the valuation's pick
#[cfg(test)]
#[derive(Clone)]
struct UnseenValued {
    acts: Vec<Action>,
    draws: Vec<(Vec<Card>, Vec<Card>)>,
    sum: Vec<f64>,
    vote: Vec<usize>,
    pick: usize,
}

/// A yardstick for the simulated player and for picks a change moved (`advise::Options::judge`),
/// never used by the advice itself: with `rollouts` > 0, every
/// decision in this thread's simulated rounds that isn't a win on the table compares the
/// policy's move with the alternatives from the hand's structure (`oracle_moves`), each on
/// `rollouts` futures played on by the policy, and takes one only when it's clearly better on
/// the same futures (paired, 2 standard errors). Hundreds of times slower than the policy:
/// for measuring how much it leaves on the table (`tests/player.rs`). Per thread: pooled tasks
/// (`round_odds` from 16 rounds, the advice's `par_map` workers, including items drained on the
/// calling thread) enter with `ORACLE == 0` and restore the thread's previous value on exit or
/// unwind (`progress::Job::drain`), so they play without the oracle unless they set it themselves,
/// as `Options::judge` does in each chunk. With a face-down card in hand it can't see it either:
/// it weighs the player's decision on the draws once, outside them (`oracle_unseen`).
pub fn set_oracle(rollouts: usize) {
    ORACLE.with(|o| o.set(rollouts));
}

/// RAII guard restoring this thread's `ORACLE` value on exit or unwind (`Stopped` / `TimeUp` /
/// panic), preventing persistent pool workers or callers from leaking oracle mode.
pub(crate) struct OracleGuard(usize);

impl Drop for OracleGuard {
    fn drop(&mut self) {
        ORACLE.with(|o| o.set(self.0));
    }
}

pub(crate) fn with_oracle_guard(rollouts: usize) -> OracleGuard {
    let prev = ORACLE.with(|o| o.replace(rollouts));
    OracleGuard(prev)
}

/// This thread's `ORACLE`
pub(crate) fn oracle_rollouts() -> usize {
    ORACLE.with(|o| o.get())
}

/// `outcomes_after` played on by the policy alone, with the oracle off in them: the futures of
/// the oracle's alternatives, and the policy's own look-ahead (`play_on_instead`), whose
/// estimate is the policy's even in a round the oracle plays. The flag goes back to what it
/// was, so a look-ahead inside one of the oracle's futures doesn't switch the oracle back on
/// for the rest of that future.
fn policy_outcomes(b: &Board, start: &RoundStart, first: &Move, range: std::ops::Range<usize>, seed: u64, uses: &[Use]) -> Vec<Outcome> {
    without_oracle(|| outcomes_after(b, start, first, range, seed, uses))
}

/// `f` run with the oracle out of it (`IN_ROLLOUT`), the flag back to what it was after
fn without_oracle<T>(f: impl FnOnce() -> T) -> T {
    // restored on drop: also when a stopped analysis unwinds through here (`progress::checkpoint`)
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            IN_ROLLOUT.with(|x| x.set(self.0));
        }
    }
    let _restore = Restore(IN_ROLLOUT.with(|x| x.replace(true)));
    f()
}

/// Whether the oracle decides here (`set_oracle`: on, and not inside a future it plays)
fn oracle_on() -> bool {
    ORACLE.with(|o| o.get()) >= 2 && !IN_ROLLOUT.with(|x| x.get())
}

#[allow(clippy::too_many_arguments)]
fn oracle_decide(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, scored: f64, target: f64, size: usize, uses: &[Use], rng: &mut Rng) -> Option<Action> {
    if !oracle_on() || hand.is_empty() {
        return None;
    }
    let base = decide(b, hand, deck, hands, discards, target - scored, size);
    let alts = oracle_alts(b, hand, deck, hands, discards, &base);
    let start = RoundStart::at_decision(hand, deck, size, hands, discards, scored, target);
    oracle_pick(b, &start, base, alts, uses, rng)
}

/// The oracle's alternatives to the policy's decision `base` on `hand`: the hand's structure
/// (`oracle_moves`) and, with goals that count jokers, the play the policy's look-ahead would
/// weigh for growth beside `base`'s play (`sparing_play`), as the policy's own rounds do
fn oracle_alts(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, base: &Action) -> Vec<Move> {
    let spare = match (base, b.goals.as_ref()) {
        (Action::Play(v, _), Some(g)) => g.jokers_now(b).and_then(|was| sparing_play(b, &Scorer::of(b), g, &was, hand, &plays_tried(b, hand), v, hands)).map(|s| Move::Play(s.1)),
        _ => None,
    };
    oracle_moves(b, hand, deck, discards).into_iter().chain(spare).collect()
}

/// The oracle's choice between the policy's decision `base` and the alternatives `alts` from
/// `start` (a round in progress): each played first on the oracle's futures (`ORACLE` of them,
/// the policy playing on), one taken over `base` only when it's clearly better on the same
/// futures (`paired_pick`). None when there's nothing else to weigh.
fn oracle_pick(b: &Board, start: &RoundStart, base: Action, alts: Vec<Move>, uses: &[Use], rng: &mut Rng) -> Option<Action> {
    let r = ORACLE.with(|o| o.get());
    let norm = |m: &Move| match m {
        Move::Play(v) => (0, { let mut v = v.clone(); v.sort(); v }),
        Move::Discard(v) => (1, { let mut v = v.clone(); v.sort(); v }),
    };
    let mut cands: Vec<Move> = vec![match &base {
        Action::Play(v, _) => Move::Play(v.clone()),
        Action::Discard(v) => Move::Discard(v.clone()),
    }];
    for m in alts {
        if !cands.iter().any(|x| norm(x) == norm(&m)) {
            cands.push(m);
        }
    }
    if cands.len() <= 1 {
        return None;
    }
    #[cfg(test)]
    ORACLE_DECISIONS.with(|x| x.set(x.get() + 1));
    let seed = rng.next_u64();
    let g = b.goals.clone();
    let vals: Vec<Vec<f64>> = cands
        .iter()
        .map(|m| policy_outcomes(b, start, m, 0..r, seed, uses).iter().map(|o| g.as_ref().map_or(o.won, |g| g.value(o))).collect())
        .collect();
    let pick = paired_pick(&vals).unwrap_or(0);
    if pick == 0 {
        return Some(base);
    }
    // its only play is the best hand (`oracle_moves`): a play for points, not a dig
    Some(match cands.swap_remove(pick) {
        Move::Play(v) => Action::Play(v, false),
        Move::Discard(v) => Action::Discard(v),
    })
}

/// The oracle's alternatives, kept simple and apart from the policy's own plans: playing the
/// best hand, and (with a discard) throwing away up to 5 of the lowest cards outside each set
/// worth keeping: each suit you hold 2+ of, each straight's run of ranks (`straight_runs`) you
/// hold all but 1 or 2 of (one card a rank), the cards that pair, the biggest rank group, the
/// best play; each also with the cards that pay at round end kept. By the game's hand rules
/// as `aims` reads them (misc_functions.lua): suits as flushes count them (`hand::is_suit`:
/// Wild cards, Smeared Joker), runs of 4 with Four Fingers and with Shortcut's gaps, ranks as
/// straights and sets see them (`hand::card_id`: Stone cards have none).
fn oracle_moves(b: &Board, hand: &[Card], deck: &[Card], discards: i64) -> Vec<Move> {
    let mut out = vec![];
    let Some(best) = best_play(b, hand) else { return out };
    out.push(Move::Play(with_fillers(b, hand, &best.cards)));
    let thrown = structure_discards(b, hand, deck, discards, best.cards.clone(), &[]);
    if dig_most(b) == 1 {
        // where one card draws as many as five (`score::fixed_draw`): the lowest card outside the best
        // hand played alone, and the lowest of each discard alone
        let low = (0..hand.len()).filter(|i| !best.cards.contains(i)).min_by(|&a, &c| lowest(&hand[a], &hand[c]));
        out.extend(low.map(|i| Move::Play(vec![i])));
        for m in &thrown {
            if let Move::Discard(v) = m
                && let Some(one) = v.iter().copied().min_by(|&a, &c| lowest(&hand[a], &hand[c])).map(|i| Move::Discard(vec![i]))
                && !out.contains(&one)
            {
                out.push(one);
            }
        }
    }
    out.extend(thrown);
    out
}

/// The card to throw first of two: the one worth fewer chips, then the lower rank (and its suit), so that where
/// a dig throws one card (`dig_most`) which one doesn't turn on how the hand lies
fn lowest(a: &Card, c: &Card) -> std::cmp::Ordering {
    a.own_chips().total_cmp(&c.own_chips()).then_with(|| c.order_cmp(a))
}

/// The discards a hand's structure gives (`oracle_moves`, `big_hand_moves`): up to 5 of the
/// lowest cards outside each set worth keeping (each suit you hold 2+ of, each straight's run
/// you hold all but 1 or 2 of, the cards that pair, the biggest rank group, the best play
/// `best`), each also with the cards that pay at round end kept. None without a discard or a
/// card to draw. The cards the boss keeps selected (`forced`) go first in each.
fn structure_discards(b: &Board, hand: &[Card], deck: &[Card], discards: i64, best: Vec<usize>, forced: &[usize]) -> Vec<Move> {
    let mut out = vec![];
    if discards <= 0 || deck.is_empty() {
        return out;
    }
    let f = b.rule_flags();
    let need = if f.four_fingers { 4 } else { 5 };
    let mut sets: Vec<Vec<usize>> = vec![];
    for s in Suit::ALL {
        let g: Vec<usize> = (0..hand.len()).filter(|&i| hand::is_suit(&hand[i], s, false, true, f.smeared)).collect();
        if g.len() >= 2 && !sets.contains(&g) {
            sets.push(g);
        }
    }
    let ids: Vec<i32> = (0..hand.len()).map(|i| hand::card_id(&hand[i], i)).collect();
    for run in straight_runs(need, f.shortcut).iter() {
        let g: Vec<usize> = run.iter().filter_map(|&r| (0..hand.len()).find(|&i| ids[i] == if r == 1 { 14 } else { r })).collect();
        if g.len() + 2 >= need && !sets.contains(&g) {
            sets.push(g);
        }
    }
    let count = |r: i32| ids.iter().filter(|&&x| x == r).count();
    let paired: Vec<usize> = (0..hand.len()).filter(|&i| count(ids[i]) >= 2).collect();
    if let Some(&top) = paired.iter().max_by_key(|&&i| (count(ids[i]), ids[i])) {
        sets.push((0..hand.len()).filter(|&i| ids[i] == ids[top]).collect());
        sets.push(paired);
    }
    sets.push(best);
    let pay = pays_at_end(b, hand);
    for keep in sets {
        for with_pay in [false, true] {
            if with_pay && pay.is_empty() {
                continue;
            }
            let mut toss: Vec<usize> = (0..hand.len()).filter(|i| forced.contains(i) || !keep.contains(i) && !(with_pay && pay.contains(i))).collect();
            toss.sort_by(|&a, &c| forced.contains(&c).cmp(&forced.contains(&a)).then(hand[a].own_chips().total_cmp(&hand[c].own_chips())).then(a.cmp(&c)));
            toss.truncate(5);
            if !toss.is_empty() {
                out.push(Move::Discard(toss));
            }
        }
    }
    out
}

/// A set of the pile's kinds of card, by their places in `Pile::kinds`
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Kinds([u64; KIND_WORDS]);

/// The words a set of kinds takes: 256 kinds of card. The biggest deck of 1,045 saved games has 68; a pile
/// of more kinds is told by fewer (`Pile::of`), so no card is left out of a plan
const KIND_WORDS: usize = 4;

impl Kinds {
    fn add(&mut self, k: usize) {
        self.0[k / 64] |= 1 << (k % 64);
    }
    fn has(&self, k: usize) -> bool {
        self.0.get(k / 64).is_some_and(|w| w >> (k % 64) & 1 != 0)
    }
    fn and(self, o: Kinds) -> Kinds {
        Kinds(std::array::from_fn(|w| self.0[w] & o.0[w]))
    }
    fn or(self, o: Kinds) -> Kinds {
        Kinds(std::array::from_fn(|w| self.0[w] | o.0[w]))
    }
    fn without(self, o: Kinds) -> Kinds {
        Kinds(std::array::from_fn(|w| self.0[w] & !o.0[w]))
    }
    fn len(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    /// Their places, ascending
    fn iter(self) -> impl Iterator<Item = usize> {
        self.0.into_iter().enumerate().flat_map(|(w, bits)| places(bits).map(move |i| w * 64 + i))
    }
}

/// A few places of a hand as a set (of up to 128 cards: no hand is as big)
struct Places(u128);

impl Places {
    fn of(at: &[usize]) -> Places {
        debug_assert!(at.iter().all(|&i| i < 128), "a hand of over 128 cards: {at:?}");
        Places(at.iter().fold(0, |m, &i| m | 1 << i))
    }
    #[inline]
    fn has(&self, i: usize) -> bool {
        self.0 >> i & 1 != 0
    }
}

/// The places of `mask`'s bits, ascending
fn places(mut mask: u64) -> impl Iterator<Item = usize> {
    std::iter::from_fn(move || {
        (mask != 0).then(|| {
            let i = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            i
        })
    })
}

/// The draw pile as the plans read it (`aims`): its cards kind by kind (`Card::same_kind`, a debuffed
/// copy apart from a live one), each kind's first card in the pile standing for it, in
/// `Card::order_cmp`'s order, with how many of it there are
struct Pile {
    cards: Vec<Card>,
    /// each card's kind (its place in `kinds`)
    kind_of: Vec<u16>,
    flags: hand::RuleFlags,
    kinds: Vec<(Card, u32)>,
    /// the kinds of each rank as straights and sets see it (`hand::card_id`: Stone cards have none)
    of_rank: [Kinds; 16],
    /// the kinds that count as each suit for a flush (`Suit::ALL`'s order)
    of_suit: [Kinds; 4],
    /// whether each kind is one card
    single: bool,
}

/// Whether two cards are one kind to the plans
fn one_kind(x: &Card, y: &Card) -> bool {
    x.same_kind(y) && x.debuff == y.debuff
}

/// The suits `c` counts as for a flush, a bit each in `Suit::ALL`'s order
fn flush_suits(c: &Card, flags: hand::RuleFlags) -> u8 {
    Suit::ALL.iter().enumerate().filter(|(_, s)| hand::is_suit(c, **s, false, true, flags.smeared)).fold(0, |m, (k, _)| m | 1 << k)
}

impl Pile {
    fn of(cards: &[Card], flags: hand::RuleFlags) -> Pile {
        // the kinds met, those of one rank and suit chained from its slot (the slots in
        // `Card::order_cmp`'s order), so each card is compared with the few it could be
        const NONE: u16 = u16::MAX;
        let slot = |c: &Card| (15 - (c.rank.0 as usize & 15)) * 4 + c.suit as usize;
        let mut met: Vec<(Card, u32, u16)> = Vec::with_capacity(cards.len());
        let mut kind_of: Vec<u16> = Vec::with_capacity(cards.len());
        let mut chain = [NONE; 64];
        for c in cards {
            let head = &mut chain[slot(c)];
            let mut at = *head;
            while at != NONE && !one_kind(&met[at as usize].0, c) {
                at = met[at as usize].2;
            }
            if at != NONE {
                met[at as usize].1 += 1;
            } else if met.len() < NONE as usize {
                met.push((*c, 1, *head));
                at = (met.len() - 1) as u16;
                *head = at;
            }
            kind_of.push(at);
        }
        // (each with its place in `met`)
        let mut kinds: Vec<(Card, u32, u16)> = Vec::with_capacity(met.len());
        for mut at in chain {
            let from = kinds.len();
            while at != NONE {
                let (c, n, next) = met[at as usize];
                kinds.push((c, n, at));
                at = next;
            }
            if kinds.len() - from > 1 {
                kinds[from..].sort_by(|x, y| x.0.order_cmp(&y.0));
            }
        }
        let mut place = vec![NONE; met.len()];
        kinds.iter().enumerate().for_each(|(k, x)| place[x.2 as usize] = k as u16);
        kind_of.iter_mut().for_each(|k| *k = place.get(*k as usize).copied().unwrap_or(NONE));
        let mut kinds: Vec<(Card, u32)> = kinds.into_iter().map(|(c, n, _)| (c, n)).collect();
        if kinds.len() > KIND_WORDS * 64 {
            // too many for a set: those alike in all that decides which plans they fit (119 such kinds at
            // most) are one, its first card standing for them
            let fits = |c: &Card| (if c.is_stone() { 0 } else { c.rank.0 }, flush_suits(c, flags), c.debuff);
            let mut few: Vec<(Card, u32)> = Vec::new();
            let of: Vec<u16> = kinds
                .iter()
                .map(|(c, n)| {
                    let at = few.iter().position(|f| fits(&f.0) == fits(c)).unwrap_or_else(|| {
                        few.push((*c, 0));
                        few.len() - 1
                    });
                    few[at].1 += n;
                    at as u16
                })
                .collect();
            kind_of.iter_mut().for_each(|k| *k = of.get(*k as usize).copied().unwrap_or(NONE));
            kinds = few;
        }
        let single = kinds.len() == cards.len();
        let (mut of_rank, mut of_suit) = ([Kinds::default(); 16], [Kinds::default(); 4]);
        for (k, (c, _)) in kinds.iter().enumerate() {
            if !c.is_stone() {
                of_rank[c.rank.0 as usize & 15].add(k);
            }
            let suits = flush_suits(c, flags);
            for (s, set) in of_suit.iter_mut().enumerate() {
                if suits >> s & 1 != 0 {
                    set.add(k);
                }
            }
        }
        Pile { cards: cards.to_vec(), kind_of, flags, kinds, of_rank, of_suit, single }
    }

    /// How many cards of the pile are of the kinds `set`
    fn count(&self, set: Kinds) -> usize {
        if self.single { set.len() } else { set.iter().map(|k| self.kinds[k].1 as usize).sum() }
    }

    /// The pile's cards of the kinds `set`, as they lie in it
    fn lying(&self, set: Kinds) -> Vec<Card> {
        self.cards.iter().zip(&self.kind_of).filter(|(_, k)| set.has(**k as usize)).map(|(c, _)| *c).collect()
    }

    /// The whole pile in `Card::order_cmp`'s order
    fn sorted(&self) -> Vec<Card> {
        if self.single && self.kinds.len() == self.cards.len() {
            return self.kinds.iter().map(|k| k.0).collect();
        }
        let mut v = self.cards.clone();
        v.sort_by(Card::order_cmp);
        v
    }
}

/// What the plans of a hand read of its cards and the pile alone: the pile by its kinds, the plans
/// (`aims`), and what completes each of them. The boards an analysis compares play the same deals, so
/// one is kept for every decision with that hand and pile (`known::Decisions::plans`)
pub(crate) struct Plans {
    pile: Pile,
    aims: Vec<Aim>,
    /// each plan's middle completion, and all of them (`Plans::completed`)
    middle: Vec<std::sync::OnceLock<Ways>>,
    all: Vec<std::sync::OnceLock<Ways>>,
    draws: std::sync::OnceLock<Draws>,
}

/// Ways a plan is completed (`aim_completions`), each with the hand it makes
struct Ways(Vec<(Made, hand::HandInfo)>);

/// Kept with the plans, or worked out for one board
enum Told<'a, T> {
    Kept(&'a T),
    Own(T),
}

impl<T> std::ops::Deref for Told<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match self {
            Told::Kept(x) => x,
            Told::Own(x) => x,
        }
    }
}

impl Plans {
    fn of(hand: &[Card], deck: &[Card], flags: hand::RuleFlags, last: bool) -> Plans {
        let pile = Pile::of(deck, flags);
        let aims = aims(hand, &pile, last);
        let none = || aims.iter().map(|_| std::sync::OnceLock::new()).collect();
        Plans { middle: none(), all: none(), draws: Default::default(), pile, aims }
    }

    /// `of`, or what an earlier decision of this analysis worked out
    fn known(hand: &[Card], deck: &[Card], flags: hand::RuleFlags, last: bool) -> std::sync::Arc<Plans> {
        let make = || Plans::of(hand, deck, flags, last);
        let known = crate::progress::decisions(|d| d.plans.clone());
        let Some(known) = known else { return make().into() };
        let key = crate::known::key(|k| {
            k.cards(hand);
            k.cards(deck);
            k.word(flags.bits() | (last as u64) << 8);
        });
        known.get_or(key, make)
    }

    /// Plan `k`'s completions, or (`middle`) the middle one of them; `hand`: the hand they're the plans of
    fn completed(&self, b: &Board, hand: &[Card], k: usize, middle: bool) -> Told<'_, Ways> {
        let a = &self.aims[k];
        // (`Made::of` asks the board only for which five of more cards are played)
        if a.keep.len() + a.groups().iter().map(|g| g.need).sum::<usize>() > 5 {
            return Told::Own(Ways::of(b, a, hand, &self.pile, middle));
        }
        Told::Kept(if middle { &self.middle } else { &self.all }[k].get_or_init(|| Ways::of(b, a, hand, &self.pile, middle)))
    }

    /// The draws that stand for the cards held beside a hand (`Ends`)
    fn draws(&self) -> &Draws {
        self.draws.get_or_init(|| Draws::of(self.pile.sorted()))
    }
}

impl Ways {
    fn of(b: &Board, aim: &Aim, hand: &[Card], pile: &Pile, middle: bool) -> Ways {
        let made = if middle { vec![aim_middle_completion(b, aim, hand, pile)] } else { aim_completions(b, aim, hand, pile) };
        Ways(made.into_iter().map(|m| (hand::detect(m.cards(), pile.flags), m)).map(|(i, m)| (m, i)).collect())
    }
}

/// A plan's cards of the hand, by their places, in the order the plan has them
#[derive(Clone, Copy)]
struct Kept {
    at: [u8; Kept::MOST],
    len: u8,
}

impl Kept {
    /// The most cards of a hand a plan looks at: a bigger hand's plans are of its first ones
    const MOST: usize = 63;

    /// Those of `mask`, ascending, then those of `more`
    fn of(mask: u64, more: u64) -> Kept {
        let mut k = Kept { at: [0; Kept::MOST], len: 0 };
        for i in places(mask).chain(places(more)) {
            k.at[k.len as usize] = i as u8;
            k.len += 1;
        }
        k
    }
    fn len(&self) -> usize {
        self.len as usize
    }
    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.at[..self.len()].iter().map(|&i| i as usize)
    }
    /// Its cards in `hand`
    fn cards<'h>(&'h self, hand: &'h [Card]) -> impl Iterator<Item = Card> + 'h {
        self.iter().map(|i| hand[i])
    }
}

impl std::fmt::Debug for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// Cards a plan still needs from the pile: the kinds that fit, how many cards that is and how many of
/// them are needed
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Fits {
    kinds: Kinds,
    count: usize,
    need: usize,
}

/// A hand the player could dig for: the cards of the hand it keeps, the hand they'd make, and
/// what the draw pile must still give (each: the cards that fit, how many are needed).
#[derive(Debug, Clone, Copy)]
struct Aim {
    /// plans that differ only in how many singles they keep beside a group (the group's rank):
    /// one of them at most gets the full estimate
    family: Option<i32>,
    hand: HandType,
    keep: Kept,
    /// the cards kept, a bit for each place
    kept: u64,
    /// one group of cards needed, or two
    groups: [Fits; 2],
    two: bool,
}

impl Aim {
    fn groups(&self) -> &[Fits] {
        &self.groups[..1 + self.two as usize]
    }
    /// Whether it keeps every card `other` keeps
    fn keeps_all_of(&self, other: &Aim) -> bool {
        other.kept & !self.kept == 0
    }
    /// Each group's count of cards that fit and of cards needed (`draw_odds`)
    fn odds_groups(&self) -> ([(usize, usize); 2], usize) {
        (self.groups.map(|g| (g.count, g.need)), 1 + self.two as usize)
    }
}

/// Every hand worth digging for, from the game's own hand rules (misc_functions.lua
/// `get_flush`, `get_straight`, `get_X_same`, with Four Fingers, Shortcut and Smeared Joker): a
/// flush of each suit with 2+ cards of it; each straight with all but 1 or 2 of its ranks in
/// hand (one card of each kept), and each straight flush (a suit's flush part with a straight,
/// misc_functions.lua `evaluate_poker_hand`); one more of a rank you hold 2+ of (Three, Four,
/// Five of a Kind); a Full House from Two Pair; one more of a single card's rank beside a Pair
/// (Two Pair) or Three of a Kind (a Full House). Hands already made aren't aims (the best play
/// has them), but on the round's last hand (`last`) a flush made is: one more of its suit, as the
/// sets and straights already have a plan up from a made one (a bigger set, another run).
fn aims(hand: &[Card], pile: &Pile, last: bool) -> Vec<Aim> {
    use HandType::*;
    let f = pile.flags;
    let need = if f.four_fingers { 4 } else { 5 };
    let mut out: Vec<Aim> = Vec::with_capacity(16);
    let aim = |hand, keep: Kept, fits: Kinds, need| Aim {
        family: None,
        hand,
        kept: keep.iter().fold(0, |m, i| m | 1 << i),
        keep,
        groups: [Fits { kinds: fits, count: pile.count(fits), need }, Fits::default()],
        two: false,
    };
    debug_assert!(hand.len() <= Kept::MOST, "plans of a hand of {} cards", hand.len());
    let ones = |m: u64| m.count_ones() as usize;
    // the hand's cards of each suit as flushes count it, and of each rank as straights see it
    // (Stone cards have none); an Ace is also 1
    let (mut of_suit, mut of_rank) = ([0u64; 4], [0u64; 16]);
    for (i, c) in hand.iter().enumerate().take(Kept::MOST) {
        let suits = flush_suits(c, f);
        of_suit.iter_mut().enumerate().for_each(|(s, m)| *m |= ((suits >> s & 1) as u64) << i);
        if !c.is_stone() {
            of_rank[c.rank.0 as usize & 15] |= 1 << i;
        }
    }
    for (&held, &fits) in of_suit.iter().zip(&pile.of_suit) {
        let keep = ones(held);
        let count = pile.count(fits);
        if keep >= 2 && keep < need && count + keep >= need {
            out.push(aim(Flush, Kept::of(held, 0), fits, need - keep));
        } else if last && keep >= need && keep < hand.len() && count > 0 {
            // on the round's last hand, a flush made: one more of its suit, the best five of them
            // played (a flush short of the score needed has no other way up)
            out.push(aim(Flush, Kept::of(held, 0), fits, 1));
        }
    }
    let runs = straight_runs(need, f.shortcut);
    // of two copies of a rank, the one that counts as the suit you hold most (a Wild counts as
    // every suit), so a straight flush stays possible: for every rank a run can have (1 to 14),
    // among the cards `of`
    let pref = |i: usize| (0..4).filter(|&s| of_suit[s] >> i & 1 != 0).map(|s| ones(of_suit[s])).max().unwrap_or(0);
    let copies = |of: u64| -> [Option<u8>; 15] {
        std::array::from_fn(|r| {
            let m = of_rank[if r == 1 { 14 } else { r }] & of;
            if r == 0 || m == 0 {
                None
            } else if m & (m - 1) == 0 {
                Some(m.trailing_zeros() as u8)
            } else {
                places(m).max_by_key(|&i| (pref(i), std::cmp::Reverse(i))).map(|i| i as u8)
            }
        })
    };
    let any_copy = copies(u64::MAX);
    let ace_high = |r: i32| if r == 1 { 14 } else { r as usize };
    // runs keeping the same cards and missing one rank are one draw (open-ended: either end's
    // rank completes it); one missing two ranks needs both
    // (the cards kept and the fits of the ranks one away; and the pairs of ranks two away, each by
    // the place of its draw)
    let mut straights: Vec<(u64, Kinds, bool)> = vec![];
    let mut two_away: Vec<(usize, [usize; 2])> = vec![];
    for run in runs.iter() {
        let (mut keep, mut missing, mut n) = (0u64, [0usize; 2], 0);
        for &r in run {
            match any_copy[r as usize] {
                Some(i) => keep |= 1 << i,
                None => {
                    if n < 2 {
                        missing[n] = ace_high(r);
                    }
                    n += 1;
                }
            }
        }
        if n == 0 || n > 2 {
            continue;
        }
        let at = straights.iter().position(|s| s.0 == keep).unwrap_or_else(|| {
            straights.push((keep, Kinds::default(), false));
            straights.len() - 1
        });
        if n == 1 {
            straights[at].1 = straights[at].1.or(pile.of_rank[missing[0]]);
            straights[at].2 = true;
        } else if !two_away.contains(&(at, missing)) {
            two_away.push((at, missing));
        }
    }
    // the likeliest way to draw two cards (the most that fit), of the ways `ways` (the last on a tie)
    let likeliest = |ways: &mut dyn Iterator<Item = [Kinds; 2]>| -> Option<[Fits; 2]> {
        ways.map(|w| w.map(|kinds| Fits { kinds, count: pile.count(kinds), need: 1 })).filter(|g| g.iter().all(|x| x.count > 0)).max_by_key(|g| g[0].count * g[1].count)
    };
    for (at, &(keep, fits, one)) in straights.iter().enumerate() {
        if one {
            let a = aim(Straight, Kept::of(keep, 0), fits, 1);
            if a.groups[0].count > 0 {
                out.push(a);
            }
            continue;
        }
        // two ranks away: the likeliest way to fill it (the most cards that fit), unless these
        // cards are part of a straight one rank away (that draw is the likelier one)
        if straights.iter().any(|s| s.2 && keep & !s.0 == 0) {
            continue;
        }
        if let Some(groups) = likeliest(&mut two_away.iter().filter(|t| t.0 == at).map(|t| t.1.map(|r| pile.of_rank[r]))) {
            out.push(Aim { groups, two: true, ..aim(Straight, Kept::of(keep, 0), Kinds::default(), 1) });
        }
    }
    // Straight flushes, by the game's rule: a flush part and a straight part found apart
    // (misc_functions.lua `evaluate_poker_hand`; with Four Fingers each is 4 of the 5 cards
    // played), so a play holds `need` cards of the suit and at most 5 − need others. For each
    // suit and straight: the suit's copy of each rank, another only within that allowance, else
    // the rank is drawn; then the suit's other cards in hand, as many as there's room for (the
    // flush part). One card away, its fits are the cards that make a straight flush with what's
    // kept (`hand::detect`); two away, a card of each missing rank, as many of them of the suit
    // as the flush part still lacks.
    let off_suit = 5 - need;
    for s in 0..4 {
        // the play needs `need` cards of the suit, and digs bring at most 2 of them
        if ones(of_suit[s]) + 2 < need {
            continue;
        }
        let suit_copy = copies(of_suit[s]);
        // (the cards kept, the ranks missing and how many they are)
        let mut plans: Vec<(u64, [usize; 2], usize)> = vec![];
        for run in runs.iter() {
            let (mut keep, mut missing, mut n, mut off) = (0u64, [0usize; 2], 0, 0);
            for &r in run {
                if let Some(i) = suit_copy[r as usize] {
                    keep |= 1 << i;
                } else if let Some(i) = any_copy[r as usize].filter(|_| off < off_suit) {
                    keep |= 1 << i;
                    off += 1;
                } else {
                    if n < 2 {
                        missing[n] = ace_high(r);
                    }
                    n += 1;
                }
            }
            if n > 2 || ones(keep) + n > 5 {
                continue;
            }
            // the flush part: the suit's other cards, the highest, while there's room (a slot for
            // each card drawn, at least one; a run held whole of the suit has none: no card makes
            // a straight flush with it, as 6 cards are no hand: misc_functions.lua `get_flush`)
            for _ in 0..(5 - ones(keep)).saturating_sub(n.max(1)) {
                let more = places(of_suit[s] & !keep).reduce(|a, c| if hand[c].rank.chips() > hand[a].rank.chips() { c } else { a });
                keep |= more.map_or(0, |i| 1 << i);
            }
            if !plans.contains(&(keep, missing, n)) {
                plans.push((keep, missing, n));
            }
        }
        let mut one_away: Vec<u64> = vec![];
        for &(keep, _, _) in plans.iter().filter(|p| p.2 <= 1) {
            // open-ended: both ends keep the same cards, one plan
            if one_away.contains(&keep) {
                continue;
            }
            let kept = Kept::of(keep, 0);
            let mut with = [Card::new(crate::model::Rank(2), Suit::Spades); 6];
            kept.cards(hand).zip(&mut with).for_each(|(c, w)| *w = c);
            let n = kept.len();
            // a card can only make a straight flush with them if it makes a flush (hand.rs
            // `flush`: `need` cards of one suit, as `hand::is_suit` counts them): checked first,
            // detection decides
            let mut could = Kinds::default();
            for (&of_suit, &fits) in of_suit.iter().zip(&pile.of_suit) {
                let held = ones(of_suit & keep);
                if held >= need {
                    could = Kinds::default();
                    (0..pile.kinds.len()).for_each(|k| could.add(k));
                    break;
                }
                if held + 1 >= need {
                    could = could.or(fits);
                }
            }
            let mut fits = Kinds::default();
            for k in could.iter() {
                with[n] = pile.kinds[k].0;
                if hand::detect(&with[..=n], f).contains(StraightFlush) {
                    fits.add(k);
                }
            }
            // already made (no card needed) isn't a plan; a made straight short of the suit is
            if fits != Kinds::default() && !hand::detect(&with[..n], f).contains(StraightFlush) {
                one_away.push(keep);
                out.push(aim(StraightFlush, kept, fits, 1));
            }
        }
        for &(keep, missing, _) in plans.iter().filter(|p| p.2 == 2) {
            if one_away.iter().any(|k| keep & !k == 0) {
                continue;
            }
            let ways: &[[bool; 2]] = match need.saturating_sub(ones(keep & of_suit[s])) {
                0 => &[[false, false]],
                1 => &[[true, false], [false, true]],
                2 => &[[true, true]],
                _ => continue,
            };
            let fits = |r: usize, suited: bool| if suited { pile.of_rank[r].and(pile.of_suit[s]) } else { pile.of_rank[r] };
            if let Some(groups) = likeliest(&mut ways.iter().map(|w| [fits(missing[0], w[0]), fits(missing[1], w[1])])) {
                out.push(Aim { groups, two: true, ..aim(StraightFlush, Kept::of(keep, 0), Kinds::default(), 1) });
            }
        }
    }
    let mut add = |family, hand, keep: Kept, fits: Kinds| {
        let a = Aim { family, ..aim(hand, keep, fits, 1) };
        if a.groups[0].count > 0 {
            out.push(a);
        }
    };
    let mut pairs = 0u32;
    for (r, &held) in of_rank.iter().enumerate().take(15).skip(2) {
        let more = match ones(held) {
            2 => ThreeOfAKind,
            3 => FourOfAKind,
            4 => FiveOfAKind,
            _ => continue,
        };
        pairs |= ((more == ThreeOfAKind) as u32) << r;
        add(None, more, Kept::of(held, 0), pile.of_rank[r]);
    }
    for r1 in places(pairs as u64) {
        for r2 in places(pairs as u64).filter(|&r| r > r1) {
            add(None, FullHouse, Kept::of(of_rank[r1], of_rank[r2]), pile.of_rank[r1].or(pile.of_rank[r2]));
        }
    }
    // one more of a single card's rank beside a group (misc_functions.lua `get_X_same`): Two
    // Pair from a Pair, a Full House from Three of a Kind; the group with one to `AIM_SINGLES`
    // singles, those with the most cards of their rank left first (then the higher), any of
    // whose ranks completes it
    // (a hand already made isn't a plan: two groups make Two Pair, a Full House with three)
    if (2..=14).filter(|&r| ones(of_rank[r]) >= 2).count() == 1 {
        let r = (2..=14).find(|&r| ones(of_rank[r]) >= 2).unwrap();
        let made = match ones(of_rank[r]) {
            2 => Some(TwoPair),
            3 => Some(FullHouse),
            _ => None,
        };
        if let Some(made) = made {
            let mut singles: Vec<(usize, usize)> = (2..=14).filter(|&x| ones(of_rank[x]) == 1).map(|x| (pile.count(pile.of_rank[x]), x)).filter(|x| x.0 > 0).collect();
            singles.sort_unstable_by(|a, c| c.cmp(a));
            let (mut keep, mut fits) = (Kept::of(of_rank[r], 0), Kinds::default());
            for &(_, x) in singles.iter().take(AIM_SINGLES) {
                keep.at[keep.len()] = of_rank[x].trailing_zeros() as u8;
                keep.len += 1;
                fits = fits.or(pile.of_rank[x]);
                add(Some(r as i32), made, keep, fits);
            }
        }
    }
    // the same plan twice (Smeared Joker: Hearts and Diamonds are one suit) counts once
    for k in (1..out.len()).rev() {
        let a = out[k];
        if out[..k].iter().any(|x| x.hand == a.hand && x.kept == a.kept && x.two == a.two && x.groups == a.groups) {
            out.remove(k);
        }
    }
    out
}

/// Every run of `need` ranks a straight can be (misc_functions.lua `get_straight`): consecutive
/// ranks, or with Shortcut a gap of one rank between any two; an Ace is 1 or 14. Computed once
/// per rule set.
fn straight_runs(need: usize, shortcut: bool) -> std::rc::Rc<Vec<Vec<i32>>> {
    type Runs = std::rc::Rc<Vec<Vec<i32>>>;
    thread_local! {
        static RUNS: std::cell::RefCell<Vec<((usize, bool), Runs)>> = const { std::cell::RefCell::new(vec![]) };
    }
    if let Some(r) = RUNS.with(|c| c.borrow().iter().find(|e| e.0 == (need, shortcut)).map(|e| e.1.clone())) {
        return r;
    }
    let mut runs: Vec<Vec<i32>> = vec![];
    for lo in 1..=14 {
        let mut stack = vec![vec![lo]];
        while let Some(run) = stack.pop() {
            if run.len() == need {
                runs.push(run);
                continue;
            }
            let last = *run.last().unwrap();
            for step in if shortcut { 1..=2 } else { 1..=1 } {
                if last + step <= 14 {
                    let mut r = run.clone();
                    r.push(last + step);
                    stack.push(r);
                }
            }
        }
    }
    let runs = std::rc::Rc::new(runs);
    RUNS.with(|c| c.borrow_mut().push(((need, shortcut), runs.clone())));
    runs
}

/// The chance of completing `aim` within `digs` digs, each throwing away up to 5 cards not in
/// it, from `slots` slots of the hand: its size less the cards held back beside the plan, which
/// a dig doesn't throw (`ChaseRound::stays`). None when its cards and the cards it still needs
/// don't fit in those slots (a dig never makes room by throwing the cards held back). A flush: the exact draw (`flush_odds`: the suited cards you draw stay, so later digs
/// see fewer). Others: the cards the digs would see if each refilled every slot outside the
/// aim (up to 5), taken as one draw from the pile (`draw_odds`). As if every one of them went
/// to this plan: `chase` asks it dig by dig. `fixed`: the cards every dig draws whatever it throws
/// (`score::fixed_draw`), all of them kept, in a hand with room for them.
fn aim_odds(aim: &Aim, pile: usize, slots: usize, digs: usize, fixed: Option<usize>) -> f64 {
    let (groups, n) = aim.odds_groups();
    let groups = &groups[..n];
    if let Some(n) = fixed {
        return draw_odds(groups, pile, (digs * n).min(pile));
    }
    if slots < aim.keep.len() + groups.iter().map(|g| g.1).sum::<usize>() {
        return 0.0;
    }
    if aim.hand == HandType::Flush {
        let (fits, n) = groups[0];
        return flush_odds(aim.keep.len(), fits, pile, slots, aim.keep.len() + n, digs);
    }
    let seen = (digs * slots.saturating_sub(aim.keep.len()).min(5)).min(pile);
    draw_odds(groups, pile, seen)
}

/// The round a chase is played out in: the draw pile, hand size, hands and discards left, the
/// score still needed, the best play's average, a later hand's when playing on (`playing_on`)
/// and whether it keeps pace.
#[derive(Clone, Copy)]
struct ChaseRound {
    pile: usize,
    size: usize,
    /// the cards every dig draws, however many it throws (`score::fixed_draw`); none: as many
    fixed: Option<usize>,
    hands: i64,
    discards: i64,
    need: f64,
    best: f64,
    /// a later hand played on, on average (`playing_on`)
    later: f64,
    on_pace: bool,
    /// the most cards the boss's press-play step discards from those held once a hand is played
    /// (`score::hook_takes`: The Hook's 2), a junk hand too
    takes: usize,
    /// the cards held beside the plan's that a dig never throws (`held_value`, `dig_for`): they
    /// take slots a dig would refill
    stays: usize,
    /// what the first dig's discard does to a later hand played on (`dig_board`): the best play
    /// now on the board it leaves against this board's (`ratio`); 1 when it leaves the scores
    lift: f64,
    /// what the policy's alternative to a chase does: off pace with a discard left, it discards
    /// now (the cards outside the best play and those worth holding, `decide_cards_with`'s last
    /// step), so playing on is on the board that discard leaves (`spent_by`: the engine's whole
    /// step, as `lift` is the dig's), the best play now there against this board's (`ratio`); 1
    /// on pace or with nothing to throw (it plays on and keeps its discards), with none left, or
    /// where the discard changes nothing a score reads
    spent: f64,
    /// on the round's last hand, the score still needed when only reaching it counts (`reached`);
    /// None where points count
    last: Option<f64>,
    /// on the round's last hand, playing the best play now as a plan's completion is counted
    /// (`play_reach`: per roll, after the burn), in place of its average
    now: f64,
}

/// What chasing a plan is worth, as the policy plays it out.
struct Chase {
    /// the points the rest of the round is expected to score with it
    value: f64,
    /// whether the policy chases it: it's worth more than playing on
    go: bool,
}

/// On pace, a chase is made only when it's worth more than playing on by this share of the
/// best play (heuristic, in the register; 0.25 and 0.5 measured within noise of each other,
/// before the hand a chase leaves counted the cards worth holding).
const ON_PACE_MARGIN: f64 = 0.5;

/// Chasing `aim` (scoring `score`) dig by dig, against playing on: the points the rest of the
/// round is expected to score either way. The chase is worked out from the last dig back
/// (discards first, then junk hands, each one hand fewer): a later dig is spent only while the
/// chase from there is worth more than playing the hand the first dig leaves (`left`, the same
/// at every dig), then a later hand played on (`later`): a simpler test than the policy's own at its
/// next decision, which sees the new cards and, on pace, its margin and rules. At each dig, the plan is made with its
/// chance given the digs before failed (`aim_odds` between them, with the slots the plan's cards
/// and the cards held back beside them leave, `stays`); else a lesser plan it keeps
/// alive (`lesser`: every card it keeps, the chase keeps) can be made first, and ends it when
/// it puts the round on pace (its score × the hands left after the dig: the flat pace, its own growth
/// isn't worked out); else the chase goes
/// on, or stops with the hand it leaves (`left`: the best play of the hand the first dig leaves). A
/// hand made is played once, the hands after it at a later hand's (`later`), and a junk hand
/// scores nothing; playing on now is the best play now, then `later` each hand after. After a
/// first dig that discards, every hand is on the board its discard leaves (`dig_board`): `score`,
/// `left` and the lesser plans come scored there, and a later hand played on is `later` times
/// `ChaseRound::lift`; the digs after the first count no lift of their own. At the first dig,
/// off pace, playing on is charged the discard the policy makes instead of the chase
/// (`ChaseRound::spent`), so a discard's step is weighed on both sides; playing on after a later
/// dig isn't, as that dig counts none. A lesser plan's chance per
/// dig: its cards among the dig's new ones (other than the plan's own fits; cards drawn
/// toward it in earlier digs aren't counted, the chase throws them away), the best of them
/// when several turn up. On pace, the chase must beat playing on by `ON_PACE_MARGIN` of the
/// best play, but on the round's last hand. On the round's last hand (one hand left, a discard to dig with) the round is that
/// hand alone, so only reaching the score still needed counts: every hand it can end with is
/// worth that score when it reaches it and nothing when it doesn't (`reached`; the caller's
/// `score`, `left` and `lesser` come measured so, their share of samples that reach it), as is
/// playing now (`ChaseRound::now`, `play_reach`: no `spent` is charged there); a lesser plan ends
/// the chase when its completion reaches it, and so does the hand a dig leaves, at every dig,
/// where the cards drawn beside it surely reach it (`Left::sure`: they're seen before the next).
/// `pile`: the draw pile the plans' fits are kinds of.
fn chase(aim: &Aim, score: f64, left: Left, lesser: &[(&Aim, f64)], r: &ChaseRound, pile: &Pile) -> Chase {
    // the hand's slots a dig refills: all but the cards it holds back (`stays`)
    let room = r.size.saturating_sub(r.stays);
    let t = r.fixed.unwrap_or(room.saturating_sub(aim.keep.len()).min(5));
    let digs = (r.discards + r.hands - 1).max(0) as usize;
    // made within j digs
    let made = |j: usize| aim_odds(aim, r.pile, room, j, r.fixed);
    let own = aim.groups().iter().fold(Kinds::default(), |k, g| k.or(g.kinds));
    let fits: usize = aim.groups().iter().map(|g| g.count).sum();
    // each lesser plan's groups without the plan's own fits, the best first
    #[allow(clippy::type_complexity)]
    let mut lesser: Vec<([(usize, usize); 2], usize, f64)> = lesser.iter().map(|(l, sc)| (l.groups.map(|g| (pile.count(g.kinds.without(own)), g.need)), l.groups().len(), *sc)).collect();
    lesser.sort_by(|a, c| c.2.total_cmp(&a.2));
    // a later hand played on after the first dig, on the board its discard leaves (`lift`;
    // `score`, `left` and the lesser plans come scored there); playing on now without it
    let later = r.later * r.lift;
    // the round's last hand: a hand counts the score needed when it reaches it, else nothing
    let last = r.last;
    // the hands left at dig s (a junk hand once the discards are gone)
    let hands_at = |s: usize| if s as i64 >= r.discards { r.hands - (s as i64 - r.discards) } else { r.hands };
    // playing on at dig s instead of digging (at the first, charged the policy's own discard; at a
    // later one with cards that don't surely reach the score needed, else it has been played)
    let stay = |s: usize| {
        let h = hands_at(s) as f64;
        if s == 0 && last.is_some() { r.now } else if s == 0 { (r.best + (h - 1.0) * r.later) * r.spent } else { left.rest + (h - 1.0) * later }
    };
    let mut out = Chase { value: stay(0), go: false };
    // the chase from the next dig on, when the policy goes on with it
    let mut next: Option<f64> = None;
    let mut f1 = made(digs);
    for s in (0..digs).rev() {
        let f0 = made(s);
        let hit = if f0 < 1.0 { ((f1 - f0) / (1.0 - f0)).clamp(0.0, 1.0) } else { 1.0 };
        let hands = hands_at(s);
        let after = if s as i64 >= r.discards { hands - 1 } else { hands };
        let ends = |x: f64| x + (after - 1).max(0) as f64 * later;
        let pile = r.pile.saturating_sub(t * s).saturating_sub(fits);
        let (mut miss, mut stop) = (1.0, 0.0);
        for (groups, n, sc) in &lesser {
            let q = draw_odds(&groups[..*n], pile, t.min(pile));
            // on the last hand: made, it stops the chase when its completion reaches the score
            // needed (`sc`, measured so, is that score times its share that does)
            if let Some(need) = last {
                let q = q * (sc / need).min(1.0);
                stop += miss * q * need;
                miss *= 1.0 - q;
                continue;
            }
            // whether the policy stops there: the made hand's score every hand left, the flat pace
            // (the made hand's own growth isn't worked out; the current hand's `later` would credit
            // it with growth it may not give, a Flush with the Two Pair's on Spare Trousers)
            if sc * (after as f64) < r.need {
                continue;
            }
            stop += miss * q * ends(*sc);
            miss *= 1.0 - q;
        }
        let mut value = hit * ends(score) + (1.0 - hit) * (stop + miss * left.or(next.unwrap_or_else(|| stay(s + 1)), last));
        // a junk hand is a played hand: the press-play step then discards from the cards held
        // (the plan's, those kept for their held value and the rest the junk hand, of up to 5,
        // leaves), the plan's among them; the plan goes on only when none of its cards is
        // taken, else the round plays on from the hand that dig leaves (the cards drawn in
        // place of those taken aren't counted toward it)
        if s as i64 >= r.discards && r.takes > 0 {
            let held = r.size - r.size.saturating_sub(aim.keep.len() + r.stays).min(5);
            let k = r.takes.min(held);
            let spared = comb(held.saturating_sub(aim.keep.len()), k) / comb(held, k).max(1.0);
            value = spared * value + (1.0 - spared) * left.or(stay(s + 1), last);
        }
        // the margin is in points: on the last hand the values are the score needed times a
        // chance, so none there
        let margin = if s == 0 && r.on_pace && last.is_none() { ON_PACE_MARGIN * r.best } else { 0.0 };
        out = Chase { value, go: value > stay(s) + margin };
        next = out.go.then_some(value);
        f1 = f0;
    }
    out
}

/// The chance that `seen` cards drawn from a pile of `pile` hold at least `need` of each
/// (disjoint) group of `size` cards: the multivariate hypergeometric, exactly.
fn draw_odds(groups: &[(usize, usize)], pile: usize, seen: usize) -> f64 {
    // (kept as `flush_odds`, by the groups in order (the sum's order), the pile and the cards seen
    // packed in one number: up to 3 groups of up to 255 cards needing up to 15, piles up to 1023)
    let make = || draw_odds_uncached(groups, pile, seen);
    if groups.len() > 3 || pile > 1023 || seen > 1023 || groups.iter().any(|&(size, need)| size > 255 || need > 15) {
        return make();
    }
    let key = groups.iter().fold(((groups.len() as u64) << 20) | ((pile as u64) << 10) | seen as u64, |k, &(size, need)| (k << 12) | ((size as u64) << 4) | need as u64);
    odds_seen(key | 1 << 62, make)
}

fn draw_odds_uncached(groups: &[(usize, usize)], pile: usize, seen: usize) -> f64 {
    let in_groups: usize = groups.iter().map(|g| g.0).sum();
    if in_groups > pile {
        return 0.0;
    }
    let total = comb(pile, seen);
    if total == 0.0 {
        return 0.0;
    }
    // ways over the groups' counts (each at least its need), the rest from outside them
    fn ways(groups: &[(usize, usize)], left: usize, rest: usize, comb: &dyn Fn(usize, usize) -> f64) -> f64 {
        match groups.split_first() {
            None => comb(rest, left),
            Some((&(size, need), more)) => (need..=size.min(left)).map(|x| comb(size, x) * ways(more, left - x, rest, comb)).sum(),
        }
    }
    (ways(groups, seen, pile - in_groups, &comb) / total).min(1.0)
}

/// Plans given the full estimate (`aim_score`) after the screen on one completion
/// (`aim_quick`)
const AIM_FINALISTS: usize = 2;

/// The most single cards a Two Pair or Full House plan keeps beside its group (`aims`): each
/// more is another rank that completes it and one card fewer drawn per dig. Measured
/// (2026-10-10, `tests/player.rs`): 1: 60.97%, 2: 61.03%, 3: 60.73% (with three, plans overrate
/// themselves: a pair among the cards drawn isn't counted, and fewer are drawn)
const AIM_SINGLES: usize = 2;

/// The screen for `aim_score`: its middle completion only (not the best, not the worst), every
/// random roll failing, with the cards held beside it (`held_beside`: the first draw).
fn aim_quick((b, scorer): (&Board, &Scorer), plans: &Plans, k: usize, hand: &[Card], held: &[usize], ends: Option<&Ends>) -> f64 {
    let aim = &plans.aims[k];
    let kept: Vec<Card> = held.iter().filter(|&&i| aim.kept >> i & 1 == 0).map(|&i| hand[i]).collect();
    let middle = plans.completed(b, hand, k, true);
    let (made, info) = &middle.0[0];
    let info = *info;
    debug_assert_eq!(info, scorer.detect(made.cards()));
    if let Some(e) = ends
        && let Some(f) = AimBeside::of(b, scorer, aim, hand, &kept, e).and_then(|a| a.score(made, info, a.told(made, info)?, 0))
    {
        return f.score;
    }
    let mut held_buf = Vec::new();
    held_beside_into(aim, hand, made.cards(), &made.rest, &kept, ends, 0, &mut held_buf);
    scorer.score(b, made.cards(), &held_buf, info).score
}

/// A plan's completions scored beside the cards drawn (`held_beside`), what doesn't change with them
/// told once
struct AimBeside<'a> {
    b: &'a Board,
    scorer: &'a Scorer,
    aim: &'a Aim,
    hand: &'a [Card],
    kept: &'a [Card],
    ends: &'a Ends<'a>,
    /// the plan's own cards (`card_code`)
    own: ([u64; TAKEN_MAX], usize),
    /// `kept` told as held, up to as many as leave room for so many cards played
    base: std::cell::Cell<Option<(usize, Held)>>,
}

impl<'a> AimBeside<'a> {
    fn of(b: &'a Board, scorer: &'a Scorer, aim: &'a Aim, hand: &'a [Card], kept: &'a [Card], ends: &'a Ends<'a>) -> Option<Self> {
        scorer.reads_as()?;
        let (mut own, mut n) = ([0; TAKEN_MAX], 0);
        for c in aim.keep.cards(hand) {
            *own.get_mut(n)? = card_code(&c)?;
            n += 1;
        }
        Some(AimBeside { b, scorer, aim, hand, kept, ends, own: (own, n), base: Default::default() })
    }

    /// What `made`'s cards add, those that score and those held beside them but for the cards drawn: with
    /// how many those are
    fn told(&self, made: &Made, info: hand::HandInfo) -> Option<(Tally, Held, usize)> {
        let of = self.scorer.tell_played(self.b, made.cards(), info)?;
        let room = self.ends.size.saturating_sub(made.len);
        let held = made.rest.len() + self.kept.len();
        let base = if !made.rest.is_empty() {
            let mut held = made.rest.clone();
            held.extend_from_slice(self.kept);
            held.truncate(room);
            self.scorer.tell_held(self.b, &held)?
        } else {
            match self.base.get() {
                Some((r, h)) if r == room => h,
                _ => {
                    let h = self.scorer.tell_held(self.b, &self.kept[..room.min(self.kept.len())])?;
                    self.base.set(Some((room, h)));
                    h
                }
            }
        };
        Some((of, base, room - held.min(room)))
    }

    /// `made` scored with draw `s` (`told`: its own)
    fn score(&self, made: &Made, info: hand::HandInfo, (of, base, count): (Tally, Held, usize), s: usize) -> Option<Floor> {
        // the cards drawn to complete it: its cards but the plan's own
        let (mut taken, mut n) = ([0; TAKEN_MAX], 0);
        let (mut own, len) = self.own;
        if count > 0 {
            for c in made.cards().iter().chain(&made.rest) {
                let code = card_code(c)?;
                match own[..len].iter_mut().find(|o| **o == code) {
                    Some(o) => *o = 0,
                    None => {
                        *taken.get_mut(n)? = code;
                        n += 1;
                    }
                }
            }
        }
        let drawn = self.ends.drawn(self.b, self.scorer, &taken[..n], count, s)?;
        self.scorer.score_told(self.b, made.cards(), info, &of, &base.then(&drawn), || {
            let mut held = Vec::new();
            held_beside_into(self.aim, self.hand, made.cards(), &made.rest, self.kept, Some(self.ends), s, &mut held);
            held
        })
    }
}

/// The draw pile (in a fixed order) shuffled for draws `0..HELD_DRAWS_LAST`, each order worked out
/// once, when first asked
struct Draws {
    pile: Vec<Card>,
    orders: [std::sync::OnceLock<Vec<Card>>; HELD_DRAWS_LAST],
}

impl Draws {
    fn of(pile: Vec<Card>) -> Draws {
        Draws { pile, orders: Default::default() }
    }

    fn order(&self, s: usize) -> &[Card] {
        self.orders[s].get_or_init(|| {
            let mut order = self.pile.clone();
            shuffle(&mut order, &mut Rng::new(0x4e1d_0000 + s as u64));
            order
        })
    }
}

/// The draws and the hand size, when the score reads held cards: the cards a completed plan holds
/// beside it then count the ones drawn into the slots it doesn't keep, the same draws for every plan,
/// completion and dig.
struct Ends<'a> {
    draws: &'a Draws,
    size: usize,
    /// the first cards of each order told as held (`Row`), by what reads them there
    rows: std::cell::RefCell<Vec<(ReadAs, Rows)>>,
}

/// `Ends::rows` of one board, by the draw
type Rows = [Option<Row>; HELD_DRAWS_LAST];

/// The most cards left out of a draw that `Ends::drawn` tells
const TAKEN_MAX: usize = 16;

impl<'a> Ends<'a> {
    fn new(draws: &'a Draws, size: usize) -> Self {
        Self { draws, size, rows: Default::default() }
    }

    /// What `draw_into` of up to a hand's `size` cards would add held beside a hand on `scorer`'s
    /// board `b`, the cards `taken` told by `card_code`; none where that can't be told
    fn drawn(&self, b: &Board, scorer: &Scorer, taken: &[u64], count: usize, s: usize) -> Option<Held> {
        if taken.len() > TAKEN_MAX || count > self.size {
            return None;
        }
        let mut rows = self.rows.borrow_mut();
        let at = match rows.iter().position(|r| scorer.reads_like(&r.0)) {
            Some(at) => at,
            None => {
                rows.push((scorer.reads_as()?, Default::default()));
                rows.len() - 1
            }
        };
        rows[at].1[s].get_or_insert_with(|| scorer.row()).but(b, scorer, self.order(s), count, taken)
    }

    fn order(&self, s: usize) -> &'a [Card] {
        self.draws.order(s)
    }

    /// Appends `count` cards drawn from `self.order(s)` skipping the cards in `taken` (same
    /// result as `held_draws` of the pile without re-shuffling it).
    fn draw_into(&self, taken: &[Card], count: usize, s: usize, out: &mut Vec<Card>) {
        if count == 0 {
            return;
        }
        let order = self.order(s);
        let mut added = 0usize;
        if taken.is_empty() {
            let take = count.min(order.len());
            out.extend_from_slice(&order[..take]);
            return;
        }
        let mut skip_buf = [Card::new(crate::model::Rank(2), Suit::Spades); 8];
        let mut skip_vec;
        let (skip_slice, mut skip_len): (&mut [Card], usize) = if taken.len() <= 8 {
            skip_buf[..taken.len()].copy_from_slice(taken);
            (&mut skip_buf, taken.len())
        } else {
            skip_vec = taken.to_vec();
            let l = skip_vec.len();
            (&mut skip_vec, l)
        };
        for &c in order {
            if added >= count {
                break;
            }
            if skip_len > 0
                && let Some(p) = skip_slice[..skip_len].iter().position(|t| *t == c)
            {
                skip_len -= 1;
                skip_slice.swap(p, skip_len);
                continue;
            }
            out.push(c);
            added += 1;
        }
    }
}

/// A play scored beside `held` and cards drawn from `ends`, what doesn't change with them told once
struct DrawnBeside<'a> {
    b: &'a Board,
    scorer: &'a Scorer,
    played: &'a [Card],
    info: hand::HandInfo,
    held: &'a [Card],
    ends: &'a Ends<'a>,
    told: Option<(Tally, Held)>,
}

impl<'a> DrawnBeside<'a> {
    fn of(b: &'a Board, scorer: &'a Scorer, played: &'a [Card], info: hand::HandInfo, held: &'a [Card], ends: &'a Ends<'a>) -> Self {
        let told = scorer.tell_played(b, played, info).zip(scorer.tell_held(b, held));
        DrawnBeside { b, scorer, played, info, held, ends, told }
    }

    /// With `count` cards of draw `s` held too
    fn score(&self, count: usize, s: usize) -> Floor {
        let (b, scorer) = (self.b, self.scorer);
        let with = || {
            let mut with = Vec::with_capacity(self.held.len() + count);
            with.extend_from_slice(self.held);
            self.ends.draw_into(&[], count, s, &mut with);
            with
        };
        if let Some((of, held)) = &self.told
            && let Some(drawn) = self.ends.drawn(b, scorer, &[], count, s)
            && let Some(f) = scorer.score_told(b, self.played, self.info, of, &held.then(&drawn), with)
        {
            return f;
        }
        scorer.score_apart(b, self.played, &with(), self.info)
    }
}

/// The draws a plan's completions are scored with when they hold drawn cards (`held_beside`),
/// the same for every plan and for the hand a dig leaves: each completion one at least, every
/// draw used (more when the rolls ask for more; heuristic, in the register)
const HELD_DRAWS: usize = 4;

/// `HELD_DRAWS` on the round's last hand, where a completion counts only when it reaches the
/// score needed (`reached`): the cards drawn beside it (Raised Fist's lowest, Baron's Kings)
/// often decide that, so on 4 draws a plan reads in quarters of the score needed (on
/// held_1h3d's traced rounds every plan 0 or a quarter), tying a likely plan with an unlikely
/// one. Only there: in points 16 moved nothing (2026-10-16), and each draw costs every plan's
/// estimate (heuristic, in the register; 8 draws −1.2 and 16 +0.2 points against 736d196 on
/// held_1h3d, 32 as 16)
const HELD_DRAWS_LAST: usize = 16;

/// The samples (a draw of held cards, a roll) an estimate of reaching the score needed on the
/// round's last hand is made of: a plan's completions (`aim_score`; more where it has more
/// completions, each taking one at least), playing now and the hand a dig leaves (`play_reach`).
/// `HELD_DRAWS_LAST` when the score reads held cards (`ends`), else the rolls an average takes.
/// Which held cards The Hook takes isn't sampled: a sample is their average (gap 15)
fn reach_samples(ends: Option<&Ends>) -> usize {
    if ends.is_some() { HELD_DRAWS_LAST } else { MEAN_ROLLS }
}

/// The cards held beside a plan's completion `cards`: `kept` (what its dig leaves in hand beside
/// the plan) and `rest` (the plan's cards beyond the five played), and, when the score reads held
/// cards (`ends`), the hand filled to its size from the pile: draw `s` of `held_draws`, without
/// the completion's own fits. Without `ends`, `kept` alone.
#[cfg(test)]
fn held_beside(aim: &Aim, hand: &[Card], cards: &[Card], rest: &[Card], kept: &[Card], ends: Option<&Ends>, s: usize) -> Vec<Card> {
    let mut out = Vec::new();
    held_beside_into(aim, hand, cards, rest, kept, ends, s, &mut out);
    out
}

/// Allocation-reusing version of `held_beside` writing directly into `out`.
#[allow(clippy::too_many_arguments)]
fn held_beside_into(aim: &Aim, hand: &[Card], cards: &[Card], rest: &[Card], kept: &[Card], ends: Option<&Ends>, s: usize, out: &mut Vec<Card>) {
    out.clear();
    let Some(e) = ends else {
        out.extend_from_slice(kept);
        return;
    };
    // the plan's own cards stay, then `kept` in its order (the cards worth holding first), up to
    // the hand's size: a guard, as a plan whose cards don't fit beside the cards held back is
    // never made (`aim_odds`)
    out.extend_from_slice(rest);
    out.extend_from_slice(kept);
    out.truncate(e.size.saturating_sub(cards.len()));
    let count = e.size.saturating_sub(cards.len() + out.len());
    if count == 0 {
        return;
    }
    // the fits: the completion's cards that aren't the plan's own (stack buffer for <= 16 cards)
    let total_comp = cards.len() + rest.len();
    let mut fits_buf = [Card::new(crate::model::Rank(2), Suit::Spades); 16];
    let mut fits_vec;
    let (fits_slice, mut fits_len): (&mut [Card], usize) = if total_comp <= 16 {
        fits_buf[..cards.len()].copy_from_slice(cards);
        fits_buf[cards.len()..total_comp].copy_from_slice(rest);
        (&mut fits_buf, total_comp)
    } else {
        fits_vec = Vec::with_capacity(total_comp);
        fits_vec.extend_from_slice(cards);
        fits_vec.extend_from_slice(rest);
        (&mut fits_vec, total_comp)
    };
    for target in aim.keep.cards(hand) {
        if let Some(p) = fits_slice[..fits_len].iter().position(|c| *c == target) {
            fits_len -= 1;
            fits_slice.swap(p, fits_len);
        }
    }
    e.draw_into(&fits_slice[..fits_len], count, s, out);
}

/// `count` cards drawn from `pile` (in a fixed order) without the cards `taken`: draw `s` is one
/// order of the whole pile, seeded by `s` alone, whose first cards not taken are drawn, so every
/// plan, and the hand a dig leaves, sees the same draws but where a plan's own fit falls, and a
/// draw of more cards begins with those of fewer
#[cfg(test)]
fn held_draws(pile: &[Card], taken: &[Card], count: usize, s: usize) -> Vec<Card> {
    let mut order: Vec<Card> = pile.to_vec();
    shuffle(&mut order, &mut Rng::new(0x4e1d_0000 + s as u64));
    let mut skip: Vec<Card> = taken.to_vec();
    let mut out = Vec::with_capacity(count);
    for c in order {
        if out.len() >= count {
            break;
        }
        match skip.iter().position(|t| *t == c) {
            Some(p) => {
                skip.swap_remove(p);
            }
            None => out.push(c),
        }
    }
    out
}

/// A plan's hand once made: the cards it's played as (`len` of them), what it weighs among the ways
/// to make it, and its cards beyond the best five, which stay in hand
struct Made {
    cards: [Card; 5],
    len: usize,
    weight: f64,
    rest: Vec<Card>,
}

impl Made {
    /// Of the cards `keep` and `drawn`: what you'd play of them. More than five cards (a plan keeping
    /// five or more) give their best play, which holds the card that completes the plan
    fn of(b: &Board, keep: impl Iterator<Item = Card>, drawn: &[Card], weight: f64) -> Made {
        let none = Card::new(crate::model::Rank(2), Suit::Spades);
        let mut made = Made { cards: [none; 5], len: 0, weight, rest: vec![] };
        for c in keep.chain(drawn.iter().copied()) {
            if made.len < 5 {
                made.cards[made.len] = c;
                made.len += 1;
            } else {
                made.rest.push(c);
            }
        }
        if !made.rest.is_empty() {
            let mut cards: Vec<Card> = made.cards.iter().chain(&made.rest).copied().collect();
            let mut play: Vec<Card> = best_play(b, &cards).map(|p| p.cards.iter().map(|&i| cards[i]).collect()).unwrap_or_else(|| cards.clone());
            play.truncate(5);
            for c in &play {
                if let Some(p) = cards.iter().position(|d| d == c) {
                    cards.swap_remove(p);
                }
            }
            made.cards[..play.len()].copy_from_slice(&play);
            (made.len, made.rest) = (play.len(), cards);
        }
        made
    }

    fn cards(&self) -> &[Card] {
        &self.cards[..self.len]
    }
}

/// Whether a plan is completed by one card of each group (`aim_completions`: every way of it known)
fn one_of_each(aim: &Aim) -> bool {
    aim.groups().iter().all(|g| g.need == 1)
}

/// One of `aim`'s random completions (`AIM_FILLS`): the cards drawn from what fits (`pools`: each
/// group's fits as they lie in the pile)
fn random_fill(aim: &Aim, pools: &[Vec<Card>], rng: &mut Rng) -> Vec<Card> {
    let mut drawn = vec![];
    for (g, fits) in aim.groups().iter().zip(pools) {
        let mut pool = fits.clone();
        for _ in 0..g.need {
            if !pool.is_empty() {
                drawn.push(pool.swap_remove(rng.below(pool.len())));
            }
        }
    }
    drawn
}

/// Only the middle completion (`all[all.len() / 2]`) of `aim_completions`, avoiding building
/// and running `best_play` on the other 9–39 completions during `aim_quick` screening.
fn aim_middle_completion(b: &Board, aim: &Aim, hand: &[Card], pile: &Pile) -> Made {
    let kind = |g: &Fits, n: usize| pile.kinds[g.kinds.iter().nth(n).expect("a plan's fits aren't empty")].0;
    let [first, second] = &aim.groups;
    if one_of_each(aim) {
        if aim.two {
            let n = second.kinds.len();
            let mid = first.kinds.len() * n / 2;
            return Made::of(b, aim.keep.cards(hand), &[kind(first, mid / n), kind(second, mid % n)], 1.0);
        }
        return Made::of(b, aim.keep.cards(hand), &[kind(first, first.kinds.len() / 2)], 1.0);
    }
    let pools: Vec<Vec<Card>> = aim.groups().iter().map(|g| pile.lying(g.kinds)).collect();
    let mut rng = Rng::new(0x1d1e);
    for _ in 0..AIM_FILLS / 2 {
        for g in aim.groups() {
            for k in 0..g.need.min(g.count) {
                let _ = rng.below(g.count - k);
            }
        }
    }
    Made::of(b, aim.keep.cards(hand), &random_fill(aim, &pools, &mut rng), 1.0)
}

/// Random completions drawn for a plan more than one card away
const AIM_FILLS: usize = 4;

/// The ways `aim` can be completed, each with its weight: with one card missing from each
/// group (at most two groups), every distinct card that fits, weighted by its copies (exact);
/// otherwise `AIM_FILLS` draws at
/// random from what fits (a fixed seed: the same draws for every call). Not a fixed "typical"
/// card: the middle ones are neighbouring ranks, so a flush draw looked like a straight flush;
/// spread ones never are, though with Four Fingers and Shortcut one often is.
/// A plan keeping five or more is played as its best five (`Made`): its kept cards and fits beyond
/// them stay in hand.
fn aim_completions(b: &Board, aim: &Aim, hand: &[Card], pile: &Pile) -> Vec<Made> {
    let kept = || aim.keep.cards(hand);
    if !one_of_each(aim) {
        let pools: Vec<Vec<Card>> = aim.groups().iter().map(|g| pile.lying(g.kinds)).collect();
        let mut rng = Rng::new(0x1d1e);
        return (0..AIM_FILLS).map(|_| Made::of(b, kept(), &random_fill(aim, &pools, &mut rng), 1.0)).collect();
    }
    let [first, second] = &aim.groups;
    let mut out = Vec::with_capacity(first.kinds.len() * if aim.two { second.kinds.len() } else { 1 });
    for k in first.kinds.iter() {
        let (c, w) = pile.kinds[k];
        if aim.two {
            out.extend(second.kinds.iter().map(|j| pile.kinds[j]).map(|(d, w2)| Made::of(b, kept(), &[c, d], w as f64 * w2 as f64)));
        } else {
            out.push(Made::of(b, kept(), &[c], w as f64));
        }
    }
    out
}

/// What completing `aim` is expected to score: the weighted average over its completions
/// (`aim_completions`), random effects at their average (`MEAN_ROLLS` rolls in all, or one a held
/// draw where those are more) when the
/// middle completion or any Lucky card in it is random. Held beside it: `held`, and when the
/// score reads held cards (`ends`), the hand as it is then (`held_beside`: what the dig leaves
/// and the draws into the rest, `HELD_DRAWS` of them over the completions, `HELD_DRAWS_LAST` on
/// the last hand). `last`: the score still needed when the hand is the round's last, where only
/// reaching it counts (`chase`): each
/// completion is then worth that score if it reaches it, else nothing. `burns`: each completion
/// scored at the better of the board's discards left and none, as the policy burns them before
/// playing it when that scores more (`burn_pays`).
#[allow(clippy::too_many_arguments)]
fn aim_score((b, scorer): (&Board, &Scorer), plans: &Plans, k: usize, hand: &[Card], held: &[usize], ends: Option<&Ends>, last: Option<f64>, burns: bool) -> f64 {
    let aim = &plans.aims[k];
    let kept: Vec<Card> = held.iter().filter(|&&i| aim.kept >> i & 1 == 0).map(|&i| hand[i]).collect();
    let all = plans.completed(b, hand, k, false);
    let all = &all.0;
    let (middle, mid_info) = &all[all.len() / 2];
    let (mid, mid_info) = (middle.cards(), *mid_info);
    debug_assert_eq!(mid_info, scorer.detect(mid));
    let lucky = |c: &Card| c.enhancement == Some(Enhancement::Lucky);
    // the middle completion's floor, when worked out for the check (it's its score when nothing
    // is random); a floor that asked for no roll (`Floor::asked`) is its ceiling too
    let mut mid_floor = None;
    let mut held_buf = Vec::with_capacity(ends.map_or(kept.len(), |e| e.size));
    let mid_held = |out: &mut Vec<Card>| held_beside_into(aim, hand, mid, &middle.rest, &kept, ends, 0, out);
    let beside = ends.and_then(|e| AimBeside::of(b, scorer, aim, hand, &kept, e));
    let random = all.iter().any(|x| x.0.cards().iter().any(lucky)) || {
        let told = beside.as_ref().and_then(|a| a.score(middle, mid_info, a.told(middle, mid_info)?, 0));
        let floor = told.unwrap_or_else(|| {
            mid_held(&mut held_buf);
            scorer.score(b, mid, &held_buf, mid_info)
        });
        mid_floor = Some(floor.score);
        floor.asked && {
            mid_held(&mut held_buf);
            scorer.on(b, mid, &held_buf, mid_info, &mut crate::engine::Lucky) > floor.score
        }
    };
    let none = none_left(b, scorer, burns);
    let beside = beside.filter(|_| !random && none.is_none());
    // the better of the two boards, on the same roll (`same`: the rolls before this score)
    let burned = |x: f64, cards: &[Card], held: &[Card], info: hand::HandInfo, same: Option<Rng>| match &none {
        Some((z, burnt)) => x.max(match same {
            Some(mut r) => burnt.on(z, cards, held, info, &mut r),
            None => burnt.score(z, cards, held, info).score,
        }),
        None => x,
    };
    let mut rolls = Rng::new(0x1d1e);
    let per = if random { MEAN_ROLLS.div_ceil(all.len()) } else { 1 };
    // with drawn cards held, every completion one draw at least, and every one of the
    // `HELD_DRAWS` draws used (`HELD_DRAWS_LAST` on the last hand)
    let draws = if last.is_some() { reach_samples(ends) } else { HELD_DRAWS };
    let per = if ends.is_some() { per.max(draws.div_ceil(all.len())) } else { per };
    let (mut total, mut weight) = (0.0, 0.0);
    let mut s = 0;
    for (k, &(ref made, info)) in all.iter().enumerate() {
        let (cards, w, rest) = (made.cards(), made.weight, &made.rest);
        let told = beside.as_ref().and_then(|a| Some((a, a.told(made, info)?)));
        for r in 0..per {
            // (as below, where nothing is rolled)
            if let Some((a, told)) = &told
                && let Some(f) = a.score(made, info, *told, s % draws)
            {
                s += 1;
                total += w * reached(f.score, last);
                weight += w;
                continue;
            }
            // every plan on the same draws (the hand a dig leaves too, on the last hand; in points on the first `HELD_DRAWS`)
            held_beside_into(aim, hand, cards, rest, &kept, ends, s % draws, &mut held_buf);
            s += 1;
            let same = random.then(|| rolls.clone());
            let x = match (random, mid_floor) {
                (true, _) => scorer.on(b, cards, &held_buf, info, &mut rolls),
                (false, Some(f)) if ends.is_none() && k == all.len() / 2 && r == 0 => f,
                (false, _) => scorer.score(b, cards, &held_buf, info).score,
            };
            total += w * reached(burned(x, cards, &held_buf, info, same), last);
            weight += w;
        }
    }
    total / weight
}

/// A score as the round counts it (`chase`): as it is, or on the round's last hand (`last`: the
/// score still needed) the score needed when it reaches it, else nothing
fn reached(x: f64, last: Option<f64>) -> f64 {
    match last {
        Some(need) if x >= need => need,
        Some(_) => 0.0,
        None => x,
    }
}

/// The cards of `hand` outside `play` that add to its score while held (Baron's Kings, Steel
/// cards, Shoot the Moon's Queens, …: the engine's held effects): thrown away, they'd cost
/// the play now. One scoring per card, left out. Under a press-play discard that takes some of
/// the cards held (The Hook), when the score reads held cards, a card is measured against what
/// throwing it puts in its place, a card from `pile` (each of its cards as likely), over every
/// set the step could take: a discard or a dig draws back to hand size, so the step picks from
/// as many cards either way, and the card counts only when it stays, with the cards it may stay
/// with (Raised Fist reads the lowest one left), and, where a copy joker's order set before Play
/// reads which cards are held, also where the step takes it or its replacement. Left out instead, every plain card beside a
/// Steel one looked worth holding, as a card the Hook might take in its place (4.7-7.7 points
/// on the enhanced deck's Hook rounds, gap 15); against a card that adds nothing, any card Raised
/// Fist could read. What the step's discard of the card itself does (Castle, Hit the Road)
/// isn't counted. When the step takes every card held, none is worth holding. On a copy joker's
/// board the cards held count by the order the simulated round sets before Play on the hand
/// without the step's discard (`score::joker_order_before_press`, queue gap 37 (d)): an order
/// chosen on what the step leaves would move some of those counts, and make none count where
/// it takes every card or no held card is read (the two shortcuts below).
fn held_value(b: &Board, scorer: &Scorer, hand: &[Card], play: &[usize], pile: &[Card]) -> Vec<usize> {
    let played: Vec<Card> = play.iter().map(|&i| hand[i]).collect();
    let rest: Vec<usize> = (0..hand.len()).filter(|i| !play.contains(i)).collect();
    let n = rest.len();
    let full: Vec<Card> = rest.iter().map(|&i| hand[i]).collect();
    let takes = score::hook_takes(b, n);
    if takes > 0 && takes >= n {
        return vec![];
    }
    let info = scorer.detect(&played);
    let of = |held: &[Card]| if takes == 0 { scorer.score(b, &played, held, info).score } else { score::score_pressed(b, &played, held, &mut Unlucky, false).score };
    // with no held card read, none adds (and a drawn one only could: a Steel card)
    if takes == 0 || pile.is_empty() || !score::held_read(b, &full) {
        // nor does taking one away change anything, unless one is face down, which the order the
        // cards are put in reads (`score::score_pressed`) or the step's discard reads it
        if takes == 0 && !score::held_read(b, &full) && !played.iter().chain(&full).any(|c| c.face_down) {
            return vec![];
        }
        let all = of(&full);
        return (0..n).filter(|&k| of(&full.iter().enumerate().filter(|&(j, _)| j != k).map(|(_, c)| *c).collect::<Vec<_>>()) < all).map(|k| rest[k]).collect();
    }
    // a copy joker's order set before Play reads the cards held (none without one)
    let copy = score::BoardMeta::of(b).has_copy;
    // the pile's cards, each kind once with its copies, in a fixed order
    let mut sorted = pile.to_vec();
    sorted.sort_by(|x, y| x.order_cmp(y));
    let mut kinds: Vec<(Card, f64)> = vec![];
    for c in sorted {
        match kinds.last_mut() {
            Some(last) if last.0 == c => last.1 += 1.0,
            _ => kinds.push((c, 1.0)),
        }
    }
    // the jokers' order set before Play on the hand the step picked from
    // (`score::joker_order_before_press`: the full hand, or, where the card at place k was
    // thrown for a card of the pile (`swap`: k and the pile's kind), with that card in its
    // place), as the simulated round sets it (`pressed_and_scored`)
    type Order = Option<Vec<usize>>;
    let mut orders: std::collections::HashMap<Option<(usize, usize)>, Order> = std::collections::HashMap::new();
    let mut order_of = |swap: Option<(usize, usize)>| -> Order {
        if !copy {
            return None;
        }
        orders
            .entry(swap)
            .or_insert_with(|| {
                let mut before = full.clone();
                if let Some((k, d)) = swap {
                    before.remove(k);
                    before.push(kinds[d].0);
                }
                score::joker_order_before_press(b, &played, &before)
            })
            .clone()
    };
    // the play's score on `order` with the held cards but those of `gone` (by place in `rest`; a
    // hand holds fewer than 64) and the pile's card `drawn` (a card thrown for it still held),
    // each scored once
    let mut seen: std::collections::HashMap<(u64, Option<usize>, Order), f64> = std::collections::HashMap::new();
    let mut score = |gone: u64, drawn: Option<usize>, order: &Order| -> f64 {
        *seen.entry((gone, drawn, order.clone())).or_insert_with(|| {
            let mut held: Vec<Card> = (0..n).filter(|j| gone & (1 << j) == 0).map(|j| full[j]).collect();
            held.extend(drawn.map(|d| kinds[d].0));
            score::score_pressed_in(b, order.as_deref(), &played, &held, &mut Unlucky, false).score
        })
    };
    let sets = score::hook_sets(b, n);
    let mut keep = vec![];
    let own_order = order_of(None);
    for (k, &i) in rest.iter().enumerate() {
        // what a card drawn in its place scores over the card, on each set: differences, so a
        // card that adds no more than any drawn one comes to 0 exactly. A set that takes its
        // place (the card, or what replaced it) leaves the same cards held either way, so it
        // counts only where the jokers' order set before Play differs with the card drawn there
        // (a copy joker set to copy Shoot the Moon rather than Baron when a King is thrown)
        // (summed set by set as before the sets that take its place counted, so where none
        // does the sum is the same to the last bit)
        let mut gain = 0.0;
        for g in &sets {
            let takes = g.contains(&k);
            if takes && !copy {
                continue;
            }
            let gone = g.iter().fold(0u64, |m, &j| m | (1 << j));
            // (the set's own score once, where a term needs it)
            let mut own = None;
            for (d, (_, w)) in kinds.iter().enumerate() {
                let order = order_of(Some((k, d)));
                if takes && order == own_order {
                    continue;
                }
                let own = *own.get_or_insert_with(|| score(gone, None, &own_order));
                gain += w * (if takes { score(gone, None, &order) } else { score(gone | (1 << k), Some(d), &order) } - own);
            }
        }
        if gain < 0.0 {
            keep.push(i);
        }
    }
    keep
}

/// Simulates the rest of a round with the `decide` policy.
pub fn sim_round(board: &Board, start: &RoundStart, rng: &mut Rng) -> RoundResult {
    sim_round_uses(board, start, rng, &[])
}

/// A consumable held in a blind, as the round simulation can use it: the cards it changes in
/// hand (each must still be there), the cards it puts into your hand, and levels it adds.
#[derive(Debug, Clone, Default)]
pub struct Use {
    pub name: String,
    /// The consumable's key: once used, it's no longer held (its `RoundGoals::seen` entries go)
    pub key: String,
    pub swap: Vec<(Card, Card)>,
    /// A card effect on places in the round's starting hand (one that goes on a face-down card),
    /// done to whatever cards are there (`effect_on`; `uses_on` puts it on the cards a round
    /// dealt, `placed`)
    pub at: Vec<(CardEffect, Vec<usize>)>,
    pub add: Vec<Card>,
    /// The cards it destroys (The Hanged Man), each of which must still be in hand: the hand is
    /// short of them until its next draw, after a play or a discard (`RoundStart::short`)
    pub remove: Vec<Card>,
    /// What the deck it leaves is worth to the run by Ante 8 beside keeping it for a later hand
    /// (the log of the ratio of the two, `LongRun::decks_value`; below nothing where a later
    /// hand's targets are worth more), added to the round's value when it's used
    /// (`RoundGoals::used`)
    pub long: f64,
    pub levels: [i64; 12],
    /// A Planet card: Constellation grows ×0.1 when it's used
    pub planet: bool,
    /// The effects on places (`at`) as `uses_on` put them on the cards a round dealt there: done
    /// after `swap`, their cards added after `add`
    pub placed: Vec<Placed>,
}

/// An effect on places (`Use::at`) on the cards a round dealt there (`uses_on`): the cards at its
/// places, the change it makes to them (`swap`, each card it changes) and the cards it adds
/// (Cryptid's copies), with the effect itself kept, so while one of its cards is face down each
/// draw of what that card could be (`decide_unseen`) puts it on the cards the draw has at those
/// places (`Use::unplaced`), not on the card it really is (gap 25 (a))
#[derive(Debug, Clone)]
pub struct Placed {
    pub effect: CardEffect,
    /// The cards at its places, in the places' order (`effect_on` reads which is which: Death's
    /// left and right); none when a place is past the hand's end
    pub cards: Vec<Card>,
    pub swap: Vec<(Card, Card)>,
    pub add: Vec<Card>,
}

impl Placed {
    /// `effect` on the cards at `places` in `hand` (`effect_on`)
    pub fn new(b: &Board, hand: &[Card], effect: CardEffect, places: &[usize]) -> Placed {
        let new = effect_on(b, hand, effect, places);
        Placed {
            effect,
            cards: if places.iter().all(|&p| p < hand.len()) { places.iter().map(|&p| hand[p]).collect() } else { vec![] },
            swap: places.iter().filter(|&&p| p < hand.len() && new[p] != hand[p]).map(|&p| (hand[p], new[p])).collect(),
            add: new.iter().skip(hand.len()).copied().collect(),
        }
    }
}

/// Where card `c` is in `hand`, among the places not `taken`: the card itself (its debuff aside;
/// face down or up as it was first), else a face-up one alike but for its face, else a face-up one
/// of its kind (two alike but one played this ante, The Pillar's): a face-down card is never
/// taken for another by what it really is
fn find_card(hand: &[Card], c: &Card, taken: &[bool]) -> Option<usize> {
    let key = |x: &Card, face: bool| Card { debuff: false, face_down: face && x.face_down, ..*x };
    (0..hand.len())
        .find(|&i| !taken[i] && key(&hand[i], true) == key(c, true))
        .or_else(|| (0..hand.len()).find(|&i| !taken[i] && !hand[i].face_down && key(&hand[i], false) == key(c, false)))
        .or_else(|| (0..hand.len()).find(|&i| !taken[i] && !hand[i].face_down && hand[i].same_kind(c)))
}

/// `find_card`, among the places `on` first (none: anywhere), so of two cards alike it's the one
/// there
fn find_card_on(hand: &[Card], c: &Card, taken: &[bool], on: &[usize]) -> Option<usize> {
    if on.is_empty() {
        return find_card(hand, c, taken);
    }
    let elsewhere: Vec<bool> = (0..hand.len()).map(|i| taken[i] || !on.contains(&i)).collect();
    find_card(hand, c, &elsewhere).or_else(|| find_card(hand, c, taken))
}

/// Where each of `cards` is in `hand` (`find_card_on`, each place once); none: one isn't there
fn find_cards(hand: &[Card], cards: &[Card], on: &[usize]) -> Option<Vec<usize>> {
    let mut taken = vec![false; hand.len()];
    cards
        .iter()
        .map(|c| {
            let i = find_card_on(hand, c, &taken, on)?;
            taken[i] = true;
            Some(i)
        })
        .collect()
}

impl Use {
    /// The places in `hand` of the cards it destroys (`remove`) when it goes on the cards at `on`
    /// (`apply_on`); none where one isn't there
    pub fn removed_from(&self, hand: &[Card], on: &[usize]) -> Vec<usize> {
        find_cards(hand, &self.remove, on).unwrap_or_default()
    }

    /// The board and hand it leaves, its cards found by what they are (a later hand of a simulated
    /// round, where two alike are the same to it); none where one isn't in `hand`
    pub fn apply(&self, b: &Board, hand: &[Card]) -> Option<(Board, Vec<Card>)> {
        self.apply_on(b, hand, &[])
    }

    /// `apply` on the cards at the places `on` in `hand`: a consumable used first changes the
    /// cards it names, not others like them (which of two alike is changed matters to the move
    /// after it: one the boss keeps selected is played, one named is kept)
    pub fn apply_on(&self, b: &Board, hand: &[Card], on: &[usize]) -> Option<(Board, Vec<Card>)> {
        // every card a place effect reads still in hand, the one it leaves as it is too (Death's
        // right card, Cryptid's original): the game uses it only on cards selected in hand
        // (card.lua `Card:can_use_consumeable`); an effect on each card alone (The World's suit)
        // needs only the cards it changes, which `swap` finds
        let reads = |p: &Placed| matches!(p.effect, CardEffect::CopyLeftToRight | CardEffect::Copies(_));
        if self.placed.iter().any(|p| reads(p) && find_cards(hand, &p.cards, on).is_none()) {
            return None;
        }
        let mut h = hand.to_vec();
        let mut done = vec![false; h.len()];
        for (from, to) in self.swap.iter().chain(self.placed.iter().flat_map(|p| &p.swap)) {
            let i = find_card_on(&h, from, &done, on)?;
            // a card a consumable changed is seen (the game flips it face up and back, card.lua
            // `Card:use_consumeable`, which clears the mark of one drawn flipped: gap 25), its
            // debuff what it is after (`debuff_after`)
            h[i] = Card { face_down: false, ..debuff_after(b, &h[i], *to, i) };
            done[i] = true;
        }
        for (effect, places) in &self.at {
            if places.iter().any(|&p| p >= h.len()) {
                return None;
            }
            h = effect_on(b, &h, *effect, places);
        }
        if !self.remove.is_empty() {
            let gone = find_cards(&h, &self.remove, on)?;
            h = (0..h.len()).filter(|i| !gone.contains(i)).map(|i| h[i]).collect();
        }
        h.extend(self.add.iter().chain(self.placed.iter().flat_map(|p| &p.add)).copied());
        let mut b = b.clone();
        if let Some(g) = b.goals.as_mut() {
            g.seen.retain(|(k, _, _)| k != &self.key);
            g.used += self.long;
        }
        // the cards it adds to your deck (`add`, and Cryptid's copies of a card at a place) or
        // destroys
        b.playing_cards += h.len() as i64 - hand.len() as i64;
        for (l, d) in b.levels.iter_mut().zip(self.levels) {
            if d != 0 {
                *l = l.with_level(l.level + d);
            }
        }
        if self.planet {
            for j in b.jokers.iter_mut().filter(|j| j.key == "j_constellation") {
                j.x_mult += 0.1;
            }
        }
        // its slot is free for a Blue Seal's planet
        b.planet_slots += 1;
        Some((b, h))
    }

    /// This consumable with each place effect whose cards include one face down in `hand` turned
    /// back into an effect on the places its cards have now (`at`), so a draw of the face-down
    /// cards (`decide_unseen`) or a round that deals them anew (the oracle's futures) puts it on
    /// the cards it has there (`uses_on`), not on the card it really is; the rest as it is
    fn unplaced(&self, hand: &[Card]) -> Use {
        let mut u = self.clone();
        let mut kept = vec![];
        for p in std::mem::take(&mut u.placed) {
            // where each of its cards is now, as `apply` finds them
            match find_cards(hand, &p.cards, &[]).filter(|at| !p.cards.is_empty() && at.iter().any(|&i| hand[i].face_down)) {
                Some(at) => u.at.push((p.effect, at)),
                None => kept.push(p),
            }
        }
        u.placed = kept;
        u
    }
}

/// What a won round is worth beyond winning it, in the advice's measure (by Ante 8, and in Best
/// play's round also in this ante's blinds still ahead, `value::Ahead`): each planet a Blue Seal
/// makes, by the hand played last (it's that hand's planet), each dollar, each card worth
/// drawing, and what the jokers a round changes are left with.
/// The round simulation uses it to choose between winning now and playing on for more.
#[derive(Debug, Clone, Default)]
pub struct RoundGoals {
    /// By Ante 8: a planet of each hand, a dollar (as a share of the run's value)
    pub planet: [f64; 12],
    pub dollar: f64,
    /// In this ante's blinds still ahead (`value::Ahead`): the shift a planet of each hand and a
    /// dollar give the log-odds of getting through them, from `ahead`
    pub planet_ahead: [f64; 12],
    pub dollar_ahead: f64,
    /// The log-odds of getting through this ante's blinds still ahead with your board as it is
    /// (with the shops before them, `value::Ahead::base`), where the shifts are taken from;
    /// nothing counted there: every shift none
    pub ahead: f64,
    /// What each hand and each discard left over in a won round pays at the cash-out
    /// (state_events.lua `G.FUNCS.evaluate_round`: `modifiers.money_per_hand`,
    /// `money_per_discard`, the run's `money_per_hand` and `money_per_discard`)
    pub per_hand: f64,
    pub per_discard: f64,
    /// Cards worth drawing this round, and by how much: (the held consumable's key, the card,
    /// how much more it's worth used on that card than on the best card in your hand). Gone
    /// once the consumable is used.
    pub seen: Vec<(String, Card, f64)>,
    /// What the consumables the round has used so far leave the run by their deck changes
    /// (`Use::long`, their logs added), read off the board (`at`): kept in the round's
    /// `Grown::used`, so a lost round's counts nothing
    pub used: f64,
    /// A future already being looked ahead into: it plays to the same goals, but doesn't
    /// look ahead again (`play_on_instead`)
    pub no_lookahead: bool,
    /// The `seen` credit the round already has (per consumable), when a future continues it
    pub carried: Vec<(String, f64)>,
    /// What the numbers each joker a round changes (`engine::CHANGE_IN_ROUND`) leave at its end
    /// are worth (`grown`); empty: none counted
    pub jokers: std::sync::Arc<Vec<JokerWorth>>,
    /// The cards of the hand and the draw pile the analysis started from that a blind still
    /// ahead reads once played this ante (The Pillar's debuff), each kind with the shift playing
    /// one gives the log-odds of getting through those blinds (`value::Ahead::played`): added to
    /// the round's `Grown::ahead` as each is played (`played_shift`). Empty: none counted
    pub played_ahead: std::sync::Arc<Vec<(Card, f64)>>,
}

/// What a joker's numbers left at a round's end are worth (`RoundGoals::jokers`), against its
/// numbers when the analysis started (`start`, as `Joker::lasting` counts them), in two parts
/// kept apart, as a choice is worth its chance to get through times the long-run value of what
/// it leaves (`JokerWorth::of`, `RoundGoals::value`): by Ante 8, one more Mult, ×Mult and Chip
/// each (`per`, taken as linear) and the joker used up (`gone`: Ice Cream, Seltzer, Ramen), with
/// `floor` never less than that, so a fall costs at most what losing it does; and in this ante's
/// blinds still ahead (`ahead`, Best play's round only)
#[derive(Debug, Clone)]
pub struct JokerWorth {
    /// The joker (`Joker::id`: its place on your board, not 0) and its key
    pub id: u32,
    pub key: String,
    pub start: [f64; 3],
    pub per: [f64; 3],
    pub gone: f64,
    /// Whether a fall is floored at `gone`: not in the projection that asks what a joker kept
    /// and played for is worth (`LongRun::played_for`), where the floor would make every fall
    /// below a typical find free; there it's linear in its numbers, used up as its numbers at
    /// none (Mult 0, ×1, Chips 0, as `grown_over` counts it), so using up one that already fell
    /// earns nothing (and one worth only its loss, Seltzer, counts nothing: `round_worths` drops it)
    pub floor: bool,
    pub ahead: AheadWorth,
    /// Its counter as the analysis started (`Joker::counter`) and what a unit of it is worth in
    /// its numbers by Ante 8 (`Joker::counter_lasting`: Yorick's progress to its next ×Mult step);
    /// `None` where it has none
    pub counter: Option<(f64, [f64; 3])>,
}

/// What a joker's numbers do to the chance of getting through this ante's blinds still ahead,
/// as a shift of its log-odds (`value::Ahead::joker`; linear in the log-odds, not in the chance,
/// so many steps never pass a sure pass: measured 2026-10-18, below): per unit above `start`
/// (`up`); below it, per unit down to `knot` (a step below, `near`) and past it down to none
/// (`far`), as a blind's chance isn't linear in them (a fall of a step on a board on pace may
/// move nothing where a reset loses the boss); and the joker used up (`gone`), never less than
/// that. All nothing: not counted (the growth runs' goals). On 31 joker steps of 43 saved Small
/// and Big Blind states (2026-10-18), 5 and 10 steps up measured against one step extended:
/// extended in the log-odds, off by 0.12 and 0.14 of the chance's share on average; extended
/// linearly in the share, by 0.51 and 1.05.
#[derive(Debug, Clone, Default)]
pub struct AheadWorth {
    pub up: [f64; 3],
    pub near: [f64; 3],
    pub far: [f64; 3],
    pub knot: [f64; 3],
    pub gone: f64,
    /// Whether its loss was measured (`gone`, 0 where the runs didn't show it): not for a joker
    /// followed only for its counter, which a round can't use up (Loyalty Card)
    pub lost: bool,
    /// Its counter (`Joker::counter`), where it has one the round can move
    pub counter: Option<CounterWorth>,
}

/// What a joker's counter (`Joker::counter`: Loyalty Card's place in its cycle, Yorick's
/// discards to its next step, Seltzer's hands left) left at a round's end does in this ante's
/// blinds still ahead (`value::Ahead::counter`): the shift of the log-odds at each value the
/// round can leave it at (`at`, measured, the start's none), against its value as the analysis
/// started (`start`). By Ante 8 a counter counts only as its progress toward a step of the
/// joker's numbers (`Joker::counter_lasting`, `JokerWorth::counter`: Yorick's count), not by
/// these values (Loyalty Card's cycle turns many times by then and Seltzer runs out,
/// `LongRun::lasts`).
#[derive(Debug, Clone, Default)]
pub struct CounterWorth {
    pub start: f64,
    /// (value, shift), by value, the start's (none) among them
    pub at: Vec<(f64, f64)>,
}

impl CounterWorth {
    /// The shift at counter `v`: measured there, else linear between the values measured either
    /// side of it (`value::COUNTER_POINTS`, a budget), else the nearest
    fn of(&self, v: f64) -> f64 {
        let i = self.at.partition_point(|p| p.0 < v);
        match (i.checked_sub(1).map(|k| self.at[k]), self.at.get(i)) {
            (_, Some(&(x, s))) if x == v => s,
            (Some((x0, s0)), Some(&(x1, s1))) => s0 + (s1 - s0) * (v - x0) / (x1 - x0),
            (Some((_, s)), None) | (None, Some(&(_, s))) => s,
            (None, None) => 0.0,
        }
    }
}

impl AheadWorth {
    /// Whether anything is counted
    pub fn counts(&self) -> bool {
        self.up.iter().chain(&self.near).chain(&self.far).any(|&x| x > 0.0) || self.gone != 0.0 || self.counter.as_ref().is_some_and(|c| c.at.iter().any(|p| p.1 != 0.0))
    }

    /// Its counter at `v` (`CounterWorth::of`): nothing where none is followed
    fn counter_of(&self, v: f64) -> f64 {
        self.counter.as_ref().map_or(0.0, |c| c.of(v))
    }

    /// Its numbers at none (Mult 0, ×1, Chips 0) against `start`, before the floor at `gone`:
    /// what losing it costs at least (`value::Ahead::joker`)
    pub fn at_none(&self, start: &[f64; 3]) -> f64 {
        let none = [0.0, 1.0, 0.0];
        (0..3).filter(|&f| start[f] > none[f]).map(|f| self.near[f] * (self.knot[f] - start[f]) + self.far[f] * (none[f] - self.knot[f])).sum()
    }

    /// Losing it, from the shift measured without it (`shift`, nothing where the runs didn't
    /// show it): never a gain, and at least what its numbers at none cost (`at_none`), so a fall
    /// the runs showed isn't floored away where its loss alone wasn't shown
    pub fn loss(&self, shift: f64, start: &[f64; 3]) -> f64 {
        shift.min(0.0).min(self.at_none(start))
    }

    /// The joker with these numbers (`None`: used up), against `start`: the log-odds' shift
    fn of(&self, start: &[f64; 3], now: Option<[f64; 3]>) -> f64 {
        let Some(n) = now else { return self.gone };
        let at = |f: usize| {
            let d = n[f] - start[f];
            if d >= 0.0 {
                self.up[f] * d
            } else if n[f] >= self.knot[f] {
                self.near[f] * d
            } else {
                self.near[f] * (self.knot[f] - start[f]) + self.far[f] * (n[f] - self.knot[f])
            }
        };
        (0..3).map(at).sum::<f64>().max(self.gone)
    }
}

/// The least factor a joker's fall leaves the run's value by Ante 8 at (`JokerWorth::of`): its
/// log stays finite where a fall (without the floor) or a loss is worth the whole run
const LEAST_FACTOR: f64 = 1e-6;

impl JokerWorth {
    /// The joker as the analysis started (`start`, and its counter where it has one)
    fn at_start(&self) -> JokerNow {
        JokerNow { numbers: self.start, counter: self.counter.map(|c| c.0).or(self.ahead.counter.as_ref().map(|c| c.start)) }
    }

    /// Joker `j` (on a board with `hands_played` hands played in the run: Loyalty Card's counter)
    /// worth `per` a unit of its numbers and `gone` used up by Ante 8, and `ahead` in the blinds
    /// still ahead
    pub fn new(j: &Joker, hands_played: i64, per: [f64; 3], gone: f64, floor: bool, ahead: AheadWorth) -> JokerWorth {
        // (its counter whether or not it's debuffed now: a debuff only stops it moving, and the
        // growth runs play your board without the blind's debuffs, `advise.rs` `growth_rounds`)
        let counter = Joker { debuff: false, ..j.clone() }.counter(hands_played).map(|c| (c, j.counter_lasting()));
        JokerWorth { id: j.id, key: j.key.clone(), start: j.lasting(), per, gone, floor, ahead, counter }
    }

    /// What the joker as it stands (`None`: used up) is worth against its start, in the two
    /// parts `Grown` keeps: by Ante 8 the log of 1 + its numbers' worth there (so several jokers'
    /// falls multiply the run's value, each at most to nothing, where added they'd pass it; its
    /// counter there as the progress it makes toward a step of its numbers, `Joker::counter_lasting`:
    /// Yorick's each card discarded a 23rd of its next ×Mult, so the discard that crosses the
    /// step gets a 23rd, not the whole), and its shift in the blinds ahead (its numbers' and its
    /// counter's, added)
    fn of(&self, now: Option<JokerNow>) -> Grown {
        let counter_now = now.and_then(|n| n.counter);
        let counter = counter_now.map_or(0.0, |v| self.ahead.counter_of(v));
        // its counter's progress, as numbers (a step crossed is in the numbers, the counter back
        // at its turn's start: what's left is the progress past it)
        let toward: [f64; 3] = match (self.counter, counter_now) {
            (Some((start, per_unit)), Some(v)) => std::array::from_fn(|f| per_unit[f] * (v - start)),
            _ => [0.0; 3],
        };
        let now = now.map(|n| n.numbers);
        let linear = |n: [f64; 3]| (0..3).map(|f| self.per[f] * (n[f] + toward[f] - self.start[f])).sum::<f64>();
        let long = match (now, self.floor) {
            (Some(n), true) => linear(n).max(self.gone),
            (None, true) => self.gone,
            (Some(n), false) => linear(n),
            (None, false) => linear([0.0, 1.0, 0.0]),
        };
        // numbers and counter together never below losing it, where that loss was measured
        let ahead = self.ahead.of(&self.start, now) + counter;
        let ahead = if self.ahead.lost { ahead.max(self.ahead.gone) } else { ahead };
        Grown { long: (1.0 + long).max(LEAST_FACTOR).ln(), ahead, used: 0.0 }
    }
}

/// A counted joker as the board stands (`RoundGoals::jokers_now`): its numbers
/// (`Joker::lasting`) and its counter (`Joker::counter`, `None`: it has none)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JokerNow {
    pub numbers: [f64; 3],
    pub counter: Option<f64>,
}

/// The counted jokers before a hand or a discard, by `RoundGoals::jokers` entry (`None`: used up)
type JokersNow = Vec<Option<JokerNow>>;

/// `RoundGoals::jokers_now` on the board's goals
fn jokers_now(b: &Board) -> Option<JokersNow> {
    b.goals.as_ref().and_then(|g| g.jokers_now(b))
}

/// `RoundGoals::grown` since `was` (`jokers_now`)
fn grown_since(b: &Board, was: &Option<JokersNow>) -> Grown {
    match (&b.goals, was) {
        (Some(g), Some(w)) => g.grown(w, b),
        _ => Grown::default(),
    }
}

/// What the consumables used so far leave the run (`RoundGoals::used`), on the board's goals
fn used_long(b: &Board) -> f64 {
    b.goals.as_ref().map_or(0.0, |g| g.used)
}

/// `RoundGoals::played_shift` on the board's goals: what a hand's `played` cards do in the
/// blinds still ahead, as `Grown::ahead`
fn played_grown(b: &Board, played: &[Card]) -> Grown {
    Grown { ahead: b.goals.as_ref().map_or(0.0, |g| g.played_shift(played)), ..Default::default() }
}

impl RoundGoals {
    /// A simulated round's value: 0 if lost, else what it leaves you as a choice is worth (the
    /// chance to get through, times the long-run value of what it leaves): 1 plus its planets,
    /// money and the card it drew by Ante 8, times the factor the jokers' numbers leave the run's
    /// value at by Ante 8 (`Grown::long`), times the chance of getting through this ante's blinds
    /// still ahead with what it leaves against the chance with your board as it is (`ahead`
    /// shifted by the jokers', the planets' and the money's shifts: `chance_ratio`). Each part is
    /// at least nothing, so a won round is never worth less than a lost one (money a boss takes,
    /// The Tooth, the only part that could pass it, is floored). `o.grown` is against the
    /// analysis start (an outcome from a board mid-round starts at `at` of it), so outcomes from
    /// any point of a round are valued alike.
    pub fn value(&self, o: &Outcome) -> f64 {
        let (planet, planet_ahead) = o.last.map_or((0.0, 0.0), |h| (self.planet[h as usize], self.planet_ahead[h as usize]));
        let money = o.spare * self.per_hand + o.spare_discards * self.per_discard + o.cash;
        let long = (1.0 + planet * o.planets + self.dollar * money + o.seen).max(0.0) * (o.grown.long + o.grown.used).exp();
        o.won * long * chance_ratio(self.ahead, o.grown.ahead + planet_ahead * o.planets + self.dollar_ahead * money, 0.0)
    }

    /// What `add` adds to a won round (`value`) where the jokers' numbers are at `at` (`at`, as
    /// a round so far left them): the one measure for the simulated player's thresholds
    fn gain(&self, at: Grown, add: Outcome) -> f64 {
        let won = Outcome { won: 1.0, grown: at, ..Default::default() };
        self.value(&Outcome { won: 1.0, grown: at + add.grown, ..add }) - self.value(&won)
    }

    /// What a dollar more adds to a won round (`gain`), the jokers at `at`
    pub fn dollar_worth(&self, at: Grown) -> f64 {
        self.gain(at, Outcome { cash: 1.0, ..Default::default() })
    }

    /// What a planet of hand `h` adds to a won round whose last hand is `h` (`gain`), the jokers
    /// at `at`
    pub fn planet_worth(&self, h: HandType, at: Grown) -> f64 {
        let last = Outcome { won: 1.0, grown: at, last: Some(h), ..Default::default() };
        self.value(&Outcome { planets: 1.0, ..last }) - self.value(&last)
    }

    /// What the counted jokers' numbers on `b` are worth against the analysis start
    /// (`JokerWorth::of`, both parts), with what the consumables used by then leave (`used`): where a round's outcome starts from, so every outcome is
    /// valued against the same start
    pub fn at(&self, b: &Board) -> Grown {
        self.jokers_now(b).map_or(Grown::default(), |now| self.at_now(&now)) + Grown { used: used_long(b), ..Default::default() }
    }

    fn at_now(&self, now: &[Option<JokerNow>]) -> Grown {
        // against each joker at its start, so the analysis start is none in both parts (a joker
        // the projection keeps though weaker than a typical find, an eternal one, has a floor,
        // `gone` by Ante 8, above nothing)
        self.jokers.iter().zip(now).fold(Grown::default(), |s, (w, n)| s + (w.of(*n) - w.of(Some(w.at_start()))))
    }

    /// The counted jokers' numbers and counters now (`None`: used up), by entry, for `grown`;
    /// `None` when none is counted
    pub fn jokers_now(&self, b: &Board) -> Option<JokersNow> {
        (!self.jokers.is_empty()).then(|| self.jokers.iter().map(|w| b.jokers.iter().find(|j| j.id == w.id).map(|j| JokerNow { numbers: j.lasting(), counter: j.counter(b.hands_played) })).collect())
    }

    /// What a hand or a discard changed on the counted jokers since `was` (`jokers_now` before
    /// it), by what each is worth before and after it (`JokerWorth::of`), each found by its
    /// place on your board (`Joker::id`, kept through the round's steps)
    pub fn grown(&self, was: &[Option<JokerNow>], b: &Board) -> Grown {
        let now = self.jokers_now(b).unwrap_or_default();
        self.jokers.iter().zip(was).zip(&now).fold(Grown::default(), |s, ((w, before), after)| s + (w.of(*after) - w.of(*before)))
    }

    /// `grown` as what it adds to a won round (`gain`), from the jokers at `was`
    pub fn grown_worth(&self, was: &[Option<JokerNow>], b: &Board) -> f64 {
        self.gain(self.at_now(was), Outcome { grown: self.grown(was, b), ..Default::default() })
    }

    /// What playing on adds over winning now on the counted jokers (`playing_on_adds`, the
    /// look-ahead's gate, gap 18): `then` (after a play and the winning play after it) against
    /// `won` (after the winning play alone), as `gain` from `won`. Joker by joker (so one joker's
    /// growth doesn't hide another's reset), what the win's numbers take off after the play (a
    /// reset) is left out, each part of `Grown` apart, as playing on can win with a play that
    /// spares it; what it moves a counter by isn't (every hand moves it alike: Loyalty Card's
    /// place in its cycle, Seltzer's hands left), so the counter counts by where the hand more
    /// puts it. `played`: after the play alone. A joker used up by the win after the play stays
    /// used up.
    pub fn added_over(&self, won: &[Option<JokerNow>], played: &[Option<JokerNow>], then: &[Option<JokerNow>]) -> f64 {
        let added = self.jokers.iter().zip(won).zip(played.iter().zip(then)).fold(Grown::default(), |s, ((w, won), (played, then))| {
            let later = w.of(*then);
            // the win after the play keeping the play's numbers, its counter moved
            let later = match (played, then) {
                (Some(p), Some(t)) => {
                    let spared = w.of(Some(JokerNow { numbers: p.numbers, counter: t.counter }));
                    Grown { long: later.long.max(spared.long), ahead: later.ahead.max(spared.ahead), used: later.used.max(spared.used) }
                }
                _ => later,
            };
            s + (later - w.of(*won))
        });
        self.gain(self.at_now(won), Outcome { grown: added, ..Default::default() })
    }

    /// What playing `cards` does in the blinds still ahead (`played_ahead`): the shifts of those
    /// not played this ante yet, added as the jokers' are (linear in the log-odds, heuristic)
    pub fn played_shift(&self, cards: &[Card]) -> f64 {
        if self.played_ahead.is_empty() {
            return 0.0;
        }
        cards.iter().filter(|c| !c.played_this_ante && !c.face_down).filter_map(|c| self.played_ahead.iter().find(|(k, _)| k.like(c)).map(|e| e.1)).sum()
    }

    /// The most a card in `cards` adds (`seen`); a face-down card none (you can't tell it's the
    /// one to use the consumable on)
    pub fn seen_gain(&self, cards: &[Card]) -> f64 {
        cards.iter().filter(|c| !c.face_down).flat_map(|c| self.seen.iter().filter(move |(_, k, _)| k.same_kind(c)).map(|(_, _, g)| *g)).fold(0.0, f64::max)
    }
}

/// Simulated futures per choice when the round simulation weighs winning now against
/// playing on.
const LOOKAHEAD_ROLLOUTS: usize = 8;

/// The least a different finish could add (in `RoundGoals::value`, where winning is 1) for the
/// round simulation to look ahead at all (`play_on_instead`): a cost cut.
const LOOKAHEAD_MIN: f64 = 0.01;

/// A win is on the table: is playing on for a better finish worth more? Compares winning now
/// with `win` against playing on, on a few simulated futures, by `RoundGoals`: the move the
/// policy would make if it weren't finishing (digging with the cards that don't pay at round
/// end), when keeping them could add something (a Blue Seal's planet, the best hand's, a Gold
/// card's money, against what this finish keeps); the play that doesn't
/// win yet and grows the jokers most (`growth_play`), when what it adds over the win it puts off
/// could be worth more than the hand it spends. The futures play on without looking ahead, by the policy alone
/// (`policy_outcomes`).
#[allow(clippy::too_many_arguments)]
/// `finish`: the finish with its uses (`finish_with_uses`: board, hand, winning play, the
/// consumables still held after them), when there is one, else winning now with `win`;
/// `seen_by`: the round's `seen` credit so far.
#[allow(clippy::type_complexity)]
fn play_on_instead(parts: &HandParts, deck: &[Card], hands: i64, discards: i64, scored: f64, target: f64, size: usize, win: &[usize], finish: Option<(&Board, &[Card], &[usize], &[Use], &[Use])>, seen_by: &[(String, f64)], uses: &[Use], rng: &Rng) -> Option<Action> {
    let (b, hand) = (parts.b, parts.hand);
    let g = b.goals.as_ref()?;
    if hands <= 1 || g.no_lookahead {
        return None;
    }
    // the finish as it would be played (with its uses: those it leaves, `fu`, and those it
    // used, in order, `fused`)
    let (fb, fh, fw, fu, fused) = finish.map_or((b, hand, win, uses, &[][..]), |f| (f.0, f.1, f.2, f.3, f.4));
    let played: Vec<Card> = fw.iter().map(|&i| fh[i]).collect();
    let held: Vec<Card> = (0..fh.len()).filter(|i| !fw.contains(i)).map(|i| fh[i]).collect();
    let h = score::score(fb, &played, &held, &mut Unlucky, false).hand;
    // the most a different finish could add by the cards that pay at round end: every one in
    // hand kept, a Blue Seal's planet the best one, against what this finish keeps
    let paying: Vec<Card> = pays_at_end(b, hand).into_iter().map(|i| hand[i]).collect();
    // (both on what the finish's consumables leave the run, or what they add would count as more
    // kept by it)
    let at = Grown { used: used_long(fb), ..g.at(b) };
    let best = HandType::ALL.iter().map(|&h| g.planet_worth(h, at)).fold(0.0, f64::max);
    let dollar = g.dollar_worth(at);
    let most = best * seal_planets(b, &paying) + dollar * held_dollars(&paying);
    // what this finish keeps of them once the press-play step went (The Hook), on average
    let kept = over_hook_sets(fb, &held, |left| (g.planet_worth(h, g.at(fb)) * seal_planets(fb, left) + dollar * held_dollars(left), 0.0)).0;
    let for_held = most - kept >= LOOKAHEAD_MIN;
    let for_growth = growth_play(parts, g, target - scored, win, (fb, fh, fw, fused));
    if !for_held && for_growth.is_none() {
        return None;
    }
    let mut alts: Vec<Move> = vec![];
    if for_held {
        // what the policy does when not finishing now, with the cards that pay at round end kept
        let keep = pays_at_end(b, hand);
        let free: Vec<usize> = (0..hand.len()).filter(|i| !keep.contains(i)).collect();
        let cards: Vec<Card> = free.iter().map(|&i| hand[i]).collect();
        let rest = parts.within(&free, &cards);
        let alt = match decide_cards_with(b, &cards, deck, hands, discards, f64::INFINITY, size.saturating_sub(keep.len()).max(1), true, Some(&rest), true) {
            Action::Play(v, _) => Move::Play(v.into_iter().map(|k| free[k]).collect()),
            Action::Discard(v) => Move::Discard(v.into_iter().map(|k| free[k]).collect()),
        };
        let same = |v: &[usize]| {
            let mut a = v.to_vec();
            let mut w = win.to_vec();
            a.sort();
            w.sort();
            a == w
        };
        if !matches!(&alt, Move::Play(v) if same(v) || v.is_empty()) {
            alts.push(alt);
        }
    }
    if let Some(v) = for_growth {
        alts.push(Move::Play(v));
    }
    if alts.is_empty() {
        return None;
    }
    // winning now (with its uses) and each way of playing on, on the same futures
    let start = RoundStart::at_decision(hand, deck, size, hands, discards, scored, target);
    // (a use that destroys cards leaves the hand short until its next draw: `RoundStart::dealt`)
    let fstart = RoundStart { hand: fh.to_vec(), ..start.clone() }.dealt();
    let mut moves: Vec<(&Board, &RoundStart, Move, &[Use])> = vec![(fb, &fstart, Move::Play(fw.to_vec()), fu)];
    moves.extend(alts.iter().map(|m| (b, &start, m.clone(), uses)));
    let vals = lookahead_values(&moves, seen_by, lookahead_seed(rng, hands, discards));
    paired_pick(&vals).map(|k| match alts.swap_remove(k - 1) {
        Move::Play(v) => Action::Play(v, true),
        Move::Discard(v) => Action::Discard(v),
    })
}

/// The look-ahead's futures' seed, from the round's random stream without drawing from it (a
/// round's later rolls and The Hook's picks stay the same whether or not it looked ahead), and
/// the hands and discards left (each decision of a round has its own)
fn lookahead_seed(rng: &Rng, hands: i64, discards: i64) -> u64 {
    rng.clone().next_u64() ^ 0x6c6f_6f6b_6168_6561 ^ ((hands as u64) << 16 | discards as u64)
}

/// Each move from its board and round start, with the consumables still held, valued by the
/// board's `RoundGoals` on the same few simulated futures (`LOOKAHEAD_ROLLOUTS`, from `seed`),
/// each future's value: they play to the same goals without looking ahead again, by the policy
/// alone (`policy_outcomes`); `seen_by`: the round's `seen` credit so far (less what a move's
/// board has used up).
#[allow(clippy::type_complexity)]
fn lookahead_values(moves: &[(&Board, &RoundStart, Move, &[Use])], seen_by: &[(String, f64)], seed: u64) -> Vec<Vec<f64>> {
    lookahead_values_in(moves, seen_by, seed, 0..LOOKAHEAD_ROLLOUTS)
}

/// `lookahead_values` on the futures numbered `range`
#[allow(clippy::type_complexity)]
fn lookahead_values_in(moves: &[(&Board, &RoundStart, Move, &[Use])], seen_by: &[(String, f64)], seed: u64, range: std::ops::Range<usize>) -> Vec<Vec<f64>> {
    moves.iter().map(|(b, start, m, uses)| future_values(&future_board(b, seen_by), b, start, m, uses, seed, range.clone())).collect()
}

/// The board a move's futures play on (`lookahead_values_in`): `b` with its goals told not to
/// look ahead again and carrying the round's `seen` credit so far (`seen_by`, less what `b` has
/// used up)
fn future_board(b: &Board, seen_by: &[(String, f64)]) -> Board {
    let mut fb = b.clone();
    if let Some(pg) = fb.goals.as_mut() {
        pg.no_lookahead = true;
    }
    let mut carried = seen_by.to_vec();
    drop_used_seen(&fb, &mut carried);
    if let Some(pg) = fb.goals.as_mut() {
        pg.carried = carried;
    }
    fb
}

/// The futures numbered `range` of move `m` from `start`, played on `fb` (`future_board` of
/// `b`), each valued by `b`'s goals (0 without goals)
fn future_values(fb: &Board, b: &Board, start: &RoundStart, m: &Move, uses: &[Use], seed: u64, range: std::ops::Range<usize>) -> Vec<f64> {
    let Some(g) = b.goals.as_ref() else { return vec![0.0; range.len()] };
    policy_outcomes(fb, start, m, range, seed, uses).iter().map(|o| g.value(o)).collect()
}

/// Of moves valued on the same rounds (`vals[i]`: move i's value on each), the one clearly
/// better than the first: its mean gain on the first, paired round by round, above two standard
/// errors of it, the largest such gain (the first move on none); `None` when the first stays.
fn paired_pick(vals: &[Vec<f64>]) -> Option<usize> {
    let r = vals.first()?.len();
    if r < 2 {
        return None;
    }
    let mut pick = 0;
    let mut gain = 0.0;
    for (i, v) in vals.iter().enumerate().skip(1) {
        let d: Vec<f64> = v.iter().zip(&vals[0]).map(|(x, y)| x - y).collect();
        let m = d.iter().sum::<f64>() / r as f64;
        let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (r - 1) as f64).sqrt();
        if m > 2.0 * sd / (r as f64).sqrt() + 1e-9 && m > gain {
            pick = i;
            gain = m;
        }
    }
    (pick > 0).then_some(pick)
}

/// The play to grow the jokers a round changes before winning (`play_on_instead`): of the plays
/// `best_play` tries in `hand` that don't surely win yet (floor below `need`), the one that
/// grows them most (`RoundGoals::grown`), then one that leaves the winning play `win` in hand,
/// then the highest floor; only when what playing it before the win adds over winning now
/// (`playing_on_adds`; `finish`: winning now as it would be played, its board after the
/// consumables it uses, its hand, the play and those consumables) is worth more than the hand it spends (a spare
/// hand's money) by `LOOKAHEAD_MIN`, the most playing on could add; topped up with fillers
/// (`with_fillers`) when they leave its growth as it is. None without such jokers.
fn growth_play(parts: &HandParts, g: &RoundGoals, need: f64, win: &[usize], finish: (&Board, &[Card], &[usize], &[Use])) -> Option<Vec<usize>> {
    let (b, hand) = (parts.b, parts.hand);
    let was = g.jokers_now(b)?;
    let mut best: Option<(f64, bool, f64, Vec<usize>)> = None;
    let mut seen = Growths::default();
    for s in parts.plays().iter().filter(|s| s.5 < need) {
        let &(mask, _, _, _, floor, ..) = s;
        let idx = play_of(hand, mask);
        let grown = seen.of(s, || play_growth(b, parts.scorer(), g, &was, hand, &idx));
        let keeps = !idx.iter().any(|i| win.contains(i));
        let better = best.as_ref().is_none_or(|(bg, bk, bf, _)| {
            if (grown - bg).abs() > 1e-12 {
                grown > *bg
            } else if keeps != *bk {
                keeps
            } else {
                floor > *bf
            }
        });
        if better {
            best = Some((grown, keeps, floor, idx));
        }
    }
    let (grown, keeps, _, idx) = best?;
    let (adds, won) = playing_on_adds(b, g, hand, &idx, win, finish)?;
    if adds - g.dollar_worth(g.at_now(&won)) * g.per_hand < LOOKAHEAD_MIN {
        return None;
    }
    // topped up with the cards a play can spare (`with_fillers`: more drawn next hand) when that
    // grows the jokers as much and leaves the winning play in hand as the play did
    let filled = with_fillers(b, hand, &idx);
    let keeps_too = |v: &[usize]| !keeps || !v.iter().any(|i| win.contains(i));
    Some(if filled.len() > idx.len() && keeps_too(&filled) && play_growth(b, parts.scorer(), g, &was, hand, &filled) >= grown - 1e-12 { filled } else { idx })
}

/// What playing `idx` (cards of `hand`) before the winning play `win` adds over winning now, on
/// the jokers the round's goals count (`RoundGoals::added_over`, gap 18): the board after the play
/// and then the win against the board after the win alone, each hand scored with every roll
/// failing and stepped (`Board::after_hand`). So a counter every hand moves alike (Loyalty Card's
/// place in its cycle) counts by where the hand more puts it, not by the step winning now takes
/// too. Winning now is the finish as it would be played (`finish`: its board after the
/// consumables it uses, its hand, its play and those consumables), and the win after the play
/// the same: those consumables used again on the board the play leaves and the whole hand, then
/// the finish's cards, so what they do to the jokers is on both sides; the cards the play spent
/// are used and played again as they are, the estimate's convention (where a consumable can't
/// be used again, both sides are the plain win, `win`). An estimate for the gate: the futures
/// play the real win.
/// With the counted jokers after winning now; `None` without counted jokers.
fn playing_on_adds(b: &Board, g: &RoundGoals, hand: &[Card], idx: &[usize], win: &[usize], finish: (&Board, &[Card], &[usize], &[Use])) -> Option<(f64, JokersNow)> {
    let cards = |v: &[usize]| -> Vec<Card> { v.iter().map(|&i| hand[i]).collect() };
    let rest = |out: &[usize]| -> Vec<Card> { (0..hand.len()).filter(|i| !out.contains(i)).map(|i| hand[i]).collect() };
    let step = |from: &Board, played: &[Card], held: &[Card]| {
        let mut after = from.clone();
        let _ = after.after_hand(&score::score(from, played, held, &mut Unlucky, false));
        after
    };
    let (fb, fh, fw, fused) = finish;
    let split = |h: &[Card], v: &[usize]| -> (Vec<Card>, Vec<Card>) { (v.iter().map(|&i| h[i]).collect(), (0..h.len()).filter(|i| !v.contains(i)).map(|i| h[i]).collect()) };
    let played = step(b, &cards(idx), &rest(idx));
    // the finish's consumables used again on the board the play leaves, in order, on the whole
    // hand (the cards the play spent included, as the estimate plays them): the hand the finish
    // was played from, its places as they were, so its play `fw` is the same cards (one that
    // destroys cards moves the places: not replayed)
    let replayed = || -> Option<(Board, Vec<Card>)> {
        if fused.iter().any(|u| !u.remove.is_empty()) {
            return None;
        }
        let (mut pb, mut h) = (played.clone(), hand.to_vec());
        for u in fused {
            (pb, h) = u.apply(&pb, &h)?;
        }
        Some((pb, h))
    };
    let (won, then) = match replayed().filter(|(_, h)| h.len() == fh.len()) {
        Some((pb, h)) => {
            let (fp, fk) = split(fh, fw);
            let held: Vec<Card> = (0..h.len()).filter(|i| !fw.contains(i) && !idx.contains(i)).map(|i| h[i]).collect();
            (step(fb, &fp, &fk), step(&pb, &split(&h, fw).0, &held))
        }
        // a consumable that can't be used again there: both sides the plain win
        None => {
            let both: Vec<usize> = idx.iter().chain(win).copied().collect();
            (step(b, &cards(win), &rest(win)), step(&played, &cards(win), &rest(&both)))
        }
    };
    let (won, played, then) = (g.jokers_now(&won)?, g.jokers_now(&played)?, g.jokers_now(&then)?);
    Some((g.added_over(&won, &played, &then), won))
}

/// What playing `idx` (cards of `hand`) changes on the jokers the round's goals count
/// (`RoundGoals::grown` from `was`, `jokers_now`): the hand scored with every roll failing and
/// stepped (`jokers_left`)
fn play_growth(b: &Board, scorer: &Scorer, g: &RoundGoals, was: &[Option<JokerNow>], hand: &[Card], idx: &[usize]) -> f64 {
    let played: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
    g.grown_worth(was, &jokers_left(b, &scorer.leaves(b, &played, &held, scorer.detect(&played))))
}

/// `b` with its jokers as the hand that leaves `left` leaves them, that hand counted as played
/// (`Board::after_hand`, of which the goals read no more: `RoundGoals::jokers_now`)
fn jokers_left(b: &Board, left: &HandLeft) -> Board {
    let mut after = b.clone();
    after.jokers_after_hand(&left.jokers, &left.eaten, left.hooked);
    after.hands_played += 1;
    after
}

/// `play_growth` of a hand's plays, worked out once for those scored as one (`Scored`)
#[derive(Default)]
struct Growths(Vec<Option<f64>>);

impl Growths {
    fn of(&mut self, s: &Scored, grown: impl FnOnce() -> f64) -> f64 {
        if s.6 == ALONE {
            return grown();
        }
        let at = s.6 as usize;
        if self.0.len() <= at {
            self.0.resize(at + 1, None);
        }
        *self.0[at].get_or_insert_with(grown)
    }
}

/// Simulated futures per choice when a play that doesn't win is weighed for growth
/// (`spare_instead`): twice the look-ahead's, as 8 took Square's 4-card play on noise
/// (`player_values` against the player before, before the pace screen: the Square board −0.0026
/// ± 0.0016 of a round with 8, −0.0008 ± 0.0007 with 16; Spare Trousers +0.0067 and +0.0104 with
/// 8, +0.0132 and +0.0183 with 16); run in the steps `SPARE_STEPS`
const SPARE_ROLLOUTS: usize = 16;

/// The futures `spare_instead` runs before all `SPARE_ROLLOUTS`: after the first 4 the sparing
/// play is turned down when it's worth less than the policy's play over them, after 8 when it's
/// worth no more (a budget: a step only ever rejects; 2026-12-02 on e155b88, `player_values` at
/// 8,000 rounds a board against one step of 8: the same values within noise, though a step can
/// turn down a play all 16 would take; the fixture `ride_the_bus_queens_dig`'s quick pass
/// 10.5 → 9.5 s; turning it down at 4 on a tie too lost most of Spare Trousers' gain, +0.0003
/// and −0.0001 of a round against +0.0011 and +0.0016, as both lines are often worth the same
/// over 4 futures, both lost)
const SPARE_STEPS: [usize; 2] = [4, 8];
const _: () = assert!(SPARE_STEPS[0] < SPARE_STEPS[1] && SPARE_STEPS[1] <= SPARE_ROLLOUTS);

/// No win on the table: is a play that grows the jokers the round's goals count clearly more
/// worth more than the policy's `chosen` play (chosen by points: the best play, or a junk hand
/// that digs)? The play `sparing_play` gives (Ride the Bus spared a scored face card, Obelisk its
/// reset, Square's 4 cards, Spare Trousers' Two Pair), looked at only when the round played on
/// after it scores at least what it would after `chosen` (`line_pace`, both alike: each once,
/// then the policy's best play on the board it leaves, so what a reset or a growth does to this
/// round's later hands is in it; a budget, in the register: a play that gives up points by the
/// policy's own measure isn't weighed; since 2026-12-03 also where both fall short of the
/// target, as the round can still be won by the draws), then weighed against `chosen` as
/// `play_on_instead` weighs a finish: by `RoundGoals::value` on the same futures
/// (`SPARE_ROLLOUTS` in the steps `SPARE_STEPS`, `lookahead_values_in`: they play on by the
/// policy without looking ahead, so a growth a later play would reset is weighed as the policy
/// would reset it), taken only when clearly better (`paired_pick`). None without goals that
/// count jokers, inside a future, or without such a play.
#[allow(clippy::too_many_arguments)]
fn spare_instead(b: &Board, parts: &HandParts, deck: &[Card], hands: i64, discards: i64, scored: f64, target: f64, size: usize, chosen: &[usize], seen_by: &[(String, f64)], uses: &[Use], rng: &Rng) -> Option<Vec<usize>> {
    let g = b.goals.as_ref().filter(|g| !g.no_lookahead)?;
    let was = g.jokers_now(b)?;
    let hand = parts.hand;
    if chosen.is_empty() {
        return None;
    }
    let (idx, spare) = sparing_play(b, parts.scorer(), g, &was, hand, &parts.plays(), chosen, hands)?;
    if line_pace(b, hand, &idx, hands) < line_pace(b, hand, chosen, hands) {
        return None;
    }
    let round = RoundStart::at_decision(hand, deck, size, hands, discards, scored, target);
    let seed = lookahead_seed(rng, hands, discards);
    let fb = future_board(b, seen_by);
    let (kept, spared) = (Move::Play(chosen.to_vec()), Move::Play(spare.clone()));
    let vals = spare_futures(|r| future_values(&fb, b, &round, &spared, uses, seed, r), |i| future_values(&fb, b, &round, &kept, uses, seed, i..i + 1)[0])?;
    paired_pick(&vals).map(|_| spare)
}

/// The futures `spare_instead` weighs the sparing play on, in the steps `SPARE_STEPS`: the
/// policy's line's (`kept(i)`, future i) and the sparing line's (`spared(range)`), all
/// `SPARE_ROLLOUTS` of each, or None once a step turns the sparing play down. Each step runs
/// the sparing line's futures first, then the policy's a future at a time, stopped as soon as
/// the step turns it down whatever the policy's futures still to come are worth (a round's
/// value is never below 0, `RoundGoals::value`), so the result is the steps' on all futures.
fn spare_futures(mut spared: impl FnMut(std::ops::Range<usize>) -> Vec<f64>, mut kept: impl FnMut(usize) -> f64) -> Option<[Vec<f64>; 2]> {
    let mut vals = [vec![], vec![]];
    for (step, &upto) in SPARE_STEPS.iter().enumerate() {
        let from = vals[1].len();
        vals[1].extend(spared(from..upto));
        let spared: f64 = vals[1].iter().sum();
        for i in from..upto {
            vals[0].push(kept(i));
            let kept: f64 = vals[0].iter().sum();
            // after the first step only when worth less, after the second when worth no more
            if kept > spared || (step > 0 && kept >= spared) {
                return None;
            }
        }
    }
    let from = vals[1].len();
    vals[1].extend(spared(from..SPARE_ROLLOUTS));
    vals[0].extend((from..SPARE_ROLLOUTS).map(kept));
    Some(vals)
}

/// The play `spare_instead` weighs against `chosen` (and the oracle tries): of `plays` (the
/// hand's, as `best_play` tries them; cards that pay at the end of the round left out while a
/// hand is left after it, as the policy keeps them), the one with the highest floor among those
/// that grow the jokers the goals count (`play_growth`, from `was`) by at least `LOOKAHEAD_MIN`
/// more than `chosen` does (one tried: a budget). The play, and the play topped up with the
/// cards it can spare (`with_fillers`) when that grows the jokers as much.
#[allow(clippy::too_many_arguments)]
fn sparing_play(b: &Board, scorer: &Scorer, g: &RoundGoals, was: &[Option<JokerNow>], hand: &[Card], plays: &[Scored], chosen: &[usize], hands: i64) -> Option<(Vec<usize>, Vec<usize>)> {
    let base = play_growth(b, scorer, g, was, hand, chosen);
    // (a play covers the first `MASK_MAX` cards, as `play_of`)
    let keep: u32 = if hands > 1 { pays_at_end(b, hand).iter().filter(|&&i| i < MASK_MAX).fold(0, |m, &i| m | 1 << i) } else { 0 };
    let mut order: Vec<&Scored> = plays.iter().filter(|s| s.0 & keep == 0).collect();
    order.sort_by(|x, y| y.4.total_cmp(&x.4).then(x.0.cmp(&y.0)));
    let mut seen = Growths::default();
    let (idx, grown) = order.iter().find_map(|s| {
        let grown = seen.of(s, || play_growth(b, scorer, g, was, hand, &play_of(hand, s.0)));
        (grown >= base + LOOKAHEAD_MIN).then(|| (play_of(hand, s.0), grown))
    })?;
    let filled = with_fillers(b, hand, &idx);
    let spare = if filled.len() > idx.len() && filled.iter().all(|&i| i >= MASK_MAX || keep & (1 << i) == 0) && play_growth(b, scorer, g, was, hand, &filled) >= grown - 1e-12 { filled } else { idx.clone() };
    Some((idx, spare))
}

/// What playing `idx` (cards of `hand`) now and playing on after it scores over `hands` hands:
/// its average now, then on the board it leaves (`Board::after_hand`, without The Eye's ban, as
/// `playing_on` steps it) the best play and playing on from there (`playing_on`, the one pace
/// every decision uses), so a play that spares a joker's reset, or a junk hand that digs, is
/// followed by the play the policy would make, not by itself again; of the cards it leaves where
/// a play isn't drawn anew (`playing_out`)
fn line_pace(b: &Board, hand: &[Card], idx: &[usize], hands: i64) -> f64 {
    let played: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
    let mut board = b.clone();
    board.hands_left = hands;
    let o = score::score(&board, &played, &held, &mut Unlucky, false);
    let now = mean_score(&board, hand, idx, o.score);
    if hands <= 1 {
        return now;
    }
    let eye = board.blind.eye_seen;
    let _ = board.after_hand(&o);
    board.blind.eye_seen = eye;
    let hand = if score::fixed_draw(b).is_some() { &held[..] } else { hand };
    now + best_play(&board, hand).map_or(0.0, |p| playing_on(&board, hand, &p, hands - 1))
}

/// What winning now with `win` is worth (`RoundGoals::value`, the measure every move is ranked
/// by): the planets of the Blue Seals left in hand (the planet of the hand played), the money
/// it pays and the Gold cards' held, the hands left over, and the best card drawn for a
/// consumable still held (`seen`), and the discards left over (the board's: a play spends none).
fn finish_value(b: &Board, scorer: &Scorer, g: &RoundGoals, hand: &[Card], win: &[usize], hands: i64, seen: f64) -> f64 {
    let played: Vec<Card> = win.iter().map(|&i| hand[i]).collect();
    let held: Vec<Card> = (0..hand.len()).filter(|i| !win.contains(i)).map(|i| hand[i]).collect();
    let played_shift = g.played_shift(&played);
    // the jokers as a hand leaves them, against the analysis start, and what its cards do in the
    // blinds still ahead once played (The Pillar)
    let grown = |s: &HandLeft| {
        if g.jokers.is_empty() {
            Grown { long: 0.0, ahead: played_shift, used: used_long(b) }
        } else {
            g.at(&jokers_left(b, s)) + Grown { ahead: played_shift, ..Default::default() }
        }
    };
    let value = |s: &HandLeft, grown: Grown, money: f64, planets: f64| {
        let o = Outcome { won: 1.0, spare: (hands - 1) as f64, spare_discards: b.discards_left as f64, cash: s.dollars + money, planets, last: Some(s.hand), seen, grown, ..Default::default() };
        g.value(&o)
    };
    let info = scorer.detect(&played);
    // the boss's press-play discard first (The Hook): when which cards go changes the hand, the
    // value of each set it could take, on average; else the hand once, with what the cards held
    // pay at round end on average (`held_at_end`)
    if score::hook_pick_matters(b, &held) {
        let sets = score::hook_sets(b, held.len());
        let scored = scorer.leaves_each(b, &played, &held, info, &sets);
        let mut left = Vec::with_capacity(held.len());
        let mut now: Option<(&HandLeft, Grown)> = None;
        let total: f64 = sets
            .iter()
            .zip(&scored)
            .map(|(gone, s)| {
                left.clear();
                left.extend((0..held.len()).filter(|i| !gone.contains(i)).map(|i| held[i]));
                // (sets that leave the jokers the same, as most do, one after the other)
                let same = now.filter(|(o, _)| (&o.jokers, &o.eaten, o.hooked) == (&s.jokers, &s.eaten, s.hooked));
                let (_, grown) = *now.insert(same.unwrap_or_else(|| (s, grown(s))));
                value(s, grown, won_money(b, &left), seal_planets(b, &left))
            })
            .sum();
        return total / sets.len() as f64;
    }
    let s = scorer.leaves(b, &played, &held, info);
    let (money, planets) = held_at_end(b, &held);
    value(&s, grown(&s), money, planets)
}

/// The average of `pays` over the cards held while the winning hand scores that are still held at
/// the round's end: every set the boss's press-play step could discard first (`score::hook_sets`:
/// The Hook's 2, any as likely), each once
fn over_hook_sets(b: &Board, held: &[Card], pays: impl Fn(&[Card]) -> (f64, f64)) -> (f64, f64) {
    let sets = score::hook_sets(b, held.len());
    if sets.is_empty() {
        return pays(held);
    }
    let (mut x, mut y) = (0.0, 0.0);
    for gone in &sets {
        let left: Vec<Card> = (0..held.len()).filter(|i| !gone.contains(i)).map(|i| held[i]).collect();
        let (a, c) = pays(&left);
        (x, y) = (x + a, y + c);
    }
    (x / sets.len() as f64, y / sets.len() as f64)
}

/// What the cards held while the winning hand scores pay at the round's end (`won_money`,
/// `seal_planets`), on average over what the press-play step leaves (`over_hook_sets`)
fn held_at_end(b: &Board, held: &[Card]) -> (f64, f64) {
    over_hook_sets(b, held, |h| (won_money(b, h), seal_planets(b, h)))
}

/// Drops the `seen` credit of consumables already used (theirs went with them)
fn drop_used_seen(b: &Board, seen_by: &mut Vec<(String, f64)>) {
    if let Some(g) = &b.goals {
        seen_by.retain(|(k, _)| g.seen.iter().any(|(k2, _, _)| k2 == k));
    }
}

/// Before a winning play: the held consumables whose use makes the win worth more
/// (`finish_value`: a Blue Seal or a Gold card more in hand at the end, a slot freed for a
/// planet), each with the effect it carries, the best first, as long as one adds something.
/// The board, hand and winning play after them, the consumables used, and the finish's value;
/// `None` when none adds anything.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn finish_with_uses(b: &Board, g: &RoundGoals, hand: &[Card], win: &[usize], uses: &[Use], used: &[bool], need: f64, hands: i64, seen_by: &[(String, f64)]) -> Option<(Board, Vec<Card>, Vec<usize>, Vec<usize>, f64)> {
    // the best card drawn for a consumable still held, after these are used (theirs is gone)
    let seen = |b: &Board| {
        let mut s = seen_by.to_vec();
        drop_used_seen(b, &mut s);
        s.iter().map(|e| e.1).fold(0.0, f64::max)
    };
    let mut cur = (b.clone(), hand.to_vec(), win.to_vec(), vec![], finish_value(b, &Scorer::of(b), g, hand, win, hands, seen(b)));
    let mut improved = false;
    loop {
        let mut best: Option<(Board, Vec<Card>, Vec<usize>, usize, f64)> = None;
        for (k, u) in uses.iter().enumerate() {
            if used[k] || cur.3.contains(&k) {
                continue;
            }
            let Some((b2, h2)) = u.apply(&cur.0, &cur.1) else { continue };
            let Some(w2) = finish_play(&b2, g, &h2, need, hands) else { continue };
            let v = finish_value(&b2, &Scorer::of(&b2), g, &h2, &w2, hands, seen(&b2));
            // the biggest gain first; equal gains by key (not slot order)
            let better = match &best {
                None => v > cur.4 + 1e-9,
                Some(x) => v > x.4 + 1e-9 || ((v - x.4).abs() <= 1e-9 && u.key < uses[x.3].key),
            };
            if better {
                best = Some((b2, h2, w2, k, v));
            }
        }
        match best {
            Some((b2, h2, w2, k, v)) => {
                cur.3.push(k);
                cur = (b2, h2, w2, cur.3, v);
                improved = true;
            }
            None => break,
        }
    }
    improved.then_some(cur)
}

/// Notes, per consumable, the best `RoundGoals::seen` gain among the cards in `hand`; a face-down
/// card none, as `RoundGoals::seen_gain` (you can't tell it's the one to use it on), so the
/// decisions that read the credit don't read the card (gap 25 (a))
fn note_seen(b: &Board, hand: &[Card], acc: &mut Vec<(String, f64)>) {
    let Some(g) = &b.goals else { return };
    for (k, card, gain) in &g.seen {
        if hand.iter().any(|c| !c.face_down && c.same_kind(card)) {
            match acc.iter_mut().find(|e| &e.0 == k) {
                Some(e) => e.1 = e.1.max(*gain),
                None => acc.push((k.clone(), *gain)),
            }
        }
    }
}

/// Uses held consumables for score: each that lifts the best play in hand by more than 1%,
/// the biggest lift first (ties by key, not slot order). One that would put a card that pays
/// at round end into your hand (`pays_at_end`: a Blue Seal, a Gold card) is held while the
/// best hand keeps you on pace for the `need` left in `hands`: used at the finish
/// (`finish_with_uses`) it's worth more; so is one worth more to the run kept for a later hand
/// than on its targets here (`Use::long` below nothing). Others gain nothing by waiting. The ones used, in order.
fn use_if_better(b: &mut Board, hand: &mut Vec<Card>, uses: &[Use], used: &mut [bool], need: f64, hands: i64) -> Vec<usize> {
    let mut order = vec![];
    while used.iter().any(|u| !u) {
        // the ones whose cards are in hand; with none, nothing to weigh
        let left: Vec<(usize, Board, Vec<Card>)> = (0..uses.len()).filter(|&k| !used[k]).filter_map(|k| uses[k].apply(b, hand).map(|(b2, h2)| (k, b2, h2))).collect();
        if left.is_empty() {
            return order;
        }
        let now = best_play(b, hand).map_or(0.0, |p| p.mean);
        let on_pace = keeps_pace(b, hand, hands.max(1), need);
        let pays = |b: &Board, h: &[Card]| pays_at_end(b, h).len();
        let mut best: Option<(f64, usize, Board, Vec<Card>)> = None;
        for (k, b2, h2) in left {
            let u = &uses[k];
            // on the same board (the slot it frees is freed whenever it's used)
            if on_pace && (u.long < 0.0 || pays(&b2, &h2) > pays(&b2, hand)) {
                continue;
            }
            let lift = best_play(&b2, &h2).map_or(0.0, |p| p.mean);
            if lift <= now * 1.01 {
                continue;
            }
            let better = best.as_ref().is_none_or(|(l, kb, _, _)| lift > *l || (lift == *l && u.key < uses[*kb].key));
            if better {
                best = Some((lift, k, b2, h2));
            }
        }
        let Some((_, k, b2, h2)) = best else { return order };
        *b = b2;
        *hand = h2;
        used[k] = true;
        order.push(k);
    }
    order
}

/// Deals of the round's cards a Verdant Leaf sale is weighed on besides the hand held
/// (`leaf_sale`): a budget
const LEAF_DEALS: usize = 8;

/// Verdant Leaf (blind.lua `Blind:debuff_card`: every card debuffed until a joker is sold, card.lua
/// `Card:sell_card`): the joker the player sells (`leaf_choice`), sold, and the blind's debuffs set
/// again on every card (`Board::debuff_cards`). The sale is worth only what it does to the round:
/// the Leaf comes only at the win ante's showdown or past it, where winning the round wins the
/// run, so its money and what the joker would leave the run after the round lie past the run's
/// end (gap 15, gap 13), and Best play's sales are valued alike (`advise/play.rs` `leaf_sales`).
fn leaf_sale(b: &mut Board, hand: &mut [Card], deck: &mut [Card], size: usize, hands: i64) {
    if let Some(j) = leaf_choice(b, hand, deck, size, hands) {
        b.sell_joker(j, None);
        b.debuff_cards(hand, deck);
    }
}

/// The policy's own pace on `hand` with its debuffs as `b` sets them (`leaf_choice`)
fn leaf_pace(b: &Board, hand: &[Card], hands: i64) -> f64 {
    let mut d = hand.to_vec();
    b.debuff_cards(&mut d, &mut []);
    best_play(b, &d).map_or(0.0, |p| playing_on(b, &d, &p, hands))
}

/// `leaf_choice`'s pace on each of its `LEAF_DEALS` deals from `all` (every card the round still
/// has, sorted by `Card::order_cmp`): with every joker kept, then with each that can be sold gone,
/// left to right. The deals don't read the hand held, so the rounds of a start share them:
/// remembered by all that goes in, the board whole (its `Debug`, which tells the goals and joker
/// ids its JSON leaves out too)
fn leaf_deals(b: &Board, all: &[Card], size: usize, hands: i64) -> std::rc::Rc<Vec<[f64; LEAF_DEALS]>> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    thread_local! {
        static CACHE: RefCell<HashMap<u64, std::rc::Rc<Vec<[f64; LEAF_DEALS]>>>> = RefCell::new(HashMap::new());
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (format!("{b:?}"), size, hands).hash(&mut h);
    for c in all {
        c.order_key().hash(&mut h);
    }
    let key = h.finish();
    if let Some(w) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return w;
    }
    let mut rng = Rng::new(0x1eaf);
    let mut pile = all.to_vec();
    let deals: [Vec<Card>; LEAF_DEALS] = std::array::from_fn(|_| {
        shuffle(&mut pile, &mut rng);
        pile[..size.min(pile.len())].to_vec()
    });
    let on = |b: &Board| std::array::from_fn(|i| leaf_pace(b, &deals[i], hands));
    let sold = (0..b.jokers.len()).filter(|&j| !b.jokers[j].eternal).map(|j| {
        let mut b2 = b.clone();
        b2.sell_joker(j, None);
        on(&b2)
    });
    let worth = std::rc::Rc::new(std::iter::once(on(b)).chain(sold).collect::<Vec<_>>());
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert(key, worth.clone());
    });
    worth
}

/// The joker the player sells to lift Verdant Leaf (by its place on `b`), or none: the one whose
/// sale leaves the round scoring most, when that beats keeping them all; equal ones by the most
/// money, then by key, then by place. What the round scores: the policy's own pace (`playing_on`
/// over the `hands` left: the jokers a round's later hands grow or pay, Card Sharp's repeated hand)
/// from the hand held and from `LEAF_DEALS` deals of `size` from every card the round still has
/// (hand and pile, in a fixed order, on a seed of their own): the hand held alone missed the joker
/// the round needs (Shoot the Moon with the Queens in the pile, Card Sharp). An eternal joker
/// can't be sold. Remembered per board, hand and cards left (the same in every round of a
/// start whose hand is dealt: Best play's moves, a round in progress's runs).
pub fn leaf_choice(b: &Board, hand: &[Card], deck: &[Card], size: usize, hands: i64) -> Option<usize> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};
    thread_local! {
        static CACHE: RefCell<HashMap<u64, Option<usize>>> = RefCell::new(HashMap::new());
    }
    if b.jokers.iter().all(|j| j.eternal) {
        return None;
    }
    let mut all: Vec<Card> = hand.iter().chain(deck.iter()).copied().collect();
    all.sort_by(Card::order_cmp);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_string(b).unwrap_or_default().hash(&mut h);
    for c in hand {
        c.order_key().hash(&mut h);
    }
    (hand.len(), size, hands).hash(&mut h);
    for c in &all {
        c.order_key().hash(&mut h);
    }
    let key = h.finish();
    if let Some(c) = CACHE.with(|c| c.borrow().get(&key).copied()) {
        return c;
    }
    // (a fill of a cache kept per thread: uncounted, `progress::uncounted`)
    let _u = crate::progress::uncounted();
    // the hand held, then the deals: the same in every round of a start, whatever hand it deals
    let on_deals = leaf_deals(b, &all, size, hands);
    let worth = |b: &Board, on_deals: &[f64]| std::iter::once(leaf_pace(b, hand, hands)).chain(on_deals.iter().copied()).sum::<f64>();
    let now = worth(b, &on_deals[0]);
    let mut best: Option<(f64, f64, usize)> = None;
    for (j, on_deals) in (0..b.jokers.len()).filter(|&j| !b.jokers[j].eternal).zip(&on_deals[1..]) {
        let mut b2 = b.clone();
        let money = b2.sell_joker(j, None);
        let w = worth(&b2, on_deals);
        let better = best.is_none_or(|(m, d, k)| w > m + 1e-9 || ((w - m).abs() <= 1e-9 && (money > d || (money == d && b.jokers[j].key < b.jokers[k].key))));
        if better {
            best = Some((w, money, j));
        }
    }
    let choice = best.filter(|&(w, _, _)| w > now + 1e-9).map(|(_, _, j)| j);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert(key, choice);
    });
    choice
}

/// `sim_round` with consumables held (see `Use`).
pub fn sim_round_uses(board: &Board, start: &RoundStart, rng: &mut Rng, uses: &[Use]) -> RoundResult {
    play_round(board, start, rng, uses).0
}

/// `decide_step` (`decide_unseen` with a face-down card in hand), or what it came to when this
/// analysis met the same before (`known::Decisions`): the same board, hand, pile and round, and the
/// same stream, which its look-ahead's deals come from. One that used a consumable isn't kept (it
/// changes the board and hand too), nor one under The Mouth's deals (`Board::lock_deals`, not told
/// apart by the key) or the oracle's.
#[allow(clippy::too_many_arguments)]
fn decide_known(b: &mut Board, hand: &mut Vec<Card>, deck: &[Card], used: &mut [bool], seen_by: &mut Vec<(String, f64)>, uses: &[Use], hands: i64, discards: i64, total: f64, target: f64, size: usize, rng: &mut Rng) -> Action {
    let key = (b.lock_deals.is_none() && !oracle_on()).then(|| {
        crate::known::key(|k| {
            k.board(b);
            k.cards(hand);
            k.cards(deck);
            [hands as u64, discards as u64, size as u64].into_iter().chain(rng.state()).for_each(|w| k.word(w));
            k.num(total);
            k.num(target);
            k.credit(seen_by);
            k.uses(uses, used);
        })
    });
    if let Some(known) = key.and_then(|k| crate::progress::decisions(|d| d.get(k)).flatten())
        && crate::progress::again(known.work as u64)
    {
        let (kind, idx) = known.of();
        return if kind == 2 { Action::Discard(idx) } else { Action::Play(idx, kind == 1) };
    }
    let (work, credit, unused) = (crate::progress::own_work(), seen_by.clone(), used.iter().filter(|u| !**u).count());
    let act = if hand.iter().any(|c| c.face_down) {
        decide_unseen(b, hand, deck, used, seen_by, uses, hands, discards, total, target, size, rng)
    } else {
        decide_step(b, hand, deck, used, seen_by, uses, hands, discards, total, target, size, rng).1
    };
    if let Some(k) = key.filter(|_| unused == used.iter().filter(|u| !**u).count() && credit == *seen_by) {
        let (kind, idx) = match &act {
            Action::Play(v, dig) => (*dig as u8, v),
            Action::Discard(v) => (2, v),
        };
        if let Some(v) = crate::known::Known::new(kind, idx, crate::progress::own_work() - work) {
            crate::progress::decisions(|d| d.keep(k, v));
        }
    }
    act
}

/// One decision of the round's player on the hand it holds (`play_round`): the held consumables
/// it uses first (their places in `uses`, in the order used; done on `b` and `hand`, `used` and
/// `seen_by` kept up), then what it plays or throws, by its places in the hand they leave.
#[allow(clippy::too_many_arguments)]
fn decide_step(b: &mut Board, hand: &mut Vec<Card>, deck: &[Card], used: &mut [bool], seen_by: &mut Vec<(String, f64)>, uses: &[Use], hands: i64, discards: i64, total: f64, target: f64, size: usize, rng: &mut Rng) -> (Vec<usize>, Action) {
    let (order, act, ..) = decide_step_open(b, hand, deck, used, seen_by, uses, hands, discards, total, target, size, rng);
    (order, act)
}

/// `decide_step`, whether it decided with no finish on the table (where the oracle,
/// `set_oracle`, weighs the decision: `decide_unseen` asks it there only), whether its best
/// play surely reaches the score (a win on the table by the policy's own test, `decide_cards`,
/// with goals or without: where `decide_unseen` values its choice), and, where it used no
/// consumable, what its search of the hand found (`HandParts::searched`: of the board and hand
/// it was given, as nothing changed them; none where one changed them)
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn decide_step_open(b: &mut Board, hand: &mut Vec<Card>, deck: &[Card], used: &mut [bool], seen_by: &mut Vec<(String, f64)>, uses: &[Use], hands: i64, discards: i64, total: f64, target: f64, size: usize, rng: &mut Rng) -> (Vec<usize>, Action, bool, bool, Option<Searched>) {
    let mut order = use_if_better(b, hand, uses, used, target - total, hands);
    drop_used_seen(b, seen_by);
    // a win on the table: the finish (`finish_play` by the round's goals; without them, while
    // a card that pays at round end can stay in hand) and whether to play on instead
    // the whole hand's search, shared with the decision when nothing wins (`decide_with`)
    let parts = HandParts::new(b, hand);
    let all: Vec<usize> = (0..hand.len()).collect();
    let win = match &b.goals {
        Some(g) => parts.best(&all).filter(|p| p.surest >= target - total).and_then(|_| finish_among(b, parts.scorer(), g, hand, target - total, hands, &parts.plays())),
        None => win_keeping_seals(&parts, target - total),
    };
    let open = win.is_none();
    // a best play that surely reaches the score (without goals or a card that pays at round end
    // held, `win_keeping_seals` finds no finish, though the policy then plays the win)
    let sure = win.is_some() || parts.best(&all).is_some_and(|p| p.surest >= target - total);
    // the board and hand a finish using consumables leaves, taken on once the search's finds of
    // this hand are handed on
    let mut finished: Option<(Board, Vec<Card>)> = None;
    let act = match win {
        Some(v) => {
            // the finish, with any held consumable that makes it worth more used first
            let fin = b.goals.as_ref().filter(|_| used.iter().any(|u| !u)).and_then(|g| finish_with_uses(b, g, hand, &v, uses, used, target - total, hands, seen_by));
            let unused: Vec<Use> = uses.iter().zip(used.iter()).filter(|(_, u)| !**u).map(|(x, _)| x.clone()).collect();
            // the finish's own: without the ones it uses
            let fin_unused: Vec<Use> = fin.as_ref().map_or(vec![], |f| uses.iter().enumerate().filter(|(k, _)| !used[*k] && !f.3.contains(k)).map(|(_, x)| x.clone()).collect());
            // and the ones it uses, in the order it uses them
            let fin_used: Vec<Use> = fin.as_ref().map_or(vec![], |f| f.3.iter().map(|&k| uses[k].clone()).collect());
            let finish = fin.as_ref().map(|f| (&f.0, f.1.as_slice(), f.2.as_slice(), fin_unused.as_slice(), fin_used.as_slice()));
            match play_on_instead(&parts, deck, hands, discards, total, target, size, &v, finish, seen_by, &unused, rng) {
                Some(a) => a,
                None => match fin {
                    Some((b2, h2, v2, ks, _)) => {
                        finished = Some((b2, h2));
                        ks.iter().for_each(|&k| used[k] = true);
                        order.extend(ks);
                        Action::Play(v2, false)
                    }
                    // a discard would pay: the policy may cash it first, while the round
                    // stays safe (`decide_cards`, a threshold in the register), never with a
                    // card that pays at round end; else the finish
                    None if b.goals.is_some() && discards > 0 && discard_money(b, hand, &(0..hand.len()).collect::<Vec<_>>()) > 0.0 => match decide_with(b, hand, deck, hands, discards, target - total, size, Some(&parts)) {
                        Action::Discard(d) if discard_money(b, hand, &d) > 0.0 && !pays_at_end(b, hand).iter().any(|i| d.contains(i)) => Action::Discard(d),
                        _ => Action::Play(v, false),
                    },
                    None => Action::Play(v, false),
                },
            }
        }
        None => {
            // the yardstick (`set_oracle`), when it's on
            let oracle = (ORACLE.with(|o| o.get()) > 0)
                .then(|| {
                    let unused: Vec<Use> = uses.iter().zip(used.iter()).filter(|(_, u)| !**u).map(|(x, _)| x.clone()).collect();
                    oracle_decide(b, hand, deck, hands, discards, total, target, size, &unused, rng)
                })
                .flatten();
            // the whole hand's search shared with the decision (made above for the win test);
            // with goals, a play that grows the jokers less than another that scores as much
            // over the hands left may give way to it (`spare_instead`)
            oracle.unwrap_or_else(|| {
                let need = target - total;
                match decide_with(b, hand, deck, hands, discards, need, size, Some(&parts)) {
                    Action::Play(v, dig) if b.goals.as_ref().is_some_and(|g| !g.no_lookahead && !g.jokers.is_empty()) => {
                        let unused: Vec<Use> = uses.iter().zip(used.iter()).filter(|(_, u)| !**u).map(|(x, _)| x.clone()).collect();
                        spare_instead(b, &parts, deck, hands, discards, total, target, size, &v, seen_by, &unused, rng).map_or(Action::Play(v, dig), |s| Action::Play(s, false))
                    }
                    a => a,
                }
            })
        }
    };
    let found = order.is_empty().then(|| parts.searched());
    if let Some((b2, h2)) = finished {
        *b = b2;
        *hand = h2;
        drop_used_seen(b, seen_by);
    }
    (order, act, open, sure, found)
}

/// How many draws of the face-down cards in hand the simulated player decides on and values its
/// choice over (`decide_unseen`): a budget, not a finding (8 measured 2026-11-07: within noise of
/// 4, at 1.5 times the player's cost)
const UNSEEN_DRAWS: usize = 4;

/// `decide_step` with a face-down card in `hand` (gap 25 (a)): the player can't see it, so it
/// decides on `UNSEEN_DRAWS` draws of what the face-down cards could be, each played as if seen
/// (a consumable held for a face-down card's place on what that draw put there: `Use::unplaced`),
/// and uses the consumable most draws use first (the earliest draw's on a tie: they're drawn at
/// random, not ordered by the cards), on the cards as they are, then decides again on the hand
/// it leaves (the cards it changed seen, as the game shows them); with none used first, of the
/// actions those draws make, where not every draw has a win on the table, the one the policy's own
/// estimates value most summed over every draw (`policy_estimates`, a heuristic: no futures, and
/// on what each draw's decision already searched of its hand, `HandParts::with`; on the round's
/// last hand, where none reaches the score needed, in points), else the one most of them make. It stops drawing once the draws so far
/// all decided the same and the rest can't outvote them (`unseen_done`: two alike of four; a
/// budget, as the later draws' dissent isn't valued). A draw keeps what you
/// can tell of them now (`Hidden`): their bounds among the cards you see in the game's two sorts,
/// their order among themselves, the boss's rule (`Board::turns_down_only_faces`), from the
/// unseen cards (the pile and themselves, as the game's deck view counts them); the pile it
/// decides with is the one that draw leaves, so it can't tell them by what's missing from it.
/// What a card seen before showed of them (one played since) isn't kept: you could remember it.
/// Where the consumable can't be used on the cards as they are (a card it goes on isn't
/// there), the next most used; none: the first draw's decision without the consumables.
#[allow(clippy::too_many_arguments)]
fn decide_unseen(b: &mut Board, hand: &mut Vec<Card>, deck: &[Card], used: &mut [bool], seen_by: &mut Vec<(String, f64)>, uses: &[Use], hands: i64, discards: i64, total: f64, target: f64, size: usize, rng: &Rng) -> Action {
    #[cfg(test)]
    UNSEEN_DECISIONS.with(|x| x.set(x.get() + 1));
    let slots: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].face_down).collect();
    let known = Hidden::new(hand, &slots, slots.clone(), b.turns_down_only_faces(&b.blind.key));
    let live = vec![true; slots.len()];
    // from the round's stream without drawing from it (as `lookahead_seed`), so a move that
    // keeps a face-down card meets the same deals and rolls after it as one that doesn't
    let mut draws = Rng::new(lookahead_seed(rng, hands, discards) ^ 0x756e_7365_656e);
    // one draw: the hand as the player imagines it, the pile it leaves, and a seed for the decision
    let mut imagine = || {
        let (mut h, mut d) = known.deal(hand, deck, &live, &mut draws);
        for &s in &slots {
            h[s].face_down = false;
        }
        shuffle(&mut d, &mut draws);
        (h, d, draws.next_u64())
    };
    let first = imagine();
    let unplaced: Vec<Use> = uses.iter().map(|u| u.unplaced(hand)).collect();
    // the yardstick (`set_oracle`) weighs the decision made below on futures that draw the
    // face-down cards anew (`oracle_unseen`), never inside a draw, where it would see them
    let oracle = oracle_on();
    // each draw's decision: the consumables used, in order, and the action
    let mut steps: Vec<(Vec<usize>, Action)> = vec![];
    // whether some draw has no finish on the table (`decide_step_open`): one is on the table for
    // a player who can't see the face-down cards only when it is in every draw, and the oracle
    // stays out then, as it does on a hand you see with a finish on it
    let mut open = false;
    // whether some draw has no sure win (its best play surely reaching the score): the decisions
    // are valued over the draws only then
    let mut unsure = false;
    // each draw's hand and pile, for the valuation, and what its decision's search of that hand
    // found (`decide_step_open`)
    let mut seen_draws: Vec<(Vec<Card>, Vec<Card>)> = vec![];
    let mut found: Vec<Option<Searched>> = vec![];
    for k in 0..UNSEEN_DRAWS {
        let (mut h, d, seed) = if k == 0 { first.clone() } else { imagine() };
        seen_draws.push((h.clone(), d.clone()));
        let (mut b2, mut u2, mut s2) = (b.clone(), used.to_vec(), seen_by.clone());
        // the consumables held for a face-down card's place, on what this draw put there
        let imagined = uses_on(b, &unplaced, &h);
        let (order, act, o, sure, f) = without_oracle(|| decide_step_open(&mut b2, &mut h, &d, &mut u2, &mut s2, &imagined, hands, discards, total, target, size, &mut Rng::new(seed)));
        open |= o;
        unsure |= !sure;
        found.push(f);
        steps.push((order, act));
        // once the draws so far all agree and the draws left can't outvote them, the rest are
        // skipped: a budget, as a later draw that dissents could have been valued over them
        // (below), not a finding. Only on no consumable and an action:
        // where a consumable leads, whether it can be used decides between it and the next, and
        // where it shows every face-down card the decision after it is seeded from the draws'
        // stream past the last draw (`draws`), which stopping early would move.
        // Not for the yardstick, which weighs every draw's decision.
        if !oracle && unseen_done(&steps, UNSEEN_DRAWS - k - 1) {
            break;
        }
    }
    // the consumable most draws use first, or none (the earliest on a tie: a stable sort); the
    // next one is decided on the hand it leaves
    let (orders, made) = vote_tallies(&steps);
    // where not every draw has a win on the table (so none is on it for the player), none used
    // a consumable first, and they disagree: the action the policy's own estimates value most
    // over the draws (`policy_estimates`), the vote's order on a tie. Valuing only where no draw
    // had a win lost up to 2.9 points of round wins on the bench's boss boards (2026-11-07)
    let valued = (unsure && made.len() >= 2 && steps.iter().all(|x| x.0.is_empty())).then(|| {
        let acts: Vec<Action> = made.iter().map(|m| m.0.clone()).collect();
        // each draw on the board and hand its decision was made on (no consumable used), with
        // what that decision's search found: the same estimates, without searching the hand again
        let parts: Vec<HandParts> = seen_draws.iter().zip(found.drain(..)).map(|((h, _), f)| HandParts::with(b, h, f.unwrap_or_default())).collect();
        let sum_by = |reach: bool| {
            let mut sum = vec![0.0; acts.len()];
            for ((h, d), p) in seen_draws.iter().zip(&parts) {
                for (s, v) in sum.iter_mut().zip(policy_estimates(b, h, d, hands, discards, target - total, size, Some(p), reach, &acts)) {
                    *s += v;
                }
            }
            sum
        };
        // on the round's last hand, where none reaches the score needed on any draw, in points,
        // which say which comes nearest (as the policy weighs it there)
        let mut sum = sum_by(true);
        if hands <= 1 && sum.iter().all(|&v| v <= 0.0) {
            sum = sum_by(false);
        }
        let mut rank = vote_ranking(&tally_counts(&made));
        #[cfg(test)]
        let vote = rank.clone();
        rank.sort_by(|&x, &y| sum[y].total_cmp(&sum[x]));
        #[cfg(test)]
        UNSEEN_VALUED.with(|x| *x.borrow_mut() = Some(UnseenValued { acts: acts.clone(), draws: seen_draws.clone(), sum: sum.clone(), vote, pick: rank[0] }));
        rank
    });
    for order in vote_ranking(&tally_counts(&orders)).into_iter().map(|i| &orders[i].0) {
        if order.is_empty() {
            // none: the action most of those draws make, the earliest on a tie
            let rank = valued.clone().unwrap_or_else(|| vote_ranking(&tally_counts(&made)));
            let act = made[rank[0]].0.clone();
            if oracle && open {
                // the other draws' actions, as the yardstick's alternatives, and the consumables
                // still held on the futures' own deals of the face-down cards
                let others: Vec<Action> = rank[1..].iter().map(|&i| made[i].0.clone()).collect();
                let unused: Vec<Use> = unplaced.iter().zip(used.iter()).filter(|(_, u)| !**u).map(|(x, _)| x.clone()).collect();
                let mut orng = Rng::new(draws.next_u64());
                return oracle_unseen(b, hand, deck, hands, discards, total, target, size, act.clone(), &others, &unused, &mut orng).unwrap_or(act);
            }
            return act;
        }
        let mut now = (b.clone(), hand.clone());
        if order.iter().all(|&k| uses[k].apply(&now.0, &now.1).map(|x| now = x).is_some()) {
            // using one is a move of its own, after which the cards it changed are seen (card.lua
            // `Card:use_consumeable` flips them face up): what's next (another consumable, the
            // play) is decided again on the hand it leaves, not what a draw chose for what it
            // imagined there
            (*b, *hand) = now;
            order.iter().for_each(|&k| used[k] = true);
            drop_used_seen(b, seen_by);
            return if hand.iter().any(|c| c.face_down) {
                decide_unseen(b, hand, deck, used, seen_by, uses, hands, discards, total, target, size, rng)
            } else {
                decide_step(b, hand, deck, used, seen_by, uses, hands, discards, total, target, size, &mut Rng::new(draws.next_u64())).1
            };
        }
    }
    let (mut h, d, seed) = first;
    let act = without_oracle(|| decide_step(&mut b.clone(), &mut h, &d, &mut used.to_vec(), &mut seen_by.clone(), &[], hands, discards, total, target, size, &mut Rng::new(seed)).1);
    if oracle && open {
        let unused: Vec<Use> = unplaced.iter().zip(used.iter()).filter(|(_, u)| !**u).map(|(x, _)| x.clone()).collect();
        let mut orng = Rng::new(draws.next_u64());
        return oracle_unseen(b, hand, deck, hands, discards, total, target, size, act.clone(), &[], &unused, &mut orng).unwrap_or(act);
    }
    act
}

/// How many fresh draws of the face-down cards the oracle takes its own alternatives from
/// (`oracle_unseen`): a budget of the yardstick's, apart from the player's (`UNSEEN_DRAWS`), so
/// a change to the player's doesn't move the oracle that judges it
const ORACLE_DRAWS: usize = 4;

/// The oracle (`set_oracle`) on a hand holding face-down cards: it can't see them either. It
/// weighs `base` (the player's decision on the draws) against the other draws' decisions
/// (`others`) and its own alternatives on fresh draws of the hand (`oracle_alts`, `ORACLE_DRAWS`
/// of them), each played first on futures that draw the face-down cards anew
/// (`RoundStart::hidden`, as Best play's first move does), the player playing on. With no card
/// in `hand` face down any more (a consumable used first showed them), the same on the hand as
/// it is. None: nothing else to weigh.
#[allow(clippy::too_many_arguments)]
fn oracle_unseen(b: &Board, hand: &[Card], deck: &[Card], hands: i64, discards: i64, scored: f64, target: f64, size: usize, base: Action, others: &[Action], uses: &[Use], rng: &mut Rng) -> Option<Action> {
    let slots: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].face_down).collect();
    let mut alts: Vec<Move> = others
        .iter()
        .map(|a| match a {
            Action::Play(v, _) => Move::Play(v.clone()),
            Action::Discard(v) => Move::Discard(v.clone()),
        })
        .collect();
    if slots.is_empty() {
        alts.extend(oracle_alts(b, hand, deck, hands, discards, &base));
        let start = RoundStart::at_decision(hand, deck, size, hands, discards, scored, target);
        return oracle_pick(b, &start, base, alts, uses, rng);
    }
    let mut known = Hidden::new(hand, &slots, slots.clone(), b.turns_down_only_faces(&b.blind.key));
    known.stand = slots.iter().map(|&s| hand[s]).collect();
    let live = vec![true; slots.len()];
    for _ in 0..ORACLE_DRAWS {
        let (mut h, d) = known.deal(hand, deck, &live, rng);
        for &s in &slots {
            h[s].face_down = false;
        }
        alts.extend(oracle_alts(b, &h, &d, hands, discards, &base));
    }
    let start = RoundStart { hidden: Some(std::sync::Arc::new(known)), ..RoundStart::at_decision(hand, deck, size, hands, discards, scored, target) };
    oracle_pick(b, &start, base, alts, uses, rng)
}

/// The vote's tallies (`decide_unseen`) over each draw's decision (`steps`): each consumable a
/// draw uses first (none: empty) and how many draws use it, then the action of each draw using
/// none and how many make it (`same_step`), each in the order first made
#[allow(clippy::type_complexity)]
fn vote_tallies(steps: &[(Vec<usize>, Action)]) -> (Vec<(Vec<usize>, usize)>, Vec<(Action, usize)>) {
    let (mut orders, mut made): (Vec<(Vec<usize>, usize)>, Vec<(Action, usize)>) = (vec![], vec![]);
    for (order, act) in steps {
        let first: Vec<usize> = order.iter().take(1).copied().collect();
        match orders.iter_mut().find(|x| x.0 == first) {
            Some(x) => x.1 += 1,
            None => orders.push((first, 1)),
        }
        if order.is_empty() {
            match made.iter_mut().find(|m| same_step(&(vec![], m.0.clone()), &(vec![], act.clone()))) {
                Some(m) => m.1 += 1,
                None => made.push((act.clone(), 1)),
            }
        }
    }
    (orders, made)
}

/// Whether the vote (`decide_unseen`) over `steps` is settled on using no consumable and on
/// one action, with `left` draws still to go: no draw left could make a consumable win
/// (`vote_settled` on the orders) or another action (on the actions of those using none)
fn unseen_settled(steps: &[(Vec<usize>, Action)], left: usize) -> bool {
    let (orders, made) = vote_tallies(steps);
    vote_settled(&tally_counts(&orders), left).is_some_and(|l| orders[l].0.is_empty()) && vote_settled(&tally_counts(&made), left).is_some()
}

/// Whether `decide_unseen` stops drawing, with `left` draws still to go: the draws so far all
/// made the same decision, using no consumable, and the rest can't outvote it
/// (`unseen_settled`). A budget: a later draw that dissents would have been valued over them.
fn unseen_done(steps: &[(Vec<usize>, Action)], left: usize) -> bool {
    unseen_settled(steps, left) && steps.iter().all(|x| same_step(x, &steps[0]))
}

/// How many draws made each decision of a tally (`vote_tallies`)
fn tally_counts<T>(tally: &[(T, usize)]) -> Vec<usize> {
    tally.iter().map(|x| x.1).collect()
}

/// The vote's ranking (`decide_unseen`), its one tie rule: of `counts` (how many draws made each
/// decision, in the order first made), the decisions most made first, the earliest first on a
/// tie (they're drawn at random, not ordered by the cards)
fn vote_ranking(counts: &[usize]) -> Vec<usize> {
    let mut rank: Vec<usize> = (0..counts.len()).collect();
    rank.sort_by_key(|&i| std::cmp::Reverse(counts[i]));
    rank
}

/// The decision a vote has settled on (`decide_unseen`): of `counts` (how many draws made each
/// decision, in the order first made), the first by `vote_ranking`, once no decision (one made,
/// or a new one, which would come later) could pass it with `left` draws still to go
fn vote_settled(counts: &[usize], left: usize) -> Option<usize> {
    let lead = *vote_ranking(counts).first()?;
    let c = counts[lead];
    let safe = |i: usize| i == lead || if i < lead { counts[i] + left < c } else { counts[i] + left <= c };
    (left <= c && (0..counts.len()).all(safe)).then_some(lead)
}

/// Whether two decisions (`decide_step`) are the same: the same consumables used in the same
/// order, and the same cards played or thrown (in any order: the order played is the first
/// draw's)
fn same_step(x: &(Vec<usize>, Action), y: &(Vec<usize>, Action)) -> bool {
    let cards = |a: &Action| match a {
        Action::Play(v, _) => (0, { let mut v = v.clone(); v.sort_unstable(); v }),
        Action::Discard(v) => (1, { let mut v = v.clone(); v.sort_unstable(); v }),
    };
    x.0 == y.0 && cards(&x.1) == cards(&y.1)
}

/// `sim_round_uses`, with the board the round ends on (its jokers as its hands and discards
/// left them: `grown_over`; the cards played this ante, `Board::played_ante`, with the ones its
/// hands played, none after a boss beaten: `Board::won_round`). While a sale would lift the
/// blind (Verdant Leaf) the player weighs one before each hand (`leaf_sale`).
pub(crate) fn play_round(board: &Board, start: &RoundStart, rng: &mut Rng, uses: &[Use]) -> (RoundResult, Board) {
    let mut used = vec![false; uses.len()];
    let dealt = start.deck.len();
    let given = (board, start);
    let (mut b, mut start) = board.at_blind_set_drawn(start, set_seed(rng));
    // The Mouth's deals, on the blind's set without its random part (else each round has its own)
    if b.next_hand_locks() && b.lock_deals.is_none() {
        b.lock_deals = Some(LockDeals::of(given.0, given.1));
    }
    // the face-down cards drawn anew for this round
    if let Some(s) = deal_hidden(&b, &start, rng) {
        start = s;
    }
    // the consumables held, on the cards this round dealt
    let uses = &uses_on(&b, uses, &start.hand);
    // the cards played this ante, set on the board as the round ends: not cloned with every board
    // its choices try
    let mut played_ante = std::mem::take(&mut b.played_ante);
    let mut deck = std::mem::take(&mut start.deck);
    if start.ordered {
        // dealt as given; the cards the blind's set added (Marble Joker's Stone, `added_cards`,
        // pushed on the end, `Board::at_blind_set_drawn`) go at drawn places, as
        // `value::dealt_order` puts a card added, not on top
        for c in deck.split_off(dealt.min(deck.len())) {
            let at = rng.below(deck.len() + 1);
            deck.insert(at, c);
        }
    } else {
        shuffle(&mut deck, rng);
    }
    let size = start.hand_size.max(1) as usize;
    let mut hand = std::mem::take(&mut start.hand);
    // the cards the boss turns down dealt face down (`Board::stays_flipped`); a hand short
    // since its last draw plays as it is, the draw after its next play or discard fills it
    // (`RoundStart::first_fill`)
    let mut flips = flip_stream(rng);
    let fill = start.first_fill(&hand, size);
    draw(&mut b, &mut hand, &mut deck, fill, &mut flips);
    let (mut hands, mut discards) = (start.hands, start.discards);
    let mut total = start.scored;
    let mut best_hand: f64 = 0.0;
    let mut plays = Vec::new();
    let mut money = 0.0;
    let mut grown = Grown::default();
    // (the consumables used before it are in what it starts from: `RoundGoals::at`)
    let used_before = used_long(&b);
    // Cards worth drawing (`RoundGoals::seen`), per consumable: the best gain drawn so far. A
    // consumable used during the round (on its own fixed targets) takes its gain with it.
    let mut seen_by: Vec<(String, f64)> = b.goals.as_ref().map_or(vec![], |g| g.carried.clone());
    note_seen(&b, &hand, &mut seen_by);
    // (the first hand with every joker kept, when the start says so: `RoundStart::keep_jokers`)
    let mut keep_jokers = start.keep_jokers;
    // (and with no consumable used before it: `RoundStart::keep_uses`)
    let mut keep_uses = start.keep_uses;
    while hands > 0 && !hand.is_empty() {
        b.hands_left = hands;
        b.discards_left = discards;
        b.deck_remaining = deck.len() as i64;
        if b.sale_lifts_blind() && !std::mem::take(&mut keep_jokers) {
            let was = jokers_now(&b);
            leaf_sale(&mut b, &mut hand, &mut deck, size, hands);
            grown += grown_since(&b, &was);
        }
        // the player's decision, on the cards it sees (`decide_unseen` while one in hand is face down)
        let (uses, used) = if std::mem::take(&mut keep_uses) { (&[][..], &mut [][..]) } else { (&uses[..], &mut used[..]) };
        let act = decide_known(&mut b, &mut hand, &deck, used, &mut seen_by, uses, hands, discards, total, start.target, size, rng);
        match act {
            Action::Play(mut idx, dig) => {
                if idx.is_empty() {
                    break;
                }
                idx.truncate(5);
                let played: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
                let mut held: Vec<Card> = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
                played_ante.extend(played.iter().filter(|c| !c.played_this_ante).map(|c| Card { played_this_ante: true, debuff: false, ..*c }));
                let was = jokers_now(&b);
                let seed = rng.clone();
                let o = pressed_and_scored(&mut b, &played, &mut held, &seed, rng, &mut money);
                total += o.score;
                money += o.dollars;
                best_hand = best_hand.max(o.score);
                plays.push((o.hand, o.score, dig));
                let _ = b.after_hand(&o);
                grown += grown_since(&b, &was) + played_grown(&b, &played);
                hand = held;
                hands -= 1;
                if total >= start.target {
                    money += won_money(&b, &hand);
                    let seen = seen_by.iter().map(|e| e.1).fold(0.0, f64::max);
                    let planets = seal_planets(&b, &hand);
                    grown.used += used_long(&b) - used_before;
                    b.played_ante = played_ante;
                    // the round ends here: no draw owed (`BlindRules::prepped`)
                    b.blind.prepped = false;
                    b.won_round();
                    return (RoundResult { total, won: true, saved: false, best_hand, plays, money, hands_left: hands, discards_left: discards, planets, seen, grown }, b);
                }
                let to = score::refilled(&b, hand.len(), size);
                draw(&mut b, &mut hand, &mut deck, to, &mut flips);
                note_seen(&b, &hand, &mut seen_by);
            }
            Action::Discard(idx) => {
                let was = jokers_now(&b);
                money += b.discard(&picked(&hand, &idx));
                grown += grown_since(&b, &was);
                hand = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
                let to = score::refilled(&b, hand.len(), size);
                draw(&mut b, &mut hand, &mut deck, to, &mut flips);
                discards -= 1;
                note_seen(&b, &hand, &mut seen_by);
            }
        }
    }
    let won = total >= start.target;
    let seen = seen_by.iter().map(|e| e.1).fold(0.0, f64::max);
    grown.used += used_long(&b) - used_before;
    b.played_ante = played_ante;
    // a lost round a joker saves (`Board::saves_lost_round`: Mr. Bones) ends for the board as a
    // won one does (`won_round`), and the joker that saved it is gone (state_events.lua
    // `end_round`, card.lua `start_dissolve`; a Blueprint or Brainstorm copying him spends the
    // same save). Not paid here: what the game's cash-out pays a saved round besides (Gold cards
    // held, the jokers' round-end money, Blue Seal planets, discards left)
    let saver = if won { None } else { b.saves_lost_round(total, start.target) };
    let saved = saver.is_some();
    if won || saved {
        b.won_round();
    }
    if let Some(i) = saver {
        // (a Negative one takes its slot with it: card.lua `Card:remove_from_deck`)
        if b.jokers[i].edition == Some(crate::model::Edition::Negative) {
            b.joker_slots -= 1;
        }
        b.jokers.remove(i);
    }
    (RoundResult { total, won, saved, best_hand, plays, money, hands_left: 0, discards_left: 0, planets: 0.0, seen, grown }, b)
}

/// What rounds played one after another leave of a joker a round changes (`grown_over`): its
/// key, its numbers (`Joker::lasting`) at the start and, at each checkpoint, their mean over the
/// runs (a used-up joker counted as none: Mult 0, ×1, Chips 0) and the share of runs it's used
/// up in by then.
#[derive(Debug, Clone)]
pub struct JokerGrowth {
    pub key: String,
    pub start: [f64; 3],
    pub at: Vec<[f64; 3]>,
    pub gone: Vec<f64>,
}

impl JokerGrowth {
    /// At checkpoint `k`, grown from `from` (its numbers, if not the measured start) by what the
    /// runs added to the start; `None`: used up in most runs. What a reset takes back (Ride the
    /// Bus, Obelisk) is in what was added, not in a difference at the start, which is kept whole.
    pub fn numbers(&self, k: usize, from: [f64; 3]) -> Option<[f64; 3]> {
        (self.gone[k] < 0.5).then(|| std::array::from_fn(|f| from[f] + self.at[k][f] - self.start[f]))
    }
}

/// Each joker on `b` whose growth rounds measure (`engine::grows_in_rounds`; `None` for the
/// others) as rounds played one after another leave it: `chains` runs, each round dealt anew
/// from `starts` in turn (an ante's blinds, fresh ones: each reset as it starts) and played by the simulated player, the board
/// carried from one to the next (the round targets drawn anew from the round's deck,
/// `Board::draw_round_targets`: Castle's suit; the round's reset as the next one starts,
/// `Board::at_blind_set`), read after
/// `checkpoints` rounds (ascending, from 1); and with `plays`, how many times
/// more each hand is played by each checkpoint, their mean over the runs (what Supernova
/// adds: `engine::GROWS_BY_PLAYS`; none where nothing is asked). The same seed gives the same runs. A lost round
/// doesn't end a run here; a save is spent in it as in the game (`play_round`: the Mr. Bones
/// that saved is gone for the rounds after, which the jokers that read the joker count see).
pub fn grown_over(b: &Board, starts: &[RoundStart], checkpoints: &[usize], chains: usize, seed: u64, plays: bool) -> (Vec<Option<JokerGrowth>>, Vec<[f64; 12]>) {
    let counted: Vec<bool> = b.jokers.iter().map(|j| crate::engine::grows_in_rounds(&j.key)).collect();
    if !(counted.contains(&true) || plays) || checkpoints.is_empty() || starts.is_empty() {
        return (vec![None; b.jokers.len()], vec![]);
    }
    let last = *checkpoints.last().expect("checkpoints");
    let b: &Board = &with_lock_deals(b, starts);
    // each run's jokers at each checkpoint (`None`: used up), by place on the board
    type At = (Vec<Option<[f64; 3]>>, [f64; 12]);
    let chain = |c: usize| -> Vec<At> {
        let mut rng = Rng::new(seed.wrapping_add(c as u64 * 7919) ^ 0x6772_6f77);
        let mut board = b.clone();
        let mut out = vec![];
        for r in 1..=last {
            let start = &starts[(r - 1) % starts.len()];
            board = play_round(&board, start, &mut rng, &[]).1;
            board.draw_round_targets(&start.deck, &mut rng);
            if checkpoints.contains(&r) {
                let jokers = b.jokers.iter().map(|j| board.jokers.iter().find(|n| n.id == j.id).map(Joker::lasting)).collect();
                out.push((jokers, std::array::from_fn(|h| (board.levels[h].played - b.levels[h].played) as f64)));
            }
        }
        out
    };
    let runs: Vec<Vec<At>> = crate::progress::par_chunks_split(chains, 2, chain);
    let none = |n: Option<[f64; 3]>| n.unwrap_or([0.0, 1.0, 0.0]);
    let n = runs.len().max(1) as f64;
    let played = if plays { (0..checkpoints.len()).map(|k| std::array::from_fn(|h| runs.iter().map(|c| c[k].1[h]).sum::<f64>() / n)).collect() } else { vec![] };
    let jokers = (0..b.jokers.len())
        .map(|i| {
            counted[i].then(|| {
                let at = (0..checkpoints.len()).map(|k| std::array::from_fn(|f| runs.iter().map(|c| none(c[k].0[i])[f]).sum::<f64>() / n)).collect();
                let gone = (0..checkpoints.len()).map(|k| runs.iter().filter(|c| c[k].0[i].is_none()).count() as f64 / n).collect();
                JokerGrowth { key: b.jokers[i].key.clone(), start: b.jokers[i].lasting(), at, gone }
            })
        })
        .collect();
    (jokers, played)
}

/// Whether each of `sims` runs gets through `rounds` (fresh ones) one after another, each
/// from the board the one before ends with (its jokers' state as its hands and discards left
/// them; then the round targets drawn anew and the round's reset as it starts, as the game does
/// and `grown_over` carries it: `Board::at_blind_set`; the first from `b`), a
/// loss ending the run (a save not counted, as `round_odds`' chance on score: `chained_through`
/// counts it). Each round of each run is
/// dealt from its own stream (run, round), so the same run of two boards is dealt the same in
/// every round however many rolls an earlier round took. Not modelled between rounds: the
/// game's other round-end steps (card.lua `end_of_round`: Popcorn, Turtle Bean, Gros Michel, a
/// perishable's rounds, rent, the round's money) and what a round does to your deck (Vampire's
/// stripped cards are whole again; the Stone cards Marble Joker adds as a blind is set stay:
/// `Board::added_cards`).
pub fn chained_runs(b: &Board, rounds: &[RoundStart], sims: usize, seed: u64) -> Vec<bool> {
    chained(b, rounds, sims, seed, false).into_iter().map(|(through, _)| through == rounds.len()).collect()
}

/// `chained_runs` of `b` through `rounds[from..]` alone, each round on the draws it has in the
/// whole chain (its index in `rounds`): a later round from your board, on the same draws as
/// where the chain reaches it, the rounds before it drawing their round targets as their start
/// would (Ancient Joker's suit, never the one before: `Board::draw_round_targets`) but unplayed
pub fn chained_runs_from(b: &Board, rounds: &[RoundStart], from: usize, sims: usize, seed: u64) -> Vec<bool> {
    let b: &Board = &with_lock_deals(b, rounds);
    over_runs(sims, |i| {
        let mut board = b.clone();
        for (k, start) in rounds.iter().enumerate().take(from) {
            if start.fresh {
                board.draw_round_targets(&start.deck, &mut round_rng(seed, i, k));
            }
        }
        // (the hands they'd take are counted, for a joker that reads the run's: `Joker::hands_cycle`)
        if board.jokers.iter().any(|j| j.hands_cycle().is_some()) {
            let mut at = b.clone();
            for (k, start) in rounds.iter().enumerate().take(from) {
                let mut rng = round_rng(seed, i, k);
                if start.fresh {
                    at.draw_round_targets(&start.deck, &mut rng);
                }
                at.hands_played = play_round(&at, start, &mut rng, &[]).1.hands_played;
            }
            board.hands_played = at.hands_played;
        }
        chain_from(board, rounds, from, i, seed, false).is_ok()
    })
}

/// `chained_runs` with saves: for each run, the rounds got through (a lost round a joker saves,
/// Mr. Bones, played on from the board it leaves, without the joker that saved it:
/// `play_round`) and which of them were saved (bit `k` for round `k`), on the same draws
pub fn chained_through(b: &Board, rounds: &[RoundStart], sims: usize, seed: u64) -> Vec<(usize, u64)> {
    chained(b, rounds, sims, seed, true)
}

/// The chained runs: a lost round ends a run unless `saves` and a joker saves it. A round in
/// progress keeps its round targets; a fresh one draws them anew.
fn chained(b: &Board, rounds: &[RoundStart], sims: usize, seed: u64, saves: bool) -> Vec<(usize, u64)> {
    let b: &Board = &with_lock_deals(b, rounds);
    over_runs(sims, |i| match chain_from(b.clone(), rounds, 0, i, seed, saves) {
        Ok((_, saved)) => (rounds.len(), saved),
        Err(at) => at,
    })
}

/// Round `k`'s draws in run `i` of a chain (`chain_from`)
fn round_rng(seed: u64, i: usize, k: usize) -> Rng {
    Rng::new(seed.wrapping_add(i as u64 * 7919).wrapping_add(k as u64 * 0x9e37_79b9) ^ 0x6168_6561)
}

/// Run `i` of `chained` from `board` through `rounds[from..]`: the board the last leaves and
/// the rounds saved (bit `k` for round `k`), or the round lost at and those saved before it
fn chain_from(mut board: Board, rounds: &[RoundStart], from: usize, i: usize, seed: u64, saves: bool) -> Result<(Board, u64), (usize, u64)> {
    let mut saved = 0u64;
    for (k, start) in rounds.iter().enumerate().skip(from) {
        let mut rng = round_rng(seed, i, k);
        if start.fresh {
            board.draw_round_targets(&start.deck, &mut rng);
        }
        let (r, end) = play_round(&board, start, &mut rng, &[]);
        if !r.won && !(saves && r.saved) {
            return Err((k, saved));
        }
        if !r.won {
            saved |= 1 << k.min(63);
        }
        board = end;
    }
    Ok((board, saved))
}

/// `chained_runs` of `b` with each set of `played` cards played this ante too (added to
/// `Board::played_ante`, as a round's start marks them: `Board::at_blind_set`), on the same
/// draws, the rounds before `from` (none of which reads what was played: The Pillar is round
/// `from`) played once for every set: for each set, whether each run gets through
pub fn chained_runs_played(b: &Board, rounds: &[RoundStart], from: usize, played: &[Vec<Card>], sims: usize, seed: u64) -> Vec<Vec<bool>> {
    let b: &Board = &with_lock_deals(b, rounds);
    let runs = over_runs(sims, |i| match chain_from(b.clone(), &rounds[..from.min(rounds.len())], 0, i, seed, false) {
        Err(_) => vec![false; played.len()],
        Ok((before, _)) => played
            .iter()
            .map(|set| {
                let mut board = before.clone();
                board.played_ante.extend(set.iter().map(|c| Card { played_this_ante: true, debuff: false, ..*c }));
                chain_from(board, rounds, from, i, seed, false).is_ok()
            })
            .collect(),
    });
    (0..played.len()).map(|s| runs.iter().map(|r| r[s]).collect()).collect()
}

/// `f` on each of the runs `0..sims`, split between the cores in runs of one thread each (the
/// analysis' progress carried into them)
pub(crate) fn over_runs<T: Send>(sims: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    crate::progress::par_chunks_split(sims, 16, f)
}

/// Mean and quantiles of a sample.
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Stats {
    pub mean: f64,
    pub p10: f64,
    pub p50: f64,
    pub p90: f64,
    pub n: usize,
    /// Mean money earned while playing, per round (`RoundResult::money`; round simulations only).
    #[serde(skip)]
    pub money: f64,
    /// Mean hands left at the end, per round (0 for a round lost; round simulations only)
    #[serde(skip)]
    pub hands_left: f64,
    /// Mean discards left at the end, per round (0 for a round lost; round simulations only)
    #[serde(skip)]
    pub discards_left: f64,
    /// Chance of getting through with Mr. Bones' save counted (round simulations only).
    #[serde(skip)]
    pub p_saved: f64,
    /// Each simulated round, in order (`round_odds` only: round i draws the same cards on every
    /// board, so two boards' rounds pair up): what the shop ranking tells its options apart on
    /// (`advise` `Noise`)
    #[serde(skip)]
    pub rounds: Option<std::sync::Arc<Vec<Sampled>>>,
}

/// One simulated round of `round_odds`, as `Stats::rounds` keeps it
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sampled {
    /// Beaten on score (`RoundResult::won`)
    pub won: bool,
    pub total: f64,
}

impl Stats {
    pub fn of(mut v: Vec<f64>) -> Stats {
        if v.is_empty() {
            return Stats::default();
        }
        v.sort_by(f64::total_cmp);
        let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
        Stats { mean: v.iter().sum::<f64>() / v.len() as f64, p10: q(0.1), p50: q(0.5), p90: q(0.9), n: v.len(), money: 0.0, hands_left: 0.0, discards_left: 0.0, p_saved: 0.0, rounds: None }
    }
}

/// Best-hand score on fresh deals from `deck` (the "how strong is this board" number): each
/// deal a hand of a round dealt in turn (`typical_hands_detail`).
pub fn typical_hands(b: &Board, deck: &[Card], hand_size: usize, samples: usize, seed: u64) -> Vec<f64> {
    typical_hands_detail(b, deck, hand_size, samples, seed).into_iter().map(|(s, _)| s).collect()
}

/// Like `typical_hands`, with the hand type each deal's best play was. The deals stand for the
/// hands of rounds the board `b` starts (`b.hands_left` hands, each played): deal i is hand
/// i mod h of its round, its play the best on the board the hands before it in that round leave
/// (`Board::after_hand`, the game's own step: the hand types played, Card Sharp, Supernova; the
/// jokers grown, worn down or used up, Green Joker, Ice Cream; the hands left, Acrobat; the money),
/// the cards played replaced from the pile (`deck_remaining`, Blue Joker). A round starts from `b`
/// again, its jokers' numbers as they are now, but for the run's hands played (Loyalty Card's turn),
/// which the game never resets (state_events.lua: `G.GAME.hands_played`): each round's one on from
/// the last one's start, so over six rounds each hand of a round meets every turn once, whatever
/// the count is now and however many hands a round has (real rounds end after more or fewer hands;
/// h on each round would put the ×4 at the same places of every round where h and 6 share a
/// factor). A board on which a hand leaves nothing the next one reads scores each deal as a round's
/// first hand. The mean is a hand's: a joker that adds hands moves it only through what its hands
/// leave. Each deal is dealt fresh from the full deck, so every board compared sees the same cards:
/// the hand before's held cards aren't kept (what keeping them reads: docs/design-history.md H93).
/// Not counted: discards (the board's at every hand; `advise` `Ctx::typical_n` scores them kept and
/// burnt) and anything they do, what a hand does to its cards (Hiker, Midas Mask, Vampire's stripped
/// cards, Glass broken); the round is played to its last hand, however soon it would be won.
pub fn typical_hands_detail(b: &Board, deck: &[Card], hand_size: usize, samples: usize, seed: u64) -> Vec<(f64, HandType)> {
    // Separate streams: deals must be identical across the boards being compared, and a
    // joker that adds a random roll (Lucky card, Bloodstone…) must not shift later deals.
    let mut rng = Rng::new(seed);
    let mut rolls = Rng::new(seed ^ 0xA5A5_5A5A_DEAD_BEEF);
    let mut d = deck.to_vec();
    let mut b = b.clone();
    b.deck_remaining = (deck.len().saturating_sub(hand_size)) as i64;
    let hands = b.hands_left.max(1);
    b.hands_left = hands;
    // the round's hand in play: `b` at its first, what the hands before it leave after
    let mut at = b.clone();
    let mut rounds = 0;
    let mut out = Vec::with_capacity(samples);
    for i in 0..samples {
        if i > 0 && at.hands_left == 0 {
            rounds += 1;
            at.clone_from(&b);
            at.hands_played = b.hands_played + rounds;
        }
        shuffle(&mut d, &mut rng);
        let hand = &d[..hand_size.min(d.len())];
        let Some(p) = best_play(&at, hand) else { continue };
        let played: Vec<Card> = p.cards.iter().map(|&i| hand[i]).collect();
        let held: Vec<Card> = (0..hand.len()).filter(|i| !p.cards.contains(i)).map(|i| hand[i]).collect();
        let o = score::score(&at, &played, &held, &mut rolls, false);
        out.push((o.score, p.hand));
        let _ = at.after_hand(&o);
        at.deck_remaining = (at.deck_remaining - played.len() as i64).max(0);
    }
    out
}

/// Rounds `range` one by one, each drawing the same cards as round i of `round_odds`.
pub fn round_results(b: &Board, start: &RoundStart, range: std::ops::Range<usize>, seed: u64) -> Vec<RoundResult> {
    round_results_lent(&with_lock_deals(b, std::slice::from_ref(start)), start, range, seed)
}

/// `round_results`, picking the hand to lock The Mouth on by the deals `b` carries (`LockDeals`):
/// for boards that differ from one another by a card of the deck, on one board's deals
pub(crate) fn round_results_lent(b: &Board, start: &RoundStart, range: std::ops::Range<usize>, seed: u64) -> Vec<RoundResult> {
    let first = range.start;
    crate::progress::par_rounds(range.len(), |k| {
        let i = first + k;
        sim_round(&board_in_round(b, start, i, seed), start, &mut Rng::new(seed.wrapping_add(i as u64 * 7919)))
    })
}

/// Chance of beating a round, from `sims` simulations (same seed → same deals across boards).
/// Simulations run in parallel; each has its own seed, so the result doesn't depend on
/// how they're split across threads.
pub fn round_odds(b: &Board, start: &RoundStart, sims: usize, seed: u64) -> (f64, Stats) {
    round_odds_in_turn(&[(b, start)], sims, seed)
}

/// `round_odds` of a board that can be any of `boards`, each as likely (what a random effect
/// leaves, with the round's start on it): round i played on the i-th of them in turn
pub fn round_odds_in_turn(boards: &[(&Board, &RoundStart)], sims: usize, seed: u64) -> (f64, Stats) {
    let boards: Vec<_> = boards.iter().map(|&(b, start)| (with_lock_deals(b, std::slice::from_ref(start)), start)).collect();
    let run_one = |i: usize| {
        let mut rng = Rng::new(seed.wrapping_add(i as u64 * 7919));
        let (b, start) = &boards[i % boards.len()];
        sim_round(&board_in_round(b, start, i, seed), start, &mut rng)
    };
    let results: Vec<RoundResult> = crate::progress::par_chunks_split(sims, 16, run_one);
    // Win chance on score alone: Mr. Bones' one-off save is reported separately (p_saved),
    // so it doesn't make a weak board look strong.
    let wins = results.iter().filter(|r| r.won).count();
    let saved = results.iter().filter(|r| r.saved).count();
    let money = results.iter().map(|r| r.money).sum::<f64>() / results.len().max(1) as f64;
    let hands_left = results.iter().map(|r| if r.won { r.hands_left as f64 } else { 0.0 }).sum::<f64>() / results.len().max(1) as f64;
    let discards_left = results.iter().map(|r| if r.won { r.discards_left as f64 } else { 0.0 }).sum::<f64>() / results.len().max(1) as f64;
    let rounds: Vec<Sampled> = results.iter().map(|r| Sampled { won: r.won, total: r.total }).collect();
    let mut st = Stats::of(results.into_iter().map(|r| r.total).collect());
    st.money = money;
    st.hands_left = hands_left;
    st.discards_left = discards_left;
    st.p_saved = (wins + saved) as f64 / sims.max(1) as f64;
    st.rounds = Some(std::sync::Arc::new(rounds));
    (wins as f64 / sims.max(1) as f64, st)
}

/// Which hands score the points in simulated rounds: (hand, share of points, share of
/// hands played, mean score). Junk hands played to dig are left out. The rounds on every core,
/// added up in their order.
pub fn round_hand_mix(b: &Board, start: &RoundStart, sims: usize, seed: u64) -> Vec<(HandType, f64, f64, f64)> {
    let plays = crate::progress::par_map(&(0..sims).collect::<Vec<_>>(), |&i| {
        let mut rng = Rng::new(seed.wrapping_add(i as u64 * 7919));
        sim_round(&board_in_round(b, start, i, seed), start, &mut rng).plays
    });
    let mut pts = [0.0f64; 12];
    let mut cnt = [0usize; 12];
    for (h, s, dig) in plays.into_iter().flatten() {
        if !dig {
            pts[h as usize] += s;
            cnt[h as usize] += 1;
        }
    }
    let (tp, tc) = (pts.iter().sum::<f64>().max(1.0), cnt.iter().sum::<usize>().max(1) as f64);
    let mut out: Vec<_> = HandType::ALL
        .iter()
        .filter(|h| cnt[**h as usize] > 0)
        .map(|&h| (h, pts[h as usize] / tp, cnt[h as usize] as f64 / tc, pts[h as usize] / cnt[h as usize] as f64))
        .collect();
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

/// Rolls helper so callers don't need the trait in scope.
pub fn rng(seed: u64) -> Rng {
    let mut r = Rng::new(seed);
    let _ = r.unit();
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plans of `hand` on `b` (`aims`) with the pile `deck`, each as its hand, the cards it keeps and
    /// the cards of the pile that fit each group, with how many of them it needs
    #[allow(clippy::type_complexity)]
    fn plans_of(b: &Board, hand: &[Card], deck: &[Card], last: bool) -> Vec<(HandType, Vec<usize>, Vec<(Vec<Card>, usize)>)> {
        let pile = Pile::of(deck, b.rule_flags());
        aims(hand, &pile, last).iter().map(|a| (a.hand, a.keep.iter().collect(), a.groups().iter().map(|g| (pile.lying(g.kinds), g.need)).collect())).collect()
    }

    /// The plans of `hand`, and which of them is toward `want` keeping `keep`
    fn plan_to(b: &Board, hand: &[Card], deck: &[Card], last: bool, want: HandType, keep: &[usize]) -> (Plans, usize) {
        let plans = Plans::of(hand, deck, b.rule_flags(), last);
        let k = plans.aims.iter().position(|a| a.hand == want && a.keep.iter().eq(keep.iter().copied())).unwrap();
        (plans, k)
    }

    /// A plan made up: `keep`'s first places kept, and `needs` cards of each group of `pile`'s kinds
    fn made_up(pile: &Pile, hand: HandType, keep: usize, groups: &[(std::ops::Range<usize>, usize)]) -> Aim {
        let mut fits = [Fits::default(); 2];
        for ((kinds, need), f) in groups.iter().zip(&mut fits) {
            f.need = *need;
            kinds.clone().for_each(|k| f.kinds.add(k));
            f.count = pile.count(f.kinds);
        }
        Aim { family: None, hand, keep: Kept::of((1 << keep) - 1, 0), kept: (1 << keep) - 1, groups: fits, two: groups.len() == 2 }
    }
    use crate::bench::{sample_board, standard_deck};
    use crate::engine::Kind;

    fn labels(cards: &[Card]) -> String {
        cards.iter().map(Card::label).collect::<Vec<_>>().join(" ")
    }

    /// A random hand of `n` cards (ranks and suits may repeat, as a changed deck's do), some
    /// Stone, Wild or Steel
    fn random_hand(rng: &mut Rng, n: usize) -> Vec<Card> {
        let ranks = ["2", "3", "4", "5", "6", "7", "8", "9", "T", "J", "Q", "K", "A"];
        let text: Vec<String> = (0..n)
            .map(|_| {
                let mods = ["", "", "", "", "", "", ":stone", ":wild", ":steel"];
                format!("{}{}{}", ranks[rng.below(13)], ["S", "H", "D", "C"][rng.below(4)], mods[rng.below(mods.len())])
            })
            .collect();
        Card::parse_list(&text.join(" ")).unwrap()
    }

    #[test]
    fn a_big_face_down_hands_screen_passes_the_blind_plays_worth_what_they_may_make() {
        // 16 cards, all face down, suited: a run of places in the sorts is worth its occasional
        // Flush or Straight, which a few draws rank only by luck. The plays passed hold one within
        // 3% of the best 5-card play (each valued on 512 draws nothing else uses); ranked on only
        // the structure's 4 draws (this seed) they didn't (gap 25 (c))
        let mut hand = Card::parse_list("AS KS QS JS TS 9H 8H 7H 6H 5D 4D 3D 2D AC KC QC").unwrap();
        hand.iter_mut().for_each(|c| c.face_down = true);
        let b = sample_board(&[]);
        let slots: Vec<usize> = (0..hand.len()).collect();
        let mut h = Hidden::new(&hand, &slots, slots.clone(), false);
        h.stand = hand.clone();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).collect();
        let s = RoundStart { hand: hand.clone(), deck, hand_size: 16, hands: 7, discards: 0, target: 18000.0, hidden: Some(std::sync::Arc::new(h)), ..Default::default() };
        let judge = hidden_hands(&b, &s, 55_000_009, 512);
        let value = |idx: &[usize]| {
            judge.iter().map(|h| {
                let played: Vec<Card> = idx.iter().map(|&i| h[i]).collect();
                let held: Vec<Card> = (0..h.len()).filter(|i| !idx.contains(i)).map(|i| h[i]).collect();
                score::score(&b, &played, &held, &mut Unlucky, false).score
            }).sum::<f64>() / judge.len() as f64
        };
        let best = (0u32..1 << 16).filter(|m| m.count_ones() == 5).map(|m| value(&(0..16).filter(|i| m & (1 << i) != 0).collect::<Vec<_>>())).fold(0.0, f64::max);
        let passed = |draws: &[Vec<Card>]| big_hand_moves(&b, draws, &s.deck, 0, &[]).iter().filter_map(|m| if let Move::Play(v) = m { Some(value(v)) } else { None }).fold(0.0, f64::max);
        let draws = hidden_hands_par(&b, &s, 77 + 1_000_000, BIG_HAND_RANK_DRAWS);
        assert_eq!(draws, hidden_hands(&b, &s, 77 + 1_000_000, BIG_HAND_RANK_DRAWS), "drawn on every core, the same hands");
        let (deep, shallow) = (passed(&draws), passed(&draws[..BIG_HAND_DRAWS]));
        assert!(deep >= 0.97 * best, "{deep} of {best}");
        assert!(shallow < 0.9 * best, "{shallow} of {best}: the measure no longer tells the ranking's depth");
    }

    #[test]
    fn a_vote_stops_only_once_no_draw_left_can_change_its_winner() {
        // every sequence of `UNSEEN_DRAWS` draws' decisions (as indices in the order first made): wherever
        // `vote_settled` stops, the whole vote's winner (the most made, the earliest on a tie) is
        // the one it named
        fn winner(seq: &[usize]) -> usize {
            let n = seq.iter().max().unwrap() + 1;
            let counts: Vec<usize> = (0..n).map(|i| seq.iter().filter(|&&x| x == i).count()).collect();
            vote_ranking(&counts)[0]
        }
        let u = UNSEEN_DRAWS;
        let mut stopped = 0;
        for code in 0..u.pow(u as u32) {
            // a decision index can be at most one past those made before it
            let seq: Vec<usize> = (0..u).map(|k| code / u.pow(k as u32) % u).collect();
            if (0..u).any(|k| seq[k] > seq[..k].iter().max().map_or(0, |m| m + 1)) {
                continue;
            }
            for k in 0..u {
                let n = seq[..=k].iter().max().unwrap() + 1;
                let counts: Vec<usize> = (0..n).map(|i| seq[..=k].iter().filter(|&&x| x == i).count()).collect();
                if let Some(l) = vote_settled(&counts, u - 1 - k) {
                    assert_eq!(l, winner(&seq), "{seq:?} stopped after {}", k + 1);
                    stopped += usize::from(k + 1 < u);
                    break;
                }
            }
        }
        // it does stop early: two draws alike settle a vote of four
        assert_eq!(vote_settled(&[2], 2), Some(0));
        assert_eq!(vote_settled(&[1, 1], 2), None);
        assert!(stopped > 0);
    }

    #[test]
    fn the_two_step_vote_stops_only_once_no_draw_left_can_change_what_it_decides() {
        // every sequence of `UNSEEN_DRAWS` draws' decisions from: no consumable and one play, no
        // consumable and another, a consumable first, another consumable first (each then a play):
        // wherever `unseen_settled` stops, the whole vote (`decide_unseen`) uses no consumable
        // and makes the action the draws so far make; it stops only on those
        let play = |i: usize| Action::Play(vec![i], false);
        let kinds: [(Vec<usize>, Action); 4] = [(vec![], play(0)), (vec![], play(1)), (vec![0], play(0)), (vec![1, 0], play(2))];
        // the vote's outcome: the consumable used first, else the action of those using none
        let outcome = |steps: &[(Vec<usize>, Action)]| -> (Vec<usize>, Option<Action>) {
            let (orders, made) = vote_tallies(steps);
            let first = orders[vote_ranking(&tally_counts(&orders))[0]].0.clone();
            let act = first.is_empty().then(|| made[vote_ranking(&tally_counts(&made))[0]].0.clone());
            (first, act)
        };
        let u = UNSEEN_DRAWS;
        let (mut stopped, mut ran) = (0, 0);
        for code in 0..kinds.len().pow(u as u32) {
            let seq: Vec<(Vec<usize>, Action)> = (0..u).map(|k| kinds[code / kinds.len().pow(k as u32) % kinds.len()].clone()).collect();
            let whole = outcome(&seq);
            for k in 0..u {
                if unseen_settled(&seq[..=k], u - 1 - k) {
                    let (first, act) = outcome(&seq[..=k]);
                    assert!(first.is_empty());
                    assert_eq!(format!("{whole:?}"), format!("{:?}", (first, act)), "{seq:?} stopped after {}", k + 1);
                    stopped += usize::from(k + 1 < u);
                    break;
                }
                ran += usize::from(k + 1 == u);
            }
        }
        assert!(stopped > 0 && ran > 0, "stopped early {stopped}, ran every draw {ran}");
    }

    #[test]
    fn a_draws_valuation_on_its_decisions_search_is_the_one_searched_afresh() {
        // `decide_unseen` values each draw on what its decision's search of that hand found
        // (`HandParts::with`): the same sums as the policy's estimates searched afresh, on hands
        // of 8 cards, of 14 (past `PARTS_MAX`) and of 17 (past `SUBSETS_MAX`), on a
        // board where held cards score and one where they don't
        let mut checked = [0; 3];
        for (m, n) in [8, 14, 17].into_iter().enumerate() {
            for (jokers, need) in [(&["j_droll", "j_tribe"][..], 2000.0), (&["j_blackboard", "j_baron"], 1500.0)] {
                let b = sample_board(jokers);
                for seed in 0..6u64 {
                    let mut deck = standard_deck();
                    shuffle(&mut deck, &mut Rng::new(seed + 100));
                    let mut hand: Vec<Card> = deck[..n].to_vec();
                    hand.iter_mut().for_each(|c| c.face_down = true);
                    let deck = deck[n..].to_vec();
                    UNSEEN_VALUED.with(|x| *x.borrow_mut() = None);
                    decide_unseen(&mut b.clone(), &mut hand.clone(), &deck, &mut [], &mut vec![], &[], 4, 3, 0.0, need, n, &Rng::new(seed));
                    let Some(r) = UNSEEN_VALUED.with(|x| x.borrow().clone()) else { continue };
                    let mut sum = vec![0.0; r.acts.len()];
                    for (h, d) in &r.draws {
                        for (s, v) in sum.iter_mut().zip(policy_estimates(&b, h, d, 4, 3, need, n, None, true, &r.acts)) {
                            *s += v;
                        }
                    }
                    assert_eq!(sum, r.sum, "{n} cards, {jokers:?}, seed {seed}");
                    checked[m] += 1;
                }
            }
        }
        assert!(checked.iter().all(|&k| k >= 3), "valued on 8, 14 and 17 cards: {checked:?}");
    }

    #[test]
    fn the_draws_stop_only_once_they_agree_as_a_dissent_would_be_valued() {
        // a vote of four settled on two draws alike stops; one settled with a dissent among the
        // draws so far goes on, as that dissent is valued over every draw (`decide_unseen`)
        let play = |i: usize| (vec![], Action::Play(vec![i], false));
        assert!(unseen_done(&[play(0), play(0)], 2));
        assert!(unseen_settled(&[play(0), play(0), play(1)], 1));
        assert!(!unseen_done(&[play(0), play(0), play(1)], 1));
        assert!(!unseen_done(&[play(0)], 3));
        // a consumable first never stops it
        assert!(!unseen_done(&[(vec![0], Action::Play(vec![0], false)), (vec![0], Action::Play(vec![0], false))], 2));
    }

    #[test]
    fn a_face_down_hand_plays_the_decision_its_draws_value_most_not_the_first_draws() {
        // The House's first hand, every card face down: each draw imagines other cards, so the
        // draws mostly decide apart, and a vote played the first draw's pick. The decision is the
        // one the policy's own estimates value most over the draws (`policy_estimates`), the
        // vote's order only on a tie (gap 25 (a))
        let mut hand = Card::parse_list("AS KH QD 9C 7S 5H 4D 2C").unwrap();
        hand.iter_mut().for_each(|c| c.face_down = true);
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let cards = |a: &Action| match a {
            Action::Play(v, j) => (u8::from(*j), { let mut v = v.clone(); v.sort_unstable(); v }),
            Action::Discard(v) => (2, { let mut v = v.clone(); v.sort_unstable(); v }),
        };
        let (mut valued, mut moved) = (0, 0);
        for (jokers, need) in [(&["j_droll", "j_tribe"][..], 2000.0), (&["j_jolly", "j_duo"], 1500.0), (&["j_joker"], 900.0)] {
            let b = sample_board(jokers);
            for seed in 0..6 {
                UNSEEN_VALUED.with(|x| *x.borrow_mut() = None);
                let act = decide_unseen(&mut b.clone(), &mut hand.clone(), &deck, &mut [], &mut vec![], &[], 4, 3, 0.0, need, 8, &Rng::new(seed));
                let Some(r) = UNSEEN_VALUED.with(|x| x.borrow().clone()) else { continue };
                valued += 1;
                moved += usize::from(r.vote[0] != r.pick);
                // the action played is the one valued most
                assert_eq!(cards(&act), cards(&r.acts[r.pick]), "seed {seed}");
                // summed over every draw, each draw's hand and pile valued as the policy would
                let mut sum = vec![0.0; r.acts.len()];
                for (h, d) in &r.draws {
                    for (s, v) in sum.iter_mut().zip(policy_estimates(&b, h, d, 4, 3, need, 8, None, true, &r.acts)) {
                        *s += v;
                    }
                }
                assert_eq!(r.draws.len(), UNSEEN_DRAWS);
                assert_eq!(sum, r.sum);
                // the most, the vote's earliest on a tie
                let best = sum.iter().copied().fold(f64::MIN, f64::max);
                assert_eq!(r.pick, *r.vote.iter().find(|&&i| sum[i] == best).unwrap(), "{sum:?}");
            }
        }
        assert!(valued >= 6, "{valued}");
        // and it isn't the vote: some pick differs from the one the vote made
        assert!(moved > 0);
    }

    #[test]
    fn the_policys_estimates_value_its_own_decision_as_it_weighs_it() {
        // On a hand it sees, the policy's estimate of a play is its playing on (`playing_on`:
        // the play now, a later hand each hand after), and of the dig it makes for a plan at least
        // that (a chase is made only when worth more than playing on, `chase`); a dig of a card
        // the plan needs is worth less than the plan's own dig
        let b = sample_board(&["j_droll", "j_tribe"]);
        let hand = Card::parse_list("AH 9H 6H 3H KS QD 7C 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let (hands, discards, need) = (4, 3, 3000.0);
        let act = decide_cards(&b, &hand, &deck, hands, discards, need, 8, true);
        let Action::Discard(dig) = &act else { panic!("{act:?}: the four hearts aren't chased") };
        assert!((0..4).all(|i| !dig.contains(&i)), "{dig:?}");
        let best = best_play(&b, &hand).unwrap();
        let mut spoilt: Vec<usize> = dig.iter().copied().filter(|&i| i != dig[0]).collect();
        spoilt.push(0);
        let v = policy_estimates(&b, &hand, &deck, hands, discards, need, 8, None, true, &[Action::Play(best.cards.clone(), false), act.clone(), Action::Discard(spoilt)]);
        let on = playing_on(&b, &hand, &best, hands);
        assert!((v[0] - on).abs() <= 1e-6 * on, "{} against playing on {on}", v[0]);
        assert!(v[1] > v[0], "{v:?}");
        assert!(v[2] < v[1], "{v:?}");
    }

    #[test]
    fn the_last_hand_keeps_a_two_pair_whose_full_house_reaches_with_the_cards_held() {
        // The player benchmark's held_1h3d round 0 (Baron, Shoot the Moon, Raised Fist; one
        // hand, three discards, 2844 needed): the Full House from 8s and 10s reaches beside the
        // Queen held and high cards drawn. On 4 held draws every plan read 0 or a quarter of the
        // score needed and the first discard broke the Two Pair for a two-card diamond flush
        // draw (gap 6, 2026-12-01); on the last hand's draws (`HELD_DRAWS_LAST`) the Two Pair
        // and the Queen are kept
        let mut b = sample_board(&["j_baron", "j_shoot_the_moon", "j_raised_fist"]);
        let hand = Card::parse_list("6S 8H TC 8D TD QC 9C AC").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        (b.hands_left, b.discards_left, b.deck_remaining) = (1, 3, deck.len() as i64);
        let act = decide_cards(&b, &hand, &deck, 1, 3, 2844.0, 8, true);
        let Action::Discard(v) = &act else { panic!("{act:?}: no dig") };
        assert!([1, 2, 3, 4, 5].iter().all(|i| !v.contains(i)), "{act:?}: the Two Pair or the Queen thrown");
    }

    #[test]
    fn the_policys_own_decision_is_valued_at_least_as_its_best_play() {
        // the estimates (`policy_estimates`) and the decision (`decide_cards`) weigh a dig
        // alike: on a hand it sees, what it decides is worth at least playing its best play, on
        // pace and off, on the last hand, and where the score reads the cards held
        let cases: [(&[&str], &str, i64, i64, f64); 8] = [
            (&["j_droll", "j_tribe"], "AH 9H 6H 3H KS QD 7C 2C", 4, 3, 3000.0),
            (&["j_droll", "j_tribe"], "AH 9H 6H KS KD 7C 4C 2D", 4, 3, 100.0),
            (&["j_droll"], "AH 9H 6H 3H KS QD 7C 2C", 1, 3, 900.0),
            (&["j_raised_fist"], "KS KD 9H 7C 5D 3S 2H 2C", 4, 3, 2500.0),
            (&["j_baron"], "KS KD KH 9H 7C 5D 3S 2C", 4, 2, 6000.0),
            (&["j_jolly", "j_duo"], "QS QD 9H 9C 6D 5S 3H 2C", 2, 1, 1500.0),
            (&["j_green_joker", "j_droll"], "AH 9H 6H 3H KS QD 7C 2C", 4, 3, 3000.0),
            (&["j_droll", "j_tribe"], "AH 9H 6H 3H KS QD 7C 2C", 3, 0, 2500.0),
        ];
        for (jokers, cards, hands, discards, need) in cases {
            let b = sample_board(jokers);
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            let act = decide_cards(&b, &hand, &deck, hands, discards, need, 8, true);
            let best = best_play(&b, &hand).unwrap();
            let acts = [act.clone(), Action::Play(best.cards.clone(), false)];
            let mut v = policy_estimates(&b, &hand, &deck, hands, discards, need, 8, None, true, &acts);
            if v.iter().all(|&x| x <= 0.0) {
                v = policy_estimates(&b, &hand, &deck, hands, discards, need, 8, None, false, &acts);
            }
            assert!(v[0] >= v[1] * (1.0 - 1e-9), "{cards} {jokers:?}: {act:?} {v:?}");
            // a play on its own cards with the rest held, as playing on counts it (Raised Fist,
            // Baron: the cards held score)
            if hands > 1 {
                let on = playing_on(&b, &hand, &best, hands);
                assert!((v[1] - on).abs() <= 1e-6 * on, "{cards} {jokers:?}: {} against playing on {on}", v[1]);
            }
        }
    }

    #[test]
    fn a_rounds_end_board_carries_the_cards_it_played_this_ante() {
        // `outcomes_and_boards_after` (the history judge through the ante, gap 15): the same
        // rounds as `outcomes_after`, and a won round's board holds every card its first move
        // played marked for The Pillar, as the rest of its round's are (`play_round`), a lost
        // round none. Fails if the first move's cards aren't marked (a first hand that wins at
        // once included) or the rounds differ.
        let hand = Card::parse_list("AS AH AD KS KH QC 3D 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&["j_joker"]);
        for target in [60.0, 900.0, 5000.0] {
            let start = RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target, fresh: false, ..Default::default() };
            let first = Move::Play(vec![0, 1, 2]);
            let plain = outcomes_after(&b, &start, &first, 0..24, 5, &[]);
            let kept = outcomes_and_boards_after(&b, &start, &first, 0..24, 5, &[]);
            for (o, (k, end)) in plain.iter().zip(&kept) {
                assert_eq!((o.won, o.total, o.cash, o.spare), (k.won, k.total, k.cash, k.spare), "{target}");
                assert_eq!(end.is_some(), o.won > 0.0, "{target}");
                if let Some(e) = end {
                    let aces = e.played_ante.iter().filter(|c| c.rank == hand[0].rank && c.played_this_ante).count();
                    assert!(aces >= 3, "{target}: {:?}", e.played_ante);
                }
            }
            if target == 60.0 {
                assert!(kept.iter().all(|(_, e)| e.as_ref().is_some_and(|e| e.played_ante.len() == 3)), "a first hand that wins at once");
            }
        }
    }

    #[test]
    fn a_won_rounds_discards_left_pay_at_the_decks_rate() {
        // Green Deck pays $1 a discard left at the cash-out (state_events.lua
        // `G.FUNCS.evaluate_round`, `modifiers.money_per_discard`): a won round's outcome holds
        // its discards left (all 3 when the first hand wins at once), and its value counts them
        // as that much money, as it counts a hand left at `per_hand`. Fails if the outcome
        // drops them or the value prices them at nothing
        let hand = Card::parse_list("AS AH AD KS KH QC 3D 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&["j_joker"]);
        let start = RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 60.0, fresh: false, ..Default::default() };
        let won = outcomes_after(&b, &start, &Move::Play(vec![0, 1, 2]), 0..4, 5, &[]);
        assert!(won.iter().all(|o| o.won == 1.0 && o.spare == 3.0 && o.spare_discards == 3.0), "{won:?}");
        // a discard first spends one, and the next hand wins (the rest of the round played out,
        // `play_round`): 2 left
        let dug = outcomes_after(&b, &start, &Move::Discard(vec![6, 7]), 0..4, 5, &[]);
        assert!(dug.iter().all(|o| o.won == 1.0 && o.spare == 3.0 && o.spare_discards == 2.0), "{dug:?}");
        let g = RoundGoals { dollar: 0.01, per_hand: 1.0, per_discard: 1.0, ..Default::default() };
        let left = Outcome { won: 1.0, spare_discards: 2.0, ..Default::default() };
        assert!(g.value(&left) > g.value(&Outcome { won: 1.0, ..Default::default() }));
        assert_eq!(g.value(&left), g.value(&Outcome { won: 1.0, cash: 2.0, ..Default::default() }));
        assert_eq!(RoundGoals { per_discard: 0.0, ..g.clone() }.value(&left), g.value(&Outcome { won: 1.0, ..Default::default() }));
        // and the win now (`finish_value`) counts the board's discards left as the round's
        // futures do, so winning now isn't read short against playing on. Fails if it drops them
        let mut held = b.clone();
        held.discards_left = 2;
        let now = |b: &Board, g: &RoundGoals| finish_value(b, &Scorer::of(b), g, &hand, &[0, 1, 2], 4, 0.0);
        let flat = RoundGoals { per_discard: 0.0, ..g.clone() };
        assert!(now(&held, &g) > now(&held, &flat), "{} {}", now(&held, &g), now(&held, &flat));
        held.discards_left = 0;
        assert_eq!(now(&held, &g), now(&held, &flat));
    }

    #[test]
    fn a_hand_of_only_face_down_cards_is_played() {
        // The House's first hand: every card face down. The game allows playing and discarding
        // them, so there are moves: every play and discard, as with any hand (gap 25), and the
        // round goes on past its first decision (it once played nothing, so every simulated
        // round from such a hand was lost).
        let mut hand = Card::parse_list("AS KH QD 9C 7S 5H 4D 2C").unwrap();
        hand.iter_mut().for_each(|c| c.face_down = true);
        // 8 cards: 8 + 28 + 56 + 70 + 56 plays of 1 to 5
        assert_eq!(all_plays(&hand).len(), 218);
        assert_eq!(all_discards(&hand, 1).len(), 218);
        assert!(all_discards(&hand, 0).is_empty());
        let b = sample_board(&["j_joker"]);
        let start = RoundStart { hand: hand.clone(), deck: standard_deck(), hand_size: 8, hands: 4, discards: 0, scored: 0.0, target: 300.0, fresh: false, ..Default::default() };
        let won = outcomes_after(&b, &start, &Move::Play(vec![0]), 0..16, 3, &[]).iter().filter(|o| o.won > 0.0).count();
        assert!(won > 8, "{won}");
        // the round's player too, from the first hand
        let mut rng = Rng::new(9);
        let r = sim_round_uses(&b, &RoundStart { deck: standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect(), ..start.clone() }, &mut rng, &[]);
        assert!(!r.plays.is_empty());
        // one face-up card: a face-down card is played like any other
        hand[0].face_down = false;
        assert_eq!(all_plays(&hand).len(), 218);
    }

    #[test]
    fn the_player_locks_the_mouth_on_a_hand_it_can_make_again() {
        // blind.lua `Blind:debuff_hand`: The Mouth takes only the hand type played first. The
        // Flush held scores most now but seldom comes back; a Pair nearly always does
        let b = sample_board(&["j_jolly"]);
        let mut mouth = b.clone();
        mouth.blind.key = "bl_mouth".into();
        let hand = Card::parse_list("AS 9S 7S 4S 2S 8H 8D KC").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let start = RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 4, discards: 0, scored: 0.0, target: 900.0, fresh: false, ..Default::default() };
        let plays = |b: &Board, hands: i64| match decide_with(b, &hand, &deck, hands, 0, 900.0, 8, None) {
            Action::Play(v, _) => v,
            Action::Discard(_) => panic!("no discards left"),
        };
        let first = |b: &Board, hands: i64| hand::detect(&picked(&hand, &plays(b, hands)), b.rule_flags()).hand;
        let open = with_lock_deals(&mouth, std::slice::from_ref(&start));
        assert!(open.lock_deals.is_some());
        assert_eq!(first(&open, 4), HandType::Pair);
        // the rounds say so too: the Pair locked wins more of them than the Flush
        let won = |play: Vec<usize>| outcomes_after(&mouth, &start, &Move::Play(play), 0..200, 3, &[]).iter().map(|o| o.won).sum::<f64>();
        let (pair, flush) = (won(plays(&open, 4)), won(plays(&b, 4)));
        assert!(pair > flush + 100.0, "{pair} against {flush}");
        // and the round's own odds are the Pair's: the player plays its first hand itself
        let (odds, _) = round_odds(&mouth, &start, 200, 3);
        assert!(odds * 200.0 > flush + 100.0, "{odds} against {flush} of 200");
        // off The Mouth, with a hand locked, or on the last hand: the policy's own Flush
        assert_eq!(first(&b, 4), HandType::Flush);
        assert_eq!(first(&open, 1), HandType::Flush);
        let mut locked = open.clone().into_owned();
        locked.blind.mouth_only = Some(HandType::Flush);
        assert_eq!(first(&locked, 4), HandType::Flush);
        // no deals where The Mouth isn't being played, or its hand is locked
        for (b, start) in [(&b, start.clone()), (&Board { lock_deals: None, ..locked }, start.clone()), (&mouth, RoundStart { fresh: true, blind: "bl_wall".into(), ..start.clone() })] {
            assert!(with_lock_deals(b, &[start]).lock_deals.is_none());
        }
        // a fresh round of The Mouth, or of a boss that can be it, deals its own
        for start in [RoundStart { fresh: true, blind: "bl_mouth".into(), ..start.clone() }, RoundStart { fresh: true, pool: Some(vec![("bl_wall".into(), 2.0), ("bl_mouth".into(), 2.0)].into()), ..start.clone() }] {
            assert!(with_lock_deals(&b, &[start]).lock_deals.is_some());
        }
    }

    #[test]
    fn a_loyalty_card_pays_on_its_own_hand_of_the_ones_the_mouth_is_locked_for() {
        // A round reached later starts further on in Loyalty Card's cycle than the board its deals
        // are found from (`board_in_round`): each hand is read at its own place there, as on a
        // board whose card stands at that place to begin with
        let data = crate::data::GameData::bundled();
        let mut b = sample_board(&["j_jolly"]);
        b.blind.key = "bl_mouth".into();
        b.jokers.push(Joker::made("j_loyalty_card", data, 0).unwrap());
        let hand = Card::parse_list("AS 9S 7S 4S 2S 8H 8D KC").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let start = RoundStart { hand: hand.clone(), deck, hand_size: 8, hands: 4, discards: 0, target: 900.0, fresh: false, ..Default::default() };
        let of = |b: &Board| with_lock_deals(b, std::slice::from_ref(&start)).into_owned();
        let found = of(&b);
        let deals = found.lock_deals.clone().unwrap();
        assert!(deals.dealt.get().is_none(), "dealt only once a hand is to be locked");
        let high = |done: i64| deals.dealt().unwrap().plays(done).iter().map(|p| p[HandType::HighCard as usize][0]).sum::<f64>();
        for done in 0..12 {
            let times = if done % 6 == 5 { 4.0 } else { 1.0 };
            assert!((high(done) / high(0) - times).abs() < 1e-9, "after {done} hands");
        }
        let ace = [0];
        let lock = |b: &Board, need: f64| match lock_instead(b, &hand, 4, 0, need, Action::Play(ace.to_vec(), false)) {
            Action::Play(v, _) => hand::detect(&picked(&hand, &v), b.rule_flags()).hand,
            Action::Discard(_) => panic!("no discards left"),
        };
        let needs = || (1..=60).map(|k| k as f64 * 20.0);
        let locks: Vec<Vec<HandType>> = (0..6)
            .map(|done| {
                let moved = Board { hands_played: done, ..found.clone() };
                let mut there = b.clone();
                there.jokers[1].set_counter(0, done as f64);
                let there = of(&there);
                needs().map(|need| (lock(&moved, need), lock(&there, need))).map(|(a, b)| { assert_eq!(a, b, "after {done} hands"); a }).collect()
            })
            .collect();
        // (three High Cards of four without the ×4 don't make 200: due on the hand made now, it pays
        // on none of the later ones; and a ×4 still to come changes what to lock)
        assert_eq!(lock(&Board { hands_played: 5, ..found.clone() }, 60.0), HandType::HighCard);
        assert_ne!(lock(&Board { hands_played: 5, ..found.clone() }, 200.0), HandType::HighCard);
        assert_ne!(locks[0], locks[2]);
    }

    #[test]
    fn the_player_decides_on_what_a_face_down_card_could_be_not_what_it_is() {
        // A face-down 9♠ or 8♠: between A♠ and 2♠ in the suit sort, between the A and the 7s in
        // the rank sort, the other one in the pile. The sorts and the unseen cards are the same,
        // so every decision is, on boards that care about the rank or the suit (gap 25 (a))
        let mut nine = Card::parse_list("AS 2S 9S 7H 7D 3C 4C 6D").unwrap();
        nine[2].face_down = true;
        let mut eight = nine.clone();
        eight[2] = Card { face_down: true, ..Card::parse_list("8S").unwrap()[0] };
        let pile = |hand: &[Card]| -> Vec<Card> { standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect() };
        let known = |hand: &[Card]| {
            let h = Hidden::new(hand, &[2], vec![2], false);
            (h.bounds, h.place)
        };
        assert_eq!(known(&nine), known(&eight));
        let mut differs = 0;
        for jokers in [&["j_joker"][..], &["j_droll", "j_tribe"], &["j_fibonacci", "j_even_steven"]] {
            let b = sample_board(jokers);
            for (hands, discards, need) in [(4, 3, 600.0), (2, 1, 300.0), (1, 0, 150.0), (3, 0, 5000.0)] {
                let decide = |hand: &[Card]| {
                    let (mut b, mut hand, deck) = (b.clone(), hand.to_vec(), pile(hand));
                    (vec![], decide_unseen(&mut b, &mut hand, &deck, &mut [], &mut vec![], &[], hands, discards, 0.0, need, 8, &Rng::new(5)))
                };
                let (x, y) = (decide(&nine), decide(&eight));
                assert!(same_step(&x, &y), "{jokers:?} {hands} {discards}: {:?} against {:?}", x.1, y.1);
                // the decision on the cards as they really are, for the check below
                let read = |hand: &[Card]| {
                    let (mut b, mut hand, deck) = (b.clone(), hand.to_vec(), pile(hand));
                    decide_step(&mut b, &mut hand, &deck, &mut [], &mut vec![], &[], hands, discards, 0.0, need, 8, &mut Rng::new(5))
                };
                differs += !same_step(&read(&nine), &read(&eight)) as usize;
            }
        }
        // reading the card would have told them apart
        assert!(differs > 0);
    }

    #[test]
    fn a_consumable_held_for_a_face_down_place_goes_on_what_each_draw_put_there() {
        // A Strength held for the face-down card's place (`Use::at`), a 9♠ or an 8♠ that the
        // sorts and the unseen cards can't tell apart: each draw the player decides on puts it on
        // the card that draw has there, so whether it's used is the same whatever the card is,
        // and so is the action when it isn't; not only in the draws that put the card it really
        // is there (gap 25 (a)). Once used, the card is seen and the play decided on it.
        let mut nine = Card::parse_list("AS 2S 9S 7H 7D 3C 4C 6D").unwrap();
        nine[2].face_down = true;
        let mut eight = nine.clone();
        eight[2] = Card { face_down: true, ..Card::parse_list("8S").unwrap()[0] };
        let pile = |hand: &[Card]| -> Vec<Card> { standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect() };
        let strength = Use { key: "c_strength".into(), at: vec![(CardEffect::UpRank, vec![2])], ..Default::default() };
        let (mut uses_it, mut seen_after) = (0, 0);
        for jokers in [&["j_joker"][..], &["j_droll", "j_tribe"], &["j_fibonacci", "j_even_steven"], &["j_scholar", "j_walkie_talkie"]] {
            let b = sample_board(jokers);
            for (hands, discards, need) in [(4, 3, 600.0), (2, 1, 300.0), (1, 0, 150.0), (1, 0, 400.0), (3, 0, 5000.0)] {
                let decide = |hand: &[Card]| {
                    let (mut b, mut hand, deck) = (b.clone(), hand.to_vec(), pile(hand));
                    let uses = uses_on(&b, std::slice::from_ref(&strength), &hand);
                    let mut used = vec![false];
                    let act = decide_unseen(&mut b, &mut hand, &deck, &mut used, &mut vec![], &uses, hands, discards, 0.0, need, 8, &Rng::new(5));
                    (used[0], act, hand)
                };
                let (x, y) = (decide(&nine), decide(&eight));
                assert_eq!(x.0, y.0, "{jokers:?} {hands} {discards} {need}: used {} against {}", x.0, y.0);
                if x.0 {
                    uses_it += 1;
                    // the card it changed is seen, a 10♠ or a 9♠
                    assert!(!x.2[2].face_down && x.2[2].rank != y.2[2].rank);
                    seen_after += !same_step(&(vec![], x.1), &(vec![], y.1)) as usize;
                } else {
                    assert!(same_step(&(vec![], x.1.clone()), &(vec![], y.1.clone())), "{jokers:?} {hands} {discards} {need}: {:?} against {:?}", x.1, y.1);
                }
            }
        }
        // the decisions use it, and what it showed moves the play after it (decided again on the
        // card seen, not the draw's play)
        assert!(uses_it > 0 && seen_after > 0, "used {uses_it}, the play after it moved by the card {seen_after}");
    }

    #[test]
    fn a_place_effect_goes_back_to_its_places_while_its_card_is_face_down() {
        // Death held for a face-down left card (place 2) and a face-up right one (place 0): put on
        // the round's cards (`uses_on`), then back to places while the left one is face down, in
        // the order Death reads them (`Use::unplaced`)
        let mut hand = Card::parse_list("AS 2S 9S 7H 7D").unwrap();
        hand[2].face_down = true;
        let b = sample_board(&["j_joker"]);
        let death = Use { key: "c_death".into(), at: vec![(CardEffect::CopyLeftToRight, vec![2, 0])], ..Default::default() };
        let placed = uses_on(&b, std::slice::from_ref(&death), &hand).remove(0);
        assert!(placed.at.is_empty() && placed.placed.len() == 1);
        // the hand moved on: the 2♠ played, the cards one place to the left
        let moved: Vec<Card> = hand.iter().enumerate().filter(|&(i, _)| i != 1).map(|(_, c)| *c).collect();
        let back = placed.unplaced(&moved);
        assert_eq!(back.at, vec![(CardEffect::CopyLeftToRight, vec![1, 0])]);
        assert!(back.placed.is_empty());
        // seen: it stays on the cards (nothing to draw)
        let seen: Vec<Card> = moved.iter().map(|c| Card { face_down: false, ..*c }).collect();
        assert!(placed.unplaced(&seen).at.is_empty());
        // the right card played: Death can't be used (the game needs both selected), in a draw or not
        let gone: Vec<Card> = moved.iter().skip(1).copied().collect();
        let kept = placed.unplaced(&gone);
        assert!(kept.at.is_empty() && kept.placed.len() == 1);
        assert!(kept.apply(&b, &gone).is_none());
        assert!(placed.apply(&b, &moved).is_some());
    }

    #[test]
    fn the_oracles_futures_put_a_held_consumable_on_what_each_deals_there() {
        // The oracle's futures (`outcomes_after` with `RoundStart::hidden`) deal the face-down
        // card anew: a Strength held for its place goes on what each deals there once turned back
        // to places (`Use::unplaced`), so a 9♠ or an 8♠ meets the same rounds; left on the card it
        // really is, the rounds would tell them apart (gap 25 (a))
        let mut nine = Card::parse_list("AS 2S 9S 7H 7D 3C 4C 6D").unwrap();
        nine[2].face_down = true;
        let mut eight = nine.clone();
        eight[2] = Card { face_down: true, ..Card::parse_list("8S").unwrap()[0] };
        let pile = |hand: &[Card]| -> Vec<Card> { standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect() };
        let strength = Use { key: "c_strength".into(), at: vec![(CardEffect::UpRank, vec![2])], ..Default::default() };
        let b = sample_board(&["j_joker"]);
        let rounds = |hand: &[Card], back: bool| -> Vec<(u64, u64)> {
            let mut known = Hidden::new(hand, &[2], vec![2], false);
            known.stand = vec![hand[2]];
            let start = RoundStart { hand: hand.to_vec(), deck: pile(hand), hand_size: 8, hands: 2, discards: 1, target: 300.0, hidden: Some(std::sync::Arc::new(known)), ..Default::default() };
            let mut u = uses_on(&b, std::slice::from_ref(&strength), hand).remove(0);
            if back {
                u = u.unplaced(hand);
            }
            without_oracle(|| outcomes_after(&b, &start, &Move::Discard(vec![7]), 0..32, 9, &[u])).iter().map(|o| (o.won.to_bits(), o.total.to_bits())).collect()
        };
        assert_eq!(rounds(&nine, true), rounds(&eight, true));
        assert_ne!(rounds(&nine, false), rounds(&eight, false));
    }

    #[test]
    fn the_oracle_cant_see_a_face_down_card_either() {
        // The oracle (`set_oracle`) weighs the player's decision once, outside the draws, on
        // futures that draw the face-down card anew: never inside a draw, where it would see
        // that draw's card (gap 25 (a)). So a face-down 9♠ or 8♠ gets the same decision with
        // it on too, and at most one decision of the oracle's per decision with one in hand.
        let mut nine = Card::parse_list("AS 2S 9S 7H 7D 3C 4C 6D").unwrap();
        nine[2].face_down = true;
        let mut eight = nine.clone();
        eight[2] = Card { face_down: true, ..Card::parse_list("8S").unwrap()[0] };
        let pile = |hand: &[Card]| -> Vec<Card> { standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect() };
        let decisions = || ORACLE_DECISIONS.with(|x| x.get());
        set_oracle(8);
        let mut weighed = 0;
        for jokers in [&["j_joker"][..], &["j_droll", "j_tribe"]] {
            let b = sample_board(jokers);
            for (hands, discards, need) in [(4, 3, 600.0), (2, 1, 300.0)] {
                let mut decide = |hand: &[Card]| {
                    let (mut b, mut hand, deck) = (b.clone(), hand.to_vec(), pile(hand));
                    let before = decisions();
                    let act = decide_unseen(&mut b, &mut hand, &deck, &mut [], &mut vec![], &[], hands, discards, 0.0, need, 8, &Rng::new(5));
                    let n = decisions() - before;
                    assert!(n <= 1, "{jokers:?} {hands} {discards}: the oracle decided {n} times");
                    weighed += n;
                    (vec![], act)
                };
                let (x, y) = (decide(&nine), decide(&eight));
                assert!(same_step(&x, &y), "{jokers:?} {hands} {discards}: {:?} against {:?}", x.1, y.1);
            }
            // a win on the table whatever the card is (with the round's goals: without them the
            // policy decides even a win, `win_keeping_seals`): the oracle stays out, as on a
            // hand you see
            let (mut b, mut hand, deck) = (b.clone(), nine.clone(), pile(&nine));
            b.goals = Some(RoundGoals { no_lookahead: true, ..Default::default() });
            let before = decisions();
            decide_unseen(&mut b, &mut hand, &deck, &mut [], &mut vec![], &[], 4, 3, 0.0, 1.0, 8, &Rng::new(5));
            assert_eq!(decisions(), before, "{jokers:?}: the oracle weighed a sure win");
        }
        set_oracle(0);
        assert!(weighed > 0, "the oracle weighed none of the decisions");
    }

    #[test]
    fn a_consumable_on_a_face_down_card_changes_what_each_round_draws_there() {
        // the effect itself, done to whatever the cards are in each simulated round
        let c = |x: &str| Card::parse_list(x).unwrap()[0];
        let down = |x: &str| Card { face_down: true, ..c(x) };
        // Strength: one rank up from what it is (an Ace to a 2, as the game does), and seen (the
        // game flips it up to change it); a card it didn't go on stays face down
        assert_eq!(effect_on(&Board::empty(), &[down("AC"), down("9H")], CardEffect::UpRank, &[0]), vec![c("2C"), down("9H")]);
        // Death, the face-down card copied: both are seen
        assert_eq!(effect_on(&Board::empty(), &[c("4D"), down("KC")], CardEffect::CopyLeftToRight, &[0, 1]), vec![c("KC"), c("KC")]);
        // used first in a round: each round's draw changed there (The World on the face-down card)
        let hand = vec![c("KS"), down("QH")];
        let mut h = Hidden::new(&hand, &[1], vec![1], false);
        h.stand = vec![hand[1]];
        let deck: Vec<Card> = standard_deck().into_iter().filter(|x| !hand.iter().any(|y| y.same_kind(x))).collect();
        let start = RoundStart { hand, deck, hidden: Some(std::sync::Arc::new(h)), changes: vec![(CardEffect::Suit(Suit::Spades), vec![1])], ..Default::default() };
        for i in 0..20u64 {
            let x = deal_hidden(&Board::empty(), &start, &Rng::new(i)).unwrap().hand[1];
            assert!(!x.face_down && x.suit == Suit::Spades, "{x:?}");
        }
    }

    #[test]
    fn a_card_a_consumable_changes_takes_the_bosss_debuff_on_what_it_became() {
        // card.lua `Card:set_base`, `Card:set_ability` → blind.lua `Blind:debuff_card`; fails if a
        // changed card keeps the debuff it had
        use crate::model::Seal;
        let c = |x: &str| Card::parse_list(x).unwrap()[0];
        let under = |key: &str, cards: &str| {
            let mut b = Board::empty();
            b.blind.key = key.into();
            let mut h = Card::parse_list(cards).unwrap();
            b.debuff_cards(&mut h, &mut []);
            (b, h)
        };
        let debuffs = |h: &[Card]| h.iter().map(|c| c.debuff).collect::<Vec<_>>();
        // The Club: The Star turns two clubs into diamonds, which frees them; the club it
        // didn't go on stays debuffed
        let (club, h) = under("bl_club", "KC 9C 4C");
        assert_eq!(debuffs(&h), [true, true, true]);
        let star = effect_on(&club, &h, CardEffect::Suit(Suit::Diamonds), &[0, 1]);
        assert_eq!(debuffs(&star), [false, false, true]);
        // and The Moon turns a diamond into a club: debuffed now
        let (_, h2) = under("bl_club", "KD");
        assert!(effect_on(&club, &h2, CardEffect::Suit(Suit::Clubs), &[0])[0].debuff);
        // The Goad: The Lovers' Wild card is every suit, spades too
        let (goad, h) = under("bl_goad", "QH");
        assert!(!h[0].debuff && effect_on(&goad, &h, CardEffect::Enhance(Enhancement::Wild), &[0])[0].debuff);
        // The Plant: The Tower's Stone card is no face card; Strength makes a 10 a Jack
        let (plant, h) = under("bl_plant", "KS TH");
        assert_eq!(debuffs(&effect_on(&plant, &h, CardEffect::Enhance(Enhancement::Stone), &[0])), [false, false]);
        assert_eq!(debuffs(&effect_on(&plant, &h, CardEffect::UpRank, &[1])), [true, true]);
        // Death: the copy takes the copied card's (common_events.lua `copy_card`)
        let (_, h) = under("bl_club", "5H KC");
        assert_eq!(debuffs(&effect_on(&club, &h, CardEffect::CopyLeftToRight, &[0, 1])), [true, true]);
        // The Pillar: an enhancement set (The Empress, on a card already Mult too) makes a card
        // played this ante one no longer (card.lua `Card:set_ability` rebuilds `ability`); Death's
        // copy of a card played this ante is one too (common_events.lua `copy_card`)
        let mut pillar = Board::empty();
        pillar.blind.key = "bl_pillar".into();
        let mut h = Card::parse_list("KS:mult 5H").unwrap();
        h[0].played_this_ante = true;
        pillar.debuff_cards(&mut h, &mut []);
        assert_eq!(debuffs(&h), [true, false]);
        let freed = effect_on(&pillar, &h, CardEffect::Enhance(Enhancement::Mult), &[0]);
        assert!(!freed[0].debuff && !freed[0].played_this_ante);
        let mut h2 = vec![Card { played_this_ante: false, debuff: false, seal: Some(Seal::Red), ..h[0] }, h[0]];
        h2[1].played_this_ante = true;
        assert_eq!(debuffs(&effect_on(&pillar, &h2, CardEffect::CopyLeftToRight, &[0, 1])), [true, true]);
        // a held consumable on one of two K♠, the other played this ante: the one it names
        let mut two = Card::parse_list("KS KS").unwrap();
        two[0].played_this_ante = true;
        pillar.debuff_cards(&mut two, &mut []);
        let deja = Use { key: "c_deja_vu".into(), swap: vec![(two[1], Card { seal: Some(Seal::Red), ..two[1] })], ..Default::default() };
        let (_, after) = deja.apply(&pillar, &two).unwrap();
        assert_eq!((after[0].debuff, after[0].seal, after[1].debuff, after[1].seal), (true, None, false, Some(Seal::Red)));
        // a seal alone leaves the debuff as it was; a boss disabled debuffs nothing it changes
        let (_, h) = under("bl_club", "KC");
        assert!(effect_on(&club, &h, CardEffect::Seal(Seal::Red), &[0])[0].debuff);
        let mut off = club.clone();
        off.blind.disabled = true;
        assert!(!effect_on(&off, &h, CardEffect::Enhance(Enhancement::Wild), &[0])[0].debuff);
        // a held consumable the simulated player uses (`Use::apply`'s swap): The Star frees it
        let (_, h) = under("bl_club", "KC 2S");
        let star = Use { key: "c_star".into(), swap: vec![(c("KC"), c("KD"))], ..Default::default() };
        let (_, after) = star.apply(&club, &h).unwrap();
        assert_eq!((after[0].label(), after[0].debuff), ("K♦".to_string(), false));
        // used first on a face-down card: each round's draw changed there and debuffed by what
        // it became (The Moon under The Club)
        let mut hand = Card::parse_list("KS QH").unwrap();
        hand[1].face_down = true;
        let mut hd = Hidden::new(&hand, &[1], vec![1], false);
        hd.stand = vec![hand[1]];
        // the draw pile debuffed as the blind set it (blind.lua `Blind:set_blind`, as a save has it)
        let mut deck: Vec<Card> = standard_deck().into_iter().filter(|x| !hand.iter().any(|y| y.same_kind(x))).collect();
        club.debuff_cards(&mut [], &mut deck);
        let start = RoundStart { hand, deck, hidden: Some(std::sync::Arc::new(hd)), changes: vec![(CardEffect::Suit(Suit::Clubs), vec![1])], ..Default::default() };
        for i in 0..20u64 {
            let x = deal_hidden(&club, &start, &Rng::new(i)).unwrap().hand[1];
            assert!(x.suit == Suit::Clubs && x.debuff, "{x:?}");
        }
    }

    #[test]
    fn face_down_cards_are_drawn_anew_each_round_as_the_sorts_and_the_boss_allow() {
        // Run 1RVL49LQ's House hand, sorted by suit: K♠ ? ? 6♠ 5♠ 4♠ 3♥ 5♦ 2♦. Both face-down
        // cards are spades between 6♠ and K♠ (here Q♠ and 9♠), the higher one first in both
        // sorts.
        let mut hand = Card::parse_list("KS QS 9S 6S 5S 4S 3H 5D 2D").unwrap();
        hand[1].face_down = true;
        hand[2].face_down = true;
        let mut h = Hidden::new(&hand, &[1, 2], vec![1, 2], false);
        h.stand = vec![hand[1], hand[2]];
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).collect();
        let start = RoundStart { hand: hand.clone(), deck, hand_size: 9, hands: 3, target: 1e12, hidden: Some(std::sync::Arc::new(h)), ..Default::default() };
        let mut seen = std::collections::HashSet::new();
        for i in 0..200u64 {
            let rng = Rng::new(i);
            let s = deal_hidden(&Board::empty(), &start, &rng).unwrap();
            let (a, c) = (s.hand[1], s.hand[2]);
            assert!(a.face_down && c.face_down);
            for x in [a, c] {
                assert!(x.suit == Suit::Spades && (7..=12).contains(&x.rank.0), "{x:?}");
            }
            // the order between them kept in both sorts
            assert!(a.sort_nominal(false) >= c.sort_nominal(false) && a.sort_nominal(true) >= c.sort_nominal(true), "{a:?} {c:?}");
            // every card once: the hand and the deck still the 52
            assert_eq!(s.hand.len() + s.deck.len(), 52);
            // the same draw for the same round
            assert_eq!(deal_hidden(&Board::empty(), &start, &rng).unwrap().hand, s.hand);
            seen.insert((a.rank.0, c.rank.0));
        }
        // a fresh draw for each round: the pairs of the six spades from 7 to Q come up
        assert!(seen.len() >= 10, "{seen:?}");
        // The House's first hand, all eight face down: nothing bounds them but their order among
        // themselves, which every draw keeps in both sorts (the draw never falls back)
        let mut hand = Card::parse_list("AS KH QD 9C 7S 5H 4D 2C").unwrap();
        hand.iter_mut().for_each(|c| c.face_down = true);
        let all: Vec<usize> = (0..8).collect();
        let mut h = Hidden::new(&hand, &all, all.clone(), false);
        h.stand = hand.clone();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).collect();
        let place = h.place.clone();
        let start = RoundStart { hand: hand.clone(), deck, hidden: Some(std::sync::Arc::new(h)), ..Default::default() };
        for i in 0..200u64 {
            let d = deal_hidden(&Board::empty(), &start, &Rng::new(i)).unwrap().hand;
            for (a, b) in (0..8).flat_map(|a| (0..8).map(move |b| (a, b))) {
                for (s, by_suit) in [false, true].into_iter().enumerate() {
                    if place[a][s] < place[b][s] {
                        assert!(d[a].sort_nominal(by_suit) >= d[b].sort_nominal(by_suit), "round {i}: {:?} {:?}", d[a], d[b]);
                    }
                }
            }
        }
        // The Mark turns down only face cards: the face-down card sorts below 8♠ by suit and
        // below A♠ by rank, so it's a J, Q or K of hearts, clubs or diamonds
        let mut hand = Card::parse_list("AS 9S 8S KH").unwrap();
        hand[3].face_down = true;
        let mut h = Hidden::new(&hand, &[3], vec![3], true);
        h.stand = vec![hand[3]];
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).collect();
        let start = RoundStart { hand, deck, hidden: Some(std::sync::Arc::new(h)), ..Default::default() };
        for i in 0..50u64 {
            let c = deal_hidden(&Board::empty(), &start, &Rng::new(i)).unwrap().hand[3];
            assert!((11..=13).contains(&c.rank.0) && c.suit != Suit::Spades, "{c:?}");
        }
    }

    /// `Hidden::draw` as it was written before each pool card's sort values and order window were
    /// worked out once (2026-11-09): the plain form the draw must pick exactly as
    fn plain_draw(h: &Hidden, live: &[bool], pool: &[Card], rng: &mut Rng) -> Vec<usize> {
        type Ok<'a> = dyn Fn(usize, &Card, &[Option<Card>]) -> bool + 'a;
        let in_order = |k: usize, c: &Card, at: &[Option<Card>]| {
            (0..2).all(|s| {
                let x = c.sort_nominal(s == 1);
                at.iter().enumerate().all(|(o, d)| match d {
                    Some(d) if o != k => {
                        let y = d.sort_nominal(s == 1);
                        if h.place[o][s] < h.place[k][s] { y >= x } else { x >= y }
                    }
                    _ => true,
                })
            })
        };
        let mut seq: Vec<usize> = (0..h.pos.len()).filter(|&k| live[k]).collect();
        seq.sort_by_key(|&k| h.place[k][0]);
        for level in 0..4 {
            if level == 1 && !h.face_only {
                continue;
            }
            let ok = |k: usize, c: &Card, at: &[Option<Card>]| match level {
                0 => h.fits(k, c) && in_order(k, c, at) && h.boss_allows(c),
                1 => h.fits(k, c) && in_order(k, c, at),
                2 => h.fits(k, c),
                _ => true,
            };
            let mut at: Vec<Option<Card>> = vec![None; h.pos.len()];
            let mut pick = vec![usize::MAX; h.pos.len()];
            let mut used = vec![false; pool.len()];
            let mut budget = HIDDEN_TRIES;
            #[allow(clippy::too_many_arguments)]
            fn dfs(i: usize, seq: &[usize], pool: &[Card], ok: &Ok, at: &mut [Option<Card>], pick: &mut [usize], used: &mut [bool], budget: &mut usize, rng: &mut Rng) -> bool {
                let Some(&k) = seq.get(i) else { return true };
                let mut cands: Vec<usize> = (0..pool.len()).filter(|&j| !used[j] && ok(k, &pool[j], at)).collect();
                shuffle(&mut cands, rng);
                let mut tried: Vec<Card> = vec![];
                for j in cands {
                    if *budget == 0 {
                        return false;
                    }
                    if tried.iter().any(|t| t.order_eq(&pool[j])) {
                        continue;
                    }
                    tried.push(pool[j]);
                    *budget -= 1;
                    (used[j], at[k], pick[k]) = (true, Some(pool[j]), j);
                    let open = seq[i + 1..].iter().all(|&r| (0..pool.len()).any(|q| !used[q] && ok(r, &pool[q], at)));
                    if open && dfs(i + 1, seq, pool, ok, at, pick, used, budget, rng) {
                        return true;
                    }
                    (used[j], at[k]) = (false, None);
                }
                false
            }
            if !dfs(0, &seq, pool, &ok, &mut at, &mut pick, &mut used, &mut budget, rng) {
                continue;
            }
            for _ in 0..HIDDEN_SWEEPS {
                for &k in &seq {
                    let cur = pick[k];
                    let cands: Vec<usize> = (0..pool.len()).filter(|&j| (j == cur || !used[j]) && ok(k, &pool[j], &at)).collect();
                    let j = cands[rng.below(cands.len())];
                    (used[cur], used[j], pick[k], at[k]) = (false, true, j, Some(pool[j]));
                }
            }
            return pick;
        }
        unreachable!()
    }

    #[test]
    fn the_draw_of_face_down_cards_picks_as_its_plain_form_does() {
        // `Hidden::draw` keeps the pool cards each face-down card could be as sets: the same cards
        // drawn, and the same rolls taken, as its plain form (`plain_draw`), on random hands of 4
        // to 14 cards and of 26 to 32, from decks of up to 416 (in either sort or as dealt), some
        // or all face down, some redrawn only in part, under a boss that turns down only face
        // cards or not, and where nothing fits a bound or the order among themselves (each
        // fallback level)
        let mut rng = Rng::new(17);
        let mut cases = 0;
        // how many draws came out at each fallback level (`Hidden::fell_back`)
        let mut levels = [0; 4];
        for t in 0..444 {
            let mut deck = standard_deck();
            // a deck of two, four or eight copies of each card, past 64, 128 and 256 cards to draw from
            for _ in 0..match t { 0..400 => 0, 400..440 => t % 3, _ => 3 } {
                deck.extend(deck.clone());
            }
            shuffle(&mut deck, &mut rng);
            let n = if t < 400 { 4 + t % 11 } else { 26 + t % 7 };
            let mut hand: Vec<Card> = deck[..n].to_vec();
            match t % 3 {
                0 => hand.sort_by(|a, b| b.sort_nominal(false).total_cmp(&a.sort_nominal(false))),
                1 => hand.sort_by(|a, b| b.sort_nominal(true).total_cmp(&a.sort_nominal(true))),
                _ => {}
            }
            let slots: Vec<usize> = (0..n).filter(|_| t % 9 == 0 || rng.below(2) == 0).collect();
            if slots.is_empty() {
                continue;
            }
            for &s in &slots {
                hand[s].face_down = true;
            }
            let mut h = Hidden::new(&hand, &slots, slots.clone(), t % 4 == 0);
            if t % 7 == 0 {
                h.bounds[0] = [(100.0, 101.0), (100.0, 101.0)];
            }
            if t % 5 == 0 && slots.len() > 2 {
                h.place.swap(0, slots.len() - 1);
            }
            let live: Vec<bool> = slots.iter().map(|_| t % 6 != 0 || rng.below(3) != 0).collect();
            if !live.contains(&true) {
                continue;
            }
            // the pool as `Hidden::deal` makes it: the pile and the cards redrawn, in a fixed order
            let mut pool: Vec<Card> = deck[n..].to_vec();
            pool.extend(slots.iter().zip(&live).filter(|(_, l)| **l).map(|(&s, _)| Card { face_down: false, ..hand[s] }));
            pool.sort_by(Card::order_cmp);
            let seed = rng.next_u64();
            let (mut a, mut b) = (Rng::new(seed), Rng::new(seed));
            assert_eq!(h.draw(&live, &pool, &mut a), plain_draw(&h, &live, &pool, &mut b), "case {t}");
            assert_eq!(a.next_u64(), b.next_u64(), "case {t}: the rolls taken");
            levels[h.fell_back.load(std::sync::atomic::Ordering::Relaxed) as usize] += 1;
            cases += 1;
        }
        assert!(cases > 300, "{cases}");
        assert!(levels.iter().all(|&n| n >= 3), "draws at each fallback level: {levels:?}");
    }

    #[test]
    fn the_hook_takes_two_held_cards_before_the_hand_scores() {
        // blind.lua `Blind:press_play`: once the played cards leave the hand, 2 held cards are
        // discarded, before scoring, so held Steel cards count two fewer
        let hand = Card::parse_list("AS KH:steel KD:steel KC:steel KS:steel QH:steel QD:steel QC:steel").unwrap();
        let start = RoundStart { hand: hand.clone(), deck: standard_deck(), hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e12, fresh: false, ..Default::default() };
        let first = |key: &str| {
            let mut b = Board::empty();
            b.blind.key = key.into();
            outcomes_after(&b, &start, &Move::Play(vec![0]), 0..8, 3, &[]).iter().map(|o| o.total).collect::<Vec<_>>()
        };
        // High Card: 5 + 11 Chips, ×1.5 a held Steel card, floored
        let plain = first("bl_small");
        assert!(plain.iter().all(|&s| s == (16.0 * 1.5f64.powi(7)).floor()), "{plain:?}");
        let hook = first("bl_hook");
        assert!(hook.iter().all(|&s| s == (16.0 * 1.5f64.powi(5)).floor()), "{hook:?}");
        // disabled (Chicot, Luchador): held as they are
        let mut b = Board::empty();
        b.blind.key = "bl_hook".into();
        b.blind.disabled = true;
        assert_eq!(outcomes_after(&b, &start, &Move::Play(vec![0]), 0..8, 3, &[]).iter().map(|o| o.total).collect::<Vec<_>>(), plain);
    }

    #[test]
    fn under_the_hook_a_copys_order_is_set_before_the_discard() {
        // Blueprint, Baron (x1.5 a King held), Shoot the Moon (+13 a Queen held); a Pair of 2s
        // played, a King, two Queens and a 3 held. Before Play, Blueprint copying Shoot the Moon
        // scores most (54 x 1.5 against 28 x 2.25, and on The Hook's discard averaged no
        // less); where The Hook then takes both Queens, the order chosen on what's left would
        // copy Baron, reading which cards it took. The order is set before pressing Play (the
        // discard comes right after, queued ahead of the scoring, blind.lua `Blind:press_play`;
        // moving jokers in between not modelled): the simulated round scores every discard on
        // the order set before it (gap 37's review, R3). Fails while the order is chosen after
        // the discard.
        let mut b = Board::empty();
        b.jokers = ["j_blueprint", "j_baron", "j_shoot_the_moon"].iter().map(|k| crate::engine::Joker::from_key(k, crate::data::GameData::bundled()).unwrap()).collect();
        b.blind.key = "bl_hook".into();
        let played = Card::parse_list("2S 2H").unwrap();
        let held0 = Card::parse_list("KC QC QD 3S").unwrap();
        let pre = score::joker_order_before_press(&b, &played, &held0);
        assert_eq!(pre, Some(vec![1, 0, 2]));
        let mut after = std::collections::BTreeSet::new();
        for seed in 0..48u64 {
            let (mut bb, mut held, rng, mut money) = (b.clone(), held0.clone(), Rng::new(seed), 0.0);
            let o = pressed_and_scored(&mut bb, &played, &mut held, &rng, &mut rng.clone(), &mut money);
            assert_eq!(held.len(), 2);
            assert_eq!(o.joker_order, pre, "seed {seed}: held {held:?}");
            after.insert(score::score_pressed(&bb, &played, &held, &mut Unlucky, false).joker_order);
        }
        assert!(after.len() > 1, "{after:?}");
    }

    #[test]
    fn under_the_hook_the_discard_meets_the_jokers_as_set_for_the_play() {
        // Blueprint resting on Mail-In Rebate (Kings, $5 each discarded), Golden Ticket ($4 a
        // Gold card scored), Bull (+2 chips a dollar, $5 in debt); two Gold 2s played, a King
        // and two low cards held. Before Play, Blueprint set on Golden Ticket earns $8 scored
        // (Bull's chips on it, more than a copy of Bull) against the Mail-In copy's $5 on the 2
        // in 3 discards that take the King: set there for the play. The Hook's discard comes with the jokers as set, so the King
        // it takes pays Mail-In's $5 alone, as Best play counts it (`pressed` on the order), not
        // the resting copy's $5 more on top of the Ticket's copy (gap 37's outside review,
        // 2026-12-17)
        let mut b = Board::empty();
        b.jokers = ["j_blueprint", "j_mail", "j_ticket", "j_bull"].iter().map(|k| crate::engine::Joker::from_key(k, crate::data::GameData::bundled()).unwrap()).collect();
        b.blind.key = "bl_hook".into();
        b.mail_rank = Some(13);
        b.dollars = -5.0;
        let played = Card::parse_list("2S:gold 2H:gold").unwrap();
        let held0 = Card::parse_list("KC 4D 5D").unwrap();
        let pre = score::joker_order_before_press(&b, &played, &held0);
        assert_eq!(pre, Some(vec![1, 0, 2, 3]));
        let mut took_king = 0;
        for seed in 0..24u64 {
            let (mut bb, mut held, rng, mut money) = (b.clone(), held0.clone(), Rng::new(seed), 0.0);
            let o = pressed_and_scored(&mut bb, &played, &mut held, &rng, &mut rng.clone(), &mut money);
            assert_eq!(o.joker_order, pre);
            assert_eq!(bb.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_blueprint", "j_mail", "j_ticket", "j_bull"]);
            let king_gone = !held.iter().any(|c| c.rank.0 == 13);
            took_king += usize::from(king_gone);
            assert_eq!(money, if king_gone { 5.0 } else { 0.0 }, "seed {seed}: held {held:?}");
        }
        assert!(took_king > 0);
        // with Ramen at its last ×0.01 at the right end, eaten by the discard: the jokers left
        // back in their places, the order set for the play scored without it
        let mut ramen = crate::engine::Joker::from_key("j_ramen", crate::data::GameData::bundled()).unwrap();
        ramen.x_mult = 1.01;
        b.jokers.push(ramen);
        let pre = score::joker_order_before_press(&b, &played, &held0);
        assert_eq!(pre, Some(vec![1, 0, 2, 3, 4]));
        let (mut bb, mut held, rng, mut money) = (b.clone(), held0.clone(), Rng::new(0), 0.0);
        let o = pressed_and_scored(&mut bb, &played, &mut held, &rng, &mut rng.clone(), &mut money);
        assert_eq!(bb.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_blueprint", "j_mail", "j_ticket", "j_bull"]);
        assert_eq!(o.joker_order, Some(vec![1, 0, 2, 3]));
    }

    #[test]
    fn under_the_hook_a_play_is_chosen_by_its_average_and_wins_surely_by_its_worst() {
        // gap 15: Baron (×1.5 a King held), a Steel King. Played, the Kings score once; held, the
        // Hook takes 2 of the 6 cards held, so they stay most of the time: the player holds them.
        // With every pair against you (the old floor) holding them looked worth nothing
        let mut b = crate::bench::sample_board(&["j_baron"]);
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("7S 7C KH KD:steel 2H 3D 4C 5S").unwrap();
        let p = best_play(&b, &hand).unwrap();
        let played: Vec<String> = p.cards.iter().map(|&i| hand[i].label()).collect();
        assert!(!played.iter().any(|c| c.starts_with('K')), "{played:?} {} {}", p.floor, p.sure);
        assert!(p.sure < p.floor, "{} {}", p.sure, p.floor);
        // and the Kings add while held, so they're never thrown away
        let kings: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].rank.0 == 13).collect();
        let held = held_value(&b, &Scorer::of(&b), &hand, &p.cards, &standard_deck());
        assert!(kings.iter().all(|k| held.contains(k)), "{held:?}");
        // but a round it can win surely now it wins surely: the last hand, 78 to go, where the
        // Pair of 7s wins only when The Hook spares the Steel King (10 pairs of 15)
        assert!(p.surest >= 78.0 && p.sure < 78.0, "{} {}", p.surest, p.sure);
        let Action::Play(idx, _) = decide(&b, &hand, &[], 1, 0, 78.0, 8) else { panic!("discarded") };
        let played: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
        let held: Vec<Card> = (0..hand.len()).filter(|i| !idx.contains(i)).map(|i| hand[i]).collect();
        let o = score::score(&b, &played, &held, &mut Unlucky, false);
        assert!(o.sure >= 78.0, "{:?} surely {}", played.iter().map(Card::label).collect::<Vec<_>>(), o.sure);
    }

    #[test]
    fn under_the_hook_a_held_card_counts_where_the_step_takes_its_place_and_a_copys_order_moves() {
        // Blueprint, Baron, Shoot the Moon; a Pair of 2s played, K K Q held, a 3 left in the
        // pile; The Hook takes 2 of the 3. Held as they are, Blueprint is set before Play to copy
        // Baron: 112 on average over the three sets. With a King thrown for the 3, it's set to
        // copy Shoot the Moon: 154, the most (392) where the step takes the 3 and the other
        // King, a set that takes the King's place. Counted only on the set that spares it
        // (63 to 28), the Kings looked worth holding. Fails while a set that takes a card's
        // place is left out where the order set before Play moves with it
        let mut b = sample_board(&["j_blueprint", "j_baron", "j_shoot_the_moon"]);
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("2S 2H KH KD QS").unwrap();
        let pile = Card::parse_list("3C").unwrap();
        let (played, held) = (&hand[..2], &hand[2..]);
        // the engine's own average over The Hook's sets (`score::score`)
        let avg = |h: &[Card]| score::score(&b, played, h, &mut Unlucky, false).score;
        let thrown = Card::parse_list("KD QS 3C").unwrap();
        assert_eq!((avg(held), avg(&thrown)), (112.0, 154.0));
        assert_eq!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile), [4]);
        // with no copy joker the order never moves: both Kings and the Queen still held
        let mut b = sample_board(&["j_baron", "j_shoot_the_moon"]);
        b.blind.key = "bl_hook".into();
        assert_eq!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile), [2, 3, 4]);
    }

    #[test]
    fn under_the_hook_a_held_card_is_measured_against_a_card_drawn() {
        let pile = |hand: &[Card]| -> Vec<Card> { standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect() };
        // The Hook takes 2 of the cards held: a plain card beside a Steel King isn't worth
        // holding (left out instead, it would be, as a card the Hook might take in the King's
        // place), the King is
        let mut b = sample_board(&[]);
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("7S 7C KD:steel 2H 3D 4C 9S JH").unwrap();
        assert_eq!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile(&hand)), [2]);
        // and with a ×Mult that isn't a short binary fraction, a plain card that adds no more
        // than a card drawn still isn't (a tie compared as differences, not sums)
        for x in [1.1, 1.3, 1.7, 1.97] {
            let mut b = sample_board(&["j_constellation"]);
            b.jokers[0].x_mult = x;
            b.blind.key = "bl_hook".into();
            assert_eq!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile(&hand)), [2], "×{x}");
        }
        // Raised Fist reads the lowest card held: with 3 held and 2 taken, the one that stays is
        // the one it reads, so the 9 and the King, above a card drawn on average, are worth
        // holding and the 2 isn't (against a card that adds nothing, all three would be).
        // Without The Hook none is (left out, the 2 lets the Fist read the 9)
        let mut b = sample_board(&["j_raised_fist"]);
        let hand = Card::parse_list("7S 7C 2H 9C KS").unwrap();
        assert!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile(&hand)).is_empty());
        b.blind.key = "bl_hook".into();
        assert_eq!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile(&hand)), [3, 4]);
        // with Baron and only two Kings held, the Hook takes both before the hand scores
        let mut b = sample_board(&["j_baron"]);
        b.blind.key = "bl_hook".into();
        let hand = Card::parse_list("7S 7C KD KH").unwrap();
        assert!(held_value(&b, &Scorer::of(&b), &hand, &[0, 1], &pile(&hand)).is_empty());
    }

    /// The plays made from a hand's ranks and suits are those trying every subset leaves
    #[test]
    fn plays_that_could_score_are_those_the_filter_leaves() {
        let mut rng = Rng::new(0x6d61_736b);
        let mut out = vec![];
        for round in 0..20_000 {
            let mut at = |n: usize| rng.below(n);
            let (n, ranks, odd) = (1 + at(11), 1 + at(13), at(3));
            let hand: Vec<Card> = (0..n)
                .map(|_| Card {
                    enhancement: if odd > 0 { [None, None, Some(Enhancement::Wild), Some(Enhancement::Stone), Some(Enhancement::Glass)][at(5)] } else { None },
                    debuff: at(9) == 0,
                    ..Card::new(crate::model::Rank((2 + (at(ranks) + round % 5) % 13) as u8), Suit::ALL[at(1 + odd)])
                })
                .collect();
            let flags = hand::RuleFlags { smeared: at(3) == 0, ..Default::default() };
            let hm = HandMasks::of(&hand, n, flags);
            let part = if at(2) == 0 { first_cards(n) } else { at(1 << n) as u32 };
            let also = [None, None, Some(4)][at(3)];
            assert!(hm.all_could_score(part, flags, also, &mut out));
            let every = (1..1u32 << n).filter(|&m| m & !part == 0 && m.count_ones() <= 5 && (hm.could_all_score(m, flags) || also == Some(m.count_ones() as usize)));
            assert_eq!(out, every.collect::<Vec<u32>>(), "{hand:?} {part:b}");
        }
    }

    #[test]
    fn the_hook_plays_in_every_hand_of_the_round_and_leaves_its_draws_alone() {
        let hook = |b: &mut Board| b.blind.key = "bl_hook".into();
        // the rest of the round (`sim_round`) too: Four of a Kind played, the Queens held are
        // Steel, and the Hook takes at least one of them every time (2 of AS QH QD QC)
        let hand = Card::parse_list("KH KD KC KS AS QH:steel QD:steel QC:steel").unwrap();
        let start = RoundStart { hand, deck: vec![], hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e12, fresh: false, ..Default::default() };
        for seed in 0..8 {
            let plain = sim_round(&Board::empty(), &start, &mut Rng::new(seed));
            let mut b = Board::empty();
            hook(&mut b);
            let hooked = sim_round(&b, &start, &mut Rng::new(seed));
            assert_eq!(plain.plays[0].0, hooked.plays[0].0, "the same hand played");
            assert!(hooked.total < plain.total, "seed {seed}: {} vs {}", hooked.total, plain.total);
        }
        // Burnt Joker doesn't level the Hook's discard on the way (a High Card of 16, not 42)
        let mut b = crate::bench::sample_board(&["j_burnt"]);
        hook(&mut b);
        let start = RoundStart { hand: Card::parse_list("AS KH QD JC 9S 7H 5D 3C").unwrap(), deck: standard_deck(), hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e12, fresh: false, ..Default::default() };
        assert!(outcomes_after(&b, &start, &Move::Play(vec![0]), 0..8, 3, &[]).iter().all(|o| o.total == 16.0));
        // what goes depends on the cards, not on how they sit; a move holding one more card that
        // stays loses the same two; and over many rounds every card goes about as often
        let mut b = Board::empty();
        hook(&mut b);
        let held = Card::parse_list("AS KH QD JC 9S 7H 5D").unwrap();
        let taken = |cards: &[Card], seed: u64| {
            let mut left = cards.to_vec();
            let _ = boss_takes_held(&mut b.clone(), &mut left, &Rng::new(seed));
            let mut gone: Vec<String> = cards.iter().filter(|c| !left.contains(c)).map(Card::label).collect();
            gone.sort();
            gone
        };
        let mut count = std::collections::HashMap::new();
        for seed in 0..2000 {
            let gone = taken(&held, seed);
            assert_eq!(gone.len(), 2);
            assert_eq!(gone, taken(&held.iter().rev().copied().collect::<Vec<_>>(), seed));
            let fewer: Vec<Card> = held.iter().filter(|c| gone.contains(&c.label()) || c.label() != held[6].label()).copied().collect();
            if fewer.len() == 6 {
                assert_eq!(taken(&fewer, seed), gone, "seed {seed}");
            }
            for g in gone {
                *count.entry(g).or_insert(0) += 1;
            }
        }
        // 2 of 7: each card about 571 times in 2000
        assert!(count.values().all(|&n| (480..=660).contains(&n)), "{count:?}");
    }

    const RULE_BOARDS: &[&[&str]] = &[&["j_joker"], &["j_four_fingers"], &["j_shortcut"], &["j_smeared"], &["j_four_fingers", "j_shortcut", "j_smeared"]];

    #[test]
    fn the_plays_a_hands_structure_gives_are_every_play_whose_cards_all_score() {
        // against every subset, on hands small enough to try them all, with the rules that
        // change what scores
        let mut rng = Rng::new(20);
        let mut checked = 0;
        for keys in RULE_BOARDS {
            let f = sample_board(keys).rule_flags();
            for _ in 0..60 {
                let n = 5 + rng.below(8);
                let hand = random_hand(&mut rng, n);
                let given: std::collections::HashSet<u64> = scoring_plays(&hand, f).into_iter().collect();
                for m in 1u64..(1 << n) {
                    if m.count_ones() > 5 {
                        continue;
                    }
                    let played: Vec<Card> = mask_cards(m).iter().map(|&i| hand[i]).collect();
                    if hand::detect(&played, f).scoring_len() == played.len() {
                        assert!(given.contains(&m), "{keys:?}: {} missing from {}", labels(&played), labels(&hand));
                        checked += 1;
                    }
                }
            }
        }
        assert!(checked > 10_000, "{checked}");
    }

    #[test]
    fn a_big_hands_moves_come_from_every_card() {
        // 40 cards, the five 8s (two 8♠: Five of a Kind, the best play) last, at bits 34-38,
        // behind 24 higher cards and 9 Stone cards, where the first-12 cut never looked: it leads the plays, the best few of
        // each kind are in, and a discard keeps it, throwing the lowest cards outside it
        let mut text = vec![];
        for r in ["A", "K", "Q", "J", "T", "9"] {
            for s in ["S", "H", "D", "C"] {
                text.push(format!("{r}{s}"));
            }
        }
        text.extend(std::iter::repeat_n("AS:stone".to_string(), 9));
        text.extend(["7S", "8S", "8H", "8C", "8D", "8S", "3H"].map(String::from));
        let hand = Card::parse_list(&text.join(" ")).unwrap();
        assert_eq!(hand.len(), 40);
        let b = sample_board(&["j_joker"]);
        let moves = big_hand_moves(&b, std::slice::from_ref(&hand), &standard_deck(), 3, &[]);
        let plays: Vec<&Vec<usize>> = moves.iter().filter_map(|m| if let Move::Play(v) = m { Some(v) } else { None }).collect();
        assert!(plays.len() <= BIG_HAND_PLAYS);
        let mut eights: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].rank.0 == 8).collect();
        let mut best = plays[0].clone();
        best.sort();
        assert_eq!(best, eights, "the best play");
        let kinds: std::collections::HashSet<HandType> = plays.iter().map(|v| hand::detect(&v.iter().map(|&i| hand[i]).collect::<Vec<_>>(), b.rule_flags()).hand).collect();
        assert!(kinds.len() >= 6, "{kinds:?}");
        // keeping the five 8s, the 5 lowest outside them: 3♥ 7♠ and three 9s
        eights.sort();
        let lowest = |v: &Vec<usize>| v.len() == 5 && v.iter().all(|i| !eights.contains(i)) && v.iter().filter(|&&i| hand[i].rank.0 < 8).count() == 2;
        assert!(moves.iter().any(|m| matches!(m, Move::Discard(v) if lowest(v))), "{moves:?}");
    }

    #[test]
    fn a_big_hands_moves_read_its_face_down_cards_as_drawn_not_as_their_stand_ins() {
        // 14 cards (Juggle Tags), a face-down 9♠ or 8♠ the sorts can't tell apart (between K♠ and
        // 7♠ by suit, between the Q and the 7s by rank), the other in the pile: the moves come
        // from the draws, so they're the same either way, and some hold that card (gap 25 (c))
        let mut nine = Card::parse_list("AS KS 9S 7S 2S AH KH QH 7H 7D 6D 5C 4C 3C").unwrap();
        nine[2].face_down = true;
        let mut eight = nine.clone();
        eight[2] = Card { face_down: true, ..Card::parse_list("8S").unwrap()[0] };
        let b = sample_board(&["j_joker"]);
        let start = |hand: &[Card], slots: &[usize]| {
            let mut h = Hidden::new(hand, slots, slots.to_vec(), false);
            h.stand = slots.iter().map(|&i| hand[i]).collect();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).collect();
            RoundStart { hand: hand.to_vec(), deck, hand_size: hand.len() as i64, hands: 4, discards: 3, target: 5000.0, hidden: Some(std::sync::Arc::new(h)), ..Default::default() }
        };
        let moves = |hand: &[Card], slots: &[usize]| {
            let s = start(hand, slots);
            big_hand_moves(&b, &hidden_hands(&b, &s, 42, BIG_HAND_RANK_DRAWS), &s.deck, s.discards, &[])
        };
        let (x, y) = (moves(&nine, &[2]), moves(&eight, &[2]));
        assert_eq!(x, y);
        assert!(x.iter().any(|m| matches!(m, Move::Play(v) if v.contains(&2))));
        assert!(x.iter().any(|m| matches!(m, Move::Discard(v) if v.contains(&2))));
        // reading the cards as they are (the old way, a stand-in read as real) told them apart
        assert_ne!(big_hand_moves(&b, std::slice::from_ref(&nine), &[], 3, &[]), big_hand_moves(&b, std::slice::from_ref(&eight), &[], 3, &[]));
        // The House with 14 cards, all face down: moves from the draws over every card, the two
        // lowest by the rank sort too (no cut to the 12 highest), plays and discards
        let mut all = nine.clone();
        all.iter_mut().for_each(|c| c.face_down = true);
        let slots: Vec<usize> = (0..all.len()).collect();
        let m = moves(&all, &slots);
        assert!(m.iter().filter(|m| matches!(m, Move::Play(_))).count() > 20, "{m:?}");
        for i in 0..all.len() {
            assert!(m.iter().any(|m| matches!(m, Move::Play(v) if v.contains(&i))), "card {i} in no play");
            assert!(m.iter().any(|m| matches!(m, Move::Discard(v) if v.contains(&i))), "card {i} in no discard");
        }
    }

    #[test]
    fn the_simulated_player_burns_discards_only_when_the_board_scores_more_without_them() {
        // On pace with a Pair, so without a reason to discard the player plays it. With
        // Mystic Summit the best play scores more with no discards left: discard first.
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 3D 2C").unwrap();
        // no card of a rank in hand left to draw: no Three of a Kind or Two Pair to dig for
        // while on pace
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank)).collect();
        let act = |keys: &[&str]| {
            let mut b = sample_board(keys);
            b.discards_left = 2;
            b.hands_left = 3;
            let pair = best_play(&b, &hand).unwrap().floor;
            decide(&b, &hand, &deck, 3, 2, pair * 2.0, 8)
        };
        assert!(matches!(act(&["j_mystic_summit"]), Action::Discard(_)), "Mystic Summit: burn first");
        assert!(matches!(act(&["j_joker"]), Action::Play(..)), "a plain joker: play the Pair");
    }

    #[test]
    fn the_last_hand_digs_for_what_reaches_the_score_needed() {
        // One hand left with 3 discards, 316 needed, no jokers (the bench's plain_1h3d). Four
        // clubs make a flush that scores 288-320 by the club drawn (a 9 or higher reaches it, 3
        // of the 9 clubs left), so most complete short;
        // A K Q J make a straight of 324 with any 10. In points the flush's plan scores more, but
        // only the straight surely reaches: the last hand weighs reaching it.
        let hand = Card::parse_list("KC JS 2H AC 8H KS QC 4C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.contains(c)).collect();
        let b = sample_board(&[]);
        let thrown = |reach: bool| match decide_cards_with(&b, &hand, &deck, 1, 3, 316.0, 8, true, None, reach) {
            Action::Discard(v) => v,
            a => panic!("{a:?}"),
        };
        let keeps_straight = |v: &[usize]| [1, 3, 6].iter().all(|i| !v.contains(i)) && !(v.contains(&0) && v.contains(&5));
        assert!(keeps_straight(&thrown(true)), "{:?}", thrown(true));
        assert!(!keeps_straight(&thrown(false)), "in points it digs for the flush: {:?}", thrown(false));
    }

    #[test]
    fn playing_now_on_the_last_hand_counts_its_rolls_that_reach() {
        // Misprint's Mult is rolled: a Pair of Aces reaches a score between its floor and its
        // top on some rolls only, so playing it now is worth that share of the score needed;
        // with no roll asked, all or nothing
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 3D 2C").unwrap();
        let b = sample_board(&["j_misprint"]);
        let play = [0, 1];
        let played: Vec<Card> = play.iter().map(|&i| hand[i]).collect();
        let held: Vec<Card> = hand[2..].to_vec();
        let floor = score::score(&b, &played, &held, &mut Unlucky, false).score;
        let top = score::score(&b, &played, &held, &mut crate::engine::Lucky, false).score;
        let need = (floor + top) / 2.0;
        let v = play_reach(&b, &Scorer::of(&b), &played, &held, need, false, None, 0).played(Some(need));
        assert!(v > 0.0 && v < need, "{floor} {top} {v}");
        let plain = sample_board(&["j_joker"]);
        let x = score::score(&plain, &played, &held, &mut Unlucky, false).score;
        assert_eq!(play_reach(&plain, &Scorer::of(&plain), &played, &held, x, false, None, 0).played(Some(x)), x);
        assert_eq!(play_reach(&plain, &Scorer::of(&plain), &played, &held, x + 1.0, false, None, 0).played(Some(x + 1.0)), 0.0);
        // The Hook takes 2 of the cards held, two of them Steel: its average over the sets it could
        // take reaches the average, but the play doesn't surely
        let mut hook = sample_board(&["j_joker"]);
        hook.blind.key = "bl_hook".into();
        let held = Card::parse_list("KD:steel 9C:steel 7S 5H 3D 2C").unwrap();
        let o = score::score(&hook, &played, &held, &mut Unlucky, false);
        assert!(o.sure < o.score, "{} {}", o.sure, o.score);
        let v = play_reach(&hook, &Scorer::of(&hook), &played, &held, o.score, false, None, 0);
        assert_eq!((v.sure, v.rest), (0.0, o.score));
        assert_eq!(play_reach(&hook, &Scorer::of(&hook), &played, &held, o.sure, false, None, 0).sure, 1.0);
    }

    #[test]
    fn on_the_last_hand_a_dig_leaves_its_share_of_draws_that_reach() {
        // A last hand the bench's enhanced_1h3d played (round 861 of seed 42): three 3s score
        // 2871 of the 2976 needed with the Steel Queen held, and reach it only when the other
        // Steel card (the Jack) is drawn beside them. A dig that keeps them leaves a hand that
        // reaches on few draws. By its average over 4 draws it read as sure to, so every such dig
        // was worth the whole score needed and the player threw all else, the King of its Full
        // House with it
        let mut deck = standard_deck();
        for t in ["3S:bonus", "3H:bonus:goldseal", "3C:bonus", "3D:bonus", "KH:glass", "7C:glass", "9D:glass", "QS:steel", "JD:steel", "5H:mult", "TC:mult", "8D:goldseal", "AS:blue"] {
            let c = Card::parse(t).unwrap();
            *deck.iter_mut().find(|d| d.rank == c.rank && d.suit == c.suit).unwrap() = c;
        }
        deck.extend(Card::parse_list("3H 3C").unwrap());
        let hand = Card::parse_list("TC:mult 3D:bonus 3C:bonus KS 2D 3C 4S QS:steel").unwrap();
        for c in &hand {
            let i = deck.iter().position(|d| d == c).unwrap();
            deck.remove(i);
        }
        let b = sample_board(&["j_jolly", "j_duo", "j_joker"]);
        let (need, all_else) = (2976.0, vec![0, 3, 4, 6]);
        let v = policy_estimates(&b, &hand, &deck, 1, 3, need, 8, None, true, &[Action::Discard(all_else.clone())]);
        assert!(v[0] > 0.0 && v[0] < 0.9 * need, "{v:?}");
        let Action::Discard(d) = decide_cards(&b, &hand, &deck, 1, 3, need, 8, true) else { panic!("it digs") };
        assert_ne!(d.iter().copied().collect::<std::collections::BTreeSet<_>>(), all_else.into_iter().collect(), "{d:?}");
    }

    #[test]
    fn a_made_flush_is_a_plan_on_the_last_hand_only() {
        // Q 10 8 6 3 of diamonds: a flush made, short of what's needed only on the last hand
        let hand = Card::parse_list("QD TD 8D 6D 3D 4S TH 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.contains(c)).collect();
        let b = sample_board(&[]);
        let made = |last: bool| plans_of(&b, &hand, &deck, last).into_iter().any(|a| a.0 == HandType::Flush && a.1 == [0, 1, 2, 3, 4] && a.2[0].1 == 1);
        assert!(made(true));
        assert!(!made(false));
    }

    #[test]
    fn on_the_last_hand_a_completion_is_scored_after_the_burn() {
        // Mystic Summit's Mult with no discards left: the policy burns them before playing the
        // made hand when that scores more, so the plan's completions are scored so
        let hand = Card::parse_list("AH KH 9H 5H 2C 3S 7D 8C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.contains(c)).collect();
        let mut b = sample_board(&["j_mystic_summit"]);
        b.discards_left = 2;
        let plans = Plans::of(&hand, &deck, b.rule_flags(), true);
        let flush = plans.aims.iter().position(|a| a.hand == HandType::Flush).unwrap();
        assert!(aim_score((&b, &Scorer::of(&b)), &plans, flush, &hand, &[], None, None, true) > aim_score((&b, &Scorer::of(&b)), &plans, flush, &hand, &[], None, None, false));
        // and only reaching counts there: a score needed above every completion is worth nothing
        assert_eq!(aim_score((&b, &Scorer::of(&b)), &plans, flush, &hand, &[], None, Some(1e9), true), 0.0);
    }

    #[test]
    fn a_later_round_alone_is_played_on_the_chains_draws() {
        // A first round always won, then one won about half the time: the second alone
        // (`chained_runs_from`) wins the runs the chain wins, run by run, Ancient Joker's suit
        // drawn as the first round's start would have drawn it (never the one before). Fails
        // if the second is drawn as a first round, or its suit from the board as it is
        let start = |target: f64| RoundStart { deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, target, fresh: true, ..Default::default() };
        let b = sample_board(&["j_ancient", "j_joker"]);
        let mean = round_odds(&b, &start(1e12), 200, 3).1.mean;
        let rounds = vec![start(1.0), start(mean * 3.0)];
        let chain = chained_runs(&b, &rounds, 200, 5);
        let alone = chained_runs_from(&b, &rounds, 1, 200, 5);
        let wins = chain.iter().filter(|&&w| w).count();
        assert!(wins > 40 && wins < 160, "{wins} of 200");
        assert_eq!(chain, alone);
    }

    #[test]
    fn a_save_is_spent_once_for_each_copy() {
        // Rounds the board loses but reaches a quarter of: the first Mr. Bones saves one and is
        // gone (state_events.lua `end_round`, card.lua `start_dissolve`), a second copy is left
        // for the next lost round
        let start = |target: f64| RoundStart { deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, target, fresh: true, ..Default::default() };
        let one = sample_board(&["j_mr_bones"]);
        let two = sample_board(&["j_mr_bones", "j_mr_bones"]);
        let mean = round_odds(&one, &start(1e12), 200, 3).1.mean;
        let rounds = vec![start(mean * 2.0); 4];
        let through = |b: &Board| {
            let runs = chained_through(b, &rounds, 200, 5);
            let n = runs.len() as f64;
            // (rounds got through on score: up to the first saved one)
            let on_score = |r: &(usize, u64)| if r.1 == 0 { r.0 } else { r.1.trailing_zeros() as usize };
            (runs.iter().map(|r| on_score(r) as f64).sum::<f64>() / n, runs.iter().map(|r| r.0 as f64).sum::<f64>() / n)
        };
        let ((one_score, one_saved), (two_score, two_saved)) = (through(&one), through(&two));
        assert!(one_saved > one_score + 0.8 && two_saved > one_saved + 0.6, "one copy {one_score} → {one_saved}, two copies {two_score} → {two_saved}");
        // the round a save ends leaves the board without the copy that saved it
        let mut rng = Rng::new(9);
        let (r, end) = play_round(&two, &start(mean * 2.0), &mut rng, &[]);
        assert!(r.saved, "this round is lost above a quarter of the blind");
        assert_eq!(end.round_saves(), 1);
        assert_eq!(two.saves_lost_round(0.2, 1.0), None, "under a quarter of the blind nothing saves");
    }

    #[test]
    fn the_best_play_shortcut_changes_nothing() {
        // `could_all_score` only skips plays hand detection would rule out: the same best
        // play with it and without, on random hands (Stone and Wild cards among them, some
        // debuffed; every other hand from two suits, so flushes are common) and boards with
        // the rules that change hands
        let mut rng = Rng::new(5);
        let boards: [&[&str]; 17] = [
            &[],
            &["j_four_fingers"],
            &["j_shortcut", "j_smeared"],
            &["j_jolly", "j_droll"],
            &["j_four_fingers", "j_shortcut"],
            &["j_pareidolia", "j_four_fingers", "j_smeared"],
            &["j_smeared", "j_droll"],
            &["j_square"],
            &["j_square", "j_shoot_the_moon"],
            &["j_square", "j_four_fingers", "j_smeared"],
            &["j_square", "j_four_fingers", "j_trousers"],
            &["j_square", "j_tribe", "j_droll", "j_crafty"],
            &["j_square", "j_baron", "j_mime"],
            &["j_square", "j_bloodstone", "j_joker", "j_blueprint"],
            &["j_blueprint", "j_square", "j_bloodstone", "j_joker"],
            &["j_bloodstone", "j_square", "j_joker", "j_brainstorm"],
            &["j_square", "j_droll", "j_smeared"],
        ];
        // Concrete copy-joker + held Steel + Square counterexample: Blueprint/Brainstorm picks its
        // target by `(floor + ceiling)/2`, so discarding the held Steel card as an unscored 3rd
        // kicker can flip the copy target from Bloodstone to Joker and raise `floor` (320 vs 224).
        for keys in [
            &["j_square", "j_bloodstone", "j_joker", "j_blueprint"][..],
            &["j_bloodstone", "j_square", "j_joker", "j_brainstorm"][..],
        ] {
            let b = sample_board(keys);
            let hand = Card::parse_list("AH AH 2C:steel").unwrap();
            let fast = best_play_with(&b, &hand, true).map(|p| (p.cards, p.floor, p.surest, p.mean));
            let full = best_play_with(&b, &hand, false).map(|p| (p.cards, p.floor, p.surest, p.mean));
            assert_eq!(fast, full, "square copy-joker held-steel regression: {keys:?}");
            let p_fast = HandParts::new(&b, &hand);
            let all_idx: Vec<usize> = (0..hand.len()).collect();
            let _ = p_fast.best(&all_idx);
            let mut full_scored: Vec<Scored> = vec![];
            let _ = best_play_among(&b, &hand, (1u32 << hand.len()) - 1, false, None, Some(&mut full_scored), true);
            assert_eq!(p_fast.shortlist().map(|s| s.plays), Some(front_of(&full_scored)), "shortlist {keys:?}");
        }
        for keys in boards {
            let b = sample_board(keys);
            let trials = if keys.contains(&"j_blueprint") || keys.contains(&"j_brainstorm") { 120 } else { 400 };
            for t in 0..trials {
                let mut deck = standard_deck();
                if t % 2 == 1 {
                    deck.retain(|c| matches!(c.suit, Suit::Hearts | Suit::Spades) || (t % 4 == 1 && c.suit == Suit::Diamonds));
                }
                shuffle(&mut deck, &mut rng);
                let mut hand: Vec<Card> = deck[..8].to_vec();
                if rng.below(3) == 0 {
                    hand[rng.below(8)].enhancement = Some(Enhancement::Stone);
                }
                if rng.below(3) == 0 {
                    hand[rng.below(8)].enhancement = Some(Enhancement::Wild);
                }
                if rng.below(3) == 0 {
                    hand[rng.below(8)].enhancement = Some(Enhancement::Steel);
                }
                if rng.below(4) == 0 {
                    hand[rng.below(8)].debuff = true;
                }
                let fast = best_play_with(&b, &hand, true).map(|p| (p.cards, p.floor, p.surest, p.mean));
                let full = best_play_with(&b, &hand, false).map(|p| (p.cards, p.floor, p.surest, p.mean));
                assert_eq!(fast, full, "{keys:?} {hand:?}");
            }
        }
    }

    #[test]
    fn pace_counts_a_random_jokers_average() {
        // Misprint adds +0 to +23 Mult: its floor (+0) says the Pair is behind, its average
        // says the Pair keeps pace. The player plays it, as it would with a fixed +12 Mult.
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 3D 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&["j_misprint"]);
        let p = best_play(&b, &hand).unwrap();
        assert!(p.mean > 2.0 * p.floor, "the average counts the rolls: {} vs {}", p.mean, p.floor);
        let need = 3.0 * (p.floor + p.mean) / 2.0;
        assert!(matches!(decide(&b, &hand, &deck, 3, 2, need, 8), Action::Play(..)));
    }

    #[test]
    fn the_last_hand_digs_with_a_discard_left_when_it_cant_win_yet() {
        // One hand left, one discard, a Pair of Aces short of the target: discarding the cards
        // outside the Pair keeps it and may improve it, so the player discards first; with no
        // discard left it plays; one that already wins is played. Fails if the last hand is
        // always played at once.
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 3D 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&["j_joker"]);
        let pair = best_play(&b, &hand).unwrap();
        let Action::Discard(v) = decide(&b, &hand, &deck, 1, 1, pair.floor * 3.0, 8) else { panic!("a discard is left: dig first") };
        assert!(!v.iter().any(|&i| hand[i].rank.0 == 14), "the Pair stays: {v:?}");
        assert!(matches!(decide(&b, &hand, &deck, 1, 0, pair.floor * 3.0, 8), Action::Play(..)));
        assert!(matches!(decide(&b, &hand, &deck, 1, 1, pair.floor, 8), Action::Play(..)));
    }

    #[test]
    fn cards_that_score_while_held_arent_discarded() {
        // Behind with a Pair of Aces: the player digs with what's outside it, but Baron's
        // Kings score while held (×1.5 each), so they stay; the rest goes.
        // (two cards of each suit and one discard: no flush worth chasing)
        let hand = Card::parse_list("AS AH KD KC 9H 7S 3D 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&["j_baron"]);
        let pair = best_play(&b, &hand).unwrap();
        let Action::Discard(v) = decide(&b, &hand, &deck, 2, 1, pair.mean * 10.0, 8) else { panic!("behind: dig") };
        let tossed: Vec<String> = v.iter().map(|&i| hand[i].label()).collect();
        assert!(!tossed.iter().any(|c| c.starts_with('K')), "{tossed:?}");
        assert_eq!(tossed.len(), 4, "{tossed:?}");
    }

    #[test]
    fn a_pair_is_dug_toward_two_pair_and_three_of_a_kind_toward_a_full_house() {
        // one more of a kept single's rank beside the group (misc_functions.lua `get_X_same`):
        // with one or two singles, those with the most cards of their rank left first; not when
        // the hand is already made. Fails without these plans.
        let plans = |cards: &str, extra: &[&str], want: HandType| -> Vec<(Vec<usize>, usize)> {
            let hand = Card::parse_list(cards).unwrap();
            let mut deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            deck.retain(|c| !extra.iter().any(|e| Card::parse(e).unwrap().same_kind(c)));
            plans_of(&sample_board(&[]), &hand, &deck, false).into_iter().filter(|a| a.0 == want).map(|a| (a.1, a.2[0].0.len())).collect()
        };
        // a Pair of 9s, singles K Q 7 4 3 2: all have 3 left, so the higher first; the plans keep
        // the Pair and one or two singles (`AIM_SINGLES`), 3 more cards of each
        let two = plans("9S 9H KD QC 7S 4H 2D 3C", &[], HandType::TwoPair);
        assert_eq!(two, [(vec![0, 1, 2], 3), (vec![0, 1, 2, 3], 6)], "{two:?}");
        // with two Kings gone from the deck the Queen (3 left) comes first
        let fewer = plans("9S 9H KD QC 7S 4H 2D 3C", &["KS", "KH"], HandType::TwoPair);
        assert_eq!(fewer[0], (vec![0, 1, 3], 3), "{fewer:?}");
        // Three of a Kind: a Full House from one more of a single
        let full = plans("9S 9H 9D QC 7S 4H 2D 3C", &[], HandType::FullHouse);
        assert_eq!(full[0], (vec![0, 1, 2, 3], 3), "{full:?}");
        // made already: Two Pair isn't dug for with two Pairs, nor a Full House with one
        assert!(plans("9S 9H KD KC 7S 4H 2D 3C", &[], HandType::TwoPair).is_empty());
        assert!(plans("9S 9H 9D KC KS 4H 2D 3C", &[], HandType::FullHouse).is_empty());
    }

    #[test]
    fn every_completion_of_a_plan_makes_its_hand() {
        // A plan's completions are scored as its hand: a plan keeping five or more cards (Two
        // Pair with three singles, a Full House with two) is played as its best five, which hold
        // the card that completes it. Fails if a completion is cut to the kept cards.
        let b = sample_board(&[]);
        for cards in ["9S 9H KD QC 7S 4H 2D 3C", "9S 9H 9D QC 7S 4H 2D 3C", "5H 6H 7H 8H KS QC 3D 2C", "AS AH KS KH 9C 9D 2S 3S", "2H 5H 9H JH KD QC 7S 3C"] {
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            let pile = Pile::of(&deck, b.rule_flags());
            for a in aims(&hand, &pile, false) {
                for made in aim_completions(&b, &a, &hand, &pile) {
                    let c = made.cards();
                    assert!(c.len() <= 5 && hand::detect(c, b.rule_flags()).contains(a.hand), "{cards}: {:?} keep {:?}: {:?}", a.hand, a.keep, c.iter().map(|x| x.label()).collect::<Vec<_>>());
                }
            }
        }
    }

    #[test]
    fn a_pile_of_more_kinds_than_a_set_holds_leaves_no_card_out() {
        // 300 Kings of as many kinds, and the one Spade that fills a flush, last in their order: the plan for
        // a third King is completed by all 300, and the flush is a plan
        use crate::model::{Edition::*, Enhancement::*, Rank, Seal};
        let mut deck: Vec<Card> = Vec::new();
        for suit in [Suit::Hearts, Suit::Clubs, Suit::Diamonds] {
            let made = |k: usize| Card {
                enhancement: [None, Some(Bonus), Some(Mult), Some(Glass), Some(Steel), Some(Gold), Some(Lucky)][k % 7],
                edition: [None, Some(Foil), Some(Holo), Some(Polychrome)][k / 7 % 4],
                seal: [None, Some(Seal::Red), Some(Seal::Blue), Some(Seal::Gold), Some(Seal::Purple)][k / 28],
                ..Card::new(Rank(13), suit)
            };
            deck.extend((0..100).map(made));
        }
        deck.extend(Card::parse_list("4S").unwrap());
        assert!((0..deck.len()).all(|i| !deck[..i].iter().any(|x| one_kind(x, &deck[i]))), "each a kind of its own");
        let mut b = Board::empty();
        b.levels[HandType::Flush as usize] = b.levels[HandType::Flush as usize].with_level(10);
        let pile = Pile::of(&deck, b.rule_flags());
        assert_eq!(pile.kinds.iter().map(|k| k.1).sum::<u32>(), 301);
        assert_eq!((pile.count(pile.of_rank[13]), pile.lying(pile.of_rank[13]).len()), (300, 300));
        // a third King: what completes the plan is weighted by every one of them
        let hand = Card::parse_list("KS KH 9D QC 7S 4H 2D 3C").unwrap();
        let third = aims(&hand, &pile, true).into_iter().find(|a| a.hand == HandType::ThreeOfAKind).expect("a third King to dig for");
        assert_eq!(third.groups()[0].count, 300);
        let made = aim_completions(&b, &third, &hand, &pile);
        assert_eq!(made.iter().map(|m| m.weight).sum::<f64>(), 300.0);
        assert!(made.iter().all(|m| m.cards().iter().filter(|c| c.rank == Rank(13)).count() == 3));
        // the flush's one Spade
        let hand = Card::parse_list("9S 7S 3S 2S KD QC JH 5H").unwrap();
        let plans = plans_of(&b, &hand, &deck, true);
        let flush = plans.iter().find(|p| p.0 == HandType::Flush).expect("a flush to dig for");
        assert_eq!((flush.1.len(), labels(&flush.2[0].0), flush.2[0].1), (4, labels(&deck[300..]), 1));
    }

    #[test]
    fn playing_on_counts_what_the_play_grows() {
        // Playing on is the best play now, then the best play of the same cards again each later
        // hand on the board the hand before leaves (the game's own step): two Spare Trousers grow
        // +2 Mult each from every Two Pair, so three hands are worth more than three times this
        // one; Ice Cream loses 5 Chips a hand, so less; a plain Joker exactly three times. The
        // round's memory counts too: Card Sharp's ×3 for a hand type played this round, Acrobat's
        // on the last hand, and The Arm lowers the hand's level each time; The Eye's ban on the
        // hands played since isn't carried (the cards held stand in for new ones, which make other
        // hands). Fails if later
        // hands are this one repeated, or if the board doesn't move on with them.
        let hand = Card::parse_list("AS AH KD KC 9C 7S 3D 2C").unwrap();
        let on = |keys: &[&str], blind: &str| {
            let mut b = sample_board(keys);
            b.new_round(blind);
            b.hands_left = 3;
            let best = best_play(&b, &hand).unwrap();
            (best.mean, playing_on(&b, &hand, &best, 3))
        };
        let (now, three) = on(&["j_trousers", "j_trousers"], "");
        assert!(three > now * 3.1, "Trousers grow: {now} -> {three}");
        // The Arm lowers a played hand's level: a Two Pair at level 3 scores less each time
        let levelled = |blind: &str| {
            let mut b = sample_board(&["j_trousers", "j_trousers"]);
            b.new_round(blind);
            b.hands_left = 3;
            let tp = HandType::TwoPair as usize;
            b.levels[tp] = b.levels[tp].with_level(3);
            let best = best_play(&b, &hand).unwrap();
            playing_on(&b, &hand, &best, 3)
        };
        assert!(levelled("bl_arm") < levelled(""), "The Arm lowers the Two Pair");
        let (_, eye) = on(&["j_trousers", "j_trousers"], "bl_eye");
        assert_eq!(eye, three, "The Eye's ban isn't carried");
        // a ban already in place stays: with Two Pair played, the Pair is played on
        let mut b = sample_board(&["j_joker"]);
        b.new_round("bl_eye");
        b.hands_left = 3;
        b.blind.eye_seen = HandType::TwoPair.bit();
        let best = best_play(&b, &hand).unwrap();
        assert_eq!(best.hand, HandType::Pair);
        for shortcut in [true, false] {
            assert!((playing_on_with(&b, &hand, &best, 3, shortcut, false, None) - 3.0 * best.mean).abs() < 1e-9 * best.mean, "{shortcut}");
        }
        let (now, three) = on(&["j_ice_cream"], "");
        assert!(three < now * 3.0, "Ice Cream fades: {now} -> {three}");
        for keys in [&["j_card_sharp"][..], &["j_acrobat"]] {
            let (now, three) = on(keys, "");
            assert!(three > now * 3.1, "{keys:?}: the round's memory pays: {now} -> {three}");
        }
        let (now, three) = on(&["j_joker"], "");
        assert!((three - now * 3.0).abs() < 1e-9 * now, "a plain Joker: {now} -> {three}");
    }

    #[test]
    fn the_playing_on_shortcut_changes_nothing() {
        // `playing_on` skips the search for a later hand when its jokers and its play's score
        // didn't move: the same total as searching every hand, for every joker in the game data
        // under no boss and the bosses that remember the hand (The Eye, The Mouth, The Arm on
        // hands at level 2), on random hands
        let mut rng = Rng::new(9);
        let keys: Vec<String> = crate::data::GameData::bundled().centers.iter().filter(|c| c.key.starts_with("j_")).map(|c| c.key.clone()).collect();
        for key in &keys {
            for blind in ["", "bl_eye", "bl_mouth", "bl_arm"] {
                let mut b = sample_board(&[key.as_str(), "j_joker"]);
                b.new_round(blind);
                for l in b.levels.iter_mut() {
                    *l = l.with_level(2);
                }
                for _ in 0..4 {
                    let mut deck = standard_deck();
                    shuffle(&mut deck, &mut rng);
                    let hand = deck[..8].to_vec();
                    let Some(best) = best_play(&b, &hand) else { continue };
                    let (fast, full) = (playing_on_with(&b, &hand, &best, 4, true, false, None), playing_on_with(&b, &hand, &best, 4, false, false, None));
                    assert!((fast - full).abs() <= 1e-9 * full.abs(), "{key} {blind} {hand:?}: {fast} vs {full}");
                }
            }
        }
    }

    #[test]
    fn a_hands_plays_an_analysis_kept_are_those_its_search_lists() {
        // kept by the hand and by what decides which plays a search lists (`HandPlays::of`): on boards
        // that list other ones, by every rule, whichever came first, those listed with nothing kept
        let mut rng = Rng::new(31);
        let boards = [&["j_joker"][..], &["j_square"], &["j_half"], &["j_four_fingers"], &["j_splash"], &["j_square", "j_smeared"]].map(sample_board);
        for _ in 0..20 {
            let mut deck = standard_deck();
            shuffle(&mut deck, &mut rng);
            let hand = &deck[..8];
            let asked: Vec<(usize, Option<usize>)> = (0..boards.len()).flat_map(|b| [(b, None), (b, exact_kickers(&boards[b], hand, true))]).collect();
            let list = |&(b, rule): &(usize, Option<usize>)| -> Vec<(u32, u32, bool, HandType, u32)> {
                let plays = HandPlays::of(&boards[b], std::rc::Rc::new(Scorer::of(&boards[b])), hand, first_cards(8), true, None, rule).plays;
                plays.iter().map(|p| (p.mask, p.like, p.could, p.info.hand, p.core)).collect()
            };
            let mut lists: Vec<_> = asked.iter().map(|a| (a, list(a))).collect();
            for _ in 0..2 {
                let _in = crate::progress::enter(Some(crate::progress::Progress::new()));
                for (a, alone) in lists.iter().chain(lists.iter().rev()) {
                    assert_eq!(&list(a), alone, "{a:?} {hand:?}");
                }
                drop(_in);
                lists.reverse();
            }
        }
    }

    #[test]
    fn a_decision_an_analysis_has_met_is_the_one_made_afresh() {
        // what `decide_known` keeps a decision by beside the board and hand: the same situation with one
        // thing changed after another in one analysis, each decision the one made with nothing kept, and each
        // change moving some of them (the rounds of the test below seldom meet a hand again with only these changed)
        use crate::progress::{enter, Progress};
        struct At {
            size: usize,
            seed: u64,
            drawn: Vec<(String, f64)>,
            hands: i64,
            discards: i64,
            total: f64,
            target: f64,
            deck: Vec<Card>,
        }
        type Change = (&'static str, fn(&mut At));
        let changes: [Change; 10] = [
            ("a smaller hand", |a| a.size = 5),
            ("a bigger hand", |a| a.size = 13),
            ("the stream", |a| a.seed += 1),
            ("the stream", |a| a.seed += 2),
            ("the best wanted card drawn so far", |a| a.drawn = vec![("c_magician".into(), 20.0)]),
            ("the hands left", |a| a.hands = 1),
            ("the discards left", |a| a.discards = 1),
            ("the score so far", |a| a.total = a.target - 10.0),
            ("the target", |a| a.target *= 4.0),
            ("the pile", |a| a.deck.truncate(12)),
        ];
        let mut rng = Rng::new(0x6465_6369);
        let keys: Vec<&str> = crate::data::GameData::bundled().centers.iter().filter(|c| c.set == "Joker").map(|c| c.key.as_str()).collect();
        let mut moved = std::collections::BTreeMap::new();
        for _ in 0..300 {
            let row: Vec<&str> = (0..1 + rng.below(3)).map(|_| keys[rng.below(keys.len())]).collect();
            let mut board = sample_board(&row);
            board.jokers.iter_mut().zip(1..).for_each(|(j, id)| j.id = id);
            let mut deck = standard_deck();
            for c in deck.iter_mut() {
                c.enhancement = [Some(Enhancement::Steel), Some(Enhancement::Gold), Some(Enhancement::Glass)].get(rng.below(20)).copied().flatten();
            }
            shuffle(&mut deck, &mut rng);
            let hand: Vec<Card> = deck.drain(..8).collect();
            let seen = deck[2..6].iter().map(|&c| ("c_magician".into(), c, 20.0)).collect();
            board.goals = Some(RoundGoals { dollar: 0.01, seen, ..Default::default() });
            board.new_round("bl_big");
            let (seed, target) = (rng.next_u64() >> 8, [60.0, 60.0, 500.0][rng.below(3)]);
            let at = || At { size: 8, seed, drawn: vec![], hands: 3, discards: 3, total: 0.0, target, deck: deck[..30].to_vec() };
            let decide = |a: &At| {
                let (mut b, mut hand, mut drawn) = (board.clone(), hand.clone(), a.drawn.clone());
                (b.hands_left, b.discards_left, b.deck_remaining) = (a.hands, a.discards, a.deck.len() as i64);
                match decide_known(&mut b, &mut hand, &a.deck, &mut [], &mut drawn, &[], a.hands, a.discards, a.total, a.target, a.size, &mut Rng::new(a.seed)) {
                    Action::Play(v, dig) => (v, Some(dig)),
                    Action::Discard(v) => (v, None),
                }
            };
            let all: Vec<(&str, At)> = std::iter::once(("as it is", at())).chain(changes.iter().map(|(what, change)| {
                let mut a = at();
                change(&mut a);
                (*what, a)
            })).collect();
            let afresh: Vec<_> = all.iter().map(|(_, a)| {
                let _in = enter(Some(Progress::new()));
                decide(a)
            }).collect();
            all.iter().zip(&afresh).for_each(|((what, _), d)| *moved.entry(*what).or_insert(0) += (*d != afresh[0]) as usize);
            let _in = enter(Some(Progress::new()));
            for _ in 0..2 {
                for ((what, a), d) in all.iter().zip(&afresh) {
                    assert_eq!(decide(a), *d, "{what} changed, on {row:?}");
                }
            }
        }
        assert!(moved.iter().all(|(what, n)| (*n > 0) == (*what != "as it is")), "how many decisions each change moved: {moved:?}");
    }

    #[test]
    fn a_round_an_analysis_has_met_is_the_round_played_alone() {
        // an analysis keeps what its rounds' decisions came to and what they worked out of a hand and
        // pile (`known::Decisions`): rounds on boards that differ in one thing, the same deals on each,
        // played twice in one analysis, are those played with nothing kept from another, and count as
        // many decisions
        use crate::progress::{enter, own_work, Progress};
        let mut rng = Rng::new(0x6b6e_6f77);
        let keys: Vec<&str> = crate::data::GameData::bundled().centers.iter().filter(|c| c.set == "Joker").map(|c| c.key.as_str()).collect();
        let mut rounds: Vec<(Board, RoundStart, u64, Vec<Use>)> = vec![];
        for _ in 0..16 {
            let row: Vec<&str> = (0..1 + rng.below(4)).map(|_| keys[rng.below(keys.len())]).collect();
            let mut deck = standard_deck();
            for c in deck.iter_mut() {
                c.enhancement = [Some(Enhancement::Steel), Some(Enhancement::Lucky), Some(Enhancement::Glass), Some(Enhancement::Wild)].get(rng.below(32)).copied().flatten();
            }
            let (seed, blind) = (rng.next_u64(), ["bl_big", "bl_big", "bl_hook", "bl_house", "bl_eye"][rng.below(5)]);
            for k in 0..28 {
                // (the rules a hand is told by, and the jokers that read cards that don't score, beside it)
                let more = ["j_four_fingers", "j_shortcut", "j_smeared", "j_splash", "j_half", "j_square"].get(k).copied();
                let row: Vec<&str> = row.iter().copied().chain(more).collect();
                let mut b = sample_board(&row);
                b.jokers.iter_mut().zip(1..).for_each(|(j, id)| j.id = id);
                let mut start = RoundStart { deck: deck.clone(), hand_size: 8, hands: 3, discards: 2, target: 900.0, fresh: true, blind: blind.into(), ..Default::default() };
                let mut uses = vec![];
                match k {
                    7 => start.discards = 1,
                    8 => b.levels[HandType::Pair as usize] = b.levels[HandType::Pair as usize].with_level(4),
                    9 => b.jokers.iter_mut().for_each(|j| j.mult += 2.0),
                    10 => start.deck[17].enhancement = Some(Enhancement::Mult),
                    11 => start.target = 1400.0,
                    12 => start.hands = 2,
                    13 => start.scored = 500.0,
                    _ => {}
                }
                // (a round it can win early, by what it's played for and the consumables held)
                if k >= 14 {
                    let mut g = RoundGoals { dollar: 0.03, planet: [0.05; 12], per_hand: 1.0, ..Default::default() };
                    let magician = |long| Use { key: "c_magician".into(), swap: vec![(deck[20], Card { enhancement: Some(Enhancement::Lucky), ..deck[20] })], long, ..Default::default() };
                    // (cards worth keeping to the round's end, which a win is weighed against)
                    if matches!(k, 17 | 18 | 26 | 27) {
                        start.deck.iter_mut().step_by(5).for_each(|c| c.enhancement = Some(Enhancement::Gold));
                    }
                    let wanted = || deck.iter().step_by(3).map(|&c| ("c_magician".into(), c, 0.4)).collect();
                    start.target = 350.0;
                    match k {
                        15 => g.dollar = 0.9,
                        16 => (g.dollar, g.planet) = (0.0, [0.0; 12]),
                        17 => (g.seen, g.no_lookahead, start.target) = (wanted(), true, 120.0),
                        18 => (g.seen, start.target) = (wanted(), 120.0),
                        19 => g.jokers = b.jokers.iter().map(|j| JokerWorth::new(j, 0, [0.1, 1.0, 0.02], -0.5, false, AheadWorth::default())).collect::<Vec<_>>().into(),
                        20 => start.hand_size = 9,
                        21 => (g.seen, uses) = (wanted(), vec![magician(0.0)]),
                        22 => uses = vec![magician(0.0)],
                        23 => uses = vec![magician(0.5)],
                        24 => g.carried = vec![("c_magician".into(), 0.4)],
                        25 => (g.seen, g.carried) = (wanted(), vec![("c_magician".into(), 0.4)]),
                        26 | 27 => {
                            (g.seen, start.target) = (wanted(), 600.0);
                            (start.fresh, start.hand_size) = (false, if k == 26 { 8 } else { 13 });
                            start.hand = start.deck.drain(..8).collect();
                        }
                        _ => {}
                    }
                    b.goals = Some(g);
                }
                rounds.push((b, start, seed, uses));
            }
        }
        let play = |(b, start, seed, uses): &(Board, RoundStart, u64, Vec<Use>)| {
            let before = own_work();
            let r = sim_round_uses(b, start, &mut Rng::new(*seed), uses);
            (format!("{r:?}"), own_work() - before)
        };
        let alone: Vec<(String, u64)> = rounds
            .iter()
            .map(|r| {
                let _in = enter(Some(Progress::new()));
                play(r)
            })
            .collect();
        assert!(rounds.iter().zip(&alone).all(|(r, a)| play(r).0 == a.0), "outside an analysis");
        let _in = enter(Some(Progress::new()));
        for again in 0..2 {
            for (r, a) in rounds.iter().zip(&alone) {
                assert_eq!(&play(r), a, "{again}: {:?} {:?}", r.0.jokers.iter().map(|j| &j.key).collect::<Vec<_>>(), r.1.blind);
            }
        }
    }

    #[test]
    fn the_later_hands_front_finds_what_searching_them_all_finds() {
        // `playing_on`'s later hands search only the plays the last full search left unbeaten
        // (`later_best`), from the decision's own search of the hand (`HandParts::shortlist`) or
        // the first later hand's: for every joker in the game data beside one that grows, fades or
        // retriggers in the round (after it over 4 hands, before it over 6), under no boss, The
        // Arm and The Mouth, with and without the Plasma Deck, on random hands of enhanced cards
        // with editions and random levels, the total as searching every hand nearly always, and
        // never far off
        let mut rng = Rng::new(7);
        let keys: Vec<String> = crate::data::GameData::bundled().centers.iter().filter(|c| c.key.starts_with("j_")).map(|c| c.key.clone()).collect();
        let movers = ["j_dusk", "j_ice_cream", "j_selzer", "j_bull", "j_ride_the_bus", "j_supernova", "j_green_joker", "j_runner", "j_square", "j_trousers"];
        let enh = [None, None, None, Some(Enhancement::Bonus), Some(Enhancement::Mult), Some(Enhancement::Glass), Some(Enhancement::Steel), Some(Enhancement::Lucky)];
        let edi = [None, None, None, None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome)];
        let (mut cases, mut differ, mut worst) = (0, [0, 0], 1.0f64);
        for mover in movers {
            for key in &keys {
                for (blind, plasma, first) in ["", "bl_arm", "bl_mouth"].into_iter().flat_map(|bl| [(bl, false, false), (bl, true, false), (bl, false, true)]) {
                    let (mut b, hands) = if first { (sample_board(&[mover, key.as_str()]), 6) } else { (sample_board(&[key.as_str(), mover]), 4) };
                    if b.jokers.len() < 2 {
                        continue;
                    }
                    b.new_round(blind);
                    b.plasma = plasma;
                    b.hands_left = hands;
                    // Ice Cream and Seltzer run out within the round
                    for j in b.jokers.iter_mut() {
                        if j.kind == Kind::IceCream {
                            j.extra.chips = 15.0;
                        }
                        if j.kind == Kind::Seltzer {
                            j.extra.n = 2.0;
                        }
                    }
                    for l in b.levels.iter_mut() {
                        *l = l.with_level(1 + rng.below(4) as i64);
                    }
                    for _ in 0..2 {
                        let mut deck = standard_deck();
                        for c in deck.iter_mut() {
                            c.enhancement = enh[rng.below(enh.len())];
                            c.edition = edi[rng.below(edi.len())];
                        }
                        shuffle(&mut deck, &mut rng);
                        let hand = deck[..8].to_vec();
                        let Some(best) = best_play(&b, &hand) else { continue };
                        let start = {
                            let parts = HandParts::new(&b, &hand);
                            parts.best(&(0..hand.len()).collect::<Vec<_>>());
                            parts.shortlist()
                        };
                        let full = playing_on_with(&b, &hand, &best, hands, true, false, None);
                        let shorts = [playing_on_with(&b, &hand, &best, hands, true, true, None), playing_on_with(&b, &hand, &best, hands, true, true, start)];
                        cases += 1;
                        for (k, short) in shorts.into_iter().enumerate() {
                            if (short - full).abs() > 1e-9 * full.abs() {
                                differ[k] += 1;
                                worst = worst.min(short / full);
                            }
                        }
                    }
                }
            }
        }
        eprintln!("front: {differ:?} of {cases} differ (from the first later hand, from the hand's own search), worst {worst:.4}");
        assert!(differ.iter().all(|&d| d * 1000 <= cases) && worst >= 0.9, "{differ:?} of {cases}, worst {worst}");
    }

    #[test]
    fn a_growing_board_keeps_pace_by_what_it_grows_to() {
        // Two Spare Trousers and a Two Pair with a flush draw beside it (no Ace or King left to
        // draw: no Full House to dig for with a free discard): the target is more than the Two
        // Pair three times over but less than playing it on while the Trousers grow, so the
        // player plays it (on pace) instead of throwing cards for the flush. Fails if pace is the
        // best play times the hands.
        let hand = Card::parse_list("AS AH KD KC 9H 7H 3H 2H").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| c.rank.0 < 13 && !hand.iter().any(|h| h.same_kind(c))).collect();
        let mut b = sample_board(&["j_trousers", "j_trousers"]);
        b.hands_left = 3;
        let best = best_play(&b, &hand).unwrap();
        let on = playing_on(&b, &hand, &best, 3);
        let need = (best.mean * 3.0 + on) / 2.0;
        assert!(best.mean * 3.0 < need && need < on, "{} {need} {on}", best.mean);
        let a = decide(&b, &hand, &deck, 3, 2, need, 8);
        assert!(matches!(a, Action::Play(ref v, false) if v.len() == 4), "{a:?}");
    }

    #[test]
    fn a_straight_flush_held_whole_leaves_no_room_for_its_flush_part() {
        // Five cards of a suit in a row are the straight part and the flush part at once: no room
        // for the suit's other cards, nothing to draw, so no plan (already made); the suit's other
        // runs still are. Panics in a debug build (overflow checks: `cargo test`, not `--release`)
        // if the flush part's room goes below 0.
        for (cards, keys) in [("5H 6H 7H 8H 9H KH 2H 3C", &[][..]), ("5H 6D 7H 8D 9H KH 2D 3C", &["j_smeared"][..]), ("AH 2H 3H 4H 5H KH QH 3C", &[][..])] {
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            let all = plans_of(&sample_board(keys), &hand, &deck, false);
            assert!(all.iter().all(|a| a.1.len() <= 5), "{cards}: {all:?}");
            // the run held (cards 0-4) is no plan; the run one rank up from its top four is
            let sf: Vec<&Vec<usize>> = all.iter().filter(|a| a.0 == HandType::StraightFlush).map(|a| &a.1).collect();
            assert!(!sf.iter().any(|k| (0..5).all(|i| k.contains(&i))), "{cards}: made already {sf:?}");
            assert!(sf.contains(&&vec![1, 2, 3, 4]), "{cards}: {sf:?}");
        }
    }

    #[test]
    fn a_straight_flush_is_a_plan_of_its_own() {
        // A straight flush is its own hand (scored at its own level): the game finds its flush
        // part and straight part apart (misc_functions.lua `evaluate_poker_hand`)
        let plans = |cards: &str, keys: &[&str]| -> Vec<(Vec<usize>, Vec<String>)> {
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            plans_of(&sample_board(keys), &hand, &deck, false)
                .into_iter()
                .filter(|a| a.0 == HandType::StraightFlush && a.2.len() == 1)
                .map(|a| {
                    let mut v: Vec<String> = a.2[0].0.iter().map(|c| c.label()).collect();
                    v.sort();
                    (a.1, v)
                })
                .collect()
        };
        // four Hearts in a row: the Hearts at either end complete it
        assert_eq!(plans("5H 6H 7H 8H KS QC 3D 2C", &[]), [(vec![0, 1, 2, 3], vec!["4♥".to_string(), "9♥".into()])]);
        // a Wild card is every suit
        assert_eq!(plans("5H 6H 7S:wild 8H KS QC 3D 2C", &[]), [(vec![0, 1, 2, 3], vec!["4♥".to_string(), "9♥".into()])]);
        // Smeared Joker: Diamonds are Hearts too, each plan once (not once per suit); the 3♦
        // makes another (3♦ 5♥ 6♥ 7♥ and a red 4)
        let smeared = plans("5H 6H 7H 8H KS QC 3D 2C", &["j_smeared"]);
        assert_eq!(smeared.iter().filter(|p| p.0 == [0, 1, 2, 3]).collect::<Vec<_>>(), [&(vec![0, 1, 2, 3], vec!["4♥".to_string(), "4♦".into(), "9♥".into(), "9♦".into()])]);
        assert_eq!(smeared.len(), 2, "{smeared:?}");
        // Four Fingers: three Hearts in a row and another Heart are the flush part, so a 4 or an
        // 8 of any suit makes the straight part (5♥ 6♥ 7♥ 8♠ 2♥ is a straight flush)
        // a made straight on a straight flush draw: the off-suit 8 goes, the 8♥ is drawn
        // (without Four Fingers every card of the play is of the suit)
        assert_eq!(plans("5H 6H 7H 8S 9H KS QC 2D", &[]), [(vec![0, 1, 2, 4], vec!["8♥".to_string()])]);
        // with Four Fingers a made straight with three Hearts in it needs any Heart (or an 8♥
        // for the 8♠, the same draw)
        let made = plans("5H 6S 7H 8H KS QC JD 2C", &["j_four_fingers"]);
        assert!(made.iter().any(|p| p.0 == [0, 1, 2, 3] && p.1.len() == 13 - 3), "{made:?}");
        let ff = plans("5H 6H 7H 2H KS QC JD 9C", &["j_four_fingers"]);
        let any: Vec<String> = ["4♠", "4♥", "4♣", "4♦", "8♠", "8♥", "8♣", "8♦"].iter().map(|s| s.to_string()).collect();
        let mut any = any;
        any.sort();
        assert!(ff.contains(&(vec![0, 1, 2, 3], any)), "{ff:?}");
    }

    #[test]
    fn a_plan_is_scored_with_what_its_hand_holds_then() {
        // A flush plan's completion is played beside the 3 cards the hand holds then, drawn
        // ones here (the dig throws every other card): Raised Fist reads the lowest of them, and
        // Blackboard's ×3 needs every one a Spade or Club. Scored with the cards kept beside it
        // alone (none), the Fist read nothing and Blackboard always paid.
        let hand = Card::parse_list("2H 5H 9H JH KS 3C 4D 6C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let mut pile = deck.clone();
        pile.sort_by(|p, q| p.order_cmp(q));
        let draws = Draws::of(pile);
        let ends_val = Ends::new(&draws, 8);
        let ends = Some(&ends_val);
        let flush = |b: &Board| plan_to(b, &hand, &deck, false, HandType::Flush, &[0, 1, 2, 3]);
        let fist = sample_board(&["j_raised_fist"]);
        let (plans, k) = flush(&fist);
        assert!(aim_score((&fist, &Scorer::of(&fist)), &plans, k, &hand, &[], ends, None, false) > aim_score((&fist, &Scorer::of(&fist)), &plans, k, &hand, &[], None, None, false));
        let black = sample_board(&["j_blackboard"]);
        let (plans, k) = flush(&black);
        assert!(aim_score((&black, &Scorer::of(&black)), &plans, k, &hand, &[], ends, None, false) < aim_score((&black, &Scorer::of(&black)), &plans, k, &hand, &[], None, None, false));
        // a completion that can't be made beside the cards held back (2 Hearts kept, 4 Steel
        // cards worth holding, 2 slots a dig refills, 3 Hearts missing) has no odds, and what it
        // holds beside it never takes the hand past its size, the first cards held back first
        let hand = Card::parse_list("2H 5H KS:steel KC:steel KD:steel QS:steel 3C 4D").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let mut pile = deck.clone();
        pile.sort_by(|p, q| p.order_cmp(q));
        let draws = Draws::of(pile);
        let ends_val = Ends::new(&draws, 8);
        let ends = Some(&ends_val);
        let b = sample_board(&[]);
        let (plans, k) = plan_to(&b, &hand, &deck, false, HandType::Flush, &[0, 1]);
        let (a, of) = (plans.aims[k], &plans.pile);
        let kept: Vec<Card> = hand[2..].to_vec();
        for made in aim_completions(&b, &a, &hand, of) {
            let cards = made.cards();
            let held = held_beside(&a, &hand, cards, &made.rest, &kept, ends, 0);
            assert_eq!(cards.len() + held.len(), 8, "{cards:?} {held:?}");
            assert_eq!(held[..3], hand[2..5]);
        }
    }

    #[test]
    fn held_draws_are_shared_and_a_plan_skips_only_its_fits() {
        let pile: Vec<Card> = standard_deck();
        let draws = Draws::of(pile.clone());
        let ends = Ends::new(&draws, 8);
        for s in 0..4 {
            let all = held_draws(&pile, &[], 6, s);
            // a draw of fewer cards is the start of one of more
            assert_eq!(held_draws(&pile, &[], 3, s), all[..3]);
            // a plan whose fit falls among them draws the next card in its place, the rest the same
            let fit = all[2];
            let mut without: Vec<Card> = all.clone();
            without.remove(2);
            assert_eq!(held_draws(&pile, &[fit], 5, s), without);
            let mut cached = Vec::new();
            ends.draw_into(&[fit], 5, s, &mut cached);
            assert_eq!(cached, without);
        }
    }

    #[test]
    fn aim_middle_completion_matches_full_completions_list() {
        let hands = [
            "KS KH KD 5C 9D 2H 3S 4C",
            "AS QS TS 8S 4S 2H 5D 7C",
            "AH JH 8H 6S 5D 3C 2S 9D",
        ];
        for hstr in hands {
            let hand = Card::parse_list(hstr).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            for keys in [&[][..], &["j_four_fingers"], &["j_shortcut"], &["j_smeared"], &["j_four_fingers", "j_smeared"]] {
                let b = sample_board(keys);
                for last in [false, true] {
                    let pile = Pile::of(&deck, b.rule_flags());
                    for a in aims(&hand, &pile, last) {
                        let all = aim_completions(&b, &a, &hand, &pile);
                        let (want, got) = (&all[all.len() / 2], aim_middle_completion(&b, &a, &hand, &pile));
                        assert_eq!((got.cards(), &got.rest), (want.cards(), &want.rest), "{keys:?} last={last} {hstr}");
                    }
                }
            }
        }
    }

    #[test]
    fn square_plays_tried_keeps_all_four_card_kickers_for_finish_play_without_board_goals() {
        // Finding 2 regression: `finish_play` takes an explicit `g: &RoundGoals` even when
        // `b.goals` is `None`; `plays_tried` must keep all 4-card kicker subsets so a Blue Seal
        // can be held in hand rather than spent in the lowest-mask 4-card Pair.
        let mut b = sample_board(&["j_square"]);
        b.planet_slots = 1;
        b.goals = None;
        let hand = Card::parse_list("AS AH 2C:blue 3D 4H 5C").unwrap();
        let g = RoundGoals { planet: [0.05; 12], ..Default::default() };
        let win = finish_play(&b, &g, &hand, 1.0, 3).expect("winning play");
        assert!(!win.contains(&2), "Blue Seal should be held in hand, got play {win:?}");
        // Square + Flush joker: 4-of-a-kind + 5th same-suit/Wild card has `scoring_len == 4 < 5`
        // yet `contains(Flush) == true`, so `exact_len` must not drop 5-card Flush-containing plays.
        let b_sq_flush = sample_board(&["j_square", "j_droll"]);
        let hand_sq_flush = Card::parse_list("2C QC 3D JS 4S 4S 9C 4S:steel 4S:blue").unwrap();
        let fast_sf = best_play_with(&b_sq_flush, &hand_sq_flush, true).unwrap();
        let full_sf = best_play_with(&b_sq_flush, &hand_sq_flush, false).unwrap();
        assert_eq!((fast_sf.cards, fast_sf.floor), (full_sf.cards, full_sf.floor));
        // And `HandParts::plays()` matches `plays_tried(&b, &hand)` even after `parts.best(...)`.
        let parts = HandParts::new(&b, &hand);
        let all: Vec<usize> = (0..hand.len()).collect();
        let _ = parts.best(&all);
        assert!(as_scored(&parts.plays()) == as_scored(&plays_tried(&b, &hand)));
    }

    #[test]
    fn a_completion_of_more_than_five_cards_keeps_the_rest_in_hand() {
        // Three Kings and two singles kept for a Full House: a completion is 6 cards, its best 5
        // played and the other single held
        let hand = Card::parse_list("KS KH KD 5C 9D 2H 3S 4C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let b = sample_board(&[]);
        let pile = Pile::of(&deck, b.rule_flags());
        let a = aims(&hand, &pile, false).into_iter().find(|a| a.hand == HandType::FullHouse && a.keep.len() == 5).unwrap();
        let kept: Vec<Card> = a.keep.cards(&hand).collect();
        for made in aim_completions(&b, &a, &hand, &pile) {
            let (cards, rest) = (made.cards(), &made.rest);
            assert_eq!((cards.len(), rest.len()), (5, 1), "{cards:?} {rest:?}");
            assert!(kept.iter().all(|k| cards.contains(k) || rest.contains(k)));
            assert!(!cards.contains(&rest[0]));
        }
    }

    #[test]
    fn a_chase_is_worked_out_dig_by_dig_against_playing_on() {
        // a plan whose fits are `fits` groups of `n` cards in a 44-card pile, 4 cards kept of 8
        let deck = standard_deck();
        let pile = Pile::of(&deck, Default::default());
        let aim = |groups: &[usize]| made_up(&pile, HandType::StraightFlush, 4, &groups.iter().map(|&n| (0..n, 1)).collect::<Vec<_>>());
        let chase = |a: &Aim, sc: f64, left: Left, lesser: &[(&Aim, f64)], r: &ChaseRound| super::chase(a, sc, left, lesser, r, &pile);
        let pts = |rest: f64| Left { sure: 0.0, rest };
        let round = |best: f64, need: f64, discards: i64| ChaseRound { pile: 44, size: 8, fixed: None, hands: 4, discards, need, best, later: best, on_pace: best * 4.0 >= need, takes: 0, stays: 0, lift: 1.0, spent: 1.0, last: None, now: 0.0 };
        // one card away, 5 fits: one dig makes it 39% of the time, too little on its own to
        // beat playing on, but the policy digs again after a miss, so six digs make it nearly
        // always: worth chasing (a chase decided on one dig's odds would never start)
        let one = aim(&[5]);
        assert!((aim_odds(&one, 44, 8, 1, None) - 0.394).abs() < 0.01);
        let c = chase(&one, 8652.0, pts(74.0), &[], &round(3312.0, 21360.0, 3));
        assert!(c.go && c.value > 4.0 * 3312.0, "{}", c.value);
        // with no discard every dig is a junk hand, a hand the board doesn't grow on: chased
        // when a later hand is worth what this one is, not when the board grows (a later hand
        // played on worth 2.5 times this one)
        let junk = |later: f64| chase(&one, 20000.0, pts(74.0), &[], &ChaseRound { later, ..round(3312.0, 21360.0, 0) }).go;
        assert!(junk(3312.0) && !junk(2.5 * 3312.0));
        // on the round's last hand, on pace (its best play reaches the score needed on half its
        // rolls): three digs make it about 78% of the time, which beats playing now's 50%; the
        // on-pace margin, half a best play in points, isn't asked there
        let last = ChaseRound { hands: 1, on_pace: true, last: Some(1000.0), now: 500.0, ..round(1200.0, 1000.0, 3) };
        let c = chase(&one, 1000.0, pts(0.0), &[], &last);
        assert!(c.go && c.value > 700.0 && c.value < 500.0 + ON_PACE_MARGIN * 1200.0, "{}", c.value);
        // the hand its dig leaves reaches with a quarter of the draws beside it: each of the
        // three digs draws anew, and the round is won at whichever draws them or makes the plan
        let d = chase(&one, 1000.0, Left { sure: 0.25, rest: 0.0 }, &[], &last);
        let miss = (1.0 - c.value / 1000.0) * 0.75f64.powi(3);
        assert!((d.value - 1000.0 * (1.0 - miss)).abs() < 1e-6, "{} {}", d.value, c.value);
        // a junk hand is a played hand: The Hook then discards 2 of the 4 cards held, the plan's
        // own, so with no discard it isn't chased; with discards, the digs after them count less
        let hook = |discards: i64| chase(&one, 20000.0, pts(74.0), &[], &ChaseRound { takes: 2, ..round(3312.0, 21360.0, discards) });
        assert!(!hook(0).go, "{}", hook(0).value);
        // with 2 cards kept for their held value the junk hand plays 2, so 6 are held and the
        // plan's 4 are spared 1 time in 15 (and a dig draws 2 cards, not 4: they take its slots)
        let kept = chase(&one, 20000.0, pts(74.0), &[], &ChaseRound { takes: 2, stays: 2, ..round(3312.0, 21360.0, 0) });
        assert!(kept.value > hook(0).value, "{} {}", kept.value, hook(0).value);
        let plain = chase(&one, 20000.0, pts(74.0), &[], &round(3312.0, 21360.0, 3));
        assert!(hook(3).go && hook(3).value < plain.value, "{} {}", hook(3).value, plain.value);
        // cards held back for their held value take slots a dig would refill: with 2 of them a
        // dig draws 2 cards, not 4, and the plan is worth less (without The Hook too)
        let held_back = chase(&one, 20000.0, pts(74.0), &[], &ChaseRound { stays: 2, ..round(3312.0, 21360.0, 3) });
        assert!(held_back.value < plain.value, "{} {}", held_back.value, plain.value);
        // two cards away, 3 fits each, with 1 discard: the rule before took every dig left
        // (the discard and 3 junk hands) as spent on it (56%, × score × 2 against the best × 4)
        // and chased it; dig by dig, each junk hand costs a hand and a failed chase leaves only
        // what it kept (here High Card), so it isn't worth more than playing on
        let two = aim(&[3, 3]);
        let p = aim_odds(&two, 44, 8, 4, None);
        // 4 cards kept and 2 missing need 6 slots: with 3 cards held back beside them (5 slots) it
        // can't be made, however many digs
        assert_eq!(aim_odds(&two, 44, 5, 4, None), 0.0);
        assert!(aim_odds(&two, 44, 6, 4, None) > 0.0);
        assert!(p * 1000.0 * 2.0 > 180.0 * 4.0, "{p}");
        let c = chase(&two, 1000.0, pts(20.0), &[], &round(180.0, 876.0, 1));
        assert!(!c.go && c.value < 180.0 * 4.0, "{}", c.value);
        // the lesser hand its cards make on the way (a Flush on pace) is where it often ends,
        // and is valued there
        let flush = made_up(&pile, HandType::Flush, 4, &[(10..19, 1)]);
        let with = chase(&two, 1000.0, pts(20.0), &[(&flush, 300.0)], &round(180.0, 876.0, 1));
        assert!(with.value > c.value, "{} {}", with.value, c.value);
        // a later hand played on after the first dig, on the board its discard leaves (`lift`):
        // one that lowers it (Green Joker's Mult) makes the one-away chase worth less, one that
        // raises it (Hit the Road's Jack) the two-away one worth more; playing on now stays
        let lifted = |a: &Aim, lift: f64, sc: f64, left: f64, r: ChaseRound| chase(a, sc, pts(left), &[], &ChaseRound { lift, ..r }).value;
        let base = round(3312.0, 21360.0, 3);
        assert!(lifted(&one, 0.5, 8652.0, 74.0, base) < lifted(&one, 1.0, 8652.0, 74.0, round(3312.0, 21360.0, 3)));
        assert!(lifted(&two, 2.0, 1000.0, 20.0, round(180.0, 876.0, 1)) > c.value);
        // a discard's count (Banner's Chips) on both sides: a chase a dig's ×0.8 stops goes
        // when playing on is charged the same discard (`spent`)
        let counted = |spent: f64| chase(&one, 0.8 * 5200.0, pts(74.0), &[], &ChaseRound { lift: 0.8, spent, ..round(3312.0, 21360.0, 3) }).go;
        assert!(!counted(1.0) && counted(0.8));
    }

    #[test]
    fn a_dig_throws_first_the_cards_whose_discard_lifts_the_hands_after_it() {
        // an effect every card has alike (Green Joker's Mult) leaves the lowest first: a pair of
        // 3s among the six thrown from is thrown as on a plain board
        let pairs = Card::parse_list("KH KS 3C 3D 4S 6C 7D 9S").unwrap();
        let mut green = sample_board(&["j_green_joker"]);
        green.jokers[0].mult = 5.0;
        let toss = |b: &Board| dig_for(&HandParts::new(b, &pairs), 0b11, &[], 1).unwrap().0;
        assert_eq!(toss(&green), toss(&sample_board(&["j_joker"])));
        // beside a joker whose effect depends on the card (Hit the Road), Green Joker's still
        // cancels: the same cards as with Hit the Road alone
        let mut both = sample_board(&["j_green_joker", "j_hit_the_road"]);
        both.jokers[0].mult = 5.0;
        let jacks = Card::parse_list("KH KS JC 3D 4S 6C 7D 9S").unwrap();
        let toss = |b: &Board| dig_for(&HandParts::new(b, &jacks), 0b11, &[], 1).unwrap().0;
        assert_eq!(toss(&both)[0], 2);
        assert_eq!(toss(&both), toss(&sample_board(&["j_hit_the_road"])));
        // Hit the Road: ×0.5 Mult for each Jack discarded, for the rest of the round (card.lua
        // `Card:calculate_joker`, the `discard` context). Six cards outside the Hearts kept, five
        // thrown: the Jack before the lower cards with it; without it, the lowest five
        let hand = Card::parse_list("2H 5H 9H JS 3C 4D 6S 7C").unwrap();
        let dig = |b: &Board| dig_for(&HandParts::new(b, &hand), 0b11, &[], 1).unwrap().0;
        assert_eq!(dig(&sample_board(&["j_hit_the_road"]))[0], 3);
        assert!(!dig(&sample_board(&["j_joker"])).contains(&3));
        // as a junk hand (no discard left) nothing is discarded: the same cards as without it
        let junk = |b: &Board| dig_for(&HandParts::new(b, &hand), 0b11, &[], 0).unwrap().0;
        assert_eq!(junk(&sample_board(&["j_hit_the_road"])), junk(&sample_board(&["j_joker"])));
    }

    #[test]
    fn a_dig_is_scored_on_the_board_its_cards_leave() {
        let hand = Card::parse_list("KH KS JS 3C 4D").unwrap();
        let kings = [0, 1];
        let dig_board = |b: &Board, thrown: &[usize]| super::dig_board(b, &Scorer::of(b), &hand, thrown, &kings);
        let lift = |b: &Board, thrown: &[usize]| dig_board(b, thrown).map_or(1.0, |a| ratio((b, &Scorer::of(b)), &a, &picked(&hand, &kings), &picked(&hand, &[2, 3, 4])));
        // Hit the Road: a Jack thrown, the Pair of Kings after it at ×1.5; no Jack, no board
        let road = sample_board(&["j_hit_the_road"]);
        assert!((lift(&road, &[2]) - 1.5).abs() < 0.01, "{}", lift(&road, &[2]));
        assert!(dig_board(&road, &[3, 4]).is_none());
        // Green Joker loses a Mult for each discard, whatever is thrown
        let mut green = sample_board(&["j_green_joker"]);
        green.jokers[0].mult = 5.0;
        assert!(lift(&green, &[3]) < 1.0, "{}", lift(&green, &[3]));
        // the count of discards left is the engine's step too: with Banner (Chips for each
        // discard left) beside Hit the Road, a dig without a Jack leaves a board one discard
        // lower, and one with a Jack the Jack's lift and the count's
        let mut banner = sample_board(&["j_banner", "j_hit_the_road"]);
        banner.discards_left = 3;
        let after = dig_board(&banner, &[3, 4]).unwrap();
        assert_eq!((after.b.discards_left, after.b.discards_used), (2, banner.discards_used + 1));
        let count = lift(&banner, &[3, 4]);
        assert!(count < 1.0, "{count}");
        assert!((lift(&banner, &[2]) - 1.5 * count).abs() < 0.01, "{}", lift(&banner, &[2]));
        // Burnt Joker levels the first discard's hand: a board of its own
        assert!(dig_board(&sample_board(&["j_burnt"]), &[3]).is_some());
        // a joker no discard changes
        assert!(dig_board(&sample_board(&["j_joker"]), &[2]).is_none());
    }

    #[test]
    fn playing_on_is_charged_the_discard_the_policy_makes_instead() {
        // `spent_by`: the policy's fallback discard on the engine's whole step, as a dig's is
        // charged to its chase. Nothing to throw: it plays and keeps its discards
        let hand = Card::parse_list("KH KS JS 3C 4D").unwrap();
        let kings = [0, 1];
        let spent_by = |b: &Board, toss: &[usize]| {
            let (scorer, played, held) = (Scorer::of(b), picked(&hand, &kings), picked(&hand, &[2, 3, 4]));
            super::spent_by(&Digs::new(b, &scorer, &hand, &kings, (&played, &held)), toss)
        };
        let mut banner = sample_board(&["j_banner"]);
        banner.discards_left = 3;
        assert_eq!(spent_by(&banner, &[]), 1.0);
        // Banner's Chips for the discard it spends; Green Joker's Mult; Hit the Road's Jack
        // thrown lifts the hands after it; a joker no discard changes, nothing
        assert!(spent_by(&banner, &[3, 4]) < 1.0);
        let mut green = sample_board(&["j_green_joker"]);
        green.jokers[0].mult = 5.0;
        assert!(spent_by(&green, &[3, 4]) < 1.0);
        assert!((spent_by(&sample_board(&["j_hit_the_road"]), &[2, 3]) - 1.5).abs() < 0.01);
        assert_eq!(spent_by(&sample_board(&["j_joker"]), &[2, 3, 4]), 1.0);
        // the discard charged is the policy's own fallback: the cards outside the best play and
        // those worth holding, lowest first; with every other card worth holding, none
        let parts = HandParts::new(&banner, &hand);
        assert_eq!(fallback_toss(&parts, &kings, &[]), vec![3, 4, 2]);
        assert_eq!(fallback_toss(&parts, &kings, &[4]), vec![3, 2]);
        assert!(fallback_toss(&parts, &kings, &[2, 3, 4]).is_empty());
    }

    #[test]
    fn a_dig_leaves_the_cards_worth_holding() {
        // Baron: the Kings score while held, so a dig for the Hearts never throws them, with a
        // discard or as a junk hand, and the hand a failed chase is left with still has them
        let b = sample_board(&["j_baron"]);
        let hand = Card::parse_list("KS KC 2H 5H 9H 3C 4D 8S").unwrap();
        let hearts = [2, 4, 5];
        let held = held_value(&b, &Scorer::of(&b), &hand, &[], &[]);
        assert!(held.contains(&0) && held.contains(&1), "{held:?}");
        for discards in [1, 0] {
            let (dig, junk) = dig_for(&HandParts::new(&b, &hand), hearts.iter().fold(0, |m, &i| m | 1 << i), &held, discards).unwrap();
            assert_eq!(junk, discards == 0);
            assert!(!dig.contains(&0) && !dig.contains(&1) && dig.iter().all(|i| !hearts.contains(i)), "{dig:?}");
        }
        // with nothing but cards worth holding outside it, there's no dig
        assert!(dig_for(&HandParts::new(&b, &hand[..2]), 0, &[0, 1], 1).is_none());
    }

    #[test]
    fn a_floor_that_rolls_nothing_is_the_average() {
        // `best_play` takes a floor that asked for no roll as its average: the same as
        // `mean_score`, on boards with random jokers and hands with Lucky cards, and without
        let mut rng = Rng::new(11);
        let boards: [&[&str]; 4] = [&[], &["j_misprint"], &["j_bloodstone", "j_jolly"], &["j_baron", "j_joker"]];
        for keys in boards {
            let b = sample_board(keys);
            for _ in 0..150 {
                let mut deck = standard_deck();
                shuffle(&mut deck, &mut rng);
                let mut hand: Vec<Card> = deck[..8].to_vec();
                if rng.below(2) == 0 {
                    hand[rng.below(8)].enhancement = Some(Enhancement::Lucky);
                }
                let p = best_play(&b, &hand).unwrap();
                assert_eq!(p.mean, mean_score(&b, &hand, &p.cards, p.floor), "{keys:?} {hand:?}");
            }
        }
    }

    #[test]
    fn the_best_plays_of_a_hands_parts_are_best_play_of_their_cards() {
        // `HandParts` shares hand detection, and floors no held card takes part in, between the
        // parts of a hand and remembers each part: the same best play, average included, as
        // `best_play` of the part's cards, on random hands and parts (the whole hand first or
        // not), Stone, Wild and Steel cards among them, and on boards where held cards and
        // random effects score; on hands of 6 to 10 cards, of 13 to 20 (past `SUBSETS_MAX`, where
        // a part of more than `BIG_PART_MAX` is searched as a big one: `best_play_strong`, of its
        // cards alone the same play) and of 34 (past `MASK_MAX`), and again once what it found is
        // handed on (`HandParts::with`)
        let mut rng = Rng::new(9);
        let boards: [&[&str]; 9] = [
            &[],
            &["j_blueprint", "j_raised_fist"],
            &["j_baron", "j_raised_fist"],
            &["j_four_fingers", "j_shortcut"],
            &["j_misprint", "j_blackboard"],
            &["j_smeared", "j_half"],
            &["j_reserved_parking", "j_mime"],
            &["j_shoot_the_moon", "j_blackboard"],
            &["j_bloodstone", "j_jolly"],
        ];
        for keys in boards {
            let b = sample_board(keys);
            for t in 0..118 {
                let mut deck = standard_deck();
                shuffle(&mut deck, &mut rng);
                let mut hand: Vec<Card> = deck[..match t { 0..100 => 6 + t % 5, 100..116 => 13 + t % 8, _ => 34 }].to_vec();
                if rng.below(3) == 0 {
                    hand[rng.below(6)].enhancement = Some(Enhancement::Stone);
                }
                if rng.below(3) == 0 {
                    hand[rng.below(6)].enhancement = Some(Enhancement::Wild);
                }
                if rng.below(3) == 0 {
                    hand[rng.below(6)].enhancement = Some(Enhancement::Steel);
                }
                let parts = HandParts::new(&b, &hand);
                if t % 2 == 0 {
                    let whole: Vec<usize> = (0..hand.len()).collect();
                    assert_eq!(parts.best(&whole).map(|p| (p.cards, p.floor, p.mean)), best_play(&b, &hand).map(|p| (p.cards, p.floor, p.mean)));
                    // the whole hand's plays as searched are the plays `best_play` tries, where
                    // it tries every one; the shortlist from them only up to `PARTS_MAX`
                    if tries_every(&b, hand.len()) {
                        assert!(as_scored(&parts.plays()) == as_scored(&plays_tried(&b, &hand)), "{keys:?} {hand:?}");
                    }
                    assert_eq!(parts.shortlist().is_some(), hand.len() <= PARTS_MAX && front_holds(&b, &hand));
                }
                let mut asked: Vec<Vec<usize>> = vec![];
                let check = |parts: &HandParts, idx: &[usize]| {
                    let cards: Vec<Card> = idx.iter().map(|&i| hand[i]).collect();
                    let alone = if !tries_every(&b, hand.len()) && hand.len() <= MASK_MAX && idx.len() > BIG_PART_MAX && tries_every(&b, idx.len()) {
                        best_play_strong(&b, &cards, first_cards(idx.len()), None).map(|(p, rolled)| Play { mean: if rolled { mean_score(&b, &cards, &p.cards, p.floor) } else { p.floor }, ..p })
                    } else {
                        best_play(&b, &cards)
                    };
                    let want = alone.map(|p| (p.cards.iter().map(|&k| idx[k]).collect::<Vec<_>>(), p.hand, p.floor, p.mean));
                    let got = parts.best(idx).map(|p| (p.cards, p.hand, p.floor, p.mean));
                    assert_eq!(got, want, "{keys:?} {hand:?} {idx:?}");
                };
                for k in 0..12 {
                    // (some asked twice: what a part found is remembered)
                    let idx: Vec<usize> = if k % 4 == 3 {
                        asked[rng.below(asked.len())].clone()
                    } else {
                        let m = rng.below(1 << hand.len()) as u64 | 1;
                        (0..hand.len()).filter(|i| m & (1 << i) != 0).collect()
                    };
                    check(&parts, &idx);
                    asked.push(idx);
                }
                // the whole hand's plays as `best_play` tries them, its parts searched first or not
                let whole: Vec<usize> = (0..hand.len()).collect();
                check(&parts, &whole);
                if tries_every(&b, hand.len()) {
                    assert!(as_scored(&parts.plays()) == as_scored(&plays_tried(&b, &hand)), "{keys:?} {hand:?}");
                }
                // handed on: the parts asked before and new ones, and the whole hand's plays; to
                // another hand, nothing
                let again = HandParts::with(&b, &hand, parts.searched());
                for k in 0..4 {
                    let idx = if k % 2 == 0 { asked[rng.below(asked.len())].clone() } else { (0..hand.len()).filter(|i| (rng.below(2) == 0) || *i == 0).collect() };
                    check(&again, &idx);
                }
                assert!(as_scored(&again.plays()) == as_scored(&plays_tried(&b, &hand)), "{keys:?} {hand:?}");
                let mut other = hand.clone();
                other[0] = Card { suit: if other[0].suit == Suit::Spades { Suit::Hearts } else { Suit::Spades }, ..other[0] };
                let elsewhere = HandParts::with(&b, &other, again.searched());
                let cards: Vec<Card> = whole.iter().map(|&i| other[i]).collect();
                assert_eq!(elsewhere.best(&whole).map(|p| (p.cards, p.floor, p.mean)), best_play(&b, &cards).map(|p| (p.cards, p.floor, p.mean)), "{keys:?} {other:?}");
            }
        }
    }

    /// `plays` without the number those scored as one share, which each search counts its own way
    fn as_scored(plays: &[Scored]) -> Vec<Scored> {
        plays.iter().map(|&(m, h, c, x, f, s, _)| (m, h, c, x, f, s, ALONE)).collect()
    }

    /// Every play of 1 to 5 of the cards `part`, as masks
    fn every_play(part: u32) -> Vec<u32> {
        let cards: Vec<u32> = (0..32).map(|i| 1 << i).filter(|c| part & c != 0).collect();
        let (mut out, mut last) = (vec![], vec![0u32]);
        for _ in 0..5 {
            last = last.iter().flat_map(|&m| cards.iter().filter(move |&&c| c > m).map(move |&c| m | c)).collect();
            out.extend(&last);
        }
        out.sort_unstable();
        out
    }

    #[test]
    fn a_play_put_in_more_suits_keeps_its_own_cards_where_they_hold_as_many() {
        // `in_more_suits`: the play and the cards beside it, as one hand
        let suits = |hand: &str, m: u32| {
            let hand = Card::parse_list(hand).unwrap();
            in_more_suits(&hand, first_cards(hand.len()), m, false)
        };
        // four suits already: as it is, though other cards of its ranks are there
        assert_eq!(suits("KS QH JC TD 9S KH QS", 0b11111), 0b11111);
        // three suits: the Queen of Spades for the Queen of Hearts' second, nothing else changed
        assert_eq!(suits("KH QH JC TD 9H KD QS", 0b11111), 0b1011101);
        // two changed at once
        assert_eq!(suits("KH QH JH TH 9C KS QD", 0b11111), 0b1111100);
        // a Stone card in the play isn't an Ace to change
        assert_eq!(suits("AH:stone KH QH JC TD AS", 0b11111), 0b11111);
    }

    #[test]
    fn a_big_hands_search_finds_plays_its_strongest_cards_dont_make() {
        // The best play of three hands of 15 to 17 cards, two or more cards away from every play
        // of the strongest cards, against every play of 1 to 5: a Flush without the Aces, so that
        // the King scores first (Photograph with Hanging Chad; the engine doesn't try the King
        // first beside the Aces, 3,852 for this one's 3,600: gap 19, whose fix changes this case); a
        // Two Pair of the two weakest of eight pairs, the only four suits (Flower Pot, Seeing
        // Double); a Straight in four suits that keeps its Glass Queen. Each was missed by a
        // version of `best_play_strong`, the first two at a loss of 3 to 10 points of a round's
        // chance (docs/design.md gap 20).
        for (keys, cards, best) in [
            (&["j_photograph", "j_hanging_chad", "j_joker"][..], "AC AC KC QC JC 9S 9C 8S 6C 5H 4S 3S 3S 2S 2S 2C", "KC QC JC 9C 6C"),
            (&["j_flower_pot", "j_seeing_double"], "AS AS KS KS QS QS JS JS 8S 8S 7S 7S 5H 5D 3S 3C 2S", "5H 5D 3S 3C"),
            (&["j_flower_pot", "j_seeing_double"], "AS AC QS:glass QH JS 10S 10C 9D 8S 8H 7H 7C 5H 3S 3D", "QS:glass JS 10C 9D 8H"),
        ] {
            let b = sample_board(keys);
            let mut hand = Card::parse_list(cards).unwrap();
            hand.sort_by(Card::order_cmp);
            let all = first_cards(hand.len());
            let full = best_play_among(&b, &hand, all, true, Some(&every_play(all)), None, true).unwrap().0;
            let strong = best_play_strong(&b, &hand, all, None).unwrap().0;
            let named = |v: &[usize]| { let mut v: Vec<Card> = v.iter().map(|&i| hand[i]).collect(); v.sort_by(Card::order_cmp); v.iter().map(Card::label).collect::<Vec<_>>() };
            let want = named(&{ let mut w: Vec<usize> = vec![]; for c in Card::parse_list(best).unwrap() { let i = (0..hand.len()).find(|i| !w.contains(i) && hand[*i].label() == c.label()).unwrap(); w.push(i) } w });
            assert_eq!(named(&full.cards), want, "the best of every play");
            assert_eq!((named(&strong.cards), strong.floor), (want, full.floor), "{keys:?}");
        }
    }

    #[test]
    fn a_big_hands_strongest_plays_hold_its_best_play() {
        // `best_play_strong` against every play of 1 to 5 cards, on hands of the sizes it is used
        // for (`tries_every`): 17 to 22 cards, 15 to 22 where every card can count, some of 26 and 32 (enhanced ones, a debuffed suit, a deck of few ranks or suits, all but a few
        // cards of the black suits), whole or in part, on boards whose hand rules, held cards,
        // card order, contained hands, suits or kickers matter: the same score nearly always,
        // never more, and close where it isn't
        let mut rng = Rng::new(20);
        let boards: [(&[&str], &str); 24] = [
            (&[], ""),
            (&["j_four_fingers", "j_shortcut"], ""),
            (&["j_four_fingers", "j_joker"], ""),
            (&["j_four_fingers", "j_order"], ""),
            (&["j_smeared", "j_flower_pot"], ""),
            (&["j_flower_pot", "j_joker"], ""),
            (&["j_flower_pot", "j_seeing_double"], ""),
            (&["j_baron", "j_raised_fist"], ""),
            (&["j_shoot_the_moon", "j_mime"], ""),
            (&["j_photograph", "j_scary_face", "j_hanging_chad"], ""),
            (&["j_photograph", "j_hanging_chad", "j_half"], ""),
            (&["j_even_steven", "j_greedy_joker"], ""),
            (&["j_trio", "j_duo"], ""),
            (&["j_order", "j_tribe"], "bl_eye"),
            (&["j_seeing_double", "j_joker"], ""),
            (&["j_splash", "j_scholar"], ""),
            (&["j_splash", "j_seeing_double"], ""),
            (&["j_blackboard", "j_joker"], ""),
            (&["j_blackboard", "j_smeared"], ""),
            (&["j_half", "j_joker"], ""),
            (&["j_square", "j_walkie_talkie"], ""),
            (&["j_joker"], "bl_psychic"),
            (&["j_blueprint", "j_raised_fist", "j_joker"], ""),
            (&["j_raised_fist", "j_joker"], "bl_hook"),
        ];
        for (keys, boss) in boards {
            let mut b = sample_board(keys);
            if !boss.is_empty() {
                b.blind = crate::engine::BlindRules { key: boss.to_string(), ..Default::default() };
            }
            let least = (6..).find(|&n| !tries_every(&b, n)).unwrap();
            // (fewer where a hand is scored on every order of the jokers, or for every set of cards taken)
            let tries = if score::copy_arrangements(&b).is_empty() && boss != "bl_hook" { 90 } else { 30 };
            let (mut same, mut worst, mut sum) = (0, 1.0f64, 0.0);
            for t in 0..tries {
                let mut deck = standard_deck();
                // a deck of fewer ranks or suits every other time: the bigger hands turn up
                if t % 4 == 1 {
                    deck.iter_mut().for_each(|c| c.rank = crate::model::Rank(8 + c.rank.0 % 7));
                }
                if t % 4 == 3 {
                    deck.iter_mut().filter(|c| matches!(c.suit, Suit::Clubs | Suit::Diamonds)).for_each(|c| c.suit = Suit::Hearts);
                }
                shuffle(&mut deck, &mut rng);
                let n = match t % 30 { 11 => 26, 22 => 32, _ => least + rng.below(23 - least) };
                let mut hand: Vec<Card> = deck[..n].to_vec();
                // all but 1 to 5 cards of the black suits, a third of the time
                if rng.below(3) == 0 {
                    for c in hand.iter_mut().skip(1 + rng.below(5)) {
                        c.suit = match c.suit { Suit::Hearts => Suit::Spades, Suit::Diamonds => Suit::Clubs, black => black };
                    }
                }
                for e in [Enhancement::Stone, Enhancement::Wild, Enhancement::Steel, Enhancement::Glass, Enhancement::Bonus] {
                    if rng.below(3) == 0 {
                        hand[rng.below(n)].enhancement = Some(e);
                    }
                }
                if t % 5 == 0 {
                    hand.iter_mut().filter(|c| c.suit == Suit::Hearts).for_each(|c| c.debuff = true);
                }
                // as a round opens
                hand.sort_by(Card::order_cmp);
                let all = first_cards(hand.len());
                let part = if rng.below(3) == 0 { all & !(1 << rng.below(hand.len())) & !(1 << rng.below(hand.len())) } else { all };
                let full = best_play_among(&b, &hand, part, true, Some(&every_play(part)), None, true).unwrap().0;
                let mut tried = vec![];
                let strong = best_play_strong(&b, &hand, part, Some(&mut tried)).unwrap().0;
                assert!(strong.cards.iter().all(|&i| part & (1 << i) != 0) && (1..=5).contains(&strong.cards.len()));
                assert!(tried.windows(2).all(|w| w[0].0 < w[1].0), "each play once, by mask");
                assert_eq!(strong.floor, tried.iter().map(|s| s.4).fold(f64::MIN, f64::max));
                assert!(strong.floor <= full.floor, "{keys:?} {hand:?}");
                let x = if full.floor > 0.0 { strong.floor / full.floor } else { 1.0 };
                same += usize::from(x > 1.0 - 1e-9);
                worst = worst.min(x);
                sum += x;
            }
            let mean = sum / tries as f64;
            assert!((tries - same) * 22 <= tries && worst > 0.75 && mean > 0.995, "{keys:?} {boss}: the best play in {same} of {tries}, {mean:.4} of its score on average, {worst:.3} at worst");
        }
    }

    #[test]
    fn the_oracle_keeps_sets_by_the_games_hand_rules() {
        // the cards each oracle discard keeps
        let kept = |cards: &str, keys: &[&str]| -> Vec<Vec<String>> {
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
            oracle_moves(&sample_board(keys), &hand, &deck, 3)
                .into_iter()
                .filter_map(|m| match m {
                    Move::Discard(v) => Some((0..hand.len()).filter(|i| !v.contains(i)).map(|i| hand[i].label()).collect()),
                    Move::Play(_) => None,
                })
                .collect()
        };
        let has = |v: &[Vec<String>], want: &[&str]| v.iter().any(|k| k.len() == want.len() && want.iter().all(|w| k.contains(&w.to_string())));
        // Smeared Joker: Hearts and Diamonds are one suit; a Wild card is every suit
        let smeared = kept("5H 9D KH 2S 7C JC 4S 8S:wild", &["j_smeared"]);
        assert!(has(&smeared, &["5♥", "9♦", "K♥", "8♠ [wild]"]), "{smeared:?}");
        assert!(!has(&kept("5H 9D KH 2S 7C JC 4S 8S:wild", &[]), &["5♥", "9♦", "K♥", "8♠ [wild]"]));
        // Four Fingers: a run of 4 you hold 2 of; Shortcut: a run with a gap
        let ff = kept("5H 6S KD QC 2C 9D 9S 3H", &["j_four_fingers"]);
        assert!(has(&ff, &["2♣", "3♥", "5♥", "6♠"]) || has(&ff, &["3♥", "5♥", "6♠"]), "{ff:?}");
        let sc = kept("2H 5S 8D KC KD QS QC 3C", &["j_shortcut"]);
        assert!(has(&sc, &["2♥", "5♠", "8♦"]), "{sc:?}");
        assert!(!has(&kept("2H 5S 8D KC KD QS QC 3C", &[]), &["2♥", "5♠", "8♦"]));
    }

    #[test]
    fn discards_that_pay_are_cashed_while_safe() {
        // Money for discards comes from the engine (`discard_money`), the policy names no
        // joker: Mail-In pays per card of its rank, Faceless Joker for 3+ faces at once.
        // no card of a rank in hand left to draw: the Pair of Aces has no Three of a Kind or
        // Two Pair to dig for, so only the money decides
        let decide_on = |keys: &[&str], hand: &str, discards: i64, need_mult: f64| {
            let hand = Card::parse_list(hand).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank)).collect();
            let mut b = sample_board(keys);
            b.mail_rank = Some(4);
            b.discards_left = discards;
            b.hands_left = 3;
            let pair = best_play(&b, &hand).unwrap().floor;
            let act = decide(&b, &hand, &deck, 3, discards, pair * need_mult, 8);
            match act {
                Action::Discard(v) => Some(v.iter().map(|&i| hand[i].label()).collect::<Vec<_>>()),
                Action::Play(..) => None,
            }
        };
        // safe (the Pair of Aces twice beats the target): cash the 4 the play doesn't need
        assert_eq!(decide_on(&["j_mail"], "AS AH 4C 9D 8S 7H 3D 2C", 2, 2.0), Some(vec!["4♣".to_string()]));
        // behind (the Pair can't get there): discards are for digging, not cashing the 4 alone
        assert_ne!(decide_on(&["j_mail"], "AS AH 4C 9D 8S 7H 3D 2C", 2, 10.0), Some(vec!["4♣".to_string()]));
        // the last discard waits for the hand that wins
        assert_eq!(decide_on(&["j_mail"], "AS AH 4C 9D 8S 7H 3D 2C", 1, 2.0), None);
        // Faceless Joker: three faces at once pay $5
        let faces = decide_on(&["j_faceless"], "AS AH KC QD JS 7H 3D 2C", 2, 2.0).expect("discard three faces");
        assert_eq!(faces.len(), 3);
        assert!(faces.iter().all(|l| l.starts_with('K') || l.starts_with('Q') || l.starts_with('J')), "{faces:?}");
        // the last discard is cashed when the play wins now
        assert_eq!(decide_on(&["j_mail"], "AS AH 4C 9D 8S 7H 3D 2C", 1, 1.0), Some(vec!["4♣".to_string()]));
        // a plain joker: no discard pays, play the Pair
        assert_eq!(decide_on(&["j_joker"], "AS AH 4C 9D 8S 7H 3D 2C", 2, 2.0), None);
    }

    #[test]
    fn a_smaller_paying_discard_is_tried_when_the_biggest_breaks_the_pace() {
        // Mail-In on Kings, three Kings in hand: cashing all three ($15) or two ($10) leaves
        // no Pair; cashing one ($5) keeps the Pair of Kings, which keeps pace. Discards padded
        // with cards that pay nothing must not crowd out the smaller one.
        let hand = Card::parse_list("KS KH KD 9C 7D 3S 2C 5H").unwrap();
        let deck = standard_deck();
        let mut b = sample_board(&["j_mail"]);
        b.mail_rank = Some(13);
        b.discards_left = 2;
        b.hands_left = 3;
        let pair = best_play(&b, &Card::parse_list("KS KH 9C 7D 3S 2C 5H").unwrap()).unwrap().floor;
        match decide(&b, &hand, &deck, 3, 2, pair * 3.0, 8) {
            Action::Discard(v) => assert_eq!(v.iter().filter(|&&i| hand[i].rank.0 == 13).count(), 1, "cash exactly one King: {:?}", v.iter().map(|&i| hand[i].label()).collect::<Vec<_>>()),
            other => panic!("expected a discard, got {other:?}"),
        }
    }

    #[test]
    fn a_paying_card_in_the_play_is_cashed_only_if_the_rest_keeps_pace() {
        // Mail-In on Aces, Two Pair (Aces and Kings) in hand: discarding the Aces pays $10 and
        // leaves a Pair of Kings. Cash them only when the Kings alone still keep you on pace.
        let hand = Card::parse_list("AS AH KS KH 9C 7D 3S 2C").unwrap();
        let deck = standard_deck();
        let mut b = sample_board(&["j_mail"]);
        b.mail_rank = Some(14);
        b.discards_left = 2;
        b.hands_left = 3;
        let two_pair = best_play(&b, &hand).unwrap().floor;
        let kings = best_play(&b, &hand[2..]).unwrap().floor;
        let aces = |v: &[usize]| v.iter().any(|&i| hand[i].rank.0 == 14);
        match decide(&b, &hand, &deck, 3, 2, kings * 3.0, 8) {
            Action::Discard(v) => assert!(aces(&v), "the Kings keep pace: cash the Aces"),
            other => panic!("expected a discard, got {other:?}"),
        }
        let need = (kings * 3.0 + two_pair * 3.0) / 2.0;
        if let Action::Discard(v) = decide(&b, &hand, &deck, 3, 2, need, 8) {
            assert!(!aces(&v), "the Kings alone don't keep pace: keep the Aces");
        }
    }

    #[test]
    fn drawing_a_card_worth_having_adds_its_gain_to_the_round() {
        // A held consumable would be worth 0.5 more on the 3♠ with a Blue Seal (e.g. Cryptid's
        // copies): a simulated round that draws it is worth that much more; one that doesn't,
        // nothing extra. No rule names the consumable or the card.
        let seal = Card::parse_list("3S:blue").unwrap()[0];
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 4D 2C").unwrap();
        let mut deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit) && !(c.rank == seal.rank && c.suit == seal.suit)).collect();
        deck.push(seal);
        let mut b = sample_board(&["j_joker"]);
        b.goals = Some(RoundGoals { seen: vec![("c_cryptid".into(), seal, 0.5)], ..Default::default() });
        let start = RoundStart { hand: hand.clone(), deck, hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1.0, fresh: false, ..Default::default() };
        let outs = outcomes_after(&b, &start, &Move::Discard(vec![4, 5, 6, 7]), 0..400, 7, &[]);
        let g = b.goals.clone().unwrap();
        let drew = outs.iter().filter(|o| o.seen > 0.0).count();
        assert!(drew > 0 && drew < outs.len(), "some rounds draw it, some don't: {drew}");
        for o in &outs {
            assert!(o.seen == 0.0 || o.seen == 0.5);
            assert_eq!(g.value(o), o.won * (1.0 + o.seen));
        }
    }

    #[test]
    fn a_round_counts_what_its_hands_leave_the_jokers() {
        // Square Joker grows +4 Chips on a hand of exactly 4 cards (card.lua, before context),
        // for the run. Two Pair wins the round either way: with a fifth card that doesn't score
        // it's worth the same now, and 4 Chips' worth less (0.01 a Chip here). No rule names
        // the joker: what one more Chip is worth is the round's goal (`RoundGoals::jokers`).
        let hand = Card::parse_list("AS AH 10S 10H KD 8C 7S 5C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let start = RoundStart { hand, deck, hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1.0, fresh: false, ..Default::default() };
        let mut b = sample_board(&["j_square"]);
        b.goals = Some(worths(&mut b, &[([0.0, 0.0, 0.01], -1.0)]));
        let g = b.goals.clone().unwrap();
        let mean = |m: Move| {
            let outs = outcomes_after(&b, &start, &m, 0..20, 7, &[]);
            assert!(outs.iter().all(|o| o.won == 1.0));
            outs.iter().map(|o| g.value(o)).sum::<f64>() / outs.len() as f64
        };
        let (four, five) = (mean(Move::Play(vec![0, 1, 2, 3])), mean(Move::Play(vec![0, 1, 2, 3, 4])));
        assert!((four - five - 0.04).abs() < 1e-9, "{four} vs {five}");
        // nothing counted without the goal: the same value
        b.goals = Some(RoundGoals::default());
        let plain = |m: Move| outcomes_after(&b, &start, &m, 0..20, 7, &[]).iter().map(|o| o.grown.long.abs() + o.grown.ahead.abs()).sum::<f64>();
        assert_eq!((plain(Move::Play(vec![0, 1, 2, 3])), plain(Move::Play(vec![0, 1, 2, 3, 4]))), (0.0, 0.0));
    }

    #[test]
    fn the_finish_is_the_winning_play_worth_most() {
        // A Flush and Two Pair both win the round now. Scored, the Flush is the best play;
        // valued, Two Pair's 4 cards grow Square Joker (+4 Chips for the run, 0.01 a Chip here),
        // so the finish is a 4-card play. No rule names the joker: the round's goals decide.
        let hand = Card::parse_list("AS KS QS JS 9S AH KH 2C").unwrap();
        let mut b = sample_board(&["j_square"]);
        assert_eq!(best_play(&b, &hand).map(|p| p.hand), Some(HandType::Flush));
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -1.0)]);
        assert_eq!(finish_play(&b, &g, &hand, 1.0, 3).map(|v| v.len()), Some(4));
        // nothing growing: the best-scoring win
        assert_eq!(finish_play(&b, &RoundGoals::default(), &hand, 1.0, 3).map(|v| v.len()), Some(5));
        // nothing wins: no finish
        assert_eq!(finish_play(&b, &g, &hand, 1e9, 3), None);
    }

    #[test]
    fn playing_on_grows_the_jokers_when_the_growth_pays_for_the_hand() {
        // Only the Flush wins: a 4-card play that doesn't win yet grows Square Joker. It's the
        // play to look ahead at when 4 Chips are worth more than a spare hand's money by the
        // look-ahead's margin, and none when they aren't.
        let hand = Card::parse_list("AS KS QS JS 9S AH KH 2C").unwrap();
        let mut b = sample_board(&["j_square"]);
        let flush = best_play(&b, &hand).unwrap();
        assert_eq!(flush.hand, HandType::Flush);
        let need = flush.floor - 1.0;
        let mut g = worths(&mut b, &[([0.0, 0.0, 0.01], -1.0)]);
        let win = finish_play(&b, &g, &hand, need, 3).unwrap();
        assert_eq!(win.len(), 5);
        let grow = growth_play(&HandParts::new(&b, &hand), &g, need, &win, (&b, &hand, &win, &[])).expect("a growing play");
        assert_eq!(grow.len(), 4);
        // no 4-card play leaves the Flush whole: the highest-scoring one, Two Pair
        let cards: Vec<Card> = grow.iter().map(|&i| hand[i]).collect();
        assert_eq!(score::score(&b, &cards, &[], &mut Unlucky, false).hand, HandType::TwoPair);
        // a spare hand worth as much as the growth: no look-ahead for it
        g.dollar = 0.01;
        g.per_hand = 4.0;
        assert_eq!(growth_play(&HandParts::new(&b, &hand), &g, need, &win, (&b, &hand, &win, &[])), None);
        // nor without growing jokers
        assert_eq!(growth_play(&HandParts::new(&b, &hand), &RoundGoals::default(), need, &win, (&b, &hand, &win, &[])), None);
    }

    #[test]
    fn the_finish_keeps_a_blue_seal_when_a_win_without_it_is_worth_more() {
        // Any play wins; the 3♠ Blue Seal's planet (the last hand's) counts only while it's
        // held at the end, so the finish leaves it in hand. With the planet worth nothing, the
        // best-scoring win, which plays it in the Flush.
        let hand = Card::parse_list("AS KS QS JS 3S:blue AH 2C").unwrap();
        let mut b = sample_board(&[]);
        b.planet_slots = 1;
        let seal = hand.iter().position(|c| c.seal.is_some()).unwrap();
        let g = RoundGoals { planet: [0.05; 12], ..Default::default() };
        let v = finish_play(&b, &g, &hand, 1.0, 3).unwrap();
        assert!(!v.contains(&seal), "{v:?}");
        let v = finish_play(&b, &RoundGoals::default(), &hand, 1.0, 3).unwrap();
        assert!(v.contains(&seal), "{v:?}");
    }

    #[test]
    fn the_growth_play_leaves_the_winning_cards_in_hand_when_one_grows_as_much() {
        // Every 4-card play grows Square Joker alike; one of them (the four low off-suit cards, a
        // 5-high High Card) leaves the Flush that wins in hand, so it's the one to look ahead at,
        // though a 4-card play with the Ace scores more.
        let hand = Card::parse_list("AS KS QS JS 9S 2H 5D 3C 4C").unwrap();
        let mut b = sample_board(&["j_square"]);
        let need = best_play(&b, &hand).unwrap().floor - 1.0;
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -1.0)]);
        let win = finish_play(&b, &g, &hand, need, 3).unwrap();
        let grow = growth_play(&HandParts::new(&b, &hand), &g, need, &win, (&b, &hand, &win, &[])).unwrap();
        assert_eq!(grow.len(), 4);
        let low: Vec<Card> = grow.iter().map(|&i| hand[i]).collect();
        let ace = Card::parse_list("AS 2H 5D 3C").unwrap();
        assert!(score::score(&b, &ace, &[], &mut Unlucky, false).score > score::score(&b, &low, &[], &mut Unlucky, false).score);
        assert!(grow.iter().all(|i| !win.contains(i)), "{grow:?} against {win:?}");
    }

    #[test]
    fn growth_over_rounds_is_measured_and_faders_only_fade() {
        // Green Joker (+1 a hand, −1 a discard) at +10 over 6 rounds at targets out of reach
        // (every round plays all its hands) grows, and from a start 5 higher ends 5 higher; Ice Cream (−5 Chips a hand),
        // Ramen (−×0.01 a discarded card) and Seltzer (10 hands) only fade or run out; the plain
        // Joker isn't one a round changes, nor Vampire (it takes from the cards it grows on)
        let mut b = sample_board(&["j_green_joker", "j_ice_cream", "j_ramen", "j_selzer", "j_joker", "j_vampire"]);
        for (i, j) in b.jokers.iter_mut().enumerate() {
            j.id = i as u32 + 1;
        }
        b.jokers[0].mult = 10.0;
        let start = |target| RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target, fresh: true, ..Default::default() };
        let starts = [start(20000.0), start(30000.0), start(40000.0)];
        let g = grown_over(&b, &starts, &[3, 6], 16, 1, false).0;
        assert!(g[4].is_none() && g[5].is_none());
        let green = g[0].as_ref().unwrap();
        assert_eq!((green.key.as_str(), green.start[0], green.at.len()), ("j_green_joker", 10.0, 2));
        assert!(green.at[1][0] > green.at[0][0] && green.at[0][0] > 10.0, "{:?}", green.at);
        let up = green.numbers(1, [15.0, 1.0, 0.0]).unwrap();
        assert!((up[0] - green.at[1][0] - 5.0).abs() < 1e-9);
        for f in &g[1..4] {
            let f = f.as_ref().unwrap();
            for k in 0..2 {
                assert!((0..3).all(|n| f.at[k][n] <= f.start[n] + 1e-9), "{} {:?}", f.key, f.at);
            }
            assert!(f.gone[1] >= f.gone[0], "{} {:?}", f.key, f.gone);
        }
        // Seltzer's 10 hands are gone in 6 rounds of 4 hands
        assert!(g[3].as_ref().unwrap().gone[1] == 1.0 && g[3].as_ref().unwrap().numbers(1, [0.0, 1.0, 0.0]).is_none(), "{:?}", g[1..4].iter().map(|x| x.as_ref().map(|x| (x.at.clone(), x.gone.clone()))).collect::<Vec<_>>());
        // the same seed, the same runs
        assert_eq!(grown_over(&b, &starts, &[3, 6], 16, 1, false).0[0].as_ref().unwrap().at, green.at);
    }

    #[test]
    fn the_runs_count_how_often_each_hand_is_played() {
        // Supernova alone (no joker with numbers of its own to follow): the runs are played for
        // the counts, each round playing at least a hand, more by the later checkpoint; not
        // asked, nothing is run
        let b = sample_board(&["j_supernova"]);
        let start = |target| RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target, fresh: true, ..Default::default() };
        let starts = [start(300.0), start(450.0), start(600.0)];
        let (jokers, plays) = grown_over(&b, &starts, &[3, 6], 16, 1, true);
        assert!(jokers.iter().all(Option::is_none) && plays.len() == 2);
        let all = |k: usize| plays[k].iter().sum::<f64>();
        assert!((3.0..=12.0).contains(&all(0)) && (all(0) + 3.0..=24.0).contains(&all(1)), "{plays:?}");
        assert!(grown_over(&b, &starts, &[3, 6], 16, 1, false).1.is_empty());
    }

    #[test]
    fn a_round_end_draws_the_round_targets_from_the_deck_as_the_game_does() {
        // common_events.lua `reset_castle_card` and the like: a random card that isn't a Stone
        // card; Ancient Joker's suit is never the one it had
        let deck = Card::parse_list("7H 7H:stone 2S:stone").unwrap();
        let mut b = Board::empty();
        let mut rng = Rng::new(3);
        for _ in 0..20 {
            let was = b.ancient_suit;
            b.draw_round_targets(&deck, &mut rng);
            assert_eq!((b.castle_suit, b.mail_rank, b.idol), (Some(Suit::Hearts), Some(7), Some((7, Suit::Hearts))));
            assert!(b.ancient_suit.is_some() && b.ancient_suit != was);
        }
        // no card that isn't Stone: the game's defaults
        b.draw_round_targets(&Card::parse_list("2S:stone").unwrap(), &mut rng);
        assert_eq!((b.castle_suit, b.mail_rank, b.idol), (Some(Suit::Spades), Some(14), Some((14, Suit::Spades))));
    }

    /// Worth entries for `b`'s jokers as they are now, each given its place as its id
    fn worths(b: &mut Board, each: &[([f64; 3], f64)]) -> RoundGoals {
        for (i, j) in b.jokers.iter_mut().enumerate() {
            j.id = i as u32 + 1;
        }
        let jokers = b.jokers.iter().zip(each).map(|(j, &(per, gone))| JokerWorth::new(j, b.hands_played, per, gone, true, Default::default())).collect();
        RoundGoals { jokers: std::sync::Arc::new(jokers), ..Default::default() }
    }

    /// Plays `cards` on `b` and returns what the step left the jokers (`RoundGoals::grown`)
    fn play_grown(g: &RoundGoals, b: &mut Board, cards: &str) -> Grown {
        let was = g.jokers_now(b).unwrap();
        let o = score::score(b, &Card::parse_list(cards).unwrap(), &[], &mut Unlucky, false);
        b.after_hand(&o);
        g.grown(&was, b)
    }

    #[test]
    fn a_joker_used_up_counts_as_gone_and_a_reset_one_as_unchanged() {
        // Ice Cream on its last 5 Chips melts after the hand (card.lua, after context): the
        // round counts what losing it is worth, and the jokers beside it stay matched to their
        // own worth. Hit the Road's ×Mult from a discarded Jack is back to ×1 at the round's end
        // (`Joker::lasting`): nothing left to count. Green Joker loses 1 Mult on a discard.
        let mut b = sample_board(&["j_ice_cream", "j_green_joker", "j_hit_the_road"]);
        b.jokers[0].extra.chips = 5.0;
        b.jokers[1].mult = 5.0;
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -0.3), ([0.02, 0.0, 0.0], -0.5), ([1.0, 1.0, 1.0], -1.0)]);
        // Green Joker +1 for the hand, Ice Cream gone: the run's value by Ante 8 at 1.02 × 0.7
        assert!((play_grown(&g, &mut b, "2S").long - (1.02f64 * 0.7).ln()).abs() < 1e-12);
        assert_eq!(b.jokers.len(), 2);
        let was = g.jokers_now(&b).unwrap();
        b.discard(&Card::parse_list("JS JH").unwrap());
        assert!(b.jokers[1].x_mult > 1.0);
        assert!((g.grown(&was, &b).long + 1.02f64.ln()).abs() < 1e-12, "the discard's −1 Green Joker Mult only");
    }

    #[test]
    fn a_used_up_copy_is_the_one_counted_gone_and_a_fall_costs_at_most_losing_it() {
        // Two Ice Creams: the first on its last 5 Chips melts, the second loses 5 of its 30
        // (card.lua, after context). The first counts gone, the second its 5 Chips: copies are
        // told apart by their place on your board (`Joker::id`), not by where they sit after it.
        let mut b = sample_board(&["j_ice_cream", "j_ice_cream"]);
        b.jokers[0].extra.chips = 5.0;
        b.jokers[1].extra.chips = 30.0;
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -0.3), ([0.0, 0.0, 0.01], -0.4)]);
        assert!((play_grown(&g, &mut b, "2S").long - (0.7f64 * 0.95).ln()).abs() < 1e-12);
        // and in the hands after it the survivor is still itself: 5 more hands take its other
        // 25 Chips, −0.25, then it melts: in all its own −0.4 (never below losing it)
        let rest: f64 = (0..6).map(|_| play_grown(&g, &mut b, "2S").long).sum();
        assert!(b.jokers.is_empty() && (rest - (0.6f64 / 0.95).ln()).abs() < 1e-12, "{rest}");
        // An Ice Cream that fades over a round and then melts adds up to losing it, once
        let mut b = sample_board(&["j_ice_cream"]);
        b.jokers[0].extra.chips = 15.0;
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -0.3)]);
        let total: f64 = (0..3).map(|_| play_grown(&g, &mut b, "2S").long).sum();
        assert!(b.jokers.is_empty() && (total - 0.7f64.ln()).abs() < 1e-12, "{total}");
        // Ride the Bus at +20 Mult reset by a face card: worth 0.01 a Mult, but losing it all
        // costs no more than losing the joker (0.1)
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 20.0;
        let g = worths(&mut b, &[([0.01, 0.0, 0.0], -0.1)]);
        assert!((play_grown(&g, &mut b, "KS").long - 0.9f64.ln()).abs() < 1e-12);
    }

    #[test]
    fn in_the_blinds_ahead_a_fall_is_priced_near_and_far_and_the_parts_multiply() {
        // Ride the Bus at +7, worth 0.001 a Mult by Ante 8, losing it −0.05 there; in the blinds
        // ahead (80% to get through as it is) one more Mult shifts nothing, the step below (to
        // +5) nothing, past it to none −0.3 of the log-odds a Mult (its reset loses the boss's
        // flushes: `value::Ahead::joker`), losing it −2.
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 7.0;
        let mut g = worths(&mut b, &[([0.001, 0.0, 0.0], -0.05)]);
        g.ahead = log_odds(0.8, 300);
        std::sync::Arc::make_mut(&mut g.jokers)[0].ahead = AheadWorth { far: [0.3, 0.0, 0.0], knot: [5.0, 1.0, 0.0], gone: -2.0, ..Default::default() };
        // a hand without a face card grows it: Ante 8's ×1.001 only
        let up = play_grown(&g, &mut b, "2S");
        assert!((up.long - 1.001f64.ln()).abs() < 1e-12 && up.ahead == 0.0);
        // a face card's reset: ×0.993 by Ante 8, and the log-odds 5 × 0.3 lower
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 7.0;
        b.jokers[0].id = g.jokers[0].id;
        let reset = play_grown(&g, &mut b, "KS");
        assert!((reset.long - 0.993f64.ln()).abs() < 1e-12 && (reset.ahead + 1.5).abs() < 1e-12);
        // the round's value: the two parts multiplied, the chance ahead from 80% to σ(ln 4 − 1.5)
        let o = Outcome { won: 1.0, grown: reset, ..Default::default() };
        let ahead = chance_at(4f64.ln() - 1.5) / 0.8;
        assert!((g.value(&o) - 0.993 * ahead).abs() < 1e-9, "{}", g.value(&o));
        // losing it in both parts costs at most a round
        let w = &mut std::sync::Arc::make_mut(&mut g.jokers)[0];
        w.gone = -0.9;
        let gone = w.of(None);
        assert!((gone.long - 0.1f64.ln()).abs() < 1e-12 && gone.ahead == -2.0);
    }

    #[test]
    fn losing_a_joker_ahead_costs_at_least_its_numbers_at_none() {
        // Ride the Bus at +7: nothing a step down, −0.3 of the log-odds a Mult past +5. Where its
        // loss alone wasn't shown (`gone` 0) the reset still counts, floored at its numbers at
        // none (`value::Ahead::joker` takes the lower of the two)
        let mut w = AheadWorth { far: [0.3, 0.0, 0.0], knot: [5.0, 1.0, 0.0], ..Default::default() };
        let start = [7.0, 1.0, 0.0];
        assert_eq!(w.of(&start, Some([0.0, 1.0, 0.0])), 0.0);
        w.gone = w.loss(0.0, &start);
        assert!((w.at_none(&start) + 1.5).abs() < 1e-12);
        assert!((w.of(&start, Some([0.0, 1.0, 0.0])) + 1.5).abs() < 1e-12 && (w.of(&start, None) + 1.5).abs() < 1e-12);
    }

    #[test]
    fn several_falls_multiply_and_growth_never_passes_a_sure_pass() {
        // Three jokers each reset: by Ante 8 each leaves the run at ×0.5, in the blinds ahead
        // (60% as it is) each shifts the log-odds by −1. Added as shares they'd cost more than a
        // round (−1.5 by Ante 8 alone), floored at a lost round's nothing; as the parts combine,
        // the won round keeps ×0.125 of its value by Ante 8 and the chance σ(ln 1.5 − 3) / 0.6
        let g = RoundGoals { ahead: log_odds(0.6, 300), ..Default::default() };
        let o = Outcome { won: 1.0, grown: Grown { long: 3.0 * 0.5f64.ln(), ahead: -3.0, used: 0.0 }, ..Default::default() };
        let v = g.value(&o);
        assert!(v > 0.0 && (v - 0.125 * chance_at(1.5f64.ln() - 3.0) / 0.6).abs() < 1e-9, "{v}");
        // however much the jokers grow, getting through counts at most as a sure pass: 1 / 0.6
        let big = Outcome { won: 1.0, grown: Grown { ahead: 50.0, ..Default::default() }, ..Default::default() };
        assert!(g.value(&big) <= 1.0 / 0.6 + 1e-12 && g.value(&big) > 1.0 / 0.6 - 1e-9);
        // and a lost round is nothing
        assert_eq!(g.value(&Outcome { won: 0.0, ..big }), 0.0);
    }

    #[test]
    fn an_outcome_from_mid_round_is_valued_against_the_analysis_start() {
        // Ride the Bus at +7 (0.001 a Mult by Ante 8; in the blinds ahead, 80% as it is, 0.2 of
        // the log-odds a Mult up, 0.3 down past +5), reset by a King earlier in the round. An
        // outcome from that board starts where the reset left the jokers (`at`), so a later
        // hand's +1 is valued where the chance now is, not as if from the start
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 7.0;
        let mut g = worths(&mut b, &[([0.001, 0.0, 0.0], -0.05)]);
        g.ahead = log_odds(0.8, 300);
        std::sync::Arc::make_mut(&mut g.jokers)[0].ahead = AheadWorth { up: [0.2, 0.0, 0.0], far: [0.3, 0.0, 0.0], knot: [5.0, 1.0, 0.0], gone: -2.0, ..Default::default() };
        let reset = play_grown(&g, &mut b, "KS");
        assert_eq!(g.at(&b), reset);
        // a hand of no face card from there: +1 Mult, from none
        let was = g.jokers_now(&b).unwrap();
        let mut after = b.clone();
        let o = score::score(&after, &Card::parse_list("2S").unwrap(), &[], &mut Unlucky, false);
        after.after_hand(&o);
        let step = g.grown(&was, &after);
        assert!((step.ahead - 0.3).abs() < 1e-12, "{step:?}");
        let v = |gr: Grown| g.value(&Outcome { won: 1.0, grown: gr, ..Default::default() });
        assert!((g.grown_worth(&was, &after) - (v(reset + step) - v(reset))).abs() < 1e-12);
        // the same step from the start would be worth another amount: the chance isn't linear
        assert!((g.grown_worth(&was, &after) - (v(step) - v(Grown::default()))).abs() > 1e-3);
        // and an outcome played on from that board starts at it
        let deck: Vec<Card> = standard_deck();
        let start = RoundStart { hand: Card::parse_list("2S 3H").unwrap(), deck, hand_size: 2, hands: 1, discards: 0, scored: 0.0, target: 1.0, fresh: false, ..Default::default() };
        b.goals = Some(g.clone());
        let outs = outcomes_after(&b, &start, &Move::Play(vec![0]), 0..1, 7, &[]);
        assert!(outs[0].won == 1.0 && (outs[0].grown.ahead - (reset.ahead + 0.3)).abs() < 1e-12, "{:?}", outs[0].grown);
    }

    #[test]
    fn without_the_floor_a_fall_is_linear_and_using_up_a_fallen_joker_earns_nothing() {
        // The growth runs' second pass (`JokerWorth::floor` off): an Ice Cream from 100 Chips that
        // fell to 5 in earlier rounds melts: used up counts as its numbers at none (0 Chips), so
        // the melt costs its last 5 Chips, not a gain back up to `gone`
        let mut b = sample_board(&["j_ice_cream"]);
        b.jokers[0].extra.chips = 100.0;
        let mut g = worths(&mut b, &[([0.0, 0.0, 0.001], -0.3)]);
        let free = |g: &mut RoundGoals| std::sync::Arc::make_mut(&mut g.jokers).iter_mut().for_each(|w| w.floor = false);
        free(&mut g);
        b.jokers[0].extra.chips = 5.0;
        assert!((play_grown(&g, &mut b, "2S").long - (0.9f64 / 0.905).ln()).abs() < 1e-12);
        assert!(b.jokers.is_empty());
        // Ride the Bus at +20 Mult reset: all 20 Mult, past what losing the joker is worth
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 20.0;
        let mut g = worths(&mut b, &[([0.01, 0.0, 0.0], -0.1)]);
        free(&mut g);
        assert!((play_grown(&g, &mut b, "KS").long - 0.8f64.ln()).abs() < 1e-12);
    }

    #[test]
    fn playing_on_adds_what_the_hand_more_leaves_over_winning_now() {
        // Square Joker at 0.01 a Chip and Ride the Bus at +10, 0.001 a Mult. Winning now with a
        // 4-card play that scores a King grows Square and resets Ride the Bus; a 4-card play with
        // no face card first grows Square once more and Ride the Bus by 1, and playing on can
        // win with a play that spares the reset: it adds Square's 4 Chips, Ride the Bus's +1 and
        // the reset, joker by joker (Square's growth doesn't hide the reset). Winning with no
        // face card: only the hand more's growth.
        let hand = Card::parse_list("KS KH 9S 9D 2C 3H 4D 7C").unwrap();
        let mut b = sample_board(&["j_square", "j_ride_the_bus"]);
        b.jokers[1].mult = 10.0;
        let g = worths(&mut b, &[([0.0, 0.0, 0.01], -1.0), ([0.001, 0.0, 0.0], -0.1)]);
        let grow = [2, 3, 4, 5];
        let adds = playing_on_adds(&b, &g, &hand, &grow, &[0, 1, 2, 3], (&b, &hand, &[0, 1, 2, 3], &[])).unwrap().0;
        let mut spared = b.clone();
        (spared.jokers[0].extra.chips, spared.jokers[1].mult) = (8.0, 11.0);
        let mut won = b.clone();
        (won.jokers[0].extra.chips, won.jokers[1].mult) = (4.0, 0.0);
        let want = g.gain(g.at(&won), Outcome { grown: g.at(&spared) - g.at(&won), ..Default::default() });
        assert!(adds > 0.0 && (adds - want).abs() < 1e-12, "{adds} {want}");
        // the win spares Ride the Bus itself (no face card scored; the King the play holds
        // doesn't score in its Pair of 9s): the hand more's growth alone
        let (mut then, mut won) = (b.clone(), b.clone());
        (then.jokers[0].extra.chips, then.jokers[1].mult) = (8.0, 12.0);
        (won.jokers[0].extra.chips, won.jokers[1].mult) = (4.0, 11.0);
        let want = g.gain(g.at(&won), Outcome { grown: g.at(&then) - g.at(&won), ..Default::default() });
        let adds = playing_on_adds(&b, &g, &hand, &[0, 2, 3, 4], &grow, (&b, &hand, &grow, &[])).unwrap().0;
        assert!(adds > 0.0 && (adds - want).abs() < 1e-12, "{adds} {want}");
    }

    #[test]
    fn the_gate_plays_the_finishs_consumables_after_the_play_too() {
        // Square Joker (0.01 a Chip) and Constellation (0.01 a ×Mult). Winning now is the
        // finish as it would be played: a Planet used first (Constellation ×0.1), then Two Pair.
        // The win after a 4-card play uses the Planet too, so playing on adds Square's 4 Chips
        // and not less by the Planet's ×0.1, which both sides get.
        let hand = Card::parse_list("KS KH 9S 9D 2C 3H 4D 7C").unwrap();
        let mut b = sample_board(&["j_square", "j_constellation"]);
        b.jokers[1].x_mult = 1.0;
        let mut g = worths(&mut b, &[([0.0, 0.0, 0.01], -1.0), ([0.0, 0.01, 0.0], -0.1)]);
        g.dollar = 0.0;
        b.goals = Some(g.clone());
        let planet = Use { name: "Jupiter".into(), key: "c_jupiter".into(), planet: true, ..Default::default() };
        let (fb, fh) = planet.apply(&b, &hand).unwrap();
        assert!((fb.jokers[1].x_mult - 1.1).abs() < 1e-12);
        let (two_pair, junk) = ([0, 1, 2, 3], [4, 5, 6, 7]);
        let adds = playing_on_adds(&b, &g, &hand, &junk, &two_pair, (&fb, &fh, &two_pair, std::slice::from_ref(&planet))).unwrap().0;
        let (mut won, mut then, mut unplanned) = (b.clone(), b.clone(), b.clone());
        (won.jokers[0].extra.chips, won.jokers[1].x_mult) = (4.0, 1.1);
        (then.jokers[0].extra.chips, then.jokers[1].x_mult) = (8.0, 1.1);
        (unplanned.jokers[0].extra.chips, unplanned.jokers[1].x_mult) = (8.0, 1.0);
        let want = g.gain(g.at(&won), Outcome { grown: g.at(&then) - g.at(&won), ..Default::default() });
        assert!((adds - want).abs() < 1e-12, "{adds} {want}");
        // the Planet on winning now's side alone would count against playing on
        let one_sided = g.gain(g.at(&won), Outcome { grown: g.at(&unplanned) - g.at(&won), ..Default::default() });
        assert!(adds > one_sided + 1e-6, "{adds} {one_sided}");
        // a play that spends a card the finish plays: the win after it plays that card again
        // (the estimate's convention), the Planet on both sides still
        let spent = playing_on_adds(&b, &g, &hand, &[0, 4, 5, 6], &two_pair, (&fb, &fh, &two_pair, std::slice::from_ref(&planet))).unwrap().0;
        assert!((spent - adds).abs() < 1e-12, "{spent} {adds}");
        // A consumable that changes cards: two 8s made Queens, so the finish (Two Pair, 9s and
        // Queens, as the hand the consumable left) scores face cards and resets Ride the Bus at
        // +10. Playing on uses it again before its win; the reset there is the one playing on
        // can spare, so it adds Ride the Bus's +11 over the reset, as the gate before 2642a81
        // counted the finish's reset. Indexed into the hand before the consumable, the finish
        // would be the 8s' Two Pair and reset nothing.
        let hand = Card::parse_list("9S 9D 8C 8D 2C 3H 4D 7C").unwrap();
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 10.0;
        let g = worths(&mut b, &[([0.001, 0.0, 0.0], -0.1)]);
        b.goals = Some(g.clone());
        let queens = Use { name: "Queens".into(), key: "c_test".into(), swap: vec![(Card::parse("8C").unwrap(), Card::parse("QC").unwrap()), (Card::parse("8D").unwrap(), Card::parse("QD").unwrap())], ..Default::default() };
        let (fb, fh) = queens.apply(&b, &hand).unwrap();
        assert_ne!(fh, hand);
        let adds = playing_on_adds(&b, &g, &hand, &[4, 5, 6, 7], &[0, 1, 2, 3], (&fb, &fh, &[0, 1, 2, 3], std::slice::from_ref(&queens))).unwrap().0;
        let (mut won, mut spared) = (b.clone(), b.clone());
        (won.jokers[0].mult, spared.jokers[0].mult) = (0.0, 11.0);
        let want = g.gain(g.at(&won), Outcome { grown: g.at(&spared) - g.at(&won), ..Default::default() });
        assert!((adds - want).abs() < 1e-12, "{adds} {want}");
        // the plain win (no consumable on either side): the hand more's +1 alone
        let plain = playing_on_adds(&b, &g, &hand, &[4, 5, 6, 7], &[0, 1, 2, 3], (&b, &hand, &[0, 1, 2, 3], &[])).unwrap().0;
        assert!(adds > plain + 1e-6, "{adds} {plain}");
    }

    /// Loyalty Card (×4 on every 6th hand) with Joker, after `played` hands, counted only by its
    /// counter in the blinds still ahead: +3 of the log-odds at 3 (its ×4 lands on the boss), none
    /// elsewhere, from a reference at even odds
    fn loyalty_board(played: i64) -> (Board, RoundGoals) {
        let mut b = sample_board(&["j_loyalty_card", "j_joker"]);
        b.hands_played = played;
        for (i, j) in b.jokers.iter_mut().enumerate() {
            j.id = i as u32 + 1;
        }
        let j = &b.jokers[0];
        let start = j.counter(played).unwrap();
        let at = (0..6).map(|v| (v as f64, if v == 3 { 3.0 } else { 0.0 })).collect();
        let ahead = AheadWorth { counter: Some(CounterWorth { start, at }), ..Default::default() };
        let w = JokerWorth::new(j, played, [0.0; 3], 0.0, true, ahead);
        let g = RoundGoals { jokers: std::sync::Arc::new(vec![w]), ..Default::default() };
        b.goals = Some(g.clone());
        (b, g)
    }

    #[test]
    fn yoricks_count_by_ante_8_is_progress_toward_its_next_step() {
        // Yorick (×1 Mult every 23 cards discarded) worth 0.4 a ×Mult by Ante 8, 3 cards from its
        // next step: each card discarded is a 23rd of a ×Mult there, the discard that crosses
        // the step included (it gets a 23rd for each of its cards, not the whole ×1), so a
        // discard's worth grows with its cards across the step. Fails where the numbers alone
        // are counted (2 cards nothing, 3 the whole step).
        let mut b = sample_board(&["j_yorick"]);
        b.jokers[0].id = 1;
        b.jokers[0].yorick_discards = 3.0;
        b.discards_left = 3;
        let w = JokerWorth::new(&b.jokers[0], b.hands_played, [0.0, 0.4, 0.0], -0.5, true, Default::default());
        let g = RoundGoals { jokers: std::sync::Arc::new(vec![w]), ..Default::default() };
        b.goals = Some(g.clone());
        let was = g.jokers_now(&b).unwrap();
        let worth = |n: usize| {
            let mut a = b.clone();
            a.discard(&Card::parse_list("2C 3D 4H 5S 7C").unwrap()[..n]);
            g.grown(&was, &a).long
        };
        let card = (1.0f64 + 0.4 / 23.0).ln();
        for n in 1..=5 {
            let want = (1.0 + 0.4 * n as f64 / 23.0).ln();
            assert!((worth(n) - want).abs() < 1e-9, "{n} cards: {} against {want}", worth(n));
        }
        assert!(worth(1) > 0.0 && (worth(1) - card).abs() < 1e-9);
    }

    #[test]
    fn the_look_ahead_opens_where_the_hand_more_lands_a_counter_not_where_winning_now_does() {
        // A Pair of Aces wins; every hand moves Loyalty Card's counter one on. At counter 1,
        // winning now leaves it at 2 and a hand first at 3, where its ×4 lands on the boss: the
        // look-ahead opens. At counter 2, winning now lands it and a hand more takes it past: it
        // stays shut. Fails where the gate reads only what one play changes (the step winning
        // now takes too: open at 2, shut at 1).
        let hand = Card::parse_list("AS AH 2C 3D 5H 7S 9C JD").unwrap();
        let win = vec![0, 1];
        for (counter, opens) in [(1, true), (2, false)] {
            let (b, g) = loyalty_board(counter);
            assert_eq!(b.jokers[0].counter(b.hands_played), Some(counter as f64));
            let need = score::score(&b, &Card::parse_list("AS AH").unwrap(), &hand[2..], &mut Unlucky, false).score - 1.0;
            let grow = growth_play(&HandParts::new(&b, &hand), &g, need, &win, (&b, &hand, &win, &[]));
            assert_eq!(grow.is_some(), opens, "counter {counter}: {grow:?}");
            if let Some(v) = grow {
                assert!(v.iter().all(|i| !win.contains(i)), "{v:?}");
            }
        }
    }

    #[test]
    fn the_simulated_player_spends_a_hand_to_land_loyalty_cards_x_mult_in_the_boss() {
        // Mid-round, a win on the table and 4 hands left: at counter 1 the simulated player plays
        // a hand that doesn't win first (its ×4 then lands on the boss), at counter 2 it wins now.
        let hand = Card::parse_list("AS AH 2C 3D 5H 7S 9C JD").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let win = vec![0, 1];
        for (counter, plays_on) in [(1, true), (2, false)] {
            let (b, _) = loyalty_board(counter);
            let target = score::score(&b, &Card::parse_list("AS AH").unwrap(), &hand[2..], &mut Unlucky, false).score - 1.0;
            let on = play_on_instead(&HandParts::new(&b, &hand), &deck, 4, 0, 0.0, target, 8, &win, None, &[], &[], &Rng::new(3));
            match on {
                Some(Action::Play(v, _)) if plays_on => assert!(v.iter().all(|i| !win.contains(i)), "{v:?}"),
                None if !plays_on => {}
                _ => panic!("counter {counter}: {on:?}"),
            }
        }
    }

    #[test]
    fn a_line_is_the_play_once_then_the_best_play_on_the_board_it_leaves() {
        // Ride the Bus at +1: the Pair of 2s spares it, and the hands after it are played as the
        // policy plays them (the Kings, which still score most), not as the 2s again
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 1.0;
        let hand = Card::parse_list("KS KH KD 2C 2H 5D").unwrap();
        let twos = [3, 4];
        let mut after = b.clone();
        after.hands_left = 3;
        let o = score::score(&after, &[hand[3], hand[4]], &[hand[0], hand[1], hand[2], hand[5]], &mut Unlucky, false);
        let _ = after.after_hand(&o);
        let best = best_play(&after, &hand).unwrap();
        assert!(best.cards.contains(&0), "the Kings: {:?}", best.cards);
        let line = line_pace(&b, &hand, &twos, 3);
        assert!((line - o.score - playing_on(&after, &hand, &best, 2)).abs() < 1e-6, "{line}");
        // more than the 2s three times over
        assert!(line > 3.0 * o.score * 1.5, "{line} against {}", o.score);
        // a junk hand that moves no joker (a plain Joker) is followed by the best play too
        let plain = sample_board(&["j_joker"]);
        let junk = [5];
        let o = score::score(&plain, &[hand[5]], &[hand[0], hand[1], hand[2], hand[3], hand[4]], &mut Unlucky, false);
        let best = best_play(&plain, &hand).unwrap();
        let mut after = plain.clone();
        after.hands_left = 3;
        let _ = after.after_hand(&o);
        let want = o.score + playing_on(&after, &hand, &best_play(&after, &hand).unwrap(), 2);
        assert!((line_pace(&plain, &hand, &junk, 3) - want).abs() < 1e-6);
        assert!(line_pace(&plain, &hand, &junk, 3) > o.score + 2.0 * best.floor - 1e-6);
    }

    #[test]
    fn the_sparing_play_is_the_best_one_that_grows_the_jokers_clearly_more() {
        // Ride the Bus at +10 (0.01 a Mult): the policy's Pair of Kings scores face cards and
        // resets it; of the plays that don't, the Pair of Nines scores most, and the lone 2 and
        // 3 it can spare go with it (Ride the Bus reads only the cards that score)
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 10.0;
        let g = worths(&mut b, &[([0.01, 0.0, 0.0], -0.1)]);
        let hand = Card::parse_list("KS KH 9S 9D 2C 3H").unwrap();
        let was = g.jokers_now(&b).unwrap();
        let (idx, spare) = sparing_play(&b, &Scorer::of(&b), &g, &was, &hand, &plays_tried(&b, &hand), &[0, 1], 3).unwrap();
        let named = |v: &[usize]| {
            let mut v: Vec<String> = v.iter().map(|&i| hand[i].label()).collect();
            v.sort();
            v
        };
        assert_eq!(named(&idx), named(&[2, 3]));
        assert!(spare.len() > idx.len() && spare.iter().all(|&i| i >= 2), "{:?}", named(&spare));
        // a play that already grows it has nothing clearly better beside it
        assert!(sparing_play(&b, &Scorer::of(&b), &g, &was, &hand, &plays_tried(&b, &hand), &[2, 3], 3).is_none());
    }

    #[test]
    fn the_spare_steps_decide_as_the_rule_on_all_futures() {
        // the steps' rule read on all 16 futures of each line: turned down after 4 when worth
        // less than the policy's play over them, after 8 when worth no more; the policy's
        // futures stopped early never change that (values from a few levels, so ties and the
        // lost rounds' 0 come up often)
        let mut rng = Rng::new(0x5ba2e);
        let (mut stopped, mut taken) = ([0; 2], 0);
        for _ in 0..4000 {
            let levels = [0.0, 0.0, 1.0, 1.02, 1.5];
            let mut draw = || levels[rng.below(levels.len())];
            let (k, sp): (Vec<f64>, Vec<f64>) = (0..SPARE_ROLLOUTS).map(|_| (draw(), draw())).unzip();
            let sum = |v: &[f64], n: usize| v[..n].iter().sum::<f64>();
            let want = !(sum(&sp, 4) < sum(&k, 4) || sum(&sp, 8) <= sum(&k, 8));
            // the policy's futures the steps need: up to the first whose partial sum turns the
            // sparing play down
            let first = (0..4).find(|&i| sum(&k, i + 1) > sum(&sp, 4)).or_else(|| (sum(&sp, 4) >= sum(&k, 4)).then(|| (4..8).find(|&i| sum(&k, i + 1) >= sum(&sp, 8))).flatten());
            let mut asked = 0;
            let got = spare_futures(|r| sp[r].to_vec(), |i| {
                asked += 1;
                k[i]
            });
            assert_eq!(got.is_some(), want, "{k:?} {sp:?}");
            if let Some([gk, gs]) = got {
                assert_eq!((gk, gs), (k.clone(), sp.clone()));
                taken += 1;
            } else {
                let i = first.expect("turned down by a step");
                assert_eq!(asked, i + 1, "stopped at the policy's future that decides: {k:?} {sp:?}");
                if i % 4 < 3 {
                    stopped[i / 4] += 1;
                }
            }
        }
        // stops before a step's last future come up in both steps
        assert!(stopped.iter().all(|&n| n > 0) && taken > 0, "{stopped:?} {taken}");
    }

    #[test]
    fn the_sparing_play_is_weighed_behind_the_target() {
        // Ride the Bus at +30 (0.01 a Mult): the policy's Pair of Kings resets it; with the
        // round's target past what either line scores by the pace (`line_pace`), so the round
        // wins only by its draws, the sparing play (the Nines, no face card) is still weighed
        // and taken: it keeps the Mult in the rounds that are won (the target test turned it
        // down before 2026-12-03)
        let mut b = sample_board(&["j_ride_the_bus"]);
        b.jokers[0].mult = 30.0;
        let g = worths(&mut b, &[([0.01, 0.0, 0.0], -0.3)]);
        b.goals = Some(g);
        let hand = Card::parse_list("KS KH 9S 9D 2C 3H 5D 7C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let parts = HandParts::new(&b, &hand);
        let kings = [0, 1];
        let nines = [2, 3];
        let (hands, discards) = (3, 1);
        let paces = (line_pace(&b, &hand, &nines, hands), line_pace(&b, &hand, &kings, hands));
        assert!(paces.0 >= paces.1, "{paces:?}");
        let target = 1.1 * paces.0;
        let spare = spare_instead(&b, &parts, &deck, hands, discards, 0.0, target, 8, &kings, &[], &[], &Rng::new(7));
        let spare = spare.expect("the sparing play weighed and taken behind the target");
        assert!(spare.iter().all(|&i| hand[i].rank.0 < 11), "{spare:?}");
    }

    #[test]
    fn the_round_plays_on_the_board_a_discard_leaves() {
        // Hit the Road grows ×0.5 for each Jack discarded (card.lua, discard context): the
        // hands after that discard score with it, on the same draws
        let hand = Card::parse_list("JS JH JD JC 2S 3H 5D 7C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let start = RoundStart { hand, deck, hand_size: 8, hands: 2, discards: 1, scored: 0.0, target: 1e12, fresh: false, ..Default::default() };
        let b = sample_board(&["j_hit_the_road"]);
        let mut off = b.clone();
        off.jokers[0].debuff = true;
        let first = Move::Discard(vec![0, 1, 2, 3]);
        let with = outcomes_after(&b, &start, &first, 0..50, 3, &[]);
        let without = outcomes_after(&off, &start, &first, 0..50, 3, &[]);
        for (w, o) in with.iter().zip(&without) {
            assert!(w.total >= 3.0 * o.total - 1.0, "×3 after four Jacks: {} vs {}", w.total, o.total);
        }
    }

    #[test]
    fn the_serpent_draws_three_cards_whatever_the_hand_holds() {
        // state_events.lua `G.FUNCS.draw_from_deck_to_hand`: once a hand was played or a discard
        // used, The Serpent draws 3 cards (or what the deck has), past the hand size too; not the
        // first deal; disabled it draws as any blind. Kings only, with Baron (x1.5 for each King held), so
        // what the round's last hand scores tells how many cards were held. Fails where the
        // draw fills the hand to its size, in the round's first move or in those after it
        let king = Card::parse("KS").unwrap();
        let mut b = sample_board(&["j_baron"]);
        b.blind.key = "bl_serpent".into();
        let kings = |n: usize| best_play(&b, &vec![king; n]).unwrap().mean;
        let round = |hands: i64, discards: i64, deck: usize| RoundStart { hand: vec![king; 8], deck: vec![king; deck], hand_size: 8, hands, discards, scored: 0.0, target: 1e300, fresh: false, ..Default::default() };
        let total = |b: &Board, s: &RoundStart, m: Move| outcomes_after(b, s, &m, 0..1, 1, &[])[0].total;
        // one card thrown: 7 held and 3 drawn; five thrown: 3 and 3; two cards left in the deck
        assert_eq!(total(&b, &round(1, 1, 30), Move::Discard(vec![0])), kings(10));
        assert_eq!(total(&b, &round(1, 1, 30), Move::Discard(vec![0, 1, 2, 3, 4])), kings(6));
        assert_eq!(total(&b, &round(1, 1, 2), Move::Discard(vec![0])), kings(9));
        // five played: a hand of 6 next
        let first = score::score(&b, &[king; 5], &[king; 3], &mut Unlucky, false).score;
        let after = total(&b, &round(2, 0, 30), Move::Play(vec![0, 1, 2, 3, 4]));
        let mut second = b.clone();
        second.hands_left = 1;
        assert!((after - first - best_play(&second, &[king; 6]).unwrap().mean).abs() < 1e-6 * after, "{after}");
        // a fresh round is dealt its hand size, then each of the player's own plays draws 3
        let fresh = RoundStart { hand: vec![], fresh: true, blind: "bl_serpent".into(), ..round(3, 0, 38) };
        let (mut held, mut sum) = (8, 0.0);
        for _ in 0..3 {
            let p = best_play(&b, &vec![king; held]).unwrap();
            sum += p.mean;
            held = held + 3 - p.cards.len();
        }
        assert!((round_results(&b, &fresh, 0..1, 1)[0].total - sum).abs() < 1e-6 * sum, "{sum}");
        // the player's own first move is dealt the same cards as that move given (`outcomes_played`)
        let mixed = sample_board(&["j_joker", "j_jolly"]);
        let mixed = Board { blind: b.blind.clone(), ..mixed };
        let hand = Card::parse_list("AS KH JD 9C 7S 5D 4H 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let start = RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 2, discards: 1, scored: 0.0, target: 900.0, fresh: false, ..Default::default() };
        let Action::Discard(own) = decide(&mixed, &hand, &deck, 2, 1, 900.0, 8) else { panic!("it digs") };
        let totals = |o: Vec<Outcome>| o.iter().map(|o| o.total).collect::<Vec<_>>();
        assert_eq!(totals(outcomes_played(&mixed, &start, 0..20, 3, &[])), totals(outcomes_after(&mixed, &start, &Move::Discard(own), 0..20, 3, &[])));
        // disabled (Chicot, Luchador): back to the hand size
        let mut off = b.clone();
        off.blind.disabled = true;
        assert_eq!(total(&off, &round(1, 1, 30), Move::Discard(vec![0, 1, 2, 3, 4])), kings(8));
    }

    #[test]
    fn at_the_serpent_the_player_throws_one_card_at_a_time() {
        // Three cards come however many are thrown or played, so a dig throws one card, a junk
        // hand is one card and a play isn't topped up; each dig sees 3 cards, and a later hand is
        // made of the cards the ones before leave. Fails where any of them counts on a refill
        let hand = Card::parse_list("AS AH 7D 5C 3H 9S KC 2D").unwrap();
        let b = sample_board(&["j_joker"]);
        let mut serpent = b.clone();
        serpent.blind.key = "bl_serpent".into();
        assert_eq!(with_fillers(&b, &hand, &[0, 1]).len(), 5);
        assert_eq!(with_fillers(&serpent, &hand, &[0, 1]), vec![0, 1]);
        let digs = |b: &Board| [1, 0].map(|discards| dig_for(&HandParts::new(b, &hand), 0b11, &[], discards).unwrap().0);
        assert_eq!(digs(&b).map(|d| d.len()), [5, 5]);
        assert_eq!(digs(&serpent), [vec![7], vec![7]], "the 2 of Diamonds alone");
        assert_eq!(fallback_toss(&HandParts::new(&serpent, &hand), &[0, 1], &[]), vec![7]);
        // one card away, 5 fits in a pile of 44: 3 cards a dig, not 4
        let deck = standard_deck();
        let one = made_up(&Pile::of(&deck, Default::default()), HandType::Straight, 4, &[(0..5, 1)]);
        assert_eq!(aim_odds(&one, 44, 8, 2, Some(3)), draw_odds(&[(5, 1)], 44, 6));
        assert_eq!(aim_odds(&one, 44, 8, 2, None), draw_odds(&[(5, 1)], 44, 8));
        // playing on: the Pair of Aces once, then what's left makes King high and 9 high
        let pair = best_play(&serpent, &hand).unwrap();
        let on = |b: &Board| playing_on(b, &hand, &best_play(b, &hand).unwrap(), 3);
        assert!((on(&b) - 3.0 * pair.mean).abs() < 1e-9);
        let high = |cards: &str| best_play(&serpent, &Card::parse_list(cards).unwrap()).unwrap().mean;
        assert!((on(&serpent) - pair.mean - high("KC") - high("9S")).abs() < 1e-9, "{}", on(&serpent));
    }

    #[test]
    fn at_the_serpent_a_discard_that_would_cost_the_best_hand_isnt_made() {
        // Blackboard triples Mult while every card held is a Spade or a Club: a Pair of Aces (levelled,
        // so nothing beats a Pair) played with the three red cards holds three black ones. A discard draws
        // three more, most often a red one too many to play along, and the x3 is gone: the player
        // plays. With a Joker in its place nothing reads the cards held, and it digs. Fails without
        // `dig_shrinks`
        let hand = Card::parse_list("AS AC 9H 7D 5H KC TS 8C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let act = |key: &str| {
            let mut b = sample_board(&[key]);
            b.blind.key = "bl_serpent".into();
            b.levels[HandType::Pair as usize].mult = 500.0;
            decide(&b, &hand, &deck, 4, 2, 1e9, 8)
        };
        let (black, joker) = (act("j_blackboard"), act("j_joker"));
        assert!(matches!(&black, Action::Play(v, false) if (0..5).all(|i| v.contains(&i))), "{black:?}");
        assert!(matches!(&joker, Action::Discard(v) if v.len() == 1), "{joker:?}");
    }

    #[test]
    fn a_big_hand_at_the_serpent_lists_the_one_card_digs() {
        // The moves of a hand of more than 12 cards come from its structure: under The Serpent
        // every card alone, played or discarded, is among them, as each draws 3 like any other move.
        // Fails where only the 5-card digs are listed
        let hand = Card::parse_list("AS AH KS KH 9C 9D 7S 6H 5C 4D 3S 2H QC").unwrap();
        assert!(hand.len() > ALL_MOVES_MAX);
        let mut b = sample_board(&["j_joker"]);
        let singles = |b: &Board| {
            let m = big_hand_moves(b, std::slice::from_ref(&hand), &standard_deck(), 3, &[]);
            (0..hand.len()).filter(|&i| m.contains(&Move::Discard(vec![i])) && m.contains(&Move::Play(vec![i]))).count()
        };
        assert_eq!(singles(&b), 0);
        b.blind.key = "bl_serpent".into();
        assert_eq!(singles(&b), hand.len());
    }

    #[test]
    fn a_stone_card_pairs_with_nothing_kept() {
        // A Stone card has no rank or suit (card.lua `Card:get_id`, `Card:is_suit`), so the A♥
        // beside one with an Ace's front is still junk to throw in, and two Spades beside one with
        // a Spade's front aren't three to keep for a flush. Fails if either reads the Stone's front.
        let b = sample_board(&["j_joker"]);
        let of = |stone: &str| with_fillers(&b, &Card::parse_list(&format!("KS KH AH 5S 3S {stone}")).unwrap(), &[0, 1]);
        assert_eq!(of("AS:stone"), of("9D:stone"));
        assert_eq!(of("AS:stone").len(), 5);
    }

    #[test]
    fn a_stone_card_is_thrown_after_the_lower_cards() {
        // A Stone card is worth 50 Chips (card.lua `Card:get_chip_bonus`), more than an Ace:
        // whatever its front, it's thrown last (gap 24)
        let b = sample_board(&["j_joker"]);
        for front in ["2C", "AS"] {
            let hand = Card::parse_list(&format!("{front}:stone KS AH 5D")).unwrap();
            let parts = HandParts::new(&b, &hand);
            assert_eq!(throw_order(&parts, &[0, 1, 2, 3]), vec![3, 1, 2, 0]);
            assert_eq!(dig_for(&parts, 0b100, &[], 1), Some((vec![3, 1, 0], false)));
            // debuffed (The Pillar) it scores nothing and helps no hand: thrown first
            let mut dead = hand.clone();
            dead[0].debuff = true;
            assert_eq!(throw_order(&HandParts::new(&b, &dead), &[0, 1, 2, 3]), vec![0, 3, 1, 2]);
        }
    }

    #[test]
    fn a_debuffed_joker_steers_no_play() {
        // A Half Joker reads how many cards are played, so a short play isn't topped up with
        // junk while it acts; debuffed (perished) it does nothing in the game (card.lua
        // `Card:calculate_joker` returns nothing for a debuffed card), so the play takes the
        // same fillers as with no such joker (`kickers_matter`, `Board::has`)
        let hand = Card::parse_list("AS AH 7D 5C 3H 9S KC 2D").unwrap();
        let half = sample_board(&["j_half"]);
        assert_eq!(with_fillers(&half, &hand, &[0, 1]), vec![0, 1]);
        let mut dead = half.clone();
        dead.jokers[0].debuff = true;
        let filled = with_fillers(&dead, &hand, &[0, 1]);
        assert_eq!(filled.len(), 5, "{filled:?}");
        let plain = sample_board(&["j_joker"]);
        assert_eq!(filled, with_fillers(&plain, &hand, &[0, 1]));
        // The Psychic needs five cards while it acts; disabled (Chicot, Luchador) it doesn't
        // (blind.lua `Blind:debuff_hand` returns early on a disabled blind)
        let mut psychic = plain.clone();
        psychic.new_round("bl_psychic");
        assert_eq!(with_fillers(&psychic, &hand, &[0, 1]), vec![0, 1]);
        psychic.blind.disabled = true;
        assert_eq!(with_fillers(&psychic, &hand, &[0, 1]), filled);
        // A Raised Fist reads the held cards, so which ones a play keeps can matter; debuffed it
        // reads nothing (`score::held_read`, through the engine's `Answers`)
        let held = Card::parse_list("KS 9H 4C").unwrap();
        let mut fist = sample_board(&["j_raised_fist"]);
        assert!(score::held_read(&fist, &held));
        fist.jokers[0].debuff = true;
        assert!(!score::held_read(&fist, &held));
    }

    #[test]
    fn using_a_consumable_drops_its_cards_worth_drawing() {
        let seal = Card::parse_list("3S:blue").unwrap()[0];
        let mut b = sample_board(&["j_joker"]);
        b.goals = Some(RoundGoals { seen: vec![("c_cryptid".into(), seal, 0.5), ("c_talisman".into(), seal, 0.2)], ..Default::default() });
        let hand = Card::parse_list("3S:blue AH").unwrap();
        let used = Use { key: "c_cryptid".into(), swap: vec![(seal, seal)], add: vec![seal, seal], ..Default::default() };
        let (after, _) = used.apply(&b, &hand).unwrap();
        let g = after.goals.unwrap();
        assert_eq!(g.seen.len(), 1);
        assert_eq!(g.seen_gain(&[seal]), 0.2, "only the Talisman entry is left");
    }

    #[test]
    fn a_consumable_that_destroys_cards_leaves_the_hand_short() {
        // The Hanged Man on 2♣ and 4♦: the hand is short of them and your deck two cards
        // smaller; with one of them no longer in hand it can't be used.
        let mut b = sample_board(&["j_joker"]);
        b.playing_cards = 52;
        let hand = Card::parse_list("AS 2C KD 4D 9H").unwrap();
        let hang = Use { key: "c_hanged_man".into(), remove: vec![hand[1], hand[3]], ..Default::default() };
        assert_eq!(hang.removed_from(&hand, &[]), vec![1, 3]);
        let (after, h) = hang.apply(&b, &hand).unwrap();
        assert_eq!((h, after.playing_cards), (vec![hand[0], hand[2], hand[4]], 50));
        assert!(hang.apply(&b, &hand[2..]).is_none());
    }

    #[test]
    fn a_round_counts_the_deck_a_consumable_leaves_once_and_only_when_won() {
        // A consumable whose deck is worth 0.2 more (log) by Ante 8 used now than kept: a round
        // won with it is worth that much more, once however it's used (before the winning hand,
        // or first and the round played on from there), and a lost one nothing.
        let hand = Card::parse_list("AS AH AD AC KS 3S 2C 4D").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.same_kind(c))).collect();
        let mut b = sample_board(&["j_joker"]);
        b.goals = Some(RoundGoals::default());
        let start = |target: f64| RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target, fresh: false, ..Default::default() };
        let used = |long: f64| Use { key: "c_test".into(), swap: vec![(hand[6], hand[6])], long, ..Default::default() };
        let g = b.goals.clone().unwrap();
        let long = |target: f64, long: f64| sim_round_uses(&b, &start(target), &mut Rng::new(3), &[used(long)]).grown.used;
        assert!((long(100.0, 0.2) - 0.2).abs() < 1e-12);
        // used first, then the winning play: counted from the board's goals
        let (b2, h2) = used(0.2).apply(&b, &hand).unwrap();
        let s2 = RoundStart { hand: h2, ..start(100.0) };
        let win = Move::Play(vec![0, 1, 2, 3]);
        let value = |b: &Board, s: &RoundStart, m: &Move| g.value(&outcomes_after(b, s, m, 0..1, 7, &[])[0]);
        let (with, without) = (value(&b2, &s2, &win), value(&b, &start(100.0), &win));
        assert!((with / without - 0.2f64.exp()).abs() < 1e-9, "{with} {without}");
        assert_eq!(value(&b2, &RoundStart { target: 1e12, ..s2.clone() }, &win), 0.0);
        // used first, then a move that doesn't win yet: the player's later hands start from it
        let dig = Move::Discard(vec![5, 7]);
        let (with, without) = (value(&b2, &s2, &dig), value(&b, &start(100.0), &dig));
        assert!((with / without - 0.2f64.exp()).abs() < 1e-9, "counted once in a round played on: {with} {without}");
    }

    #[test]
    fn a_consumable_better_kept_is_used_for_score_only_when_the_round_needs_it() {
        // Every hand a level up lifts the best play. On pace without it, one whose deck is worth
        // less used now than kept stays held; one worth as much is used, and so is the first
        // where the round isn't on pace. Fails without `Use::long` in `use_if_better`.
        let hand = Card::parse_list("AS AH AD AC KS 3S 2C 4D").unwrap();
        let b = sample_board(&["j_joker"]);
        let used = |long: f64, need: f64| {
            let up = Use { key: "c_test".into(), levels: [1; 12], long, ..Default::default() };
            use_if_better(&mut b.clone(), &mut hand.clone(), &[up], &mut [false], need, 4).len()
        };
        assert_eq!((used(0.0, 100.0), used(-0.2, 100.0), used(-0.2, 1e9)), (1, 0, 1));
    }

    #[test]
    fn a_hand_short_since_its_last_draw_plays_as_it_is_when_the_player_moves_first() {
        // Two cards destroyed since the last draw, one hand and no discard left: the round is
        // played with the six cards held (a Pair of 2s), not on two more off a pile of Aces, for a
        // first move given or the player's own (`outcomes_played`, Best play's screens).
        let hand = Card::parse_list("2S 2H 4D 6C 8S TD").unwrap();
        let deck = Card::parse_list("AS AH AD AC").unwrap().repeat(5);
        let b = sample_board(&["j_joker"]);
        let start = RoundStart { hand, deck, hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e9, fresh: false, ..Default::default() }.dealt();
        assert_eq!(start.short, 2);
        let given = outcomes_after(&b, &start, &Move::Play(vec![0, 1]), 0..8, 7, &[]);
        let own = outcomes_played(&b, &start, 0..8, 7, &[]);
        assert!(given.iter().zip(&own).all(|(g, o)| g.total == o.total && o.total > 0.0), "{:?}", own.iter().map(|o| o.total).collect::<Vec<_>>());
    }

    #[test]
    fn a_consumable_used_mid_round_stops_counting_its_cards() {
        // The simulated player uses the consumable at its first decision (it lifts every hand a
        // level): drawing its "worth drawing" card later in the round then counts for nothing.
        let seal = Card::parse_list("3S:blue").unwrap()[0];
        let hand = Card::parse_list("AS AH KD 9C 7S 5H 4D 2C").unwrap();
        let mut deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit) && !(c.rank == seal.rank && c.suit == seal.suit)).collect();
        deck.push(seal);
        let mut b = sample_board(&["j_joker"]);
        b.goals = Some(RoundGoals { seen: vec![("c_test".into(), seal, 0.5)], ..Default::default() });
        let used = Use { key: "c_test".into(), levels: [1; 12], ..Default::default() };
        let start = RoundStart { hand, deck, hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1e9, fresh: false, ..Default::default() };
        let held = outcomes_after(&b, &start, &Move::Discard(vec![4, 5, 6, 7]), 0..200, 7, &[]);
        let spent = outcomes_after(&b, &start, &Move::Discard(vec![4, 5, 6, 7]), 0..200, 7, &[used]);
        assert!(held.iter().any(|o| o.seen > 0.0), "held: the card counts when drawn");
        assert!(spent.iter().all(|o| o.seen == 0.0), "used at the first decision: it never counts");
    }

    #[test]
    fn a_typical_hand_is_scored_as_a_hand_of_its_round() {
        // card.lua: Card Sharp's ×3 needs the hand type already played this round, Acrobat's the
        // round's final hand. The deals are a round's hands in turn: on 4 hands Card Sharp pays
        // where a deal repeats a type of the deals before it in its round (some of the 3 later
        // hands, never the first), Acrobat on 1 of 4; a board whose jokers read neither scores
        // each deal as a round's first hand, exactly.
        let deck = standard_deck();
        let typical = |keys: &[&str], hands: i64| {
            let mut b = sample_board(keys);
            b.hands_left = hands;
            typical_hands(&b, &deck, 8, 64, 5)
        };
        let first: Vec<f64> = {
            let b = sample_board(&["j_joker"]);
            let mut rng = Rng::new(5);
            let mut d = deck.clone();
            (0..64)
                .map(|_| {
                    shuffle(&mut d, &mut rng);
                    let p = best_play(&b, &d[..8]).unwrap();
                    let played: Vec<Card> = p.cards.iter().map(|&i| d[i]).collect();
                    let held: Vec<Card> = (0..8).filter(|i| !p.cards.contains(i)).map(|i| d[i]).collect();
                    crate::engine::score(&b, &played, &held, &mut Unlucky, false).score
                })
                .collect()
        };
        assert_eq!(typical(&["j_joker"], 4), first, "no joker reads the round: the first hand's score, exactly");
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let plain = mean(&typical(&["j_joker"], 4));
        let sharp = mean(&typical(&["j_joker", "j_card_sharp"], 4)) / plain;
        assert!(sharp > 1.2 && sharp < 2.5, "Card Sharp on the later hands that repeat a type, at most 3 of 4: {sharp}");
        assert_eq!(mean(&typical(&["j_joker", "j_card_sharp"], 1)), mean(&typical(&["j_joker"], 1)), "a round of one hand never plays a type again");
        let acrobat = mean(&typical(&["j_joker", "j_acrobat"], 4)) / plain;
        assert!((acrobat - 1.5).abs() < 0.25, "Acrobat's ×3 on the last of 4 hands: {acrobat}");
    }

    #[test]
    fn a_round_reached_later_meets_every_turn_of_loyalty_card() {
        // Four hands a round, no target: a Loyalty Card just made pays its ×4 on the run's 6th hand
        // (card.lua `Card:calculate_joker`), never in the next round played; in a round reached
        // later (`RoundStart::later`) on one of its hands in 4 rounds of every 6, wherever its count
        // stands now
        let data = crate::data::GameData::bundled();
        let plain = sample_board(&["j_joker"]);
        let next = RoundStart { deck: standard_deck(), hand_size: 8, hands: 4, discards: 0, target: 1e300, fresh: true, ..Default::default() };
        let later = RoundStart { later: Some(Later::default()), ..next.clone() };
        let totals = |b: &Board, start: &RoundStart| -> Vec<f64> { round_results(b, start, 0..36, 5).iter().map(|r| r.total).collect() };
        // without one nothing reads the count: the same rounds either way
        let without = totals(&plain, &next);
        assert_eq!(totals(&plain, &later), without);
        for played in [0, 1, 4, 5, 13] {
            let mut b = plain.clone();
            b.hands_played = played;
            b.jokers.push(Joker::made("j_loyalty_card", data, played).unwrap());
            assert_eq!(totals(&b, &next), without, "a new one in the next round, {played} hands played");
            let paid: Vec<bool> = totals(&b, &later).iter().zip(&without).map(|(x, y)| x != y).collect();
            for six in 0..6 {
                assert_eq!(paid[six * 6..][..6].iter().filter(|&&p| p).count(), 4, "rounds {six}×6 on, {played} hands played: {paid:?}");
            }
            // one you hold, its count further on now: its later rounds meet the turns as often
            b.hands_played = played + 3;
            let held = totals(&b, &later).iter().zip(&without).filter(|(x, y)| x != y).count();
            assert_eq!(held, 24, "{played} + 3 hands played");
        }
        // rounds dealt on from the 6th by their seed: the same rounds, the place in the cycle too
        let mut b = plain.clone();
        b.jokers.push(Joker::made("j_loyalty_card", data, 0).unwrap());
        let on = RoundStart { later: Some(Later { first: 7, ..Default::default() }), ..later.clone() };
        let from_7: Vec<f64> = round_results(&b, &on, 0..12, 5u64.wrapping_add(7 * 7919)).iter().map(|r| r.total).collect();
        assert_eq!(from_7, totals(&b, &later)[7..19]);
    }

    #[test]
    fn the_boss_alone_starts_where_the_chains_blinds_leave_loyalty_card() {
        // `chained_runs_from` plays the rounds before for the hands they take alone, on the chain's own
        // draws: with nothing else for them to leave, the boss alone is won on every run the chain gets
        // through it on (it has the runs the first round loses too), whatever `RoundStart::later` says
        let mut b = sample_board(&["j_joker", "j_loyalty_card"]);
        b.hands_played = 1;
        let start = |target: f64, later| RoundStart { deck: standard_deck(), hand_size: 8, hands: 4, discards: 0, target, fresh: true, later, ..Default::default() };
        let plain = Board { jokers: vec![b.jokers[0].clone()], ..b.clone() };
        let most = round_results(&plain, &start(1e300, None), 0..200, 5).iter().map(|r| r.total).fold(0.0, f64::max);
        // (a first round that takes from 1 to 4 hands by its deal)
        let first_target = most / 3.0;
        let rounds = [start(first_target, None), start(most, Some(Later::default()))];
        let taken: std::collections::BTreeSet<i64> = (0..200).map(|i| play_round(&b, &rounds[0], &mut round_rng(5, i, 0), &[]).1.hands_played - 1).collect();
        assert!(taken.len() >= 3, "{taken:?}");
        let alone = chained_runs_from(&b, &rounds, 1, 200, 5);
        let through = chained_runs(&b, &rounds, 200, 5);
        assert_eq!(through, chained_runs_played(&b, &rounds, 1, &[vec![]], 200, 5).remove(0));
        let first_won = chained_runs(&b, &rounds[..1], 200, 5);
        assert_eq!(through, alone.iter().zip(&first_won).map(|(a, f)| *a && *f).collect::<Vec<_>>());
        let won = |v: &[bool]| v.iter().filter(|&&w| w).count();
        assert!(won(&alone) > 20, "{}", won(&alone));
        let first = [start(most, None)];
        b.hands_played = 0;
        assert_eq!(chained_runs(&b, &first, 200, 5), chained_runs(&plain, &first, 200, 5));
        // the blind in play before it: the hands left in it and no more
        let last = Later { blinds: [Before { key: String::new(), target: 1e300, left: Some((1, 0, 8)) }].into(), first: 0 };
        assert_eq!(board_in_round(&b, &start(1.0, Some(last)), 0, 5).hands_played, 1);
    }

    #[test]
    fn a_blind_won_with_the_x4_leaves_the_next_none() {
        // The blind before known (`Later::blinds`): one the board only gets through on Loyalty
        // Card's ×4 ends on it, so the boss after it starts at the cycle's first hand and its 4
        // hands have no ×4; where any place counts as often it falls in 4 rounds of 6
        let mut b = sample_board(&["j_joker", "j_loyalty_card"]);
        b.hands_played = 2;
        let boss = RoundStart { deck: standard_deck(), hand_size: 8, hands: 4, discards: 0, target: 1e300, fresh: true, ..Default::default() };
        let plain = Board { jokers: vec![b.jokers[0].clone()], ..b.clone() };
        let most = round_results(&plain, &boss, 0..60, 5).iter().map(|r| r.total).fold(0.0, f64::max);
        // (from a count of 2 the ×4 is the blind's 4th hand: only it can score more than `most`)
        let after = |target: f64| RoundStart { later: Some(Later { blinds: [Before { key: "bl_big".into(), target, left: None }].into(), first: 0 }), ..boss.clone() };
        for i in 0..60 {
            // needed: spent, whether the round it is spent in is won or not
            assert_eq!(board_in_round(&b, &after(most * 1.01), i, 5).hands_played, 6, "round {i}");
            // not needed: one hand wins, the ×4 still ahead
            assert_eq!(board_in_round(&b, &after(1.0), i, 5).hands_played, 3, "round {i}");
        }
        let (spent, any) = (after(most * 1.01), RoundStart { later: Some(Later::default()), ..boss.clone() });
        let paid = |start: &RoundStart| round_results(&b, start, 0..60, 5).iter().zip(round_results(&plain, start, 0..60, 5)).filter(|(x, y)| x.total != y.total).count();
        assert_eq!((paid(&spent), paid(&any)), (0, 40));
        // nothing else a blind leaves is carried
        assert_eq!(format!("{:?}", Board { hands_played: 2, ..board_in_round(&b, &spent, 0, 5).into_owned() }), format!("{b:?}"));
    }

    #[test]
    fn a_later_rounds_place_in_the_cycle_is_even_however_the_rounds_are_shared() {
        // `board_in_round`: rounds shared out between several boards or decks by their number meet
        // every place of Loyalty Card's six, and two blinds of one round (dealt on seeds of their
        // own) every pair of places, about as often each
        let mut b = sample_board(&["j_loyalty_card"]);
        b.hands_played = 0;
        let later = RoundStart { later: Some(Later::default()), ..Default::default() };
        let place = |i: usize, seed: u64| board_in_round(&b, &later, i, seed).hands_played as usize;
        for n in [2, 3, 4, 6, 8, 12, 24, 36] {
            for k in [0, n - 1] {
                let mut met = [0usize; 6];
                (0..300).for_each(|i| met[place(i * n + k, 42)] += 1);
                assert!(met.iter().all(|&m| (25..=80).contains(&m)), "round {k} of every {n}: {met:?}");
            }
        }
        let mut pairs = [[0usize; 6]; 6];
        (0..1800).for_each(|i| pairs[place(i, 42)][place(i, 42 ^ 0x1234_5678)] += 1);
        assert!(pairs.iter().flatten().all(|&m| (20..=85).contains(&m)), "{pairs:?}");
    }

    #[test]
    fn a_typical_round_moves_on_as_the_engine_steps_it() {
        // What a hand leaves reaches the round's next ones (`Board::after_hand`), and the next
        // round starts from the jokers as they are now, but for the run's hands played
        let deck = standard_deck();
        let on = |b: &Board| typical_hands(b, &deck, 8, 48, 5);
        let mut b = sample_board(&["j_joker"]);
        b.hands_left = 4;
        let plain = on(&b);
        // card.lua: Green Joker's Mult grows by 1 before each hand scores: +1, +2, +3, +4 in each
        // round, scored as a Joker holding that much would
        let mut green = b.clone();
        green.jokers[0] = Joker::from_key("j_green_joker", crate::data::GameData::bundled()).unwrap();
        let by_hand: Vec<Vec<f64>> = (1..=4)
            .map(|m| {
                let mut b = b.clone();
                b.jokers[0].mult = m as f64;
                on(&b)
            })
            .collect();
        let grown: Vec<f64> = (0..48).map(|i| by_hand[i % 4][i]).collect();
        assert_eq!(on(&green), grown, "Green Joker grown by the round's hands before, from its Mult now again each round");
        // Ice Cream (−5 Chips a hand, gone at none) with 5 Chips left: on each round's first hand
        // alone, then used up until the next round
        let mut ice = b.clone();
        ice.jokers.push(Joker::from_key("j_ice_cream", crate::data::GameData::bundled()).unwrap());
        ice.jokers[1].extra.chips = 5.0;
        let ice = on(&ice);
        assert!((0..48).all(|i| if i % 4 == 0 { ice[i] > plain[i] } else { ice[i] == plain[i] }), "{ice:?} against {plain:?}");
        // each hand's play is the best on the board as it then stands: with Card Sharp some later
        // hands play a type the round has played, where the first hand's best was another
        let types = |b: &Board| typical_hands_detail(b, &deck, 8, 48, 5).into_iter().map(|x| x.1).collect::<Vec<HandType>>();
        let mut sharp = b.clone();
        sharp.jokers.push(Joker::from_key("j_card_sharp", crate::data::GameData::bundled()).unwrap());
        let (plain_types, sharp_types) = (types(&b), types(&sharp));
        let moved: Vec<usize> = (0..48).filter(|&i| sharp_types[i] != plain_types[i]).collect();
        assert!(!moved.is_empty(), "no play chosen for Card Sharp's repeat");
        assert!(moved.iter().all(|&i| sharp_types[i - i % 4..i].contains(&sharp_types[i])), "{moved:?}");
        // Loyalty Card's ×4 (every 6th hand of the run) comes as often at each hand of a round,
        // whatever its count is now and however many hands the round has: over 12 rounds, twice at
        // each (4 hands taken one round after another would put it on the 2nd and 4th alone)
        for (hands, played) in [(4, 0), (4, 1), (4, 5), (3, 2), (5, 0), (6, 3), (7, 4)] {
            let mut b = b.clone();
            (b.hands_left, b.hands_played) = (hands, played);
            let deals = 12 * hands as usize;
            let plain = typical_hands(&b, &deck, 8, deals, 5);
            b.jokers.push(Joker::from_key("j_loyalty_card", crate::data::GameData::bundled()).unwrap());
            let with = typical_hands(&b, &deck, 8, deals, 5);
            let mut at_hand = vec![0; hands as usize];
            (0..deals).filter(|&i| with[i] > plain[i]).for_each(|i| at_hand[i % hands as usize] += 1);
            assert_eq!(at_hand, vec![2; hands as usize], "{hands} hands a round, {played} played");
        }
    }

    #[test]
    fn rounds_one_by_one_match_the_odds() {
        // Round i draws the same cards either way, so a slice of rounds compared one by one
        // (the target search's race) is the same measure as the projection's mean.
        let b = sample_board(&["j_joker", "j_greedy_joker"]);
        let start = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 900.0, fresh: true, ..Default::default() };
        let (_, st) = round_odds(&b, &start, 64, 11u64.wrapping_add(16 * 7919));
        let one = round_results(&b, &start, 16..80, 11);
        assert!((one.iter().map(|r| r.total).sum::<f64>() / 64.0 - st.mean).abs() < 1e-6);
    }

    #[test]
    fn each_card_drawn_is_dealt_face_down_where_the_boss_turns_it_down() {
        // blind.lua `Blind:stay_flipped`, asked for every card drawn to hand
        let drawn = |b: &Board, seed: u64| {
            let (mut hand, mut deck) = (vec![], standard_deck());
            let mut b = b.clone();
            draw(&mut b, &mut hand, &mut deck, 52, &mut Rng::new(seed));
            // `Blind:drawn_to_hand`: the draw done, the next isn't The Fish's to turn down
            assert!(!b.blind.prepped);
            hand
        };
        let under = |keys: &[&str], blind: &str, disabled: bool| {
            let mut b = sample_board(keys);
            b.blind = score::BlindRules { key: blind.into(), disabled, ..Default::default() };
            b
        };
        let down = |h: &[Card]| h.iter().filter(|c| c.face_down).count();
        // The House: the round's first deal only, before a hand is played or a discard used
        let house = under(&[], "bl_house", false);
        assert_eq!(down(&drawn(&house, 1)), 52);
        let mut played = house.clone();
        played.levels[HandType::Pair as usize].played_this_round = 1;
        assert_eq!(down(&drawn(&played, 1)), 0);
        assert_eq!(down(&drawn(&Board { discards_used: 1, ..house.clone() }, 1)), 0);
        // The Mark: the face cards, every card with a Pareidolia that isn't debuffed
        let m = drawn(&under(&[], "bl_mark", false), 1);
        assert!(m.iter().all(|c| c.face_down == (11..=13).contains(&c.rank.0)));
        assert_eq!(down(&m), 12);
        let mut pareidolia = under(&["j_pareidolia"], "bl_mark", false);
        assert_eq!(down(&drawn(&pareidolia, 1)), 52);
        pareidolia.jokers[0].debuff = true;
        assert_eq!(down(&drawn(&pareidolia, 1)), 12);
        // The Fish: the draw after a hand played (`Board::after_hand` sets `prepped`), not a
        // discard's or the round's first
        let fish = under(&[], "bl_fish", false);
        assert_eq!(down(&drawn(&fish, 1)), 0);
        let mut pressed = fish.clone();
        let _ = pressed.after_hand(&score::score(&fish, &Card::parse_list("AS").unwrap(), &[], &mut Unlucky, false));
        assert_eq!(down(&drawn(&pressed, 1)), 52);
        let mut thrown = fish.clone();
        let _ = thrown.discard(&Card::parse_list("AS").unwrap());
        assert_eq!(down(&drawn(&thrown, 1)), 0);
        // The Wheel: 1 in 7 of the cards (a share's standard error on 10,400 cards about
        // 0.0034), 2 in 7 with Oops! All 6s (`probabilities.normal` 2)
        let mut wheel = under(&[], "bl_wheel", false);
        let share = |b: &Board| (0..200).map(|s| down(&drawn(b, s))).sum::<usize>() as f64 / (200.0 * 52.0);
        assert!((share(&wheel) - 1.0 / 7.0).abs() < 0.015, "{}", share(&wheel));
        wheel.probability = 2.0;
        assert!((share(&wheel) - 2.0 / 7.0).abs() < 0.015, "{}", share(&wheel));
        // disabled, or another blind: none
        for boss in ["bl_house", "bl_mark", "bl_fish", "bl_wheel"] {
            let mut b = under(&["j_pareidolia"], boss, true);
            b.blind.prepped = true;
            assert_eq!(down(&drawn(&b, 1)), 0, "{boss}");
        }
        let mut hook = under(&[], "bl_hook", false);
        hook.blind.prepped = true;
        assert_eq!(down(&drawn(&hook, 1)), 0);
    }

    #[test]
    fn a_simulated_round_decides_unseen_on_the_cards_its_boss_deals_face_down() {
        // one decision each (1 hand, no discard): the player decides without seeing a card the
        // boss dealt face down (`decide_unseen`)
        let unseen = |b: &Board, start: &RoundStart| {
            UNSEEN_DECISIONS.with(|x| x.set(0));
            sim_round(b, start, &mut Rng::new(3));
            UNSEEN_DECISIONS.with(|x| x.get())
        };
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e12, fresh: true, ..Default::default() };
        let on = |blind: &str| RoundStart { blind: blind.into(), ..fresh.clone() };
        // a fresh round: The House's first hand; none without a boss that turns cards down
        assert_eq!(unseen(&Board::empty(), &on("bl_house")), 1);
        assert_eq!(unseen(&Board::empty(), &on("")), 0);
        assert_eq!(unseen(&Board::empty(), &on("bl_fish")), 0);
        // a round in progress (its blind on the board): its first cards still to deal under The
        // House while nothing is played or thrown, not once a hand was played or a discard used
        let mut house = Board::empty();
        house.blind = score::BlindRules { key: "bl_house".into(), ..Default::default() };
        let dealing = RoundStart { fresh: false, ..fresh.clone() };
        assert_eq!(unseen(&house, &dealing), 1);
        let mut played = house.clone();
        played.levels[HandType::Pair as usize].played_this_round = 1;
        assert_eq!(unseen(&played, &dealing), 0);
        assert_eq!(unseen(&Board { discards_used: 1, ..house.clone() }, &dealing), 0);
        // The Mark: its face cards, a fresh round's first hand too
        assert_eq!(unseen(&Board::empty(), &on("bl_mark")), 1);
        // The Fish: the cards drawn right after a play (`outcomes_after`'s first move sets it)
        let mut fish = Board::empty();
        fish.blind = score::BlindRules { key: "bl_fish".into(), ..Default::default() };
        let held = Card::parse_list("AS AH 2C").unwrap();
        let rest: Vec<Card> = standard_deck().into_iter().filter(|c| !held.iter().any(|h| h.same_kind(c))).collect();
        let short = RoundStart { hand: held.clone(), deck: rest.clone(), fresh: false, scored: 40.0, ..fresh.clone() };
        let mut pressed = fish.clone();
        pressed.blind.prepped = true;
        assert_eq!(unseen(&pressed, &short), 1);
        assert_eq!(unseen(&fish, &short), 0);
        // inside one round under The Fish: every draw after a play turned down (each refills at
        // least the card played), the round's first hand seen: 3 hands, no discard, the 2nd and
        // 3rd decisions unseen
        assert_eq!(unseen(&Board::empty(), &RoundStart { hands: 3, ..on("bl_fish") }), 2);
        // a first move, then the round's one decision left
        let start = RoundStart { hand: held.clone(), deck: rest, hand_size: 3, ..short.clone() };
        let after = |m: Move, hands: i64, discards: i64| {
            UNSEEN_DECISIONS.with(|x| x.set(0));
            outcomes_after(&fish, &RoundStart { hands, discards, ..start.clone() }, &m, 0..1, 3, &[]);
            UNSEEN_DECISIONS.with(|x| x.get())
        };
        assert_eq!(after(Move::Play(vec![2]), 2, 0), 1);
        assert_eq!(after(Move::Discard(vec![2]), 1, 1), 0);
    }

    #[test]
    fn a_hand_short_since_its_last_draw_plays_as_it_is_until_its_next_move() {
        // the game draws only after a play or a discard (game.lua `Game:update_hand_played`,
        // state_events.lua `G.FUNCS.discard_cards_from_highlighted`, then
        // `G.FUNCS.draw_from_deck_to_hand`), so a hand a consumable took cards from makes its
        // next move as it is: A♠ alone, held
        // beside nothing, though the pile is Steel cards (×1.5 Mult each held)
        let ace = Card::parse_list("AS").unwrap();
        let steel = Card::parse_list("KS:steel KH:steel KD:steel KC:steel QS:steel QH:steel QD:steel QC:steel").unwrap();
        let b = Board::empty();
        let start = RoundStart { hand: ace.clone(), deck: steel, hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1e12, fresh: false, ..Default::default() };
        let dealt = start.clone().dealt();
        assert_eq!(dealt.short, 7);
        let alone = score::score(&b, &ace, &[], &mut Unlucky, false).score;
        // Best play's line: its first move on the hand as it is
        let first = |s: &RoundStart| outcomes_after(&b, s, &Move::Play(vec![0]), 0..1, 3, &[])[0].total;
        assert_eq!(first(&dealt), alone);
        // the round simulated from there, its one hand the same
        assert_eq!(sim_round(&b, &dealt, &mut Rng::new(3)).total, alone);
        // a hand whose draw is still owed (the rest of a round after a move) is filled first:
        // the Steel cards held beside it
        assert!(first(&start) > alone);
        // with a hand more, the draw after the first play fills it: the second hand plays the
        // Steel cards
        let two = RoundStart { hands: 2, ..dealt.clone() };
        assert!(sim_round(&b, &two, &mut Rng::new(3)).total > 2.0 * alone);
        // an empty hand is filled at once (game.lua `Game:update`, the hand-selecting state), and
        // a fresh round's first deal fills it whatever it holds
        assert_eq!(RoundStart { hand: vec![], ..start.clone() }.dealt().short, 0);
        assert_eq!(RoundStart { fresh: true, ..start.clone() }.dealt().short, 0);
        // a decision's futures (the oracle's) start from the hand as it is too
        assert_eq!(RoundStart::at_decision(&ace, &start.deck, 8, 1, 0, 0.0, 1e12).short, 7);
    }

    #[test]
    fn a_fresh_round_is_played_as_its_blind_sets_it_and_one_in_progress_as_it_stands() {
        // Burglar (card.lua `calculate_joker`, `setting_blind`): a fresh round from 4 hands and
        // 3 discards is played with 7 hands and none; a round in progress keeps its own, even
        // while its first cards aren't dealt yet (empty hand, nothing scored).
        let b = sample_board(&["j_burglar"]);
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1e12, fresh: true, ..Default::default() };
        let r = sim_round(&b, &fresh, &mut Rng::new(3));
        assert_eq!(r.plays.len(), 7);
        let dealt = RoundStart { fresh: false, ..fresh.clone() };
        assert_eq!(sim_round(&b, &dealt, &mut Rng::new(3)).plays.len(), 4);
        // a first move's outcomes: the rest of the round on what the blind set, not set again
        let pair = Card::parse_list("AS AH").unwrap();
        let start = RoundStart { hand: pair.clone(), deck: standard_deck().into_iter().filter(|c| !pair.iter().any(|p| p.same_kind(c))).collect(), hand_size: 2, target: 1.0, ..fresh };
        let o = &outcomes_after(&b, &start, &Move::Play(vec![0, 1]), 0..1, 3, &[])[0];
        assert_eq!((o.won, o.spare), (1.0, 6.0));
    }

    #[test]
    fn a_fresh_round_takes_its_bosss_rule_on_hands_and_discards_before_the_jokers() {
        // state_events.lua `new_round`: blind.lua `Blind:set_blind` first (The Needle leaves one
        // hand, The Water no discards, The Manacle -1 hand size, suit/face debuffs), then each
        // joker's `setting_blind` (Burglar: +3 hands, no discards); a disabled boss takes nothing,
        // and a round in progress keeps what it was set with.
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1e12, fresh: true, ..Default::default() };
        let for_blind = |keys: &[&str], blind: &str| {
            let b = sample_board(keys);
            let start = RoundStart { blind: blind.to_string(), ..fresh.clone() };
            (b, start)
        };
        let (b, start) = for_blind(&[], "bl_needle");
        assert_eq!(start.hands_on(&b), (1, 3));
        let (b, start) = for_blind(&[], "bl_water");
        assert_eq!(start.hands_on(&b), (4, 0));
        let (b, start) = for_blind(&[], "bl_big");
        assert_eq!(start.hands_on(&b), (4, 3));
        let (b, start) = for_blind(&["j_burglar"], "bl_needle");
        assert_eq!(start.hands_on(&b), (4, 0));
        let (b, start) = for_blind(&["j_burglar"], "bl_water");
        assert_eq!(start.hands_on(&b), (7, 0));

        // disabled blind takes nothing
        let (b, mut start) = for_blind(&[], "bl_needle");
        start.disabled = true;
        assert_eq!(start.hands_on(&b), (4, 3));

        // round in progress keeps what it had
        let (b, needle_start) = for_blind(&[], "bl_needle");
        assert_eq!(RoundStart { fresh: false, ..needle_start.clone() }.hands_on(&b), (4, 3));
        assert_eq!(sim_round(&b, &needle_start, &mut Rng::new(3)).plays.len(), 1);

        // Manacle reduces hand size by 1 (unless disabled)
        let (b, manacle) = for_blind(&[], "bl_manacle");
        let (_, s) = b.at_blind_set(&manacle);
        assert_eq!(s.hand_size, 7);
        let (_, s) = b.at_blind_set(&RoundStart { disabled: true, ..manacle });
        assert_eq!(s.hand_size, 8);

        // The Club debuffs the Clubs, The Plant the face cards (every card with Pareidolia)
        let (b, club) = for_blind(&[], "bl_club");
        let club = RoundStart { hand: Card::parse_list("2C 2H").unwrap(), ..club };
        let (_, s) = b.at_blind_set(&club);
        assert!(s.hand.iter().chain(&s.deck).all(|c| c.debuff == (c.suit == Suit::Clubs)) && s.hand[0].debuff);
        let (b, plant) = for_blind(&[], "bl_plant");
        assert_eq!(b.at_blind_set(&plant).1.deck.iter().filter(|c| c.debuff).count(), 12);
        let (b, plant) = for_blind(&["j_pareidolia"], "bl_plant");
        assert!(b.at_blind_set(&plant).1.deck.iter().all(|c| c.debuff));
        // and every card's debuff is the new blind's (`Blind:debuff_card`), dealt face up: the last one's go
        let (b, mut big) = for_blind(&[], "bl_big");
        big.deck.iter_mut().for_each(|c| (c.debuff, c.face_down) = (true, true));
        assert!(!b.at_blind_set(&big).1.deck.iter().any(|c| c.debuff || c.face_down));

        // from no hands a round (Black Deck, Hieroglyph, two Troubadours) the game's max(1, 0)
        // less −1: two
        let (b, needle_zero) = for_blind(&[], "bl_needle");
        assert_eq!(RoundStart { hands: 0, ..needle_zero }.hands_on(&b), (2, 3));
    }

    #[test]
    fn a_play_counts_what_its_cards_do_at_the_pillar_ahead() {
        // `RoundGoals::played_ahead`: each card not played this ante yet by its kind's shift, once
        // a card; one played already, face down, or of a kind not counted adds nothing
        let cards = Card::parse_list("QH QH 10D 2C").unwrap();
        let g = RoundGoals { played_ahead: std::sync::Arc::new(vec![(cards[0], -0.3), (cards[2], -0.1)]), ahead: log_odds(0.5, 300), ..Default::default() };
        assert!((g.played_shift(&cards) - -0.7).abs() < 1e-12);
        let mut seen = cards.clone();
        seen[0].played_this_ante = true;
        seen[1].face_down = true;
        assert!((g.played_shift(&seen) - -0.1).abs() < 1e-12);
        let mut bonus = cards[2];
        bonus.perma_bonus = 5.0;
        assert_eq!(g.played_shift(&[bonus, cards[3]]), 0.0);
        // in a round's value as a shift of the blinds ahead: a won round playing the Queens is
        // worth less than one that doesn't
        let won = |grown: f64| g.value(&Outcome { won: 1.0, grown: Grown { ahead: grown, ..Default::default() }, ..Default::default() });
        assert!(won(g.played_shift(&cards[..2])) < won(g.played_shift(&cards[3..])));
        assert_eq!(won(g.played_shift(&cards[3..])), 1.0);
    }

    #[test]
    fn the_pillar_debuffs_the_cards_played_this_ante_and_rounds_carry_them() {
        // blind.lua `Blind:debuff_card`: The Pillar debuffs a card with `played_this_ante`, which
        // state_events.lua sets on each card played and clears on every card once a boss is beaten
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1.0, fresh: true, ..Default::default() };
        let mut save = fresh.clone();
        for c in save.deck.iter_mut().filter(|c| c.rank.0 >= 13) {
            c.played_this_ante = true;
        }
        let pillar = RoundStart { blind: "bl_pillar".into(), ..save.clone() };
        let b = sample_board(&[]);
        let debuffed = |b: &Board, s: &RoundStart| b.at_blind_set(s).1.deck.iter().filter(|c| c.debuff).map(|c| c.label()).collect::<Vec<_>>();
        assert_eq!(debuffed(&b, &pillar).len(), 8);
        assert!(debuffed(&b, &RoundStart { disabled: true, ..pillar.clone() }).is_empty());
        assert!(debuffed(&b, &RoundStart { blind: "bl_big".into(), ..save.clone() }).is_empty());

        // a card the board's rounds played is marked on one card like it, unless that one is
        // marked already; after a boss beaten the start's marks are an ante gone
        let mut played = sample_board(&[]);
        played.played_ante = Card::parse_list("AS KS QH").unwrap();
        let two_queens = RoundStart { deck: [save.deck.clone(), Card::parse_list("QH").unwrap()].concat(), ..pillar.clone() };
        let d = debuffed(&played, &two_queens);
        assert_eq!((d.len(), d.iter().filter(|l| l.starts_with("Q♥")).count()), (9, 1));
        // each played card marks its own copy, and only a copy with the same bonus chips
        let mut twice = sample_board(&[]);
        twice.played_ante = Card::parse_list("QH QH 2C").unwrap();
        twice.played_ante[2].perma_bonus = 4.0;
        let d = debuffed(&twice, &RoundStart { deck: [fresh.deck.clone(), Card::parse_list("QH").unwrap()].concat(), ..pillar.clone() });
        assert_eq!((d.len(), d.iter().filter(|l| l.starts_with("Q♥")).count()), (2, 2));
        // a new ante (a boss beaten, then this ante's rounds played on)
        played.ante_over = true;
        assert_eq!(debuffed(&played, &pillar).len(), 3);

        // a round carries the cards it played to the next one, and a boss beaten ends the ante
        let big = RoundStart { blind: "bl_big".into(), ..fresh.clone() };
        let (r, end) = play_round(&b, &big, &mut Rng::new(5), &[]);
        assert!(r.won && !end.played_ante.is_empty() && end.played_ante.iter().all(|c| c.played_this_ante) && !end.ante_over);
        let n = end.played_ante.len();
        assert_eq!(debuffed(&end, &RoundStart { blind: "bl_pillar".into(), ..fresh.clone() }).len(), n);
        let (r, after_boss) = play_round(&end, &RoundStart { blind: "bl_pillar".into(), ..fresh.clone() }, &mut Rng::new(5), &[]);
        assert!(r.won && after_boss.played_ante.is_empty() && after_boss.ante_over);
    }

    #[test]
    fn a_fresh_round_runs_each_jokers_setting_blind_as_the_game_does() {
        // card.lua `Card:calculate_joker`, `context.setting_blind`, left to right
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 1000.0, fresh: true, blind: "bl_small".into(), ..Default::default() };
        let keys = |b: &Board| b.jokers.iter().map(|j| j.key.clone()).collect::<Vec<_>>();

        // Riff-raff: up to 2 Common jokers while the slots allow, none you own, each with a place
        // of its own; a copy makes its own; only where a round is simulated (its random part)
        let riff = sample_board(&["j_riff_raff"]);
        let (end, _) = riff.at_blind_set_drawn(&fresh, 1);
        assert_eq!(end.jokers.len(), 3);
        assert!(end.jokers[1..].iter().all(|j| j.rarity == 1 && j.key != "j_riff_raff") && end.jokers[1].key != end.jokers[2].key);
        assert!(end.jokers[1].id > 0 && end.jokers[2].id > end.jokers[1].id);
        assert_eq!(riff.at_blind_set(&fresh).0.jokers.len(), 1, "the fixed part makes none");
        let mut full = sample_board(&["j_riff_raff", "j_joker"]);
        full.joker_slots = 2;
        assert_eq!(full.at_blind_set_drawn(&fresh, 1).0.jokers.len(), 2);
        let copied = sample_board(&["j_blueprint", "j_riff_raff"]);
        assert_eq!(copied.at_blind_set_drawn(&fresh, 1).0.jokers.len(), 5, "3 made, as the 5 slots allow");
        let juggler = (0..200).map(|seed| riff.at_blind_set_drawn(&fresh, seed)).find(|(b, _)| b.jokers.iter().any(|j| j.key == "j_juggler")).expect("a draw makes Juggler");
        assert_eq!((juggler.1.hand_size, juggler.0.round_resets.0), (9, 1));
        assert_eq!(juggler.0.at_blind_set(&fresh).1.hand_size, 9, "the next round keeps its hand size");
        let draws: std::collections::BTreeSet<Vec<String>> = (0..20).map(|seed| keys(&riff.at_blind_set_drawn(&fresh, seed).0)).collect();
        assert!(draws.len() > 1, "each round draws anew");

        // Chicot disables a boss after the other jokers act: what it took given back (Burglar's
        // discards under The Water too, whichever side it sits), The Wall's target halved
        let chicot = sample_board(&["j_chicot"]);
        assert_eq!(RoundStart { blind: "bl_needle".into(), ..fresh.clone() }.hands_on(&chicot), (4, 3));
        let (end, s) = chicot.at_blind_set(&RoundStart { blind: "bl_wall".into(), ..fresh.clone() });
        assert!(end.blind.disabled && s.target == 500.0);
        assert_eq!(chicot.at_blind_set(&RoundStart { blind: "bl_manacle".into(), ..fresh.clone() }).1.hand_size, 8);
        assert!(!chicot.at_blind_set(&fresh).0.blind.disabled);
        let water = RoundStart { blind: "bl_water".into(), ..fresh.clone() };
        assert_eq!(water.hands_on(&sample_board(&["j_chicot", "j_burglar"])), (7, 3));
        assert_eq!(water.hands_on(&sample_board(&["j_burglar", "j_chicot"])), (7, 3));

        // Marble Joker: a Stone card into the deck, dealt in later rounds too (Hologram grows by
        // it); the Juggle Tags held add their hand size this round only
        let marble = sample_board(&["j_marble", "j_hologram"]);
        let (end, s) = marble.at_blind_set(&RoundStart { juggle: 2, ..fresh.clone() });
        assert_eq!((s.deck.len(), end.stone_tally, end.playing_cards), (53, 1, 53));
        assert_eq!((end.jokers[1].x_mult, s.hand_size, s.juggle), (1.25, 14, 0));
        assert_eq!(end.at_blind_set(&fresh).1.deck.len(), 54, "the next round deals the first Stone card too");

        // not modelled: Ceremonial Dagger's and Madness's (gap 8), Cartomancer's Tarot
        let left = sample_board(&["j_ceremonial", "j_madness", "j_joker", "j_cartomancer"]);
        let (end, _) = left.at_blind_set_drawn(&fresh, 1);
        assert_eq!((keys(&end), end.jokers[0].mult, end.jokers[1].x_mult, end.planet_slots), (keys(&left), 0.0, 1.0, left.planet_slots));

        // what a joker gives while held: none while debuffed (card.lua `Card:set_debuff`)
        let mut drunk = sample_board(&["j_drunkard"]);
        assert_eq!(drunk.jokers[0].round_mods(), (0, 0, 1));
        drunk.jokers[0].debuff = true;
        assert_eq!(drunk.jokers[0].round_mods(), (0, 0, 0));
    }

    /// The deals a Leaf sale is weighed on shared by the rounds of a start (`leaf_deals`): each
    /// hand dealt gives the joker that weighing its nine hands afresh gives
    /// (It doesn't vary the round's cards, the hand size or the goals: do, before touching `leaf_deals`' key)
    #[test]
    fn a_leaf_sale_is_the_same_with_its_deals_remembered() {
        let afresh = |b: &Board, hand: &[Card], deck: &[Card], size: usize, hands: i64| -> Option<usize> {
            let mut all: Vec<Card> = hand.iter().chain(deck).copied().collect();
            all.sort_by_key(|c| c.order_key());
            let mut rng = Rng::new(0x1eaf);
            let mut deals = vec![hand.to_vec()];
            for _ in 0..LEAF_DEALS {
                shuffle(&mut all, &mut rng);
                deals.push(all[..size.min(all.len())].to_vec());
            }
            let worth = |b: &Board| {
                let pace = |d: &Vec<Card>| {
                    let mut d = d.clone();
                    b.debuff_cards(&mut d, &mut []);
                    best_play(b, &d).map_or(0.0, |p| playing_on(b, &d, &p, hands))
                };
                deals.iter().map(pace).sum::<f64>()
            };
            let now = worth(b);
            let mut best: Option<(f64, f64, usize)> = None;
            for j in (0..b.jokers.len()).filter(|&j| !b.jokers[j].eternal) {
                let mut b2 = b.clone();
                let money = b2.sell_joker(j, None);
                let w = worth(&b2);
                if best.is_none_or(|(m, d, k)| w > m + 1e-9 || ((w - m).abs() <= 1e-9 && (money > d || (money == d && b.jokers[j].key < b.jokers[k].key)))) {
                    best = Some((w, money, j));
                }
            }
            best.filter(|&(w, _, _)| w > now + 1e-9).map(|(_, _, j)| j)
        };
        let mut rng = Rng::new(7);
        let mut sold = std::collections::BTreeSet::new();
        for keys in [["j_shoot_the_moon", "j_blueprint", "j_card_sharp", "j_joker"], ["j_blueprint", "j_wily", "j_half", "j_baron"]] {
            let jokers = keys.iter().map(|k| Joker::from_key(k, crate::data::GameData::bundled()).unwrap()).collect();
            let mut b = Board { jokers, ..Board::empty() };
            b.blind.key = "bl_final_leaf".into();
            b.jokers[3].eternal = true;
            let mut deck = standard_deck();
            deck[5].enhancement = Some(Enhancement::Steel);
            for hands in [3, 1] {
                for _ in 0..6 {
                    shuffle(&mut deck, &mut rng);
                    let got = leaf_choice(&b, &deck[..8], &deck[8..], 8, hands);
                    assert_eq!(got, afresh(&b, &deck[..8], &deck[8..], 8, hands), "{keys:?}, {hands} hands, {:?}", &deck[..8]);
                    sold.insert((keys[0], got));
                }
            }
        }
        assert!(sold.len() > 2, "the hand held tells which joker goes: {sold:?}");
    }

    #[test]
    fn verdant_leaf_debuffs_every_card_until_the_player_sells_a_joker() {
        // blind.lua `Blind:debuff_card`: every card under Verdant Leaf; card.lua `Card:sell_card`
        // disables it (`Blind:disable` sets every card's debuff again), Campfire grows by the sale
        let fresh = RoundStart { hand: vec![], deck: standard_deck(), hand_size: 8, hands: 1, discards: 0, scored: 0.0, target: 1.0, fresh: true, blind: "bl_final_leaf".into(), ..Default::default() };
        let b = sample_board(&["j_joker", "j_jolly"]);
        let (_, s) = b.at_blind_set(&fresh);
        assert!(s.deck.iter().all(|c| c.debuff));
        assert!(!b.at_blind_set(&RoundStart { disabled: true, ..fresh.clone() }).1.deck.iter().any(|c| c.debuff));

        let mut fire = sample_board(&["j_joker", "j_campfire"]);
        fire.blind.key = "bl_final_leaf".into();
        fire.jokers[0].sell_value = 2.0;
        let x = fire.jokers[1].x_mult;
        assert_eq!(fire.sell_joker(0, None), 2.0);
        assert!(fire.blind.disabled && fire.jokers.len() == 1 && fire.jokers[0].x_mult == x + fire.jokers[0].extra.n && fire.dollars == 2.0);
        // a debuffed Campfire doesn't grow (card.lua: a debuffed joker answers no context)
        let mut out = sample_board(&["j_joker", "j_campfire"]);
        out.jokers[1].debuff = true;
        out.sell_joker(0, None);
        assert_eq!(out.jokers[0].x_mult, x);
        let mut cards = Card::parse_list("AS AH").unwrap();
        b.at_blind_set(&fresh).0.debuff_cards(&mut cards, &mut []);
        assert!(cards.iter().all(|c| c.debuff));
        fire.debuff_cards(&mut cards, &mut []);
        assert!(!cards.iter().any(|c| c.debuff));

        // the player sells the joker whose sale leaves the best play scoring most (Joker, keeping
        // Jolly Joker's +8 for the Pair), never an eternal one; the sale's money isn't the round's (it lies
        // past the run's end at the Leaf's ante)
        let pair = RoundStart { hand: Card::parse_list("AS AH 2C 5D 7H 9S JC 4D").unwrap(), deck: vec![], hands: 1, ..fresh.clone() };
        let mut sell = sample_board(&["j_joker", "j_jolly"]);
        sell.jokers.iter_mut().for_each(|j| j.sell_value = 3.0);
        let (r, end) = play_round(&sell, &pair, &mut Rng::new(1), &[]);
        assert!(r.won && r.money == 0.0 && end.jokers.len() == 1 && end.jokers[0].key == "j_jolly" && end.blind.disabled);
        assert_eq!(r.plays[0].1, (10.0 + 11.0 + 11.0) * (2.0 + 8.0));
        sell.jokers[0].eternal = true;
        let (_, end) = play_round(&sell, &pair, &mut Rng::new(1), &[]);
        assert_eq!(end.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_joker"]);
        // a first move is played on the board as given, no sale before it (Best play races the
        // sale as a step of its own): the Pair's Aces debuffed, both jokers' Mult kept
        let o = &outcomes_after(&sell, &RoundStart { target: 1e9, ..pair.clone() }, &Move::Play(vec![0, 1]), 0..1, 3, &[])[0];
        assert_eq!((o.total, o.cash), (10.0 * (2.0 + 4.0 + 8.0), 0.0));
        // every joker kept for the first hand (`RoundStart::keep_jokers`, Best play's step of
        // keeping them all): no sale before it, the Pair debuffed with both jokers' Mult
        let (r, end) = play_round(&sell, &RoundStart { keep_jokers: true, ..pair.clone() }, &mut Rng::new(1), &[]);
        assert!(end.jokers.len() == 2 && !end.blind.disabled && r.plays[0].1 == 10.0 * (2.0 + 4.0 + 8.0), "{r:?}");
        // nothing to sell: the round is played with every card debuffed
        let (r, end) = play_round(&sample_board(&[]), &pair, &mut Rng::new(1), &[]);
        assert!(!end.blind.disabled && r.plays[0].1 == 10.0 * 2.0);
    }

    #[test]
    fn a_held_consumable_is_used_at_the_finish_when_it_pays_more() {
        // The round is won on the first hand either way. Held: a consumable that adds two
        // copies of the Blue Seal 3♠ to the hand. Not needed for score (on pace), so it's held,
        // and used right before the winning hand: three Blue Seals held at the end, three
        // planets (its own slot freed), not one.
        let seal = Card::parse_list("3S:blue").unwrap()[0];
        let hand = Card::parse_list("AS AH AD AC KS 3S:blue 2C 4D").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let mut b = sample_board(&["j_joker"]);
        b.planet_slots = 2;
        b.goals = Some(RoundGoals { planet: [0.1; 12], ..Default::default() });
        let copies = Use { key: "c_test".into(), swap: vec![(seal, seal)], add: vec![seal, seal], ..Default::default() };
        let start = RoundStart { hand, deck, hand_size: 8, hands: 4, discards: 3, scored: 0.0, target: 100.0, fresh: false, ..Default::default() };
        let r = sim_round_uses(&b, &start, &mut Rng::new(3), &[copies]);
        assert!(r.won && r.planets >= 3.0, "planets {}", r.planets);
    }

    #[test]
    fn the_oracle_stays_out_of_the_policys_look_ahead() {
        // The oracle (`set_oracle`) judges the policy's decisions on futures the policy plays;
        // the policy's own look-ahead (`play_on_instead`: a Pair of Kings wins now, or dig on for a
        // Flush, whose planet is worth more on the Blue Seal held) is the policy's estimate
        // too. With the oracle on, its futures meet decisions the oracle would make, but it
        // makes none of them, and the flag is left as it was.
        let hand = Card::parse_list("KH KD 9S 7S 5S 3S:blue 2C 4D").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let mut b = sample_board(&["j_joker"]);
        b.planet_slots = 2;
        let mut planet = [0.0; 12];
        planet[HandType::Flush as usize] = 0.5;
        b.goals = Some(RoundGoals { planet, ..Default::default() });
        let win = vec![0, 1];
        let target = 0.9 * score::score(&b, &hand[..2], &hand[2..], &mut Unlucky, false).score;
        let decisions = || ORACLE_DECISIONS.with(|x| x.get());
        set_oracle(8);
        let before = decisions();
        let on = play_on_instead(&HandParts::new(&b, &hand), &deck, 4, 3, 0.0, target, 8, &win, None, &[], &[], &Rng::new(3));
        let during = decisions() - before;
        let start = RoundStart { hand: hand.clone(), deck: deck.clone(), hand_size: 8, hands: 4, discards: 3, scored: 0.0, target, fresh: false, ..Default::default() };
        outcomes_after(&b, &start, &Move::Discard(vec![0, 1, 6, 7]), 0..8, 3, &[]);
        let met = decisions() - before - during;
        let flag = IN_ROLLOUT.with(|x| x.get());
        set_oracle(0);
        let off = play_on_instead(&HandParts::new(&b, &hand), &deck, 4, 3, 0.0, target, 8, &win, None, &[], &[], &Rng::new(3));
        assert!(matches!(on, Some(Action::Discard(_))), "plays on: the look-ahead ran ({on:?})");
        assert!(met > 0, "the same kind of futures meet the oracle's decisions outside a look-ahead");
        assert_eq!(during, 0, "the oracle decided inside the policy's look-ahead");
        assert_eq!(format!("{on:?}"), format!("{off:?}"));
        assert!(!flag);
    }

    #[test]
    fn a_consumable_that_gains_nothing_by_waiting_is_used_while_on_pace() {
        // On pace with a Pair over several hands, holding a Pair planet: it puts nothing in
        // hand that pays at round end, so it's used at once (every hand scores more), not held.
        // Also with a Blue Seal in hand and no free slot: the slot it frees is freed whenever
        // it's used, so that's no reason to wait.
        for (cards, slots) in [("AS AH KD 9C 7S 5H 4D 2C", 2), ("AS AH KD 9C 7S 5H:blue 4D 2C", 0)] {
            let hand = Card::parse_list(cards).unwrap();
            let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            let mut b = sample_board(&["j_joker"]);
            b.planet_slots = slots;
            let pair = best_play(&b, &hand).unwrap().floor;
            let mut levels = [0; 12];
            levels[HandType::Pair as usize] = 3;
            let planet = Use { key: "c_test".into(), levels, planet: true, ..Default::default() };
            let start = RoundStart { hand, deck, hand_size: 8, hands: 4, discards: 0, scored: 0.0, target: pair * 2.5, fresh: false, ..Default::default() };
            let with = sim_round_uses(&b, &start, &mut Rng::new(5), &[planet]);
            let without = sim_round_uses(&b, &start, &mut Rng::new(5), &[]);
            // the first hand already has the lift
            assert!(with.plays[0].1 > without.plays[0].1, "{cards}: {} vs {}", with.plays[0].1, without.plays[0].1);
        }
    }

    #[test]
    fn a_burn_keeps_the_flush_draw() {
        // Burning discards for Mystic Summit with four Spades in hand: the cards thrown are the
        // ones a digging player throws (the off-suit ones), not simply the lowest.
        let hand = Card::parse_list("AS KS 9S 4S 7H 7D 3C 2C").unwrap();
        let deck: Vec<Card> = standard_deck().into_iter().filter(|c| !hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        let mut b = sample_board(&["j_mystic_summit"]);
        b.discards_left = 2;
        b.hands_left = 3;
        let pair = best_play(&b, &hand).unwrap().floor;
        match decide(&b, &hand, &deck, 3, 2, pair * 2.0, 8) {
            Action::Discard(v) => assert!(v.iter().all(|&i| hand[i].suit != Suit::Spades), "threw a Spade: {:?}", v.iter().map(|&i| hand[i].label()).collect::<Vec<_>>()),
            other => panic!("expected a discard, got {other:?}"),
        }
    }
}
