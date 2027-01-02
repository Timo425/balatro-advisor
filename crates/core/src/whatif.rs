//! What-if checks: the board, deck and hand after a plan someone names (sell these, add
//! that, turn this card into Glass), simulated against the blinds ahead next to the board
//! as it is. It plans nothing itself; it's the engine behind "what if I…" questions. Both
//! boards have their jokers as you'd arrange them, as the advice values every board
//! (`advise::arranged_as_valued`, gap 26; in a blind too, gap 37), but face down under Amber
//! Acorn, as they sit; `chained` arranges each
//! round's jokers the same way, once a round (`chained`).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::Serialize;

use crate::data::GameData;
use crate::engine::{Board, Joker, Rng, Rolls};
use crate::model::{Card, Edition};
use crate::save::{BlindSlot, RunState};
use crate::sim::{self, RoundStart};

/// A plan, as changes to the current run.
#[derive(Debug, Clone, Default)]
pub struct Plan {
    /// The whole joker list after the plan (overrides `sell` / `add`). Owned jokers keep
    /// their current values; a joker named twice is copied (Ankh, Invisible Joker).
    pub jokers: Option<Vec<String>>,
    pub sell: Vec<String>,
    pub add: Vec<String>,
    /// Cards changed in hand or deck: (as it is, as it becomes)
    pub set_cards: Vec<(Card, Card)>,
    pub add_cards: Vec<Card>,
    pub remove_cards: Vec<Card>,
    /// Both boards with the jokers as they're given (yours as they sit, the
    /// plan's as `jokers` lists them), not as you'd arrange them (the command line's `--as-listed`:
    /// an order of your own)
    pub as_listed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BlindOdds {
    pub label: String,
    pub target: f64,
    /// Chance to beat it on score
    pub p_win: f64,
    /// With Mr. Bones' save, when he's on the board
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p_with_bones: Option<f64>,
    /// Mean round total as a share of the target
    pub reach: f64,
    /// Money the round pays for how it's played, on average over every round (Lucky cards, Gold
    /// Seals, discards that pay, the money jokers, Gold cards held at its end, a hand left at the
    /// cash-out; a round lost pays what it paid while played): the simulated round's own
    /// (`sim::round_odds`). `Money::per_round` is over the rounds won.
    pub round_money: f64,
}

/// What the plan does to your money, beside the score: the odds above count only what the
/// jokers score, so a joker that pays (Rocket, Golden Joker) looks like an empty slot there.
#[derive(Debug, Clone, Serialize)]
pub struct Money {
    pub dollars: f64,
    /// After the plan: what selling gives back (`sell_value`), less what buying costs (the
    /// shop's price, else the joker's base price)
    pub dollars_after: f64,
    /// What a round won pays besides its reward and interest, less rent ($3 a rental): now (the
    /// mean over the rounds won of this ante's three plain blinds: scoring, discards, the round's
    /// end, hands left) and with the plan (that, and the difference on the same rounds both win,
    /// past the draws: `value::money_difference`, the advice's measure), plus what the jokers pay
    /// besides a round's play at this round's rate (Egg's sell value, To the Moon's interest;
    /// Rocket's later raises not counted)
    pub per_round: f64,
    pub per_round_after: f64,
    /// The rent taken off each of those ($3 a rental: card.lua `Card:calculate_rental`), now
    /// and with the plan
    pub rent: f64,
    pub rent_after: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Outcome {
    pub jokers: Vec<String>,
    pub notes: Vec<String>,
    pub now: Vec<BlindOdds>,
    pub plan: Vec<BlindOdds>,
    pub money: Money,
    /// Both boards with their jokers as you'd arrange them (not `as_listed`, not face down:
    /// `advise::arranged_as_valued`), as the advice values them; else as they're given
    pub arranged: bool,
}

/// A joker named by key (`red_card`, `j_red_card`) or name (`Red Card`), with optional
/// `:foil` / `:holo` / `:poly` / `:negative`.
fn joker_key(spec: &str, data: &GameData) -> Result<(String, Option<Edition>), String> {
    let mut parts = spec.split(':');
    let name = parts.next().unwrap_or_default().trim();
    let norm = |s: &str| s.to_ascii_lowercase().replace([' ', '_', '-', '.'], "");
    let want = norm(name.strip_prefix("j_").unwrap_or(name));
    let key = data
        .centers
        .iter()
        .filter(|c| c.set == "Joker")
        .find(|c| norm(c.key.strip_prefix("j_").unwrap_or(&c.key)) == want || norm(&c.name) == want)
        .map(|c| c.key.clone())
        .ok_or_else(|| format!("unknown joker '{name}'"))?;
    let mut edition = None;
    for m in parts {
        edition = Some(match m.to_ascii_lowercase().as_str() {
            "foil" => Edition::Foil,
            "holo" => Edition::Holo,
            "poly" | "polychrome" => Edition::Polychrome,
            "negative" => Edition::Negative,
            other => return Err(format!("unknown joker edition '{other}'")),
        });
    }
    Ok((key, edition))
}

static NEXT_SESSION_ID: AtomicU64 = AtomicU64::new(1);

/// Cached `(now_cash, now_besides)` keyed by `(arranged, sims, seed)`
type NowCashCache = Mutex<HashMap<(bool, usize, u64), (Vec<Option<f64>>, f64)>>;

/// A reusable baseline for evaluating multiple plans against the same `RunState` without
/// repeating current-board setup, joker arrangement, or plain-round money simulations.
/// `whatif::run` delegates to this so both paths share one implementation.
pub struct Session<'a> {
    id: u64,
    run: Cow<'a, RunState>,
    data: &'a GameData,
    base: Board,
    full_now: Vec<Card>,
    rentals_now: usize,
    next_pool: Option<Arc<[(String, f64)]>>,
    now_jokers_arranged: OnceLock<Vec<Joker>>,
    now_cash: NowCashCache,
}

/// A resolved plan prepared against a [`Session`], with its jokers arranged once and ready for
/// selective blind-odds or money evaluation.
pub struct PreparedPlan {
    session_id: u64,
    plan_jokers: Vec<Joker>,
    added: Vec<Joker>,
    removed: Vec<Joker>,
    notes: Vec<String>,
    hand: Vec<Card>,
    pile: Vec<Card>,
    full_after: Vec<Card>,
    sold: i64,
    bought: i64,
    rentals: usize,
    arranged: bool,
}

impl<'a> Session<'a> {
    pub fn new(run: &'a RunState, data: &'a GameData) -> Self {
        Self::from_cow(Cow::Borrowed(run), data)
    }

    pub fn owned(run: RunState, data: &'a GameData) -> Self {
        Self::from_cow(Cow::Owned(run), data)
    }

    fn from_cow(run: Cow<'a, RunState>, data: &'a GameData) -> Self {
        // (a Stone card's rank and suit are hidden: gap 24)
        let run = match run {
            Cow::Borrowed(r) => r.fronts_hidden(),
            Cow::Owned(r) => Cow::Owned(r.fronts_hidden().into_owned()),
        };
        let id = NEXT_SESSION_ID.fetch_add(1, Ordering::Relaxed);
        let base = Board::from_run(&run, data);
        let full_now = run.full_deck();
        let rentals_now = run.jokers.iter().filter(|j| j.rental).count();
        let next_pool = crate::advise::next_boss_pool(&run, data);
        Self { id, run, data, base, full_now, rentals_now, next_pool, now_jokers_arranged: OnceLock::new(), now_cash: Mutex::new(HashMap::new()) }
    }

    /// True when `Outcome::plan`'s last entry is the upcoming blind named `label` (i.e. at the win
    /// ante with no next ante, and that blind is last in `upcoming`).
    pub fn blind_is_last(&self, label: &str) -> bool {
        self.next_pool.is_none() && self.upcoming().last().is_some_and(|(_, bl)| self.blind_label(bl).1 == label)
    }

    fn board_with(&self, js: &[Joker], deck: &[Card]) -> Board {
        let mut b = self.base.clone();
        b.jokers = js.to_vec();
        b.count_deck(deck);
        b
    }

