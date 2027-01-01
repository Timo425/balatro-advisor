//! What a hand scores with every roll failing (or every one succeeding), for the simulated player, which asks it of hundreds of
//! hands a decision: `Scorer::score`, the same as a whole pass (`score::score_eval_with_meta`) told
//! in parts. Where each card adds its own Chips and Mult whatever is beside it, those are worked out
//! once a card (`score::played_steps`, `score::held_steps`: a pass of that card alone) and kept for
//! every board whose jokers read cards the same (`CardTable`); what the jokers make of the hand is
//! worked out once a type of hand (`score::hand_steps`), and a hand is their sum (`Tally`). Whole numbers
//! all of them, so the order they add up in is no matter; and as a player arranges the cards for the
//! most (`Ops::best_order`), those with a ×Mult (Steel, Glass, Baron's Kings) multiply after the played, or
//! the held, that add. A hand this doesn't hold for (a card that does both, an
//! effect that reads where a card sits, The Hook, a copy joker, a face-down card: `CardSteps::APART`,
//! `score::main_reads`) is scored by a whole pass, remembered by all it reads (`Key::scoring`).
//! Tests score every hand both ways.

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use super::hand::{self, HandInfo, HandType};
use super::joker::{Extra, Kind};
use super::rng::Rolls;
use super::score::{self, Board, BoardMeta, Alike, CardSteps, HandSteps, MainReads};
use crate::known::Key;
use crate::model::{Card, Enhancement, Suit};

/// A hand scored with every roll failing (`score::ScoreEval`), and whether it asked for a roll (a
/// pick averaged isn't one: gap 15)
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Floor {
    pub(crate) score: f64,
    pub(crate) sure: f64,
    pub(crate) unbalanced: (f64, f64),
    pub(crate) hand: HandType,
    pub(crate) held_used: bool,
    pub(crate) asked: bool,
}

/// Whether a hand told in parts is also scored whole here, to compare: 1 in 16 of them in the test
/// suite's builds, where the round simulator plays millions (its own test compares every hand), none in a
/// release build
fn sampled() -> bool {
    thread_local!(static AT: Cell<u8> = const { Cell::new(0) });
    cfg!(debug_assertions) && AT.with(|n| n.replace(n.get().wrapping_add(1))).is_multiple_of(16)
}

/// One board as hands are scored on it with every roll alike
pub(crate) struct Scorer {
    pub(crate) meta: BoardMeta,
    /// the rolls all succeed (else all fail)
    up: bool,
    /// each card's own part, on a board where a hand can be told in parts
    cards: Option<Rc<CardTable>>,
    /// each hand's part but its cards', by its type and what `reads` says (`Scorer::kind`)
    hands: RefCell<Vec<(u32, HandSteps)>>,
    /// what the jokers read of a hand's cards beyond its type (`score::main_reads`): how many are
    /// played, whether a face scores, whether all held are black
    len: bool,
    faces: bool,
    blackboard: bool,
    /// the jokers that read a held card: Raised Fist the lowest, Shoot the Moon a Queen, Baron a King,
    /// Reserved Parking any
    fist: bool,
    moon: bool,
    baron: bool,
    every: bool,
    /// whether a joker rolls for a card, or reads what a Lucky card rolled (`on_rolls`)
    dice: bool,
    /// the board as a whole pass reads it, once asked; none where its hands aren't remembered (The
    /// Hook, whose discard reads and changes the board too)
    key: OnceCell<Option<(u64, u64)>>,
}

/// The parts of the cards met on boards whose jokers read them the same (`CardReads`), each card in
/// the one place its rank and suit give it
struct CardTable {
    reads: CardReads,
    played: [Cell<(u64, CardSteps)>; 64],
    /// (and as the lowest card held: `score::held_steps`)
    held: [Cell<(u64, HeldCard)>; 64],
}

/// All a card's own part reads of the board (`Pass::calc` in the contexts of one card): the jokers
/// asked about cards (`BoardMeta`'s masks), the rules, the odds (a roll sure to succeed
/// does), whether this is the round's last hand (Dusk), the cards The Idol and Ancient Joker want
#[derive(PartialEq)]
struct CardReads {
    up: bool,
    jokers: Vec<(Kind, Extra)>,
    flags: hand::RuleFlags,
    probability: f64,
    last_hand: bool,
    wants: (Option<(u8, Suit)>, Option<Suit>),
}

impl CardReads {
    fn jokers<'b>(b: &'b Board, m: &BoardMeta) -> impl Iterator<Item = (Kind, &'b Extra)> {
        let mask = m.play_ind_mask | m.held_ind_mask | m.play_rep_mask | m.held_rep_mask;
        b.jokers.iter().enumerate().filter(move |(j, _)| mask >> j & 1 != 0).map(|(_, j)| (j.kind, &j.extra))
    }

    fn of(b: &Board, m: &BoardMeta, up: bool) -> CardReads {
        CardReads { up, jokers: Self::jokers(b, m).map(|(k, x)| (k, x.clone())).collect(), flags: m.flags, probability: b.probability, last_hand: b.hands_left == 1, wants: (b.idol, b.ancient_suit) }
    }

    /// Whether these are what cards read on `b`, its jokers in any order (what they add to a card that
    /// isn't `CardSteps::APART` is a sum)
    fn are(&self, b: &Board, m: &BoardMeta, up: bool) -> bool {
        self.up == up && self.flags == m.flags && self.probability == b.probability && self.last_hand == (b.hands_left == 1) && self.wants == (b.idol, b.ancient_suit) && {
            let mut left = (1u64 << self.jokers.len()) - 1;
            Self::jokers(b, m).all(|(k, x)| match (0..self.jokers.len()).find(|&i| left >> i & 1 != 0 && self.jokers[i].0 == k && self.jokers[i].1 == *x) {
                Some(i) => {
                    left &= !(1 << i);
                    true
                }
                None => false,
            }) && left == 0
        }
    }
}

