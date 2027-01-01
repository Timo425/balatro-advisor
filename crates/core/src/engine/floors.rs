//! What a hand scores with every roll failing (or every one succeeding), for the simulated player, which asks it of hundreds of
//! hands a decision: `Scorer::score`, the same as a whole pass (`score::score_eval_with_meta`) told
//! in parts. Where each card adds its own Chips and Mult whatever is beside it, those are worked out
//! once a card (`score::played_steps`, `score::held_steps`: a pass of that card alone) and kept for
//! every board whose jokers read cards the same (`CardTable`); what the jokers make of the hand is
//! worked out once a type of hand (`score::hand_steps`), and a hand is their sum (`Tally`). Whole numbers
//! all of them, so the order they add up in is no matter; and as a player arranges the cards for the
//! most (`Ops::best_order`), those with a ×Mult (Steel, Glass, Baron's Kings) multiply after the played, or
//! the held, that add. With a copy joker that is so on each order the jokers can be put in, and under
//! The Hook for each set of cards it could take (`Moves`). A hand this doesn't hold for (a card that does
//! both, an effect that reads where a card sits, a face-down card: `CardSteps::APART`,
//! `score::main_reads`) is scored by a whole pass, remembered by all it reads (`Key::scoring`).
//! Tests score every hand both ways.

use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use super::hand::{self, HandInfo, HandType};
use super::joker::{Extra, Kind};
use super::rng::Rolls;
use super::score::{self, Board, BoardMeta, Alike, CardSteps, HandLeft, HandSteps, HookSet, JokerState, MainReads};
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
    /// its copy joker's moves, and its hands under The Hook, told in parts (`Moves`), once enough are
    /// scored here
    moves: OnceCell<Option<Rc<Moves>>>,
    /// how many hands were scored before that
    before: Cell<u8>,
    /// the jokers stay as they sit, a copy joker among them too, and The Hook has taken its cards: no
    /// move and no set of cards taken is tried
    sits: bool,
    /// the board as a whole pass reads it (`Key::scoring`, under The Hook `Key::hooked` too), once asked
    key: OnceCell<(u64, u64)>,
}

/// The parts of the cards met on boards whose jokers read them the same (`CardReads`), each card in
/// the one place `card_place` gives it
struct CardTable {
    reads: CardReads,
    played: [Cell<(u64, CardSteps)>; CARD_PLACES],
    /// (and as the lowest card held: `score::held_steps`)
    held: [Cell<(u64, HeldCard)>; CARD_PLACES],
}

/// A card's place in a `CardTable`: by its rank and suit, and apart from most others of them by what's on it
const CARD_PLACES: usize = 256;

#[inline(always)]
fn card_place(code: u64) -> usize {
    (code & 63 | (code >> 8 ^ code >> 10 ^ code >> 12 ^ code >> 16 ^ code >> 20 ^ code >> 32) << 6) as usize % CARD_PLACES
}

/// All a card's own part reads of the board (`Pass::calc` in the contexts of one card):
/// - the jokers asked about cards (`BoardMeta`'s masks), and those that make a card `CardSteps::APART`
///   (Vampire, Midas Mask, Bull, Bootstraps, Matador);
/// - the rules of a hand, and the odds (a roll sure to succeed does);
/// - whether this is the round's last hand (Dusk), and the cards The Idol and Ancient Joker want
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
        (0..b.jokers.len()).filter_map(move |j| {
            let acts = &b.jokers[score::effective_place(b, j)?];
            let (k, x) = (acts.kind, &acts.extra);
            (mask >> j & 1 != 0 || matches!(k, Kind::Vampire | Kind::MidasMask | Kind::Bull | Kind::Bootstraps | Kind::Matador)).then_some((k, x))
        })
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
const TABLES: usize = 32;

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

    /// Whether it does anything held on `on`'s board, alone or as one of them all
    #[inline(always)]
    fn matters(&self, on: &Scorer) -> bool {
        on.fist && !self.stone || self.steps.told & !CardSteps::NOT_BLACK != 0 || self.steps.mult != 0.0 || on.blackboard
    }
}

/// The cards of a hand as its plays score them (`Scorer::cards`): what each adds played, and held
pub(crate) struct Cards {
    played: Vec<CardSteps>,
    /// (up to the last that does anything)
    held: Vec<HeldCard>,
    /// those that do anything held
    matter: u32,
    /// on a board with `Moves`: these for each of their `Side::alike` instead, every roll failing and
    /// (once asked) succeeding
    #[allow(clippy::type_complexity)]
    moved: Option<Box<[OnceCell<Option<Vec<Cards>>>; 2]>>,
}