    fn arranged(&self, js: &[Joker], deck: &[Card]) -> Vec<Joker> {
        crate::advise::arranged_as_valued(self.board_with(js, deck), &self.run, deck).jokers
    }

    fn now_jokers(&self, arrange: bool) -> &[Joker] {
        if arrange {
            self.now_jokers_arranged.get_or_init(|| self.arranged(&self.base.jokers, &self.full_now))
        } else {
            &self.base.jokers
        }
    }

    /// Resolve `plan` against this session's run state: jokers, deck edits, notes, costs and
    /// arranged joker order. Does not run any blind or money simulations.
    pub fn prepare(&self, plan: &Plan) -> Result<PreparedPlan, String> {
        let run = self.run.as_ref();
        let data = self.data;
        let mut notes = Vec::new();

        // Jokers after the plan
        let owned: &[Joker] = &self.base.jokers;
        let from_owned_or_new = |key: &str, edition: Option<Edition>, used: &mut Vec<bool>| -> Result<Joker, String> {
            let mut j = match owned.iter().enumerate().find(|(i, j)| j.key == key && !used[*i]) {
                Some((i, j)) => {
                    used[i] = true;
                    j.clone()
                }
                // named again: a copy of the one you own, else a fresh one
                None => owned.iter().find(|j| j.key == key).cloned().map_or_else(|| Joker::made(key, data, run.hands_played).ok_or(format!("no joker {key}")), Ok)?,
            };
            if edition.is_some() {
                j.edition = edition;
            }
            Ok(j)
        };
        // the jokers the plan's sales copy into the row (a charged Invisible Joker's), each taking a slot
        let mut copies = 0i64;
        let jokers: Vec<Joker> = if let Some(list) = &plan.jokers {
            let mut used = vec![false; owned.len()];
            list.iter().map(|s| joker_key(s, data).and_then(|(k, e)| from_owned_or_new(&k, e, &mut used))).collect::<Result<_, _>>()?
        } else {
            let mut js = owned.to_vec();
            for s in &plan.sell {
                let (k, _) = joker_key(s, data)?;
                let i = js.iter().position(|j| j.key == k).ok_or_else(|| format!("you don't have {}", data.name(&k)))?;
                if run.jokers.iter().any(|sj| sj.key == k && sj.eternal) {
                    notes.push(format!("{} is eternal: the game won't let you sell it", data.name(&k)));
                }
                // (card.lua `Card:calculate_joker`, `selling_self`, on the row the plan's sales before
                // it leave: `Board::sale_copies`)
                let row = Board { jokers: js.clone(), ..self.base.clone() };
                if row.sale_copies(i) {
                    copies += 1;
                    notes.push(format!("not modelled: {} is charged, so selling it copies one of your other jokers into the row", data.name(&k)));
                }
                js.remove(i);
            }
            for s in &plan.add {
                let (k, e) = joker_key(s, data)?;
                let mut j = Joker::made(&k, data, run.hands_played).ok_or(format!("no joker {k}"))?;
                j.edition = e;
                js.push(j);
            }
            js
        };
        // The jokers the plan adds and takes away (by key; an owned one kept is neither): their hand
        // size, hands and discards change every round not yet started (`advise::apply_mods`)
        let (added, removed): (Vec<Joker>, Vec<Joker>) = {
            let mut left: Vec<&Joker> = jokers.iter().collect();
            let mut removed_refs = vec![];
            for o in owned {
                match left.iter().position(|j| j.key == o.key) {
                    Some(i) => {
                        left.remove(i);
                    }
                    None => removed_refs.push(o),
                }
            }
            // (a `--jokers` list that leaves out a charged Invisible Joker sells it, on your row as it is)
            if plan.jokers.is_some() {
                for (o, j) in owned.iter().enumerate() {
                    if removed_refs.iter().any(|r| std::ptr::eq(*r, j)) && self.base.sale_copies(o) {
                        copies += 1;
                        notes.push(format!("not modelled: {} is charged, so selling it copies one of your other jokers into the row", data.name(&j.key)));
                    }
                }
            }
            (left.into_iter().cloned().collect(), removed_refs.into_iter().cloned().collect())
        };
        // (the save's slots already count the Negatives you own, card.lua `Card:add_to_deck`: only the
        // plan's change in them moves the limit)
        let negatives = |js: &[Joker]| js.iter().filter(|j| j.edition == Some(Edition::Negative)).count() as i64;
        let slots = run.joker_slots + negatives(&jokers) - negatives(owned);
        if jokers.len() as i64 + copies > slots {
            notes.push(format!("{} jokers but only {slots} slots", jokers.len() as i64 + copies));
        }

        // Cards after the plan: changes land on the hand first, then the draw pile
        let mut hand = run.hand.clone();
        let mut pile = run.draw_pile.clone();
        // (a Stone card named with any rank and suit is one of yours)
        let same = |a: &Card, b: &Card| a.same_kind(&b.front_hidden());
        for (from, to) in &plan.set_cards {
            if let Some(c) = hand.iter_mut().find(|c| same(c, from)) {
                *c = to.front_hidden();
            } else if let Some(c) = pile.iter_mut().find(|c| same(c, from)) {
                *c = to.front_hidden();
            } else {
                return Err(format!("no card {} in your hand or draw pile", from.label()));
            }
        }
        for c in &plan.remove_cards {
            if let Some(i) = hand.iter().position(|x| same(x, c)) {
                hand.remove(i);
            } else if let Some(i) = pile.iter().position(|x| same(x, c)) {
                pile.remove(i);
            } else {
                return Err(format!("no card {} to remove", c.label()));
            }
        }
        pile.extend(plan.add_cards.iter().map(|c| c.front_hidden()));
        let full_after: Vec<Card> = hand.iter().chain(pile.iter()).chain(run.discard_pile.iter()).copied().collect();

        // Money: the jokers sold and bought (by key, as above), and the rentals of the board you'd hold.
        // Owned jokers are matched to the save's (their own counters, rental); one bought comes from
        // the shop when it's there, else fresh at its base price.
        let mut shop: Vec<&crate::save::JokerCard> = run.shop.as_ref().map(|s| s.jokers.iter().collect()).unwrap_or_default();
        let mut owned_left: Vec<&crate::save::JokerCard> = run.jokers.iter().collect();
        let sold: i64 = removed.iter().filter_map(|j| owned_left.iter().position(|sj| sj.key == j.key).map(|i| owned_left.remove(i).sell_value)).sum();
        let mut bought = 0;
        let mut rentals = 0usize;
        for j in &jokers {
            if let Some(i) = owned_left.iter().position(|sj| sj.key == j.key) {
                rentals += owned_left.remove(i).rental as usize;
            } else if let Some(i) = shop.iter().position(|sj| sj.key == j.key) {
                let sj = shop.remove(i);
                bought += sj.cost;
                rentals += sj.rental as usize;
            } else {
                bought += data.center(&j.key).map_or(0, |c| c.cost);
            }
        }

        // The jokers as you'd arrange them on their deck (`advise::arranged_as_valued`: as the
        // advice values every board, gap 26; in a blind too, gap 37), unless asked for as given
        // or face down (Amber Acorn's blind, `RunState::jokers_seen`)
        let arranged = run.jokers_seen() && !plan.as_listed;
        let plan_jokers = if arranged { self.arranged(&jokers, &full_after) } else { jokers };

        Ok(PreparedPlan { session_id: self.id, plan_jokers, added, removed, notes, hand, pile, full_after, sold, bought, rentals, arranged })
    }

    fn upcoming(&self) -> impl Iterator<Item = (usize, &BlindSlot)> {
        self.run.blinds.iter().filter(|bl| matches!(bl.state.as_str(), "Select" | "Upcoming" | "Current")).enumerate()
    }

    fn blind_label(&self, bl: &BlindSlot) -> (bool, String) {
        let current = bl.state == "Current" && self.run.blind_in_play().is_some();
        let name = if bl.slot == "Boss" { bl.name.clone() } else { format!("{} Blind", bl.slot) };
        let label = if current { format!("{name} (in progress)") } else { name };
        (current, label)
    }

