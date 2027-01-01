//! The decisions of the simulated player an analysis has already made (`Decisions`, kept on its
//! `progress::Progress` and gone with it). An analysis plays the same rounds more than once: a race
//! plays on the futures an earlier step did, two stages ask for one board's odds, and two first
//! moves that leave the same hand meet the same deals after it. A decision reads only what
//! `sim::play_round` hands it, so the same again is answered from here: nearly a quarter of an early
//! shop's decisions, 1 in 500 of a late one's (docs/design-history.md H136). Nothing it answers
//! differs from deciding again, and the work counted is the same (`progress::again`).

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::{Arc, Mutex};

use crate::engine::joker::Extra;
use crate::engine::{score, BlindRules, Board, Joker, Kind, Level};
use crate::model::Card;
use crate::sim::{AheadWorth, CounterWorth, JokerWorth, RoundGoals, Use};

/// What a decision reads, as 128 bits: two 64-bit sums, each word folded into both by a step no
/// two words share for one sum before it. Two different decisions meet by chance once in some
/// 10^26 for the million an analysis makes. Each struct is taken apart field by field, so a new
/// field doesn't compile until it's named here (one named `_` that a rule starts to read does).
pub(crate) struct Key(u64, u64);

impl Key {
    /// A key that goes on from what another one read (`halves`)
    pub(crate) fn from(read: (u64, u64)) -> Key {
        Key(read.0, read.1)
    }

    /// What it read, mixed
    pub(crate) fn halves(self) -> (u64, u64) {
        let k = self.done();
        ((k >> 64) as u64, k as u64)
    }

    pub(crate) fn new() -> Key {
        Key(0x243f_6a88_85a3_08d3, 0x1319_8a2e_0370_7344)
    }

    #[inline(always)]
    pub(crate) fn word(&mut self, w: u64) {
        self.0 = (self.0.rotate_left(23) ^ w).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.1 = (self.1.rotate_left(41) ^ w).wrapping_mul(0xd6e8_feb8_6659_fd93);
    }

    #[inline(always)]
    pub(crate) fn num(&mut self, x: f64) {
        self.word(x.to_bits());
    }

    fn text(&mut self, s: &str) {
        self.word(s.len() as u64);
        for c in s.as_bytes().chunks(8) {
            let mut w = [0u8; 8];
            w[..c.len()].copy_from_slice(c);
            self.word(u64::from_le_bytes(w));
        }
    }

    pub(crate) fn cards(&mut self, v: &[Card]) {
        self.word(v.len() as u64);
        v.iter().for_each(|c| self.card(c));
    }

    /// A card as a score reads it: without whether it was played this ante, which only The Pillar
    /// does, by a debuff
    #[inline]
    pub(crate) fn scored(&mut self, c: &Card) {
        self.card(&Card { played_this_ante: false, ..*c });
    }

    #[inline]
    fn card(&mut self, c: &Card) {
        let Card { rank, suit, enhancement, edition, seal, perma_bonus, debuff, face_down, played_this_ante } = *c;
        let or = |x: Option<u8>| x.map_or(0xff, u64::from);
        let w = rank.0 as u64 | (suit as u64) << 8 | or(enhancement.map(|x| x as u8)) << 16 | or(edition.map(|x| x as u8)) << 24 | or(seal.map(|x| x as u8)) << 32 | (debuff as u64) << 40 | (face_down as u64) << 41 | (played_this_ante as u64) << 42;
        if perma_bonus == 0.0 {
            self.word(w);
        } else {
            self.word(w | 1 << 43);
            self.num(perma_bonus);
        }
    }