impl Cards {
    /// What the play of those at `at`, making `info`, and those of the mask `held` add on `s`'s board
    #[inline(always)]
    fn tell(&self, s: &Scorer, at: &[u8], held: u32, info: HandInfo) -> (Tally, Tally) {
        let mut of = Tally::NONE;
        for i in info.scoring_iter() {
            of.add(&self.played[at[i] as usize]);
        }
        let mut beside = Held::NONE;
        let mut rest = held & self.matter;
        while rest != 0 {
            beside.add(&self.held[rest.trailing_zeros() as usize], s.fist);
            rest &= rest - 1;
        }
        (of, beside.tally())
    }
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

/// A card as a score reads it in one number (its low bits: rank and suit), never 0; none where its bonus chips don't fit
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
                t.insert(0, Rc::new(CardTable { reads: CardReads::of(b, m, up), played: [const { Cell::new((0, NOTHING)) }; CARD_PLACES], held: [const { Cell::new((0, HeldCard::NONE)) }; CARD_PLACES] }));
            }
            t[0].clone()
        })
    }

    #[inline(always)]
    fn played(&self, b: &Board, m: &BoardMeta, c: &Card) -> Option<CardSteps> {
        let k = code(c)?;
        let place = &self.played[card_place(k)];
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
        let place = &self.held[card_place(k)];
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
        Scorer::made(b, meta, up, !meta.has_copy && !b.blind.active("bl_hook"))
    }

    /// `with`, as `Scorer::sits` says
    fn made(b: &Board, meta: BoardMeta, up: bool, sits: bool) -> Scorer {
        let mut s = Scorer { meta, up, cards: None, hands: RefCell::new(Vec::new()), len: b.blind.active("bl_psychic"), faces: false, blackboard: false, fist: false, moon: false, baron: false, every: false, dice: false, moves: OnceCell::new(), before: Cell::new(0), sits, key: OnceCell::new() };
        let mut parts = !meta.overflow && sits;
        for j in (0..b.jokers.len()).filter_map(|j| score::effective_joker(b, j)) {
            match score::main_reads(j.kind) {
                MainReads::No => {}
                MainReads::Len => s.len = true,
                MainReads::Faces => s.faces = true,
                MainReads::Held => s.blackboard = true,
                // (The Tooth takes $1 a card played; a Lucky card's money is rolled: `on_rolls`)
                MainReads::Money => (s.len, s.dice) = (s.len || b.blind.active("bl_tooth"), true),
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

    /// `score` of a hand not told in parts alone: by its copy joker's moves and the cards The Hook takes
    /// (`Moves`), or a whole pass, remembered
    pub(crate) fn score_apart(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Floor {
        if let Some(f) = self.moves(b).and_then(|m| m.score(self.up, &Dealing { played, held }, info)) {
            if sampled() {
                self.check(f, b, played, held, info);
            }
            return f;
        }
        // (not under The Hook, whose discard reads and changes the board too)
        if b.blind.active("bl_hook") {
            return self.whole(b, played, held, info);
        }
        debug_assert!(!(self.sits && self.meta.has_copy), "a copy joker kept where it sits: not in the key");
        let key = self.hand_key(self.key(b), played, held, info);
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

    /// What the hand leaves (`score::score_detected`) on the board this was made of, every roll failing
    pub(crate) fn leaves(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> HandLeft {
        debug_assert!(!self.up);
        let whole = || HandLeft::from(score::score_detected(b, played, held, info, &mut Alike::new(false), false));
        let Some(left) = self.moves(b).and_then(|m| m.leaves(&Dealing { played, held }, info)) else { return whole() };
        if sampled() {
            debug_assert_eq!(left, whole(), "what a hand leaves: {played:?} {held:?} on {:?}", b.jokers);
        }
        left
    }

    /// `leaves` once The Hook took each of `sets` of the cards held
    pub(crate) fn leaves_each(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo, sets: &[Vec<usize>]) -> Vec<HandLeft> {
        debug_assert!(!self.up);
        let whole = || score::score_each_set(b, &self.meta, played, held, info, sets).into_iter().map(HandLeft::from).collect();
        let Some(left) = self.moves(b).and_then(|m| m.leaves_each(&Dealing { played, held }, info, sets)) else { return whole() };
        if sampled() {
            debug_assert_eq!(left, whole(), "what a hand leaves: {played:?} {held:?} on {:?}", b.jokers);
        }
        left
    }

    /// The copy joker's moves on `b`, and its hands under The Hook; none without either, where they aren't
    /// told in parts, or for the first few hands on a board not met before (making them costs about as
    /// much as those)
    #[inline]
    fn moves(&self, b: &Board) -> Option<&Moves> {
        self.moves_after(b, FEW)
    }

    /// `moves`, made once `few` hands were scored
    fn moves_after(&self, b: &Board, few: u8) -> Option<&Moves> {
        if self.sits || self.meta.overflow {
            return None;
        }
        if let Some(m) = self.moves.get() {
            return m.as_deref();
        }
        let n = self.before.get();
        self.before.set(n.saturating_add(1));
        let m = Moves::on(self.key(b), b, &self.meta, n >= few)?;
        self.moves.get_or_init(|| m).as_deref()
    }

    fn key(&self, b: &Board) -> (u64, u64) {
        *self.key.get_or_init(|| {
            let mut k = Key::new();
            k.scoring(b);
            if b.blind.active("bl_hook") {
                k.hooked(b);
            }
            k.halves()
        })
    }

    /// The hand by one pass of it all
    fn whole(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Floor {
        let mut rolls = Alike::new(self.up);
        let o = self.pass(b, played, held, info, &mut rolls);
        Floor { score: o.score, sure: o.sure, unbalanced: o.unbalanced, hand: o.hand, held_used: o.held_used, asked: rolls.asked }
    }

    fn pass<R: Rolls + ?Sized>(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R) -> score::ScoreEval {
        if self.sits && (self.meta.has_copy || b.blind.active("bl_hook")) { score::score_sitting(b, &self.meta, played, held, info, rolls) } else { score::score_eval_with_meta(b, &self.meta, played, held, info, rolls) }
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

    /// The money the cards of a hand pay as they score; none where one can't be told in parts
    fn pays(&self, b: &Board, played: &[Card], held: &[Card], info: HandInfo) -> Option<f64> {
        let table = self.cards.as_ref()?;
        let mut pays = 0;
        for i in info.scoring_iter() {
            pays += i32::from(table.played(b, &self.meta, &played[i])?.pays);
        }
        if self.every {
            for c in held {
                pays += i32::from(self.held_card(b, c)?.steps.pays);
            }
        }
        Some(pays.into())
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
        let Some(table) = self.cards.as_ref() else {
            // (a hand has more plays than a few)
            return self.moves_after(b, 0).map(|_| Cards { played: Vec::new(), held: Vec::new(), matter: 0, moved: Some(Default::default()) });
        };
        let mut cards = Cards { played: Vec::with_capacity(hand.len()), held: Vec::new(), matter: 0, moved: None };
        for (i, c) in hand.iter().enumerate() {
            cards.played.push(table.played(b, &self.meta, c)?);
            let h = self.held_card(b, c)?;
            if h.matters(self) {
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
        // (`held` has room for so many: a search looks at no more)
        let hand = &hand[..hand.len().min(32)];
        let played = || at.iter().map(|&i| hand[i as usize]).collect::<Vec<Card>>();
        let left = || (0..hand.len()).filter(|i| held >> i & 1 != 0).map(|i| hand[i]).collect::<Vec<Card>>();
        if cards.moved.is_some() {
            let f = self.moves(b)?.score(self.up, &InHand { hand, cards, at, held }, info);
            if sampled() && let Some(f) = f {
                self.check(f, b, &played(), &left(), info);
            }
            return f;
        }
        let (of, beside) = cards.tell(self, at, held, info);
        if !Self::tells(&of, &beside) {
            return None;
        }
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
        info.contains as u32 | if self.len { (len as u32) << 16 } else { 0 } | (faces as u32) << 24 | (red as u32) << 25 | (info.hand as u32) << 26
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
        k.word(self.up as u64);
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
        if !b.blind.active("bl_hook")
            && let Some(m) = self.moves(b)
            && let Some((at, _)) = m.best(false, &Dealing { played, held }, info)
        {
            return m.orders[at].0.on(&m.orders[at].1, played, held, info, rolls);
        }
        let whole = |r: &mut _| self.pass(b, played, held, info, r).score;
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
        let odds = b.probability / 5.0;
        for _ in 0..hand.triggers {
            // (one sure to come is in `hand` already: with every roll failing it still does, `Unlucky`)
            if rolls.chance(odds) && odds < 1.0 {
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

/// A board with a copy joker or under The Hook, its hands told in parts on each order the jokers can be
/// put in for a hand: the row as it sits, first, then each move of a copy joker
/// (`score::copy_arrangements`), to choose the one that scores most as a whole pass does
/// (`score::score_arranged_jokers`); under The Hook with every set of cards it could take
/// (`score::pressed_core`)
struct Moves {
    orders: Vec<(Scorer, Board)>,
    /// the joker (its place in the row) in each place of an order
    jokers: Vec<Vec<usize>>,
    low: Side,
    /// with every roll succeeding, once a hand asked for one
    high: OnceCell<Side>,
    /// the numbers a hand can leave the jokers, by the row's places (`Kinds`)
    left: RefCell<Vec<Vec<JokerState>>>,
    /// under The Hook, each order once it took one card and once it took two; none where what its
    /// discard does depends on which
    hooked: Vec<[OnceCell<Option<Hooked>>; 2]>,
}

/// An order of `Moves` after The Hook's discard of so many cards (`score::Discarded`)
struct Hooked {
    board: Board,
    scorer: Scorer,
    /// the money the discard paid
    money: f64,
    /// the joker (its place in the row) in each place, and those the discard ate
    jokers: Vec<usize>,
    eaten: Vec<usize>,
    /// how many cards held change the jokers (`score::discard_counts`)
    counts: bool,
    /// each kind of hand on it (`Scorer::kind`), and the numbers it leaves the jokers
    kinds: RefCell<Vec<(u32, HandSteps, u16)>>,
}

/// A hand whose cards are told on `on`, for the sets of them The Hook could take
struct Press<'a> {
    on: &'a Hooked,
    played: &'a [Card],
    held: &'a [Card],
    info: HandInfo,
    of: Tally,
    cards: [HeldCard; HELD],
    /// the money the cards played pay, where that's asked
    pays: f64,
}

impl Press<'_> {
    /// What the cards `kept` of those held (a bit for each place) add, and the money they pay (Reserved
    /// Parking where its roll is sure to succeed)
    #[inline(always)]
    fn beside(&self, kept: u32) -> (Tally, f64) {
        let (mut all, mut pays) = (Held::NONE, 0);
        for c in (0..self.held.len()).filter(|i| kept >> i & 1 != 0).map(|i| &self.cards[i]) {
            all.add(c, self.on.scorer.fist);
            pays += i32::from(c.steps.pays);
        }
        (all.tally(), pays.into())
    }

    /// The hand beside them
    fn scored(&self, m: &Moves, kept: u32) -> Option<OnOrder> {
        m.left(self, kept, self.beside(kept))
    }
}

/// A hand on an order of `Moves`: its score, the money it makes and the numbers it leaves the jokers (a
/// place in `Moves::left`)
type OnOrder = (Floor, f64, u16);

/// The most cards held beside a hand under The Hook (more: scored whole)
const HELD: usize = 16;

/// `Moves`' orders with every roll alike
struct Side {
    up: bool,
    /// the orders on which the jokers read a hand's cards the same, together
    alike: Vec<Alikes>,
    /// each order's place there: which `Alikes`, and where in it
    at: Vec<(u8, u8)>,
}

struct Alikes {
    /// the orders, by their places in `Moves::orders`
    orders: Vec<usize>,
    /// what tells a card on them: the first one's
    scorer: Scorer,
    kinds: RefCell<Vec<Kinds>>,
}

/// A kind of hand (`Scorer::kind`) on each of `Alikes`' orders, and the numbers it leaves the jokers
/// (a place in `Moves::left`)
type Kinds = (u32, Vec<(HandSteps, u16)>);

/// What a hand's cards add, played and held, on the orders of an `Alikes`, the money they pay, and
/// which of its `kinds` the hand is
#[derive(Clone, Copy)]
struct ToldOn {
    of: Tally,
    beside: Tally,
    pays: f64,
    kind: usize,
}

/// A hand as `Moves` are told its cards
trait Told {
    /// What its cards add on the orders of `side.alike[k]` and, asked with `pays`, the money they pay; none
    /// where one can't be told in parts
    fn tell(&self, m: &Moves, side: &Side, k: usize, info: HandInfo, pays: bool) -> Option<(Tally, Tally, f64)>;
    /// how many cards are played
    fn len(&self) -> usize;
    fn played(&self) -> Cow<'_, [Card]>;
    fn held(&self) -> Cow<'_, [Card]>;
}

/// The cards themselves, looked up one by one
struct Dealing<'a> {
    played: &'a [Card],
    held: &'a [Card],
}

impl Told for Dealing<'_> {
    fn tell(&self, m: &Moves, side: &Side, k: usize, info: HandInfo, pays: bool) -> Option<(Tally, Tally, f64)> {
        let a = &side.alike[k];
        let (s, b) = (&a.scorer, &m.orders[a.orders[0]].1);
        let (of, beside) = (s.tell_played(b, self.played, info)?, s.tell_held(b, self.held)?.tally());
        Some((of, beside, if pays { s.pays(b, self.played, self.held, info)? } else { 0.0 }))
    }
    fn len(&self) -> usize {
        self.played.len()
    }
    fn played(&self) -> Cow<'_, [Card]> {
        self.played.into()
    }
    fn held(&self) -> Cow<'_, [Card]> {
        self.held.into()
    }
}

/// The hand at `i` of a `Dealt`, its cards told on each of `Side::alike` by all its hands at once: every roll
/// failing and, once asked, succeeding
struct InDeal<'a> {
    on: &'a DealtOn<'a>,
    i: usize,
}

impl Told for InDeal<'_> {
    #[inline]
    fn tell(&self, m: &Moves, side: &Side, k: usize, _: HandInfo, _: bool) -> Option<(Tally, Tally, f64)> {
        let told = self.on.moved[side.up as usize].get_or_init(|| side.alike.iter().map(|a| self.on.dealt.tallied(&a.scorer, &m.orders[a.orders[0]].1)).collect());
        told[k].hands[self.i].map(|(_, of, beside, pays)| (of, beside, pays))
    }
    fn len(&self) -> usize {
        self.on.dealt.hands[self.i].0.len()
    }
    fn played(&self) -> Cow<'_, [Card]> {
        self.on.dealt.hands[self.i].0.as_slice().into()
    }
    fn held(&self) -> Cow<'_, [Card]> {
        self.on.dealt.hands[self.i].1.as_slice().into()
    }
}

/// The play of `hand` (told in `cards`) of those at `at`, beside those of the mask `held`
struct InHand<'a> {
    hand: &'a [Card],
    cards: &'a Cards,
    at: &'a [u8],
    held: u32,
}

impl Told for InHand<'_> {
    #[inline]
    fn tell(&self, m: &Moves, side: &Side, k: usize, info: HandInfo, pays: bool) -> Option<(Tally, Tally, f64)> {
        let all = self.cards.moved.as_ref()?[side.up as usize].get_or_init(|| side.alike.iter().map(|a| a.scorer.cards(&m.orders[a.orders[0]].1, self.hand)).collect());
        let (cards, s) = (&all.as_ref()?[k], &side.alike[k].scorer);
        let (of, beside) = cards.tell(s, self.at, self.held, info);
        let mut paid = 0;
        if pays {
            info.scoring_iter().for_each(|i| paid += i32::from(cards.played[self.at[i] as usize].pays));
            (0..cards.held.len()).filter(|i| s.every && self.held >> i & 1 != 0).for_each(|i| paid += i32::from(cards.held[i].steps.pays));
        }
        Some((of, beside, paid.into()))
    }
    fn len(&self) -> usize {
        self.at.len()
    }
    fn played(&self) -> Cow<'_, [Card]> {
        self.at.iter().map(|&i| self.hand[i as usize]).collect()
    }
    fn held(&self) -> Cow<'_, [Card]> {
        (0..self.hand.len()).filter(|i| self.held >> i & 1 != 0).map(|i| self.hand[i]).collect()
    }
}