    #[allow(clippy::too_many_arguments)]
    fn blind_odds_at(&self, js: &[Joker], hand: &[Card], pile: &[Card], full: &[Card], added: &[&Joker], removed: &[&Joker], i: usize, bl: &BlindSlot, sims: usize, seed: u64) -> BlindOdds {
        let run = self.run.as_ref();
        // the blind in play, its first cards dealt or not (DrawToHand): its blind was set
        // when it started, as advise's round in progress
        let (current, label) = self.blind_label(bl);
        let mut b = self.board_with(js, full);
        let start = if current {
            let cb = run.blind_in_play();
            b.deck_remaining = pile.len() as i64;
            // face-down cards drawn as you can tell them, anew each simulated round, as
            // advise's round in progress (`advise::face_down_drawn`)
            let order: Vec<usize> = (0..hand.len()).collect();
            // The Mark's rule as the cards were turned down: under the jokers you hold now
            let (hand, deck, hidden) = crate::advise::face_down_drawn(run, &self.base, hand, &order, pile, seed);
            RoundStart {
                hand,
                deck,
                hidden,
                changes: vec![],
                hand_size: run.round_hand_size(),
                hands: run.hands_left,
                discards: run.discards_left,
                scored: cb.map_or(0.0, |c| c.scored),
                target: cb.map_or(bl.target, |c| c.target),
                fresh: false,
                blind: bl.key.clone(),
                disabled: cb.is_some_and(|c| c.disabled),
                juggle: 0,
                short: 0,
                keep_jokers: false, keep_uses: false,
                pool: None,
                ordered: false,
                later: None,
            }
            // a hand short since its last draw waits for the draw after its next move
            .dealt()
        } else {
            let start = RoundStart {
                hand: vec![],
                deck: full.to_vec(),
                hand_size: run.hand_size,
                hands: run.round_hands,
                discards: run.round_discards,
                scored: 0.0,
                target: bl.target,
                fresh: true,
                blind: bl.key.clone(),
                disabled: false,
                // the next round played draws with the Juggle Tags held
                juggle: if i == 0 { run.round_start_tags() } else { 0 },
                hidden: None,
                changes: vec![],
                short: 0,
                keep_jokers: false, keep_uses: false,
                pool: None,
                ordered: false,
                // (a blind after the next one is reached after the ones before it)
                later: (i > 0).then(|| sim::Later { blinds: crate::advise::blinds_before(run, Some(&bl.slot)), first: 0 }),
            };
            // the plan's jokers; all of blind.lua Blind:set_blind, then the jokers',
            // come as it's set on the board, per round (sim::round_odds -> Board::at_blind_set_drawn)
            crate::advise::apply_mods(&start, added, removed)
        };
        let (p, st) = sim::round_odds(&b, &start, sims, seed);
        let bones = b.round_saves() > 0;
        BlindOdds {
            label,
            target: start.target,
            p_win: p,
            p_with_bones: bones.then_some(st.p_saved),
            reach: st.mean / start.target.max(1.0),
            round_money: st.money + st.hands_left * run.money_per_hand + st.discards_left * run.money_per_discard,
        }
    }

    fn next_ante_odds_for(&self, js: &[Joker], full: &[Card], added: &[&Joker], removed: &[&Joker], sims: usize, seed: u64) -> Option<BlindOdds> {
        let run = self.run.as_ref();
        // Next ante: its boss as the game draws it (any of the bosses allowed there, each
        // round one: `advise::next_boss_pool`), to see how far the board carries; its target and
        // reach a plain boss's (2× the base); none at the win ante, whose boss ends the run
        let pool = self.next_pool.as_ref()?.clone();
        let ante = run.ante + 1;
        let target = crate::save::blind_amount(ante, run.blind_scaling) * 2.0 * run.ante_scaling;
        let n = pool.len();
        let not = crate::advise::pool_unmodelled(&pool).map_or(String::new(), |u| format!("; {u}"));
        let b = self.board_with(js, full);
        let start = RoundStart { hand: vec![], deck: full.to_vec(), hand_size: run.hand_size, hands: run.round_hands, discards: run.round_discards, scored: 0.0, target, fresh: true, pool: Some(pool), later: Some(sim::Later { blinds: crate::advise::blinds_before(run, None), first: 0 }), ..Default::default() };
        let start = crate::advise::apply_mods(&start, added, removed);
        let (p, st) = sim::round_odds(&b, &start, sims, seed);
        Some(BlindOdds { label: format!("Ante {ante} boss (any of {n}; target and reach a plain one's{not})"), target, p_win: p, p_with_bones: None, reach: st.mean / target.max(1.0), round_money: st.money + st.hands_left * run.money_per_hand + st.discards_left * run.money_per_discard })
    }

    #[allow(clippy::too_many_arguments)]
    fn all_odds_for(&self, js: &[Joker], hand: &[Card], pile: &[Card], full: &[Card], added: &[&Joker], removed: &[&Joker], sims: usize, seed: u64) -> Vec<BlindOdds> {
        let mut out: Vec<BlindOdds> = self.upcoming().map(|(i, bl)| self.blind_odds_at(js, hand, pile, full, added, removed, i, bl, sims, seed)).collect();
        if let Some(next) = self.next_ante_odds_for(js, full, added, removed, sims, seed) {
            out.push(next);
        }
        out
    }

    /// Simulate only the first upcoming blind whose label equals `label` (matching `Outcome::plan`).
    pub fn plan_blind_odds(&self, p: &PreparedPlan, label: &str, sims: usize, seed: u64) -> Option<BlindOdds> {
        assert_eq!(self.id, p.session_id, "PreparedPlan used with a different whatif::Session");
        let (i, bl) = self.upcoming().find(|(_, bl)| self.blind_label(bl).1 == label)?;
        let added: Vec<&Joker> = p.added.iter().collect();
        let removed: Vec<&Joker> = p.removed.iter().collect();
        Some(self.blind_odds_at(&p.plan_jokers, &p.hand, &p.pile, &p.full_after, &added, &removed, i, bl, sims, seed))
    }

    fn plan_next_ante_odds(&self, p: &PreparedPlan, sims: usize, seed: u64) -> Option<BlindOdds> {
        let added: Vec<&Joker> = p.added.iter().collect();
        let removed: Vec<&Joker> = p.removed.iter().collect();
        self.next_ante_odds_for(&p.plan_jokers, &p.full_after, &added, &removed, sims, seed)
    }

    /// Simulate only the last entry `Outcome::plan` would contain (the next-ante boss if there is
    /// one, else the last upcoming blind).
    pub fn plan_last_odds(&self, p: &PreparedPlan, sims: usize, seed: u64) -> Option<BlindOdds> {
        assert_eq!(self.id, p.session_id, "PreparedPlan used with a different whatif::Session");
        if self.next_pool.is_some() {
            return self.plan_next_ante_odds(p, sims, seed);
        }
        let (i, bl) = self.upcoming().last()?;
        let added: Vec<&Joker> = p.added.iter().collect();
        let removed: Vec<&Joker> = p.removed.iter().collect();
        Some(self.blind_odds_at(&p.plan_jokers, &p.hand, &p.pile, &p.full_after, &added, &removed, i, bl, sims, seed))
    }

    #[allow(clippy::too_many_arguments)]
    fn plain_rounds_cash(&self, js: &[Joker], deck: &[Card], added: &[&Joker], removed: &[&Joker], rentals: usize, sims: usize, seed: u64) -> (Vec<Option<f64>>, f64) {
        let run = self.run.as_ref();
        // on this ante's plain blinds, the same rounds now and with the plan, without the current
        // blind's debuffs (a perished joker's stay: it scores and pays nothing), as
        // `advise::plain_rounds_of`
        let mut js = js.to_vec();
        for j in js.iter_mut() {
            j.debuff = run.jokers.iter().any(|sj| sj.key == j.key && sj.perishable == Some(0));
        }
        let n = sims.div_ceil(3).max(1);
        let starts: Vec<RoundStart> = crate::advise::plain_rounds(run, deck).iter().map(|s| crate::advise::apply_mods(s, added, removed)).collect();
        let b = self.board_with(&js, deck);
        let besides: f64 = js.iter().map(|j| crate::advise::payout_besides(j, &b, run, 0.0)).sum();
        (crate::advise::plain_round_cash(&b, &starts, n, seed, (run.money_per_hand, run.money_per_discard)), besides - rentals as f64 * 3.0)
    }

