//! Poker hand detection: a port of `evaluate_poker_hand`, `get_flush`,
//! `get_straight`, `get_X_same`, `get_highest` (misc_functions.lua) and
//! `G.FUNCS.get_poker_hand_info` (state_events.lua).

use serde::{Deserialize, Serialize};

use crate::model::{Card, Enhancement, Suit};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HandType {
    FlushFive,
    FlushHouse,
    FiveOfAKind,
    StraightFlush,
    FourOfAKind,
    FullHouse,
    Flush,
    Straight,
    ThreeOfAKind,
    TwoPair,
    Pair,
    HighCard,
}

impl HandType {
    /// Strongest first, the order `get_poker_hand_info` checks them.
    pub const ALL: [HandType; 12] = [
        HandType::FlushFive,
        HandType::FlushHouse,
        HandType::FiveOfAKind,
        HandType::StraightFlush,
        HandType::FourOfAKind,
        HandType::FullHouse,
        HandType::Flush,
        HandType::Straight,
        HandType::ThreeOfAKind,
        HandType::TwoPair,
        HandType::Pair,
        HandType::HighCard,
    ];

    /// The name the save and the game use (`GAME.hands` keys, joker `type` fields).
    pub fn name(self) -> &'static str {
        crate::model::POKER_HANDS[self as usize]
    }

    pub fn from_name(s: &str) -> Option<HandType> {
        crate::model::POKER_HANDS.iter().position(|n| *n == s).map(|i| HandType::ALL[i])
    }

    pub fn bit(self) -> u16 {
        1 << (self as u16)
    }
}

/// Jokers that change what counts as a hand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct RuleFlags {
    pub four_fingers: bool,
    pub shortcut: bool,
    pub smeared: bool,
    pub splash: bool,
    pub pareidolia: bool,
}

impl RuleFlags {
    /// A bit each
    pub(crate) fn bits(self) -> u64 {
        let RuleFlags { four_fingers, shortcut, smeared, splash, pareidolia } = self;
        [four_fingers, shortcut, smeared, splash, pareidolia].iter().enumerate().fold(0, |m, (i, &on)| m | (on as u64) << i)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandInfo {
    pub hand: HandType,
    /// Bitmask of every hand the play *contains* (`next(poker_hands[X])` in the game).
    pub contains: u16,
    /// Bitmask of scoring card indices in play order (bit `i` = played card `i` scores).
    pub scoring_mask: u32,
}

/// Iterator over the scoring card indices in ascending play order.
#[derive(Debug, Clone, Copy)]
pub struct ScoringIter(u32);

impl Iterator for ScoringIter {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        if self.0 == 0 {
            return None;
        }
        let i = self.0.trailing_zeros() as usize;
        self.0 &= self.0 - 1;
        Some(i)
    }
}

impl HandInfo {
    #[inline]
    pub fn contains(&self, h: HandType) -> bool {
        self.contains & h.bit() != 0
    }

    #[inline]
    pub fn scoring_len(&self) -> usize {
        self.scoring_mask.count_ones() as usize
    }

    #[inline]
    pub fn scoring_first(&self) -> Option<usize> {
        (self.scoring_mask != 0).then(|| self.scoring_mask.trailing_zeros() as usize)
    }

    #[inline]
    pub fn is_scoring(&self, i: usize) -> bool {
        i < 32 && (self.scoring_mask & (1u32 << i)) != 0
    }

    #[inline]
    pub fn scoring_iter(&self) -> ScoringIter {
        ScoringIter(self.scoring_mask)
    }

