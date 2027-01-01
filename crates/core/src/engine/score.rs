//! The scoring pass: a port of `G.FUNCS.evaluate_play` (state_events.lua) and the
//! scoring contexts of `Card:calculate_joker` (card.lua). Comments name the game
//! code each block mirrors.

use serde::{Deserialize, Serialize};

use super::hand::{self, HandInfo, HandType, RuleFlags, card_id, is_face, is_suit};
use super::joker::{Joker, Kind, ACTS_WHEN_SOLD};
use super::rng::{Given, Lucky, Pick, Rolls, Unlucky};
use crate::model::{Card, Edition, Enhancement, Seal, Suit};
use crate::sim::RoundStart;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Level {
    pub level: i64,
    pub chips: f64,
    pub mult: f64,
    pub s_chips: f64,
    pub s_mult: f64,
    pub l_chips: f64,
    pub l_mult: f64,
    pub played: i64,
    pub played_this_round: i64,
    pub visible: bool,
}

impl Level {
    /// `level_up_hand`: level changes recompute chips and mult from the base values.
    pub fn with_level(mut self, level: i64) -> Level {
        self.level = level.max(0);
        self.mult = (self.s_mult + self.l_mult * (self.level - 1) as f64).max(1.0);
        self.chips = (self.s_chips + self.l_chips * (self.level - 1) as f64).max(0.0);
        self
    }

    /// Level 1 values from `G.GAME.hands` defaults (game.lua `init_game_object`).
    pub fn base(h: HandType) -> Level {
        let (s_chips, s_mult, l_chips, l_mult) = match h {
            HandType::FlushFive => (160., 16., 50., 3.),
            HandType::FlushHouse => (140., 14., 40., 4.),
            HandType::FiveOfAKind => (120., 12., 35., 3.),
            HandType::StraightFlush => (100., 8., 40., 4.),
            HandType::FourOfAKind => (60., 7., 30., 3.),
            HandType::FullHouse => (40., 4., 25., 2.),
            HandType::Flush => (35., 4., 15., 2.),
            HandType::Straight => (30., 4., 30., 3.),
            HandType::ThreeOfAKind => (30., 3., 20., 2.),
            HandType::TwoPair => (20., 2., 20., 1.),
            HandType::Pair => (10., 2., 15., 1.),
            HandType::HighCard => (5., 1., 10., 1.),
        };
        let visible = !matches!(h, HandType::FlushFive | HandType::FlushHouse | HandType::FiveOfAKind);
        Level { level: 1, chips: s_chips, mult: s_mult, s_chips, s_mult, l_chips, l_mult, played: 0, played_this_round: 0, visible }
    }
}

/// Boss effects that change a single hand's score.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BlindRules {
    pub key: String,
    pub disabled: bool,
    /// The Eye: bitmask of hands already played this round.
    pub eye_seen: u16,
    /// The Mouth: the hand locked in this round.
    pub mouth_only: Option<HandType>,
    /// A hand was played and the draw after it is still to come (blind.lua `Blind:press_play`
    /// sets `prepped` for The Fish, `Blind:drawn_to_hand` clears it once that draw is done, and
    /// `Blind:set_blind` clears The Fish's as the round starts): The Fish turns those cards down
    /// (`Board::stays_flipped`). Set by `Board::after_hand`, cleared by the simulated round's
    /// every draw (`sim` `draw`) and as a won round ends.
    pub prepped: bool,
}

/// Whether boss `key` turns cards down as they're drawn (blind.lua `Blind:stay_flipped`): the
/// bosses `Board::stays_flipped` deals face down for
pub fn turns_cards_down(key: &str) -> bool {
    matches!(key, "bl_house" | "bl_mark" | "bl_wheel" | "bl_fish")
}

/// The bosses a hand's score reads on the board (`Pass::blind_blocks_hand`, `Pass::run_cards_phase`,
/// `copy_arrangements`),
/// with what it reads of the round's state under them (The Hook's discard apart): `Key::scoring`
pub(crate) const BOSSES_IN_A_SCORE: &[&str] = &["bl_psychic", "bl_eye", "bl_mouth", "bl_arm", "bl_ox", "bl_tooth", "bl_flint", "bl_final_acorn"];

impl BlindRules {
    pub fn active(&self, key: &str) -> bool {
        !self.disabled && self.key == key
    }

    /// Whether it's a boss blind (game.lua `P_BLINDS`: every blind but the Small and Big ones has
    /// a `boss` table, `G.GAME.blind.boss`), disabled or not
    pub fn is_boss(&self) -> bool {
        !self.key.is_empty() && self.key != "bl_small" && self.key != "bl_big"
    }
}

/// Everything besides the cards that scoring depends on.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub jokers: Vec<Joker>,
    pub joker_slots: i64,
    pub levels: [Level; 12],
    /// Planet cards held (Observatory).
    pub planets_held: Vec<HandType>,
    pub observatory: bool,
    /// Hands left *before* this play (Dusk/Acrobat look at the count after it).
    pub hands_left: i64,
    pub discards_left: i64,
    /// Discards used this round (`G.GAME.current_round.discards_used`).
    #[serde(default)]
    pub discards_used: i64,
    pub dollars: f64,
    pub skips: i64,
    /// Hands played this run before this one (Loyalty Card).
    pub hands_played: i64,
    pub tarots_used: i64,
    pub starting_deck_size: i64,
    /// Full deck size (`#G.playing_cards`).
    pub playing_cards: i64,
    /// Cards left in the draw pile while this hand scores (Blue Joker).
    pub deck_remaining: i64,
    pub steel_tally: i64,
    pub stone_tally: i64,
    pub driver_tally: i64,
    /// 9s in the full deck, Stone cards not (Cloud 9's `nine_tally`: card.lua `Card:update`
    /// counts `get_id() == 9`, and a Stone card's id is never a rank)
    #[serde(default)]
    pub nine_tally: i64,
    /// Kinds of planet used this run (Satellite: card.lua `calculate_dollar_bonus` counts the
    /// Planet entries of `G.GAME.consumeable_usage`)
    #[serde(default)]
    pub planets_used: i64,
    /// `G.GAME.probabilities.normal`.
    pub probability: f64,
    pub idol: Option<(u8, Suit)>,
    pub ancient_suit: Option<Suit>,
    pub most_played: Option<HandType>,
    pub blind: BlindRules,
    /// Mail-In Rebate's rank this round (it pays $5 per discarded card of it).
    /// Consumable slots free for the planets Blue Seal cards held at round end make.
    pub planet_slots: i64,
    /// What a round is worth beyond winning it, for the round simulation's own choices
    /// (none: it just plays to win).
    #[serde(skip)]
    pub goals: Option<crate::sim::RoundGoals>,
    /// Under The Mouth, what each hand type scores on hands dealt from the round's cards
    /// (`sim` `lock_deals`), which the simulated player picks the hand to lock by; none outside
    /// a simulated round with no hand locked yet
    #[serde(skip)]
    pub lock_deals: Option<std::sync::Arc<crate::sim::LockDeals>>,
    pub mail_rank: Option<u8>,
    /// Castle's suit this round (it grows from discarded cards of it).
    #[serde(default)]
    pub castle_suit: Option<Suit>,
    pub plasma: bool,
    /// Cards played this ante that a round's start doesn't show as played (`Card::played_this_ante`):
    /// those the board's simulated rounds played (`sim` `play_round` adds them as its round ends),
    /// each marked on a card like it as a fresh round starts (`at_blind_set`); none once a boss is
    /// beaten (`won_round`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub played_ante: Vec<Card>,
    /// A boss was beaten on this board: the ante whose cards a round's start shows as played is
    /// over (state_events.lua `end_round` clears `played_this_ante` on every card), so a fresh
    /// round's start is read with none played (`at_blind_set`)
    #[serde(default)]
    pub ante_over: bool,
    /// The hand size, hands and discards the jokers this board's simulated rounds destroyed or
    /// made took or gave for good (card.lua `Card:remove_from_deck` / `Card:add_to_deck` change
    /// the hand size and `round_resets`: `Joker::round_mods`), added to each later fresh round's
    /// start (`at_blind_set`), whose numbers are the save's
    #[serde(default)]
    pub round_resets: (i64, i64, i64),
    /// Cards this board's simulated rounds added to the deck (Marble Joker's Stone cards, as a
    /// blind is set: `at_blind_set`, which counts them on the board then), dealt in each later
    /// fresh round too, whose deck is the save's
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_cards: Vec<Card>,
    /// The run's pool flags set (`G.GAME.pool_flags`: Gros Michel extinct), which the joker pool
    /// reads (Riff-raff's jokers, `at_blind_set`: `in_joker_pool`)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pool_flags: Vec<String>,
}

/// Whether the blind `key` debuffs every card played this ante (blind.lua `Blind:debuff_card`:
/// The Pillar, `ability.played_this_ante`), whatever the card: the one place the advice reads it
pub fn debuffs_played(key: &str) -> bool {
    key == "bl_pillar"
}

impl Board {
    /// A plain board: level 1 hands, no jokers, 4 hands / 3 discards, $0.
    pub fn empty() -> Board {
        Board {
            jokers: Vec::new(),
            joker_slots: 5,
            levels: HandType::ALL.map(Level::base),
            planets_held: Vec::new(),
            observatory: false,
            hands_left: 4,
            discards_left: 3,
            discards_used: 0,
            dollars: 0.0,
            skips: 0,
            hands_played: 0,
            tarots_used: 0,
            starting_deck_size: 52,
            playing_cards: 52,
            deck_remaining: 44,
            steel_tally: 0,
            stone_tally: 0,
            driver_tally: 0,
            nine_tally: 0,
            planets_used: 0,
            probability: 1.0,
            idol: None,
            ancient_suit: None,
            most_played: None,
            blind: BlindRules::default(),
            plasma: false,
            mail_rank: None,
            castle_suit: None,
            planet_slots: 2,
            goals: None,
            lock_deals: None,
            played_ante: Vec::new(),
            ante_over: false,
            round_resets: (0, 0, 0),
            added_cards: Vec::new(),
            pool_flags: Vec::new(),
        }
    }

    /// `find_joker(name)`: only non-debuffed copies count (the jokers that act this round,
    /// for every rule that reads what the jokers do, the simulated player's too)
    pub(crate) fn has(&self, k: Kind) -> bool {
        self.jokers.iter().any(|j| j.kind == k && !j.debuff)
    }

    pub fn rule_flags(&self) -> RuleFlags {
        let mut f = RuleFlags::default();
        for j in &self.jokers {
            if j.debuff {
                continue;
            }
            match j.kind {
                Kind::FourFingers => f.four_fingers = true,
                Kind::Shortcut => f.shortcut = true,
                Kind::Smeared => f.smeared = true,
                Kind::Splash => f.splash = true,
                Kind::Pareidolia => f.pareidolia = true,
                _ => {}
            }
        }
        f
    }

    /// Whether boss `blind` turns down only face cards as they're drawn: The Mark (blind.lua
    /// `Blind:stay_flipped`, card.lua `Card:is_face(true)`: a debuffed card counts too), unless a
    /// Pareidolia that isn't debuffed makes every card one (`find_joker`). The House, The Wheel
    /// and The Fish turn down any card.
    pub fn turns_down_only_faces(&self, blind: &str) -> bool {
        blind == "bl_mark" && !self.has(Kind::Pareidolia)
    }