    fn joker(&mut self, j: &Joker) {
        let Joker { key, kind, edition, debuff, rarity, sell_value, mult, x_mult, t_mult, t_chips, typ, extra, caino_xmult, hands_played_at_create, to_do_hand, yorick_discards, invis_rounds, id, eternal } = j;
        let or = |x: Option<u8>| x.map_or(0xff, u64::from);
        self.text(key);
        self.word(*kind as u64 | or(edition.map(|x| x as u8)) << 16 | (*rarity as u64) << 24 | or(typ.map(|x| x as u8)) << 32 | or(to_do_hand.map(|x| x as u8)) << 40 | (*debuff as u64) << 48 | (*eternal as u64) << 49);
        self.word(*id as u64);
        self.extra(extra);
        for x in [sell_value, mult, x_mult, t_mult, t_chips, caino_xmult, hands_played_at_create, yorick_discards, invis_rounds] {
            self.num(*x);
        }
    }

    fn extra(&mut self, x: &Extra) {
        let Extra { n, chips, chip_mod, mult, xmult, s_mult, suit, odds, size, d_remaining, dollars, every, hand_add, min, max, h_size, discard_sub, discards, faces, increase } = x;
        self.word(suit.map_or(0xff, |x| x as u64));
        for x in [n, chips, chip_mod, mult, xmult, s_mult, odds, size, d_remaining, dollars, every, hand_add, min, max, h_size, discard_sub, discards, faces, increase] {
            self.num(*x);
        }
    }

    fn level(&mut self, l: &Level) {
        let Level { level, chips, mult, s_chips, s_mult, l_chips, l_mult, played, played_this_round, visible } = l;
        for x in [chips, mult, s_chips, s_mult, l_chips, l_mult] {
            self.num(*x);
        }
        for x in [*level, *played, *played_this_round, *visible as i64] {
            self.word(x as u64);
        }
    }

    /// The board as a hand's score reads it (`floors::Scorer`): a count only one joker reads only
    /// where that joker is, a boss's only under it, and nothing the player's choices alone read
    pub(crate) fn scoring(&mut self, b: &Board) {
        let Board { jokers, joker_slots, levels, planets_held, observatory, hands_left, discards_left, discards_used: _, dollars, skips, hands_played, tarots_used, starting_deck_size, playing_cards, deck_remaining, steel_tally, stone_tally, driver_tally, nine_tally: _, planets_used: _, probability, idol, ancient_suit, most_played, blind, planet_slots: _, goals: _, lock_deals: _, mail_rank: _, castle_suit: _, plasma, played_ante: _, ante_over: _, round_resets: _, added_cards: _, pool_flags: _ } = b;
        let kinds = jokers.iter().fold(0u128, |m, j| m | 1 << j.kind as u32);
        let has = |v: &[Kind]| v.iter().any(|&k| kinds >> k as u32 & 1 != 0);
        let or = |x: Option<u8>| x.map_or(0xff, u64::from);
        let sells = has(&[Kind::Swashbuckler]);
        self.word(jokers.len() as u64 | (*observatory as u64) << 32 | (*plasma as u64) << 33);
        for j in jokers {
            let Joker { key, kind, edition, debuff, rarity, sell_value, mult, x_mult, t_mult, t_chips, typ, extra, caino_xmult, hands_played_at_create, to_do_hand, yorick_discards: _, invis_rounds: _, id: _, eternal: _ } = j;
            // (its key only tells the bosses' and the discards' jokers apart: what scores is its kind)
            let _ = key;
            self.word(*kind as u64 | or(edition.map(|x| x as u8)) << 16 | (*rarity as u64) << 24 | or(typ.map(|x| x as u8)) << 32 | or(to_do_hand.map(|x| x as u8)) << 40 | (*debuff as u64) << 48);
            self.extra(extra);
            for x in [mult, x_mult, t_mult, t_chips, caino_xmult, hands_played_at_create, if sells { sell_value } else { &0.0 }] {
                self.num(*x);
            }
        }
        // (how often each was played: Supernova, Obelisk, Card Sharp)
        let counts = has(&[Kind::Supernova, Kind::Obelisk, Kind::CardSharp]);
        for l in levels {
            let Level { level, chips, mult, s_chips, s_mult, l_chips, l_mult, played, played_this_round, visible } = l;
            for x in [chips, mult, s_chips, s_mult, l_chips, l_mult] {
                self.num(*x);
            }
            self.word(*level as u64);
            if counts {
                self.word(*played as u64);
                self.word((*played_this_round as u64) << 1 | *visible as u64);
            }
        }
        if *observatory {
            self.word(planets_held.len() as u64);
            planets_held.iter().for_each(|&h| self.word(h as u64));
        }
        self.num(*probability);
        let mut only = |v: &[Kind], x: u64| if has(v) { self.word(x) };
        only(&[Kind::Dusk, Kind::Acrobat], *hands_left as u64);
        only(&[Kind::MysticSummit, Kind::Banner], *discards_left as u64);
        only(&[Kind::Bull, Kind::Bootstraps], dollars.to_bits());
        only(&[Kind::Throwback], *skips as u64);
        only(&[Kind::Loyalty], *hands_played as u64);
        only(&[Kind::FortuneTeller], *tarots_used as u64);
        only(&[Kind::Erosion], (*starting_deck_size - *playing_cards) as u64);
        only(&[Kind::BlueJoker], *deck_remaining as u64);
        only(&[Kind::SteelJoker], *steel_tally as u64);
        only(&[Kind::StoneJoker], *stone_tally as u64);
        only(&[Kind::DriversLicense], *driver_tally as u64);
        only(&[Kind::Stencil], *joker_slots as u64);
        only(&[Kind::Idol], or(idol.map(|x| x.0)) | or(idol.map(|x| x.1 as u8)) << 8);
        only(&[Kind::Ancient], or(ancient_suit.map(|x| x as u8)));
        let BlindRules { key, disabled, eye_seen, mouth_only, prepped: _ } = blind;
        if !disabled && score::BOSSES_IN_A_SCORE.contains(&key.as_str()) {
            self.text(key);
            self.word(*eye_seen as u64 | or(mouth_only.map(|x| x as u8)) << 16 | or(most_played.map(|x| x as u8)) << 24);
        }
    }