    pub fn scoring_vec(&self) -> Vec<usize> {
        self.scoring_iter().collect()
    }
}

/// `Card:get_id()`. Stone cards get a random negative id in the game, so they never
/// match anything; `-(100 + index)` keeps them distinct from each other.
pub fn card_id(c: &Card, index: usize) -> i32 {
    if c.enhancement == Some(Enhancement::Stone) { -(100 + index as i32) } else { i32::from(c.rank.0) }
}

/// `Card:is_suit(suit, bypass_debuff, flush_calc)`.
pub fn is_suit(c: &Card, suit: Suit, bypass_debuff: bool, flush_calc: bool, smeared: bool) -> bool {
    if flush_calc {
        if c.enhancement == Some(Enhancement::Stone) {
            return false;
        }
        if c.enhancement == Some(Enhancement::Wild) && !c.debuff {
            return true;
        }
    } else {
        if c.debuff && !bypass_debuff {
            return false;
        }
        if c.enhancement == Some(Enhancement::Stone) {
            return false;
        }
        if c.enhancement == Some(Enhancement::Wild) {
            return true;
        }
    }
    if smeared && c.suit.is_red() == suit.is_red() {
        return true;
    }
    c.suit == suit
}

/// `Card:is_face(from_boss)`.
pub fn is_face(c: &Card, index: usize, pareidolia: bool, from_boss: bool) -> bool {
    if c.debuff && !from_boss {
        return false;
    }
    let id = card_id(c, index);
    (11..=13).contains(&id) || pareidolia
}

/// Where `Card:get_nominal()` puts a card, in hundredths: rank chips + suit/face tie-breakers; Stone
/// cards sink.
fn nominal(c: &Card) -> i16 {
    let suit = match c.suit {
        Suit::Diamonds => 1,
        Suit::Clubs => 2,
        Suit::Hearts => 3,
        Suit::Spades => 4,
    };
    let rank = match c.rank.0 {
        14 => 1140,
        r @ 11..=13 => 1000 + 10 * (i16::from(r) - 10),
        r => 100 * i16::from(r),
    };
    rank + if c.enhancement == Some(Enhancement::Stone) { -1000 * suit } else { suit }
}

/// Cards as bitmasks (bit i = the hand's card i, or played card i).
type Mask = u32;

/// The most cards a `Mask` holds
pub const MASK_MAX: usize = 32;

/// What detecting hands reads of the first `MASK_MAX` of some cards, told once for every play of them
pub struct HandCards {
    /// each card's rank; 0 for a Stone card, which matches none
    rank: [u8; MASK_MAX],
    /// the cards of each rank (none at 0)
    of_rank: [Mask; 16],
    /// the cards of each suit in a Flush (`Card:is_suit`'s `flush_calc`), in `Suit::ALL`'s order
    pub suits: [Mask; 4],
    pub stones: Mask,
    nominal: [i16; MASK_MAX],
}

/// `get_X_same`: for each group size, the highest-id group and how many groups there are.
#[derive(Default)]
struct Groups {
    first: [Mask; 6],
    second: [Mask; 6],
    count: [u8; 6],
}

impl HandCards {
    #[inline]
    pub fn of(cards: &[Card], f: RuleFlags) -> HandCards {
        let mut all = HandCards { rank: [0; MASK_MAX], of_rank: [0; 16], suits: [0; 4], stones: 0, nominal: [0; MASK_MAX] };
        for (i, c) in cards.iter().enumerate().take(MASK_MAX) {
            let bit = 1 << i;
            all.nominal[i] = nominal(c);
            if c.enhancement == Some(Enhancement::Stone) {
                all.stones |= bit;
                continue;
            }
            all.rank[i] = c.rank.0 & 15;
            all.of_rank[c.rank.0 as usize & 15] |= bit;
            if c.enhancement == Some(Enhancement::Wild) && !c.debuff {
                for m in &mut all.suits {
                    *m |= bit;
                }
            } else if f.smeared {
                for s in if c.suit.is_red() { [Suit::Hearts, Suit::Diamonds] } else { [Suit::Spades, Suit::Clubs] } {
                    all.suits[s as usize] |= bit;
                }
            } else {
                all.suits[c.suit as usize] |= bit;
            }
        }
        all
    }

    /// The cards of card `i`'s rank (none for a Stone card)
    #[inline]
    pub fn alike(&self, i: usize) -> Mask {
        self.of_rank[self.rank[i] as usize & 15]
    }

    /// The ranks of the cards `mask`, a bit each (Stone cards have none)
    #[inline]
    pub fn ranks(&self, mask: Mask) -> u16 {
        let (mut ranks, mut rest) = (0, mask & !self.stones);
        while rest != 0 {
            ranks |= 1 << (self.rank[rest.trailing_zeros() as usize] & 15);
            rest &= rest - 1;
        }
        ranks
    }

    /// The cards of `mask` that have one of `ranks`
    fn of_ranks(&self, mask: Mask, mut ranks: u16) -> Mask {
        let mut all = 0;
        while ranks != 0 {
            all |= self.of_rank[ranks.trailing_zeros() as usize];
            ranks &= ranks - 1;
        }
        all & mask
    }

    /// `get_flush`
    #[inline]
    fn flush(&self, mask: Mask, f: RuleFlags) -> Option<Mask> {
        let need = if f.four_fingers { 4 } else { 5 };
        if !(need..=5).contains(&mask.count_ones()) {
            return None;
        }
        self.suits.iter().map(|&s| s & mask).find(|t| t.count_ones() >= need)
    }