    /// Whether the boss turns card `c` (at place `i`) down as it's drawn into hand (blind.lua
    /// `Blind:stay_flipped`, asked for every card drawn to hand: cardarea.lua
    /// `CardArea:draw_card_from`, `CardArea:emplace`); never while it's disabled. The Wheel 1 in 7
    /// (`G.GAME.probabilities.normal/7`, so Oops! All 6s doubles it), rolled on `rolls` for each
    /// card drawn; The House the round's first deal (no hand played and no discard used this
    /// round: `current_round.hands_played`, here the hands' `played_this_round`, and
    /// `discards_used`); The Mark a face card (`Card:is_face(true)`: a debuffed one too, every
    /// card with a Pareidolia that isn't debuffed); The Fish the cards drawn right after a hand
    /// is played (`BlindRules::prepped`, so a discard's draw is face up). Not modelled: the
    /// X-ray Vision challenge's flipped cards (`modifiers.flipped_cards`).
    pub fn stays_flipped(&self, c: &Card, i: usize, rolls: &mut dyn Rolls) -> bool {
        // one list of the bosses that do (`turns_cards_down`, which the output's labels read)
        if self.blind.disabled || !turns_cards_down(&self.blind.key) {
            return false;
        }
        match self.blind.key.as_str() {
            "bl_wheel" => rolls.chance(self.probability / 7.0),
            "bl_house" => self.discards_used == 0 && self.levels.iter().all(|l| l.played_this_round == 0),
            "bl_mark" => is_face(c, i, self.has(Kind::Pareidolia), true),
            "bl_fish" => self.blind.prepped,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Step {
    pub source: String,
    pub chips: f64,
    pub mult: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub hand: HandType,
    pub scoring: Vec<usize>,
    pub chips: f64,
    pub mult: f64,
    /// Chips and Mult before the deck balances them (Plasma Deck); `chips` and `mult` without it
    #[serde(skip)]
    pub unbalanced: (f64, f64),
    /// `floor(chips × mult)`, what the round total gains.
    pub score: f64,
    /// Money earned while scoring (gold seals, Lucky cards, Golden Ticket, …).
    pub dollars: f64,
    /// The boss blocked this hand (Psychic, Eye, Mouth): it scores 0.
    pub debuffed_hand: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub trace: Vec<Step>,
    /// What the hand leaves for the next one (`Board::after_hand`): each joker's state, the
    /// hand's level (played once more; Space Joker's level-up, The Arm's level-down) and
    /// your money (The Tooth and The Ox included).
    #[serde(skip)]
    pub jokers: Vec<JokerState>,
    #[serde(skip)]
    pub level: Level,
    #[serde(skip)]
    pub money: f64,
    /// Whether a card held in hand took part: its own effect or a joker's on it (Steel, Baron,
    /// Raised Fist, …), or a joker looked at the held cards (Blackboard). When none did, the
    /// same play with fewer cards held scores the same (the held cards are read nowhere else).
    #[serde(skip)]
    pub held_used: bool,
    /// The order to play the cards in (indices into the played cards: the scoring ones
    /// arranged, the rest after them), when it scores more than the order given. `None`: the
    /// order given is as good.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played_order: Option<Vec<usize>>,
    /// The order to hold the cards kept in hand in, left to right (indices into the held
    /// cards), when it scores more than the order given. `None`: the order given is as good.
    /// Under The Hook, that of the set of cards told in `hooked`, those last: one order for every
    /// set is `held_for_every_set`'s.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_order: Option<Vec<usize>>,
    /// The order to put the jokers in for this hand, left to right (indices into the board's
    /// jokers), when it scores more than the row as it is (`copy_arrangements`: a copy joker
    /// set beside what it should copy). `None`: the row is as good. Every other field is the
    /// row's (`jokers` and `eaten` by the row's places).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joker_order: Option<Vec<usize>>,
    /// The held cards the boss's press-play step discarded before the hand scored (indices into
    /// the held cards, ascending: The Hook's, `score`). When which go can't change the hand
    /// (`hook_pick_matters`), the first ones: not what stays to the round's end (Gold cards and
    /// Blue Seals there are averaged over every set: `sim::held_at_end`)
    #[serde(skip)]
    pub hooked: Vec<usize>,
    /// The jokers the press-play discard ate (places on the board scored: Ramen), gone in
    /// `Board::after_hand`; their entries in `jokers` keep their state as it was
    #[serde(skip)]
    pub eaten: Vec<usize>,
    /// The score with the pick that costs most when the press-play step's pick is averaged
    /// (`Pick::Average`, gap 15): what a play surely scores. `score` otherwise
    #[serde(skip)]
    pub sure: f64,
}

/// One step of a card's effect on the score: chips added, Mult added, then ×Mult (the order
/// `evaluate_play` applies an effect's fields in).
#[derive(Debug, Clone, Copy)]
struct Op {
    chips: f64,
    mult: f64,
    x: f64,
}

/// The steps of every card in one part of the pass (the played cards or the held ones), in
/// the order they were worked out. `labels` (a trace step after the op, or none) only when
/// tracing.
#[derive(Default)]
struct Ops {
    ops: Vec<Op>,
    /// where each card's steps end in `ops`
    ends: Vec<usize>,
    labels: Vec<Option<String>>,
    /// whether any pushed op has `x != 1.0` (if false, card order cannot change Mult)
    has_xmult: bool,
}

thread_local! {
    /// `Ops` buffers reused from one scoring pass to the next (a pass runs millions of times in
    /// simulated rounds; allocating them each time cost about a sixth of the time)
    static SPARE_OPS: std::cell::RefCell<Vec<Ops>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Ops {
    fn take() -> Ops {
        SPARE_OPS.with(|v| v.borrow_mut().pop()).unwrap_or_default()
    }

    fn give_back(mut self) {
        self.ops.clear();
        self.ends.clear();
        self.labels.clear();
        self.has_xmult = false;
        SPARE_OPS.with(|v| v.borrow_mut().push(self));
    }

    fn card(&self, i: usize) -> std::ops::Range<usize> {
        if i == 0 { 0..self.ends[0] } else { self.ends[i - 1]..self.ends[i] }
    }

    /// The card's steps as one map of Mult: `mult → x·mult + b` (chips only add, so their
    /// order never matters).
    fn map(&self, i: usize) -> (f64, f64) {
        self.ops[self.card(i)].iter().fold((1.0, 0.0), |(x, b), o| (x * o.x, (b + o.mult) * o.x))
    }

    /// Mult after applying every card's steps in `order`, from `mult`.
    fn mult_after(&self, order: &[usize], mut mult: f64) -> f64 {
        for &i in order {
            for o in &self.ops[self.card(i)] {
                mult += o.mult;
                mult *= o.x;
            }
        }
        mult
    }

    /// The order of the cards that leaves the most Mult, when it's more than the order they
    /// came in. Each card's steps are a map `mult → x·mult + b` (x ≥ 1, b ≥ 0 for every card
    /// effect in the game), and swapping two neighbours helps exactly when the later one has
    /// the larger b / (x − 1): sorted by that, no swap helps (pure +Mult first, pure ×Mult
    /// last; the exchange argument). Only the cards face up are arranged, by what they show
    /// (`down`: a bit for each card face down, `down_mask`): a face-down card keeps its place
    /// and counts as no step at all in the choice (most cards are: chips only), since the
    /// player arranging can't see what it does (gap 25).
    fn best_order(&self, mult: f64, down: u64) -> Option<Vec<usize>> {
        if !self.has_xmult {
            return None;
        }
        let n = self.ends.len();
        let key = |i: usize| {
            let (x, b) = self.map(i);
            if x == 1.0 { f64::INFINITY } else { b / (x - 1.0) }
        };
        // past the 64th card: face up unless `down_mask` closed them all (`u64::MAX`)
        let seen = |i: usize| if i >= 64 { down != u64::MAX } else { down >> i & 1 == 0 };
        // already in that order (the usual case): nothing to arrange
        let mut prev = f64::INFINITY;
        if (0..n).filter(|&i| seen(i)).all(|i| {
            let k = key(i);
            let sorted = prev >= k;
            prev = k;
            sorted
        }) {
            return None;
        }
        if down == 0 {
            // every card face up: all of them sorted by the key
            let keys: Vec<f64> = (0..n).map(key).collect();
            let mut order: Vec<usize> = (0..n).collect();
            order.sort_by(|&a, &c| keys[c].total_cmp(&keys[a]));
            let given: Vec<usize> = (0..n).collect();
            return (order != given && self.mult_after(&order, mult) > self.mult_after(&given, mult)).then_some(order);
        }
        let free: Vec<usize> = (0..n).filter(|&i| seen(i)).collect();
        let keys: Vec<f64> = (0..n).map(|i| if seen(i) { key(i) } else { 0.0 }).collect();
        let mut sorted = free.clone();
        sorted.sort_by(|&a, &c| keys[c].total_cmp(&keys[a]));
        let mut order: Vec<usize> = (0..n).collect();
        for (&at, &i) in free.iter().zip(&sorted) {
            order[at] = i;
        }
        let given: Vec<usize> = (0..n).collect();
        let shown = |o: &[usize]| o.iter().copied().filter(|&i| seen(i)).collect::<Vec<usize>>();
        (order != given && self.mult_after(&shown(&order), mult) > self.mult_after(&shown(&given), mult)).then_some(order)
    }
}

/// A bit for each of `cards` face down; every bit when one past the 64th is (a hand that big
/// keeps every card in place rather than move one it can't tell is face down)
pub(super) fn down_mask<'c>(cards: impl Iterator<Item = &'c Card>) -> u64 {
    let mut m = 0;
    for (i, _) in cards.enumerate().filter(|(_, c)| c.face_down) {
        if i >= 64 {
            return u64::MAX;
        }
        m |= 1 << i;
    }
    m
}

/// Effect a joker returns in one context. `x` = 1 means no ×Mult.
#[derive(Debug, Clone, Copy)]
struct Eff {
    chips: f64,
    mult: f64,
    x: f64,
    h_mult: f64,
    dollars: f64,
    reps: u32,
    level_up: bool,
}

const NONE: Eff = Eff { chips: 0.0, mult: 0.0, x: 1.0, h_mult: 0.0, dollars: 0.0, reps: 0, level_up: false };

fn eff() -> Option<Eff> {
    Some(NONE)
}

/// The jokers that answer the contexts few do (`Pass::calc`'s arms for them; card.lua
/// `Card:calculate_joker`, its `individual` with `G.hand`, `repetition` with `G.play` and
/// `G.hand`, and `other_joker` branches): where none on
/// the board can, a pass doesn't ask each joker about each card. A Blueprint or Brainstorm
/// answers as the joker it copies, which is on the board too. Unit tests ask anyway and check
/// that nothing answers (`Pass::asked`).
const HELD_INDIVIDUAL: &[Kind] = &[Kind::ShootTheMoon, Kind::Baron, Kind::ReservedParking, Kind::RaisedFist];
const PLAY_REPETITION: &[Kind] = &[Kind::SockAndBuskin, Kind::HangingChad, Kind::Dusk, Kind::Seltzer, Kind::Hack];
const OTHER_JOKER: &[Kind] = &[Kind::Baseball];

/// Whether `jk` acts when another joker, `other`, is scored (the `other_joker` context, card.lua
/// `Card:calculate_joker`: Baseball Card's ×Mult for each Uncommon joker), so `other`'s place
/// changes a score
pub fn acts_on_joker(jk: &Joker, other: &Joker) -> bool {
    OTHER_JOKER.contains(&jk.kind) && match jk.kind {
        Kind::Baseball => other.rarity == 2,
        _ => false,
    }
}

impl Board {
    /// Whether a joker on the board retriggers played cards (`PLAY_REPETITION`): only one that
    /// acts (`Board::has`: a debuffed one does nothing)
    pub fn retriggers_played(&self) -> bool {
        self.jokers.iter().any(|j| !j.debuff && PLAY_REPETITION.contains(&j.kind))
    }
}

#[derive(Clone, Copy)]
enum Ctx {
    Before,
    PlayIndividual(usize),
    HeldIndividual(usize),
    PlayRepetition(usize),
    /// whether the held card produced any effect this pass (Mime's condition)
    HeldRepetition(bool),
}

/// Values a joker can change mid-hand (the game mutates `self.ability` in place).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct JokerState {
    mult: f64,
    x_mult: f64,
    extra_chips: f64,
}

impl JokerState {
    /// The mean of these numbers over sets that weigh `weights` and each leave a joker at them, as
    /// `pressed_core` adds them up
    pub(crate) fn over(self, weights: &[f64]) -> JokerState {
        let w = weights.iter().fold(NO_SUM, |t, w| t + w);
        let mean = |x: f64| weights.iter().fold(NO_SUM, |t, w| t + x * w) / w;
        JokerState { mult: mean(self.mult), x_mult: mean(self.x_mult), extra_chips: mean(self.extra_chips) }
    }
}

/// What a hand leaves, of an `Outcome`: the hand it made, the money, and what the jokers after it are
/// told by (`Board::jokers_after_hand`)
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct HandLeft {
    pub(crate) hand: HandType,
    pub(crate) dollars: f64,
    pub(crate) jokers: Vec<JokerState>,
    pub(crate) eaten: Vec<usize>,
    /// how many cards The Hook took
    pub(crate) hooked: usize,
}

impl From<Outcome> for HandLeft {
    fn from(o: Outcome) -> HandLeft {
        HandLeft { hand: o.hand, dollars: o.dollars, jokers: o.jokers, eaten: o.eaten, hooked: o.hooked.len() }
    }
}

/// The jokers' own numbers as `b` has them (`JokerState`)
pub(crate) fn joker_states(b: &Board) -> Vec<JokerState> {
    JokerStates::from_board(b).into_vec()
}

/// Single-pass per-board metadata for scoring: rule flags, copy-joker presence, and bitmasks
/// of which joker indices can answer each scoring context (with Blueprint/Brainstorm copies
/// resolved through `effective_place`).
#[derive(Debug, Clone, Copy)]
pub(crate) struct BoardMeta {
    pub(crate) flags: RuleFlags,
    pub(crate) has_copy: bool,
    pub(crate) has_play_xmult: bool,
    pub(crate) has_held_xmult: bool,
    pub(crate) overflow: bool,
    pub(crate) before_mask: u64,
    pub(crate) play_ind_mask: u64,
    pub(crate) held_ind_mask: u64,
    pub(crate) play_rep_mask: u64,
    pub(crate) held_rep_mask: u64,
    pub(crate) other_joker_mask: u64,
}

impl BoardMeta {
    pub(crate) fn of(b: &Board) -> BoardMeta {
        let mut flags = RuleFlags::default();
        let mut has_copy = false;
        let mut has_play_xmult = false;
        let mut has_held_xmult = false;
        let overflow = b.jokers.len() > 64;
        let mut before_mask = 0u64;
        let mut play_ind_mask = 0u64;
        let mut held_ind_mask = 0u64;
        let mut play_rep_mask = 0u64;
        let mut held_rep_mask = 0u64;
        let mut other_joker_mask = 0u64;

        for (j, jk) in b.jokers.iter().enumerate() {
            if jk.debuff {
                continue;
            }
            match jk.kind {
                Kind::FourFingers => flags.four_fingers = true,
                Kind::Shortcut => flags.shortcut = true,
                Kind::Smeared => flags.smeared = true,
                Kind::Splash => flags.splash = true,
                Kind::Pareidolia => flags.pareidolia = true,
                Kind::Blueprint | Kind::Brainstorm => has_copy = true,
                _ => {}
            }
            if overflow {
                continue;
            }
            let (eff_kind, is_copy) = if matches!(jk.kind, Kind::Blueprint | Kind::Brainstorm) {
                let Some(t) = effective_place(b, j) else { continue };
                (b.jokers[t].kind, true)
            } else {
                (jk.kind, false)
            };
            record_joker_masks(
                j,
                eff_kind,
                is_copy,
                &mut has_play_xmult,
                &mut has_held_xmult,
                &mut before_mask,
                &mut play_ind_mask,
                &mut held_ind_mask,
                &mut play_rep_mask,
                &mut held_rep_mask,
                &mut other_joker_mask,
            );
        }
        BoardMeta {
            flags,
            has_copy,
            has_play_xmult,
            has_held_xmult,
            overflow,
            before_mask,
            play_ind_mask,
            held_ind_mask,
            play_rep_mask,
            held_rep_mask,
            other_joker_mask,
        }
    }

    /// Recomputes per-slot context masks for a joker permutation `order` (`order[slot]` = index
    /// into `b.jokers`), preserving `flags` and `has_copy` from `base` (invariant under
    /// permutation). Zero heap allocation.
    pub(crate) fn of_order(b: &Board, base: &BoardMeta, order: &[u8]) -> BoardMeta {
        let mut has_play_xmult = false;
        let mut has_held_xmult = false;
        let mut before_mask = 0u64;
        let mut play_ind_mask = 0u64;
        let mut held_ind_mask = 0u64;
        let mut play_rep_mask = 0u64;
        let mut held_rep_mask = 0u64;
        let mut other_joker_mask = 0u64;

        for (slot, &orig_u8) in order.iter().enumerate() {
            let jk = &b.jokers[orig_u8 as usize];
            if jk.debuff {
                continue;
            }
            let (eff_kind, is_copy) = if matches!(jk.kind, Kind::Blueprint | Kind::Brainstorm) {
                let Some(t) = effective_place_in_order(b, order, slot) else { continue };
                (b.jokers[t].kind, true)
            } else {
                (jk.kind, false)
            };
            record_joker_masks(
                slot,
                eff_kind,
                is_copy,
                &mut has_play_xmult,
                &mut has_held_xmult,
                &mut before_mask,
                &mut play_ind_mask,
                &mut held_ind_mask,
                &mut play_rep_mask,
                &mut held_rep_mask,
                &mut other_joker_mask,
            );
        }
        BoardMeta {
            flags: base.flags,
            has_copy: base.has_copy,
            has_play_xmult,
            has_held_xmult,
            overflow: false,
            before_mask,
            play_ind_mask,
            held_ind_mask,
            play_rep_mask,
            held_rep_mask,
            other_joker_mask,
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn record_joker_masks(
    slot: usize,
    eff_kind: Kind,
    is_copy: bool,
    has_play_xmult: &mut bool,
    has_held_xmult: &mut bool,
    before_mask: &mut u64,
    play_ind_mask: &mut u64,
    held_ind_mask: &mut u64,
    play_rep_mask: &mut u64,
    held_rep_mask: &mut u64,
    other_joker_mask: &mut u64,
) {
    let bit = 1u64 << slot;
    if matches!(eff_kind, Kind::Space | Kind::ToDoList)
        || (!is_copy
            && matches!(
                eff_kind,
                Kind::Trousers
                    | Kind::Square
                    | Kind::Runner
                    | Kind::MidasMask
                    | Kind::Vampire
                    | Kind::RideTheBus
                    | Kind::Obelisk
                    | Kind::GreenJoker
            ))
    {
        *before_mask |= bit;
    }
    if matches!(
        eff_kind,
        Kind::Hiker
            | Kind::Photograph
            | Kind::Idol
            | Kind::ScaryFace
            | Kind::Smiley
            | Kind::GoldenTicket
            | Kind::Scholar
            | Kind::WalkieTalkie
            | Kind::Business
            | Kind::Fibonacci
            | Kind::EvenSteven
            | Kind::OddTodd
            | Kind::SuitMult
            | Kind::RoughGem
            | Kind::OnyxAgate
            | Kind::Arrowhead
            | Kind::Bloodstone
            | Kind::Ancient
            | Kind::Triboulet
    ) || (!is_copy && matches!(eff_kind, Kind::LuckyCat | Kind::Wee))
    {
        *play_ind_mask |= bit;
        if matches!(eff_kind, Kind::Photograph | Kind::Idol | Kind::Bloodstone | Kind::Ancient | Kind::Triboulet) {
            *has_play_xmult = true;
        }
    }
    if matches!(eff_kind, Kind::ShootTheMoon | Kind::Baron | Kind::ReservedParking | Kind::RaisedFist) {
        *held_ind_mask |= bit;
        if eff_kind == Kind::Baron {
            *has_held_xmult = true;
        }
    }
    if matches!(eff_kind, Kind::SockAndBuskin | Kind::HangingChad | Kind::Dusk | Kind::Seltzer | Kind::Hack) {
        *play_rep_mask |= bit;
    }
    if eff_kind == Kind::Mime {
        *held_rep_mask |= bit;
    }
    if eff_kind == Kind::Baseball {
        *other_joker_mask |= bit;
    }
}

/// Original `b.jokers` index of the effective joker acting at `slot` under joker permutation
/// `order` (`order[slot]` = index into `b.jokers`).
#[inline]
fn effective_place_in_order(b: &Board, order: &[u8], slot: usize) -> Option<usize> {
    let n = order.len();
    let mut cur = slot;
    for _ in 0..=n {
        let orig = *order.get(cur)? as usize;
        let jk = &b.jokers[orig];
        if jk.debuff {
            return None;
        }
        let t = match jk.kind {
            Kind::Blueprint => cur + 1,
            Kind::Brainstorm => 0,
            _ => return Some(orig),
        };
        if t >= n || t == cur {
            return None;
        }
        cur = t;
    }
    None
}

#[inline]
fn same_mask_seq(b: &Board, (one, mut one_mask): (&[u8], u64), (other, mut other_mask): (&[u8], u64)) -> bool {
    if one_mask.count_ones() != other_mask.count_ones() {
        return false;
    }
    // the joker that acts in a slot, and whether a copy has its effect there
    let acts = |order: &[u8], slot: usize| {
        let copy = matches!(b.jokers[order[slot] as usize].kind, Kind::Blueprint | Kind::Brainstorm);
        (copy, effective_place_in_order(b, order, slot))
    };
    while one_mask != 0 {
        let (x, y) = (one_mask.trailing_zeros() as usize, other_mask.trailing_zeros() as usize);
        one_mask &= one_mask - 1;
        other_mask &= other_mask - 1;
        if acts(one, x) != acts(other, y) {
            return false;
        }
    }
    true
}

/// Whether two joker orders of `b` (each with its `BoardMeta`) run the exact same sequence of
/// `(effective_joker, is_copy)` in every pre-Main context (`Before`, `PlayRepetition`,
/// `PlayIndividual`, `HeldIndividual`, `HeldRepetition`). When true, the post-card-phase state
/// before the `Main` joker loop is bit-for-bit identical and only the `Main` loop differs.
#[inline]
fn same_pre_main(b: &Board, (one, m): (&[u8], &BoardMeta), (other, o): (&[u8], &BoardMeta)) -> bool {
    same_mask_seq(b, (one, m.before_mask), (other, o.before_mask))
        && same_mask_seq(b, (one, m.play_rep_mask), (other, o.play_rep_mask))
        && same_mask_seq(b, (one, m.play_ind_mask), (other, o.play_ind_mask))
        && same_mask_seq(b, (one, m.held_ind_mask), (other, o.held_ind_mask))
        && same_mask_seq(b, (one, m.held_rep_mask), (other, o.held_rep_mask))
}

/// Iterator over joker indices to query for a context (either set bits of a mask, or `0..n` on
/// overflow / under `cfg!(test)` for invariant checking).
enum JokerMaskIter {
    Bits(u64),
    Range(std::ops::Range<usize>),
}

impl Iterator for JokerMaskIter {
    type Item = usize;

    #[inline]
    fn next(&mut self) -> Option<usize> {
        match self {
            JokerMaskIter::Bits(m) => {
                if *m == 0 {
                    return None;
                }
                let i = m.trailing_zeros() as usize;
                *m &= *m - 1;
                Some(i)
            }
            JokerMaskIter::Range(r) => r.next(),
        }
    }
}

pub(crate) const INLINE_JOKERS: usize = 16;
const IDENTITY_JORDER: [u8; INLINE_JOKERS] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// One order a copy joker's move makes (`copy_arrangements`), with what every hand scored on
/// it reads of the board
struct CopyMove {
    order: [u8; INLINE_JOKERS],
    meta: BoardMeta,
    /// The moves with one number run the same jokers in the same order on the cards
    /// (`same_pre_main`), so a hand's cards score once for all of them; `ROW_CARDS`: as the row
    cards: usize,
}

/// `CopyMove::cards` of a move that leaves what the row does on the cards
const ROW_CARDS: usize = 0;

/// The moves of a board's copy jokers. It holds for every board with these jokers in these places
/// (`PlanKey`): one is made, then read for each of the hands a simulated round scores on it
struct CopyPlan {
    moves: Vec<CopyMove>,
}

/// All a `CopyPlan` reads of a board: each joker's kind and whether it's debuffed, in the row's
/// order, how many there are, whether Amber Acorn hides them, and the rules in force
#[derive(Clone, Copy, PartialEq)]
struct PlanKey {
    jokers: [u8; INLINE_JOKERS],
    n: usize,
    hidden: bool,
    flags: RuleFlags,
}

/// How many plans a thread keeps: a round's board, that board with a joker gone (Ramen eaten,
/// one sold), and the ones compared with it (a budget: a plan dropped is made again)
const PLANS_KEPT: usize = 8;

thread_local! {
    static COPY_PLANS: std::cell::RefCell<std::collections::VecDeque<(PlanKey, std::rc::Rc<CopyPlan>)>> = const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
}

impl CopyPlan {
    /// The plan of `b` (at most `INLINE_JOKERS` jokers), whose `meta` is known
    fn of(b: &Board, meta: &BoardMeta) -> std::rc::Rc<CopyPlan> {
        let mut key = PlanKey { jokers: [0; INLINE_JOKERS], n: b.jokers.len(), hidden: b.blind.active("bl_final_acorn"), flags: meta.flags };
        for (at, jk) in key.jokers.iter_mut().zip(&b.jokers) {
            const { assert!((Kind::Other as usize) < 128) };
            *at = jk.kind as u8 | (jk.debuff as u8) << 7;
        }
        COPY_PLANS.with(|plans| {
            let mut plans = plans.borrow_mut();
            if let Some((_, plan)) = plans.iter().find(|(k, _)| *k == key) {
                return plan.clone();
            }
            let plan = std::rc::Rc::new(CopyPlan::make(b, meta));
            plans.truncate(PLANS_KEPT - 1);
            plans.push_front((key, plan.clone()));
            plan
        })
    }

    fn make(b: &Board, meta: &BoardMeta) -> CopyPlan {
        let n = b.jokers.len();
        let mut moves: Vec<CopyMove> = vec![];
        let mut cards = ROW_CARDS + 1;
        for to in copy_arrangements(b) {
            let mut order = IDENTITY_JORDER;
            for (at, &i) in order.iter_mut().zip(&to) {
                *at = i as u8;
            }
            let own = BoardMeta::of_order(b, meta, &order[..n]);
            let as_before = if same_pre_main(b, (&IDENTITY_JORDER[..n], meta), (&order[..n], &own)) {
                Some(ROW_CARDS)
            } else {
                moves.iter().find(|m| same_pre_main(b, (&m.order[..n], &m.meta), (&order[..n], &own))).map(|m| m.cards)
            };
            let at = as_before.unwrap_or_else(|| {
                cards += 1;
                cards - 1
            });
            moves.push(CopyMove { order, meta: own, cards: at });
        }
        CopyPlan { moves }
    }
}

/// How many jokers' states a pass carries inline: a result is moved many times a hand, so the
/// buffer is no longer than the rows most boards have (five slots, and some with Negative jokers)
const INLINE_STATES: usize = 8;

/// Stack-allocated joker state buffer for boards of up to `INLINE_STATES` jokers (zero heap
/// allocation in the scoring hot path), with a `Vec` fallback for larger boards.
#[derive(Debug, Clone)]
#[allow(clippy::large_enum_variant)]
enum JokerStates {
    Inline { buf: [JokerState; INLINE_STATES], len: usize },
    Heap(Vec<JokerState>),
}

impl JokerStates {
    #[inline]
    fn from_board(b: &Board) -> Self {
        let n = b.jokers.len();
        if n <= INLINE_STATES {
            let mut buf = [JokerState::default(); INLINE_STATES];
            for (slot, j) in buf.iter_mut().zip(&b.jokers) {
                *slot = JokerState { mult: j.mult, x_mult: j.x_mult, extra_chips: j.extra.chips };
            }
            JokerStates::Inline { buf, len: n }
        } else {
            JokerStates::Heap(b.jokers.iter().map(|j| JokerState { mult: j.mult, x_mult: j.x_mult, extra_chips: j.extra.chips }).collect())
        }
    }

    #[inline]
    fn as_slice(&self) -> &[JokerState] {
        match self {
            JokerStates::Inline { buf, len } => &buf[..*len],
            JokerStates::Heap(v) => v,
        }
    }

    #[inline]
    fn as_mut_slice(&mut self) -> &mut [JokerState] {
        match self {
            JokerStates::Inline { buf, len } => &mut buf[..*len],
            JokerStates::Heap(v) => v,
        }
    }

    fn into_vec(self) -> Vec<JokerState> {
        match self {
            JokerStates::Inline { buf, len } => buf[..len].to_vec(),
            JokerStates::Heap(v) => v,
        }
    }
}

impl PartialEq for JokerStates {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl std::ops::Deref for JokerStates {
    type Target = [JokerState];
    #[inline]
    fn deref(&self) -> &[JokerState] {
        self.as_slice()
    }
}

impl std::ops::DerefMut for JokerStates {
    #[inline]
    fn deref_mut(&mut self) -> &mut [JokerState] {
        self.as_mut_slice()
    }
}

/// Lightweight scalar scoring result for simulation callers that only need score/hand/held_used
/// without allocating `Outcome`'s `Vec`s.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScoreEval {
    pub hand: HandType,
    pub score: f64,
    pub sure: f64,
    pub unbalanced: (f64, f64),
    pub held_used: bool,
}

/// Internal stack-friendly result of a single scoring pass (`Pass::run_core`), convertible either
/// to a full `Outcome` or a zero-allocation `ScoreEval`.
#[derive(Clone)]
struct PassResult {
    info: HandInfo,
    chips: f64,
    mult: f64,
    unbalanced: (f64, f64),
    score: f64,
    dollars: f64,
    debuffed_hand: bool,
    trace: Vec<Step>,
    money: f64,
    js: JokerStates,
    level: Level,
    held_used: bool,
    played_order: Option<Vec<usize>>,
    held_order: Option<Vec<usize>>,
    proposed: (Option<Vec<usize>>, Option<Vec<usize>>),
    scoring_remapped: Option<Vec<usize>>,
}

impl PassResult {
    #[inline]
    fn into_eval(self) -> ScoreEval {
        ScoreEval {
            hand: self.info.hand,
            score: self.score,
            sure: self.score,
            unbalanced: self.unbalanced,
            held_used: self.held_used,
        }
    }

    fn into_outcome(self) -> Outcome {
        Outcome {
            hand: self.info.hand,
            scoring: self.scoring_remapped.unwrap_or_else(|| self.info.scoring_vec()),
            chips: self.chips,
            mult: self.mult,
            unbalanced: self.unbalanced,
            score: self.score,
            dollars: self.dollars,
            debuffed_hand: self.debuffed_hand,
            trace: self.trace,
            money: self.money,
            jokers: self.js.into_vec(),
            level: self.level,
            held_used: self.held_used,
            played_order: self.played_order,
            held_order: self.held_order,
            joker_order: None,
            hooked: vec![],
            eaten: vec![],
            sure: self.score,
        }
    }
}

struct Pass<'a, 'r, R: Rolls + ?Sized> {
    b: &'a Board,
    rolls: &'r mut R,
    meta: &'r BoardMeta,
    /// Joker permutation (`jorder[slot]` = index into `b.jokers`) when `permuted` is true.
    /// `js` is always indexed by original joker index so no `back_to_row` is needed.
    jorder: &'r [u8; INLINE_JOKERS],
    permuted: bool,
    /// copied only when a joker changes a played card (Hiker, Midas Mask, Vampire)
    played: std::borrow::Cow<'a, [Card]>,
    held: &'a [Card],
    info: HandInfo,
    js: JokerStates,
    hands_left: i64,
    dollars: f64,
    earned: f64,
    lucky_trigger: bool,
    blind_triggered: bool,
    level: Level,
    trace: Option<Vec<Step>>,
    /// Whether to propose an order of the cards (`Outcome::played_order`, `held_order`)
    arrange: bool,
    /// inside the played or held cards' part, and whether a roll was asked for there
    in_cards: bool,
    card_rolls: bool,
    /// whether an effect read where a card sits (Photograph, Hanging Chad, Raised Fist):
    /// cards' maps then hold only for the order given
    reads_place: bool,
    /// orders to check as played (`score`): parts of the pass whose maps aren't exact
    proposed: (Option<Vec<usize>>, Option<Vec<usize>>),
    /// a face-down card does nothing here: its own steps are skipped and no read across the
    /// cards sees it (`shows`: Photograph's first face card, a suit, Raised Fist's lowest rank,
    /// Blackboard, Flower Pot, Seeing Double), so orders are chosen and checked on what shows
    /// (`score_arranged`, gap 25); the hand it makes is still the real cards' (`HandInfo`), as
    /// the game scores it
    mask_down: bool,
    played_order: Option<Vec<usize>>,
    held_order: Option<Vec<usize>>,
    /// `Outcome::held_used`
    held_used: bool,
    /// Raised Fist's card, once looked for (`Pass::lowest_held`)
    lowest: Option<Option<(usize, bool)>>,
}

/// Saved state at the boundary between the card phase (`Before` / `Played` / `Held`) and the
/// `Main` joker loop, allowing Main-only copy-joker alternatives to skip re-running the card phase
/// without cloning `Board` or `JokerStates`.
struct PreMain<'a> {
    b: &'a Board,
    played: std::borrow::Cow<'a, [Card]>,
    held: &'a [Card],
    info: HandInfo,
    js: JokerStates,
    hands_left: i64,
    dollars: f64,
    earned: f64,
    blind_triggered: bool,
    level: Level,
    held_used: bool,
    played_order: Option<Vec<usize>>,
    held_order: Option<Vec<usize>>,
    proposed: (Option<Vec<usize>>, Option<Vec<usize>>),
    chips: f64,
    mult: f64,
}

#[derive(Clone, Copy)]
struct MainOut {
    chips: f64,
    mult: f64,
    unbalanced: (f64, f64),
    score: f64,
    earned: f64,
    held_used: bool,
}

/// What a scored hand is told as: every field (`PassResult`), or what the simulated rounds read
/// (`ScoreEval`), which needs none of the state copied out
trait HandTold: Sized {
    fn whole(res: PassResult) -> Self;
    /// the pass `p` as it ended: its `Main` loop's `m`, or none where the blind blocked the hand
    fn passed<R: Rolls + ?Sized>(p: Pass<R>, m: Option<MainOut>) -> Self;
    /// the hand whose `Main` loop from `pre` gave `m`
    fn main(pre: PreMain, m: MainOut) -> Self;
}

impl HandTold for PassResult {
    fn whole(res: PassResult) -> PassResult {
        res
    }
    fn passed<R: Rolls + ?Sized>(p: Pass<R>, m: Option<MainOut>) -> PassResult {
        match m {
            Some(m) => PassResult { unbalanced: m.unbalanced, ..p.outcome(m.chips, m.mult, false) },
            None => p.outcome(0.0, 0.0, true),
        }
    }
    fn main(pre: PreMain, m: MainOut) -> PassResult {
        pre.into_pass_result(m)
    }
}

impl HandTold for ScoreEval {
    fn whole(res: PassResult) -> ScoreEval {
        res.into_eval()
    }
    fn passed<R: Rolls + ?Sized>(p: Pass<R>, m: Option<MainOut>) -> ScoreEval {
        let (score, unbalanced) = m.map_or((0.0, (0.0, 0.0)), |m| (m.score, m.unbalanced));
        ScoreEval { hand: p.info.hand, score, sure: score, unbalanced, held_used: p.held_used }
    }
    fn main(pre: PreMain, m: MainOut) -> ScoreEval {
        ScoreEval { hand: pre.info.hand, score: m.score, sure: m.score, unbalanced: m.unbalanced, held_used: m.held_used }
    }
}

impl PreMain<'_> {
    fn into_pass_result(self, m: MainOut) -> PassResult {
        PassResult {
            info: self.info,
            chips: m.chips,
            mult: m.mult,
            unbalanced: m.unbalanced,
            score: m.score,
            dollars: m.earned,
            debuffed_hand: false,
            trace: Vec::new(),
            money: self.dollars + m.earned,
            js: self.js,
            level: self.level,
            held_used: m.held_used,
            played_order: self.played_order,
            held_order: self.held_order,
            proposed: self.proposed,
            scoring_remapped: None,
        }
    }
}

/// Lightweight read-only view over post-card-phase state used to evaluate the `Main` joker loop
/// (`Ctx::Main`, `Ctx::OtherJoker`, editions, Observatory, Plasma) for both `Pass::run` and
/// Main-only copy-joker alternatives.
struct MainRunner<'a, R: Rolls + ?Sized> {
    b: &'a Board,
    rolls: &'a mut R,
    meta: &'a BoardMeta,
    jorder: &'a [u8; INLINE_JOKERS],
    permuted: bool,
    played: &'a [Card],
    held: &'a [Card],
    info: HandInfo,
    js: &'a [JokerState],
    hands_left: i64,
    dollars: f64,
    earned: f64,
    blind_triggered: bool,
    level: Level,
    mask_down: bool,
    held_used: bool,
}

/// The joker whose effect joker `j` has: itself, or what a Blueprint (its right neighbour) or
/// Brainstorm (the leftmost joker) copies, through chains of copies (as `Pass::calc`); none if
/// a joker on the way is debuffed or the copies loop. It doesn't model the game's
/// `not context.blueprint` gates: an effect that copies don't trigger must check for that
/// itself (Mail-In Rebate and Faceless Joker have no such gate).
pub fn effective_joker(b: &Board, j: usize) -> Option<&Joker> {
    effective_place(b, j).map(|t| &b.jokers[t])
}

/// `effective_joker`'s place on the board
pub(crate) fn effective_place(b: &Board, j: usize) -> Option<usize> {
    let n = b.jokers.len();
    let mut cur = j;
    for _ in 0..=n {
        let jk = b.jokers.get(cur)?;
        if jk.debuff {
            return None;
        }
        let t = match jk.kind {
            Kind::Blueprint => cur + 1,
            Kind::Brainstorm => 0,
            _ => return Some(cur),
        };
        if t >= n || t == cur {
            return None;
        }
        cur = t;
    }
    None
}

/// What `n` of `ev` change on the board: the jokers that grow from it (`Joker::mult_from`) and
/// the counters the game keeps (`G.GAME.skips` for a skipped blind, which Throwback scores
/// from, ×`extra` each: card.lua `calculate_joker`; a whole count, so `n` is rounded there).
impl Board {
    pub fn after(&mut self, ev: crate::engine::RunEvent, n: f64) {
        for j in self.jokers.iter_mut() {
            j.grow_from(ev, n);
        }
        if ev == crate::engine::RunEvent::SkipBlind {
            self.skips += n.round() as i64;
        }
    }

    /// Whether `ev` changes how the board scores
    pub fn changes_with(&self, ev: crate::engine::RunEvent) -> bool {
        self.jokers.iter().any(|j| j.mult_from(ev) != 0.0 || j.xmult_from(ev) != 0.0)
    }
}

/// Money a discard pays (card.lua `Card:calculate_joker`, discard context; copies pay too
/// unless noted): Mail-In Rebate `extra` per discarded card of the round's rank (`get_id`: not
/// debuffed, not Stone); Faceless Joker `extra.dollars` when `extra.faces` or more of the
/// discarded cards are faces (`is_face`: Pareidolia makes every card one, debuffed cards
/// aren't); Trading Card (not a copy) `extra` for a first discard of one card.
pub fn discard_money(b: &Board, discarded: &[Card]) -> f64 {
    let pareidolia = b.has(Kind::Pareidolia);
    let ranked = b.mail_rank.map_or(0, |r| discarded.iter().enumerate().filter(|(i, c)| !c.debuff && card_id(c, *i) == i32::from(r)).count());
    let faces = discarded.iter().enumerate().filter(|(i, c)| is_face(c, *i, pareidolia, false)).count();
    let copies = (0..b.jokers.len()).filter_map(|j| effective_joker(b, j)).map(|jk| match jk.key.as_str() {
        "j_mail" => jk.extra.n * ranked as f64,
        "j_faceless" if faces as f64 >= jk.extra.faces => jk.extra.dollars,
        _ => 0.0,
    });
    let own = b.jokers.iter().filter(|jk| !jk.debuff).map(|jk| match jk.key.as_str() {
        "j_trading" if b.discards_used <= 0 && discarded.len() == 1 => jk.extra.n,
        _ => 0.0,
    });
    copies.chain(own).sum()
}

/// Money a won round pays at its end from the jokers (state_events.lua `G.FUNCS.evaluate_round`:
/// each joker's own `Card:calculate_dollar_bonus`, `Joker::round_end_dollars`; a copy pays
/// none), after a boss's `end_of_round` raised what it raises (`end_round` runs before the
/// cash-out: Rocket pays its raised payout for the boss that raised it,
/// `Joker::payout_after_bosses`). The blind's reward, the hands left and interest are the
/// round's, not the jokers'.
pub fn won_round_money(b: &Board) -> f64 {
    let boss = b.blind.is_boss();
    b.jokers
        .iter()
        .map(|jk| {
            if !boss {
                return jk.round_end_dollars(b);
            }
            let mut raised = jk.clone();
            raised.payout_after_bosses(1.0);
            raised.round_end_dollars(b)
        })
        .sum()
}

impl Board {
    /// What discarding `discarded` (in hand order) does to the board, and the money it pays
    /// (`discard_money`): state_events.lua `G.FUNCS.discard_cards_from_highlighted` runs the
    /// `pre_discard` context once, then the `discard` context for each card (card.lua
    /// `Card:calculate_joker`). Burnt Joker (copies too) levels the discarded cards' hand on
    /// the round's first discard; the rest change the joker itself, not copies: Green Joker
    /// loses `extra.discard_sub` Mult once a discard, Ramen ×`extra` a card (eaten once it
    /// would reach ×1), Castle gains `extra.chip_mod` Chips a card of the round's suit (not
    /// debuffed), Hit the Road ×`extra` a Jack (not debuffed), Yorick ×`extra.xmult` every
    /// `extra.discards` cards. Then a discard is used. Not modelled: Purple Seal's Tarot, and
    /// what destroying Trading Card's card changes beyond the deck's size (Caino, Glass Joker, and
    /// the counts `Board::count_deck` sets beside it that Steel Joker, Stone Joker, Driver's
    /// License and Cloud 9 read: card.lua `Card:update` counts them again every frame).
    pub fn discard(&mut self, discarded: &[Card]) -> f64 {
        self.discard_by(discarded, false)
    }

    /// The Hook's discard (`by_hook`): the same steps, but Burnt Joker skips it (card.lua checks
    /// `not context.hook`) and no discard is used (state_events.lua
    /// `G.FUNCS.discard_cards_from_highlighted` with `hook`).
    pub fn discard_by(&mut self, discarded: &[Card], by_hook: bool) -> f64 {
        self.discard_eating(discarded, by_hook).0
    }

    /// `discard_by`, and the places on the board before it of the jokers it ate (Ramen)
    pub(crate) fn discard_eating(&mut self, discarded: &[Card], by_hook: bool) -> (f64, Vec<usize>) {
        let money = discard_money(self, discarded);
        if self.discards_used <= 0 && !discarded.is_empty() && !by_hook {
            let burnt = (0..self.jokers.len()).filter_map(|j| effective_joker(self, j)).filter(|jk| jk.key == "j_burnt").count() as i64;
            if burnt > 0 {
                let h = hand::detect(discarded, self.rule_flags()).hand as usize;
                self.levels[h] = self.levels[h].with_level(self.levels[h].level + burnt);
            }
        }
        if self.discards_used <= 0 && discarded.len() == 1 && self.jokers.iter().any(|jk| !jk.debuff && jk.key == "j_trading") {
            // the card is destroyed, not discarded
            self.playing_cards -= 1;
        }
        let smeared = self.has(Kind::Smeared);
        let castle = self.castle_suit;
        let mut eaten = vec![false; self.jokers.len()];
        for (j, jk) in self.jokers.iter_mut().enumerate().filter(|(_, jk)| !jk.debuff) {
            let x = jk.extra.clone();
            for (i, c) in discarded.iter().enumerate() {
                match jk.key.as_str() {
                    "j_ramen" if !eaten[j] => {
                        if jk.x_mult - x.n <= 1.0 {
                            eaten[j] = true;
                        } else {
                            jk.x_mult -= x.n;
                        }
                    }
                    "j_yorick" => {
                        if jk.yorick_discards <= 1.0 {
                            jk.yorick_discards = x.discards;
                            jk.x_mult += x.xmult;
                        } else {
                            jk.yorick_discards -= 1.0;
                        }
                    }
                    "j_castle" if castle.is_some_and(|s| !c.debuff && is_suit(c, s, false, false, smeared)) => {
                        jk.extra.chips += x.chip_mod;
                    }
                    "j_hit_the_road" if !c.debuff && card_id(c, i) == 11 => jk.x_mult += x.n,
                    _ => {}
                }
            }
            if jk.key == "j_green_joker" && !discarded.is_empty() {
                jk.mult = (jk.mult - jk.extra.discard_sub).max(0.0);
            }
        }
        let mut k = 0;
        self.jokers.retain(|_| {
            k += 1;
            !eaten[k - 1]
        });
        if !by_hook {
            self.discards_used += 1;
            self.discards_left = (self.discards_left - 1).max(0);
        }
        self.dollars += money;
        (money, (0..eaten.len()).filter(|&j| eaten[j]).collect())
    }

    /// The board as round `blind` starts: what lasts only a round reset (state_events.lua
    /// `new_round`: the blind's own state, hands played this round, discards used; card.lua
    /// `end_of_round` context: Hit the Road back to ×1, unless debuffed). Not modelled: the
    /// round's targets the game draws anew (Castle's suit, Mail-In's rank, Idol, Ancient
    /// Joker: this round's are kept) and Campfire's reset after a boss.
    pub fn new_round(&mut self, blind: &str) {
        self.blind = BlindRules { key: blind.to_string(), ..Default::default() };
        for l in &mut self.levels {
            l.played_this_round = 0;
        }
        self.discards_used = 0;
        for jk in self.jokers.iter_mut().filter(|jk| jk.resets_at_round_end()) {
            jk.x_mult = 1.0;
        }
    }

    /// The board and start a round is played with: a round in progress its own, set when it
    /// started; a fresh one's as state_events.lua `new_round` sets them. First the round's reset
    /// to its blind (`Board::new_round` to `start.blind`) and what the board's earlier simulated
    /// rounds changed for good (`round_resets`, the cards they added: `added_cards`), then
    /// blind.lua `Blind:set_blind`: The Manacle's −1 hand size, `round_resets.hands` − 1 hands
    /// taken for The Needle (from at least 1: one hand left, two from none) and every discard for
    /// The Water; then the jokers in the `setting_blind` context (`setting_blind`); then the suit
    /// and face debuffs (`Blind:debuff_card` on every card, which clears any other:
    /// `debuff_cards`, with The Pillar's cards played this ante, those the board's rounds played
    /// marked first, and Verdant Leaf's every card; every card face up: the cards a boss turns down are
    /// turned as they're drawn, `stays_flipped`); then the Juggle Tags held (`start.juggle`:
    /// tag.lua `round_start_bonus`, each its `h_size` for the round, as the first cards are
    /// drawn). `start` holds `round_resets`, where what a joker gives when it's added already is
    /// (`add_to_deck`: Troubadour's hand a round, Merry Andy's and Drunkard's discards), unlike
    /// the above. A disabled blind (`start.disabled`: the save's, after Chicot's `setting_blind`
    /// or Luchador's sale) takes nothing, as `Blind:disable` gives back what it took. Not
    /// modelled: the other bosses' rules (gap 15).
    /// This is the setup's fixed part, for a caller that reads the round's numbers or sets one
    /// board for many deals: Riff-raff's jokers, drawn at random, are made only in a simulated
    /// round, per round (`at_blind_set_drawn`).
    pub fn at_blind_set(&self, start: &RoundStart) -> (Board, RoundStart) {
        self.set_blind(start, None)
    }

    /// `at_blind_set` with its random part, drawn from `seed` (the round's own: `sim`
    /// `play_round`, `outcomes_after`): Riff-raff's jokers made
    pub fn at_blind_set_drawn(&self, start: &RoundStart, seed: u64) -> (Board, RoundStart) {
        self.set_blind(start, Some(seed))
    }

    fn set_blind(&self, start: &RoundStart, draw: Option<u64>) -> (Board, RoundStart) {
        if !start.fresh {
            return (self.clone(), start.clone());
        }
        // a boss not drawn yet: this round's, picked from its seed (`RoundStart::pool`), on a
        // hash of its own so the setup's other draws stay as they are
        // (a boss not drawn yet is a new ante's, or this ante's rolled again at its Small Blind: nothing played in it yet, as state_events.lua
        // `end_round` clears `played_this_ante` once a boss is beaten)
        let new_ante = start.pool.is_some();
        let picked;
        let start = match (start.pool.as_deref(), draw) {
            (Some(pool), Some(seed)) if !pool.is_empty() => {
                let i = ((seed ^ 0x706f_6f6c).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 32) as usize % pool.len();
                picked = RoundStart { blind: pool[i].0.clone(), target: pool[i].1, pool: None, ..start.clone() };
                &picked
            }
            _ => start,
        };
        let mut b = self.clone();
        b.new_round(&start.blind);
        b.blind.disabled = start.disabled;
        let mut s = RoundStart { fresh: false, juggle: 0, pool: None, ..start.clone() };
        s.hand_size += b.round_resets.0;
        s.hands += b.round_resets.1;
        s.discards += b.round_resets.2;
        s.deck.extend(b.added_cards.iter().copied());
        if b.blind.active("bl_manacle") {
            s.hand_size -= 1;
        }
        // the cards played this ante: none in a new ante, then each the board's rounds played on
        // a card like it not marked yet
        for c in s.hand.iter_mut().chain(s.deck.iter_mut()) {
            c.face_down = false;
            c.played_this_ante &= !(b.ante_over || new_ante);
        }
        for p in &b.played_ante {
            if let Some(c) = s.hand.iter_mut().chain(s.deck.iter_mut()).find(|c| !c.played_this_ante && c.like(p)) {
                c.played_this_ante = true;
            }
        }
        let hands = if b.blind.active("bl_needle") { s.hands.max(1) - (s.hands - 1) } else { s.hands };
        let discards = if b.blind.active("bl_water") { 0 } else { s.discards };
        let took = (s.hands - hands, s.discards - discards);
        (s.hands, s.discards) = (hands, discards);
        b.setting_blind(&mut s, took, draw);
        b.debuff_cards(&mut s.hand, &mut s.deck);
        if start.juggle > 0 {
            let h_size = crate::data::GameData::bundled().tags.iter().find(|t| t.key == "tag_juggle").and_then(|t| t.config.get("h_size")?.as_i64()).expect("tag_juggle's h_size in data/game.json");
            s.hand_size += start.juggle * h_size;
        }
        (b, s)
    }

    /// The jokers in the `setting_blind` context as a blind is set (state_events.lua `new_round`
    /// calls card.lua `Card:calculate_joker` on each, left to right; a debuffed joker does
    /// nothing). Burglar takes every discard left and adds `extra` hands, and so does each copy
    /// of it (Blueprint, Brainstorm: `effective_place`). Riff-raff (copies too) makes up to 2
    /// Common jokers while the slots allow, counting those made (`G.GAME.joker_buffer`), from
    /// the joker pool (`in_joker_pool`), when `draw` gives the seed to draw them from; each comes
    /// as the step ends (the game's event) with what it gives while held (`add_to_deck`:
    /// `Joker::round_mods`, this round's hand size and discards now, its hands from the next
    /// round, all kept in `round_resets`). Marble Joker (copies too) puts a Stone card into the
    /// deck (its front never read; `added_cards`, so later rounds deal it) and Hologram grows by
    /// it (`playing_card_added`). Chicot (not copied) disables a boss: its `Blind:disable` runs
    /// two events deep, after the other jokers' effects, so it gives back what `took` (The
    /// Needle's hands, The Water's discards: Burglar's are taken first) and The Manacle's hand
    /// size, and halves The Wall's target and thirds Violet Vessel's, once for each Chicot (the
    /// game's disable has no guard). Not modelled: Ceremonial Dagger destroying the joker to its
    /// right and growing by it, and Madness growing and destroying a random joker on a Small or
    /// Big Blind (the order is chosen for scoring and the blind's start's hands, so a Dagger's
    /// place is held as it sits, gap 26, and what a loss costs over the run isn't priced, gap 8:
    /// both first); Cartomancer's Tarot (no consumable is used
    /// in a simulated round, so neither its slot nor its use); the edition a made joker can roll
    /// (`poll_edition`), what the profile locks and a challenge bans in the pool or makes
    /// Eternal; the order the game's queued events give Burglar's discards against a joker made.
    fn setting_blind(&mut self, s: &mut RoundStart, took: (i64, i64), draw: Option<u64>) {
        let n = self.jokers.len();
        let mut rng = draw.map(|seed| super::rng::Rng::new(seed ^ 0x0073_6574_7469_6e67));
        let mut made: Vec<Joker> = vec![];
        let mut chicots = 0;
        for i in 0..n {
            if self.jokers[i].debuff {
                continue;
            }
            if self.jokers[i].key == "j_chicot" && self.blind.is_boss() && !self.blind.disabled {
                chicots += 1;
            }
            let Some(t) = effective_place(self, i) else { continue };
            match self.jokers[t].key.as_str() {
                "j_burglar" => {
                    s.hands += self.jokers[t].extra.n as i64;
                    s.discards = 0;
                }
                "j_riff_raff" => {
                    let Some(rng) = rng.as_mut() else { continue };
                    let k = (self.joker_slots - (n + made.len()) as i64).min(2);
                    let last = self.jokers.iter().chain(&made).map(|j| j.id).max().unwrap_or(0);
                    for id in (last + 1..).take(k.max(0) as usize) {
                        let pool = self.common_pool(s, &made);
                        let jk = Joker::from_key(pool[rng.below(pool.len())], crate::data::GameData::bundled()).expect("a joker in the pool");
                        made.push(Joker { id, ..jk });
                    }
                }
                "j_marble" => {
                    let stone = Card::stone();
                    s.deck.push(stone);
                    self.added_cards.push(stone);
                    self.stone_tally += 1;
                    self.driver_tally += 1;
                    self.playing_cards += 1;
                    for jk in self.jokers.iter_mut().filter(|jk| jk.key == "j_hologram" && !jk.debuff) {
                        jk.x_mult += jk.extra.n;
                    }
                }
                _ => {}
            }
        }
        for jk in made {
            let (h, hands, d) = jk.round_mods();
            s.hand_size += h;
            s.discards += d;
            self.round_resets = (self.round_resets.0 + h, self.round_resets.1 + hands, self.round_resets.2 + d);
            self.jokers.push(jk);
        }
        for _ in 0..chicots {
            if self.blind.key == "bl_manacle" {
                s.hand_size += 1;
            }
            s.hands += took.0;
            s.discards += took.1;
            match self.blind.key.as_str() {
                "bl_wall" => s.target /= 2.0,
                "bl_final_vessel" => s.target /= 3.0,
                _ => {}
            }
            self.blind.disabled = true;
        }
    }

    /// The Common jokers Riff-raff can make (`in_joker_pool`, rarity 1): `made` already count as
    /// existing; Joker itself when nothing's left (`get_current_pool`'s fallback)
    fn common_pool(&self, s: &RoundStart, made: &[Joker]) -> Vec<&'static str> {
        let showman = self.jokers.iter().any(|j| j.key == "j_ring_master" && !j.debuff);
        let owned: Vec<&str> = self.jokers.iter().chain(made).map(|j| j.key.as_str()).collect();
        let cards: Vec<Card> = s.hand.iter().chain(&s.deck).copied().collect();
        let pool: Vec<&'static str> = crate::data::GameData::bundled()
            .jokers()
            .filter(|c| c.rarity == Some(1) && super::joker::in_joker_pool(c, &owned, showman, &self.pool_flags, &cards))
            .map(|c| c.key.as_str())
            .collect();
        if pool.is_empty() { vec!["j_joker"] } else { pool }
    }

    /// The blind's debuffs set on every playing card (blind.lua `Blind:debuff_card`, as
    /// `Blind:set_blind` and `Blind:disable` call it on each; it clears any other): while the
    /// blind is active, a card of its suit (The Club, The Goad, The Window, The Head), a face card
    /// (The Plant), a card played this ante (The Pillar) and every card (Verdant Leaf)
    pub fn debuff_cards(&self, hand: &mut [Card], deck: &mut [Card]) {
        let flags = self.rule_flags();
        for (i, c) in hand.iter_mut().enumerate().chain(deck.iter_mut().enumerate()) {
            self.debuff_with(c, i, &flags);
        }
    }

    /// The blind's debuff set on card `c` at place `i` (blind.lua `Blind:debuff_card`, as
    /// `debuff_cards` sets it on every card): also what the game does to a card a consumable
    /// changes (card.lua `Card:set_base`, `Card:set_ability`, which call it on the card)
    pub fn debuff_card(&self, c: &mut Card, i: usize) {
        self.debuff_with(c, i, &self.rule_flags());
    }

    fn debuff_with(&self, c: &mut Card, i: usize, flags: &RuleFlags) {
        let key = if self.blind.disabled { "" } else { self.blind.key.as_str() };
        let suit = match key {
            "bl_club" => Some(Suit::Clubs),
            "bl_goad" => Some(Suit::Spades),
            "bl_window" => Some(Suit::Diamonds),
            "bl_head" => Some(Suit::Hearts),
            _ => None,
        };
        c.debuff = suit.is_some_and(|suit| hand::is_suit(c, suit, true, false, flags.smeared))
            || (key == "bl_plant" && hand::is_face(c, i, flags.pareidolia, true))
            || (debuffs_played(key) && c.played_this_ante)
            || key == "bl_final_leaf";
    }

    /// Joker `j` off the row, as the game leaves the row: a Negative's slot goes with it (card.lua
    /// `Card:remove_from_deck`, the joker limit −1), and with `copied` (one of `sale_copies_of`,
    /// for a sale) the copy a charged Invisible Joker makes of that joker is put at the right end
    /// (`Card:calculate_joker`, `selling_self`: `copy_card`, `G.jokers:emplace`). Returns it.
    pub fn take_off(&mut self, j: usize, copied: Option<usize>) -> Joker {
        let copy = copied.map(|k| self.jokers[k].copied());
        let gone = self.jokers.remove(j);
        if gone.edition == Some(Edition::Negative) {
            self.joker_slots -= 1;
        }
        self.jokers.extend(copy);
        gone
    }

    /// Joker `j` sold (card.lua `Card:sell_card`): off the row (`take_off`, `copied` as there), its
    /// sell value to your money, the jokers left in the `selling_card` context (Campfire's ×Mult
    /// grows by its `extra`, unless debuffed; not copied) and a Verdant Leaf in play disabled,
    /// after which the blind's debuffs are set again on the cards (`debuff_cards`, by the caller,
    /// which holds them). Not modelled: what else the joker sold does itself (`selling_self`:
    /// Luchador disabling any boss, Diet Cola's tag). Returns the money.
    pub fn sell_joker(&mut self, j: usize, copied: Option<usize>) -> f64 {
        let sold = self.take_off(j, copied);
        for jk in self.jokers.iter_mut().filter(|jk| !jk.debuff && jk.key == "j_campfire") {
            jk.x_mult += jk.extra.n;
        }
        if self.sale_lifts_blind() {
            self.blind.disabled = true;
        }
        self.dollars += sold.sell_value;
        sold.sell_value
    }

    /// The jokers selling your joker `i` could put a copy of in the row, one of them at random,
    /// each as likely (card.lua `Card:calculate_joker`, `selling_self`): a charged Invisible Joker
    /// copies another before it leaves, the row counted with it still in (so a full row copies
    /// too, an over-full one doesn't); none for any other joker, a debuffed one
    /// (`calculate_joker` returns at once) or one alone
    pub fn sale_copies_of(&self, i: usize) -> Vec<usize> {
        if self.sale_copies_after(i) == Some(0) { (0..self.jokers.len()).filter(|&k| k != i).collect() } else { vec![] }
    }

    /// After how many more rounds' ends selling your joker `i` puts a copy of another in the row
    /// (`sale_copies_of`; 0: now), the row as it is: an Invisible Joker's (`Joker::rounds_to_charge`)
    pub fn sale_copies_after(&self, i: usize) -> Option<usize> {
        let (j, n) = (&self.jokers[i], self.jokers.len());
        j.rounds_to_charge().filter(|_| !j.debuff && n > 1 && n as i64 <= self.joker_slots)
    }

    /// Whether selling your joker `i` puts a joker in the row (`sale_copies_of`)
    pub fn sale_copies(&self, i: usize) -> bool {
        !self.sale_copies_of(i).is_empty()
    }

    /// The rows selling your joker `i` can leave (`take_off`), each as likely: one, or one for each
    /// joker a charged Invisible Joker could copy (`sale_copies_of`), its copy the last on it
    pub fn sale_rows(&self, i: usize) -> Vec<Board> {
        let row = |k: Option<usize>| {
            let mut b = self.clone();
            b.take_off(i, k);
            b
        };
        let copies = self.sale_copies_of(i);
        if copies.is_empty() { vec![row(None)] } else { copies.into_iter().map(|k| row(Some(k))).collect() }
    }

    /// Whether selling your joker `i` does something of its own (`ACTS_WHEN_SOLD`: Diet Cola's
    /// tag; Invisible Joker's copy only where it's made, `sale_copies`)
    pub fn sale_acts(&self, i: usize) -> bool {
        let j = &self.jokers[i];
        !j.debuff && ACTS_WHEN_SOLD.contains(&j.key.as_str()) && (j.key != "j_invisible" || self.sale_copies(i))
    }

    /// The free slots selling your joker `i` makes, read off the row it leaves (`take_off`): one,
    /// none for a Negative (its slot goes with it) or where its copy fills it (`sale_copies_of`),
    /// −1 for both
    pub fn slots_freed_by_sale(&self, i: usize) -> i64 {
        let free = |b: &Board| b.joker_slots - b.jokers.len() as i64;
        let mut row = self.clone();
        row.take_off(i, self.sale_copies_of(i).first().copied());
        free(&row) - free(self)
    }

    /// Whether selling your joker `i` frees a slot for another (`slots_freed_by_sale`)
    pub fn sale_frees_slot(&self, i: usize) -> bool {
        self.slots_freed_by_sale(i) > 0
    }

    /// Whether selling a joker now lifts the blind (card.lua `Card:sell_card`: Verdant Leaf is
    /// disabled by any joker sold while it's active)
    pub fn sale_lifts_blind(&self) -> bool {
        self.blind.active("bl_final_leaf")
    }

    /// Whether the next hand played fixes the one hand type that scores for the rest of the round
    /// (blind.lua `Blind:debuff_hand`: The Mouth, until its `only_hand` is set)
    pub fn next_hand_locks(&self) -> bool {
        self.blind.active("bl_mouth") && self.blind.mouth_only.is_none()
    }

    /// A round won on this board, or saved by Mr. Bones (state_events.lua `end_round`): a boss
    /// beaten ends the ante, and with it every card's `played_this_ante` (`played_ante`,
    /// `ante_over`). Not here yet: what else a boss's end does to the jokers (Campfire's reset)
    pub fn won_round(&mut self) {
        if self.blind.is_boss() {
            self.played_ante.clear();
            self.ante_over = true;
        }
    }

    /// The joker that saves a round lost with `scored` of `target` (state_events.lua `end_round`:
    /// each joker in turn is asked with `game_over`; card.lua `calculate_joker`: Mr. Bones saves
    /// at 25% of the blind or more and dissolves, `start_dissolve`), by its place; `None` when
    /// none does. The first that saves clears `game_over`, so a second copy isn't spent: it's
    /// left for a later round. A debuffed joker isn't asked (`calculate_joker` returns at once).
    pub fn saves_lost_round(&self, scored: f64, target: f64) -> Option<usize> {
        if scored < 0.25 * target {
            return None;
        }
        self.jokers.iter().position(Self::saves)
    }

    /// How many lost rounds this board's jokers can save, one after another (each saver is
    /// spent: `saves_lost_round`)
    pub fn round_saves(&self) -> usize {
        self.jokers.iter().filter(|j| Self::saves(j)).count()
    }

    fn saves(j: &Joker) -> bool {
        j.key == "j_mr_bones" && !j.debuff
    }

    /// The round targets the game draws anew at each round's end (state_events.lua `end_round`;
    /// common_events.lua `reset_idol_card`, `reset_mail_rank`, `reset_ancient_card`,
    /// `reset_castle_card`): The Idol's card, Mail-In Rebate's rank and Castle's suit from a
    /// random card of `deck` that isn't a Stone card (else the game's defaults), Ancient Joker's
    /// suit any but the one it has.
    pub fn draw_round_targets(&mut self, deck: &[Card], rng: &mut super::Rng) {
        let valid: Vec<&Card> = deck.iter().filter(|c| c.enhancement != Some(Enhancement::Stone)).collect();
        let pick = |rng: &mut super::Rng| (!valid.is_empty()).then(|| valid[rng.below(valid.len())]);
        let idol = pick(rng);
        self.idol = Some(idol.map_or((14, Suit::Spades), |c| (c.rank.0, c.suit)));
        self.mail_rank = Some(pick(rng).map_or(14, |c| c.rank.0));
        let others: Vec<Suit> = Suit::ALL.into_iter().filter(|s| Some(*s) != self.ancient_suit).collect();
        self.ancient_suit = Some(others[rng.below(others.len())]);
        self.castle_suit = Some(pick(rng).map_or(Suit::Spades, |c| c.suit));
    }

    /// What a scored hand (`o`, from `score` on this board) leaves for the next one: the
    /// jokers' state, the hand's level and your money (`Outcome`), the hand counted as played
    /// (The Eye and The Mouth remember it), then the `after` context (card.lua
    /// `Card:calculate_joker`, not copies): Ice Cream loses `extra.chip_mod` Chips and Seltzer
    /// a use, each gone at 0.
    ///
    /// Whether the step moved plays of one hand apart: what it changes otherwise adds the same
    /// to every play of a hand (the jokers' numbers, money, the hand counters, The Eye's and The
    /// Mouth's memory of hand types), which `sim::later_best`'s shortlist relies on. A change
    /// here that doesn't is reported: a hand's level (The Arm: its Mult comes before the
    /// cards' ×Mult), a joker gone, the last hand reached with a joker that retriggers played
    /// cards (Dusk's retrigger then).
    pub fn after_hand(&mut self, o: &Outcome) -> bool {
        self.after_hand_tracking_jokers(o).0
    }

    /// The jokers after a hand that leaves their numbers at `left`, The Hook having taken `hooked` cards
    /// before it and its discard eaten those at `eaten` (`after_hand`'s part of them; told before the hand
    /// counts as played); whether any changed
    pub(crate) fn jokers_after_hand(&mut self, left: &[JokerState], eaten: &[usize], hooked: usize) -> bool {
        let mut jokers_changed = false;
        for (jk, st) in self.jokers.iter_mut().zip(left) {
            if jk.mult != st.mult || jk.x_mult != st.x_mult || jk.extra.chips != st.extra_chips {
                jokers_changed = true;
            }
            jk.mult = st.mult;
            jk.x_mult = st.x_mult;
            jk.extra.chips = st.extra_chips;
        }
        let jokers = self.jokers.len();
        if !eaten.is_empty() {
            let mut k = 0;
            self.jokers.retain(|_| {
                k += 1;
                !eaten.contains(&(k - 1))
            });
            if self.jokers.len() != jokers {
                jokers_changed = true;
            }
        }
        // The Hook's discard before the hand (`pressed`, `hooked` cards) moves a joker's counter as
        // `discard_by` does (Yorick's count; its ×Mult is in `left` already)
        if hooked > 0 {
            let (hp, cards) = (self.hands_played, hooked as i64);
            for jk in &mut self.jokers {
                if let Some(v) = jk.counter_after(hp, 0, cards).filter(|&v| Some(v) != jk.counter(hp)) {
                    jk.set_counter(hp, v);
                    jokers_changed = true;
                }
            }
        }
        self.jokers.retain_mut(|jk| {
            if jk.debuff {
                return true;
            }
            match jk.kind {
                Kind::IceCream => {
                    if jk.extra.chip_mod != 0.0 {
                        jokers_changed = true;
                    }
                    jk.extra.chips -= jk.extra.chip_mod;
                    let keep = jk.extra.chips > 0.0;
                    if !keep {
                        jokers_changed = true;
                    }
                    keep
                }
                Kind::Seltzer => {
                    jokers_changed = true;
                    jk.extra.n -= 1.0;
                    jk.extra.n > 0.0
                }
                _ => true,
            }
        });
        jokers_changed
    }

    /// `after_hand`, also returning whether any joker in `self.jokers` changed (avoids cloning
    /// `Vec<Joker>` in `sim::playing_on_with`; verified against a full clone under `cfg!(test)`).
    pub(crate) fn after_hand_tracking_jokers(&mut self, o: &Outcome) -> (bool, bool) {
        #[cfg(test)]
        let before_jokers = self.jokers.clone();
        let level = self.levels[o.hand as usize];
        let jokers = self.jokers.len();
        let jokers_changed = self.jokers_after_hand(&o.jokers, &o.eaten, o.hooked.len());
        self.levels[o.hand as usize] = o.level;
        self.dollars = o.money;
        self.hands_played += 1;
        self.hands_left = (self.hands_left - 1).max(0);
        if self.blind.key == "bl_eye" {
            self.blind.eye_seen |= o.hand.bit();
        }
        if self.blind.key == "bl_mouth" && self.blind.mouth_only.is_none() {
            self.blind.mouth_only = Some(o.hand);
            self.lock_deals = None;
        }
        // blind.lua `Blind:press_play`: the draw after this hand is The Fish's to turn down
        if self.blind.key == "bl_fish" {
            self.blind.prepped = true;
        }
        #[cfg(test)]
        assert_eq!(jokers_changed, self.jokers != before_jokers, "after_hand_tracking_jokers drifted from Joker equality");
        let apart = (o.level.chips, o.level.mult) != (level.chips, level.mult) || self.jokers.len() != jokers || (self.hands_left == 1 && self.retriggers_played());
        (apart, jokers_changed)
    }
}

/// Scores `played` with `held` staying in hand, both in the order that scores most (the
/// player arranges them: `Outcome::played_order`, `Outcome::held_order`), after the boss's
/// press-play step (`press_play`: The Hook's discard).
pub fn score<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], rolls: &mut R, trace: bool) -> Outcome {
    let info = hand::detect(played, b.rule_flags());
    score_detected(b, played, held, info, rolls, trace)
}