/// The hands a board with a copy joker or under The Hook scores whole before its moves are told in parts
const FEW: u8 = 2;
/// The boards with a copy joker or under The Hook a thread keeps the moves of, the last one used first
const MOVED: usize = 24;
/// The most ways the orders' jokers read the cards (`Side::alike`; more: scored whole)
const WAYS: usize = 8;

/// Boards' moves, each by all a score reads of its board (`Scorer::key`); none: not told in parts
type Moved = Vec<((u64, u64), Option<Rc<Moves>>)>;

thread_local! {
    static MOVES: RefCell<Moved> = const { RefCell::new(Vec::new()) };
}

impl Moves {
    /// Those of `b`, kept by what a score reads of it (`k`); the outer none: not kept, and not to `make`
    fn on(k: (u64, u64), b: &Board, meta: &BoardMeta, make: bool) -> Option<Option<Rc<Moves>>> {
        MOVES.with(|m| {
            let mut m = m.borrow_mut();
            if let Some(at) = m.iter().position(|x| x.0 == k) {
                m[..=at].rotate_right(1);
            } else if make {
                let of = Moves::of(b, meta).map(Rc::new);
                m.truncate(MOVED - 1);
                m.insert(0, (k, of));
            } else {
                return None;
            }
            Some(m[0].1.clone())
        })
    }