    /// What The Hook's discard reads of the board beside `scoring` (`Board::discard_eating`, and whether
    /// it reads the cards: `score::discard_reads_cards`)
    pub(crate) fn hooked(&mut self, b: &Board) {
        for j in &b.jokers {
            self.text(&j.key);
            self.num(j.yorick_discards);
        }
        self.word((b.discards_used <= 0) as u64 | (b.mail_rank.is_some() as u64) << 1 | (b.castle_suit.is_some() as u64) << 2);
    }

    /// The whole board but what its Mouth deals (`Board::lock_deals`: a board with one isn't kept,
    /// `Decisions`)
    pub(crate) fn board(&mut self, b: &Board) {
        let Board { jokers, joker_slots, levels, planets_held, observatory, hands_left, discards_left, discards_used, dollars, skips, hands_played, tarots_used, starting_deck_size, playing_cards, deck_remaining, steel_tally, stone_tally, driver_tally, nine_tally, planets_used, probability, idol, ancient_suit, most_played, blind, planet_slots, goals, lock_deals: _, mail_rank, castle_suit, plasma, played_ante, ante_over, round_resets, added_cards, pool_flags } = b;
        self.word(jokers.len() as u64);
        jokers.iter().for_each(|j| self.joker(j));
        levels.iter().for_each(|l| self.level(l));
        self.word(planets_held.len() as u64);
        planets_held.iter().for_each(|&h| self.word(h as u64));
        for x in [joker_slots, hands_left, discards_left, discards_used, skips, hands_played, tarots_used, starting_deck_size, playing_cards, deck_remaining, steel_tally, stone_tally, driver_tally, nine_tally, planets_used, planet_slots, &round_resets.0, &round_resets.1, &round_resets.2] {
            self.word(*x as u64);
        }
        self.num(*dollars);
        self.num(*probability);
        let or = |x: Option<u8>| x.map_or(0xff, u64::from);
        self.word(or(idol.map(|x| x.0)) | or(idol.map(|x| x.1 as u8)) << 8 | or(ancient_suit.map(|x| x as u8)) << 16 | or(most_played.map(|x| x as u8)) << 24 | or(*mail_rank) << 32 | or(castle_suit.map(|x| x as u8)) << 40 | (*observatory as u64) << 48 | (*plasma as u64) << 49 | (*ante_over as u64) << 50);
        let BlindRules { key, disabled, eye_seen, mouth_only, prepped } = blind;
        self.text(key);
        self.word(*eye_seen as u64 | or(mouth_only.map(|x| x as u8)) << 16 | (*disabled as u64) << 24 | (*prepped as u64) << 25);
        self.cards(played_ante);
        self.cards(added_cards);
        self.word(pool_flags.len() as u64);
        pool_flags.iter().for_each(|f| self.text(f));
        match goals {
            None => self.word(0),
            Some(g) => self.goals(g),
        }
    }