/// The tables a thread keeps, the last one used first
const TABLES: usize = 8;

/// Hands remembered a thread, each in the one place its key gives it
const PLACES: usize = 1 << 13;

thread_local! {
    static CARDS: RefCell<Vec<Rc<CardTable>>> = const { RefCell::new(Vec::new()) };
    static SEEN: RefCell<Vec<((u64, u64), Floor)>> = const { RefCell::new(Vec::new()) };
}

/// What some cards add to a hand together, played or held: their `CardSteps` in any order
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Tally {
    chips: f64,
    mult: f64,
    x: f64,
    fine: f64,
    told: u8,
    asks: u32,
}

impl Tally {
    pub(crate) const NONE: Tally = Tally { chips: 0.0, mult: 0.0, x: 1.0, fine: 1.0, told: 0, asks: 0 };

    #[inline(always)]
    pub(crate) fn add(&mut self, s: &CardSteps) {
        self.chips += s.chips;
        self.mult += s.mult;
        self.asks += u32::from(s.asks);
        self.told |= s.told | if self.told & s.told & CardSteps::FIRST != 0 { CardSteps::APART } else { 0 };
        if s.told & CardSteps::TIMES != 0 {
            self.x *= f64::from(s.x);
            self.fine *= f64::from(s.fine);
        }
    }
}

/// The cards held beside a hand, together: their `Tally`, the lowest of them told as any other
#[derive(Debug, Clone, Copy)]
pub(crate) struct Held {
    all: Tally,
    /// the lowest card held, the last of them on a tie (`Pass::lowest_held`), where Raised Fist reads
    /// it: its rank, what it adds as the lowest beyond what it adds as any other, and whether another
    /// has its rank
    low: Option<(u8, f64, u8, bool)>,
}

impl Held {
    pub(crate) const NONE: Held = Held { all: Tally::NONE, low: None };

    #[inline(always)]
    fn add(&mut self, c: &HeldCard, fist: bool) {
        self.all.add(&c.steps);
        if fist && !c.stone && self.low.is_none_or(|(r, ..)| r >= c.rank) {
            self.low = Some((c.rank, c.more, c.lowest, self.low.is_some_and(|(r, ..)| r == c.rank)));
        }
    }

    /// These cards, then `more` of them
    #[inline(always)]
    pub(crate) fn then(mut self, more: &Held) -> Held {
        let (a, m) = (&mut self.all, &more.all);
        a.chips += m.chips;
        a.mult += m.mult;
        a.x *= m.x;
        a.fine *= m.fine;
        a.told |= m.told;
        if let Some(l) = more.low
            && self.low.is_none_or(|(r, ..)| r >= l.0)
        {
            self.low = Some((l.0, l.1, l.2, l.3 || self.low.is_some_and(|(r, ..)| r == l.0)));
        }
        self
    }

    #[inline(always)]
    fn tally(&self) -> Tally {
        let mut t = self.all;
        if let Some((_, more, told, tied)) = self.low {
            t.mult += more;
            // (of two as low, beside a ×Mult, which the player leaves last tells: `Pass::reads_place`)
            t.told |= told | if tied && t.told & CardSteps::TIMES != 0 { CardSteps::APART } else { 0 };
        }
        t
    }
}

/// What a card adds while held (`score::held_steps`), and as the lowest card held beyond that (`more`,
/// told so: `lowest`)
#[derive(Clone, Copy)]
struct HeldCard {
    steps: CardSteps,
    more: f64,
    lowest: u8,
    rank: u8,
    stone: bool,
}

impl HeldCard {
    const NONE: HeldCard = HeldCard { steps: CardSteps::NONE, more: 0.0, lowest: 0, rank: 0, stone: false };
}

/// The cards of a hand as its plays score them (`Scorer::cards`): what each adds played, and held
pub(crate) struct Cards {
    played: Vec<CardSteps>,
    /// (up to the last that does anything)
    held: Vec<HeldCard>,
    /// those that do anything held
    matter: u32,
}

/// Cards in a row, held beside a hand (`Scorer::row`): the draw pile in one order, told as far as asked
pub(crate) struct Row {
    cards: Vec<(u64, HeldCard)>,
    /// what the first of them add together, by how many
    first: Vec<Held>,
    fist: bool,
}

impl Row {
    /// The first `count` cards of `row` but for the cards `taken` (`card_code`, up to 16), each left out
    /// once, held on `scorer`'s board `b` (the same row and a board that reads it the same each time);
    /// none where one can't be told
    #[inline]
    pub(crate) fn but(&mut self, b: &Board, scorer: &Scorer, row: &[Card], count: usize, taken: &[u64]) -> Option<Held> {
        let count = count.min(row.len());
        self.tell(b, scorer, row, count)?;
        if !self.cards[..count].iter().any(|c| taken.contains(&c.0)) {
            return Some(self.first[count]);
        }
        self.tell(b, scorer, row, (count + taken.len()).min(row.len()))?;
        let mut left = [0u64; 16];
        left[..taken.len()].copy_from_slice(taken);
        let (mut held, mut n) = (Held::NONE, 0);
        for (code, c) in &self.cards {
            if n == count {
                break;
            }
            if let Some(t) = left[..taken.len()].iter_mut().find(|t| *t == code) {
                *t = 0;
                continue;
            }
            held.add(c, self.fist);
            n += 1;
        }
        Some(held)
    }