/// `score` of a hand whose press-play step already ran on `b` and `held` (the simulated round
/// makes The Hook's pick itself, from a seed of its own, and discards through `discard_by`), or
/// that a caller scores with the cards it says are held (`sim::held_value`: what a card adds,
/// each set the step could leave)
pub fn score_pressed<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], rolls: &mut R, trace: bool) -> Outcome {
    let meta = BoardMeta::of(b);
    let info = hand::detect(played, meta.flags);
    if !meta.has_copy {
        return score_arranged_core::<PassResult, _>(b, &meta, played, held, info, rolls, trace).into_outcome();
    }
    if b.jokers.len() <= INLINE_JOKERS {
        let (res, jo) = score_arranged_jokers::<PassResult, _>(b, &meta, played, held, info, rolls, trace, true);
        let mut o = res.into_outcome();
        o.joker_order = jo;
        return o;
    }
    let seen = |bb: &Board, r: &mut dyn Rolls, t: bool| score_seen(bb, played, held, info, r, t);
    let face_down = played.iter().chain(held).any(|c| c.face_down);
    jokers_arranged(b, rolls, trace, &|bb, r, t| score_arranged(bb, played, held, info, r, t), face_down.then_some(&seen as &HandPass), false)
}

/// The orders of `b`'s jokers besides the row that a player could put them in for one hand
/// (indices into `b.jokers`, left to right): each copy joker that acts (Blueprint copies its
/// right neighbour, Brainstorm the leftmost: card.lua `Card:calculate_joker`, `effective_place`)
/// set to copy each other joker that isn't debuffed (one that can't act in a hand too: a
/// filter by what acts would be a list to keep), the rest of the row kept as it is (a Blueprint moved
/// just left of it, the joker moved to the front for a Brainstorm). The game asks the jokers
/// to act at each moment as they then sit, and a player rearranges them for free between any
/// two (gap 37), so the order a copy wants belongs to the hand: Blueprint beside the joker
/// that scores most for the hand played. Only copies: on the owner's in-blind boards without
/// one, no hand's best order scored more than the best one order for the round (0 of 359
/// states, 2026-12-10). One copy moved at a time, from the row: a budget (two copies' targets
/// aren't searched together). None on a board without a copy joker.
pub(crate) fn copy_arrangements(b: &Board) -> Vec<Vec<usize>> {
    // none under Amber Acorn: it turns the jokers face down and shuffles them as the blind is set
    // (blind.lua `Blind:set_blind`), so a player can't tell which to move
    if b.blind.active("bl_final_acorn") {
        return vec![];
    }
    let n = b.jokers.len();
    let mut out: Vec<Vec<usize>> = vec![];
    for (c, jk) in b.jokers.iter().enumerate() {
        if jk.debuff || !matches!(jk.kind, Kind::Blueprint | Kind::Brainstorm) {
            continue;
        }
        for t in (0..n).filter(|&t| t != c && !b.jokers[t].debuff) {
            let mut o: Vec<usize> = (0..n).collect();
            if jk.kind == Kind::Blueprint {
                o.remove(c);
                let at = o.iter().position(|&x| x == t).unwrap_or(0);
                o.insert(at, c);
            } else {
                o.remove(t);
                o.insert(0, t);
            }
            if o.iter().enumerate().any(|(k, &x)| k != x) && !out.contains(&o) {
                out.push(o);
            }
        }
    }
    out
}

/// `b` with its jokers in `order` (indices into `b.jokers`)
pub(crate) fn in_joker_order(b: &Board, order: &[usize]) -> Board {
    Board { jokers: order.iter().map(|&i| b.jokers[i].clone()).collect(), ..b.clone() }
}

/// `o`, scored on the jokers in `order`, told by the row's places (`Outcome::joker_order`)
fn back_to_row(mut o: Outcome, order: &[usize]) -> Outcome {
    let mut js = o.jokers.clone();
    for (k, &i) in order.iter().enumerate() {
        if let (Some(slot), Some(st)) = (js.get_mut(i), o.jokers.get(k)) {
            *slot = *st;
        }
    }
    o.jokers = js;
    o.eaten = o.eaten.iter().map(|&k| order.get(k).copied().unwrap_or(k)).collect();
    o
}

/// Rolls passed on as they are (to hand a `?Sized` source on as `dyn Rolls`)
struct Fwd<'r, R: Rolls + ?Sized>(&'r mut R);

impl<R: Rolls + ?Sized> Rolls for Fwd<'_, R> {
    fn chance(&mut self, p: f64) -> bool {
        self.0.chance(p)
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        self.0.range(min, max)
    }
    fn unit(&mut self) -> f64 {
        self.0.unit()
    }
    fn pick(&mut self, n: usize, k: usize) -> Pick {
        self.0.pick(n, k)
    }
}

/// Rolls that fail every chance (`Unlucky`) and note whether any was asked for at all, a pick
/// included: none asked, the pass is what any rolls give
pub(crate) struct Probe {
    pub(crate) asked: bool,
}

impl Rolls for Probe {
    fn chance(&mut self, p: f64) -> bool {
        self.asked = true;
        Unlucky.chance(p)
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        self.asked = true;
        Unlucky.range(min, max)
    }
    fn unit(&mut self) -> f64 {
        self.asked = true;
        Unlucky.unit()
    }
    fn pick(&mut self, n: usize, k: usize) -> Pick {
        self.asked = true;
        Unlucky.pick(n, k)
    }
}

/// One hand's pass on a board with the jokers in some order (`jokers_arranged`)
type HandPass<'a> = dyn Fn(&Board, &mut dyn Rolls, bool) -> Outcome + 'a;

/// The order a player sets `b`'s jokers in for one hand before pressing Play
/// (`copy_arrangements`; indices into `b.jokers`, none: as they sit), the one rule every path
/// that chooses it follows (`score`, `score_pressed`, the simulated round under The Hook:
/// `joker_order_before_press`; `score_arranged_jokers` is its fast path and `floors::Moves` tells it in
/// parts, both tested against this and both by `order_keeps` and `order_beats`):
/// on what the player sees then (`seen`): each order by its floor, and where the hand asks for a
/// roll by its floor and its ceiling averaged (every roll failing, then every one succeeding: a
/// joker that pays by chance, Bloodstone or Misprint, at half its odds, as `order_search`
/// measures an order), kept only when it measures more than the row with no less score, no less
/// money on the floor and the jokers left the same (a surer score isn't traded for a likelier
/// one, nor what a hand earns or grows for points: gap 37's "What's left"). `seen` is the hand
/// as `score_arranged` scores it but with every face-down card doing nothing (`score_seen`: the
/// player can't see what it is, gap 25), and under The Hook without its discard, which Play
/// queues ahead of the scoring (blind.lua `Blind:press_play`): the order is taken as set before
/// pressing Play, moving jokers between the discard and the scoring not modelled (`pressed`
/// averages it over every set of held cards it could take, so measuring each order on it costs
/// that many passes again; the order The Hook's pick would change is gap 37's "What's left").
/// `gate`, where given (under The Hook: the hand with its discard averaged), keeps the order
/// found only where it floors no lower than the row on it, with no less money and the jokers left
/// the same, as above. With the order, the row's floor on `seen` and whether it asked for a roll
/// (where `seen` is the hand as scored, the row's floor is its score when none was asked).
fn copy_order(b: &Board, seen: &HandPass, gate: Option<&HandPass>) -> (Option<Vec<usize>>, Outcome, bool) {
    // each order's floor, whether it asked for a roll, and its measure
    let measured = |bb: &Board| {
        let mut probe = Probe { asked: false };
        let floor = seen(bb, &mut probe, false);
        let m = if probe.asked { (floor.score + seen(bb, &mut Lucky, false).score) / 2.0 } else { floor.score };
        (floor, probe.asked, m)
    };
    let (floor, asked, base) = measured(b);
    let mut best: Option<(f64, Vec<usize>)> = None;
    for order in copy_arrangements(b) {
        let (o, _, m) = measured(&in_joker_order(b, &order));
        let o = back_to_row(o, &order);
        let bar = best.as_ref().map_or(base, |x| x.0);
        if order_beats(m, bar) && order_keeps((o.score, o.dollars), (floor.score, floor.dollars), o.jokers == floor.jokers) {
            best = Some((m, order));
        }
    }
    let order = best.map(|x| x.1).filter(|order| gate.is_none_or(|hand| gate_keeps(b, order, hand)));
    (order, floor, asked)
}

/// What an order is kept by (`copy_order`): it scores (and makes, in money) no less than the `row`, and
/// leaves the jokers the same
#[inline(always)]
pub(crate) fn order_keeps((score, dollars): (f64, f64), row: (f64, f64), same_jokers: bool) -> bool {
    score >= row.0 && dollars >= row.1 && same_jokers
}

/// Whether an order that measures `m` is taken over the best so far, at `bar`: by more than a rounding
#[inline(always)]
pub(crate) fn order_beats(m: f64, bar: f64) -> bool {
    m > bar * (1.0 + 1e-9)
}

/// `copy_order`'s `gate`: whether `order` floors no lower than the row on `hand`, with no less
/// money and the jokers left the same
fn gate_keeps(b: &Board, order: &[usize], hand: &HandPass) -> bool {
    let row = hand(b, &mut Probe { asked: false }, false);
    let o = back_to_row(hand(&in_joker_order(b, order), &mut Probe { asked: false }, false), order);
    order_keeps((o.score, o.dollars), (row.score, row.dollars), o.jokers == row.jokers)
}

/// `hand` scored with `b`'s jokers in `order` (indices into `b.jokers`; none: as they sit), with
/// `rolls`, told by the row's places (`Outcome::joker_order`)
fn in_joker_order_scored<R: Rolls + ?Sized>(b: &Board, order: Option<&[usize]>, rolls: &mut R, trace: bool, hand: &HandPass) -> Outcome {
    match order {
        None => hand(b, &mut Fwd(rolls), trace),
        Some(order) => {
            let mut o = back_to_row(hand(&in_joker_order(b, order), &mut Fwd(rolls), trace), order);
            o.joker_order = Some(order.to_vec());
            o
        }
    }
}