    fn goals(&mut self, g: &RoundGoals) {
        let RoundGoals { planet, dollar, planet_ahead, dollar_ahead, ahead, per_hand, per_discard, seen, used, no_lookahead, carried, jokers, played_ahead } = g;
        self.word(1 | (*no_lookahead as u64) << 1);
        planet.iter().chain(planet_ahead).chain([dollar, dollar_ahead, ahead, per_hand, per_discard, used]).for_each(|&x| self.num(x));
        self.word(seen.len() as u64);
        for (k, c, x) in seen {
            self.text(k);
            self.card(c);
            self.num(*x);
        }
        self.credit(carried);
        self.word(jokers.len() as u64);
        for w in jokers.iter() {
            let JokerWorth { id, key, start, per, gone, floor, ahead, counter } = w;
            self.word(*id as u64 | (*floor as u64) << 32 | (counter.is_some() as u64) << 33);
            self.text(key);
            start.iter().chain(per).chain([gone]).for_each(|&x| self.num(x));
            if let Some((c, per)) = counter {
                self.num(*c);
                per.iter().for_each(|&x| self.num(x));
            }
            let AheadWorth { up, near, far, knot, gone, lost, counter } = ahead;
            up.iter().chain(near).chain(far).chain(knot).chain([gone]).for_each(|&x| self.num(x));
            self.word(*lost as u64 | (counter.is_some() as u64) << 1);
            if let Some(CounterWorth { start, at }) = counter {
                self.num(*start);
                self.word(at.len() as u64);
                at.iter().for_each(|&(v, s)| {
                    self.num(v);
                    self.num(s);
                });
            }
        }
        self.word(played_ahead.len() as u64);
        for (c, x) in played_ahead.iter() {
            self.card(c);
            self.num(*x);
        }
    }

    /// The best card drawn for each consumable so far (`RoundGoals::carried`, a round's own)
    pub(crate) fn credit(&mut self, v: &[(String, f64)]) {
        self.word(v.len() as u64);
        for (k, x) in v {
            self.text(k);
            self.num(*x);
        }
    }

    /// The consumables held and which of them are used
    pub(crate) fn uses(&mut self, uses: &[Use], used: &[bool]) {
        self.word(uses.len() as u64);
        if uses.is_empty() {
            return;
        }
        // (a few at most, and their effects' own types: told apart by what they print)
        self.text(&format!("{uses:?} {used:?}"));
    }

    fn done(self) -> u128 {
        let mix = |mut x: u64| {
            x = (x ^ x >> 32).wrapping_mul(0xd6e8_feb8_6659_fd93);
            x = (x ^ x >> 32).wrapping_mul(0xd6e8_feb8_6659_fd93);
            x ^ x >> 32
        };
        (mix(self.0) as u128) << 64 | mix(self.1.wrapping_add(self.0)) as u128
    }
}

/// A key is mixed already: its low half is its hash
#[derive(Default)]
struct Low(u64);

impl Hasher for Low {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, _: &[u8]) {
        unreachable!("keys are u128")
    }
    fn write_u128(&mut self, x: u128) {
        self.0 = x as u64;
    }
}

/// What a decision came to: play or throw which places of the hand (`Decisions::of`), and the
/// simulated decisions it counted (`progress::decision`: its look-ahead's too)
#[derive(Clone, Copy)]
pub(crate) struct Known {
    act: u64,
    pub(crate) work: u32,
}