    /// Compute the plan's [`Money`] against the session's cached current-board plain rounds.
    pub fn plan_money(&self, p: &PreparedPlan, sims: usize, seed: u64) -> Money {
        assert_eq!(self.id, p.session_id, "PreparedPlan used with a different whatif::Session");
        let run = self.run.as_ref();
        let key = (p.arranged, sims, seed);
        let (now, now_besides) = if let Some(cached) = self.now_cash.lock().unwrap().get(&key) {
            cached.clone()
        } else {
            let now_js = self.now_jokers(p.arranged);
            let computed = self.plain_rounds_cash(now_js, &self.full_now, &[], &[], self.rentals_now, sims, seed);
            self.now_cash.lock().unwrap().insert(key, computed.clone());
            computed
        };
        let added: Vec<&Joker> = p.added.iter().collect();
        let removed: Vec<&Joker> = p.removed.iter().collect();
        let (after, after_besides) = self.plain_rounds_cash(&p.plan_jokers, &p.full_after, &added, &removed, p.rentals, sims, seed);
        // now: the mean over the rounds won; with the plan: that, and the difference on the rounds
        // both win (`value::money_difference`, the advice's own measure)
        let now_money = crate::advise::won_mean(&now);
        Money {
            dollars: run.dollars,
            dollars_after: run.dollars + (p.sold - p.bought) as f64,
            per_round: now_money + now_besides,
            per_round_after: now_money + crate::advise::money_difference(&after, &now) + after_besides,
            rent: self.rentals_now as f64 * 3.0,
            rent_after: p.rentals as f64 * 3.0,
        }
    }
}

pub fn run(run: &RunState, data: &GameData, plan: &Plan, sims: usize, seed: u64) -> Result<Outcome, String> {
    let run = &*run.fronts_hidden();
    let session = Session::new(run, data);
    let mut p = session.prepare(plan)?;
    let money = session.plan_money(&p, sims, seed);
    if money.dollars_after < 0.0 {
        p.notes.push(format!("the plan costs ${:.0} more than the ${:.0} you have", -money.dollars_after, run.dollars));
    }
    let now_js = session.now_jokers(p.arranged);
    let now = session.all_odds_for(now_js, &run.hand, &run.draw_pile, &session.full_now, &[], &[], sims, seed);
    let added: Vec<&Joker> = p.added.iter().collect();
    let removed: Vec<&Joker> = p.removed.iter().collect();
    let plan_odds = session.all_odds_for(&p.plan_jokers, &p.hand, &p.pile, &p.full_after, &added, &removed, sims, seed);
    Ok(Outcome {
        jokers: p.plan_jokers.iter().map(|j| format!("{}{}", data.name(&j.key), j.edition.map_or(String::new(), |e| format!(" ({e:?})").to_lowercase()))).collect(),
        notes: p.notes,
        now,
        plan: plan_odds,
        money,
        arranged: p.arranged,
    })
}

/// A board's chance at each round ahead with the rounds played one after another (docs/design.md
/// gap 28): each round from the board the one before ends with, its jokers as that round's hands
/// and discards and the round's end left them (`round_end`), with the jokers changed between
/// rounds as `legs` names them (the shops between: a joker kept carries its state, one bought
/// comes fresh, one sold or used up is gone). Every run plays every round, a round lost too (its
/// board played on): the chance at a round is over all runs, as `run`'s odds are, so a board no
/// round changes reads as `run` reads it, within the draws.
#[derive(Debug, Clone, Serialize)]
pub struct ChainedOdds {
    /// Each round in order (`chained_rounds`): its label, and the share of runs that beat it on
    /// score (Mr. Bones' save not counted, as `BlindOdds::p_win`)
    pub rounds: Vec<(String, f64)>,
    /// For each round, the share of runs that got through it and every round before it, a lost one
    /// Mr. Bones saves counted (he's gone after it): the run's own chance to be still alive then,
    /// where `rounds` also counts a boss beaten after a round that ended the run
    pub through: Vec<f64>,
    /// This ante's boss, as an index into `rounds`
    pub boss: usize,
    /// The next ante's boss (none at the win ante, whose boss ends the run)
    pub next_boss: Option<usize>,
}

/// One round `chained` plays: its label, its start from a fresh deal and whether it's a boss
pub struct ChainRound {
    pub label: String,
    pub start: RoundStart,
    pub boss: bool,
}

/// The rounds `chained` plays: this ante's blinds still to come, its boss last, then the next
/// ante's Small and Big Blind at their plain sizes and its boss (any of the bosses it can be,
/// `advise::next_boss_pool`, at a plain one's target, as `run`'s next ante; none at the win ante).
/// Only from a shop or a blind's select: a round in play has its own start (`run`).
pub fn chained_rounds(run: &RunState, data: &GameData) -> Result<Vec<ChainRound>, String> {
    let run = &*run.fronts_hidden();
    if run.blind_in_play().is_some() {
        return Err("a blind is in play: the chained rounds start from a shop or a blind's select".into());
    }
    let full: Vec<Card> = run.hand.iter().chain(run.draw_pile.iter()).chain(run.discard_pile.iter()).copied().collect();
    let fresh = |key: &str, target: f64, juggle: i64, pool: Option<std::sync::Arc<[(String, f64)]>>| RoundStart {
        hand: vec![],
        deck: full.clone(),
        hand_size: run.hand_size,
        hands: run.round_hands,
        discards: run.round_discards,
        scored: 0.0,
        target,
        fresh: true,
        blind: key.to_string(),
        disabled: false,
        juggle,
        hidden: None,
        changes: vec![],
        short: 0,
        keep_jokers: false, keep_uses: false,
        pool,
        ordered: false,
        // (each round starts from the board the one before leaves, its hands played counted)
        later: None,
    };
    let mut out = vec![];
    for bl in run.blinds_to_play() {
        let boss = bl.slot == "Boss";
        let label = if boss { bl.name.clone() } else { format!("{} Blind", bl.slot) };
        // the next round played draws with the Juggle Tags held (as `run`'s odds)
        let juggle = if out.is_empty() { run.round_start_tags() } else { 0 };
        out.push(ChainRound { label, start: fresh(&bl.key, bl.target, juggle, None), boss });
        if boss {
            break;
        }
    }
    let Some(pool) = crate::advise::next_boss_pool(run, data) else { return Ok(out) };
    let ante = run.ante + 1;
    let base = crate::save::blind_amount(ante, run.blind_scaling) * run.ante_scaling;
    for (key, slot, m) in [("bl_small", "Small", 1.0), ("bl_big", "Big", 1.5)] {
        out.push(ChainRound { label: format!("Ante {ante} {slot} Blind"), start: fresh(key, base * m, 0, None), boss: false });
    }
    out.push(ChainRound { label: format!("Ante {ante} boss (any of {}; target a plain one's)", pool.len()), start: fresh("", base * 2.0, 0, Some(pool)), boss: true });
    Ok(out)
}

/// The salts of a chained run's streams: a round's deal and its end's rolls (Gros Michel's), each
/// of its own so two boards' runs roll the same however their rounds went
const CHAIN_DEAL: u64 = 0x6368_6169_6e65_6431;
const CHAIN_END: u64 = 0x6368_6169_6e65_6e64;

/// `ChainedOdds` of the board `legs` name round by round (one list of jokers a round, as
/// `Plan::jokers` names them, for each of `chained_rounds`; more are ignored), on `run`'s deck,
/// hand levels and hand size, over `sims` runs. The first round's jokers come from your row as
/// `run` takes a list (yours keep their state; one named twice is a copy of yours; one you don't
/// hold comes fresh); each later round's from the board the round before left: a joker the list
/// before named too keeps what the rounds did to it (gone if a round used it up), a new one comes
/// fresh. Each round's hand size, hands and discards are yours with what the jokers it starts
/// with give against yours (`Joker::round_mods`: Turtle Bean's as it shrank, a perished joker's
/// none). Each round's jokers are arranged as the advice values a board outside a blind, the
/// order found once on the round's row before any round is played and kept on every run (gap 26).
/// The Pillar reads only the cards the save marks played this ante, not those the
/// simulated rounds before it played. Not modelled: what a round does to the deck (each round is
/// dealt from your deck as it is: Hiker's Chips, Midas Mask's Gold cards and Vampire's stripped
/// cards don't carry, Marble Joker's Stone cards do: `Board::added_cards`), what a shop does to a
/// joker between rounds (Campfire's growth on a sale, Flash Card's on a reroll), the jokers a
/// round makes (Riff-raff's: gone at the next round), a perishable joker that isn't yours (its
/// sticker), the round's money.
pub fn chained(run: &RunState, data: &GameData, legs: &[Vec<String>], sims: usize, seed: u64) -> Result<ChainedOdds, String> {
    let rounds = chained_rounds(run, data)?;
    if legs.len() < rounds.len() {
        return Err(format!("{} rounds ahead but jokers named for {}", rounds.len(), legs.len()));
    }
    let run = &*run.fronts_hidden();
    let base = Board::from_run(run, data);
    let full: Vec<Card> = run.hand.iter().chain(run.draw_pile.iter()).chain(run.discard_pile.iter()).copied().collect();
    let mut start_board = base.clone();
    start_board.count_deck(&full);
    let parsed: Vec<Vec<(String, Option<Edition>)>> = legs[..rounds.len()].iter().map(|l| l.iter().map(|s| joker_key(s, data)).collect::<Result<Vec<_>, _>>()).collect::<Result<_, _>>()?;
    let owned: Vec<(String, Option<Edition>)> = base.jokers.iter().map(|j| (j.key.clone(), j.edition)).collect();
    let mods = |js: &[Joker]| js.iter().map(Joker::round_mods).fold((0, 0, 0), |a, m| (a.0 + m.0, a.1 + m.1, a.2 + m.2));
    let yours = mods(&base.jokers);
    // your perishable jokers' rounds left, by place (`Joker::id`)
    let perish: Vec<(u32, i64)> = run.jokers.iter().enumerate().filter_map(|(i, sj)| sj.perishable.map(|t| (i as u32 + 1, t))).collect();
    let h_mod = data.center("j_turtle_bean").and_then(|c| c.config.get("extra")?.get("h_mod")?.as_f64()).unwrap_or(1.0);
    // each round's jokers as you'd arrange them (as the advice values every board outside a
    // blind: `advise::arranged_order_as_valued`, gap 26), found once a round on its row as the
    // chain starts it before any round is played (yours as you hold them, a new one fresh) and
    // kept on every simulated run: the n-th of a kind and edition at that kind's n-th place (one
    // a run used up leaves the rest as placed; matched by kind and edition alone, not stickers or
    // growth, which holds because this loop and the runs' build their rows the same way)
    let start_at = |js: &[Joker], k: usize| {
        let m = mods(js);
        let mut start = rounds[k].start.clone();
        start.hand_size = (start.hand_size + m.0 - yours.0).max(1);
        start.hands = (start.hands + m.1 - yours.1).max(1);
        start.discards = (start.discards + m.2 - yours.2).max(0);
        start
    };
    // The Mouth's deals of each round on that same row, as each run brings it there (`RowDeals`)
    let mut lock_deals: Vec<Option<RowDeals>> = Vec::with_capacity(rounds.len());
    let placed: Vec<Vec<(String, Option<Edition>)>> = {
        let mut js = start_board.jokers.clone();
        let mut prev = &owned;
        let mut out = Vec::with_capacity(rounds.len());
        for (k, next) in parsed.iter().enumerate() {
            js = swapped(std::mem::take(&mut js), prev, next, k == 0, data, start_board.hands_played);
            prev = next;
            let mut b = start_board.clone();
            b.jokers = js.clone();
            let order = crate::advise::arranged_order_as_valued(&b, run, &full);
            out.push(order.iter().map(|&i| (js[i].key.clone(), js[i].edition)).collect());
            // the next round swaps from the row as arranged, as the runs below do (`swapped` keeps
            // the first of a key, so the same copy is kept on both)
            let old = std::mem::take(&mut js);
            js = order.iter().map(|&i| old[i].clone()).collect();
            b.jokers = js.clone();
            b.round_resets = (0, 0, 0);
            lock_deals.push(sim::with_lock_deals(&b, &[start_at(&js, k)]).lock_deals.is_some().then(|| RowDeals { board: b, made: Default::default() }));
        }
        out
    };
    let arrange = |js: &mut Vec<Joker>, k: usize| {
        let mut taken = vec![false; placed[k].len()];
        let at: Vec<usize> = js
            .iter()
            .map(|j| match (0..placed[k].len()).find(|&p| !taken[p] && placed[k][p].0 == j.key && placed[k][p].1 == j.edition) {
                Some(p) => {
                    taken[p] = true;
                    p
                }
                None => usize::MAX,
            })
            .collect();
        let mut ix: Vec<usize> = (0..js.len()).collect();
        ix.sort_by_key(|&i| at[i]);
        let old = std::mem::take(js);
        let mut old: Vec<Option<Joker>> = old.into_iter().map(Some).collect();
        *js = ix.into_iter().filter_map(|i| old[i].take()).collect();
    };
    // (each round beaten on score, and the run alive after it)
    let runs: Vec<Vec<(bool, bool)>> = sim::over_runs(sims, |i| {
        let mut board = start_board.clone();
        let mut perish = perish.clone();
        let mut prev = &owned;
        let mut won = Vec::with_capacity(rounds.len());
        let mut alive = true;
        for (k, round) in rounds.iter().enumerate() {
            board.jokers = swapped(std::mem::take(&mut board.jokers), prev, &parsed[k], k == 0, data, board.hands_played);
            arrange(&mut board.jokers, k);
            prev = &parsed[k];
            let start = start_at(&board.jokers, k);
            board.lock_deals = lock_deals[k].as_ref().and_then(|d| d.of(&board.jokers, &start));
            // (the jokers' hand size, hands and discards are counted above from the row itself)
            board.round_resets = (0, 0, 0);
            // The Pillar reads the cards played this ante: those the simulated rounds before it
            // played are left out (the simulated player spends the cards it would debuff: gap
            // 15's parked card), the save's own still read (docs/design.md gap 28)
            board.played_ante.clear();
            let at = seed.wrapping_add(i as u64 * 7919).wrapping_add(k as u64 * 0x9e37_79b9);
            let mut rng = Rng::new(at ^ CHAIN_DEAL);
            board.draw_round_targets(&start.deck, &mut rng);
            let (r, end) = sim::play_round(&board, &start, &mut rng, &[]);
            alive &= r.won || r.saved;
            won.push((r.won, alive));
            board = end;
            round_end(&mut board, round.boss, &mut Rng::new(at ^ CHAIN_END), &mut perish, h_mod);
        }
        won
    });
    let n = runs.len().max(1) as f64;
    let at = |k: usize| runs.iter().filter(|r| r[k].0).count() as f64 / n;
    let through = (0..rounds.len()).map(|k| runs.iter().filter(|r| r[k].1).count() as f64 / n).collect();
    let boss = rounds.iter().position(|r| r.boss).ok_or("no boss ahead")?;
    let next_boss = rounds.iter().rposition(|r| r.boss).filter(|&k| k != boss);
    Ok(ChainedOdds { rounds: rounds.iter().enumerate().map(|(k, r)| (r.label.clone(), at(k))).collect(), through, boss, next_boss })
}

/// The Mouth's deals of one of `chained`'s rounds (`sim::LockDeals`), shared by the runs that bring
/// the same row there. They're scored on the row as the chain starts it (what the rounds before grew
/// is read as the hand made now scores against it, `sim` `lock_instead`), but for what that ratio
/// can't tell, which is the run's own: where a Loyalty Card stands in its cycle (one added later
/// counts from the hands played by then), what a Turtle Bean still gives, a joker perished or gone.
struct RowDeals {
    /// the board with that row
    board: Board,
    made: std::sync::Mutex<std::collections::HashMap<String, Option<std::sync::Arc<sim::LockDeals>>>>,
}

impl RowDeals {
    /// The deals for the row `js` a run starts the round with (`start`: its hand size, hands and
    /// discards for that row)
    fn of(&self, js: &[Joker], start: &RoundStart) -> Option<std::sync::Arc<sim::LockDeals>> {
        use std::fmt::Write;
        let mut left: Vec<Option<&Joker>> = self.board.jokers.iter().map(Some).collect();
        let mut key = String::new();
        let row: Vec<Joker> = js
            .iter()
            .map(|j| {
                let at = left.iter().position(|x| x.is_some_and(|x| x.key == j.key && x.edition == j.edition));
                let mut dealt = at.and_then(|i| left[i].take()).unwrap_or(j).clone();
                dealt.debuff = j.debuff;
                dealt.extra.h_size = j.extra.h_size;
                // (only its place in the cycle is read, so runs that took more hands share theirs)
                dealt.hands_played_at_create = j.hands_cycle().map_or(0.0, |n| j.hands_played_at_create.rem_euclid(n as f64));
                let _ = write!(key, "{at:?} {} {} {};", dealt.debuff, dealt.extra.h_size, dealt.hands_played_at_create);
                dealt
            })
            .collect();
        let mut made = self.made.lock().unwrap_or_else(|e| e.into_inner());
        made.entry(key).or_insert_with(|| sim::with_lock_deals(&Board { jokers: row, ..self.board.clone() }, std::slice::from_ref(start)).lock_deals.clone()).clone()
    }
}

/// The row a round starts with, from the row the round before ended with (`board`) as `next`
/// names it, `prev` having named the one before: a joker both name keeps its state (gone if the
/// round used it up: Ice Cream melted, Gros Michel eaten), one only `next` names comes fresh, or,
/// on the first round (`first`), as `run` takes a list: a copy of one you hold. A joker named
/// with an edition takes it. `hands_played`: the run's by then, where a fresh one starts to count
/// (`Joker::made`).
fn swapped(board: Vec<Joker>, prev: &[(String, Option<Edition>)], next: &[(String, Option<Edition>)], first: bool, data: &GameData, hands_played: i64) -> Vec<Joker> {
    let count = |l: &[(String, Option<Edition>)], k: &str| l.iter().filter(|x| x.0 == k).count();
    // (a copy is of your joker as it is, taken or not)
    let yours: Vec<Joker> = if first { board.clone() } else { vec![] };
    let mut left: Vec<Option<Joker>> = board.into_iter().map(Some).collect();
    let mut kept: Vec<(&str, usize)> = vec![];
    let mut out = Vec::with_capacity(next.len());
    for (k, e) in next {
        let used = match kept.iter_mut().find(|x| x.0 == k.as_str()) {
            Some(x) => &mut x.1,
            None => {
                kept.push((k.as_str(), 0));
                &mut kept.last_mut().expect("pushed").1
            }
        };
        let j = if *used < count(prev, k).min(count(next, k)) {
            *used += 1;
            match left.iter().position(|x| x.as_ref().is_some_and(|x| x.key == *k)) {
                Some(i) => left[i].take(),
                None => None,
            }
        } else if first {
            yours.iter().find(|x| x.key == *k).cloned().or_else(|| Joker::made(k, data, hands_played))
        } else {
            Joker::made(k, data, hands_played)
        };
        if let Some(mut j) = j {
            if e.is_some() {
                j.edition = *e;
            }
            out.push(j);
        }
    }
    out
}

/// What a round's end does to the jokers between rounds (state_events.lua `end_round`): card.lua
/// `Card:calculate_joker` in the `end_of_round` context, on each joker not debuffed (a copy's
/// does nothing to the joker it copies): Popcorn loses its `extra` Mult (eaten once it would reach
/// none), Turtle Bean its `h_mod` hand size (eaten likewise), Gros Michel and Cavendish are eaten
/// at 1 in their `odds` (`G.GAME.probabilities.normal` in it; Gros Michel's sets
/// `gros_michel_extinct`), Campfire's ×Mult back to ×1 after a boss, Invisible Joker a round nearer its
/// copy (`invis_rounds`); then `Card:calculate_perishable`:
/// a perishable joker's rounds count down, debuffed at none. The other round-end steps change the
/// money, not a round's score (Egg, Rocket, Gift Card, rent), or are drawn as the next round starts
/// (the round targets: `Board::draw_round_targets`; Hit the Road's reset: `Board::new_round`).
fn round_end(b: &mut Board, boss: bool, rng: &mut Rng, perish: &mut [(u32, i64)], h_mod: f64) {
    let p = b.probability;
    let mut gone = vec![];
    for (i, j) in b.jokers.iter_mut().enumerate().filter(|(_, j)| !j.debuff) {
        match j.key.as_str() {
            "j_popcorn" if j.mult - j.extra.n <= 0.0 => gone.push(i),
            "j_popcorn" => j.mult -= j.extra.n,
            "j_turtle_bean" if j.extra.h_size - h_mod <= 0.0 => gone.push(i),
            "j_turtle_bean" => j.extra.h_size -= h_mod,
            "j_gros_michel" | "j_cavendish" if j.extra.odds > 0.0 && rng.unit() < p / j.extra.odds => gone.push(i),
            "j_campfire" if boss && j.x_mult > 1.0 => j.x_mult = 1.0,
            "j_invisible" => j.invis_rounds += 1.0,
            _ => {}
        }
    }
    for &i in gone.iter().rev() {
        if b.jokers.remove(i).key == "j_gros_michel" && !b.pool_flags.iter().any(|f| f == "gros_michel_extinct") {
            b.pool_flags.push("gros_michel_extinct".into());
        }
    }
    for (id, left) in perish.iter_mut().filter(|x| x.1 > 0) {
        *left -= 1;
        if *left == 0 {
            for j in b.jokers.iter_mut().filter(|j| j.id == *id) {
                j.debuff = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joker(key: &str) -> Joker {
        Joker::from_key(key, GameData::bundled()).expect("a joker")
    }

    /// A shop at a round's end with the ante's three blinds ahead, a Juggle Tag held, no jokers
    fn tests_run() -> RunState {
        let mut r: RunState = serde_json::from_str(r#"{
            "seed": "T", "won": false, "game_version": "", "screen": "shop", "stake": 1, "deck": "Red Deck",
            "ante": 2, "win_ante": 8, "blind_scaling": 1, "ante_scaling": 1.0, "round": 4, "dollars": 30.0,
            "interest_amount": 1, "interest_cap": 25, "money_per_hand": 1.0, "base_reroll_cost": 5, "skips": 0, "hands_played": 0,
            "tarots_used": 0, "starting_deck_size": 52, "most_played_hand": "", "hands_left": 4, "discards_left": 3,
            "round_hands": 4, "round_discards": 3, "hand_size": 8, "joker_slots": 5, "consumable_slots": 2, "probability_normal": 1.0,
            "jokers": [], "consumables": [], "hand": [], "draw_pile": [], "discard_pile": [], "hand_levels": {},
            "blinds": [
                {"slot": "Small", "key": "bl_small", "name": "Small Blind", "state": "Upcoming", "target": 800.0, "reward": 3},
                {"slot": "Big", "key": "bl_big", "name": "Big Blind", "state": "Upcoming", "target": 1200.0, "reward": 4},
                {"slot": "Boss", "key": "bl_hook", "name": "The Hook", "state": "Upcoming", "target": 1600.0, "reward": 5}
            ],
            "current_blind": null, "shop": null, "open_pack": [], "vouchers": [], "tags": ["tag_juggle"],
            "round_targets": {"ancient_suit": null, "castle_suit": null, "idol": null, "mail_rank": null},
            "used_jokers": [], "pool_flags": [], "banned_keys": [],
            "shop_rates": {"joker": 20.0, "tarot": 4.0, "planet": 4.0, "spectral": 0.0, "playing_card": 0.0, "slots": 2},
            "snapshot": {"path": "x", "live": false, "age_secs": null, "caveats": []}
        }"#).unwrap();
        r.draw_pile = crate::bench::standard_deck();
        r
    }

    #[test]
    fn a_rounds_end_eats_and_shrinks_what_the_game_does() {
        let mut b = Board::empty();
        let mut camp = joker("j_campfire");
        camp.x_mult = 1.5;
        b.jokers = vec![joker("j_popcorn"), joker("j_turtle_bean"), camp, joker("j_green_joker")];
        b.jokers[3].id = 2;
        let mut perish = vec![(2, 1)];
        round_end(&mut b, false, &mut Rng::new(1), &mut perish, 1.0);
        // (card.lua end_of_round: Popcorn 20 → 16, Turtle Bean 5 → 4; Campfire kept off a boss)
        assert_eq!(b.jokers[0].mult, 16.0);
        assert_eq!(b.jokers[1].extra.h_size, 4.0);
        assert_eq!(b.jokers[1].round_mods().0, 4);
        assert_eq!(b.jokers[2].x_mult, 1.5);
        // a perishable's last round: debuffed (`Card:calculate_perishable`)
        assert!(b.jokers[3].debuff && perish[0].1 == 0);
        round_end(&mut b, true, &mut Rng::new(1), &mut perish, 1.0);
        assert_eq!(b.jokers[2].x_mult, 1.0, "Campfire back to ×1 after a boss");
        // Invisible Joker a round nearer its copy (card.lua `end_of_round`: `invis_rounds` + 1)
        let mut b = Board { joker_slots: 5, ..Board::empty() };
        b.jokers = vec![joker("j_invisible"), joker("j_joker")];
        assert_eq!(b.sale_copies_after(0), Some(2));
        round_end(&mut b, false, &mut Rng::new(1), &mut [], 1.0);
        assert!(b.sale_copies_after(0) == Some(1) && b.sale_frees_slot(0));
        round_end(&mut b, false, &mut Rng::new(1), &mut [], 1.0);
        assert!(b.sale_copies_after(0) == Some(0) && !b.sale_frees_slot(0));
        // Popcorn eaten once it would reach no Mult (20 → 16 → 12 → 8 → 4 → gone)
        let mut b = Board::empty();
        let mut pop = joker("j_popcorn");
        pop.mult = 4.0;
        b.jokers = vec![pop];
        round_end(&mut b, false, &mut Rng::new(1), &mut [], 1.0);
        assert!(b.jokers.is_empty());
        // Gros Michel eaten 1 in 6: about a sixth of rounds, and the pool flag set
        let eaten = (0..6000)
            .filter(|&s| {
                let mut b = Board::empty();
                b.probability = 1.0;
                b.jokers = vec![joker("j_gros_michel")];
                round_end(&mut b, false, &mut Rng::new(s), &mut [], 1.0);
                b.jokers.is_empty() && b.pool_flags.iter().any(|f| f == "gros_michel_extinct")
            })
            .count();
        assert!((850..1150).contains(&eaten), "{eaten}");
    }

    #[test]
    fn a_kept_joker_carries_its_state_and_a_bought_one_comes_fresh() {
        let data = GameData::bundled();
        let mut green = joker("j_green_joker");
        green.mult = 7.0;
        let n = |k: &str| (k.to_string(), None);
        // Green Joker kept (grown), Ice Cream named but used up last round: gone; Joker bought
        let row = swapped(vec![green], &[n("j_green_joker"), n("j_ice_cream")], &[n("j_green_joker"), n("j_ice_cream"), n("j_joker")], false, data, 0);
        let keys: Vec<&str> = row.iter().map(|j| j.key.as_str()).collect();
        assert_eq!(keys, ["j_green_joker", "j_joker"]);
        assert_eq!(row[0].mult, 7.0);
        // sold: gone; bought again later: fresh
        let row = swapped(row, &[n("j_green_joker"), n("j_joker")], &[n("j_joker")], false, data, 0);
        let row = swapped(row, &[n("j_joker")], &[n("j_joker"), n("j_green_joker")], false, data, 0);
        assert_eq!(row[1].mult, joker("j_green_joker").mult);
        // the first round names one twice: a copy of yours, as `run` takes a list (Ankh)
        let mut grown = row[1].clone();
        grown.mult = 5.0;
        let row = swapped(vec![grown], &[n("j_green_joker")], &[n("j_green_joker"), n("j_green_joker")], true, data, 0);
        assert_eq!(row.iter().map(|j| j.mult).collect::<Vec<_>>(), [5.0, 5.0]);
        // a new Loyalty Card counts from the run's hands played as it comes, not from the run's
        // start (at 17 its ×4 would be the next hand's), one you hold keeps its count
        for first in [false, true] {
            let row = swapped(vec![], &[], &[n("j_loyalty_card")], first, data, 17);
            assert_eq!(row[0].counter(17), Some(0.0), "first round: {first}");
            let row = swapped(row, &[n("j_loyalty_card")], &[n("j_loyalty_card")], first, data, 20);
            assert_eq!(row[0].counter(20), Some(3.0), "first round: {first}");
        }
    }

    /// A row The Mouth's round starts with after other rounds is read on deals made for it: a Loyalty
    /// Card added after some hands at its own count (the deals were made as if at the chain's start), a
    /// Turtle Bean at the size left, a joker perished or eaten as it is. Round by round as on deals made
    /// from that very board
    #[test]
    fn the_mouths_deals_are_made_for_the_row_a_run_brings_there() {
        let data = GameData::bundled();
        let with = |js: Vec<Joker>, hands_played: i64| Board { jokers: js, hands_played, joker_slots: 5, probability: 1.0, ..Board::empty() };
        let start = |js: &[Joker]| RoundStart {
            deck: crate::bench::standard_deck(),
            hand_size: 8 + js.iter().map(|j| j.round_mods().0).sum::<i64>(),
            hands: 4,
            discards: 2,
            target: 1500.0,
            fresh: true,
            blind: "bl_mouth".into(),
            ..Default::default()
        };
        let results = |b: &Board, s: &RoundStart| (0..60).map(|i| sim::play_round(b, s, &mut Rng::new(i), &[]).0.total).collect::<Vec<_>>();
        let (loyalty, mut bean, mut perished) = (|at| Joker::made("j_loyalty_card", data, at).unwrap(), joker("j_turtle_bean"), joker("j_duo"));
        bean.extra.h_size = 2.0;
        perished.debuff = true;
        // (the row as the chain starts it, as a run brings it at its 9th hand)
        for (made_at, row) in [
            (vec![joker("j_jolly"), loyalty(0)], vec![joker("j_jolly"), loyalty(9)]),
            (vec![joker("j_jolly"), loyalty(0)], vec![joker("j_jolly"), loyalty(7)]),
            (vec![joker("j_jolly"), joker("j_turtle_bean")], vec![joker("j_jolly"), bean]),
            (vec![joker("j_jolly"), joker("j_duo")], vec![joker("j_jolly"), perished]),
            (vec![joker("j_jolly"), joker("j_gros_michel")], vec![joker("j_jolly")]),
        ] {
            let deals = RowDeals { board: with(made_at, 0), made: Default::default() };
            let (at, s) = (with(row.clone(), 9), start(&row));
            let given = deals.of(&row, &s);
            assert!(given.is_some());
            let keys: Vec<_> = row.iter().map(|j| &j.key).collect();
            assert_eq!(results(&Board { lock_deals: given, ..at.clone() }, &s), results(&sim::with_lock_deals(&at, std::slice::from_ref(&s)), &s), "{keys:?}");
        }
        // (runs at the same place of the cycle share theirs)
        let deals = RowDeals { board: with(vec![loyalty(0)], 0), made: Default::default() };
        for at in [3, 9, 15, 4] {
            deals.of(&[loyalty(at)], &start(&[]));
        }
        assert_eq!(deals.made.lock().unwrap().len(), 2);
    }

    /// Getting through counts a round lost before (`ChainedOdds::through`) and the round Mr. Bones saves,
    /// once; a round's own chance counts neither
    #[test]
    fn through_every_round_counts_a_loss_before_and_one_save() {
        let data = GameData::bundled();
        let mut run = tests_run();
        // (sure blinds but for the Big one, missed by less than three quarters)
        for (b, target) in run.blinds.iter_mut().zip([1.0, 1e5, 1.0]) {
            b.target = target;
        }
        run.ante = 8;
        let rounds = chained_rounds(&run, data).unwrap().len();
        let odds = |row: &[&str]| chained(&run, data, &vec![row.iter().map(|s| s.to_string()).collect(); rounds], 40, 7).unwrap();
        let lost = odds(&["j_joker"]);
        assert_eq!((lost.rounds[2].1, &lost.through[..]), (1.0, &[1.0, 0.0, 0.0][..]));
        // one save, at a target a quarter of which most runs reach
        run.blinds[1].target = 1.0;
        let best = |target: f64, small: f64| {
            let mut r = run.clone();
            (r.blinds[0].target, r.blinds[1].target) = (small, target);
            chained(&r, data, &vec![vec!["j_mr_bones".to_string()]; rounds], 40, 7).unwrap()
        };
        // (a target no run beats in either round, a quarter of it within reach of most)
        let t = (1..60).map(|k| k as f64 * 50.0).find(|&t| best(t, t).rounds[..2].iter().all(|r| r.1 == 0.0)).unwrap();
        let saved = best(t, 1.0);
        assert!(saved.rounds[1].1 == 0.0 && saved.through[1] > 0.5 && saved.through[2] == saved.through[1], "target {t}: {saved:?}");
        let twice = best(t, t);
        assert!(twice.through[0] > 0.5 && twice.through[1] == 0.0, "he saves one round only: {twice:?}");
    }

    #[test]
    fn session_matches_whatif_run_bit_for_bit() {
        let data = GameData::bundled();
        let make_run = |ante: i64| -> RunState {
            let mut r = tests_run();
            r.ante = ante;
            r.jokers.push(crate::save::JokerCard {
                key: "j_cavendish".into(),
                name: "Cavendish".into(),
                edition: None,
                eternal: false,
                perishable: None,
                rental: true,
                debuff: false,
                sell_value: 2,
                cost: 4,
                ability: Default::default(),
                pending_tag_edition: None,
            });
            r
        };
        // a Stone card is one of yours under any rank and suit, and is given without them (gap 24)
        let mut stony = make_run(2);
        stony.draw_pile.push(Card::parse("2D:stone").unwrap());
        let session = Session::new(&stony, data);
        let of = |t: &str| Card::parse(t).unwrap();
        let prep = session.prepare(&Plan { remove_cards: vec![of("9H:stone")], ..Default::default() }).unwrap();
        assert_eq!(prep.pile.iter().filter(|c| c.is_stone()).count(), 0);
        let prep = session.prepare(&Plan { set_cards: vec![(of("7H"), of("7H:stone"))], add_cards: vec![of("KC:stone")], ..Default::default() }).unwrap();
        assert_eq!(prep.pile.iter().filter(|c| **c == Card::stone()).count(), 3);
        for ante in [2, 8] {
            let r = make_run(ante);
            let session = Session::new(&r, data);
            assert_eq!(session.blind_is_last("The Hook"), ante == 8);
            assert!(!session.blind_is_last("Small Blind"));
            for (idx, plan) in [
                Plan { jokers: Some(vec!["j_cavendish".into(), "j_joker".into()]), ..Default::default() },
                Plan { jokers: Some(vec!["j_cavendish".into(), "j_golden".into()]), as_listed: true, ..Default::default() },
                Plan { jokers: Some(vec!["j_juggler".into()]), ..Default::default() },
            ]
            .into_iter()
            .enumerate()
            {
                let full = run(&r, data, &plan, 30, 42).unwrap();
                let prep = session.prepare(&plan).unwrap();
                let boss = session.plan_blind_odds(&prep, "The Hook", 30, 42).unwrap();
                let want_boss = full.plan.iter().find(|b| b.label == "The Hook").unwrap();
                assert_eq!(boss.p_win.to_bits(), want_boss.p_win.to_bits());
                assert_eq!(boss.reach.to_bits(), want_boss.reach.to_bits());
                let last = session.plan_last_odds(&prep, 30, 42).unwrap();
                let want_last = full.plan.last().unwrap();
                assert_eq!(last.label, want_last.label);
                assert_eq!(last.p_win.to_bits(), want_last.p_win.to_bits());
                let money = session.plan_money(&prep, 30, 42);
                assert_eq!(money.per_round.to_bits(), full.money.per_round.to_bits());
                assert_eq!(money.per_round_after.to_bits(), full.money.per_round_after.to_bits());
                assert_eq!(money.rent.to_bits(), full.money.rent.to_bits());
                assert_eq!(money.rent_after.to_bits(), full.money.rent_after.to_bits());
                // Independent accounting assertions (not just self-comparison against `run`)
                assert_eq!(money.dollars, 30.0);
                assert_eq!(money.rent, 3.0);
                match idx {
                    0 => {
                        // kept rental Cavendish, bought Joker ($2 base cost)
                        assert_eq!(money.rent_after, 3.0);
                        assert_eq!(money.dollars_after, 28.0);
                    }
                    1 => {
                        // kept rental Cavendish, bought Golden Joker ($6 base cost)
                        assert_eq!(money.rent_after, 3.0);
                        assert_eq!(money.dollars_after, 24.0);
                    }
                    _ => {
                        // sold rental Cavendish (+$2), bought Juggler ($4 base cost)
                        assert_eq!(money.rent_after, 0.0);
                        assert_eq!(money.dollars_after, 28.0);
                    }
                }
            }
        }
    }

    #[test]
    #[should_panic(expected = "different whatif::Session")]
    fn prepared_plan_rejects_mismatched_session() {
        let data = GameData::bundled();
        let r: RunState = serde_json::from_str(r#"{
            "seed": "T", "won": false, "game_version": "", "screen": "shop", "stake": 1, "deck": "Red Deck",
            "ante": 2, "win_ante": 8, "blind_scaling": 1, "ante_scaling": 1.0, "round": 4, "dollars": 30.0,
            "interest_amount": 1, "interest_cap": 25, "money_per_hand": 1.0, "base_reroll_cost": 5, "skips": 0, "hands_played": 0,
            "tarots_used": 0, "starting_deck_size": 52, "most_played_hand": "", "hands_left": 4, "discards_left": 3,
            "round_hands": 4, "round_discards": 3, "hand_size": 8, "joker_slots": 5, "consumable_slots": 2, "probability_normal": 1.0,
            "jokers": [], "consumables": [], "hand": [], "draw_pile": [], "discard_pile": [], "hand_levels": {}, "blinds": [],
            "current_blind": null, "shop": null, "open_pack": [], "vouchers": [], "tags": [],
            "round_targets": {"ancient_suit": null, "castle_suit": null, "idol": null, "mail_rank": null},
            "used_jokers": [], "pool_flags": [], "banned_keys": [],
            "shop_rates": {"joker": 20.0, "tarot": 4.0, "planet": 4.0, "spectral": 0.0, "playing_card": 0.0, "slots": 2},
            "snapshot": {"path": "x", "live": false, "age_secs": null, "caveats": []}
        }"#).unwrap();
        let s1 = Session::new(&r, data);
        let s2 = Session::new(&r, data);
        let p = s1.prepare(&Plan::default()).unwrap();
        let _ = s2.plan_money(&p, 10, 42);
    }
}