/// `hand` scored with the jokers in the order a player sets for it (`copy_order`, measured on
/// `seen`, gated by `hand` under The Hook: `gate`), then scored once with `rolls`, told by the
/// row's places (`Outcome::joker_order`). `seen` none: the hand as scored is what the player sees
/// (no face-down card, no press-play step), so the row's floor is its score where none of it was
/// asked for a roll
fn jokers_arranged<R: Rolls + ?Sized>(b: &Board, rolls: &mut R, trace: bool, hand: &HandPass, seen: Option<&HandPass>, gate: bool) -> Outcome {
    if copy_arrangements(b).is_empty() {
        return hand(b, &mut Fwd(rolls), trace);
    }
    let (order, floor, asked) = copy_order(b, seen.unwrap_or(hand), gate.then_some(hand));
    match order {
        // none asked: the floor is what any rolls give (the hand's own, not `seen`'s)
        None if !asked && !trace && seen.is_none() => floor,
        order => in_joker_order_scored(b, order.as_deref(), rolls, trace, hand),
    }
}

/// The pass a player sees a hand on before playing it: `score_arranged`, but with every
/// face-down card doing nothing (`Pass::mask_down`), the cards' order chosen on that pass as
/// `score_arranged` chooses it (`score_arranged_core_order`'s face-down branch); the same as
/// `score_arranged` with none face down. What a joker order is chosen on (`copy_order`)
fn score_seen<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool) -> Outcome {
    let meta = BoardMeta::of(b);
    seen_core_order(b, &meta, &IDENTITY_JORDER, false, played, held, info, rolls, trace).into_outcome()
}

/// `score_seen` on the jokers in `jorder` (`score_arranged_core_order`'s inline permutation)
#[allow(clippy::too_many_arguments)]
fn seen_core_order<R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> PassResult {
    if !played.iter().chain(held).any(|c| c.face_down) {
        return score_arranged_core_order(b, meta, jorder, permuted, played, held, info, rolls, trace);
    }
    let info = seen_hand(played, meta.flags, info);
    let played_up = info.scoring_iter().filter(|&i| !played[i].face_down).count();
    if played_up < 2 && held.iter().filter(|c| !c.face_down).count() < 2 {
        return pass_with_order(b, meta, jorder, permuted, played, held, info, rolls, trace, false, true);
    }
    let mut base = pass_with_order(b, meta, jorder, permuted, played, held, info, &mut Unlucky, false, true, true);
    let (pp, ph) = std::mem::take(&mut base.proposed);
    let (fp, fh) = (base.played_order.clone(), base.held_order.clone());
    let (p, h) = kept_order(b, meta, jorder, permuted, played, held, &base, pp, ph, &fp, &fh, true, true).map_or((fp, fh), |(_, p, h)| (p, h));
    let (pl, hl) = (in_order(&p, played), in_order(&h, held));
    let info = if p.is_none() { info } else { seen_hand(&pl, meta.flags, hand::detect(&pl, meta.flags)) };
    let mut o = pass_with_order(b, meta, jorder, permuted, &pl, &hl, info, rolls, trace, false, true);
    o.played_order = p;
    o.held_order = h;
    o
}

/// The hand `played` makes as the player sees it before pressing Play (`info`: as it makes it):
/// the hand its face-up cards make, a face-down card in none of it (the game names the hand
/// `????` while one is selected, cardarea.lua `CardArea:parse_highlighted`), so the joker a copy
/// is set to copy isn't told by what a face-down card turns the hand into
fn seen_hand(played: &[Card], f: RuleFlags, info: HandInfo) -> HandInfo {
    if !played.iter().any(|c| c.face_down) {
        return info;
    }
    let up: Vec<usize> = (0..played.len()).filter(|&i| !played[i].face_down).collect();
    let shown: Vec<Card> = up.iter().map(|&i| played[i]).collect();
    let mut seen = hand::detect(&shown, f);
    seen.scoring_mask = seen.scoring_iter().fold(0, |m, k| m | (1 << up[k]));
    seen
}

/// The jokers' order a player sets before pressing Play on `played` with `held` in hand (indices
/// into `b.jokers`; none: as they sit), chosen as `score` chooses it (`copy_order`): for the
/// simulated round, which makes The Hook's pick itself and scores what it leaves with
/// `score_pressed_in` on this order (the discard comes after Play is pressed, queued ahead of the
/// scoring, blind.lua `Blind:press_play`; the order is taken as set before pressing Play, moving
/// jokers in between not modelled: chosen on what's left of it, the order would read which cards
/// it took)
pub fn joker_order_before_press(b: &Board, played: &[Card], held: &[Card]) -> Option<Vec<usize>> {
    let meta = BoardMeta::of(b);
    if !meta.has_copy {
        return None;
    }
    hand_joker_order(b, &meta, played, held, hand::detect(played, meta.flags))
}

/// `copy_order`'s choice for one hand on a board with a copy joker: measured on what's seen
/// before Play (`score_seen`, no press-play step), by its fast path where the board allows
/// (`score_arranged_jokers`, which measures each order on that pass and is tested against
/// `copy_order`), then under The Hook kept only where the hand with its discard averaged floors no
/// lower than the row (`copy_order`'s `gate`)
fn hand_joker_order(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo) -> Option<Vec<usize>> {
    hand_joker_order_floor(b, meta, played, held, info).0
}

/// `hand_joker_order`, with the hand pressed on the order it gives (the jokers by their places in
/// it), every roll failing and the step's pick averaged, where the gate scored it and no roll was
/// asked for
fn hand_joker_order_floor(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo) -> (Option<Vec<usize>>, Option<Pressed>) {
    let order = if b.jokers.len() <= INLINE_JOKERS {
        score_arranged_jokers::<ScoreEval, _>(b, meta, played, held, info, &mut Unlucky, false, true).1
    } else {
        copy_order(b, &|bb: &Board, r: &mut dyn Rolls, t: bool| score_seen(bb, played, held, info, r, t), None).0
    };
    let k = hook_takes(b, held.len());
    if k == 0 {
        return (order, None);
    }
    let Some(order) = order else {
        return (None, None);
    };
    let floor = |bb: &Board, meta: &BoardMeta| {
        let mut watched = Asked { inner: &mut Unlucky, asked: false };
        let p = pressed_core(bb, meta, played, held, info, &mut watched, false, k, false, None, false);
        (p, watched.asked)
    };
    let on = in_joker_order(b, &order);
    let ((row, row_asked), (set, set_asked)) = (floor(b, meta), floor(&on, &BoardMeta::of(&on)));
    // `gate_keeps`' test
    let same_jokers = order.iter().zip(set.res.js.iter()).all(|(&i, st)| row.res.js[i] == *st);
    if order_keeps((set.res.score, set.res.dollars), (row.res.score, row.res.dollars), same_jokers) {
        (Some(order), (!set_asked).then_some(set))
    } else {
        (None, (!row_asked).then_some(row))
    }
}

/// `score_pressed` with the jokers in `order` (indices into `b.jokers`, as
/// `joker_order_before_press` gives it; none: as they sit), no order chosen again
pub fn score_pressed_in<R: Rolls + ?Sized>(b: &Board, order: Option<&[usize]>, played: &[Card], held: &[Card], rolls: &mut R, trace: bool) -> Outcome {
    let info = hand::detect(played, b.rule_flags());
    match order {
        None => score_arranged(b, played, held, info, rolls, trace),
        Some(order) => {
            let mut o = back_to_row(score_arranged(&in_joker_order(b, order), played, held, info, rolls, trace), order);
            o.joker_order = Some(order.to_vec());
            o
        }
    }
}

/// How unscored extra cards (kickers) in a played hand can affect scoring or board state on `b`:
/// - `None`: only scoring cards matter
/// - `ExactLen(n)`: unscored cards only matter for reaching `played.len() == n` (Square Joker's
///   4-card trigger, without The Tooth charging per card and without copy jokers whose target
///   choice uses `(floor + ceiling)/2` and can flip when a held card is discarded as a kicker)
/// - `Any`: kicker count or identity can matter (The Psychic, Half Joker, Blackboard, Raised Fist,
///   Splash, Hiker, or Square Joker under The Tooth or alongside copy jokers)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KickerRule {
    None,
    ExactLen(usize),
    Any,
}

/// Whether a rule on `b` counts the cards played: an unscored one (a kicker) then changes a hand by
/// more than no longer being held (The Psychic, The Tooth, Half Joker, Square Joker)
pub(crate) fn counts_played(b: &Board) -> bool {
    b.blind.active("bl_psychic") || b.blind.active("bl_tooth") || b.has(Kind::Half) || b.has(Kind::Square)
}

/// Single engine-side classification of whether and how unscored kickers matter on `b` (active
/// non-debuffed jokers and active bosses only: `Board::has`, `BlindRules::active`).
pub(crate) fn kicker_rule(b: &Board) -> KickerRule {
    let any = b.blind.active("bl_psychic")
        || b.jokers.iter().any(|j| {
            !j.debuff
                && matches!(
                    j.kind,
                    Kind::Half | Kind::Blackboard | Kind::RaisedFist | Kind::Splash | Kind::Hiker
                )
        });
    if any {
        KickerRule::Any
    } else if b.has(Kind::Square) {
        let has_copy = b.jokers.iter().any(|j| !j.debuff && matches!(j.kind, Kind::Blueprint | Kind::Brainstorm));
        if b.blind.active("bl_tooth") || has_copy { KickerRule::Any } else { KickerRule::ExactLen(4) }
    } else {
        KickerRule::None
    }
}

/// `score` with the jokers kept as they sit (no `Outcome::joker_order`): what the hand scores
/// if the player doesn't rearrange them, the measure a joker order shown is checked against
pub fn score_jokers_as_they_sit<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], rolls: &mut R) -> Outcome {
    let info = hand::detect(played, b.rule_flags());
    match hook_takes(b, held.len()) {
        0 => score_arranged(b, played, held, info, rolls, false),
        k => pressed(b, played, held, info, rolls, false, k, false),
    }
}

/// `score_jokers_as_they_sit` on what the player sees before playing (`score_seen`): with a
/// face-down card, a pass where it does nothing (what's checked against an order shown, gap 25);
/// with none, `score_jokers_as_they_sit`
pub fn score_seen_as_they_sit<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], rolls: &mut R) -> Outcome {
    if !played.iter().chain(held).any(|c| c.face_down) {
        return score_jokers_as_they_sit(b, played, held, rolls);
    }
    score_seen(b, played, held, hand::detect(played, b.rule_flags()), rolls, false)
}

/// How many held cards the boss's press-play step discards once the played cards left the hand
/// (blind.lua `Blind:press_play`): The Hook 2, one at a time from the cards held (as many as
/// there are), unless disabled; none otherwise
pub fn hook_takes(b: &Board, held: usize) -> usize {
    if b.blind.active("bl_hook") { held.min(2) } else { 0 }
}

/// How many cards the draw after a play or a discard brings, whatever the hand holds (state_events.lua
/// `G.FUNCS.draw_from_deck_to_hand`): The Serpent's 3 once a hand was played or a discard used this
/// round (so not its first deal), unless disabled; none: the draw fills the hand to its size
/// (`refilled`)
pub fn fixed_draw(b: &Board) -> Option<usize> {
    b.blind.active("bl_serpent").then_some(3)
}

/// How many cards the draw after a play or a discard fills a hand of `held` cards to, as far as the
/// deck goes: its `size`, or `fixed_draw` more than it holds, past its size too
pub fn refilled(b: &Board, held: usize, size: usize) -> usize {
    fixed_draw(b).map_or(size, |n| held + n)
}

/// Every set of `hook_takes` held cards of `n` (indices, ascending), each as likely as the game's
/// pick; none without a press-play discard
pub fn hook_sets(b: &Board, n: usize) -> Vec<Vec<usize>> {
    hook_set_places(hook_takes(b, n), n).map(|v| v.to_vec()).collect()
}

/// One of `hook_sets` (`k` of them in it: 1 or 2)
#[derive(Clone, Copy)]
pub(crate) struct HookSet {
    places: [usize; 2],
    k: usize,
}

impl std::ops::Deref for HookSet {
    type Target = [usize];
    fn deref(&self) -> &[usize] {
        &self.places[..self.k]
    }
}

/// Every set of `k` (at most 2) of `n` held cards, in the order `hook_sets` gives them
fn hook_set_places(k: usize, n: usize) -> impl Iterator<Item = HookSet> {
    let last = move |i: usize| match k {
        0 => i..i,
        1 => i..i + 1,
        _ => i + 1..n,
    };
    (0..n).flat_map(move |i| last(i).map(move |j| HookSet { places: [i, j], k }))
}

/// Whether which held cards the press-play step takes can change the hand scored (its score,
/// money or jokers): some stay and the score reads held cards, or the discard reads the cards
pub fn hook_pick_matters(b: &Board, held: &[Card]) -> bool {
    let (n, k) = (held.len(), hook_takes(b, held.len()));
    k > 0 && ((k < n && held_read(b, held)) || discard_reads_cards(b, k))
}

/// Whether a held card can take part in scoring on `b` (`Outcome::held_used`): a Steel card's
/// own ×Mult, a joker on held cards (`HELD_INDIVIDUAL`), Blackboard looking at them all
pub fn held_read(b: &Board, held: &[Card]) -> bool {
    b.jokers.iter().any(|j| !j.debuff && (HELD_INDIVIDUAL.contains(&j.kind) || j.kind == Kind::Blackboard))
        || held.iter().any(|c| !c.debuff && c.enhancement == Some(Enhancement::Steel))
}

/// Whether what discarding `k` cards does (`Board::discard_by`) depends on which cards they are:
/// Castle's suit, Hit the Road's Jacks, Mail-In Rebate's rank (money: Bull and Bootstraps read
/// it), Faceless Joker when `k` cards reach its faces
pub(crate) fn discard_reads_cards(b: &Board, k: usize) -> bool {
    let copied = (0..b.jokers.len()).filter_map(|j| effective_joker(b, j)).any(|jk| match jk.key.as_str() {
        "j_mail" => b.mail_rank.is_some(),
        "j_faceless" => jk.extra.faces <= k as f64,
        _ => false,
    });
    copied
        || b.jokers.iter().any(|jk| {
            !jk.debuff
                && match jk.key.as_str() {
                    "j_castle" => b.castle_suit.is_some(),
                    "j_hit_the_road" => true,
                    _ => false,
                }
        })
}

/// Whether a joker on `b` scores by the discards left (one debuffed counted too): Banner, Mystic Summit
pub(crate) fn discards_left_read(b: &Board) -> bool {
    b.jokers.iter().any(|j| matches!(j.kind, Kind::Banner | Kind::MysticSummit))
}

/// Whether discarding `discarded` (`Board::discard`) can change what a hand scores: false only where
/// it surely can't, so a caller needn't make the board it leaves to find it scores the same. What it
/// changes: jokers (Castle, Hit the Road, `discard_counts`), a level (Burnt Joker, on the round's
/// first discard), the deck's size (Trading Card), the money it pays, which Bull and Bootstraps
/// read, and the discards left (`discards_left_read`). A joker is counted debuffed too
pub(crate) fn discard_moves_score(b: &Board, discarded: &[Card]) -> bool {
    if discards_left_read(b) {
        return true;
    }
    let mut reads_money = false;
    for jk in &b.jokers {
        match jk.kind {
            Kind::Castle | Kind::GreenJoker => return true,
            Kind::Bull | Kind::Bootstraps => reads_money = true,
            _ if matches!(jk.key.as_str(), "j_hit_the_road" | "j_ramen" | "j_yorick" | "j_trading") => return true,
            _ if jk.key == "j_burnt" && b.discards_used <= 0 => return true,
            _ => {}
        }
    }
    reads_money && discard_money(b, discarded) != 0.0
}

/// Whether how many cards a discard takes changes the jokers (`Board::discard_by`): Green Joker
/// (any), Ramen and Yorick (each card), Trading Card (one)
pub(crate) fn discard_counts(b: &Board) -> bool {
    b.jokers.iter().any(|jk| !jk.debuff && matches!(jk.key.as_str(), "j_green_joker" | "j_ramen" | "j_yorick" | "j_trading"))
}

/// The press-play step before `played` scores, then the score (`score_arranged`): The Hook
/// discards `hook_takes` held cards through `Board::discard_by`. Which ones is a pick
/// (`Rolls::pick`), asked only when it can change the hand (`hook_pick_matters`): otherwise the
/// first ones go, as any would do for the hand. An estimate's pick (`Pick::Average`, gap 15) scores
/// every set: its `score` and `dollars` are their average, `sure` the score of the set that
/// costs most, and the rest (jokers, `hooked`, the trace) that set's; `Pick::Best` the set that
/// costs least; a given pick (`Pick::These`) is scored as it is. The outcome counts the
/// discard's money in `dollars`, its jokers' changes in `jokers`, and names the cards in
/// `hooked` (`after_hand` moves the jokers' counters by them: Yorick's count). Not carried to the
/// board after it: a card Trading Card destroys.
#[allow(clippy::too_many_arguments)]
fn pressed<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, k: usize, as_played: bool) -> Outcome {
    pressed_core(b, &BoardMeta::of(b), played, held, info, rolls, trace, k, as_played, None, false).into_outcome()
}

/// `pressed`'s result before it's told as an `Outcome`
struct Pressed {
    res: PassResult,
    sure: f64,
    hooked: Vec<usize>,
    eaten: Vec<usize>,
}

impl Pressed {
    fn into_eval(self) -> ScoreEval {
        ScoreEval { sure: self.sure, ..self.res.into_eval() }
    }

    fn into_outcome(self) -> Outcome {
        Outcome { sure: self.sure, hooked: self.hooked, eaten: self.eaten, ..self.res.into_outcome() }
    }
}

/// Whether the press-play step's pick of `k` of `held` is asked for (`Rolls::pick`)
fn pick_asked(b: &Board, held: &[Card], k: usize) -> bool {
    k < held.len() && hook_pick_matters(b, held)
}

/// `pressed` on a board whose `meta` is known, `pick` the step's pick where it's drawn already.
/// `score_only`: what a `ScoreEval` tells is wanted, so the jokers' numbers aren't averaged (they're
/// left as one set gives them)
#[allow(clippy::too_many_arguments)]
fn pressed_core<R: Rolls + ?Sized>(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, k: usize, as_played: bool, pick: Option<Pick>, score_only: bool) -> Pressed {
    let n = held.len();
    let mut p = if !pick_asked(b, held, k) {
        let gone: Vec<usize> = (0..k).collect();
        let step = Discarded::of(b, meta, held, &gone);
        let res = press_with(&step, played, held, info, rolls, trace, &gone, as_played);
        Pressed::of(b, &step, held, res, &gone, trace)
    } else {
        match pick.unwrap_or_else(|| rolls.pick(n, k)) {
            Pick::These(gone) => {
                let step = Discarded::of(b, meta, held, &gone);
                let res = press_with(&step, played, held, info, rolls, trace, &gone, as_played);
                Pressed::of(b, &step, held, res, &gone, trace)
            }
            pick => {
                let sets = weighted_hook_sets(b, held);
                // what the discard does, made once where it can't depend on which cards go
                let shared = (!discard_reads_cards(b, k)).then(|| Discarded::of(b, meta, held, &sets[0].0));
                // each set's score, money and jokers added up by its weight as it's scored, with
                // the set that costs most (`sure`) or the one that costs least kept whole
                let (mut w, mut score, mut dollars) = (NO_SUM, NO_SUM, NO_SUM);
                let mut js = [[NO_SUM; 3]; INLINE_JOKERS];
                let mut js_past: Vec<[f64; 3]> = vec![[NO_SUM; 3]; b.jokers.len().saturating_sub(INLINE_JOKERS)];
                let mut sure = f64::NAN;
                let mut one: Option<(usize, PassResult, Option<Discarded>)> = None;
                let mut add = |weight: f64, one_score: f64, one_dollars: f64, one_js: &[JokerState]| {
                    w += weight;
                    score += one_score * weight;
                    dollars += one_dollars * weight;
                    for (sum, st) in js.iter_mut().chain(js_past.iter_mut()).zip(one_js) {
                        sum[0] += st.mult * weight;
                        sum[1] += st.x_mult * weight;
                        sum[2] += st.extra_chips * weight;
                    }
                };
                // sets that leave the same cards read score the same on one board: scored once,
                // where that pass asked for no roll (`HeldReads`)
                let reads = shared.as_ref().and_then(|_| HeldReads::of(b, played, held));
                let mut scored: Vec<(HeldLeft, f64, f64, Option<JokerStates>)> = vec![];
                for (i, (gone, weight)) in sets.iter().enumerate() {
                    let left = reads.as_ref().map(|r| r.left(gone));
                    if let Some((_, s, d, st)) = left.and_then(|l| scored.iter().find(|x| x.0 == l)) {
                        // (no better than that first one: the set kept stays)
                        add(*weight, *s, *d, st.as_deref().unwrap_or_default());
                        continue;
                    }
                    let own = shared.is_none().then(|| Discarded::of(b, meta, held, gone));
                    let step = own.as_ref().or(shared.as_ref()).expect("one of the two is made");
                    let mut watched = Asked { inner: &mut *rolls, asked: false };
                    let mut res = press_with(step, played, held, info, &mut watched, false, gone, as_played);
                    let asked = watched.asked;
                    step.tell(b, &mut res);
                    add(*weight, res.score, res.dollars, if score_only { &[] } else { &res.js });
                    if let Some(left) = left.filter(|_| !asked) {
                        scored.push((left, res.score, res.dollars, (!score_only).then(|| res.js.clone())));
                    }
                    if i == 0 || res.score < sure {
                        sure = res.score;
                    }
                    let better = one.as_ref().is_none_or(|(_, o, _)| if pick == Pick::Best { res.score > o.score } else { res.score < o.score });
                    if better {
                        one = Some((i, res, own));
                    }
                }
                let (i, res, own) = one.expect("a pick is asked for only with a set to take");
                let step = own.as_ref().or(shared.as_ref()).expect("one of the two is made");
                let gone = &sets[i].0;
                // the outcome of that set (traced when asked), with the average's score and money
                let res = if trace {
                    let mut traced = press_with(step, played, held, info, rolls, true, gone, as_played);
                    step.tell(b, &mut traced);
                    traced
                } else {
                    res
                };
                let mut p = Pressed::told(step, held, res, gone, trace);
                if pick == Pick::Average {
                    let dollars = dollars / w;
                    p.res.score = score / w;
                    p.res.money += dollars - p.res.dollars;
                    p.res.dollars = dollars;
                    // each joker's numbers too (what it grew by, Castle's suit, Hit the Road's
                    // Jacks; the same jokers in every set)
                    for (sum, st) in js.iter().chain(&js_past).zip(p.res.js.iter_mut()).filter(|_| !score_only) {
                        *st = JokerState { mult: sum[0] / w, x_mult: sum[1] / w, extra_chips: sum[2] / w };
                    }
                }
                p.sure = sure;
                p
            }
        }
    };
    // other cards held is another discard (`Outcome::held_used`): when which go reads them, or how
    // many go changes the jokers
    p.res.held_used |= hook_pick_matters(b, held) || discard_counts(b);
    p
}

/// What a sum starts from: −0, which leaves the first term as it is (`Iterator::sum`'s own start)
pub(crate) const NO_SUM: f64 = -0.0;

/// Every set of held cards the press-play step could take (`hook_sets`), those with the same
/// cards once, weighted by how many they are
pub(crate) fn weighted_hook_sets(b: &Board, held: &[Card]) -> Vec<(HookSet, f64)> {
    let sets = hook_set_places(hook_takes(b, held.len()), held.len()).map(|v| (v, 1.0));
    // no two held cards alike (most hands): no two sets are
    if !held.iter().enumerate().any(|(i, c)| held[..i].contains(c)) {
        return sets.collect();
    }
    let mut out: Vec<(HookSet, Vec<Card>, f64)> = vec![];
    for (v, _) in sets {
        let mut c: Vec<Card> = v.iter().map(|&i| held[i]).collect();
        c.sort_by(Card::order_cmp);
        match out.iter_mut().find(|s| s.1 == c) {
            Some(s) => s.2 += 1.0,
            None => out.push((v, c, 1.0)),
        }
    }
    out.into_iter().map(|(v, _, w)| (v, w)).collect()
}

/// Which of the held cards a pass reads, by place, on a board that stays the same whichever of
/// them the press-play step takes: two sets that leave the same ones (`HeldLeft`) score the same,
/// since a held card nothing reads adds no step to the pass and moves none (`Pass::held_ops`,
/// `Ops::best_order`)
#[derive(Clone)]
pub(crate) struct HeldReads {
    /// read whatever else is held: a Steel card, a Queen with Shoot the Moon, a King with Baron
    always: u64,
    /// Raised Fist: the places of each rank held, the lowest first (Stone cards in none). It reads
    /// the cards of the lowest one left, all of them: which one it goes on is told by their order
    ranks: Vec<u64>,
    /// Blackboard: the cards that aren't black; only whether one is left counts
    not_black: u64,
}

/// What a set leaves of the cards read (`HeldReads`): their places, and whether one of those that
/// aren't black is left
pub(crate) type HeldLeft = (u64, bool);

impl HeldReads {
    /// None where a pass may read more than this tells: a face-down card (the orders are chosen on
    /// what shows, `score_arranged_core_order`), a joker on held cards not named here (Reserved
    /// Parking, which rolls for each face card)
    pub(crate) fn of(b: &Board, played: &[Card], held: &[Card]) -> Option<HeldReads> {
        if held.len() > 64 || played.iter().chain(held).any(|c| c.face_down) {
            return None;
        }
        let places = |f: &dyn Fn(&Card) -> bool| held.iter().enumerate().filter(|(_, c)| f(c)).fold(0u64, |m, (i, _)| m | 1 << i);
        let mut r = HeldReads { always: places(&|c| !c.debuff && c.enhancement == Some(Enhancement::Steel)), ranks: vec![], not_black: 0 };
        for j in b.jokers.iter().filter(|j| !j.debuff) {
            match j.kind {
                Kind::ShootTheMoon => r.always |= places(&|c| card_id(c, 0) == 12),
                Kind::Baron => r.always |= places(&|c| card_id(c, 0) == 13),
                Kind::RaisedFist => {
                    let ranked = |c: &Card| c.enhancement != Some(Enhancement::Stone);
                    let mut ranks: Vec<u8> = held.iter().filter(|c| ranked(c)).map(|c| c.rank.0).collect();
                    ranks.sort_unstable();
                    ranks.dedup();
                    r.ranks = ranks.iter().map(|&x| places(&|c| ranked(c) && c.rank.0 == x)).collect();
                }
                Kind::Blackboard => {
                    let smeared = b.has(Kind::Smeared);
                    r.not_black = places(&|c| !is_black(c, smeared));
                }
                k if HELD_INDIVIDUAL.contains(&k) => return None,
                _ => {}
            }
        }
        Some(r)
    }

    /// What the set `gone` leaves of them
    fn left(&self, gone: &[usize]) -> HeldLeft {
        self.among(gone.iter().fold(u64::MAX, |m, &i| m & !(1 << i)))
    }

    /// What of them is among the cards `kept` (a bit for each place)
    pub(crate) fn among(&self, kept: u64) -> HeldLeft {
        let lowest = self.ranks.iter().map(|places| places & kept).find(|&left| left != 0).unwrap_or(0);
        (self.always & kept | lowest, self.not_black & kept != 0)
    }
}

/// A Club or a Spade as Blackboard reads the cards held (card.lua `Card:is_suit` with `flush_calc`)
pub(crate) fn is_black(c: &Card, smeared: bool) -> bool {
    is_suit(c, Suit::Clubs, false, true, smeared) || is_suit(c, Suit::Spades, false, true, smeared)
}

/// The board the press-play step's discard leaves for the hand to score on (`Board::discard_by`)
pub(crate) struct Discarded<'b> {
    pub(crate) board: std::borrow::Cow<'b, Board>,
    pub(crate) meta: BoardMeta,
    pub(crate) money: f64,
    pub(crate) eaten: Vec<usize>,
}

impl<'b> Discarded<'b> {
    /// The Hook's discard of `gone` (indices into `held`); `meta`: `b`'s
    pub(crate) fn of(b: &'b Board, meta: &BoardMeta, held: &[Card], gone: &[usize]) -> Discarded<'b> {
        if !discard_reads_cards(b, gone.len()) && !discard_counts(b) {
            return Discarded { board: std::borrow::Cow::Borrowed(b), meta: *meta, money: 0.0, eaten: vec![] };
        }
        let mut after = b.clone();
        let out: Vec<Card> = gone.iter().map(|&i| held[i]).collect();
        let (money, eaten) = after.discard_eating(&out, true);
        // (what a joker is and where it sits, all `BoardMeta` reads, changes only by one eaten)
        let meta = if eaten.is_empty() { *meta } else { BoardMeta::of(&after) };
        Discarded { board: std::borrow::Cow::Owned(after), meta, money, eaten }
    }

    /// The hand scored on this board told of `b`, the board before the discard: its money added,
    /// a joker eaten back in its place with its state as it was
    fn tell(&self, b: &Board, res: &mut PassResult) {
        res.dollars += self.money;
        if !self.eaten.is_empty() {
            let left = std::mem::replace(&mut res.js, JokerStates::from_board(b));
            let mut left = left.iter().copied();
            for (_, st) in res.js.iter_mut().enumerate().filter(|(k, _)| !self.eaten.contains(k)) {
                *st = left.next().unwrap_or_default();
            }
        }
    }
}

impl Pressed {
    /// The hand `press_with` scored after `step`'s discard of `gone`
    fn of(b: &Board, step: &Discarded, held: &[Card], mut res: PassResult, gone: &[usize], trace: bool) -> Pressed {
        step.tell(b, &mut res);
        Pressed::told(step, held, res, gone, trace)
    }

    /// `of`, with the pass told of the board before the discard already (`Discarded::tell`)
    fn told(step: &Discarded, held: &[Card], mut res: PassResult, gone: &[usize], trace: bool) -> Pressed {
        // the order to hold the cards in, as indices into every held card (the ones gone last)
        if let Some(ord) = res.held_order.take() {
            let kept: Vec<usize> = (0..held.len()).filter(|i| !gone.contains(i)).collect();
            res.held_order = Some(ord.iter().map(|&i| kept[i]).chain(gone.iter().copied()).collect());
        }
        if trace && !gone.is_empty() {
            let labels: Vec<String> = gone.iter().map(|&i| held[i].label()).collect();
            res.trace.insert(0, Step { source: format!("The Hook discards {}", labels.join(" ")), chips: 0.0, mult: 0.0 });
        }
        Pressed { sure: res.score, res, hooked: gone.to_vec(), eaten: step.eaten.clone() }
    }
}

/// The hand scored with what the discard of `gone` (indices into `held`) leaves, on the board it
/// leaves (`step`)
#[allow(clippy::too_many_arguments)]
fn press_with<R: Rolls + ?Sized>(step: &Discarded, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, gone: &[usize], as_played: bool) -> PassResult {
    let mut rest_buf = [Card::new(crate::model::Rank(2), Suit::Spades); 16];
    let rest_vec;
    let rest: &[Card] = if held.len() <= 16 {
        let mut len = 0usize;
        for (_, &c) in held.iter().enumerate().filter(|(i, _)| !gone.contains(i)) {
            rest_buf[len] = c;
            len += 1;
        }
        &rest_buf[..len]
    } else {
        rest_vec = held.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, &c)| c).collect::<Vec<_>>();
        &rest_vec
    };
    if as_played {
        pass_with_order(&step.board, &step.meta, &IDENTITY_JORDER, false, played, rest, info, rolls, trace, false, false)
    } else {
        score_arranged_core(&step.board, &step.meta, played, rest, info, rolls, trace)
    }
}