    fn of(b: &Board, meta: &BoardMeta) -> Option<Moves> {
        if b.jokers.len() > score::INLINE_JOKERS {
            return None;
        }
        let mut jokers = vec![(0..b.jokers.len()).collect()];
        jokers.extend(score::copy_arrangements(b));
        let mut orders = vec![(Scorer::made(b, *meta, false, true), b.clone())];
        for order in &jokers[1..] {
            // (a joker that reads more of a hand does on every order it acts in)
            orders[orders.len() - 1].0.cards.as_ref()?;
            let on = score::in_joker_order(b, order);
            orders.push((Scorer::made(&on, BoardMeta::of(&on), false, true), on));
        }
        let low = Side::of(&orders, false)?;
        let hooked = if b.blind.active("bl_hook") { orders.iter().map(|_| Default::default()).collect() } else { vec![] };
        Some(Moves { orders, jokers, low, high: OnceCell::new(), left: RefCell::new(vec![]), hooked })
    }

    /// The hand on the order the player sets for it, every roll failing or (`up`) succeeding, once The
    /// Hook took its cards; none where it isn't told in parts
    fn score(&self, up: bool, hand: &impl Told, info: HandInfo) -> Option<Floor> {
        if self.hooked.is_empty() {
            return Some(self.best(up, hand, info)?.1);
        }
        let (played, held) = (&*hand.played(), &*hand.held());
        if held.is_empty() {
            return Some(self.best(up, hand, info)?.1);
        }
        // (with every roll succeeding it takes the cards that cost least: `Pick::Best`)
        if up {
            return None;
        }
        Some(self.set_for(hand, played, held, info, false)?.1.0)
    }

    /// The order the player sets for a hand The Hook takes cards of, and the hand pressed on it (`pressed`),
    /// every roll failing: set before Play, on the cards as the player sees them, and kept only where it
    /// floors no lower than the row once the cards are taken (`score::hand_joker_order_floor`)
    fn set_for(&self, hand: &impl Told, played: &[Card], held: &[Card], info: HandInfo, pays: bool) -> Option<(usize, OnOrder)> {
        // (without the row's there's nothing to keep another order by)
        self.taken(0, held)?;
        let at = if self.orders.len() > 1 { self.best(false, hand, info)?.0 } else { 0 };
        // (the sets it could take, the same on every order)
        let sets = OnceCell::new();
        let row = self.pressed(0, played, held, info, pays, &sets)?;
        if at == 0 {
            return Some((0, row));
        }
        let set = self.pressed(at, played, held, info, pays, &sets)?;
        Some(if score::order_keeps((set.0.score, set.1), (row.0.score, row.1), set.2 == row.2) { (at, set) } else { (0, row) })
    }

    /// What the hand leaves (`Scorer::leaves`); none where it isn't told in parts
    fn leaves(&self, hand: &Dealing, info: HandInfo) -> Option<HandLeft> {
        let (played, held) = (hand.played, hand.held);
        if self.hooked.is_empty() || held.is_empty() {
            let told = self.low.tell(self, hand, info)?;
            let (i, f) = self.best_told(false, hand, info, &told)?;
            let (_, _, left) = self.low.floor(self, &told, i, info)?;
            let (k, at) = self.low.at[i];
            let kind = told[k as usize]?.kind;
            let earned = self.low.alike[k as usize].kinds.borrow()[kind].1[at as usize].0.earned;
            let (s, b) = &self.orders[i];
            return self.left_at(f, earned + s.pays(b, played, held, info)?, left, &[], 0, info);
        }
        let (i, (f, earned, left)) = self.set_for(hand, played, held, info, true)?;
        let (b, k) = (&self.orders[i].1, held.len().min(2));
        let on = self.taken(i, held)?;
        let mut all = self.left_at(f, earned, left, &on.eaten, k, info)?;
        // (each joker's numbers the mean over the sets, which leave them the same: `score::pressed_core`)
        if k < held.len() && score::hook_pick_matters(b, held) {
            let weights: Vec<f64> = score::weighted_hook_sets(b, held).iter().map(|x| x.1).collect();
            all.jokers.iter_mut().for_each(|j| *j = j.over(&weights));
        }
        Some(all)
    }

    /// `leaves` once The Hook took each of `sets`
    fn leaves_each(&self, hand: &Dealing, info: HandInfo, sets: &[Vec<usize>]) -> Option<Vec<HandLeft>> {
        let (played, held) = (hand.played, hand.held);
        if self.hooked.is_empty() || held.is_empty() {
            return None;
        }
        let k = held.len().min(2);
        let i = if self.orders.len() > 1 { self.set_for(hand, played, held, info, false)?.0 } else { 0 };
        let on = self.taken(i, held)?;
        let press = self.press(on, played, held, info, true)?;
        sets.iter()
            .map(|gone| {
                debug_assert_eq!(gone.len(), k);
                let kept = gone.iter().fold((1u32 << held.len()) - 1, |m, &g| m & !(1 << g));
                let (f, earned, left) = press.scored(self, kept)?;
                self.left_at(f, earned, left, &on.eaten, k, info)
            })
            .collect()
    }

    /// Order `i` once The Hook took its cards of those `held`; none where that depends on which
    fn taken(&self, i: usize, held: &[Card]) -> Option<&Hooked> {
        let k = held.len().min(2);
        self.hooked[i][k - 1].get_or_init(|| Hooked::of(self, i, held, k)).as_ref()
    }

    /// A hand that scores `f`, makes `earned` and leaves the jokers `left`, as `HandLeft`; none where the blind
    /// blocks it (its jokers aren't told)
    fn left_at(&self, f: Floor, earned: f64, left: u16, eaten: &[usize], hooked: usize, info: HandInfo) -> Option<HandLeft> {
        (f.sure > 0.0).then(|| HandLeft { hand: info.hand, dollars: earned, jokers: self.left.borrow()[left as usize].clone(), eaten: eaten.to_vec(), hooked })
    }