    #[inline]
    fn tell(&mut self, b: &Board, scorer: &Scorer, row: &[Card], count: usize) -> Option<()> {
        while self.cards.len() < count {
            let c = &row[self.cards.len()];
            let told = scorer.held_card(b, c)?;
            self.cards.push((card_code(c)?, told));
            let mut held = *self.first.last()?;
            held.add(&told, self.fist);
            self.first.push(held);
        }
        Some(())
    }
}

/// What the cards held add is read by (`Scorer::reads_as`): rows of one read the same by another
#[derive(Clone)]
pub(crate) struct ReadAs(Rc<CardTable>, bool, bool);

const NOTHING: CardSteps = CardSteps::NONE;

/// A card in one number, equal for equal cards only (`code`, and what no score reads: whether it was
/// played this ante); none where its bonus chips don't fit
#[inline(always)]
pub(crate) fn card_code(c: &Card) -> Option<u64> {
    Some(code(c)? | (c.played_this_ante as u64) << 22)
}

/// A card as a score reads it in one number (its place in a `CardTable` is its low bits: rank and
/// suit), never 0; none where its bonus chips don't fit
#[inline(always)]
fn code(c: &Card) -> Option<u64> {
    let or = |x: Option<u8>| x.map_or(15, u64::from);
    let bonus = c.perma_bonus as u32;
    if bonus as f64 != c.perma_bonus {
        return None;
    }
    Some((c.rank.0 as u64 - 2) | (c.suit as u64) << 4 | 1 << 6 | or(c.enhancement.map(|x| x as u8)) << 8 | or(c.edition.map(|x| x as u8)) << 12 | or(c.seal.map(|x| x as u8)) << 16 | (c.debuff as u64) << 20 | (c.face_down as u64) << 21 | (bonus as u64) << 32)
}

impl CardTable {
    fn of(b: &Board, m: &BoardMeta, up: bool) -> Rc<CardTable> {
        CARDS.with(|t| {
            let mut t = t.borrow_mut();
            if let Some(k) = t.iter().position(|x| x.reads.are(b, m, up)) {
                t[..=k].rotate_right(1);
            } else {
                t.truncate(TABLES - 1);
                t.insert(0, Rc::new(CardTable { reads: CardReads::of(b, m, up), played: [const { Cell::new((0, NOTHING)) }; 64], held: [const { Cell::new((0, HeldCard::NONE)) }; 64] }));
            }
            t[0].clone()
        })
    }

    #[inline(always)]
    fn played(&self, b: &Board, m: &BoardMeta, c: &Card) -> Option<CardSteps> {
        let k = code(c)?;
        let place = &self.played[k as usize % 64];
        let (was, s) = place.get();
        if was == k {
            return Some(s);
        }
        let s = score::played_steps(b, m, *c, self.reads.up);
        place.set((k, s));
        Some(s)
    }

    #[inline(always)]
    fn held(&self, b: &Board, m: &BoardMeta, c: &Card) -> Option<HeldCard> {
        let k = code(c)?;
        let place = &self.held[k as usize % 64];
        let (was, s) = place.get();
        if was == k {
            return Some(s);
        }
        let (steps, lowest) = (score::held_steps(b, m, *c, false, self.reads.up), score::held_steps(b, m, *c, true, self.reads.up));
        let s = HeldCard { steps, more: lowest.mult - steps.mult, lowest: lowest.told, rank: c.rank.0, stone: c.is_stone() };
        place.set((k, s));
        Some(s)
    }
}

impl Scorer {
    /// `b` with every roll failing
    pub(crate) fn of(b: &Board) -> Scorer {
        Scorer::with(b, BoardMeta::of(b), false)
    }

    /// `b`, its own `meta` known, with every roll failing or (`up`) succeeding
    pub(crate) fn with(b: &Board, meta: BoardMeta, up: bool) -> Scorer {
        let mut s = Scorer { meta, up, cards: None, hands: RefCell::new(Vec::new()), len: b.blind.active("bl_psychic"), faces: false, blackboard: false, fist: false, moon: false, baron: false, every: false, dice: false, key: OnceCell::new() };
        let mut parts = !meta.overflow && !meta.has_copy && !b.blind.active("bl_hook");
        for j in b.jokers.iter().filter(|j| !j.debuff) {
            match score::main_reads(j.kind) {
                MainReads::No => {}
                MainReads::Len => s.len = true,
                MainReads::Faces => s.faces = true,
                MainReads::Held => s.blackboard = true,
                MainReads::More => parts = false,
            }
            match j.kind {
                Kind::RaisedFist => s.fist = true,
                Kind::ShootTheMoon => s.moon = true,
                Kind::Baron => s.baron = true,
                Kind::ReservedParking => (s.every, s.dice) = (true, true),
                Kind::Business | Kind::Bloodstone | Kind::LuckyCat => s.dice = true,
                _ => {}
            }
        }
        if parts {
            s.cards = Some(CardTable::of(b, &meta, up));
        }
        s
    }