/// Scores `played` (in play order) with `held` staying in hand (in hand order), as the game
/// scores a hand that was played in that arrangement, after the press-play step (`pressed`):
/// for checking against real scores.
pub fn score_as_played<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], rolls: &mut R, trace: bool) -> Outcome {
    let info = hand::detect(played, b.rule_flags());
    match hook_takes(b, held.len()) {
        0 => pass(b, played, held, info, rolls, trace, false),
        k => pressed(b, played, held, info, rolls, trace, k, true),
    }
}

/// `score` with the hand already detected (`hand::detect(played, b.rule_flags())`).
pub fn score_detected<R: Rolls + ?Sized>(
    b: &Board,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> Outcome {
    let meta = BoardMeta::of(b);
    score_detected_with_meta(b, &meta, played, held, info, rolls, trace)
}

/// The hand once The Hook took each of `sets` of the cards held (`score_detected` with `Given` it), every
/// roll failing: the jokers' order is set before Play (`hand_joker_order`), the same whichever set goes
pub(crate) fn score_each_set(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, sets: &[Vec<usize>]) -> Vec<Outcome> {
    let given = |gone: &Vec<usize>| Given(gone.clone());
    if !meta.has_copy || b.jokers.len() > INLINE_JOKERS || hook_takes(b, held.len()) == 0 {
        return sets.iter().map(|gone| score_detected_with_meta(b, meta, played, held, info, &mut given(gone), false)).collect();
    }
    let order = hand_joker_order(b, meta, played, held, info);
    sets.iter().map(|gone| score_pressed_on(b, order.as_deref(), played, held, info, &mut given(gone))).collect()
}

/// The hand pressed under The Hook with the jokers in `order` (none: as they sit), told by the row's places
fn score_pressed_on<R: Rolls + ?Sized>(b: &Board, order: Option<&[usize]>, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R) -> Outcome {
    let k = hook_takes(b, held.len());
    match order {
        None => pressed(b, played, held, info, rolls, false, k, false),
        Some(order) => Outcome { joker_order: Some(order.to_vec()), ..back_to_row(pressed(&in_joker_order(b, order), played, held, info, rolls, false, k, false), order) },
    }
}

fn score_detected_with_meta<R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> Outcome {
    let hook = hook_takes(b, held.len());
    // Fast path: no copy joker and no Hook press-play discard → stay monomorphized over `R`
    // (avoids `&dyn Fn` and `&mut dyn Rolls` virtual calls).
    if !meta.has_copy && hook == 0 {
        return score_arranged_core::<PassResult, _>(b, meta, played, held, info, rolls, trace).into_outcome();
    }
    if !meta.has_copy {
        return pressed(b, played, held, info, rolls, trace, hook, false);
    }
    if hook == 0 && b.jokers.len() <= INLINE_JOKERS {
        let (res, jo) = score_arranged_jokers::<PassResult, _>(b, meta, played, held, info, rolls, trace, true);
        let mut o = res.into_outcome();
        o.joker_order = jo;
        return o;
    }
    // under The Hook, the order chosen on what the player sees before pressing Play
    // (`hand_joker_order`: the hand without its discard, a face-down card doing nothing), then
    // the hand pressed in it
    if hook > 0 && b.jokers.len() <= INLINE_JOKERS {
        let (order, p) = pressed_in_order(b, meta, played, held, info, rolls, trace, hook, false);
        let o = p.into_outcome();
        return match order {
            None => o,
            Some(order) => Outcome { joker_order: Some(order.clone()), ..back_to_row(o, &order) },
        };
    }
    let seen = |bb: &Board, r: &mut dyn Rolls, t: bool| score_seen(bb, played, held, info, r, t);
    let face_down = played.iter().chain(held).any(|c| c.face_down);
    let seen: Option<&HandPass> = (hook > 0 || face_down).then_some(&seen);
    jokers_arranged(b, rolls, trace, &|bb, r, t| match hook_takes(bb, held.len()) {
        0 => score_arranged(bb, played, held, info, r, t),
        k => pressed(bb, played, held, info, r, t, k, false),
    }, seen, hook > 0)
}

/// The hand under the press-play step on a board with a copy joker (at most `INLINE_JOKERS`
/// jokers): the order set before Play (`hand_joker_order`), and the hand pressed in it, its jokers
/// by their places in that order (`score_only`: `pressed_core`)
#[allow(clippy::too_many_arguments)]
fn pressed_in_order<R: Rolls + ?Sized>(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, k: usize, score_only: bool) -> (Option<Vec<usize>>, Pressed) {
    let (order, floor) = hand_joker_order_floor(b, meta, played, held, info);
    let set = order.as_ref().map(|order| in_joker_order(b, order));
    let (on, on_meta) = set.as_ref().map_or((b, *meta), |set| (set, BoardMeta::of(set)));
    // the gate's pass on that order is this one where it asked for no roll and the step's
    // pick, drawn here first as the hand pressed draws it, is averaged as the gate's
    let mut pick = None;
    let floor = floor.filter(|_| !trace && (!pick_asked(on, held, k) || *pick.insert(rolls.pick(held.len(), k)) == Pick::Average));
    let p = floor.unwrap_or_else(|| pressed_core(on, &on_meta, played, held, info, rolls, trace, k, false, pick, score_only));
    (order, p)
}

/// Zero-allocation fast scoring path returning only the scalar fields needed by simulation search
/// (`best_play_among`, `mean_score`, `play_reach`, `burn_scores`).
/// Uses the exact same `score_arranged_core` / `score_detected_with_meta` rules as `score_detected`.
/// `meta` is taken as `b`'s own on every path (`BoardMeta::of`): one made on another board holds only
/// where that board has the same jokers, debuffs and places.
pub(crate) fn score_eval_with_meta<R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
) -> ScoreEval {
    let hook = hook_takes(b, held.len());
    if !meta.has_copy && hook == 0 {
        return score_arranged_core(b, meta, played, held, info, rolls, false);
    }
    if hook == 0 && b.jokers.len() <= INLINE_JOKERS {
        return score_arranged_jokers(b, meta, played, held, info, rolls, false, false).0;
    }
    if b.jokers.len() <= INLINE_JOKERS {
        return if meta.has_copy {
            pressed_in_order(b, meta, played, held, info, rolls, false, hook, true).1.into_eval()
        } else {
            pressed_core(b, meta, played, held, info, rolls, false, hook, false, None, true).into_eval()
        };
    }
    let o = score_detected_with_meta(b, meta, played, held, info, rolls, false);
    ScoreEval {
        hand: o.hand,
        score: o.score,
        sure: o.sure,
        unbalanced: o.unbalanced,
        held_used: o.held_used,
    }
}

/// The cards' part of a hand as some of the moves run it (`score_arranged_jokers`)
struct CardsPart<'a> {
    /// which moves (`CopyMove::cards`)
    cards: usize,
    /// the state after it, every roll failing, and whether it asked for one; none where it
    /// proposes a card order, checked as played on each move (`score_arranged_core_order`)
    floor: Option<PreMain<'a>>,
    asked: bool,
    /// the same with every roll succeeding, once wanted
    ceiling: Option<Option<PreMain<'a>>>,
}

impl<'a> CardsPart<'a> {
    fn of(b: &'a Board, mv: &CopyMove, played: &'a [Card], held: &'a [Card], info: HandInfo) -> CardsPart<'a> {
        let mut p = Probe { asked: false };
        let floor = exact_cards(b, mv, played, held, info, &mut p);
        CardsPart { cards: mv.cards, floor, asked: p.asked, ceiling: None }
    }
}

/// The state after the cards' part of a hand on `mv`'s joker order; none where it proposes a card
/// order or the blind blocks the hand
fn exact_cards<'a>(b: &'a Board, mv: &CopyMove, played: &'a [Card], held: &'a [Card], info: HandInfo, rolls: &mut dyn Rolls) -> Option<PreMain<'a>> {
    match pass_pre_main(b, &mv.meta, &mv.order, true, played, held, info, rolls, true, false) {
        PreMainStep::Ready(pre) if pre.proposed == (None, None) => Some(pre),
        _ => None,
    }
}

/// The best of the moves scored so far (`score_arranged_jokers`), by its measure `m`
struct BestMove<'p> {
    m: f64,
    mv: &'p CopyMove,
    asked: bool,
    hand: MoveHand,
}

/// A hand scored on a move: from its cards' part on, or whole
enum MoveHand {
    Main(MainOut),
    Whole(Box<PassResult>),
}

/// Zero-clone copy-joker arrangement search for boards with `<= INLINE_JOKERS` jokers and no Hook
/// press-play discard. Evaluates the exact same `copy_arrangements` in the exact same order as
/// `jokers_arranged`, using an inline `[u8; 16]` joker permutation instead of cloning `Board` /
/// `back_to_row`, and reusing one post-card-phase state (`PreMain`) for all the orders, the row's
/// included, whose pre-Main joker sequence (`same_pre_main`) is identical.
#[allow(clippy::too_many_arguments)]
fn score_arranged_jokers<T: HandTold, R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
    need_joker_order: bool,
) -> (T, Option<Vec<usize>>) {
    let plan = CopyPlan::of(b, meta);
    if plan.moves.is_empty() {
        return (score_arranged_core(b, meta, played, held, info, rolls, trace), None);
    }
    let n = b.jokers.len();
    let has_face_down = played.iter().chain(held).any(|c| c.face_down);

    // Fast path when no card is face down and the base pass has exact card maps (`proposed ==
    // (None, None)`): keep `pre_unlucky` (and lazily `pre_lucky`) so Main-only alternatives skip
    // the entire card phase with zero clones or heap allocations.
    if !has_face_down {
        let mut pre_probe = Probe { asked: false };
        let pre_step = pass_pre_main(b, meta, &IDENTITY_JORDER, false, played, held, info, &mut pre_probe, true, false);
        let pre_unlucky_asked = pre_probe.asked;
        match pre_step {
            PreMainStep::Debuffed(debuffed) => {
                // Blind blocked this hand: score is 0 for every joker order, so row always wins.
                let res = if !pre_unlucky_asked && !trace {
                    T::whole(debuffed)
                } else {
                    score_arranged_core(b, meta, played, held, info, rolls, trace)
                };
                return (res, None);
            }
            PreMainStep::Ready(pre_unlucky) if pre_unlucky.proposed == (None, None) => {
                let mut base_probe = Probe { asked: pre_unlucky_asked };
                let floor_main = pre_unlucky.run_main(meta, &IDENTITY_JORDER, false, &mut base_probe);
                let base_asked = base_probe.asked;
                let floor_score = floor_main.score;
                let floor_dollars = floor_main.earned;

                // Lazily captured Lucky pre-Main snapshot when `pre_unlucky_asked` is true (e.g.
                // Lucky card, Space, Bloodstone, Business, Reserved Parking).
                let mut pre_lucky_opt: Option<Option<PreMain<'_>>> = None;
                let base_measure = if base_asked {
                    let ceil_score = if !pre_unlucky_asked {
                        pre_unlucky.run_main(meta, &IDENTITY_JORDER, false, &mut Lucky).score
                    } else {
                        match pass_pre_main(b, meta, &IDENTITY_JORDER, false, played, held, info, &mut Lucky, true, false) {
                            PreMainStep::Ready(pl) if pl.proposed == (None, None) => {
                                let sc = pl.run_main(meta, &IDENTITY_JORDER, false, &mut Lucky).score;
                                pre_lucky_opt = Some(Some(pl));
                                sc
                            }
                            _ => {
                                pre_lucky_opt = Some(None);
                                score_arranged_core_order::<ScoreEval, _>(b, meta, &IDENTITY_JORDER, false, played, held, info, &mut Lucky, false).score
                            }
                        }
                    };
                    (floor_score + ceil_score) / 2.0
                } else {
                    floor_score
                };

                // The cards' part once for each way the moves run it (`CopyMove::cards`): the row's
                // above, another's when its first move is scored
                let mut others: Vec<CardsPart> = Vec::new();
                let mut best: Option<BestMove> = None;
                for mv in &plan.moves {
                    let (pre, pre_asked, ceiling) = if mv.cards == ROW_CARDS {
                        (Some(&pre_unlucky), pre_unlucky_asked, &mut pre_lucky_opt)
                    } else {
                        let at = others.iter().position(|x| x.cards == mv.cards).unwrap_or_else(|| {
                            others.push(CardsPart::of(b, mv, played, held, info));
                            others.len() - 1
                        });
                        let part = &mut others[at];
                        (part.floor.as_ref(), part.asked, &mut part.ceiling)
                    };
                    let whole = |r: &mut dyn Rolls| score_arranged_core_order::<PassResult, _>(b, &mv.meta, &mv.order, true, played, held, info, r, false);
                    let mut p = Probe { asked: false };
                    let (score, dollars, same_js, hand) = match pre {
                        Some(pre) => {
                            p.asked = pre_asked;
                            let out = pre.run_main(&mv.meta, &mv.order, true, &mut p);
                            // (Main never changes `js`)
                            (out.score, out.earned, mv.cards == ROW_CARDS || pre.js == pre_unlucky.js, MoveHand::Main(out))
                        }
                        None => {
                            let o = whole(&mut p);
                            (o.score, o.dollars, o.js == pre_unlucky.js, MoveHand::Whole(Box::new(o)))
                        }
                    };
                    if !order_keeps((score, dollars), (floor_score, floor_dollars), same_js) {
                        continue;
                    }
                    let m = if !p.asked {
                        score
                    } else {
                        let ceil = match pre {
                            Some(pre) if !pre_asked => pre.run_main(&mv.meta, &mv.order, true, &mut Lucky).score,
                            Some(_) => match ceiling.get_or_insert_with(|| exact_cards(b, mv, played, held, info, &mut Lucky)) {
                                Some(lucky) => lucky.run_main(&mv.meta, &mv.order, true, &mut Lucky).score,
                                None => whole(&mut Lucky).score,
                            },
                            None => whole(&mut Lucky).score,
                        };
                        (score + ceil) / 2.0
                    };
                    if order_beats(m, best.as_ref().map_or(base_measure, |x| x.m)) {
                        best = Some(BestMove { m, mv, asked: p.asked, hand });
                    }
                }

                let Some(BestMove { mv, asked, hand, .. }) = best else {
                    let res = if !base_asked && !trace {
                        T::main(pre_unlucky, floor_main)
                    } else if !pre_unlucky_asked && !trace {
                        let out = pre_unlucky.run_main(meta, &IDENTITY_JORDER, false, rolls);
                        T::main(pre_unlucky, out)
                    } else {
                        score_arranged_core(b, meta, played, held, info, rolls, trace)
                    };
                    return (res, None);
                };
                // the cards' part it was scored on, and whether that asked for a roll
                let part = if mv.cards == ROW_CARDS {
                    Some((pre_unlucky, pre_unlucky_asked))
                } else {
                    others.into_iter().find(|x| x.cards == mv.cards).and_then(|x| Some((x.floor?, x.asked)))
                };
                let res = match (hand, part) {
                    (MoveHand::Main(out), Some((pre, _))) if !asked && !trace => T::main(pre, out),
                    (MoveHand::Main(_), Some((pre, false))) if !trace => {
                        let out = pre.run_main(&mv.meta, &mv.order, true, rolls);
                        T::main(pre, out)
                    }
                    (MoveHand::Whole(o), _) if !asked && !trace => T::whole(*o),
                    _ => score_arranged_core_order(b, &mv.meta, &mv.order, true, played, held, info, rolls, trace),
                };
                let jo = need_joker_order.then(|| mv.order[..n].iter().map(|&x| x as usize).collect());
                return (res, jo);
            }
            PreMainStep::Ready(_) => {}
        }
    }

    // General zero-clone inline path (face-down cards or non-exact card-arrangement proposal):
    // still avoids `Board::clone()` and `back_to_row` by evaluating every alternative with `jorder`.
    // Each order measured on what the player sees (`copy_order`'s `seen`: with a face-down card,
    // a pass where it does nothing, `seen_core_order`), the one kept then scored on the real
    // cards (a measuring pass stands in for it only with none face down)
    #[allow(clippy::too_many_arguments)]
    fn measure_order<R: Rolls + ?Sized>(face_down: bool, b: &Board, m: &BoardMeta, o: &[u8; INLINE_JOKERS], permuted: bool, played: &[Card], held: &[Card], info: HandInfo, r: &mut R) -> PassResult {
        if face_down {
            seen_core_order(b, m, o, permuted, played, held, info, r, false)
        } else {
            score_arranged_core_order(b, m, o, permuted, played, held, info, r, false)
        }
    }
    let measure = |m: &BoardMeta, o: &[u8; INLINE_JOKERS], permuted: bool, lucky: bool, p: &mut Probe| {
        if lucky {
            measure_order(has_face_down, b, m, o, permuted, played, held, info, &mut Lucky)
        } else {
            measure_order(has_face_down, b, m, o, permuted, played, held, info, p)
        }
    };
    let mut base_probe = Probe { asked: false };
    let floor = measure(meta, &IDENTITY_JORDER, false, false, &mut base_probe);
    let base_asked = base_probe.asked;
    let base_measure = if base_asked { (floor.score + measure(meta, &IDENTITY_JORDER, false, true, &mut Probe { asked: false }).score) / 2.0 } else { floor.score };
    let mut best: Option<(f64, [u8; INLINE_JOKERS], BoardMeta, bool, PassResult)> = None;
    for &CopyMove { order, meta: alt_meta, .. } in &plan.moves {
        let mut p = Probe { asked: false };
        let o = measure(&alt_meta, &order, true, false, &mut p);
        let bar = best.as_ref().map_or(base_measure, |x| x.0);
        if order_keeps((o.score, o.dollars), (floor.score, floor.dollars), o.js == floor.js) {
            let m = if p.asked { (o.score + measure(&alt_meta, &order, true, true, &mut Probe { asked: false }).score) / 2.0 } else { o.score };
            if order_beats(m, bar) {
                best = Some((m, order, alt_meta, p.asked, o));
            }
        }
    }
    match best {
        None => {
            let res = if !base_asked && !trace && !has_face_down {
                T::whole(floor)
            } else {
                score_arranged_core(b, meta, played, held, info, rolls, trace)
            };
            (res, None)
        }
        Some((_, order, win_meta, asked, win_res)) => {
            let res = if !asked && !trace && !has_face_down {
                T::whole(win_res)
            } else {
                score_arranged_core_order(b, &win_meta, &order, true, played, held, info, rolls, trace)
            };
            let jo = need_joker_order.then(|| order[..n].iter().map(|&x| x as usize).collect());
            (res, jo)
        }
    }
}

/// `o` (`score` of `played` with every roll failing, `held` kept) told in the one order a player
/// can hold the cards in before pressing Play, whichever of them the press-play step then takes
/// (The Hook, gap 15): `score` arranges the cards left anew for each set it could take, and its
/// `held_order` is one set's. Here `held_order` is one order for every set, `score` and `sure` what
/// the hand scores in it as played: the first to score as much as `o` of the order given, the whole
/// hand's own (nothing taken) and each set's; else the best of them, one card moved at a time
/// while that scores more (Raised Fist goes on another card as cards go, so the order may have to
/// suit several sets at once). The higher average is better, then the higher `sure`. `o` as it is
/// where which cards go can't change the hand, or with a card face down (an order chosen here
/// would read it, gap 25).
pub fn held_for_every_set(b: &Board, played: &[Card], held: &[Card], o: Outcome) -> Outcome {
    let k = hook_takes(b, held.len());
    if !pick_asked(b, held, k) || played.iter().chain(held).any(|c| c.face_down) {
        return o;
    }
    let set = o.joker_order.as_ref().map(|order| in_joker_order(b, order));
    let b = set.as_ref().unwrap_or(b);
    let play = in_order(&o.played_order, played);
    let info = hand::detect(&play, b.rule_flags());
    let as_played = |order: Vec<usize>| {
        let cards: Vec<Card> = order.iter().map(|&i| held[i]).collect();
        let x = score_as_played(b, &play, &cards, &mut Unlucky, false);
        (order, x.score, x.sure)
    };
    let more = |x: f64, y: f64| x > y * (1.0 + 1e-9);
    type Told = (Vec<usize>, f64, f64);
    let better = |x: &Told, y: &Told| more(x.1, y.1) || (!more(y.1, x.1) && more(x.2, y.2));
    let as_good = |x: &Told| !more(o.score, x.1) && !more(o.sure, x.2);
    let given: Vec<usize> = (0..held.len()).collect();
    let tell = |x: Told| Outcome { held_order: (x.0 != given).then_some(x.0), score: x.1, sure: x.2, ..o.clone() };
    let mut best = as_played(given.clone());
    if as_good(&best) {
        return tell(best);
    }
    let whole = std::iter::once_with(|| score_arranged(b, &play, held, info, &mut Unlucky, false).held_order);
    let sets = weighted_hook_sets(b, held);
    let each = sets.iter().map(|(gone, _)| score_detected(b, &play, held, info, &mut Given(gone.to_vec()), false).held_order);
    for order in whole.chain(each).flatten() {
        let x = as_played(order);
        if as_good(&x) {
            return tell(x);
        }
        if better(&x, &best) {
            best = x;
        }
    }
    // the best single move at a time, until none is better
    loop {
        let mut next: Option<Told> = None;
        for from in 0..held.len() {
            for to in (0..held.len()).filter(|&to| to != from) {
                let mut order = best.0.clone();
                let card = order.remove(from);
                order.insert(to, card);
                let x = as_played(order);
                if better(&x, next.as_ref().unwrap_or(&best)) {
                    next = Some(x);
                }
            }
        }
        match next {
            Some(x) => best = x,
            None => return tell(best),
        }
        if as_good(&best) {
            return tell(best);
        }
    }
}

/// `score_detected` with no press-play step: the cards arranged, then scored
fn score_arranged<R: Rolls + ?Sized>(
    b: &Board,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> Outcome {
    let meta = BoardMeta::of(b);
    score_arranged_core::<PassResult, _>(b, &meta, played, held, info, rolls, trace).into_outcome()
}

/// `score_eval_with_meta` with the jokers as they sit, no move of a copy joker tried and no press-play step
pub(crate) fn score_sitting<R: Rolls + ?Sized>(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R) -> ScoreEval {
    score_arranged_core(b, meta, played, held, info, rolls, false)
}

fn score_arranged_core<T: HandTold, R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> T {
    score_arranged_core_order(b, meta, &IDENTITY_JORDER, false, played, held, info, rolls, trace)
}

#[allow(clippy::too_many_arguments)]
fn score_arranged_core_order<T: HandTold, R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
) -> T {
    // With a face-down card in hand the order is chosen and checked wholly on passes where it
    // does nothing (`Pass::mask_down`), every roll failing: any pass on the real cards, even
    // the one asking whether to check, would read what it is (gap 25). The order kept is then
    // scored on the real cards with the real rolls.
    if played.iter().chain(held).any(|c| c.face_down) {
        // nothing to arrange (no part with two face-up cards: the scoring ones played, the
        // held): the real cards as given, in one pass
        let played_up = info.scoring_iter().filter(|&i| !played[i].face_down).count();
        if played_up < 2 && held.iter().filter(|c| !c.face_down).count() < 2 {
            return T::whole(pass_with_order(b, meta, jorder, permuted, played, held, info, rolls, trace, false, false));
        }
        let mut base = pass_with_order(b, meta, jorder, permuted, played, held, info, &mut Unlucky, false, true, true);
        let (pp, ph) = std::mem::take(&mut base.proposed);
        let (fp, fh) = (base.played_order.clone(), base.held_order.clone());
        // none kept: as the masked pass arranged it where its maps are exact
        let (p, h) = kept_order(b, meta, jorder, permuted, played, held, &base, pp, ph, &fp, &fh, true, false).map_or((fp, fh), |(_, p, h)| (p, h));
        let info = p.is_none().then_some(info);
        return T::whole(in_order_scored(b, meta, jorder, permuted, played, held, p, h, None, info, rolls, trace));
    }
    // The order given (each part arranged where its cards' maps are exact), noting whether
    // any roll was asked for
    let mut watched = Asked { inner: rolls, asked: false };
    let mut given = match make_pass(b, meta, jorder, permuted, played, held, info, &mut watched, trace, true, false).run_told() {
        Ok(told) => return told,
        Err(given) => given,
    };
    let asked = watched.asked;
    let proposed = std::mem::take(&mut given.proposed);
    // The rest is checked as played: the order is chosen before any roll, as a player
    // arranges, so on passes with every roll failing (the one just made when it asked for none)
    let mut base = if asked {
        pass_with_order(b, meta, jorder, permuted, played, held, hand::detect(played, meta.flags), &mut Unlucky, false, true, false)
    } else {
        PassResult { trace: vec![], ..given.clone() }
    };
    let (pp, ph) = if asked { std::mem::take(&mut base.proposed) } else { proposed };
    let (fp, fh) = (base.played_order.clone(), base.held_order.clone());
    match kept_order(b, meta, jorder, permuted, played, held, &base, pp, ph, &fp, &fh, false, false) {
        // none kept: the order given, arranged where the maps are exact
        None => T::whole(given),
        // the order chosen, with the real rolls (the same pass when no roll is asked for)
        Some((o, p, h)) => T::whole(in_order_scored(b, meta, jorder, permuted, played, held, p, h, (!(asked || trace)).then_some(o), None, rolls, trace)),
    }
}

type Order = Option<Vec<usize>>;

/// `cards` in `order` (as they are with none).
fn in_order(order: &Order, cards: &[Card]) -> Vec<Card> {
    order.as_ref().map_or(cards.to_vec(), |o| o.iter().map(|&i| cards[i]).collect())
}

/// Of the proposal (`pp`, `ph`) and each half of it alone (the other part as `base` arranges it
/// anyway: `fp`, `fh`), the order that scores the whole hand most on a pass with every roll
/// failing (`mask_down`: one where a face-down card does nothing; `seen`: on the hand the
/// face-up played cards make, `seen_hand`), if any scores more than `base` with no less money
/// and the jokers left the same (what a hand earns or grows isn't traded for points here); with
/// that pass.
#[allow(clippy::too_many_arguments)]
fn kept_order(
    b: &Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &[Card],
    held: &[Card],
    base: &PassResult,
    pp: Order,
    ph: Order,
    fp: &Order,
    fh: &Order,
    mask_down: bool,
    seen: bool,
) -> Option<(PassResult, Order, Order)> {
    let mut tries = vec![];
    if pp.is_some() || ph.is_some() {
        tries.push((pp.clone(), ph.clone()));
    }
    if pp.is_some() && ph.is_some() {
        tries.push((pp, None));
        tries.push((None, ph));
    }
    let mut best: Option<(PassResult, Order, Order)> = None;
    for (p, h) in tries {
        let (p, h) = (p.or_else(|| fp.clone()), h.or_else(|| fh.clone()));
        let (pl, hl) = (in_order(&p, played), in_order(&h, held));
        // (`seen`: on the hand the face-up played cards make, as `base` was: `seen_core_order`)
        let info = hand::detect(&pl, meta.flags);
        let info = if seen { seen_hand(&pl, meta.flags, info) } else { info };
        let o = pass_with_order(b, meta, jorder, permuted, &pl, &hl, info, &mut Unlucky, false, false, mask_down);
        let bar = best.as_ref().map_or(base.score, |x| x.0.score);
        if o.score > bar * (1.0 + 1e-9) && o.dollars >= base.dollars && o.js == base.js {
            best = Some((o, p, h));
        }
    }
    best
}

/// The hand scored in the order chosen (`p`, `h`): `scored` when that pass already is the one
/// (no roll asked for, no trace, no card face down), else a pass on the real cards with `rolls`
/// (on `info`, the hand detected, when given: the played cards as they are).
#[allow(clippy::too_many_arguments)]
fn in_order_scored<R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &[Card],
    held: &[Card],
    p: Order,
    h: Order,
    scored: Option<PassResult>,
    info: Option<HandInfo>,
    rolls: &mut R,
    trace: bool,
) -> PassResult {
    let (pl, hl) = (in_order(&p, played), in_order(&h, held));
    let mut o = scored.unwrap_or_else(|| {
        pass_with_order(b, meta, jorder, permuted, &pl, &hl, info.unwrap_or_else(|| hand::detect(&pl, meta.flags)), rolls, trace, false, false)
    });
    if let Some(p) = &p {
        o.scoring_remapped = Some(o.info.scoring_iter().map(|k| p[k]).collect());
    }
    o.played_order = p;
    o.held_order = h;
    o
}

/// Rolls that note whether any was asked for.
struct Asked<'r, R: Rolls + ?Sized> {
    inner: &'r mut R,
    asked: bool,
}

impl<R: Rolls + ?Sized> Rolls for Asked<'_, R> {
    fn chance(&mut self, p: f64) -> bool {
        self.asked = true;
        self.inner.chance(p)
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        self.asked = true;
        self.inner.range(min, max)
    }
    fn unit(&mut self) -> f64 {
        self.asked = true;
        self.inner.unit()
    }
    /// an average is exact, not a roll drawn (gap 15)
    fn pick(&mut self, n: usize, k: usize) -> Pick {
        let p = self.inner.pick(n, k);
        self.asked |= p != Pick::Average;
        p
    }
}

fn pass<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, arrange: bool) -> Outcome {
    let meta = BoardMeta::of(b);
    pass_with_order(b, &meta, &IDENTITY_JORDER, false, played, held, info, rolls, trace, arrange, false).into_outcome()
}

/// `pass`, with each face-down card doing nothing when `mask_down` (`Pass::mask_down`), using an
/// inline joker permutation `jorder` when `permuted` is true.
#[allow(clippy::too_many_arguments)]
fn pass_with_order<R: Rolls + ?Sized>(
    b: &Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &[Card],
    held: &[Card],
    info: HandInfo,
    rolls: &mut R,
    trace: bool,
    arrange: bool,
    mask_down: bool,
) -> PassResult {
    make_pass(b, meta, jorder, permuted, played, held, info, rolls, trace, arrange, mask_down).run()
}

enum PreMainStep<'a> {
    Ready(PreMain<'a>),
    Debuffed(PassResult),
}