    /// A hand's cards told on `on`; none where one can't be
    fn press<'a>(&self, on: &'a Hooked, played: &'a [Card], held: &'a [Card], info: HandInfo, pays: bool) -> Option<Press<'a>> {
        if held.len() > HELD {
            return None;
        }
        let of = on.scorer.tell_played(&on.board, played, info)?;
        let mut cards = [HeldCard::NONE; HELD];
        for (c, told) in held.iter().zip(&mut cards) {
            *told = on.scorer.held_card(&on.board, c)?;
        }
        let pays = if pays || self.orders.len() > 1 { on.scorer.pays(&on.board, played, &[], info)? } else { 0.0 };
        Some(Press { on, played, held, info, of, cards, pays })
    }

    /// The hand on order `i` once The Hook took its cards: the mean over the sets it could take, as sure as
    /// the one that costs most (`score::pressed_core`), every roll failing; `pays`: with the money its cards
    /// pay, told with more orders than the row anyway (they compare it)
    fn pressed(&self, i: usize, played: &[Card], held: &[Card], info: HandInfo, pays: bool, sets: &OnceCell<Vec<(HookSet, f64)>>) -> Option<OnOrder> {
        let n = held.len();
        let k = n.min(2);
        let on = self.taken(i, held)?;
        let press = self.press(on, played, held, info, pays)?;
        let all = (1u32 << n) - 1;
        let matters = score::hook_pick_matters(&self.orders[i].1, held);
        let used = matters || on.counts;
        if !matters || k == n {
            let (f, earned, left) = press.scored(self, all & !((1 << k) - 1))?;
            return Some((Floor { held_used: f.held_used || used, ..f }, earned, left));
        }
        // what each set leaves held adds up to, and the hand beside it: the same beside the same
        let mut met: [Option<((Tally, f64), OnOrder)>; HELD] = [None; HELD];
        let (mut w, mut score, mut dollars) = (score::NO_SUM, score::NO_SUM, score::NO_SUM);
        let mut one: Option<OnOrder> = None;
        let mut asked = false;
        for (gone, weight) in sets.get_or_init(|| score::weighted_hook_sets(&self.orders[i].1, held)) {
            let kept = gone.iter().fold(all, |m, &g| m & !(1 << g));
            let beside = press.beside(kept);
            let place = met.iter().position(|x| x.is_none_or(|x| x.0 == beside));
            let hand = match place.and_then(|p| met[p]) {
                Some((_, hand)) => hand,
                None => {
                    let hand = self.left(&press, kept, beside)?;
                    if let Some(p) = place {
                        met[p] = Some((beside, hand));
                    }
                    hand
                }
            };
            let (f, earned, left) = hand;
            w += weight;
            score += f.score * weight;
            dollars += earned * weight;
            asked |= f.asked;
            if one.is_some_and(|(_, _, l)| l != left) {
                return None;
            }
            if one.is_none_or(|(o, _, _)| f.score < o.score) {
                one = Some(hand);
            }
        }
        let (f, _, left) = one?;
        Some((Floor { score: score / w, sure: f.score, asked, held_used: f.held_used || used, ..f }, dollars / w, left))
    }

    /// The hand `press` beside the cards `kept` of those held, which add `beside` and pay `paid`; none where it
    /// isn't their sum
    fn left(&self, press: &Press, kept: u32, (beside, paid): (Tally, f64)) -> Option<OnOrder> {
        let &Press { on, played, held, info, ref of, pays, .. } = press;
        if !Scorer::tells(of, &beside) {
            return None;
        }
        let (s, b) = (&on.scorer, &on.board);
        let kind = s.kind(played.len(), info, of.told, beside.told);
        let mut kinds = on.kinds.borrow_mut();
        let at = kinds.iter().position(|x| x.0 == kind).unwrap_or_else(|| {
            let held: Vec<Card> = (0..held.len()).filter(|i| kept >> i & 1 != 0).map(|i| held[i]).collect();
            let mut left = 0;
            // (a joker the discard ate is left as it was)
            let row = &self.orders[0].1;
            let steps = score::hand_steps_left(b, &s.meta, played, &held, info, false, |js| left = self.leaves_at(&on.jokers, js, row));
            kinds.push((kind, steps, left));
            kinds.len() - 1
        });
        let (_, steps, left) = &kinds[at];
        let f = s.sum(b, steps, info, *of, beside)?;
        Some((f, steps.earned + pays + paid + on.money, *left))
    }

    /// The order a hand scores most on and what it scores there, every roll failing or (`up`)
    /// succeeding: of those on which it floors no lower than on the row, makes no less money and leaves
    /// the jokers the same, the most on the mean of its floor and its ceiling
    /// (`score::score_arranged_jokers`); none where it isn't told in parts
    fn best(&self, up: bool, hand: &impl Told, info: HandInfo) -> Option<(usize, Floor)> {
        self.best_told(up, hand, info, &self.low.tell(self, hand, info)?)
    }

    /// `best` of a hand told on `low`'s orders
    fn best_told(&self, up: bool, hand: &impl Told, info: HandInfo, low: &[Option<ToldOn>; WAYS]) -> Option<(usize, Floor)> {
        let (row, row_earned, row_left) = self.low.floor(self, low, 0, info)?;
        let mut above: Option<(&Side, [Option<ToldOn>; WAYS])> = None;
        let mut high = |i: usize| -> Option<Floor> {
            if above.is_none() {
                if self.high.get().is_none() {
                    let _ = self.high.set(Side::of(&self.orders, true)?);
                }
                let side = self.high.get()?;
                above = Some((side, side.tell(self, hand, info)?));
            }
            let (side, told) = above.as_ref()?;
            Some(side.floor(self, told, i, info)?.0)
        };
        let mut bar = if row.asked { (row.score + high(0)?.score) / 2.0 } else { row.score };
        let mut best = (0, row);
        for i in 1..self.orders.len() {
            let (f, earned, left) = self.low.floor(self, low, i, info)?;
            if !score::order_keeps((f.score, earned), (row.score, row_earned), left == row_left) {
                continue;
            }
            let m = if f.asked { (f.score + high(i)?.score) / 2.0 } else { f.score };
            if score::order_beats(m, bar) {
                (bar, best) = (m, (i, f));
            }
        }
        let (i, f) = best;
        Some((i, if up && f.asked { high(i)? } else { f }))
    }

    /// `js`, the numbers of `jokers` (their places in the row), as a place in `left`; those of the row
    /// `b` not among them as they are on it
    fn leaves_at(&self, jokers: &[usize], js: &[JokerState], b: &Board) -> u16 {
        let mut row = score::joker_states(b);
        for (&j, x) in jokers.iter().zip(js) {
            row[j] = *x;
        }
        let mut left = self.left.borrow_mut();
        let at = left.iter().position(|x| *x == row).unwrap_or_else(|| {
            left.push(row);
            left.len() - 1
        });
        u16::try_from(at).expect("few kinds of hand")
    }
}

impl Hooked {
    /// Order `i` of `m` once The Hook took `k` of the cards `held`, whichever they are
    fn of(m: &Moves, i: usize, held: &[Card], k: usize) -> Option<Hooked> {
        let (s, b) = &m.orders[i];
        if score::discard_reads_cards(b, k) {
            return None;
        }
        let gone: Vec<usize> = (0..k).collect();
        let after = score::Discarded::of(b, &s.meta, held, &gone);
        let board = after.board.into_owned();
        let scorer = Scorer::made(&board, after.meta, false, true);
        scorer.cards.as_ref()?;
        let eaten = after.eaten.iter().map(|&at| m.jokers[i][at]).collect();
        let jokers = m.jokers[i].iter().enumerate().filter(|(at, _)| !after.eaten.contains(at)).map(|(_, &j)| j).collect();
        Some(Hooked { counts: score::discard_counts(b), board, scorer, money: after.money, jokers, eaten, kinds: RefCell::new(vec![]) })
    }
}