    /// `get_highest`: the first in play order (the cards `last` after the others) of the highest
    #[inline]
    fn highest(&self, mask: Mask, last: Mask) -> Mask {
        let (mut best, mut most) = (0, i16::MIN);
        for mut rest in [mask & !last, mask & last] {
            while rest != 0 {
                let i = rest.trailing_zeros() as usize;
                rest &= rest - 1;
                if self.nominal[i] > most {
                    (best, most) = (1 << i, self.nominal[i]);
                }
            }
        }
        best
    }

    /// The hand the cards `mask` make played together, every hand they contain (`HandInfo::contains`)
    /// and which of them score. `last`: the cards played after the others, each in the cards' order.
    #[inline]
    pub fn detect(&self, mask: Mask, last: Mask, f: RuleFlags) -> (HandType, u16, Mask) {
        use HandType::*;
        // the ranks there are, a bit each, and those two or more of the cards have
        let (mut ranks, mut same) = (0u16, 0u16);
        let mut rest = mask & !self.stones;
        while rest != 0 {
            let rank = 1 << (self.rank[rest.trailing_zeros() as usize] & 15);
            same |= ranks & rank;
            ranks |= rank;
            rest &= rest - 1;
        }
        let mut g = Groups::default();
        // the highest rank first
        while same != 0 {
            let id = same.ilog2() as usize;
            same &= !(1 << id);
            let these = self.of_rank[id] & mask;
            let n = these.count_ones() as usize;
            if n <= 5 {
                match g.count[n] {
                    0 => g.first[n] = these,
                    1 => g.second[n] = these,
                    _ => {}
                }
                g.count[n] += 1;
            }
        }
        let (p5, p4, p3, p2) = (g.count[5] > 0, g.count[4] > 0, g.count[3] > 0, g.count[2] > 0);
        let pf = self.flush(mask, f);
        let ps = if mask.count_ones() <= 5 { straight(ranks, f) } else { None };

        let two_pair = g.count[2] == 2 || (g.count[3] == 1 && g.count[2] == 1);
        let mut contains = 0u16;
        let mut has = |h: HandType, there: bool| contains |= if there { h.bit() } else { 0 };
        has(FlushFive, p5 && pf.is_some());
        has(FlushHouse, p3 && p2 && pf.is_some());
        has(FiveOfAKind, p5);
        has(StraightFlush, pf.is_some() && ps.is_some());
        // "Contains" propagation at the end of evaluate_poker_hand: 5oak → 4oak → 3oak → pair.
        // The game fills these with group lists; only non-emptiness matters for `contains`.
        has(FourOfAKind, p4 || p5);
        has(FullHouse, p3 && p2);
        has(Flush, pf.is_some());
        has(Straight, ps.is_some());
        has(ThreeOfAKind, p3 || p4 || p5);
        has(TwoPair, two_pair);
        has(Pair, p2 || p3 || p4 || p5);
        // HighCard is always contained in any non-empty play
        has(HighCard, mask != 0);
        // the strongest: the first bit (`HandType::ALL`, `HandType::bit`)
        let hand = HandType::ALL.get(contains.trailing_zeros() as usize).copied().unwrap_or(HighCard);
        // evaluate_play: Splash makes every played card score; Stone cards always score.
        if f.splash {
            return (hand, contains, mask);
        }
        let run = || ps.map_or(0, |r| self.of_ranks(mask, r));
        let scoring = match hand {
            FlushFive | FiveOfAKind => g.first[5],
            FlushHouse | FullHouse => g.first[3] | g.first[2],
            StraightFlush => pf.unwrap_or(0) | run(),
            FourOfAKind => g.first[4],
            Flush => pf.unwrap_or(0),
            Straight => run(),
            ThreeOfAKind => g.first[3],
            TwoPair => g.first[2] | if g.count[2] == 2 { g.second[2] } else { g.first[3] },
            Pair => g.first[2],
            HighCard => self.highest(mask, last),
        };
        (hand, contains, scoring | mask & self.stones)
    }
}

/// `get_straight`: the ranks (a bit each, `HandCards::ranks`) of the run that up to five cards make
#[inline]
fn straight(ranks: u16, f: RuleFlags) -> Option<u16> {
    let need = if f.four_fingers { 4 } else { 5 };
    // (as many ranks as cards in the run: each counts once)
    if ranks.count_ones() < need {
        return None;
    }
    if !f.four_fingers && !f.shortcut {
        // five in a row, or Ace to 5
        return (ranks >> ranks.trailing_zeros() == 0x1f || ranks == 0x403c).then_some(ranks);
    }
    let (mut t, mut length, mut found, mut skipped) = (0, 0, false, false);
    for j in 1..=14 {
        let id = 1 << if j == 1 { 14 } else { j };
        if ranks & id != 0 {
            length += 1;
            skipped = false;
            t |= id;
        } else if f.shortcut && !skipped && j != 14 {
            skipped = true;
        } else {
            length = 0;
            skipped = false;
            if found {
                break;
            }
            t = 0;
        }
        if length >= need {
            found = true;
        }
    }
    found.then_some(t)
}

/// Identifies the played hand. `played` is in play order (left to right).
pub fn detect(played: &[Card], f: RuleFlags) -> HandInfo {
    let all = if played.len() >= MASK_MAX { Mask::MAX } else { (1 << played.len()) - 1 };
    // table.sort(scoring_hand, by screen x) → play order, which is bit order
    let (hand, contains, scoring_mask) = HandCards::of(played, f).detect(all, 0, f);
    HandInfo { hand, contains, scoring_mask }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::rng::Rng;
    use crate::model::Rank;

    fn cards(spec: &str) -> Vec<Card> {
        // "AS KH 10D 2C" ; suffix * = Wild, # = Stone
        spec.split_whitespace()
            .map(|t| {
                let (body, enh) = match t.chars().last().unwrap() {
                    '*' => (&t[..t.len() - 1], Some(Enhancement::Wild)),
                    '#' => (&t[..t.len() - 1], Some(Enhancement::Stone)),
                    _ => (t, None),
                };
                let (r, s) = body.split_at(body.len() - 1);
                let rank = match r {
                    "A" => 14,
                    "K" => 13,
                    "Q" => 12,
                    "J" => 11,
                    n => n.parse().unwrap(),
                };
                let suit = match s {
                    "S" => Suit::Spades,
                    "H" => Suit::Hearts,
                    "C" => Suit::Clubs,
                    _ => Suit::Diamonds,
                };
                let mut c = Card::new(Rank(rank), suit);
                c.enhancement = enh;
                c
            })
            .collect()
    }

    fn d(spec: &str, f: RuleFlags) -> HandInfo {
        detect(&cards(spec), f)
    }

    const NONE: RuleFlags =
        RuleFlags { four_fingers: false, shortcut: false, smeared: false, splash: false, pareidolia: false };

    #[test]
    fn basic_hands() {
        use HandType::*;
        assert_eq!(d("AS", NONE).hand, HighCard);
        let p = d("KS KH 3D", NONE);
        assert_eq!((p.hand, p.scoring_vec()), (Pair, vec![0, 1]));
        assert_eq!(d("KS KH 3D 3C", NONE).hand, TwoPair);
        assert_eq!(d("KS KH KD 3C 3D", NONE).hand, FullHouse);
        assert_eq!(d("2S 3H 4D 5C 6D", NONE).hand, Straight);
        assert_eq!(d("AS 2H 3D 4C 5D", NONE).hand, Straight);
        assert_eq!(d("QS KH AD 2C 3D", NONE).hand, HighCard); // no wrap-around
        assert_eq!(d("2H 7H 9H JH KH", NONE).hand, Flush);
        assert_eq!(d("9H 10H JH QH KH", NONE).hand, StraightFlush);
        assert_eq!(d("KS KH KD KC 3D", NONE).hand, FourOfAKind);
        assert_eq!(d("KS KH KD KC KD", NONE).hand, FiveOfAKind);
        assert_eq!(d("KH KH KH 3H 3H", NONE).hand, FlushHouse);
        assert_eq!(d("KH KH KH KH KH", NONE).hand, FlushFive);
    }

    #[test]
    fn contains_semantics() {
        use HandType::*;
        let fh = d("KS KH KD 3C 3D", NONE);
        assert!(fh.contains(ThreeOfAKind) && fh.contains(Pair) && fh.contains(TwoPair));
        let quads = d("KS KH KD KC 3D", NONE);
        assert!(quads.contains(ThreeOfAKind) && quads.contains(Pair));
        assert!(!quads.contains(TwoPair)); // the game's rule: 4oak is not two pair
        let trips = d("KS KH KD", NONE);
        assert!(trips.contains(Pair));
        assert_eq!(trips.scoring_vec(), vec![0, 1, 2]);
    }

    #[test]
    fn four_fingers_and_shortcut() {
        use HandType::*;
        let ff = RuleFlags { four_fingers: true, ..NONE };
        assert_eq!(d("2H 7H 9H JH 3S", ff).hand, Flush);
        assert_eq!(d("2H 7H 9H JH 3S", ff).scoring_vec(), vec![0, 1, 2, 3]);
        assert_eq!(d("5S 6H 7D 8C KD", ff).hand, Straight);
        assert_eq!(d("5S 6H 7D 8C KD", ff).scoring_vec(), vec![0, 1, 2, 3]);
        let sc = RuleFlags { shortcut: true, ..NONE };
        assert_eq!(d("2S 4H 6D 8C 10D", sc).hand, Straight);
        assert_eq!(d("2S 4H 6D 8C 10D", NONE).hand, HighCard);
        // Two gaps in a row still break it
        assert_eq!(d("2S 3H 6D 7C 8D", sc).hand, HighCard);
    }

    #[test]
    fn wild_stone_smeared_splash() {
        use HandType::*;
        assert_eq!(d("2H 7H 9S* JH KH", NONE).hand, Flush);
        // Stone never counts for a suit or rank but always scores
        let s = d("KS KH 5D#", NONE);
        assert_eq!((s.hand, s.scoring_vec()), (Pair, vec![0, 1, 2]));
        assert_eq!(d("5D# 5D#", NONE).hand, HighCard);
        let sm = RuleFlags { smeared: true, ..NONE };
        assert_eq!(d("2H 7D 9H JD KH", sm).hand, Flush);
        let sp = RuleFlags { splash: true, ..NONE };
        assert_eq!(d("KS KH 3D 4C", sp).scoring_vec(), vec![0, 1, 2, 3]);
    }

    #[test]
    fn high_card_tiebreak() {
        // Same rank: Spades beat Hearts beat Clubs beat Diamonds (suit_nominal)
        assert_eq!(d("KD KS", NONE).hand, HandType::Pair);
        assert_eq!(d("QD JS", NONE).scoring_vec(), vec![0]);
        assert_eq!(d("10D 10S 9C", NONE).hand, HandType::Pair);
        assert_eq!(d("AD KS", NONE).scoring_vec(), vec![0]);
        // A stone sinks below everything
        assert_eq!(d("AS# 2D", NONE).hand, HandType::HighCard);
        assert!(d("AS# 2D", NONE).is_scoring(1));
    }

    #[test]
    fn a_play_of_a_hand_is_the_hand_its_cards_make() {
        let mut rng = Rng::new(0x4a17);
        let mut kinds = 0u16;
        for round in 0..4000 {
            let f = RuleFlags { four_fingers: rng.below(3) == 0, shortcut: rng.below(3) == 0, smeared: rng.below(3) == 0, splash: rng.below(8) == 0, pareidolia: false };
            // few ranks and suits, so every hand comes up
            let (ranks, suits) = (1 + rng.below(8), 1 + rng.below(4));
            let hand: Vec<Card> = (0..4 + rng.below(8))
                .map(|_| {
                    let low = if round % 2 == 0 { 2 } else { 7 };
                    let mut c = Card::new(Rank(if rng.below(6) == 0 { 14 } else { (low + rng.below(ranks)) as u8 }), Suit::ALL[rng.below(suits)]);
                    c.enhancement = [None, None, None, None, Some(Enhancement::Wild), Some(Enhancement::Stone)][rng.below(6)];
                    c.debuff = rng.below(6) == 0;
                    c
                })
                .collect();
            let told = HandCards::of(&hand, f);
            let last = rng.below(1 << hand.len()) as u32;
            for mask in (1u32..1 << hand.len()).filter(|m| m.count_ones() <= 5) {
                let mut at: Vec<usize> = (0..hand.len()).filter(|i| mask >> i & 1 != 0).collect();
                at.sort_by_key(|i| last >> i & 1);
                let played: Vec<Card> = at.iter().map(|&i| hand[i]).collect();
                let alone = detect(&played, f);
                let (kind, contains, scoring) = told.detect(mask, last, f);
                let core = alone.scoring_iter().fold(0, |m, k| m | 1 << at[k]);
                assert_eq!((kind, contains, scoring), (alone.hand, alone.contains, core), "{played:?} {f:?}");
                kinds |= kind.bit();
            }
        }
        assert_eq!(kinds, (1 << HandType::ALL.len()) - 1, "every hand came up");
    }
}