/// Runs only the pre-Main portion of a pass (through held cards), returning `Debuffed` when
/// the blind blocks the hand or `Ready(PreMain)` ready for `PreMain::run_main`.
#[allow(clippy::too_many_arguments)]
fn pass_pre_main<'a, R: Rolls + ?Sized>(
    b: &'a Board,
    meta: &BoardMeta,
    jorder: &[u8; INLINE_JOKERS],
    permuted: bool,
    played: &'a [Card],
    held: &'a [Card],
    info: HandInfo,
    rolls: &mut R,
    arrange: bool,
    mask_down: bool,
) -> PreMainStep<'a> {
    make_pass(b, meta, jorder, permuted, played, held, info, rolls, false, arrange, mask_down).run_pre_main()
}

// (`always`, here and on `run_cards_phase`: left to the compiler, the callers the copy moves and The
// Hook added kept both out of line, and a long row without a copy joker ran slower, H94)
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn make_pass<'a, 'r, R: Rolls + ?Sized>(
    b: &'a Board,
    meta: &'r BoardMeta,
    jorder: &'r [u8; INLINE_JOKERS],
    permuted: bool,
    played: &'a [Card],
    held: &'a [Card],
    info: HandInfo,
    rolls: &'r mut R,
    trace: bool,
    arrange: bool,
    mask_down: bool,
) -> Pass<'a, 'r, R> {
    let mut level = b.levels[info.hand as usize];
    level.played += 1;
    level.played_this_round += 1;
    Pass {
        b,
        rolls,
        meta,
        jorder,
        permuted,
        played: std::borrow::Cow::Borrowed(played),
        held,
        info,
        js: JokerStates::from_board(b),
        // ease_hands_played(-1) runs before evaluate_play
        hands_left: b.hands_left - 1,
        dollars: b.dollars,
        earned: 0.0,
        lucky_trigger: false,
        blind_triggered: false,
        level,
        trace: trace.then(Vec::new),
        held_used: false,
        lowest: None,
        arrange,
        played_order: None,
        held_order: None,
        in_cards: false,
        card_rolls: false,
        reads_place: false,
        proposed: (None, None),
        mask_down,
    }
}

impl<'a, R: Rolls + ?Sized> Pass<'a, '_, R> {
    /// Records a trace step; `source` only runs when tracing.
    fn rec(&mut self, source: impl FnOnce(&Self) -> String, chips: f64, mult: f64) {
        if self.trace.is_some() {
            let s = source(self);
            if let Some(t) = &mut self.trace {
                t.push(Step { source: s, chips, mult });
            }
        }
    }

    /// The played cards' steps, worked out in the order of `info.scoring`.
    fn played_ops(&mut self, ops: &mut Ops) {
        for ci in self.info.scoring_iter() {
            if !self.shows(&self.played[ci]) {
                // nothing, as the player arranging sees it
            } else if self.played[ci].debuff {
                self.blind_triggered = true;
            } else {
                let mut reps = 1u32;
                if self.played[ci].seal == Some(Seal::Red) {
                    reps += 1;
                }
                for j in self.asked_mask(self.meta.play_rep_mask) {
                    if let Some(e) = self.calc(j, Ctx::PlayRepetition(ci), 0) {
                        self.answered_bit(self.meta.play_rep_mask, j);
                        reps += e.reps;
                    }
                }
                for r in 0..reps {
                    self.played_card_ops(ci, r > 0, ops);
                }
            }
            ops.ends.push(ops.ops.len());
        }
    }

    /// The held cards' steps, worked out in the order of `held`.
    fn held_ops(&mut self, ops: &mut Ops) {
        for hi in 0..self.held.len() {
            let mut reps = if self.shows(&self.held[hi]) { 1u32 } else { 0 };
            let mut k = 0;
            while k < reps {
                let c = self.held[hi];
                let mut own_x = 1.0;
                if !c.debuff && c.enhancement == Some(Enhancement::Steel) {
                    own_x = 1.5;
                }
                // The card's own effect, then each joker's, in order (same as building the
                // game's effects list first and applying it after).
                if own_x != 1.0 {
                    self.push_op(ops, Op { chips: 0.0, mult: 0.0, x: own_x }, |_| Some(format!("{} held (steel)", c.label())));
                }
                let mut any_joker = false;
                for j in self.asked_mask(self.meta.held_ind_mask) {
                    if let Some(e) = self.calc(j, Ctx::HeldIndividual(hi), 0) {
                        self.answered_bit(self.meta.held_ind_mask, j);
                        any_joker = true;
                        self.earned += e.dollars;
                        if e.h_mult != 0.0 || e.x != 1.0 {
                            self.push_op(ops, Op { chips: 0.0, mult: e.h_mult, x: e.x }, |p| Some(format!("{} on held {}", p.joker_name(j), c.label())));
                        }
                    }
                }
                if own_x != 1.0 || any_joker {
                    self.held_used = true;
                }
                if k == 0 {
                    let any = own_x != 1.0 || any_joker;
                    if any && !c.debuff && c.seal == Some(Seal::Red) {
                        reps += 1;
                    }
                    for j in self.asked_mask(self.meta.held_rep_mask) {
                        if let Some(e) = self.calc(j, Ctx::HeldRepetition(any), 0) {
                            self.answered_bit(self.meta.held_rep_mask, j);
                            reps += e.reps;
                        }
                    }
                }
                k += 1;
            }
            ops.ends.push(ops.ops.len());
        }
    }

    /// The order a part's cards' maps say scores most (when `arrange`; `down`: the part's
    /// face-down cards, `Ops::best_order`), and whether the maps are exact for it: no effect
    /// read where a card sits and no card asked for a roll (an order is chosen before any
    /// roll), so moving them changes only how their Mult adds up and the order can be applied
    /// here. Otherwise it's a proposal `score` checks as played: with a face-down card in hand,
    /// on a pass where it does nothing (`Pass::mask_down`), as the check on the real cards would
    /// read what it is (gap 25).
    fn arrangement(&self, ops: &Ops, mult: f64, rolls_before: bool, down: u64) -> (Option<Vec<usize>>, bool) {
        let exact = !self.reads_place && self.card_rolls == rolls_before;
        let order = if self.arrange { ops.best_order(mult, down) } else { None };
        (order, exact)
    }

    /// Adds a step to `ops`; `label` (the trace step after it) only runs when tracing.
    fn push_op(&self, ops: &mut Ops, op: Op, label: impl FnOnce(&Self) -> Option<String>) {
        ops.has_xmult |= op.x != 1.0;
        ops.ops.push(op);
        if self.trace.is_some() {
            ops.labels.push(label(self));
        }
    }

    /// Applies every card's steps, in `order` (the order they were worked out in when `None`).
    fn apply(&mut self, ops: &Ops, order: Option<&[usize]>, chips: &mut f64, mult: &mut f64) {
        for k in 0..ops.ends.len() {
            for oi in ops.card(order.map_or(k, |o| o[k])) {
                let o = ops.ops[oi];
                *chips += o.chips;
                *mult += o.mult;
                *mult *= o.x;
                if let Some(Some(l)) = ops.labels.get(oi) {
                    let l = l.clone();
                    self.rec(|_| l, *chips, *mult);
                }
            }
        }
    }

    /// Original `b.jokers` index of the joker currently sitting at `slot`.
    #[inline]
    fn jorig(&self, slot: usize) -> usize {
        if self.permuted { self.jorder[slot] as usize } else { slot }
    }

    /// The jokers to ask about a context `mask`: only those whose bit is set (unit tests ask
    /// every one anyway, and `answered_bit` checks that `BoardMeta` missed none)
    #[inline]
    fn asked_mask(&self, mask: u64) -> JokerMaskIter {
        if self.meta.overflow || cfg!(test) {
            JokerMaskIter::Range(0..self.b.jokers.len())
        } else {
            JokerMaskIter::Bits(mask)
        }
    }

    /// A joker answered a context: check `BoardMeta` included it under `cfg!(test)`
    #[inline]
    fn answered_bit(&self, mask: u64, slot: usize) {
        if cfg!(test) {
            assert!(
                self.meta.overflow || (mask & (1u64 << slot)) != 0,
                "joker {} ({}) answered a context `BoardMeta` mask excluded",
                slot,
                self.b.jokers[self.jorig(slot)].key
            );
        }
    }

    fn joker_name(&self, slot: usize) -> String {
        crate::data::GameData::bundled().name(&self.b.jokers[self.jorig(slot)].key).to_string()
    }

    fn contains(&self, h: HandType) -> bool {
        self.info.contains(h)
    }

    fn outcome(self, chips: f64, mult: f64, debuffed_hand: bool) -> PassResult {
        let score = whole_part(chips * mult);
        PassResult {
            info: self.info,
            chips,
            mult,
            unbalanced: (chips, mult),
            score,
            dollars: self.earned,
            debuffed_hand,
            trace: self.trace.unwrap_or_default(),
            money: self.dollars + self.earned,
            js: self.js,
            level: self.level,
            held_used: self.held_used,
            played_order: self.played_order,
            held_order: self.held_order,
            proposed: self.proposed,
            scoring_remapped: None,
        }
    }

    /// `Blind:debuff_hand`; also applies The Arm's level-down and The Ox.
    fn blind_blocks_hand(&mut self) -> bool {
        let bl = &self.b.blind;
        if bl.disabled {
            return false;
        }
        let h = self.info.hand;
        let blocked = match bl.key.as_str() {
            "bl_psychic" => self.played.len() < 5,
            "bl_eye" => bl.eye_seen & h.bit() != 0,
            "bl_mouth" => bl.mouth_only.is_some_and(|m| m != h),
            _ => false,
        };
        if blocked {
            self.blind_triggered = true;
            return true;
        }
        if bl.key == "bl_arm" && self.level.level > 1 {
            self.blind_triggered = true;
            self.level = self.level.with_level(self.level.level - 1);
        }
        if bl.key == "bl_ox" && self.b.most_played == Some(h) {
            self.blind_triggered = true;
            self.dollars = 0.0;
        }
        false
    }

    /// The hand before its first card scores: the blind's own steps, the jokers' `before` (scaling
    /// ones update) and the level's Chips and Mult; `Err` if the blind blocked the hand
    #[inline(always)]
    fn start(&mut self) -> Result<(f64, f64), ()> {
        if self.b.blind.active("bl_tooth") {
            self.dollars -= self.played.len() as f64;
        }
        if self.blind_blocks_hand() {
            self.rec(|_| "boss blocks this hand".into(), 0.0, 0.0);
            return Err(());
        }

        // context.before: scaling jokers update, Space Joker may level up the hand
        for slot in self.asked_mask(self.meta.before_mask) {
            let orig = self.jorig(slot);
            let prev = if cfg!(test) { Some(self.js[orig]) } else { None };
            let e = self.calc(slot, Ctx::Before, 0);
            if e.is_some() || prev.is_some_and(|p| p != self.js[orig]) {
                self.answered_bit(self.meta.before_mask, slot);
            }
            if let Some(e) = e
                && e.level_up
            {
                self.level = self.level.with_level(self.level.level + 1);
            }
        }

        let mut chips = self.level.chips;
        let mut mult = self.level.mult;
        if self.b.blind.active("bl_flint") {
            self.blind_triggered = true;
            mult = (mult * 0.5 + 0.5).floor().max(1.0);
            chips = (chips * 0.5 + 0.5).floor().max(0.0);
        }
        let hand_name = self.info.hand.name();
        self.rec(|p| format!("{hand_name} L{}", p.level.level), chips, mult);
        Ok((chips, mult))
    }

    /// Runs the pre-Main phases (`Before`, `Played`, `Held`), returning `Err` if the blind blocked
    /// the hand or `Ok((chips, mult))` ready for the `Main` joker loop.
    #[inline(always)]
    fn run_cards_phase(&mut self) -> Result<(f64, f64), ()> {
        let (mut chips, mut mult) = self.start()?;

        // The player arranges the cards (state_events.lua `G.FUNCS.evaluate_play`: the played
        // cards score in the order they sit in hand when played, the held ones in the order of
        // `G.hand.cards`, both as the player dragged them). Each card's effect, worked out in
        // the order given, is one map of Mult; the order those maps say scores most is the
        // proposal `score` checks as played (`Outcome::played_order`, `held_order`).

        // Played cards
        self.in_cards = true;
        let direct_played = self.trace.is_none()
            && !self.meta.overflow
            && !self.meta.has_play_xmult
            && !self.info.scoring_iter().any(|ci| {
                let c = &self.played[ci];
                c.enhancement == Some(Enhancement::Glass) || c.edition == Some(Edition::Polychrome)
            });
        if direct_played {
            self.played_direct(&mut chips, &mut mult);
        } else {
            let mut ops = Ops::take();
            let rolls_before = self.card_rolls;
            self.played_ops(&mut ops);
            let down = down_mask(self.info.scoring_iter().map(|ci| &self.played[ci]));
            let (order, exact) = self.arrangement(&ops, mult, rolls_before, down);
            self.apply(&ops, order.as_deref().filter(|_| exact), &mut chips, &mut mult);
            let order = order.map(|o| {
                let mut scoring_idx = [0usize; 32];
                for (slen, ci) in self.info.scoring_iter().enumerate() {
                    scoring_idx[slen] = ci;
                }
                let mut v: Vec<usize> = o.iter().map(|&si| scoring_idx[si]).collect();
                v.extend((0..self.played.len()).filter(|&i| !self.info.is_scoring(i)));
                v
            });
            if exact { self.played_order = order } else { self.proposed.0 = order }
            ops.give_back();
        }

        // Held in hand: skip completely when no held-card joker is on the board and no held card
        // is a non-debuffed Steel card (Mime only retriggers cards with an effect).
        let any_steel = self.held.iter().any(|c| !c.debuff && c.enhancement == Some(Enhancement::Steel));
        let run_held = cfg!(test) || self.meta.overflow || self.meta.held_ind_mask != 0 || any_steel;
        if run_held && !self.held.is_empty() {
            let direct_held = self.trace.is_none() && !self.meta.overflow && !self.meta.has_held_xmult && !any_steel;
            if direct_held {
                self.held_direct(&mut mult);
            } else {
                let mut ops = Ops::take();
                let rolls_before = self.card_rolls;
                self.reads_place = false;
                self.held_ops(&mut ops);
                let down = down_mask(self.held.iter());
                let (order, exact) = self.arrangement(&ops, mult, rolls_before, down);
                self.apply(&ops, order.as_deref().filter(|_| exact), &mut chips, &mut mult);
                if exact { self.held_order = order } else { self.proposed.1 = order }
                ops.give_back();
            }
        }
        self.in_cards = false;
        Ok((chips, mult))
    }

    fn run_pre_main(mut self) -> PreMainStep<'a> {
        let Ok((chips, mult)) = self.run_cards_phase() else {
            return PreMainStep::Debuffed(self.outcome(0.0, 0.0, true));
        };
        PreMainStep::Ready(PreMain {
            b: self.b,
            played: self.played,
            held: self.held,
            info: self.info,
            js: self.js,
            hands_left: self.hands_left,
            dollars: self.dollars,
            earned: self.earned,
            blind_triggered: self.blind_triggered,
            level: self.level,
            held_used: self.held_used,
            played_order: self.played_order,
            held_order: self.held_order,
            proposed: self.proposed,
            chips,
            mult,
        })
    }

    fn run(self) -> PassResult {
        match self.run_told::<PassResult>() {
            Ok(res) | Err(res) => res,
        }
    }

    /// The pass run, told as `T`; every field of it where it proposes an order of the cards to check
    /// (`proposed`)
    #[allow(clippy::result_large_err)]
    fn run_told<T: HandTold>(mut self) -> Result<T, PassResult> {
        let Ok((chips, mult)) = self.run_cards_phase() else {
            // (nothing was proposed: no card was scored)
            return Ok(T::passed(self, None));
        };
        let mut runner = MainRunner {
            b: self.b,
            rolls: self.rolls,
            meta: self.meta,
            jorder: self.jorder,
            permuted: self.permuted,
            played: &self.played,
            held: self.held,
            info: self.info,
            js: self.js.as_slice(),
            hands_left: self.hands_left,
            dollars: self.dollars,
            earned: self.earned,
            blind_triggered: self.blind_triggered,
            level: self.level,
            mask_down: self.mask_down,
            held_used: self.held_used,
        };
        let m = runner.run(chips, mult, &mut self.trace);
        self.earned = m.earned;
        self.held_used = m.held_used;
        if self.proposed.0.is_none() && self.proposed.1.is_none() { Ok(T::passed(self, Some(m))) } else { Err(PassResult::passed(self, Some(m))) }
    }

    /// Direct-accumulate played-card pass when no played card or joker can produce `x != 1.0`
    /// and tracing is off: avoids `Ops` buffer TLS/push/apply while performing the exact same
    /// floating-point additions in the exact same order.
    fn played_direct(&mut self, chips: &mut f64, mult: &mut f64) {
        for ci in self.info.scoring_iter() {
            if !self.shows(&self.played[ci]) {
                // nothing, as the player arranging sees it
            } else if self.played[ci].debuff {
                self.blind_triggered = true;
            } else {
                let mut reps = 1u32;
                if self.played[ci].seal == Some(Seal::Red) {
                    reps += 1;
                }
                for j in self.asked_mask(self.meta.play_rep_mask) {
                    if let Some(e) = self.calc(j, Ctx::PlayRepetition(ci), 0) {
                        self.answered_bit(self.meta.play_rep_mask, j);
                        reps += e.reps;
                    }
                }
                for _ in 0..reps {
                    self.played_card_direct(ci, chips, mult);
                }
            }
        }
    }

    fn played_card_direct(&mut self, ci: usize, chips: &mut f64, mult: &mut f64) {
        let c = self.played[ci];
        let p = self.b.probability;
        let (bonus, enh_mult) = match c.enhancement {
            Some(Enhancement::Stone) => (50.0 + c.perma_bonus, 0.0),
            Some(Enhancement::Bonus) => (c.rank.chips() + 30.0 + c.perma_bonus, 0.0),
            Some(Enhancement::Mult) => (c.rank.chips() + c.perma_bonus, 4.0),
            Some(Enhancement::Lucky) => {
                self.card_rolls = true;
                let m = if self.rolls.chance(p / 5.0) {
                    self.lucky_trigger = true;
                    20.0
                } else {
                    0.0
                };
                (c.rank.chips() + c.perma_bonus, m)
            }
            _ => (c.rank.chips() + c.perma_bonus, 0.0),
        };
        let mut dollars = 0.0;
        if c.seal == Some(Seal::Gold) {
            dollars += 3.0;
        }
        if c.enhancement == Some(Enhancement::Lucky) && self.rolls.chance(p / 15.0) {
            self.lucky_trigger = true;
            dollars += 20.0;
        }
        self.earned += dollars;
        *chips += bonus;
        *mult += enh_mult;
        match c.edition {
            Some(Edition::Foil) => *chips += 50.0,
            Some(Edition::Holo) => *mult += 10.0,
            _ => {}
        }
        for j in self.asked_mask(self.meta.play_ind_mask) {
            if let Some(e) = self.calc(j, Ctx::PlayIndividual(ci), 0) {
                self.answered_bit(self.meta.play_ind_mask, j);
                assert_eq!(e.x, 1.0, "played_direct requires x == 1.0");
                self.earned += e.dollars;
                *chips += e.chips;
                *mult += e.mult;
            }
        }
        self.lucky_trigger = false;
    }

    /// Direct-accumulate held-card pass when no Steel card and no Baron can produce `x != 1.0`
    /// and tracing is off.
    fn held_direct(&mut self, mult: &mut f64) {
        for hi in 0..self.held.len() {
            let mut reps = if self.shows(&self.held[hi]) { 1u32 } else { 0 };
            let mut k = 0;
            while k < reps {
                let c = self.held[hi];
                let mut any_joker = false;
                for j in self.asked_mask(self.meta.held_ind_mask) {
                    if let Some(e) = self.calc(j, Ctx::HeldIndividual(hi), 0) {
                        self.answered_bit(self.meta.held_ind_mask, j);
                        assert_eq!(e.x, 1.0, "held_direct requires x == 1.0");
                        any_joker = true;
                        self.earned += e.dollars;
                        *mult += e.h_mult;
                    }
                }
                if any_joker {
                    self.held_used = true;
                }
                if k == 0 {
                    if any_joker && !c.debuff && c.seal == Some(Seal::Red) {
                        reps += 1;
                    }
                    for j in self.asked_mask(self.meta.held_rep_mask) {
                        if let Some(e) = self.calc(j, Ctx::HeldRepetition(any_joker), 0) {
                            self.answered_bit(self.meta.held_rep_mask, j);
                            reps += e.reps;
                        }
                    }
                }
                k += 1;
            }
        }
    }

    /// One trigger of a played card: `eval_card` for the card, then every joker's
    /// individual effect, applied chips → mult → dollars → ×mult → edition.
    fn played_card_ops(&mut self, ci: usize, retrigger: bool, ops: &mut Ops) {
        let c = self.played[ci];
        let p = self.b.probability;
        // Card:get_chip_bonus / get_chip_mult / get_chip_x_mult / get_p_dollars
        let (bonus, enh_mult, enh_x) = match c.enhancement {
            Some(Enhancement::Stone) => (50.0 + c.perma_bonus, 0.0, 0.0),
            Some(Enhancement::Bonus) => (c.rank.chips() + 30.0 + c.perma_bonus, 0.0, 0.0),
            Some(Enhancement::Mult) => (c.rank.chips() + c.perma_bonus, 4.0, 0.0),
            Some(Enhancement::Glass) => (c.rank.chips() + c.perma_bonus, 0.0, 2.0),
            Some(Enhancement::Lucky) => {
                self.card_rolls = true;
                let m = if self.rolls.chance(p / 5.0) {
                    self.lucky_trigger = true;
                    20.0
                } else {
                    0.0
                };
                (c.rank.chips() + c.perma_bonus, m, 0.0)
            }
            _ => (c.rank.chips() + c.perma_bonus, 0.0, 0.0),
        };
        let mut dollars = 0.0;
        if c.seal == Some(Seal::Gold) {
            dollars += 3.0;
        }
        if c.enhancement == Some(Enhancement::Lucky) && self.rolls.chance(p / 15.0) {
            self.lucky_trigger = true;
            dollars += 20.0;
        }
        self.earned += dollars;

        // The card's own effect table, then each joker's individual effect as it comes
        // (the game collects them first, but none depends on the running chips/mult).
        let tag = if retrigger { " (retrigger)" } else { "" };
        let label = |_: &Self| Some(format!("{}{tag}", c.label()));
        let own = Op { chips: bonus, mult: enh_mult, x: if enh_x > 0.0 { enh_x } else { 1.0 } };
        let edition = match c.edition {
            Some(Edition::Foil) => Some(Op { chips: 50.0, mult: 0.0, x: 1.0 }),
            Some(Edition::Holo) => Some(Op { chips: 0.0, mult: 10.0, x: 1.0 }),
            Some(Edition::Polychrome) => Some(Op { chips: 0.0, mult: 0.0, x: 1.5 }),
            _ => None,
        };
        match edition {
            Some(e) => {
                self.push_op(ops, own, |_| None);
                self.push_op(ops, e, label);
            }
            None => self.push_op(ops, own, label),
        }
        for j in self.asked_mask(self.meta.play_ind_mask) {
            if let Some(e) = self.calc(j, Ctx::PlayIndividual(ci), 0) {
                self.answered_bit(self.meta.play_ind_mask, j);
                self.earned += e.dollars;
                if e.chips != 0.0 || e.mult != 0.0 || e.x != 1.0 {
                    self.push_op(ops, Op { chips: e.chips, mult: e.mult, x: e.x }, |p| Some(format!("{} on {}", p.joker_name(j), c.label())));
                }
            }
        }
        self.lucky_trigger = false;
    }

    /// Whether the pass may read what `c` is: not a face-down card in a masked pass
    /// (`mask_down`). Every read across the cards (another card's face, suit or rank) goes
    /// through this.
    fn shows(&self, c: &Card) -> bool {
        !(self.mask_down && c.face_down)
    }

    /// The held card Raised Fist goes on (the lowest base id among the non-Stone ones, ties to the
    /// last one), and whether another has its rank
    fn lowest_held(&mut self) -> Option<(usize, bool)> {
        if let Some(found) = self.lowest {
            return found;
        }
        let mut best: Option<(usize, u8, bool)> = None;
        for (i, h) in self.held.iter().enumerate() {
            // a masked pass's face-down card isn't read (`shows`)
            if h.enhancement != Some(Enhancement::Stone) && self.shows(h) && best.is_none_or(|(_, bid, _)| bid >= h.rank.0) {
                best = Some((i, h.rank.0, best.is_some_and(|(_, bid, _)| bid == h.rank.0)));
            }
        }
        *self.lowest.insert(best.map(|(i, _, tied)| (i, tied)))
    }

    /// A face card, as the pass reads it: in a masked pass (`mask_down`) a face-down one only
    /// with Pareidolia, which makes every card one (card.lua `Card:is_face`), so you know it
    fn face(&self, c: &Card, idx: usize) -> bool {
        (self.shows(c) || self.meta.flags.pareidolia) && is_face(c, idx, self.meta.flags.pareidolia, false)
    }

    /// Of suit `s`, as the pass reads it (`shows`)
    fn suit(&self, c: &Card, s: Suit) -> bool {
        self.shows(c) && is_suit(c, s, false, false, self.meta.flags.smeared)
    }

    fn chance(&mut self, odds: f64) -> bool {
        self.card_rolls |= self.in_cards && odds > 0.0;
        odds > 0.0 && self.rolls.chance(self.b.probability / odds)
    }

    /// `Card:calculate_joker(context)` for joker at `slot`. `bp` > 0 inside a Blueprint/Brainstorm copy.
    fn calc(&mut self, slot: usize, ctx: Ctx, bp: usize) -> Option<Eff> {
        let n = self.b.jokers.len();
        let orig = self.jorig(slot);
        let jk = &self.b.jokers[orig];
        if jk.debuff {
            return None;
        }
        let target = match jk.kind {
            Kind::Blueprint => Some(slot + 1),
            Kind::Brainstorm => Some(0),
            _ => None,
        };
        if let Some(t) = target {
            if t < n && t != slot {
                if bp + 1 > n + 1 {
                    return None;
                }
                if let Some(e) = self.calc(t, ctx, bp + 1) {
                    return Some(e);
                }
            }
            return None;
        }
        let blueprint = bp > 0;
        let x = &jk.extra;
        match ctx {
            Ctx::Before => self.before(orig, blueprint),
            Ctx::PlayIndividual(ci) => {
                let c = self.played[ci];
                let id = card_id(&c, ci);
                match jk.kind {
                    Kind::Hiker => {
                        self.played.to_mut()[ci].perma_bonus += x.n;
                        eff()
                    }
                    Kind::LuckyCat if self.lucky_trigger && !blueprint => {
                        self.js[orig].x_mult += x.n;
                        eff()
                    }
                    Kind::Wee if id == 2 && !blueprint => {
                        self.js[orig].extra_chips += x.chip_mod;
                        eff()
                    }
                    Kind::Photograph => {
                        let mut faces = self.info.scoring_iter().filter(|&i| self.face(&self.played[i], i));
                        let first_face = faces.next();
                        // which face card is first depends on the order only when there are two
                        self.reads_place |= faces.next().is_some();
                        (first_face == Some(ci)).then_some(Eff { x: x.n, ..NONE })
                    }
                    Kind::Idol => {
                        let (rid, s) = self.b.idol?;
                        (id == i32::from(rid) && self.suit(&c, s)).then_some(Eff { x: x.n, ..NONE })
                    }
                    Kind::ScaryFace if self.face(&c, ci) => Some(Eff { chips: x.n, ..NONE }),
                    Kind::Smiley if self.face(&c, ci) => Some(Eff { mult: x.n, ..NONE }),
                    Kind::GoldenTicket if c.enhancement == Some(Enhancement::Gold) => Some(Eff { dollars: x.n, ..NONE }),
                    Kind::Scholar if id == 14 => Some(Eff { chips: x.chips, mult: x.mult, ..NONE }),
                    Kind::WalkieTalkie if id == 10 || id == 4 => Some(Eff { chips: x.chips, mult: x.mult, ..NONE }),
                    Kind::Business if self.face(&c, ci) && self.chance(x.n) => Some(Eff { dollars: 2.0, ..NONE }),
                    Kind::Fibonacci if matches!(id, 2 | 3 | 5 | 8 | 14) => Some(Eff { mult: x.n, ..NONE }),
                    Kind::EvenSteven if (0..=10).contains(&id) && id % 2 == 0 => Some(Eff { mult: x.n, ..NONE }),
                    Kind::OddTodd if ((0..=10).contains(&id) && id % 2 == 1) || id == 14 => {
                        Some(Eff { chips: x.n, ..NONE })
                    }
                    Kind::SuitMult if x.suit.is_some_and(|s| self.suit(&c, s)) => Some(Eff { mult: x.s_mult, ..NONE }),
                    Kind::RoughGem if self.suit(&c, Suit::Diamonds) => Some(Eff { dollars: x.n, ..NONE }),
                    Kind::OnyxAgate if self.suit(&c, Suit::Clubs) => Some(Eff { mult: x.n, ..NONE }),
                    Kind::Arrowhead if self.suit(&c, Suit::Spades) => Some(Eff { chips: x.n, ..NONE }),
                    Kind::Bloodstone if self.suit(&c, Suit::Hearts) && self.chance(x.odds) => {
                        Some(Eff { x: x.xmult, ..NONE })
                    }
                    Kind::Ancient if self.b.ancient_suit.is_some_and(|s| self.suit(&c, s)) => Some(Eff { x: x.n, ..NONE }),
                    Kind::Triboulet if id == 12 || id == 13 => Some(Eff { x: x.n, ..NONE }),
                    _ => None,
                }
            }
            Ctx::HeldIndividual(hi) => {
                let c = self.held[hi];
                let id = card_id(&c, 1000 + hi);
                match jk.kind {
                    Kind::ShootTheMoon if id == 12 => Some(if c.debuff { NONE } else { Eff { h_mult: 13.0, ..NONE } }),
                    Kind::Baron if id == 13 => Some(if c.debuff { NONE } else { Eff { x: x.n, ..NONE } }),
                    Kind::ReservedParking if self.face(&c, 1000 + hi) && self.chance(x.odds) => {
                        Some(if c.debuff { NONE } else { Eff { dollars: x.dollars, ..NONE } })
                    }
                    Kind::RaisedFist => {
                        let (bi, tied) = self.lowest_held()?;
                        // which card it goes on depends on the order only when the lowest rank is tied
                        self.reads_place |= tied;
                        (bi == hi).then(|| {
                            if c.debuff { NONE } else { Eff { h_mult: 2.0 * self.held[bi].rank.chips(), ..NONE } }
                        })
                    }
                    _ => None,
                }
            }
            Ctx::PlayRepetition(ci) => {
                let c = self.played[ci];
                let id = card_id(&c, ci);
                let reps = match jk.kind {
                    Kind::SockAndBuskin if self.face(&c, ci) => x.n,
                    Kind::HangingChad => {
                        self.reads_place = true;
                        if self.info.scoring_first() != Some(ci) {
                            return None;
                        }
                        x.n
                    }
                    Kind::Dusk if self.hands_left == 0 => x.n,
                    Kind::Seltzer => 1.0,
                    Kind::Hack if (2..=5).contains(&id) => x.n,
                    _ => return None,
                };
                Some(Eff { reps: reps as u32, ..NONE })
            }
            Ctx::HeldRepetition(any_effect) => {
                (jk.kind == Kind::Mime && any_effect).then_some(Eff { reps: x.n as u32, ..NONE })
            }
        }
    }

    /// `context.before`
    fn before(&mut self, j: usize, blueprint: bool) -> Option<Eff> {
        let jk = &self.b.jokers[j];
        let kind = jk.kind;
        match kind {
            Kind::Trousers if (self.contains(HandType::TwoPair) || self.contains(HandType::FullHouse)) && !blueprint => {
                self.js[j].mult += jk.extra.n;
                eff()
            }
            Kind::Space if self.chance(jk.extra.n) => Some(Eff { level_up: true, ..NONE }),
            Kind::Square if self.played.len() == 4 && !blueprint => {
                self.js[j].extra_chips += jk.extra.chip_mod;
                eff()
            }
            Kind::Runner if self.contains(HandType::Straight) && !blueprint => {
                self.js[j].extra_chips += jk.extra.chip_mod;
                eff()
            }
            Kind::MidasMask if !blueprint => {
                let mut any = false;
                for i in self.info.scoring_iter() {
                    if self.face(&self.played[i], i) {
                        self.played.to_mut()[i].enhancement = Some(Enhancement::Gold);
                        any = true;
                    }
                }
                any.then_some(NONE)
            }
            Kind::Vampire if !blueprint => {
                let mut count = 0.0;
                for i in self.info.scoring_iter() {
                    let c = self.played[i];
                    if self.shows(&c) && c.enhancement.is_some() && !c.debuff {
                        self.played.to_mut()[i].enhancement = None;
                        count += 1.0;
                    }
                }
                (count > 0.0).then(|| {
                    self.js[j].x_mult += self.b.jokers[j].extra.n * count;
                    NONE
                })
            }
            Kind::ToDoList if jk.to_do_hand == Some(self.info.hand) => {
                let d = jk.extra.dollars;
                self.earned += d;
                Some(Eff { dollars: d, ..NONE })
            }
            Kind::RideTheBus if !blueprint => {
                let faces = self.info.scoring_iter().any(|i| self.face(&self.played[i], i));
                if faces {
                    self.js[j].mult = 0.0;
                } else {
                    self.js[j].mult += self.b.jokers[j].extra.n;
                }
                None
            }
            Kind::Obelisk if !blueprint => {
                let this = self.level.played;
                let h = self.info.hand as usize;
                let reset = !self.b.levels.iter().enumerate().any(|(i, l)| i != h && l.played >= this && l.visible);
                if reset {
                    self.js[j].x_mult = 1.0;
                } else {
                    self.js[j].x_mult += jk.extra.n;
                }
                None
            }
            Kind::GreenJoker if !blueprint => {
                self.js[j].mult += jk.extra.hand_add;
                eff()
            }
            _ => None,
        }
    }
}