impl Side {
    /// None where a hand isn't told in parts on one of `orders`
    fn of(orders: &[(Scorer, Board)], up: bool) -> Option<Side> {
        let (mut alike, mut at): (Vec<Alikes>, Vec<(u8, u8)>) = (vec![], vec![]);
        for (i, (s, b)) in orders.iter().enumerate() {
            let scorer = Scorer::made(b, s.meta, up, true);
            let cards = scorer.cards.as_ref()?;
            let k = match alike.iter().position(|a| a.scorer.fields() == scorer.fields() && a.scorer.cards.as_ref().is_some_and(|c| Rc::ptr_eq(c, cards))) {
                Some(k) => k,
                None => {
                    alike.push(Alikes { orders: vec![], scorer, kinds: RefCell::new(vec![]) });
                    alike.len() - 1
                }
            };
            at.push((u8::try_from(k).ok()?, u8::try_from(alike[k].orders.len()).ok()?));
            alike[k].orders.push(i);
        }
        (alike.len() <= WAYS).then_some(Side { up, alike, at })
    }

    /// What the hand's cards add and which kind it is on each `Alikes`; none where one can't be told
    #[inline]
    fn tell(&self, m: &Moves, hand: &impl Told, info: HandInfo) -> Option<[Option<ToldOn>; WAYS]> {
        let mut told = [None; WAYS];
        for (k, (a, told)) in self.alike.iter().zip(&mut told).enumerate() {
            // (alike on every order, the money the cards pay tells none of them apart)
            let (of, beside, pays) = hand.tell(m, self, k, info, self.alike.len() > 1)?;
            if !Scorer::tells(&of, &beside) {
                return None;
            }
            let kind = a.scorer.kind(hand.len(), info, of.told, beside.told);
            let mut kinds = a.kinds.borrow_mut();
            let kind = kinds.iter().position(|k| k.0 == kind).unwrap_or_else(|| {
                let on = |&i: &usize| {
                    let (s, b) = &m.orders[i];
                    let mut left = 0;
                    let steps = score::hand_steps_left(b, &s.meta, &hand.played(), &hand.held(), info, self.up, |js| left = m.leaves_at(&m.jokers[i], js, &m.orders[0].1));
                    (steps, left)
                };
                kinds.push((kind, a.orders.iter().map(on).collect()));
                kinds.len() - 1
            });
            *told = Some(ToldOn { of, beside, pays, kind });
        }
        Some(told)
    }

    /// The hand `told` on order `i`, the money it makes, and the numbers it leaves the jokers
    #[inline]
    fn floor(&self, m: &Moves, told: &[Option<ToldOn>; WAYS], i: usize, info: HandInfo) -> Option<(Floor, f64, u16)> {
        let (k, at) = self.at[i];
        let (a, t) = (&self.alike[k as usize], told[k as usize].as_ref()?);
        let kinds = a.kinds.borrow();
        let (steps, left) = &kinds[t.kind].1[at as usize];
        let f = a.scorer.sum(&m.orders[i].1, steps, info, t.of, t.beside)?;
        Some((f, steps.earned + t.pays, *left))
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
    /// each hand's kind (its place in `kinds`), what its cards add, played and held, and the money they pay;
    /// none where it can't be told so
    hands: Vec<Option<(usize, Tally, Tally, f64)>>,
}

/// `Dealt`'s hands on one board
pub(crate) struct DealtOn<'a> {
    dealt: &'a Dealt,
    b: &'a Board,
    scorer: Scorer,
    told: Option<(std::sync::Arc<Tallied>, Vec<HandSteps>)>,
    /// on a board with `Moves`: what the cards add on each of their `Side::alike`, every roll failing and
    /// (once asked) succeeding
    moved: [OnceCell<Vec<std::sync::Arc<Tallied>>>; 2],
}

impl Dealt {
    pub(crate) fn new(hands: Vec<Hand>) -> Dealt {
        Dealt { hands, told: Default::default() }
    }

    /// The hands on `b`, every roll failing or (`up`) succeeding
    pub(crate) fn on<'a>(&'a self, b: &'a Board, up: bool) -> DealtOn<'a> {
        let scorer = Scorer::with(b, BoardMeta::of(b), up);
        let told = scorer.cards.is_some().then(|| {
            let t = self.tallied(&scorer, b);
            let steps = t.kinds.iter().map(|&(_, i)| score::hand_steps(b, &scorer.meta, &self.hands[i].0, &self.hands[i].1, self.hands[i].2, up)).collect();
            (t, steps)
        });
        DealtOn { dealt: self, b, scorer, told, moved: Default::default() }
    }

    /// What the hands' cards add on `b`, the board of `scorer`, which tells cards in parts
    fn tallied(&self, scorer: &Scorer, b: &Board) -> std::sync::Arc<Tallied> {
        let mut told = self.told.lock().unwrap();
        let same = |t: &&std::sync::Arc<Tallied>| t.fields == scorer.fields() && t.reads.are(b, &scorer.meta, scorer.up);
        if let Some(t) = told.iter().find(same) {
            return t.clone();
        }
        let t = std::sync::Arc::new(Tallied::of(scorer, b, &self.hands));
        told.push(t.clone());
        t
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
                Some((at, of, beside, s.pays(b, played, held, *info)?))
            })
            .collect();
        Tallied { reads: CardReads::of(b, &s.meta, s.up), fields: s.fields(), kinds, hands }
    }
}