    /// What it reads beyond the cards' own parts
    fn fields(&self) -> [bool; 7] {
        [self.len, self.faces, self.blackboard, self.fist, self.moon, self.baron, self.every]
    }

    /// (tests: that the parts of a hand, told as `f`, make the whole)
    #[inline(always)]
    fn check(&self, f: Floor, b: &Board, played: &[Card], held: &[Card], info: HandInfo) {
        debug_assert_eq!(f, self.whole(b, played, held, info), "the parts of a hand and the whole: {played:?} {held:?} on {:?}", b.jokers);
    }

    /// `played` (making `info`) scored beside `held` on `b`, the board this was made of
    pub(crate) fn score(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Floor {
        if let Some(f) = self.in_parts(b, played, held, info) {
            if sampled() {
                self.check(f, b, played, held, info);
            }
            return f;
        }
        self.score_apart(b, played, held, info)
    }

    /// `score` of a hand not told in parts: a whole pass, remembered
    pub(crate) fn score_apart(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Floor {
        let Some(board) = *self.key.get_or_init(|| {
            (!b.blind.active("bl_hook")).then(|| {
                let mut k = Key::new();
                k.scoring(b);
                k.word(self.up as u64);
                k.halves()
            })
        }) else {
            return self.whole(b, played, held, info);
        };
        let key = self.hand_key(board, played, held, info);
        let place = (key.0 >> 32) as usize % PLACES;
        if let Some(f) = SEEN.with(|s| s.borrow().get(place).filter(|x| x.0 == key).map(|x| x.1)) {
            return f;
        }
        let o = self.whole(b, played, held, info);
        SEEN.with(|s| {
            let mut s = s.borrow_mut();
            if s.is_empty() {
                s.resize(PLACES, ((0, 0), Floor { score: 0.0, sure: 0.0, unbalanced: (0.0, 0.0), hand: HandType::HighCard, held_used: false, asked: false }));
            }
            s[place] = (key, o);
        });
        o
    }

    /// The hand by one pass of it all
    fn whole(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Floor {
        let mut rolls = Alike::new(self.up);
        let o = score::score_eval_with_meta(b, &self.meta, played, held, info, &mut rolls);
        Floor { score: o.score, sure: o.sure, unbalanced: o.unbalanced, hand: o.hand, held_used: o.held_used, asked: rolls.asked }
    }

    /// The hand as the sum of its parts; none where it isn't one
    #[inline]
    fn in_parts(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Option<Floor> {
        let (of, beside) = self.tell(b, played, held, info)?;
        self.told(b, played, held, info, of, beside)
    }

    /// What the hand's cards add, those played and those held; none where that can't be told
    #[inline]
    fn tell(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Option<(Tally, Tally)> {
        let of = self.tell_played(b, played, info)?;
        let beside = self.tell_held(b, held)?.tally();
        Self::tells(&of, &beside).then_some((of, beside))
    }

    /// Whether a hand is the sum of what its cards add, `of` played and `beside` held
    #[inline(always)]
    fn tells(of: &Tally, beside: &Tally) -> bool {
        let told = of.told | beside.told;
        // (a card's roll may change which order is best: `Pass::arrangement`)
        told & CardSteps::APART == 0 && (told & CardSteps::TIMES == 0 || told & CardSteps::ROLLS == 0)
    }

    /// The cards of `played` that score, together; none where one can't be told in parts
    #[inline]
    pub(crate) fn tell_played(&self, b: &Board, played: &[Card], info: HandInfo) -> Option<Tally> {
        let table = self.cards.as_ref()?;
        let mut of = Tally::NONE;
        for i in info.scoring_iter() {
            of.add(&table.played(b, &self.meta, &played[i])?);
        }
        (!played.iter().any(|c| c.face_down)).then_some(of)
    }

    /// The cards `held` beside a hand, together; none where one can't be told in parts
    #[inline]
    pub(crate) fn tell_held(&self, b: &Board, held: &[Card]) -> Option<Held> {
        let mut all = Held::NONE;
        for c in held {
            all.add(&self.held_card(b, c)?, self.fist);
        }
        Some(all)
    }

    #[inline(always)]
    fn held_card(&self, b: &Board, c: &Card) -> Option<HeldCard> {
        let table = self.cards.as_ref()?;
        if c.face_down {
            return None;
        }
        if self.meta.held_ind_mask == 0 && !self.blackboard && c.enhancement != Some(Enhancement::Steel) {
            return Some(HeldCard::NONE);
        }
        table.held(b, &self.meta, c)
    }

    /// The cards of a hand (up to 32) told once for all its plays; none where one can't be
    pub(crate) fn cards(&self, b: &Board, hand: &[Card]) -> Option<Cards> {
        let table = self.cards.as_ref()?;
        let mut cards = Cards { played: Vec::with_capacity(hand.len()), held: Vec::new(), matter: 0 };
        for (i, c) in hand.iter().enumerate() {
            cards.played.push(table.played(b, &self.meta, c)?);
            let h = self.held_card(b, c)?;
            if self.fist && !h.stone || h.steps.told & !CardSteps::NOT_BLACK != 0 || h.steps.mult != 0.0 || self.blackboard {
                cards.matter |= 1 << i;
                if cards.held.is_empty() {
                    cards.held.reserve_exact(hand.len());
                }
                cards.held.resize(i, HeldCard::NONE);
                cards.held.push(h);
            }
        }
        Some(cards)
    }

    /// The play of `hand` (told in `cards`) of the cards at `at`, making `info`, beside those of the
    /// mask `held`, scored; none where it isn't told in parts
    #[inline]
    pub(crate) fn score_of(&self, b: &Board, hand: &[Card], cards: &Cards, at: &[u8], held: u32, info: HandInfo) -> Option<Floor> {
        let mut of = Tally::NONE;
        for i in info.scoring_iter() {
            of.add(&cards.played[at[i] as usize]);
        }
        let mut beside = Held::NONE;
        let mut rest = held & cards.matter;
        while rest != 0 {
            beside.add(&cards.held[rest.trailing_zeros() as usize], self.fist);
            rest &= rest - 1;
        }
        let beside = beside.tally();
        if !Self::tells(&of, &beside) {
            return None;
        }
        let played = || at.iter().map(|&i| hand[i as usize]).collect::<Vec<Card>>();
        let left = || (0..hand.len().min(32)).filter(|i| held >> i & 1 != 0).map(|i| hand[i]).collect::<Vec<Card>>();
        let f = self.of_kind(b, at.len(), info, of, beside, |s| score::hand_steps(b, &s.meta, &played(), &left(), info, s.up));
        if sampled() && let Some(f) = f {
            self.check(f, b, &played(), &left(), info);
        }
        f
    }

    /// `played` (its scoring cards told as `of`) beside cards told as `beside` (`held` lists them),
    /// scored; none where it isn't told in parts
    #[inline]
    pub(crate) fn score_told(&self, b: &Board, played: &[Card], info: HandInfo, of: &Tally, beside: &Held, held: impl Fn() -> Vec<Card>) -> Option<Floor> {
        let beside = beside.tally();
        if !Self::tells(of, &beside) {
            return None;
        }
        let f = self.of_kind(b, played.len(), info, *of, beside, |s| score::hand_steps(b, &s.meta, played, &held(), info, s.up));
        if sampled() && let Some(f) = f {
            self.check(f, b, played, &held(), info);
        }
        f
    }

    /// The hand `played` (making `info`) beside `held` but for what its Lucky cards roll, to score on
    /// rolls; none where another roll is asked for or a ×Mult reads where a card goes, or it isn't told in
    /// parts
    pub(crate) fn on_rolls(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Option<OnRolls> {
        if self.dice || self.up {
            return None;
        }
        let (of, beside) = self.tell(b, played, held, info)?;
        if (of.told | beside.told) & CardSteps::TIMES != 0 || beside.told & CardSteps::ROLLS != 0 {
            return None;
        }
        // (which works its steps out)
        self.told(b, played, held, info, of, beside)?;
        let kind = self.kind(played.len(), info, of.told, beside.told);
        let at = self.hands.borrow().iter().position(|h| h.0 == kind)?;
        let h = &self.hands.borrow()[at].1;
        (!h.rolls && !h.blocked).then_some(OnRolls { at, chips: h.chips + of.chips + beside.chips, mult: h.mult + of.mult + beside.mult, triggers: of.asks / 2 })
    }

    /// A row of cards to tell as held (`Row::but`)
    pub(crate) fn row(&self) -> Row {
        let mut first = Vec::with_capacity(9);
        first.push(Held::NONE);
        Row { cards: Vec::with_capacity(8), first, fist: self.fist }
    }

    /// What a card held adds here is read by; none where hands aren't told in parts
    pub(crate) fn reads_as(&self) -> Option<ReadAs> {
        Some(ReadAs(self.cards.clone()?, self.blackboard, self.fist))
    }

    /// Whether it reads the cards held as `other` does
    #[inline(always)]
    pub(crate) fn reads_like(&self, other: &ReadAs) -> bool {
        self.cards.as_ref().is_some_and(|c| Rc::ptr_eq(c, &other.0)) && (self.blackboard, self.fist) == (other.1, other.2)
    }

    /// The hand (`played`, making `info`) of cards that add `of`, beside `held` that add `beside`
    /// (`tell`); none where it isn't their sum
    #[inline]
    fn told(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo, of: Tally, beside: Tally) -> Option<Floor> {
        self.of_kind(b, played.len(), info, of, beside, |s| score::hand_steps(b, &s.meta, played, held, info, s.up))
    }

    /// `told`, `steps` working out what the hand is but for its cards the first time it's met
    #[inline(always)]
    fn of_kind(&self, b: &Board, len: usize, info: HandInfo, of: Tally, beside: Tally, steps: impl FnOnce(&Self) -> HandSteps) -> Option<Floor> {
        let kind = self.kind(len, info, of.told, beside.told);
        let mut hands = self.hands.borrow_mut();
        let at = match hands.iter().position(|h| h.0 == kind) {
            Some(at) => at,
            None => {
                hands.push((kind, steps(self)));
                hands.len() - 1
            }
        };
        self.sum(b, &hands[at].1, info, of, beside)
    }

    /// Which hand it is but for what its cards add: its type, and what the jokers read of its cards
    /// beyond that (`score::main_reads`)
    #[inline(always)]
    fn kind(&self, len: usize, info: HandInfo, of: u8, beside: u8) -> u32 {
        let red = self.blackboard && beside & CardSteps::NOT_BLACK != 0;
        let faces = self.faces && of & CardSteps::FACE != 0;
        info.contains as u32 | if self.len { (len as u32) << 16 } else { 0 } | (faces as u32) << 24 | (red as u32) << 25
    }

    /// A hand of type `h` and the cards played and held, together; none where the numbers don't add up
    /// whole
    #[inline(always)]
    fn sum(&self, b: &Board, h: &HandSteps, info: HandInfo, of: Tally, beside: Tally) -> Option<Floor> {
        let told = of.told | beside.told;
        if h.blocked {
            return Some(Floor { score: 0.0, sure: 0.0, unbalanced: (0.0, 0.0), hand: info.hand, held_used: false, asked: h.rolls });
        }
        if !(score::adds_whole(h.chips) && score::adds_whole(h.mult)) {
            return None;
        }
        let mut mult = h.mult + of.mult;
        if told & CardSteps::TIMES == 0 {
            mult += beside.mult;
        } else {
            mult = (mult * of.x + beside.mult) * beside.x;
            // every step on the way there no larger, nor with a finer part: none was rounded
            if !score::adds_whole(mult * of.fine * beside.fine) {
                return None;
            }
        }
        let (unbalanced, score) = h.score(b, h.chips + of.chips + beside.chips, mult);
        Some(Floor { score, sure: score, unbalanced, hand: info.hand, held_used: h.held_used || beside.told & CardSteps::USED != 0, asked: h.rolls || told & CardSteps::ROLLS != 0 })
    }

    fn hand_key(&self, board: (u64, u64), played: &[Card], held: &[Card], info: HandInfo) -> (u64, u64) {
        let mut k = Key::from(board);
        k.word(info.scoring_mask as u64 | (info.contains as u64) << 32 | (info.hand as u64) << 48 | (played.len() as u64) << 56);
        played.iter().for_each(|c| k.scored(c));
        // the cards held that something reads, in their order (a held card nothing reads adds no step
        // and moves none: `HeldReads`)
        if self.every || held.iter().chain(played).any(|c| c.face_down) {
            k.word(1);
            held.iter().for_each(|c| k.scored(c));
            return k.halves();
        }
        let lowest = if self.fist { held.iter().filter(|c| !c.is_stone()).map(|c| c.rank.0).min() } else { None };
        let mut red = false;
        for c in held {
            let rank = if c.is_stone() { 0 } else { c.rank.0 };
            if c.enhancement == Some(Enhancement::Steel) && !c.debuff || self.moon && rank == 12 || self.baron && rank == 13 || lowest == Some(rank) {
                k.scored(c);
            }
            red |= self.blackboard && !score::is_black(c, self.meta.flags.smeared);
        }
        k.word(2 | (red as u64) << 2);
        k.halves()
    }

    /// `played` (making `info`) beside `held` scored on the next of `rolls`: as
    /// `score::score_eval_with_meta`, the rolls left where it leaves them
    pub(crate) fn on(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut (impl Rolls + Clone)) -> f64 {
        let whole = |r: &mut _| score::score_eval_with_meta(b, &self.meta, played, held, info, r).score;
        match self.on_rolls(b, played, held, info) {
            Some(hand) => {
                let mut same = rolls.clone();
                let x = self.rolled(b, &hand, rolls);
                if sampled() {
                    debug_assert_eq!((x, rolls.clone().unit()), (whole(&mut same), same.unit()), "{played:?} {held:?} on {:?}", b.jokers);
                }
                x
            }
            None => whole(rolls),
        }
    }

    /// What `hand` (this board's: `on_rolls`) scores on the next of `rolls`, asked for as a whole pass of
    /// it does: each trigger of a Lucky card its Mult, then its money
    pub(crate) fn rolled(&self, b: &Board, hand: &OnRolls, rolls: &mut impl Rolls) -> f64 {
        let mut mult = hand.mult;
        for _ in 0..hand.triggers {
            if rolls.chance(b.probability / 5.0) {
                mult += 20.0;
            }
            rolls.chance(b.probability / 15.0);
        }
        self.hands.borrow()[hand.at].1.score(b, hand.chips, mult).1
    }

    /// The hand `played` makes on this board
    pub(crate) fn detect(&self, played: &[Card]) -> HandInfo {
        hand::detect(played, self.meta.flags)
    }
}

/// A hand but for what its Lucky cards roll (`Scorer::on_rolls`)
pub(crate) struct OnRolls {
    /// its steps' place in `Scorer::hands`
    at: usize,
    chips: f64,
    mult: f64,
    /// how often its Lucky cards score
    triggers: u32,
}

/// A hand to score: the cards played, those held and the hand they make
type Hand = (Vec<Card>, Vec<Card>, HandInfo);

/// Hands scored on one board after another alike but for the order its jokers sit in (the order
/// search's deals): what their cards add is the same on each, and told once
pub(crate) struct Dealt {
    pub(crate) hands: Vec<Hand>,
    told: std::sync::Mutex<Vec<std::sync::Arc<Tallied>>>,
}

/// What the cards of `Dealt`'s hands add on boards that read them so
struct Tallied {
    reads: CardReads,
    fields: [bool; 7],
    /// the kinds of hand among them (`Scorer::kind`), each by the first of them
    kinds: Vec<(u32, usize)>,
    /// each hand's kind (its place in `kinds`) and what its cards add, played and held; none where it
    /// can't be told so
    hands: Vec<Option<(usize, Tally, Tally)>>,
}

/// `Dealt`'s hands on one board
pub(crate) struct DealtOn<'a> {
    hands: &'a [Hand],
    b: &'a Board,
    scorer: Scorer,
    told: Option<(std::sync::Arc<Tallied>, Vec<HandSteps>)>,
}

impl Dealt {
    pub(crate) fn new(hands: Vec<Hand>) -> Dealt {
        Dealt { hands, told: Default::default() }
    }

    /// The hands on `b`, every roll failing or (`up`) succeeding
    pub(crate) fn on<'a>(&'a self, b: &'a Board, up: bool) -> DealtOn<'a> {
        let scorer = Scorer::with(b, BoardMeta::of(b), up);
        let told = scorer.cards.is_some().then(|| {
            let mut told = self.told.lock().unwrap();
            let same = |t: &std::sync::Arc<Tallied>| t.fields == scorer.fields() && t.reads.are(b, &scorer.meta, up);
            let t = match told.iter().find(|t| same(t)) {
                Some(t) => t.clone(),
                None => {
                    let t = std::sync::Arc::new(Tallied::of(&scorer, b, &self.hands));
                    told.push(t.clone());
                    t
                }
            };
            drop(told);
            let steps = t.kinds.iter().map(|&(_, i)| score::hand_steps(b, &scorer.meta, &self.hands[i].0, &self.hands[i].1, self.hands[i].2, up)).collect();
            (t, steps)
        });
        DealtOn { hands: &self.hands, b, scorer, told }
    }
}

impl Tallied {
    fn of(s: &Scorer, b: &Board, hands: &[Hand]) -> Tallied {
        let mut kinds: Vec<(u32, usize)> = vec![];
        let hands = hands
            .iter()
            .enumerate()
            .map(|(i, (played, held, info))| {
                let (of, beside) = s.tell(b, played, held, *info)?;
                let kind = s.kind(played.len(), *info, of.told, beside.told);
                let at = kinds.iter().position(|k| k.0 == kind).unwrap_or_else(|| {
                    kinds.push((kind, i));
                    kinds.len() - 1
                });
                Some((at, of, beside))
            })
            .collect();
        Tallied { reads: CardReads::of(b, &s.meta, s.up), fields: s.fields(), kinds, hands }
    }
}

impl DealtOn<'_> {
    /// Hand `i` scored: the same as `Scorer::score`
    pub(crate) fn score(&self, i: usize) -> Floor {
        let (played, held, info) = &self.hands[i];
        if let Some((t, steps)) = &self.told
            && let Some((kind, of, beside)) = &t.hands[i]
            && let Some(f) = self.scorer.sum(self.b, &steps[*kind], *info, *of, *beside)
        {
            self.scorer.check(f, self.b, played, held, *info);
            return f;
        }
        self.scorer.whole(self.b, played, held, *info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;
    use crate::engine::{Joker, Rng};
    use crate::model::{Edition, Rank, Seal};

    /// Boards of any jokers the game has, under every blind and deck rule a score reads, with cards
    /// of every kind: the board, cards to play and cards held
    fn dealt(rng: &mut Rng, keys: &[&str]) -> (Board, Vec<Card>) {
        let mut at = |n: usize| rng.below(n);
        let mut b = Board::empty();
        for _ in 0..at(7) {
            let mut j = Joker::from_key(keys[at(keys.len())], GameData::bundled()).expect("a joker");
            j.edition = [None, None, None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome)][at(6)];
            j.debuff = at(12) == 0;
            (j.mult, j.x_mult) = ([j.mult, 3.0, 14.0][at(3)], [j.x_mult, j.x_mult, 2.25][at(3)]);
            b.jokers.push(j);
        }
        for h in 0..12 {
            b.levels[h] = b.levels[h].with_level(1 + at(5) as i64);
            (b.levels[h].played, b.levels[h].played_this_round) = (at(9) as i64, at(2) as i64);
        }
        b.blind.key = ["bl_small", "bl_small", "bl_small", "bl_psychic", "bl_eye", "bl_mouth", "bl_arm", "bl_ox", "bl_tooth", "bl_flint"][at(10)].into();
        b.blind.disabled = at(8) == 0;
        b.blind.eye_seen = at(1 << 12) as u16;
        b.blind.mouth_only = Some(HandType::ALL[at(12)]);
        (b.most_played, b.dollars, b.plasma) = (Some(HandType::ALL[at(12)]), at(30) as f64, at(6) == 0);
        (b.hands_left, b.discards_left, b.hands_played, b.deck_remaining) = (1 + at(3) as i64, at(3) as i64, at(9) as i64, at(40) as i64);
        (b.idol, b.ancient_suit) = (Some((2 + at(13) as u8, Suit::ALL[at(4)])), Some(Suit::ALL[at(4)]));
        (b.observatory, b.planets_held) = (at(8) == 0, vec![HandType::ALL[at(12)], HandType::ALL[at(12)]]);
        b.probability = [1.0, 1.0, 2.0, 4.0][at(4)];
        let plain = at(2) == 0;
        let cards = (0..9)
            .map(|_| {
                let c = Card::new(Rank(2 + at(13) as u8), Suit::ALL[at(4)]);
                if plain && at(8) > 0 {
                    return c;
                }
                Card {
                    enhancement: [None, Some(Enhancement::Bonus), Some(Enhancement::Mult), Some(Enhancement::Wild), Some(Enhancement::Glass), Some(Enhancement::Steel), Some(Enhancement::Stone), Some(Enhancement::Gold), Some(Enhancement::Lucky)][at(9)],
                    edition: [None, None, None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome)][at(6)],
                    seal: [None, None, Some(Seal::Red), Some(Seal::Gold)][at(4)],
                    perma_bonus: [0.0, 0.0, 15.0, 2.5][at(4)],
                    debuff: at(8) == 0,
                    face_down: at(20) == 0,
                    ..c
                }
            })
            .collect();
        (b, cards)
    }

    /// One thing a score may read of a board, changed
    fn changed(b: &mut Board, rng: &mut Rng) {
        let hand = HandType::ALL[rng.below(12)];
        match rng.below(30) {
            0 => b.hands_left = 3 - b.hands_left.min(2),
            1 => b.idol = Some((2 + rng.below(13) as u8, Suit::ALL[rng.below(4)])),
            2 => b.ancient_suit = Some(Suit::ALL[rng.below(4)]),
            3 => b.levels[rng.below(12)].chips += 10.0,
            4 => b.plasma ^= true,
            5 => b.jokers.iter_mut().for_each(|j| j.extra.n += 1.0),
            6 => b.jokers.reverse(),
            7 => b.probability = [1.0, 2.0, 4.0][rng.below(3)],
            8 => b.jokers.iter_mut().for_each(|j| j.mult += 1.0),
            9 => b.dollars += 5.0,
            10 => b.discards_left += 1,
            11 => b.hands_played += 1,
            12 => b.deck_remaining += 1,
            13 => b.skips += 1,
            14 => b.tarots_used += 1,
            15 => b.steel_tally += 1,
            16 => b.stone_tally += 1,
            17 => b.driver_tally += 16,
            18 => b.playing_cards -= 3,
            19 => b.joker_slots += 1,
            20 => b.most_played = Some(hand),
            21 => b.blind.eye_seen ^= hand.bit(),
            22 => b.blind.mouth_only = Some(hand),
            23 => b.planets_held = vec![hand],
            24 => b.levels.iter_mut().for_each(|l| (l.played, l.played_this_round) = (l.played + 2, 1 - l.played_this_round.min(1))),
            25 => b.jokers.iter_mut().for_each(|j| j.sell_value += 1.0),
            26 => b.jokers.iter_mut().for_each(|j| j.hands_played_at_create += 1.0),
            27 => b.jokers.iter_mut().for_each(|j| (j.caino_xmult, j.x_mult) = (j.caino_xmult + 1.0, j.x_mult + 0.5)),
            28 => b.jokers.iter_mut().for_each(|j| j.to_do_hand = Some(hand)),
            _ => b.blind.disabled ^= true,
        }
    }

    /// A hand told in parts, or remembered, is the one a whole pass scores, and so is one scored on
    /// rolls, leaving them where the pass does: every joker, blind, deck rule and kind of card, the same
    /// hands on boards that differ in one thing (so its tables are met again, and another's aren't)
    #[test]
    fn parts_of_a_hand_are_the_whole() {
        let keys: Vec<&str> = GameData::bundled().centers.iter().filter(|c| c.set == "Joker").map(|c| c.key.as_str()).collect();
        let mut rng = Rng::new(0x666c_6f6f);
        let (mut parts, mut apart, mut rolled, mut met) = (0, 0, 0, std::collections::HashSet::new());
        for _ in 0..if cfg!(debug_assertions) { 4000 } else { 40_000 } {
            let (mut b, cards) = dealt(&mut rng, &keys);
            let up = rng.below(4) == 0;
            let deals: Vec<(Vec<Card>, usize)> = (0..6)
                .map(|_| {
                    let mut cards = cards.clone();
                    crate::sim::shuffle(&mut cards, &mut rng);
                    (cards, 1 + rng.below(5))
                })
                .collect();
            for _ in 0..3 {
                let s = Scorer::with(&b, BoardMeta::of(&b), up);
                for (cards, n) in &deals {
                    let (played, held) = cards.split_at(*n);
                    let info = s.detect(played);
                    let whole = s.whole(&b, played, held, info);
                    let told = s.in_parts(&b, played, held, info);
                    assert_eq!(s.score(&b, played, held, info), whole, "{played:?} {held:?} on {b:?}");
                    match told {
                        Some(f) => {
                            assert_eq!(f, whole, "{played:?} {held:?} on {b:?}");
                            parts += 1;
                            met.extend(b.jokers.iter().filter(|j| !j.debuff).map(|j| j.key.clone()));
                        }
                        None => apart += 1,
                    }
                    let mut on = Rng::new(rng.next_u64());
                    let mut pass = on.clone();
                    rolled += s.on_rolls(&b, played, held, info).is_some() as usize;
                    let x = s.on(&b, played, held, info, &mut on);
                    assert_eq!(x, score::score_eval_with_meta(&b, &s.meta, played, held, info, &mut pass).score, "rolled: {played:?} {held:?} on {b:?}");
                    assert_eq!(on.state(), pass.state(), "rolls left: {played:?} {held:?} on {b:?}");
                }
                changed(&mut b, &mut rng);
            }
        }
        assert!(parts > 20_000 && rolled > 5_000, "{parts} in parts, {apart} whole; {rolled} on rolls");
        // on boards of every joker but those that read more of a hand (`score::main_reads`) or copy
        let missing: Vec<&str> = keys.iter().filter(|k| !met.contains(**k)).copied().collect();
        let whole: Vec<&str> = keys.iter().filter(|k| Joker::from_key(k, GameData::bundled()).is_some_and(|j| score::main_reads(j.kind) == MainReads::More || matches!(j.kind, Kind::Blueprint | Kind::Brainstorm))).copied().collect();
        assert_eq!(missing, whole);
    }
}