impl PreMain<'_> {
    fn run_main<R: Rolls + ?Sized>(&self, meta: &BoardMeta, jorder: &[u8; INLINE_JOKERS], permuted: bool, rolls: &mut R) -> MainOut {
        let mut runner = MainRunner {
            b: self.b,
            rolls,
            meta,
            jorder,
            permuted,
            played: &self.played,
            held: self.held,
            info: self.info,
            js: self.js.as_slice(),
            hands_left: self.hands_left,
            dollars: self.dollars,
            earned: self.earned,
            blind_triggered: self.blind_triggered,
            level: self.level,
            mask_down: false,
            held_used: self.held_used,
        };
        let mut no_trace = None;
        runner.run(self.chips, self.mult, &mut no_trace)
    }
}

/// A step of the `Main` loop, as a trace names it (`MainRunner::step_name`): a joker's edition, the
/// joker, a joker acting on another, a planet held (Observatory)
#[derive(Clone, Copy)]
enum MainStep {
    Edition(usize, &'static str),
    Joker(usize),
    On(usize, usize),
    Planet(HandType),
}

/// The hand's Chips and Mult once every joker acted, balanced on Plasma Deck, and what they score
#[inline(always)]
fn settled(b: &Board, chips: f64, mult: f64) -> (f64, f64, f64) {
    let (chips, mult) = if b.plasma {
        let half = ((chips + mult) / 2.0).floor();
        (half, half)
    } else {
        (chips, mult)
    };
    (chips, mult, whole_part(chips * mult))
}

/// `x.floor()`: a number up to where an `f64` skips whole ones, as a hand's score is, without the call
/// into the C library a plain x86-64 build makes of it
#[inline(always)]
fn whole_part(x: f64) -> f64 {
    if x > 0.0 && x < 9e15 { x as i64 as f64 } else { x.floor() }
}

impl<R: Rolls + ?Sized> MainRunner<'_, R> {
    #[inline]
    fn jorig(&self, slot: usize) -> usize {
        if self.permuted { self.jorder[slot] as usize } else { slot }
    }

    #[inline]
    fn asked_mask(&self, mask: u64) -> JokerMaskIter {
        if self.meta.overflow || cfg!(test) {
            JokerMaskIter::Range(0..self.b.jokers.len())
        } else {
            JokerMaskIter::Bits(mask)
        }
    }

    #[inline]
    fn answered_bit(&self, mask: u64, slot: usize) {
        if cfg!(test) {
            assert!(
                self.meta.overflow || (mask & (1u64 << slot)) != 0,
                "joker {} ({}) answered a context `BoardMeta` mask excluded",
                slot,
                self.b.jokers[self.jorig(slot)].key
            );
        }
    }

    fn joker_name(&self, slot: usize) -> String {
        crate::data::GameData::bundled().name(&self.b.jokers[self.jorig(slot)].key).to_string()
    }

    fn contains(&self, h: HandType) -> bool {
        self.info.contains(h)
    }

    fn shows(&self, c: &Card) -> bool {
        !(self.mask_down && c.face_down)
    }

    fn suit(&self, c: &Card, s: Suit) -> bool {
        self.shows(c) && is_suit(c, s, false, false, self.meta.flags.smeared)
    }

    /// The steps of the jokers and what comes after them, in their order, each told to `each` with
    /// what it's named by in a trace (`step_name`)
    #[inline(always)]
    fn steps(&mut self, mut each: impl FnMut(&Self, MainStep, Op)) {
        // Jokers left to right, then consumables (Observatory)
        for slot in 0..self.b.jokers.len() {
            let orig = self.jorig(slot);
            let jk = &self.b.jokers[orig];
            let ed = if jk.debuff { None } else { jk.edition };
            match ed {
                Some(Edition::Foil) => each(self, MainStep::Edition(slot, "foil"), Op { chips: 50.0, mult: 0.0, x: 1.0 }),
                Some(Edition::Holo) => each(self, MainStep::Edition(slot, "holo"), Op { chips: 0.0, mult: 10.0, x: 1.0 }),
                _ => {}
            }
            if let Some(e) = self.calc_main(slot, 0) {
                each(self, MainStep::Joker(slot), Op { chips: e.chips, mult: e.mult, x: e.x });
            }
            for v in self.asked_mask(self.meta.other_joker_mask) {
                if let Some(e) = self.calc_other_joker(v, orig, 0) {
                    self.answered_bit(self.meta.other_joker_mask, v);
                    each(self, MainStep::On(v, slot), Op { chips: 0.0, mult: 0.0, x: e.x });
                }
            }
            if ed == Some(Edition::Polychrome) {
                each(self, MainStep::Edition(slot, "polychrome"), Op { chips: 0.0, mult: 0.0, x: 1.5 });
            }
        }
        if self.b.observatory {
            for &p in self.b.planets_held.iter().filter(|&&p| p == self.info.hand) {
                each(self, MainStep::Planet(p), Op { chips: 0.0, mult: 0.0, x: 1.5 });
            }
        }
    }

    fn step_name(&self, s: MainStep) -> String {
        match s {
            MainStep::Edition(slot, e) => format!("{} ({e})", self.joker_name(slot)),
            MainStep::Joker(slot) => self.joker_name(slot),
            MainStep::On(v, slot) => format!("{} on {}", self.joker_name(v), self.joker_name(slot)),
            MainStep::Planet(p) => format!("Observatory: {} planet held", p.name()),
        }
    }

    fn run(&mut self, mut chips: f64, mut mult: f64, trace: &mut Option<Vec<Step>>) -> MainOut {
        self.steps(|p, s, o| {
            chips += o.chips;
            mult += o.mult;
            mult *= o.x;
            if let Some(t) = trace {
                t.push(Step { source: p.step_name(s), chips, mult });
            }
        });
        let unbalanced = (chips, mult);
        let (chips, mult, score) = settled(self.b, chips, mult);
        if self.b.plasma
            && let Some(t) = trace
        {
            t.push(Step { source: "Plasma Deck balance".into(), chips, mult });
        }
        MainOut { chips, mult, unbalanced, score, earned: self.earned, held_used: self.held_used }
    }

    fn calc_main(&mut self, slot: usize, bp: usize) -> Option<Eff> {
        let n = self.b.jokers.len();
        let orig = self.jorig(slot);
        let jk = &self.b.jokers[orig];
        if jk.debuff {
            return None;
        }
        let target = match jk.kind {
            Kind::Blueprint => Some(slot + 1),
            Kind::Brainstorm => Some(0),
            _ => None,
        };
        if let Some(t) = target {
            if t < n && t != slot {
                if bp + 1 > n + 1 {
                    return None;
                }
                if let Some(e) = self.calc_main(t, bp + 1) {
                    return Some(e);
                }
            }
            return None;
        }
        self.main(orig, self.js[orig])
    }

    fn calc_other_joker(&self, slot: usize, o_orig: usize, bp: usize) -> Option<Eff> {
        let n = self.b.jokers.len();
        let orig = self.jorig(slot);
        let jk = &self.b.jokers[orig];
        if jk.debuff {
            return None;
        }
        let target = match jk.kind {
            Kind::Blueprint => Some(slot + 1),
            Kind::Brainstorm => Some(0),
            _ => None,
        };
        if let Some(t) = target {
            if t < n && t != slot {
                if bp + 1 > n + 1 {
                    return None;
                }
                if let Some(e) = self.calc_other_joker(t, o_orig, bp + 1) {
                    return Some(e);
                }
            }
            return None;
        }
        let other = &self.b.jokers[o_orig];
        (o_orig != orig && acts_on_joker(jk, other)).then_some(Eff { x: jk.extra.n, ..NONE })
    }

    /// `context.joker_main`: the game returns the first branch that applies.
    fn main(&mut self, j: usize, st: JokerState) -> Option<Eff> {
        let b = self.b;
        let jk = &b.jokers[j];
        let x = &jk.extra;
        let xm = |v: f64| Some(Eff { x: v, ..NONE });
        let m = |v: f64| Some(Eff { mult: v, ..NONE });
        let c = |v: f64| Some(Eff { chips: v, ..NONE });

        if jk.kind == Kind::Loyalty {
            let every = x.every;
            // G.GAME.hands_played is only incremented after evaluate_play
            let done = b.hands_played as f64 - jk.hands_played_at_create;
            let remaining = (every - 1.0 - done).rem_euclid(every + 1.0);
            if remaining == every {
                return xm(x.xmult);
            }
        }
        // Card:update keeps these x_mults live
        let x_mult = match jk.kind {
            Kind::Throwback => 1.0 + b.skips as f64 * x.n,
            Kind::Stencil => {
                let stencils = b.jokers.iter().filter(|o| o.kind == Kind::Stencil).count() as f64;
                (b.joker_slots - b.jokers.len() as i64) as f64 + stencils
            }
            _ => st.x_mult,
        };
        if jk.kind != Kind::SeeingDouble && x_mult > 1.0 && jk.typ.is_none_or(|t| self.contains(t)) {
            return xm(x_mult);
        }
        if jk.t_mult > 0.0 && jk.typ.is_some_and(|t| self.contains(t)) {
            return m(jk.t_mult);
        }
        if jk.t_chips > 0.0 && jk.typ.is_some_and(|t| self.contains(t)) {
            return c(jk.t_chips);
        }
        let money = self.dollars + self.earned;
        match jk.kind {
            Kind::Half if self.played.len() as f64 <= x.size => m(x.mult),
            Kind::Abstract => m(b.jokers.len() as f64 * x.n),
            Kind::Acrobat if self.hands_left == 0 => xm(x.n),
            Kind::MysticSummit if b.discards_left as f64 == x.d_remaining => m(x.mult),
            Kind::Misprint => {
                let v = self.rolls.range(x.min as i64, x.max as i64);
                m(v as f64)
            }
            Kind::Banner if b.discards_left > 0 => c(b.discards_left as f64 * x.n),
            Kind::Stuntman => c(x.chip_mod),
            Kind::Matador if self.blind_triggered => {
                self.earned += x.n;
                Some(Eff { dollars: x.n, ..NONE })
            }
            Kind::Supernova => m(self.level.played as f64),
            Kind::Ceremonial if st.mult > 0.0 => m(st.mult),
            Kind::FlowerPot if self.flower_pot() => xm(x.n),
            Kind::SeeingDouble if self.seeing_double() => xm(x.n),
            Kind::Wee => c(st.extra_chips),
            Kind::Castle if st.extra_chips > 0.0 => c(st.extra_chips),
            Kind::BlueJoker if b.deck_remaining > 0 => c(x.n * b.deck_remaining as f64),
            Kind::Erosion if b.starting_deck_size - b.playing_cards > 0 => {
                m(x.n * (b.starting_deck_size - b.playing_cards) as f64)
            }
            Kind::Square | Kind::Runner | Kind::IceCream => c(st.extra_chips),
            Kind::StoneJoker if b.stone_tally > 0 => c(x.n * b.stone_tally as f64),
            Kind::SteelJoker if b.steel_tally > 0 => xm(1.0 + x.n * b.steel_tally as f64),
            Kind::Bull if money > 0.0 => c(x.n * money.max(0.0)),
            Kind::DriversLicense if b.driver_tally >= 16 => xm(x.n),
            Kind::Blackboard => {
                self.held_used = true;
                let all_black = self.held.iter().all(|h| self.shows(h) && is_black(h, self.meta.flags.smeared));
                if all_black { xm(x.n) } else { None }
            }
            Kind::Stencil if b.joker_slots - (b.jokers.len() as i64) > 0 => xm(x_mult),
            Kind::Swashbuckler => {
                let v: f64 = b.jokers.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, o)| o.sell_value).sum();
                if v > 0.0 { m(v) } else { None }
            }
            Kind::Joker => m(st.mult),
            Kind::Trousers | Kind::RideTheBus | Kind::Flash | Kind::Popcorn | Kind::GreenJoker | Kind::RedCard
                if st.mult > 0.0 =>
            {
                m(st.mult)
            }
            Kind::FortuneTeller if b.tarots_used > 0 => m(b.tarots_used as f64),
            Kind::GrosMichel => m(x.mult),
            Kind::Cavendish => xm(x.xmult),
            Kind::CardSharp if self.level.played_this_round > 1 => xm(x.xmult),
            Kind::Bootstraps if (money / x.dollars).floor() >= 1.0 => m(x.mult * (money / x.dollars).floor()),
            Kind::Caino if jk.caino_xmult > 1.0 => xm(jk.caino_xmult),
            _ => None,
        }
    }

    /// Flower Pot: a Diamond, Club, Heart and Spade among the scoring cards.
    fn flower_pot(&self) -> bool {
        let mut seen = [false; 4];
        let order = [Suit::Hearts, Suit::Diamonds, Suit::Spades, Suit::Clubs];
        for i in self.info.scoring_iter() {
            let c = &self.played[i];
            if c.enhancement != Some(Enhancement::Wild)
                && let Some(k) = order.iter().position(|&s| self.shows(c) && is_suit(c, s, true, false, self.meta.flags.smeared) && !seen[order_idx(s)])
            {
                seen[order_idx(order[k])] = true;
            }
        }
        for i in self.info.scoring_iter() {
            let c = &self.played[i];
            if c.enhancement == Some(Enhancement::Wild)
                && let Some(k) = order.iter().position(|&s| self.suit(c, s) && !seen[order_idx(s)])
            {
                seen[order_idx(order[k])] = true;
            }
        }
        seen.iter().all(|&s| s)
    }

    /// Seeing Double: a scoring Club and a scoring card of another suit.
    fn seeing_double(&self) -> bool {
        let mut n = [0u32; 4];
        for i in self.info.scoring_iter() {
            let c = &self.played[i];
            if c.enhancement != Some(Enhancement::Wild) {
                for s in Suit::ALL {
                    if self.suit(c, s) {
                        n[order_idx(s)] += 1;
                    }
                }
            }
        }
        let order = [Suit::Clubs, Suit::Diamonds, Suit::Spades, Suit::Hearts];
        for i in self.info.scoring_iter() {
            let c = &self.played[i];
            if c.enhancement == Some(Enhancement::Wild)
                && let Some(&s) = order.iter().find(|&&s| self.suit(c, s) && n[order_idx(s)] == 0)
            {
                n[order_idx(s)] += 1;
            }
        }
        let clubs = n[order_idx(Suit::Clubs)] > 0;
        let other = n[order_idx(Suit::Hearts)] > 0 || n[order_idx(Suit::Diamonds)] > 0 || n[order_idx(Suit::Spades)] > 0;
        clubs && other
    }
}

fn order_idx(s: Suit) -> usize {
    match s {
        Suit::Spades => 0,
        Suit::Hearts => 1,
        Suit::Clubs => 2,
        Suit::Diamonds => 3,
    }
}

/// What one card adds to a hand on a board with every roll alike (`played_steps`, `held_steps`):
/// Chips and either Mult or a ×Mult
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CardSteps {
    pub(crate) chips: f64,
    pub(crate) mult: f64,
    pub(crate) x: f32,
    /// the power of two that makes `x` a whole number
    pub(crate) fine: f32,
    /// the money it pays
    pub(crate) pays: i16,
    /// bits of `CardSteps`: how it can be read
    pub(crate) told: u8,
    /// the rolls it asked for
    pub(crate) asks: u8,
}

impl CardSteps {
    /// nothing, and nothing told of it
    pub(crate) const NONE: CardSteps = CardSteps { chips: 0.0, mult: 0.0, x: 1.0, fine: 1.0, pays: 0, told: 0, asks: 0 };

    /// not `chips` and `mult`, or `chips` and `x`, whatever the cards beside it: +Mult and ×Mult both, an
    /// effect read from where it sits or one that changes a joker, a number that isn't whole, a card Vampire
    /// or Midas Mask changes, one that pays beside a joker that scores by the money (`MainReads::Money`), a
    /// debuffed one that scores beside Matador
    pub(crate) const APART: u8 = 1;
    /// asked for a roll
    pub(crate) const ROLLS: u8 = 2;
    /// a face card (Ride the Bus)
    pub(crate) const FACE: u8 = 4;
    /// held: something read it (`Outcome::held_used`)
    pub(crate) const USED: u8 = 8;
    /// held: neither a Club nor a Spade (Blackboard)
    pub(crate) const NOT_BLACK: u8 = 16;
    /// a ×Mult (`x`)
    pub(crate) const TIMES: u8 = 32;
    /// played: the first such card only does this (Photograph's face)
    pub(crate) const FIRST: u8 = 64;
}

/// Whether a hand's score can read what a hand played before it moved beside the jokers' own numbers
/// (`Board::after_hand`): how often each hand was played, the money, the hands played or left, The Arm's
/// level or The Mouth's lock (the counts `Key::scoring` tells apart)
pub(crate) fn reads_hands_played(b: &Board) -> bool {
    use Kind::*;
    b.blind.active("bl_arm") || b.blind.active("bl_mouth") || b.blind.active("bl_eye") || b.jokers.iter().any(|j| matches!(j.kind, Supernova | Obelisk | CardSharp | Bull | Bootstraps | Loyalty | Dusk | Acrobat | Space))
}

/// Whether adding `x` to others like it gives the same sum in any order: a whole number, far below
/// where an `f64` skips one
pub(crate) fn adds_whole(x: f64) -> bool {
    x.abs() < 1e12 && x as i64 as f64 == x
}

/// Every roll failing (`Unlucky`), or with `up` every one succeeding (`Lucky`), noting whether
/// any was asked for (a pick averaged isn't one: gap 15)
pub(crate) struct Alike {
    pub(crate) up: bool,
    pub(crate) asked: bool,
    /// how many chances (up to `u8::MAX`)
    asks: u8,
}

impl Alike {
    pub(crate) fn new(up: bool) -> Alike {
        Alike { up, asked: false, asks: 0 }
    }
}

impl Rolls for Alike {
    fn chance(&mut self, p: f64) -> bool {
        (self.asked, self.asks) = (true, self.asks.saturating_add(1));
        if self.up { Lucky.chance(p) } else { Unlucky.chance(p) }
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        self.asked = true;
        if self.up { Lucky.range(min, max) } else { Unlucky.range(min, max) }
    }
    fn unit(&mut self) -> f64 {
        self.asked = true;
        if self.up { Lucky.unit() } else { Unlucky.unit() }
    }
    fn pick(&mut self, n: usize, k: usize) -> Pick {
        let p = if self.up { Lucky.pick(n, k) } else { Unlucky.pick(n, k) };
        self.asked |= p != Pick::Average;
        p
    }
}

/// `steps` of a card's part of a pass, told as one sum
fn steps_told(b: &Board, p: Pass<Alike>, ops: Ops, told: u8) -> CardSteps {
    let (chips, mult, x) = ops.ops.iter().fold((0.0, 0.0, 1.0), |(c, m, x), o| (c + o.chips, m + o.mult, x * o.x));
    let fine = [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0].into_iter().find(|f| adds_whole(x * f) && f64::from(x as f32) == x);
    // (the cards of a part go as `Ops::best_order` puts them: those that add Mult before those
    // that multiply it; one that does both has a place of its own among them)
    let both = ops.has_xmult && ops.ops.iter().any(|o| o.mult != 0.0);
    let pays = p.earned as i16;
    // (beside a joker that scores by the money, a card that pays moves what the joker does; and a debuffed
    // one that scores is what Matador pays for)
    let moves_main = pays != 0 && acting(b).any(|k| main_reads(k) == MainReads::Money) || p.blind_triggered && acting(b).any(|k| k == Kind::Matador);
    let apart = both || fine.is_none() || p.reads_place || f64::from(pays) != p.earned || moves_main || !ops.ops.iter().all(|o| adds_whole(o.chips) && adds_whole(o.mult) && o.x >= 1.0) || p.js != JokerStates::from_board(b);
    let bit = |on: bool, bit: u8| if on { bit } else { 0 };
    let asks = p.rolls.asks;
    let told = told | bit(apart || asks == u8::MAX, CardSteps::APART) | bit(p.rolls.asked, CardSteps::ROLLS) | bit(p.held_used, CardSteps::USED) | bit(ops.has_xmult, CardSteps::TIMES);
    ops.give_back();
    CardSteps { chips, mult, x: x as f32, fine: fine.unwrap_or(1.0) as f32, pays, told, asks }
}

/// The kinds of joker that act on `b`, a copy joker as the one it copies
pub(crate) fn acting(b: &Board) -> impl Iterator<Item = Kind> {
    (0..b.jokers.len()).filter_map(|j| effective_joker(b, j)).map(|j| j.kind)
}

/// What `c` adds where it scores, by a pass of it alone (`Pass::played_ops`): the same beside any
/// other cards, unless it says so (`CardSteps::APART`)
pub(crate) fn played_steps(b: &Board, meta: &BoardMeta, c: Card, up: bool) -> CardSteps {
    let info = HandInfo { hand: HandType::HighCard, contains: HandType::HighCard.bit(), scoring_mask: 1 };
    let (mut rolls, played, mut ops) = (Alike::new(up), [c], Ops::take());
    let mut p = make_pass(b, meta, &IDENTITY_JORDER, false, &played, &[], info, &mut rolls, false, false, false);
    p.in_cards = true;
    p.played_ops(&mut ops);
    let first = b.jokers.iter().any(|j| !j.debuff && j.kind == Kind::Photograph);
    let face = if !p.face(&c, 0) { 0 } else if first { CardSteps::FACE | CardSteps::FIRST } else { CardSteps::FACE };
    // (a card Vampire or Midas Mask changes before it scores)
    let changed = acting(b).any(|k| k == Kind::Vampire && c.enhancement.is_some() && !c.debuff || k == Kind::MidasMask && face != 0);
    steps_told(b, p, ops, face | if changed { CardSteps::APART } else { 0 })
}

/// What `c` adds while held, by a pass with it alone (`Pass::held_ops`); `lowest`: as the card Raised
/// Fist goes on (`Pass::lowest_held`)
pub(crate) fn held_steps(b: &Board, meta: &BoardMeta, c: Card, lowest: bool, up: bool) -> CardSteps {
    let info = HandInfo { hand: HandType::HighCard, contains: HandType::HighCard.bit(), scoring_mask: 0 };
    let (mut rolls, held, mut ops) = (Alike::new(up), [c], Ops::take());
    let mut p = make_pass(b, meta, &IDENTITY_JORDER, false, &[], &held, info, &mut rolls, false, false, false);
    p.in_cards = true;
    p.lowest = Some(lowest.then_some((0, false)));
    p.held_ops(&mut ops);
    let black = if is_black(&c, meta.flags.smeared) { 0 } else { CardSteps::NOT_BLACK };
    steps_told(b, p, ops, black)
}

/// A hand on a board but for its cards, with every roll alike (`hand_steps`)
#[derive(Debug, Clone)]
pub(crate) struct HandSteps {
    /// the Chips and Mult before the first card scores
    pub(crate) chips: f64,
    pub(crate) mult: f64,
    /// what the jokers and what comes after them do, in their order
    main: Vec<Op>,
    /// the money made but for the cards'
    pub(crate) earned: f64,
    /// the blind blocks the hand
    pub(crate) blocked: bool,
    pub(crate) rolls: bool,
    pub(crate) held_used: bool,
}

impl HandSteps {
    /// The Chips and Mult the jokers make of these, before a deck balances them, and what they score
    #[inline]
    pub(crate) fn score(&self, b: &Board, mut chips: f64, mut mult: f64) -> ((f64, f64), f64) {
        for o in &self.main {
            chips += o.chips;
            mult += o.mult;
            mult *= o.x;
        }
        ((chips, mult), settled(b, chips, mult).2)
    }
}

/// How a joker's part of a hand reads the cards beyond the hand's type (`main_reads`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MainReads {
    /// not at all, or as `CardSteps` tells of each card it's asked about
    No,
    /// how many are played
    Len,
    /// whether a face card scores
    Faces,
    /// whether every card held is black
    Held,
    /// the money they make (a card that pays is then `CardSteps::APART`)
    Money,
    /// more: their suits together
    More,
}

/// What joker `k`'s `before` step and its part of the `Main` loop (`Pass::before`,
/// `MainRunner::main`) read of the cards beyond the type of hand they make
pub(crate) fn main_reads(k: Kind) -> MainReads {
    match k {
        Kind::Half | Kind::Square => MainReads::Len,
        Kind::RideTheBus => MainReads::Faces,
        Kind::Blackboard => MainReads::Held,
        Kind::Bull | Kind::Bootstraps => MainReads::Money,
        Kind::FlowerPot | Kind::SeeingDouble => MainReads::More,
        // (the cards they change are `CardSteps::APART`, and a hand without one changes nothing)
        Kind::Vampire | Kind::MidasMask => MainReads::No,
        // (each by name: a new one is looked at here before it compiles)
        Kind::Joker | Kind::SuitMult | Kind::Stencil | Kind::FourFingers | Kind::Mime | Kind::Ceremonial | Kind::Banner | Kind::MysticSummit | Kind::Loyalty
        | Kind::Misprint | Kind::Dusk | Kind::RaisedFist | Kind::Fibonacci | Kind::SteelJoker | Kind::ScaryFace | Kind::Abstract | Kind::Hack | Kind::Pareidolia
        | Kind::GrosMichel | Kind::EvenSteven | Kind::OddTodd | Kind::Scholar | Kind::Business | Kind::Supernova | Kind::Space | Kind::Runner | Kind::IceCream
        | Kind::Splash | Kind::BlueJoker | Kind::Hiker | Kind::GreenJoker | Kind::ToDoList | Kind::Cavendish | Kind::CardSharp | Kind::RedCard | Kind::Shortcut
        | Kind::Baron | Kind::Obelisk | Kind::Photograph | Kind::Erosion | Kind::ReservedParking | Kind::FortuneTeller | Kind::StoneJoker | Kind::LuckyCat
        | Kind::Baseball | Kind::Flash | Kind::Popcorn | Kind::Trousers | Kind::Ancient | Kind::WalkieTalkie | Kind::Seltzer | Kind::Castle | Kind::Smiley
        | Kind::Acrobat | Kind::SockAndBuskin | Kind::Swashbuckler | Kind::Smeared | Kind::Throwback | Kind::HangingChad | Kind::RoughGem | Kind::Bloodstone
        | Kind::Arrowhead | Kind::OnyxAgate | Kind::Blueprint | Kind::Wee | Kind::Idol | Kind::Matador | Kind::Stuntman | Kind::Brainstorm | Kind::ShootTheMoon
        | Kind::DriversLicense | Kind::Caino | Kind::Triboulet | Kind::GoldenTicket | Kind::Other => MainReads::No,
    }
}

/// `played` (making `info`) beside `held` on `b` without what its cards add: the same for every hand
/// of that type, but for what a joker on `b` reads of the cards (`main_reads`)
pub(crate) fn hand_steps(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, up: bool) -> HandSteps {
    hand_steps_left(b, meta, played, held, info, up, |_| ())
}