impl DealtOn<'_> {
    /// Hand `i` scored: the same as `Scorer::score`
    pub(crate) fn score(&self, i: usize) -> Floor {
        let (played, held, info) = &self.dealt.hands[i];
        if let Some((t, steps)) = &self.told
            && let Some((kind, of, beside, _)) = &t.hands[i]
            && let Some(f) = self.scorer.sum(self.b, &steps[*kind], *info, *of, *beside)
        {
            self.scorer.check(f, self.b, played, held, *info);
            return f;
        }
        if let Some(f) = self.scorer.moves(self.b).and_then(|m| m.score(self.scorer.up, &InDeal { on: self, i }, *info)) {
            if sampled() {
                self.scorer.check(f, self.b, played, held, *info);
            }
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

    /// The jokers that read or change more than a card's own Chips and Mult, or that a discard moves: on half
    /// the boards dealt among these, so that they meet each other, a copy joker and The Hook
    const READERS: &[&str] = &[
        "j_matador", "j_bull", "j_bootstraps", "j_reserved_parking", "j_raised_fist", "j_mime", "j_baron", "j_shoot_the_moon", "j_blackboard", "j_vampire", "j_midas_mask", "j_ramen", "j_yorick", "j_green_joker",
        "j_trading", "j_mail", "j_castle", "j_hit_the_road", "j_faceless", "j_ticket", "j_rough_gem", "j_photograph", "j_ride_the_bus", "j_obelisk", "j_todo_list", "j_lucky_cat", "j_hiker", "j_space", "j_joker",
    ];

    /// Boards of any jokers the game has, under every blind and deck rule a score reads, with cards
    /// of every kind: the board, cards to play and cards held
    /// (`nth`: which board, whose turn it is among `keys`)
    fn dealt(rng: &mut Rng, keys: &[&str], nth: usize) -> (Board, Vec<Card>) {
        let mut at = |n: usize| rng.below(n);
        let mut b = Board::empty();
        let copies = at(3) == 0;
        // (every other board of any joker, each in its turn: first on the row, and then the one after a copy)
        let (any, turn) = (nth.is_multiple_of(2), nth / 2);
        let (keys, turn) = if any { (keys, Some((turn % keys.len(), copies || turn / keys.len() % 2 == 1))) } else { (READERS, None) };
        for i in 0..at(7).max(if any { 2 } else { 0 }) {
            let key = match turn {
                Some((_, true)) if i == 0 => "j_blueprint",
                Some((k, beside)) if i == beside as usize => keys[k],
                _ if copies && at(3) == 0 => ["j_blueprint", "j_brainstorm"][at(2)],
                _ => keys[at(keys.len())],
            };
            let mut j = Joker::from_key(key, GameData::bundled()).expect("a joker");
            j.edition = [None, None, None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome)][at(6)];
            j.debuff = at(12) == 0;
            (j.mult, j.x_mult) = ([j.mult, 3.0, 14.0][at(3)], [j.x_mult, j.x_mult, 2.25][at(3)]);
            // (one a discard of The Hook's eats, and one it brings to its next step)
            match key {
                "j_ramen" if at(2) == 0 => j.x_mult = [1.01, 1.02][at(2)],
                "j_yorick" => j.yorick_discards = [1.0, 2.0, 20.0][at(3)],
                _ => {}
            }
            b.jokers.push(j);
        }
        for h in 0..12 {
            b.levels[h] = b.levels[h].with_level(1 + at(5) as i64);
            (b.levels[h].played, b.levels[h].played_this_round) = (at(9) as i64, at(2) as i64);
        }
        b.blind.key = ["bl_small", "bl_small", "bl_hook", "bl_psychic", "bl_eye", "bl_mouth", "bl_arm", "bl_ox", "bl_tooth", "bl_flint", "bl_final_acorn", "bl_hook"][at(12)].into();
        b.blind.disabled = at(8) == 0;
        b.blind.eye_seen = at(1 << 12) as u16;
        b.blind.mouth_only = Some(HandType::ALL[at(12)]);
        (b.most_played, b.dollars, b.plasma) = (Some(HandType::ALL[at(12)]), at(30) as f64, at(6) == 0);
        (b.hands_left, b.discards_left, b.hands_played, b.deck_remaining) = (1 + at(3) as i64, at(3) as i64, at(9) as i64, at(40) as i64);
        (b.idol, b.ancient_suit) = (Some((2 + at(13) as u8, Suit::ALL[at(4)])), Some(Suit::ALL[at(4)]));
        (b.observatory, b.planets_held) = (at(8) == 0, vec![HandType::ALL[at(12)], HandType::ALL[at(12)]]);
        // (from 8, three Oops! All 6s, a Lucky card's Mult is sure, and from 16 its money)
        b.probability = [1.0, 1.0, 2.0, 4.0, 8.0, 16.0][at(6)];
        // (what a discard reads: the cards Mail-In Rebate pays for and Castle grows on, whether it's the first)
        (b.mail_rank, b.castle_suit) = ([None, Some(2 + at(13) as u8)][at(2)], [None, Some(Suit::ALL[at(4)])][at(2)]);
        b.discards_used = [0, 0, 1][at(3)];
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
        match rng.below(40) {
            0 => b.hands_left = 3 - b.hands_left.min(2),
            1 => b.idol = Some((2 + rng.below(13) as u8, Suit::ALL[rng.below(4)])),
            2 => b.ancient_suit = Some(Suit::ALL[rng.below(4)]),
            3 => b.levels[rng.below(12)].chips += 10.0,
            4 => b.plasma ^= true,
            5 => b.jokers.iter_mut().for_each(|j| j.extra.n += 1.0),
            6 => b.jokers.reverse(),
            7 => b.probability = [1.0, 2.0, 4.0, 8.0, 16.0][rng.below(5)],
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
            29 => b.jokers.iter_mut().for_each(|j| j.yorick_discards = 3.0 - j.yorick_discards.min(2.0)),
            30 => b.discards_used = 1 - b.discards_used.min(1),
            31 => b.mail_rank = b.mail_rank.map_or(Some(2 + rng.below(13) as u8), |_| None),
            32 => b.castle_suit = b.castle_suit.map_or(Some(Suit::ALL[rng.below(4)]), |_| None),
            33 => b.jokers.iter_mut().take(1).for_each(|j| j.debuff ^= true),
            34 => b.jokers.iter_mut().take(1).for_each(|j| (j.edition, j.rarity) = (if j.edition.is_some() { None } else { Some(Edition::Polychrome) }, j.rarity % 4 + 1)),
            // (jokers that do nothing in a hand, and all that tells them apart is their key)
            35 => {
                let keys = ["j_ramen", "j_yorick", "j_trading", "j_mail", "j_hit_the_road", "j_egg"];
                if let Some(j) = b.jokers.iter_mut().find(|j| keys.contains(&j.key.as_str())) {
                    let at = keys.iter().position(|k| *k == j.key).expect("one of them");
                    j.key = keys[(at + 1) % keys.len()].into();
                }
            }
            36 => b.blind.disabled ^= true,
            // (another joker in a place of the row)
            _ => {
                if let Some(j) = (!b.jokers.is_empty()).then(|| rng.below(b.jokers.len())) {
                    b.jokers[j] = Joker::from_key(READERS[rng.below(READERS.len())], GameData::bundled()).expect("a joker");
                }
            }
        }
    }

    /// Under The Hook a hand, and what it leaves, is told from the moves of its own board: boards alike in all a
    /// score reads but one thing its discard does (`Key::hooked`), or in all but a joker that sets a card it
    /// reads apart (`CardReads`), one after the other
    #[test]
    fn a_hand_under_the_hook_is_told_on_its_own_board() {
        type Change = fn(&mut Board);
        fn joker(key: &str) -> Joker {
            Joker::from_key(key, GameData::bundled()).expect("a joker")
        }
        let changes: [(&str, Change); 12] = [
            ("j_yorick", |b| b.jokers[0].yorick_discards = 20.0),
            ("j_ramen", |b| b.jokers[0].key = "j_egg".into()),
            ("j_egg", |b| b.jokers[0].key = "j_ramen".into()),
            ("j_trading", |b| b.discards_used = 1),
            ("j_mail", |b| b.mail_rank = Some(4)),
            ("j_castle", |b| b.castle_suit = Some(Suit::Spades)),
            ("j_green_joker", |b| b.jokers[0].mult = 9.0),
            ("j_gros_michel", |b| b.jokers[0] = joker("j_matador")),
            ("j_gros_michel", |b| b.jokers[0] = joker("j_bull")),
            ("j_gros_michel", |b| b.jokers[0] = joker("j_bootstraps")),
            ("j_gros_michel", |b| b.jokers[0] = joker("j_vampire")),
            ("j_gros_michel", |b| b.jokers[0] = joker("j_midas_mask")),
        ];
        let mut cards = Card::parse_list("KS KH 4S 4S 4S 4S").expect("cards");
        // (a King Matador pays for, and one Vampire drinks from that pays by itself)
        (cards[0].debuff, cards[1].enhancement, cards[1].seal) = (true, Some(Enhancement::Bonus), Some(Seal::Gold));
        for (key, change) in changes {
            for changed_first in [false, true] {
                let mut b = Board::empty();
                b.jokers = vec![joker(key), joker("j_joker")];
                b.dollars = 10.0;
                (b.jokers[0].yorick_discards, b.jokers[0].x_mult) = (1.0, if key == "j_green_joker" { 1.0 } else { 2.0 });
                // (apart from every other board here)
                b.jokers[1].mult = 4.0 + changed_first as u8 as f64;
                b.blind.key = "bl_hook".into();
                let mut other = b.clone();
                change(&mut other);
                let boards = if changed_first { [&other, &b] } else { [&b, &other] };
                for b in boards {
                    let s = Scorer::of(b);
                    for held in [1, 4, 1, 4, 1, 4] {
                        let (played, held) = (&cards[..2], &cards[2..2 + held]);
                        let info = s.detect(played);
                        assert_eq!(s.score(b, played, held, info), s.whole(b, played, held, info), "{key} {held:?}");
                        assert_eq!(s.leaves(b, played, held, info), HandLeft::from(score::score(b, played, held, &mut Alike::new(false), false)), "{key} {held:?}");
                    }
                }
                let left = boards.map(|b| [1, 4].map(|n| HandLeft::from(score::score(b, &cards[..2], &cards[2..2 + n], &mut Alike::new(false), false))));
                assert_ne!(left[0], left[1], "{key}: the change moves nothing");
            }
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
        let (mut moved, mut hooked, mut in_hand, mut beside_copies) = ([0; 2], 0, [0; 2], std::collections::HashSet::new());
        let (mut left, mut dealt_moved, mut few_held) = ([0; 2], 0, 0);
        for nth in 0..if cfg!(debug_assertions) { 6000 } else { 40_000 } {
            let (mut b, cards) = dealt(&mut rng, &keys, nth);
            let up = rng.below(4) == 0;
            let deals: Vec<(Vec<Card>, usize, Option<HandType>)> = (0..6)
                .map(|_| {
                    let mut cards = cards.clone();
                    crate::sim::shuffle(&mut cards, &mut rng);
                    let n = 1 + rng.below(5);
                    // (now and then few cards held: none, or no more than The Hook takes)
                    if rng.below(4) == 0 {
                        cards.truncate(n + rng.below(4));
                    }
                    // (and a hand scored as one its cards don't make: `sim::strong_plays`)
                    let as_if = (rng.below(8) == 0).then(|| HandType::ALL[rng.below(12)]);
                    (cards, n, as_if)
                })
                .collect();
            let made = |played: &[Card], as_if: &Option<HandType>, flags: hand::RuleFlags| {
                let info = hand::detect(played, flags);
                HandInfo { hand: as_if.unwrap_or(info.hand), ..info }
            };
            let hands: Vec<Hand> = deals.iter().map(|(cards, n, as_if)| (cards[..*n].to_vec(), cards[*n..].to_vec(), made(&cards[..*n], as_if, b.rule_flags()))).collect();
            let flags = b.rule_flags();
            let together = Dealt::new(hands);
            for _ in 0..3 {
                let s = Scorer::with(&b, BoardMeta::of(&b), up);
                // (every deal's hand told at once, for one board after another that detects hands the same)
                let on = (b.rule_flags() == flags).then(|| together.on(&b, up));
                for (i, (played, held, info)) in together.hands.iter().enumerate() {
                    if let Some(on) = &on {
                        assert_eq!(on.score(i), s.whole(&b, played, held, *info), "{played:?} {held:?} on {b:?}");
                        dealt_moved += on.moved[0].get().is_some() as usize;
                    }
                }
                let moves = (!s.sits).then(|| Moves::of(&b, &s.meta)).flatten();
                for (cards, n, as_if) in &deals {
                    let (played, held) = cards.split_at(*n);
                    let info = made(played, as_if, s.meta.flags);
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
                    // (the same told once for all a hand's plays)
                    let (at, kept): (Vec<u8>, u32) = ((0..*n as u8).collect(), (1 << cards.len()) - (1 << n));
                    if let Some(f) = s.cards(&b, cards).and_then(|c| s.score_of(&b, cards, &c, &at, kept, info)) {
                        assert_eq!(f, whole, "{played:?} {held:?} on {b:?}");
                        in_hand[(!s.sits) as usize] += 1;
                    }
                    // (and a copy joker's moves, each told in parts, choose as a whole pass does)
                    let by_moves = moves.as_ref().and_then(|m| Some((m, m.score(up, &Dealing { played, held }, info)?)));
                    if let Some((_, f)) = by_moves {
                        assert_eq!(f, whole, "{played:?} {held:?} on {b:?}");
                    }
                    if by_moves.is_some_and(|(m, _)| !m.hooked.is_empty()) {
                        hooked += 1;
                    } else if let Some((moves, _)) = by_moves {
                        let at = moves.best(up, &Dealing { played, held }, info).expect("as scored").0;
                        let order = score::score_detected(&b, played, held, info, &mut Alike::new(up), false).joker_order;
                        assert_eq!(order.unwrap_or_else(|| (0..b.jokers.len()).collect()), moves.jokers[at], "{played:?} {held:?} on {b:?}");
                        moved[(at > 0) as usize] += 1;
                        beside_copies.extend(b.jokers.iter().filter(|j| !j.debuff).map(|j| j.key.clone()));
                    }
                    // (and tell what the hand leaves, under The Hook whichever cards it takes)
                    if let Some(m) = moves.as_ref().filter(|_| !up) {
                        let sets = score::hook_sets(&b, held.len());
                        let whole = |gone: &Vec<usize>| HandLeft::from(score::score_detected(&b, played, held, info, &mut crate::engine::Given(gone.clone()), false));
                        if let Some(l) = m.leaves(&Dealing { played, held }, info) {
                            assert_eq!(l, HandLeft::from(score::score_detected(&b, played, held, info, &mut Alike::new(false), false)), "{played:?} {held:?} on {b:?}");
                            left[0] += 1;
                        }
                        few_held += (!sets.is_empty() && held.len() < 3) as usize;
                        if let Some(each) = m.leaves_each(&Dealing { played, held }, info, &sets) {
                            assert_eq!(each, sets.iter().map(whole).collect::<Vec<_>>(), "{played:?} {held:?} on {b:?}");
                            left[1] += 1;
                        }
                        if !sets.is_empty() {
                            let each: Vec<HandLeft> = score::score_each_set(&b, &s.meta, played, held, info, &sets).into_iter().map(HandLeft::from).collect();
                            assert_eq!(each, sets.iter().map(whole).collect::<Vec<_>>(), "{played:?} {held:?} on {b:?}");
                        }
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
        assert!(moved[0] > 2000 && moved[1] > 2000 && hooked > 2000, "{moved:?} on the row, on a move; {hooked} under The Hook");
        assert!(dealt_moved > 5000 && few_held > 200, "{dealt_moved} of a deal on moves, {few_held} under The Hook with 1 or 2 cards held");
        assert!(left[0] > 2000 && left[1] > 1000, "{left:?}: what a hand leaves, and each set of cards The Hook could take");
        assert!(in_hand[0] > 10_000 && in_hand[1] > 5000, "{in_hand:?} among a hand's plays");
        // (Hanging Chad reads which card is first: told only where no card that scores is asked about)
        let missing: Vec<&str> = keys.iter().filter(|k| !beside_copies.contains(**k) && **k != "j_hanging_chad").copied().collect();
        let whole: Vec<&str> = whole.into_iter().filter(|k| !matches!(*k, "j_blueprint" | "j_brainstorm")).collect();
        assert_eq!(missing, whole);
    }
}