type Shard = Mutex<HashMap<u128, Known, BuildHasherDefault<Low>>>;

const SHARDS: usize = 64;

/// The most decisions kept in a shard: about 64 MB in all, more than any of the timing states
/// makes; past it the rest are decided as if never met
const SHARD_MAX: usize = 1 << 14;

/// The decisions made so far in one analysis, by what they read (`Key`), and what several of them
/// share: what they read of the hand and pile alone
pub(crate) struct Decisions {
    made: Vec<Shard>,
    /// a hand's plans against a pile
    pub(crate) plans: Arc<Latest<crate::sim::Plans>>,
    /// a hand's plays
    pub(crate) plays: Arc<Latest<Vec<crate::sim::HandPlay>>>,
}

impl Default for Decisions {
    fn default() -> Decisions {
        Decisions { made: (0..SHARDS).map(|_| Shard::default()).collect(), plans: Default::default(), plays: Default::default() }
    }
}

/// What was worked out lately, by its key: a place for each, where a later one takes an earlier
/// one's
#[allow(clippy::type_complexity)]
pub(crate) struct Latest<T>(Vec<Mutex<Option<(u128, Arc<T>)>>>);

/// The places there are: an analysis comes back to a deal within the few thousand decisions after it
/// (two in five of them found their plans here, and two in three their plays; with sixteen times the
/// places, half and three in four)
const PLACES: usize = 1 << 12;

impl<T> Default for Latest<T> {
    fn default() -> Latest<T> {
        Latest((0..PLACES).map(|_| Mutex::new(None)).collect())
    }
}

impl<T> Latest<T> {
    fn at(&self, k: u128) -> std::sync::MutexGuard<'_, Option<(u128, Arc<T>)>> {
        self.0[(k >> 64) as usize % PLACES].lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn get(&self, k: u128) -> Option<Arc<T>> {
        self.at(k).as_ref().filter(|x| x.0 == k).map(|x| x.1.clone())
    }

    pub(crate) fn keep(&self, k: u128, v: Arc<T>) {
        // (the one before is dropped once the place is free)
        let _before = self.at(k).replace((k, v));
    }

    pub(crate) fn get_or(&self, k: u128, make: impl FnOnce() -> T) -> Arc<T> {
        self.get(k).unwrap_or_else(|| {
            let v = Arc::new(make());
            self.keep(k, v.clone());
            v
        })
    }
}

impl Decisions {
    fn shard(&self, k: u128) -> std::sync::MutexGuard<'_, HashMap<u128, Known, BuildHasherDefault<Low>>> {
        // (a thread that unwound holding one left it whole: each insert is one step)
        self.made[(k >> 121) as usize % SHARDS].lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(crate) fn get(&self, k: u128) -> Option<Known> {
        self.shard(k).get(&k).copied()
    }

    pub(crate) fn keep(&self, k: u128, v: Known) {
        let mut s = self.shard(k);
        if s.len() < SHARD_MAX {
            s.insert(k, v);
        }
    }
}

/// The key of what `f` reads
pub(crate) fn key(f: impl FnOnce(&mut Key)) -> u128 {
    let mut k = Key::new();
    f(&mut k);
    k.done()
}

impl Known {
    /// Kind `kind` (below 8) on the places `idx`, where they fit (up to 6 places below 256)
    pub(crate) fn new(kind: u8, idx: &[usize], work: u64) -> Option<Known> {
        if idx.len() > 6 || idx.iter().any(|&i| i > 0xff) {
            return None;
        }
        let act = idx.iter().enumerate().fold(kind as u64 | (idx.len() as u64) << 8, |a, (k, &i)| a | (i as u64) << (16 + 8 * k));
        Some(Known { act, work: u32::try_from(work).ok()? })
    }

    /// What `new` was given
    pub(crate) fn of(&self) -> (u8, Vec<usize>) {
        (self.act as u8, (0..(self.act >> 8 & 0xff) as usize).map(|k| (self.act >> (16 + 8 * k) & 0xff) as usize).collect())
    }
}