/// `hand_steps`, `left` told what the hand leaves the jokers' own numbers at
pub(crate) fn hand_steps_left(b: &Board, meta: &BoardMeta, played: &[Card], held: &[Card], info: HandInfo, up: bool, left: impl FnOnce(&[JokerState])) -> HandSteps {
    let mut rolls = Alike::new(up);
    let mut p = make_pass(b, meta, &IDENTITY_JORDER, false, played, held, info, &mut rolls, false, false, false);
    let mut out = HandSteps { chips: 0.0, mult: 0.0, main: Vec::with_capacity(b.jokers.len() + 2), earned: 0.0, blocked: false, rolls: false, held_used: false };
    match p.start() {
        Err(()) => out.blocked = true,
        Ok((chips, mult)) => {
            (out.chips, out.mult) = (chips, mult);
            let mut runner = MainRunner {
                b,
                rolls: p.rolls,
                meta,
                jorder: &IDENTITY_JORDER,
                permuted: false,
                played,
                held,
                info,
                js: p.js.as_slice(),
                hands_left: p.hands_left,
                dollars: p.dollars,
                earned: p.earned,
                blind_triggered: p.blind_triggered,
                level: p.level,
                mask_down: false,
                held_used: false,
            };
            runner.steps(|_, _, o| {
                if (o.chips, o.mult, o.x) != (0.0, 0.0, 1.0) {
                    out.main.push(o);
                }
            });
            (out.held_used, out.earned) = (runner.held_used, runner.earned);
            left(&p.js);
        }
    }
    out.rolls = rolls.asked;
    out
}

#[cfg(test)]
mod copy_fast_tests {
    use super::*;
    use crate::data::GameData;
    use crate::engine::rng::{Lucky, Rng, Unlucky};
    use crate::model::Rank;

    fn mk_joker(key: &str) -> Joker {
        Joker::from_key(key, GameData::bundled()).expect(key)
    }

    /// The reference the fast path (`score_arranged_jokers`) is checked against: `copy_order`'s
    /// rule through `jokers_arranged`, measured on what the player sees (`score_seen`)
    /// (under The Hook: measured without its discard, gated by the hand with it averaged)
    fn reference<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool) -> Outcome {
        let seen = |bb: &Board, r: &mut dyn Rolls, t: bool| score_seen(bb, played, held, info, r, t);
        let hook = hook_takes(b, held.len());
        let face_down = played.iter().chain(held).any(|c| c.face_down);
        let hand = |bb: &Board, r: &mut dyn Rolls, t: bool| match hook {
            0 => score_arranged(bb, played, held, info, r, t),
            k => pressed_each(bb, played, held, info, r, t, k, false),
        };
        jokers_arranged(b, rolls, trace, &hand, (face_down || hook > 0).then_some(&seen as &HandPass), hook > 0)
    }

    /// A random board, hand and held cards: jokers from the groups that read, change or copy what
    /// the shortcuts share (held cards, discards, rolls, money), enhanced and debuffed cards,
    /// duplicates, now and then a face-down one
    fn random_hand(rng: &mut Rng) -> (Board, Vec<Card>, Vec<Card>) {
        const KEYS: &[&str] = &[
            "j_blueprint", "j_brainstorm", "j_blueprint", "j_raised_fist", "j_shoot_the_moon", "j_baron", "j_mime",
            "j_blackboard", "j_reserved_parking", "j_smeared", "j_ramen", "j_green_joker", "j_mail", "j_castle",
            "j_hit_the_road", "j_yorick", "j_faceless", "j_trading", "j_misprint", "j_bull", "j_matador",
            "j_photograph", "j_hanging_chad", "j_vampire", "j_midas_mask", "j_wee", "j_lucky_cat", "j_space",
            "j_business", "j_bloodstone", "j_cavendish", "j_joker", "j_baseball", "j_pareidolia", "j_hiker",
        ];
        let mut at = |n: usize| rng.range(0, n as i64 - 1) as usize;
        let mut b = Board::empty();
        for _ in 0..2 + at(8) {
            let mut j = mk_joker(KEYS[at(KEYS.len())]);
            j.edition = [None, None, None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome)][at(6)];
            j.debuff = at(12) == 0;
            j.mult = [0.0, 1.0, 14.0][at(3)];
            j.x_mult = [1.0, 1.01, 2.3][at(3)];
            b.jokers.push(j);
        }
        b.dollars = at(30) as f64;
        b.mail_rank = Some(2 + at(13) as u8);
        b.castle_suit = Some(Suit::ALL[at(4)]);
        b.plasma = at(5) == 0;
        b.probability = [1.0, 2.0, 5.0][at(3)];
        let down = at(6) == 0;
        let mut cards = |n: usize| -> Vec<Card> {
            (0..n)
                .map(|_| Card {
                    enhancement: [None, None, None, Some(Enhancement::Steel), Some(Enhancement::Lucky), Some(Enhancement::Glass), Some(Enhancement::Stone), Some(Enhancement::Wild), Some(Enhancement::Mult)][at(9)],
                    edition: [None, None, None, None, Some(Edition::Holo), Some(Edition::Polychrome)][at(6)],
                    seal: [None, None, None, Some(Seal::Red)][at(4)],
                    debuff: at(8) == 0,
                    face_down: down && at(4) == 0,
                    ..Card::new(Rank([2, 3, 11, 12, 13, 13, 12, 2, 14][at(9)]), Suit::ALL[at(4)])
                })
                .collect()
        };
        let played = cards(5);
        let held = cards(9);
        let (n, m) = (1 + at(5), at(10));
        (b, played[..n].to_vec(), held[..m].to_vec())
    }

    /// `pressed` with nothing shared, an independent side for the tests: every set of held cards the
    /// step could take discarded on a board of its own (`Board::discard_eating`, always run) and
    /// scored there, sets with the same cards counted once by their weight
    #[allow(clippy::too_many_arguments)]
    fn pressed_each<R: Rolls + ?Sized>(b: &Board, played: &[Card], held: &[Card], info: HandInfo, rolls: &mut R, trace: bool, k: usize, as_played: bool) -> Outcome {
        let n = held.len();
        let one_set = |gone: &[usize], rolls: &mut R, trace: bool| {
            let kept: Vec<usize> = (0..n).filter(|i| !gone.contains(i)).collect();
            let rest: Vec<Card> = kept.iter().map(|&i| held[i]).collect();
            let out: Vec<Card> = gone.iter().map(|&i| held[i]).collect();
            let mut after = b.clone();
            let (money, eaten) = after.discard_eating(&out, true);
            let mut o = if as_played { pass(&after, played, &rest, info, rolls, trace, false) } else { score_arranged(&after, played, &rest, info, rolls, trace) };
            o.dollars += money;
            let mut left = o.jokers.into_iter();
            o.jokers = b
                .jokers
                .iter()
                .enumerate()
                .map(|(i, j)| if eaten.contains(&i) { JokerState { mult: j.mult, x_mult: j.x_mult, extra_chips: j.extra.chips } } else { left.next().unwrap() })
                .collect();
            o.eaten = eaten;
            o.held_order = o.held_order.map(|ord| ord.iter().map(|&i| kept[i]).chain(gone.iter().copied()).collect());
            if trace && !out.is_empty() {
                let labels: Vec<String> = out.iter().map(Card::label).collect();
                o.trace.insert(0, Step { source: format!("The Hook discards {}", labels.join(" ")), chips: 0.0, mult: 0.0 });
            }
            o.hooked = gone.to_vec();
            o
        };
        let pick = (k < n && hook_pick_matters(b, held)).then(|| rolls.pick(n, k));
        let mut o = match pick {
            None => one_set(&(0..k).collect::<Vec<_>>(), rolls, trace),
            Some(Pick::These(v)) => one_set(&v, rolls, trace),
            Some(pick) => {
                let mut sets: Vec<(Vec<usize>, Vec<Card>, f64)> = vec![];
                for v in (0..n).flat_map(|i| (i + 1..n).map(move |j| vec![i, j])) {
                    let mut c: Vec<Card> = v.iter().map(|&i| held[i]).collect();
                    c.sort_by_key(|x| x.order_key());
                    match sets.iter_mut().find(|s| s.1 == c) {
                        Some(s) => s.2 += 1.0,
                        None => sets.push((v, c, 1.0)),
                    }
                }
                let outs: Vec<Outcome> = sets.iter().map(|s| one_set(&s.0, rolls, false)).collect();
                let by = |better: &dyn Fn(f64, f64) -> bool| (0..outs.len()).fold(0, |a, i| if better(outs[i].score, outs[a].score) { i } else { a });
                let (worst, best) = (by(&|x, y| x < y), by(&|x, y| x > y));
                let one = if pick == Pick::Best { best } else { worst };
                let mut o = if trace { one_set(&sets[one].0, rolls, true) } else { outs[one].clone() };
                if pick == Pick::Average {
                    let w: f64 = sets.iter().map(|s| s.2).sum();
                    let avg = |f: &dyn Fn(&Outcome) -> f64| outs.iter().zip(&sets).map(|(x, s)| f(x) * s.2).sum::<f64>() / w;
                    let dollars = avg(&|x| x.dollars);
                    o.score = avg(&|x| x.score);
                    o.money += dollars - o.dollars;
                    o.dollars = dollars;
                    for (j, st) in o.jokers.iter_mut().enumerate() {
                        *st = JokerState { mult: avg(&|x| x.jokers[j].mult), x_mult: avg(&|x| x.jokers[j].x_mult), extra_chips: avg(&|x| x.jokers[j].extra_chips) };
                    }
                }
                o.sure = outs[worst].score;
                o
            }
        };
        o.held_used |= hook_pick_matters(b, held) || discard_counts(b);
        o
    }

    /// Every field of an outcome, numbers as they print (exact, -0 told from 0)
    fn told(o: &Outcome) -> String {
        let trace: Vec<_> = o.trace.iter().map(|s| (&s.source, s.chips, s.mult)).collect();
        format!(
            "{:?}",
            ((o.hand, &o.scoring, o.chips, o.mult, o.unbalanced, o.score), (o.dollars, o.debuffed_hand, trace, o.money, &o.jokers, o.level.level, o.held_used), (&o.played_order, &o.held_order, &o.joker_order, &o.hooked, &o.eaten, o.sure))
        )
    }

    /// The Hook's hand scored with what its sets leave shared (`HeldReads`, `Discarded`) is to the
    /// last bit, in every field, the one with each set discarded and scored on its own: for every
    /// kind of roll and pick, traced or not, arranged or as played, on rows past the inline sizes too
    #[test]
    fn the_hooks_sets_shared_score_as_each_on_its_own() {
        let mut rng = Rng::new(0x5e75);
        let (mut shared, mut first_ones, mut eaten) = (0, 0, 0);
        for case in 0..3000 {
            let (mut b, played, held) = random_hand(&mut rng);
            if case % 40 == 0 {
                b.jokers = b.jokers.iter().cycle().take(17 + case % 3).cloned().collect();
            }
            b.blind.key = "bl_hook".into();
            let k = hook_takes(&b, held.len());
            let asked = pick_asked(&b, &held, k);
            shared += (asked && !discard_reads_cards(&b, k) && HeldReads::of(&b, &played, &held).is_some()) as usize;
            first_ones += !asked as usize;
            let info = hand::detect(&played, b.rule_flags());
            for rolls in 0..4 {
                let mut each: [Box<dyn Rolls>; 2] = std::array::from_fn(|_| -> Box<dyn Rolls> {
                    match rolls {
                        0 => Box::new(Unlucky),
                        1 => Box::new(Lucky),
                        2 => Box::new(Rng::new(case as u64)),
                        _ => Box::new(crate::engine::Given((0..held.len()).rev().take(k).rev().collect())),
                    }
                });
                for (trace, as_played) in [(false, false), (true, false), (false, true), (true, true)] {
                    let got = pressed(&b, &played, &held, info, &mut *each[0], trace, k, as_played);
                    let own = pressed_each(&b, &played, &held, info, &mut *each[1], trace, k, as_played);
                    eaten += !own.eaten.is_empty() as usize;
                    let row = || b.jokers.iter().map(|j| (&j.key, j.debuff)).collect::<Vec<_>>();
                    assert_eq!(told(&got), told(&own), "case {case}, rolls {rolls}, trace {trace}, as played {as_played}: {:?} {played:?} {held:?}", row());
                }
                assert_eq!(each[0].unit().to_bits(), each[1].unit().to_bits(), "as many rolls drawn");
            }
        }
        assert!(shared > 300 && first_ones > 300 && eaten > 100, "sets sharing a pass {shared}, no pick asked {first_ones}, Ramen eaten {eaten}");
    }

    /// The moves' shared cards' part (`CopyMove::cards`) and the gate's pass reused
    /// (`pressed_in_order`) change nothing against `reference`, on random rows of copies, in any
    /// roll, for the whole outcome and for the score alone (`score_eval_with_meta`)
    #[test]
    fn copy_moves_on_random_boards_match_the_reference() {
        let mut rng = Rng::new(0xc0b1);
        let (mut moved, mut moved_hook) = (0, 0);
        let mut last = random_hand(&mut rng);
        for case in 0..4000 {
            // every other board is the last one with one joker's debuff turned over, or its jokers
            // hidden by Amber Acorn: the moves remembered for that row aren't this one's
            let (mut b, played, held) = if case % 2 == 0 { random_hand(&mut rng) } else { last.clone() };
            b.blind.key = if case / 2 % 3 == 0 { "bl_hook".into() } else { String::new() };
            last = (b.clone(), played.clone(), held.clone());
            if case % 10 == 9 {
                b.blind.key = "bl_final_acorn".into();
            } else if case % 2 == 1 {
                let j = case as usize / 2 % b.jokers.len();
                b.jokers[j].debuff = !b.jokers[j].debuff;
            }
            if !BoardMeta::of(&b).has_copy {
                continue;
            }
            let info = hand::detect(&played, b.rule_flags());
            for rolls in 0..3 {
                let mut each: [Box<dyn Rolls>; 3] = std::array::from_fn(|_| -> Box<dyn Rolls> {
                    match rolls {
                        0 => Box::new(Unlucky),
                        1 => Box::new(Lucky),
                        _ => Box::new(Rng::new(case)),
                    }
                });
                let r = reference(&b, &played, &held, info, &mut *each[0], false);
                let got = score(&b, &played, &held, &mut *each[1], false);
                let row = || b.jokers.iter().map(|j| (&j.key, j.debuff)).collect::<Vec<_>>();
                assert_eq!(told(&got), told(&r), "case {case}, rolls {rolls}: {:?} {played:?} {held:?}", row());
                let e = score_eval_with_meta(&b, &BoardMeta::of(&b), &played, &held, info, &mut *each[2]);
                assert_eq!(
                    (e.hand, e.score.to_bits(), e.sure.to_bits(), e.unbalanced, e.held_used),
                    (r.hand, r.score.to_bits(), r.sure.to_bits(), r.unbalanced, r.held_used),
                    "case {case}, rolls {rolls}, the score alone: {:?}",
                    row()
                );
                let next = each.each_mut().map(|r| r.unit().to_bits());
                assert_eq!((next[1], next[2]), (next[0], next[0]), "as many rolls drawn");
                if r.joker_order.is_some() {
                    if b.blind.key == "bl_hook" { moved_hook += 1 } else { moved += 1 }
                }
            }
        }
        assert!(moved > 200 && moved_hook > 50, "orders found: {moved}, under The Hook {moved_hook}");
    }

    #[test]
    fn inline_copy_joker_fast_path_matches_jokers_arranged_reference() {
        let boards: Vec<Vec<&str>> = vec![
            vec!["j_swashbuckler", "j_shoot_the_moon", "j_blueprint", "j_vampire", "j_card_sharp"],
            vec!["j_green_joker", "j_raised_fist", "j_ramen", "j_blueprint", "j_hologram"],
            vec!["j_wily", "j_mad", "j_brainstorm", "j_zany", "j_mystic_summit"],
            vec!["j_blueprint", "j_midas_mask", "j_vampire", "j_cavendish", "j_brainstorm"],
            vec!["j_photograph", "j_smiley", "j_blueprint", "j_baseball", "j_misprint"],
            vec!["j_bloodstone", "j_blueprint", "j_blackboard", "j_space", "j_todo_list"],
            vec!["j_baron", "j_mime", "j_brainstorm", "j_matador", "j_swashbuckler"],
        ];
        let hands: Vec<(Vec<Card>, Vec<Card>)> = vec![
            (
                vec![
                    Card { enhancement: Some(Enhancement::Bonus), ..Card::new(Rank(13), Suit::Hearts) },
                    Card { enhancement: Some(Enhancement::Lucky), ..Card::new(Rank(13), Suit::Spades) },
                ],
                vec![
                    Card::new(Rank(12), Suit::Spades),
                    Card { enhancement: Some(Enhancement::Steel), ..Card::new(Rank(13), Suit::Clubs) },
                    Card::new(Rank(2), Suit::Clubs),
                ],
            ),
            (
                vec![
                    Card { face_down: true, ..Card::new(Rank(13), Suit::Hearts) },
                    Card { enhancement: Some(Enhancement::Glass), ..Card::new(Rank(12), Suit::Hearts) },
                    Card::new(Rank(11), Suit::Hearts),
                ],
                vec![
                    Card { face_down: true, ..Card::new(Rank(12), Suit::Clubs) },
                    Card::new(Rank(2), Suit::Spades),
                    Card::new(Rank(2), Suit::Clubs),
                ],
            ),
        ];

        for keys in &boards {
            let mut b = Board::empty();
            b.jokers = keys.iter().map(|k| mk_joker(k)).collect();
            for j in &mut b.jokers {
                j.sell_value = 4.0;
                if j.key == "j_vampire" || j.key == "j_hologram" {
                    j.x_mult = 2.5;
                }
                if j.key == "j_green_joker" {
                    j.mult = 12.0;
                }
                if j.key == "j_todo_list" {
                    j.to_do_hand = Some(HandType::Pair);
                }
            }
            b.levels[HandType::Pair as usize].played_this_round = 1;
            b.discards_left = 0;
            for (plasma, hook) in [(false, false), (true, false), (false, true)] {
                b.plasma = plasma;
                // under The Hook: Best play's path (`hand_joker_order`, its fast path, then the
                // gate) against `copy_order`'s with `gate`
                b.blind.key = if hook { "bl_hook".into() } else { String::new() };
                for (played, held) in &hands {
                    let info = hand::detect(played, b.rule_flags());
                    for trace in [false, true] {
                        let ref_u = reference(&b, played, held, info, &mut Unlucky, trace);
                        let got_u = score(&b, played, held, &mut Unlucky, trace);
                        assert_eq!(
                            (got_u.score, got_u.dollars, &got_u.jokers, &got_u.joker_order, &got_u.played_order, &got_u.held_order, got_u.held_used, got_u.trace.len()),
                            (ref_u.score, ref_u.dollars, &ref_u.jokers, &ref_u.joker_order, &ref_u.played_order, &ref_u.held_order, ref_u.held_used, ref_u.trace.len()),
                            "Unlucky mismatch on {keys:?} plasma={plasma} hook={hook} trace={trace}"
                        );

                        let ref_l = reference(&b, played, held, info, &mut Lucky, trace);
                        let got_l = score(&b, played, held, &mut Lucky, trace);
                        assert_eq!(
                            (got_l.score, got_l.dollars, &got_l.jokers, &got_l.joker_order, got_l.held_used),
                            (ref_l.score, ref_l.dollars, &ref_l.jokers, &ref_l.joker_order, ref_l.held_used),
                            "Lucky mismatch on {keys:?} plasma={plasma} hook={hook} trace={trace}"
                        );

                        let ref_r = reference(&b, played, held, info, &mut Rng::new(42), trace);
                        let got_r = score(&b, played, held, &mut Rng::new(42), trace);
                        assert_eq!(
                            (got_r.score, got_r.dollars, &got_r.jokers, &got_r.joker_order, got_r.held_used),
                            (ref_r.score, ref_r.dollars, &ref_r.jokers, &ref_r.joker_order, ref_r.held_used),
                            "Rng mismatch on {keys:?} plasma={plasma} hook={hook} trace={trace}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_copy_jokers_order_never_reads_a_face_down_card() {
        // Blueprint, Baron (x1.5 a King held), Shoot the Moon (+13 a Queen held); a Pair of 2s
        // played, a King, a Queen and one face-down card held. Seen, the face-down card does
        // nothing: Blueprint copying Shoot the Moon, (2 + 26) x 1.5 = 42, beats copying Baron,
        // (2 + 13) x 2.25 = 33.75. On the real cards a face-down King would make Baron's copy
        // worth more (75.9 against 63) and a face-down Queen Shoot the Moon's (81 against 63):
        // the order is the same whatever it is, and the hand is scored on the real cards in it
        // (gap 37's review, R2: through `score`, its fast path and reference, `score_pressed` and
        // the order set before Play). Fails while a copy's order is measured on the real cards.
        let mut b = Board::empty();
        b.jokers = ["j_blueprint", "j_baron", "j_shoot_the_moon"].iter().map(|k| mk_joker(k)).collect();
        let played = vec![Card::new(Rank(2), Suit::Spades), Card::new(Rank(2), Suit::Hearts)];
        let info = hand::detect(&played, b.rule_flags());
        let held = |down: Rank| vec![Card::new(Rank(13), Suit::Clubs), Card::new(Rank(12), Suit::Clubs), Card { face_down: true, ..Card::new(down, Suit::Diamonds) }];
        let copies_moon = Some(vec![1, 0, 2]);
        let mut scores = vec![];
        for down in [Rank(13), Rank(12), Rank(5)] {
            let h = held(down);
            let o = score(&b, &played, &h, &mut Unlucky, false);
            assert_eq!(o.joker_order, copies_moon, "face-down {down:?}");
            assert_eq!(score_pressed(&b, &played, &h, &mut Unlucky, false).joker_order, copies_moon, "face-down {down:?}");
            assert_eq!(reference(&b, &played, &h, info, &mut Unlucky, false).joker_order, copies_moon, "face-down {down:?}");
            assert_eq!(joker_order_before_press(&b, &played, &h), copies_moon, "face-down {down:?}");
            // scored on the real cards in that order
            let real = score_arranged(&in_joker_order(&b, &[1, 0, 2]), &played, &h, info, &mut Unlucky, false).score;
            assert_eq!(o.score, real, "face-down {down:?}");
            scores.push(o.score);
        }
        assert!(scores[0] != scores[1], "{scores:?}");
        // face up, the King held makes Baron's copy the order
        let up = vec![Card::new(Rank(13), Suit::Clubs), Card::new(Rank(12), Suit::Clubs), Card::new(Rank(13), Suit::Diamonds)];
        assert_eq!(score(&b, &played, &up, &mut Unlucky, false).joker_order, None);
    }

    #[test]
    fn a_copy_jokers_order_reads_the_hand_the_face_up_played_cards_make() {
        // Blueprint, Droll Joker (+10 mult on a Flush), Joker (+4); four Hearts and a face-down
        // Heart played. Before Play the game names the hand ???? (cardarea.lua
        // `CardArea:parse_highlighted`): the face-up cards make a High Card, where Droll's copy
        // pays nothing and Joker's +4, so Blueprint is set left of Joker. On the real cards (a
        // Flush) Droll's copy would be worth more and the row kept: the order mustn't read what
        // the face-down card turns the hand into (gap 37's review, R2, a played card)
        let mut b = Board::empty();
        b.jokers = ["j_blueprint", "j_droll", "j_joker"].iter().map(|k| mk_joker(k)).collect();
        let hearts = |down: bool| {
            let mut p: Vec<Card> = [2, 5, 9, 13].iter().map(|&r| Card::new(Rank(r), Suit::Hearts)).collect();
            p.push(Card { face_down: down, ..Card::new(Rank(7), Suit::Hearts) });
            p
        };
        let held = vec![Card::new(Rank(3), Suit::Clubs)];
        let played = hearts(true);
        let info = hand::detect(&played, b.rule_flags());
        let copies_joker = |o: &Option<Vec<usize>>| o.as_ref().is_some_and(|o| {
            let at = |j: usize| o.iter().position(|&x| x == j).unwrap();
            at(0) + 1 == at(2)
        });
        let o = score(&b, &played, &held, &mut Unlucky, false);
        assert!(copies_joker(&o.joker_order), "{:?}", o.joker_order);
        assert!(copies_joker(&score_pressed(&b, &played, &held, &mut Unlucky, false).joker_order));
        assert!(copies_joker(&reference(&b, &played, &held, info, &mut Unlucky, false).joker_order));
        assert!(copies_joker(&joker_order_before_press(&b, &played, &held)));
        // scored on the real cards (a Flush) in that order
        let order = o.joker_order.clone().unwrap();
        let real = score_arranged(&in_joker_order(&b, &order), &played, &held, info, &mut Unlucky, false).score;
        assert_eq!(o.score, real);
        // face up, the Flush keeps Blueprint on Droll
        assert_eq!(score(&b, &hearts(false), &held, &mut Unlucky, false).joker_order, None);
    }

    #[test]
    fn a_copy_jokers_order_isnt_told_by_the_face_down_card_through_the_cards_order() {
        // Blueprint, Hanging Chad (retriggers the first scoring card), Cavendish; a Glass King
        // and a Mult King, two Hearts and a face-down card played. Which King goes first is
        // tried on each order's measure (Hanging Chad reads the place): tried on the real hand,
        // a face-down Heart (a Flush) or Club (a Pair) would steer it, and through it where
        // Blueprint is set. The order is the same whichever the card is (gap 37's outside
        // review, 2026-12-17: `kept_order` tried the cards' order on the real hand)
        let mut b = Board::empty();
        b.jokers = ["j_blueprint", "j_hanging_chad", "j_cavendish"].iter().map(|k| mk_joker(k)).collect();
        let played = |suit: Suit| {
            let king = |e: Enhancement| Card { enhancement: Some(e), ..Card::new(Rank(13), Suit::Hearts) };
            vec![
                king(Enhancement::Glass),
                king(Enhancement::Mult),
                Card::new(Rank(2), Suit::Hearts),
                Card::new(Rank(5), Suit::Hearts),
                Card { face_down: true, ..Card::new(Rank(7), suit) },
            ]
        };
        // seen as a Pair, Blueprint stays on Hanging Chad, for either card
        for s in [Suit::Hearts, Suit::Clubs] {
            assert_eq!(score(&b, &played(s), &[], &mut Unlucky, false).joker_order, None, "{s:?}");
            assert_eq!(joker_order_before_press(&b, &played(s), &[]), None, "{s:?}");
        }
    }

    #[test]
    fn copy_joker_fast_path_covers_heap_spill_overflow_misprint_and_lucky_proposal() {
        // 1. A row with many moves (> 32 arrangements, n <= 16): 4 Blueprints + 10 jokers
        let mut b_spill = Board::empty();
        let mut keys = vec!["j_blueprint"; 4];
        keys.extend(["j_joker", "j_cavendish", "j_duo", "j_trio", "j_sly", "j_wily", "j_clever", "j_devious", "j_crafty", "j_mad"]);
        b_spill.jokers = keys.iter().map(|k| mk_joker(k)).collect();
        assert!(copy_arrangements(&b_spill).len() > 32);
        let played = vec![Card::new(Rank(13), Suit::Spades), Card::new(Rank(13), Suit::Hearts)];
        let info = hand::detect(&played, b_spill.rule_flags());
        let ref_o = reference(&b_spill, &played, &[], info, &mut Unlucky, false);
        let got_o = score(&b_spill, &played, &[], &mut Unlucky, false);
        assert_eq!((got_o.score, got_o.joker_order), (ref_o.score, ref_o.joker_order));

        // 2. > INLINE_JOKERS (17 jokers) fallback to `jokers_arranged`
        let mut b_big = Board::empty();
        b_big.jokers = (0..16).map(|_| mk_joker("j_joker")).chain([mk_joker("j_blueprint")]).collect();
        b_big.jokers[0] = mk_joker("j_cavendish");
        let info_big = hand::detect(&played, b_big.rule_flags());
        let ref_big = reference(&b_big, &played, &[], info_big, &mut Unlucky, false);
        let got_big = score(&b_big, &played, &[], &mut Unlucky, false);
        assert_eq!((got_big.score, got_big.joker_order), (ref_big.score, ref_big.joker_order));

        // 3. Base doesn't ask a roll (`base_asked == false`), while MainOnly alt copies Misprint (`p.asked == true`)
        let mut b_mis = Board::empty();
        b_mis.jokers = ["j_blueprint", "j_joker", "j_misprint"].iter().map(|k| mk_joker(k)).collect();
        b_mis.jokers[1].mult = 4.0;
        let info_mis = hand::detect(&played, b_mis.rule_flags());
        let ref_mis = reference(&b_mis, &played, &[], info_mis, &mut Rng::new(7), false);
        let got_mis = score(&b_mis, &played, &[], &mut Rng::new(7), false);
        assert_eq!((got_mis.score, got_mis.joker_order), (ref_mis.score, ref_mis.joker_order));

        // 4. `pre_unlucky_asked == true` with Glass + Lucky card triggering `proposed != (None, None)` on Lucky
        let mut b_gl = Board::empty();
        b_gl.jokers = ["j_blueprint", "j_joker", "j_cavendish"].iter().map(|k| mk_joker(k)).collect();
        let pl_gl = vec![
            Card { enhancement: Some(Enhancement::Glass), ..Card::new(Rank(13), Suit::Spades) },
            Card { enhancement: Some(Enhancement::Lucky), ..Card::new(Rank(13), Suit::Hearts) },
        ];
        let info_gl = hand::detect(&pl_gl, b_gl.rule_flags());
        let ref_gl = reference(&b_gl, &pl_gl, &[], info_gl, &mut Rng::new(11), false);
        let got_gl = score(&b_gl, &pl_gl, &[], &mut Rng::new(11), false);
        assert_eq!((got_gl.score, got_gl.joker_order, got_gl.played_order), (ref_gl.score, ref_gl.joker_order, ref_gl.played_order));
    }

    #[test]
    fn hook_press_with_fast_path_matches_mutating_jokers_and_plain_boards() {
        let played = vec![Card::new(Rank(14), Suit::Spades)];
        let held = [
            Card::new(Rank(11), Suit::Spades),
            Card { enhancement: Some(Enhancement::Steel), ..Card::new(Rank(13), Suit::Hearts) },
            Card::new(Rank(2), Suit::Clubs),
        ];
        for keys in [
            vec!["j_joker"],
            vec!["j_green_joker"],
            vec!["j_ramen"],
            vec!["j_mail"],
            vec!["j_castle"],
            vec!["j_hit_the_road"],
            vec!["j_trading"],
        ] {
            let mut b = Board::empty();
            b.blind.key = "bl_hook".into();
            b.mail_rank = Some(11);
            b.castle_suit = Some(Suit::Spades);
            b.jokers = keys.iter().map(|k| mk_joker(k)).collect();
            if keys[0] == "j_green_joker" {
                b.jokers[0].mult = 6.0;
            }
            // against the discard always made on a board of its own (`Discarded::of` makes none
            // where it would change nothing)
            let info = hand::detect(&played, b.rule_flags());
            for (trace, held) in [(false, &held[..]), (true, &held[..]), (false, &held[..2])] {
                let got = score(&b, &played, held, &mut Unlucky, trace);
                let own = pressed_each(&b, &played, held, info, &mut Unlucky, trace, 2, false);
                assert_eq!(told(&got), told(&own), "Hook mismatch on {keys:?}, trace {trace}, {} held", held.len());
            }
        }
    }
}
