//! **Valuation**: what a board, a joker, money or a planet is worth by Ante 8, in one measure.
//!
//! Every board is projected to the end of the run (growers grown, faders faded, perishables
//! that run out gone, planets bought with the money it leaves you) and scored on whole
//! simulated rounds; values are ratios against your board as it is (`l0`). Money is the one
//! channel economy flows through, in two forms: money you hold every ante (rent lowers it)
//! sets how many pack skips, rerolls and planets you buy each ante; one-off money (a price, a
//! sell-back, Temperance) buys them once. Nothing is valued twice.

use std::sync::{Mutex, OnceLock};

use super::{best_with, glass_presence, grow_antes, par_map, sample_hands, seal_planets_a_round, target_race_priced, telescope_hand, UsePrice, TARGET_MAX, Candidate, Ctx, HandShare, Spec, TarotValue};
use crate::engine::HandType;
use crate::data::GameData;
use crate::engine::{Board, Joker, Kind, RunEvent};
use crate::model::Card;
use crate::save::RunState;
use crate::sim::{JokerGrowth, RoundStart, Stats};
use serde::Serialize;
use super::{measured_p, shops_ahead, three_wins, told, BOSS_REROLL_COST, SHOP_ERRORS};

/// Deck changes are small, so they get more rounds than the rest (and the same seeds).
pub(super) const TAROT_ROUNDS: usize = 300;
/// A board without a chips joker will likely find one by Ante 8: the typical find in deck
/// projections is then a +60 Chips joker, so card chips (Bonus, Stone) aren't valued as if
/// that gap stayed open.
const CHIP_JOKERS: &[&str] = &["j_stuntman", "j_bull", "j_banner", "j_scary_face", "j_arrowhead", "j_castle", "j_runner", "j_square",
    "j_wee", "j_ice_cream", "j_blue_joker", "j_sly", "j_wily", "j_clever", "j_devious", "j_crafty", "j_odd_todd", "j_stone", "j_hiker"];

/// A rental's rent at the end of each round you play (card.lua `Card:calculate_rental`,
/// `G.GAME.rental_rate`: $3)
pub(super) const RENT_PER_ROUND: f64 = 3.0;
/// Rent ($3 a round) comes out of the money that would buy planets, rerolls and pack skips:
/// each rental counts as one ante of rent less money held.
pub(super) const RENT_PER_ANTE: f64 = 3.0 * RENT_PER_ROUND;
/// What a joker of cost `cost` (the card's own, whatever you pay: one from a pack is free)
/// sells for: half its cost, at least $1; a rental's cost is $1, so it sells for $1 (card.lua
/// `Card:set_cost`, which sets the sale before a coupon or a tag makes a card free: a shop
/// joker's is the save's `sell_cost`, this for a card the save gives none, a pack's)
pub fn sell_value(cost: i64, rental: bool) -> i64 {
    if rental { 1 } else { (cost / 2).max(1) }
}

/// What a shop asks for a joker of cost `cost`: a rental $1 (card.lua `Card:set_cost`)
pub(super) fn shop_price(cost: i64, rental: bool) -> i64 {
    if rental { 1 } else { cost }
}

/// From stake 8 a joker made for the shop or a pack is a rental 3 times in 10 (game.lua
/// `start_run`: `enable_rentals_in_shop`; common_events.lua `create_card`: a roll over 0.7)
pub(super) const RENTAL_STAKE: u8 = 8;
pub(super) const RENTAL_SHARE: f64 = 0.3;
/// From stake 4 one made there is eternal, from 7 else perishable, each 3 times in 10 on one roll
/// (`enable_eternals_in_shop` over 0.7, `enable_perishables_in_shop` over 0.4 to 0.7), where the
/// joker can be (its center's `eternal_compat`, `perishable_compat`: card.lua `Card:set_eternal`,
/// `Card:set_perishable`; one that can't stays plain); a perishable lasts 5 rounds (game.lua
/// `perishable_rounds`)
pub(super) const ETERNAL_STAKE: u8 = 4;
pub(super) const PERISHABLE_STAKE: u8 = 7;
pub(super) const STICKER_SHARE: f64 = 0.3;
pub(super) const PERISHABLE_ROUNDS: f64 = 5.0;
/// The rounds a joker you'd later replace is held before it's sold (`floor_for`): about an ante
pub(super) const FLOOR_ROUNDS: f64 = 3.0;

/// Your main hand's planet levels an ante (`LongRun::levels_per_ante`, the register's "Planet
/// levels from money held"): this many as a base, one more for each `LEVEL_ABOVE_LINE` of money
/// held above the interest line and for each `LEVEL_BELOW_LINE` an ante of the jokers' money
/// less rent below it, at most `LEVELS_MAX`
pub(super) const BASE_LEVELS: f64 = 0.5;
pub(super) const LEVEL_ABOVE_LINE: f64 = 20.0;
pub(super) const LEVEL_BELOW_LINE: f64 = 18.0;
pub(super) const LEVELS_MAX: f64 = 2.0;
/// A level of your main hand bought with one-off money, or with the money the money's walk
/// leaves at the end (`spend_once`, `fill_split`): about $12 (its planet is only in some shops
/// and packs: a Celestial pack holds it ~1 time in 3, `advise::offered_planets`)
pub(super) const LEVEL_ONCE: f64 = 12.0;

/// The cheapest booster pack ($4: game.lua P_CENTERS, a normal pack): what money pays to open,
/// or skip, one.
pub(super) const PACK_PRICE: f64 = 4.0;
/// Consumables held at the end of a round, besides the planets Blue Seal cards make there: they
/// take slots those planets need (card.lua `Card:get_end_of_round_effect`: a Blue Seal makes its
/// planet only while the consumables held are fewer than the slots). Measured in the calibration
/// log on the rounds that had Blue Seal cards to lose a planet to it: the consumables in each
/// round's first shop, less planets new since the last shop (only Blue Seals make planets at
/// round end): 1 held in 1 of 4 rounds, none in the rest (one run, rounds 10–13, 2 slots; over
/// all 13 rounds it was 7, mostly a Cryptid held while there were no Blue Seals). Taken as the
/// same count however many slots you have.
pub(super) const HELD_AT_ROUND_END: f64 = 1.0 / 4.0;
/// Booster packs an ante: 2 in each shop (game.lua: `for i = 1, 2` in the shop's booster
/// area, not refreshed by a reroll), 3 shops an ante. The most packs that can be skipped.
pub(super) const PACKS_PER_ANTE: f64 = 6.0;
/// Rounds a board's money is measured on, on each of this ante's three plain blinds
/// (`LongRun::money_board`, `advise::plain_rounds_of`): the same rounds for every board, so a joker's
/// money is the difference on the same deals (a joker that rolls, Lucky cards or Bloodstone, shifts
/// the round's later rolls: noise `MONEY_NOISE` stands for)
pub(super) const MONEY_ROUNDS: usize = 32;
/// Money an ante that a measured difference in money must pass to count (`LongRun::money_difference`): below it,
/// what moved is taken as the draws', not the joker's (or the deck change's: `deck_income`)
pub(super) const MONEY_NOISE: f64 = 0.5;

/// What a change makes a round, `with` against `without` (`LongRun::money_board`,
/// `advise::plain_round_cash`: each round's cash, `None` for a loss): the mean of their
/// difference on the rounds both win (a lost round pays nothing that's spent, and a change in
/// which rounds are won isn't money), counted when it's clear of the draws: past `MONEY_NOISE` an
/// ante and `MONEY_CLEAR` standard errors of that mean (on few rounds won the error is large; a
/// joker that pays without changing the play has none). The one measure of a difference in a
/// round's money (whatif's too).
pub(crate) fn money_difference(with: &[Option<f64>], without: &[Option<f64>]) -> f64 {
    let d: Vec<f64> = with.iter().zip(without).filter_map(|(a, b)| Some((*a)? - (*b)?)).collect();
    if d.is_empty() {
        return 0.0;
    }
    let n = d.len() as f64;
    let mean = d.iter().sum::<f64>() / n;
    let se = if d.len() > 1 { (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0) / n).sqrt() } else { f64::INFINITY };
    if (3.0 * mean).abs() > MONEY_NOISE && mean.abs() > MONEY_CLEAR * se { mean } else { 0.0 }
}

/// `decks` with the same ones merged, their chances added, in the order their cards read written
/// out (`{:?}`), whatever order they come in. Each is told by its cards' places among the kinds
/// met, not written out, and taken one at a time: a 32-card face-down hand's sets of targets give
/// 700,000 decks, nearly all alike, which written out took 9 GB. `base`: the deck they change,
/// most of its cards still in their place.
pub(super) fn merged_decks(decks: impl IntoIterator<Item = (f64, Vec<Card>)>, base: &[Card]) -> Vec<(f64, Vec<Card>)> {
    use std::collections::hash_map::Entry;
    let mut kinds: Vec<Card> = vec![];
    let known: Vec<u32> = base.iter().map(|c| place_of_kind(&mut kinds, c)).collect();
    let mut found: std::collections::HashMap<Vec<u32>, (f64, Vec<Card>)> = std::collections::HashMap::new();
    for (w, d) in decks {
        let places = d.iter().enumerate().map(|(i, c)| if base.get(i).is_some_and(|b| b.order_eq(c)) { known[i] } else { place_of_kind(&mut kinds, c) }).collect();
        match found.entry(places) {
            Entry::Occupied(mut e) => e.get_mut().0 += w,
            Entry::Vacant(e) => {
                e.insert((w, d));
            }
        }
    }
    let written: Vec<String> = kinds.iter().map(|c| format!("{c:?}")).collect();
    let mut by_text: Vec<usize> = (0..kinds.len()).collect();
    by_text.sort_by(|&a, &b| written[a].cmp(&written[b]));
    let mut rank = vec![0; kinds.len()];
    by_text.iter().enumerate().for_each(|(r, &k)| rank[k] = r as u32);
    // (a deck that another only adds cards to reads after it: "]" comes after ",")
    let mut merged: Vec<_> = found.into_iter().map(|(v, d)| (v.iter().map(|&k| rank[k as usize]).chain([u32::MAX]).collect::<Vec<u32>>(), d)).collect();
    merged.sort_by(|a, b| a.0.cmp(&b.0));
    merged.into_iter().map(|(_, d)| d).collect()
}

/// `c`'s place among the `kinds` of card met so far (`Card::order_eq`), added when new
pub(super) fn place_of_kind(kinds: &mut Vec<Card>, c: &Card) -> u32 {
    let i = kinds.iter().position(|k| k.order_eq(c)).unwrap_or_else(|| {
        kinds.push(*c);
        kinds.len() - 1
    });
    i as u32
}

/// Which of a change's decks (by their chances) round `i` of start `k` is dealt from
/// (`LongRun::money_board_on`): each start's rounds split between them by their chances, the
/// split turned by a third for each start, so a change with more outcomes than a blind's 32
/// rounds deals other ones in each blind (and one with more than all 96 leaves some undealt,
/// each the money of a share of them: `deck_income` merges the same decks first)
pub(super) fn deck_dealt(decks: &[(f64, Vec<Card>)], k: usize, i: usize) -> usize {
    let total: f64 = decks.iter().map(|(w, _)| w.max(0.0)).sum();
    if decks.len() <= 1 || total <= 0.0 {
        return 0;
    }
    let u = ((i as f64 + 0.5) / MONEY_ROUNDS as f64 + k as f64 / 3.0).fract() * total;
    let mut acc = 0.0;
    for (j, (w, _)) in decks.iter().enumerate() {
        acc += w.max(0.0);
        if u < acc {
            return j;
        }
    }
    decks.len() - 1
}

/// A changed deck's cards against your deck's, to deal them alike (`dealt_order`): for each of
/// your cards, the changed deck's card in its place (the same card, else the one a change made of
/// it: the card left where it was, as a change in place leaves it (`consumable::apply`: an
/// enhancement, a seal, a suit, a rank), else one of the same rank and suit), none where it's
/// gone; and the cards it adds
pub(super) struct Paired {
    place: Vec<Option<usize>>,
    added: Vec<usize>,
}

pub(super) fn pair_decks(yours: &[Card], d: &[Card]) -> Paired {
    let mut place: Vec<Option<usize>> = vec![None; yours.len()];
    let mut taken = vec![false; d.len()];
    // the same card (in its own place first), then the card left in its place, then one of
    // its rank and suit
    let same_card = |a: &Card, b: &Card| a == b;
    let in_place = |_: &Card, _: &Card| true;
    let made_of = |a: &Card, b: &Card| a.rank == b.rank && a.suit == b.suit;
    for (same, anywhere) in [(&same_card as &dyn Fn(&Card, &Card) -> bool, true), (&in_place, false), (&made_of, true)] {
        for j in 0..yours.len() {
            if place[j].is_some() {
                continue;
            }
            let k = (j < d.len() && !taken[j] && same(&yours[j], &d[j]))
                .then_some(j)
                .or_else(|| if anywhere { (0..d.len()).find(|&k| !taken[k] && same(&yours[j], &d[k])) } else { None });
            if let Some(k) = k {
                place[j] = Some(k);
                taken[k] = true;
            }
        }
    }
    Paired { place, added: (0..d.len()).filter(|&k| !taken[k]).collect() }
}

/// Round `i` of start `k`'s deal from changed deck `d` (`seed`): your deck in an order drawn
/// for the round, each card of yours as `d` has it (`pair_decks`; one gone left out), the cards
/// `d` adds at places drawn for the round. Your deck and every change of it are dealt the same
/// cards where they hold them, so their rounds pair (`money_difference`) whatever their size or
/// order: a card added shows only where it's drawn
pub(super) fn dealt_order(d: &[Card], p: &Paired, seed: u64, k: usize, i: usize) -> Vec<Card> {
    let mut rng = crate::engine::Rng::new(seed.wrapping_add(i as u64 * 7919) ^ (k as u64 + 1).wrapping_mul(0x6465_616c));
    let mut order: Vec<usize> = (0..p.place.len()).collect();
    crate::sim::shuffle(&mut order, &mut rng);
    let mut out: Vec<Card> = order.iter().filter_map(|&j| p.place[j].map(|x| d[x])).collect();
    for &a in &p.added {
        let at = rng.below(out.len() + 1);
        out.insert(at, d[a]);
    }
    out
}

/// The mean money of the rounds won (`advise::plain_round_cash`; nothing when none is)
pub(crate) fn won_mean(rounds: &[Option<f64>]) -> f64 {
    let won: Vec<f64> = rounds.iter().flatten().copied().collect();
    if won.is_empty() { 0.0 } else { won.iter().sum::<f64>() / won.len() as f64 }
}

/// What joker `j` pays a round besides how the round is played, over `antes` antes, on board `b`
/// of `run` (`LongRun::payout_besides`; whatif's at 0 antes: this round's rate):
/// `payout_past_interest` and the interest it adds at your money now, a round's measure (the
/// long run's walk pays that interest on the money it holds each round instead: `Projected::rate`)
pub(crate) fn payout_besides(j: &Joker, b: &Board, run: &RunState, antes: f64) -> f64 {
    payout_past_interest(j, b, antes) + run.interest(run.dollars, j.interest_added(), run.interest_cap) as f64
}

/// `payout_besides` but the interest: its round-end payout's rises at the bosses ahead and the
/// sell value a round adds to it
pub(crate) fn payout_past_interest(j: &Joker, b: &Board, antes: f64) -> f64 {
    let mut later = j.clone();
    later.payout_after_bosses(((antes - 1.0) / 2.0 + 1.0 / 3.0).max(0.0));
    later.round_end_dollars(b) - j.round_end_dollars(b) + j.sell_value_a_round()
}

/// Standard errors a measured difference in a round's money must clear to count
/// (`LongRun::money_difference`): it's the draws' otherwise
pub(super) const MONEY_CLEAR: f64 = 2.0;

/// Rerolls money buys: at most this many an ante (on top of the one you'd do anyway)
const REROLLS_BOUGHT_PER_ANTE_MAX: usize = 5;

/// What the `i`-th reroll in a shop costs: the base cost, +$1 for each one before it in the
/// same shop (`G.GAME.current_round.reroll_cost_increase`, reset every shop).
pub(super) fn reroll_cost(base: i64, i: usize) -> i64 {
    base + i as i64
}

/// What a joker that changes a card each round does by Ante 8 (`LongRun::round_decks`)
pub(super) struct RoundChange {
    /// The decks round by round (yours first, then after each round; read by the tests)
    #[cfg_attr(not(test), allow(dead_code))]
    pub decks: Vec<Vec<Card>>,
    /// What they make your run worth, as a deck change
    pub value: f64,
    /// The share of rounds it changes a card in (and takes your first hand)
    pub share: f64,
    /// What a hand fewer every round leaves of the projected score (`hand_cost`)
    pub hand: f64,
}

/// What the projection does with one of your jokers by Ante 8 (`LongRun::build`): the choice
/// that leaves the run most, judged by the run's value
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fate {
    Kept,
    /// A typical find takes its place: its own slot, or the right end (`end`), whichever the
    /// projection scores higher
    Replaced { end: bool },
    /// Sold, no find: its sale counted once, its slot left empty to Ante 8 (the game's limit
    /// unchanged: a find in it is `Replaced`), a Negative's gone with it (card.lua
    /// `Card:remove_from_deck`)
    Sold,
    /// Sold charged (an Invisible Joker, now or once its rounds are held by then:
    /// `LongRun::copies_by_end`): the copy of another of your jokers it makes stands in its slot
    /// (`LongRun::copy_of`)
    Copied,
}

pub(super) struct LongRun<'a> {
    pub ctx: &'a Ctx<'a>,
    pub run: &'a RunState,
    pub data: &'a GameData,
    /// Your jokers' growth in rounds, to Ante 8, and a pool joker's (`Growths`)
    pub growths: &'a Growths,
    pub antes_left: f64,
    /// The interest line (your interest cap in $)
    pub line: f64,
    pub top_hand: Option<crate::engine::HandType>,
    /// What empty slots get filled with (0 ×Mult, 1 Chips, 2 +Mult), slot by slot
    fill_types: Vec<u8>,
    long_spec: Spec,
    mods_now: (i64, i64, i64),
    /// Your round by Ante 8: hand size, hands and discards on your projected board
    /// (`long_spec_for`), what your Blue Seal cards are seen in (`seal_planets_in`); set on
    /// your current projected board before each fate-selection pass so jokers that change the
    /// round count their Blue Seal planets during keep-or-let-go too, and kept at the final
    /// board's round once fates are set
    round: Option<(i64, i64, i64)>,
    /// What the projection does with each of your jokers by Ante 8 (`Fate`): kept, or let go
    /// where that is clearly more than keeping it on the projection's paired rounds
    /// (`compare::clearly_better_ratio`), decided in one ordered pass against the fates already set,
    /// replaced by a typical find (their place or the right end) or sold outright, their money
    /// (income, rent) gone with them
    fates: Vec<Fate>,
    /// Whether `fates` are final (`spare_to_events` caches only once they are)
    fates_set: bool,
    /// Each of your sellable jokers' better way to let it go (`Fate::Replaced` or `Fate::Sold`,
    /// whichever leaves more; a Negative's only `Sold`): what selling it now leads to
    /// (`sold_now`; so not `Copied` for one that isn't charged yet, nor anything else for one that
    /// is); `None` for one that can't be sold or doesn't last
    let_go: Vec<Option<Fate>>,
    /// For an Invisible Joker charged by Ante 8, your jokers it could copy, the one whose copy
    /// leaves the run nearest the average over them first: the game picks one at random, the
    /// projected board holds one (`copy_of`; heuristic)
    copies: Vec<Vec<usize>>,
    /// A typical find's price (`find_price`): what a joker the projection replaces nets is its
    /// sale less this
    find_price: f64,
    /// What the tags you hold pay at the next boss's cash-out (`tags_at_boss`), and the blinds
    /// from here through that boss, its cash-out the last of theirs: on every board's walk
    pub(super) at_boss: (f64, usize),
    /// Your board as it is on the money's walk (`fill_split`): what the walk leaves at the end
    /// there (a board that leaves more buys main-hand planets with the difference, one that
    /// leaves less loses them), the room for them `levels_per_ante`'s cap leaves there (at
    /// `LEVEL_ONCE` a level), and the finds it wants (the benchmark find, the empty slots, the
    /// let-go jokers' replacements) and its one-off money below the line (the projection's
    /// sales): what another board's one-off money and finds are measured against, so a find it
    /// buys or doesn't costs what it costs on the walk. Read on your board on each keep-or-let-go
    /// pass and after the final let-go choices, so the leftover lifts no board's levels by itself
    /// and tops up none to the cap
    left_base: (f64, f64, f64, f64, f64),
    /// Your board's projected score: the baseline every value is a ratio of
    pub l0: f64,
    /// Every slot taken by jokers that last
    pub full: bool,
    /// Baselines with each joker you could sell sold (its sale in the money, on the walk) and a
    /// typical find in its place
    pub sell_base: Vec<Option<f64>>,
    /// Where the long run doesn't see your row full, your jokers that run out before Ante 8 (a
    /// perishable, one the rounds use up, `lasts`; not a Negative's, which takes its own slot
    /// with it): worth nothing by Ante 8, so on the walk of what money past the cap buys each
    /// holds its place until a find takes it or it runs out (`ends`, `advise::swap_yours`)
    pub runs_out: Vec<usize>,
    /// `planet(h)` per hand type, computed once
    planets: OnceLock<Vec<f64>>,
    /// Your deck as it is, projected (`deck_stats`), computed once
    deck_base: OnceLock<crate::sim::Stats>,
    /// The same on fewer rounds (quick screens), by round count
    deck_base_n: Mutex<std::collections::HashMap<usize, crate::sim::Stats>>,
    /// Whether the spare money goes to shop events rather than main-hand levels, by the jokers
    /// bought that grow from events (none: your board's, `spare_to_events`)
    spare_choice: Mutex<std::collections::HashMap<String, bool>>,
    /// The jokers that grow from events on your projected board (`growers`), where the split was
    /// chosen for it: a board with no others is split as yours is, whatever was bought
    spare_yours: Vec<String>,
    /// A joker's decks round by round, by its key (`round_decks`)
    round_decks: Mutex<std::collections::HashMap<String, std::sync::Arc<RoundChange>>>,
    /// The rounds money is measured on (`advise::plain_rounds_of`: your board, this ante's plain
    /// blinds)
    money_rounds: (Board, Vec<RoundStart>),
    /// A board's money round by round on them (`money_board`), by the board
    money: Mutex<std::collections::HashMap<String, std::sync::Arc<Vec<Option<f64>>>>>,
    /// What a round you play pays on your board as it is (`round_money_now`), measured once
    round_money: OnceLock<f64>,
    /// What a round pays your board besides its jokers' money (`round_base`), measured once
    round_base: OnceLock<([f64; 3], f64)>,
    /// What money a board's jokers pay every ante past the planet-level cap buys (`past_cap`):
    /// the shop ranking's `Spending`, valued on another long run of the same state (`None`: not
    /// counted, outside a shop and its packs or where no board's money past the cap differs from
    /// yours: `past_reached`), your board's projected money every ante past the cap (`past_of`)
    /// and `Spending`'s factor there
    past_cap: Option<Spending>,
    past_flow: f64,
    past_base: f64,
    /// Whether, during any keep-or-let-go pass (before or after earlier let-go choices), letting
    /// go a sellable joker moves money past the cap every ante (`past_of`, in whole dollars): for
    /// `past_reached`, so a money joker this long run lets go still opens it
    past_kept: bool,
}

/// A typical find's price: the jokers the shops could offer (`pool`; every joker the game has
/// when it isn't known), each by its rarity's odds (70/25/5, as the stand-ins' types) over that
/// rarity's count, at its price (data/game.json `cost`)
fn find_price(pool: &[String], data: &GameData) -> f64 {
    let all: Vec<String>;
    let keys = if pool.is_empty() {
        all = data.centers.iter().filter(|c| c.set == "Joker" && matches!(c.rarity, Some(1..=3))).map(|c| c.key.clone()).collect();
        &all
    } else {
        pool
    };
    let rarity = |k: &str| data.center(k).and_then(|c| c.rarity).unwrap_or(0).min(3) as usize;
    let mut count = [0usize; 4];
    for k in keys {
        count[rarity(k)] += 1;
    }
    let (mut sum, mut weight) = (0.0, 0.0);
    for k in keys {
        let r = rarity(k);
        let w = [0.0, 0.7, 0.25, 0.05][r] / count[r].max(1) as f64;
        sum += w * data.center(k).map_or(0, |c| c.cost) as f64;
        weight += w;
    }
    if weight > 0.0 { sum / weight } else { 0.0 }
}

/// The k-th weakest joker of a strong Ante 8 board (k = 1, 2, … 5 and past), as a multiple of a
/// typical find in its slot: what a slot held for good gives up (`LongRun::slot_held`).
/// Measured on the owner's late shops, 13 runs, the first saved shop at each run's last ante (8, on
/// two runs 7): each sellable joker's worth by the shop's own sale option (1 / its By Ante 8: the
/// run with it against the run with it let go its better way, what it sells for and the room it
/// leaves counted), weakest first. Medians on the boards of 5-6 slots with at most one eternal 1.0,
/// 1.31, 1.79, 2.18 (5 runs; on the others the eternals sit in the weak slots and only the stronger
/// jokers are measured); the fifth rests on 2 boards. On those runs' last shop instead 1.00, 1.28, 1.66,
/// 2.28, an empty slot taken as a typical find. A heuristic, a fixed table from boards that got that
/// far (docs/design.md gap 27, H113).
pub(super) const ANTE8_SLOTS: [f64; 5] = [1.0, 1.3, 1.8, 2.2, 2.7];
/// Antes left (`antes_left`) from which a slot held for good gives up all of `ANTE8_SLOTS`'
/// worth: a joker bought at Ante 3 or before; later, the share of the run's finds still ahead
/// (`antes_left / ETERNAL_FULL_ANTES`) of what it gives up over a typical find. At the run's last
/// shop half an ante still counts (`antes_left`), though no shop follows (gap 13). A heuristic.
pub(super) const ETERNAL_FULL_ANTES: f64 = 5.5;

/// A joker that holds a slot of your row for good: eternal (card.lua: it can't be sold or
/// destroyed), not a Negative (which brings its own slot, card.lua `Card:add_to_deck`)
pub(super) fn holds_slot_for_good(j: &Joker) -> bool {
    j.eternal && j.edition != Some(crate::model::Edition::Negative)
}

/// Antes left to play to the run's end (the one you're in counted half)
pub(super) fn antes_left(run: &RunState) -> f64 {
    ((run.win_ante - run.ante) as f64 + 0.5).max(0.5)
}

/// Simulated runs of rounds a joker's growth in rounds is measured on (`Growths`)
pub(super) const GROWTH_CHAINS: usize = 16;

/// How the jokers a round changes (`engine::grows_in_rounds`) grow or fade over the run,
/// measured from the simulated player's rounds (`sim::grown_over`) instead of a table: rounds
/// dealt anew from your deck at this ante's three plain targets in turn (no boss's rule or
/// size), 3 an ante, the jokers carried from round to round.
#[derive(Clone)]
pub(super) struct Growths {
    /// The rounds read (`sim::grown_over` checkpoints): one ante (3) and to Ante 8
    pub checkpoints: Vec<usize>,
    /// Rounds to Ante 8 (3 an ante left, `antes_left`)
    pub rounds: usize,
    /// Your jokers' (by place on your board)
    pub owned: Vec<Option<JokerGrowth>>,
    /// A joker the shop could offer, on your board as it is, by key
    pub pool: std::collections::HashMap<String, JokerGrowth>,
    /// How many times more each hand is played by each checkpoint on your board as it is
    /// (`sim::grown_over`; empty: not measured, no joker of yours or on offer grows with
    /// it, `engine::GROWS_BY_PLAYS`; one only in the pool reads today's counts)
    pub plays: Vec<[f64; 12]>,
}

impl Growths {
    pub fn none() -> Growths {
        Growths { checkpoints: vec![], rounds: 0, owned: vec![], pool: Default::default(), plays: vec![] }
    }

    /// Rounds to Ante 8 and the checkpoints read: one ante (or less, near the end) and the end
    pub fn plan(antes_left: f64) -> (usize, Vec<usize>) {
        let rounds = ((3.0 * antes_left).round() as usize).max(1);
        let mut cps = vec![3.min(rounds), rounds];
        cps.dedup();
        (rounds, cps)
    }

    /// `j` as `g` measured it after `rounds` rounds (a checkpoint read; else `None`): its
    /// numbers moved by what the runs added (`JokerGrowth::numbers`), `Some(None)` if used up
    /// (it leaves the board, its slot free). Only for the joker measured (`g.key`): `None` for
    /// anything else put in its place (a typical find).
    pub fn grown(&self, j: &Joker, g: &JokerGrowth, rounds: usize) -> Option<Option<Joker>> {
        if j.key != g.key {
            return None;
        }
        let k = self.checkpoints.iter().position(|&c| c == rounds)?;
        let mut out = j.clone();
        Some(g.numbers(k, j.lasting()).map(|n| {
            out.mult = n[0].max(0.0);
            out.x_mult = n[1].max(1.0);
            out.extra.chips = n[2].max(0.0);
            out
        }))
    }

    /// Whether the runs use up your joker `i` by Ante 8 (in at least half of them)
    pub fn used_up(&self, i: usize) -> bool {
        self.owned.get(i).and_then(|g| g.as_ref()).is_some_and(|g| g.gone.last().is_some_and(|&x| x >= 0.5))
    }

    /// Which of your joker `i`'s numbers (Mult, ×Mult, Chips, as `Joker::lasting` counts them)
    /// the measured rounds moved (`None`: not measured): the ones its own effect changes, so a
    /// step on another (Ride the Bus's ×Mult, which the game reads as a ×Mult joker's) measures
    /// a number no round leaves different
    pub fn moved(&self, i: usize) -> Option<[bool; 3]> {
        let g = self.owned.get(i)?.as_ref()?;
        Some(std::array::from_fn(|f| g.at.iter().any(|a| (a[f] - g.start[f]).abs() > 1e-9)))
    }

    /// Your joker `i` (as `j`: itself, or changed) by Ante 8, if measured
    pub fn owned_by_end(&self, i: usize, j: &Joker) -> Option<Option<Joker>> {
        let g = self.owned.get(i)?.as_ref()?;
        self.grown(j, g, self.rounds)
    }

    /// A pool joker after `rounds` rounds, if measured
    pub fn pool_after(&self, j: &Joker, rounds: usize) -> Option<Option<Joker>> {
        self.grown(j, self.pool.get(&j.key)?, rounds)
    }
}

/// The steps a joker's Mult, ×Mult and Chips are valued on (`LongRun::joker_worth`): about what
/// the jokers a round changes add in a hand or two (Green Joker and Ride the Bus +1 Mult a hand,
/// Spare Trousers +2; Vampire ×0.1 an enhanced card, Lucky Cat ×0.25; Square +4 Chips, Wee +8,
/// Runner +15)
pub(super) const GROWTH_STEPS: [f64; 3] = [2.0, 0.25, 10.0];

/// What an option or event adds to your run, applied to the projected board the same way
/// everywhere (`LongRun::value`).
#[derive(Debug, Clone, Default)]
pub(super) struct Gain {
    /// One-off money (dollars, a price is negative), one budget with the money held (`fill_long`)
    pub money: f64,
    /// Money the next boss's cash-out pays besides (an Investment Tag's), on top of what the tags
    /// you hold pay there (`tags_at_boss`): on the money's walk from then on (`walk`)
    pub at_boss: f64,
    /// Blinds of this ante behind it: played, their cash-out in `money`, or skipped. The next
    /// boss's cash-out comes that many sooner (`walk`), so the two sides of skip or play, one
    /// blind behind each, get your tags' money at the same boss
    pub blinds_behind: usize,
    /// Extra money held every ante (an economy voucher's interest)
    pub held: f64,
    /// Planets used: (hand, how many). Each levels its hand and grows Constellation ×0.1
    /// (card.lua: Constellation grows on every planet used).
    pub planets: Vec<(HandType, f64)>,
    /// Planets used on hands that don't matter here: they only grow Constellation
    pub other_planets: f64,
    /// Levels on every hand, without planets (Black Hole)
    pub all_levels: i64,
    /// Levels on a hand without a planet (an Orbital Tag's: Constellation doesn't grow)
    pub levels: Vec<(HandType, f64)>,
    /// Booster packs skipped (`RunEvent::SkipPack`), shop rerolls (`RunEvent::Reroll`), blinds
    /// skipped (`RunEvent::SkipBlind`, whole ones: the game counts them): what the board grows
    /// from them (`Board::after`)
    pub pack_skips: f64,
    pub rerolls: f64,
    pub blind_skips: f64,
    /// Consumable slots more by Ante 8 (a voucher's, Crystal Ball): the planets your Blue Seal
    /// cards make with them (`LongRun::seal_planets_for`)
    pub consumable_slots: i64,
    /// Rounds a consumable slot is taken for (a money card held to a shop ahead): the planets
    /// your Blue Seal cards make in those rounds with a slot fewer (`LongRun::slot_taken_planets`)
    pub slot_rounds: f64,
    /// Hand size, hands and discards more every round by Ante 8 (a voucher's: Paint Brush,
    /// Grabber, Wasteful): part of the projected round (`LongRun::long_spec_for`), so it's
    /// played with them, and your Blue Seal cards are seen more (`LongRun::seal_planets_for`)
    pub hand_size: i64,
    pub hands: i64,
    pub discards: i64,
    /// One of your jokers (by its place) as this now: what its numbers left at a round's end are
    /// worth (`LongRun::joker_worth`), grown from there as the projection grows it
    pub joker: Option<(usize, Joker)>,
}

impl Gain {
    pub fn money(m: f64) -> Gain {
        Gain { money: m, ..Default::default() }
    }

    /// `n` of `ev`, on top of `self`
    pub fn with_event(mut self, ev: RunEvent, n: f64) -> Gain {
        match ev {
            RunEvent::SkipPack => self.pack_skips += n,
            RunEvent::Reroll => self.rerolls += n,
            RunEvent::SkipBlind => self.blind_skips += n,
        }
        self
    }

    /// What it adds to a round: (hand size, hands, discards), as `Joker::round_mods` counts them
    pub fn round(&self) -> (i64, i64, i64) {
        (self.hand_size, self.hands, self.discards)
    }

    fn events(&self) -> [(RunEvent, f64); 3] {
        [(RunEvent::SkipPack, self.pack_skips), (RunEvent::Reroll, self.rerolls), (RunEvent::SkipBlind, self.blind_skips)]
    }
}

/// What money pays for one `ev`: a pack to skip what the cheapest pack costs (`PACK_PRICE`, as
/// in `Spending`), a reroll a shop's first one (`reroll_cost`); a blind skip isn't bought.
pub(super) fn event_price(run: &RunState, ev: RunEvent) -> Option<f64> {
    match ev {
        RunEvent::SkipPack => Some(PACK_PRICE),
        RunEvent::Reroll => Some(reroll_cost(run.base_reroll_cost, 0).max(1) as f64),
        RunEvent::SkipBlind => None,
    }
}

/// Whether a shop event adds to what the joker scores (Red Card, Flash Card, Throwback)
fn grows_from_events(j: &Joker) -> bool {
    RunEvent::ALL.iter().any(|&ev| j.mult_from(ev) != 0.0 || j.xmult_from(ev) != 0.0)
}

/// The event money buys on `b`, with its price: the one its jokers grow most from per dollar
/// (the first in `RunEvent::ALL` on a tie, never the order the jokers sit in); `None` when
/// none grows. Both money paths use it (`fill_long`): money held and one-off money. Mult per dollar compares +Mult growers only, the only ones money buys
/// growth for now (Red Card, Flash Card); a ×Mult one would need its value measured.
pub(super) fn bought_event(b: &Board, run: &RunState) -> Option<(RunEvent, f64)> {
    let per_dollar = |ev: RunEvent, price: f64| b.jokers.iter().map(|j| j.mult_from(ev)).sum::<f64>() / price;
    RunEvent::ALL
        .into_iter()
        .filter_map(|ev| event_price(run, ev).map(|p| (ev, p)))
        .filter(|&(ev, p)| per_dollar(ev, p) > 0.0)
        .fold(None, |best: Option<(RunEvent, f64)>, (ev, p)| match best {
            Some((b, bp)) if per_dollar(b, bp) >= per_dollar(ev, p) => best,
            _ => Some((ev, p)),
        })
}

/// How many `ev` a `budget` buys in an ante: pack skips at `PACK_PRICE` each (a pack skipped
/// gives up what it holds, so it costs a pack), at most `PACKS_PER_ANTE`; rerolls at the
/// game's price (+$1 for each before it in the same shop: `reroll_cost`), spread over the
/// ante's 3 shops, at most `REROLLS_BOUGHT_PER_ANTE_MAX`. The one place this is counted: the
/// projection (`fill_long`) and the growth label (`grow_one_ante`) both read it.
pub(super) fn events_per_ante(run: &RunState, ev: RunEvent, budget: f64) -> f64 {
    events_bought_for(run, ev, budget).0
}

/// `events_per_ante`, with what they cost
fn events_bought_for(run: &RunState, ev: RunEvent, budget: f64) -> (f64, f64) {
    let budget = budget.max(0.0);
    match ev {
        RunEvent::SkipPack => {
            let n = (budget / PACK_PRICE).floor().min(PACKS_PER_ANTE);
            (n, n * PACK_PRICE)
        }
        RunEvent::Reroll => {
            // the k-th reroll of the ante is the (k / 3)-th in its shop (the one done anyway first)
            let mut spent = 0.0;
            let mut k = 0;
            while k < REROLLS_BOUGHT_PER_ANTE_MAX {
                let price = reroll_cost(run.base_reroll_cost, (k + 1) / 3).max(1) as f64;
                if spent + price > budget {
                    break;
                }
                spent += price;
                k += 1;
            }
            (k as f64, spent)
        }
        RunEvent::SkipBlind => (0.0, 0.0),
    }
}

/// The most of `ev` money buys in an ante: the `PACKS_PER_ANTE` packs the shops hold, or
/// `REROLLS_BOUGHT_PER_ANTE_MAX` rerolls (on top of the one done anyway)
fn event_cap(ev: RunEvent) -> f64 {
    match ev {
        RunEvent::SkipPack => PACKS_PER_ANTE,
        RunEvent::Reroll => REROLLS_BOUGHT_PER_ANTE_MAX as f64,
        RunEvent::SkipBlind => 0.0,
    }
}

/// `l` with `n` levels more (or fewer), added to the chips and Mult already there: a fractional
/// level counts as its share of a level, and one already in `l` (the projection's) is kept
/// (`Level::with_level` recomputes from the base values and would drop it); never below level 1.
pub(super) fn add_levels(l: crate::engine::Level, n: f64) -> crate::engine::Level {
    let floor = l.with_level(1);
    let mut out = l;
    out.chips = (l.chips + l.l_chips * n).max(floor.chips);
    out.mult = (l.mult + l.l_mult * n).max(floor.mult);
    out.level = (l.level as f64 + n).floor().max(1.0) as i64;
    out
}

/// A projected board (`LongRun::project_rent`) and the money held it was projected with,
/// which buys its shop events once its jokers are all in (`LongRun::fill_long`).
#[derive(Clone)]
pub(super) struct Projected {
    board: Board,
    dollars: f64,
    /// The money held it was projected from (before an ante's `flow`; without an economy
    /// voucher's, `board_with`): what pays for the finds first (`walk`)
    held: f64,
    /// Money per ante from the jokers (`income`) minus rent (in `dollars`), and your main hand's level
    /// before the projection's levels: `fill_long` decides what the spare money buys
    pub(super) flow: f64,
    top_base: Option<crate::engine::Level>,
    /// One-off money from the jokers the projection lets go (sold, or replaced by a find: their
    /// sales), in dollars, spent with the option's (`fill_long`); the finds that replace them are
    /// bought on the money's walk (`replaced`, `walk`)
    sales: f64,
    /// Slots a joker sold outright leaves empty to Ante 8 (`Fate::Sold`, not a Negative: the
    /// game's limit stays, so Joker Stencil counts them): no stand-in fills them
    empty: i64,
    /// Typical finds on the board in place of jokers the projection lets go (`Fate::Replaced`),
    /// bought on the money's walk after the empty slots' (`walk`, `fill_split`)
    replaced: i64,
    /// What the projected board changes the run's interest rate by (`Joker::interest_added`: To
    /// the Moon): the joker added's, less your jokers' it doesn't keep as themselves (let go,
    /// run out, or not kept); the money's walk pays the interest at that rate on what it holds
    /// each round (`walk`, `cash_out`)
    pub(super) rate: f64,
}

/// The run's money walked ante by ante to Ante 8 for one projected board (`LongRun::walk`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Walk {
    /// Finds the money pays for, of those wanted (fractional: the last a part of one)
    pub finds: f64,
    /// Money the planets `levels_per_ante` counts on couldn't get, the finds bought first (a
    /// debt, or finds taking it): those levels are not bought
    pub short: f64,
    /// Money left at the end (at most the interest line; below $0 a debt)
    pub left: f64,
    /// Money past the interest line at the ends of the antes, summed: the spare money that
    /// ante, which the levels and events take (`fill_split`), so the walk doesn't save it
    pub spare: f64,
    /// Of the money the boss's cash-out pays besides (`walk`'s `later`), what the walk's money
    /// then leaves past the interest line: spent once, as one-off money past it is now
    /// (`split_once`, `spent_above`)
    pub over: f64,
}

/// The blinds left in this ante, its boss the last (0: its cash-out, the save already on the next
/// ante, before what the boss pays has come)
fn blinds_to_boss(run: &RunState) -> usize {
    run.blinds.iter().filter(|b| matches!(b.state.as_str(), "Select" | "Upcoming" | "Current")).count()
}

/// Whether the next boss's cash-out comes after the run the advice plays (the win ante's boss, or
/// a later one's: `antes_left`'s horizon): money paid there buys nothing
pub(super) fn next_boss_ends(run: &RunState) -> bool {
    run.ante >= run.win_ante && blinds_to_boss(run) > 0
}

/// What the tags you hold pay at the next boss's cash-out (tag.lua `Tag:apply_to_run`, 'eval': an
/// Investment Tag's `dollars`, each its own, on top of the reward and the interest, which doesn't
/// count it), and how many blinds are left through that boss (at least one). Nothing where that
/// boss is the last the advice plays to (`next_boss_ends`)
pub(super) fn tags_at_boss(run: &RunState, data: &GameData) -> (f64, usize) {
    if next_boss_ends(run) {
        return (0.0, 1);
    }
    let left = blinds_to_boss(run).max(1);
    let pays = |k: &String| data.tag(k).filter(|t| t.config.get("type").and_then(|t| t.as_str()) == Some("eval")).and_then(|t| t.config.get("dollars")).and_then(|d| d.as_f64());
    (run.tags.iter().filter_map(pays).sum(), left)
}

impl std::ops::Deref for Projected {
    type Target = Board;
    fn deref(&self) -> &Board {
        &self.board
    }
}

impl std::ops::DerefMut for Projected {
    fn deref_mut(&mut self) -> &mut Board {
        &mut self.board
    }
}

impl<'a> LongRun<'a> {
    pub fn new(ctx: &'a Ctx<'a>, hand_mix: &'a [HandShare], growths: &'a Growths, pool: &[String], per_rarity: [usize; 4], curve: Option<MoneyCurve>) -> LongRun<'a> {
        Self::build(ctx, hand_mix, growths, pool, per_rarity, false, curve)
    }

    /// `new` with your jokers whose growth rounds measure (`engine::grows_in_rounds`) kept
    /// however they project, never let go (`fates`): what they'd be worth if kept and played for, the
    /// round's goals the growth runs are played to again (`advise.rs` `played_for`)
    pub fn played_for(ctx: &'a Ctx<'a>, hand_mix: &'a [HandShare], growths: &'a Growths, pool: &[String], per_rarity: [usize; 4]) -> LongRun<'a> {
        Self::build(ctx, hand_mix, growths, pool, per_rarity, true, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn build(ctx: &'a Ctx<'a>, hand_mix: &'a [HandShare], growths: &'a Growths, pool: &[String], per_rarity: [usize; 4], keep_growers: bool, curve: Option<MoneyCurve>) -> LongRun<'a> {
        let (run, data) = (ctx.run, ctx.data);
        let antes_left = antes_left(run);
        let top_hand = hand_mix.first().and_then(|h| crate::engine::HandType::from_name(&h.hand));
        // What the empty slots get filled with, in proportion to how often the shop offers
        // each type of joker: weighted by rarity odds (70/25/5 split over each rarity's pool),
        // each joker counted as ×Mult, Chips or +Mult from its game data. Common +Mult jokers
        // make a +15 Mult find the likeliest, so the scarce types are what an option adds.
        let fill_types: Vec<u8> = {
            let mut w = [0.0f64; 3]; // ×Mult, Chips, +Mult
            for key in pool {
                let Some(j) = Joker::from_key(key, data) else { continue };
                let r = data.center(key).and_then(|c| c.rarity).unwrap_or(0).min(3) as usize;
                let weight = [0.0, 0.7, 0.25, 0.05][r] / per_rarity[r].max(1) as f64;
                let t = if j.x_mult > 1.0 || j.extra.xmult > 0.0 {
                    0
                } else if j.t_chips > 0.0 || j.extra.chips > 0.0 || j.extra.chip_mod > 0.0 {
                    1
                } else if j.mult > 0.0 || j.t_mult > 0.0 || j.extra.s_mult > 0.0 || j.extra.mult > 0.0 {
                    2
                } else {
                    continue;
                };
                w[t] += weight;
            }
            if w.iter().sum::<f64>() <= 0.0 {
                w = [1.0, 1.0, 1.0];
            }
            // Slot by slot, the type furthest below its share so far
            let total: f64 = w.iter().sum();
            let mut got = [0.0f64; 3];
            (0..8)
                .map(|n| {
                    let t = (0..3).max_by(|&a, &b| (w[a] / total * (n + 1) as f64 - got[a]).total_cmp(&(w[b] / total * (n + 1) as f64 - got[b]))).unwrap_or(0);
                    got[t] += 1.0;
                    t as u8
                })
                .collect()
        };
        // Whole rounds with no target (all hands played, discards and flush chases included),
        // so builds that dig for their hand count the way they're played.
        let long_spec = Spec {
            label: "Ante 8 projection".into(),
            blind_key: String::new(),
            blind_name: String::new(),
            start: RoundStart {
                hand: vec![],
                deck: ctx.fresh_deck.clone(),
                hand_size: run.hand_size,
                hands: run.round_hands,
                discards: run.round_discards,
                scored: 0.0,
                target: 1e300,
                fresh: true,
                later: Some(Default::default()),
                ..Default::default()
            },
            horizon: true,
        };
        // Hand size, hands and discards from the jokers on the projected board: the game's
        // numbers already include what the jokers you own now gave when added (`Joker::round_mods`),
        // so only the difference counts; Burglar's comes as each blind is set, from the board
        // played (`Board::at_blind_set`).
        let mods_now: (i64, i64, i64) = ctx.base.jokers.iter().map(Joker::round_mods).fold((0, 0, 0), |a, m| (a.0 + m.0, a.1 + m.1, a.2 + m.2));
        let mut lr = LongRun {
            ctx,
            run,
            data,
            growths,
            antes_left,
            line: run.interest_cap as f64,
            top_hand,
            fill_types,
            long_spec,
            mods_now,
            round: None,
            fates: vec![Fate::Kept; run.jokers.len()],
            fates_set: false,
            let_go: vec![None; run.jokers.len()],
            copies: vec![vec![]; run.jokers.len()],
            find_price: find_price(pool, data),
            at_boss: tags_at_boss(run, data),
            left_base: (0.0, 0.0, 0.0, 0.0, 0.0),
            l0: 0.0,
            full: false,
            sell_base: vec![],
            runs_out: vec![],
            planets: OnceLock::new(),
            deck_base: OnceLock::new(),
            deck_base_n: Mutex::new(Default::default()),
            round_decks: Mutex::new(Default::default()),
            spare_choice: Mutex::new(Default::default()),
            spare_yours: vec![],
            money_rounds: super::plain_rounds_of(ctx),
            money: Mutex::new(Default::default()),
            round_money: OnceLock::new(),
            round_base: OnceLock::new(),
            past_cap: curve.map(|c| Spending::of(antes_left, c)),
            past_flow: 0.0,
            past_base: 1.0,
            past_kept: false,
        };
        // Each joker you could sell kept, or let go where that is clearly more than keeping it on
        // the projection's paired rounds (`compare::clearly_better_ratio`): replaced by a typical find
        // (not a Negative: its slot goes with it) or sold outright, whichever leaves more
        // (`let_go_projected`: the money recomputed on the board without it, its income and rent
        // gone with it). Decided jointly in an ordered greedy pass: each step commits the single joker
        // whose letting-go raises the projected score most (canonical joker facts break exact
        // ties), then re-evaluates the remaining kept jokers against the board with the committed
        // fates, with `round` set first so jokers changing hand size, hands or discards count
        // their Blue Seal planets too. Once no remaining joker is clearly better let go, the last
        // iteration's `left_base`, `past_base`, `round` and `before` are the final board's.
        // An Invisible Joker charged by Ante 8 is also weighed sold for its copy, on the mean over
        // the jokers it could copy, round by round (`copies_by_end`); one charged already has no
        // other way to go, its copy taking the slot (`Board::sale_copies_of`).
        struct Eval {
            i: usize,
            way: Option<Fate>,
            clear: Option<(Fate, f64)>,
            moved: bool,
            copies: Vec<usize>,
        }
        let mut past_kept = false;
        let mut first_past_flow: Option<f64> = None;
        let mut l0;
        let final_spare = loop {
            let p = lr.project(&|_| true, run.dollars);
            lr.left_base = lr.base_walk(&p);
            lr.set_past_base(&p);
            if let Some(first) = first_past_flow {
                if (lr.past_flow - first).round() != 0.0 {
                    past_kept = true;
                }
            } else {
                first_past_flow = Some(lr.past_flow);
            }
            // (`yours` itself has no Blue Seal round delta against itself: keep `round` unset
            // while `fill_split_with` runs `spare_to_events` on it, then set `round` to `yours`'s)
            lr.round = None;
            let (yours, yours_spare) = lr.fill_split_with(p, &[], None, 0.0, None);
            let (_, s) = yours.at_blind_set(&lr.long_spec_for(&yours, (0, 0, 0)).start);
            lr.round = Some((s.hand_size, s.hands, s.discards));
            let (before, before_rs) = Self::stats_rounds(&lr.long_stats_more(&yours, (0, 0, 0), 0, 0.0), 1.0);
            l0 = before.max(1.0);
            let candidates: Vec<usize> = (0..run.jokers.len())
                .filter(|&i| !run.jokers[i].eternal && (lr.lasts(i) || !lr.copies_by_end(i).is_empty()) && lr.fates[i] == Fate::Kept && !(keep_growers && (crate::engine::grows_in_rounds(&ctx.base.jokers[i].key) || crate::engine::GROWS_BY_PLAYS.contains(&ctx.base.jokers[i].key.as_str()))))
                .collect();
            let evals: Vec<Eval> = par_map(&candidates, |&i| {
                let money = lr.let_go_money(i);
                // Put `Replaced { end: false }` before `Sold` so exact ties (e.g. when the walk
                // can't afford a replacement find) prefer `Replaced` rather than locking the slot
                // permanently empty (`Projected::empty`), matching `sell_base` and downstream money
                let mut ways = Vec::with_capacity(3);
                // (nor one whose sale copies by the next shop, where a sale is next advised; one that
                // runs out leaves its slot by itself)
                let copies_next = super::sale_locks(&ctx.base, run, i).is_some_and(|k| k <= super::first_shop(run));
                if !copies_next && lr.lasts(i) {
                    if !lr.negative(i) {
                        ways.push(Fate::Replaced { end: false });
                        if lr.end_differs(i) {
                            ways.push(Fate::Replaced { end: true });
                        }
                    }
                    ways.push(Fate::Sold);
                }
                let mut best_way: (f64, Option<Fate>) = (f64::NEG_INFINITY, ways.first().copied().or(copies_next.then_some(Fate::Copied)));
                let mut best_clear: Option<(Fate, f64)> = None;
                let mut moved = false;
                let mut seen: Vec<(Option<String>, u64, f64, Vec<f64>)> = Vec::with_capacity(3);
                let mut scored = |p_way: Projected| {
                    let past = lr.past_cap(&p_way);
                    let b = lr.fill_long(p_way, None, 0.0);
                    let key = (serde_json::to_string(&b).ok(), past.to_bits());
                    if let Some((_, _, s, r)) = seen.iter().find(|(k, pb, _, _)| key.0.is_some() && *k == key.0 && *pb == key.1) {
                        (*s, r.clone())
                    } else {
                        let (s, r) = Self::stats_rounds(&lr.long_stats_more(&b, (0, 0, 0), 0, 0.0), past);
                        seen.push((key.0, key.1, s, r.clone()));
                        (s, r)
                    }
                };
                let mut clearly = |way: Fate, score: f64, rs: &[f64]| {
                    if super::compare::clearly_better_ratio(rs, &before_rs) {
                        let gain = if before > 0.0 { score / before } else { score };
                        if best_clear.is_none_or(|(_, g)| gain > g) {
                            best_clear = Some((way, gain));
                        }
                    }
                };
                for way in ways {
                    let p_way = lr.let_go_projected(i, way, money);
                    if way == Fate::Sold {
                        moved = lr.past_moved(&p_way);
                    }
                    let (score, rs) = scored(p_way);
                    if score > best_way.0 {
                        best_way = (score, Some(way));
                    }
                    clearly(way, score, &rs);
                }
                let mut copies = lr.copies_by_end(i);
                if !copies.is_empty() {
                    let made: Vec<(f64, Vec<f64>)> = copies
                        .iter()
                        .map(|&k| {
                            let p = lr.copied_projected(i, k, money);
                            moved |= lr.past_moved(&p);
                            scored(p)
                        })
                        .collect();
                    let n = made.len() as f64;
                    let mean = made.iter().map(|m| m.0).sum::<f64>() / n;
                    let rs: Vec<f64> = (0..made[0].1.len()).map(|r| made.iter().map(|m| m.1[r]).sum::<f64>() / n).collect();
                    clearly(Fate::Copied, mean, &rs);
                    let off: std::collections::HashMap<usize, f64> = copies.iter().zip(&made).map(|(&k, m)| (k, (m.0 - mean).abs())).collect();
                    // (equally near: in the order they came, the jokers' places aside)
                    copies.sort_by(|a, b| off[a].total_cmp(&off[b]));
                }
                Eval { i, way: best_way.1, clear: best_clear, moved, copies }
            });
            past_kept |= evals.iter().any(|e| e.moved);
            for e in &evals {
                lr.let_go[e.i] = e.way;
                lr.copies[e.i] = e.copies.clone();
            }
            let ed_ord = |e: Option<crate::model::Edition>| match e {
                None => 0u8,
                Some(crate::model::Edition::Foil) => 1,
                Some(crate::model::Edition::Holo) => 2,
                Some(crate::model::Edition::Polychrome) => 3,
                Some(crate::model::Edition::Negative) => 4,
            };
            let per_ord = |p: Option<i64>| (p.is_some(), p.map(std::cmp::Reverse));
            let cmp_tie = |a: usize, b: usize| {
                let (sa, sb) = (&run.jokers[a], &run.jokers[b]);
                let (la, lb) = (ctx.base.jokers[a].lasting(), ctx.base.jokers[b].lasting());
                // Order-independent tie-break on exact equal gain (under `max_by`, Greater = let
                // go first): debuffed first, canonical joker facts (perishable with fewer rounds
                // left first, lower edition first), lower current stats first, then slot index
                sa.debuff
                    .cmp(&sb.debuff)
                    .then_with(|| sa.key.cmp(&sb.key))
                    .then_with(|| sa.sell_value.cmp(&sb.sell_value))
                    .then_with(|| sa.rental.cmp(&sb.rental))
                    .then_with(|| per_ord(sa.perishable).cmp(&per_ord(sb.perishable)))
                    .then_with(|| ed_ord(sb.edition).cmp(&ed_ord(sa.edition)))
                    .then_with(|| lb[0].total_cmp(&la[0]))
                    .then_with(|| lb[1].total_cmp(&la[1]))
                    .then_with(|| lb[2].total_cmp(&la[2]))
                    .then_with(|| b.cmp(&a))
            };
            // An Invisible Joker's way is decided once every other joker's is, and none after it:
            // what its copy is worth is read off what the projection does with the joker copied
            // (`copy_fate`), so a joker let go later would change the board it was chosen on
            let copying = |i: usize| !lr.copies[i].is_empty();
            let settled = (0..run.jokers.len()).any(|i| lr.fates[i] == Fate::Copied);
            let best = |of: &dyn Fn(usize) -> bool| {
                evals
                    .iter()
                    .filter(|e| of(e.i))
                    .filter_map(|e| e.clear.map(|(way, gain)| (e.i, way, gain)))
                    .max_by(|a, b| a.2.total_cmp(&b.2).then_with(|| cmp_tie(a.0, b.0)))
            };
            let pick = best(&|i| !copying(i) && !settled).or_else(|| best(&copying));
            match pick {
                Some((i, way, _)) => {
                    lr.fates[i] = way;
                    // (one sold for its copy only once it's charged is let go now the other way)
                    if way != Fate::Copied {
                        lr.let_go[i] = Some(way);
                    }
                }
                None => break yours_spare,
            }
        };
        lr.past_kept = past_kept;
        lr.fates_set = true;
        lr.l0 = l0;
        // The split `yours` already chose on the final pass (with `round = None`) is your board's
        if let Some((yours, choice)) = final_spare {
            lr.spare_choice.lock().unwrap_or_else(std::sync::PoisonError::into_inner).insert(String::new(), choice);
            lr.spare_yours = yours;
        }
        let lasting = (0..run.jokers.len()).filter(|&i| lr.holds_place(i)).count() as i64;
        // (a Negative that doesn't last, or is sold for its copy, takes its slot with it: `project_as`)
        let gone_slots = (0..run.jokers.len()).filter(|&i| (!lr.lasts(i) || lr.fates[i] == Fate::Copied) && lr.negative(i)).count() as i64;
        lr.full = lasting >= ctx.base.joker_slots - gone_slots;
        lr.sell_base = if lr.full {
            par_map(&(0..run.jokers.len()).collect::<Vec<_>>(), |&i| {
                lr.has_sold_base(i).then(|| lr.sold_base(&[i]))
            })
        } else {
            vec![]
        };
        lr.runs_out = if lr.full { vec![] } else { (0..run.jokers.len()).filter(|&i| !lr.holds_place(i) && !lr.negative(i)).collect() };
        lr
    }

    /// Whether this long run keeps or lets go each of your jokers as `other` does (`fates`), with
    /// the same copies on the board (`copy_of`)
    pub fn same_fates(&self, other: &LongRun) -> bool {
        self.fates == other.fates && (0..self.fates.len()).all(|i| self.copy_of(&|_| true, i) == other.copy_of(&|_| true, i))
    }

    /// Your jokers your joker `i` could copy as it's sold charged by Ante 8 (an Invisible Joker,
    /// its rounds held by then and before it perishes: `advise::sale_locks`), in an order their
    /// places don't change
    fn copies_by_end(&self, i: usize) -> Vec<usize> {
        let charged = super::sale_locks(&self.ctx.base, self.run, i).is_some_and(|k| k as f64 <= (3.0 * self.antes_left).round());
        let mut of: Vec<usize> = if charged { (0..self.run.jokers.len()).filter(|&k| k != i).collect() } else { vec![] };
        of.sort_by_cached_key(|&k| super::joker_facts(&self.ctx.base.jokers[k]));
        of
    }

    /// Whether your joker `i`'s place is taken by Ante 8: it lasts, or it's sold for a copy
    /// (`Fate::Copied`) before it runs out
    pub(super) fn holds_place(&self, i: usize) -> bool {
        self.lasts(i) || self.fate(i) == Fate::Copied
    }

    /// The joker of yours whose copy the projected board with the jokers `keep`s holds in place
    /// of your joker `i`, where it's sold for one (`Fate::Copied`): of those kept, the one nearest
    /// the average over the jokers it could copy (`copies`); one the projection lets go counts as
    /// kept, its copy let go with it (`copy_fate`), so selling it now leads to the same board
    fn copy_of(&self, keep: &dyn Fn(usize) -> bool, i: usize) -> Option<usize> {
        let copied = self.fate(i) == Fate::Copied && keep(i);
        self.copies[i].iter().copied().find(|&k| copied && (keep(k) || self.fate(k) != Fate::Kept))
    }

    /// What the projection does by Ante 8 with a copy of your joker `k`: what it does with `k`
    /// (`Fate::Kept` for one it sells for a copy itself, the copy's rounds starting again; a Negative
    /// sold leaves its copy's slot to a find); `None`
    /// where `k` runs out before then, its copy with it
    fn copy_fate(&self, k: usize) -> Option<Fate> {
        self.lasts(k).then(|| match self.fate(k) {
            Fate::Copied => Fate::Kept,
            // (its copy has no edition, so its slot stays: a find's)
            Fate::Sold if self.negative(k) => Fate::Replaced { end: false },
            fate => fate,
        })
    }

    /// The jokers of yours whose copies stand as themselves on the projected board with the jokers
    /// `keep`s (`copy_of`, `copy_fate`)
    fn copies_on(&self, keep: &dyn Fn(usize) -> bool) -> Vec<usize> {
        (0..self.run.jokers.len()).filter_map(|i| self.copy_of(keep, i)).filter(|&k| self.copy_fate(k) == Some(Fate::Kept)).collect()
    }

    /// Your joker `k`'s copy (`Joker::copied`) put on projected board `p`, as the projection holds
    /// `k` itself (`copy_fate`): grown to Ante 8, or sold in its turn, a find in its place or not
    fn put_copy(&self, p: &mut Projected, k: usize) {
        let copy = self.ctx.base.jokers[k].copied();
        match self.copy_fate(k) {
            Some(Fate::Replaced { .. }) => {
                p.sales += copy.sell_value;
                p.replaced += 1;
                p.jokers.push(self.stand_in(1.25, 0.0, 0.0));
            }
            Some(Fate::Sold) => {
                p.sales += copy.sell_value;
                p.empty += 1;
            }
            Some(_) => p.jokers.push(self.grown_yours(k, &copy)),
            None => {}
        }
    }

    /// Your joker `i` (as `j`: itself, changed, or its copy) as it is by Ante 8: measured on the
    /// rounds (`Growths::owned_by_end`), else by the table (`grow_antes`)
    fn grown_yours(&self, i: usize, j: &Joker) -> Joker {
        self.growths.owned_by_end(i, j).flatten().or_else(|| grow_antes(j, self.antes_left).map(|g| g.0)).unwrap_or_else(|| j.clone())
    }

    /// When your joker `i` runs out before Ante 8 (`lasts`), if it does: after how many rounds
    /// from here, and whether it's gone then (used up: its slot free, nothing to sell) or a
    /// perishable left debuffed, which holds its slot and pays its rent until it's sold (card.lua
    /// `Card:calculate_perishable`, `Card:calculate_rental`). One the rounds use up: the first
    /// checkpoint at least half the measured runs have it gone by (`Growths::used_up`)
    pub(super) fn ends(&self, i: usize) -> Option<(usize, bool)> {
        let perishes = self.run.jokers[i].perishable.filter(|&r| (r as f64) < 3.0 * self.antes_left).map(|r| (r.max(0) as usize, false));
        let used = self.growths.used_up(i).then(|| {
            let gone = self.growths.owned[i].as_ref().and_then(|g| g.gone.iter().position(|&x| x >= 0.5));
            (gone.and_then(|k| self.growths.checkpoints.get(k)).copied().unwrap_or(self.growths.rounds), true)
        });
        [perishes, used].into_iter().flatten().min()
    }

    /// Whether your joker `i` is still on your board by Ante 8: not a perishable that runs out
    /// before then (3 rounds an ante), nor one the rounds measured use up (`Growths::used_up`)
    pub fn lasts(&self, i: usize) -> bool {
        self.run.jokers[i].perishable.is_none_or(|r| r as f64 >= 3.0 * self.antes_left) && !self.growths.used_up(i)
    }

    /// What the projection does with your joker `i` (`fates`; all kept until it's decided)
    fn fate(&self, i: usize) -> Fate {
        self.fates.get(i).copied().unwrap_or(Fate::Kept)
    }

    fn negative(&self, i: usize) -> bool {
        self.ctx.base.jokers[i].edition == Some(crate::model::Edition::Negative)
    }

    /// What letting your joker `i` go nets now: its sale (a find in its place is bought on the
    /// money's walk, `Projected::replaced`)
    fn let_go_money(&self, i: usize) -> f64 {
        self.run.jokers[i].sell_value as f64
    }

    /// Your joker `i`'s place among the jokers the projection keeps in theirs (`let_go_score`)
    fn place_of(&self, i: usize) -> usize {
        (0..i).filter(|&k| self.lasts(k) && matches!(self.fate(k), Fate::Kept | Fate::Replaced { end: false })).count()
    }

    /// Whether the right end is another place for a find in place of your joker `i` than its own:
    /// the projected board is arranged as you'd arrange it (`fill_slots`, `Ctx::arranged`), the
    /// same board wherever the find was put, but where a joker is held where it sits
    /// (`engine::PLACE_UNMODELLED`: Ceremonial Dagger, gap 26)
    fn end_differs(&self, i: usize) -> bool {
        let rest = (0..self.run.jokers.len()).filter(|&k| k != i && self.lasts(k) && self.fate(k) != Fate::Sold).count();
        let held = self.ctx.base.jokers.iter().any(|j| crate::engine::PLACE_UNMODELLED.contains(&j.key.as_str()));
        held && self.place_of(i) < rest
    }

    /// The `Projected` state with your joker `i` let go as `way` and `money` one-off sale money
    fn let_go_projected(&self, i: usize, way: Fate, money: f64) -> Projected {
        if let (Fate::Copied, Some(&k)) = (way, self.copies[i].first()) {
            return self.copied_projected(i, k, money);
        }
        let run = self.run;
        let find = self.stand_in(1.25, 0.0, 0.0);
        let mut p = match way {
            // the find's money comes (`project_as`)
            Fate::Replaced { .. } => self.project_as(&|k| k != i, run.dollars, 0.0, None, Some(&find), (0, 0, 0)),
            _ => self.project_as(&|k| k != i, run.dollars, 0.0, None, None, (0, 0, 0)),
        };
        p.sales += money;
        match way {
            Fate::Replaced { end } => {
                let at = if end { p.jokers.len() } else { self.place_of(i).min(p.jokers.len()) };
                p.jokers.insert(at, find);
                p.replaced += 1;
            }
            // (a Negative's slot already gone with it: `project_as`)
            _ if !self.negative(i) => p.empty += 1,
            _ => {}
        }
        p
    }

    /// `let_go_projected` with your joker `i` sold for a copy of your joker `k` (`Fate::Copied`)
    fn copied_projected(&self, i: usize, k: usize, money: f64) -> Projected {
        let (copy, find) = (self.ctx.base.jokers[k].copied(), self.stand_in(1.25, 0.0, 0.0));
        let kept = self.copy_fate(k) == Some(Fate::Kept);
        let added = match self.copy_fate(k) {
            Some(Fate::Kept) => Some(&copy),
            Some(Fate::Replaced { .. }) => Some(&find),
            _ => None,
        };
        let rent = if kept && self.run.jokers[k].rental { RENT_PER_ANTE } else { 0.0 };
        let mut p = self.project_as(&|x| x != i, self.run.dollars, rent, None, added, (0, 0, 0));
        p.sales += money;
        self.put_copy(&mut p, k);
        p
    }

    /// The projected board and `past_cap` factor with your joker `i` let go as `way` (`Sold`: no
    /// find, its slot left empty; `Replaced`: a typical find in its place or at the right end),
    /// the other jokers as the projection holds them, `money` one-off money with their sales
    /// (dollars, one split of the sum by the interest line, `fill_long`: the sale against leaving
    /// is told exactly)
    fn let_go_board(&self, i: usize, way: Fate, money: f64) -> (Board, f64) {
        let p = self.let_go_projected(i, way, money);
        let past = self.past_cap(&p);
        (self.fill_long(p, None, 0.0), past)
    }

    /// The projected score with your joker `i` let go as `way` (`let_go_board`)
    fn let_go_score(&self, i: usize, way: Fate, money: f64) -> f64 {
        let (b, past) = self.let_go_board(i, way, money);
        self.long_score(&b) * past
    }

    /// Your joker `i` sold now, as a ratio of your board's projected score (`l0`): let go its
    /// better way (`let_go`; one that doesn't last to Ante 8 is gone by then anyway, its slot as
    /// the projection leaves it), its sale counted once; where the projection lets it go anyway,
    /// also the round it would be held for until the next shop (`round_flow`). `None`: it can't
    /// be sold (eternal), or the projection doesn't weigh letting it go (a joker that grows in
    /// rounds kept as played for: `played_for`).
    pub fn sold_now(&self, i: usize) -> Option<f64> {
        if self.run.jokers[i].eternal {
            return None;
        }
        let flow = if self.gone_anyway(i) { self.round_flow(i) } else { 0.0 };
        // (one the projection sells for a copy it doesn't make yet: sold now, its slot is free)
        let early = |way: Fate| way == Fate::Copied && !self.ctx.base.sale_copies(i);
        let score = match self.let_go.get(i).copied().flatten() {
            // (the way and slot the projection chose: its value as `l0` holds it)
            Some(way) if !early(way) => self.let_go_score(i, way, self.let_go_money(i) + flow),
            way if way.is_some() || !self.lasts(i) => {
                let mut p = self.project(&|k| k != i, self.run.dollars);
                p.sales += self.run.jokers[i].sell_value as f64 + flow;
                let past = self.past_cap(&p);
                self.long_score(&self.fill_long(p, None, 0.0)) * past
            }
            _ => return None,
        };
        Some(score / self.l0)
    }

    /// Whether the projection has your joker `i` gone by Ante 8 anyway: run out, used up, or let go
    pub fn gone_anyway(&self, i: usize) -> bool {
        !self.lasts(i) || self.fate(i) != Fate::Kept
    }

    /// What holding your joker `i` through the round ahead costs in money: its rent (card.lua
    /// `Card:calculate_rental`, at the end of each round: $3), less the money it makes in that
    /// round on your board as it is (`money_board`, `payout_besides` over the round or so it's
    /// held, as `floor_for`)
    fn round_flow(&self, i: usize) -> f64 {
        let all = |_: usize| true;
        let money = money_difference(&self.money_board(&all, None, (0, 0, 0), true), &self.money_board(&|k| k != i, None, (0, 0, 0), true)) + self.payout_besides(&self.money_rounds.0.jokers[i], self.antes_left.min(1.0));
        if self.run.jokers[i].rental { RENT_PER_ANTE / 3.0 - money } else { -money }
    }

    /// Rent of your rentals that are on the projected board: not one that runs out, nor one the
    /// projection lets go (`fates`: its rent goes with it, as its income does)
    pub fn owned_rent(&self, keep: &dyn Fn(usize) -> bool) -> f64 {
        self.run.jokers.iter().enumerate().filter(|(i, sj)| keep(*i) && self.lasts(*i) && sj.rental && self.fate(*i) == Fate::Kept).count() as f64 * RENT_PER_ANTE
            // (a rental's copy pays its rent too: `Joker::copied`)
            + self.copies_on(keep).into_iter().filter(|&k| self.run.jokers[k].rental).count() as f64 * RENT_PER_ANTE
    }

    /// Planets on the hand that earns most of your points: half a level per ante as a base,
    /// plus more when money sits above the interest line (runs vary from 0 to 10+ levels).
    /// `flow`: money per ante from the jokers minus rent (`dollars` already includes it).
    /// Above the interest line it's in the spare money; the part below the line counts too,
    /// at about $18 an ante for a planet level, so rent costs and income pays even when poor.
    pub fn levels_for(&self, dollars: f64, flow: f64) -> (f64, f64) {
        let per_ante = self.levels_per_ante(dollars, flow, (dollars - self.line).max(0.0));
        (per_ante, per_ante * self.antes_left)
    }

    /// `levels_for` with `to_levels` of the spare money (above the interest line) going to
    /// levels, the rest elsewhere (`fill_long`); money held at `dollars`, `flow` as there
    pub fn levels_per_ante(&self, dollars: f64, flow: f64, to_levels: f64) -> f64 {
        let line = self.line;
        let below = if flow < 0.0 { -(-flow).min((line - dollars).max(0.0)) } else { flow.min((line - (dollars - flow)).max(0.0)) };
        (BASE_LEVELS + to_levels.max(0.0) / LEVEL_ABOVE_LINE + below / LEVEL_BELOW_LINE).clamp(0.0, LEVELS_MAX)
    }

    /// The spare money levels can use before they top out (`levels_per_ante`'s cap of 2)
    fn levels_cap(&self, dollars: f64, flow: f64) -> f64 {
        ((LEVELS_MAX - self.levels_per_ante(dollars, flow, 0.0)) * LEVEL_ABOVE_LINE).max(0.0)
    }

    /// The money your jokers pay every ante on the board projected with the jokers `keep`s
    /// (those that last, one the projection replaces by its typical find, not one it sells:
    /// `fates`), `added`
    /// on it and `more` a round (a `Gain`'s), like rent in reverse: your board's money against
    /// it without the jokers the engine pays money for (`engine::PAYS_MONEY`), and that board's
    /// against yours, each on the same rounds (`money_difference`: so a copy of a money joker,
    /// Blueprint's, is counted once, and goes with the joker it copies), 3 rounds an ante; plus
    /// what they pay besides a round's play but the interest (`payout_past_interest`: the walk
    /// pays that on the money it holds, `Projected::rate`).
    /// With every joker of `added` on the board (one bought, or a pair bought together:
    /// `long_of_pair`).
    fn income(&self, keep: &dyn Fn(usize) -> bool, added: &[&Joker], more: (i64, i64, i64)) -> f64 {
        let jokers = &self.money_rounds.0.jokers;
        let all = |_: usize| true;
        let paid = |i: usize| crate::engine::PAYS_MONEY.contains(&jokers[i].key.as_str());
        let yours = self.money_board(&all, None, (0, 0, 0), false);
        // (a money joker replaced by its find keeps the find in both)
        let unpaid = |i: usize| !(self.on_projection(&all, i) && paid(i));
        let anchor = if (0..jokers.len()).any(|i| !unpaid(i)) { money_difference(&yours, &self.money_board(&unpaid, None, (0, 0, 0), false)) } else { 0.0 };
        let same = added.is_empty() && more == (0, 0, 0) && self.money_mask(keep, false) == self.money_mask(&all, false);
        let change = if same { 0.0 } else { money_difference(&self.money_board_with(keep, added, more, false), &yours) };
        // (the interest they add isn't income: the walk pays it on the money it holds, `Projected::rate`)
        let besides: f64 = (0..jokers.len()).filter(|&i| self.on_projection(keep, i)).chain(self.copies_on(keep)).map(|i| payout_past_interest(&jokers[i], &self.ctx.base, self.antes_left)).sum::<f64>() + added.iter().map(|j| payout_past_interest(j, &self.ctx.base, self.antes_left)).fold(0.0, |a, x| a + x);
        3.0 * (anchor + change + besides)
    }

    /// Whether your joker `i` is on the projected board with the jokers `keep`s as itself: kept,
    /// lasting and not let go (replaced by a typical find or sold: `fates`)
    fn on_projection(&self, keep: &dyn Fn(usize) -> bool, i: usize) -> bool {
        keep(i) && self.lasts(i) && self.fate(i) == Fate::Kept
    }

    /// The money each round pays on your board as it is (`now`), or as the projection holds it
    /// with the jokers `keep`s (one that doesn't last or that it sells left out, one replaced by
    /// its typical find: `fates`), with `added` on it and `more` hand size, hands and discards a round (a
    /// `Gain`'s): the round's cash as the game pays it for how it's played
    /// (`sim::RoundResult::cash`: scoring, discards, the round's end, hands and discards left),
    /// `None` for a round lost, on `MONEY_ROUNDS` of each of this ante's three plain blinds, the
    /// same rounds for every board (`advise::plain_rounds_of`, `advise::plain_round_cash`).
    /// Measured once for each board.
    fn money_board(&self, keep: &dyn Fn(usize) -> bool, added: Option<&Joker>, more: (i64, i64, i64), now: bool) -> std::sync::Arc<Vec<Option<f64>>> {
        self.money_board_on(keep, added.as_slice(), more, now, None)
    }

    /// `money_board` with every joker of `added` on it
    fn money_board_with(&self, keep: &dyn Fn(usize) -> bool, added: &[&Joker], more: (i64, i64, i64), now: bool) -> std::sync::Arc<Vec<Option<f64>>> {
        self.money_board_on(keep, added, more, now, None)
    }

    /// `money_board` with your deck changed to `decks` (`None`: yours), a change's decks by
    /// their chances (one, or a random effect's outcomes, what a face-down card could be): the
    /// same rounds, each dealt from one of them (`deck_dealt`), the jokers that read the deck
    /// counting it (`Board::count_deck`: Cloud 9's 9s, Steel and Stone Joker), what a deck change
    /// makes a round (`deck_income`)
    fn money_board_on(&self, keep: &dyn Fn(usize) -> bool, added: &[&Joker], more: (i64, i64, i64), now: bool, decks: Option<&[(f64, Vec<Card>)]>) -> std::sync::Arc<Vec<Option<f64>>> {
        let (bb, starts) = &self.money_rounds;
        let mask = self.money_mask(keep, now);
        let place = |i: usize| mask.as_bytes()[i] as char;
        let key = format!("{mask} {more:?} {} {}", added.iter().map(|j| serde_json::to_string(j).unwrap_or_default()).collect::<Vec<_>>().join(","), decks.map_or(String::new(), |d| self.decks_key(d)));
        if let Some(m) = self.money.lock().unwrap().get(&key) {
            return m.clone();
        }
        let _u = crate::progress::uncounted();
        let mut b = bb.clone();
        let mut gone: Vec<&Joker> = vec![];
        b.jokers = bb
            .jokers
            .iter()
            .enumerate()
            .filter_map(|(i, j)| match place(i) {
                'k' => Some(j.clone()),
                c => {
                    gone.push(j);
                    (c == 'r').then(|| self.stand_in(1.25, 0.0, 0.0))
                }
            })
            .collect();
        // (the copies the projection sells an Invisible Joker for, `copies_on`, then what's added)
        let copies: Vec<Joker> = if now { vec![] } else { self.copies_on(keep).into_iter().map(|k| bb.jokers[k].copied()).collect() };
        let added: Vec<&Joker> = copies.iter().chain(added.iter().copied()).collect();
        b.jokers.extend(added.iter().map(|j| (*j).clone()));
        // (as you'd arrange it: `Ctx::placed`)
        let b = self.ctx.placed(b);
        let starts: Vec<RoundStart> = starts
            .iter()
            .map(|s| {
                let mut s = super::apply_mods(s, &added, &gone);
                s.hand_size = (s.hand_size + more.0).max(1);
                s.hands = (s.hands + more.1).max(1);
                s.discards = (s.discards + more.2).max(0);
                s
            })
            .collect();
        let pay = (self.run.money_per_hand, self.run.money_per_discard);
        let m = std::sync::Arc::new(match decks {
            None => super::plain_round_cash(&b, &starts, MONEY_ROUNDS, self.ctx.opts.seed, pay),
            Some(d) => {
                let seed = self.ctx.opts.seed;
                let pairs: Vec<Paired> = d.iter().map(|(_, x)| pair_decks(&self.ctx.fresh_deck, x)).collect();
                super::plain_round_cash_dealt(&b, &starts, MONEY_ROUNDS, seed, pay, Some(&|k, i| {
                    let j = deck_dealt(d, k, i);
                    dealt_order(&d[j].1, &pairs[j], seed, k, i)
                }))
            }
        });
        self.money.lock().unwrap().insert(key, m.clone());
        m
    }

    /// Each of your jokers on the money board (`money_board`): '-' left out (not kept, or, for
    /// the projection, gone by Ante 8 or sold), 'r' replaced by its typical find (`fates`), 'k'
    /// itself; then each copy one is sold for that stands there as itself (`copies_on`; one the
    /// projection sells in its turn as that, in its place)
    fn money_mask(&self, keep: &dyn Fn(usize) -> bool, now: bool) -> String {
        let place = |i: usize| {
            if !keep(i) {
                return '-';
            }
            let fate = if now {
                Some(Fate::Kept)
            } else if self.fate(i) == Fate::Copied {
                self.copy_of(keep, i).and_then(|k| self.copy_fate(k)).filter(|&f| f != Fate::Kept)
            } else {
                self.lasts(i).then(|| self.fate(i))
            };
            match fate {
                Some(Fate::Kept) => 'k',
                Some(Fate::Replaced { .. }) => 'r',
                _ => '-',
            }
        };
        let copies = if now { vec![] } else { self.copies_on(keep) };
        (0..self.money_rounds.0.jokers.len()).map(place).collect::<String>() + &copies.iter().map(|k| format!("+{k}")).collect::<String>()
    }

    /// What deck `d` (with `more` hand size, hands and discards a round that come with it:
    /// Ouija's −1 hand size) makes an ante over your deck, as money held every ante: the round's
    /// money on your board as the projection holds it, dealt from `d` against from your deck
    /// (`money_board_on`, `money_difference`: the rounds both win, as the game pays them: Gold
    /// cards held at the end, Gold Seals and Lucky cards scored, the jokers' round-end money on
    /// the deck's cards (Cloud 9), the hands and discards left of a round won faster), 3 rounds
    /// an ante. The one measure of a round's money a joker's is measured by (rule 1).
    /// A change with several decks (`decks`, by their chances) is measured once, each round dealt
    /// from one of them, so its money passes the noise as the change's, not each outcome's.
    pub(super) fn deck_income(&self, decks: impl IntoIterator<Item = (f64, Vec<Card>)>, more: (i64, i64, i64)) -> f64 {
        // (the same decks give the same money whatever order they come in, a deck listed twice
        // once at both chances: so a change's decks, up to the 96 rounds, are each dealt)
        let merged = merged_decks(decks, &self.ctx.fresh_deck);
        if merged.iter().all(|(_, d)| *d == self.ctx.fresh_deck) && more == (0, 0, 0) || merged.is_empty() {
            return 0.0;
        }
        // (against your deck dealt the same way: `dealt_order`)
        let all = |_: usize| true;
        let yours = [(1.0, self.ctx.fresh_deck.clone())];
        3.0 * money_difference(&self.money_board_on(&all, &[], more, false, Some(&merged)), &self.money_board_on(&all, &[], (0, 0, 0), false, Some(&yours)))
    }

    /// A key for a change's decks (`money_board_on`'s cache): a hash of each one's chance and
    /// cards, in their order (a race's pooled decks run to megabytes written out)
    fn decks_key(&self, decks: &[(f64, Vec<Card>)]) -> String {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for (w, d) in decks {
            w.to_bits().hash(&mut h);
            format!("{d:?}").hash(&mut h);
        }
        format!("decks {} {:016x}", decks.len(), h.finish())
    }

    /// What your joker `i` makes a round: the round's money on your board with it against
    /// without it (`money_difference`), and what it pays besides (`payout_besides`)
    #[cfg(test)]
    pub fn owned_money(&self, i: usize) -> f64 {
        let all = |_: usize| true;
        money_difference(&self.money_board(&all, None, (0, 0, 0), false), &self.money_board(&|k| k != i, None, (0, 0, 0), false)) + self.payout_besides(&self.money_rounds.0.jokers[i], self.antes_left)
    }

    /// What joker `j` bought makes a round over `antes` antes on your board projected with the
    /// jokers `keep`s: the round's money with it against without it (`money_difference`), and
    /// what it pays besides (`payout_besides`)
    pub fn added_money(&self, keep: &dyn Fn(usize) -> bool, j: &Joker, antes: f64) -> f64 {
        money_difference(&self.money_board(keep, Some(j), (0, 0, 0), false), &self.money_board(keep, None, (0, 0, 0), false)) + self.payout_besides(j, antes)
    }

    /// What joker `j` pays a round besides how the round is played, over `antes` antes (game
    /// facts in the engine): its round-end payout's rises at the bosses ahead, the mean over the
    /// rounds ahead of the raises paid by then (an ante's Small and Big Blind after the bosses
    /// before it, its boss after its own: (antes − 1)/2 + 1/3; the plain blinds measured have no
    /// boss) (`Joker::payout_after_bosses`: Rocket), the sell value a round adds to it
    /// (`Joker::sell_value_a_round`: Egg; counted as money, as it's sold for it) and the interest
    /// it adds at your money (`Joker::interest_added`: To the Moon)
    fn payout_besides(&self, j: &Joker, antes: f64) -> f64 {
        payout_besides(j, &self.ctx.base, self.run, antes)
    }

    /// What a round you play pays on your board besides its reward and interest: its money on
    /// the rounds won (`money_board` as it is) and the sell value it adds
    /// (`Joker::sell_value_a_round`: Egg, counted as money as `payout_besides` counts it, so the
    /// money's walk spends it before it's sold). Measured once, by whichever caller comes first
    /// while the others wait: nothing `money_board` calls may call it (the wait would be on
    /// itself).
    pub fn round_money_now(&self) -> f64 {
        *self.round_money.get_or_init(|| {
            let _u = crate::progress::uncounted();
            won_mean(&self.money_board(&|_| true, None, (0, 0, 0), true)) + self.ctx.base.jokers.iter().map(Joker::sell_value_a_round).sum::<f64>()
        })
    }

    /// What board `to` makes a round more than board `from`, each your board as it is with your
    /// jokers at its list taken off and its joker put on (`round_money_now`'s measure): the one
    /// difference between them on the rounds both win (`money_difference`, past the draws'
    /// threshold once) and what each joker it adds or takes off pays besides how the round is
    /// played: Egg's sell value a round; Rocket's rise at the bosses isn't counted, here as on
    /// your board (`round_money_now`): the walk pays every round at this ante's rate. To the
    /// Moon's interest isn't money a round but a change to the interest rate, which the walk
    /// carries with the board (`Start::interest`, `cash_out`). The one measure of a
    /// change in a round's money between two boards: `owned_round_money`, `added_round_money`,
    /// `left_round_money` say which two
    fn money_between(&self, to: (&[usize], &[&Joker]), from: (&[usize], &[&Joker])) -> f64 {
        let board = |(off, add): (&[usize], &[&Joker])| self.money_board_with(&|k: usize| !off.contains(&k), add, (0, 0, 0), true);
        let besides = Joker::sell_value_a_round;
        let sells = |off: &[usize]| off.iter().filter_map(|&i| self.money_rounds.0.jokers.get(i)).map(besides).sum::<f64>();
        let adds = |add: &[&Joker]| add.iter().map(|j| besides(j)).fold(0.0, |a, x| a + x);
        money_difference(&board(to), &board(from)) + (adds(to.1) - adds(from.1)) + (sells(from.0) - sells(to.0))
    }

    /// What a round's hand size, hands and discards changed by `more` (a voucher's: Grabber's
    /// hand, Wasteful's discard, Paint Brush's hand size) does to your
    /// board's round money as it is: the board with them against without (`money_board`, past
    /// the draws' threshold once, `money_difference`)
    pub fn more_round_money(&self, more: (i64, i64, i64)) -> f64 {
        if more == (0, 0, 0) {
            return 0.0;
        }
        let all = |_: usize| true;
        money_difference(&self.money_board(&all, None, more, true), &self.money_board(&all, None, (0, 0, 0), true))
    }

    /// What your joker `i` adds to a round's money on your board as it is: your board against it
    /// without `i` (`money_between`). What a board that loses it stops being paid (a sale, a
    /// joker bought in its place, one the money's walk sells for a find)
    pub fn owned_round_money(&self, i: usize) -> f64 {
        if i >= self.money_rounds.0.jokers.len() {
            return 0.0;
        }
        self.money_between((&[], &[]), (&[i], &[]))
    }

    /// What joker `j` (the one on offer, as the shop or the pack has it) put on your board as it
    /// is, without your jokers at `without` (the one it replaces), adds to a round's money there:
    /// that board with it against without it (`money_between`)
    pub fn added_round_money(&self, without: &[usize], j: &Joker) -> f64 {
        self.money_between((without, &[j]), (without, &[]))
    }

    /// What your board with your jokers at `without` taken off and joker `j` put on (a sale: none;
    /// a joker bought into a free slot: no `without`; one bought in place of one sold: both) makes
    /// a round against your board as it is, as one difference (`money_between`): the money a shop
    /// option leaves (`advise::BoardChange::money`). Not a sum of `added_round_money` and the sold
    /// ones' `owned_round_money`: each of those passes the draws' threshold or not on its own, so
    /// a loss that clears it beside a gain that doesn't would count the loss alone
    pub fn left_round_money(&self, without: &[usize], j: Option<&Joker>) -> f64 {
        self.left_round_money_with(without, j.as_slice())
    }

    /// `left_round_money` with every joker of `js` put on (a pair bought together)
    pub fn left_round_money_with(&self, without: &[usize], js: &[&Joker]) -> f64 {
        self.money_between((without, js), (&[], &[]))
    }

    /// The money you hold after a round you play, from `held` before its end: its `rent` off
    /// (card.lua `Card:calculate_rental`, at the round's end in state_events.lua `end_round`,
    /// before the cash-out), then the cash-out (`evaluate_round`): the blind's `reward`, the
    /// interest on what's left (a debt pays none) and what the round pays for how it's played
    /// on your board as it is (`round_money_now`: hands and discards left, the cards' and the
    /// jokers' money, at this ante's plain blinds' rate, a boss's rule not counted). The one
    /// measure of the money a round brings before the shop after it: the money's walk
    /// (`advise::money_value_with`, on the board it holds: `cash_out` with that board's round
    /// money), skip-or-play's play side and an ante's money (`ante_money`). Not as the game:
    /// what the round pays while it's played (scoring, discards, Gold cards held at its end:
    /// `end_round` pays them before the cash-out) earns no interest here, as `sim::RoundResult::money` holds it with the cash-out's (gap 17).
    pub fn cashed_out(&self, held: f64, rent: f64, reward: f64) -> f64 {
        self.cash_out(held, rent, reward, self.round_money_now(), 0.0)
    }

    /// A round's end from `held`: its `rent` off, then the cash-out: the blind's `reward`, the
    /// interest on what's left (a debt pays none) at the run's rate changed by `rate` (a board
    /// with To the Moon taken off or put on: `Start::interest`; the game's
    /// `G.GAME.interest_amount`, card.lua `Card:add_to_deck`, `remove_from_deck`; at a joker's
    /// chance of going, a share of it) and `round`, what the round pays besides
    /// (`cashed_out`, and the finds' walk, `walk`), never below nothing: the game pays no plain
    /// blind less than $0 besides its rent, the rate `round` is measured at (a boss's rule can:
    /// The Tooth's $1 a card played, not counted; a board's round money less a joker's, each
    /// measured on the rounds it wins, can fall below it: a scoring joker sold on a board that
    /// earns little)
    pub(super) fn cash_out(&self, held: f64, rent: f64, reward: f64, round: f64, rate: f64) -> f64 {
        let m = held - rent;
        m + reward + (self.run.interest_amount as f64 + rate).max(0.0) * self.run.interest(m, 1, self.run.interest_cap) as f64 + round.max(0.0)
    }

    /// What an ante of rounds you play brings from `held` with nothing spent: `cashed_out` for
    /// its three blinds in turn (the interest on what's saved by then), your rentals' `rent` off
    /// each round, at the rewards of this ante's blinds whatever their state (an ante's income,
    /// not what's left of this one; one not listed at their mean)
    pub fn ante_money(&self, held: f64, rent: f64) -> f64 {
        let blinds = &self.run.blinds;
        let mean = blinds.iter().map(|b| b.reward as f64).sum::<f64>() / blinds.len().max(1) as f64;
        (0..3).fold(held, |m, k| self.cashed_out(m, rent, blinds.get(k).map_or(mean, |b| b.reward as f64))) - held
    }

    /// What each round of an ante pays your board besides its jokers' money, the money that
    /// pays for the finds (`walk`) with the jokers' (`income`, less rent:
    /// `Projected::flow`): this ante's three blinds' rewards (state_events.lua
    /// `evaluate_round`; one not listed at their mean) and what a round pays your board without
    /// the jokers the engine pays money for (`engine::PAYS_MONEY`: their money is the jokers'
    /// income), on the rounds it wins (`money_board` as it is: hands and discards left, the
    /// cards' money). The interest is the walk's, on the money it has then. Measured once;
    /// nothing `money_board` calls may call it.
    fn round_base(&self) -> ([f64; 3], f64) {
        *self.round_base.get_or_init(|| {
            let _u = crate::progress::uncounted();
            let jokers = &self.money_rounds.0.jokers;
            let unpaid = |i: usize| !crate::engine::PAYS_MONEY.contains(&jokers[i].key.as_str());
            let blinds = &self.run.blinds;
            let mean = blinds.iter().map(|b| b.reward as f64).sum::<f64>() / blinds.len().max(1) as f64;
            let rewards = [0, 1, 2].map(|k| blinds.get(k).map_or(mean, |b| b.reward as f64));
            (rewards, won_mean(&self.money_board(&unpaid, None, (0, 0, 0), true)))
        })
    }

    /// The run's money for one projected board, walked ante by ante to Ante 8 in the cash-out's
    /// order (`cash_out`): from the money held up to the interest line (what's above it is the
    /// spare money the levels and events take every ante, `fill_split`; an economy voucher's
    /// money isn't, for now: `board_with`) and `once`, the one-off money that changes the money
    /// below the line (a price, a sale: `split_once`; a debt is paid back first), `later` (money,
    /// blinds) on top of the cash-out of the first ante's blind so many on, the next boss's
    /// (`tags_at_boss`: no interest on it there, as the game counts it apart; up to the line
    /// it's on the walk, as `once` is; what's past it is `Walk::over`), each round the
    /// jokers' money less rent (`flow`), then this ante's blind's reward, the interest on what's
    /// left (at the run's rate changed by the projected board's, `rate`: a To the Moon it puts
    /// on pays on what the walk holds then, one of yours it lets go stops paying; `flow` holds
    /// none of it, so none counts twice) and what a round pays besides (`round_base`). At each ante's end the money buys the
    /// `want` finds first, at a typical find's price (`find_price`; the money they take earns no
    /// more interest), then the planets `levels_per_ante` counts on below the line (at
    /// `LEVEL_BELOW_LINE` a level, at the money held an ante on, `held` + `flow`, as there) from
    /// what's left, what it can't pay for `short`. What's left at the end pays for a part of the
    /// next find (fractional; whole finds are bought at an ante's end, so rarely a little more
    /// money, a find bought sooner, leaves less interest and a little less by the end); the
    /// rest, `left`, more or less than your board's (`LongRun::left_base`), buys or costs
    /// planets once (`fill_split`). So rent costs the planets first (`levels_per_ante` reads the
    /// money net of rent), then the interest and the finds; a debt takes the finds and
    /// then the planets; on a full board too. A heuristic, in the register.
    pub(super) fn walk(&self, held: f64, once: f64, later: (f64, usize), flow: f64, want: f64, rate: f64) -> Walk {
        let price = self.find_price;
        let levels = LEVEL_BELOW_LINE * self.levels_per_ante(held + flow, flow, 0.0);
        let (rewards, round) = self.round_base();
        let (mut m, mut bought, mut short, mut left, mut spare) = (held.min(self.line) + once, 0.0, 0.0, self.antes_left, 0.0);
        let (mut to_come, mut over) = (later.0, 0.0);
        if price <= 0.0 {
            bought = want.max(0.0);
        }
        while left > 1e-9 {
            // (the last ante a part of one: its share of what an ante brings)
            let share = left.min(1.0);
            let end = rewards.iter().enumerate().fold(m, |m, (k, &r)| {
                let m = self.cash_out(m, -flow / 3.0, r, round, rate);
                // (one-off money, as `once` is: up to the line it's on the walk, what's past it
                // is spent once, `split_once`)
                if to_come == 0.0 || k + 1 < later.1 {
                    return m;
                }
                let below = to_come.min((self.line - m).max(0.0));
                (to_come, over) = (0.0, to_come - below);
                m + below
            });
            m += share * (end - m);
            // the finds first, then the planets from what's left
            if bought < want {
                let n = (m / price).floor().clamp(0.0, want - bought);
                bought += n;
                m -= n * price;
            }
            let paid = (share * levels).min(m.max(0.0));
            short += share * levels - paid;
            m -= paid;
            // (money past the interest line is the spare money the levels and events take every
            // ante, `fill_split`: not saved again here)
            spare += (m - self.line).max(0.0);
            m = m.min(self.line);
            left -= share;
        }
        // (what's left pays for a part of the next find)
        if bought < want {
            let part = (m / price).clamp(0.0, (want - bought).min(1.0));
            bought += part;
            m -= part * price;
        }
        Walk { finds: bought.min(want.max(0.0)), short, left: m, spare, over }
    }

    /// The finds the money pays for on your board as it is (`walk`), of the empty slots it has
    /// besides the one an option is compared in, whose typical find is bought first: (paid for,
    /// slots)
    pub fn your_finds(&self) -> (f64, f64) {
        let p = self.project(&|_| true, self.run.dollars);
        let want = (p.joker_slots - p.empty - p.jokers.len() as i64 - 1).max(0) as f64;
        let w = self.walk(p.held, self.split_once(p.held, p.sales).0, self.at_boss, p.flow, want + 1.0 + p.replaced as f64, p.rate);
        ((w.finds - 1.0).clamp(0.0, want), want)
    }

    /// One-off money `d` (a price is negative) from money held at `held`: the part that changes
    /// the money below the interest line, which the money's walk carries (`walk`: the finds and
    /// planets it buys, the interest it earns), and the part above it, spent once as the spare
    /// money is (`fill_split`)
    fn split_once(&self, held: f64, d: f64) -> (f64, f64) {
        let below = (held + d).min(self.line) - held.min(self.line);
        (below, d - below)
    }

    /// The part of one-off money above the interest line (`split_once`) as money to spend: worth
    /// less the more you have (`spendable`), from the line or the money held, whichever is more
    /// (no interest moves there)
    fn spent_above(&self, held: f64, above: f64) -> f64 {
        let from = held.max(self.line);
        self.spendable(from + above) - self.spendable(from)
    }

    /// `left_base` for your board projected as `p`: the walk `fill_long` takes on it (the
    /// benchmark find, the empty slots, the let-go jokers' replacements), what it leaves at
    /// the end, the room for planets, the finds it wants and its one-off money below the line
    fn base_walk(&self, p: &Projected) -> (f64, f64, f64, f64, f64) {
        let room = (LEVELS_MAX - self.levels_per_ante(p.dollars, p.flow, (p.dollars - self.line).max(0.0))).max(0.0) * self.antes_left * LEVEL_ONCE;
        let want = 1.0 + (p.joker_slots - p.empty - p.jokers.len() as i64 - 1).max(0) as f64 + p.replaced as f64;
        let once = self.split_once(p.held, p.sales).0;
        (self.walk(p.held, once, self.at_boss, p.flow, want, p.rate).left, room, want, once, p.rate)
    }

    /// A typical find's price (`find_price`): what the projection pays for each find
    pub(super) fn find_price(&self) -> f64 {
        self.find_price
    }

    /// Stand-ins for the jokers you'd find over the run: empty slots get ×1.5, +60 Chips and
    /// +15 Mult jokers (`fill_types`) as far as the money pays for them (`walk`), and an
    /// option is compared against a ×1.25 "typical find" in its slot. An assumption, labelled
    /// as one.
    pub fn stand_in(&self, x: f64, m: f64, chips: f64) -> Joker {
        let mut j = Joker::from_key("j_joker", self.data).expect("j_joker in data");
        j.mult = 0.0;
        if x > 1.0 {
            j.kind = Kind::Other;
            j.x_mult = x;
        } else if chips > 0.0 {
            j.kind = Kind::Stuntman;
            j.extra.chip_mod = chips;
        } else {
            j.mult = m;
        }
        j.key = "stand-in".into();
        j
    }

    /// The projected board's score with typical finds (`stand_in`'s ×1.25, the one an option is
    /// compared against) bought free, one for each of `editions` with that edition (`None`: plain):
    /// the first in the option's slot, the rest beside the projection (`fill_long_with`, as a
    /// pair's first joker), so they share one walk's money; on a full row your joker at `sold`
    /// gone, its sale in the money. A Negative brings its slot (card.lua `Card:add_to_deck`). Read
    /// for jokers not seen yet that your tags make (skip-or-play's `jokers_long`): their editions,
    /// and what each past the first adds, measured on typical finds, not on each joker they can be
    /// (heuristic). None at all: your board with no find (a joker that does nothing in the
    /// option's slot: not `l0`, whose benchmark find is pushed past a full row), what a Negative on a
    /// full row is read over. Not `long_of`: a stand-in has no growth or round effect, and these are
    /// several jokers
    pub fn finds_score(&self, editions: &[Option<crate::model::Edition>], sold: Option<usize>) -> f64 {
        let find = |e: Option<crate::model::Edition>| Joker { edition: e, ..self.stand_in(1.25, 0.0, 0.0) };
        let (first, rest) = editions.split_first().map_or((self.stand_in(1.0, 0.0, 0.0), &[][..]), |(&e, rest)| (find(e), rest));
        let back = sold.map_or(0, |i| self.run.jokers[i].sell_value) as f64;
        let p = self.project(&|i| Some(i) != sold, self.run.dollars);
        let past = self.past_cap(&p);
        // (those past the first as jokers of their own, bought already: a `stand-in` beside the
        // projection is a find the walk pays for, `fill_split_with`)
        let pushed: Vec<Joker> = rest.iter().map(|&e| Joker { key: "tag-find".into(), ..find(e) }).collect();
        self.long_score(&self.fill_long_with(p, &pushed, Some(first), back)) * past
    }

    /// The projected board: the jokers kept (by index), grown in rounds (measured, `Growths`;
    /// else `grow_antes`); what
    /// the money you'd hold buys comes with it (`Projected`). `extra_rent`: more rent per ante
    /// (negative: more income), on top of your jokers'.
    pub fn project_rent(&self, keep: &dyn Fn(usize) -> bool, dollars: f64, extra_rent: f64) -> Projected {
        self.project_as(keep, dollars, extra_rent, None, None, (0, 0, 0))
    }

    /// `project_rent` with joker `i` as `j` now (`changed`), grown from there. The money the
    /// jokers pay (`income`) on the board with the jokers kept, `added` (a joker bought: it goes
    /// in its slot in `fill_long`) and `more` (a `Gain`'s round), measured on this ante's rounds.
    pub(super) fn project_as(&self, keep: &dyn Fn(usize) -> bool, dollars: f64, extra_rent: f64, changed: Option<(usize, &Joker)>, added: Option<&Joker>, more: (i64, i64, i64)) -> Projected {
        self.project_with(keep, dollars, extra_rent, changed, added.as_slice(), more)
    }

    /// `project_as` with every joker of `added` on the board (a pair bought together:
    /// `long_of_pair`)
    pub(super) fn project_with(&self, keep: &dyn Fn(usize) -> bool, dollars: f64, extra_rent: f64, changed: Option<(usize, &Joker)>, added: &[&Joker], more: (i64, i64, i64)) -> Projected {
        let (ctx, run) = (self.ctx, self.run);
        let mut b = ctx.base.clone();
        let sold = |i: usize| keep(i) && self.lasts(i) && self.fate(i) == Fate::Sold;
        let copied = |i: usize| keep(i) && self.fate(i) == Fate::Copied;
        b.jokers = ctx
            .base
            .jokers
            .iter()
            .zip(&run.jokers)
            .enumerate()
            .filter(|(i, _)| keep(*i) && self.lasts(*i) && !sold(*i) && !copied(*i) && self.fate(*i) != Fate::Replaced { end: true })
            .map(|(i, (j, _))| {
                let j = changed.filter(|c| c.0 == i).map_or(j, |c| c.1);
                if self.fate(i) == (Fate::Replaced { end: false }) {
                    self.stand_in(1.25, 0.0, 0.0)
                } else {
                    // (one the runs use up doesn't last: left out above, its slot an empty one)
                    self.grown_yours(i, j)
                }
            })
            .collect();
        // a find the projection puts at the right end goes there (`Fate::Replaced`: the slot it
        // was chosen in)
        let at_end = (0..run.jokers.len()).filter(|&i| keep(i) && self.lasts(i) && self.fate(i) == Fate::Replaced { end: true }).count();
        b.jokers.extend((0..at_end).map(|_| self.stand_in(1.25, 0.0, 0.0)));
        // A joker left off the board takes its slot with it when it's Negative (card.lua
        // `Card:remove_from_deck`: the joker limit −1, sold or destroyed); another the projection
        // sells leaves its slot empty (`Fate::Sold`: no find), or a copy in it (`put_copy`, below)
        let n = run.jokers.len();
        let on = |i: usize| keep(i) && self.lasts(i) && !sold(i) && !copied(i);
        b.joker_slots -= (0..n).filter(|&i| !on(i) && self.negative(i)).count() as i64;
        let empty = (0..n).filter(|&i| sold(i) && !self.negative(i)).count() as i64;
        // (each joker it lets go is sold, replaced by a find or not: its sale once, the find
        // bought on the money's walk)
        let let_go = |i: usize| keep(i) && self.holds_place(i) && self.fate(i) != Fate::Kept;
        let sales: f64 = (0..n).filter(|&i| let_go(i)).map(|i| self.let_go_money(i)).sum();
        let replaced = (0..n).filter(|&i| let_go(i) && matches!(self.fate(i), Fate::Replaced { .. })).count() as i64;
        let rent = self.owned_rent(keep) + extra_rent;
        let flow = self.income(keep, added, more) - rent;
        let held = dollars;
        let dollars = dollars + flow;
        // the hands' times played, as the runs' rounds move them by Ante 8 (Supernova)
        if let Some(plays) = self.growths.plays.last() {
            for (l, n) in b.levels.iter_mut().zip(plays) {
                l.played += n.round() as i64;
            }
        }
        let top_base = self.top_hand.map(|top| b.levels[top as usize]);
        if let (Some(top), Some(l)) = (self.top_hand, top_base) {
            b.levels[top as usize] = self.top_level(l, dollars, flow, (dollars - self.line).max(0.0));
        }
        let rate = added.iter().copied().chain(self.copies_on(keep).into_iter().map(|k| &ctx.base.jokers[k])).map(|j| j.interest_added() as f64).fold(0.0, |a, x| a + x) - (0..n).filter(|&i| !self.on_projection(keep, i)).map(|i| ctx.base.jokers[i].interest_added() as f64).sum::<f64>();
        let mut p = Projected { board: b, dollars, flow, held, top_base, sales, empty, replaced, rate };
        for k in (0..n).filter_map(|i| self.copy_of(keep, i)) {
            self.put_copy(&mut p, k);
        }
        p
    }

    /// What one more Mult, ×Mult and Chip on joker `i` (the numbers `Joker::lasting` counts,
    /// stepped from where they are now; only those its rounds move, `Growths::moved`, the rest
    /// nothing) is worth by Ante 8 (`value`, less 1), each measured on a
    /// step of its own (`GROWTH_STEPS`) and never below nothing (more never scores less), and
    /// what losing it is worth: its place to a typical find, the benchmark it's kept against
    /// (`fates`; a Negative's slot goes with it: no find), clamped at most nothing (≤ 0) so a
    /// joker kept inside the projection's noise never rewards destroying it. Nothing for a joker
    /// the projection drops (a perishable that runs out) or lets go (replaced or sold, not
    /// eternal).
    pub fn joker_worth(&self, i: usize) -> ([f64; 3], f64) {
        if !self.lasts(i) || self.fate(i) != Fate::Kept {
            return ([0.0; 3], 0.0);
        }
        let j = &self.ctx.base.jokers[i];
        let fields = self.growths.moved(i).unwrap_or([true; 3]);
        let per = par_map(&[0, 1, 2], |&f| {
            if !fields[f] {
                return 0.0;
            }
            let mut c = j.clone();
            match f {
                0 => c.mult += GROWTH_STEPS[0],
                1 => c.x_mult += GROWTH_STEPS[1],
                _ => c.extra.chips += GROWTH_STEPS[2],
            }
            ((self.value(&Gain { joker: Some((i, c)), ..Default::default() }) - 1.0) / GROWTH_STEPS[f]).max(0.0)
        });
        // (destroyed: no sale)
        // (a Negative's slot goes with it; another's takes a find, where the projection would put one)
        let way = match self.let_go.get(i).copied().flatten() {
            _ if self.negative(i) => Fate::Sold,
            Some(r @ Fate::Replaced { .. }) => r,
            _ => Fate::Replaced { end: false },
        };
        // (losing a kept joker never pays: a joker kept inside the projection's noise could
        // still have a slightly positive mean without it, which must not reward destroying it)
        let gone = (self.let_go_score(i, way, 0.0) / self.l0 - 1.0).min(0.0);
        ([per[0], per[1], per[2]], gone)
    }

    /// Whether the projection lets your joker `i` go by Ante 8: replaced by a typical find or
    /// sold (`fates`)
    pub fn is_let_go(&self, i: usize) -> bool {
        self.fate(i) != Fate::Kept
    }

    /// Whether the projection sells your joker `i` outright by Ante 8 (`Fate::Sold`)
    pub fn is_sold(&self, i: usize) -> bool {
        self.fate(i) == Fate::Sold
    }

    /// The joker of yours whose copy the projection sells your joker `i` for by Ante 8
    /// (`Fate::Copied`)
    pub fn sold_for_copy(&self, i: usize) -> Option<usize> {
        self.copy_of(&|_| true, i)
    }

    /// Whether your joker `i`'s place holds more than a typical find or nothing by Ante 8: itself,
    /// or the copy it's sold for (`copies_on`)
    fn stands(&self, i: usize) -> bool {
        // (one that runs out is `Kept` too: `lasts` is the callers' to ask)
        self.fate(i) == Fate::Kept || self.sold_for_copy(i).is_some_and(|k| self.copy_fate(k) == Some(Fate::Kept))
    }

    /// Your board by Ante 8 with your joker `i` in its place as one bought there is (`long_of`,
    /// at its sale value, so the sale nets nothing), grown as `l0` grows yours; the copy it's sold
    /// for where the projection does that (`stands`)
    fn in_its_place(&self, i: usize) -> f64 {
        let (j, of) = match self.sold_for_copy(i) {
            Some(k) => (self.ctx.base.jokers[k].copied(), k),
            None => (self.ctx.base.jokers[i].clone(), i),
        };
        let g = Some(self.grown_yours(of, &j));
        self.long_of_grown(&j, g, Some(i), self.run.jokers[i].sell_value, self.run.jokers[of].rental)
    }

    /// What the numbers your jokers a round changes (`engine::CHANGE_IN_ROUND`) are left with at a
    /// round's end are worth (`joker_worth`), for `sim::RoundGoals::jokers`, on `board` (the
    /// round's: a joker debuffed there changes nothing); a joker worth nothing either way (one the
    /// projection drops or replaces) isn't followed. `floor`: whether a fall costs at most losing
    /// the joker (`JokerWorth::floor`; without it, only what its numbers are worth counts, so one
    /// worth only its loss, Seltzer, isn't followed). With `ahead` (Best play's round), each also
    /// counts what its numbers and losing it do in the blinds still ahead in this ante
    /// (`Ahead::joker`, kept apart from its Ante 8 worth: `sim::JokerWorth::of`): one the
    /// projection drops or replaces by Ante 8 too, as it's on your board for those blinds; and
    /// each joker's counter a round moves (`Joker::counter`, `Ahead::counter`: Loyalty Card's,
    /// Yorick's, Seltzer's), which counts by Ante 8 only as progress toward a step of the
    /// joker's numbers (`Joker::counter_lasting`: Yorick's)
    pub fn round_worths(&self, floor: bool, ahead: Option<&Ahead>, board: &Board) -> Vec<crate::sim::JokerWorth> {
        let jokers = &self.ctx.base.jokers;
        // and those with a counter a round moves (`Joker::counter`), in the blinds ahead only
        let numbers = |i: usize| crate::engine::CHANGE_IN_ROUND.contains(&jokers[i].key.as_str());
        let counter = |i: usize| ahead.is_some() && jokers[i].counter(self.ctx.base.hands_played).is_some();
        let changed: Vec<usize> = (0..jokers.len()).filter(|&i| !board.jokers.get(i).is_some_and(|j| j.debuff) && (numbers(i) || counter(i))).collect();
        let worth = par_map(&changed, |&i| {
            let (per, gone) = if numbers(i) { self.joker_worth(i) } else { ([0.0; 3], 0.0) };
            let ahead = ahead.map(|a| {
                let w = if numbers(i) { a.joker(i, self.growths.moved(i).unwrap_or([true; 3])) } else { Default::default() };
                crate::sim::AheadWorth { counter: a.counter(i), ..w }
            });
            (per, gone, ahead.unwrap_or_default())
        });
        changed
            .iter()
            .zip(worth)
            .filter(|(_, (per, gone, a))| per.iter().any(|&x| x > 0.0) || a.counts() || (floor && *gone != 0.0))
            .map(|(&i, (per, gone, ahead))| crate::sim::JokerWorth::new(&jokers[i], self.ctx.base.hands_played, per, gone, floor, ahead))
            .collect()
    }

    /// Whether the projection carries how often each hand is played by Ante 8 (`Growths::plays`)
    pub fn counts_plays(&self) -> bool {
        !self.growths.plays.is_empty()
    }

    /// The round's goals as this projection values them (`sim::RoundGoals`), for Best play's
    /// rounds and the growth runs played to them (`advise.rs` `played_for`): a Blue Seal's planet
    /// by hand when `planets` (the hand played last: `planet`), a dollar won at `dollar`, a hand
    /// left at the run's money per hand, and the jokers a round changes (`round_worths`, `floor`,
    /// on `board`). With `ahead` (Best play's round), each also counts what it does in the blinds
    /// still ahead in this ante (`Ahead`: a planet's level, a dollar, the jokers' numbers, as
    /// shifts from the chance there, `RoundGoals::ahead`), and so does each card of `hand` and the
    /// draw pile played where a blind ahead reads what was played (`Ahead::played`, The Pillar). Cards worth
    /// drawing (`seen`) are Best play's own.
    pub fn round_goals(&self, planets: bool, dollar: f64, floor: bool, ahead: Option<&Ahead>, board: &Board, (hand, pile): (&[Card], &[Card])) -> crate::sim::RoundGoals {
        let (planet, planet_ahead): (Vec<f64>, Vec<f64>) = if planets {
            let ahead_levels = ahead.map_or(vec![0.0; 12], |a| par_map(&HandType::ALL, |&h| a.level(h)));
            (HandType::ALL.iter().map(|&h| (self.planet(h) - 1.0).max(0.0)).collect(), ahead_levels)
        } else {
            (vec![0.0; 12], vec![0.0; 12])
        };
        let dollar_ahead = ahead.map_or(0.0, |a| a.dollar());
        let jokers = self.round_worths(floor, ahead, board);
        let played_ahead = ahead.map_or(vec![], |a| a.played(hand, pile));
        // the chance the shifts are taken from, once one counts
        let counted = dollar_ahead > 0.0 || planet_ahead.iter().any(|&x| x > 0.0) || jokers.iter().any(|w| w.ahead.counts()) || !played_ahead.is_empty();
        let base = ahead.filter(|_| counted).map_or(0.0, |a| a.base());
        crate::sim::RoundGoals {
            planet: std::array::from_fn(|i| planet[i]),
            dollar,
            planet_ahead: std::array::from_fn(|i| planet_ahead[i]),
            dollar_ahead,
            ahead: base,
            per_hand: self.run.money_per_hand,
            per_discard: self.run.money_per_discard,
            jokers: std::sync::Arc::new(jokers),
            played_ahead: std::sync::Arc::new(played_ahead),
            ..Default::default()
        }
    }

    /// Your main hand's level by Ante 8 with money held at `dollars`, `to_levels` of the spare
    /// money going to levels (`levels_per_ante`)
    fn top_level(&self, l: crate::engine::Level, dollars: f64, flow: f64, to_levels: f64) -> crate::engine::Level {
        add_levels(l, self.levels_per_ante(dollars, flow, to_levels) * self.antes_left)
    }

    pub fn project(&self, keep: &dyn Fn(usize) -> bool, dollars: f64) -> Projected {
        self.project_rent(keep, dollars, 0.0)
    }

    /// One-off money spent once: `once` grows Constellation through the planets it buys, and
    /// `levels` (dollars at `LEVEL_ONCE` a level, `fill_long`) buys planets for your main hand.
    fn spend_once(&self, b: &mut Board, once: f64, levels: f64) {
        // A level of your main hand `LEVEL_ONCE`; any planet about $4, and each one used grows
        // Constellation by ×0.1.
        for j in b.jokers.iter_mut().filter(|j| j.key == "j_constellation") {
            j.x_mult = (j.x_mult + 0.1 * once / 4.0).max(1.0);
        }
        if let Some(top) = self.top_hand {
            // (a fractional level counts: rounding made any small purchase cost a whole level)
            b.levels[top as usize] = add_levels(b.levels[top as usize], levels / LEVEL_ONCE);
        }
    }

    /// The board with the option (or a typical find) in its slot, what money buys, and empty
    /// slots filled with stand-ins. Shop events: a reroll an ante done anyway for each joker that
    /// grows from one; a pack skipped only when bought (it gives up what the pack holds). The
    /// spare money (held above the interest line, every ante) is one budget for main-hand
    /// levels and the event `bought_event` picks (`events_per_ante`, up to what the shops hold):
    /// levels first (up to what `levels_per_ante` can use) and the rest on events, or events
    /// first and the rest on levels, whichever the projection scores higher (`spare_to_events`);
    /// each dollar is spent once. One-off money `once` (dollars: a price is negative) is one
    /// budget with the money held: below the interest line it's on the money's walk, buying the
    /// finds first and then the planets (`walk`), and what the walk leaves at the end more or
    /// less than your board's buys or costs main-hand planets only (not modelled: events, gap
    /// 17); above it, it takes one route on every board: a price takes back events, then levels;
    /// money once goes to events on the events-first split (up to what the shops hold), else to
    /// levels; Constellation follows the planets it buys or loses.
    pub fn fill_long(&self, p: Projected, option: Option<Joker>, once: f64) -> Board {
        self.fill_split(p, option, once, None)
    }

    /// `fill_long` with `more` paid at the next boss's cash-out besides what your tags pay there
    /// (`Gain::at_boss`), `behind` of the blinds before it behind you (`Gain::blinds_behind`)
    fn fill_long_later(&self, p: Projected, once: f64, more: f64, behind: usize) -> Board {
        self.fill_later(p, &[], None, once, (self.at_boss.0 + more, self.at_boss.1.saturating_sub(behind).max(1)), None).0
    }

    /// `fill_long` with `pushed` on the board too, each as it is by Ante 8 (a Negative with its
    /// slot), before the option: a pair's first joker (`long_of_pair`)
    fn fill_long_with(&self, p: Projected, pushed: &[Joker], option: Option<Joker>, once: f64) -> Board {
        self.fill_split_with(p, pushed, option, once, None).0
    }

    /// `fill_long` with the split forced (`Some(true)`: events first) or chosen (`None`)
    fn fill_split(&self, p: Projected, option: Option<Joker>, once: f64, events_first: Option<bool>) -> Board {
        self.fill_split_with(p, &[], option, once, events_first).0
    }

    /// `fill_split`, also returning the `(growers, events_first)` split chosen when
    /// `events_first` is `None` and a bought-event grower is on the board
    fn fill_split_with(&self, p: Projected, pushed: &[Joker], option: Option<Joker>, once: f64, events_first: Option<bool>) -> (Board, Option<(Vec<String>, bool)>) {
        self.fill_later(p, pushed, option, once, self.at_boss, events_first)
    }

    /// `fill_split_with`, the next boss's cash-out paying `later` besides (`walk`)
    fn fill_later(&self, p: Projected, pushed: &[Joker], option: Option<Joker>, once: f64, later: (f64, usize), events_first: Option<bool>) -> (Board, Option<(Vec<String>, bool)>) {
        let bought: Vec<Joker> = pushed.iter().chain(&option).filter(|j| grows_from_events(j)).cloned().collect();
        let Projected { board: mut b, dollars, flow, held, top_base, sales, empty, replaced, rate } = p;
        for j in pushed {
            if j.edition == Some(crate::model::Edition::Negative) {
                b.joker_slots += 1;
            }
            b.jokers.push(j.clone());
        }
        // (a Negative option brings its slot: card.lua `Card:add_to_deck`, the joker limit +1)
        if option.as_ref().is_some_and(|j| j.edition == Some(crate::model::Edition::Negative)) {
            b.joker_slots += 1;
        }
        // The finds the money's walk buys, in this order: the typical find in the option's slot
        // (none for an option: it's bought now), the empty slots' stand-ins, the typical finds in
        // place of jokers the projection lets go (`Projected::replaced`); each a part of one
        // where the money pays for a part (its ×Mult scaled)
        let benchmark = option.is_none();
        b.jokers.push(option.unwrap_or_else(|| self.stand_in(1.25, 0.0, 0.0)));
        let fill = (b.joker_slots - empty - b.jokers.len() as i64).max(0) as f64;
        let want = if benchmark { 1.0 } else { 0.0 } + fill + replaced as f64;
        // One-off money (`once`, the sales of jokers let go): below the interest line it's on the
        // walk, where it buys finds and planets and earns interest, above it spent once as the
        // spare money is (`split_once`). What the walk leaves at the end (at most the interest
        // line: it saves no more) is money it saved and never spent: what it leaves more than
        // on your board as it is buys main-hand planets at `LEVEL_ONCE` a level, up to what
        // `levels_per_ante`'s cap leaves room for there, and what it leaves less costs them
        // (`left_base`: one reference for every board, so the leftover lifts no board's levels
        // by itself, and money every ante buys levels on each as `levels_per_ante` has it;
        // heuristic). What the one-off money and the finds bought move past the line on the
        // way (`Walk::spare`, against the walk with your board's: its finds and sales,
        // `left_base`, on this board's money every ante) is spare money those antes have more
        // or less of, at `LEVEL_ABOVE_LINE` a level as `levels_per_ante` buys them; the two
        // within that room, on planets only (not modelled: events bought with it, gap 17). So a
        // find costs its price on a board whose walk passes the line as on one that doesn't.
        // One budget for the money held, every ante's and one-off: a price, a sale or a find
        // below the line moves what's left or what's spare on every board. A debt at the end
        // leaves nothing: it costs the planets the walk couldn't pay on the way (`short`), and a
        // smaller debt, still a debt, buys none.
        let (below, above) = self.split_once(held, once + sales);
        let walk = self.walk(held, below, later, flow, want, rate);
        // (and at your board's interest rate: what a To the Moon put on or let go adds past the
        // line is money every ante, as a joker's money is: it buys main-hand levels as
        // `levels_per_ante` does (not events, as a joker's money can: gap 17) and grows no Constellation, which grows at its own rate an ante,
        // `grow_antes`; one-off money spent on planets grows it, `spend_once`. So the one-off
        // money and the finds are measured at your board's rate, on the walk with this board's
        // once and finds, and what this board's rate adds on top of that walk is the rate's part;
        // of it, the part `past_of` already counts past the planet-level cap at the money you
        // hold is left to `Spending` there, as a joker's money past the cap is)
        let (base, room, base_want, base_once, base_rate) = self.left_base;
        let without = if below != base_once || later != self.at_boss || want != base_want || rate != base_rate { self.walk(held, base_once, self.at_boss, flow, base_want, base_rate) } else { walk };
        let one_off = if rate != base_rate { self.walk(held, below, later, flow, want, base_rate) } else { walk };
        let past = self.antes_left * (self.past_money(flow, rate) - self.past_money(flow, base_rate));
        let rate_spare = walk.spare - one_off.spare;
        let rate_spare = if rate_spare >= 0.0 { (rate_spare - past.max(0.0)).max(0.0) } else { (rate_spare - past.min(0.0)).min(0.0) };
        let every = (walk.left.max(0.0) - one_off.left.max(0.0)) + rate_spare * LEVEL_ONCE / LEVEL_ABOVE_LINE;
        let planets = (one_off.left.max(0.0) - base.max(0.0)) + (one_off.spare - without.spare) * LEVEL_ONCE / LEVEL_ABOVE_LINE;
        let saved = (planets + every).min(room);
        let planets = planets.min(room);
        let once = self.spent_above(held, above + one_off.over);
        let mut finds = walk.finds;
        let mut take = |n: f64| {
            let t = finds.min(n).max(0.0);
            finds -= t;
            t
        };
        let typical = |part: f64| 1.0 + 0.25 * part;
        let own = if benchmark { take(1.0) } else { 0.0 };
        let fills = take(fill);
        let last = b.jokers.len() - 1;
        for (k, j) in b.jokers.iter_mut().enumerate() {
            if k == last {
                if benchmark {
                    j.x_mult = typical(own);
                }
            } else if j.key == "stand-in" {
                j.x_mult = typical(take(1.0));
            }
        }
        // the planets the walk couldn't pay for, off your main hand's level
        let short = walk.short / LEVEL_BELOW_LINE;
        let finish = |mut b: Board| {
            if let (Some(top), true) = (self.top_hand, short > 0.0) {
                b.levels[top as usize] = add_levels(b.levels[top as usize], -short);
            }
            self.spend_once(&mut b, planets, saved);
            self.fill_slots(b, empty, fills)
        };
        if event_price(self.run, RunEvent::Reroll).is_some() && b.changes_with(RunEvent::Reroll) {
            b.after(RunEvent::Reroll, self.antes_left);
        }
        let mut chosen = None;
        match bought_event(&b, self.run) {
            None => self.spend_once(&mut b, once, once),
            Some((ev, price)) => {
                let spare = (dollars - self.line).max(0.0);
                let split = |to_levels: f64, to_events: f64, first: bool| {
                    let mut e = b.clone();
                    if let (Some(top), Some(l)) = (self.top_hand, top_base) {
                        e.levels[top as usize] = self.top_level(l, dollars, flow, to_levels);
                    }
                    let held = events_per_ante(self.run, ev, to_events) * self.antes_left;
                    let room = (event_cap(ev) * self.antes_left - held).max(0.0) * price;
                    let to_events_once = if once < 0.0 { once.max(-held * price) } else if first { once.min(room) } else { 0.0 };
                    e.after(ev, held + to_events_once / price);
                    let to_levels_once = once - to_events_once;
                    self.spend_once(&mut e, to_levels_once, to_levels_once);
                    e
                };
                let to_levels = spare.min(self.levels_cap(dollars, flow));
                let levels_first = || split(to_levels, spare - to_levels, false);
                let events_first_board = || {
                    let spent = events_bought_for(self.run, ev, spare).1;
                    split(spare - spent, spent, true)
                };
                let first = match events_first {
                    Some(c) => c,
                    None => {
                        let c = self.spare_to_events(&b, bought, &mut || (finish(levels_first()), finish(events_first_board())));
                        chosen = Some((Self::growers(&b), c));
                        c
                    }
                };
                b = if first { events_first_board() } else { levels_first() };
            }
        }
        (finish(b), chosen)
    }

    /// Empty slots filled with stand-ins (the jokers you'd find over the run), but `empty` of
    /// them left empty (`Projected::empty`), and only `finds` of them (`walk`: what the
    /// money pays for; the last a part of one, its effect scaled, the rest left empty); the
    /// jokers then as you'd arrange them by then (`Ctx::arranged`: the option, the finds and the
    /// stand-ins each where it scores most, gap 26)
    fn fill_slots(&self, mut b: Board, empty: i64, finds: f64) -> Board {
        let mut k = 0;
        while (b.jokers.len() as i64) < b.joker_slots - empty {
            let part = (finds - k as f64).min(1.0);
            if part <= 0.0 {
                break;
            }
            b.jokers.push(match self.fill_types.get(k).copied().unwrap_or(0) {
                0 => self.stand_in(1.0 + 0.5 * part, 0.0, 0.0),
                1 => self.stand_in(1.0, 0.0, 60.0 * part),
                _ => self.stand_in(1.0, 15.0 * part, 0.0),
            });
            k += 1;
        }
        self.ctx.arranged(b)
    }

    /// The jokers on `board` that grow from shop events, each by its key and what an event adds
    fn growers(board: &Board) -> Vec<String> {
        let mut growers: Vec<String> = board
            .jokers
            .iter()
            .filter(|j| grows_from_events(j))
            .map(|j| format!("{}:{}", j.key, RunEvent::ALL.iter().map(|&ev| j.mult_from(ev)).sum::<f64>()))
            .collect();
        growers.sort();
        growers
    }

    /// Whether the spare money goes events first rather than levels first, whichever the
    /// projection scores higher (events only when clearly higher: within `compare::EQUAL` it's
    /// levels, as on a board nothing grows on). Decided on one board: yours projected, with the
    /// jokers `bought` that grow from events beside what you own (one sold for them included,
    /// even where the event money buys is then another: heuristic; a pair's two in one order
    /// whichever is asked first), slots filled. Where `board` holds no such joker yours doesn't,
    /// by name and step (one swapped for another of its name, whatever its edition), it's your
    /// board's own. Kept by everything the bought ones are (their edition, what they have grown):
    /// one with an edition on offer and the plain one the shops may show each get their own,
    /// whichever is asked first and on whichever thread. Until the projection knows which of your
    /// jokers it lets go, on `board`'s own two splits (`these`), not kept.
    fn spare_to_events(&self, board: &Board, mut bought: Vec<Joker>, these: &mut dyn FnMut() -> (Board, Board)) -> bool {
        let pick = |(levels, events): (Board, Board)| self.long_score(&events) > self.long_score(&levels) * (1.0 + super::compare::EQUAL);
        if !self.fates_set {
            return pick(these());
        }
        let mut left = self.spare_yours.clone();
        if Self::growers(board).iter().all(|g| left.iter().position(|y| y == g).map(|i| left.swap_remove(i)).is_some()) {
            bought.clear();
        }
        bought.sort_by_cached_key(|j| format!("{j:?}"));
        let key = bought.iter().map(|j| format!("{j:?}")).collect::<String>();
        let mut cache = self.spare_choice.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(&c) = cache.get(&key) {
            return c;
        }
        let _u = crate::progress::uncounted();
        let p = self.project(&|_| true, self.run.dollars);
        let option = bought.pop();
        let c = pick((self.fill_split_with(p.clone(), &bought, option.clone(), 0.0, Some(false)).0, self.fill_split_with(p, &bought, option, 0.0, Some(true)).0));
        cache.insert(key, c);
        c
    }

    /// Hand size, hands and discards from the jokers on the projected board, `more` (hand
    /// size, hands, discards: a `Gain`'s) added, before the blind is set (`Board::at_blind_set`
    /// on `b`). Turtle Bean has shrunk away by then (−1 hand size a round).
    pub fn long_spec_for(&self, b: &Board, more: (i64, i64, i64)) -> Spec {
        let later = b.jokers.iter().map(|j| if j.key == "j_turtle_bean" { (0, 0, 0) } else { j.round_mods() }).fold((0, 0, 0), |a, m| (a.0 + m.0, a.1 + m.1, a.2 + m.2));
        let mut sp = self.long_spec.clone();
        sp.start.hand_size = (sp.start.hand_size + later.0 - self.mods_now.0 + more.0).max(1);
        sp.start.hands = (sp.start.hands + later.1 - self.mods_now.1 + more.1).max(1);
        sp.start.discards = (sp.start.discards + later.2 - self.mods_now.2 + more.2).max(0);
        sp
    }

    /// A projected board's mean round score, on its own round (`long_spec_for`: the hand size,
    /// hands and discards its jokers give), with the planets your Blue Seal cards make more (or
    /// fewer) in that round than in yours (`seal_planets_for`)
    pub fn long_score(&self, b: &Board) -> f64 {
        self.long_score_more(b, (0, 0, 0), 0, 0.0)
    }

    /// `long_score_more`'s full round stats (48 paired rounds)
    fn long_stats_more(&self, b: &Board, more: (i64, i64, i64), slots: i64, lost: f64) -> crate::sim::Stats {
        let sp = self.long_spec_for(b, more);
        // (less the planets lost to a slot taken for a while: `slot_taken_planets`)
        let seal = self.seal_planets_in_round(slots, &sp, b) - lost;
        let stats = |b: &Board| self.ctx.odds_one(b, &sp, 48).1;
        if seal == 0.0 {
            return stats(b);
        }
        // on the hand they go to (as a deck's are: `deck_round`)
        let mut b = b.clone();
        match self.top_hand {
            Some(top) => Self::add_planets(&mut b, &[(top, seal)], 0.0),
            None => Self::add_planets(&mut b, &[], seal),
        }
        stats(&b)
    }

    fn stats_rounds(st: &crate::sim::Stats, scale: f64) -> (f64, Vec<f64>) {
        let rounds = st.rounds.as_ref().map_or_else(Vec::new, |r| r.iter().map(|s| s.total * scale).collect());
        (st.mean * scale, rounds)
    }

    /// `long_score` with `more` hand size, hands and discards a round and `slots` consumable
    /// slots more (a `Gain`'s)
    fn long_score_more(&self, b: &Board, more: (i64, i64, i64), slots: i64, lost: f64) -> f64 {
        self.long_stats_more(b, more, slots, lost).mean.max(1.0)
    }

    /// Money is worth less the more you have: what limits a rich run is what the shops
    /// offer, not cash, so buying now doesn't stop you buying later. The value of money m is
    /// taken as 30·(1 − e^(−m/30)) (an assumption: the next dollar is worth about half at
    /// $20, a fifth at $47).
    pub fn spendable(&self, m: f64) -> f64 {
        30.0 * (1.0 - (-m.max(0.0) / 30.0).exp())
    }

    /// A sellable option you'd later replace is worth at least a typical find, less what it
    /// costs net: its price `cost` minus what selling it gives back (`sells`: `sell_value` of
    /// the card's own cost, so a pick from a pack, free, still sells for half its cost). A
    /// money joker earns while you hold it (about an ante before it's replaced: its money a
    /// round on your board, `added_money`), as a rental pays rent: `held_for` an ante's rounds.
    /// `j`: the joker as it's on offer (its edition, To Do List's hand: `analyze`'s `offers`).
    pub fn floor_for(&self, cost: i64, sells: i64, rental: bool, j: &Joker, sold: Option<usize>) -> f64 {
        self.held_for(cost, sells, rental, j, sold, FLOOR_ROUNDS)
    }

    /// A joker bought for `cost`, held `rounds` rounds and then sold for `sells` (a perishable
    /// that runs out first is held until it does: card.lua `Card:calculate_perishable`), a
    /// typical find in its slot after that, bought on the money's walk as every find is
    /// (`fill_split`): what it earns while held (its money a round on your board,
    /// `added_money`; a boss's raise a third of the time) and its rent, all one-off money. Scored
    /// on the board you'd hold: with `sold` (the joker the option replaces) gone and its sale
    /// counted, against the same baseline as the option (`ratio`). An Invisible Joker is held no
    /// longer than its sale still frees its slot (`Joker::rounds_to_charge`).
    pub fn held_for(&self, cost: i64, sells: i64, rental: bool, j: &Joker, sold: Option<usize>, rounds: f64) -> f64 {
        self.held_with(self.held_money(cost, sells, rental, j, sold, rounds), sold)
    }

    /// The one-off money of `held_for`'s plan
    pub fn held_money(&self, cost: i64, sells: i64, rental: bool, j: &Joker, sold: Option<usize>, rounds: f64) -> f64 {
        let rounds = j.rounds_to_charge().map_or(rounds, |k| rounds.min(k.saturating_sub(1) as f64));
        let rent = if rental { RENT_PER_ROUND * rounds } else { 0.0 };
        let back = sold.map_or(0, |i| self.run.jokers[i].sell_value) as f64;
        let earns = rounds * self.added_money(&|k| Some(k) != sold, j, (rounds / 3.0).min(self.antes_left));
        earns - ((cost - sells) as f64) - rent + back
    }

    /// `held_for`'s plan with its money `once` known: all it reads of the joker, so jokers whose
    /// plans come to the same money are worth the same
    pub fn held_with(&self, once: f64, sold: Option<usize>) -> f64 {
        let p = self.project(&|k| Some(k) != sold, self.run.dollars);
        let past = self.past_cap(&p);
        let held = self.fill_long(p, None, once);
        self.ratio(self.long_score(&held) * past, sold)
    }

    /// Whether a perishable with `rounds` rounds left is gone by Ante 8
    pub fn runs_out(&self, rounds: f64) -> bool {
        rounds < 3.0 * self.antes_left
    }

    /// By Ante 8 of a joker you get, worth ×`v` there on its own (`ratio` of its `long_of`), read
    /// by its stickers: one that runs out before then (`lasts`: the rounds it has) held until it
    /// does, then a typical find in its slot; an eternal its slot held for good (`slot_held`); any
    /// other at least the plan of selling it later (`floor_for`). `held`: `held_for` this joker,
    /// by the rounds it's held
    pub fn by_stickers(&self, v: f64, j: &Joker, lasts: Option<f64>, held: &dyn Fn(f64) -> f64) -> f64 {
        match lasts.filter(|&r| self.runs_out(r)) {
            Some(r) => held(r),
            None if j.eternal => v * self.slot_held(j, v, 0),
            None => v.max(held(FLOOR_ROUNDS)),
        }
    }

    /// What a joker that changes a card you pick each round (`consumable::round_card_effect`;
    /// DNA: a copy of the first hand's single card, which spends that hand) does to your deck
    /// by Ante 8. Each round, the cards its target search picks (`target_race`, the search a
    /// consumable's targets go through, its best set as for a consumable) in an opening hand
    /// drawn from the deck as it is by then (the copies so far in it, so a copied card is
    /// drawn more often), one sampled hand a round, each round's race on rounds of its own.
    /// What comes round by round is a flow, in the race and in the value alike (`UsePrice`):
    /// the hand a change spends (that round's share of a hand fewer every round, `hand_cost`
    /// on your projected board) and the planets its Blue Seal cards make (from the round
    /// it's made). The deck is valued as every projection is (`value.rs` header): the deck it
    /// ends with by Ante 8, as a grower's state by then (`deck_value`). Computed once per
    /// joker. Offered now (in the shop or an open pack), a race every round; otherwise (the dig
    /// list's pool) one an ante, its pick made for each of the ante's rounds: about a third of
    /// the cost, a coarser deck. `None`: not such a joker.
    pub fn round_decks(&self, key: &str) -> Option<std::sync::Arc<RoundChange>> {
        use crate::engine::consumable;
        let (effect, min, max) = consumable::round_card_effect(key)?;
        let mut cache = self.round_decks.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(d) = cache.get(key) {
            return Some(d.clone());
        }
        let _u = crate::progress::uncounted();
        let (ctx, run) = (self.ctx, self.run);
        let salt = self.data.center(key).map_or(0, |c| c.order as u64) << 16;
        let rounds = (3.0 * self.antes_left).floor() as usize;
        let hand = self.hand_cost(&self.fill_long(self.project(&|_| true, run.dollars), None, 0.0));
        let offered = run.shop.iter().flat_map(|s| &s.jokers).any(|j| j.key == key) || run.open_pack.iter().any(|c| c.key == key);
        let stride = if offered { 1 } else { 3 };
        let mut decks = vec![ctx.fresh_deck.clone()];
        let mut changed = 0usize;
        for r in (0..rounds).step_by(stride) {
            let d = decks.last().expect("your deck first").clone();
            let held = sample_hands(d.len(), run.hand_size, 1, ctx.opts.seed, salt + r as u64).remove(0);
            let pick = target_race_priced(self, &[(1.0, effect)], min, max, &d, &held, None, self.round_price(r, rounds, hand)).map(|t| t.sets[0].clone()).filter(|v| !v.is_empty());
            // the pick made in each round this race stands for (the targets' places don't move:
            // a change adds at the end)
            let mut cur = d;
            for _ in 0..stride.min(rounds - r) {
                let mut next = match &pick {
                    Some(set) => {
                        changed += 1;
                        consumable::apply(effect, &cur, set)
                    }
                    None => cur.clone(),
                };
                cur = next.clone();
                next.sort_by_key(Card::order_key);
                decks.push(next);
            }
        }
        // the rounds sampled stand for the 3 an ante left (a share of the last one included)
        let scale = 3.0 * self.antes_left / rounds.max(1) as f64;
        let value = if changed == 0 {
            1.0
        } else {
            let planets = decks[1..].iter().map(|d| self.seal_planets_round(d)).sum::<f64>() * scale;
            self.deck_value_with_planets(decks.last().expect("your deck first"), 0.0, planets)
        };
        let out = std::sync::Arc::new(RoundChange { decks, value, share: changed as f64 / rounds.max(1) as f64, hand });
        cache.insert(key.to_string(), out.clone());
        Some(out)
    }

    /// What a change made in round `r` of `rounds` costs and lasts (`round_decks`), each a flow:
    /// that round's share of a hand fewer every round (`hand`: `hand_cost`), the Blue Seal
    /// planets from that round on; raced on rounds of its own
    pub(super) fn round_price(&self, r: usize, rounds: usize, hand: f64) -> UsePrice {
        UsePrice {
            factor: 1.0 - (1.0 - hand) / (3.0 * self.antes_left),
            planets_share: (rounds - r) as f64 / rounds.max(1) as f64,
            from: TAROT_ROUNDS + r * TARGET_MAX,
            // a round's copy not made is gone: the leader is taken on a tie (D8)
            keeps: false,
        }
    }

    /// What one hand fewer a round leaves of board `b`'s projected score (a share): what a
    /// joker that spends your first hand costs (DNA); your Blue Seals seen in fewer cards too
    fn hand_cost(&self, b: &Board) -> f64 {
        self.long_score_more(b, (0, -1, 0), 0, 0.0) / self.long_score(b)
    }

    /// A joker that changes a card each round (`round_decks`) on its projected board `b`: the
    /// board with your first hand spent on it (DNA: a single card) in the share of rounds it
    /// changes a card in (a flow, at the price its race used), times what its deck makes your
    /// run worth. Any other joker: `long_score`.
    pub fn round_effect_long(&self, b: Board, key: &str) -> f64 {
        self.round_parts(key).into_iter().fold(self.long_score(&b), |v, x| v * x)
    }

    /// What a joker that changes a card each round (`round_decks`) multiplies its board's
    /// projected score by, in two parts: your first hand spent on it in the share of rounds it
    /// changes a card in, and what its deck makes your run worth; none for any other joker
    fn round_parts(&self, key: &str) -> Vec<f64> {
        self.round_decks(key).map_or(vec![], |change| vec![1.0 - change.share * (1.0 - change.hand), change.value])
    }

    /// Joker `j` on offer as it is by Ante 8 (`Growths::pool_after`, else grown by `grow_antes`;
    /// Madness an ante): `None` where the runs use it up, its slot then filled like any empty one
    fn grown_by_end(&self, j: &Joker) -> Option<Joker> {
        let horizon = if j.key == "j_madness" { 1.0 } else { self.antes_left };
        self.growths.pool_after(j, self.growths.rounds).unwrap_or_else(|| Some(grow_antes(j, horizon).map_or_else(|| j.clone(), |g| g.0)))
    }

    /// Whether your joker `i` has a baseline sold (`sell_base`): one you could sell (not eternal,
    /// its sale frees a slot) that lasts to Ante 8, or is sold for its copy before (`holds_place`)
    fn has_sold_base(&self, i: usize) -> bool {
        !self.run.jokers[i].eternal && self.ctx.base.sale_frees_slot(i) && self.holds_place(i)
    }

    /// Your board with your jokers at `sold` sold, their sales counted and a typical find bought
    /// in each place on the money's walk: the baseline a joker bought in place of them is read on
    /// (`sell_base`, `pair_ratio`)
    fn sold_base(&self, sold: &[usize]) -> f64 {
        let p = self.project(&|k| !sold.contains(&k), self.run.dollars);
        let past = self.past_cap(&p);
        let back = sold.iter().map(|&i| self.run.jokers[i].sell_value as f64).fold(0.0, |a, x| a + x);
        self.long_score(&self.fill_long(p, None, back)) * past
    }

    /// Your jokers at `swappable` that last, each with its By Ante 8 as the money's walk past the
    /// cap reads it (`advise::swap_yours`): a copy of it bought in its own place (`long_of`, at
    /// its sale value, so the sale nets nothing; grown as `l0` grows yours) over your board with
    /// it sold for a typical find there (`sold_base`), the unit a joker bought in its place is
    /// read in (`long_mult`, `ratio`). So an even swap reads 1: `l0` holds the benchmark stand-in
    /// past the slots on a full row (`fill_split_with`), which a joker bought in a place doesn't.
    /// One the long run lets go for a find or nothing (`stands`) is a typical find's place in `l0` already: 1, or a find
    /// put there would be counted twice. Not computed in `new`: only money past the cap reads it
    pub fn swap_ratios(&self, swappable: &[usize]) -> Vec<(usize, f64)> {
        let is: Vec<usize> = swappable.iter().copied().filter(|&i| self.has_sold_base(i)).collect();
        par_map(&is, |&i| {
            if !self.stands(i) {
                return Some((i, 1.0));
            }
            let base = if self.full { self.sell_base.get(i).copied().flatten() } else { Some(self.sold_base(&[i])) };
            // grown as `l0` grows yours (`project_as`: the rounds' growth, `Growths::owned_by_end`,
            // else `grow_antes`: `in_its_place`), not as a pool joker: the pool holds none you hold (Showman
            // aside), so a held Green Joker's copy read flat (the independent review of
            // 2026-12-13); it lasts (`has_sold_base`), so never used up here. A held Madness so
            // grows to Ante 8, as your board's own does, where one on offer grows an ante
            // (`grown_by_end`: it destroys a joker each time): its ratio is your board's over
            // your board without it, not a bought one's
            let v = self.in_its_place(i);
            base.filter(|b| *b > 0.0).map(|b| (i, (v / b).max(1e-3)))
        })
        .into_iter()
        .flatten()
        .collect()
    }

    /// Whether the projection lets your joker `i` go by Ante 8 (`fates`) with nothing of its own
    /// left in its place: replaced by a typical find or sold (not one sold for a copy: `stands`)
    pub(super) fn lets_go(&self, i: usize) -> bool {
        !self.stands(i)
    }

    /// The baseline score for a joker replacing your joker `s` on a committed full-row sale
    /// (`RowCreateSale`: Judgement, Wraith, The Soul), matching the slot count of `long_of(j, Some(s), ...)`:
    /// - When `!self.full`, `self.l0` already holds the same slot count as `long_of(j, Some(s), ...)`.
    /// - When `self.full` and `self.stands(s)`, your board keeping `s` (grown as `l0`
    ///   grows yours, at `s`'s sale value and rental, without `l0`'s extra benchmark stand-in).
    /// - Otherwise (`self.full` and `s` already let go by `l0`), `self.sell_base[s]` (same slot
    ///   count with a typical find in `s`'s place).
    pub fn replace_base(&self, s: usize) -> f64 {
        if !self.full {
            return self.l0;
        }
        if self.stands(s) && self.has_sold_base(s) {
            return self.in_its_place(s).max(1e-9);
        }
        self.sell_base.get(s).copied().flatten().unwrap_or(self.l0).max(1e-9)
    }

    /// What a joker read over a typical find in your joker `s`'s place (`ratio`) is multiplied by
    /// to be read over your row with `s` kept (`replace_base`): below 1 where `s` is worth more by
    /// Ante 8 than a typical find, 1 where the projection lets `s` go or a slot comes free
    pub fn over_kept(&self, s: usize) -> f64 {
        self.sell_base.get(s).copied().flatten().unwrap_or(self.l0) / self.replace_base(s)
    }

    /// A joker's projected score: bought for `cost` (selling `sell`, if any), rent paid if
    /// rental, grown with the money you'd hold.
    pub fn long_of(&self, j: &Joker, sell: Option<usize>, cost: i64, rental: bool) -> f64 {
        self.long_of_grown(j, self.grown_by_end(j), sell, cost, rental)
    }

    /// `long_of` with the joker as it is by Ante 8 given (`None`: used up, its slot filled like
    /// any empty one)
    fn long_of_grown(&self, j: &Joker, g: Option<Joker>, sell: Option<usize>, cost: i64, rental: bool) -> f64 {
        let run = self.run;
        let back = sell.map_or(0, |i| run.jokers[i].sell_value) as f64;
        let rent = if rental { RENT_PER_ANTE } else { 0.0 };
        let p = self.project_as(&|k| Some(k) != sell, run.dollars, rent, None, Some(j), (0, 0, 0));
        let past = self.past_cap(&p);
        let b = self.fill_long(p, g, back - cost as f64);
        self.round_effect_long(b, &j.key) * past
    }

    /// Two jokers on offer bought together (`advise.rs` `pair_options`): `js` each the joker as
    /// it's on offer with its price and whether it's a rental, your jokers at `sells` sold to
    /// make room; projected as `long_of` projects one (each grown with the money you'd hold, its
    /// rent paid, its money and interest counted, one the runs use up leaving its slot to the
    /// walk's finds), both on the board, the sales' money and both prices one-off money, a
    /// joker that changes a card each round taking its share (`round_effect_long`; two such, each
    /// one's factor measured alone and multiplied: heuristic). As a ratio
    /// on the baseline a joker bought is read on (`pair_ratio`).
    pub fn long_of_pair(&self, js: [(&Joker, i64, bool); 2], sells: &[usize]) -> f64 {
        let run = self.run;
        let back = sells.iter().map(|&i| run.jokers[i].sell_value as f64).fold(0.0, |a, x| a + x);
        let rent = js.iter().filter(|x| x.2).count() as f64 * RENT_PER_ANTE;
        let cost: i64 = js.iter().map(|x| x.1).sum();
        let p = self.project_with(&|k| !sells.contains(&k), run.dollars, rent, None, &[js[0].0, js[1].0], (0, 0, 0));
        let past = self.past_cap(&p);
        // (one on the board beside the projection, a Negative with its slot while it lasts, the
        // other the option `fill_long` puts in its own slot, as it puts a single's; one the runs
        // use up is that option, so the typical find takes its place as a single's (with both
        // used up, the other's place is an empty slot's stand-in: heuristic); the order changes
        // nothing else, `spare_to_events` deciding on the board with those of them that grow)
        let (g0, g1) = (self.grown_by_end(js[0].0), self.grown_by_end(js[1].0));
        let (pushed, option) = if g0.is_none() { (g1, g0) } else { (g0, g1) };
        let b = self.fill_long_with(p, pushed.as_slice(), option, back - cost as f64);
        // (two that change a card each round, two DNAs: each one's factor measured alone, the
        // product a heuristic)
        let v = self.round_parts(&js[0].0.key).into_iter().chain(self.round_parts(&js[1].0.key)).fold(self.long_score(&b), |v, x| v * x);
        self.pair_ratio(v * past, sells)
    }

    /// A pair's projected score (`long_of_pair`) as a ratio, on the baseline one joker bought is
    /// read on (`ratio`): your board's, or on a full row your board with the jokers `sells`
    /// sold, their sales counted and a typical find bought in each place on the money's walk
    /// (`sell_base`'s with one sold)
    fn pair_ratio(&self, v: f64, sells: &[usize]) -> f64 {
        // (as `sell_base` has it: only on a full row, for jokers that last and could be sold)
        let based: Vec<usize> = sells.iter().copied().filter(|&i| self.full && self.has_sold_base(i)).collect();
        match based.as_slice() {
            [] => v / self.l0,
            [i] => self.ratio(v, Some(*i)),
            _ => v / self.sold_base(&based).max(1e-9),
        }
    }

    /// Planets used on a board: whole levels and the rest as a share of a level's chips and
    /// mult; Constellation ×0.1 for each (and for each of `other`).
    pub fn add_planets(b: &mut Board, planets: &[(HandType, f64)], other: f64) {
        let n_all: f64 = planets.iter().map(|p| p.1).sum::<f64>() + other;
        for j in b.jokers.iter_mut().filter(|j| j.key == "j_constellation") {
            j.x_mult += 0.1 * n_all;
        }
        for &(h, n) in planets {
            b.levels[h as usize] = add_levels(b.levels[h as usize], n);
        }
    }

    /// Your projected board with `g` added (what it adds to a round, `Gain::round`, and its
    /// consumable slots are in the round it's played in: `value`)
    pub fn board_with(&self, g: &Gain) -> Board {
        self.board_and_past(g).0
    }

    /// `board_with`, and what its jokers' money past the cap buys (`past_cap`)
    fn board_and_past(&self, g: &Gain) -> (Board, f64) {
        let mut p = self.project_as(&|_| true, self.run.dollars + g.held, 0.0, g.joker.as_ref().map(|(i, j)| (*i, j)), None, g.round());
        // (an economy voucher's money every ante comes as money held, which would start the
        // finds' walk richer once, not every ante: kept out until it goes in as money every
        // ante, `flow`, gap 16)
        p.held = self.run.dollars;
        let past = self.past_cap(&p);
        let mut b = self.fill_long_later(p, g.money, g.at_boss, g.blinds_behind);
        if g.all_levels != 0 {
            for l in b.levels.iter_mut() {
                *l = add_levels(*l, g.all_levels as f64);
            }
        }
        for &(h, n) in &g.levels {
            b.levels[h as usize] = add_levels(b.levels[h as usize], n);
        }
        Self::add_planets(&mut b, &g.planets, g.other_planets);
        for (ev, n) in g.events() {
            if n != 0.0 {
                b.after(ev, n);
            }
        }
        (b, past)
    }

    /// What `g` makes your run worth by Ante 8, as a ratio of your board as it is
    pub fn value(&self, g: &Gain) -> f64 {
        let (b, past) = self.board_and_past(g);
        self.long_score_more(&b, g.round(), g.consumable_slots, self.slot_taken_planets(g.slot_rounds)) * past / self.l0
    }

    /// The money a projected board's jokers pay every ante past the planet-level cap
    /// (`Spending::starts_at`): its flow (`Projected::flow`: the jokers' money less rent; not an
    /// economy voucher's, which the shop ranking counts as money held, `advise.rs`
    /// `extra_money`) on top of the money you hold, the part of it past the cap. Money held there
    /// buys no more levels (`levels_per_ante`'s cap), so that part buys only what `Spending`
    /// buys. With it the interest a To the Moon put on or let go changes (`Projected::rate`). Read as the projection reads its levels: on the money you hold now (not the money an
    /// option leaves: the shop ranking's `Spending` factor counts an option's own money past the
    /// cap, once), the same every ante.
    pub(super) fn past_of(&self, p: &Projected) -> f64 {
        self.past_money(p.flow, p.rate)
    }

    /// `past_of` for a board whose jokers pay `flow` an ante and change the interest rate by `rate`
    fn past_money(&self, flow: f64, rate: f64) -> f64 {
        // (the tags' money left out, as the levels leave it out: it comes once, not every ante)
        let (held, cap) = (self.run.dollars, Spending::starts_at(self));
        // (a To the Moon's interest is money every ante too, at the money you hold, as the rest:
        // the board's whole, yours and what `rate` puts on or lets go, since `flow` holds none of
        // it, `income`; `(x − cap)⁺` doesn't move by a constant, so what's past the cap counts
        // only from the board's whole)
        let yours: f64 = self.ctx.base.jokers.iter().map(|j| j.interest_added() as f64).sum();
        let rate = 3.0 * (yours + rate) * self.run.interest(held, 1, self.run.interest_cap) as f64;
        (held + flow + rate - cap).max(0.0) - (held - cap).max(0.0)
    }

    /// What the money a projected board's jokers pay every ante past the planet-level cap buys
    /// against your board's (`past_of`, through the shop ranking's rerolls and packs,
    /// `Spending::factor_with`: paid before each shop of the rerolls' walk), as a factor on its
    /// projected score: a money joker's income there is worth what it buys, a rental's rent there
    /// costs it. Exactly 1 on your board, and where no first pass built it (`past_cap: None`).
    fn past_cap(&self, p: &Projected) -> f64 {
        let Some(s) = &self.past_cap else { return 1.0 };
        s.factor_with(self, self.run.dollars, self.past_of(p), self.past_flow) / self.past_base
    }

    /// Your projected board `p` as what `past_cap` is measured against: its money past the cap
    /// every ante and `Spending`'s factor there
    fn set_past_base(&mut self, p: &Projected) {
        self.past_flow = self.past_of(p);
        if let Some(s) = &self.past_cap {
            self.past_base = s.factor_with(self, self.run.dollars, self.past_flow, self.past_flow).max(1e-9);
        }
    }

    /// Whether `p` holds a different amount past the cap every ante than your board as
    /// `set_past_base` last measured it, in whole dollars (`past_kept`)
    fn past_moved(&self, p: &Projected) -> bool {
        (self.past_of(p) - self.past_flow).round() != 0.0
    }

    /// Whether money past the planet-level cap moves anything here (`past_cap`): some board this
    /// long run projects holds a different amount past it every ante than your board does
    /// (`past_of`, in whole dollars): yours without each joker you could sell, during
    /// keep-or-let-go (`past_kept`) or as this long run keeps or lets them go, yours with each of `offers` (a joker,
    /// the joker of yours it replaces, whether it's a rental) or each round of `rounds` (a
    /// voucher's hands, discards and hand size). Where none does, every option's factor is 1.
    pub fn past_reached(&self, offers: &[(Joker, Option<usize>, bool)], rounds: &[(i64, i64, i64)]) -> bool {
        let d = self.run.dollars;
        let all = |_: usize| true;
        let yours = self.past_of(&self.project(&all, d));
        // (in whole dollars an ante, as `Spending::factor_with` reads it: less moves no factor)
        let differs = |p: Projected| (self.past_of(&p) - yours).round() != 0.0;
        self.past_kept
            || (0..self.run.jokers.len()).filter(|&i| !self.run.jokers[i].eternal).any(|i| differs(self.project(&|k| k != i, d)))
            || offers.iter().any(|(j, sell, rental)| differs(self.project_as(&|k| Some(k) != *sell, d, if *rental { RENT_PER_ANTE } else { 0.0 }, None, Some(j), (0, 0, 0))))
            || rounds.iter().any(|&m| differs(self.project_as(&all, d, 0.0, None, None, m)))
    }

    /// One `ev` by Ante 8 (`value`); exactly ×1.00 when it changes nothing on your board
    pub fn event(&self, ev: RunEvent) -> f64 {
        if !self.ctx.base.changes_with(ev) {
            return 1.0;
        }
        self.value(&Gain::default().with_event(ev, 1.0))
    }

    /// What `ev` grows on your board, for a note ("Red Card +3 Mult"); empty when nothing does
    pub fn event_note(&self, ev: RunEvent) -> String {
        let name = |j: &Joker| self.data.name(&j.key).to_string();
        self.ctx
            .base
            .jokers
            .iter()
            .filter_map(|j| match (j.mult_from(ev), j.xmult_from(ev)) {
                (m, _) if m != 0.0 => Some(format!("{} +{m} Mult", name(j))),
                (_, x) if x != 0.0 => Some(format!("{} +×{x}", name(j))),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// One planet of hand `h` used (its level, and Constellation), by Ante 8
    pub fn planet(&self, h: HandType) -> f64 {
        self.planets.get_or_init(|| {
            let _u = crate::progress::uncounted();
            par_map(&HandType::ALL, |&h| self.value(&Gain { planets: vec![(h, 1.0)], ..Default::default() }))
        })[h as usize]
    }

    /// A changed deck projected to Ante 8 (the board with a typical chips find if it lacks
    /// chips, one-off money spent, money per ante held): its round scores, on more rounds
    /// than a board (deck changes are small).
    pub fn deck_stats(&self, d: &[Card], dollars: f64, money_once: f64, income: f64) -> crate::sim::Stats {
        self.deck_stats_n(d, dollars, money_once, income, TAROT_ROUNDS)
    }

    /// `deck_stats` on `rounds` rounds (fewer for a quick screen)
    pub fn deck_stats_n(&self, d: &[Card], dollars: f64, money_once: f64, income: f64, rounds: usize) -> crate::sim::Stats {
        self.deck_stats_s(d, dollars, money_once, income, rounds, 0.0, 0, (0, 0, 0))
    }

    /// `deck_stats_n` with `planets` more of your main hand's planets used by then, on rounds
    /// `first`.. (round i always draws the same cards), with `more` hand size, hands and
    /// discards a round (`deck_round`)
    #[allow(clippy::too_many_arguments)]
    fn deck_stats_s(&self, d: &[Card], dollars: f64, money_once: f64, income: f64, rounds: usize, planets: f64, first: usize, more: (i64, i64, i64)) -> crate::sim::Stats {
        let (bb, mut start) = self.deck_round(d, dollars, money_once, income, planets, more);
        // (round `first + i` in every way: its cards by the seed, its place in a Loyalty Card's cycle)
        start.later = Some(crate::sim::Later { first, ..Default::default() });
        crate::sim::round_odds(&bb, &start, rounds, self.ctx.opts.seed.wrapping_add(first as u64 * 7919)).1
    }

    /// The projected round a deck is valued on (see `deck_stats`), with `more` hand size, hands
    /// and discards a round (a change that comes with its deck change: Ouija's −1 hand size)
    fn deck_round(&self, d: &[Card], dollars: f64, money_once: f64, income: f64, planets: f64, more: (i64, i64, i64)) -> (Board, RoundStart) {
        let has_chips = self.ctx.base.jokers.iter().any(|j| CHIP_JOKERS.contains(&j.key.as_str()));
        let find = if has_chips { None } else { Some(self.stand_in(1.0, 0.0, 60.0)) };
        let mut b = self.fill_long(self.project_rent(&|_| true, dollars, -income), find, money_once);
        if planets != 0.0 {
            match self.top_hand {
                Some(top) => Self::add_planets(&mut b, &[(top, planets)], 0.0),
                None => Self::add_planets(&mut b, &[], planets),
            }
        }
        b.count_deck(d);
        let mut sp = self.long_spec_for(&b, more);
        sp.start.deck = d.to_vec();
        (b, sp.start)
    }

    /// What a changed deck makes your run worth by Ante 8, as a ratio of your deck as it is:
    /// its score, plus what its cards make: the money a round pays with it against your deck's
    /// (`deck_income`: Lucky cards, Gold Seals, Gold cards held, a round won faster) as money
    /// you get every ante, and the
    /// planets of Blue Seal cards it has more (or fewer) of than yours
    /// (each drawn with `seal_round_chance` a round and held for its planet, 3 rounds an ante,
    /// at most the consumable slots left free at round end: `seal_planets`).
    /// `money_once`: one-off money that comes with the change (dollars: `fill_long`).
    /// `rounds`: projection rounds.
    pub fn deck_value(&self, d: &[Card], money_once: f64, rounds: usize) -> f64 {
        self.deck_value_earning(d, money_once, rounds, self.deck_income([(1.0, d.to_vec())], (0, 0, 0)))
    }

    /// `deck_value` with the money its cards earn an ante given (`income`: a screen's, one
    /// `deck_income` over all the changes it screens)
    pub(super) fn deck_value_earning(&self, d: &[Card], money_once: f64, rounds: usize, income: f64) -> f64 {
        let base = self.deck_base_on(rounds);
        self.value_against(d, money_once, rounds, 0, &base, None, (0, 0, 0), income)
    }

    /// Your deck projected on the first `rounds` rounds (`deck_base`'s when they're as many)
    fn deck_base_on(&self, rounds: usize) -> crate::sim::Stats {
        if rounds == TAROT_ROUNDS {
            return self.deck_base().clone();
        }
        let cached = self.deck_base_n.lock().unwrap().get(&rounds).cloned();
        cached.unwrap_or_else(|| {
            let _u = crate::progress::uncounted();
            let st = self.deck_stats_n(&self.ctx.fresh_deck, self.run.dollars, 0.0, 0.0, rounds);
            self.deck_base_n.lock().unwrap().insert(rounds, st.clone());
            st
        })
    }

    /// One of `parts` random outcomes of a change (outcome `part`): valued on its own slice of
    /// rounds (`part`·`rounds` onwards), against your deck on the rounds the outcomes cover
    /// together (`parts`·`rounds`), as many independent rounds as one projection on them. With
    /// `more` hand size, hands and discards a round that come with the change (`deck_round`).
    /// `income`: the change's money an ante, over all its outcomes (`deck_income`).
    #[allow(clippy::too_many_arguments)]
    fn deck_value_part(&self, d: &[Card], money_once: f64, rounds: usize, part: usize, parts: usize, more: (i64, i64, i64), income: f64) -> f64 {
        let base = self.deck_base_on(rounds * parts);
        self.value_against(d, money_once, rounds, part * rounds, &base, None, more, income)
    }

    /// What a deck change makes your run worth by Ante 8 (`deck_value`), over its random outcomes
    /// when it has several (weighted decks: Aura's edition, Sigil's suit, what a face-down card
    /// it goes on could be): the projection's rounds split between them, each on rounds of its
    /// own (`deck_value_part`), all within the projection's rounds (the target search picks on the
    /// rounds after them, so a pick's luck doesn't count). `money`: one-off money that comes
    /// with it (dollars: `fill_long`); `more`: hand size, hands and discards a round that come
    /// with it (Ouija's −1 hand size).
    /// The money its cards earn is the change's, measured once over its outcomes (`deck_income`).
    pub fn decks_value(&self, decks: &[(f64, Vec<Card>)], money: f64, rounds: usize, more: (i64, i64, i64)) -> f64 {
        self.decks_value_earning(decks, money, rounds, more, self.deck_income(decks.iter().cloned(), more))
    }

    /// `decks_value` with the money its cards earn an ante given (`income`: a screen's)
    pub(super) fn decks_value_earning(&self, decks: &[(f64, Vec<Card>)], money: f64, rounds: usize, more: (i64, i64, i64), income: f64) -> f64 {
        let rounds = (rounds / decks.len().max(1)).max(1);
        decks.iter().enumerate().map(|(k, (w, d))| w * self.deck_value_part(d, money, rounds, k, decks.len(), more, income)).sum()
    }

    /// `deck_value` with the planets its Blue Seal cards make by Ante 8 given (a deck that
    /// changes over the run counts them round by round, not as its last deck's all run)
    pub fn deck_value_with_planets(&self, d: &[Card], money_once: f64, planets: f64) -> f64 {
        let base = self.deck_base().clone();
        let income = self.deck_income([(1.0, d.to_vec())], (0, 0, 0));
        self.value_against(d, money_once, TAROT_ROUNDS, 0, &base, Some(planets), (0, 0, 0), income)
    }

    /// `planets`: what its Blue Seal cards make (`None`: `seal_planets`); `more`: hand size,
    /// hands and discards a round more (`deck_round`); `income`: the money its cards earn an ante
    /// (`deck_income`; the deck with its new Glass gone is given the same)
    #[allow(clippy::too_many_arguments)]
    fn value_against(&self, d: &[Card], money_once: f64, rounds: usize, first: usize, base: &crate::sim::Stats, planets: Option<f64>, more: (i64, i64, i64), income: f64) -> f64 {
        let raw = |d: &[Card], income: f64| {
            let planets = planets.unwrap_or_else(|| self.seal_planets_more(d, more));
            let st = self.deck_stats_s(d, self.run.dollars, money_once, income, rounds, planets, first, more);
            st.mean.max(1.0) / base.mean.max(1.0)
        };
        let v = raw(d, income);
        match without_new_glass(&self.ctx.fresh_deck, d) {
            Some(gone) => {
                let p = raw(&gone, income);
                p + (v - p) * glass_presence(self.antes_left)
            }
            None => v,
        }
    }

    /// The planets a deck's extra Blue Seal cards make by Ante 8, against yours: a round's
    /// (`seal_planets_round`) every round, 3 rounds an ante
    pub(super) fn seal_planets(&self, d: &[Card]) -> f64 {
        self.seal_planets_more(d, (0, 0, 0))
    }

    /// `seal_planets` with `more` hand size, hands and discards a round that come with the deck
    /// change (Ouija's −1 hand size: its Blue Seal cards seen in fewer cards)
    fn seal_planets_more(&self, d: &[Card], more: (i64, i64, i64)) -> f64 {
        self.seal_planets_round_more(d, more) * 3.0 * self.antes_left
    }

    /// The planets a deck's Blue Seal cards make in a round, against yours (`seal_planets_in`
    /// in a deck of its size, with your consumable slots by Ante 8)
    pub(super) fn seal_planets_round(&self, d: &[Card]) -> f64 {
        self.seal_planets_round_more(d, (0, 0, 0))
    }

    fn seal_planets_round_more(&self, d: &[Card], more: (i64, i64, i64)) -> f64 {
        let Some(round) = self.round else { return 0.0 };
        let slots = self.consumable_slots(0);
        let with = ((round.0 + more.0).max(1), (round.1 + more.1).max(1), (round.2 + more.2).max(0));
        // each deck at its own size: a deck change that removes cards draws your Blue Seals more
        self.seal_planets_in(d, slots, with) - self.seal_planets_in(&self.ctx.fresh_deck, slots, round)
    }

    /// Your consumable slots by Ante 8, `more` added (a projected quantity, as hands and hand
    /// size are: `long_spec_for`): today's, less the one each Negative consumable you hold adds
    /// (it goes when the card does: card.lua `Card:remove`, `queue_negative_removal`)
    pub(super) fn consumable_slots(&self, more: i64) -> i64 {
        let negative = self.run.consumables.iter().filter(|c| c.edition == Some(crate::model::Edition::Negative)).count() as i64;
        (self.run.consumable_slots - negative + more).max(0)
    }

    /// The planets deck `d`'s Blue Seal cards make in a round with `slots` consumable slots and
    /// `round` (hand size, hands, discards: the cards they're seen in), the consumables held at
    /// round end (`HELD_AT_ROUND_END`, a mix of the whole counts either side of it) taking
    /// theirs: `seal_planets_a_round` on what's left
    fn seal_planets_in(&self, d: &[Card], slots: i64, round: (i64, i64, i64)) -> f64 {
        let blue = d.iter().filter(|c| c.seal == Some(crate::model::Seal::Blue)).count();
        let lo = HELD_AT_ROUND_END.floor();
        let at = |held: f64| seal_planets_a_round(round, blue, d.len(), (slots as f64 - held).max(0.0) as usize);
        let w = HELD_AT_ROUND_END - lo;
        (1.0 - w) * at(lo) + if w > 0.0 { w * at(lo + 1.0) } else { 0.0 }
    }

    /// The planets your Blue Seal cards don't make in `rounds` rounds of yours with one consumable
    /// slot taken (`seal_planets_in` at your slots by Ante 8 and one fewer)
    fn slot_taken_planets(&self, rounds: f64) -> f64 {
        let Some(yours) = self.round.filter(|_| rounds > 0.0) else { return 0.0 };
        let d = &self.ctx.fresh_deck;
        (self.seal_planets_in(d, self.consumable_slots(0), yours) - self.seal_planets_in(d, self.consumable_slots(-1), yours)) * rounds
    }

    /// The planets your Blue Seal cards make by Ante 8 on board `b` with `more` hand size,
    /// hands and discards a round and `slots` consumable slots more (a `Gain`'s), against your
    /// board: a board whose jokers make the round bigger or smaller (Juggler, Stuntman…) sees
    /// them in more or fewer cards (3 rounds an ante; 0 when the round and slots are yours)
    pub(super) fn seal_planets_for(&self, b: &Board, more: (i64, i64, i64), slots: i64) -> f64 {
        self.seal_planets_in_round(slots, &self.long_spec_for(b, more), b)
    }

    /// `seal_planets_for` on the round `sp` starts with, played on `b`
    fn seal_planets_in_round(&self, slots: i64, sp: &Spec, b: &Board) -> f64 {
        let Some(yours) = self.round else { return 0.0 };
        let (_, s) = b.at_blind_set(&sp.start);
        let round = (s.hand_size, s.hands, s.discards);
        if slots == 0 && round == yours {
            return 0.0;
        }
        let d = &self.ctx.fresh_deck;
        (self.seal_planets_in(d, self.consumable_slots(slots), round) - self.seal_planets_in(d, self.consumable_slots(0), yours)) * 3.0 * self.antes_left
    }

    /// `deck_value` round by round, on rounds `range` (round i draws the same cards for every
    /// deck), so changes can be compared on the same draws (`compare::race`). `income`: the
    /// money per ante its cards earn (the target race's for the set; `None`:
    /// `deck_income` of these decks), returned with the values. `planets_share`: the share of the run its Blue Seal planets
    /// come for (1: all of it; a change made later in the run, less). Round i is played with
    /// `decks[i % decks.len()]`: a change on a card you can't see (a tarot on a face-down card)
    /// is one deck for each of what the card could be (gap 25), each on its share of the same
    /// rounds every other deck is played on, its income worked out over all of them together;
    /// any other change is one deck.
    pub fn deck_rounds(&self, decks: &[Vec<Card>], money_once: f64, range: std::ops::Range<usize>, income: Option<f64>, planets_share: f64) -> (Vec<f64>, f64) {
        let (v, used) = self.deck_rounds_raw(decks, money_once, range.clone(), income, planets_share);
        let gone: Vec<Option<Vec<Card>>> = decks.iter().map(|d| without_new_glass(&self.ctx.fresh_deck, d)).collect();
        if gone.iter().all(Option::is_none) {
            return (v, used);
        }
        // a deck without new Glass is played as itself: the same as `v` on its rounds
        let gone: Vec<Vec<Card>> = gone.into_iter().zip(decks).map(|(g, d)| g.unwrap_or_else(|| d.clone())).collect();
        let (p, _) = self.deck_rounds_raw(&gone, money_once, range, Some(used), planets_share);
        (p.iter().zip(&v).map(|(p, v)| p + (v - p) * glass_presence(self.antes_left)).collect(), used)
    }

    fn deck_rounds_raw(&self, decks: &[Vec<Card>], money_once: f64, range: std::ops::Range<usize>, income: Option<f64>, planets_share: f64) -> (Vec<f64>, f64) {
        let base = self.deck_base().clone();
        let seed = self.ctx.opts.seed;
        // each distinct deck these rounds play once (draws of a face-down card often repeat one)
        let which: Vec<usize> = (0..decks.len()).map(|k| (0..k).find(|&x| decks[x] == decks[k]).unwrap_or(k)).collect();
        let used: Vec<bool> = (0..decks.len()).map(|k| which[k] == k && range.clone().any(|i| which[i % decks.len()] == k)).collect();
        let rounds = |income: f64| {
            let set: Vec<Option<(Board, RoundStart)>> =
                decks.iter().enumerate().map(|(k, d)| used[k].then(|| self.deck_round(d, self.run.dollars, money_once, income, self.seal_planets(d) * planets_share, (0, 0, 0)))).collect();
            crate::progress::par_rounds(range.len(), |k| {
                let i = range.start + k;
                let (bb, start) = set[which[i % set.len()]].as_ref().expect("a distinct deck");
                crate::sim::round_results(bb, start, i..i + 1, seed).remove(0)
            })
        };
        // (several decks: measured once, each by its share of the rounds)
        let used = income.unwrap_or_else(|| self.deck_income(decks.iter().map(|d| (1.0, d.clone())), (0, 0, 0)));
        let r = rounds(used);
        (r.iter().map(|x| x.total.max(1.0) / base.mean.max(1.0)).collect(), used)
    }

    /// A consumable used now against kept for a later hand, on the same projected rounds (round i
    /// the same draws for every deck): `now`, the decks its use here leaves (one for each of what
    /// a face-down card could be), `kept`, the one it would leave on each of several hands you'd
    /// hold later, each on its share of the rounds, never worth less than your deck as it is (it
    /// needn't be used)
    pub fn use_or_keep(&self, now: &[Vec<Card>], kept: &[Vec<Card>]) -> UseOrKeep {
        let on = |decks: &[Vec<Card>]| self.deck_rounds(decks, 0.0, 0..TAROT_ROUNDS, None, 1.0).0;
        // each later hand against every deck of `now` in turn, so none of them meets only one of
        // what a face-down card could be (round i: `now`'s i-th, the hand `hand_of` it)
        let (draws, hand_of) = (now.len().max(1), |i: usize| later_hand(i, now.len(), kept.len()));
        let kept_by_round: Vec<Vec<Card>> = (0..draws * kept.len()).map(|i| kept[hand_of(i)].clone()).collect();
        let (n, k, b) = (on(now), on(&kept_by_round), on(std::slice::from_ref(&self.ctx.fresh_deck)));
        let (k, hands) = if mean(&k) > mean(&b) { (k, kept.len()) } else { (b, 1) };
        let ratio = (mean(&n) / mean(&k).max(1e-9)).max(1e-9).ln();
        let logs: Vec<f64> = n.iter().zip(&k).map(|(n, k)| (n.max(1e-9) / k.max(1e-9)).ln() * ratio.signum()).collect();
        let by_hand: Vec<f64> = (0..hands).map(|h| mean(&logs.iter().enumerate().filter(|(i, _)| hands == 1 || hand_of(*i) == h).map(|(_, x)| *x).collect::<Vec<_>>())).collect();
        let shown = |d: &[f64]| super::compare::clearly_better(d, &vec![0.0; d.len()]);
        UseOrKeep { shown: if shown(&logs) && (hands == 1 || shown(&by_hand)) { ratio } else { 0.0 }, ratio, kept: mean(&k) }
    }

    /// Your deck as it is, projected the same way: the baseline deck changes are compared to
    pub fn deck_base(&self) -> &crate::sim::Stats {
        self.deck_base.get_or_init(|| {
            let _u = crate::progress::uncounted();
            self.deck_stats(&self.ctx.fresh_deck, self.run.dollars, 0.0, 0.0)
        })
    }

    /// A projected score as a ratio of the baseline (`sell` sold, its sale counted, a typical
    /// find in its place: `sell_base`)
    pub fn ratio(&self, v: f64, sell: Option<usize>) -> f64 {
        v / sell.and_then(|i| self.sell_base.get(i).copied().flatten()).unwrap_or(self.l0)
    }

    /// The share of its By Ante 8 a joker bought keeps for holding its slot for good: an eternal
    /// one (card.lua: it can't be sold) that takes a slot (not a Negative, which brings its own),
    /// `r` its By Ante 8 (a typical find in its slot = 1), `more` the eternal jokers bought with
    /// it before it (a pair's first). It's the k-th slot held for good, k counting your eternal
    /// jokers that take a slot and last to Ante 8, past the slots of a 5-slot row (a Negative's
    /// own slot not among them); by Ante 8 a strong board holds `ANTE8_SLOTS[k]` there, a joker
    /// you could sell is held while it's the better and then replaced, so against a sellable twin
    /// taken as worth max(r, 1) it keeps r / max(r, W): W that slot's worth, as far as the antes
    /// left still find it (`ETERNAL_FULL_ANTES`). A stand-in for that comparison, its two sides not
    /// in quite the same terms: `r` has the offer's price and rent in it (and the joker sold for
    /// it), `W` is what a joker you hold is worth against its sale, and the twin the ranking gives a
    /// sellable offer falls to `floor_for` (a typical find less its price), not to 1. 1 for any
    /// other joker, and for your first eternal (a typical find's slot). A heuristic (docs/design.md
    /// gap 27).
    pub fn slot_held(&self, j: &Joker, r: f64, more: usize) -> f64 {
        if !holds_slot_for_good(j) {
            return 1.0;
        }
        let held = (0..self.run.jokers.len().min(self.ctx.base.jokers.len())).filter(|&i| self.run.jokers[i].eternal && self.ctx.base.jokers[i].edition != Some(crate::model::Edition::Negative) && self.lasts(i)).count();
        // (the row's slots past 5, a Negative's own not among them: card.lua `Card:add_to_deck`,
        // the save's `card_limit` counts it)
        let negatives = (0..self.ctx.base.jokers.len()).filter(|&i| self.negative(i)).count() as i64;
        let past = (self.ctx.base.joker_slots - negatives - 5).max(0) as usize;
        let k = (held + more + 1).saturating_sub(past).clamp(1, ANTE8_SLOTS.len());
        let w = 1.0 + (ANTE8_SLOTS[k - 1] - 1.0) * (self.antes_left / ETERNAL_FULL_ANTES).min(1.0);
        r.max(1.0) / r.max(w)
    }
}

/// Money a rich run can't turn into more planet levels (`levels_for` reaches its 2 an ante at
/// the interest line + $30) goes on rerolls and packs, whichever split is worth more by Ante 8:
/// rerolls by the jokers they find, bought shop by shop (`money_value_with`, by their By Ante 8:
/// the best, each later buy ×0.6), packs ($4, 2
/// a shop) by a typical pack's best pick, each further pack worth ×0.8 of the one before (a
/// heuristic). The typical pack: Arcana, Celestial, Buffoon, Spectral and Standard by their
/// shop weights (game.lua P_CENTERS: 4, 4, 1.2, 0.6, 4; Standard counted as nothing).
/// Money held past the cap and money a board's jokers pay every ante past it (`factor_with`:
/// before each shop, as the walk takes a round's cash-out) are one budget. What it's built from
/// (`MoneyCurve`) can be carried to another long run of the same state: the projection's own
/// (`LongRun::past_cap`), built before the pool it's valued from.
pub(super) struct Spending {
    curve: MoneyCurve,
    shops: usize,
    /// The rerolls' walk, by the money held past the cap and the money more every ante past it
    /// (in $5 and $1 steps), and the joker row it starts from (`factor_on`: the row's change and
    /// the joker it puts on's By Ante 8, by its bits)
    rerolls: Mutex<std::collections::HashMap<RerollsKey, f64>>,
    /// Your jokers a find may take the place of (those at `swappable`, by their place in your
    /// row) as the rerolls' walk reads them (`advise::swap_yours`): each By Ante 8 over the board
    /// with a typical find in the place it stands in, as a pool joker's is in the place it goes
    /// in (`long_mult`): the best find put in place of a joker beats it exactly where its By
    /// Ante 8 is the higher, whoever put that one there (each after it counts ×0.6). Worked out
    /// the first time a walk needs them, on the long run the pool was valued on
    yours: OnceLock<Vec<(usize, Owned)>>,
    swappable: Vec<usize>,
    /// Whether `yours` were read on another long run than the one walked (`curve`)
    told: bool,
}

/// What `Spending::rerolls` remembers a walk by; the last, which of yours the long run walked keeps
/// (where they were read on another, `Spending::told`)
type RerollsKey = (i64, i64, i64, super::BoardChangeKey, u64, Vec<bool>);

/// What `Spending` values money past the cap from: the joker pool with each joker's By Ante 8
/// (what rerolls find), a typical pack's best pick, and your jokers a find may take the place of,
/// so another long run of the same state walks your row as this one does (`LongRun::past_cap`:
/// until 2026-12-12 with none of yours, and on a full row a slot it doesn't have)
#[derive(Debug, Clone)]
pub(crate) struct MoneyCurve {
    pool: Vec<Candidate>,
    pack_gain: f64,
    yours: Option<Vec<(usize, Owned)>>,
}

impl Spending {
    /// `swappable`: your jokers a find may take the place of, by their place in your row
    pub fn new(lr: &LongRun, pool: &[Candidate], tarots: &[TarotValue], tarot_long: &[f64], swappable: &[usize]) -> Spending {
        let gain_with = |vals: Vec<f64>, k: usize, sure: Option<usize>| if vals.is_empty() { 0.0 } else { (best_with(&vals, k, sure).0 - 1.0).max(0.0) };
        let gain = |vals: Vec<f64>, k: usize| gain_with(vals, k, None);
        let arcana = gain(tarot_long.iter().zip(tarots).filter(|(_, t)| !t.spectral).map(|(v, _)| v.max(1.0)).collect(), 3);
        let spectral = gain(tarot_long.iter().zip(tarots).filter(|(_, t)| t.in_pack_pool(lr.ctx.data, true)).map(|(v, _)| v.max(1.0)).collect(), 2);
        // (Telescope's planet always in it)
        let sure = telescope_hand(lr.ctx.run, &lr.ctx.base).map(|h| h as usize);
        let celestial = gain_with(HandType::ALL.iter().map(|&h| lr.planet(h).max(1.0)).collect(), 3, sure);
        let buffoon = gain(pool.iter().map(|c| c.long_mult.unwrap_or(1.0).max(1.0)).collect(), 2);
        let pack_gain = (4.0 * arcana + 4.0 * celestial + 1.2 * buffoon + 0.6 * spectral) / (4.0 + 4.0 + 4.0 + 1.2 + 0.6);
        Spending { swappable: swappable.to_vec(), ..Spending::of(lr.antes_left, MoneyCurve { pool: pool.to_vec(), pack_gain, yours: None }) }
    }

    /// From what another long run of the same state built it from (`curve`)
    pub fn of(antes_left: f64, mut curve: MoneyCurve) -> Spending {
        let told = curve.yours.is_some();
        let yours = curve.yours.take().map_or_else(OnceLock::new, OnceLock::from);
        Spending { told, curve, shops: (3.0 * antes_left).round() as usize, rerolls: Mutex::new(Default::default()), yours, swappable: vec![] }
    }

    /// With your jokers to swap given
    #[cfg(test)]
    pub fn with_yours(self, yours: Vec<(usize, Owned)>) -> Spending {
        Spending { yours: OnceLock::from(yours), ..self }
    }

    fn yours(&self, lr: &LongRun) -> &[(usize, Owned)] {
        self.yours.get_or_init(|| {
            let _u = crate::progress::uncounted();
            super::swap_yours(lr, &self.swappable)
        })
    }

    /// The same with your jokers read again, on the long run it's asked with next: the one built
    /// again counting money past the cap (`LongRun::past_cap`), where it keeps or lets go your
    /// jokers differently than the first. The options valued on it are scaled on its board, and a
    /// joker it keeps for its money past the cap would read under the typical find on the first,
    /// which counts none of it. (That long run's own `past_cap` keeps the first's: it's what
    /// decided its fates; the pool's finds are valued on the first too)
    pub(super) fn refated(self) -> Spending {
        Spending { yours: OnceLock::new(), rerolls: Mutex::new(Default::default()), told: false, ..self }
    }

    /// What it's built from, for another long run of the same state (`LongRun::past_cap`), your
    /// jokers read on `lr`, the long run its pool was valued on (`rerolls`: which of them that
    /// other one keeps)
    pub fn curve(&self, lr: &LongRun) -> MoneyCurve {
        MoneyCurve { yours: Some(self.yours(lr).to_vec()), ..self.curve.clone() }
    }

    /// The rerolls' walk from `excess` past the cap, with `flow` more money every ante past it
    /// than your board's (a third before each shop: rent in reverse; the walk pays your board's
    /// own at each cash-out), on the board an option leaves (`row`; `own`, the By Ante 8 of the
    /// joker it puts on). By Ante 8 is a ratio, so what the finds add is a share of that board,
    /// whatever it is over yours: that's its own long run's. `late`: what of the tags' money the
    /// next boss's cash-out pays past the cap (`factor_rows`). Remembered by the amounts and
    /// the row: one long run's (`lr`) only
    pub(super) fn rerolls(&self, lr: &LongRun, excess: f64, late: f64, flow: f64, row: &super::BoardChange, own: f64) -> f64 {
        // (no pool, a quick pass's: nothing to find)
        if self.curve.pool.is_empty() {
            return 1.0;
        }
        // (on another long run's board, `curve`: whether it keeps each of yours that one lets go,
        // as far as it has decided)
        let yours = self.yours(lr);
        let keeps = |i: usize| self.told && !lr.lets_go(i) && lr.holds_place(i);
        let kept: Vec<bool> = yours.iter().map(|&(i, o)| o.ends.is_some() && keeps(i)).collect();
        let key = ((excess / 5.0).round() as i64, flow.round() as i64, (late / 5.0).round() as i64, row.key(), if row.added.is_some() { own.to_bits() } else { 0 }, kept);
        if let Some(v) = self.rerolls.lock().unwrap().get(&key) {
            return *v;
        }
        let _u = crate::progress::uncounted();
        // From the joker row `row` leaves with its jokers a find may take the place of (yours but
        // those it takes off, the one it puts on), as the shop ranking's walks start from the
        // board an option leaves (`BoardChange::start`); a place it frees is a free slot
        // (one the first long run let go and the one walked keeps is only its place: the `flow` of
        // that board without it says already what it pays or costs, `LongRun::past_of`, so it
        // isn't stopped here too. The other way round, one the first kept, isn't stopped: gap 17)
        let mut mine: Vec<Owned> = yours.iter().filter(|e| !row.removed.contains(&e.0)).map(|&(i, o)| if keeps(i) { Owned { locks: o.locks, ..Owned::placed(o.ratio) } } else { o }).collect();
        // One it takes off that the long run doesn't hold to Ante 8 leaves in its place what your
        // row is still paid and charged for it till it stops: the option's long run counts what
        // it counts of that (`sold_now`), and the walk its places alone, or a let-go rental's
        // sale would read as its own row at the cap, richer by a round's rent, against yours (a
        // running-out rental sold early saves its rounds' rent, and the game pays no sale for one
        // Hex or Ankh destroys, where the walk pays it: heuristics)
        let mut left: Vec<Owned> = yours.iter().filter(|e| row.removed.contains(&e.0) && e.1.ends.is_some()).map(|e| e.1).collect();
        if row.added.is_some() {
            // (its own sale isn't paid when a find takes its place, as yours isn't, whose By Ante 8
            // is read with it in the money, nor its rent and money, in its long run: heuristic; the
            // one it replaces that runs out is paid its sale here, in no option's money)
            mine.push(Owned { ratio: own, place: Some(own), ..left.pop().unwrap_or(Owned::placed(own)) });
        }
        // (only in a place a find may take: with an Eternal or a pair put there it stops at once)
        let gone = left.split_off(left.len().min(row.slots.max(0) as usize));
        let slots = row.slots - left.len() as i64;
        mine.extend(left);
        // (each round's cash-out and your rent, as every walk; but from the money past the line
        // + $30 alone, so its interest is that money's, not the cap's you'd earn on all you hold:
        // gap 36 (a). The long run this factor scales counts the money too, as levels: gap 17's
        // two models of what money buys)
        let off = |f: fn(&Owned) -> f64| gone.iter().map(f).sum::<f64>();
        let rent = super::board_rent(lr.run) - key.1 as f64 / 3.0 - off(|o| o.rent);
        let from = Start { ratio: 1.0, slots, owned: &mine, rent, money: -off(|o| o.money), interest: -off(|o| o.interest), card: None, replaced: &[] };
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        // (the boss pays the part of the tags' money past the cap, `late`, instead of the whole)
        let shops = Shops { boss_bonus: key.2 * 5 - lr.at_boss.0 as i64, ..Shops::after(self.shops) };
        let v = money_value_with(lr, &self.curve.pool, &Kept::Weighted(&long), 1.0, key.0 as f64 * 5.0, shops, from);
        self.rerolls.lock().unwrap().insert(key, v);
        v
    }

    /// The money rerolls and packs start from (the planet-level cap: the interest line, the run's
    /// interest cap, + $30, a register value): every amount up to it has the same `factor`, so between two such amounts
    /// there is nothing to apply (with a tag held that pays at the next boss, up to `starts_now`: a
    /// shop's first ranking holds only those, `advise::FirstSink`)
    pub fn starts_at(lr: &LongRun) -> f64 {
        lr.line + 30.0
    }

    /// The most money you hold that passes the cap neither now nor with what the tags you hold pay
    /// at the next boss (`LongRun::at_boss`)
    pub fn starts_now(lr: &LongRun) -> f64 {
        Self::starts_at(lr) - lr.at_boss.0
    }

    /// What holding `m` is worth by Ante 8 through rerolls and packs (a factor; compare two
    /// amounts by their ratio)
    pub fn factor(&self, lr: &LongRun, m: f64) -> f64 {
        self.factor_with(lr, m, 0.0, 0.0)
    }

    /// `factor` at `m` over `factor` at `from`: exactly 1, nothing walked, where neither is past
    /// the cap
    pub fn ratio(&self, lr: &LongRun, m: f64, from: f64) -> f64 {
        self.ratio_later(lr, m, 0.0, from)
    }

    /// `ratio` with `later` more paid at the next boss's cash-out than the tags you hold pay there
    /// (`Gain::at_boss`)
    pub fn ratio_later(&self, lr: &LongRun, m: f64, later: f64, from: f64) -> f64 {
        if (m + later).max(from) <= Self::starts_now(lr) {
            return 1.0;
        }
        let row = super::BoardChange::default();
        self.factor_rows(lr, m, later, 0.0, 0.0, &row, 1.0) / self.factor(lr, from).max(1e-9)
    }

    /// `factor` from the joker row a shop option leaves (`row`: the jokers it takes off and the
    /// one it puts on, and the slots it frees or takes; its rent, money and interest your
    /// board's, as the long run it scales counts its own), so the rerolls a sale's money buys
    /// don't sell the joker it sold again, and a joker bought may be swapped for a find: `own`,
    /// its By Ante 8 as the options show it, over a typical find in its place (where the long run
    /// doesn't see your row full, in the place of the one that runs out, the joker it replaces
    /// counted as kept: the queue's "What's left of gap 17", (ab))
    pub fn factor_on(&self, lr: &LongRun, m: f64, row: &super::BoardChange, own: f64) -> f64 {
        self.factor_rows(lr, m, 0.0, 0.0, 0.0, row, own)
    }

    /// `factor` on a board whose jokers pay `flow` every ante past the cap (their money less
    /// rent: `LongRun::past_of`) where your board's pay `yours`: packs are bought from the money
    /// held past the cap and the board's flow over the shops ahead, its whole flow, so a few
    /// cents more or less cross no pack's price that your board's own flow already pays; the
    /// rerolls' walk takes what's left and the difference before each shop (it pays your
    /// board's money at each cash-out, `rerolls`), starting in debt where the packs took more
    /// than the money held (paid back from the rounds' money first). The difference in $1 steps
    /// an ante, in both.
    pub fn factor_with(&self, lr: &LongRun, m: f64, flow: f64, yours: f64) -> f64 {
        self.factor_rows(lr, m, 0.0, flow, yours, &super::BoardChange::default(), 1.0)
    }

    /// What a shop option's money `m` past the cap buys, as the factor on its long run the
    /// ranking applies, against the money `now` you hold on your row: on the joker row it leaves
    /// (`factor_on`), against what no money past the cap buys on that row, so what the row itself
    /// does to the shops ahead, which its long run counts (a sale's free slot filled), isn't
    /// counted again; on your row `ratio(m, now)`
    pub fn option_factor(&self, lr: &LongRun, m: f64, row: &super::BoardChange, own: f64, now: f64) -> f64 {
        let cap = Self::starts_now(lr);
        // (no money past the cap: the same walk on its row, the ratio 1)
        if m <= cap {
            return self.ratio(lr, cap, now);
        }
        self.factor_on(lr, m, row, own) / self.factor_on(lr, cap, row, own).max(1e-9) * self.ratio(lr, cap, now)
    }

    /// `factor_on` and `factor_with` in one, `later` as in `ratio_later`: what the tags pay past
    /// the cap comes on the rerolls' walk at the boss that pays it, not before
    #[allow(clippy::too_many_arguments)]
    fn factor_rows(&self, lr: &LongRun, m: f64, later: f64, flow: f64, yours: f64, row: &super::BoardChange, own: f64) -> f64 {
        let cap = Self::starts_at(lr);
        let excess = (m - cap).max(0.0);
        let late = (m + lr.at_boss.0 + later - cap).max(0.0) - excess;
        let more = (flow - yours).round();
        let total = excess + late + (yours + more) * self.shops as f64 / 3.0;
        let mut best = self.rerolls(lr, excess, late, more, row, own);
        let mut packs = 0.0;
        for p in 1..=(2 * self.shops) {
            if PACK_PRICE * p as f64 > total {
                break;
            }
            packs += self.curve.pack_gain * 0.8f64.powi(p as i32 - 1);
            best = best.max((1.0 + packs) * self.rerolls(lr, excess - PACK_PRICE * p as f64, late, more, row, own));
        }
        best
    }
}

/// A deck with more Glass cards than yours, after the extra ones break: Glass destroys the card
/// when it breaks (card.lua `shatter`), so they're gone (the ones that don't match a Glass card
/// of yours first). What they add counts for the share of the antes left they last
/// (`glass_presence`); the rest of the change in full. `None`: no more Glass than yours.
pub(super) fn without_new_glass(yours: &[Card], d: &[Card]) -> Option<Vec<Card>> {
    let glass = |c: &Card| c.enhancement == Some(crate::model::Enhancement::Glass);
    let new = d.iter().filter(|c| glass(c)).count().saturating_sub(yours.iter().filter(|c| glass(c)).count());
    if new == 0 {
        return None;
    }
    let mut pool: Vec<Card> = yours.iter().filter(|c| glass(c)).copied().collect();
    let mut unmatched: Vec<usize> = vec![];
    let mut matched: Vec<usize> = vec![];
    for (i, c) in d.iter().enumerate().filter(|(_, c)| glass(c)) {
        match pool.iter().position(|y| y.same_kind(c)) {
            Some(k) => {
                pool.remove(k);
                matched.push(i);
            }
            None => unmatched.push(i),
        }
    }
    let mut gone: Vec<usize> = unmatched.into_iter().chain(matched).take(new).collect();
    gone.sort_unstable_by(|a, b| b.cmp(a));
    let mut out = d.to_vec();
    for i in gone {
        out.remove(i);
    }
    Some(out)
}

/// The least chance of getting through the blinds ahead the board every change is measured on
/// (and placed at) is brought to (`Ahead`'s find): the shops'
/// estimate (`advise.rs` `survival_with`) counts only the jokers money finds, so a board it
/// still leaves near none meets the blinds stronger than that (planets, packs, tarots), and
/// against a chance near none any change would be worth many rounds (with the rule of three's
/// 3 wins in the runs instead, the same change was worth 9× more on 300 runs than on 60).
/// Hand-set, in the register.
pub(super) const AHEAD_FLOOR: f64 = 0.1;

/// The most sets of chained runs one search sizing the shops' find takes (`Ahead::find`,
/// `size_find`), and the most one search multiplies a score by: a budget, in the register. Within two standard
/// errors of the chance it's sized to (on the runs' count) it stops early.
const FIND_STEPS: usize = 6;
const FIND_MAX: f64 = 1000.0;

/// The most values of a joker's counter measured in the blinds ahead (`Ahead::counter`; the
/// rest read between them): a budget, in the register. Loyalty Card's cycle (6) and Seltzer's
/// hands left (at most the round's hands) fit; Yorick's discards (up to 23) are read between.
pub(super) const COUNTER_POINTS: usize = 8;

/// Before The Pillar, how a card's cost there is measured (`Ahead::played`): the random sets of
/// cards played this ante (a budget, in the register), their size (a play's most cards: the
/// cost read at a play's step, heuristic), and how far the fit shrinks a group's weight toward
/// nothing, in sets: a group seen in one set is halved, one seen in many barely (heuristic)
pub(super) const PILLAR_SETS: usize = 32;
pub(super) const PILLAR_SET_SIZE: usize = 5;
pub(super) const PILLAR_RIDGE: f64 = 1.0;

/// Least squares shrunk toward nothing (ridge): the weights `w` minimising |rows·w − y|² +
/// `lambda`·|w|², and each weight's standard error where each `y` has variance `var`
/// (Cov(w) = var·A⁻¹·XᵀX·A⁻¹, A = XᵀX + `lambda`·I), by Gauss-Jordan elimination (A is positive
/// definite for any `lambda` above 0)
fn ridge(rows: &[Vec<f64>], y: &[f64], lambda: f64, var: f64) -> (Vec<f64>, Vec<f64>) {
    let p = rows.first().map_or(0, Vec::len);
    let xtx: Vec<Vec<f64>> = (0..p).map(|i| (0..p).map(|j| rows.iter().map(|r| r[i] * r[j]).sum()).collect()).collect();
    // [A | I] reduced to [I | A⁻¹]
    let mut a: Vec<Vec<f64>> = (0..p).map(|i| (0..2 * p).map(|j| if j < p { xtx[i][j] + if i == j { lambda } else { 0.0 } } else if j - p == i { 1.0 } else { 0.0 }).collect()).collect();
    for k in 0..p {
        let piv = (k..p).max_by(|&x, &z| a[x][k].abs().total_cmp(&a[z][k].abs())).unwrap();
        a.swap(k, piv);
        let d = a[k][k];
        a[k].iter_mut().for_each(|x| *x /= d);
        for i in (0..p).filter(|&i| i != k) {
            let f = a[i][k];
            if f != 0.0 {
                let pivot = a[k].clone();
                a[i].iter_mut().zip(&pivot).for_each(|(x, y)| *x -= f * y);
            }
        }
    }
    let inv: Vec<&[f64]> = a.iter().map(|r| &r[p..]).collect();
    let xty: Vec<f64> = (0..p).map(|i| rows.iter().zip(y).map(|(r, y)| r[i] * y).sum()).collect();
    let w: Vec<f64> = (0..p).map(|i| (0..p).map(|j| inv[i][j] * xty[j]).sum()).collect();
    let se: Vec<f64> = (0..p)
        .map(|i| {
            let m: Vec<f64> = (0..p).map(|j| (0..p).map(|k| inv[i][k] * xtx[k][j]).sum()).collect();
            (var * (0..p).map(|j| m[j] * inv[j][i]).sum::<f64>()).max(0.0).sqrt()
        })
        .collect();
    (w, se)
}

/// What the board a round leaves is worth in the blinds still ahead in this ante (`Ctx::ahead`:
/// the Big Blind's if it's still to come (taken as played, not skipped), then the boss's), for
/// Best play's round. A choice is worth its chance to get through times the long-run value of
/// what it leaves you: each goal's change is the shift of the log-odds it gives (`shift_of`),
/// measured on your board carrying what the shops before each blind find (`find`: a multiplier
/// on every score, sized so your board gets through as often as the shop ranking's estimate
/// says, at least `AHEAD_FLOOR`), so every change is measured at the chance it's placed at
/// (`reference`, the find's measured chance): `sim::RoundGoals::value` adds the shifts of what
/// a round leaves and takes the chance they give against the reference, so several jokers'
/// changes stay between none and a sure pass, as the joint runs do (measured 2026-10-18, gap
/// 18). Each board is played through
/// those blinds one after another on the same runs (`sim::chained_runs`, by the simulated
/// player without goals, as the blind odds), so a joker's numbers carry from the Big Blind into
/// the boss as its rounds leave them. A change of your board counts only where the paired runs
/// show it either way (`compare::better_by`: the paired difference less 2 standard errors), else
/// it's nothing; money's is the shops' estimate's, which the runs size (`dollar`). The next ante isn't counted (your board meets it after shops Best play doesn't
/// model).
pub(super) struct Ahead<'a> {
    ctx: &'a Ctx<'a>,
    /// Your board's runs as it is (1: got through), once a goal needs them
    plain: OnceLock<Vec<f64>>,
    /// The shops' find before the floor (`shops_find`), and with it (`find`); your board's runs
    /// carrying each
    shops: OnceLock<Find>,
    find: OnceLock<Find>,
    /// A dollar's shift (`dollar`), once a goal needs it
    dollar: OnceLock<f64>,
    /// For each blind ahead, what the shops before it add to the boss's chance with the money you
    /// hold (the shop ranking's survival, `advise.rs` `survival_with`, against the boss's chance
    /// as it is, with that many shops: one before the first blind ahead, one more before each
    /// after it), never less than the blind's before; none where no shop pool is known (the
    /// quick pass)
    lifts: Vec<f64>,
    /// The same with $10 more (`dollar`)
    lifts_10: Vec<f64>,
}

/// The shops' find (`Ahead::find`): what it multiplies each blind's scores by (`at`), your
/// board's runs through the blinds ahead carrying it (`runs`), for each blind the boss's runs
/// carrying the find for the shops before it and the points the search that put them there
/// tried (`stages`; a shop that adds nothing keeps the one before's), and the multiplier the
/// floor added on every blind and its search's points (`floor`, `floor_curve`): where the find
/// for $10 more starts (`find_10`)
#[derive(Clone)]
struct Find {
    at: Vec<f64>,
    runs: Vec<f64>,
    stages: Vec<(Vec<f64>, Option<Curve>)>,
    floor: f64,
    floor_curve: Option<Curve>,
}

/// The points a search (`size_find`) tried, each (log of the multiplier, log-odds of the chance)
/// from where it started, the one it kept (`kept`, its log) and the log-odds it was after (`goal`)
#[derive(Clone, Debug)]
struct Curve {
    tried: Vec<(f64, f64)>,
    kept: f64,
    goal: f64,
}

impl Curve {
    /// The slope of the log-odds against the log of the multiplier across the search's last
    /// bracket (the highest tried short of its goal and the lowest past it); none without one
    fn bracket(&self) -> Option<f64> {
        let short = self.tried.iter().filter(|t| t.1 < self.goal).max_by(|a, b| a.0.total_cmp(&b.0))?;
        let past = self.tried.iter().filter(|t| t.1 >= self.goal && t.0 > short.0).min_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((past.1 - short.1) / (past.0 - short.0)).filter(|s| *s > 1e-9)
    }

    /// `bracket`, else the slope between the one kept and the one tried nearest it (a seed for a
    /// search, not a reading); none where they show no rise
    fn slope(&self) -> Option<f64> {
        self.bracket().or_else(|| {
            let kept = self.tried.iter().find(|t| t.0 == self.kept)?;
            let near = self.tried.iter().filter(|t| t.0 != self.kept).min_by(|a, b| (a.0 - self.kept).abs().total_cmp(&(b.0 - self.kept).abs()))?;
            Some((near.1 - kept.1) / (near.0 - kept.0)).filter(|s| *s > 1e-9)
        })
    }

    /// How much further (in the log of the multiplier) than the one kept, at log-odds `from`
    /// there, the log-odds reach `goal`, read off the points tried: between the one kept and the
    /// first tried past `goal` (so never past a multiplier the search saw get there), else by the
    /// slope across its last bracket; none where neither is there (it stopped short of its goal
    /// or on flat ground: what's read past its points then rests on a run or two)
    fn raise(&self, from: f64, goal: f64) -> Option<f64> {
        if goal <= from {
            return Some(0.0);
        }
        let past = self.tried.iter().filter(|t| t.0 > self.kept && t.1 >= goal).min_by(|a, b| a.0.total_cmp(&b.0));
        match past {
            Some(&(u, l)) => Some((goal - from) / (l - from) * (u - self.kept)),
            None => self.bracket().map(|s| (goal - from) / s),
        }
    }
}

/// The boss's chance as it is, and its chance by the money you'd hold with that many shops
/// before it (`Ahead::new`)
pub(super) type ShopsWith<'b> = (f64, &'b dyn Fn(f64, usize) -> f64);

impl<'a> Ahead<'a> {
    /// `None` with no blind ahead in this ante (outside a blind, or in the boss). `shops`: the
    /// boss's chance as it is and its chance by the money you'd hold with that many shops before
    /// it (`None`: no shop pool known, the quick pass: the shops add nothing counted there); in a
    /// blind, one shop comes before each blind ahead (the boss's are all of them)
    pub fn new(ctx: &'a Ctx<'a>, shops: Option<ShopsWith>) -> Option<Ahead<'a>> {
        if ctx.ahead.is_empty() {
            return None;
        }
        let d = ctx.run.dollars;
        let k = ctx.ahead.len();
        let lifts = |m: f64| (1..=k).map(|j| shops.map_or(0.0, |(p, with)| with(m, j) - p)).collect();
        Self::with_lifts(ctx, lifts(d), lifts(d + 10.0))
    }

    /// `new` with what the shops before each blind ahead add to the boss's chance given as it is
    /// (`lifts`, and with $10 more, `lifts_10`), each never below nothing nor below the blind
    /// before's (a blind carries every shop before it): skip-or-play's sides, whose shops and
    /// money aren't the ones you hold now (advise.rs)
    pub fn with_lifts(ctx: &'a Ctx<'a>, lifts: Vec<f64>, lifts_10: Vec<f64>) -> Option<Ahead<'a>> {
        if ctx.ahead.is_empty() {
            return None;
        }
        let rising = |mut l: Vec<f64>| {
            l.resize(ctx.ahead.len(), 0.0);
            let mut top = 0.0_f64;
            for x in l.iter_mut() {
                top = top.max(*x);
                *x = top;
            }
            l
        };
        Some(Ahead { ctx, plain: OnceLock::new(), shops: OnceLock::new(), find: OnceLock::new(), dollar: OnceLock::new(), lifts: rising(lifts), lifts_10: rising(lifts_10) })
    }

    /// What the blinds before the boss leave of its chance: your board's runs through the blinds
    /// ahead carrying the shops' find (`find`, before `AHEAD_FLOOR`), over the boss alone from
    /// your board carrying the same find, on the draws the boss has in those runs
    /// (`sim::chained_runs_from`): run by run, only what the blinds before it do to the board
    /// parts them, their risk, and what they grow (more than 1 where what those blinds leave the
    /// board, Green Joker's Mult or Space Joker's levels, outweighs their risk). Skip-or-play's
    /// sides (advise.rs) multiply the boss's chance as the money's walk estimates it by it: the
    /// find is sized only to within 2 standard errors of that estimate (`size_find`), so a
    /// chance read off it would part two sides by its sizing alone, where the ratio on the same
    /// draws carries little of it. Where the boss alone wins fewer than three runs the ratio
    /// can't be read (none, or a run or two, would make the blinds before it a sure pass or
    /// double it), so it is the chance through the blinds before it alone, on the same draws:
    /// what they leave the boss isn't told there (`three_wins`' count, as each round's floor)
    pub fn before_boss(&self) -> f64 {
        let k = self.ctx.ahead.len();
        if k < 2 {
            return 1.0;
        }
        let f = self.shops_find();
        let (b, n, seed) = (&self.ctx.base, self.ctx.opts.sims, self.ctx.opts.seed);
        let rounds: Vec<RoundStart> = self.ctx.ahead.iter().zip(&f.at).map(|(spec, &x)| self.round(spec, &[], None, x)).collect();
        let boss_wins = crate::sim::chained_runs_from(b, &rounds, k - 1, n, seed).into_iter().filter(|&w| w).count();
        if boss_wins as f64 >= three_wins(n) * n as f64 - 1e-9 {
            return mean(&f.runs) * n as f64 / boss_wins as f64;
        }
        let before = crate::sim::chained_runs(b, &rounds[..k - 1], n, seed);
        before.iter().filter(|&&w| w).count() as f64 / n.max(1) as f64
    }

    fn plain(&self) -> &[f64] {
        self.plain.get_or_init(|| {
            let _u = crate::progress::uncounted();
            self.runs_at(&self.ctx.base, &[], None, &vec![1.0; self.ctx.ahead.len()])
        })
    }

    /// The shops' find: what the shops before each blind add to the boss's chance with the money
    /// you hold (`lifts`, the shop ranking's estimate of what money buys: `advise.rs`
    /// `survival_with`), put on the board as a multiplier on every score in
    /// the blinds after those shops (each blind's target divided by it: every score ×x, which
    /// takes no slot and no joker reads), sized shop by shop where the estimate is measured, on
    /// the boss alone from your board as it is (`boss_runs`): the first shop's on every blind
    /// ahead, so the boss carrying it gets through as often as with the first shop's lift, then
    /// each next shop's on top of it from the blind after that shop on, to that many shops' lift
    /// (at most what the runs can tell from a sure pass, `shops_target`): a search over its log
    /// against the chance's log-odds (`size_find`, within 2 standard errors of the chance), none
    /// where the boss already gets through that often, and none for a shop that adds nothing to
    /// the ones before it. So a Small Blind's Big Blind carries one shop's find and the boss
    /// two, and a Big Blind that holds the chain back doesn't push the boss's find up. Then,
    /// where your board carrying them gets through these blinds less often than `AHEAD_FLOOR`,
    /// every blind's find is raised by one more multiplier so it does
    fn find(&self) -> &Find {
        self.find.get_or_init(|| {
            let _u = crate::progress::uncounted();
            let (n, base) = (self.n(), &self.ctx.base);
            let Find { mut at, runs: chain, stages, .. } = self.shops_find().clone();
            let (floor, runs, floor_curve) = size_find(AHEAD_FLOOR, 2.0 * se(AHEAD_FLOOR, n), n, None, chain, &|x| self.runs_at(base, &[], None, &at.iter().map(|m| m * x).collect::<Vec<f64>>()));
            at.iter_mut().for_each(|m| *m *= floor);
            Find { at, runs, stages, floor, floor_curve }
        })
    }

    /// `find` before `AHEAD_FLOOR` (its `floor` 1): the shops' multipliers, your board's runs
    /// carrying them and the stages' runs and curves
    fn shops_find(&self) -> &Find {
        self.shops.get_or_init(|| {
            let _u = crate::progress::uncounted();
            let (n, k) = (self.n(), self.ctx.ahead.len());
            let base = &self.ctx.base;
            let mut at = vec![1.0; k];
            // the boss alone from your board as it is (with one blind ahead, the same runs as
            // the chain's); not needed where the shops add nothing counted, with the money held
            // or $10 more (the quick pass)
            let counted = self.lifts.iter().chain(&self.lifts_10).any(|&l| l > 0.0);
            let mut boss = if !counted { vec![] } else if k == 1 { self.plain().to_vec() } else { self.boss_runs(1.0) };
            let alone = mean(&boss);
            let mut stages = Vec::with_capacity(k);
            // the points of the search that put the boss's runs where they are (a search that
            // found it there already, or none, leaves them as they were)
            let mut curve = None;
            for j in 0..k {
                if counted && (j == 0 || self.lifts[j] > self.lifts[j - 1]) {
                    let t = shops_target(alone, self.lifts[j], n);
                    let (x, r, c) = size_find(t, 2.0 * se(t, n), n, None, boss, &|x| self.boss_runs(at[k - 1] * x));
                    at[j..].iter_mut().for_each(|m| *m *= x);
                    boss = r;
                    curve = c.or(curve);
                }
                stages.push((boss.clone(), curve.clone()));
            }
            let chain = if at.iter().all(|&m| m == 1.0) {
                self.plain().to_vec()
            } else if k == 1 {
                boss
            } else {
                self.runs_at(base, &[], None, &at)
            };
            Find { at, runs: chain, stages, floor: 1.0, floor_curve: None }
        })
    }

    /// The multipliers on two or more blinds ahead of the shops' find with $10 more (`dollar`),
    /// and your board's runs carrying them, from the money held's (`find`): each blind's
    /// multiplier raised so the boss, carrying the money held's find for as many shops as come
    /// before that blind, would get through as much more often as $10 more adds to those shops'
    /// lift (`lifts_10` less `lifts`, the shop ranking's estimate) from where that find put it
    /// (the boss's chance it landed at: the difference of the lifts, not the lift with $10 more
    /// on its own, which against the search's 2 standard errors takes a typical $10 lift of
    /// 0.03-0.05 to nothing or twice over), at most what the runs tell from a sure pass
    /// (`shops_target`); never less on a blind than on the one before it (it carries every shop
    /// before it). Each read off the points the search that put the boss there tried
    /// (`Curve::raise`: up to the first past that chance, else the slope across its last
    /// bracket), so the find for $10 more comes from the same search; where they don't reach it
    /// (none tried, as the boss already got through that often, or no bracket) or `AHEAD_FLOOR`
    /// raised the find, by a search of its own (`size_find`, within one standard error of the
    /// difference on the same runs, at least a run; from those points' slope, or the floor's
    /// where it binds, unseeded where there are none) on the boss carrying the money held's
    /// find, the floor's too (a board the shops' find left near none barely moves on the boss
    /// alone: the multiplier that moves it a little there moves the floor's board a lot)
    fn find_10(&self) -> (Vec<f64>, Vec<f64>) {
        let f = self.find();
        let n = self.n();
        let lo = |p: f64| crate::sim::log_odds(p, n);
        let mut at = f.at.clone();
        for (j, m) in at.iter_mut().enumerate() {
            let d = self.lifts_10[j] - self.lifts[j];
            if d <= 0.0 {
                continue;
            }
            let (runs, curve) = &f.stages[j];
            let p = mean(runs);
            let read = curve.as_ref().filter(|_| f.floor == 1.0).and_then(|c| c.raise(lo(p), lo(shops_target(p, d, n).max(p))));
            *m *= match read {
                Some(u) => u.max(0.0).exp(),
                None => {
                    let start = if f.floor == 1.0 { runs.clone() } else { self.boss_runs(f.at[j]) };
                    let target = shops_target(mean(&start), d, n);
                    let seed = if f.floor == 1.0 { curve.as_ref() } else { f.floor_curve.as_ref() }.and_then(Curve::slope);
                    size_find(target, se(d.min(1.0), n).max(1.0 / n.max(1) as f64), n, seed, start, &|x| self.boss_runs(f.at[j] * x)).0
                }
            };
        }
        for j in 1..at.len() {
            at[j] = at[j].max(at[j - 1]);
        }
        let runs = if at == f.at { f.runs.clone() } else { self.runs_at(&self.ctx.base, &[], None, &at) };
        (at, runs)
    }

    /// The multipliers of the shops' find with $10 more (`find_10`) and your board's chance
    /// through the blinds ahead carrying them
    #[cfg(test)]
    pub(super) fn find_10_at(&self) -> (Vec<f64>, f64) {
        let (at, runs) = self.find_10();
        (at, mean(&runs))
    }

    /// The multipliers the shops' find puts on each blind ahead (`find`), and your board's
    /// chance through them carrying it
    #[cfg(test)]
    pub(super) fn find_at(&self) -> (Vec<f64>, f64) {
        let f = self.find();
        (f.at.clone(), mean(&f.runs))
    }

    /// Your board's runs carrying the shops' find: what every change is measured against
    fn now(&self) -> &[f64] {
        &self.find().runs
    }

    /// The runs each chance is measured on (`log_odds`' half a run)
    fn n(&self) -> usize {
        self.ctx.opts.sims
    }

    /// The chance every change is placed at: your board's through the blinds ahead carrying the
    /// shops' find (`find`), the chance every change was measured at
    fn reference(&self) -> f64 {
        mean(self.now())
    }

    /// The log-odds of `reference` (`sim::RoundGoals::ahead`)
    pub fn base(&self) -> f64 {
        crate::sim::log_odds(self.reference(), self.n())
    }

    /// What a shift is worth as a share of a round (the chance it gives against `reference`, less 1)
    pub fn share(&self, shift: f64) -> f64 {
        crate::sim::chance_ratio(self.base(), shift, 0.0) - 1.0
    }

    /// A dollar more at the round's end: what $10 more buys in the shops before each blind
    /// (`lifts_10` against `lifts`), as the shift of the log-odds through the blinds ahead between
    /// your board carrying the shops' find for $10 more and the money held's (`find`), a tenth of
    /// it; never below nothing. With one blind ahead, the boss's chance with $10 more is where
    /// the find put it plus what $10 more adds to the shops' lift (at most what the runs tell
    /// from a sure pass), as a find sized to that would get through (a search for it only adds
    /// its tolerance); with two, measured on the runs (`find_10`), as the Big Blind's find is sized
    /// on the boss. Not gated by the paired runs (`shift_of`): that $10 adds to the shops' lift
    /// is the shop ranking's estimate, gated by its own rule of three (`advise.rs`
    /// `measured_p`), and the runs measure how much it moves the blinds ahead where it's placed
    /// (on the same runs, a lift of 0.04 the find put on the boss was taken to nothing about half
    /// the time, as the simulated player's runs part both ways)
    pub fn dollar(&self) -> f64 {
        *self.dollar.get_or_init(|| {
            let _u = crate::progress::uncounted();
            if self.lifts_10.iter().zip(&self.lifts).all(|(t, l)| t <= l) {
                return 0.0;
            }
            let (n, k) = (self.n(), self.ctx.ahead.len());
            let lo = |p: f64| crate::sim::log_odds(p, n);
            let now = self.reference();
            let with = if k == 1 { shops_target(now, self.lifts_10[0] - self.lifts[0], n).max(now) } else { mean(&self.find_10().1) };
            ((lo(with) - lo(now)) / 10.0).max(0.0)
        })
    }

    /// `b`'s runs through the blinds ahead carrying the shops' find (`find`; `removed`: jokers
    /// taken off your board, for the hands and discards they bring; `deck`: your deck changed)
    fn runs(&self, b: &Board, removed: &[&Joker], deck: Option<&[Card]>) -> Vec<f64> {
        self.runs_at(b, removed, deck, &self.find().at)
    }

    /// `runs` with every score in each blind multiplied by its `find`
    fn runs_at(&self, b: &Board, removed: &[&Joker], deck: Option<&[Card]>, find: &[f64]) -> Vec<f64> {
        let rounds: Vec<RoundStart> = self.ctx.ahead.iter().zip(find).map(|(spec, &x)| self.round(spec, removed, deck, x)).collect();
        self.chained(b, &rounds)
    }

    /// The boss alone (the last blind ahead) from your board as it is, every score ×`x`: where
    /// the shops' estimate is measured (`find`)
    fn boss_runs(&self, x: f64) -> Vec<f64> {
        let b = &self.ctx.base;
        let spec = self.ctx.ahead.last().expect("a blind ahead");
        self.chained(b, &[self.round(spec, &[], None, x)])
    }

    /// Blind `spec`'s round (as `runs`), every score ×`find`
    fn round(&self, spec: &Spec, removed: &[&Joker], deck: Option<&[Card]>, find: f64) -> RoundStart {
        let mut sp = spec.clone();
        if let Some(d) = deck {
            sp.start.deck = d.to_vec();
        }
        let mut start = super::apply_mods(&sp.start, &[], removed);
        start.target /= find;
        // (a boss a Boss Tag rolls again: each it can be)
        start.pool = start.pool.map(|p| p.iter().map(|(k, t)| (k.clone(), t / find)).collect());
        // (a chain counts its own hands, and the boss alone the ones its earlier blinds take:
        // `sim::chained_runs_from`)
        start.later = None;
        start
    }

    fn chained(&self, b: &Board, rounds: &[RoundStart]) -> Vec<f64> {
        crate::sim::chained_runs(b, rounds, self.ctx.opts.sims, self.ctx.opts.seed).into_iter().map(|w| if w { 1.0 } else { 0.0 }).collect()
    }

    /// The blinds still ahead as `through` plays them: each blind's round, every score ×its
    /// shops' find (`find`)
    pub fn through_rounds(&self) -> Vec<RoundStart> {
        self.ctx.ahead.iter().zip(&self.find().at).map(|(spec, &x)| self.round(spec, &[], None, x)).collect()
    }

    /// The share of `runs` chained runs (from `seed`) in which `b`, a board a round ends on (its
    /// jokers as the round left them, `Board::played_ante` the cards it played, which The
    /// Pillar debuffs), gets through `rounds` (`through_rounds`), played by the simulated player
    /// without goals as every change here is measured: two boards on the same seed are dealt
    /// the same (each round's deal and deck order; their draws part once their choices do).
    /// The judge's (`Options::judge_chain`), not the advice's
    pub fn through(b: &Board, rounds: &[RoundStart], runs: usize, seed: u64) -> f64 {
        let b = Board { goals: None, ..b.clone() };
        let won = crate::sim::chained_runs(&b, rounds, runs, seed);
        won.iter().filter(|&&w| w).count() as f64 / won.len().max(1) as f64
    }

    /// Runs `with` against `against` (the same runs, both carrying the shops' find) as the shift
    /// of the log-odds between their chances, when the paired runs show them apart; nothing
    /// otherwise
    fn shift_of(&self, with: &[f64], against: &[f64]) -> f64 {
        use super::compare::better_by;
        if better_by(with, against, false) <= 0.0 && better_by(against, with, false) <= 0.0 {
            return 0.0;
        }
        let n = self.n();
        crate::sim::log_odds(mean(with), n) - crate::sim::log_odds(mean(against), n)
    }

    fn shift(&self, b: &Board, removed: &[&Joker]) -> f64 {
        self.shift_of(&self.runs(b, removed, None), self.now())
    }

    /// Your joker `i`'s Mult, ×Mult and Chips (the numbers `Joker::lasting` counts; only
    /// `fields`, the ones its rounds move, the rest nothing) in the blinds ahead
    /// (`sim::AheadWorth`, shifts): per unit above where they are, on the steps `joker_worth`
    /// takes (`GROWTH_STEPS`); below, per unit down a step of the same size and past it down to
    /// none (Mult 0, ×1, Chips 0: a reset), as a blind's chance isn't linear in them (a flush
    /// board can take +2 Mult with its boss's chance unmoved and lose a quarter of it without the
    /// 7 it has); and losing it, at least what its numbers at none cost. Never below nothing per
    /// unit, and losing it never a gain.
    pub fn joker(&self, i: usize, fields: [bool; 3]) -> crate::sim::AheadWorth {
        let base = &self.ctx.base;
        let start = base.jokers[i].lasting();
        let none = [0.0, 1.0, 0.0];
        let set = |f: usize, to: f64| {
            let mut b = base.clone();
            let c = &mut b.jokers[i];
            match f {
                0 => c.mult = to,
                1 => c.x_mult = to,
                _ => c.extra.chips = to,
            }
            b
        };
        let mut w = crate::sim::AheadWorth { knot: std::array::from_fn(|f| (start[f] - GROWTH_STEPS[f]).max(none[f])), lost: true, ..Default::default() };
        for f in (0..3).filter(|&f| fields[f]) {
            w.up[f] = (self.shift(&set(f, start[f] + GROWTH_STEPS[f]), &[]) / GROWTH_STEPS[f]).max(0.0);
            if start[f] <= none[f] {
                continue;
            }
            let at_knot = self.shift(&set(f, w.knot[f]), &[]);
            w.near[f] = (at_knot / (w.knot[f] - start[f])).max(0.0);
            if w.knot[f] > none[f] {
                w.far[f] = ((self.shift(&set(f, none[f]), &[]) - at_knot) / (none[f] - w.knot[f])).max(0.0);
            }
        }
        // losing it costs at least what its numbers at none do (where its loss alone isn't shown
        // but a fall is, the fall still counts: `AheadWorth::of` floors at `gone`)
        w.gone = w.loss(self.shift(&super::without(base, i), &[&base.jokers[i]]), &start);
        w
    }

    /// Your joker `i`'s counter (`Joker::counter`: Loyalty Card's place in its cycle, Yorick's
    /// discards to its next step, Seltzer's hands left) at each value the round in play can leave
    /// it at (`Joker::counter_after`, with the hands and discards it has left: at most 5 cards a
    /// discard, the game's limit, and what the boss's press-play step takes a hand,
    /// `engine::hook_takes`), as the shift each gives against the counter where it is now
    /// (`shift`, on the same runs as every change; none where they don't show it): so the hands
    /// a round takes land Loyalty Card's ×Mult on a hand of the blinds ahead or off them all. At
    /// most `COUNTER_POINTS` values measured: every so many of them in the order the fewest
    /// hands and cards reach them, the first and the last included, so the nearest are always
    /// measured (Yorick's next discard, across its wrap too); the rest read between them by value
    /// (`sim::CounterWorth::of`). None where it has no counter or the round can't move it.
    pub fn counter(&self, i: usize) -> Option<crate::sim::CounterWorth> {
        let base = &self.ctx.base;
        let j = &base.jokers[i];
        let start = j.counter(base.hands_played)?;
        let (hands, discards) = self.ctx.specs.iter().find(|s| s.in_progress())?.start.hands_on(base);
        let cards = 5 * discards.max(0) + crate::engine::hook_takes(base, usize::MAX) as i64 * hands.max(0);
        // in the order the fewest moves (hands and cards) reach them, each once
        let mut reach: Vec<(i64, f64)> = (0..=hands.max(0)).flat_map(|h| (0..=cards).filter_map(move |c| j.counter_after(base.hands_played, h, c).map(|v| (h + c, v)))).filter(|&(_, v)| v != start).collect();
        reach.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut values: Vec<f64> = vec![];
        for (_, v) in reach {
            if !values.contains(&v) {
                values.push(v);
            }
        }
        if values.is_empty() {
            return None;
        }
        if values.len() > COUNTER_POINTS {
            let n = values.len() - 1;
            values = (0..COUNTER_POINTS).map(|k| values[k * n / (COUNTER_POINTS - 1)]).collect();
        }
        let shifts = par_map(&values, |&v| {
            let mut b = base.clone();
            b.jokers[i].set_counter(base.hands_played, v);
            self.shift(&b, &[])
        });
        let mut at: Vec<(f64, f64)> = values.into_iter().zip(shifts).chain([(start, 0.0)]).collect();
        at.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(crate::sim::CounterWorth { start, at })
    }

    /// One more level of hand `h` (a Blue Seal's planet, used as the simulated round uses one:
    /// Constellation's ×0.1 with it): its shift, never below nothing
    pub fn level(&self, h: HandType) -> f64 {
        let mut levels = [0; 12];
        levels[h as usize] = 1;
        let planet = crate::sim::Use { levels, planet: true, ..Default::default() };
        planet.apply(&self.ctx.base, &[]).map_or(0.0, |(b, _)| self.shift(&b, &[]).max(0.0))
    }

    /// Each card of `hand` and of the draw pile (`pile`) not played this ante yet, as the shift
    /// playing it this round gives the blinds still ahead (`sim::RoundGoals::played_ahead`),
    /// where one of them debuffs the cards played this ante (The Pillar: blind.lua
    /// `Blind:debuff_card`, `ability.played_this_ante`). Measured at a play's size: `PILLAR_SETS`
    /// sets of `PILLAR_SET_SIZE` of those cards drawn at random, each played this ante on the
    /// same chained runs (`sim::chained_runs_played`: the rounds before that blind played once,
    /// then each set's from the board they leave, the first set none), your board carrying the
    /// shops' find as every change is measured; each set's shift of the log-odds there taken as
    /// it comes, unrounded by a test, and a card's share fitted over all of them as the sum of
    /// what each group the game defines for it adds (every card played, the group The Pillar
    /// reads, so a cost common to all cards isn't split between suits and ranks; its suit, by
    /// `Card:is_suit`: none for a
    /// Stone card, every suit for a Wild card, which its enhancement carries; its rank, by
    /// `Card:get_id`: none for a Stone card; its enhancement, edition and seal), by least
    /// squares shrunk toward nothing by `PILLAR_RIDGE`, each group's weight counted only where
    /// it's two standard errors from nothing (each set's noise from its paired runs' differences
    /// from yours), so the runs' noise on a board through those blinds anyway moves no pick
    /// (2026-11-30: without it, 6 of 43 picks moved judged worse through The Pillar, one adding
    /// junk cards a noisy weight read as a gain) (heuristic: linear in the cards at a
    /// play's size, so a Flush board losing its suit's cards one play at a time reads the step
    /// of a play, not of every card of the suit at once). So two cards alike cost the same; an
    /// off-suit card can still carry a little of a suit's cost through the every-card group, as
    /// each group is tested on its own (gap 15, "Left": a test of each card's own cost). None where the sets together
    /// don't move the runs (the paired test, `compare::better_by`, on each run's share of sets
    /// that get through against your board's), so a board through those blinds anyway counts
    /// nothing; either sign (a debuffed face card doesn't reset Ride the Bus). A face-down card
    /// none (you can't tell which it is). One entry a kind of card (`Card::like`). None where no
    /// blind ahead reads what was played.
    pub fn played(&self, hand: &[Card], pile: &[Card]) -> Vec<(Card, f64)> {
        use crate::model::Enhancement;
        let Some(from) = self.ctx.ahead.iter().position(|s| crate::engine::score::debuffs_played(&s.start.blind) && !s.start.disabled) else { return vec![] };
        let open = |c: &&Card| !c.played_this_ante && !c.face_down;
        if !hand.iter().any(|c| open(&c)) {
            return vec![];
        }
        let mut cards: Vec<Card> = hand.iter().chain(pile).filter(open).map(|c| Card { debuff: false, ..*c }).collect();
        // in one fixed order before the sets are drawn, however they came
        cards.sort_by_key(Card::order_key);
        // a card's groups, as the game reads them (card.lua `Card:is_suit`, `Card:get_id`)
        let groups = |c: &Card| -> Vec<String> {
            let (stone, wild) = (c.enhancement == Some(Enhancement::Stone), c.enhancement == Some(Enhancement::Wild));
            // every card played: what The Pillar's debuff costs whatever the card is
            let mut g = vec!["played".to_string()];
            if !stone && !wild {
                g.push(format!("suit {:?}", c.suit));
            }
            if !stone {
                g.push(format!("rank {}", c.rank.0));
            }
            g.extend(c.enhancement.map(|e| format!("enhancement {e:?}")));
            g.extend(c.edition.map(|e| format!("edition {e:?}")));
            g.extend(c.seal.map(|e| format!("seal {e:?}")));
            g
        };
        let mut names: Vec<String> = cards.iter().flat_map(groups).collect();
        names.sort();
        names.dedup();
        // the sets: none first, then random ones at a play's size (seeded: the same every time)
        let size = PILLAR_SET_SIZE.min(cards.len());
        let mut rng = crate::engine::rng::Rng::new(self.ctx.opts.seed ^ 0x7069_6c6c_6172);
        let sets: Vec<Vec<Card>> = std::iter::once(vec![])
            .chain((0..PILLAR_SETS).map(|_| {
                let mut idx: Vec<usize> = (0..cards.len()).collect();
                for k in 0..size {
                    let j = k + rng.below(idx.len() - k);
                    idx.swap(k, j);
                }
                idx[..size].iter().map(|&i| cards[i]).collect()
            }))
            .collect();
        let rounds: Vec<RoundStart> = self.ctx.ahead.iter().zip(&self.find().at).map(|(spec, &x)| self.round(spec, &[], None, x)).collect();
        let runs = crate::sim::chained_runs_played(&self.ctx.base, &rounds, from, &sets, self.n(), self.ctx.opts.seed);
        let as_f = |r: &[bool]| r.iter().map(|&w| if w { 1.0 } else { 0.0 }).collect::<Vec<f64>>();
        let none = as_f(&runs[0]);
        // the gate: each run's share of the sets that get through, against your board's
        let share: Vec<f64> = (0..none.len()).map(|i| runs[1..].iter().filter(|r| r[i]).count() as f64 / PILLAR_SETS as f64).collect();
        use super::compare::better_by;
        if better_by(&share, &none, false) <= 0.0 && better_by(&none, &share, false) <= 0.0 {
            return vec![];
        }
        let n = self.n();
        let at_none = crate::sim::log_odds(mean(&none), n);
        let shifts: Vec<f64> = runs[1..].iter().map(|r| crate::sim::log_odds(mean(&as_f(r)), n) - at_none).collect();
        // the fit: each set's shift as the sum over its cards of their groups' weights
        let rows: Vec<Vec<f64>> = sets[1..]
            .iter()
            .map(|set| names.iter().map(|g| set.iter().filter(|c| groups(c).contains(g)).count() as f64).collect())
            .collect();
        // each set's shift as noisy as the paired runs make it: the variance of its runs'
        // differences from yours, put in log-odds at the chance between the two (the delta
        // method), averaged over the sets
        let var_of = |r: &[bool]| {
            let d: Vec<f64> = r.iter().zip(&runs[0]).map(|(&a, &b)| f64::from(u8::from(a)) - f64::from(u8::from(b))).collect();
            let m = mean(&d);
            let v = d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n as f64 - 1.0).max(1.0) / n as f64;
            let p = (mean(&as_f(r)) + mean(&none)) / 2.0;
            let p = (p * n as f64 + 0.5) / (n as f64 + 1.0);
            v / (p * (1.0 - p)).powi(2)
        };
        let var = runs[1..].iter().map(|r| var_of(r)).sum::<f64>() / PILLAR_SETS as f64;
        let (w, se) = ridge(&rows, &shifts, PILLAR_RIDGE, var);
        // a group's weight counted only where the runs show it: two standard errors from nothing
        let w: Vec<f64> = w.iter().zip(&se).map(|(&w, &se)| if w.abs() > 2.0 * se { w } else { 0.0 }).collect();
        let cost = |c: &Card| -> f64 { groups(c).iter().filter_map(|g| names.iter().position(|x| x == g)).map(|i| w[i]).sum() };
        let mut kinds: Vec<(Card, f64)> = vec![];
        for c in &cards {
            if !kinds.iter().any(|(k, _)| k.like(c)) {
                kinds.push((*c, cost(c)));
            }
        }
        kinds.retain(|(_, s)| *s != 0.0);
        kinds
    }

    /// The runs with your deck as `deck` (your fresh deck with a consumable used on a card)
    pub fn deck_runs(&self, deck: &[Card]) -> Vec<f64> {
        self.runs(&super::board_with_deck(&self.ctx.base, deck), &[], Some(deck))
    }

    /// Your deck as `deck` against the runs `against` (`deck_runs` of the deck it's weighed
    /// against: a consumable's card drawn against its target in your hand), as a share of a
    /// round (`share`), never below nothing
    pub fn deck(&self, deck: &[Card], against: &[f64]) -> f64 {
        self.share(self.shift_of(&self.deck_runs(deck), against)).max(0.0)
    }
}

/// The later hand round `i` is played on, of `hands`, where the use now leaves one of `decks`
/// (round i its i-th): each run of `decks` rounds starts one hand further on, so every hand
/// meets every deck and all get the same number of rounds (to within one, at 1, 4 or 8 decks)
fn later_hand(i: usize, decks: usize, hands: usize) -> usize {
    let decks = decks.max(1);
    (i % decks + i / decks) % hands.max(1)
}

/// A consumable used now against kept for a later hand (`LongRun::use_or_keep`)
#[derive(Debug, Clone, Copy)]
pub struct UseOrKeep {
    /// The log of the two's ratio by Ante 8 (above 0: better used now)
    pub ratio: f64,
    /// The same where the rounds show it, else 0 (as `compare` tells any two options apart, two
    /// standard errors: round by round, and hand by hand, as a few hands stand for all you could
    /// be dealt)
    pub shown: f64,
    /// What keeping it is worth beside your deck as it is
    pub kept: f64,
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// `Ahead::find`'s chance for the boss: its chance as it is `alone`, plus what the shops add
/// (`lift`), at most what `n` runs tell from a sure pass (the rule of three's 3 runs short of
/// all, `advise.rs` `three_wins`: closer, the find would be sized to the hardest few runs)
fn shops_target(alone: f64, lift: f64, n: usize) -> f64 {
    (alone + lift).min(1.0 - super::three_wins(n))
}

/// The multiplier on every score (at least 1, at most `FIND_MAX`) whose runs (`runs_at(x)`,
/// `n` of them; `plain` at 1) get through closest to `target` (the smallest of those as close),
/// those runs, and the points it tried (`Curve`): none (1, no points) when `plain` is already
/// within `tol` of it or past it; else its log searched against the log-odds of the chance, a
/// step past the last one tried while none reached `target` (from ×2, or from the slope `seed`
/// (`Ahead::find_10`: the floor's), then each step's slope, at most ×10 a step and, unseeded, at
/// least ×1.1, ×10 where the step before moved nothing, two such steps ending it; seeded, a step
/// that moves nothing keeps the slope), then between the two either side of it (the secant, kept
/// a tenth inside them), at most `FIND_STEPS` sets of runs, stopping once within `tol`
/// (`Ahead::find`: two standard errors of the chance; `find_10`: one of a difference on paired
/// runs)
fn size_find(target: f64, tol: f64, n: usize, seed: Option<f64>, plain: Vec<f64>, runs_at: &dyn Fn(f64) -> Vec<f64>) -> (f64, Vec<f64>, Option<Curve>) {
    let close = |p: f64| (p - target).abs() <= tol;
    let p0 = mean(&plain);
    if p0 >= target || close(p0) {
        return (1.0, plain, None);
    }
    let lo = |p: f64| crate::sim::log_odds(p, n);
    let goal = lo(target);
    // (log of the multiplier, log-odds): the highest tried below the target and the lowest at
    // or past it; the closest tried, with its runs
    let mut below = (0.0, lo(p0));
    let mut above: Option<(f64, f64)> = None;
    let mut best = (0.0, plain);
    let mut slope = seed.filter(|&s| s > 1e-9);
    let mut flat = 0;
    // every (log of the multiplier, log-odds) tried, for where it landed (`Curve`)
    let mut tried = vec![below];
    for _ in 0..FIND_STEPS {
        let u = match above {
            Some(a) => {
                let t = ((goal - below.1) / (a.1 - below.1).max(1e-9)).clamp(0.1, 0.9);
                below.0 + t * (a.0 - below.0)
            }
            None => {
                // a seeded search's steps may be as small as their slope says (a $10 move is
                // often less than ×1.1)
                let least = if seed.is_some() { 0.0 } else { 0.1 };
                let step = slope.map_or(2f64.ln(), |s| if s > 1e-9 { (goal - below.1) / s } else { 10f64.ln() }).clamp(least, 10f64.ln());
                (below.0 + step).min(FIND_MAX.ln())
            }
        };
        let runs = runs_at(u.exp());
        let p = mean(&runs);
        let l = lo(p);
        tried.push((u, l));
        let (d, d_best) = ((p - target).abs(), (mean(&best.1) - target).abs());
        let done = close(p);
        if d < d_best || (d == d_best && u < best.0) {
            best = (u, runs);
        }
        if done {
            break;
        }
        if p >= target {
            above = Some((u, l));
        } else {
            // a seeded search's small steps often move no run: its slope stands and it steps
            // again, where an unseeded one takes ×10 and stops after two
            let rose = l > below.1;
            flat = if !rose && above.is_none() { flat + 1 } else { 0 };
            if u > below.0 && (rose || seed.is_none()) {
                slope = Some((l - below.1) / (u - below.0));
            }
            let top = u >= FIND_MAX.ln();
            below = (u, l);
            if top || (flat >= 2 && seed.is_none()) {
                break;
            }
        }
    }
    (best.0.exp(), best.1, Some(Curve { tried, kept: best.0, goal }))
}

/// The standard error of a chance `p` measured on `n` runs
fn se(p: f64, n: usize) -> f64 {
    (p * (1.0 - p) / n.max(1) as f64).sqrt()
}

// The money's walk: what money buys shop by shop in the shops ahead (`money_value_with`), from
// the board a shop option leaves (`Start`), the jokers it keeps valued together (`Kept`) on your
// board's scores in a round (`Scores`). Moved here from advise.rs (rule 1: valuation in value.rs).

/// Your board's scores in one round, as the jokers the money finds are combined on there
/// (`Kept::Chances`): a lognormal with the spread of its p10 and p90 (at least 0.05 in log
/// terms: heuristic, in the register), placed so your board's own chance comes out as
/// simulated (moved along the scores, so 0 and 1 stay its bounds); where none of its rounds got
/// through (or all did), no nearer to the target than the rule of three allows (half a round in
/// its count) and no nearer than its median puts it
pub(super) struct Scores {
    pub(super) round: usize,
    pub(super) mean: f64,
    /// Your board's chance there is 0 or 1 in its rounds (placed by the rule of three)
    pub(super) sure: bool,
    /// (log of the multiplier on every score that brings its chance to a half, the spread of the
    /// log scores); for a mix of bosses (`mix`) the shift on every boss's fit, and 1
    pub(super) at: (f64, f64),
    /// A round against one of several bosses, each as likely (`Scores::mixed`): your board's fit
    /// against each, its gap and spread
    pub(super) mix: Option<std::sync::Arc<[(f64, f64)]>>,
    /// The mix's chance at `MIX_POINTS` multipliers, their logs evenly from `MIX_LX` to its
    /// negative (`mix_lx`)
    pub(super) curve: Option<std::sync::Arc<[f64]>>,
    /// With a boss reroll to use on this round's boss (Director's Cut, Retcon:
    /// `Scores::with_reroll`), the chance at the same multipliers, each boss the round can be
    /// kept or rerolled into the others, whichever reads higher there (`chance_rerolled`)
    pub(super) reroll: Option<std::sync::Arc<[f64]>>,
    /// Another board's scores (`Scores::on_board`): your board's there, on which the pool's jokers
    /// were simulated (`joker_ratio`)
    pub(super) yours: Option<std::sync::Arc<Scores>>,
    /// Against other bosses than the one the pool's jokers were simulated at (a Boss Tag's new
    /// one): a joker's own chance there isn't known, only its scores against your board's
    /// (`Scores::on_new_boss`, `Kept::of`)
    pub(super) unmet: bool,
}

/// The grid a mix of bosses' chance is read on (`Scores::mixed`): this many multipliers on your
/// board's scores, their logs evenly from −8 to 8 (×1/3000 to ×3000; past them a mix is at its
/// bounds), read linearly between them (a budget: off by at most about 2e-4 of a chance, where
/// a boss's scores spread least, 0.05 in log terms)
const MIX_POINTS: usize = 4097;
const MIX_LX: f64 = -8.0;

fn mix_lx(k: usize) -> f64 {
    MIX_LX + 2.0 * MIX_LX.abs() * k as f64 / (MIX_POINTS - 1) as f64
}

/// A chance read on the grid of `mix_lx` at `lx`, linearly between its points (at its bounds
/// past them)
fn on_grid(c: &[f64], lx: f64) -> f64 {
    let f = ((lx - MIX_LX) / (2.0 * MIX_LX.abs()) * (MIX_POINTS - 1) as f64).clamp(0.0, (MIX_POINTS - 1) as f64);
    let k = (f as usize).min(MIX_POINTS - 2);
    c[k] + (c[k + 1] - c[k]) * (f - k as f64)
}

impl Scores {
    /// Your board's scores in round `i` from its simulated odds there (none simulated, or a board
    /// that scores nothing: several jokers count as the best of them); a round whose boss isn't
    /// drawn yet (the next ante's, `RoundStart::pool`) a mix of your board's scores against each
    /// boss it can be (`Ctx::next_bosses`), moved together to your simulated chance against the
    /// pool (`Scores::mixed`)
    pub(super) fn of(ctx: &Ctx, i: usize, base: &[(f64, Stats)]) -> Scores {
        let none = Scores { round: i, mean: f64::INFINITY, sure: true, at: (f64::INFINITY, 1.0), mix: None, curve: None, reroll: None, yours: None, unmet: false };
        let Some(((p, st), spec)) = base.get(i).zip(ctx.specs.get(i)) else { return none };
        if spec.start.pool.as_deref().is_some_and(|pool| !pool.is_empty()) {
            return Scores::mixed(i, *p, st, ctx.next_bosses(spec));
        }
        Scores::from_odds(i, *p, st, spec.start.target)
    }

    /// The same from your board's chance `p` and scores `st` in a round of `target` (a blind
    /// `specs` doesn't hold, `Ctx::before`: `round` then names none of `specs`)
    pub(super) fn from_odds(i: usize, p: f64, st: &Stats, target: f64) -> Scores {
        if st.p50 <= 0.0 || st.mean <= 0.0 || target <= 0.0 {
            return Scores { round: i, mean: f64::INFINITY, sure: true, at: (f64::INFINITY, 1.0), mix: None, curve: None, reroll: None, yours: None, unmet: false };
        }
        let spread = ((st.p90.max(1.0).ln() - st.p10.max(1.0).ln()) / (2.0 * 1.281_551_6)).max(0.05);
        let half = 0.5 / st.n.max(1) as f64;
        let fit = (target / st.p50).ln();
        let to = |q: f64| spread * normal_quantile_above(q);
        let gap = if p <= 0.0 {
            fit.max(to(half))
        } else if p >= 1.0 {
            fit.min(to(1.0 - half))
        } else {
            to(p)
        };
        Scores { round: i, mean: st.mean, sure: p <= 0.0 || p >= 1.0, at: (gap, spread), mix: None, curve: None, reroll: None, yours: None, unmet: false }
    }

    /// A round against one of several bosses, each as likely: your board's fit against each
    /// (`bosses`: each its gap and spread, `from_odds` on rounds of its own), all moved by one
    /// shift (`at.0`) so the mix gives `p`, your board's chance on the round's own rounds (so
    /// a board read at your strength reads your simulated chance, as a single boss's does); at
    /// none or a sure pass, half a round of `st`'s count short of it, the shift no nearer the
    /// target than the bosses' own fits put it. The bosses' sizes and rules shape how the chance
    /// moves with a board's strength: Violet Vessel's 6× caps it where the others are beaten
    pub(super) fn mixed(i: usize, p: f64, st: &Stats, bosses: &[(f64, f64)]) -> Scores {
        let mix: std::sync::Arc<[(f64, f64)]> = bosses.into();
        let half = 0.5 / st.n.max(1) as f64;
        let at = |shift: f64| Scores { round: i, mean: st.mean, sure: p <= 0.0 || p >= 1.0, at: (shift, 1.0), mix: Some(mix.clone()), curve: None, reroll: None, yours: None, unmet: false };
        // (the shift whose mix gives chance q: the chance falls as the shift grows)
        let solve = |q: f64| {
            let (mut lo, mut hi) = (-30.0f64, 30.0f64);
            for _ in 0..80 {
                let mid = 0.5 * (lo + hi);
                if at(mid).chance(1.0) > q { lo = mid } else { hi = mid }
            }
            0.5 * (lo + hi)
        };
        let shift = if p <= 0.0 {
            solve(half).max(0.0)
        } else if p >= 1.0 {
            solve(1.0 - half).min(0.0)
        } else {
            solve(p)
        };
        // (the mix's chance on a grid of the multiplier's log, read between its points: the
        // money's walks read it thousands of times)
        let mut sc = at(shift);
        sc.curve = Some((0..MIX_POINTS).map(|k| sc.mix_chance(mix_lx(k))).collect());
        sc
    }

    /// The same round on another board than yours (`self`, your board's), one whose scores spread
    /// otherwise: won with a hand it makes now and then (an Orbital Tag's levels on a Straight
    /// Flush) or not at all, more on every score helps it far less than a board that falls just
    /// short each time. From its own simulated chance `p` and scores `st`, spread wider than your
    /// fits (each boss's, of several) by as much as its rounds are than yours (`base`: your chance
    /// and scores there), both read alike (`spread_through`): heuristic. The pool's jokers still
    /// read on yours
    pub(super) fn on_board(self, ctx: &Ctx, p: f64, st: &Stats, (base_p, base): (f64, &Stats)) -> Scores {
        let Some(target) = ctx.specs.get(self.round).map(|sp| sp.start.target).filter(|t| *t > 0.0 && st.p50 > 0.0 && base.p50 > 0.0) else { return self };
        let wider = (Scores::spread_through(p, st, target) / Scores::spread_through(base_p, base, target)).max(1.0);
        let mut sc = match self.mix.as_deref() {
            Some(m) => Scores::mixed(self.round, p, st, &m.iter().map(|&(g, s)| (g, s * wider)).collect::<Vec<_>>()),
            None => {
                let mut sc = Scores::from_odds(self.round, p, st, target);
                let spread = self.at.1 * wider;
                if p > 0.0 && p < 1.0 && spread > sc.at.1 {
                    sc.at = (spread * normal_quantile_above(p), spread);
                }
                sc
            }
        };
        sc.yours = Some(std::sync::Arc::new(self));
        sc
    }

    /// This round with its boss (`self`, the one shown) rolled again (a Boss Tag): a board's chance
    /// `p` and scores `st` over the bosses it can become, with its fit against each (`bosses`), each as
    /// likely (`mixed`). The pool's jokers were simulated against the one shown: each is read there
    /// as the multiplier it is on your board's scores against that one (heuristic)
    pub(super) fn on_new_boss(self, p: f64, st: &Stats, bosses: &[(f64, f64)]) -> Scores {
        let mut sc = Scores::mixed(self.round, p, st, bosses);
        (sc.yours, sc.unmet) = (Some(std::sync::Arc::new(self)), true);
        sc
    }

    /// How far a board's scores in a round of `target` spread, in log terms: as its p10 and p90
    /// say (`from_odds`), or as a lognormal through its median and its chance `p` does where that
    /// is wider (a hand made in fewer than one round in ten is past the p90). Near an even chance the
    /// median says nothing of it: only where the chance is told from a half in its rounds (two
    /// standard errors, 1.25/√n in the normal's terms)
    fn spread_through(p: f64, st: &Stats, target: f64) -> f64 {
        let own = Scores::from_odds(0, 0.5, st, target).at.1;
        let q = if p > 0.0 && p < 1.0 { normal_quantile_above(p) } else { 0.0 };
        if q.abs() > 2.0 * 1.25 / (st.n.max(1) as f64).sqrt() { own.max((target / st.p50).ln() / q) } else { own }
    }

    /// The mix's chance at `ln x`, from its bosses' fits
    pub(super) fn mix_chance(&self, lx: f64) -> f64 {
        let m = self.mix.as_deref().unwrap_or(&[]);
        m.iter().map(|(g, s)| normal_above((g + self.at.0 - lx) / s)).sum::<f64>() / m.len().max(1) as f64
    }

    /// The chance with every score of your board's ×`x`
    pub(super) fn chance(&self, x: f64) -> f64 {
        let lx = x.max(1e-12).ln();
        match (&self.curve, &self.mix) {
            (Some(c), _) => on_grid(c, lx),
            (None, Some(_)) => self.mix_chance(lx),
            (None, None) => normal_above((self.at.0 - lx) / self.at.1),
        }
    }

    /// The chance with every score of your board's ×`x` and a boss reroll used where it reads
    /// higher (`with_reroll`); without one, `chance`
    pub(super) fn chance_rerolled(&self, x: f64) -> f64 {
        match &self.reroll {
            Some(c) => on_grid(c, x.max(1e-12).ln()),
            None => self.chance(x),
        }
    }

    /// Whether a boss reroll is read here (`with_reroll`)
    pub(super) fn rerolls(&self) -> bool {
        self.reroll.is_some()
    }

    /// These scores with a boss reroll in hand for the round's boss (button_callbacks.lua
    /// `G.FUNCS.reroll_boss`: the boss shown is replaced by one `get_new_boss` draws, each as
    /// likely), used at its blind select where your board's chance against the boss shown is
    /// below its average against the ones it can become: so at every multiplier on your scores,
    /// each boss the round can be kept or rerolled into the others. A mix of bosses not drawn yet
    /// (the next ante's, `mixed`): each as likely, rerolled into the rest of the mix (the one
    /// drawn is no longer among the least drawn, `boss_pool`); a known boss (this ante's): into
    /// `into`, your board's fit against each it can become (`Ctx::reroll_into`, read as
    /// `from_odds` reads one). Each boss's chance rests on `n` simulated rounds, so a boss is
    /// rerolled only where the others' average is above it by two standard errors of their
    /// difference (`SHOP_ERRORS`, as the ranking tells options apart; each chance's error read
    /// no nearer 0 or 1 than 3 wins in `n`, the rule of three, and the boss shown on `n` too):
    /// the best of several noisy chances would otherwise read luck as a reroll's worth. One
    /// reroll a boss (Director's Cut's once an ante; Retcon's more aren't counted). Nothing to
    /// reroll into: none
    pub(super) fn with_reroll(mut self, into: &[(f64, f64)], n: usize) -> Scores {
        let c = |(g, s): (f64, f64), lx: f64| normal_above((g - lx) / s);
        let (n, t) = (n.max(1) as f64, three_wins(n));
        let var = |p: f64| {
            let q = p.clamp(t, 1.0 - t);
            q * (1.0 - q) / n
        };
        // (kept, or the others' average where it's clearly above)
        let pick = |p: f64, others: f64, others_var: f64| if others - p > SHOP_ERRORS * (var(p) + others_var).sqrt() { others } else { p };
        let curve: Option<Vec<f64>> = match self.mix.as_deref() {
            Some(m) if m.len() >= 2 => {
                let k = (m.len() - 1) as f64;
                Some(
                    (0..MIX_POINTS)
                        .map(|i| {
                            let lx = mix_lx(i);
                            let each: Vec<f64> = m.iter().map(|&(g, s)| c((g + self.at.0, s), lx)).collect();
                            let (total, total_var): (f64, f64) = (each.iter().sum(), each.iter().map(|&p| var(p)).sum());
                            each.iter().map(|&p| pick(p, (total - p) / k, (total_var - var(p)) / (k * k))).sum::<f64>() / m.len() as f64
                        })
                        .collect(),
                )
            }
            None if !into.is_empty() && self.at.0.is_finite() => {
                let k = into.len() as f64;
                Some(
                    (0..MIX_POINTS)
                        .map(|i| {
                            let lx = mix_lx(i);
                            let each: Vec<f64> = into.iter().map(|&f| c(f, lx)).collect();
                            pick(c(self.at, lx), each.iter().sum::<f64>() / k, each.iter().map(|&p| var(p)).sum::<f64>() / (k * k))
                        })
                        .collect(),
                )
            }
            _ => None,
        };
        self.reroll = curve.map(Into::into);
        self
    }

    /// How fast `chance` rises with the log of the multiplier at `ln x`
    pub(super) fn density_at(&self, lx: f64) -> f64 {
        let density = |z: f64| (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt();
        match &self.mix {
            None => density((self.at.0 - lx) / self.at.1) / self.at.1,
            Some(m) => m.iter().filter(|(g, _)| g.is_finite()).map(|(g, s)| density((g + self.at.0 - lx) / s) / s).sum::<f64>() / m.len().max(1) as f64,
        }
    }

    /// How far `chance(x)` moves with your board's own simulated chance (the scores moved
    /// along with it: nothing where that chance is 0 or 1, placed by the rule of three) and
    /// with `x`
    pub(super) fn chance_slopes(&self, x: f64) -> (f64, f64) {
        if !self.at.0.is_finite() {
            return (0.0, 0.0);
        }
        let at = self.density_at(x.max(1e-12).ln());
        let yours = self.density_at(0.0);
        (if self.sure { 0.0 } else { at / yours.max(1e-12) }, at / x.max(1e-12))
    }

    /// The multiplier on every score of your board's that gives chance `p` (0 < p < 1; else 1)
    pub(super) fn ratio_of(&self, p: f64) -> f64 {
        let (gap, spread) = self.at;
        if !gap.is_finite() || p <= 0.0 || p >= 1.0 {
            return 1.0;
        }
        if self.mix.is_none() {
            return (gap - spread * normal_quantile_above(p)).exp();
        }
        // (the chance rises with the multiplier, on the grid's points: the first at or past `p`,
        // read back between it and the one before; one the mix can't reach is the grid's end)
        let c = self.curve.as_deref().unwrap_or(&[]);
        let k = c.partition_point(|&q| q < p);
        if k == 0 || k >= c.len() {
            return mix_lx(k.min(MIX_POINTS - 1)).exp();
        }
        let f = (p - c[k - 1]) / (c[k] - c[k - 1]).max(1e-15);
        (mix_lx(k - 1) + f * (mix_lx(k) - mix_lx(k - 1))).exp()
    }

    /// A board's scores against yours as these scores read them, from its simulated chance `p` on
    /// `n` rounds: the multiplier that chance gives where it's told from none and a sure pass
    /// (`three_wins`), so a joker alone reads as its simulation says; under 3 wins, its mean
    /// against yours (`mean`, 1 when not known) but no more than the multiplier of 3 wins; at a
    /// sure pass, at least that of half a round short of it
    pub(super) fn ratio_for(&self, p: f64, n: usize, mean: Option<f64>) -> f64 {
        let (t, m) = (three_wins(n), mean.unwrap_or(1.0));
        if p < t {
            m.min(self.ratio_of(t))
        } else if p >= 1.0 {
            m.max(self.ratio_of(1.0 - 0.5 / n.max(1) as f64))
        } else {
            self.ratio_of(p)
        }
    }

    /// A pool joker's scores in the round against your board's, on the board it was simulated on
    /// (in a free slot, or in place of one of yours): `ratio_for` its chance and mean there; 1 for
    /// one not simulated (no place for it)
    pub(super) fn joker_ratio(&self, ctx: &Ctx, c: &Candidate) -> f64 {
        let s = self.yours.as_deref().unwrap_or(self);
        let n = ctx.specs.get(s.round).map_or(c.sims, |sp| ctx.rounds_on(sp, c.sims));
        let mean = c.reach.get(s.round).zip(ctx.specs.get(s.round)).map(|(r, sp)| r * sp.start.target / s.mean);
        c.p_win.get(s.round).map_or(1.0, |&p| s.ratio_for(p, n, mean))
    }

    /// `joker_ratio` over `over`, before the edition a tag puts on it: one whose chance isn't told
    /// from none adds nothing of its own (at most `over`), as without an edition (`measured_p`), and
    /// counts for less where it scores less, so the edition isn't put on top of the joker you'd
    /// keep. `over`: your board (1), or for a Negative a typical find in the same place, so an
    /// untold one is a typical find at most (low where the joker replaced is a strong one: fewer
    /// are told without it; heuristic)
    pub(super) fn before_edition(&self, ctx: &Ctx, c: &Candidate, over: f64) -> f64 {
        let x = self.joker_ratio(ctx, c) / over.max(1e-9);
        if told(ctx, c, self.round) { x } else { x.min(1.0) }
    }
}

/// The chance a standard normal value is above `z`: half of erfc(z/√2), by Numerical Recipes'
/// `erfcc` (relative error under 1.2e-7 everywhere, so a chance far in the tail still orders the
/// boards it's read for)
fn normal_above(z: f64) -> f64 {
    let x = z / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.5 * x.abs());
    let poly = -1.265_512_23 + t * (1.000_023_68 + t * (0.374_091_96 + t * (0.096_784_18 + t * (-0.186_288_06 + t * (0.278_868_07 + t * (-1.135_203_98 + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77))))))));
    let erfc = t * (-x * x + poly).exp();
    0.5 * if x >= 0.0 { erfc } else { 2.0 - erfc }
}

/// The `z` with `normal_above(z)` = `q` (0 < q < 1), by bisection
fn normal_quantile_above(q: f64) -> f64 {
    let (mut lo, mut hi) = (-40.0, 40.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if normal_above(mid) > q {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// The jokers your tags make, not seen yet, by Ante 8 (skip-or-play's `jokers_long`): what each
/// adds, on typical finds that stand for them (`LongRun::finds_score`), each set of finds and each
/// of your jokers measured once
pub(super) struct TagFinds<'a, 'b> {
    lr: &'a LongRun<'b>,
    /// Your joker one of them takes the place of by Ante 8 (`weakest_swappable`), where your row is
    /// still full then; `None` where a place is free, or comes free (one of yours run out by then),
    /// as a pool joker's own value has it
    pub(super) gone: Option<usize>,
    /// Whether one that isn't Negative has a place at all (a full row with none you can sell: none)
    placed: bool,
    scores: std::cell::RefCell<std::collections::HashMap<Vec<Option<crate::model::Edition>>, f64>>,
    kept: std::cell::RefCell<std::collections::HashMap<usize, f64>>,
}

impl<'a, 'b> TagFinds<'a, 'b> {
    /// `sold`: your joker the first one takes the place of now, on a row that's full now
    pub(super) fn new(lr: &'a LongRun<'b>, sold: Option<usize>, placed: bool) -> Self {
        TagFinds { lr, gone: sold.filter(|_| lr.full), placed, scores: Default::default(), kept: Default::default() }
    }

    fn score(&self, set: &[Option<crate::model::Edition>]) -> f64 {
        // (your joker goes only for one that takes its place: a Negative brings its own)
        let gone = self.gone.filter(|_| set.iter().any(|e| *e != Some(crate::model::Edition::Negative)));
        *self.scores.borrow_mut().entry(set.to_vec()).or_insert_with(|| self.lr.finds_score(set, gone))
    }

    /// What the edition `e` (`None`: plain) makes of a pool joker's own value (`ratio`: over a
    /// typical find where it goes) beside the finds `beside`. In a free slot: the first over a plain
    /// find, one past it over those beside it. In your joker `gone`'s place: over a plain find
    /// there (then `over_kept`: over keeping yours). A Negative on a row with no place free takes
    /// none of yours: over your row as it is with those beside it, so one that does nothing adds
    /// nothing, whatever your weakest joker is worth
    pub(super) fn one_more(&self, beside: &[Option<crate::model::Edition>], e: Option<crate::model::Edition>) -> f64 {
        let negative = e == Some(crate::model::Edition::Negative);
        let over_plain = if self.gone.is_some() { !negative } else { beside.is_empty() && (self.placed || !negative) };
        let before = if over_plain { self.score(&[beside, &[None]].concat()) } else { self.score(beside) };
        self.score(&[beside, &[e]].concat()) / before.max(1e-9)
    }

    /// `LongRun::over_kept` your joker at `sell`, the one it takes the place of; 1 for one that
    /// takes no joker's place
    pub(super) fn over_kept(&self, sell: Option<usize>) -> f64 {
        sell.map_or(1.0, |i| *self.kept.borrow_mut().entry(i).or_insert_with(|| self.lr.over_kept(i)))
    }
}

/// What the jokers a walk keeps are worth together (`money_value_with`)
pub(super) enum Kept<'a> {
    /// Chances in a round: the board the walk starts from with every score raised by what each
    /// joker found adds against yours (`Scores::ratio_for`: the multiplier its own simulated
    /// chance gives on your board's scores, its mean in that round over yours where that chance
    /// is under 3 wins, so jokers that clear a round only together count so) and lowered by what
    /// each joker of yours it takes the place of added there, the gains added as most jokers'
    /// Chips and Mult add (a heuristic: ×Mult ones multiply), read on your board's scores as a
    /// gain over that board's own reading; never under the best one's own simulated gain
    /// (`measured_p`) over the walk's `now`. Measured against the shops played on (gap 17): the
    /// gains multiplied stack small finds on a hopeless board into a sure pass
    Chances(Scores),
    /// Other values (By Ante 8, reach, next-ante strength, a money tarot's win chance): the best,
    /// each later buy ×0.6 (a heuristic); a joker of yours a find takes the place of, the share
    /// of the board's value it adds lost (`owned_share`), the unit a find's gain is in
    Weighted(&'a (dyn Fn(&Candidate) -> f64 + Sync)),
}

/// A joker the money's walk keeps (`money_value_with`): its gain over the walk's `now`, its scores
/// against your board's, and whether it's on the board the walk starts from (`Start::owned`)
type KeptJoker = (f64, f64, bool);

impl Kept<'_> {
    /// A pool joker's value on its own, and its scores against your board's (`Chances`)
    pub(super) fn of(&self, ctx: &Ctx, c: &Candidate, now: f64) -> (f64, f64) {
        match self {
            Kept::Chances(s) if s.unmet => {
                let x = s.joker_ratio(ctx, c);
                (now + s.chance(x) - s.chance(1.0), x)
            }
            Kept::Chances(s) => (measured_p(ctx, c, s.round, now), s.joker_ratio(ctx, c)),
            Kept::Weighted(v) => (v(c), 1.0),
        }
    }

    /// A joker of yours on the board the walk starts from, its scores against that board without
    /// it ×its `ratio` (`Start::owned`), as the walk keeps it
    /// (`Weighted`: where its place is known, `Owned::place`, over a typical find in it)
    pub(super) fn owned(&self, o: &Owned) -> KeptJoker {
        match self {
            Kept::Chances(_) => (0.0, o.ratio, true),
            Kept::Weighted(_) => (o.place.map_or_else(|| owned_share(o.ratio), |p| (o.ratio - 1.0) / p), 1.0, true),
        }
    }

    /// The copy your joker `o` is sold for (`Owned::copy`), as the walk keeps it in its place:
    /// what the board with it scores more than yours, and what `o` itself adds there, which goes
    /// (`Chances`: as a find, read on the scores alone; `Weighted`: a gain of its own, no find's)
    fn copied(&self, o: &Owned, c: &CopyMade) -> KeptJoker {
        let share = owned_share(o.ratio);
        match self {
            Kept::Chances(_) => (0.0, c.ratio + share, false),
            Kept::Weighted(_) => (c.ratio - 1.0 + share, 1.0, true),
        }
    }

    /// A pool joker (its gain over the walk's `now` and its scores against your board's, `of`)
    /// with what the joker of yours its simulation replaced added given back, that joker ×`ratio`
    /// as `Start::replaced` reads it (none on a board with room: `None`, or 1): on a full board
    /// a pool joker is simulated in place of one of yours (`evaluate_candidate`), so what it
    /// reads is net of that joker, and the walk takes one of yours away again where it puts it
    /// (`together`); given back as the share of your board's scores that joker adds
    /// (`owned_share`), in both kinds, so a find reads its own gain whether the walk takes that
    /// joker off again (then less what `owned` charges for it, the same share) or starts without
    /// it (an option that sold it or bought in its place, a free slot)
    pub(super) fn given_back(&self, (gain, x): (f64, f64), ratio: Option<f64>) -> (f64, f64) {
        let Some(r) = ratio.filter(|r| r.is_finite() && *r > 0.0) else { return (gain, x) };
        let share = owned_share(r);
        match self {
            Kept::Chances(_) => (gain, x + share),
            Kept::Weighted(_) => (gain + share, x),
        }
    }

    /// What a kept joker's loss costs, to choose the one a find takes the place of
    pub(super) fn loss(&self, k: &KeptJoker) -> f64 {
        match self {
            Kept::Chances(_) => k.1,
            Kept::Weighted(_) => k.0,
        }
    }

    /// What the jokers kept add over the board the walk starts from, its scores ×`from` yours
    /// (`Start`): with `owned` the share of that board's scores the jokers of yours a find may
    /// take the place of add together (all of them kept: that board), less what they add with
    /// nothing found (`base`); `rerolled`, with a boss reroll used where it reads higher
    /// (`Scores::chance_rerolled`; `Chances` only)
    pub(super) fn together(&self, kept: &[KeptJoker], from: f64, owned: f64, order: &mut Vec<f64>, rerolled: bool) -> f64 {
        let best = kept.iter().filter(|k| !k.2).map(|k| k.0).fold(0.0, f64::max);
        match self {
            // (the board the walk starts from read on the same scores as the jokers on it, so a
            // joker that adds nothing adds nothing)
            // (a joker of yours ×x adds 1 − 1/x of the board's scores; one found, x − 1 of yours)
            Kept::Chances(s) if !kept.is_empty() || rerolled => {
                let added: f64 = kept.iter().map(|k| if k.2 { owned_share(k.1) } else { k.1 - 1.0 }).sum();
                let x = from * (1.0 + added - owned);
                let start = s.chance(from);
                // (the best find's own simulated gain, with the reroll read at the multiplier
                // its chance gives on these scores; at a sure pass, as it is)
                let floor = if rerolled && best > 0.0 && start + best < 1.0 { s.chance_rerolled(s.ratio_of(start + best)) - start } else { best };
                floor.max(if rerolled { s.chance_rerolled(x) } else { s.chance(x) } - start)
            }
            Kept::Chances(_) => 0.0,
            Kept::Weighted(_) => {
                order.clear();
                order.extend(kept.iter().filter(|k| !k.2).map(|k| k.0));
                order.sort_by(|a, b| b.total_cmp(a));
                let found: f64 = order.iter().zip(std::iter::successors(Some(1.0), |w| Some(w * 0.6))).map(|(g, w)| g * w).sum();
                found + kept.iter().filter(|k| k.2).map(|k| k.0).sum::<f64>()
            }
        }
    }
}

/// The share of a board's scores a joker of yours on it adds, its scores against that board
/// without it ×`x` (`Kept::Chances`' unit: 1 − 1/x), read the same wherever the walk takes one
/// off (`Kept::together`), counts what's on the board (`walk_policies`' `share`) or gives one
/// back (`Kept::given_back`)
fn owned_share(x: f64) -> f64 {
    1.0 - 1.0 / x.max(1e-9)
}

/// Where the money's walk starts (`money_value_with`): the board a shop option leaves, its
/// scores against yours (`ratio`, its own chance being the walk's `now`: the floor a find must
/// beat), the free slots it changes (`slots`: a joker bought or a Buffoon pack's pick −1, a
/// sale +1), the jokers on it a find may take the place of (`owned`, the joker it buys among
/// them), so a full board swaps as a player sells one of their jokers for a better one, the rent a
/// round that board pays (`rent`: your rentals, a rental bought, less a rental sold; every
/// caller passes its board's through `BoardChange::start`, `Start::BOARD` is the tests' board with none) and what a round
/// pays on it more than on yours (`money`: a money joker sold stops paying, one bought pays;
/// `LongRun::round_money_now`'s measure) and how it changes the interest a round pays per $5
/// held (`interest`: To the Moon sold −1, bought +1; `LongRun::cash_out`)
#[derive(Clone, Copy)]
pub(super) struct Start<'a> {
    pub(super) ratio: f64,
    pub(super) slots: i64,
    pub(super) owned: &'a [Owned],
    pub(super) rent: f64,
    pub(super) money: f64,
    pub(super) interest: f64,
    /// A money consumable held on that board, used at a shop ahead (`HeldMoney`)
    pub(super) card: Option<HeldMoney>,
    /// Each pool joker's (by its place in the pool) joker of yours its simulation replaced on a
    /// full board (`Candidate::sell_index`), its scores against your board without it as
    /// `Owned::ratio` reads them on yours (1 where it replaced none), given back where the walk
    /// reads the pool joker (`Kept::given_back`); empty: none given back
    pub(super) replaced: &'a [f64],
}

/// A joker on the board a walk starts from that a find may take the place of (`Start::owned`):
/// its scores against that board without it (`ratio`), its sale's money (`sells`), its rent a
/// round (`rent`), what it adds to a round's money (`money`: `LongRun::owned_round_money`) and to
/// the interest rate (`interest`: `Joker::interest_added`), the last three stopping with its sale
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Owned {
    pub(super) ratio: f64,
    pub(super) sells: f64,
    pub(super) rent: f64,
    pub(super) money: f64,
    pub(super) interest: f64,
    /// `Spending`'s walk only (`placed`): its By Ante 8 over a typical find in the place it stands
    /// in, so what the walk's board reads over the board with that find there. A find ×m there
    /// adds (m − 1) ÷ this of the board, so the best one beats the joker it takes off exactly
    /// where its By Ante 8 is the higher. `None`, every other walk: a find adds the same wherever
    /// it goes, read against the joker its simulation replaced (`Start::replaced`)
    pub(super) place: Option<f64>,
    /// When it runs out on the walk (`LongRun::ends`: after how many rounds, and whether it's
    /// gone then, nothing to sell): at the shop after it, still there, it's sold and its rent and
    /// money stop, its place one a find takes at no loss
    pub(super) ends: Option<(usize, bool)>,
    /// After how many rounds its sale frees no slot any more, a copy taking it (an Invisible
    /// Joker once charged: `Board::sale_copies_after`; 0 for a Negative one, whose slot goes with
    /// it): from the shop after it on, no find takes its place, but where its `copy` can be sold in
    /// its turn
    pub(super) locks: Option<usize>,
    /// The copy of another of your jokers its sale makes once charged; none where the board the
    /// walk starts from is read with it already (`placed`) or it isn't measured (one bought)
    pub(super) copy: Option<CopyMade>,
}

/// The copy a joker of yours is sold for on the walk (`Owned::copy`: Invisible Joker's), at the
/// first shop after `at` rounds, on the mean over the jokers it could copy: your board's scores
/// with it in that joker's place over yours (`ratio`), what it changes in a round's rent, money and
/// interest rate, and whether a find may take its place (at least half of them could be sold, and
/// the place isn't a Negative's; its own sale isn't paid then)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CopyMade {
    pub(super) at: usize,
    pub(super) ratio: f64,
    pub(super) rent: f64,
    pub(super) money: f64,
    pub(super) interest: f64,
    pub(super) sellable: bool,
}

impl Owned {
    /// A joker of its `ratio` that pays and costs nothing, sold or held
    pub(super) fn at(ratio: f64) -> Owned {
        Owned { ratio, ..Default::default() }
    }

    /// A joker ×`ratio` by Ante 8 over a typical find in its place (`place`), as `at`
    pub(super) fn placed(ratio: f64) -> Owned {
        Owned { place: Some(ratio), ..Owned::at(ratio) }
    }
}

/// What a money consumable pays when it's used (card.lua `Card:use_consumeable`), its cap from
/// the game's data (`config.extra`)
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Pays {
    /// The Hermit: the money you hold, at most the cap (`ease_dollars(max(0, min(dollars, extra)))`)
    Doubles(f64),
    /// Temperance: your jokers' sell values added up (each one's `sell_cost`, card.lua
    /// `Card:set_ability`'s update), at most the cap; `now` theirs on the board as it is
    SellValues { cap: f64, now: f64 },
}

impl Pays {
    /// The money consumable `key` is, on your board (its game fact: `engine::consumable::money_effect`)
    pub(super) fn of(data: &GameData, run: &RunState, key: &str) -> Option<Pays> {
        use crate::engine::consumable::{MoneyEffect, money_effect};
        Some(match money_effect(key, &data.center(key)?.config)? {
            MoneyEffect::Doubles(cap) => Pays::Doubles(cap),
            MoneyEffect::SellValues(cap) => Pays::SellValues { cap, now: run.jokers.iter().map(|j| j.sell_value).sum::<i64>() as f64 },
        })
    }

    /// What it pays used with `money` held and your jokers' sell values moved by `sells` since
    pub(super) fn paid(&self, money: f64, sells: f64) -> f64 {
        match *self {
            Pays::Doubles(cap) => money.clamp(0.0, cap),
            Pays::SellValues { cap, now } => (now + sells).clamp(0.0, cap),
        }
    }

    /// What it pays used now with `money`, as its option's note says it
    pub(super) fn note(&self, money: f64) -> String {
        match *self {
            Pays::Doubles(_) => format!("doubles money: +${:.0}", self.paid(money, 0.0)),
            Pays::SellValues { cap, .. } => format!("+${:.0} (your jokers' sell value, max ${cap:.0})", self.paid(money, 0.0)),
        }
    }
}

/// A money consumable held on the board a walk starts from (bought into a slot, or yours), used
/// at the start of the shop after the `at`th blind played from here (0: the shop you're in, a
/// walk's first, if it's in it), after that blind's cash-out, before the shop's buys
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct HeldMoney {
    pub pays: Pays,
    pub at: usize,
    /// What it pays there, on the money's walks' mean (`hold_plan`)
    pub about: f64,
    /// What holding it there is worth as money now: what it pays now, and what it pays there
    /// more than the money it pays now would have grown to by then, its interest counted
    /// (`money_card_pays`)
    pub worth: f64,
}

#[cfg(test)]
impl Start<'static> {
    /// Your board as it is, none of its jokers swapped, no rent (the tests' board: every caller
    /// starts from the board its choice leaves, `BoardChange::start`)
    pub(super) const BOARD: Start<'static> = Start { ratio: 1.0, slots: 0, owned: &[], rent: 0.0, money: 0.0, interest: 0.0, card: None, replaced: &[] };
}

/// The shops a walk goes through (`money_value_with`): whether you're in one now (`here`), how many
/// come after a blind (`after`), the rerolls taken in the one you're in whatever the policy
/// (`forced`), how many of the first shops after a blind already have that blind's money counted
/// (`prepaid`: a blind you play, its reward in the option's money) and how many blinds before
/// them pay nothing (`dropped`: a blind you skip, whose shop doesn't come, so the shops after
/// the next blind are drawn as they are for the side that plays it: skipping and playing are
/// compared on the same shops ahead); `left`: you're in a shop and leave it, so the shops after
/// it are drawn as they are for an option that stays in it (leaving and buying are compared on
/// the same shops ahead); `boss_bonus`: dollars the next Boss Blind's cash-out pays besides its
/// reward and what the tags you hold pay there (`LongRun::at_boss`, on every walk): those of an
/// Investment Tag a skip would take (tag.lua `Tag:apply_to_run` 'eval': its `dollars` after the
/// boss is beaten); `coupons`: how many of the first shops after a blind have their first cards and
/// packs free, one Coupon Tag each (tag.lua `Tag:apply_to_run` 'shop_final_pass', one a shop:
/// `GAME.shop_free`), and `opening`: the first of them is the run's first shop, one of its packs a
/// Buffoon Pack (common_events.lua `get_pack`), read where it's free; `d6`: how many of the first
/// shops after a blind have rerolls from $0, one D6 Tag each (tag.lua `Tag:apply_to_run`
/// 'shop_start', one a shop: `GAME.shop_d6ed`; common_events.lua `calculate_reroll_cost`)
#[derive(Clone, Copy)]
pub(super) struct Shops {
    pub here: bool,
    pub after: usize,
    pub forced: usize,
    pub prepaid: usize,
    pub dropped: usize,
    pub left: bool,
    pub boss_bonus: i64,
    pub coupons: usize,
    pub opening: bool,
    pub d6: usize,
}

impl Shops {
    /// The shops still to come before a target round, from `shops_ahead`
    pub(super) fn ahead(run: &RunState, next_ante: bool) -> Shops {
        let (here, after) = shops_ahead(run, next_ante);
        Shops { here, after, forced: 0, prepaid: 0, dropped: 0, left: false, boss_bonus: 0, coupons: 0, opening: false, d6: 0 }
    }

    /// `after` shops after a blind, not in one now
    pub(super) fn after(after: usize) -> Shops {
        Shops { here: false, after, forced: 0, prepaid: 0, dropped: 0, left: false, boss_bonus: 0, coupons: 0, opening: false, d6: 0 }
    }
}

/// Something a Coupon Tag's shop has free, by what it's worth by Ante 8 (`coupons_worth`)
#[derive(Clone, Copy, Debug)]
pub(super) struct Goods {
    /// Over leaving it, its price not paid
    pub(super) worth: f64,
    /// The same with its price paid: bought where that's more than leaving it
    pub(super) bought: f64,
    pub(super) price: f64,
    pub(super) joker: bool,
}

/// One draw of the shops Coupon Tags make free (`shops`), against the same shops at their prices,
/// `money` in hand before them and `cash_out` what a round makes of it: what the things taken free
/// are worth by Ante 8 over those the money would have bought, and the money not spent on those by
/// the end of the first `early` shops, then in the rest, which is worth what money is
/// (`LongRun::value`, `Spending`). One purse goes through all the
/// shops, so what's saved in one buys nothing again in the next. The best thing first; a second
/// joker counts ×0.6 of what it adds and so on, as on the money's walk (`Kept::Weighted`), another
/// card or pack ×0.8, as `Spending`'s packs; no more jokers than there are `places` for
pub(super) fn coupons_worth(shops: &[Vec<Goods>], money: f64, places: usize, early: usize, cash_out: &dyn Fn(f64) -> f64) -> (f64, [f64; 2]) {
    let (mut kept, mut left) = (money, money);
    let (mut free, mut bought) = (vec![], vec![]);
    let mut soon = 0.0;
    for (i, shop) in shops.iter().enumerate() {
        (kept, left) = (cash_out(kept), cash_out(left));
        for g in shop.iter().filter(|g| g.worth > 1.0) {
            take_goods(&mut free, *g, places);
        }
        let mut wanted: Vec<&Goods> = shop.iter().filter(|g| g.bought > 1.0).collect();
        wanted.sort_by(|a, b| b.bought.total_cmp(&a.bought));
        for g in wanted {
            if (g.price <= 0.0 || g.price <= left) && take_goods(&mut bought, *g, places) {
                left -= g.price;
            }
        }
        if i < early {
            soon = kept - left;
        }
    }
    (goods_together(free) / goods_together(bought), [soon, kept - left - soon])
}

/// Takes one more thing, a joker where there's a place left of `places` or in the worst one's, when it's
/// worth more (that one's sale counted as nothing: a little low); whether it was taken
fn take_goods(taken: &mut Vec<Goods>, g: Goods, places: usize) -> bool {
    if g.joker && taken.iter().filter(|t| t.joker).count() >= places {
        let worst = taken.iter_mut().filter(|t| t.joker && t.worth < g.worth).min_by(|a, b| a.worth.total_cmp(&b.worth));
        return worst.map(|t| *t = g).is_some();
    }
    taken.push(g);
    true
}

/// What things taken in the shops are worth together by Ante 8 (`coupons_worth`)
fn goods_together(mut taken: Vec<Goods>) -> f64 {
    taken.sort_by(|a, b| b.worth.total_cmp(&a.worth));
    let (mut jokers, mut others) = (1.0, 1.0);
    taken.into_iter().fold(1.0, |v, g| {
        let (weight, less) = if g.joker { (&mut jokers, 0.6) } else { (&mut others, 0.8) };
        let v = v * (1.0 + (g.worth - 1.0) * *weight);
        *weight *= less;
        v
    })
}

/// One draw of shops rerolled (`shops`: each one's rows of cards, the one it opens with, then each
/// reroll's), the rerolls `free` in each, then `cap` more (fewer where a row or the money ends) from
/// `start` dollars, $1 more each: what's bought of them by Ante 8 (as `coupons_worth` buys
/// and counts them), the money left after the first `early` shops and after all, and the rerolls
/// made. `money` in hand before them, `cash_out` what a round makes of it
pub(super) fn rerolled_shops(shops: &[Vec<Vec<Goods>>], (free, start, cap): (usize, i64, usize), money: f64, places: usize, early: usize, cash_out: &dyn Fn(f64) -> f64) -> (f64, [f64; 2], usize) {
    let (mut left, mut soon, mut made) = (money, money, 0);
    let mut bought = vec![];
    for (i, rows) in shops.iter().enumerate() {
        left = cash_out(left);
        for (r, row) in rows.iter().enumerate() {
            if r > 0 {
                let cost = if r <= free { 0.0 } else { (start + (r - free) as i64 - 1).max(0) as f64 };
                if r > free + cap || cost > 0.0 && cost > left {
                    break;
                }
                left -= cost;
                made += 1;
            }
            let mut wanted: Vec<&Goods> = row.iter().filter(|g| g.bought > 1.0).collect();
            wanted.sort_by(|a, b| b.bought.total_cmp(&a.bought));
            for g in wanted {
                if (g.price <= 0.0 || g.price <= left) && take_goods(&mut bought, *g, places) {
                    left -= g.price;
                }
            }
        }
        if i < early {
            soon = left;
        }
    }
    (goods_together(bought), [soon, left], made)
}

/// The packs in a shop (game.lua `Game:update_shop`)
pub(super) const SHOP_PACKS: usize = 2;

/// The most rerolls a shop the money's walk tries (`money_value_with`): a budget, in the register
pub(super) const WALK_REROLLS: usize = 8;

/// The walks the money is spent on (`money_value_with`): the policy (the buy bar and the reroll
/// cap) is chosen on the first half and its value read on the second, so the choice's own luck
/// isn't counted
pub(super) const WALKS: usize = 2000;

/// The bars a joker the money's walk finds must clear to be bought (`money_value_with`): what it
/// adds for each dollar of its price, as a share of what a shop's joker adds per dollar on
/// average; each tried at the fewest rerolls on half the walks, the best kept while the rerolls
/// are chosen under it (a budget: bars and caps aren't tried together). None buys whatever adds anything
/// (a player who spends while the money lasts); the higher ones keep the money for a better find
/// later (`a_weak_find_leaves_the_money_for_a_better_one`). A budget, in the register
const BUY_BARS: [f64; 3] = [0.0, 1.0, 2.0];

/// The odds of each rarity among a shop's jokers (index 1..=3, as `money_value_with`'s `draw`
/// rolls them: common_events.lua `get_current_pool`'s 0.7 and 0.95 thresholds)
pub(super) const RARITY_ODDS: [f64; 4] = [0.0, 0.7, 0.25, 0.05];

/// `money_value` for a given number of shops ahead (and whether you're in one now): the money
/// spent shop by shop as a player buys it, on `WALKS` walks through the shops. In the shop you're
/// in, only its rerolls (its cards are the options); then each shop after a blind: the rent of
/// the rentals on the board (card.lua `Card:calculate_rental`, at the round's end in
/// state_events.lua `end_round`, before the cash-out; it stops when the walk sells one for a
/// find), then the cash-out (`LongRun::cashed_out`: the blind's reward, what a round pays for how
/// it's played on the board the walk holds (yours, `Start::money`'s change for the board the option
/// leaves, less what a joker of yours sold for a find paid, `Owned::money`) and the interest on
/// what you hold; a debt pays no interest and is paid back from them), its free cards, then its
/// rerolls (common_events.lua `calculate_reroll_cost`: one free for each Chaos the Clown, the
/// shop you're in only while its price shows it unused, then each paid one $1 more, from the
/// shop's price). In each shop the jokers are looked at best first, and one is bought when the
/// money pays for it and it adds to what's kept so far (`Kept`) at least the bar for each dollar
/// of its price (`BUY_BARS`; its full price, a joker of yours sold for it not netted off, which
/// holds a swap to more than its outlay): in a free slot, else in place of
/// the one whose loss costs least, a joker of yours the start lets go (`Start::owned`: sold for
/// it) or one found before (sold too, card.lua `Card:sell_card`, its sale back in the money;
/// on a row with no free slot and none of yours to sell, none: `open_slots`); never one from a
/// shop already left. The bar
/// and the rerolls a shop are the policy: the bar first, then the most rerolls a shop after a
/// blind under it, then the most in the shop you're in under both (each up to `WALK_REROLLS`,
/// while the money pays: the shop you're in has its own cap, so a walk that stays in it is never
/// held to the rerolls the shops ahead want, and at none past its free rerolls it takes only
/// those, with none free walking as leaving does; a reroll's own one is the shop you're in's, its shops after a blind at none
/// while the bar is chosen, as every walk's), each chosen on half the walks and valued on the
/// other half, so nothing is chosen with hindsight of a walk's own cards; `forced` rerolls in the
/// shop you're in are taken whatever the policy. Each shop's cards are drawn by the walk, the shop
/// and the reroll, the same for every amount, bar and cap, so two are compared on the same shops.
pub(super) fn money_value_with(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start) -> f64 {
    money_value_walks(lr, pool, kept_as, now, money, shops, from, None)
}

/// `money_value_with`, and into `gains` each walk's gain over `now` (the walks the value is
/// read on, under the policy chosen: the value is `now` plus their mean), for what the
/// value owes to the luck of the shops it walked (`compare::Noise`)
#[allow(clippy::too_many_arguments)]
pub(super) fn money_value_walks(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start, gains: Option<&mut Vec<f64>>) -> f64 {
    money_walks(lr, pool, kept_as, now, money, shops, from, gains, None, None)
}

/// `money_value_with`'s chance after each shop of its walk (the shop you're in first, if you're
/// in one, then each after a blind), under the one policy it chooses, read on the walks it's
/// valued on: so a blind before the target round is lifted by the shops before it as the same
/// walks lift the target round (the last is `money_value_with`'s own; the others without a boss
/// reroll in hand, which only the target round, the boss, can take); into `gains` each walk's
/// gain at the last, as `money_value_walks`
#[allow(clippy::too_many_arguments)]
pub(super) fn money_value_by_shop(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start, gains: Option<&mut Vec<f64>>) -> Vec<f64> {
    let mut by_shop = vec![];
    money_walks(lr, pool, kept_as, now, money, shops, from, gains, None, Some(&mut by_shop));
    by_shop
}

/// What a money consumable not used on the walk (`pays`) would pay at each of its shops if used
/// there, on the walks the value is read on under the policy chosen (`money_walks`): their mean,
/// shop by shop as `HeldMoney::at` counts them (0 left at 0 for a walk not in a shop), each
/// [what it pays there, what that's worth as money now (`HeldMoney::worth`)]. The money it would
/// pay used now is carried beside the walk's, through the same cash-outs, its interest counted,
/// and the same buys (heuristic: more money held buys no more)
#[allow(clippy::too_many_arguments)]
pub(super) fn money_card_pays(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start, pays: Pays) -> Vec<[f64; 2]> {
    let mut paid = vec![];
    money_walks(lr, pool, kept_as, now, money, shops, from, None, Some((pays, &mut paid)), None);
    paid
}

/// `money_value_walks`, and into `paid` what `paid`'s money card would pay at each shop
/// (`money_card_pays`), into `by_shop` the chance after each shop (`money_value_by_shop`)
#[allow(clippy::too_many_arguments)]
pub(super) fn money_walks(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start, mut gains: Option<&mut Vec<f64>>, mut paid: Option<(Pays, &mut Vec<[f64; 2]>)>, mut by_shop: Option<&mut Vec<f64>>) -> f64 {
    let mut best = walk_policies(lr, pool, kept_as, now, money, shops, from, gains.as_deref_mut(), paid.as_mut().map(|(p, v)| (*p, &mut **v)), by_shop.as_deref_mut());
    // A shop already paid for (`prepaid`: the blind before it is in `money`) can be left as it
    // comes, nothing bought, no reroll: from there the walk is the one without it (`dropped`: a
    // skipped blind's, the shops after drawn alike), with its own policy. So the side that plays
    // a blind walks at least as the side that skips it does from the same money, on the walks
    // the policy is chosen on (a policy of its own, chosen as the others are; the shop's money
    // card and the money cards' pays aren't walked so: `from.card`, `paid`)
    if shops.prepaid > 0 && !shops.here && shops.after >= 2 && from.card.is_none() && paid.is_none() {
        let mut left_gains = gains.as_ref().map(|_| vec![]);
        let mut left_shops = by_shop.as_ref().map(|_| vec![]);
        // (left as it comes, it still uses up its Coupon Tag and its D6 Tag)
        let without = Shops { prepaid: shops.prepaid - 1, dropped: shops.dropped + 1, after: shops.after - 1, coupons: shops.coupons.saturating_sub(1), d6: shops.d6.saturating_sub(1), opening: false, ..shops };
        let left = walk_policies(lr, pool, kept_as, now, money, without, from, left_gains.as_mut(), None, left_shops.as_mut());
        if let Some(l) = left.filter(|l| best.is_none_or(|b| l.0 > b.0)) {
            best = Some(l);
            if let (Some(g), Some(lg)) = (gains, left_gains) {
                *g = lg;
            }
            // (after the shop left, what the walk started with: the board as it is, with no boss
            // reroll, as `by_shop` reads every shop before the last)
            if let (Some(b), Some(ls)) = (by_shop.as_deref_mut(), left_shops) {
                *b = std::iter::once(0.0).chain(ls).collect();
            }
        }
    }
    if let Some((_, p)) = paid {
        p.iter_mut().flatten().for_each(|x| *x /= (WALKS / 2) as f64);
    }
    if let Some(b) = by_shop {
        b.iter_mut().for_each(|x| *x = now + *x / (WALKS / 2) as f64);
    }
    now + best.map_or(0.0, |b| b.1) / (WALKS / 2) as f64
}

/// What a part of a policy's walks came to (`walk_policies`), in the walks' order
#[derive(Default)]
struct Walked {
    /// each walk's gain
    gains: Vec<f64>,
    /// for each odd one, the gain after each of its shops but the last (`by_shop`)
    shops: Vec<f64>,
    /// for each odd one, what `paid`'s card would pay at each shop, by the blinds played before it
    paid: Vec<(usize, [f64; 2])>,
    /// whether an even one stopped at the fewest rerolls in the shop you're in, in one after a blind,
    /// in one a D6 Tag starts at $0
    capped: [bool; 3],
}

/// How many walks a core takes at a time (`walk_policies`)
const WALKS_A_PART: usize = 125;

/// `money_walks`' policies tried: the best one's totals on the walks it's chosen on and on those
/// it's valued on (each walk's gain over `now`), with `gains`, `paid` and `by_shop` summed as
/// they come
#[allow(clippy::too_many_arguments)]
pub(super) fn walk_policies(lr: &LongRun, pool: &[Candidate], kept_as: &Kept, now: f64, money: f64, shops: Shops, from: Start, mut gains: Option<&mut Vec<f64>>, mut paid: Option<(Pays, &mut Vec<[f64; 2]>)>, mut by_shop: Option<&mut Vec<f64>>) -> Option<(f64, f64)> {
    let Shops { here: in_shop, after: future, forced, prepaid, dropped, left, boss_bonus, coupons, opening, d6 } = shops;
    // (a blind skipped comes before the shops after a blind, never with the shop you're in)
    debug_assert!(!(in_shop && dropped > 0), "a skipped blind with a shop here");
    use crate::engine::Rolls;
    let (ctx, run) = (lr.ctx, lr.run);
    let slots = run.shop_rates.slots.max(1) as usize;
    let share = run.shop_rates.joker_share();
    let here_cost = run.shop.as_ref().map_or(run.base_reroll_cost, |s| s.reroll_cost);
    // (what a round pays on your board besides its reward and interest: `LongRun::cashed_out`)
    let round_now = lr.round_money_now();
    // The rewards before each shop ahead: this ante's blinds before its boss, then (for the
    // shops past it) the boss's and the next ante's blinds, as this ante pays them
    let before: Vec<i64> = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming" | "Current")).map(|b| b.reward).collect();
    let boss = run.blinds.iter().find(|b| b.slot == "Boss").map_or(0, |b| b.reward);
    let cycle: Vec<i64> = std::iter::once(boss).chain(run.blinds.iter().filter(|b| b.slot != "Boss").map(|b| b.reward)).collect();
    let mut rewards: Vec<i64> = before.iter().copied().chain(cycle.iter().copied().cycle()).skip(dropped).take(future).collect();
    // (the next boss's cash-out: the blinds before it, less the ones skipped; the tags you hold
    // pay there whatever you do now)
    if let Some(r) = before.len().checked_sub(dropped).and_then(|i| rewards.get_mut(i)) {
        *r += boss_bonus + lr.at_boss.0 as i64;
    }
    // free rerolls a shop (state_events.lua `new_round`: one for each Chaos the Clown, a name in
    // valuation: retire list); in the shop you're in, the ones the save says are left
    let chaos = run.jokers.iter().filter(|j| j.key == "j_chaos").count();
    let free_here = run.shop.as_ref().map_or(0, |s| s.free_rerolls.max(0) as usize);
    // the slots a find may go in: the free ones, and the places of the jokers it may take; none
    // on a row with neither (every joker on it Eternal, a Negative, or one a pair bought put on:
    // card.lua `Card:can_sell_card`): nothing is bought there, so one policy is walked
    let open_slots = (run.joker_slots - run.jokers.len() as i64 + from.slots).max(0) as usize + from.owned.len();
    // each pool joker: (its gain over `now`, its scores against your board's, its price, its place
    // in the pool: one kept isn't shown again, common_events.lua `get_current_pool`)
    type Card = (f64, f64, f64, usize);
    // (given for this pool or none)
    debug_assert!(from.replaced.is_empty() || from.replaced.len() == pool.len(), "replaced for another pool");
    let replaced = if from.replaced.len() == pool.len() { from.replaced } else { &[] };
    let by_rarity: [Vec<Card>; 4] = [0u8, 1, 2, 3].map(|r| {
        pool.iter()
            .enumerate()
            .filter(|(_, c)| c.rarity_n == r)
            .map(|(i, c)| {
                let (v, x) = kept_as.of(ctx, c, now);
                let (gain, x) = kept_as.given_back((v - now, x), replaced.get(i).copied());
                (gain, x, c.cost as f64, i)
            })
            .collect()
    });
    // a shop's cards, by the walk, the shop and the reroll
    let draw = |cards: &mut Vec<Card>, walk: usize, shop: usize, reroll: usize| {
        let key = (walk as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (shop as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ (reroll as u64).wrapping_mul(0x94d0_49bb_1331_11eb);
        let mut rng = crate::engine::Rng::new(ctx.opts.seed ^ 0x6d6f6e6579 ^ key);
        cards.clear();
        for _ in 0..slots {
            if !rng.chance(share) {
                continue;
            }
            let roll = rng.unit();
            let list = &by_rarity[if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 }];
            if !list.is_empty() {
                cards.push(list[rng.below(list.len())]);
            }
        }
    };
    // (a free shop's Buffoon Packs: each of its two packs one as often as the game draws one, the
    // run's first shop's first always the small one; of each the joker that adds most alone, one
    // more free card. The other packs' picks, and a Mega's second, aren't on the walk)
    let buffoons: Vec<(f64, usize)> = if coupons > 0 { super::pack_odds(run, lr.data).into_iter().filter(|(_, c)| c.key.starts_with("p_buffoon")).filter_map(|(w, c)| Some((w, super::pack_size(lr.data, &c.key)?.0))).collect() } else { vec![] };
    let draw_packs = |cards: &mut Vec<Card>, walk: usize, shop: usize, opening: bool| {
        let key = (walk as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (shop as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let mut rng = crate::engine::Rng::new(ctx.opts.seed ^ 0x7061_636b ^ key);
        for pack in 0..SHOP_PACKS {
            let mut roll = rng.unit();
            let size = if opening && pack == 0 {
                buffoons.first().map(|b| b.1)
            } else {
                buffoons.iter().find(|(w, _)| { roll -= w; roll < 0.0 }).map(|b| b.1)
            };
            let mut best: Option<Card> = None;
            for _ in 0..size.unwrap_or(0) {
                let roll = rng.unit();
                let list = &by_rarity[if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 }];
                if !list.is_empty() {
                    let c = list[rng.below(list.len())];
                    if best.is_none_or(|b| (c.0, c.1) > (b.0, b.1)) {
                        best = Some(c);
                    }
                }
            }
            cards.extend(best);
        }
    };
    // (one joker more tried beside those kept; a sort's buffer)
    let mut trial: Vec<KeptJoker> = vec![];
    let mut order: Vec<f64> = vec![];
    // the jokers of yours a find may take the place of, kept from the start (at no place in the
    // pool); the share of the scores they add
    let owned: Vec<KeptJoker> = from.owned.iter().map(|o| kept_as.owned(o)).collect();
    let share: f64 = owned.iter().map(|k| owned_share(k.1)).sum();
    // (what a find put in each one's place is read over, `Owned::place`; a find keeps the place it
    // takes; and which of yours run out on the walk, `Owned::ends`)
    let owned_places: Vec<f64> = from.owned.iter().map(|o| o.place.unwrap_or(1.0)).collect();
    let ending: Vec<usize> = (0..from.owned.len()).filter(|&j| from.owned[j].ends.is_some()).collect();
    let base = kept_as.together(&owned, from.ratio, share, &mut order, false);
    // Those the walk sells for a copy at one of its shops, where the copy adds (`Owned::copy`): on
    // the walk from its start as the copy they'll be, since a find in their place before then gives
    // it up too; its money moves at the shop it's made at
    let ahead: Vec<usize> = (0..from.owned.len()).filter(|&j| from.owned[j].copy.is_some_and(|c| c.ratio > 1.0 && c.at <= future)).collect();
    let copies: Vec<KeptJoker> = from.owned.iter().zip(&owned).map(|(o, k)| o.copy.map_or(*k, |c| kept_as.copied(o, &c))).collect();
    // What a joker a shop shows adds per dollar of its price, on average over what the shops
    // show (each rarity at the odds `draw` rolls it, its jokers alike; each joker on its own on
    // the board the walk starts from, where the walk's first buy would put it: a free slot, else
    // in place of the joker of yours whose loss costs least, as the buy loop's `places`, that
    // joker's loss counted only where it costs: one that lowers the board, Drunkard beside
    // Mystic Summit, isn't a gain of every joker on offer): the unit of the bar a buy must clear
    // (`BUY_BARS`)
    let per_dollar = {
        let (mut added, mut price) = (0.0, 0.0);
        // (one whose sale frees no slot now makes no room for it: `Owned::locks`)
        let swap = if owned.len() >= open_slots { (0..owned.len()).filter(|&k| from.owned[k].locks != Some(0) || from.owned[k].copy.is_some_and(|c| c.sellable)).min_by(|&a, &b| kept_as.loss(&owned[a]).total_cmp(&kept_as.loss(&owned[b]))) } else { None };
        let place = swap.map_or(1.0, |i| owned_places[i]);
        // (what the walk's start adds with that joker off, where that's more than with it)
        let floor = swap.map_or(base, |i| {
            trial.clear();
            trial.extend(owned.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, k)| *k));
            kept_as.together(&trial, from.ratio, share, &mut order, false).max(base)
        });
        for (list, odds) in by_rarity.iter().zip(RARITY_ODDS) {
            if list.is_empty() {
                continue;
            }
            let n = list.len() as f64;
            for &(gain, x, cost, _) in list {
                trial.clear();
                trial.extend(owned.iter().enumerate().filter(|(k, _)| Some(*k) != swap).map(|(_, k)| *k));
                trial.push((gain / place, x, false));
                added += odds * (kept_as.together(&trial, from.ratio, share, &mut order, false) - floor).max(0.0) / n;
                price += odds * cost / n;
            }
        }
        if price > 0.0 { added / price } else { 0.0 }
    };
    // (each policy's total on the walks it's chosen on, on the walks it's valued on)
    let mut best: Option<(f64, f64)> = None;
    // (a cap under the rerolls forced here would stop at them, not at the cap)
    let least = if in_shop { forced.saturating_sub(free_here) } else { 0 };
    // (the walks in parts for the cores, each part's told in order: `Walked`)
    let parts: Vec<std::ops::Range<usize>> = (0..WALKS).step_by(WALKS_A_PART).map(|a| a..(a + WALKS_A_PART).min(WALKS)).collect();
    let (wants_shops, card) = (by_shop.is_some(), paid.as_ref().map(|(p, _)| *p));
    let mut tried: Vec<f64> = vec![];
    // (what `paid`'s card would pay at each shop, summed over the walks it's read on)
    let mut tried_paid: Vec<[f64; 2]> = vec![];
    // (the chance after each shop, summed over the walks it's read on: `by_shop`)
    let mut tried_shop: Vec<f64> = vec![];
    // (what `paid`'s card pays used now)
    let paid_now = card.map_or(0.0, |p| p.paid(money, 0.0));
    // The policy: first the bar, each tried at the fewest rerolls; then the rerolls a shop after a
    // blind, more of them under the bar chosen while a walk stopped at that cap before; then the
    // shops a D6 Tag starts at $0's own, then the shop you're in's own, the same way, under the bar
    // and caps chosen (a budget: the bars and the caps aren't tried together, nor the caps)
    #[derive(Clone, Copy, PartialEq)]
    enum Phase {
        Bars,
        Ahead,
        Cheap,
        Here,
        Reserve,
    }
    let (mut phase, mut step, mut bar_at) = (Phase::Bars, 0, 0);
    // (rerolls paid for past the $0 one, in a D6 Tag's shop)
    let (mut here_cap, mut ahead_cap, mut cheap_cap) = (least, 0, 0);
    // (whether a walk stopped at the fewest rerolls, under each bar: in the shop you're in, in
    // one after a blind; the first doesn't depend on the second's cap, its shop comes first)
    let mut capped_at = [[false; 2]; BUY_BARS.len()];
    // With a boss reroll in hand (`Scores::with_reroll`): it's used at the boss's blind select
    // where the money left pays its $10, and once the policy is chosen, that policy is tried
    // once more keeping the $10 (`reserve`: every buy and reroll leaves it, and each buy is
    // judged with the reroll used), the better of the two kept (a budget: one more policy)
    let can_reroll = matches!(kept_as, Kept::Chances(s) if s.rerolls());
    let (mut best_here, mut best_ahead, mut best_cheap) = (least, 0, 0);
    'policies: loop {
        let reserve = phase == Phase::Reserve;
        let bar = BUY_BARS[if phase == Phase::Bars { step } else { bar_at }];
        let keep = if reserve { BOSS_REROLL_COST } else { 0.0 };
        let mut totals = [0.0; 2];
        tried.clear();
        tried_paid.clear();
        tried_paid.resize(1 + future, [0.0; 2]);
        tried_shop.clear();
        tried_shop.resize(in_shop as usize + future, 0.0);
        // (no checkpoint among them: the walks are never the place an analysis at its limit stops)
        let walked = crate::progress::par_chunks_split(parts.len(), 2, |p| {
            let part = &parts[p];
            let mut out = Walked::default();
            let (mut kept, mut kept_at, mut kept_place): (Vec<KeptJoker>, Vec<usize>, Vec<f64>) = Default::default();
            let (mut ended, mut copied): (Vec<usize>, Vec<usize>) = Default::default();
            let (mut trial, mut order): (Vec<KeptJoker>, Vec<f64>) = Default::default();
            let mut cards: Vec<Card> = Vec::with_capacity(slots);
            for walk in part.clone() {
                let mut m = money;
                let mut rent = from.rent;
                // (what a round pays on the board the walk holds besides its reward and interest: the
                // start's, less a joker of yours sold for a find)
                let mut round = round_now + from.money;
                // (the interest rate's change on that board, less a To the Moon of yours sold)
                let mut rate = from.interest;
                // (your jokers' sell values moved by the walk's buys and sales, for Temperance)
                let mut sells = 0.0;
                // (the money `paid`'s card used now would have grown to, through the same cash-outs)
                let mut grown = paid_now;
                kept.clear();
                kept.extend_from_slice(&owned);
                for &j in &ahead {
                    kept[j] = copies[j];
                }
                kept_at.clear();
                kept_at.extend((0..owned.len()).map(|j| usize::MAX - j));
                kept_place.clear();
                kept_place.extend_from_slice(&owned_places);
                ended.clear();
                copied.clear();
                for s in 0..(in_shop as usize + future) {
                    // (what's kept after the shop before, as the walk's end reads it, but no boss
                    // reroll: the blind after that shop isn't the boss, and only a boss is rerolled,
                    // button_callbacks.lua `G.FUNCS.reroll_boss`)
                    // (nor a copy not made yet)
                    if s > 0 && wants_shops && walk % 2 == 1 {
                        trial.clear();
                        trial.extend(kept.iter().zip(&kept_at).map(|(k, &at)| Some(usize::MAX - at).filter(|j| ahead.contains(j) && !copied.contains(j)).map_or(*k, |j| owned[j])));
                        out.shops.push(kept_as.together(&trial, from.ratio, share, &mut order, false) - base);
                    }
                    let here = in_shop && s == 0;
                    cards.clear();
                    if !here {
                        let after = s - in_shop as usize;
                        // (a blind already counted in the money has its rent counted there too)
                        if after >= prepaid {
                            let before = m;
                            m = lr.cash_out(m, rent, rewards[after] as f64, round, rate);
                            if card.is_some() {
                                grown = lr.cash_out(before + grown, rent, rewards[after] as f64, round, rate) - m;
                            }
                        }
                        draw(&mut cards, walk, s + left as usize + dropped, 0);
                        if after < coupons {
                            draw_packs(&mut cards, walk, s + left as usize + dropped, opening && after == 0);
                        }
                    }
                    // (a Coupon Tag's shop: free until its first reroll)
                    let mut free_cards = !here && s - (in_shop as usize) < coupons;
                    // (a money card: what it would pay used here, and used here where it's held to;
                    // the shops counted by the blinds played before them, `HeldMoney::at`)
                    let played = s + !in_shop as usize;
                    // (yours that run out by this shop, still there: sold, or gone already)
                    for &j in &ending {
                        let o = &from.owned[j];
                        if let Some((_, gone)) = o.ends.filter(|e| e.0 <= played && !ended.contains(&j) && !copied.contains(&j) && kept_at.contains(&(usize::MAX - j))) {
                            ended.push(j);
                            m += if gone { 0.0 } else { o.sells };
                            rent -= o.rent;
                            round -= o.money;
                            rate -= o.interest;
                            sells -= o.sells;
                        }
                    }
                    // (yours sold for its copy at this shop, still there: `ahead`)
                    for &j in &ahead {
                        let (o, c) = (&from.owned[j], from.owned[j].copy.expect("a copy ahead"));
                        if c.at <= played && !copied.contains(&j) && kept_at.contains(&(usize::MAX - j)) {
                            copied.push(j);
                            m += o.sells;
                            rent += c.rent;
                            round += c.money;
                            rate += c.interest;
                        }
                    }
                    if let Some(p) = card.filter(|_| walk % 2 == 1) {
                        let there = p.paid(m, sells);
                        out.paid.push((played, [there, paid_now + there - grown]));
                    }
                    if let Some(c) = from.card.filter(|c| c.at == played) {
                        m += c.pays.paid(m, sells);
                    }
                    // (a D6 Tag's shop: the first reroll paid for costs $0, the next $1)
                    let cheap = !here && s - (in_shop as usize) < d6;
                    let (free, start) = if here { (free_here, if free_here > 0 { run.base_reroll_cost } else { here_cost }) } else if cheap { (chaos + 1, 1) } else { (chaos, run.base_reroll_cost) };
                    let cap = if here { here_cap } else if cheap { cheap_cap } else { ahead_cap };
                    let mut done = 0;
                    loop {
                        // the best card first (on equal gains, the one that scores more), bought while
                        // it adds to what's kept
                        cards.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
                        for &(gain, x, cost, at) in cards.iter() {
                            // (what you pay; it sells by its own price, card.lua `Card:set_cost`)
                            let pay = if free_cards { 0.0 } else { cost };
                            if (pay > 0.0 && pay > m - keep) || kept_at.contains(&at) {
                                continue;
                            }
                            let have = kept_as.together(&kept, from.ratio, share, &mut order, reserve);
                            // in a free slot, else in place of the one whose loss costs least: of
                            // yours, or of those found
                            let full = kept.len() >= open_slots;
                            // (its loss, and what the find adds less in that place than in a free slot)
                            let costs = |k: usize| kept_as.loss(&kept[k]) + (gain - gain / kept_place[k]);
                            // (not one whose sale frees no slot by this shop: `Owned::locks`)
                            let locked = |k: usize| {
                                let j = usize::MAX - kept_at[k];
                                from.owned.get(j).is_some_and(|o| o.locks.is_some_and(|r| r <= played) && !ended.contains(&j) && !o.copy.is_some_and(|c| c.sellable))
                            };
                            let least = |mine: bool| (0..kept.len()).filter(|&k| kept[k].2 == mine && !locked(k)).min_by(|&a, &b| costs(a).total_cmp(&costs(b)));
                            let places = if full { [least(true).map(Some), least(false).map(Some)] } else { [Some(None), None] };
                            let mut pick: Option<(Option<usize>, f64)> = None;
                            for i in places.into_iter().flatten() {
                                trial.clear();
                                trial.extend(kept.iter().enumerate().filter(|(k, _)| Some(*k) != i).map(|(_, k)| *k));
                                trial.push((gain / i.map_or(1.0, |k| kept_place[k]), x, false));
                                let v = kept_as.together(&trial, from.ratio, share, &mut order, reserve);
                                if v > have + 1e-9 && pick.is_none_or(|p| v > p.1) {
                                    pick = Some((i, v));
                                }
                            }
                            // (worth its price: it adds at least the bar for each dollar it costs)
                            if let Some((i, _)) = pick.filter(|p| p.1 - have >= bar * per_dollar * pay) {
                                m -= pay;
                                sells += sell_cost(cost);
                                let mut place = 1.0;
                                if let Some(i) = i {
                                    kept.swap_remove(i);
                                    place = kept_place.swap_remove(i);
                                    let gone = kept_at.swap_remove(i);
                                    // (a joker of yours sold for it: card.lua `Card:sell_card`)
                                    if let Some(o) = from.owned.get(usize::MAX - gone) {
                                        let c = o.copy.filter(|_| copied.contains(&(usize::MAX - gone)));
                                        if let Some(c) = c {
                                            // (the copy it was sold for: what it changed, the joker's own back)
                                            rent -= c.rent + o.rent;
                                            round -= c.money + o.money;
                                            rate -= c.interest + o.interest;
                                        } else if !ended.contains(&(usize::MAX - gone)) {
                                            m += o.sells;
                                            rent -= o.rent;
                                            round -= o.money;
                                            rate -= o.interest;
                                            sells -= o.sells;
                                        }
                                    } else if let Some(c) = pool.get(gone) {
                                        // (one the walk found: it sells too)
                                        m += sell_cost(c.cost as f64);
                                        sells -= sell_cost(c.cost as f64);
                                    }
                                }
                                kept.push((gain / place, x, false));
                                kept_at.push(at);
                                kept_place.push(place);
                            }
                        }
                        let cost = if done < free { 0.0 } else { (start + (done - free) as i64).max(0) as f64 };
                        let must = if here { forced } else { 0 };
                        // (the reroll an option makes is made whatever is kept; the $10 held back
                        // from the rerolls past it)
                        // (a free one, Chaos's or a D6 Tag's first, takes no money: made in debt and with
                        // money held back too, button_callbacks.lua `G.FUNCS.can_reroll`)
                        if cost > 0.0 && cost > m - if done < must { 0.0 } else { keep } {
                            break;
                        }
                        if done >= (cap + free).max(must) {
                            // (read on the walks the policy is chosen on: a higher cap can't change
                            // their total once none of them stopped here)
                            if walk % 2 == 0 {
                                if here {
                                    out.capped[0] |= cap + free >= must;
                                } else if cheap {
                                    out.capped[2] = true;
                                } else {
                                    out.capped[1] = true;
                                }
                            }
                            break;
                        }
                        m -= cost;
                        done += 1;
                        draw(&mut cards, walk, s + left as usize + dropped, done);
                        free_cards = false;
                    }
                }
                // (a boss reroll in hand used at the boss's blind select, after the shops, where the
                // money left pays for it)
                out.gains.push(kept_as.together(&kept, from.ratio, share, &mut order, can_reroll && m >= BOSS_REROLL_COST) - base);
            }
            out
        });
        // (added up walk by walk, as if walked one after another)
        let (mut capped_here, mut capped_ahead, mut capped_cheap) = (false, false, false);
        for (part, out) in parts.iter().zip(walked) {
            capped_here |= out.capped[0];
            capped_ahead |= out.capped[1];
            capped_cheap |= out.capped[2];
            out.paid.iter().for_each(|(played, x)| (0..2).for_each(|k| tried_paid[*played][k] += x[k]));
            let mut shops = out.shops.iter();
            for (walk, &gain) in part.clone().zip(&out.gains) {
                totals[walk % 2] += gain;
                if walk % 2 == 0 {
                    continue;
                }
                if let Some((last, before)) = tried_shop.split_last_mut().filter(|_| wants_shops) {
                    before.iter_mut().zip(&mut shops).for_each(|(t, x)| *t += x);
                    *last += gain;
                }
                if gains.is_some() {
                    tried.push(gain);
                }
            }
        }
        if best.is_none_or(|b| totals[0] > b.0) {
            if phase == Phase::Bars {
                bar_at = step;
            }
            best = Some((totals[0], totals[1]));
            (best_here, best_ahead, best_cheap) = (here_cap, ahead_cap, cheap_cap);
            if let Some(g) = gains.as_deref_mut() {
                std::mem::swap(g, &mut tried);
            }
            if let Some((_, p)) = paid.as_mut() {
                std::mem::swap(*p, &mut tried_paid);
            }
            if let Some(b) = by_shop.as_deref_mut() {
                std::mem::swap(b, &mut tried_shop);
            }
        }
        // no place for a find: money buys nothing whatever the bar and the rerolls
        if open_slots == 0 {
            break;
        }
        // a higher cap changes nothing once no walk stopped at this one
        match phase {
            Phase::Reserve => break,
            Phase::Bars => {
                capped_at[step] = [capped_here, capped_ahead];
                step += 1;
                if step < BUY_BARS.len() {
                    continue 'policies;
                }
                phase = Phase::Ahead;
                if capped_at[bar_at][1] {
                    ahead_cap += 1;
                    continue 'policies;
                }
            }
            Phase::Ahead if capped_ahead && ahead_cap < WALK_REROLLS => {
                ahead_cap += 1;
                continue 'policies;
            }
            Phase::Cheap if capped_cheap && cheap_cap < WALK_REROLLS => {
                cheap_cap += 1;
                continue 'policies;
            }
            Phase::Here if capped_here && here_cap < WALK_REROLLS.max(least) => {
                here_cap += 1;
                continue 'policies;
            }
            Phase::Ahead | Phase::Cheap | Phase::Here => {}
        }
        // (a D6 Tag's shops', once the other shops ahead have theirs)
        if phase == Phase::Ahead && d6 > 0 && future > 0 {
            (phase, ahead_cap, cheap_cap) = (Phase::Cheap, best_ahead, best_cheap + 1);
            continue 'policies;
        }
        // (the shop you're in's cap, once the shops ahead have theirs)
        if matches!(phase, Phase::Ahead | Phase::Cheap) {
            (ahead_cap, cheap_cap) = (best_ahead, best_cheap);
            phase = Phase::Here;
            if capped_at[bar_at][0] {
                here_cap += 1;
                continue 'policies;
            }
        }
        if !can_reroll {
            break;
        }
        (phase, here_cap, ahead_cap, cheap_cap) = (Phase::Reserve, best_here, best_ahead, best_cheap);
    }
    best
}

/// What a joker bought for `cost` sells for (card.lua `Card:set_cost`: half its price, at least $1)
fn sell_cost(cost: f64) -> f64 {
    sell_value(cost as i64, false) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_later_hand_gets_the_same_rounds_and_meets_every_deck() {
        // 300 rounds over 4 later hands: 75 each, whether the use now leaves one deck or, on a
        // face-down card, 4 or 8. By blocks of 8 the first hand got 80 and the last two 72.
        for decks in [1, 4, 8] {
            let mut met = vec![vec![0; 4]; decks];
            (0..TAROT_ROUNDS).for_each(|i| met[i % decks][later_hand(i, decks, 4)] += 1);
            let each: Vec<usize> = (0..4).map(|h| met.iter().map(|m| m[h]).sum()).collect();
            assert_eq!(each, vec![75; 4], "{decks} decks");
            assert!(met.iter().flatten().all(|&n| n > 0), "{decks} decks: {met:?}");
        }
    }

    #[test]
    fn the_pillars_fit_reads_each_group_and_shrinks_one_seen_once() {
        // `ridge`: sets of cards by group (club, rank 3, rank 9), each set's shift the sum of its
        // cards' groups' weights (a club -0.3, a 3 nothing, a 9 -0.1): the fit gives them back
        // with no shrinking, and with it, a group seen in one set loses about half its weight
        let rows = vec![vec![2.0, 1.0, 0.0], vec![1.0, 0.0, 1.0], vec![0.0, 1.0, 1.0], vec![3.0, 1.0, 1.0], vec![1.0, 1.0, 0.0]];
        let truth = [-0.3, 0.0, -0.1];
        let y: Vec<f64> = rows.iter().map(|r| r.iter().zip(truth).map(|(x, w)| x * w).sum()).collect();
        let (w, se) = ridge(&rows, &y, 1e-12, 0.0);
        assert!(w.iter().zip(truth).all(|(a, b)| (a - b).abs() < 1e-9) && se.iter().all(|&e| e == 0.0), "{w:?} {se:?}");
        let (once, se) = ridge(&[vec![1.0]], &[-0.4], PILLAR_RIDGE, 0.04);
        assert!((once[0] - -0.2).abs() < 1e-12, "{once:?}");
        // its standard error: var·x²/(x² + λ)² = 0.04 / 4
        assert!((se[0] - 0.1).abs() < 1e-12, "{se:?}");
    }

    #[test]
    fn the_find_is_sized_to_the_shops_and_a_shift_stays_between_none_and_a_sure_pass() {
        // the find is sized to the boss's chance as it is, plus what the shops before it add
        assert!((shops_target(0.4, 0.5, 300) - 0.9).abs() < 1e-12);
        // at most what 300 runs tell from a sure pass
        assert_eq!(shops_target(0.7, 0.5, 300), 0.99);
        // a shift measured on the runs, from 0.4 to 0.1, placed there: at 0.4 itself the same
        // 0.1, at 0.9 the same odds' ratio (1/6), never past a sure pass, and a loss of
        // everything stays finite
        let lo = |p: f64| crate::sim::log_odds(p, 300);
        let s = lo(0.1) - lo(0.4);
        assert!((crate::sim::chance_ratio(lo(0.4), s, 0.0) - 0.25).abs() < 1e-9);
        assert!((crate::sim::chance_ratio(lo(0.9), s, 0.0) * 0.9 - 0.6).abs() < 1e-9);
        assert!(crate::sim::chance_ratio(lo(0.9), 50.0, 0.0) <= 1.0 / 0.9 + 1e-12);
        assert!((lo(0.0) - lo(0.5)).is_finite());
    }

    #[test]
    fn the_shops_find_is_sized_to_the_chance_it_stands_for() {
        // runs that get through as often as log-odds −3 + 1.5 ln x says (the first of them)
        let n = 300;
        let runs = |x: f64| {
            let won = (crate::sim::chance_at(-3.0 + 1.5 * x.ln()) * n as f64).round() as usize;
            (0..n).map(|i| if i < won { 1.0 } else { 0.0 }).collect::<Vec<f64>>()
        };
        let tries = std::cell::Cell::new(0);
        let counted = |x: f64| {
            tries.set(tries.get() + 1);
            runs(x)
        };
        // already there or past it: no find, no runs
        let (x, r, _) = size_find(0.04, 2.0 * se(0.04, n), n, None, runs(1.0), &counted);
        assert_eq!((x, tries.get()), (1.0, 0));
        assert_eq!(r, runs(1.0));
        // a find that lifts 4.7% to 60%: within two standard errors, in a few sets of runs
        let (x, r, _) = size_find(0.6, 2.0 * se(0.6, n), n, None, runs(1.0), &counted);
        assert!((mean(&r) - 0.6).abs() <= 2.0 * se(0.6, n), "{x} {}", mean(&r));
        assert!(tries.get() <= FIND_STEPS && x > 1.0);
        assert_eq!(r, runs(x));
        // a board no find lifts: two steps that move nothing, and no find
        tries.set(0);
        let (x, r, _) = size_find(0.5, 2.0 * se(0.5, n), n, None, vec![0.0; n], &|x| {
            tries.set(tries.get() + 1);
            vec![0.0; n].into_iter().map(|v| v + 0.0 * x).collect()
        });
        assert!(x == 1.0 && tries.get() == 2 && mean(&r) == 0.0);
        // one that a find lifts only so far (to 30%): the smallest multiplier that gets there
        let capped = |x: f64| {
            let won = (crate::sim::chance_at(-3.0 + 1.5 * x.ln()).min(0.3) * n as f64).round() as usize;
            (0..n).map(|i| if i < won { 1.0 } else { 0.0 }).collect::<Vec<f64>>()
        };
        let (x, r, _) = size_find(0.8, 2.0 * se(0.8, n), n, None, capped(1.0), &capped);
        assert!(mean(&r) == 0.3 && x < 100.0, "{x}");
        // a steep board, past the chance at ×2 (from 2.5% to 90%): back between the two, the
        // closest kept
        let steep = |x: f64| {
            let won = (crate::sim::chance_at(-3.7 + 9.0 * x.ln()) * n as f64).round() as usize;
            (0..n).map(|i| if i < won { 1.0 } else { 0.0 }).collect::<Vec<f64>>()
        };
        tries.set(0);
        let (x, r, _) = size_find(0.3, 2.0 * se(0.3, n), n, None, steep(1.0), &|x| {
            tries.set(tries.get() + 1);
            steep(x)
        });
        assert!(x > 1.0 && x < 2.0 && tries.get() <= FIND_STEPS, "{x}");
        assert!((mean(&r) - 0.3).abs() < 0.1, "{}", mean(&r));
        assert_eq!(r, steep(x));
        // a board that gets through every run already, sized to a sure pass: no find
        tries.set(0);
        let (x, _, _) = size_find(shops_target(0.9, 0.5, n), 2.0 * se(0.99, n), n, None, vec![1.0; n], &counted);
        assert_eq!((x, tries.get()), (1.0, 0));
        // noisy runs that don't rise steadily: still within the budget, the runs at the one kept
        let noisy = |x: f64| {
            let p = (0.05 + 0.3 * x.ln() + 0.08 * (7.0 * x).sin()).clamp(0.0, 1.0);
            let won = (p * n as f64).round() as usize;
            (0..n).map(|i| if i < won { 1.0 } else { 0.0 }).collect::<Vec<f64>>()
        };
        tries.set(0);
        let (x, r, _) = size_find(0.5, 2.0 * se(0.5, n), n, None, noisy(1.0), &|x| {
            tries.set(tries.get() + 1);
            noisy(x)
        });
        assert!(tries.get() <= FIND_STEPS && (1.0..=FIND_MAX).contains(&x));
        assert_eq!(r, noisy(x));
        // a $10 move from where a find landed (30%, 4% more), seeded with the slope there: a
        // step of ×1.13 (unseeded, the first step would be ×2, to 55%), within one standard error
        // of the difference in a try or two
        let x0 = ((crate::sim::log_odds(0.3, n) + 3.0) / 1.5).exp();
        let start = runs(x0);
        let target = mean(&start) + 0.04;
        tries.set(0);
        let (x, r, curve) = size_find(target, se(0.04, n), n, Some(1.5), start, &|x| {
            tries.set(tries.get() + 1);
            runs(x0 * x)
        });
        assert!((mean(&r) - target).abs() <= se(0.04, n) && x > 1.0 && x < 1.2 && tries.get() <= 2, "{x} {} {}", mean(&r), tries.get());
        let slope = curve.as_ref().and_then(Curve::slope);
        assert!(slope.is_some_and(|s| (s - 1.5).abs() < 0.5), "{slope:?}");
        // and a $10 move read off where the search landed: the multiplier that model needs for
        // 4% more there, from the points either side of it
        let (c, p) = (curve.unwrap(), mean(&r));
        let want = (crate::sim::log_odds(p + 0.04, n) - crate::sim::log_odds(p, n)) / 1.5;
        let got = c.raise(crate::sim::log_odds(p, n), crate::sim::log_odds(p + 0.04, n)).unwrap();
        assert!((got - want).abs() < 0.5 * want, "{got} {want}");
        // a search's points past the chance asked for bound how far it's read (the point tried
        // at 0.7, where the slope across its last bracket would read 0.42)
        let c = Curve { tried: vec![(0.0, -1.0), (0.3, -0.5), (0.7, 0.2)], kept: 0.3, goal: -0.5 };
        assert!((c.raise(-0.5, 0.2).unwrap() - 0.4).abs() < 1e-12);
        assert!((c.raise(-0.5, -0.15).unwrap() - 0.2).abs() < 1e-12);
        assert_eq!(c.raise(-0.5, -0.6), Some(0.0));
    }

    #[test]
    fn new_glass_is_gone_once_it_breaks() {
        let yours = Card::parse_list("AS:glass KH 7D").unwrap();
        // a Glass card added: once broken it's destroyed, not plain
        let added = Card::parse_list("AS:glass KH 7D 2C:glass").unwrap();
        assert_eq!(without_new_glass(&yours, &added).unwrap().iter().map(Card::label).collect::<Vec<_>>(), vec!["A♠ [glass]", "K♥", "7♦"]);
        // Justice turns a card Glass: that card goes
        let turned = Card::parse_list("AS:glass KH:glass 7D").unwrap();
        assert_eq!(without_new_glass(&yours, &turned).unwrap().len(), 2);
        // a Glass card of yours changed (Strength, a seal): no new Glass
        let changed = Card::parse_list("2S:glass KH 7D").unwrap();
        assert!(without_new_glass(&yours, &changed).is_none());
    }
}
