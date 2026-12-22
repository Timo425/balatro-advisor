//! The advice: what each joker is worth, the best order, which shop joker helps,
//! and which jokers would rescue the run.
//!
//! Everything is measured on the same simulated deals (common random numbers), so the
//! differences between boards are much steadier than the raw numbers.

use std::time::Instant;

use serde::Serialize;

use crate::data::{GameData, RARITY_NAMES};
use crate::engine::{Board, Joker, Kind, RunEvent};
use crate::model::Card;
use crate::gold::GoldReport;
use crate::model::Edition;
use crate::save::RunState;
use crate::sim::{self, RoundStart, Stats};

mod compare;
/// Values within this share of each other are ties (`compare::EQUAL`)
pub use compare::EQUAL as TIE_MARGIN;
mod play;
mod value;
pub(crate) use value::{money_difference, payout_besides, won_mean};
use value::{Gain, Kept, Owned, Scores, Shops, Start, money_card_pays, money_value_walks, money_value_with};
pub use value::{HeldMoney, Pays};

#[derive(Debug, Clone)]
pub struct Options {
    /// Round simulations per board for the blind odds.
    pub sims: usize,
    /// Fewer simulations for the first pass over every possible joker.
    pub screen_sims: usize,
    /// Fresh deals for the "typical best hand" number.
    pub hand_samples: usize,
    pub seed: u64,
    /// How many rescue candidates to report.
    pub rescue_top: usize,
    /// In a blind, only what a play decision needs: skips the joker pool (dig list),
    /// the style outlook and tarots you don't hold. For bots.
    pub quick: bool,
    /// Best play also plays every move it considered for `compare::MAX` rounds of its own
    /// (`PlayAdvice::reference`): what the search's pick is measured against. Slow; for tests.
    pub reference: bool,
    /// Best play also judges these moves ("action p,q,r [use first]", by positions in your hand
    /// as the game orders it) against its pick (with `judge_chain`, against the first one named),
    /// on `judge_rounds` rounds where the oracle
    /// (`sim::set_oracle`, `JUDGE_ROLLOUTS`) makes the policy's decisions that aren't a win on
    /// the table (with a face-down card in hand, a win in every draw of it): `PlayAdvice::judged`. Independent of the search and of those decisions, not of
    /// the valuation, the engine, the finish or consumable use (D12). Very slow; for tests.
    pub judge: Vec<String>,
    pub judge_rounds: usize,
    /// With `judge`: each judged round, once won, played on through this ante's blinds still
    /// ahead from the board it ends on (`value::Ahead::through`: its jokers as the round left
    /// them, the cards it played marked for The Pillar), on this many chained runs per round,
    /// paired across the moves; each move judged against the first one named, not the pick
    /// (`PlayAdvice::judged`). 0: judged by the round's goals (`sim::RoundGoals::value`)
    pub judge_chain: usize,
    /// Steps done, and a stop to ask for (`progress`): the live page stops an analysis when the
    /// game writes a newer state
    pub progress: Option<crate::progress::Progress>,
    /// In a shop or an open pack, where the first ranking goes (`FirstSink`), while the analysis
    /// works out the rest (and, with a deadline, a blind select's answer so far); `None`: no
    /// first ranking is made
    pub first: Option<FirstSink>,
}

/// Takes a shop's first ranking (`Options::first`), for the live page: the analysis so far with
/// the options whose numbers are final once the joker pool is screened (the jokers, planets and
/// vouchers on offer, your jokers' sales, leaving, a pack's joker and planet picks and its skip),
/// ranked among themselves by the shop ranking's rule, and `Analysis::pending` naming the rest
/// (the reroll, packs, tarots and a pack's playing cards, which read every pool joker's By Ante 8
/// value, every tarot's and every planet's, worked out after it). Each option in it has the
/// numbers the finished analysis gives it (`tests/replay.rs` checks that on every fixture); the
/// order and the ties are among the options it holds. Not made when you hold more than the
/// planet-level cap (what money past it buys reads the same values). With a deadline
/// (`progress`), a blind select hands it its answer so far too: the blinds' chances once base
/// odds are in (what isn't made yet named in `pending`, skip-or-play and the boss reroll among
/// it), then the full answer but for the outlook; the deadline's answer is the last one held.
#[derive(Clone)]
pub struct FirstSink(pub std::sync::Arc<dyn Fn(Analysis) + Send + Sync>);

impl std::fmt::Debug for FirstSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FirstSink")
    }
}

impl Default for Options {
    fn default() -> Self {
        Options { sims: 300, screen_sims: 60, hand_samples: 300, seed: 42, rescue_top: 12, quick: false, reference: false, judge: vec![], judge_rounds: 400, judge_chain: 0, progress: None, first: None }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Round {
    pub label: String,
    pub blind: String,
    pub target: f64,
    /// Chance to beat it with the current jokers (heuristic play/discard policy).
    pub p_win: f64,
    pub total: Stats,
    pub in_progress: bool,
    /// The next ante's boss, any of those the game can draw there (its target and reach a plain
    /// boss's, 2× the base): "how far does this board carry".
    pub horizon: bool,
    /// Mean round total as a share of the target.
    pub reach: f64,
    /// Boss effects this simulation does not model.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unmodelled: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct JokerReport {
    /// No Gold sticker on it yet (shown, never weighed)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub missing_gold: bool,
    pub key: String,
    pub name: String,
    pub rarity: String,
    pub edition: Option<Edition>,
    pub roles: Vec<&'static str>,
    /// Typical best hand drops by this share when the joker is removed (0.25 = 25%).
    pub score_share: f64,
    /// Change in the chance to beat each round if the joker were sold.
    pub p_win_if_removed: Vec<f64>,
    pub eternal: bool,
    /// Rounds left if perishable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perishable: Option<i64>,
    pub rental: bool,
    pub debuff: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The game's own text for it, from the local install, with its current values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderAdvice {
    /// Joker names left to right.
    pub order: Vec<String>,
    /// Typical best hand gain vs the current order (0.1 = +10%).
    pub gain: f64,
    pub is_current: bool,
    /// The gain is the order's with the jokers left where they rest, no copy joker (Blueprint,
    /// Brainstorm) moved before each hand: moved for each hand, the two orders score within
    /// `ORDER_GAIN` (0.5%) of each other (gap 37). What a player who doesn't move it per hand
    /// gains.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub as_they_rest: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub key: String,
    pub name: String,
    pub rarity: String,
    pub cost: i64,
    pub edition: Option<Edition>,
    /// `add`, or `replace <name>` when slots are full.
    pub action: String,
    pub p_win: Vec<f64>,
    pub p_win_delta: Vec<f64>,
    /// Per round: mean round total as a share of the target (useful where the win
    /// chance is ~0, e.g. the next ante), and the change from adding this joker.
    pub reach: Vec<f64>,
    pub reach_delta: Vec<f64>,
    /// Typical best hand change (0.3 = +30%).
    pub score_gain: f64,
    pub missing_gold: bool,
    /// 1 Common, 2 Uncommon, 3 Rare.
    pub rarity_n: u8,
    /// Odds from the full number of simulations (the top of the ranking) rather than the quick screen.
    pub precise: bool,
    /// The simulations its odds come from (each round's count: `spec_rounds`)
    #[serde(skip)]
    pub sims: usize,
    /// Those simulated rounds, for each round of `p_win` (`sim::Stats::rounds`)
    #[serde(skip)]
    pub rounds: Vec<Option<SampledRounds>>,
    /// Its chance at this ante's blinds before its hardest round and their rounds (`Ctx::before`;
    /// on the full count only: the shop's offers, `evaluate_candidate`'s full pass)
    #[serde(skip)]
    pub before: Vec<(f64, Option<SampledRounds>)>,
    /// Chance a given shop shows it (all card slots, before rerolls).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_shop: Option<f64>,
    pub roles: Vec<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// For jokers that grow or fade: their value one ante from now, under a stated assumption.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub growth: Option<Growth>,
    /// How much stronger it makes your board by Ante 8 (best-hand score ratio, both boards
    /// projected: growers grown, faders faded, perishables gone). An estimate.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_mult: Option<f64>,
    /// An eternal joker on offer's By Ante 8 before its slot held for good is charged
    /// (`LongRun::slot_held`): what a pair holding it reads (`pair_held`)
    #[serde(skip)]
    pub long_held: Option<f64>,
    /// The joker it replaces when slots are full: its place in your joker row (the save's
    /// order, which is the game's)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_index: Option<usize>,
    /// Jokers whose sale is as good as `sell_index`'s, as far as the race between the swaps
    /// can tell (`evaluate_candidate`): ties, never ranked by noise
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sell_tied: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Growth {
    /// e.g. "+6 Mult after 1 ante (2 skipped packs)"
    pub assumption: String,
    /// Next-ante reach at the grown size (compare with `reach` at today's size).
    pub reach: f64,
    pub fades: bool,
}

/// One judged move in `PlayAdvice::judged`: the move, its value against the yardstick with its
/// standard error, and the share of paired rounds whose boards marked different cards
pub type JudgedMove = (String, Option<(f64, f64)>, Option<f64>);

#[derive(Debug, Clone, Serialize)]
pub struct PlayAdvice {
    /// Hands left over when it wins, and money earned during the round, on average
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spare_hands: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round_money: Option<f64>,
    /// "play" or "discard"
    pub action: String,
    pub cards: Vec<String>,
    /// Your hand left to right as it should sit (the cards to play first, in order, then the
    /// cards kept), when the hand as it sits scores less: the game plays and holds cards in
    /// the order they sit (the engine arranges them: `engine::score`). Empty: as it sits
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrange: Vec<String>,
    /// The same cards as their places in your hand now (0 = leftmost), for bots
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrange_indices: Vec<usize>,
    /// Your jokers left to right as they should sit for this play (their names), when your row
    /// as it sits scores it less: a copy joker set beside what it copies for this hand, or your
    /// jokers as you'd arrange them (`engine::score`'s order for the hand, gap 37). Empty: as
    /// they sit
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub jokers: Vec<String>,
    /// The same jokers as their places in your row (0 = leftmost) as it sits for the play: after
    /// the move's sale (`sell_first`), your row without the joker sold (a consumable used first,
    /// `use_first`, adds or removes no joker in a blind: `sim::Use`; a joker the analysis's row
    /// doesn't hold would go at its right end); for bots
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub joker_indices: Vec<usize>,
    /// Cards in the play that don't score, sent along to dig (a free discard)
    pub dig: usize,
    /// The same cards as positions in your hand (0 = leftmost), for bots
    pub indices: Vec<usize>,
    pub hand: String,
    pub score: f64,
    /// Chance to win the round making this move first, then playing on (look-ahead).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p_win: Option<f64>,
    /// A joker to sell before the move (`PlayOption::sell_first`), its place in your joker row
    /// (the save's order, which is the game's) and its key, for bots
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_first: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_key: Option<String>,
    /// A consumable to use before the move (its effect is in the win chance).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_first: Option<String>,
    /// The cards in your hand it goes on (`PlayOption::use_targets`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_targets: Option<Targets>,
    /// After a discard: the hand you most often go on to play (see `PlayOption::then`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<(String, f64, f64)>,
    /// How many other moves are as good, as far as the simulation can tell
    #[serde(skip_serializing_if = "is_zero_usize")]
    pub ties: usize,
    /// Cards worth drawing this round: (card, the consumable you hold that would be worth more
    /// on it, how much more by Ante 8, as a share of your run)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub worth_drawing: Vec<(String, String, f64)>,
    /// What the round leaves the jokers in `grows` (see `PlayOption::grown`)
    #[serde(skip_serializing_if = "is_zero_f64")]
    pub grown: f64,
    /// What the consumables used in the round leave your deck (see `PlayOption::deck_left`)
    #[serde(skip_serializing_if = "is_zero_f64")]
    pub deck_left: f64,
    /// The jokers whose numbers a round leaves them with count in its value (`PlayOption::grown`):
    /// (name, what one more Mult, ×Mult and Chip adds by Ante 8 and to the chance of getting
    /// through this ante's blinds still ahead, as a share of your run)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub grows: Vec<(String, [f64; 3])>,
    /// Whether a goal counted what it does in this ante's blinds still ahead (`value::Ahead`):
    /// a joker's share, a Blue Seal's planet, a dollar or a card worth drawing (for the note)
    #[serde(skip)]
    pub counts_ahead: bool,
    /// With `Options::reference`: every move considered ("action cards [use first]") and its
    /// value on `compare::MAX` rounds the search didn't use, and how it left the search's race
    /// (`compare::Race::left`), best first
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub reference: Vec<(String, f64, String)>,
    /// With `Options::reference`: how far the pick is below the reference's best (as a share
    /// of the best's value) and the standard error of that, both on another `compare::MAX`
    /// rounds (the best is chosen on the first block, so its luck there doesn't count)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_gap: Option<(f64, f64)>,
    /// With `Options::judge`: each judged move, and how much more it's worth than the pick
    /// (with `Options::judge_chain`, than the first move named, itself 0 ± 0) (a
    /// share of the pick's value; negative: worth less) with the standard error, the rounds
    /// after it played as `Options::judge` says; `None` when it can't be judged: not a move the
    /// game allows, not in your hand, a consumable used first and no single move considered
    /// matching it, or `judge_rounds` 0
    /// Third: with `Options::judge_chain`, of the paired rounds both moves won, the share whose
    /// boards marked different cards played this ante (what The Pillar debuffs ahead): where
    /// it's none, the verdict can't speak to their cost
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub judged: Vec<JudgedMove>,
    /// Planets from Blue Seals held at the end, on average (counted in the ranking)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planets: Option<f64>,
    /// A play holding a card each simulated round deals anew (a face-down card, one a consumable
    /// used first changed, or Cryptid's copy of one): `hand` is the hands it makes over what the
    /// card could be (likeliest first), `score` its lowest and `score_range` lowest to highest; with no round
    /// simulated (Best play's fallback), a play keeping one held: `score` its lowest over them
    /// and `score_range` where that moves
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub blind: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_range: Option<(f64, f64)>,
    /// The other first moves simulated, best first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<PlayOption>,
    /// A tip about how to play the round
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tip: Option<String>,
    /// The search ended at the analysis' deadline (`Options::progress`): what it says ("stopped
    /// at the time limit after N rounds: the best so far, not decided")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayOption {
    /// Hands left over on average when it wins ($ each at cash out)
    pub spare_hands: f64,
    /// Money earned during the round on average (Mail-In discards, Gold Seals, Lucky cards)
    pub round_money: f64,
    pub action: String,
    pub cards: Vec<String>,
    /// Your hand left to right as it should sit (the cards to play first, in order, then the
    /// cards kept), when the hand as it sits scores less: the game plays and holds cards in
    /// the order they sit (the engine arranges them: `engine::score`). Empty: as it sits
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrange: Vec<String>,
    /// The same cards as their places in your hand now (0 = leftmost), for bots
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub arrange_indices: Vec<usize>,
    /// Your jokers left to right as they should sit for this play (their names), when your row
    /// as it sits scores it less: a copy joker set beside what it copies for this hand, or your
    /// jokers as you'd arrange them (`engine::score`'s order for the hand, gap 37). Empty: as
    /// they sit
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub jokers: Vec<String>,
    /// The same jokers as their places in your row (0 = leftmost) as it sits for the play: after
    /// the move's sale (`sell_first`), your row without the joker sold (a consumable used first,
    /// `use_first`, adds or removes no joker in a blind: `sim::Use`; a joker the analysis's row
    /// doesn't hold would go at its right end); for bots
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub joker_indices: Vec<usize>,
    pub indices: Vec<usize>,
    /// Cards in the play that don't score, sent along to dig (a free discard)
    pub dig: usize,
    pub hand: String,
    pub score: f64,
    /// What the play surely scores (`engine::Outcome::sure`: The Hook taking the cards that cost
    /// most); `score` otherwise
    #[serde(skip)]
    pub sure: f64,
    pub p_win: f64,
    pub mean_total: f64,
    /// A joker to sell before the move, by name: under Verdant Leaf, whose debuffs a sale lifts
    /// (`play.rs` `leaf_sales`); its place in your joker row (the save's order, which is the
    /// game's) and its key, for bots. Before a consumable used first, if both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_first: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_key: Option<String>,
    /// A consumable to use before the move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_first: Option<String>,
    /// The cards in your hand it goes on, when it goes on cards you pick: the ones its value was
    /// worked out on (`TarotValue::targets`, the same use), before the move; the move's own cards
    /// are the hand it leaves
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_targets: Option<Targets>,
    /// Planets from Blue Seals held at the end, on average (counted in the ranking)
    pub planets: f64,
    /// What the round's hands and discards leave the jokers a round changes (`PlayAdvice::grows`),
    /// in the unit a won round is 1 in, on average over every round played (a lost round counts
    /// nothing: counted in the ranking, `sim::RoundGoals::value`)
    #[serde(skip_serializing_if = "is_zero_f64")]
    pub grown: f64,
    /// What the held consumables used in the round leave your deck worth by Ante 8 beside keeping
    /// them for a later hand (`sim::Use::long`), in `grown`'s unit (counted in the ranking)
    #[serde(skip_serializing_if = "is_zero_f64")]
    pub deck_left: f64,
    /// As good as the best move, as far as the simulation can tell
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tie: bool,
    /// A play holding a card each simulated round deals anew (a face-down card, one a consumable
    /// used first changed, or Cryptid's copy of one: `play.rs` `drawn`): `hand` is the hands it
    /// makes over what the card could be (likeliest first, `play.rs` `SHOWN_DRAWS` draws),
    /// `score` and `sure` its lowest
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub blind: bool,
    /// Its lowest to highest score over those draws
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_range: Option<(f64, f64)>,
    /// After a discard: the hand you most often go on to play, its average score, and the
    /// share of simulated rounds it's played in
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<(String, f64, f64)>,
}

/// The steps a move takes before it, as a pick's label names them (`[...]` in "play 0,1
/// [...]": the history check, the judge, overrides): a joker sold ("sell Egg"), then a
/// consumable used; empty for none
pub fn first_steps(sell: Option<&str>, use_first: Option<&str>) -> String {
    match (sell, use_first) {
        (Some(s), Some(u)) => format!("sell {s}, {u}"),
        (Some(s), None) => format!("sell {s}"),
        (None, u) => u.unwrap_or_default().to_string(),
    }
}

impl PlayOption {
    /// `first_steps` of this move
    pub fn first_steps(&self) -> String {
        first_steps(self.sell_first.as_deref(), self.use_first.as_deref())
    }
}

impl PlayAdvice {
    /// `first_steps` of the pick
    pub fn first_steps(&self) -> String {
        first_steps(self.sell_first.as_deref(), self.use_first.as_deref())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub schema_version: u32,
    pub deck: String,
    pub stake: u8,
    pub ante: i64,
    pub screen: String,
    pub dollars: f64,
    pub joker_slots: i64,
    pub rounds: Vec<Round>,
    pub typical_hand: Stats,
    /// Which hands the board ends up playing, best hand per fresh deal.
    pub hand_mix: Vec<HandShare>,
    pub jokers: Vec<JokerReport>,
    pub order: Option<OrderAdvice>,
    pub shop: Vec<Candidate>,
    pub rescue: Vec<Candidate>,
    pub blinds: Vec<BlindView>,
    /// Planets, packs and rerolls, valued against `options_round`.
    pub options: Vec<ShopOption>,
    pub options_round: usize,
    /// The ranking's noise: when an option is clear of another (`ShopOption::rank`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shop_tie: Option<ShopTie>,
    /// Every tarot, valued for this run (the dig list's Tarots tab).
    pub tarots: Vec<TarotValue>,
    /// What the "by Ante 8" numbers assume.
    pub long_assumptions: String,
    pub outlook: Option<Outlook>,
    /// Style groups (name → joker keys), for tagging jokers in the page.
    pub style_groups: Vec<(String, Vec<String>)>,
    /// Every joker the shop can still offer. The top ones carry full-precision odds,
    /// the rest screening-quality ones (fewer simulations).
    pub pool: Vec<Candidate>,
    pub shop_odds: ShopOdds,
    pub best_play: Option<PlayAdvice>,
    pub gold: Option<GoldSummary>,
    pub caveats: Vec<String>,
    pub heuristics: Vec<&'static str>,
    pub save_age_secs: Option<u64>,
    /// Read from the live mod rather than the checkpoint save.
    pub live: bool,
    /// Known orderings that help right now ("use X before Y"), each with its gain.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub order_tips: Vec<String>,
    /// In a shop's first ranking (`FirstSink`) only: the options not in it yet, by their labels
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pending: Vec<String>,
    pub elapsed_ms: u128,
    /// The simulated decisions it counted (`progress::Progress::work`): the unit of a work
    /// budget (`progress::Progress::with_budget`). None when it had no `Options::progress`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<u64>,
    /// Each step's time (ms, in order; the steps `BAV_TIMING` prints): what the live page logs
    pub steps_ms: Vec<(String, u128)>,
    /// The analysis met its deadline (`Options::progress`, `progress::Progress::with_deadline`):
    /// what stopped there and what ran on past it. None with no deadline, or one not reached
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_limit: Option<TimeLimit>,
}

/// An analysis' answer by its deadline or work budget (`Analysis::time_limit`): the best it had
/// when time was up, never a finding that the rest is worse
#[derive(Debug, Clone, Serialize)]
pub struct TimeLimit {
    /// The deadline, seconds after the analysis started (0 with a work budget)
    pub secs: f64,
    /// The work budget, in simulated decisions (`progress::Progress::with_budget`), in place of
    /// a deadline
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget: Option<u64>,
    /// How long it took in all
    pub took_secs: f64,
    /// A shop's or an open pack's first ranking answered in place of the full analysis: the
    /// options in `Analysis::pending` weren't valued, nor the dig list and the outlook
    pub first_ranking: bool,
    /// An answer held earlier answered in place of the full analysis: a shop's or pack's first
    /// ranking, or a blind select's answer so far (what `Analysis::pending` names wasn't valued,
    /// nor the outlook)
    pub held: bool,
    /// What stopped at the deadline, with what it kept ("Best play: stopped at the time limit
    /// after 64 rounds, the leader so far, …")
    pub stopped: Vec<String>,
    /// The steps that can't stop yet and ran on past the deadline, each with how long past it
    /// (ms)
    pub ran_past: Vec<(String, u128)>,
    /// One line for the owner: what this answer is
    pub note: String,
}

impl TimeLimit {
    /// What `p`'s deadline did to `a` (`held`: `a` is an answer held earlier, answered in its
    /// place: a first ranking, a blind select's answer so far), None when it wasn't reached
    /// With a work budget, `deadline` is ignored: it says nothing of time
    fn of(p: &crate::progress::Progress, deadline: std::time::Duration, a: &Analysis, held: bool) -> Option<TimeLimit> {
        let budget = p.budget();
        let blind_select = a.screen == format!("{:?}", crate::save::Screen::BlindSelect);
        let first_ranking = held && !blind_select;
        let took = p.elapsed();
        // (a first ranking rests only on what was done before it was held; the same race cut
        // many times, once per hand or per round, said once with its count)
        let notes = if held { p.notes_before_hold() } else { p.notes() };
        let mut stopped: Vec<String> = vec![];
        let mut counts: Vec<usize> = vec![];
        for n in notes {
            match stopped.iter().position(|x| *x == n) {
                Some(i) => counts[i] += 1,
                None => {
                    stopped.push(n);
                    counts.push(1);
                }
            }
        }
        let mut stopped: Vec<String> = stopped.into_iter().zip(counts).map(|(n, c)| if c > 1 { format!("{n} ×{c}") } else { n }).collect();
        // (with a budget, in a fixed order: the threads note in the order the load gives them)
        if budget.is_some() {
            stopped.sort();
        }
        let limit = deadline.as_millis();
        let mut end = 0u128;
        let mut ran_past = vec![];
        // (a held answer's steps are those before it: what ran after it was thrown away; a
        // budget isn't a time to run past)
        for (what, ms) in a.steps_ms.iter().filter(|_| budget.is_none()) {
            let start = end;
            end += ms;
            if end > limit && *ms > 0 {
                ran_past.push((what.clone(), end - start.max(limit)));
            }
        }
        // (nothing to say when nothing stopped and it was in time, or "let it finish" lifted the
        // deadline first: `Progress::lift_deadline`; within a second of it counts as in time,
        // what a race's last batch takes to land: the text gives whole seconds)
        let past: u128 = ran_past.iter().map(|r: &(String, u128)| r.1).sum();
        if past < 1000 {
            ran_past.clear();
        }
        // (a budget run past is said too: its count is the same everywhere, `Analysis::work`)
        let in_limit = match budget {
            Some(b) => a.work.unwrap_or(0) <= b,
            None => took <= deadline + std::time::Duration::from_secs(1) || p.deadline().is_none(),
        };
        if !held && stopped.is_empty() && in_limit {
            return None;
        }
        let secs = if budget.is_some() { 0.0 } else { deadline.as_secs_f64() };
        let at = match budget {
            Some(b) => format!("the work budget of {b} simulated decisions"),
            None => format!("the {secs:.0} s time limit"),
        };
        let mut note = if held && blind_select {
            format!(
                "Answered at {at} with the blind select as far as it got: what it shows is final{}{}",
                if stopped.is_empty() { "" } else { " but for the choices cut at the limit before it" },
                if a.pending.is_empty() { String::new() } else { format!("; not valued: {}", a.pending.join(", ")) }
            )
        } else if first_ranking {
            format!(
                "Answered at {at} with the first ranking: its options {}{}; leaving isn't weighed against what wasn't valued",
                if stopped.is_empty() { "are final" } else { "are final but for the choices cut at the limit before it" },
                if a.pending.is_empty() { String::new() } else { format!("; not valued: {}", a.pending.join(", ")) }
            )
        } else if !stopped.is_empty() {
            format!("Answered at {at}: the best so far where it was still deciding, not decided")
        } else {
            format!("Past {at}{}: nothing could stop there", a.work.filter(|_| budget.is_some()).map_or(String::new(), |w| format!(" ({w} counted)")))
        };
        if !ran_past.is_empty() && !held {
            // (a step past it is one that can't stop yet, or a race's first rounds: every option
            // gets those)
            let big: Vec<String> = ran_past.iter().filter(|r| r.1 >= 1000).map(|r| format!("{} {:.0} s", r.0, r.1 as f64 / 1000.0)).collect();
            note += &format!("; it ran {:.0} s past the limit{}", past as f64 / 1000.0, if big.is_empty() { String::new() } else { format!(" ({})", big.join(", ")) });
        }
        Some(TimeLimit { secs, budget, took_secs: took.as_secs_f64(), first_ranking, held, stopped, ran_past, note })
    }
}

/// "Which play style has the most room?": each style's best 2-joker addition from the
/// current pool, measured against a boss two antes ahead. An estimate: it can't know what
/// you'll actually find, but every style is compared on the same assumptions.
#[derive(Debug, Clone, Serialize)]
pub struct Outlook {
    pub target_label: String,
    pub target: f64,
    /// Share of that target your current board reaches (mean round total / target).
    pub now_reach: f64,
    pub styles: Vec<Style>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Style {
    pub name: String,
    /// The style your points currently come from.
    pub current: bool,
    /// Share of your points that come from this style's hands now.
    pub points_now: f64,
    /// Jokers you own that belong to it.
    pub owned: Vec<String>,
    /// The best 2 it could add from the pool (name, chance per shop, cost).
    pub add: Vec<(String, f64, i64)>,
    /// Jokers those would replace when slots are full.
    pub replaces: Vec<String>,
    pub reach_one: f64,
    pub reach: f64,
}

/// Something in (or from) the shop, valued as the win chance for one round afterwards.
#[derive(Debug, Clone, Serialize)]
pub struct ShopOption {
    pub label: String,
    /// planet | pack | reroll | voucher
    pub kind: String,
    pub cost: i64,
    /// Win chance for `round` after taking this option (expected value for packs and rerolls).
    /// Equal to the current chance for options that don't change this round (economy vouchers).
    pub p_win: f64,
    pub note: String,
    /// Money left after paying, and the interest that money earns per round (before payouts), the
    /// second at the rate the option leaves (To the Moon sold or bought: `BoardChange::interest`)
    pub money_after: f64,
    pub interest_now: i64,
    pub interest_after: i64,
    /// You don't have the money for it right now.
    pub unaffordable: bool,
    /// Money it gives back (money tarots), counted in `money_after`.
    #[serde(default)]
    pub money_gain: f64,
    /// A money consumable bought to hold in a slot and use at a shop ahead, where the money's
    /// walk expects it to pay more than used now (`HeldMoney`: what it pays, the shop)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hold: Option<HeldMoney>,
    /// Chance to get through this ante: its blinds before its hardest round on the board it
    /// leaves where that's simulated, else your board's or read off its scores against yours
    /// (`OptionRounds::before`), then that round with the shops still to come before it:
    /// what the money it leaves buys there (rerolls and the jokers they show, shop by shop),
    /// from the board it leaves. Each of those rounds' chances read no lower than the chance told
    /// from none in its rounds (`three_wins`), as the ranking reads it. Used for ranking; the
    /// shown win chance stays your board as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub survive: Option<f64>,
    /// The same for the next ante's boss: from the option's own win chance there (simulated for
    /// a joker or a sale, your board's for a reroll or a money tarot, else read off its strength
    /// there), what its leftover money buys in the shops before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub survive_next: Option<f64>,
    /// Win chance against the next ante's boss right after taking it (jokers and sales)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_p: Option<f64>,
    /// How much stronger your board is at the next ante's boss after taking it (its mean round
    /// score there ÷ now), times what the money it leaves finds by then against what keeping
    /// your money finds: what it does in the antes in between. Ranked together with By Ante 8.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_strength: Option<f64>,
    /// Planets: how often its hand can be made from a deal of your deck (an easy hand to
    /// fall back on); breaks ties between planets whose values are within noise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flex: Option<f64>,
    /// Share of this round's target a typical round scores after taking it, where known:
    /// breaks ties when win chances saturate (Mr. Bones, easy blinds).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reach: Option<f64>,
    /// Board strength by Ante 8 relative to not taking it (see `Candidate::long_mult`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_mult: Option<f64>,
    /// The ranking's own measure (`rank_options`: survive × next-ante survival × long run);
    /// which options it tells apart: `tied`, `beats_keep`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rank: Option<f64>,
    /// A joker that replaces one of yours: that joker's place in your joker row (the save's
    /// order, which is the game's) and its key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_key: Option<String>,
    /// For jokers: the key (style tags in the page) and the game text (a boss reroll voucher's: what
    /// its note's verdict rests on).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub desc: Option<String>,
    /// Can't be told apart from the option above it (`rank_options`' `clearly_better`: on the
    /// simulated rounds and shops both rest on): their order is a tie-break (keeping your
    /// money first), not a finding
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tied: bool,
    /// The simulated rounds its own chances come from, and what they say of its rank's error
    /// (`rank_options`: options are told apart on them)
    #[serde(skip)]
    pub rounds: OptionRounds,
    #[serde(skip)]
    pub noise: compare::Noise,
    /// Against keeping your money (leaving, skipping the pack)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vs_keep: Option<VsKeep>,
    /// Whether that difference is a finding (`rank_options`' `clearly_better`): above keeping
    /// your money by more than the rounds' noise and the margin for what no round shows
    /// (`SHOP_TIE`). What the bot buys on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beats_keep: Option<bool>,
    /// What it does to your joker row, set where the option is made (`BoardChange`): the money's
    /// walk starts from the board it leaves
    #[serde(skip)]
    pub board: BoardChange,
    /// A joker's: its place in `analyze`'s `offers` (the card on offer itself, so two of one
    /// joker, Showman's, or a shop's and a pack's, are told apart)
    #[serde(skip)]
    pub offer: Option<usize>,
    /// Two jokers on offer bought together (`pair_options`): the second buy, made right after
    /// the first (this option's own `key`, `sell_index`, `sell_key`, `offer`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<ThenBuy>,
}

/// The second joker of a pair bought together (`ShopOption::then`): its key, its price, its place in
/// `analyze`'s `offers` and the joker of yours sold to make room for it, if any (its place in your
/// row, the save's order, which is the game's, and its key)
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ThenBuy {
    pub key: String,
    /// Its price
    pub cost: i64,
    #[serde(skip)]
    pub offer: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sell_key: Option<String>,
}

/// A shop option against keeping your money (`ShopOption::vs_keep`): `gap`, its rank less
/// keeping your money's; `error_down`, the gap's standard error were the option's luck good
/// (how far luck alone may have put it above keeping your money), and `error_up`, were it bad
/// (how far below), from the simulated rounds and shops both rest on, paired (`compare::over`)
#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct VsKeep {
    pub gap: f64,
    pub error_down: f64,
    pub error_up: f64,
}

/// The simulated rounds a shop option's own chances come from (`sim::Stats::rounds`), for the
/// ranking's noise: the board it leaves at this ante's hardest round (`now`) and at the next
/// ante's boss (`next`, with your board's rounds on the same count where that isn't the main
/// simulation's, `next_base`); none where the option leaves your board's rounds as they are.
/// And its chance at each of this ante's blinds before the hardest (`Ctx::before`, in order)
/// with those rounds, where its board is simulated there; empty, your board's chances and
/// rounds there where it changes none of those rounds (`before_yours`, and leaving, a reroll
/// or a money card), else read off its scores against yours (a pack, a tarot)
#[derive(Debug, Clone, Default)]
pub struct OptionRounds {
    pub now: Option<SampledRounds>,
    pub next: Option<SampledRounds>,
    pub next_base: Option<SampledRounds>,
    pub before: Vec<(f64, Option<SampledRounds>)>,
    /// It plays this ante's blinds before the hardest round as your board does (a voucher that
    /// changes none of them, a boss reroll)
    pub before_yours: bool,
}

type SampledRounds = std::sync::Arc<Vec<sim::Sampled>>;

/// Interest the game pays on `money` (`$1` per `$5`, capped; state_events.lua end of round). A
/// run's goes through `RunState::interest` (a deck that pays none, Green Deck), its only caller.
pub(crate) fn interest(money: f64, amount: i64, cap: i64) -> i64 {
    if money < 5.0 {
        return 0;
    }
    amount * ((money / 5.0).floor() as i64).min(cap / 5)
}

/// The interest `money` earns at the run's rate changed by `rate` (a board with To the Moon taken
/// off or put on: `BoardChange::interest`; a share of one rounded), as the money's walk pays it
/// (`LongRun::cash_out`)
fn interest_at(money: f64, run: &RunState, rate: f64) -> i64 {
    ((run.interest_amount as f64 + rate).max(0.0) * run.interest(money, 1, run.interest_cap) as f64).round() as i64
}

/// A tarot's value for this run: used the way a player sensibly would, on your real deck.
#[derive(Debug, Clone, Serialize)]
pub struct TarotValue {
    pub key: String,
    pub name: String,
    /// Win chance for the options round after using it (= now when not simulated).
    pub p_win: f64,
    /// What it was assumed to do, or why it isn't simulated.
    pub note: String,
    pub simulated: bool,
    /// Chance a given shop shows it in a card slot.
    pub per_shop: f64,
    /// Share of the next ante's boss target reached after using it (card changes are
    /// subtle, so this is the ranking; win chances saturate).
    pub reach: f64,
    pub reach_now: f64,
    /// Money it gives (Hermit, Temperance), for "money after" in the options list.
    pub money_gain: f64,
    /// The deck after using it, for the By Ante 8 projection (deck-changing tarots).
    #[serde(skip)]
    pub deck: Option<Vec<Card>>,
    /// A Spectral card (valued the same way as tarots)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub spectral: bool,
    /// Random outcomes as weighted decks (Sigil's suit, Aura's edition), for By Ante 8
    #[serde(skip)]
    pub decks: Vec<(f64, Vec<Card>)>,
    /// By Ante 8 value (see `Candidate::long_mult`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub long_mult: Option<f64>,
    /// The card effect and the deck cards it was valued on (one outcome only), for the Best play
    /// look-ahead's move with it
    #[serde(skip)]
    pub target: Option<(crate::engine::consumable::CardEffect, Vec<usize>)>,
    /// What it does to the round being played, for the Best play look-ahead
    #[serde(skip)]
    pub use_effect: Option<sim::Use>,
    /// Hand size, hands and discards a round it changes for the rest of the run, with its deck
    /// change (Ouija's −1 hand size), for By Ante 8
    #[serde(skip)]
    pub round: (i64, i64, i64),
    /// The cards in your hand it was valued on (its target race's pick, gap 31), where it goes
    /// on cards you pick and is valued on the hand on screen (one you hold or an open pack's,
    /// in a blind or an Arcana or Spectral pack); none when not using it is kept (D8: no set is
    /// worth more, the note says so). One only the open pack offers takes its best set even on a
    /// tie (used at once if picked, gone if not: `pack_only`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Targets>,
    /// It goes on cards you pick but was valued on hands you'd hold (in a shop, or a pack that
    /// deals no hand): its cards are chosen in the next blind's hand, where it's valued again
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub targets_later: bool,
    /// One you hold in a blind that goes on cards: the deck it would leave used on each of the
    /// hands you'd hold later (`KEPT_HANDS`, on its best targets there), for what keeping it is
    /// worth beside using it now (`LongRun::use_or_keep`; gap 4)
    #[serde(skip)]
    pub kept: Vec<Vec<Card>>,
}

/// The cards a consumable goes on (`TarotValue::targets`, `PlayOption::use_targets`), as the
/// target race chose them (gap 31): the same cards its value was worked out on
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Targets {
    /// Their places in your hand now (0 = leftmost, the game's order), for bots
    pub places: Vec<usize>,
    /// Each as you see it (a face-down one by its place and the sorts: `model::hand_labels`)
    pub cards: Vec<String>,
    /// Their order matters: the first becomes a copy of the second (Death; the game copies the
    /// rightmost of the two onto the other, card.lua `Card:use_consumeable`, so the second goes
    /// to the right of the first)
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ordered: bool,
}

impl ShopOption {
    /// The joker of yours (its place in the row) sold first so this option's Judgement, Wraith or
    /// The Soul has a free slot to make its joker in (`RowCreateSale`; The Fool copying one: sold
    /// when the copy is used). Told by the card's effect, not by the jokers its board loses: Hex
    /// and Ankh destroy theirs and pay nothing
    fn committed_sale(&self, run: &RunState) -> Option<usize> {
        let creates = self.kind == "tarot" && self.key.as_deref().is_some_and(|k| crate::engine::consumable::creates_joker(k, run.last_tarot_planet.as_deref()));
        self.board.removed.first().copied().filter(|&i| creates && i < run.jokers.len())
    }

    /// Whether using it sets your money to $0 (Wraith), its price, a sale and a debt included.
    /// (The Fool copies only a tarot or a planet)
    fn wipes_money(&self) -> bool {
        self.kind == "tarot" && self.key.as_deref() == Some("c_wraith")
    }
}

impl TarotValue {
    /// Whether an Arcana (`spectral`: Spectral) pack's cards are drawn from a pool that holds it
    /// (common_events.lua `get_current_pool`): not The Soul or Black Hole, which a pack's card is
    /// only on a roll of its own (0.3% a card, `create_card`), counted as never (the register's
    /// "Tags" row says what that leaves out)
    fn in_pack_pool(&self, data: &GameData, spectral: bool) -> bool {
        self.spectral == spectral && !data.center(&self.key).is_some_and(|c| c.hidden)
    }

    /// The deck change it makes, by Ante 8 (`LongRun::decks_value`): its deck, or its outcomes'
    /// decks (a random effect, or one on a face-down card: one for each of what it could be),
    /// with the round change that comes with it (`round`); `None` when it changes no deck.
    /// `money`: one-off money that comes with it (dollars: `LongRun::fill_long`).
    fn deck_long(&self, lr: &value::LongRun, money: f64, rounds: usize) -> Option<f64> {
        self.deck_long_earning(lr, money, rounds, None)
    }

    /// `deck_long` with the money its cards earn an ante given (`income`: a screen's, one
    /// `deck_income` over all it screens; `None`: its own)
    fn deck_long_earning(&self, lr: &value::LongRun, money: f64, rounds: usize, income: Option<f64>) -> Option<f64> {
        let decks = match (&self.decks[..], &self.deck) {
            ([], None) => return None,
            ([], Some(d)) => vec![(1.0, d.clone())],
            (decks, _) => decks.to_vec(),
        };
        Some(match income {
            Some(i) => lr.decks_value_earning(&decks, money, rounds, self.round, i),
            None => lr.decks_value(&decks, money, rounds, self.round),
        })
    }
}

/// One of this ante's three blinds.
#[derive(Debug, Clone, Serialize)]
pub struct BlindView {
    pub slot: String,
    pub name: String,
    /// What the boss does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    pub state: String,
    pub target: f64,
    /// Chance to beat it now on score (None once defeated/skipped).
    pub p_win: Option<f64>,
    /// With Mr. Bones' save counted, when you own him.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p_with_bones: Option<f64>,
    /// Cash for beating it, before unused-hand money and interest.
    pub reward: i64,
    pub skip_tag: Option<TagView>,
    /// For the blind you're choosing now (in the shop: the next blind, with the money you have
    /// now): skipping it for its tag against playing it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<SkipCompare>,
    /// For the boss at a blind select, with a boss reroll you can use now and its $10: rerolling
    /// it against keeping it (`BossReroll`)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reroll: Option<BossReroll>,
}

/// Reroll this ante's boss or keep it (Director's Cut, Retcon; button_callbacks.lua
/// `G.FUNCS.reroll_boss`), on skip-or-play's measure: the chance against the boss, against the
/// next ante's boss with the shops before it (the money's walk, with $10 less once rerolled),
/// and By Ante 8 with the money. Your board as it is; a verdict only at the boss's own blind
/// select (before it the reroll can wait, after the shops before it). An estimate.
#[derive(Debug, Clone, Serialize)]
pub struct BossReroll {
    /// Your board's chance against the boss shown
    pub keep: f64,
    /// On average over the bosses a reroll can draw (`boss_pool`: the one shown out while others are drawn less)
    pub rerolled: f64,
    /// How many it can draw
    pub bosses: usize,
    pub keep_next: f64,
    pub rerolled_next: f64,
    pub keep_long: f64,
    pub rerolled_long: f64,
    /// keep × keep_next × keep_long, each chance counted at least three wins in its rounds
    pub keep_value: f64,
    pub reroll_value: f64,
    /// At the boss's own blind select "reroll", "keep" or "close" (within 3%, as skip-or-play's,
    /// or a reroll ahead whose chance isn't above the boss's by two standard errors, as the
    /// walks' reroll is read, `Scores::with_reroll`);
    /// before it "later" (the reroll can wait for it, the numbers as if rerolled now)
    pub verdict: String,
    /// The bosses it can draw whose rules aren't simulated, or that deal cards face down
    pub note: String,
}

/// Skip or play: the chance to get through this ante (the shops before the boss count, one
/// fewer if you skip) and the long-run value (By Ante 8), each way. An estimate.
#[derive(Debug, Clone, Serialize)]
pub struct SkipCompare {
    pub play_survive: f64,
    /// Chance against the next ante's boss, with the shops before it
    pub play_next: f64,
    pub play_long: f64,
    pub skip_survive: f64,
    pub skip_next: f64,
    pub skip_long: f64,
    /// Each side's strength at the next ante's boss (a mean score there over another's), the play
    /// side's the 1 the skip side's is read against: what that side's money finds in the shops
    /// before it (the shop ranking's next-ante strength of an option that keeps your board,
    /// `found`), times, skipping, what the boards the skip leaves add there (Meteor's planets, a
    /// joker the skip grows; a tag's pack or joker isn't counted there, only this ante and in its
    /// long run)
    pub play_strength: f64,
    pub skip_strength: f64,
    /// What the verdict compares, the shop ranking's measure (`shop_measure`): play_survive ×
    /// play_next × √(play_long × play_strength), this ante's chance and the next ante's each
    /// counted at least three wins in its rounds (as the shop ranking counts them)
    pub play_value: f64,
    /// The same for the skip side
    pub skip_value: f64,
    /// The standard error of the higher value's lead over the other: what their simulated
    /// rounds' and shops' luck may move it by (`compare::Noise`, read as the shop ranking's ties
    /// read it, `clearly_better`)
    pub error: f64,
    /// "play", "skip", "close" (not clearly better either way by the shop ranking's test,
    /// `clearly_better`: ahead by more than two standard errors, `error` and 1.5% of the larger
    /// added in squares, so by 3% of the larger at least;
    /// this ante and the next ante's boss each counted at least three wins in its rounds, as the
    /// shop ranking counts them), or "not modelled" (the tag's effect isn't valued: no verdict,
    /// the numbers show only what skipping costs)
    pub verdict: String,
    /// What the tag was counted as
    pub tag: String,
    /// False when the tag's effect isn't valued (then skipping only shows its cost)
    pub valued: bool,
    /// What a joker that grows from skipping gains, said on the skip line
    pub grows: Option<String>,
    /// The times skipping takes the tag: 1 + the Double Tags you hold, each copying it (tag.lua
    /// `Tag:apply_to_run`, 'tag_add'), whether or not its effect is valued
    pub copies: usize,
    /// What playing's long run (`play_long`, ×) counts for the Double Tags it keeps, each a copy
    /// of the next tag skipped for (`TAG_SKIPS`; heuristic); 1 with none
    pub kept: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct TagView {
    pub key: String,
    pub name: String,
}


/// What the page needs to turn pool odds into "chance the next shop shows one".
#[derive(Debug, Clone, Serialize)]
pub struct ShopOdds {
    /// Chance a shop card slot is a joker.
    pub joker_share: f64,
    pub slots: i64,
    pub reroll_cost: i64,
    /// Jokers still in the pool per rarity (index 1..=3).
    pub pool_by_rarity: [usize; 4],
    pub rarity_weight: [f64; 4],
    pub money_per_hand: f64,
    pub interest_amount: i64,
    pub interest_cap: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct HandShare {
    pub hand: String,
    /// Share of the points scored in simulated rounds.
    pub share: f64,
    /// Share of the hands played.
    pub played: f64,
    pub mean: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct GoldSummary {
    pub have: usize,
    pub total: usize,
    pub this_run_counts: bool,
}

/// Roles for display. Several can apply.
pub fn roles(j: &Joker) -> Vec<&'static str> {
    use Kind::*;
    let mut r = Vec::new();
    let scoring = j.kind != Other || j.x_mult > 1.0 || j.t_mult > 0.0 || j.t_chips > 0.0 || scaling_key(&j.key);
    if matches!(j.kind, FourFingers | Shortcut | Smeared | Splash | Pareidolia) {
        r.push("rule");
    } else if matches!(j.kind, SockAndBuskin | HangingChad | Dusk | Seltzer | Hack | Mime) {
        r.push("retrigger");
    } else if scoring {
        r.push("scoring");
    }
    if scaling_key(&j.key) {
        r.push("scaling");
    }
    if economy_key(&j.key) {
        r.push("economy");
    }
    if j.key == "j_mr_bones" {
        r.push("survival");
    }
    if r.is_empty() {
        r.push("utility");
    }
    r
}

fn scaling_key(k: &str) -> bool {
    matches!(
        k,
        "j_green_joker" | "j_ride_the_bus" | "j_trousers" | "j_square" | "j_runner" | "j_wee" | "j_castle"
            | "j_lucky_cat" | "j_vampire" | "j_obelisk" | "j_hologram" | "j_constellation" | "j_madness"
            | "j_glass" | "j_campfire" | "j_hit_the_road" | "j_ceremonial" | "j_flash" | "j_red_card"
            | "j_throwback" | "j_hiker" | "j_caino" | "j_yorick" | "j_ramen" | "j_ice_cream" | "j_popcorn"
            | "j_supernova" | "j_fortune_teller"
    )
}

fn economy_key(k: &str) -> bool {
    matches!(
        k,
        "j_credit_card" | "j_delayed_grat" | "j_egg" | "j_business" | "j_faceless" | "j_todo_list" | "j_golden"
            | "j_rocket" | "j_gift" | "j_reserved_parking" | "j_mail" | "j_to_the_moon" | "j_satellite"
            | "j_cloud_9" | "j_trading" | "j_ticket" | "j_rough_gem" | "j_matador"
    )
}

/// A short label for jokers whose value isn't a score number.
fn non_scoring_note(key: &str) -> Option<&'static str> {
    Some(match key {
        "j_mr_bones" => "Survival: saves a lost round once if you scored at least 25% of the blind, then destroys itself (counted in win chances, not in scores)",
        "j_juggler" | "j_troubadour" | "j_turtle_bean" | "j_merry_andy" | "j_drunkard" | "j_burglar" => {
            "Changes hand size / hands / discards: simulated"
        }
        "j_golden" | "j_rocket" | "j_cloud_9" | "j_satellite" | "j_delayed_grat" => {
            "Economy: money at the end of a round won, measured on this ante's plain blinds and counted as income (Rocket's raises at the bosses ahead counted; Cloud 9's 9s and Satellite's planets as they are now)"
        }
        "j_to_the_moon" => "Economy: $1 more interest per $5 held at each round's end",
        "j_egg" => "Economy: its sell value grows each round, counted as income",
        "j_gift" => "Economy: grows every card's sell value (not modelled)",
        "j_credit_card" => "Economy: lets you go to -$20",
        "j_chaos" => "Utility: 1 free reroll per shop",
        "j_ring_master" => "Utility: duplicate jokers can appear",
        "j_oops" => "Doubles every probability: simulated",
        "j_dna" => "Deck-fixing: each round a copy of the card in your opening hand worth most to your run (the target search; your first hand a single card); copies and their Blue Seal planets projected to Ante 8",
        "j_marble" => "Deck-fixing: a Stone card into your deck as each blind is set: simulated in the rounds ahead; the deck it builds over the run not projected",
        "j_sixth_sense" | "j_certificate" | "j_vampire" | "j_midas_mask" => {
            "Deck-fixing: changes your cards over time (only this hand's effect is simulated)"
        }
        "j_riff_raff" => "Utility: 2 Common jokers as each blind is set while slots are free: simulated in the rounds ahead (drawn from the pool; not in the typical hand); their value over the run not projected",
        "j_8_ball" | "j_superposition" | "j_seance" | "j_vagabond" | "j_hallucination" | "j_cartomancer" | "j_astronomer" | "j_perkeo"
        | "j_invisible" | "j_diet_cola" => "Utility: makes cards/jokers, value not simulated",
        "j_burnt" => "Levels the hand of each round's first discard: simulated in this round's play; levels over the run not projected",
        "j_chicot" => "Utility: disables each boss as its blind is set: simulated",
        "j_luchador" => "Utility: disables the boss when sold (not simulated)",
        _ => return None,
    })
}

/// Jokers that grow over the run from something neither the shop events (`Joker::mult_from`),
/// the rounds measured (`value::Growths`) nor the per-ante table (`grow_antes`) counts: valued
/// at their size now, and said so (gap 8).
fn unprojected_growth(key: &str) -> Option<&'static str> {
    Some(match key {
        // card.lua `Card:calculate_joker`, `context.setting_blind`: the joker to its right
        // (not eternal) is destroyed for twice its sell value in Mult
        "j_ceremonial" => "grows by destroying the joker to its right at each blind",
        "j_glass" => "grows from each Glass card that breaks",
        "j_hiker" => "adds Chips for good to each card it scores",
        "j_caino" => "grows from each face card destroyed",
        "j_fortune_teller" => "grows from each Tarot used",
        "j_supernova" => "grows each time a hand type is played again",
        _ => return None,
    })
}

/// What a joker's row says about how it's valued: its non-score value, or the growth that
/// isn't projected.
fn joker_note(key: &str) -> Option<String> {
    non_scoring_note(key).map(str::to_string).or_else(|| unprojected_growth(key).map(|g| format!("{g}: not modelled, valued at its size now")))
}

/// A round to simulate, before joker-specific adjustments.
#[derive(Clone)]
struct Spec {
    label: String,
    blind_key: String,
    blind_name: String,
    start: RoundStart,
    horizon: bool,
}

impl Spec {
    /// The round in play: its blind was set when it started (`RoundStart::fresh`, the one place
    /// that says whether a round has started)
    fn in_progress(&self) -> bool {
        !self.start.fresh
    }
}

/// `start` with the hand size, hands and discards that `added` jokers bring and `removed`
/// ones take away (`Joker::round_mods`), for a round not yet started (`RoundStart::fresh`; the round
/// in progress keeps its own: a gap, see design.md). The blind's and the jokers' rules as it's
/// set (The Manacle, The Needle, The Water, Burglar) aren't these: the simulation sets them on a
/// fresh start as it's played (`Board::at_blind_set`).
pub(crate) fn apply_mods(start: &RoundStart, added: &[&Joker], removed: &[&Joker]) -> RoundStart {
    let mut s = start.clone();
    if !s.fresh {
        return s;
    }
    for (j, sign) in added.iter().map(|j| (j, 1)).chain(removed.iter().map(|j| (j, -1))) {
        let (h, hands, d) = j.round_mods();
        s.hand_size += sign * h;
        s.hands += sign * hands;
        s.discards += sign * d;
    }
    s.hand_size = s.hand_size.max(1);
    s.hands = s.hands.max(1);
    s.discards = s.discards.max(0);
    s
}

/// Fresh deals per board in the quick screen of the whole pool.
const SCREEN_DEALS: usize = 100;
/// Random outcomes a random effect (Immolate's, Familiar's…) is valued over
const RANDOM_OUTCOMES: usize = 6;
/// The game's edition rate (`G.GAME.edition_rate`): the `extra` of the highest of Hone and Glow
/// Up redeemed, which sets it (card.lua `Card:apply_to_run`), else 1
fn edition_rate(run: &RunState, data: &GameData) -> f64 {
    run.vouchers
        .iter()
        .filter(|v| matches!(v.as_str(), "v_hone" | "v_glow_up"))
        .filter_map(|v| data.center(v).and_then(|c| c.config.get("extra")).and_then(|x| x.as_f64()))
        .fold(1.0, f64::max)
}

/// A kind of card a Standard pack draws: its chance, and the cards it can be (each with its
/// chance within the kind), valued as one random outcome over them (`LongRun::decks_value`)
type PackKind = (f64, Vec<(f64, Card)>);

/// The game's odds of each roll on a Standard pack's card (card.lua `Card:open`, each its own
/// roll): an enhancement when its roll is over 0.6, any of the eight alike (common_events.lua
/// `create_card` keeps the whole Enhanced pool); an edition by `poll_edition` at twice the rate and
/// never Negative (Foil 0.04·r, Holographic 0.028·r, Polychrome 0.012·r, `r` the run's
/// `edition_rate`); a seal when its roll is over 0.8, any of the four alike
fn standard_odds(edition_rate: f64) -> [Vec<f64>; 3] {
    [vec![0.4 / 8.0; 8], [0.04, 0.028, 0.012].iter().map(|p| p * edition_rate).collect(), vec![0.2 / 4.0; 4]]
}

/// The kinds of playing card a Standard pack's cards are valued by, each with its chance in the
/// game (its rank and suit any of the 52, `G.P_CARDS`): a plain card (none of the three rolls
/// lands) a kind per rank, its suit any of the four; each enhancement, edition and seal (in
/// `standard_odds`' order) a kind over all 52 cards with that one alone, at the chance a card has
/// it, so the modified kinds' chances overlap (`standard_pack_draws` combines them); its rank and
/// suit as an average, not the one picked (heuristic). Exact chances, not a sample: no card stands
/// for more of a pack than it is.
fn standard_pack_kinds(edition_rate: f64) -> Vec<PackKind> {
    use crate::model::{Edition, Enhancement, Rank, Seal, Suit};
    const ENHANCEMENTS: [Enhancement; 8] = [Enhancement::Bonus, Enhancement::Mult, Enhancement::Wild, Enhancement::Glass, Enhancement::Steel, Enhancement::Stone, Enhancement::Gold, Enhancement::Lucky];
    const EDITIONS: [Edition; 3] = [Edition::Foil, Edition::Holo, Edition::Polychrome];
    const SEALS: [Seal; 4] = [Seal::Red, Seal::Blue, Seal::Gold, Seal::Purple];
    let [enh, eds, seals] = standard_odds(edition_rate);
    let plain: f64 = [&enh, &eds, &seals].iter().map(|o| (1.0 - o.iter().sum::<f64>()).max(0.0)).product();
    let card = Card::new(Rank(2), Suit::ALL[0]);
    let mods = ENHANCEMENTS
        .iter()
        .zip(&enh)
        .map(|(&e, &p)| (p, Card { enhancement: Some(e), ..card }))
        .chain(EDITIONS.iter().zip(&eds).map(|(&e, &p)| (p, Card { edition: Some(e), ..card })))
        .chain(SEALS.iter().zip(&seals).map(|(&s, &p)| (p, Card { seal: Some(s), ..card })));
    let on = |c: Card, rank: usize, suit: usize| Card { rank: Rank(2 + rank as u8), suit: Suit::ALL[suit], ..c };
    let plains = (0..13).map(|r| (plain / 13.0, (0..4).map(|s| (0.25, on(card, r, s))).collect()));
    let kinds = mods.map(|(p, c)| (p, (0..52).map(|f| (1.0 / 52.0, on(c, f % 13, f / 13))).collect()));
    plains.chain(kinds).collect()
}

/// A Standard pack's cards as the game rolls them (`standard_odds`: the enhancement, the edition
/// and the seal each on its own roll), each worth its kind's value (`vals`, in
/// `standard_pack_kinds`' order): a plain card its rank's; a card with one or more of the three the
/// best of their kinds' (heuristic: their gains together not counted, so it reads low unless one of
/// them costs the card, as Stone takes its rank and suit). Chances add to 1.
fn standard_pack_draws(edition_rate: f64, vals: &[f64]) -> Vec<(f64, f64)> {
    let mut at = 13;
    // each roll: lands on none, or on one of its kinds (its index in `vals`)
    let rolls: Vec<Vec<(f64, Option<usize>)>> = standard_odds(edition_rate)
        .iter()
        .map(|o| {
            let r = std::iter::once(((1.0 - o.iter().sum::<f64>()).max(0.0), None)).chain(o.iter().enumerate().map(|(i, &p)| (p, Some(at + i)))).collect();
            at += o.len();
            r
        })
        .collect();
    let mut out = vec![];
    for &(pe, e) in &rolls[0] {
        for &(pd, d) in &rolls[1] {
            for &(ps, s) in &rolls[2] {
                let p = pe * pd * ps;
                match [e, d, s].into_iter().flatten().map(|i| vals[i]).reduce(f64::max) {
                    Some(v) => out.push((p, v)),
                    None => out.extend(vals[..13].iter().map(|&v| (p / 13.0, v))),
                }
            }
        }
    }
    out
}

/// A pack's value from the expected best of its cards (`best(floor)`: each card worth at least
/// `floor`): or skipping it. `second`: a Mega pack's, whose second pick isn't counted, only
/// skipping instead of it (its best at least 1, × the second's worth or skipping's)
fn pack_value_by(best: impl Fn(f64) -> f64, second: Option<f64>, skip: f64) -> f64 {
    match second {
        None => best(skip),
        Some(s) => best(1.0) * s.max(skip),
    }
}

/// The Legendary jokers The Soul can make, each as likely (common_events.lua `get_current_pool`:
/// not one you hold, unless Showman's out), your joker `sold` sold first
fn legendary_pool<'a>(run: &RunState, data: &'a GameData, sold: Option<usize>) -> Vec<&'a crate::data::Center> {
    let left: Vec<&crate::save::JokerCard> = run.jokers.iter().enumerate().filter(|(i, _)| Some(*i) != sold).map(|(_, j)| j).collect();
    let owned: Vec<&str> = left.iter().map(|j| j.key.as_str()).collect();
    let showman = left.iter().any(|j| j.key == "j_ring_master" && !j.debuff);
    data.jokers()
        .filter(|c| c.rarity == Some(4) && crate::engine::in_joker_pool(c, &owned, showman, &run.pool_flags, &[]) && !run.banned_keys.contains(&c.key))
        .collect()
}

/// The Emperor's note with room for both its tarots (an option's says what it has room for)
const EMPEROR_NOTE: &str = "creates 2 random tarots";

/// How many tarots The Emperor makes (card.lua `Card:use_consumeable`: `min(2, card_limit -
/// #cards)`): one you hold leaves its own slot first (button_callbacks.lua `G.FUNCS.use_card`),
/// one from the shop or a pack takes none of yours. The Fool copying it the same: its copy sits
/// where The Fool did, or in a free slot it then leaves
fn emperor_makes(run: &RunState, held: bool) -> usize {
    let free = (run.consumable_slots - run.consumables.len() as i64).max(0);
    (free + held as i64).min(2) as usize
}

/// What `money` (your money when Wraith is used, a sale's with it: `sale`) turned to $0 is, as said
fn wiped_note(money: f64, sale: bool) -> String {
    match money.round() as i64 {
        0 => "sets your money to $0".into(),
        m if m < 0 => format!("clears your debt (${}{})", -m, if sale { " after the sale" } else { "" }),
        m => format!("takes all your money (${m}{})", if sale { ", the sale's included" } else { "" }),
    }
}

/// A booster's cards on offer and picks (its center's `extra` and `choose`)
fn pack_size(data: &GameData, key: &str) -> Option<(usize, usize)> {
    let c = data.center(key)?;
    let field = |f: &str, or: u64| c.config.get(f).and_then(|v| v.as_u64()).unwrap_or(or) as usize;
    Some((field("extra", 3), field("choose", 1)))
}

/// The expected best of `k` cards drawn from `kinds` (chance, value), each at least `floor`: the
/// chance the best is a kind is that of all `k` at most it less that of all `k` below it
fn best_of_drawn(kinds: &[(f64, f64)], k: usize, floor: f64) -> f64 {
    let mut v: Vec<(f64, f64)> = kinds.iter().map(|&(p, x)| (p, x.max(floor))).collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    let total: f64 = v.iter().map(|(p, _)| p).sum::<f64>().max(f64::MIN_POSITIVE);
    let (mut below, mut sum) = (0.0f64, 0.0);
    for (p, x) in v {
        let upto = below + p / total;
        sum += x * (upto.min(1.0).powi(k as i32) - below.min(1.0).powi(k as i32));
        below = upto;
    }
    sum
}

/// Rounds in a quick deck projection (a card worth drawing is screened on it)
const TARGET_SCREEN_ROUNDS: usize = 48;
/// A screened tarot's target race's most rounds (`TarotBudget`)
const TAROT_SCREEN_ROUNDS: usize = 48;
/// The rounds a screened tarot is projected to Ante 8 on (`TarotBudget`; 48 left late-ante
/// values up to 0.4 off the full projection's)
const TAROT_SCREEN_LONG: usize = 100;
/// The hands you'd hold a held consumable is valued on when it's kept for later
/// (`TarotValue::kept`): a budget
const KEPT_HANDS: usize = 4;
/// The search over a consumable's targets (`compare::race` on the deck projection): rounds in
/// the first batch, the most rounds (targets still undecided then are too close for the pick
/// to matter: the pick is then valued on the full projection), and the budget as in Best play's.
const TARGET_FIRST: usize = 16;
const TARGET_MAX: usize = 128;
const TARGET_BUDGET: &[(usize, usize)] = &[(16, 12), (32, 6), (64, 3)];
/// The changes a target race's end races again on their own money, with no target
/// (`target_race_budget`; a race of no more changes than this races them on it from the start):
/// the 3 the budget keeps past 64 rounds and one more
const TARGET_FINALISTS: usize = 4;
/// What a face-down card a consumable goes on could be (gap 25): the draws the pick's odds this
/// blind and next ante and the decks it leaves are averaged over (`tarot_values`), the first
/// simulated rounds' (`sim::hidden_hands`). A cost limit: one run per draw. The target race
/// itself plays each of its rounds on a draw of its own (`TARGET_MAX` of them).
const TARGET_DRAWS: usize = 8;
/// Best play's search over every move (`compare::race`): rounds in the first batch, and the
/// budget's table: (up to this many rounds done, at most this many moves still undecided),
/// its first row from the first batch on. With many moves (an 8-card hand has 436) the budget
/// halves from all of them instead, while that keeps more (`compare::halving`, from the first
/// batch: 218 after 16 rounds, 109 after 32, …). A cost limit, not a finding: see `compare`.
const SEARCH_FIRST: usize = 16;
const SEARCH_BUDGET: &[(usize, usize)] = &[(32, 48), (64, 24), (128, 12), (256, 8)];
/// Futures per alternative at each of the oracle's decisions (`Options::judge`), as in
/// `tests/player.rs`
const JUDGE_ROLLOUTS: usize = 24;
fn is_zero_usize(n: &usize) -> bool {
    *n == 0
}
fn is_zero_f64(x: &f64) -> bool {
    *x == 0.0
}


struct Ctx<'a> {
    run: &'a RunState,
    /// What giving up each of your jokers leaves, by the shop ranking's measure (`swap_measure`,
    /// set once the long run is built, outside a quick pass in a blind): the higher, the less it
    /// costs
    removal_rank: std::sync::OnceLock<Vec<f64>>,
    /// Your board's fit against each boss the next ante can be (`Ctx::next_bosses`), worked out
    /// once where a chance there is read off scores
    next_bosses: std::sync::OnceLock<Vec<(f64, f64)>>,
    /// Your board against each boss a reroll of this ante's can become (`Ctx::reroll_into`):
    /// its chance and its fit, worked out once where a reroll is valued
    reroll_into: std::sync::OnceLock<(String, Vec<RerollInto>)>,
    data: &'a GameData,
    base: Board,
    specs: Vec<Spec>,
    /// In a blind, the blinds still ahead in this ante, in order (the Big Blind's, if it's still
    /// to come, then the boss's): what the board a round leaves gets through (`value::Ahead`)
    ahead: Vec<Spec>,
    /// In the shop and its packs (where options are ranked), this ante's blinds still to play
    /// before its hardest round (`specs`' last before the horizon), in order: the shop ranking's
    /// survival through this ante reads each (`Ctx::before_odds`). With the index in `specs` of
    /// the one simulated there too (the next blind), so its rounds are those.
    before: Vec<(Spec, Option<usize>)>,
    fresh_deck: Vec<Card>,
    opts: Options,
    /// Every board an option leaves is valued on its jokers as you'd arrange them (`placed`), as
    /// your own is (`analyze`), in a blind too (the order for each hand on top: `engine::score`,
    /// gap 37); false where your jokers are face down (Amber Acorn's blind,
    /// `RunState::jokers_seen`) and in unit tests that pin a joker's place
    arrange: bool,
    /// `order_search`'s finding for each board `arranged` has seen (by the board's debug text)
    orders: std::sync::Mutex<std::collections::HashMap<String, Option<Found>>>,
}

impl<'a> Ctx<'a> {
    /// This analysis with `base` as your board and `ahead` as the blinds still ahead in this ante,
    /// what `value::Ahead` plays through: skip-or-play's sides at a blind select or in the shop,
    /// where no blind is in play (its caches start empty)
    fn with_ahead(&self, base: Board, ahead: Vec<Spec>) -> Ctx<'a> {
        Ctx {
            run: self.run,
            data: self.data,
            base,
            specs: self.specs.clone(),
            ahead,
            before: vec![],
            fresh_deck: self.fresh_deck.clone(),
            opts: self.opts.clone(),
            removal_rank: Default::default(),
            next_bosses: Default::default(),
            reroll_into: Default::default(),
            arrange: self.arrange,
            orders: Default::default(),
        }
    }
}

impl Ctx<'_> {
    /// The board an option leaves, its jokers as you'd arrange them (`order_search`); `b` as it
    /// is with `arrange` off (Amber Acorn's blind, unit tests that pin a joker's place)
    fn placed(&self, b: Board) -> Board {
        if self.arrange { self.arranged(b) } else { b }
    }

    /// `b` with its jokers as you'd arrange them, wherever you are: a board the run reaches
    /// later (the long run's), where you'll have rearranged them by then
    fn arranged(&self, b: Board) -> Board {
        let order = self.arranged_order(&b);
        in_order(b, &order)
    }

    /// The order `arranged` puts `b`'s jokers in (indices into `b.jokers`)
    fn arranged_order(&self, b: &Board) -> Vec<usize> {
        // (one search for each board: many boards an analysis values are the same)
        let key = format!("{b:?}");
        let found = self.orders.lock().unwrap().get(&key).cloned();
        let found = found.unwrap_or_else(|| {
            let _u = crate::progress::uncounted();
            let f = order_search(b, &self.fresh_deck, self.run, self.opts.seed, false, false);
            self.orders.lock().unwrap().insert(key, f.clone());
            f
        });
        match found {
            Some(f) => f.valued,
            None => (0..b.jokers.len()).collect(),
        }
    }

    /// Chance to win each round with `b`, plus total stats.
    fn odds(&self, b: &Board, added: &[&Joker], removed: &[&Joker], sims: usize) -> Vec<(f64, Stats)> {
        self.specs
            .iter()
            .map(|spec| {
                let start = apply_mods(&spec.start, added, removed);
                sim::round_odds(b, &start, spec_rounds(spec, sims), self.opts.seed)
            })
            .collect()
    }

    fn odds_one(&self, b: &Board, spec: &Spec, sims: usize) -> (f64, Stats) {
        sim::round_odds(b, &spec.start, sims, self.opts.seed)
    }

    /// Your board's fit against each boss a round of `spec`'s pool can meet (`RoundStart::pool`:
    /// the next ante's), each on a third of that round's own count of rounds (`NEXT_BOSS_SHARE`
    /// of `spec_rounds`, at least 20: a budget), for reading a chance there off scores
    /// (`Scores::mixed`, which moves them to your board's chance on the round's own rounds); once,
    /// the first spec with a pool asked
    fn next_bosses(&self, spec: &Spec) -> &[(f64, f64)] {
        self.next_bosses.get_or_init(|| {
            let _u = crate::progress::uncounted();
            let Some(pool) = spec.start.pool.as_deref() else { return vec![] };
            let n = (spec_rounds(spec, self.opts.sims) / NEXT_BOSS_SHARE).max(20);
            par_map(pool, |(key, target)| {
                // (a new ante's round: nothing played in it yet, as `Board::set_blind` sets a pool's)
                let deck = spec.start.deck.iter().map(|c| Card { played_this_ante: false, ..*c }).collect();
                let start = RoundStart { blind: key.clone(), target: *target, pool: None, deck, ..spec.start.clone() };
                let (p, st) = sim::round_odds(&self.base, &start, n, self.opts.seed);
                Scores::from_odds(0, p, &st, *target).at
            })
        })
    }

    /// Whether round `spec`'s boss has bosses to reroll into (`reroll_into` non-empty), without
    /// simulating them: a boss round not yet started, with a pool to draw from
    fn rerolls_into_any(&self, spec: &Spec) -> bool {
        !spec.horizon && !spec.in_progress() && self.data.blinds.iter().any(|b| b.key == spec.blind_key && !b.boss.is_null()) && !boss_pool(self.run, self.data, self.run.ante).is_empty()
    }

    /// Your board against each boss a reroll of `spec`'s boss (this ante's, not in play) can
    /// become (`boss_pool`: button_callbacks.lua `G.FUNCS.reroll_boss` draws with
    /// `get_new_boss`, the boss shown out while others are drawn less, its draw already in
    /// `bosses_used`): its chance and its fit as `Scores::from_odds`
    /// reads it, each on a third of the round's own rounds (`NEXT_BOSS_SHARE`, at least 20, as
    /// the next ante's: a budget); none for a round that isn't a boss's. Once, the first asked
    fn reroll_into(&self, spec: &Spec) -> Vec<RerollInto> {
        let work = || {
            if !self.rerolls_into_any(spec) {
                return vec![];
            }
            let Some(cur) = self.data.blinds.iter().find(|b| b.key == spec.blind_key && !b.boss.is_null()) else { return vec![] };
            let into = boss_pool(self.run, self.data, self.run.ante);
            let base = spec.start.target / cur.mult.max(0.1);
            let n = (spec_rounds(spec, self.opts.sims) / NEXT_BOSS_SHARE).max(20);
            par_map(&into, |b| {
                let start = RoundStart { blind: b.key.clone(), target: base * b.mult, ..spec.start.clone() };
                let (p, st) = sim::round_odds(&self.base, &start, n, self.opts.seed);
                (p, Scores::from_odds(0, p, &st, start.target).at)
            })
        };
        // (kept for the boss first asked; another worked out afresh)
        // (uncounted either way: which boss was asked first depends on the threads)
        let (key, v) = self.reroll_into.get_or_init(|| {
            let _u = crate::progress::uncounted();
            (spec.blind_key.clone(), work())
        });
        if *key == spec.blind_key {
            v.clone()
        } else {
            let _u = crate::progress::uncounted();
            work()
        }
    }

    /// Your board's scores in round `i` (`Scores::of`), with a boss reroll in hand for its boss
    /// (`Scores::with_reroll`) when `reroll`: the next ante's, or this ante's boss before it's
    /// played (`reroll_into`); else, or with nothing to reroll into, as they are
    fn scores_with(&self, i: usize, base: &[(f64, Stats)], reroll: bool) -> Scores {
        let sc = Scores::of(self, i, base);
        match self.specs.get(i).filter(|_| reroll) {
            // (each boss on a third of the round's own rounds, as `next_bosses` and `reroll_into`
            // simulate them)
            Some(spec) if spec.start.pool.is_some() => sc.with_reroll(&[], (spec_rounds(spec, self.opts.sims) / NEXT_BOSS_SHARE).max(20)),
            Some(spec) => {
                let into: Vec<(f64, f64)> = self.reroll_into(spec).iter().map(|x| x.1).collect();
                sc.with_reroll(&into, (spec_rounds(spec, self.opts.sims) / NEXT_BOSS_SHARE).max(20))
            }
            None => sc,
        }
    }

    /// `b`'s chance at each of this ante's blinds before its hardest round (`before`), with what
    /// `added` and `removed` jokers change in a round: the one `specs` holds from `odds` (`b`'s
    /// there, `Ctx::odds`; simulated where `odds` doesn't hold it), the others simulated on the
    /// same seed, so round i of every blind is dealt alike for every board (`sim::round_odds`)
    fn before_odds(&self, b: &Board, added: &[&Joker], removed: &[&Joker], odds: &[(f64, Stats)], sims: usize) -> Vec<(f64, Stats)> {
        self.before
            .iter()
            .map(|(spec, at)| match at.and_then(|i| odds.get(i)) {
                Some(o) => o.clone(),
                None => sim::round_odds(b, &apply_mods(&spec.start, added, removed), spec_rounds(spec, sims), self.opts.seed),
            })
            .collect()
    }

    fn typical(&self, b: &Board, added: &[&Joker], removed: &[&Joker]) -> Stats {
        self.typical_n(b, added, removed, self.opts.hand_samples)
    }

    /// A fresh round on `b` with no boss rule (`b` may still carry the blind in play): its
    /// jokers' hand size, hands and discards, the blind set on it.
    fn plain_round(&self, b: &Board, added: &[&Joker], removed: &[&Joker]) -> (Board, RoundStart) {
        let start = apply_mods(
            &RoundStart { hand: vec![], deck: self.fresh_deck.clone(), hand_size: self.run.hand_size, hands: self.run.round_hands, discards: self.run.round_discards, scored: 0.0, target: 0.0, fresh: true, ..Default::default() },
            added,
            removed,
        );
        b.at_blind_set(&start)
    }

    /// Deals used by the quick screen (the first `SCREEN_DEALS` of the same sequence).
    fn typical_n(&self, b: &Board, added: &[&Joker], removed: &[&Joker], samples: usize) -> Stats {
        let (mut bb, start) = self.plain_round(b, added, removed);
        let size = start.hand_size as usize;
        let (hands, discards) = (start.hands, start.discards);
        bb.hands_left = hands.max(1);
        // With jokers that pay by discards left you'd keep or burn them, whichever scores
        // more: when discards left change the score at all (checked on a reference pair),
        // hands are scored both ways and the better counts.
        bb.discards_left = discards;
        let mut none = bb.clone();
        none.discards_left = 0;
        let pair = Card::parse_list("AS AH").unwrap_or_default();
        // dealt from the deck the blind's setup leaves (Marble Joker's Stone card)
        let with = Stats::of(sim::typical_hands(&bb, &start.deck, size, samples, self.opts.seed));
        let differs = crate::engine::score(&bb, &pair, &[], &mut crate::engine::Unlucky, false).score != crate::engine::score(&none, &pair, &[], &mut crate::engine::Unlucky, false).score;
        if differs {
            let without = Stats::of(sim::typical_hands(&none, &start.deck, size, samples, self.opts.seed));
            if without.mean > with.mean {
                return without;
            }
        }
        with
    }
}

/// `b` with its counts of your deck's cards from `d` (`Board::count_deck`): what jokers that
/// read the deck see once it's changed
fn board_with_deck(b: &Board, d: &[Card]) -> Board {
    let mut b = b.clone();
    b.count_deck(d);
    b
}

fn with_joker(b: &Board, j: Joker, at: usize) -> Board {
    let mut b = b.clone();
    if j.edition == Some(Edition::Negative) {
        b.joker_slots += 1;
    }
    b.jokers.insert(at.min(b.jokers.len()), j);
    b
}

fn without(b: &Board, i: usize) -> Board {
    let mut b = b.clone();
    let j = b.jokers.remove(i);
    if j.edition == Some(Edition::Negative) {
        b.joker_slots -= 1;
    }
    b
}

use crate::progress::par_map;

/// `hand` (your hand as it sits, or a plan's copy of it with the same places) in `order`, and
/// `pile` (`board`: your jokers as they are now, under which the boss turned the cards down), with its face-down cards drawn from the unseen cards (`pile` and themselves) as
/// everything you can tell of them allows (`sim::Hidden`: their places in both sorts, among
/// the face-up cards and among themselves, and the boss's rule), with `seed`: the stand-ins the
/// analysis reads, and what's known of them, for each simulated round to draw anew
/// (`sim::deal_hidden`). With none face down, `hand` in `order` and `pile` as they are.
#[allow(clippy::type_complexity)]
pub fn face_down_drawn(run: &RunState, board: &Board, hand: &[Card], order: &[usize], pile: &[Card], seed: u64) -> (Vec<Card>, Vec<Card>, Option<std::sync::Arc<sim::Hidden>>) {
    let ordered: Vec<Card> = order.iter().map(|&i| hand[i]).collect();
    let slots: Vec<usize> = (0..ordered.len()).filter(|&s| ordered[s].face_down).collect();
    if slots.is_empty() {
        return (ordered, pile.to_vec(), None);
    }
    // the boss's rule (The Mark turns down only face cards: `Board::turns_down_only_faces`)
    let face_only = run.blind_in_play().is_some_and(|bl| board.turns_down_only_faces(&bl.key));
    let real: Vec<usize> = slots.iter().map(|&s| order[s]).collect();
    let mut h = sim::Hidden::new(hand, &real, slots.clone(), face_only);
    let mut rng = crate::engine::Rng::new(seed ^ 0xfd0);
    let (ordered, pile) = h.deal(&ordered, pile, &vec![true; slots.len()], &mut rng);
    h.stand = slots.iter().map(|&s| ordered[s]).collect();
    (ordered, pile, Some(std::sync::Arc::new(h)))
}

/// A fresh round's deck: your full deck face up and undebuffed (only the boss turns some
/// down), in a fixed order before anything shuffles it, so how the game (or you) happen to
/// order your hand and piles never changes the advice
fn fresh_deck_of(run: &RunState) -> Vec<Card> {
    let mut fresh_deck = run.full_deck();
    // At The Pillar in play, a card marked played this ante but not debuffed was played this
    // round, so the round played again from its start (`fresh_round`) has it unplayed: the game
    // debuffs the cards played this ante when the blind is set (blind.lua `Blind:set_blind`),
    // and playing a card only marks it (state_events.lua `G.FUNCS.play_cards_from_highlighted`).
    // A joker or consumable added or removed during the blind (sold, used, made by a Purple Seal or
    // 8 Ball), or a playing card destroyed (Glass, Sixth Sense), sets the blind again (card.lua
    // `Card:add_to_deck`, which returns first for a playing card, and `Card:remove_from_deck`) and
    // debuffs this round's played cards too: those still read as played before it. (A card
    // enhanced loses its mark: `Card:set_ability`.)
    let pillar = run.blind_in_play().is_some_and(|b| crate::engine::score::debuffs_played(&b.key) && !b.disabled);
    for c in &mut fresh_deck {
        c.played_this_ante &= !(pillar && !c.debuff);
        c.face_down = false;
        c.debuff = false;
    }
    fresh_deck.sort_by_key(Card::order_key);
    fresh_deck
}

/// Whether `fresh_deck_of` can't tell which of the discarded cards marked played this ante were
/// played this round: a hand was played (it scored) and some are debuffed
fn pillar_replay_unsure(run: &RunState) -> bool {
    run.blind_in_play().is_some_and(|b| b.scored > 0.0) && run.discard_pile.iter().any(|c| c.played_this_ante && c.debuff)
}

/// The full analysis. Every option is valued on your jokers as you'd arrange them, since you
/// rearrange them for free (gap 26; in a blind too, gap 37): the analysis runs on the run with
/// them in the order the order search values them on (`order_search`, `Found::valued`: the same
/// however they're listed), each board an option leaves arranged again (`Ctx::placed`), and
/// what it says by a joker's place (the jokers' list, a sale's index) is mapped back to where
/// they sit. Each hand Best play weighs takes its own order on top (`engine::score`'s copy
/// moves, Best play's `jokers`).
pub fn analyze(run: &RunState, data: &GameData, gold: Option<&GoldReport>, opts: &Options) -> Analysis {
    // The advice is worked out on the run as the game shows it: a Stone card's rank and suit are
    // hidden (`RunState::fronts_hidden`, gap 24)
    let run = &*run.fronts_hidden();
    // With a deadline (`Options::progress`): a shop's or an open pack's first ranking is asked
    // for and held (a blind select's answer so far too, `FirstSink`), and once it is, past the
    // deadline the analysis unwinds (`progress::TimeUp`) and answers with it; the races stop at
    // the deadline wherever they are (`compare`), the steps that can't stop run on. Each says so
    // (`Analysis::time_limit`). With a work budget, the same at a count of simulated decisions
    // (`progress::Progress::with_budget`), counted from here (`progress::enter`): `Analysis::work`
    let Some(p) = opts.progress.clone().or_else(crate::progress::current) else { return analyze_ordered(run, data, gold, opts) };
    let entered = crate::progress::enter(Some(p.clone()));
    if !p.has_limit() {
        let mut a = analyze_ordered(run, data, gold, &Options { progress: Some(p.clone()), ..opts.clone() });
        drop(entered);
        a.work = Some(p.work());
        return a;
    }
    let deadline = p.deadline().unwrap_or_default();
    let held: std::sync::Arc<std::sync::Mutex<Option<Analysis>>> = Default::default();
    let first = {
        let (held, p, theirs) = (held.clone(), p.clone(), opts.first.clone());
        FirstSink(std::sync::Arc::new(move |a: Analysis| {
            *held.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(a.clone());
            p.hold_fallback();
            if let Some(t) = &theirs {
                (t.0)(a)
            }
        }))
    };
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyze_ordered(run, data, gold, &Options { progress: Some(p.clone()), first: Some(first), ..opts.clone() })));
    drop(entered);
    match out {
        Ok(mut a) => {
            a.work = Some(p.work());
            a.time_limit = TimeLimit::of(&p, deadline, &a, false);
            a
        }
        Err(e) if crate::progress::is_time_up(&*e) => {
            let mut a = held.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().expect("time is up only once an answer is held");
            a.elapsed_ms = p.elapsed().as_millis();
            a.work = Some(p.work());
            for h in a.heuristics.iter_mut() {
                if *h == FIRST_RANKING_NOTE {
                    *h = FIRST_RANKING_AT_LIMIT_NOTE;
                }
            }
            a.time_limit = TimeLimit::of(&p, deadline, &a, true);
            a
        }
        Err(e) => std::panic::resume_unwind(e),
    }
}

/// `analyze` with no deadline to meet: on your jokers as you'd arrange them (`order_search`),
/// in a blind too, but not face down (Amber Acorn's blind, `RunState::jokers_seen`)
fn analyze_ordered(run: &RunState, data: &GameData, gold: Option<&GoldReport>, opts: &Options) -> Analysis {
    let t0 = Instant::now();
    // (none where your jokers are face down: Amber Acorn's blind, valued as they sit)
    let found = run.jokers_seen().then(|| order_search(&Board::from_run(run, data), &fresh_deck_of(run), run, opts.seed, true, true)).flatten();
    // (as they sit when that's the order valued: the order advice is then the analysis's own)
    let names: Vec<String> = run.jokers.iter().map(|j| data.name(&j.key).to_string()).collect();
    // (the order advice found once; `best_order` searches only where no search ran here)
    let advice = found.as_ref().map(|f| order_advice(Some(f), &names));
    // (the order advice by your row's places, where it moves them: Best play's order for a play
    // starts from it when your row falls short)
    let advised: Option<Vec<usize>> = found.as_ref().filter(|f| f.gain >= ORDER_GAIN).map(|f| f.advice.clone());
    let advised = advised.as_deref();
    let Some(found) = found.filter(|f| f.valued.iter().enumerate().any(|(k, &i)| k != i)) else { return analyze_as_given(run, data, gold, opts, None, advice, advised) };
    let advice = order_advice(Some(&found), &names);
    let order = found.valued.clone();
    let arranged = RunState { jokers: order.iter().map(|&i| run.jokers[i].clone()).collect(), ..run.clone() };
    let searched = t0.elapsed().as_millis();
    // (a first ranking is said by your row's places too)
    let first = opts.first.clone().map(|sink| {
        let (order, advice) = (order.clone(), advice.clone());
        FirstSink(std::sync::Arc::new(move |mut a: Analysis| {
            in_your_row(&mut a, &order, &advice);
            (sink.0)(a)
        }))
    });
    let mut a = analyze_as_given(&arranged, data, gold, &Options { first, ..opts.clone() }, Some(&order), None, advised);
    in_your_row(&mut a, &order, &advice);
    a.steps_ms.insert(0, ("arrange".into(), searched));
    a.elapsed_ms = t0.elapsed().as_millis();
    a
}

/// Names as the page lists them: "A", "A and B", "A, B and C".
fn and_list(names: &[String]) -> String {
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// What the page needs to turn the pool's odds into a shop's (`ShopOdds`), with `per_rarity`
/// jokers of each rarity in the pool
fn shop_odds_of(run: &RunState, per_rarity: [usize; 4]) -> ShopOdds {
    ShopOdds {
        joker_share: run.shop_rates.joker_share(),
        slots: run.shop_rates.slots,
        reroll_cost: run.shop.as_ref().map_or(5, |s| s.reroll_cost),
        pool_by_rarity: per_rarity,
        rarity_weight: [0.0, 0.7, 0.25, 0.05],
        money_per_hand: run.money_per_hand,
        interest_amount: run.interest_amount,
        interest_cap: run.interest_cap,
    }
}

/// What an analysis of your jokers arranged says by a joker's place, said by your row's
/// (`order`: for each place of the arranged row, the place in yours), with the order advice
/// against the order as they sit (`advice`)
fn in_your_row(a: &mut Analysis, order: &[usize], advice: &OrderAdvice) {
    // the place `k` of the arranged row, in yours
    let back = |k: usize| order.get(k).copied().unwrap_or(k);
    let mut jokers: Vec<Option<JokerReport>> = vec![None; a.jokers.len()];
    for (k, r) in a.jokers.drain(..).enumerate() {
        jokers[back(k)] = Some(r);
    }
    a.jokers = jokers.into_iter().flatten().collect();
    for c in a.shop.iter_mut().chain(a.rescue.iter_mut()).chain(a.pool.iter_mut()) {
        c.sell_index = c.sell_index.map(back);
        for i in c.sell_tied.iter_mut() {
            *i = back(*i);
        }
        c.sell_tied.sort_unstable();
    }
    if let Some(p) = a.best_play.as_mut() {
        p.sell_index = p.sell_index.map(back);
        for o in p.alternatives.iter_mut() {
            o.sell_index = o.sell_index.map(back);
        }
    }
    for o in a.options.iter_mut() {
        o.sell_index = o.sell_index.map(back);
        if let Some(t) = o.then.as_mut() {
            t.sell_index = t.sell_index.map(back);
        }
        for i in o.board.removed.iter_mut() {
            *i = back(*i);
        }
    }
    // (the advice against the order as they sit: the arranged run's own says "keep")
    a.order = Some(advice.clone());
}

/// `analyze` on the jokers in the order `run` holds them; `places`: where each of them sits in
/// your row (the run as you hold it, when `run` is it arranged), for what the output says by
/// place; `advice`: the order advice already found for `run` as it sits (else `best_order`)
fn analyze_as_given(run: &RunState, data: &GameData, gold: Option<&GoldReport>, opts: &Options, places: Option<&[usize]>, advice: Option<OrderAdvice>, advised: Option<&[usize]>) -> Analysis {
    let t0 = Instant::now();
    let timing = std::env::var_os("BAV_TIMING").is_some();
    let _p = crate::progress::enter(opts.progress.clone().or_else(crate::progress::current));
    let steps = std::cell::RefCell::new(Vec::<(String, u128)>::new());
    let lap = |what: &str| {
        crate::progress::step();
        let now = t0.elapsed().as_millis();
        let mut s = steps.borrow_mut();
        let before: u128 = s.iter().map(|x| x.1).sum();
        s.push((what.to_string(), now - before));
        if timing {
            eprintln!("{now:>6} ms  {what}");
        }
    };
    let base = Board::from_run(run, data);
    // The hand in a fixed order (how you've sorted it doesn't matter, and the search breaks
    // ties by position), a face-down card placed by what you see of it (`model::fixed_order`):
    // every play is worked out on this order and mapped back to yours.
    let hand_order = crate::model::fixed_order(&run.hand);
    // Face-down cards are unknown to you, so to the advisor too: they're drawn together from the
    // unseen cards (the draw pile and themselves) as everything you can tell of them allows
    // (`sim::Hidden`: their places in both sorts, among the face-up cards and among themselves,
    // and the boss's rule), once here (the stand-ins the analysis reads) and anew in every
    // simulated round of this blind (`live_hidden`, `sim::deal_hidden`).
    let (live_hand, live_pile, live_hidden) = {
        // in a fixed order before anything random picks from it, not the game's order
        let mut pile = run.draw_pile.clone();
        pile.sort_by_key(Card::order_key);
        face_down_drawn(run, &base, &run.hand, &hand_order, &pile, opts.seed)
    };
    let dctx = desc_ctx(run);
    let fresh_deck = fresh_deck_of(run);

    // Which rounds to simulate: the one in progress (or the next blind), and the boss.
    let mut specs = Vec::new();
    if let Some(cb) = run.blind_in_play() {
        specs.push(Spec {
            label: "This blind".into(),
            blind_key: cb.key.clone(),
            blind_name: cb.name.clone(),
            // the hand as the save has it: one short since its last draw (a consumable that
            // destroyed cards) is filled by the draw after its next play or discard
            start: RoundStart {
                hand: live_hand.clone(),
                deck: live_pile.clone(),
                hidden: live_hidden.clone(),
                changes: vec![],
                hand_size: run.round_hand_size(),
                hands: run.hands_left,
                discards: run.discards_left,
                scored: cb.scored,
                target: cb.target,
                fresh: false,
                blind: cb.key.clone(),
                disabled: cb.disabled,
                juggle: 0,
                short: 0,
                keep_jokers: false, keep_uses: false,
                pool: None,
                ordered: false,
            }
            .dealt(),
            horizon: false,
        });
    }
    let next = run.blinds.iter().find(|b| matches!(b.state.as_str(), "Select" | "Upcoming")).map(|b| b.slot.clone());
    // (the next round played draws with the Juggle Tags held, none while one is in play)
    let blind_spec = |bl: &crate::save::BlindSlot| -> Spec { upcoming_spec(bl, run, &fresh_deck, if next.as_ref() == Some(&bl.slot) { run.round_start_tags() } else { 0 }) };
    let upcoming: Vec<_> = run.blinds.iter().filter(|b| matches!(b.state.as_str(), "Select" | "Upcoming")).collect();
    for (i, bl) in upcoming.iter().enumerate() {
        if !(specs.is_empty() && i == 0) && bl.slot != "Boss" {
            continue;
        }
        specs.push(blind_spec(bl));
    }
    // Every upcoming blind, for the blind overview (base board only, so it's cheap)
    let overview_specs: Vec<(String, Spec)> = upcoming.iter().map(|bl| (bl.slot.clone(), blind_spec(bl))).collect();
    // Next ante: its boss as the game draws it (`next_boss_pool`: each simulated round meets one
    // of the bosses allowed there), to see how far the board carries; its target and reach a
    // plain boss's (2× the base). None at the win ante: the run ends with its boss (gap 13).
    if let Some(pool) = next_boss_pool(run, data) {
        let ante = run.ante + 1;
        let target = crate::save::blind_amount(ante, run.blind_scaling) * 2.0 * run.ante_scaling;
        let n = pool.len();
        specs.push(Spec {
            label: format!("Ante {ante}"),
            blind_key: String::new(),
            blind_name: if n == 1 { "the one it can be".into() } else { format!("any of the {n} it can be") },
            start: RoundStart {
                hand: vec![],
                deck: fresh_deck.clone(),
                hand_size: run.hand_size,
                hands: run.round_hands,
                discards: run.round_discards,
                scored: 0.0,
                target,
                fresh: true,
                blind: String::new(),
                disabled: false,
                juggle: 0,
                hidden: None,
                changes: vec![],
                short: 0,
                keep_jokers: false, keep_uses: false,
                pool: Some(pool),
                ordered: false,
            },
            horizon: true,
        });
    }
    let ahead: Vec<Spec> = if specs.iter().any(|s| s.in_progress()) { upcoming.iter().map(|bl| blind_spec(bl)).collect() } else { vec![] };
    // This ante's blinds before its hardest round, in the shop and its packs: the ones `specs`
    // holds (the next blind), then the rest still to come (a Big Blind behind the Small)
    let before: Vec<(Spec, Option<usize>)> = if run.screen == crate::save::Screen::Shop || run.screen.in_pack() {
        let key_round = specs.iter().rposition(|s| !s.horizon).unwrap_or(0);
        let held: Vec<(Spec, Option<usize>)> = specs[..key_round].iter().enumerate().filter(|(_, s)| !s.horizon).map(|(i, s)| (s.clone(), Some(i))).collect();
        let rest: Vec<(Spec, Option<usize>)> = upcoming.iter().filter(|bl| bl.slot != "Boss" && !held.iter().any(|(s, _)| s.blind_key == bl.key)).map(|bl| (blind_spec(bl), None)).collect();
        held.into_iter().chain(rest).collect()
    } else {
        vec![]
    };
    let ctx = Ctx { run, data, base, specs, ahead, before, fresh_deck, opts: opts.clone(), removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: run.jokers_seen(), orders: Default::default() };

    lap("setup");
    let base_odds = ctx.odds(&ctx.base, &[], &[], opts.sims);
    // (your board at this ante's blinds before its hardest round, in the shop: every option the
    // ranking doesn't simulate there gets these)
    let base_before = ctx.before_odds(&ctx.base, &[], &[], &base_odds, opts.sims);
    let base_typical = ctx.typical(&ctx.base, &[], &[]);
    let rounds: Vec<Round> = ctx
        .specs
        .iter()
        .zip(&base_odds)
        .map(|(s, (p, st))| Round {
            label: s.label.clone(),
            blind: s.blind_name.clone(),
            target: s.start.target,
            p_win: *p,
            total: st.clone(),
            in_progress: s.in_progress(),
            horizon: s.horizon,
            reach: st.mean / s.start.target.max(1.0),
            unmodelled: round_unmodelled(&ctx, s),
        })
        .collect();

    lap("base odds + typical");
    let bones = ctx.base.round_saves() > 0;
    let blind_views: Vec<BlindView> = run
        .blinds
        .iter()
        .map(|bl| {
            let spec = overview_specs.iter().find(|(slot, _)| *slot == bl.slot).map(|(_, s)| s);
            let odds: Option<(f64, Stats)> = if bl.state == "Current" {
                // In progress: the simulation that starts from the real hand, draw pile and score so far
                ctx.specs.iter().position(|m| m.in_progress()).map(|i| base_odds[i].clone())
            } else {
                spec.map(|s| {
                    // reuse the main simulation where it's the same round
                    ctx.specs
                        .iter()
                        .position(|m| !m.horizon && !m.in_progress() && m.blind_key == s.blind_key && m.start.target == s.start.target)
                        .map_or_else(|| ctx.odds_one(&ctx.base, s, opts.sims), |i| base_odds[i].clone())
                })
            };
            BlindView {
                slot: bl.slot.clone(),
                name: bl.name.clone(),
                effect: boss_effect(&bl.key).map(str::to_string),
                state: bl.state.clone(),
                target: bl.target,
                p_win: odds.as_ref().map(|o| o.0),
                p_with_bones: odds.as_ref().filter(|_| bones).map(|o| o.1.p_saved),
                reward: bl.reward,
                skip_tag: bl.skip_tag.as_ref().map(|k| TagView {
                    key: k.clone(),
                    name: data.tag(k).map_or_else(|| k.clone(), |t| t.name.clone()),
                }),
                skip: None,
                reroll: None,
            }
        })
        .collect();

    lap("blind views");
    // Every joker the shop could still offer, and how many of each rarity (none in a blind's
    // quick pass: it values no shop)
    let quick_blind = opts.quick && run.screen.in_blind();
    let pool = if quick_blind { vec![] } else { shop_pool(run, data) };
    let per_rarity: [usize; 4] = [0, 1, 2, 3].map(|r| pool.iter().filter(|k| data.center(k).and_then(|c| c.rarity) == Some(r as u8)).count());
    // A blind select given a deadline holds its answer so far (`FirstSink`; past the deadline the
    // analysis answers with it, `progress::TimeUp`), as a shop holds its first ranking: here the
    // blinds' chances, what isn't made yet named in `pending` (skip-or-play and the boss reroll
    // among them: the blind is played then); again before the outlook, as the full answer but
    // for it (`assemble`, below). Each part it holds has the numbers the full analysis gives it.
    // Without a deadline none is made
    let blind_select_sink = opts.first.as_ref().filter(|_| run.screen == crate::save::Screen::BlindSelect && crate::progress::has_limit());
    if let Some(sink) = blind_select_sink {
        // (what the steps below make: the verdicts by the predicates they're valued on, the
        // board's own parts by what it holds; the joker order is given here already when your
        // row was arranged: `in_your_row`)
        let key_round = ctx.specs.iter().rposition(|s| !s.horizon).unwrap_or(0);
        let skip_or_play = skip_blind_at(&blind_views, run).is_some();
        let reroll = boss_reroll_at(&ctx, run, &blind_views, key_round).is_some();
        let n = ctx.base.jokers.len();
        let pending = [
            (n > 0).then_some("your jokers' shares"),
            (n > 1 && places.is_none()).then_some("the joker order"),
            Some("the hands that score"),
            (!run.consumables.is_empty()).then_some("your consumables"),
            // (every tarot the shops can offer, outside a blind's quick pass: `tarot_values`)
            Some("the tarots' values"),
            (!pool.is_empty()).then_some("the jokers the shop can offer"),
            Some("what By Ante 8 assumes"),
            skip_or_play.then_some("skip or play"),
            reroll.then_some("the boss reroll"),
            Some("the outlook"),
        ]
        .into_iter()
        .flatten()
        .map(str::to_string)
        .collect();
        (sink.0)(Analysis {
            schema_version: 1,
            deck: run.deck.clone(),
            stake: run.stake,
            ante: run.ante,
            screen: format!("{:?}", run.screen),
            dollars: run.dollars,
            joker_slots: run.joker_slots,
            rounds: rounds.clone(),
            typical_hand: base_typical.clone(),
            hand_mix: vec![],
            jokers: vec![],
            order: None,
            shop: vec![],
            rescue: vec![],
            blinds: blind_views.clone(),
            shop_tie: None,
            options: vec![],
            options_round: key_round,
            tarots: vec![],
            long_assumptions: String::new(),
            outlook: None,
            style_groups: archetypes().into_iter().map(|(n, m, _)| (n.to_string(), m.iter().map(|k| k.to_string()).collect())).collect(),
            pool: vec![],
            shop_odds: shop_odds_of(run, per_rarity),
            best_play: None,
            gold: gold.map(|g| GoldSummary { have: g.have_gold, total: g.total, this_run_counts: run.stake >= 8 }),
            caveats: run.snapshot.caveats.clone(),
            heuristics: analysis_notes(&ctx, run, false, false, false, false),
            save_age_secs: run.snapshot.age_secs,
            live: run.snapshot.live,
            order_tips: vec![],
            pending,
            elapsed_ms: t0.elapsed().as_millis(),
            work: None,
            steps_ms: steps.borrow().clone(),
            time_limit: None,
        });
    }
    // Contributions
    let n = ctx.base.jokers.len();
    let idx: Vec<usize> = (0..n).collect();
    let contrib = par_map(&idx, |&i| {
        // (what's left as you'd arrange it: `Ctx::placed`)
        let b = ctx.placed(without(&ctx.base, i));
        let removed = [&ctx.base.jokers[i]];
        let t = ctx.typical(&b, &[], &removed);
        let o = ctx.odds(&b, &[], &removed, opts.sims);
        // (this ante's blinds before its hardest round: a sale's, for the shop ranking)
        let before = ctx.before_odds(&b, &[], &removed, &o, opts.sims);
        (t, o, before)
    });
    let jokers: Vec<JokerReport> = (0..n)
        .map(|i| {
            let j = &ctx.base.jokers[i];
            let sj = &run.jokers[i];
            let (t, o, _) = &contrib[i];
            let share = if base_typical.mean > 0.0 { 1.0 - t.mean / base_typical.mean } else { 0.0 };
            JokerReport {
                key: j.key.clone(),
                name: data.name(&j.key).to_string(),
                rarity: rarity(data, &j.key),
                edition: j.edition,
                roles: roles(j),
                score_share: share,
                p_win_if_removed: o.iter().zip(&base_odds).map(|((p, _), (bp, _))| p - bp).collect(),
                eternal: sj.eternal,
                perishable: sj.perishable,
                rental: sj.rental,
                debuff: j.debuff,
                note: joker_note(&j.key),
                desc: describe(&j.key, &sj.ability, &dctx),
                missing_gold: gold.is_some_and(|g| g.is_missing(&j.key)),
            }
        })
        .collect();

    lap("contributions");
    // (your row arranged: the order advice against it as it sits is `in_your_row`'s)
    let order = if places.is_some() { None } else { advice.or_else(|| best_order(&ctx)) };
    // Which hands carry the points, from the hardest round (usually the boss), played from the
    // start: a round in progress is near its end (hands and discards spent, a target nearly
    // reached), which says how this round ends, not which hands your run scores with
    let hand_mix: Vec<HandShare> = ctx
        .specs
        .iter()
        .rfind(|s| !s.horizon)
        .map(|spec| {
            let spec = &fresh_round(spec, run, &ctx.fresh_deck);
            sim::round_hand_mix(&ctx.base, &spec.start, opts.sims.min(200), opts.seed)
                .into_iter()
                .map(|(h, share, played, mean)| HandShare { hand: h.name().to_string(), share, played, mean })
                .collect()
        })
        .unwrap_or_default();
    let missing = |k: &str| gold.is_some_and(|g| g.is_missing(k));

    lap("order + hand mix");
    // Shop jokers (and an open Buffoon pack): each the card on offer (`Offer`)
    let mut offers: Vec<Offer> = Vec::new();
    if let Some(shop) = &run.shop {
        for j in &shop.jokers {
            offers.push(Offer { joker: Joker::from_save(j, data), cost: j.cost, rental: j.rental, perishable: j.perishable, sells: shop_sells(j), ability: j.ability.clone(), from_pack: false });
        }
    }
    for c in run.open_pack.iter().filter(|c| c.set == "Joker") {
        if let Some(j) = Joker::from_pack(c, data) {
            offers.push(Offer { joker: j, cost: 0, rental: c.rental, perishable: c.perishable, sells: value::sell_value(c.cost, c.rental), ability: c.ability.clone(), from_pack: true });
        }
    }
    // Every joker the shop could still offer (`pool`, `per_rarity`: above)
    let joker_share = run.shop_rates.joker_share();
    let slots = run.shop_rates.slots.max(1) as i32;
    let candidates: Vec<Joker> = pool.iter().filter_map(|k| Joker::from_key(k, data)).collect();
    // The jokers a round changes, grown or faded as the simulated player's rounds leave them
    // (`value::Growths`): yours to Ante 8, and every one the shop could offer or offers now
    let keys: Vec<&str> = pool.iter().map(String::as_str).chain(offers.iter().map(|o| o.joker.key.as_str())).collect();
    let growths = growths_for(&ctx, &keys);
    lap("growth");
    // Your jokers' growth measured again on runs played to the round's goals (`played_for`)
    let growths = played_for(&ctx, &hand_mix, growths, &pool, per_rarity);
    lap("growth played for");
    // By Ante 8: every board projected to then, valued in one measure (see `value`). Built before
    // the jokers on offer are, so the joker one replaces is chosen by it (`evaluate_candidate`)
    let lr = value::LongRun::new(&ctx, &hand_mix, &growths, &pool, per_rarity, None);
    let (antes_left, top_hand, l0, full) = (lr.antes_left, lr.top_hand, lr.l0, lr.full);
    // What giving up each of your jokers leaves, by the shop ranking's measure (`swap_measure`):
    // its rounds simulated without it (as a pool joker's are with it: what a joker does outside
    // a hand, Burglar's hands, Drunkard's discard, Mr. Bones' save, shows there) and a typical
    // find in its place by Ante 8, its sale counted (a lost round counted at the chance told from
    // none, as the race counts it). A joker that can't make room (eternal; one whose sale
    // frees no slot: `Board::sale_frees_slot`) ranks last. The pool's screen tries only the joker whose removal leaves
    // most; the outlook gives up the same.
    let key_round = ctx.specs.iter().rposition(|s| !s.horizon).unwrap_or(0);
    if !quick_blind {
        let find = lr.stand_in(1.25, 0.0, 0.0);
        let ranks = par_map(&idx, |&i| {
            if run.jokers[i].eternal || !ctx.base.sale_frees_slot(i) {
                return f64::MIN;
            }
            swap_measure(&ctx, &contrib[i].1, &base_odds, lr.long_of(&find, Some(i), 0, false) / l0, without(&ctx.base, i).round_saves())
        });
        let _ = ctx.removal_rank.set(ranks);
    }
    lap("removal");
    let shop = par_map(&offers, |o| evaluate_candidate(&lr, o.joker.clone(), o.cost, o.rental, &base_odds, base_typical.mean, opts.sims, true))
        .into_iter()
        .map(|mut c| {
            c.missing_gold = missing(&c.key);
            c
        })
        .collect();

    lap("shop jokers");
    let screen_base = ctx.typical_n(&ctx.base, &[], &[], SCREEN_DEALS).mean;
    let screened = par_map(&candidates, |j| evaluate_candidate(&lr, j.clone(), cost(data, &j.key), false, &base_odds, screen_base, opts.screen_sims, false));
    lap("screen pool");
    let mut order_idx: Vec<usize> = (0..screened.len()).collect();
    order_idx.sort_by(|&a, &b| rank_value(&screened[b], key_round).total_cmp(&rank_value(&screened[a], key_round)));
    let top: Vec<Joker> = order_idx.iter().take(opts.rescue_top).map(|&i| candidates[i].clone()).collect();
    let mut rescue: Vec<Candidate> = par_map(&top, |j| evaluate_candidate(&lr, j.clone(), cost(data, &j.key), false, &base_odds, base_typical.mean, opts.sims, false));
    for c in &mut rescue {
        c.missing_gold = missing(&c.key);
        let r = data.center(&c.key).and_then(|x| x.rarity).unwrap_or(1) as usize;
        let rarity_p = [0.0, 0.7, 0.25, 0.05][r.min(3)];
        let per_card = joker_share * rarity_p / per_rarity[r.min(3)].max(1) as f64;
        c.per_shop = Some(1.0 - (1.0 - per_card).powi(slots));
    }
    rescue.sort_by(|a, b| rank_value(b, key_round).total_cmp(&rank_value(a, key_round)));
    lap("refine top");
    let mut pool_entries: Vec<Candidate> = screened
        .iter()
        .map(|c| {
            let mut c = rescue.iter().find(|r| r.key == c.key).cloned().unwrap_or_else(|| c.clone());
            c.missing_gold = missing(&c.key);
            let r = data.center(&c.key).and_then(|x| x.rarity).unwrap_or(1) as usize;
            let per_card = joker_share * [0.0, 0.7, 0.25, 0.05][r.min(3)] / per_rarity[r.min(3)].max(1) as f64;
            c.per_shop = Some(1.0 - (1.0 - per_card).powi(slots));
            c
        })
        .collect();
    // Game text for every joker shown: a card on offer's own (the shop's or the open pack's,
    // `Offer::ability`), else a fresh one from its config
    let fill = |list: &mut Vec<Candidate>, own: &[Offer]| {
        for (i, c) in list.iter_mut().enumerate() {
            let ab = own
                .get(i)
                .map(|o| o.ability.clone())
                .filter(|a| a.is_object())
                .or_else(|| data.center(&c.key).map(|x| crate::engine::joker::ability_from_config(&x.config)))
                .unwrap_or_default();
            c.desc = describe(&c.key, &ab, &dctx);
        }
    };
    let mut shop = shop;
    fill(&mut pool_entries, &[]);
    fill(&mut shop, &offers);
    fill(&mut rescue, &[]);
    // The long run of a joker bought (on offer, or one the shops could offer): with the joker
    // it replaces sold (`evaluate_candidate`) while your slots are still full by Ante 8 (a
    // perishable that runs out makes room), at least what it's worth to sell it later for a
    // typical find (`floor_for`: `sells`, what it sells for), unless it's eternal: then its
    // slot is held for good, against what a strong Ante 8 board holds there (`slot_held`)
    let long_mult = |lr: &value::LongRun, c: &Candidate, j: &Joker, rental: bool, eternal: bool, sells: i64| -> Option<(f64, Option<f64>)> {
        let negative = j.edition == Some(Edition::Negative);
        let sell = if full && !negative { c.sell_index } else { None };
        if full && sell.is_none() && !negative {
            return None;
        }
        let v = lr.ratio(lr.long_of(j, sell, c.cost, rental), sell);
        Some(if eternal { (v * lr.slot_held(j, v, 0), Some(v)) } else { (v.max(lr.floor_for(c.cost, sells, rental, j, sell)), None) })
    };
    // (on a long run: this one, and again where money past the cap is counted, below)
    let offer_longs = |lr: &value::LongRun, shop: &mut [Candidate]| {
        for (c, o) in shop.iter_mut().zip(&offers) {
            if let Some((m, held)) = long_mult(lr, c, &o.joker, o.rental, o.joker.eternal, o.sells) {
                (c.long_mult, c.long_held) = (Some(m), held);
            }
        }
        // A perishable that runs out before Ante 8 is gone by then (the joker sold for it was
        // still picked by the measure above, its long run with it): it's held until it runs out,
        // its price, rent and sale paid, then a typical find takes its slot (`held_for`). Gros
        // Michel leaves something: if it breaks (1 in 6
        // at the end of each round, card.lua) Cavendish joins the shop pool, and it can take the
        // slot Gros Michel leaves.
        for (c, o) in shop.iter_mut().zip(&offers) {
            let (j, rental, sells) = (&o.joker, &o.rental, &o.sells);
            let Some(r) = o.perishable.filter(|&r| (r as f64) < 3.0 * antes_left) else {
                continue;
            };
            let unlock = (c.key == "j_gros_michel" && !run.pool_flags.iter().any(|f| f == "gros_michel_extinct"))
                .then(|| Joker::from_key("j_cavendish", data))
                .flatten()
                .map(|cav| {
                    let p_break = 1.0 - (1.0 - (run.probability_normal / 6.0).min(1.0)).powi(r as i32);
                    let per_card = joker_share * 0.7 / (per_rarity[1] + 1) as f64;
                    let per_shop = 1.0 - (1.0 - per_card).powi(slots);
                    let p_seen = 1.0 - (1.0 - per_shop).powf((3.0 * antes_left - 1.0).max(0.0));
                    let sold = c.sell_index;
                    let m = lr.ratio(lr.long_of(&cav, sold, cost(data, "j_cavendish"), false), sold);
                    let note = format!("if it breaks ({:.0}% in its {r} rounds), Cavendish (×3 Mult) joins the shop pool: {:.0}% you'd see it by Ante 8 (no rerolls counted), ×{m:.2} by Ante 8 with it", p_break * 100.0, p_seen * 100.0);
                    (p_break * p_seen * (m - 1.0).max(0.0), note)
                });
            // (held until it runs out, its rent paid, then a typical find in its slot: `held_for`,
            // with the joker it replaces sold as `long_mult` has it)
            let sell = if full && j.edition != Some(Edition::Negative) { c.sell_index } else { None };
            let held = lr.held_for(c.cost, *sells, *rental, j, sell, r as f64);
            c.long_mult = Some(held * (1.0 + unlock.as_ref().map_or(0.0, |u| u.0)));
            // (written again on the long run the value is read on: one from an earlier pass
            // dropped)
            if let Some((_, note)) = unlock {
                let mut parts: Vec<String> = c.note.take().map_or(vec![], |n| n.split(" · ").filter(|s| !s.starts_with("if it breaks (")).map(str::to_string).collect());
                parts.push(note);
                c.note = Some(parts.join(" · "));
            }
        }
    };
    offer_longs(&lr, &mut shop);
    // (two on screen bought together: simulated once, valued on each long run, `pair_options`; after the singles' By
    // Ante 8, which a pair's eternals are charged on: `pair_held`)
    let mut pairs = pair_sims(&ctx, &lr, run, data, &base_odds, &shop, &offers);
    // (a sale that gives up a Gold sticker, as a single's says it: below)
    if run.stake >= 8 {
        for p in pairs.sims.iter_mut() {
            p.notes.extend([p.plan.1, p.plan.3].into_iter().flatten().filter(|&i| missing(&ctx.base.jokers[i].key)).map(|i| format!("★ {} has no Gold sticker yet: selling it gives that up this run", data.name(&ctx.base.jokers[i].key))));
        }
    }
    // Selling a joker that has no Gold sticker yet, on a Gold Stake run: say so (not weighed)
    if run.stake >= 8 {
        for c in shop.iter_mut() {
            if let Some(i) = c.sell_index.filter(|&i| missing(&ctx.base.jokers[i].key)) {
                let note = format!("★ {} has no Gold sticker yet: selling it gives that up this run", data.name(&ctx.base.jokers[i].key));
                c.note = Some(c.note.take().map_or(note.clone(), |n| format!("{n} · {note}")));
            }
        }
    }
    lap("offers by ante 8");
    // the rent a round of your board
    let board_rent = board_rent(run);
    let base_reach = base_odds.get(key_round).zip(ctx.specs.get(key_round)).map_or(0.0, |(o, sp)| o.1.mean / sp.start.target.max(1.0));
    // What the long run counts, its numbers read on `lr` (the one the options are valued on)
    let long_text = |lr: &value::LongRun| -> String {
        let flow_now = lr.project(&|_| true, run.dollars).flow;
        let (levels_per_ante, planet_levels) = lr.levels_for(run.dollars + flow_now, flow_now);
        let (finds_now, slots_now) = lr.your_finds();
        let line_now = lr.line;
        let planet_levels = planet_levels.round() as i64;
        format!(
            "Your board projected {antes_left:.1} antes ahead: growing jokers grown (those that grow from shop events, Red Card and Flash Card, by one pack skip and one reroll an ante, plus 1 per pack's or reroll's price above the interest line, at most 5 an ante, all on the one that grows most per dollar; those a round changes as the simulated player's rounds at this ante's blind sizes leave them), fading ones faded, perishables that run out and jokers those rounds use up dropped, {} +{planet_levels} levels (about {levels_per_ante:.1} per ante with your money), empty slots filled with stand-in jokers (×1.5, +60 Chips or +15 Mult, in proportion to how often your shop pool offers each type) as far as the money pays for them at ${:.1} each (a typical find's price; money for part of one gives that part of its effect, a slot with no money for it stays empty; heuristic), ante by ante: the money you hold up to the interest line (${line_now:.0}, past which interest stops growing; a debt paid back first; what's above it buys planets, rerolls and packs), and each round the jokers' money less rent, this ante's blind reward, the interest on what's left and what a round pays besides the jokers that pay money (hands and discards left, the cards' money), each find bought once the money's there: the typical find an option is compared with in its slot, then the empty slots, then the finds put in place of jokers let go (on your board it pays for {finds_now:.1} of the {slots_now:.0} empty slots left beside the one an option takes), then the planets from what's left; what the walk leaves at the end, more or less than on your board, buys or costs planets for that hand (~$12 a level; heuristic). Each option is compared with a typical find (×1.25) in its slot, on whole simulated rounds, with the money it leaves you: its price, what selling a joker gives back or a money card gives (up to the interest line it's in the money held, on the same walk, with its interest; above it spent once: ~$4 a pack skip or a reroll at its cost when a joker grows from them (Red Card, Flash Card), else ~$12 a level of your main hand, and ~$4 a planet for Constellation; money counts for less the more you have (the next dollar is worth about half at $20)), and $9 less money held every ante per rental; the jokers add the money a round won pays on the board held against your board, and yours against it without the jokers that pay money, each on the same rounds of this ante's plain blinds won by both (scoring, discards, the round's end, hands left; counted past $0.5 an ante and 2 standard errors), to the money held every ante, with what they pay besides a round's play (Rocket's raises at the bosses ahead, Egg's sell value); To the Moon's interest is paid each round on the money the walk holds then, $1 more per $5 up to the interest line for each To the Moon the projected board keeps; past the most levels planets can add, it's counted on the money you hold now. Your sellable jokers are let go by then where that is clearly more on the projection's rounds, decided one by one against those already let go: replaced by a typical find in their place, or sold outright (no find: the sale counted once, its slot left empty to Ante 8, a Negative's gone with it; not modelled: the copy a charged Invisible Joker makes as it's sold, its slot counted as any other's), whichever leaves more, their money (income, rent) gone with them; selling one now is an option of its own (its rounds without it, its sale, the run with it let go, and the round's rent and money it would be held for when the projection lets it go anyway; its ×1.00 is keeping it), and a sellable option is never valued below its fallback plan: holding it an ante (a perishable until it runs out), then selling it for a typical find in its slot bought on that walk, counting its price, its rent and money while held (not what it scores then) and its sale; that plan itself comes out below ×1.00 where those cost more than they pay; eternal ones stay, however weak; one on offer can't make room later, so it counts less the more eternals you hold (as your second eternal or later: read against what a strong Ante 8 board holds in the slot it takes for good; a heuristic, the analysis' notes). ×1.00 = as good as a typical find in its slot, as far as your money pays for one.",
            top_hand.map_or("your main hand", |h| h.name()),
            lr.find_price()
        )
    };
    // Whether money past the planet-level cap moves anything here: in a shop or an open pack, a
    // board the long run projects (yours without a joker you could sell, during keep-or-let-go or
    // as it keeps or lets them go; with a joker on offer, with a voucher's round) holds a
    // different amount past it every ante than yours, in whole dollars
    // (`LongRun::past_reached`); then the long run is built again counting what it buys, below
    let in_shop_or_pack = run.screen == crate::save::Screen::Shop || run.screen.in_pack();
    let past_counted = in_shop_or_pack && {
        let bought: Vec<(Joker, Option<usize>, bool)> = shop.iter().zip(&offers).map(|(c, o)| (o.joker.clone(), if full && o.joker.edition != Some(Edition::Negative) { c.sell_index } else { None }, o.rental)).collect();
        let rounds: Vec<(i64, i64, i64)> = run.shop.iter().flat_map(|s| &s.vouchers).filter_map(|v| {
            let mut after = run.clone();
            crate::plan::apply_voucher(&mut after, &v.key, data).then(|| voucher_gain(run, &after, v.cost)).flatten().map(|g| g.round()).filter(|m| *m != (0, 0, 0))
        }).collect();
        lr.past_reached(&bought, &rounds)
    };
    let past_cap_now = value::Spending::starts_at(&lr);
    // which of your jokers the long run lets go here, and what selling one does that isn't
    // modelled; what money past the cap buys, where it's counted (`past_counted`)
    let long_note_on = |lr: &value::LongRun| -> String {
        let let_go: Vec<String> = (0..ctx.base.jokers.len())
            .filter(|&i| lr.is_let_go(i))
            .map(|i| {
                let name = data.name(&ctx.base.jokers[i].key);
                if lr.is_sold(i) {
                    let notes = sale_unmodelled(&ctx, i);
                    if notes.is_empty() { format!("{name} sold") } else { format!("{name} sold ({})", notes.join("; ")) }
                } else {
                    format!("{name} replaced")
                }
            })
            .collect();
        let text = long_text(lr);
        let note = if let_go.is_empty() { text } else { format!("{text} Let go by then here: {}.", let_go.join(", ")) };
        // (the walk of what money past the cap buys reads the slots of your jokers that run out
        // free from its first shop: `Spending::with_running_out`)
        let note = if lr.runs_out.is_empty() {
            note
        } else {
            let names: Vec<String> = lr.runs_out.iter().map(|&i| data.name(&ctx.base.jokers[i].key).to_string()).collect();
            format!("{note} Above ${past_cap_now:.0} held, what money buys in rerolls counts the slots of {} as empty from the next shop on, as they wear off (perishables, sold then) or are used up before Ante 8 (heuristic).", and_list(&names))
        };
        if past_counted {
            format!("{note} Past ${past_cap_now:.0} (the interest line + $30, where money buys no more planets), the money a joker pays or a rental's rent takes every ante to Ante 8 counts as the rerolls and packs it buys or costs, as money you hold there does (heuristic).")
        } else {
            note
        }
    };
    let long_note = long_note_on(&lr);
    // Your jokers a find may take the place of on every walk of what money buys (`Start::owned`;
    // the queue's "One estimate of what money buys"): not an Eternal one, which can't be sold,
    // nor one whose sale frees no slot (card.lua `Card:can_sell_card`, `Board::sale_frees_slot`),
    // each its place in your row and itself: its scores against your board without it in
    // `round` as `x` reads its chance there and its mean over yours (the contribution pass, read
    // as a sale's are; `Owned::ratio` is 1 over it), its sale's money, its rent a round and its
    // money a round on `lr`'s rounds (both stop with the sale)
    let swappable: Vec<usize> = (0..run.jokers.len()).filter(|&i| !run.jokers[i].eternal && ctx.base.sale_frees_slot(i)).collect();
    let owned_in = |lr: &value::LongRun, round: usize, x: &dyn Fn(f64, f64) -> f64| -> Vec<(usize, Owned)> {
        let mean = base_odds.get(round).map_or(0.0, |o| o.1.mean).max(1e-9);
        swappable
            .iter()
            .filter_map(|&i| contrib[i].1.get(round).map(|(p, st)| (i, Owned { ratio: 1.0 / x(*p, st.mean / mean).max(1e-3), sells: run.jokers[i].sell_value as f64, rent: rent_of(run.jokers[i].rental), money: lr.owned_round_money(i), interest: interest_of(&ctx.base, i) })))
            .collect()
    };
    // (in a walk that reads chances in `round`, `Kept::Chances` on your board's scores there read
    // on `n` rounds: each one's multiplier its chance without it gives there, as the shop
    // ranking's survival reads them)
    let owned_chances = |lr: &value::LongRun, round: usize, n: usize| -> Vec<(usize, Owned)> {
        let scores = Scores::of(&ctx, round, &base_odds);
        owned_in(lr, round, &|p, m| scores.ratio_for(p, n, Some(m)))
    };
    let shop_odds = shop_odds_of(run, per_rarity);
    // The options, each valued up to what money past the planet-level cap buys (`Spending`, which
    // reads every value here) and the ranking: worked out twice where a first ranking is asked
    // for (`first`, `FirstSink`), on the pool as screened, before every pool joker's By Ante 8
    // value, every tarot's and every planet's are there. `first` keeps the options that read none
    // of those (`FIRST_KINDS`) and names the others (`Valued::later`); nothing else differs, so an
    // option of the first ranking has the numbers the full one gives it.
    let valued = |first: bool, pool_entries: &[Candidate], lr: &value::LongRun, row_sale: Option<&RowCreateSale>| -> Valued {
        // (on the long run given: this one, or the one that counts money past the cap, below)
        let (l0, skip) = (lr.l0, lr.event(RunEvent::SkipPack));
        let skip_note = if skip > 1.0 { format!(" · or skip it for {} (×{skip:.2} by Ante 8)", lr.event_note(RunEvent::SkipPack)) } else { String::new() };
        // Money cards are planned from your board's next-ante reach (`base_odds`): one you hold,
        // and one on offer bought to hold (`shop_hold_plans`), so it's planned alike once held
        let hz_reach = ctx.specs.iter().position(|x| x.horizon).and_then(|h| base_odds.get(h).zip(ctx.specs.get(h))).map_or(0.0, |(o, sp)| o.1.mean / sp.start.target.max(1.0));
        // (your jokers to swap on the walks from your board that read a value of your board's,
        // in those walks' units: `Yours`)
        let yours = {
            let hz = ctx.specs.iter().position(|x| x.horizon);
            // (at the next ante's boss its reach there over your board's: each one's scores there
            // against your board without it, as next-ante strength reads them)
            let reach = hz.map_or(vec![], |h| owned_in(lr, h, &|_, m| m));
            // (in the shop ranking's round its chance there, read as the shop ranking's survival
            // reads it: `Kept::Chances` on your board's scores there, each one's multiplier its
            // chance without it gives there, `owned_chances`)
            let chance = if first { vec![] } else { owned_chances(lr, key_round, ctx.opts.sims) };
            let kept = (!first).then(|| Kept::Chances(Scores::of(&ctx, key_round, &base_odds)));
            Yours { reach: (BoardChange::default().owned(&reach, 1.0), replaced_ratios(pool_entries, &reach)), chance: (BoardChange::default().owned(&chance, 1.0), replaced_ratios(pool_entries, &chance)), kept }
        };
        let shop_holds = shop_hold_plans(lr, run, data, pool_entries, hz_reach, &yours);
        let (mut options, mut tarots) = shop_options(&ctx, lr, run, data, pool_entries, &base_odds, key_round, per_rarity, joker_share, &shop, &offers, &pairs, &shop_holds, first, &yours, row_sale);
        // A money card you hold that pays more held to a shop ahead (`hold_plan`; of two, the one
        // worth more held, the other held as well isn't: not modelled): used there in every
        // option's walks but the one using it now, whose long run is then against holding it.
        // From your board's next-ante reach (`hz_reach`, above), which the first ranking has too,
        // so both rankings hold it alike
        let held_money: Option<(String, HeldMoney)> = run
            .consumables
            .iter()
            .filter_map(|c| hold_plan(lr, pool_entries, hz_reach, Pays::of(data, run, &c.key)?, run.dollars, &yours).map(|h| (c.key.clone(), h)))
            .max_by(|a, b| (a.1.worth - a.1.pays.paid(run.dollars, 0.0)).total_cmp(&(b.1.worth - b.1.pays.paid(run.dollars, 0.0))).then(b.0.cmp(&a.0)));
        let uses_held = |o: &ShopOption| held_money.as_ref().is_some_and(|(k, _)| o.kind == "tarot" && o.cost == 0 && o.key.as_deref() == Some(k.as_str()) && o.label.ends_with("(you have it)"));
        // the money card an option's walks hold and use ahead: its own, bought to hold, or yours
        // (a shop's bought to hold: yours held as well isn't, not modelled)
        let card_of = |o: &ShopOption| o.hold.or_else(|| held_money.as_ref().filter(|_| !uses_held(o)).map(|h| h.1));
        // (holding a money card: what it's worth held, as money now, and the slot it takes until
        // it's used, `Gain::slot_rounds`)
        let held_gain = |h: &HeldMoney| Gain { money: h.worth, slot_rounds: h.at as f64, ..Default::default() };
        // (yours used now says where holding it pays more instead, and leaving says to hold it)
        let mut held_name: Option<String> = None;
        if let Some((k, h)) = &held_money {
            let name = run.consumables.iter().find(|c| &c.key == k).map_or("it", |c| c.name.as_str());
            for o in options.iter_mut().filter(|o| uses_held(o)) {
                o.note = format!("{} · or hold it: {}", o.note, hold_note(run, h));
            }
            held_name = Some(name.to_string());
        }
        // (a money consumable, whatever it pays now: valued by its money, `Pays`)
        let money_card = |o: &ShopOption| o.kind == "tarot" && o.key.as_deref().is_some_and(|k| Pays::of(data, run, k).is_some());
        let mut later = vec![];
        // (the kinds the first ranking holds: kept here, so the rest isn't worked out twice, and
        // again at the end, over the options made below too)
        let kinds_first = |options: &mut Vec<ShopOption>, later: &mut Vec<String>| {
            options.retain(|o| {
                let keep = FIRST_KINDS.contains(&o.kind.as_str());
                if !keep {
                    later.push(o.label.clone());
                }
                keep
            })
        };
        if first {
            kinds_first(&mut options, &mut later);
            // (a money card on offer bought to hold: made with the tarots' values, so left for
            // the full ranking, which makes it where it has a plan)
            later.extend(shop_holds.iter().map(|(name, _)| format!("{name} · hold it")));
        } else {
            lap("shop options");
        }
        // Planets and money cards, with the money they cost or give
        let long_idx: Vec<usize> = options.iter().enumerate().filter(|(_, o)| o.kind == "planet" || o.money_gain > 0.0 || money_card(o)).map(|(i, _)| i).collect();
        let long_opts: Vec<Option<f64>> = par_map(&long_idx, |&i| {
            let o = &options[i];
            // (one bought to hold to a shop ahead: what that's worth as money now, and the slot it
            // takes; yours used now: against holding it there)
            let mut g = Gain::money(o.money_after - run.dollars);
            if let Some(h) = &o.hold {
                let held = held_gain(h);
                return Some(lr.value(&Gain { money: g.money + held.money, ..held }));
            }
            if uses_held(o) && let Some((_, h)) = &held_money {
                return Some(lr.value(&g) / lr.value(&held_gain(h)).max(1e-9));
            }
            if o.kind == "planet" {
                let hand = o.key.as_ref().and_then(|k| data.center(k)).and_then(|c| c.config.get("hand_type")).and_then(|v| v.as_str()).and_then(crate::engine::HandType::from_name);
                g.planets.push((hand?, 1.0));
            }
            Some(lr.value(&g))
        });
        for (i, m) in long_idx.into_iter().zip(long_opts) {
            options[i].long_mult = m;
        }
        let base_reach_now = base_odds.get(key_round).zip(ctx.specs.get(key_round)).map_or(0.0, |(o, sp)| o.1.mean / sp.start.target.max(1.0));
        // Random jokers (Judgement, rerolls, Buffoon packs): the best one seen, and one you
        // don't want is sold (or the pack skipped), so a draw is worth at least a typical find
        // (×1.00). Its price comes off as one-off money; a reroll is also the event Flash Card
        // grows from (`Gain::rerolls`).
        let mut rng = crate::engine::Rng::new(opts.seed ^ 0x10ae);
        for o in options.iter_mut() {
            let size = o.key.as_deref().and_then(|k| pack_size(data, k));
            let (cards, share) = match (o.kind.as_str(), o.key.as_deref(), size) {
                ("tarot", Some("c_judgement"), _) => (1, 1.0),
                ("reroll", _, _) => (run.shop_rates.slots.max(1) as usize, joker_share),
                ("pack", _, Some((extra, _))) if o.label.contains("Buffoon") => (extra, 1.0),
                _ => continue,
            };
            let is_pack = o.kind == "pack";
            let is_judgement = o.kind == "tarot" && o.key.as_deref() == Some("c_judgement");
            // Full-row Judgement (`run.jokers.len() >= run.joker_slots`): its `next_strength` is
            // already set from `TarotValue::reach` (same draw as its pack note) and its `long_mult`
            // is set from `tarot_long` below; here we only set `o.reach` (this ante's key round)
            // when a slot-freeing sale exists, and skip entirely when none does.
            if is_judgement && (run.jokers.len() as i64) >= run.joker_slots {
                if let Some(rs) = row_sale {
                    let mut jrng = crate::engine::Rng::new(opts.seed ^ 0x10ae ^ 0x4a55);
                    o.reach = Some(reach_draw(&rs.pool, key_round, rs.without_reach, 1, 1.0, f64::INFINITY, &mut jrng));
                }
                continue;
            }
            let mega = is_pack && size.is_some_and(|(_, choose)| choose > 1);
            // a one-pick pack can be skipped instead of picking (a Mega pack: instead of its second pick)
            let draw = long_draw(pool_entries, cards, share, if is_pack && !mega { skip } else { 1.0 }, &mut rng);
            // a reroll's jokers still have to be paid for; a pack's are free
            let budget = if o.kind == "reroll" { (run.dollars - o.cost as f64).max(0.0) } else { f64::INFINITY };
            o.reach = Some(reach_draw(pool_entries, key_round, base_reach_now, cards, share, budget, &mut rng));
            if let Some(hz) = ctx.specs.iter().position(|x| x.horizon) {
                let base_hz = base_odds.get(hz).map_or(0.0, |o| o.1.mean / ctx.specs[hz].start.target.max(1.0));
                if base_hz > 0.0 {
                    o.next_strength = Some(reach_draw(pool_entries, hz, base_hz, cards, share, budget, &mut rng) / base_hz);
                }
            }
            // A Mega pack's second pick is worth at least its sell value (take it and sell it):
            // about $2.50 for an average joker, or skipping the pack instead, whichever is more
            let rerolls = if o.kind == "reroll" { 1.0 } else { 0.0 };
            let mut price = lr.value(&Gain { money: if mega { 2.5 } else { 0.0 } - o.cost as f64, rerolls, ..Default::default() });
            if mega && skip > 1.0 {
                price = price.max(lr.value(&Gain::money(-(o.cost as f64)).with_event(RunEvent::SkipPack, 1.0)));
            }
            o.long_mult = Some(draw * price);
            if is_pack {
                o.note.push_str(&skip_note);
            } else if rerolls > 0.0 && lr.event(RunEvent::Reroll) > 1.0 {
                o.note = format!("{} · {}", o.note, lr.event_note(RunEvent::Reroll));
            }
        }
        // Tarots: a changed deck is permanent, so it's projected like everything else; money
        // tarots through money; Judgement, Wraith and The Soul as random jokers (on a full row,
        // committing to selling `row_sale` first, floored at `lr.sold_now(s)` on a dud). Arcana
        // packs take the best card in them, or the skip.
        let tarot_long: Vec<f64> = par_map(&tarots, |t| {
            // one no option takes as its own value on the screen's rounds (`TarotBudget`)
            let rounds = if valued_singly(run, &t.key) { value::TAROT_ROUNDS } else { TAROT_SCREEN_LONG };
            // Every deck change through one valuation: its score, what its cards earn, and the
            // planets of any Blue Seal cards it adds (`TarotValue::deck_long`; Immolate's $20 comes
            // with its deck change)
            if let Some(v) = t.deck_long(lr, if t.spectral { t.money_gain } else { 0.0 }, rounds) {
                v
            } else if t.money_gain > 0.0 {
                lr.value(&Gain::money(t.money_gain))
            } else if t.key == "c_judgement" {
                match row_sale {
                    Some(rs) => {
                        let floor = lr.sold_now(rs.index).unwrap_or(1.0);
                        long_draw(&rs.pool, 1, 1.0, floor, &mut crate::engine::Rng::new(opts.seed ^ 0x1d6e))
                    }
                    None if (run.jokers.len() as i64) >= run.joker_slots => 1.0,
                    None => long_draw(pool_entries, 1, 1.0, 1.0, &mut crate::engine::Rng::new(opts.seed ^ 0x1d6e)),
                }
            } else if t.key == "c_black_hole" {
                lr.value(&Gain { all_levels: 1, ..Default::default() })
            } else if t.key == "c_wraith" && t.simulated {
                // a random Rare (bad ones are sold), paid for with all your money, a debt cleared
                // with it (card.lua: `ease_dollars(-G.GAME.dollars)` after the joker's made), and
                // the sale's that freed its slot. Its own price is part of what it takes: none
                // again where it's an option's (below)
                let (src, floor, wiped_sale) = match row_sale {
                    Some(rs) => (rs.pool.as_slice(), lr.sold_now(rs.index).unwrap_or(1.0), run.jokers[rs.index].sell_value as f64),
                    None => (pool_entries, 1.0, 0.0),
                };
                let rares: Vec<f64> = src.iter().filter(|c| c.rarity_n == 3).map(|c| c.long_mult.unwrap_or(floor).max(floor)).collect();
                let avg = if rares.is_empty() { floor } else { rares.iter().sum::<f64>() / rares.len() as f64 };
                avg * lr.value(&Gain::money(-(run.dollars + wiped_sale)))
            } else if t.key == "c_soul" && t.simulated {
                let (sell, base, floor) = match row_sale {
                    Some(rs) => (Some(rs.index), lr.replace_base(rs.index), lr.sold_now(rs.index).unwrap_or(1.0)),
                    None => (None, lr.l0, 1.0),
                };
                let legends: Vec<f64> = legendary_pool(run, data, sell)
                    .into_iter()
                    .filter_map(|c| Joker::from_key(&c.key, data))
                    .map(|j| (lr.long_of(&j, sell, 0, false) / base).max(floor))
                    .collect();
                if legends.is_empty() { floor } else { legends.iter().sum::<f64>() / legends.len() as f64 }
            } else {
                1.0
            }
        });
        // The Fool is worth what it copies: that tarot's value, or a planet's level
        let mut tarot_long = tarot_long;
        if let (Some(last), Some(fi)) = (&run.last_tarot_planet, tarots.iter().position(|t| t.key == "c_fool")) {
            if let Some(k) = tarots.iter().position(|t| &t.key == last) {
                tarot_long[fi] = tarot_long[k];
            } else if let Some(h) = data.center(last).and_then(|c| c.config.get("hand_type")).and_then(|v| v.as_str()).and_then(crate::engine::HandType::from_name) {
                // the planet it copies, valued as any planet is (its level and Constellation)
                tarot_long[fi] = lr.planet(h);
            }
        }
        // The Emperor: 2 random tarots, not spectrals (card.lua `Card:use_consumeable`: `create_card('Tarot', …)`;
        // one you don't want is sold, so each is worth at least ×1.00)
        if let Some(ei) = tarots.iter().position(|t| t.key == "c_emperor") {
            let others: Vec<f64> = tarot_long.iter().enumerate().filter(|(i, _)| *i != ei && !tarots[*i].spectral).map(|(_, v)| v.max(1.0)).collect();
            // (none valued, as in a blind's quick pass with only spectrals held: ×1.00)
            let avg = (others.iter().sum::<f64>() / others.len().max(1) as f64).max(1.0);
            tarot_long[ei] = avg * avg;
            // (The Fool copying it: known only now)
            if run.last_tarot_planet.as_deref() == Some("c_emperor") && let Some(fi) = tarots.iter().position(|t| t.key == "c_fool") {
                tarot_long[fi] = tarot_long[ei];
            }
        }
        for (t, l) in tarots.iter_mut().zip(&tarot_long) {
            t.long_mult = Some(*l);
        }
        // Every planet the game can offer now, projected: its hand +1 level, Constellation +×0.1
        let planet_hands: Vec<crate::engine::HandType> = offered_planets(data, &ctx.base).into_iter().map(|(_, h)| h).collect();
        // (read by the packs only: not in a first ranking)
        let planet_long: Vec<f64> = if first { vec![] } else { planet_hands.iter().map(|&h| lr.planet(h)).collect() };
        let price = |cost: i64| if cost == 0 { 1.0 } else { lr.value(&Gain::money(-(cost as f64))) };
        // A Standard pack's playing cards, each by your run with it in your deck (as an open
        // pack's card is, `plain_long` below), over the kinds of card it draws at their chances
        let standard = |o: &ShopOption| o.kind == "pack" && o.key.as_deref().is_some_and(|k| k.starts_with("p_standard"));
        let standard_rate = edition_rate(run, data);
        let standard_kinds = if first || !options.iter().any(standard) { vec![] } else { standard_pack_kinds(standard_rate) };
        let standard_long: Vec<f64> = par_map(&standard_kinds, |(_, cards)| {
            let decks: Vec<(f64, Vec<Card>)> = cards.iter().map(|(w, c)| (*w, ctx.fresh_deck.iter().copied().chain([*c]).collect())).collect();
            lr.decks_value(&decks, 0.0, value::TAROT_ROUNDS, (0, 0, 0))
        });
        let standard_draws = if standard_long.is_empty() { vec![] } else { standard_pack_draws(standard_rate, &standard_long) };
        for o in options.iter_mut().filter(|o| standard(o) && !standard_draws.is_empty()) {
            let Some((k, choose)) = o.key.as_deref().and_then(|k| pack_size(data, k)) else { continue };
            o.long_mult = Some(pack_value_by(|floor| best_of_drawn(&standard_draws, k, floor), (choose > 1).then_some(1.0), skip) * price(o.cost));
            o.note.push_str(&skip_note);
        }
        for o in options.iter_mut() {
            let size = o.key.as_deref().and_then(|k| pack_size(data, k));
            if o.kind == "tarot" && o.money_gain <= 0.0 && !money_card(o) {
                if let Some(i) = o.key.as_ref().and_then(|k| tarots.iter().position(|t| &t.key == k)) {
                    // (`tarot_long` counts The Emperor's two tarots)
                    let used = crate::engine::consumable::as_used(&tarots[i].key, run.last_tarot_planet.as_deref());
                    let mult = if used == "c_emperor" { tarot_long[i].sqrt().powi(emperor_makes(run, o.label.ends_with("(you have it)")) as i32) } else { tarot_long[i] };
                    // (Wraith takes all your money, so its price with it: in `tarot_long`)
                    o.long_mult = Some(if o.wipes_money() { mult } else { mult * price(o.cost) });
                }
            } else if o.kind == "pack" && o.label.contains("Celestial") && let Some((k, choose)) = size {
                // planets: a level for their hand, and ×0.1 for Constellation each; a Mega pack's
                // second pick used too (about an average planet)
                if !planet_long.is_empty() {
                    let second = (choose > 1).then(|| planet_long.iter().map(|v| v.max(1.0)).sum::<f64>() / planet_long.len() as f64);
                    o.long_mult = Some(pack_value(&planet_long, k, second, skip) * price(o.cost));
                    o.note.push_str(&skip_note);
                }
            } else if o.kind == "pack" && o.label.contains("Spectral") && let Some((k, choose)) = size {
                let vals: Vec<f64> = tarot_long.iter().zip(&tarots).filter(|(_, t)| t.in_pack_pool(data, true)).map(|(v, _)| *v).collect();
                // a Mega pack's second pick isn't counted (only skipping instead of it)
                o.long_mult = Some(pack_value(&vals, k, (choose > 1).then_some(1.0), skip) * price(o.cost));
                o.note.push_str(&skip_note);
            } else if o.kind == "pack" && o.label.contains("Arcana") && let Some((k, choose)) = size {
                let vals: Vec<f64> = tarot_long.iter().zip(&tarots).filter(|(_, t)| !t.spectral).map(|(v, _)| *v).collect();
                o.long_mult = Some(pack_value(&vals, k, (choose > 1).then_some(1.0), skip) * price(o.cost));
                o.note.push_str(&skip_note);
            }
        }
        // Standard pack cards: your deck with the card added, projected to Ante 8. A consumable
        // you hold that goes on cards (`engine::consumable`) can go on it once it's drawn: for each,
        // one race over a hand you'd hold with the card in it (`target_race`, the hand its own value
        // is sampled on, one card swapped for this one). The card is credited only when the best
        // targets include it and nothing as good leaves it out.
        // (none in a first ranking: a pack's playing cards come with the full one)
        let pack_cards: Vec<Card> = if first { vec![] } else { run.open_pack.iter().filter_map(|c| c.card).collect() };
        let fresh = &ctx.fresh_deck;
        let mut held_effects: Vec<(&str, &str, u64, crate::engine::consumable::Outcomes, usize, usize)> = vec![];
        for c in &run.consumables {
            use crate::engine::consumable;
            let Some(center) = data.center(&c.key) else { continue };
            let Some((e, min, max)) = consumable::card_outcomes(&c.key, &center.config) else { continue };
            if e.iter().all(|&(_, x)| consumable::modelled(x)) && !held_effects.iter().any(|h| h.0 == c.key) {
                held_effects.push((&c.key, &c.name, center.order as u64, e, min, max));
            }
        }
        let jobs: Vec<(usize, usize)> = (0..pack_cards.len()).flat_map(|p| (0..held_effects.len()).map(move |k| (p, k))).collect();
        // (the deck with it used on the card, with it used on the best set without the card)
        let with_card: Vec<Option<(f64, f64)>> = par_map(&jobs, |&(p, k)| {
            let (_, _, order, ref e, min, max) = held_effects[k];
            let n = fresh.len();
            let mut d = fresh.clone();
            d.push(pack_cards[p]);
            let mut hand = sample_hands(n, run.hand_size, 1, ctx.opts.seed, order).remove(0);
            hand.pop();
            hand.push(n);
            let TargetRanking { sets: ranked, as_good, samples } = target_race(lr, e, min, max, &d, &hand, Some(n))?;
            let uses = |v: &[usize]| v.contains(&n);
            if !uses(&ranked[0]) || ranked[1..as_good].iter().any(|v| !uses(v)) {
                return None;
            }
            // a positive finding: the best with the card clearly better than the best without it
            let j = (as_good..ranked.len()).find(|&j| !uses(&ranked[j]))?;
            if !compare::clearly_better(&samples[0], &samples[j]) {
                return None;
            }
            let elsewhere = &ranked[j];
            let v = |set: &[usize]| lr.decks_value(&outcome_decks(e, &d, set), 0.0, value::TAROT_ROUNDS, (0, 0, 0));
            Some((v(&ranked[0]), v(elsewhere)))
        });
        let plain_long: Vec<f64> = par_map(&pack_cards, |card| {
            let mut d = fresh.clone();
            d.push(*card);
            lr.deck_value(&d, 0.0, value::TAROT_ROUNDS)
        });
        for o in options.iter_mut().filter(|o| o.kind == "card") {
            if let Some(p) = pack_cards.iter().position(|c| o.label == format!("pick {}", c.label())) {
                let plain = plain_long[p];
                o.long_mult = Some(plain);
                // the card with it used on it, over the card with it used elsewhere (paired)
                let used = (0..held_effects.len()).filter_map(|k| {
                    let (on_it, elsewhere) = with_card[p * held_effects.len() + k]?;
                    Some((plain * on_it / elsewhere, k))
                });
                if let Some((w, k)) = used.max_by(|a, b| a.0.total_cmp(&b.0).then_with(|| held_effects[b.1].0.cmp(held_effects[a.1].0))) {
                    let (_, name, _, ref e, _, _) = held_effects[k];
                    o.long_mult = Some(w);
                    o.note = format!(
                        "added to your deck; {} with your {name} on it, assuming you draw it while you still hold the {name} (over using the {name} elsewhere; ×{plain:.2} as it is)",
                        crate::engine::consumable::outcomes_label(e)
                    );
                }
            }
        }
        // Hone / Glow Up: editions on shop jokers twice as often (×2, then ×4). poll_edition
        // (common_events.lua) at rate r: Polychrome 0.6%·r, Holo 2%·r, Foil 4%·r cumulative,
        // so each step up adds Polychrome +0.6%, Holo +1.4%, Foil +2% per joker card (×r/1).
        // Worth that on the jokers you'll buy (about one an ante: an assumption), each edition
        // measured on the projected board.
        for o in options.iter_mut().filter(|o| o.kind == "voucher" && matches!(o.key.as_deref(), Some("v_hone" | "v_glow_up"))) {
            let step = if o.key.as_deref() == Some("v_glow_up") { 2.0 } else { 1.0 }; // ×2 → ×4 adds twice as much
            let base = lr.fill_long(lr.project(&|_| true, run.dollars), None, 0.0);
            let gain = |e: Edition| {
                let mut b = base.clone();
                if let Some(j) = b.jokers.iter_mut().rev().find(|j| j.key == "stand-in") {
                    j.edition = Some(e);
                }
                lr.long_score(&b) / l0 - 1.0
            };
            let per_joker = step * (0.006 * gain(Edition::Polychrome) + 0.014 * gain(Edition::Holo) + 0.02 * gain(Edition::Foil));
            let buys = antes_left;
            let price = lr.value(&Gain::money(-(o.cost as f64)));
            let mut v = (1.0 + buys * per_joker).max(0.0) * price;
            if step == 1.0 {
                // Hone also lets Glow Up into the voucher pool: one voucher an ante from ~16, so
                // about this chance it shows up later; worth it only if Glow Up beats its own price.
                let shows = 1.0 - (15.0f64 / 16.0).powf(antes_left);
                let glow = (1.0 + buys * 2.0 * per_joker).max(0.0) * price; // same price, twice the step
                v += shows * (glow - 1.0).max(0.0);
            }
            o.long_mult = Some(v);
            o.note = format!("editions on shop jokers {} as often · ~{:.1}% more of the jokers you'd buy (about one an ante) get one (estimate)", if step > 1.0 { "4×" } else { "2×" }, step * 4.0);
        }
        // Planet Merchant / Tycoon: planets in the shop 2.4× / 8× as often (planet_rate 4 → 9.6
        // / 32). The extra planets you'd see (2 cards a shop, 3 shops an ante): each a level for
        // a random hand and ×0.1 for Constellation. Fewer jokers per card is not counted (an
        // estimate).
        for o in options.iter_mut().filter(|o| matches!(o.key.as_deref(), Some("v_planet_merchant" | "v_planet_tycoon"))) {
            let r = &run.shop_rates;
            let total = r.joker + r.tarot + r.planet + r.spectral + r.playing_card;
            let new_planet = if o.key.as_deref() == Some("v_planet_tycoon") { 32.0 } else { 9.6 };
            let (p0, p1) = (r.planet / total.max(1e-9), new_planet / (total - r.planet + new_planet).max(1e-9));
            let extra = ((p1 - p0) * r.slots.max(1) as f64 * 3.0 * antes_left).max(0.0);
            // The money model already lets spare money buy planets; what the voucher adds is
            // planets to buy, so only its own price is charged.
            // your main hand's share of them (`main_planet_share`: 1 in 9 until a secret hand is
            // played), the rest only grow Constellation
            let share = main_planet_share(data, &ctx.base, top_hand);
            let main: Vec<(crate::engine::HandType, f64)> = top_hand.filter(|_| share > 0.0).map(|t| vec![(t, extra * share)]).unwrap_or_default();
            let other = extra - main.iter().map(|m| m.1).sum::<f64>();
            o.long_mult = Some(lr.value(&Gain { money: -(o.cost as f64), planets: main, other_planets: other, ..Default::default() }));
            o.note = format!("{} · about {extra:.0} more planets by Ante 8 (estimate)", o.note);
        }
        // Vouchers by what they change in the run (`plan::apply_voucher`, card.lua
        // `Card:apply_to_run`), as a `Gain` with their price (`voucher_gain`), as every option
        for o in options.iter_mut().filter(|o| o.kind == "voucher" && o.long_mult.is_none()) {
            let Some(key) = o.key.clone() else { continue };
            let mut after = run.clone();
            if !crate::plan::apply_voucher(&mut after, &key, data) {
                continue;
            }
            let Some(g) = voucher_gain(run, &after, o.cost) else { continue };
            o.long_mult = Some(lr.value(&g));
            let seal = lr.seal_planets_for(&lr.board_with(&g), g.round(), g.consumable_slots);
            // (shown when it rounds to something)
            if format!("{seal:.1}") != "0.0" && format!("{seal:.1}") != "-0.0" {
                o.note = format!(
                    "{} · about {seal:.1} more Blue Seal planets by Ante 8 (estimate: {}a consumable held at round end in {:.0}% of rounds)",
                    o.note,
                    if g.round() != (0, 0, 0) { "3 cards seen a hand or discard; " } else { "" },
                    value::HELD_AT_ROUND_END * 100.0
                );
            }
            if g.consumable_slots != 0 {
                o.note = format!("{}; room to hold more tarots and planets not modelled", o.note);
            }
            if g.round() != (0, 0, 0) {
                // projected rounds are played out with no target (`LongRun::long_spec_for`): what a
                // hand or discard more is worth is what the simulated player makes of it there (known
                // gap 12); its money (a hand left at cash-out, a discard that pays) is measured on
                // this ante's plain blinds (`LongRun::money_board`)
                o.note = format!("{}; a hand or discard more valued on rounds played out with no target (estimate: what the simulated player makes of it there), its money on this ante's plain blinds", o.note);
            }
        }
        // Economy vouchers: money they're worth every ante (an estimate, labelled), plus their price
        // Interest at the money you'd typically hold over the next ante: halfway between now and
        // saving one ante's income (`LongRun::ante_money`: the blinds' rewards, what a round pays
        // on your board, the interest, your rent), for Seed Money and Money Tree, whose higher
        // caps only pay once you hold more.
        let ante_income = lr.ante_money(run.dollars, board_rent);
        let held_later = run.dollars + ante_income / 2.0;
        let per_round_interest = |cap: i64| run.interest(held_later, run.interest_amount, cap) as f64;
        let mut extra_money: std::collections::HashMap<String, f64> = std::collections::HashMap::new();
        for o in options.iter_mut().filter(|o| o.kind == "voucher" && o.long_mult.is_none()) {
            let reroll = run.shop.as_ref().map_or(run.base_reroll_cost, |s| s.reroll_cost) as f64;
            let flow = match o.key.as_deref() {
                // one more card per shop: about half a reroll, 3 shops an ante
                Some("v_overstock_norm" | "v_overstock_plus") => 0.5 * reroll * 3.0,
                // $2 off the reroll you'd make in a shop
                Some("v_reroll_surplus" | "v_reroll_glut") => 2.0 * 3.0,
                Some("v_seed_money") => 3.0 * (per_round_interest(50) - per_round_interest(run.interest_cap)).max(0.0), // at the money you'd hold
                Some("v_money_tree") => 3.0 * (per_round_interest(100) - per_round_interest(run.interest_cap)).max(0.0),
                // off what a shop usually costs you (~$8)
                Some("v_clearance_sale") => 0.25 * 8.0 * 3.0,
                Some("v_liquidation") => 0.5 * 8.0 * 3.0,
                _ => continue,
            };
            o.long_mult = Some(lr.value(&Gain { money: -(o.cost as f64), held: flow, ..Default::default() }));
            o.note = format!("{} · worth about ${flow:.0} an ante (estimate)", o.note);
            extra_money.insert(o.label.clone(), flow * antes_left);
        }
        // a joker the projection has gone by Ante 8 anyway sold for a full-row joker-creating
        // tarot (or The Fool copying one): its sale is in both long runs, so `Spending` doesn't
        // count it again (as a standalone `sell` option); Wraith wipes all cash after the sale
        if let Some(rs) = row_sale.filter(|rs| lr.gone_anyway(rs.index)) {
            let money = run.jokers[rs.index].sell_value as f64;
            for o in options.iter().filter(|o| o.committed_sale(run) == Some(rs.index) && !o.wipes_money()) {
                extra_money.insert(o.label.clone(), -money);
            }
        }
        let now_p = base_odds.get(key_round).map_or(0.0, |o| o.0);
        let keep_money = |label: &str, kind: &str, note: String, long: f64| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
        tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None,
            label: label.into(),
            kind: kind.into(),
            cost: 0,
            p_win: now_p,
            note,
            money_after: run.dollars,
            interest_now: run.interest(run.dollars, run.interest_amount, run.interest_cap),
            interest_after: run.interest(run.dollars, run.interest_amount, run.interest_cap),
            unaffordable: false,
            money_gain: 0.0,
            long_mult: Some(long),
            key: None,
            desc: None,
        };
        // Leaving the shop with your money is an option too: everything is measured against it
        // (By Ante 8 ×1.00), so whatever ranks below it isn't worth its price. With a pack open,
        // it's what the shop behind it is measured against (`rank_on_screen`), and a card you hold
        // against holding it: staying where you are, as using it does.
        // (named by what you hold, not by the options made yet: a first ranking's tarots come later)
        if !run.open_pack.is_empty() && (options.iter().any(uses_a_held_card) || first && first_later(run).iter().any(|l| l.ends_with(YOU_HAVE_IT))) {
            let label = if let [one] = &run.consumables[..] { format!("hold {}", one.name) } else { "hold them all".into() };
            // (a later use counted only for a money card, held to the shop it pays most at)
            let rest = if run.consumables.len() > 1 { " · the rest as if never used" } else { "" };
            let note = held_name.as_ref().map_or("as if never used".into(), |n| format!("{n} for a later shop{rest}"));
            options.push(keep_money(&label, "hold", note, 1.0));
        }
        if run.screen == crate::save::Screen::Shop || !run.open_pack.is_empty() && run.shop.is_some() {
            options.push(keep_money("next round", "leave", format!("keep your ${:.0}{}", run.dollars, held_name.as_ref().map_or(String::new(), |n| format!(" · hold {n}"))), 1.0));
        }
        // Selling one of your jokers outright is an option too (every choice generated): its rounds
        // simulated without it (the contribution pass, as giving it up for a buy is), its sale's
        // money now, and the run with it sold (`LongRun::sold_now`: let go its better way, the round
        // it would be held for counted where the projection lets it go anyway), ranked by the shop
        // ranking's measure as every option is
        if run.screen == crate::save::Screen::Shop && run.open_pack.is_empty() {
            let hz = ctx.specs.iter().position(|x| x.horizon);
            let longs = par_map(&idx, |&i| lr.sold_now(i));
            for (&i, long) in idx.iter().zip(longs) {
                let (Some(long), Some((p, st))) = (long, contrib[i].1.get(key_round)) else { continue };
                let sj = &run.jokers[i];
                let money = sj.sell_value as f64;
                let mut notes = vec![format!("sells for ${}", sj.sell_value)];
                if sj.rental {
                    notes.push("no more rent ($3 a round)".into());
                }
                notes.extend(sale_unmodelled(&ctx, i));
                if run.stake >= 8 && missing(&ctx.base.jokers[i].key) {
                    notes.push(format!("★ {} has no Gold sticker yet: selling it gives that up this run", data.name(&ctx.base.jokers[i].key)));
                }
                // (a copy of another joker you hold named by its place)
                let name = data.name(&ctx.base.jokers[i].key);
                let copies = ctx.base.jokers.iter().filter(|j| j.key == ctx.base.jokers[i].key).count();
                let label = if copies > 1 { format!("sell {name} (place {})", places.map_or(i, |p| p[i]) + 1) } else { format!("sell {name}") };
                // a joker the projection has gone by Ante 8 anyway: its sale is in both long runs, so
                // what money past the cap buys (`Spending`) doesn't count it again
                if lr.gone_anyway(i) {
                    extra_money.insert(label.clone(), -money);
                }
                options.push(ShopOption { then: None, hold: None, offer: None, board: BoardChange::sale(run, &ctx.base, i, Some(lr)),
                rounds: OptionRounds { now: st.rounds.clone(), next: hz.and_then(|h| contrib[i].1.get(h)).and_then(|o| o.1.rounds.clone()), next_base: None, before: contrib[i].2.iter().map(|(p, st)| (*p, st.rounds.clone())).collect(), before_yours: false },
                    sell_index: Some(i),
                    sell_key: Some(sj.key.clone()),
                    key: Some(sj.key.clone()),
                    p_win: *p,
                    reach: ctx.specs.get(key_round).map(|sp| st.mean / sp.start.target.max(1.0)),
                    next_p: hz.and_then(|h| contrib[i].1.get(h)).map(|o| o.0),
                    next_strength: hz.and_then(|h| Some(contrib[i].1.get(h)?.1.mean / base_odds.get(h)?.1.mean.max(1e-9))),
                    money_gain: money,
                    money_after: run.dollars + money,
                    interest_after: interest_at(run.dollars + money, run, -interest_of(&ctx.base, i)),
                    ..keep_money(&label, "sell", notes.join(" · "), long)
                });
            }
        }
        // Skipping an open pack likewise (and the jokers that grow from it grow)
        if !run.open_pack.is_empty() {
            let note = if skip > 1.0 { lr.event_note(RunEvent::SkipPack) } else { "take nothing".to_string() };
            options.push(keep_money("skip the pack", "skip", note, skip.max(1.0)));
        }
        // Survival with the shops before this ante's hardest round, and the next ante's boss with all
        // the shops before it: the money each option leaves spent shop by shop from the board it
        // leaves (`money_value_with` from a `Start`: its own chance the floor a find must beat, its
        // score gains added to the finds', a joker or a Buffoon pick in one of your free slots, a
        // find in a free slot or in place of a joker on that board, the one it buys too; a debt as
        // it is, the income ahead paying it back first). Leaving walks out of this shop; a reroll is
        // its money's own chain of rerolls from the money before it, this shop's next one taken
        // first, so its draw is one of the money's, never on top of them (`Stay`). Measured
        // 2026-10-27 against the shops played on (gap 17)
        // (what each option does to your joker row is its own, set where it's made: `BoardChange`)
        // an option whose own value is money (a tarot paying money: The Hermit, Temperance, The
        // Fool copying one, Immolate; `money_value`): the money goes in through what it leaves
        // you, not again as its own chance, also where a money card pays nothing (bought with
        // your last dollars, used at once: `money_card`)
        let money_only = |o: &ShopOption| o.kind == "tarot" && (o.money_gain > 0.0 || o.hold.is_some() || money_card(o));
        // (your jokers a find may take the place of, on `lr`: `owned_in` above)
        let owned_in = |round: usize, x: &dyn Fn(f64, f64) -> f64| owned_in(lr, round, x);
        let (_, shops_left) = shops_ahead(run, false);
        // How far each option's survival moves with the simulated chance it starts from, this ante
        // and the next (`slope_at`), and the share of its lost rounds a save rescues there
        // (`save_lift`): what its rank owes to its rounds' luck (`compare::Noise`, below)
        // Each option's chance through this ante's blinds before its hardest round (`Ctx::before`):
        // its own at each where its board is simulated there (`OptionRounds::before`: a joker,
        // a sale, a planet, a card, a voucher that changes a round), your board's where it keeps
        // your board (leaving, a reroll's chain, a money card, a voucher that changes none of
        // those rounds, a boss reroll), else read off its scores against yours (a pack, a tarot:
        // what they'd find or change isn't simulated there, heuristic), with those rounds; the ranking's survival is that times the walk through
        // its hardest round, which lifts that round alone (heuristic: the shops before a blind
        // before it find nothing there)
        // (each blind's chance, the rounds it's read on and its slope on their mean: 1 for its own
        // rounds or yours as they are, else how far your scores' reading moves with your chance)
        let before_scores: Vec<Scores> = ctx.before.iter().zip(&base_before).map(|((sp, _), (p, st))| Scores::from_odds(usize::MAX, *p, st, sp.start.target)).collect();
        let key_scores = Scores::of(&ctx, key_round, &base_odds);
        let key_p = base_odds.get(key_round).map_or(0.0, |o| o.0);
        let before_of = |o: &ShopOption| -> Vec<(f64, Option<SampledRounds>, f64)> {
            if !o.rounds.before.is_empty() {
                return o.rounds.before.iter().map(|(p, r)| (*p, r.clone(), 1.0)).collect();
            }
            // your board as it is: keeping your money, a reroll's chain and a money card's money
            // are the walk's (as at the next ante); a voucher that changes none of those rounds
            // or a boss reroll plays them as you do
            if o.rounds.before_yours || is_status_quo(o) || Stay::of(o) == Stay::Reroll || money_only(o) {
                return base_before.iter().map(|(p, st)| (*p, st.rounds.clone(), 1.0)).collect();
            }
            // read off its scores against yours on your board's scores at each (`Scores`): its
            // reach at this ante's hardest round over yours; else, where your board gets through
            // that round `BEFORE_READ_FLOOR` of the time or more, the multiplier its chance there
            // gives on your scores there (`Scores::ratio_for`), and below that its own strength at
            // the next ante's boss (near none its chance is a step in that round's tail); none
            // known, yours
            let x = o.reach.filter(|_| base_reach > 0.0).map(|r| r / base_reach).unwrap_or_else(|| {
                if key_p >= BEFORE_READ_FLOOR { key_scores.ratio_for(o.p_win, ctx.opts.sims, None) } else { o.next_strength.unwrap_or(1.0) }
            });
            // (as your chance there moved by what its scores move the reading: one as strong as
            // yours reads your chance itself, also where the reading places it by the rule of
            // three, at none or a sure pass)
            before_scores
                .iter()
                .zip(&base_before)
                .map(|(sc, (p, st))| ((p + sc.chance(x) - sc.chance(1.0)).clamp(0.0, 1.0), st.rounds.clone(), 1.0 + sc.chance_slopes(x).0 - sc.chance_slopes(1.0).0))
                .collect()
        };
        let befores: Vec<Vec<(f64, Option<SampledRounds>, f64)>> = options.iter().map(before_of).collect();
        // (each blind's chance read no lower than the chance told from none in its rounds,
        // `three_wins`, as the hardest round's below: a chance under 3 wins can't be told from none,
        // so a round lost whatever you pick is the same factor for every option)
        let now_floor = three_wins(now_rounds(&ctx));
        let through: Vec<f64> = befores.iter().map(|b| b.iter().map(|x| x.0.max(now_floor)).product()).collect();
        let mut slopes: Vec<[(f64, f64); 2]> = vec![[(1.0, 1.0); 2]; options.len()];
        // (each walk's gain in each option's survival, this ante and the next: the luck of the
        // shops ahead, the same shops for every option)
        let mut walks: Vec<[Vec<f64>; 2]> = vec![Default::default(); options.len()];
        // (what each option's money finds for the next ante's strength, and each walk's gain in
        // it; keeping your money's, which every option's is read against)
        let mut found: Vec<Option<(f64, Vec<f64>)>> = vec![None; options.len()];
        let mut found_kept: (f64, Vec<f64>) = (1.0, vec![]);
        let mut saved: Vec<(f64, f64)> = vec![(0.0, 0.0); options.len()];
        // (each option's own strength at the next ante's boss, before what its money finds there)
        let mut strengths: Vec<f64> = vec![1.0; options.len()];
        if shops_left > 0 || run.screen == crate::save::Screen::Shop || run.screen.in_pack() {
            let p_now = base_odds.get(key_round).map_or(0.0, |o| o.0);
            let base = base_odds.get(key_round).zip(ctx.specs.get(key_round)).map_or(0.0, |(b, sp)| b.1.mean / sp.start.target.max(1.0));
            let scores = Scores::of(&ctx, key_round, &base_odds);
            let kept = Kept::Chances(Scores::of(&ctx, key_round, &base_odds));
            // (with a boss reroll in hand for this ante's boss, held or the voucher an option
            // buys: its walks use it where its money pays, `Scores::with_reroll`)
            let kept_r = options.iter().any(|o| reroll_usable(run, buying(o), true)).then(|| Kept::Chances(ctx.scores_with(key_round, &base_odds, true)));
            let kept_of = |o: &ShopOption| kept_r.as_ref().filter(|_| reroll_usable(run, buying(o), true)).unwrap_or(&kept);
            let owned = owned_in(key_round, &|p, m| scores.ratio_for(p, ctx.opts.sims, Some(m)));
            let replaced = replaced_ratios(pool_entries, &owned);
            // (each option's walk as a function of the chance it starts from: your board's for a
            // reroll or a money tarot, else its own; its slopes there for the ranking's noise)
            let walked = par_map(&(0..options.len()).collect::<Vec<_>>(), |&k| {
                let o = &options[k];
                let stay = Stay::of(o);
                let on_board = stay == Stay::Reroll || money_only(o);
                let kept = kept_of(o);
                let walk = |p: f64, mut gains: Option<&mut Vec<f64>>| {
                    if on_board {
                        let mine = o.board.owned(&owned, 1.0);
                        let from = o.board.start(&mine, 1.0, board_rent, card_of(o), &replaced);
                        survival_with(lr, pool_entries, kept, p, if stay == Stay::Reroll { run.dollars } else { o.money_after }, false, stay, from, gains)
                    } else {
                        let ratio = scores.ratio_for(p, ctx.opts.sims, o.reach.filter(|_| base > 0.0).map(|r| r / base));
                        let mine = o.board.owned(&owned, ratio);
                        let with = survival_with(lr, pool_entries, kept, p, o.money_after, false, stay, o.board.start(&mine, ratio, board_rent, card_of(o), &replaced), gains.as_deref_mut());
                        // (held at its own chance, the walks move nothing)
                        if let Some(g) = gains.filter(|_| with < p) {
                            g.clear();
                        }
                        with.max(p)
                    }
                };
                // (through the blinds before it too; the hardest round's chance with the walk read
                // no lower than the chance told from none, as each blind's: its slope too, and under
                // it the walks' luck moves nothing)
                let survive = |p: f64, gains: Option<&mut Vec<f64>>| {
                    let mut g = gains;
                    let w = walk(p, g.as_deref_mut());
                    if let Some(g) = g.filter(|_| w < now_floor) {
                        g.clear();
                    }
                    through[k] * w.max(now_floor)
                };
                let p = if on_board { p_now } else { o.p_win };
                let mut gains = vec![];
                let at = survive(p, Some(&mut gains));
                (at, slope_at(|x| survive(x, None), at, p, ctx.opts.sims), gains)
            });
            for (((o, sl), w), (survive, slope, gains)) in options.iter_mut().zip(slopes.iter_mut()).zip(walks.iter_mut()).zip(walked) {
                o.survive = Some(survive);
                sl[0] = slope;
                w[0] = gains;
            }
        }
        if let Some(hz) = ctx.specs.iter().position(|x| x.horizon) {
            let p_next = base_odds.get(hz).map_or(0.0, |o| o.0);
            let scores = Scores::of(&ctx, hz, &base_odds);
            let kept = Kept::Chances(Scores::of(&ctx, hz, &base_odds));
            // (with a boss reroll in hand for the next ante's boss, as this ante's above)
            let kept_r = options.iter().any(|o| reroll_usable(run, buying(o), false)).then(|| Kept::Chances(ctx.scores_with(hz, &base_odds, true)));
            let kept_of = |o: &ShopOption| kept_r.as_ref().filter(|_| reroll_usable(run, buying(o), false)).unwrap_or(&kept);
            let n = next_rounds(&ctx);
            let floor = three_wins(n);
            let owned = owned_in(hz, &|p, m| scores.ratio_for(p, n, Some(m)));
            let replaced = replaced_ratios(pool_entries, &owned);
            let walked = par_map(&(0..options.len()).collect::<Vec<_>>(), |&k| {
                let o = &options[k];
                let stay = Stay::of(o);
                // its own chance there: simulated (a joker bought, a sale, a pair, a voucher that
                // changes the round), else read off its scores
                // against yours on your board's (`Scores`)
                let strength = o.next_strength.unwrap_or(1.0);
                let own = o.next_p.unwrap_or_else(|| scores.chance(strength));
                let on_board = stay == Stay::Reroll || money_only(o);
                let kept = kept_of(o);
                // (the walk as a function of the chance it starts from, as this ante's)
                let survive = |p: f64, mut gains: Option<&mut Vec<f64>>| {
                    if on_board {
                        let mine = o.board.owned(&owned, 1.0);
                        let board = o.board.start(&mine, 1.0, board_rent, card_of(o), &replaced);
                        survival_with(lr, pool_entries, kept, p, if stay == Stay::Reroll { run.dollars } else { o.money_after }, true, stay, board, gains)
                    } else {
                        let ratio = scores.ratio_for(p, n, Some(strength));
                        let mine = o.board.owned(&owned, ratio);
                        let with = survival_with(lr, pool_entries, kept, p, o.money_after, true, stay, o.board.start(&mine, ratio, board_rent, card_of(o), &replaced), gains.as_deref_mut());
                        if let Some(g) = gains.filter(|_| with < p) {
                            g.clear();
                        }
                        with.max(p)
                    }
                };
                let p = if on_board { p_next } else { own };
                let mut gains = vec![];
                let at = survive(p, Some(&mut gains));
                // (the rank reads it no lower than the chance told from none, `three_wins`: its
                // slope too)
                (at, slope_at(|x| survive(x, None).max(floor), at.max(floor), p, n), strength, gains)
            });
            for ((((o, sl), st), w), (survive, slope, strength, gains)) in options.iter_mut().zip(slopes.iter_mut()).zip(strengths.iter_mut()).zip(walks.iter_mut()).zip(walked) {
                o.survive_next = Some(survive);
                sl[1] = slope;
                *st = strength;
                w[1] = gains;
            }
            // Next-ante strength with the money's finds too, for every option against keeping your
            // money (×1.00): each pool joker's scores there against your board's, bought shop by
            // shop as above; a reroll's from its chain alone
            let base_hz = base_odds.get(hz).map_or(0.0, |o| o.1.mean);
            if base_hz > 0.0 {
                let ratio = |c: &Candidate| c.reach.get(hz).map_or(1.0, |r| r * ctx.specs[hz].start.target / base_hz);
                let kept = Kept::Weighted(&ratio);
                // (your jokers' scores there against your board without each, as the pool's are read)
                let owned = owned_in(hz, &|_, m| m);
                let yours: Vec<Owned> = owned.iter().map(|e| e.1).collect();
                let replaced = replaced_ratios(pool_entries, &owned);
                // (with each walk's gain: the luck of the shops ahead in it, for the ranking's noise)
                let finds = |money: f64, stay: Stay, from: Start| {
                    let mut gains = vec![];
                    (money_value_walks(lr, pool_entries, &kept, 1.0, money, Stay::shops(run, true, stay), from, Some(&mut gains)), gains)
                };
                // (keeping your money: a money card you hold kept to where it pays most, too)
                found_kept = finds(run.dollars, Stay::Out, BoardChange::default().start(&yours, 1.0, board_rent, held_money.as_ref().map(|h| h.1), &replaced));
                let keep = found_kept.0.max(1e-9);
                // (the money, the stay, the board change (all of it, `BoardChange::key`; the joker
                // bought's strength where it puts one on or takes one off), the money card held:
                // the shop it's used at, what it pays there)
                type FindsKey = (i64, Stay, BoardChangeKey, u64, Option<(usize, u64, bool)>);
                let mut cache: std::collections::HashMap<FindsKey, (f64, Vec<f64>)> = std::collections::HashMap::new();
                for (o, fd) in options.iter_mut().zip(found.iter_mut()) {
                    let stay = Stay::of(o);
                    let (money, own) = if stay == Stay::Reroll { (run.dollars, 1.0) } else if money_only(o) { (o.money_after, 1.0) } else { (o.money_after, o.next_strength.unwrap_or(1.0)) };
                    let b = &o.board;
                    let bought = if b.added.is_some() || !b.removed.is_empty() { own.to_bits() } else { 0 };
                    let card = card_of(o);
                    let key = (money.round() as i64, stay, b.key(), bought, card.map(|c| (c.at, c.about.to_bits(), matches!(c.pays, Pays::Doubles(_)))));
                    let f = cache.entry(key).or_insert_with(|| finds(money, stay, b.start(&b.owned(&owned, own), 1.0, board_rent, card, &replaced))).clone();
                    o.next_strength = Some(own * f.0 / keep);
                    *fd = Some(f);
                }
            }
        }
        // A joker that saves a lost round (Mr. Bones: `Board::saves_lost_round`) counts in every
        // option's survival, through the rounds ahead it may be spent on: on the board each option
        // leaves (yours; without a joker sold; with one bought, in place of the one it replaces), the
        // lift it gives this ante's survival and the next ante's given this one (`save_lift`)
        {
            // (the board, the joker bought, the joker sold)
            let board_of = |o: &ShopOption| -> (Board, Vec<Joker>, Vec<Joker>) {
                // (a pair: both sold, both bought, put at the right end as `pair_options` puts them)
                if let (Some(t), Some(a)) = (&o.then, o.offer.and_then(|i| offers.get(i))) {
                    let mut sold: Vec<usize> = [o.sell_index, t.sell_index].into_iter().flatten().collect();
                    sold.sort_unstable_by(|x, y| y.cmp(x));
                    let rest = sold.iter().fold(ctx.base.clone(), |b, &i| without(&b, i));
                    let at = rest.jokers.len();
                    let b = with_joker(&with_joker(&rest, a.joker.clone(), at), offers[t.offer].joker.clone(), at + 1);
                    return (b, vec![a.joker.clone(), offers[t.offer].joker.clone()], sold.iter().filter_map(|&i| ctx.base.jokers.get(i).cloned()).collect());
                }
                let sold = o.sell_index.and_then(|i| ctx.base.jokers.get(i).cloned());
                let rest = o.sell_index.map_or_else(|| ctx.base.clone(), |i| without(&ctx.base, i));
                match o.offer.and_then(|i| offers.get(i)).map(|x| &x.joker) {
                    // (put where `evaluate_candidate` puts it before arranging: the sold joker's place,
                    // else the right end, so both arrange the same board)
                    Some(j) => {
                        let at = o.sell_index.unwrap_or(rest.jokers.len());
                        (with_joker(&rest, j.clone(), at), vec![j.clone()], sold.into_iter().collect())
                    }
                    None => (rest, vec![], sold.into_iter().collect()),
                }
            };
            // (in the shop and its packs, where every option has its survivals)
            let ranked = run.screen == crate::save::Screen::Shop || run.screen.in_pack();
            let boards: Vec<(Board, Vec<Joker>, Vec<Joker>)> = if ranked { options.iter().map(board_of).collect() } else { vec![] };
            if boards.iter().any(|b| b.0.round_saves() > 0) {
                // (one measure for each board: the options that keep yours share it)
                let key = |o: &ShopOption| (o.sell_index, o.offer, o.then.as_ref().map(|t| (t.offer, t.sell_index)));
                let mut lifts: std::collections::HashMap<_, (f64, f64)> = Default::default();
                let firsts: Vec<usize> = (0..options.len()).filter(|&i| (0..i).all(|k| key(&options[k]) != key(&options[i]))).collect();
                let lift = |i: usize| {
                    let (b, bought, sold) = &boards[i];
                    // (as you'd arrange it: `Ctx::placed`; yours already is)
                    let b = if bought.is_empty() && sold.is_empty() { b.clone() } else { ctx.placed(b.clone()) };
                    save_lift(&ctx, &b, &bought.iter().collect::<Vec<_>>(), &sold.iter().collect::<Vec<_>>())
                };
                for (&i, l) in firsts.iter().zip(par_map(&firsts, |&i| lift(i))) {
                    lifts.insert(key(&options[i]), l);
                }
                for ((o, (b, _, _)), sv) in options.iter_mut().zip(&boards).zip(saved.iter_mut()) {
                    let Some(saver) = b.saves_lost_round(1.0, 1.0) else { continue };
                    let (now, next) = lifts[&key(o)];
                    *sv = (now, next);
                    let rescued = |p: f64, r: f64| (p + (1.0 - p) * r).clamp(0.0, 1.0);
                    let (Some(s), Some(n)) = (o.survive, o.survive_next) else { continue };
                    o.survive = Some(rescued(s, now));
                    o.survive_next = Some(rescued(n, next));
                    o.note = format!(
                        "{} · {}: a lost round's save counted through the rounds ahead (heuristic: the share of lost rounds it rescues, {:.0}% this ante and {:.0}% through the next ante given this one, applied to this option's survival)",
                        o.note,
                        data.name(&b.jokers[saver].key),
                        now * 100.0,
                        next * 100.0
                    );
                }
            }
        }
        // What each option's rank owes to luck (`compare::Noise`), as a share of the rank: the
        // rank's slope on each chance or strength it's worked out from, times each simulated
        // round's part in that chance. Round i draws the same cards on every board, so the
        // ranking tells two options apart on their paired rounds (`rank_options`): what both owe
        // to one lucky round cancels, and a difference that is money alone on the same rounds is
        // told exactly. The same for the shops ahead its money is walked through
        // (`money_value_with`: walk i draws the same shops for every option, this ante, the next
        // and for the strength its finds add). Not in it (so not in a tie's width): the luck of
        // the long run's rounds and of the pool's screen, each the same draws for every option,
        // which reroll cap a walk's first half chose, and the next ante's bosses' own fits that
        // shape a chance read off scores there (`Ctx::next_bosses`), as those a boss reroll is
        // read on (`Ctx::reroll_into`, `Scores::with_reroll`) (gaps 7, 13 (a))
        {
            let floor = three_wins(next_rounds(&ctx));
            let hz = ctx.specs.iter().position(|x| x.horizon);
            let base_now = base_odds.get(key_round).and_then(|o| o.1.rounds.clone());
            let base_next = hz.and_then(|h| base_odds.get(h)).and_then(|o| o.1.rounds.clone());
            let next_scores = hz.map(|h| Scores::of(&ctx, h, &base_odds));
            for (k, o) in options.iter_mut().enumerate() {
                let ([slope_now, slope_next], (save_now, save_next), own_strength) = (slopes[k], saved[k], strengths[k]);
                // (your board's rounds as they are: keeping your money; its own rounds simulated)
                let mut noise = compare::Noise::default();
                let won = |r: &SampledRounds| r.iter().map(|x| x.won as u8 as f64).collect::<Vec<_>>().into_iter();
                let survive = o.survive.unwrap_or(o.p_win);
                // (each round's chance in it is read no lower than the chance told from none: the
                // hardest round's luck by the slope of the floored survival, none downward at the
                // floor, its walks' luck cleared there, and a blind before it under that line adds
                // none of its rounds' luck, as the next ante's below)
                if let Some(r) = o.rounds.now.as_ref().or(base_now.as_ref())
                    && survive > 0.0
                {
                    let on = (1.0 - save_now) / survive;
                    noise.add(ROUNDS, (on * slope_now.0, on * slope_now.1), won(r));
                    noise.add(SHOP_WALKS, (on * through[k], on * through[k]), walks[k][0].iter().copied());
                    // the blinds before it, a factor each of the survival before a save's
                    // rescue (`s`: the rescue lifts it to s + (1 − s)·save), on their rounds (round
                    // i of every blind dealt alike, one set with this ante's hardest)
                    let s = if save_now < 1.0 { ((survive - save_now) / (1.0 - save_now)).max(0.0) } else { 0.0 };
                    for (p, r, on_rounds) in befores[k].iter() {
                        if let Some(r) = r.as_ref().filter(|_| *p >= now_floor && *p > 0.0) {
                            let at = on * s / p * on_rounds;
                            noise.add(ROUNDS, (at, at), won(r));
                        }
                    }
                }
                if let (Some(next), Some(base), Some(scores)) = (o.survive_next, base_next.as_ref(), next_scores.as_ref()) {
                    // (under the chance told from none, the next ante is the same factor for all)
                    let on_next = if next >= floor && next > 0.0 { (1.0 - save_next) / next } else { 0.0 };
                    let on_chance = (on_next * slope_next.0, on_next * slope_next.1);
                    noise.add(SHOP_WALKS, (on_next, on_next), walks[k][1].iter().copied());
                    let times = |on: (f64, f64), x: f64| (on.0 * x, on.1 * x);
                    // its scores there against yours, round by round (the ratio of two means: each
                    // round's part is its score less the ratio times yours, over your mean)
                    let strength = o.rounds.next.as_ref().map(|r| {
                        let b = o.rounds.next_base.as_ref().unwrap_or(base);
                        let k = r.len().min(b.len());
                        let mean = |v: &[sim::Sampled]| v.iter().map(|x| x.total).sum::<f64>() / v.len().max(1) as f64;
                        let (mine, yours) = (mean(&r[..k]), mean(&b[..k]).max(1e-9));
                        (mine / yours, (0..k).map(|i| (r[i].total - mine / yours * b[i].total) / yours).collect::<Vec<f64>>())
                    });
                    let on_board = Stay::of(o) == Stay::Reroll || money_only(o);
                    match (&o.rounds.next, o.next_p) {
                        // your board's chance there
                        _ if on_board => noise.add(ROUNDS, on_chance, won(base)),
                        // its own, simulated
                        (Some(r), Some(_)) => noise.add(ROUNDS, on_chance, won(r)),
                        // read off its strength on your board's scores: your chance's part and its
                        // strength's
                        _ => {
                            let s = strength.as_ref().map_or(own_strength, |x| x.0);
                            let (on_yours, on_strength) = scores.chance_slopes(s);
                            noise.add(ROUNDS, times(on_chance, on_yours), won(base));
                            if let Some((_, parts)) = &strength {
                                noise.add(ROUNDS, times(on_chance, on_strength), parts.iter().copied());
                            }
                        }
                    }
                    // the strength in the long-run half of the rank (its square root)
                    if let Some((s, parts)) = &strength
                        && *s > 0.0
                    {
                        noise.add(ROUNDS, (0.5 / s, 0.5 / s), parts.iter().copied());
                    }
                }
                // the strength its money finds, against what keeping your money finds (its square
                // root in the rank)
                if let Some((f, gains)) = found[k].as_ref().filter(|f| f.0 > 0.0 && found_kept.0 > 0.0) {
                    noise.add(SHOP_WALKS, (0.5 / f, 0.5 / f), gains.iter().copied());
                    noise.add(SHOP_WALKS, (-0.5 / found_kept.0, -0.5 / found_kept.0), found_kept.1.iter().copied());
                }
                o.noise = noise;
            }
        }
        if first {
            kinds_first(&mut options, &mut later);
        } else {
            lap("saves");
        }
        // (a money card held to a shop ahead: its worth there is money the measure's spending
        // reads, `Spending`, as it reads a voucher's flow: the option holding one, or each that
        // leaves yours held)
        for o in &options {
            if let Some(h) = o.hold.as_ref().or(held_money.as_ref().filter(|_| !uses_held(o)).map(|h| &h.1)) {
                *extra_money.entry(o.label.clone()).or_default() += h.worth;
            }
        }
        // (the first ranking holds yours in its walks too, though it makes no option for it)
        let holds = held_money.is_some() || options.iter().any(|o| o.hold.is_some());
        Valued { options, tarots, tarot_long, extra_money, later, holds }
    };
    // A shop's first ranking, handed over while the rest is worked out (`FirstSink`): the options
    // above with nothing left to wait for, but one that leaves more money than the planet-level
    // cap (`Spending::factor` is the same for every amount up to it, so its ratio to keeping your
    // money is 1 exactly: nothing to apply)
    let cap = value::Spending::starts_at(&lr);
    // Nor where the long run counts what money past the cap buys (`past_counted`): it's built
    // again once `Spending` is valued (below), and where that one keeps or lets go your jokers
    // otherwise every option's number moves
    if let Some(sink) = opts.first.as_ref().filter(|_| in_shop_or_pack && run.dollars <= cap && !past_counted) {
        let Valued { mut options, extra_money, mut later, holds, .. } = valued(true, &pool_entries, &lr, None);
        options.retain(|o| {
            let keep = o.money_after + extra_money.get(&o.label).copied().unwrap_or(0.0) <= cap;
            if !keep {
                later.push(o.label.clone());
            }
            keep
        });
        // (each named once: a Celestial pack with a planet on offer beside it is made, and dropped by its kind, too)
        for l in first_later(run) {
            if !later.contains(&l) {
                later.push(l);
            }
        }
        rank_on_screen(&mut options, base_reach, now_rounds(&ctx), next_rounds(&ctx));
        let beside_pack = beside_pack_notes(&options);
        // with a pack open, one that holds none of its picks (an Arcana, Spectral or Standard
        // pack) answers nothing on screen: none is made
        let answers = !run.screen.in_pack() || options.iter().any(|o| o.label.starts_with("pick "));
        if answers {
            (sink.0)(Analysis {
                schema_version: 1,
                deck: run.deck.clone(),
                stake: run.stake,
                ante: run.ante,
                screen: format!("{:?}", run.screen),
                dollars: run.dollars,
                joker_slots: run.joker_slots,
                rounds: rounds.clone(),
                typical_hand: base_typical.clone(),
                hand_mix: hand_mix.clone(),
                jokers: jokers.clone(),
                order: order.clone(),
                shop: shop.clone(),
                rescue: rescue.clone(),
                blinds: blind_views.clone(),
                shop_tie: (!options.is_empty()).then(shop_tie),
                options,
                options_round: key_round,
                tarots: vec![],
                long_assumptions: long_note.clone(),
                outlook: None,
                style_groups: archetypes().into_iter().map(|(n, m, _)| (n.to_string(), m.iter().map(|k| k.to_string()).collect())).collect(),
                pool: vec![],
                shop_odds: shop_odds.clone(),
                best_play: None,
                gold: gold.map(|g| GoldSummary { have: g.have_gold, total: g.total, this_run_counts: run.stake >= 8 }),
                caveats: run.snapshot.caveats.clone(),
                heuristics: analysis_notes(&ctx, run, false, holds, false, false).into_iter().chain((!pairs.sims.is_empty()).then_some(PAIR_NOTE)).chain(beside_pack).chain([FIRST_RANKING_NOTE]).collect(),
                save_age_secs: run.snapshot.age_secs,
                live: run.snapshot.live,
                order_tips: vec![],
                pending: later,
                elapsed_ms: t0.elapsed().as_millis(),
                work: None,
                steps_ms: steps.borrow().clone(),
                time_limit: None,
            });
        }
    }
    lap("first ranking");
    // Growing / fading jokers: re-simulated at their size one ante from now
    let growth_models: Vec<(usize, Joker, String, bool)> = pool_entries
        .iter()
        .enumerate()
        .filter_map(|(i, c)| {
            let j = Joker::from_key(&c.key, data)?;
            // Money left after buying it is what could pay for its growth
            let (grown, label, fades) = grow_one_ante(&j, &growths, run, &ctx.base)?;
            Some((i, grown, label, fades))
        })
        .collect();
    let hz_idx = ctx.specs.iter().position(|x| x.horizon);
    let grown: Vec<Option<f64>> = par_map(&growth_models, |(_, j, _, _)| {
        let h = hz_idx?;
        let c = evaluate_candidate(&lr, j.clone(), 0, false, &base_odds, screen_base, opts.screen_sims, false);
        c.reach.get(h).copied()
    });
    for ((i, _, label, fades), r) in growth_models.into_iter().zip(grown) {
        if let Some(r) = r {
            pool_entries[i].growth = Some(Growth { assumption: label, reach: r, fades });
        }
    }
    let long_mults: Vec<Option<f64>> = par_map(&pool_entries, |c| {
        let mut j = Joker::from_key(&c.key, data)?;
        j.edition = c.edition;
        long_mult(&lr, c, &j, false, false, value::sell_value(c.cost, false)).map(|m| m.0)
    });
    for (c, m) in pool_entries.iter_mut().zip(long_mults) {
        c.long_mult = m;
    }
    lap("by ante 8");
    // Full-row joker-creating consumables (`RowEffect::Creates`: Judgement, Wraith, The Soul):
    // commit to selling one eligible joker first (`weakest_swappable`, the same joker the pool's
    // screen replaced). Every entry in `row_pool` replaces `s` and holds its By Ante 8 ratio
    // against `lr.replace_base(s)` (matching `l0`'s scale cleanly whether `lr.full` is true or
    // false, and recomputed on `l2` if `past_lr` changes fates).
    let build_row_pool = |lr_for: &value::LongRun, s: usize, reuse_pool: bool| -> Vec<Candidate> {
        let base = lr_for.replace_base(s);
        let denom = if lr_for.full { lr_for.sell_base.get(s).copied().flatten().unwrap_or(lr_for.l0) } else { lr_for.l0 };
        let scale = (reuse_pool && lr_for.full).then(|| lr_for.sell_base.get(s).copied().flatten().map(|sb| sb / base)).flatten();
        // When `reuse_pool && lr_for.full` and `p.sell_index == Some(s)`, `p.long_mult` is already
        // `(long_of(j, Some(s), ...) / sell_base[s]).max(floor_for(...))`, so multiply by
        // `sell_base[s] / replace_base(s)` with zero extra sims. On `!reuse_pool` (`l2`), `!lr_for.full`,
        // or rescue jokers whose full-pass swap chose `!= s`, reproject on `lr_for` with the same floor.
        let need_reproject = !reuse_pool || !lr_for.full || scale.is_none();
        par_map(&(0..pool_entries.len()).collect::<Vec<_>>(), |&k| {
            let (p, sc) = (&pool_entries[k], &screened[k]);
            let mut c = if p.sell_index == Some(s) { p.clone() } else { sc.clone() };
            if !need_reproject && p.sell_index == Some(s) && let Some(sc_f) = scale {
                c.long_mult = c.long_mult.map(|m| m * sc_f);
            } else if let Some(mut j) = Joker::from_key(&c.key, data) {
                j.edition = c.edition;
                let v = lr_for.long_of(&j, Some(s), c.cost, false) / base;
                let fl = lr_for.floor_for(c.cost, value::sell_value(c.cost, false), false, &j, Some(s)) * (denom / base);
                c.long_mult = Some(v.max(fl));
            }
            c
        })
    };
    let make_row_sale = |lr_for: &value::LongRun, s: usize, reuse_pool: bool| -> RowCreateSale {
        let jname = data.name(&run.jokers[s].key);
        let copies = ctx.base.jokers.iter().filter(|j| j.key == ctx.base.jokers[s].key).count();
        let name = if copies > 1 { format!("{jname} (place {})", places.map_or(s, |p| p[s]) + 1) } else { jname.to_string() };
        let mut extra_notes = sale_unmodelled(&ctx, s);
        if run.stake >= 8 && missing(&ctx.base.jokers[s].key) {
            extra_notes.push(format!("★ {jname} has no Gold sticker yet: selling it gives that up this run"));
        }
        RowCreateSale {
            index: s,
            name,
            perished: run.jokers[s].perishable == Some(0),
            pool: build_row_pool(lr_for, s, reuse_pool),
            without_p: contrib[s].1.get(key_round).map_or(0.0, |o| o.0),
            without_reach: contrib[s].1.get(key_round).zip(ctx.specs.get(key_round)).map_or(0.0, |(o, sp)| o.1.mean / sp.start.target.max(1.0)),
            without_hz: hz_idx.and_then(|h| contrib[s].1.get(h).map(|o| o.1.mean / ctx.specs[h].start.target.max(1.0))).unwrap_or(0.0),
            extra_notes,
        }
    };
    let row_sell_idx = (!quick_blind).then(|| weakest_swappable(&ctx)).flatten();
    let row_sale: Option<RowCreateSale> = row_sell_idx.map(|s| make_row_sale(&lr, s, true));
    let Valued { mut options, mut tarots, mut tarot_long, mut extra_money, mut holds, .. } = valued(false, &pool_entries, &lr, row_sale.as_ref());
    // Money past the planet-level cap is worth the rerolls and packs it buys (`Spending`):
    // each option's money left (plus what an economy voucher earns by then) against keeping
    // your money.
    // (from your board with your jokers to swap, each in By Ante 8's unit: a copy of it bought in
    // its own place over your board with it sold for a typical find there, `LongRun::swap_ratios`,
    // as a pool joker's By Ante 8 in that place is read, measured where the long run sees your
    // row full and
    // on a row full now with jokers of yours that run out before Ante 8, whose slots then read
    // free (`with_running_out`); its sale, rent and money in that measure already, so none again
    // on the walk. On a row with a free slot, none: a find takes a free slot or one found before,
    // as before (a heuristic: gap 17))
    let long_yours = swap_yours(&lr, &swappable);
    let spending = value::Spending::new(&lr, &pool_entries, &tarots, &tarot_long).with_running_out(lr.runs_out.clone()).with_yours(long_yours);
    // What the money a board's jokers pay every ante past the cap buys is that too, and
    // `Spending` is valued from the pool and the tarots after the long run they're valued in:
    // where some board's money past the cap differs from yours (`past_counted`), the long run is
    // built again counting it (`LongRun::past_cap`: a money joker's income there worth what it
    // buys, a rental's rent there costing it, in the keep-or-let-go too), and the options whose
    // board's money it moves are valued on it (`past_moves`: the jokers on offer and one picked
    // from an open pack, your jokers' sales, a voucher that changes a round); where it keeps or
    // lets go your jokers differently, every option is. Not again: the pool and what draws from
    // it (the reroll, Buffoon packs, Judgement, Wraith, the tarot packs, The Fool and The
    // Emperor that read them), the rescue list, the joker a buy replaces (raced on the first long
    // run) and what `Spending` is valued from.
    let past_lr = past_counted.then(|| value::LongRun::new(&ctx, &hand_mix, &growths, &pool, per_rarity, Some(spending.curve())));
    if let Some(l2) = &past_lr {
        if !l2.same_fates(&lr) {
            let row_sale2: Option<RowCreateSale> = row_sell_idx.map(|s| make_row_sale(l2, s, false));
            let v = valued(false, &pool_entries, l2, row_sale2.as_ref());
            (options, tarots, tarot_long, extra_money, holds) = (v.options, v.tarots, v.tarot_long, v.extra_money, v.holds);
        }
        let mut again = shop.clone();
        offer_longs(l2, &mut again);
        let sales: Vec<Option<f64>> = par_map(&options, |o| (o.kind == "sell").then(|| o.sell_index.and_then(|i| l2.sold_now(i))).flatten());
        for (o, sale) in options.iter_mut().zip(sales) {
            if !past_moves(o, run, data) {
                continue;
            }
            match o.kind.as_str() {
                // (a pair's long run with both: `pair_options`)
                "joker" if o.then.is_some() => {
                    if let (Some(ka), Some(t)) = (o.offer.filter(|&k| k < offers.len()), o.then.as_ref()) {
                        let a = &offers[ka];
                        let b = &offers[t.offer];
                        let sold: Vec<usize> = [o.sell_index, t.sell_index].into_iter().flatten().collect();
                        o.long_mult = Some(l2.long_of_pair([(&a.joker, a.cost, a.rental), (&b.joker, b.cost, b.rental)], &sold) * pair_held(l2, &again, &offers, [ka, t.offer]));
                    }
                }
                "joker" => {
                    // (its candidate: the shop's are in the offers' order, `ShopOption::offer`)
                    let k = o.offer.filter(|&k| k < again.len());
                    debug_assert!(k.is_some(), "{}: no candidate matched", o.label);
                    if let Some(k) = k {
                        o.long_mult = again[k].long_mult;
                        // (its text with it: a note written on the long run used, Cavendish's)
                        if let (Some(old), Some(new)) = (&shop[k].note, &again[k].note) {
                            o.note = o.note.replace(old.as_str(), new);
                        }
                    }
                }
                "sell" => o.long_mult = sale.or(o.long_mult),
                _ => {
                    if let Some(g) = o.key.as_deref().and_then(|key| {
                        let mut after = run.clone();
                        crate::plan::apply_voucher(&mut after, key, data).then(|| voucher_gain(run, &after, o.cost)).flatten()
                    }) {
                        o.long_mult = Some(l2.value(&g));
                    }
                }
            }
        }
        shop = again;
    }
    let lr = past_lr.as_ref().unwrap_or(&lr);
    // (the jokers let go by the long run the options are valued on)
    let long_note = long_note_on(lr);
    // Any booster pack can be skipped instead of picking from it (card.lua: every kind
    // calls `skipping_booster`), so each pick is worth at least skipping it: ×1.00, or more
    // with a joker that grows from it (`LongRun::event`; on the long run the options are
    // valued on, for the skip verdict's tags below)
    let skip = lr.event(RunEvent::SkipPack);
    let skip_note = if skip > 1.0 { format!(" · or skip it for {} (×{skip:.2} by Ante 8)", lr.event_note(RunEvent::SkipPack)) } else { String::new() };
    {
        let base = spending.factor(lr, run.dollars).max(1e-9);
        // money tarots' own values too (The Hermit, Temperance): their money is held as well
        for t in tarots.iter_mut().filter(|t| t.money_gain > 0.0 && t.deck.is_none() && t.decks.is_empty()) {
            if let Some(l) = t.long_mult.as_mut() {
                *l *= spending.factor(lr, run.dollars + t.money_gain) / base;
            }
        }
        for o in options.iter_mut() {
            let m = o.money_after + extra_money.get(&o.label).copied().unwrap_or(0.0);
            // (from the joker row it leaves, its rent, money and interest your board's: its long
            // run counts its own; the joker it puts on at its own By Ante 8: `option_factor`)
            let b = &o.board;
            let row = BoardChange { removed: b.removed.clone(), added: b.added.map(|a| AddedJoker { rent: 0.0, money: 0.0, interest: 0.0, ..a }), slots: b.slots, ..BoardChange::default() };
            // (a joker bought or a Buffoon pack's pick at the option's By Ante 8; a tarot's joker,
            // Judgement's or Ankh's copy, at none: the tarot's long run isn't the joker's)
            let added = matches!(o.kind.as_str(), "joker" | "pack").then(|| o.long_mult.unwrap_or(1.0));
            let f = spending.option_factor(lr, m, &row, added, base);
            if (f - 1.0).abs() > 1e-6 {
                o.long_mult = Some(o.long_mult.unwrap_or(1.0) * f);
            }
        }
    }
    rank_on_screen(&mut options, base_reach, now_rounds(&ctx), next_rounds(&ctx));
    let beside_pack = beside_pack_notes(&options);
    lap("ranking");
    // Skip or play the blind you're choosing now; in the shop (no pack open), the next blind
    // still to come, whose tag is known from the ante's start: what you spend there and whether
    // you'll skip go together, so it's worked out with the money you have now
    let mut blind_views = blind_views;
    if let Some(bi) = skip_blind_at(&blind_views, run) {
        let bv = blind_views[bi].clone();
        let p_blind = bv.p_win.unwrap_or(1.0);
        let p_boss = base_odds.get(key_round).map_or(0.0, |o| o.0);
        let value = |c: &Candidate| measured_p(&ctx, c, key_round, p_boss);
        // (a boss reroll you hold used on this ante's boss and the next ante's where the money
        // left pays it, as the shop ranking's walks use it: `Scores::with_reroll`)
        let kept = Kept::Chances(ctx.scores_with(key_round, &base_odds, reroll_usable(run, None, true)));
        let (_, k) = shops_ahead(run, false);
        // (playing: the blind's money is in `gain`, so the shop after it adds none; skipping: no
        // shop after it, and it pays nothing; each side from the board it leaves, `from`: below)
        let survive_with = |money: f64, shops: Shops, p0: f64, from: Start| money_value_with(lr, &pool_entries, &kept, p0, money, shops, from).max(p0).min(1.0);
        // (and each walk's gain, for what the side's value owes to the shops' luck: `compare::Noise`)
        let survive_walks = |money: f64, shops: Shops, p0: f64, from: Start| {
            let mut gains = vec![];
            let at = money_value_walks(lr, &pool_entries, &kept, p0, money, shops, from, Some(&mut gains));
            // (read no lower than where it starts, as `survive_with`: there its luck moves nothing)
            if at < p0 {
                gains.clear();
            }
            (at.max(p0).min(1.0), gains)
        };
        let after_play = |after: usize| Shops { prepaid: 1, ..Shops::after(after) };
        let after_skip = |after: usize| Shops { dropped: 1, ..Shops::after(after) };
        // Each side's walks start from the board it leaves with its jokers a find may take the
        // place of, as a shop option's do (`BoardChange::start`): playing, your board with yours
        // (`owned_chances`); skipping, the board the skip leaves (`tag_joker`, below)
        let owned = owned_chances(lr, key_round, opts.sims);
        let (mine, replaced) = (BoardChange::default().owned(&owned, 1.0), replaced_ratios(&pool_entries, &owned));
        let play_from = BoardChange::default().start(&mine, 1.0, board_rent, None, &replaced);
        // money spent once, and held (rerolls and packs), as for every option
        let gain_long = |g: &Gain| lr.value(g) * spending.factor(lr, run.dollars + g.money) / spending.factor(lr, run.dollars).max(1e-9);
        let money_long = |delta: f64| gain_long(&Gain::money(delta));
        // Money cards you hold (Immolate, Hermit…) get used either way: in the blind when you
        // play it, or inside the pack / before the boss when you skip.
        let held: f64 = run.consumables.iter().filter_map(|c| tarots.iter().find(|t| t.key == c.key)).map(|t| t.money_gain.max(0.0)).sum();
        // Playing: this blind, then its cash-out for the shops ahead (`LongRun::cashed_out`)
        // Rent is charged at the end of a round you play (card.lua calculate_rental): a
        // skipped blind has no round end, so skipping saves it.
        let rent_now = board_rent;
        // Only a played round has an end: it pays for how it's played (the hands left, the
        // cards, the money jokers: `LongRun::round_money_now`, on this ante's plain blinds) and
        // a Blue Seal held then makes a planet (and grows Constellation)
        let blue = run.full_deck().iter().filter(|c| c.seal == Some(crate::model::Seal::Blue)).count();
        // the money cards counted as used either way (above) don't hold a slot at round end
        let used = run.consumables.iter().filter(|c| tarots.iter().any(|t| t.key == c.key && t.money_gain > 0.0)).count() as i64;
        let free = (run.consumable_slots - run.consumables.len() as i64 + used).max(0) as usize;
        let seal_planets = seal_planets_a_round(round_now(run), blue, run.full_deck().len(), free);
        // (the round's rent, then its cash-out: `LongRun::cashed_out`)
        let gain = lr.cashed_out(run.dollars + held, rent_now, bv.reward as f64) - run.dollars;
        // The blind between the one on offer and the boss (the Big Blind when the Small is on
        // offer), which both sides play: with one, the play side's walk gives the boss's chance
        // after each shop (`money_value_by_shop`, one policy for all), the one before the blind
        // between lifting it (below)
        let between = run.blinds.iter().skip_while(|b| b.slot != bv.slot).skip(1).find(|b| b.slot != "Boss" && b.state == "Upcoming");
        // (the play side's walk to the boss: each shop's chance, and each walk's gain)
        let mut play_walks = vec![];
        let play_shops = if between.is_some() {
            value::money_value_by_shop(lr, &pool_entries, &kept, p_boss, run.dollars + gain, after_play(k), play_from, Some(&mut play_walks))
        } else {
            vec![]
        };
        let play_boss = match play_shops.last() {
            Some(&p) => {
                if p < p_boss {
                    play_walks.clear();
                }
                p.max(p_boss).min(1.0)
            }
            None => {
                let (p, gains) = survive_walks(run.dollars + gain, after_play(k), p_boss, play_from);
                play_walks = gains;
                p
            }
        };
        // (the play side's: the skip side's own is told below)
        let p_play_boss = p_boss;
        let mut play_long = money_long(gain);
        if seal_planets > 0.0 {
            let main: Vec<(crate::engine::HandType, f64)> = top_hand.map(|t| vec![(t, seal_planets)]).unwrap_or_default();
            play_long = lr.value(&Gain { money: gain, planets: main, ..Default::default() });
        }
        // Skipping: one shop fewer before the boss, plus the tag, on the board the skip
        // leaves (`Board::after`: a joker that grows from a skipped blind, Throwback), for this
        // ante's boss and the next ante's. The jokers the shops and packs ahead may show are
        // measured on your board as it is: their lift on top of a grown board is understated.
        let skip_grows = ctx.base.changes_with(RunEvent::SkipBlind);
        let mut skip_base = ctx.base.clone();
        skip_base.after(RunEvent::SkipBlind, 1.0);
        // The boss after a skipped Big Blind is the next round played: the Juggle Tags you hold
        // act there (`RoundStart::juggle`; played, the Big Blind takes them)
        let skip_spec = ctx.specs.get(key_round).map(|sp| {
            let mut sp = sp.clone();
            if bv.slot == "Big" {
                sp.start.juggle += run.round_start_tags();
            }
            sp
        });
        // (the skip side's chance at this ante's boss from here on: `p_boss` stays the play
        // side's in `value` and `play_survive`, both above)
        let p_boss = match &skip_spec {
            // (at least the board as it is, as for every skip-side board below)
            Some(sp) if skip_grows || sp.start.juggle > 0 => ctx.odds_one(&skip_base, sp, spec_rounds(sp, opts.sims)).0.max(p_boss),
            _ => p_boss,
        };
        let key = bv.skip_tag.as_ref().map_or("", |t| t.key.as_str()).to_string();
        let name = bv.skip_tag.as_ref().map_or(String::new(), |t| t.name.clone());
        let shop_before_boss = k > 1;
        let rarity_avg = |r: u8| {
            let xs: Vec<&Candidate> = pool_entries.iter().filter(|c| c.rarity_n == r).collect();
            let n = xs.len().max(1) as f64;
            (xs.iter().map(|c| value(c).max(p_boss)).sum::<f64>() / n, xs.iter().map(|c| c.long_mult.unwrap_or(1.0).max(1.0)).sum::<f64>() / n)
        };
        // What a tag taken (and its copies) gives the skip side: money now, money after the
        // boss (Investment's), the boss's chance with it, its long run (By Ante 8, its money
        // apart), the boards it leaves for the next ante's boss
        struct TagTake {
            money: f64,
            later: f64,
            boss_p: f64,
            long: f64,
            next_boards: Vec<(f64, Board)>,
            valued: bool,
            what: String,
        }
        // A Double Tag you hold copies the next tag taken (tag.lua `Tag:apply_to_run`, 'tag_add',
        // which functions/UI_definitions.lua `add_tag` gives every tag held: each one not yet
        // triggered adds one copy; a Double Tag itself isn't copied, its description says, not read in
        // the Lua here, and isn't valued either way), read by what it does (its
        // config type in data/game.json), so a skip takes its tag 1 + d times. Playing keeps
        // them for the next tag taken (below)
        let copies_tag = |k: &str| data.tag(k).and_then(|t| t.config.get("type")).and_then(|t| t.as_str()) == Some("tag_add");
        let doubles = if copies_tag(&key) { 0 } else { run.tags.iter().filter(|t| copies_tag(t)).count() };
        // The joker slots free for a tag's jokers (one at least: a full board sells for the best)
        let room = (run.joker_slots - run.jokers.len() as i64).max(1) as usize;
        // What taking a tag `n` times with `dollars` held gives the skip side (`TagTake`):
        // `chance` false reads only its money and long run (the Doubles playing keeps, valued on
        // a later tag), with no simulated round
        let take = |tag: &str, n: usize, dollars: f64, chance: bool| -> TagTake {
            let mut t = TagTake { money: 0.0, later: 0.0, boss_p: p_boss, long: 1.0, next_boards: if skip_grows { vec![(1.0, skip_base.clone())] } else { vec![] }, valued: true, what: String::new() };
            let mut rng = crate::engine::Rng::new(opts.seed ^ 0x5e1b);
            let ni = n as i32;
            // (the copies' packs or jokers past the first: heuristic, each the same again,
            // their long runs multiplied, the best card among them for this ante's boss)
            let times = |n: usize| if n > 1 { format!("{n} × ") } else { String::new() };
            let per_count = money_per_run_count(data, tag, run);
            t.what = match tag {
                "tag_charm" | "tag_ethereal" => {
                    let spectral = tag == "tag_ethereal";
                    let picks: Vec<(f64, f64)> = tarots.iter().zip(&tarot_long).filter(|(t, _)| t.in_pack_pool(data, spectral)).map(|(t, l)| (t.p_win.max(p_boss), *l)).collect();
                    let k_cards = if spectral { 2 } else { 5 };
                    if chance {
                        t.boss_p = best_of_packs(&picks.iter().map(|x| x.0).collect::<Vec<_>>(), k_cards, n);
                    }
                    // the Mega Arcana's second pick isn't counted (only skipping instead of it)
                    t.long = pack_value(&picks.iter().map(|x| x.1).collect::<Vec<_>>(), k_cards, (!spectral).then_some(1.0), skip).powi(ni);
                    format!("{}{}{skip_note}", times(n), if spectral { "a Spectral pack (2 cards, pick 1)" } else { "a Mega Arcana pack (5 tarots, pick 2; counted as your best 1)" })
                }
                "tag_buffoon" => {
                    if chance {
                        t.boss_p = expected_best(&ctx, &pool_entries, key_round, p_boss, 4 * n, 1.0, f64::INFINITY, per_rarity, &mut rng).max(p_boss);
                    }
                    // the second pick: its sell value (about $2.50), or skipping instead, as in the
                    // shop; a copy's pack past the joker slots free, that too for its best
                    let second = lr.value(&Gain::money(2.5)).max(skip);
                    let kept = n.min(room);
                    t.long = (long_draw(&pool_entries, 4, 1.0, 1.0, &mut rng) * second).powi(kept as i32) * (second * second).powi((n - kept) as i32);
                    format!("{}a Mega Buffoon pack (4 jokers, pick 2: your best 1, plus the other's sell value){skip_note}", times(n))
                }
                "tag_rare" | "tag_uncommon" => {
                    let r = if tag == "tag_rare" { 3 } else { 2 };
                    let (p, l) = rarity_avg(r);
                    if chance && shop_before_boss {
                        // (the best of the copies' jokers: the mean of one)
                        t.boss_p = if n > 1 {
                            let kinds: Vec<(f64, f64)> = pool_entries.iter().filter(|c| c.rarity_n == r).map(|c| (1.0, value(c).max(p_boss))).collect();
                            best_of_drawn(&kinds, n, p_boss)
                        } else {
                            p
                        };
                    }
                    t.long = l.powi(n.min(room) as i32);
                    format!("{}a free {} joker in the next shop{}", times(n), if r == 3 { "Rare" } else { "Uncommon" }, if shop_before_boss { "" } else { " (after the boss)" })
                }
                "tag_economy" => {
                    // each copy doubles the money it then finds, at most its `max` (Economy's
                    // config; not read in the Lua here, but the owner's saves show it: $16 with
                    // one Double Tag became $64, $19 with two $116)
                    let max = data.tag(tag).and_then(|g| g.config.get("max")).and_then(|m| m.as_f64()).unwrap_or(40.0);
                    let mut held_now = dollars;
                    for _ in 0..n {
                        let m = held_now.clamp(0.0, max);
                        t.money += m;
                        held_now += m;
                    }
                    format!("+${:.0} now", t.money)
                }
                "tag_skip" => {
                    let bonus = data.tag(tag).and_then(|g| g.config.get("skip_bonus")).and_then(|m| m.as_f64()).unwrap_or(5.0);
                    t.money = bonus * (run.skips + 1) as f64 * n as f64;
                    format!("+${:.0} now", t.money)
                }
                // A tag that pays $ per hand played or per discard left unused this run (Handy,
                // Garbage): its config's rate (data/game.json `dollars_per_hand` /
                // `dollars_per_discard`) times the run's count as the save has it now: an
                // immediate tag, paid when it's given (tag.lua `Tag:apply_to_run`)
                _ if per_count.is_some() => {
                    let (rate, count, per) = per_count.unwrap_or_default();
                    t.money = rate * count.max(0) as f64 * n as f64;
                    format!("+${:.0} now (${rate:.0} a {per} this run: {count}{})", t.money, if n > 1 { format!(", {n} times") } else { String::new() })
                }
                "tag_investment" => {
                    let pays = data.tag(tag).and_then(|g| g.config.get("dollars")).and_then(|d| d.as_i64()).unwrap_or(0) * n as i64;
                    t.later = pays as f64;
                    format!("+${pays} after the boss")
                }
                "tag_meteor" => {
                    // Mega Celestial: 5 planets, pick 2. Your main hand's planet is in it 5 times in
                    // as many as the game offers (`main_planet_share`: 5 in 9 until a secret hand is
                    // played); each planet used grows Constellation by ×0.1 (card.lua). With the
                    // copies, the packs that show it (binomial), each its main hand's planet and
                    // another, the rest two others
                    let hit = (5.0 * main_planet_share(data, &ctx.base, top_hand)).min(1.0);
                    let grown = |levels: usize| {
                        let mut b = skip_base.clone();
                        for j in b.jokers.iter_mut().filter(|j| j.key == "j_constellation") {
                            j.x_mult += 0.2 * n as f64;
                        }
                        if let (true, Some(top)) = (levels > 0, top_hand) {
                            b.levels[top as usize] = value::add_levels(b.levels[top as usize], levels as f64);
                        }
                        b
                    };
                    let mut choose = 1.0;
                    let mut weighted: Vec<(f64, usize)> = (0..=n).map(|j| {
                        let w = choose * hit.powi(j as i32) * (1.0 - hit).powi((n - j) as i32);
                        choose = choose * (n - j) as f64 / (j + 1) as f64;
                        (w, j)
                    }).collect();
                    // (the most levels first, as one pack's hit before its miss)
                    weighted.reverse();
                    if chance {
                        let boards: Vec<(f64, Board)> = weighted.iter().map(|&(w, j)| (w, grown(j))).collect();
                        if let Some(sp) = ctx.specs.get(key_round) {
                            t.boss_p = boards.iter().map(|(w, b)| w * ctx.odds_one(b, sp, opts.sims).0).sum::<f64>().max(p_boss);
                        }
                        t.next_boards = boards;
                    }
                    // each pack: your main hand's planet and another, or two others; or one planet,
                    // then the pack skipped instead of the second
                    let or_skip = |main: usize| {
                        let others = 2 * n - main.min(top_hand.map_or(0, |_| n));
                        let g = Gain { planets: top_hand.filter(|_| main > 0).map(|t| vec![(t, main as f64)]).unwrap_or_default(), other_planets: others as f64, ..Default::default() };
                        let v = lr.value(&g);
                        if skip <= 1.0 {
                            return v;
                        }
                        let mut one = g.clone().with_event(RunEvent::SkipPack, n as f64);
                        let less = (n as f64).min(one.other_planets);
                        one.other_planets -= less;
                        if less < n as f64 {
                            one.planets.clear();
                        }
                        v.max(lr.value(&one))
                    };
                    t.long = weighted.iter().map(|&(w, j)| w * or_skip(if top_hand.is_some() { j } else { 0 })).sum();
                    let cons = run.jokers.iter().any(|j| j.key == "j_constellation");
                    format!("{}a Mega Celestial pack (5 planets, pick 2){}{skip_note}", times(n), if cons { format!("; Constellation +×{:.1} from the {} planets", 0.2 * n as f64, if n == 1 { "two".to_string() } else { (2 * n).to_string() }) } else { String::new() })
                }
                "tag_juggle" if bv.slot == "Big" => {
                    if chance && let Some(sp) = &skip_spec {
                        let mut sp = sp.clone();
                        sp.start.juggle += n as i64;
                        t.boss_p = ctx.odds_one(&skip_base, &sp, opts.sims).0.max(p_boss);
                    }
                    format!("+{} hand size for the boss", 3 * n)
                }
                // (the Big Blind between is the next round played: counted with it, below)
                "tag_juggle" if between.is_some() && ctx.specs.get(key_round).is_some() => format!("+{} hand size for the Big Blind", 3 * n),
                _ => {
                    t.valued = false;
                    format!("{name}: its effect isn't valued, only what skipping costs")
                }
            };
            t
        };
        let copies = 1 + doubles;
        let TagTake { money, later, boss_p, long, next_boards, valued, what } = take(&key, copies, run.dollars, true);
        // An Investment Tag pays its `dollars` at the next boss's cash-out (tag.lua
        // `Tag:apply_to_run`, 'eval'), each copy its own: after this ante's boss, so in the money
        // the next ante's shops spend on the skip side, not in this ante's (`Shops::boss_bonus`)
        let investment = later as i64;
        // The skip itself is an event the board can grow from (`G.GAME.skips`: Throwback)
        let skipped = lr.event(RunEvent::SkipBlind);
        let grows = (skipped > 1.0).then(|| format!("skipping grows {} (×{skipped:.2} by Ante 8)", lr.event_note(RunEvent::SkipBlind)));
        let what = match &grows {
            Some(g) => format!("{what} · {g}; this ante's boss and the next ante's on the grown board, the jokers ahead measured on your board as it is: their lift on top understated"),
            None => what,
        };
        // Playing keeps the Doubles for the next tag you skip for, which they copy as skipping
        // here copies this one: what its `doubles` copies add to the one the skip takes anyway,
        // valued as the skip side values them (`take`, 1 + d copies over 1, its money on top of
        // the round's and the tag's own), in the long run only (By Ante 8, under the measure's
        // square root as the long run of every option: what they'd add to an ante's chance or
        // the strength at the next ante's boss isn't counted, where a money tag's copies on the
        // skip side count in that strength too: gap 21). With
        // the Small Blind on offer, the Big Blind's tag comes next, skipped as often as you skipped
        // for that tag; then a later blind before the run's end (the win ante's boss), each one
        // skipped as often as you skip a blind with a choice, for a tag as the tags you skipped
        // for (`TAG_SKIPS`, the owner's history; a copy of one whose effect isn't valued, or that
        // acts only on a round's chance, as the mean of those valued). Heuristic: valued on your board as it is, as if taken now, its money from the money after this round with nothing spent in the shops between
        let big_tag = if bv.slot == "Small" { run.blinds.iter().find(|b| b.slot == "Big" && b.state == "Upcoming").and_then(|b| b.skip_tag.clone()) } else { None };
        let (kept, kept_for) = if doubles > 0 && valued {
            // (a tag that acts only on a round's chance, Juggle, has nothing in the long run:
            // as one not valued, whatever the blind on offer now; a money tag's money on top of
            // the round's and its own copy's, as the skip side counts its own: money isn't worth
            // the same at every amount, `Spending::factor` flat up to the planet-level cap and
            // rising past it; read only for a tag that pays money, `LongRun::value` simulating
            // rounds)
            let chance_only = |tag: &str| data.tag(tag).and_then(|g| g.config.get("type")).and_then(|t| t.as_str()) == Some("round_start_bonus");
            let worth = |tag: &str| {
                let at = run.dollars + gain;
                let (one, all) = (take(tag, 1, at, false), take(tag, 1 + doubles, at, false));
                let (m1, m) = (one.money + one.later, all.money + all.later);
                let money = if m == m1 { 1.0 } else { gain_long(&Gain::money(gain + m)) / gain_long(&Gain::money(gain + m1)).max(1e-9) };
                (all.valued && !chance_only(tag)).then(|| all.long / one.long.max(1e-9) * money)
            };
            let worths: Vec<(&str, f64, Option<f64>)> = TAG_SKIPS.iter().filter(|r| r.2 > 0.0).map(|&(tag, _, skips)| (tag, skips, worth(tag))).collect();
            let (w, sum) = worths.iter().fold((0.0, 0.0), |(w, s), &(_, skips, v)| match v {
                Some(v) => (w + skips, s + skips * v),
                None => (w, s),
            });
            let mix = if w > 0.0 { sum / w } else { 1.0 };
            let (offers, skips) = TAG_SKIPS.iter().fold((0.0, 0.0), |(o, s), r| (o + r.1, s + r.2));
            let blinds_left = 2 * (run.win_ante - run.ante).max(0);
            let skip_later = 1.0 - (1.0 - skips / offers).powi(blinds_left as i32);
            let after_big = skip_later * mix + (1.0 - skip_later);
            let later_note = if blinds_left > 0 { format!("a later tag {:.0}% (a blind skipped {:.0}% of the time)", 100.0 * skip_later, 100.0 * skips / offers) } else { "no later blind before the run ends".to_string() };
            match big_tag.as_deref() {
                Some(t) => {
                    let rate = TAG_SKIPS.iter().find(|r| r.0 == t).map_or(0.0, |r| r.2 / r.1);
                    let name = data.tag(t).map_or(t.to_string(), |g| g.name.clone());
                    let wt = worths.iter().find(|x| x.0 == t).map_or_else(|| worth(t), |x| x.2);
                    let (wb, valued_b) = wt.map_or((mix, if chance_only(t) { " (it acts on a round, nothing by Ante 8: valued as the other tags' average)" } else { " (not valued: as the other tags' average)" }), |v| (v, ""));
                    (rate * wb + (1.0 - rate) * after_big, format!("the Big Blind's {name}{valued_b} {:.0}%, then {later_note}", 100.0 * rate))
                }
                None => (after_big, later_note),
            }
        } else {
            (1.0, String::new())
        };
        let play_long = play_long * kept;
        let what = if doubles > 0 && valued {
            let (s, copy, them) = if doubles > 1 { ("s", "copy", "them") } else { ("", "copies", "it") };
            format!("{what} · your {doubles} Double Tag{s} {copy} it; playing keeps {them} for the next tag you skip for: ×{kept:.2} by Ante 8 (skipped as often as in your saved runs: {kept_for}; heuristic, as if taken now, from your money after this round)")
        } else {
            what
        };
        // The skip side's walks of this ante start from the board it leaves (`BoardChange`; the
        // next ante's start from your board, below: gap 39): the joker a Rare
        // or Uncommon Tag gives in the next shop, or a Buffoon Tag's pack's pick, in a free slot
        // (on a full board none: what it adds is in the tag's chance alone), selling for half a
        // pool joker of its rarity's price on average and a rental as often as the stake makes
        // them (`BoardChange::buffoon_pick`; a copy's joker past the first isn't one more on the
        // walk's board: a heuristic), one a find may later take the place of; its scores against
        // your board the multiplier the tag's chance at this ante's boss gives on your board's
        // scores there (`Scores::ratio_for`, 1 where it doesn't raise it) with the skip's own
        // growth in it (Throwback's: the joker carries the skip side's whole ratio, gap 39's
        // case not fixed), as a shop option's walk
        // starts from its own chance (before 2026-12-09 every skip side walked your board from
        // the tag's raised chance, its finds read on your board's scores: the queue's "One
        // estimate of what money buys", (d))
        // (a Rare or Uncommon Tag's joker comes in the next shop, `store_joker_create`: after a
        // skipped Big Blind that's past this ante's boss, so it's on no walk of this ante; a
        // Buffoon Tag's pack opens at once, tag.lua `new_blind_choice`)
        let tag_joker = match key.as_str() {
            "tag_rare" | "tag_uncommon" if !shop_before_boss => BoardChange::default(),
            "tag_rare" | "tag_uncommon" | "tag_buffoon" => {
                let r = match key.as_str() { "tag_rare" => Some(3), "tag_uncommon" => Some(2), _ => None };
                let xs: Vec<f64> = pool_entries.iter().filter(|c| r.is_none_or(|r| c.rarity_n == r)).map(|c| c.cost as f64).collect();
                let price = if xs.is_empty() { 0.0 } else { xs.iter().sum::<f64>() / xs.len() as f64 };
                BoardChange::buffoon_pick(run, price.round() as i64, 1)
            }
            _ => BoardChange::default(),
        };
        // (its scores at a chance `p` it starts from: also for its slope, as a shop option's. A
        // skip that leaves your board as it is, no joker added and its chance playing's, walks
        // from your board at every chance, as playing does and as the shop ranking's options that
        // leave your board do (`on_board`), so the two sides read the same slope on the same
        // board; any other skip reads its scores at every chance, with no gate at playing's)
        let key_scores = Scores::of(&ctx, key_round, &base_odds);
        let skip_on_board = tag_joker.added.is_none() && boss_p <= p_play_boss;
        let skip_ratio_at = |p: f64| if skip_on_board { 1.0 } else { key_scores.ratio_for(p, opts.sims, None) };
        let skip_ratio = skip_ratio_at(boss_p);
        let skip_mine = tag_joker.owned(&owned, skip_ratio);
        let skip_from = tag_joker.start(&skip_mine, skip_ratio, board_rent, None, &replaced);
        let (skip_boss, skip_walks) = survive_walks(run.dollars + held + money, after_skip(k.saturating_sub(1)), boss_p, skip_from);
        // With a blind between, each side's chance through this ante from the blind on offer's
        // end is the boss's as its walk estimates it (above) times what the blind between does to
        // it (`value::Ahead::before_boss`: the runs it loses, and what the board grows in it,
        // Green Joker's Mult or Space Joker's levels, so more than 1 where that outweighs its
        // risk; the product at most a sure pass): the two played one after the other on the same
        // runs, as Best play counts the blinds ahead, from your board as it is on the play side
        // (what the blind on offer's round leaves it isn't carried) and the board the skip
        // leaves on the other, each blind carrying what the shops before it find with that
        // side's money (playing, the shop after the blind on offer before the blind between,
        // read off the boss's own walk, and both before the boss; skipping, none before the
        // blind between and one before the boss), so the shop playing buys before it is
        // credited. A tag that acts at once (tag.lua `new_blind_choice`: a pack's pick, Meteor's
        // planets) lifts the blind between by what it adds to the boss; the joker a Rare or
        // Uncommon Tag gives (`store_joker_create`) and the money tags' money come in the shop
        // after it. The Juggle Tags you hold act at the next round played (`round_start_bonus`):
        // the blind on offer when you play it, the one between when you skip.
        let tag_type = data.tag(&key).and_then(|t| t.config.get("type")).and_then(|t| t.as_str()).unwrap_or("");
        let boss_spec = ctx.specs.get(key_round);
        let (play_rest, skip_survive) = match (between, boss_spec, play_shops.first()) {
            (Some(bl), Some(boss), Some(&play_big)) => {
                let through = |base: &Board, juggle: i64, lifts: [f64; 2]| {
                    let sides = ctx.with_ahead(base.clone(), vec![upcoming_spec(bl, run, &ctx.fresh_deck, juggle), boss.clone()]);
                    value::Ahead::with_lifts(&sides, lifts.to_vec(), lifts.to_vec()).map_or(1.0, |a| a.before_boss())
                };
                let at_once = if tag_type == "new_blind_choice" { boss_p - p_boss } else { 0.0 };
                let juggle = run.round_start_tags() + if tag_type == "round_start_bonus" { copies as i64 } else { 0 };
                let play = play_boss * through(&ctx.base, 0, [play_big - p_play_boss, play_boss - p_play_boss]);
                let skip = skip_boss * through(&skip_base, juggle, [at_once, skip_boss - p_boss]);
                (play.min(1.0), skip.min(1.0))
            }
            _ => (play_boss, skip_boss),
        };
        let play_survive = p_blind * play_rest;
        // (the tag's money, now and after the boss, on top of the money cards', one sum: money
        // isn't worth the same at every amount, `Spending::factor`)
        let skip_long = long * gain_long(&Gain::money(held + money + later).with_event(RunEvent::SkipBlind, 1.0));
        // The next ante's boss: the board's chance there plus the shops before it (one fewer
        // when you skip), so being stronger sooner counts.
        let (play_strength, mut skip_strength) = (1.0, 1.0);
        // (each side's next-ante boss: its chance, its slope on the chance it starts from, each
        // walk's gain there, and what its money finds for the strength there, each walk's gain)
        type Luck = (f64, (f64, f64), Vec<f64>, f64, Vec<f64>);
        let mut next_luck: [Luck; 2] = Default::default();
        let (play_next, skip_next) = match ctx.specs.iter().position(|x| x.horizon) {
            Some(hz) => {
                let p_next = base_odds.get(hz).map_or(0.0, |o| o.0);
                let kept_next = Kept::Chances(ctx.scores_with(hz, &base_odds, reroll_usable(run, None, false)));
                let shops_next = k + 3;
                let skip_next_shops = Shops { boss_bonus: investment, ..after_skip(shops_next - 1) };
                let next_with = |money: f64, shops: Shops, p0: f64, from: Start| money_value_with(lr, &pool_entries, &kept_next, p0, money, shops, from).max(p0).min(1.0);
                let next_walks = |money: f64, shops: Shops, p0: f64, from: Start| {
                    let mut gains = vec![];
                    let at = money_value_walks(lr, &pool_entries, &kept_next, p0, money, shops, from, Some(&mut gains));
                    if at < p0 {
                        gains.clear();
                    }
                    (at.max(p0).min(1.0), gains)
                };
                // (the boards the skip leaves there, each with its weight: its chance and mean score)
                let next_odds: Vec<(f64, f64, f64)> = next_boards.iter().map(|(w, b)| {
                    let o = ctx.odds_one(b, &ctx.specs[hz], spec_rounds(&ctx.specs[hz], opts.sims));
                    (*w, o.0, o.1.mean)
                }).collect();
                let base_hz = base_odds.get(hz).map_or(0.0, |o| o.1.mean);
                let target = ctx.specs[hz].start.target.max(1.0);
                // (each pool joker's scores there against your board's)
                let ratio = |c: &Candidate| c.reach.get(hz).map_or(1.0, |r| r * target / base_hz.max(1e-9));
                // The skip side's chance there: the boards the skip leaves (Meteor's planets, a joker
                // the skip grows), else your board's. A tag's pack or joker counts in its long run
                // only, not there: neither in the chance nor in the strength below, nor on the
                // board either walk starts from (tried
                // 2026-12-04 and not kept, read as the shop reads the same card on offer, by its
                // strength there: it turned the owner's sampled Charm, Ethereal, Rare, Uncommon
                // and Buffoon Tags to skip where they played, verdicts against their choice 24 ->
                // 36 of 75 with the chance, 24 -> 30 in the strength alone, on a reading the shop
                // judge has found high on Arcana packs; gap 39)
                let skip_p0 = if next_odds.is_empty() { p_next } else { next_odds.iter().map(|(w, p, _)| w * p).sum::<f64>().max(p_next) };
                // Each side's strength there, as the shop ranking reads an option's next-ante
                // strength (`next_strength`): your board's, times what its money finds in the
                // shops before that boss, each pool joker's scores there against your board's
                // (`Kept::Weighted`, the walk's finds as score multipliers), the skip side's
                // times what the boards the skip leaves add there. Each side's finds start from the
                // board it leaves, as its chance's walks (above): yours with your jokers to swap,
                // each its scores there against your board without it (`owned_in`, as the shop
                // ranking's next-ante strength reads them), and the skip side's from your board too:
                // the tag's joker's strength isn't counted there (gap 39), and on the board it would
                // only take a slot and charge its rent (a one-way lean against skipping)
                if base_hz > 0.0 {
                    let kept_w = Kept::Weighted(&ratio);
                    let owned_w = owned_in(lr, hz, &|_, m| m);
                    let replaced_w = replaced_ratios(&pool_entries, &owned_w);
                    let play_w = BoardChange::default().owned(&owned_w, 1.0);
                    let froms = [BoardChange::default().start(&play_w, 1.0, board_rent, None, &replaced_w), BoardChange::default().start(&play_w, 1.0, board_rent, None, &replaced_w)];
                    let finds = |money: f64, shops: Shops, from: Start| {
                        let mut gains = vec![];
                        (money_value_walks(lr, &pool_entries, &kept_w, 1.0, money, shops, from, Some(&mut gains)).max(1e-9), gains)
                    };
                    // (Meteor's planets, a joker the skip grows: the boards it leaves, at least yours)
                    let left = if next_odds.is_empty() { 1.0 } else { next_odds.iter().map(|(w, _, m)| w * m / base_hz).sum::<f64>().max(1.0) };
                    // (read against the play side's: each side's finds alone count every shop to that
                    // boss, ×4 at Ante 1, where only the two sides' ratio parts them)
                    let sides = par_map(&[(run.dollars + gain, after_play(shops_next), 0), (run.dollars + held + money, skip_next_shops, 1)], |&(m, sh, side)| finds(m, sh, froms[side]));
                    let [(play, play_found), (skip, skip_found)]: [(f64, Vec<f64>); 2] = sides.try_into().unwrap_or_default();
                    skip_strength = left * skip / play;
                    (next_luck[0].3, next_luck[0].4, next_luck[1].3, next_luck[1].4) = (play, play_found, skip, skip_found);
                }
                let n = next_rounds(&ctx);
                let floor = three_wins(n);
                // (each side from the board it leaves, as this ante's: the skip side's scores there
                // the multiplier its chance gives on your board's, 1 where the skip leaves yours)
                let owned_n = owned_chances(lr, hz, n);
                let replaced_n = replaced_ratios(&pool_entries, &owned_n);
                let hz_scores = Scores::of(&ctx, hz, &base_odds);
                // (as this ante's: a skip that leaves your board there walks from it at every
                // chance. The tag's joker isn't on the skip side's board there, as in the strength
                // below: its strength there isn't counted (gap 39), so on the walk it would only
                // take a slot and charge its rent; before 2026-12-12 it was, at the skip side's
                // chance and no strength of its own, the review's H3)
                let next_on_board = skip_p0 <= p_next;
                let ratio_n_at = |p: f64| if next_on_board { 1.0 } else { hz_scores.ratio_for(p, n, None) };
                let skip_ratio_n = ratio_n_at(skip_p0);
                let play_n = BoardChange::default().owned(&owned_n, 1.0);
                let froms = [BoardChange::default().start(&play_n, 1.0, board_rent, None, &replaced_n), BoardChange::default().start(&play_n, skip_ratio_n, board_rent, None, &replaced_n)];
                let walked = par_map(&[(run.dollars + gain, after_play(shops_next), p_next, 0), (run.dollars + held + money, skip_next_shops, skip_p0, 1)], |&(money, shops, p0, side)| {
                    let (at, gains) = next_walks(money, shops, p0, froms[side]);
                    // (the skip side's start read again at each chance, as this ante's)
                    let with_x = |x: f64| {
                        if side == 0 {
                            return next_with(money, shops, x, froms[0]);
                        }
                        next_with(money, shops, x, BoardChange::default().start(&play_n, ratio_n_at(x), board_rent, None, &replaced_n))
                    };
                    (at, slope_at(|x| with_x(x).max(floor), at.max(floor), p0, n), gains)
                });
                for (side, (at, slope, gains)) in walked.into_iter().enumerate() {
                    (next_luck[side].0, next_luck[side].1, next_luck[side].2) = (at, slope, gains);
                }
                (next_luck[0].0, next_luck[1].0)
            }
            None => (1.0, 1.0),
        };
        // This ante and the next ante's boss each counted at least the chance told from none in
        // its rounds, as the shop ranking counts them (`option_value`): a round hopeless both ways
        // is the same factor on both sides, so the rest decides (what skipping gives and costs
        // later), and a lucky round or two doesn't
        // (this ante round by round: playing, the blind on offer, then the boss with the blind
        // between if any; skipping, the boss with the blind between if any)
        let (now_floor, next_floor) = (three_wins(now_rounds(&ctx)), three_wins(next_rounds(&ctx)));
        let play_now = p_blind.max(now_floor) * play_rest.max(now_floor);
        // On the shop ranking's measure (`shop_measure`): the long run's geometric mean with the
        // strength at the next ante's boss, as every shop option's (the design's top: one measure
        // ranks shop options, skip-or-play and the best play)
        let (play_value, skip_value) = (shop_measure(play_now, play_next, next_floor, play_long, play_strength), shop_measure(skip_survive.max(now_floor), skip_next, next_floor, skip_long, skip_strength));
        let (pv, sv) = (play_value, skip_value);
        // A tag whose effect isn't valued leaves no verdict (only what skipping costs is in the
        // numbers)
        // What each side's value owes to luck (`compare::Noise`), as the shop ranking's options'
        // (`rank_options`): this ante's boss, its rounds by the walk's slope on the chance it
        // starts from and each walk's gain (the same rounds and shops for both sides, so what both
        // owe to one lucky round or shop cancels); playing, the blind on offer's own rounds too;
        // the next ante's boss the same way, and the strength the two sides' money finds there
        // (its square root in the measure). A chance under the one told from none adds none
        // (it's the floor's, the same both ways). Not in it, as not in the shop ranking's: the
        // long run's own rounds, the pool's screen, a tag's own estimate (its pack's or joker's
        // chance at the boss, read on your board's rounds here), the Big Blind's chained runs
        // (`Ahead::before_boss`, a ratio on runs both sides share), the next ante's boards a tag
        // leaves (read on your board's rounds)
        let mut noise = [compare::Noise::default(), compare::Noise::default()];
        {
            let won = |r: &SampledRounds| r.iter().map(|x| x.won as u8 as f64).collect::<Vec<_>>().into_iter();
            let n = now_rounds(&ctx);
            let boss_rounds = base_odds.get(key_round).and_then(|o| o.1.rounds.clone());
            let sides = [(run.dollars + gain, after_play(k), p_play_boss, play_boss, play_rest, play_from), (run.dollars + held + money, after_skip(k.saturating_sub(1)), boss_p, skip_boss, skip_survive, skip_from)];
            let counted = |&(_, _, _, at, rest, _): &(f64, Shops, f64, f64, f64, Start)| rest >= now_floor && at > 0.0;
            // (the skip side's start read again at each chance, as a shop option's walk is)
            let at_x = |side: usize, x: f64, money: f64, shops: Shops| {
                if side == 0 {
                    return survive_with(money, shops, x, play_from);
                }
                let r = skip_ratio_at(x);
                let mine = tag_joker.owned(&owned, r);
                survive_with(money, shops, x, tag_joker.start(&mine, r, board_rent, None, &replaced))
            };
            let slopes = par_map(&[0usize, 1], |&k| {
                let side = &sides[k];
                (counted(side) && boss_rounds.is_some()).then(|| slope_at(|x| at_x(k, x, side.0, side.1).max(now_floor), side.3.max(now_floor), side.2, n))
            });
            for (side, ((s, sl), walks)) in sides.iter().zip(slopes).zip([&play_walks, &skip_walks]).enumerate() {
                if !counted(s) {
                    continue;
                }
                let at = s.3;
                if let (Some(sl), Some(r)) = (sl, boss_rounds.as_ref()) {
                    noise[side].add(ROUNDS, (sl.0 / at, sl.1 / at), won(r));
                }
                noise[side].add(SHOP_WALKS, (1.0 / at, 1.0 / at), walks.iter().copied());
            }
            // (the blind on offer, playing: its own rounds where it's the main simulation's)
            let own = ctx.specs.iter().position(|m| !m.horizon && !m.in_progress() && m.blind_key == run.blinds[bi].key && m.start.target == bv.target);
            if let Some(r) = own.and_then(|i| base_odds.get(i)).and_then(|o| o.1.rounds.clone()).filter(|_| p_blind >= now_floor && p_blind > 0.0) {
                noise[0].add(ROUNDS, (1.0 / p_blind, 1.0 / p_blind), won(&r));
            }
            let next_base = ctx.specs.iter().position(|x| x.horizon).and_then(|h| base_odds.get(h)).and_then(|o| o.1.rounds.clone());
            for (side, (at, sl, walks, _, _)) in next_luck.iter().enumerate() {
                if *at >= next_floor && *at > 0.0 {
                    if let Some(r) = next_base.as_ref() {
                        noise[side].add(ROUNDS, (sl.0 / at, sl.1 / at), won(r));
                    }
                    noise[side].add(SHOP_WALKS, (1.0 / at, 1.0 / at), walks.iter().copied());
                }
            }
            // (the skip side's strength is its finds over the play side's, as an option's is over
            // what keeping your money finds: both on its value, the play side's at 1)
            let ((_, _, _, play_found, play_walks), (_, _, _, skip_found, skip_walks)) = (&next_luck[0], &next_luck[1]);
            if *play_found > 0.0 && *skip_found > 0.0 {
                noise[1].add(SHOP_WALKS, (0.5 / skip_found, 0.5 / skip_found), skip_walks.iter().copied());
                noise[1].add(SHOP_WALKS, (-0.5 / play_found, -0.5 / play_found), play_walks.iter().copied());
            }
        }
        // Told apart as two shop options are (`clearly_better`): ahead by more than two standard
        // errors, that luck's and a margin for what no round shows added in squares (`SHOP_TIE`:
        // so by 3% of the larger at least), else close
        // (the error of the higher side over the other, as `clearly_better` reads it: the two
        // directions differ where a slope is read each way near none or a sure pass)
        let (hi, lo, error) = if sv > pv { (sv, pv, compare::over(&noise[1], sv, &noise[0], pv)) } else { (pv, sv, compare::over(&noise[0], pv, &noise[1], sv)) };
        let verdict = if !valued {
            "not modelled"
        } else if hi - lo > SHOP_ERRORS * error.hypot(SHOP_TIE * hi / SHOP_ERRORS) {
            if sv > pv { "skip" } else { "play" }
        } else {
            "close"
        };
        blind_views[bi].skip = Some(SkipCompare { play_survive, play_next, play_long, skip_survive, skip_next, skip_long, play_strength, skip_strength, play_value, skip_value, error, verdict: verdict.into(), tag: what, valued, grows, copies, kept });
    }
    // At a blind select with a boss reroll you can use on this ante's boss and its $10: rerolling
    // it against keeping it (`BossReroll`), your board as it is
    if let Some((bi, spec)) = boss_reroll_at(&ctx, run, &blind_views, key_round) {
        let into = ctx.reroll_into(spec);
        if !into.is_empty() {
            let keep = base_odds.get(key_round).map_or(0.0, |o| o.0);
            let rerolled = into.iter().map(|x| x.0).sum::<f64>() / into.len() as f64;
            // (each counted at least the chance told from none in its rounds: the boss shown on
            // its own, the bosses drawn on theirs together, `Ctx::reroll_into`)
            let into_rounds = (spec_rounds(spec, opts.sims) / NEXT_BOSS_SHARE).max(20) * into.len();
            let (keep_floor, into_floor, next_floor) = (three_wins(now_rounds(&ctx)), three_wins(into_rounds), three_wins(next_rounds(&ctx)));
            // (from your board with your jokers to swap, as the shop ranking's leaving walks)
            let hz_owned = ctx.specs.iter().position(|x| x.horizon).map_or(vec![], |hz| owned_chances(lr, hz, next_rounds(&ctx)));
            let (hz_mine, hz_replaced) = (BoardChange::default().owned(&hz_owned, 1.0), replaced_ratios(&pool_entries, &hz_owned));
            let next = |money: f64| match ctx.specs.iter().position(|x| x.horizon) {
                Some(hz) => {
                    let p_next = base_odds.get(hz).map_or(0.0, |o| o.0);
                    let kept = Kept::Chances(ctx.scores_with(hz, &base_odds, reroll_usable(run, None, false)));
                    let from = BoardChange::default().start(&hz_mine, 1.0, board_rent, None, &hz_replaced);
                    money_value_with(lr, &pool_entries, &kept, p_next, money, Shops::ahead(run, true), from).max(p_next).min(1.0)
                }
                None => 1.0,
            };
            let long = |delta: f64| lr.value(&Gain::money(delta)) * spending.factor(lr, run.dollars + delta) / spending.factor(lr, run.dollars).max(1e-9);
            let (keep_next, rerolled_next) = (next(run.dollars), next(run.dollars - BOSS_REROLL_COST));
            let (keep_long, rerolled_long) = (long(0.0), long(-BOSS_REROLL_COST));
            let keep_value = keep.max(keep_floor) * keep_next.max(next_floor) * keep_long;
            let reroll_value = rerolled.max(into_floor) * rerolled_next.max(next_floor) * rerolled_long;
            // (before the boss's own blind select the reroll can wait for it, with the board the
            // shops before it leave: rerolling now can't do better than deciding there)
            // (the chances told apart as the walks' reroll tells them, `Scores::with_reroll`: by
            // two standard errors, each no nearer 0 or 1 than 3 wins in its rounds)
            let var = |p: f64, n: usize| {
                let t = three_wins(n);
                p.clamp(t, 1.0 - t) * (1.0 - p.clamp(t, 1.0 - t)) / n.max(1) as f64
            };
            let per = into_rounds / into.len();
            let apart = (var(keep, now_rounds(&ctx)) + into.iter().map(|x| var(x.0, per)).sum::<f64>() / (into.len() * into.len()) as f64).sqrt() * SHOP_ERRORS;
            let verdict = if blind_views[bi].state != "Select" {
                "later"
            } else if (keep_value - reroll_value).abs() <= 0.03 * keep_value.max(reroll_value) || (reroll_value > keep_value && rerolled - keep <= apart) {
                "close"
            } else if reroll_value > keep_value {
                "reroll"
            } else {
                "keep"
            };
            let eligible = boss_pool(run, data, run.ante);
            let rough = eligible.iter().filter(|b| unmodelled_boss(&b.key).is_some()).count();
            let turned = eligible.iter().filter(|b| crate::engine::score::turns_cards_down(&b.key)).count();
            let note = [
                (rough > 0).then(|| format!("{rough} of them have rules that aren't simulated, so the reroll may look better than it is")),
                (turned > 0).then(|| format!("{turned} of them deal cards face down, decided over 4 draws of them (heuristic)")),
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join("; ");
            blind_views[bi].reroll = Some(BossReroll { keep, rerolled, bosses: into.len(), keep_next, rerolled_next, keep_long, rerolled_long, keep_value, reroll_value, verdict: verdict.into(), note });
        }
    }
    // The answer, from what the steps made: the outlook and Best play as far as they got,
    // `pending` what isn't made yet. Built once at the end, and at a blind select also before the
    // outlook (its answer so far at a deadline: Best play is a blind's, so only the outlook is
    // left by then)
    let assemble = |outlook: Option<Outlook>, best_play: Option<PlayAdvice>, pending: Vec<String>, steps_ms: Vec<(String, u128)>| -> Analysis {
        let grows = best_play.as_ref().is_some_and(|b| !b.grows.is_empty());
        let skips = blind_views.iter().any(|b| b.skip.is_some());
        let counts_ahead = best_play.as_ref().is_some_and(|b| b.counts_ahead);
        let sells_first = row_sale.is_some();
        Analysis {
            schema_version: 1,
            deck: run.deck.clone(),
            stake: run.stake,
            ante: run.ante,
            screen: format!("{:?}", run.screen),
            dollars: run.dollars,
            joker_slots: run.joker_slots,
            rounds: rounds.clone(),
            typical_hand: base_typical.clone(),
            hand_mix: hand_mix.clone(),
            jokers: jokers.clone(),
            order: order.clone(),
            shop: shop.clone(),
            rescue: rescue.clone(),
            blinds: blind_views.clone(),
            shop_tie: (!options.is_empty()).then(shop_tie),
            options: options.clone(),
            options_round: key_round,
            tarots: tarots.clone(),
            long_assumptions: long_note.clone(),
            outlook,
            style_groups: archetypes().into_iter().map(|(n, m, _)| (n.to_string(), m.iter().map(|k| k.to_string()).collect())).collect(),
            pool: pool_entries.clone(),
            shop_odds: shop_odds.clone(),
            best_play,
            gold: gold.map(|g| GoldSummary { have: g.have_gold, total: g.total, this_run_counts: run.stake >= 8 }),
            caveats: run.snapshot.caveats.clone(),
            heuristics: analysis_notes(&ctx, run, skips, holds, grows, counts_ahead).into_iter().chain((!pairs.sims.is_empty()).then_some(PAIR_NOTE)).chain(beside_pack.iter().copied()).chain(sells_first.then_some(ROW_SALE_NOTE)).collect(),
            save_age_secs: run.snapshot.age_secs,
            live: run.snapshot.live,
            order_tips: order_tips(run, data, &tarots),
            pending,
            elapsed_ms: t0.elapsed().as_millis(),
            work: None,
            steps_ms,
            time_limit: None,
        }
    };
    if let Some(sink) = blind_select_sink {
        (sink.0)(assemble(None, None, vec!["the outlook".to_string()], steps.borrow().clone()));
    }
    let outlook = if quick_blind { None } else { archetype_outlook(&ctx, run, data, &pool_entries, &hand_mix) };

    lap("outlook");
    // What the board a round leaves is worth in this ante's blinds still ahead (`value::Ahead`),
    // with the shops before each blind as the shop ranking counts them: what the money held buys
    let ahead = (run.screen.in_blind() && !run.hand.is_empty())
        .then(|| {
            let p_now = base_odds.get(key_round).map_or(0.0, |o| o.0);
            let kept = Kept::Chances(Scores::of(&ctx, key_round, &base_odds));
            // the boss's chance with `shops` shops before it (in a blind, all the shops before the
            // boss are `survival_with`'s, as many as the blinds ahead), from your board with your
            // jokers to swap, as the shop ranking's leaving walks (`owned_chances`)
            let owned = if pool_entries.is_empty() { vec![] } else { owned_chances(lr, key_round, opts.sims) };
            let (mine, replaced) = (BoardChange::default().owned(&owned, 1.0), replaced_ratios(&pool_entries, &owned));
            let from = BoardChange::default().start(&mine, 1.0, board_rent, None, &replaced);
            let with = |m: f64, shops: usize| money_value_with(lr, &pool_entries, &kept, p_now, m, Shops::after(shops), from).min(1.0);
            value::Ahead::new(&ctx, (!pool_entries.is_empty()).then_some((p_now, &with as &dyn Fn(f64, usize) -> f64)))
        })
        .flatten();
    let best_play = play::best_play(&ctx, lr, &spending, &tarots, &hand_order, ahead.as_ref(), places, advised);
    lap("best play");
    assemble(outlook, best_play, vec![], steps.take())
}

/// The heuristics every analysis names (`Analysis::heuristics`); Best play's and a boss's are
/// added where they apply
const HEURISTICS: [&str; 9] = [
        "Blind odds use a simple play/discard policy, not perfect play.",
        "The typical hand (each joker's share, a joker's score gain): the best play on fresh deals of your full deck, each deal a hand of a round dealt in turn, with the hands before it in that round counted (the hand types played: Card Sharp pays on a type the round played already, Supernova and Obelisk read the counts; the hands left: Acrobat and Dusk on its last; the cards left to draw: Blue Joker); its mean is a hand's, so a joker that adds hands moves it only through those. Heuristic: each play chosen as at a round's first hand, every round played to its last hand, the hands before not keeping their held cards; not modelled: what the hands before grow or wear down (Green Joker, Ice Cream), Loyalty Card's count of hands played.",
        "Card order within a play: +Mult cards first, Glass/Polychrome last.",
        "Every board is valued with its jokers as you'd arrange them (yours, the one each option leaves, and every board projected to Ante 8); where a joker you buy goes is the order advice once you have it. The order: the one worth most on 64 fixed deals of this run's round (each deal's play chosen with the jokers whose place can change a score sorted by what they are, so the same jokers however they're listed are one board, but beside a Ceremonial Dagger; at the round's first hand and its last, its rolls' floor and ceiling, averaged), times the hands the blind's start gives it (a Blueprint copying Burglar); every order of those jokers up to 6 of them, swaps of two past that from two fixed starts, equal orders with the ×Mult jokers last; the order advice searched again from the order as they sit (equal orders keep it), on each deal's play chosen in it, and keeping the order below a 0.5% gain; Ceremonial Dagger and the joker to its right held where they sit, its eat not modelled (heuristic: not the discards a copy takes or its money at the round's end). In a blind too (not under Amber Acorn, whose jokers are face down), and every hand scored, in the simulated rounds, Best play and the order search, is scored with the jokers in the order worth most for that hand, of the order valued and that order with a Blueprint or Brainstorm set beside each joker it can copy (by the hand's chips, a chance joker's rolls at their floor and ceiling averaged, chosen on what you see before playing: a face-down card taken as doing nothing, under The Hook without its discard and kept only where the hand with it scores no less; heuristic: one copy moved at a time, kept only with no lower floor, no less money and the jokers' own changes as on the row; your discards, the blind's start and the round's end play on the row as it rests (The Hook's discard on the order set for the hand); orders of equal worth go to the one worth most as the jokers rest, and where your order's hands score as much, a better resting place is named by its gain as the jokers rest).",
        "Scaling jokers keep their current value in the blinds ahead. By Ante 8, the ones a round changes grow or fade as the simulated player's rounds at this ante's plain blind sizes leave them (yours by a player that plays to the round's goals, their worths from a projection that keeps them, Yorick's count by its progress toward its next ×Mult, linear over its turn: heuristic; a shop joker's by a player that plays only to win); the rest by a table.",
        "Blue Seal planets by Ante 8 assume a consumable held at round end in a measured share of rounds (one run).",
        "The shop ranking counts what each option's money left buys in the shops ahead: the money spent shop by shop on 2000 simulated walks (rerolls and the jokers they show, a joker bought in the shop it shows in when the money pays for it and it adds enough for its price, into a free slot or in place of the joker whose loss costs least, yours sold for it; enough is a bar per dollar of its price, none, what a shop's joker adds per dollar on average or twice that, chosen on half the walks, then the most rerolls a shop after a blind under it, then the most in this shop under both, at most 8 each: budgets, heuristic), starting from the board the option leaves (the joker Judgement, Wraith or The Soul makes selling for the average of its rarity, Judgement's of the shop's rarities; of a row Ankh or Hex keeps one of at random, each joker whose sale frees a slot a free slot once destroyed or the one kept, that one sold for a find at its expected sale where most it may be can be sold, Ankh's copy never: heuristic); several jokers' score gains added (most jokers' Chips and Mult add), read off your board's score spread in that round as a lognormal (heuristic); an option with no simulated chance at the next ante's boss read the same way from its score there. Rent comes off at each round's end: your rentals', one the option buys, a Buffoon pack's picks as often as the stake makes them rentals. Each round then pays its blind's reward, the interest and what a round pays on the board the option leaves (hands and discards left, the cards' and jokers' money, measured on this ante's plain blinds against your board's, never below $0): a joker sold stops paying (To the Moon its interest), one bought or picked pays as the card on offer has it (its edition, To Do List's hand), a stronger board's hands left included, and a voucher's hands, discards or hand size count; one of yours the walk sells for a find, or the one the option bought, stops paying what it adds without the rest of the walk's changes (heuristic); of a row Ankh or Hex keeps one of, each joker's money at its chance of going, Ankh's copy the mean of the picks' (heuristic). The unseen pick of a Buffoon pack bought, a joker Judgement, Wraith or The Soul makes and the jokers the walk finds pay nothing there; a perishable joker's money counts past its last round; Rocket's rise at the bosses and a boss's rule aren't counted, and To Do List's hand is held every round though the game draws another (not modelled). Planets, packs and tarots the money could buy aren't counted, nor the stickers of the jokers the walk finds (not modelled). The walk lifts this ante's hardest round only: its blinds before that one count each option's own chance there (simulated on the board a joker, a sale, a planet, a playing card or a voucher that changes one of those rounds leaves, a Celestial Pack's the planet each set of its cards picks; your board's for leaving, a reroll, a money card, a voucher that changes none of them or a boss reroll; another pack's or a tarot's read off its scores against yours on your board's scores at each blind, from its reach at the hardest round where it has one (a Buffoon Pack, Judgement), else its chance at the hardest round where yours there is 10% or more, else its strength at the next ante's boss: heuristic), each played from the board as it stands and the chances multiplied, not chained as Best play's blinds ahead are (heuristic), with nothing the shops before them find (heuristic: a Big Blind behind the Small isn't lifted by the shop after the Small).",
        "With your joker slots full, the joker a shop or pool joker replaces is chosen by the shop ranking's measure: the chance through this ante (for a joker on offer every blind still ahead before its hardest round, then that round; for one the shops ahead may show, that round alone) × the next ante's boss × the geometric mean of the long run with that sale (its income and growth by Ante 8) and the strength at the next ante, with Mr. Bones' save counted at the rounds it plays, a save spent on a blind before the hardest round gone for the rounds after it (the shop ranking counts it through every round ahead: on chained runs, the share of lost rounds a save rescues applied to each option's survival, a heuristic); the swaps (each on the board it leaves as you'd arrange it) raced on the same simulated rounds (to the full count), those it can't tell apart reported as ties; a round lost counts at the chance told from none (3 wins in its rounds, as in the shop ranking), so where no swap gets through, what each sale leaves you decides, its money included (heuristic budget: at most 6 swaps after 32 rounds, 4 after 64, 3 after 128; a sale's places that play the first 32 rounds the same count as one). A Negative joker is never the one sold to make room (its slot goes with it), nor a charged Invisible Joker (it copies another joker into the row as it's sold). What a sale does that isn't modelled is said on the option (a joker that acts when sold: Diet Cola, a charged Invisible Joker; Campfire's growth from it). A joker's money is the money a round won pays on the board with it against without it, on the same rounds of this ante's plain blinds (scoring, discards, the round's end, hands left); a joker whose money that doesn't reach (Gift Card, Credit Card, Matador's boss payout) is said \"not modelled\" on an option that sells it. The pool's quick screen tries only the joker whose removal leaves most by the same measure. A perished joker is the one sold.",
        "Shop options are told apart by the simulation's own noise: one is listed above another, or above keeping your money, only when it's ahead by more than 2 standard errors of their difference on the simulated rounds and shops both rest on, with 3% of the rank counted in for what no round shows (the By Ante 8 projection's own luck, a pack's or a reroll's cards, an estimate, an effect left out). Closer than that is a tie (≈), keeping your money first; skipping an open pack goes after the pack's picks worth more that leave no less money (its cards are gone once it closes). A round's chance under 3 wins in its rounds counts as that much for every option (it can't be told from none), so where a round is lost whatever you pick, what each option leaves you ranks them, the money it spends included.",
];

/// The win ante's boss is in play: winning it wins the run, so no deck is played after it, and
/// what a consumable leaves yours counts nothing, used or on a card still to draw (gaps 4, 13)
fn run_ends_here(run: &RunState) -> bool {
    run.ante == run.win_ante && run.screen.in_blind() && run.blinds.iter().any(|b| b.slot == "Boss" && b.state == "Current")
}

/// Whether a blind is in play and a consumable held goes on cards in it (`TarotValue::kept`)
fn in_blind_with_cards_to_change(run: &RunState) -> bool {
    run.screen.in_blind() && !run.hand.is_empty() && run.consumables.iter().any(|c| c.set != "Planet" && GameData::bundled().center(&c.key).is_some_and(|x| crate::engine::consumable::card_outcomes(&c.key, &x.config).is_some()))
}

/// The heuristics an analysis names (`Analysis::heuristics`): every analysis' (`HEURISTICS`), then
/// those of what it holds: the next ante's boss, a skip-or-play verdict (`skips`), a money card
/// held to a shop ahead (`holds`), one that goes on cards held in a blind (`KEEP_NOTE`), a Standard pack, Best play's growth (`grows`) and blinds ahead (`counts_ahead`), face-down cards, a boss
/// that turns cards down, a big hand
fn analysis_notes(ctx: &Ctx, run: &RunState, skips: bool, holds: bool, grows: bool, counts_ahead: bool) -> Vec<&'static str> {
    HEURISTICS
        .into_iter()
        .chain(ctx.specs.iter().any(|x| x.start.pool.is_some()).then_some(NEXT_ANTE_NOTE))
        .chain(skips.then_some(SKIP_NOTE))
        .chain(holds.then_some(HOLD_NOTE))
        .chain(run.shop.iter().flat_map(|s| &s.boosters).any(|b| b.key.starts_with("p_standard")).then_some(STANDARD_NOTE))
        // an eternal joker on offer whose slot is held for good (`LongRun::slot_held`)
        .chain((run.shop.iter().flat_map(|s| &s.jokers).any(|j| j.eternal && j.edition != Some(Edition::Negative)) || run.open_pack.iter().any(|c| c.set == "Joker" && c.eternal && c.edition != Some(Edition::Negative))).then_some(ETERNAL_NOTE))
        .chain(in_blind_with_cards_to_change(run).then_some(KEEP_NOTE))
        .chain(grows.then_some(
            "Best play counts what the round's hands and discards leave the jokers that grow or fade in a round, by what one more Mult, ×Mult or Chip adds by Ante 8 (measured on a step of +2 Mult, +×0.25 or +10 Chips, taken as linear; a fall never costs more than losing the joker; several jokers' factors multiplied, heuristic), a joker's counter by its progress toward its next step (each card discarded a 23rd of Yorick's next ×Mult, linear over its turn, also where the run ends before the step lands: heuristic) and, in this ante, by what they do to the chance of getting through the blinds still ahead (see the note on those); the simulated player aims for it in how it finishes the round (the winning play worth most, or playing on for growth on a few simulated futures) and, with no win on the table, in a play that grows them more and scores as much over the hands left as its own pick (weighed on up to 16 simulated futures, turned down after 4 or 8 where it isn't ahead: a budget), not in its digs or discards, and what they do to your cards (Vampire's enhancements, Glass breaking) isn't counted. The blind odds shown still play your jokers as they are now.",
        ))
        .chain(counts_ahead.then_some(
            "Best play also counts what the round leaves (the jokers' numbers, Blue Seal planets, money, cards worth drawing) by what it does to the chance of getting through this ante's blinds still ahead (the Big Blind taken as played, then the boss), each from the board the one before leaves: each change but the money's counted only where the paired simulated runs show it, measured on your board carrying what the shops before each blind find, as the shop ranking counts them for the boss (none in the quick pass), put on as a multiplier on every score sized so the boss gets through that often (heuristic), and raised where your board gets through these blinds less than 10% of the time (heuristic); each sized by a search of at most 6 sets of runs, ×1000 at most, ended by two steps that change nothing (a budget), and where that falls short, measured at the chance it reaches, as the change of the odds there, and the changes combined in the odds, so together they stay between none and a sure pass; a joker's numbers stepped up, a step down and down to none (linear in the odds between the steps), apart from its Ante 8 worth (the two multiplied); a joker's counter the round moves (Loyalty Card's place in its cycle, Yorick's discards to its next step, Seltzer's hands left) at each value the round can leave it at, so the hands a round takes land Loyalty Card's ×Mult in the blinds ahead or off them (at most 8 values measured, the rest read between them: a budget; by Ante 8 only as progress toward a step, see the note on growth); a card worth drawing once its Ante 8 worth passed; before The Pillar, each card in your hand and the draw pile by what playing it this round does there (debuffed as played this ante): random sets of 5 of those cards played (a budget), each card's share fitted as what any card played, its suit, rank, enhancement, edition and seal each add, linear at a play's size, shrunk toward nothing where a group was seen in few sets and kept only where it's two standard errors from nothing (heuristic; counted only where the paired runs show the sets together; a face-down card counts nothing), and the simulated player's fillers kept out where they cost; money by how much more often your board gets through with what the shop estimate says $10 more adds before each blind, from where the shops' find put the boss: with the boss alone ahead that much more, with two blinds on the same runs carrying the find raised for it, read off the find's own search (heuristic: linear between the points it tried, past them its slope; where it tried none, a search to within a standard error); counted wherever the estimate shows it, not by the paired runs (none in the quick pass). Not counted: the next ante, the game's round-end steps between the blinds (Popcorn, Turtle Bean, Gros Michel, perishables, the round's money).",
        ))
        // the note of the path Best play took: the look-ahead's simulated rounds, or with no
        // round to simulate (`play::best_play`'s fallback) the draws' score alone
        .chain((run.screen.in_blind() && run.hand.iter().any(|c| c.face_down)).then_some(if ctx.specs.iter().any(|x| x.in_progress()) { play::FACE_DOWN_NOTE } else { play::FACE_DOWN_FALLBACK_NOTE }))
        // the rounds simulated under a boss that turns cards down (`Board::stays_flipped`), not
        // disabled as its blind is set (Chicot, the save's: as `round_unmodelled` reads it)
        .chain(ctx.specs.iter().any(|x| (crate::engine::score::turns_cards_down(&x.blind_key) && !x.start.disabled && !ctx.base.at_blind_set(&x.start).0.blind.disabled) || x.start.pool.as_deref().is_some_and(|p| p.iter().any(|(k, _)| crate::engine::score::turns_cards_down(k)))).then_some(TURNED_DOWN_NOTE))
        .chain((ctx.fresh_deck.iter().any(Card::is_stone) || ctx.base.jokers.iter().any(|j| j.key == "j_marble")).then_some(STONE_NOTE))
        .chain((run.hand.len() > sim::ALL_MOVES_MAX).then_some(
            "A big hand: Best play's moves come from the hand's structure (its plays whose cards can all score, and with face-down cards every play holding one, the best few of each kind and then by score now; its structure's discards), not every move; the simulated player's best play looks only at its 16 highest cards.",
        ))
        .collect()
}

/// Said where an eternal joker on offer takes a slot of your row (`LongRun::slot_held`,
/// `value::ANTE8_SLOTS`)
const ETERNAL_NOTE: &str = "An eternal joker on offer holds its slot to the end of the run: its By Ante 8 is read against what a strong Ante 8 board holds in that slot, the k-th weakest of its jokers when it would be your k-th eternal (the ones you hold that take a slot, then it; a heuristic, measured on the owner's late boards, 13 runs: a typical find for the first, about a ×1.3 one for the second, ×1.8 the third, ×2.2 the fourth, ×2.7 past it; each slot past a 5-slot row a typical find's, a Negative's own not among them), as far as the antes left still find one (all of it to Ante 3, then by the antes left). One weaker than that keeps only its share of it (×1.1 against ×1.8 keeps 1.1/1.8 of its By Ante 8); a stronger one, or a Negative (which brings its own slot), is unchanged.";

/// Said where your deck holds a Stone card or Marble Joker makes them (`RunState::fronts_hidden`)
const STONE_NOTE: &str = "A Stone card's own rank and suit are hidden in the game, so nothing here reads them. Not modelled: the card that turns up when a Stone stops being one. A tarot that would turn a Stone into another card isn't put on it, and where Vampire (or Midas Mask with Pareidolia) does it in a simulated round, the card is taken as an Ace of Spades (heuristic).";

/// Said where the next ante is read (`next_boss_pool`)
const NEXT_ANTE_NOTE: &str = "The next ante's boss is one of the bosses the game can draw there (the least drawn so far of those allowed at that ante; when the next ante is the last, its five final bosses), each as likely: each simulated round meets one, with its own target and its rule where it's simulated; its reach is shown against a plain boss's target (2× the base). An option with no simulated chance there has it read off its scores as your board's against each boss (simulated on its own rounds, heuristic: a lognormal for each), moved together to your board's chance there. At the last ante nothing past its boss is counted.";

/// Named in a blind while a consumable that goes on cards is held
const KEEP_NOTE: &str = "A held tarot or spectral that goes on cards is used now or kept for a later hand by the deck it leaves by Ante 8: used on its best targets in your hand, against its best on each of 4 hands you could be dealt later (dealt as a fresh round's, your full deck at its hand size: a later hand of this round, its hand size a Juggle Tag's or The Manacle's, not modelled; heuristic: the better of several hands you'd see isn't counted, nor what a deck changed sooner does in this ante's blinds ahead), told apart by the simulation's own noise; as good either way, it's used if its deck is worth over 1% more than yours, at least that average, and the round simulated after it reads no worse than without it: a close call another seed can turn. At the last ante's boss only this blind counts. Not modelled: Aura and those on your whole hand (Sigil, Ouija, Immolate, Familiar, Grim, Incantation) as moves, and Glass Joker or Caino growing from the cards The Hanged Man destroys.";
/// Said where a money card is held to a shop ahead (`hold_plan`)
const HOLD_NOTE: &str = "A money card (The Hermit, Temperance) is held to a shop ahead where the shop ranking's money walk (above) expects it to pay more: what it pays there is worth that pay as money now, less the interest the money it pays now would have earned by then through the same cash-outs and buys (heuristic, which reads holding high: a later pay counts as money now, its wait uncharged, so what money now would buy in the shops before it isn't taken off), and it's held to the first shop worth within $0.50 of the most, if that's $1 more than using it now. The slot it takes until then costs the planets your Blue Seal cards would make in it. The other options' walks use one you hold at its shop. Where it pays most is read on a walk that stays in this shop, buys on your board's next-ante reach and may sell a joker of yours for a find (heuristic: the options' walks, which use it there, may leave the shop). Not modelled: a second money card held, a held Temperance's pay on the board an option leaves (it's read on yours), using one before a round's cash-out for its interest, The Fool copying one used now (the last tarot used).";

/// Said where an open pack has something to buy in the shop behind it (`rank_on_screen`)
const BESIDE_PACK_NOTE: &str = "With a pack open, its picks are ranked against skipping it, and the shop behind it apart from them, against leaving the shop: you can do both. The shop is valued on your board and money as they are now, without the pick (heuristic), and ranked again once the pack closes.";

/// Said where you hold a card you could use with a pack open (`rank_on_screen`)
const HELD_BESIDE_PACK_NOTE: &str = "With a pack open, the cards you hold are ranked apart from its picks, against holding them: you can do both. They are valued on your board and money as they are now, without the pick, and holding a card counts nothing for using it later, but for a money card held to a shop ahead (heuristic).";

/// Said where a Standard pack is on offer (`standard_pack_kinds`)
const STANDARD_NOTE: &str = "A Standard pack is valued by its best card added to your deck, projected to Ante 8, or skipping it: the expected best of as many cards as the pack holds, at the game's odds (Enhanced 40%, a seal 20%, an edition 8%, more with Hone or Glow Up, each its own roll; a plain card by its rank, its suit as an average; an enhanced, sealed or edition card as an average over the 52 it can be, not the card you'd pick; one with two or three of them by the best of them, not all together: heuristic, reads low unless one of them costs your deck, as a Stone card's lost rank and suit can); the blinds ahead are played as on your board (one card more in your deck: heuristic), a consumable you hold that could go on the card isn't counted, nor a Mega pack's second pick (not modelled).";
/// How often the owner skipped a blind for each tag: (tag, blinds offered with it, skipped),
/// from their saved history (2026-12-05: 421 Small and Big Blind selects in 53 runs whose choice
/// the next save shows, 62 skipped). Read where playing keeps the Double Tags you hold for the
/// next tag skipped for (skip-or-play, `kept`); the register's "The tag a kept Double Tag copies"
const TAG_SKIPS: &[(&str, f64, f64)] = &[
    ("tag_boss", 29.0, 0.0),
    ("tag_skip", 26.0, 2.0),
    ("tag_polychrome", 23.0, 2.0),
    ("tag_charm", 22.0, 3.0),
    ("tag_juggle", 21.0, 0.0),
    ("tag_foil", 20.0, 6.0),
    ("tag_garbage", 20.0, 2.0),
    ("tag_uncommon", 20.0, 0.0),
    ("tag_double", 19.0, 0.0),
    ("tag_holo", 18.0, 7.0),
    ("tag_investment", 18.0, 10.0),
    ("tag_coupon", 18.0, 4.0),
    ("tag_economy", 18.0, 4.0),
    ("tag_d_six", 17.0, 0.0),
    ("tag_rare", 16.0, 0.0),
    ("tag_voucher", 16.0, 0.0),
    ("tag_meteor", 15.0, 1.0),
    ("tag_top_up", 15.0, 1.0),
    ("tag_orbital", 14.0, 4.0),
    ("tag_buffoon", 14.0, 2.0),
    ("tag_negative", 13.0, 10.0),
    ("tag_ethereal", 12.0, 2.0),
    ("tag_standard", 10.0, 0.0),
    ("tag_handy", 7.0, 2.0),
];

/// Said with a skip-or-play comparison (`SkipCompare`)
const SKIP_NOTE: &str = "Skip or play compares the chance to get through this ante (playing, the blind you choose and the boss; the shops before the boss counted, one fewer if you skip; with the Small Blind on offer, each side's boss chance is taken times what the Big Blind does to it (the runs it loses, and what your jokers grow in it): the Big and the boss played one after the other on the same simulated runs, each carrying what that side's shops before it find (playing, the shop after the Small Blind before the Big; skipping, none) as a multiplier on every score, sized so the boss alone gets through as often as that shop estimate says, as Best play's blinds ahead (heuristic); a tag's pack or planets taken at once lift the Big Blind as they lift the boss, a Juggle Tag's hand size counts there) × the next ante's boss × √(By Ante 8 × the strength at the next ante's boss), as the shop ranking measures its options: that strength is what each side's money finds in the shops before that boss, and skipping, what Meteor's planets or a joker the skip grows add there (heuristic, as the shop ranking's; a tag's pack or joker isn't counted there, nor in the next ante's boss chance: only in this ante's chance and in By Ante 8). Each side's shops may sell a joker of yours for a better find, from the board that side leaves: this ante's with a Rare, Uncommon or Buffoon Tag's joker on it in a free slot (a Rare or Uncommon Tag's only with a shop before the boss), priced as the shop's jokers of its rarity on average (heuristic); the next ante's from your board, the tag's joker not on it, as its strength there isn't counted (heuristic). Each round's chance (the blind you choose and the boss, and the next ante's boss) counts at least a chance told from none (3 wins in its rounds, as in the shop ranking), so a round hopeless both ways leaves the rest to decide. Close: as two shop options are tied, unless one is ahead by more than two standard errors, of what the simulated rounds and the shops ahead may move the two by (their luck, the same rounds and shops for both, so what both owe to it cancels) and 1.5% of the larger added in squares, so by 3% of the larger at least (heuristic). A tag whose effect isn't valued gives no verdict (not modelled). Each Double Tag you hold copies the tag skipping takes: each copy counted as the tag again (its money, Economy's each doubling the money it then finds; its packs or jokers each the same again, their By Ante 8 values multiplied, the best card for this ante's boss among packs drawn apart; a Buffoon pack past your free joker slots counted as its two picks sold, a Rare or Uncommon joker past them as nothing, and a copy's joker not one more on the board the shops' walks start from: heuristic). Playing keeps them for the next tag you skip for: what its copies add to the one copy that skip takes anyway, counted the same way (its money on top of the round's), in playing's By Ante 8 only (not this ante's chance or the strength at the next ante's boss, where the skip side's money counts too: heuristic): with the Small Blind on offer, the Big Blind's tag, skipped as often as you skipped for that tag in your saved runs; then each blind left before the win ante's boss, skipped as often as you skip a blind there, for a tag as the tags you skipped for (heuristic: valued on your board as it is, as if taken now, a money tag from your money after this round with nothing spent in the shops between; a copy of a tag whose effect isn't valued, or of one that acts only on a round's chance, the Juggle Tag, as the mean of those that are).";

/// Said where a joker-creating card is valued on a full row, on offer or in a pack or The
/// Emperor's draw (`RowCreateSale`)
const ROW_SALE_NOTE: &str = "With your joker slots full, Judgement, Wraith and The Soul (and The Fool copying Judgement) need one of your jokers sold before you see the joker they make: they're valued with a perished one sold, else the one whose loss leaves your board the most, alone (heuristic: the sales aren't tried against each other as a joker on offer's swaps are, so another of yours may be the better one to give up). What they make is averaged over the jokers the game can make, one worth less than what the sale leaves sold in turn. Judgement's and Wraith's joker is read at the price a shop would ask for it, though it's free (heuristic: reads them low, most often by under 4% of their By Ante 8, more where money is short), and the joker sold isn't counted among those they can make.";

/// Said where two jokers on screen are an option bought together (`pair_options`)
const PAIR_NOTE: &str = "Two jokers on the shop's screen that the money pays for are also one option, bought together (its note gives the steps: which is bought first and what's sold for each), valued on the board both leave as one joker on offer is, with your jokers to sell for their room raced as a joker's swaps are. Neither of the two is counted as one a later find may take the place of (heuristic: reads a pair low where a later find would beat one of them); the money left shown leaves out the sales' money, as a single swap's does. Neither is valued at least at what selling it later for a typical find would give, as a single joker is, and two jokers that change a card each round (DNA) each count their factor measured alone, multiplied (heuristic). Not modelled: a perishable joker in a pair, three jokers bought together, a pack's two picks together, a pair on a row with more jokers than slots, one bought on Credit Card's debt, or a sale made before the first buy where a free slot would take it.";

/// Said with a shop's first ranking (`FirstSink`)
const FIRST_RANKING_NOTE: &str = "A first ranking, shown while the rest is worked out: the jokers, planets and vouchers on offer, the planets you hold, your jokers' sales and leaving (with a pack open, its joker and planet picks, skipping it and holding what you hold), each with the numbers the full analysis gives it, ranked among themselves. Not in it yet: the reroll, the packs, tarots and a pack's playing cards (they wait on what is worked out after it: every joker's and tarot's By Ante 8 value, the planets not on offer, a pack's playing cards' own rounds), and an option that leaves you more money than the planet-level cap (what money past it buys reads those values). None is made with more money than that cap, or with a pack open when none of its picks is in it. The full analysis replaces it.";

/// `FIRST_RANKING_NOTE` for a first ranking given as the answer at a time limit
/// (`TimeLimit::first_ranking`): nothing replaces it
const FIRST_RANKING_AT_LIMIT_NOTE: &str = "A first ranking, given as the answer at the time limit: the jokers, planets and vouchers on offer, the planets you hold, your jokers' sales and leaving (with a pack open, its joker and planet picks, skipping it and holding what you hold), each with the numbers the full analysis gives it, ranked among themselves. Not in it: the reroll, the packs, tarots and a pack's playing cards, and an option that leaves you more money than the planet-level cap; the dig list and the outlook. Leaving isn't weighed against what isn't in it.";

/// The kinds of option a shop's first ranking holds (`FirstSink`): those whose numbers read
/// nothing worked out after the pool's screen. The others (the reroll, packs, tarots, a pack's
/// playing cards) wait for the full ranking; a kind not listed here waits too.
const FIRST_KINDS: [&str; 7] = ["joker", "planet", "voucher", "leave", "sell", "skip", "hold"];

/// What `analyze_as_given` values the options to, before `Spending` and the ranking
struct Valued {
    options: Vec<ShopOption>,
    tarots: Vec<TarotValue>,
    tarot_long: Vec<f64>,
    /// Money an option's label brings by Ante 8 besides what it leaves now (an economy
    /// voucher's flow; a sale the projection makes anyway, taken off)
    extra_money: std::collections::HashMap<String, f64>,
    /// In a first ranking: the options left for the full one, by label
    later: Vec<String>,
    /// A money card's held to a shop ahead in some option (`HeldMoney`: its note said)
    holds: bool,
}

/// The options a shop's first ranking leaves for the full one that `shop_options` doesn't make
/// for it, by the labels the full one gives them: the tarots and spectrals on offer, in the open
/// pack or held (made from every tarot's value), an open pack's playing cards (each from rounds
/// of its own) and the Celestial packs (made from every planet's)
fn first_later(run: &RunState) -> Vec<String> {
    let tarot = |set: &str| set == "Tarot" || set == "Spectral";
    let mut out: Vec<String> = run.shop.iter().flat_map(|s| &s.other_cards).filter(|c| tarot(&c.set)).map(|c| c.name.clone()).collect();
    out.extend(run.open_pack.iter().filter(|c| tarot(&c.set)).map(|c| format!("pick {}", c.name)));
    out.extend(run.consumables.iter().filter(|c| tarot(&c.set)).map(|c| format!("{} (you have it)", c.name)));
    out.extend(run.open_pack.iter().filter_map(|c| c.card).map(|c| format!("pick {}", c.label())));
    out.extend(run.shop.iter().flat_map(|s| &s.boosters).filter(|p| p.key.starts_with("p_celestial")).map(|p| p.name.clone()));
    out
}

/// What matters most: the chance to beat the hardest upcoming round, then the score gain.
/// Ranking: gain in win chance for this ante's hardest round, plus how much closer the
/// board gets to (or how much farther from) the next ante's boss, so a joker that only scrapes past this blind
/// doesn't top the list.
fn rank_value(c: &Candidate, now_round: usize) -> f64 {
    rank_of(&c.p_win_delta, &c.reach_delta, c.score_gain, now_round)
}

/// `rank_value` from a board's changes against yours: win chance in each round, score reached
/// (a share of each round's target) and the typical hand's score (a fraction). A later round's
/// reach counts lost as well as gained, so a removal is ranked by what it costs there.
fn rank_of(p_win_delta: &[f64], reach_delta: &[f64], score_gain: f64, now_round: usize) -> f64 {
    let now = p_win_delta.get(now_round).copied().unwrap_or(0.0);
    let later = reach_delta.iter().skip(now_round + 1).copied().reduce(f64::max).unwrap_or(0.0);
    now * 10.0 + later.min(1.0) * 5.0 + score_gain.min(5.0) * 0.1
}

fn rarity(data: &GameData, key: &str) -> String {
    RARITY_NAMES[data.center(key).and_then(|c| c.rarity).unwrap_or(0).min(4) as usize].to_string()
}

fn cost(data: &GameData, key: &str) -> i64 {
    data.center(key).map_or(0, |c| c.cost)
}

/// The analysis' note when a round it simulates is under a boss that turns cards down
const TURNED_DOWN_NOTE: &str = "Under The House, The Mark, The Wheel or The Fish the simulated rounds deal face down the cards the boss turns down (The House the round's first hand, The Mark face cards, The Wheel 1 in 7 cards, The Fish the cards drawn after each hand played), and the simulated player decides on 4 draws of what they could be: the consumable most of them use first, else where they disagree and not every one has a sure win, the action the policy's own estimates of the round's points value most summed over them (heuristic: ranked in points, not by what else the round is worth, such as money or growth), else the action most of them make (the first draw's on a tie) (4 draws a budget; on the player bench's boards for these bosses it wins 2 to 14 points of rounds fewer than a player that tries each choice on simulated futures and can't see them either, about 6.4 on average, 2026-11-07); a play's face-up cards are arranged round a face-down card, which keeps its place and is taken as doing nothing (heuristic); a play holding one is scored in that order but still listed as your hand holds it (not yet shown).";

/// What a blind row's round doesn't model, for its round: a boss disabled as its blind is set
/// (the save's, or Chicot's: `Board::at_blind_set`, as the round is simulated) nothing; in play,
/// The Pillar its replays from the start and Verdant Leaf the simulated player's sale its odds
/// assume, by points (`sim::leaf_choice`, named; Best play races each); else the boss's
/// (`unmodelled_boss`)
fn round_unmodelled(ctx: &Ctx, s: &Spec) -> Option<String> {
    // a boss not drawn yet (the next ante's): what isn't simulated of the bosses it can be
    if let Some(pool) = s.start.pool.as_deref() {
        return pool_unmodelled(pool);
    }
    if s.start.disabled || ctx.base.at_blind_set(&s.start).0.blind.disabled {
        return None;
    }
    match s.blind_key.as_str() {
        // (exact unless a hand was played this round and a discarded card is marked and debuffed:
        // played before this blind, or this round with the blind set again since, `fresh_deck_of`;
        // a hand always scores some chips, so none scored means none played)
        "bl_pillar" if s.in_progress() && pillar_replay_unsure(ctx.run) =>Some("not simulated: the hand mix, tarots and style outlook replay this round from its first hand and may treat a card you played this round as debuffed from the start (a joker or consumable sold, used or made mid-round re-applies The Pillar to it); Best play now plays your cards as they are".into()),
        "bl_final_leaf" if s.in_progress() => {
            let (b, st) = ctx.base.at_blind_set(&s.start);
            let sold = sim::leaf_choice(&b, &st.hand, &st.deck, st.hand_size.max(1) as usize, st.hands).map(|j| ctx.data.name(&b.jokers[j].key).to_string());
            let first = sold.map_or("keeping every joker (no sale keeps more points)".into(), |n| format!("selling {n} first, the sale that keeps the most points"));
            Some(format!("not simulated: this blind's odds assume {first} (heuristic: over 8 deals); Best play below compares every sale"))
        }
        _ => unmodelled_boss(&s.blind_key),
    }
}

/// What isn't simulated of the bosses a round not drawn yet can meet (`RoundStart::pool`: the
/// next ante's), each boss's as `unmodelled_boss` says it but for the next ante: The Pillar's
/// cards played there before it, Verdant Leaf's sale a simulated round makes by points
pub fn pool_unmodelled(pool: &[(String, f64)]) -> Option<String> {
    let not: Vec<String> = pool
        .iter()
        .filter_map(|(k, _)| match k.as_str() {
            "bl_pillar" => Some("The Pillar's debuffs on the cards that ante's blinds before it will play".to_string()),
            "bl_final_leaf" => Some("Verdant Leaf's sale picked by points (heuristic: its pace over 8 deals)".to_string()),
            _ => unmodelled_boss(k).map(|r| r.trim_start_matches("not simulated: ").to_string()),
        })
        .collect();
    (!not.is_empty()).then(|| format!("not simulated, of the {} bosses it can be: {}", pool.len(), not.join("; ")))
}

fn unmodelled_boss(key: &str) -> Option<String> {
    let s = match key {
        // in the round's outcome, not in the simulated player's choices: gap 15
        "bl_tooth" => "The Tooth in the simulated player's choices (its money is in the outcome)",
        "bl_serpent" => "The Serpent's 3-card draws",
        // the save's cards played this ante are debuffed; the blinds before it aren't played first
        "bl_pillar" => "The Pillar's debuffs on the cards this ante's blinds before it will still play",
        // the simulated rounds sell the player's pick, by points (`sim` `leaf_sale`); Best play
        // races each sale once the blind is played
        "bl_final_leaf" => "Verdant Leaf's sale picked by points (heuristic: its pace over 8 deals)",
        "bl_final_heart" => "Crimson Heart's disabled joker",
        "bl_final_bell" => "Cerulean Bell's forced card",
        "bl_final_acorn" => "Amber Acorn's joker shuffle",
        _ => return None,
    };
    Some(format!("not simulated: {s}"))
}

/// Jokers future shops can offer (`get_current_pool` culling).
///
/// `GAME.used_jokers` marks a joker while any copy of it exists (card.lua: set in
/// `set_ability`, cleared in `remove` once no copy is left). Shop and pack cards vanish
/// on reroll/leave, so only owned jokers stay excluded; Showman lifts even that.
pub fn shop_pool(run: &RunState, data: &GameData) -> Vec<String> {
    let showman = run.jokers.iter().any(|j| j.key == "j_ring_master");
    let owned: Vec<&str> = run.jokers.iter().map(|j| j.key.as_str()).collect();
    let deck = run.full_deck();
    data.jokers()
        .filter(|c| matches!(c.rarity, Some(1..=3)))
        .filter(|c| crate::engine::in_joker_pool(c, &owned, showman, &run.pool_flags, &deck))
        .filter(|c| !run.banned_keys.contains(&c.key))
        .map(|c| c.key.clone())
        .collect()
}

/// The sets of simulated rounds a shop option's rank rests on (`compare::Noise`): this ante's
/// simulated rounds (this ante's blinds before its hardest round, that round and the next
/// ante's boss in one set: round i of each is dealt from the same seed, `sim::round_odds`, so
/// what a lucky deal does to all of them adds up round by round), and the walks through the shops ahead its money is spent on
/// (`money_value_with`)
const ROUNDS: u8 = 0;
const SHOP_WALKS: u8 = 1;

/// The slopes of `f` at `x` (where it is `at`), a chance simulated on `n` rounds: down to two
/// standard errors of `x` below it and up to two above (a standard error at least a round's
/// worth), each over that width whatever of it lies inside 0..1. Twice the slope's error is
/// then what `f` moves by over the range the rounds' luck could have moved `x` (`clearly_better`
/// asks for two standard errors), never past where `f` can go: a chance of 3 wins in 100 can't
/// fall below none, however steep `f` is there, and a step `f` takes inside the range counts
/// as it averages out. What an estimate worked out from a simulated chance owes to that
/// chance's luck, were the chance lucky (the truth below it) or unlucky (`compare::Noise`): the
/// two differ where `f` bends, as it does near none (a round or two won of a hundred can't be
/// much too many, and can easily be too few).
fn slope_at(f: impl Fn(f64) -> f64, at: f64, x: f64, n: usize) -> (f64, f64) {
    let n = n.max(1) as f64;
    let d = 2.0 * (x * (1.0 - x) / n).sqrt().max(1.0 / n);
    let (lo, hi) = ((x - d).max(0.0), (x + d).min(1.0));
    (if lo < x { ((at - f(lo)) / d).max(0.0) } else { 0.0 }, if hi > x { ((f(hi) - at) / d).max(0.0) } else { 0.0 })
}

/// A shop option's rank: `shop_measure` on its survivals, long run and strength. Each round's
/// chance this ante is read no lower than the chance told from none (`three_wins`), as the next
/// ante's is (`next_floor`): `survive` round by round where it's worked out, else this round's
/// chance (`now_floor`)
fn option_value(o: &ShopOption, now_floor: f64, next_floor: f64) -> f64 {
    shop_measure(o.survive.unwrap_or(o.p_win.max(now_floor)), o.survive_next.unwrap_or(1.0), next_floor, o.long_mult.unwrap_or(1.0), o.next_strength.unwrap_or(1.0))
}

/// The shop ranking's measure (`rank_options`): the chance through this ante (`survive`: every
/// blind still ahead before its hardest round, `Ctx::before`, then that round, each read no lower
/// than the chance told from none by the caller, who knows the rounds: `option_value`'s survival
/// round by round, `SwapRound::value` a round at a time), times the next
/// ante's boss (at least `floor`, the chance told from none: `three_wins`), times
/// the geometric mean of the long run and the strength at the next ante. The joker a buy
/// replaces is chosen on it too (`SwapRound::value`, `swap_measure`): one measure, one place.
fn shop_measure(survive: f64, next: f64, floor: f64, long: f64, strength: f64) -> f64 {
    survive * next.max(floor) * (long.max(1e-9) * strength.max(1e-9)).sqrt()
}

/// The salt of the chained runs a save is measured on (`save_lift`)
const SAVE_DRAWS: u64 = 0x7361_7665_6c69_6674;

/// What a joker that saves a lost round (`Board::saves_lost_round`: Mr. Bones) on board `b`
/// does for the shop ranking's survival: on `sim::chained_through`'s runs (each run played
/// round after round, a save played on without the joker that saved it, so it's spent once
/// for each copy), through every blind still to come this ante (a round in progress first),
/// then the next ante's Small and Big Blind at their plain sizes and its boss (any of the
/// bosses it can be, `next_boss_pool`; none at the win ante, whose boss is the run's last), each round with what the jokers sold or bought (`added`, `removed`) add to it: of the
/// runs that lose a round on score, the share the saves get through, this ante (`now`), and the
/// next ante among the runs alive after this one (`next`: a save spent this ante is gone there),
/// one group of runs each, nothing told from fewer than 3 lost. The caller applies them to an
/// option's own losses (`p + (1 − p)·share`). Nothing on a board with no such joker.
fn save_lift(ctx: &Ctx, b: &Board, added: &[&Joker], removed: &[&Joker]) -> (f64, f64) {
    // (at the win ante no next ante: this ante's blinds alone, its boss the run's last round)
    let Some(key_round) = ctx.specs.iter().rposition(|s| !s.horizon) else { return (0.0, 0.0) };
    let hz = ctx.specs.iter().position(|s| s.horizon);
    if b.saves_lost_round(1.0, 1.0).is_none() {
        return (0.0, 0.0);
    }
    let run = ctx.run;
    let base = crate::save::blind_amount(run.ante + 1, run.blind_scaling) * run.ante_scaling;
    // (every blind still to come this ante: the specs skip a Big Blind behind the next one; each
    // with what the jokers sold or bought add to a round, as every round of the option's is)
    let rounds: Vec<RoundStart> = ctx.specs[..=key_round]
        .iter()
        .filter(|s| s.in_progress())
        .map(|s| s.start.clone())
        .chain(run.blinds.iter().filter(|bl| matches!(bl.state.as_str(), "Select" | "Upcoming")).map(|bl| blind_from_start(&bl.key, bl.target, run, &ctx.fresh_deck)))
        .chain(hz.into_iter().flat_map(|hz| [("bl_small", 1.0), ("bl_big", 1.5)].map(|(key, m)| blind_from_start(key, base * m, run, &ctx.fresh_deck)).into_iter().chain(std::iter::once(ctx.specs[hz].start.clone()))))
        .map(|s| apply_mods(&s, added, removed))
        .collect();
    let n = rounds.len();
    let k = if hz.is_some() { n.saturating_sub(3) } else { n };
    let runs = sim::chained_through(b, &rounds, ctx.opts.sims, ctx.opts.seed ^ SAVE_DRAWS);
    // Of the runs lost on score in rounds `from..to` (among those alive at `from`), the share a
    // save got through; nothing told from fewer than 3 such runs (`three_wins`' rule of three)
    let share = |from: usize, to: usize| {
        let span: u64 = (from..to).map(|r| 1u64 << r.min(63)).sum();
        let alive = runs.iter().filter(|r| r.0 >= from);
        let lost: Vec<&(usize, u64)> = alive.filter(|r| r.0 < to || r.1 & span != 0).collect();
        let rescued = lost.iter().filter(|r| r.0 >= to).count();
        if lost.len() < 3 { 0.0 } else { rescued as f64 / lost.len() as f64 }
    };
    (share(0, k), share(k, n))
}

/// One round of a swap's race (`evaluate_candidate`): this ante's blinds before its hardest
/// round, that round, the next ante's boss and the strength there, each on draws of its own (so
/// the measure on a round averages to the shop ranking's product of chances), with the swap's
/// long run
#[derive(Clone, PartialEq)]
struct SwapRound {
    /// Got through every one of this ante's blinds before its hardest round (`Ctx::before`), on
    /// score or saved by Mr. Bones while a save is left (each save spent there gone for the
    /// rounds after it)
    before: bool,
    /// Got through this ante's hardest round: on score (`won`), or saved by Mr. Bones
    won: bool,
    saved: bool,
    /// Got through the next ante's boss (Mr. Bones' save counted when this round was won, or saved
    /// with another copy left)
    next: bool,
    /// Its score at the next ante's boss against your board's mean there
    strength: f64,
    /// The score reached this round, a share of its target: orders what the measure can't
    reach: f64,
    /// Its long run (`LongRun::long_of` with that sale, a ratio of your board's)
    long: f64,
}

impl SwapRound {
    /// `shop_measure` on this round: the blinds before this ante's hardest round (as one: a loss
    /// at any of them counted once, where `option_value` floors each, docs/design.md gap 7) and
    /// that round each lost counted at the chance told from none in their rounds (`now_floor`),
    /// as the next ante's boss is (`floor`), so on the mean `p + (1 − p)·floor`, a little above
    /// the shop ranking's `max(p, floor)`
    fn value(&self, now_floor: f64, floor: f64) -> f64 {
        let at = |through: bool| if through { 1.0 } else { now_floor };
        shop_measure(at(self.before) * at(self.won || self.saved), self.next as u8 as f64, floor, self.long, self.strength)
    }
}

/// Whether money past the planet-level cap moves an option's long run (`LongRun::past_cap`): it
/// changes the money a round pays on the board it leaves: a joker bought or picked (its money, its
/// rent), your joker sold, a voucher that changes a round's hands, discards or hand size
/// (`voucher_gain`: a hand left pays at cash-out)
fn past_moves(o: &ShopOption, run: &RunState, data: &GameData) -> bool {
    match o.kind.as_str() {
        "joker" | "sell" => true,
        "voucher" => o.key.as_deref().is_some_and(|key| {
            let mut after = run.clone();
            crate::plan::apply_voucher(&mut after, key, data) && voucher_gain(run, &after, o.cost).is_some_and(|g| g.round() != (0, 0, 0))
        }),
        _ => false,
    }
}

/// The salts of the draws the next ante's boss and the strength there are raced on, apart from
/// this ante's and each other's: the measure multiplies the chances and the strength, as
/// `rank_options` does
const NEXT_DRAWS: u64 = 0x6e65_7874_616e_7465;
const STRENGTH_DRAWS: u64 = 0x7374_7265_6e67_7468;
/// The salt of the draws this ante's blinds before its hardest round are raced on (blind i of
/// `Ctx::before`, from 0, on the seed XOR this salt × (i + 1)), apart from that round's and
/// each other's
const BEFORE_DRAWS: u64 = 0x6265_666f_7265_626c;
/// The race between the swaps of a joker with no slot free (`compare::race`): rounds in the
/// first batch (a sale's places that play them the same are one swap), and the budget's table
/// (with many swaps, half of them for each doubling of the rounds instead: `compare::halving`);
/// it races to the full simulation count. A cost limit, not a finding.
const SWAP_FIRST: usize = 32;
const SWAP_BUDGET: &[(usize, usize)] = &[(32, 6), (64, 4), (128, 3)];

/// `SwapRound::value` in expectation, from a board's simulated odds (`odds`, one per round of
/// `ctx.specs`, the strength at its mean) and its long run: what giving up a joker leaves
/// (`Ctx::removal_rank`), a round lost counted at the chance told from none, as in the race.
/// `saves`: the lost rounds the board's jokers can save (`Board::round_saves`): with more than
/// one, a save spent this round leaves another for the next ante's boss. This ante's blinds
/// before its hardest round aren't read: its users (the pool's screen, the outlook) are about
/// jokers the shops ahead may show, mostly bought after them, as the pool's race does.
fn swap_measure(ctx: &Ctx, odds: &[(f64, Stats)], base_odds: &[(f64, Stats)], long: f64, saves: usize) -> f64 {
    let key_round = ctx.specs.iter().rposition(|s| !s.horizon).unwrap_or(0);
    let Some(&(won, ref st)) = odds.get(key_round) else { return 0.0 };
    let saved = (st.p_saved - won).max(0.0);
    let lost = (1.0 - won - saved).max(0.0);
    let floor = three_wins(next_rounds(ctx));
    // (the next ante's chance with Mr. Bones' save, without it, the strength there)
    let (with_save, without, strength) = ctx.specs.iter().position(|x| x.horizon).and_then(|h| Some((odds.get(h)?, base_odds.get(h)?))).map_or((1.0, 1.0, 1.0), |((pn, sn), (_, bn))| (sn.p_saved, *pn, sn.mean / bn.mean.max(1e-9)));
    let m = |next: f64| shop_measure(1.0, next, floor, long, strength);
    let through = |p: f64| p * m(1.0) + (1.0 - p) * m(0.0);
    won * through(with_save) + saved * through(if saves > 1 { with_save } else { without }) + lost * three_wins(now_rounds(ctx)) * through(without)
}

/// Adds `j` if there's room, otherwise in place of the joker whose swap the shop ranking's
/// measure puts first (`SwapRound::value`); one board for each, its jokers as you'd arrange
/// them (`Ctx::placed`); with `arrange` off (Amber Acorn's blind, unit tests) the right end and, in the full pass, the
/// left (with room), the freed slot and the right end (a swap). Every sale and place raced on the
/// The eligible joker (`!eternal && sale_frees_slot`) sold first when the row is full: a perished
/// one if any, else the one whose removal leaves most (`Ctx::removal_rank`, ties broken leftmost).
/// `None` when a slot is free, no sale frees one, or `removal_rank` wasn't built.
fn weakest_swappable(ctx: &Ctx) -> Option<usize> {
    let run = ctx.run;
    if (run.jokers.len() as i64) < run.joker_slots {
        return None;
    }
    let can_go = |i: usize| run.jokers.get(i).is_some_and(|sj| !sj.eternal) && i < ctx.base.jokers.len() && ctx.base.sale_frees_slot(i);
    (0..run.jokers.len())
        .find(|&i| run.jokers[i].perishable == Some(0) && can_go(i))
        .or_else(|| {
            ctx.removal_rank
                .get()?
                .iter()
                .enumerate()
                .filter(|(i, _)| can_go(*i))
                .min_by(|a, b| b.1.total_cmp(a.1))
                .map(|(i, _)| i)
        })
}

/// What a full-row joker-creating consumable (`RowEffect::Creates`: Judgement, Wraith, The Soul)
/// assumes sold first (`card.lua` `Card:can_use_consumeable` requires a free joker slot before it
/// runs, so you commit to selling one eligible joker before seeing the random joker created).
struct RowCreateSale {
    index: usize,
    name: String,
    perished: bool,
    pool: Vec<Candidate>,
    without_p: f64,
    without_reach: f64,
    without_hz: f64,
    extra_notes: Vec<String>,
}

/// same rounds (`compare::race`; those it can't tell apart from the
/// pick are reported: `Candidate::sell_tied`). The screen (fewer rounds than the full count)
/// tries only the joker whose removal leaves most (`Ctx::removal_rank`).
#[allow(clippy::too_many_arguments)]
fn evaluate_candidate(lr: &value::LongRun, j: Joker, cost: i64, rental: bool, base_odds: &[(f64, Stats)], base_mean: f64, sims: usize, full: bool) -> Candidate {
    let ctx = lr.ctx;
    let data = ctx.data;
    let base = &ctx.base;
    let room = (base.jokers.len() as i64) < base.joker_slots || j.edition == Some(Edition::Negative);
    // (label, board, the joker sold, its slot)
    let mut options: Vec<(String, Board, Vec<Joker>, Option<usize>)> = Vec::new();
    if room {
        // outside a blind, the board it leaves as you'd arrange it (`Ctx::placed`, gap 26); in
        // one, the right end and (in the full pass) the left
        options.push(("add".into(), ctx.placed(with_joker(base, j.clone(), base.jokers.len())), vec![], None));
        if full && !base.jokers.is_empty() && !ctx.arrange {
            options.push(("add (leftmost)".into(), with_joker(base, j.clone(), 0), vec![], None));
        }
    } else {
        // A perished joker (debuffed, 0 rounds left) is dead weight, whatever it is: it's the one
        // to sell.
        // A joker sold makes room unless it's eternal or its sale frees no slot (a Negative's
        // goes with it, a charged Invisible Joker's copy fills it: `Board::sale_frees_slot`)
        let can_go = |i: usize| ctx.run.jokers.get(i).is_some_and(|sj| !sj.eternal) && i < base.jokers.len() && base.sale_frees_slot(i);
        let perished = ctx.run.jokers.iter().enumerate().position(|(i, sj)| sj.perishable == Some(0) && can_go(i));
        // Screening only tries the joker whose removal leaves most (`weakest_swappable`); the full
        // pass tries every swap.
        let weakest = weakest_swappable(ctx);
        for (i, cur) in base.jokers.iter().enumerate() {
            let only_weakest = perished.is_some() || (!full && sims < ctx.opts.sims);
            if !can_go(i) || (only_weakest && Some(i) != weakest) {
                continue;
            }
            let label = format!("replace {}", data.name(&cur.key));
            let rest = without(base, i);
            // Outside a blind, the board the swap leaves as you'd arrange it (`Ctx::placed`,
            // gap 26). In one, the freed slot and the right end (where ×Mult goes); the quick
            // screen only tries the end (Blueprint keeps the slot, next to what it copies).
            if ctx.arrange {
                options.push((label, ctx.placed(with_joker(&rest, j.clone(), i)), vec![cur.clone()], Some(i)));
                continue;
            }
            let end = rest.jokers.len();
            if full || sims >= ctx.opts.sims || j.kind == Kind::Blueprint {
                options.push((label.clone(), with_joker(&rest, j.clone(), i), vec![cur.clone()], Some(i)));
            }
            if j.kind != Kind::Blueprint && (i != end || !(full || sims >= ctx.opts.sims)) {
                let label = if i != end { format!("{label}, put it rightmost") } else { label };
                options.push((label, with_joker(&rest, j.clone(), end), vec![cur.clone()], Some(i)));
            }
        }
    }
    // Every place it can go, for each joker it could replace, chosen by the shop ranking's
    // measure on simulated rounds: what a joker does outside a hand (Burglar's hands, Drunkard's
    // discard, Mr. Bones' save, Card Sharp's later hands) shows only there, and what it leaves
    // the run (its money, its growth) only in the long run.
    // (label, board, the joker sold, the typical hand, (the joker sold's slot, the round's start))
    type Pick = (String, Board, Vec<Joker>, Stats, (Option<usize>, [i64; 3]));
    let picks: Vec<Pick> = options
        .into_iter()
        .map(|(label, b, removed, slot)| {
            let r: Vec<&Joker> = removed.iter().collect();
            let n = if sims >= ctx.opts.sims { ctx.opts.hand_samples } else { SCREEN_DEALS };
            let t = ctx.typical_n(&b, &[&j], &r, n);
            let (_, start) = ctx.plain_round(&b, &[&j], &r);
            (label, b, removed, t, (slot, [start.hands, start.discards, start.hand_size]))
        })
        .collect();
    let candidate = |action: String, sell_index: Option<usize>, t: &Stats, odds: Vec<(f64, Stats)>| Candidate {
        key: j.key.clone(),
        name: data.name(&j.key).to_string(),
        rarity: rarity(data, &j.key),
        cost,
        edition: j.edition,
        action,
        p_win_delta: odds.iter().zip(base_odds).map(|((p, _), (bp, _))| p - bp).collect(),
        p_win: odds.iter().map(|(p, _)| *p).collect(),
        reach: odds.iter().zip(&ctx.specs).map(|((_, st), sp)| st.mean / sp.start.target.max(1.0)).collect(),
        reach_delta: odds
            .iter()
            .zip(base_odds)
            .zip(&ctx.specs)
            .map(|(((_, st), (_, bst)), sp)| (st.mean - bst.mean) / sp.start.target.max(1.0))
            .collect(),
        score_gain: if base_mean > 0.0 { t.mean / base_mean - 1.0 } else { 0.0 },
        missing_gold: false,
        rarity_n: data.center(&j.key).and_then(|c| c.rarity).unwrap_or(0),
        precise: sims >= ctx.opts.sims,
        sims,
        rounds: odds.iter().map(|(_, st)| st.rounds.clone()).collect(),
        before: vec![],
        per_shop: None,
        roles: roles(&j),
        note: joker_note(&j.key),
        desc: None,
        growth: None,
        long_mult: None,
        long_held: None,
        sell_index,
        sell_tied: vec![],
    };
    let simulate = |(label, b, removed, t, (slot, _)): &Pick, n: usize| {
        let r: Vec<&Joker> = removed.iter().collect();
        let odds = ctx.odds(b, &[&j], &r, n);
        // (this ante's blinds before its hardest round, for the shop ranking: the shop's offers,
        // on the full count)
        let before = if full && n >= ctx.opts.sims { ctx.before_odds(b, &[&j], &r, &odds, n) } else { vec![] };
        let mut c = candidate(label.clone(), *slot, t, odds);
        c.before = before.into_iter().map(|(p, st)| (p, st.rounds)).collect();
        for note in slot.map(|i| sale_unmodelled(ctx, i)).unwrap_or_default() {
            c.note = Some(c.note.take().map_or(note.clone(), |n| format!("{n} · {note}")));
        }
        c
    };
    if picks.len() <= 1 {
        return picks.first().map(|p| simulate(p, sims)).unwrap_or_else(|| Candidate {
            action: "no slot (no joker whose sale frees one: eternal, Negative, a charged Invisible Joker)".into(),
            p_win: vec![],
            p_win_delta: vec![],
            reach: vec![],
            reach_delta: vec![],
            score_gain: 0.0,
            precise: full,
            sims: 0,
            note: None,
            ..candidate(String::new(), None, &Stats::default(), vec![])
        });
    }
    // Each swap's long run (the joker sold gone, its sale and money with it; one per joker sold:
    // where the joker goes now doesn't change its projection), and its rounds: this ante's
    // hardest, the next ante's boss and the strength there
    let sold: Vec<Option<usize>> = picks.iter().map(|p| p.4 .0).collect();
    let mut sales = sold.clone();
    sales.dedup();
    // (an eternal's slot held for good charged as its option is, `slot_held`, by its By Ante 8
    // with that sale)
    let sale_long: Vec<f64> = par_map(&sales, |&i| {
        let l = lr.long_of(&j, i, cost, rental);
        l / lr.l0 * lr.slot_held(&j, lr.ratio(l, i), 0)
    });
    let long: Vec<f64> = sold.iter().map(|i| sale_long[sales.iter().position(|x| x == i).unwrap_or(0)]).collect();
    let hz = ctx.specs.iter().position(|x| x.horizon);
    let next_mean = hz.and_then(|h| base_odds.get(h)).map_or(1.0, |o| o.1.mean.max(1e-9));
    let floor = three_wins(next_rounds(ctx));
    let rounds_of = |(_, b, removed, _, _): &Pick, long: f64, range: std::ops::Range<usize>| -> Vec<SwapRound> {
        let r: Vec<&Joker> = removed.iter().collect();
        swap_rounds(ctx, b, &[&j], &r, long, range, full, next_mean)
    };
    // The first batch for every place; a sale's places that play it the same (the joker's place
    // changes nothing there) are one swap, the first kept: they'd take the race's budget twice
    let first: Vec<Vec<SwapRound>> = par_map(&(0..picks.len()).collect::<Vec<_>>(), |&p| rounds_of(&picks[p], long[p], 0..SWAP_FIRST));
    let keep: Vec<bool> = (0..picks.len()).map(|a| !(0..a).any(|b| picks[a].4 == picks[b].4 && first[a] == first[b])).collect();
    let kept: Vec<((Pick, f64), Vec<SwapRound>)> = picks.into_iter().zip(long).zip(first).zip(&keep).filter(|(_, k)| **k).map(|(x, _)| x).collect();
    let ((picks, long), first): ((Vec<_>, Vec<_>), Vec<_>) = kept.into_iter().unzip();
    if picks.len() == 1 {
        return simulate(&picks[0], sims);
    }
    let sample = |p: usize, range: std::ops::Range<usize>| -> Vec<SwapRound> {
        if range == (0..SWAP_FIRST) { first[p].clone() } else { rounds_of(&picks[p], long[p], range) }
    };
    // equal values: the leftmost joker sold first, then the order the swaps were tried in
    let tie_order = |x: usize, y: usize| picks[y].4 .0.cmp(&picks[x].4 .0).then(y.cmp(&x));
    // the measure decides however hopeless the round (a lost round counts at the chance told
    // from none, `SwapRound::value`: then what each sale leaves you, its money included, does),
    // the score reached what it leaves equal, as the shop ranking (since 2026-11-19: until then,
    // under 20% this round for every swap, the score reached came first and sold a joker that
    // scores nothing, a money joker, before any other)
    let now_floor = three_wins(sims);
    let (value, secondary) = (|s: &SwapRound| s.value(now_floor, floor), |s: &SwapRound| s.reach);
    let race = compare::race(picks.len(), SWAP_FIRST, sims.max(SWAP_FIRST), compare::halving(SWAP_BUDGET, SWAP_FIRST, picks.len()), sample, value, secondary, tie_order, true);
    race.note_time_up(&format!("which joker to sell for {}", data.name(&j.key)));
    let lead = &picks[race.leader];
    let mut c = simulate(lead, sims);
    let mut tied: Vec<usize> = (0..picks.len()).filter(|&p| race.tied[p] || race.undecided[p]).filter_map(|p| picks[p].4 .0).filter(|&i| Some(i) != lead.4 .0).collect();
    tied.sort_unstable();
    tied.dedup();
    if !tied.is_empty() {
        let names: Vec<&str> = tied.iter().map(|&i| data.name(&base.jokers[i].key)).collect();
        let note = format!("selling {} instead is as good, as far as the simulated rounds can tell", names.join(" or "));
        c.note = Some(c.note.take().map_or(note.clone(), |n| format!("{n} · {note}")));
    }
    c.sell_tied = tied;
    c
}

/// A pair's steps: (the joker on offer bought first, your joker sold for it, the one bought
/// then, your joker sold for that)
type PairPlan = (usize, Option<usize>, usize, Option<usize>);

/// A pair of jokers on screen simulated: its plan, the sale sets the race couldn't tell from it,
/// the board's odds at each blind ahead and before this ante's hardest
struct PairSim {
    plan: PairPlan,
    tied: Vec<PairPlan>,
    odds: Vec<(f64, Stats)>,
    before: Vec<(f64, Option<SampledRounds>)>,
    /// What else its option says (a sale that gives up a Gold sticker: `analyze`)
    notes: Vec<String>,
}

/// The pairs of jokers on screen simulated (`pair_sims`), and the jokers on offer left out of
/// every pair the money and room allow only for being perishable (said `not modelled` on their
/// own options)
struct Pairs {
    sims: Vec<PairSim>,
    perishable: Vec<usize>,
}

/// What a pair keeps of its By Ante 8 for the slots its eternal jokers hold for good
/// (`LongRun::slot_held`), each on its single option's By Ante 8 before that charge
/// (`Candidate::long_held`, read with the sale the single's own race chose: heuristic): of
/// the two ways its eternals can take the next two slots held for good, the one that keeps
/// more, so the order they're listed in changes nothing and the pair reads at least as high as
/// the same two bought one shop apart, each single charged as its turn comes; 1 with none
fn pair_held(lr: &value::LongRun, shop: &[Candidate], offers: &[Offer], pair: [usize; 2]) -> f64 {
    let held: Vec<(f64, usize)> = pair.into_iter().filter(|&k| value::holds_slot_for_good(&offers[k].joker)).map(|k| (shop.get(k).and_then(|c| c.long_held).unwrap_or(1.0), k)).collect();
    let keeps = |order: &[(f64, usize)]| -> f64 { order.iter().enumerate().map(|(more, &(r, k))| lr.slot_held(&offers[k].joker, r, more)).product() };
    let swapped: Vec<(f64, usize)> = held.iter().rev().copied().collect();
    keeps(&held).max(keeps(&swapped))
}

/// The board a pair's plan leaves (as you'd arrange it), and your jokers it sells, last first
fn pair_board(ctx: &Ctx, offers: &[Offer], &(first, s1, then, s2): &PairPlan) -> (Board, Vec<usize>) {
    let mut sold: Vec<usize> = [s1, s2].into_iter().flatten().collect();
    sold.sort_unstable_by(|a, b| b.cmp(a));
    let rest = sold.iter().fold(ctx.base.clone(), |b, &i| without(&b, i));
    let at = rest.jokers.len();
    (ctx.placed(with_joker(&with_joker(&rest, offers[first].joker.clone(), at), offers[then].joker.clone(), at + 1)), sold)
}

/// Two jokers on the shop's screen bought together, simulated once a shop, one option each pair (`pair_options`; gap 23: two that pay
/// together are worth more than each alone, and a pair is bought only where one of them ranks
/// first alone otherwise): each pair the money pays for, your sales counted (each step's price no
/// more than the money held then), with your jokers sold where the two need room (every set of
/// sellable jokers that makes it, a perished one always among them, raced as a joker's swaps are:
/// `swap_rounds`), valued as one joker on offer is on the board both leave (as you'd arrange it,
/// `Ctx::placed`): this ante's rounds and the next ante's boss simulated with both, the long run
/// with both (`LongRun::long_of_pair`), the money's walk from the board they leave
/// (`BoardChange::pair`). In the shop only (outside a blind: an open pack's jokers are picked one
/// at a time); not a perishable one (its fall-back plan is `held_for`'s, which a pair's long run
/// doesn't read: not modelled). The option's first step is its first joker's buy (`key`,
/// `sell_index`, `offer`), the second `then`: the first is the one whose price the money held
/// pays first, of two that both can the one on offer first.
fn pair_sims(ctx: &Ctx, lr: &value::LongRun, run: &RunState, data: &GameData, base_odds: &[(f64, Stats)], shop_jokers: &[Candidate], offers: &[Offer]) -> Pairs {
    let free = run.joker_slots - run.jokers.len() as i64;
    // (an over-full row, more jokers than slots, takes no buy until sales make room: not tried)
    if run.screen != crate::save::Screen::Shop || !ctx.arrange || free < 0 {
        return Pairs { sims: vec![], perishable: vec![] };
    }
    let base = &ctx.base;
    let negative = |j: &Joker| j.edition == Some(Edition::Negative);
    let can_go = |i: usize| run.jokers.get(i).is_some_and(|sj| !sj.eternal) && i < base.jokers.len() && base.sale_frees_slot(i);
    let sale_money = |i: usize| run.jokers.get(i).map_or(0, |j| j.sell_value) as f64;
    // (a perished joker, debuffed with no rounds left, is dead weight: sold first, as
    // `evaluate_candidate` sells it)
    let perished: Vec<usize> = (0..run.jokers.len()).filter(|&i| run.jokers[i].perishable == Some(0) && can_go(i)).collect();
    let sellable: Vec<usize> = (0..run.jokers.len()).filter(|&i| can_go(i)).collect();
    // (a perishable one too, to say where it's left out: not paired, its fall-back plan being
    // `held_for`'s, which a pair's long run doesn't read)
    let on_offer: Vec<usize> = (0..offers.len().min(shop_jokers.len())).filter(|&k| !offers[k].from_pack && !shop_jokers[k].p_win.is_empty()).collect();
    let mut perishable: Vec<usize> = vec![];
    // Each pair's steps for a set of your jokers sold: (first, its sale, then, its sale), the one
    // on offer first where the money held pays both in that order, each sale made right before the
    // buy it makes room for (the one that pays more first)
    let steps = |a: usize, b: usize, sold: &[usize]| -> Option<(usize, Option<usize>, usize, Option<usize>)> {
        let mut sold = sold.to_vec();
        sold.sort_by(|&x, &y| sale_money(y).total_cmp(&sale_money(x)).then(x.cmp(&y)));
        [(a, b), (b, a)].into_iter().find_map(|(first, then)| {
            let mut sales = sold.iter().copied();
            let mut room = free;
            let mut sell_for = |j: &Joker| -> Option<Option<usize>> {
                if negative(j) {
                    return Some(None);
                }
                if room > 0 {
                    room -= 1;
                    return Some(None);
                }
                let i = sales.next()?;
                room += base.slots_freed_by_sale(i) - 1;
                Some(Some(i))
            };
            let s1 = sell_for(&offers[first].joker)?;
            let s2 = sell_for(&offers[then].joker)?;
            let held = run.dollars + s1.map_or(0.0, sale_money) - offers[first].cost as f64;
            (held >= 0.0 && held + s2.map_or(0.0, sale_money) - offers[then].cost as f64 >= 0.0).then_some((first, s1, then, s2))
        })
    };
    // (for each pair, every set of your jokers whose sales make the room it needs)
    let mut pairs: Vec<Vec<PairPlan>> = vec![];
    for (x, &a) in on_offer.iter().enumerate() {
        for &b in &on_offer[x + 1..] {
            let takes = [a, b].iter().filter(|&&k| !negative(&offers[k].joker)).count() as i64;
            let need = (takes - free.max(0)).max(0) as usize;
            let sets: Vec<Vec<usize>> = match need {
                0 => vec![vec![]],
                1 => sellable.iter().map(|&i| vec![i]).collect(),
                _ => sellable.iter().enumerate().flat_map(|(y, &i)| sellable[y + 1..].iter().map(move |&k| vec![i, k])).collect(),
            };
            let forced = need.min(perished.len());
            let plans: Vec<_> = sets.iter().filter(|set| set.iter().filter(|i| perished.contains(i)).count() == forced).filter_map(|set| steps(a, b, set)).collect();
            let left_out: Vec<usize> = [a, b].into_iter().filter(|&k| offers[k].perishable.is_some()).collect();
            if plans.is_empty() {
                continue;
            }
            if left_out.is_empty() {
                pairs.push(plans);
            } else {
                perishable.extend(left_out);
            }
        }
    }
    let sims = ctx.opts.sims;
    let next_mean = ctx.specs.iter().position(|x| x.horizon).and_then(|h| base_odds.get(h)).map_or(1.0, |o| o.1.mean.max(1e-9));
    let floor = three_wins(next_rounds(ctx));
    let board_of = |p: &PairPlan| pair_board(ctx, offers, p);
    let long_of = |&(first, s1, then, s2): &(usize, Option<usize>, usize, Option<usize>)| {
        let sold: Vec<usize> = [s1, s2].into_iter().flatten().collect();
        let (o1, o2) = (&offers[first], &offers[then]);
        lr.long_of_pair([(&o1.joker, o1.cost, o1.rental), (&o2.joker, o2.cost, o2.rental)], &sold)
    };
    // Which of your jokers to sell for a pair: its sale sets raced as a joker's swaps are
    // (`evaluate_candidate`: on the shop ranking's measure, `SwapRound::value`; a cost limit, not
    // a finding, `SWAP_BUDGET`), the leader kept
    // (with the sale sets the race can't tell from the leader's)
    let plans: Vec<(PairPlan, Vec<PairPlan>)> = par_map(&pairs, |plans| {
        if plans.len() == 1 {
            return (plans[0], vec![]);
        }
        let boards: Vec<(Board, Vec<usize>)> = plans.iter().map(board_of).collect();
        // (the slots its eternals hold for good, as the option reads them: `pair_held`)
        let held = pair_held(lr, shop_jokers, offers, [plans[0].0, plans[0].2]);
        let longs: Vec<f64> = par_map(plans, |p| long_of(p) * held);
        let sample = |p: usize, range: std::ops::Range<usize>| -> Vec<SwapRound> {
            let (b, sold) = &boards[p];
            let (first, _, then, _) = plans[p];
            let r: Vec<&Joker> = sold.iter().map(|&i| &base.jokers[i]).collect();
            swap_rounds(ctx, b, &[&offers[first].joker, &offers[then].joker], &r, longs[p], range, true, next_mean)
        };
        let tie_order = |x: usize, y: usize| y.cmp(&x);
        let now_floor = three_wins(sims);
        let race = compare::race(plans.len(), SWAP_FIRST, sims.max(SWAP_FIRST), compare::halving(SWAP_BUDGET, SWAP_FIRST, plans.len()), sample, |s: &SwapRound| s.value(now_floor, floor), |s: &SwapRound| s.reach, tie_order, true);
        race.note_time_up(&format!("which jokers to sell for {} and {}", data.name(&offers[plans[0].0].joker.key), data.name(&offers[plans[0].2].joker.key)));
        let tied = (0..plans.len()).filter(|&p| p != race.leader && (race.tied[p] || race.undecided[p])).map(|p| plans[p]).collect();
        (plans[race.leader], tied)
    });
    let simulated = par_map(&plans, |(plan, tied)| {
        let (b, sold) = board_of(plan);
        let added = [&offers[plan.0].joker, &offers[plan.2].joker];
        let removed: Vec<&Joker> = sold.iter().map(|&i| &base.jokers[i]).collect();
        let odds = ctx.odds(&b, &added, &removed, sims);
        let before = ctx.before_odds(&b, &added, &removed, &odds, sims).into_iter().map(|(p, st)| (p, st.rounds)).collect();
        PairSim { plan: *plan, tied: tied.clone(), odds, before, notes: vec![] }
    });
    perishable.sort_unstable();
    perishable.dedup();
    Pairs { sims: simulated, perishable }
}

/// The options buying two jokers on screen together (`pair_sims`, simulated once a shop), each
/// valued on the long run given
#[allow(clippy::too_many_arguments)]
fn pair_options(ctx: &Ctx, lr: &value::LongRun, run: &RunState, data: &GameData, base_odds: &[(f64, Stats)], round: usize, shop_jokers: &[Candidate], offers: &[Offer], pairs: &Pairs) -> Vec<ShopOption> {
    let base = &ctx.base;
    let hz = ctx.specs.iter().position(|x| x.horizon);
    let now = base_odds.get(round).map_or(0.0, |o| o.0);
    let name = |k: usize| {
        let ed = offers[k].joker.edition.map_or(String::new(), |e| format!(" ({e:?})"));
        format!("{}{ed}", data.name(&offers[k].joker.key))
    };
    pairs.sims.iter().map(|PairSim { plan: (first, s1, then, s2), tied, odds, before, notes: more }| {
        let (first, s1, then, s2) = (*first, *s1, *then, *s2);
        let (o1, o2) = (&offers[first], &offers[then]);
        let sold: Vec<usize> = [s1, s2].into_iter().flatten().collect();
        let long = lr.long_of_pair([(&o1.joker, o1.cost, o1.rental), (&o2.joker, o2.cost, o2.rental)], &sold) * pair_held(lr, shop_jokers, offers, [first, then]);
        let reach_at = |i: usize| odds.get(i).zip(ctx.specs.get(i)).map(|((_, st), sp)| st.mean / sp.start.target.max(1.0));
        // (each step as a single buy says its sale: "sell X for it")
        let sell_name = |i: Option<usize>| i.map(|i| format!(", sell {} for it", data.name(&base.jokers[i].key))).unwrap_or_default();
        let mut notes = vec![format!("1st {}{}", name(first), sell_name(s1)), format!("2nd {}{}", name(then), sell_name(s2))];
        for k in [first, then] {
            let o = &offers[k];
            // (each joker's own, as its single option says it: `joker_note`)
            if let Some(n) = joker_note(&o.joker.key) {
                notes.push(format!("{}: {n}", name(k)));
            }
            if o.rental {
                notes.push(format!("{} rental $3/round", name(k)));
            }
            if o.joker.eternal {
                notes.push(format!("{} eternal: can't sell", name(k)));
            }
        }
        notes.extend(sold.iter().flat_map(|&i| sale_unmodelled(ctx, i)));
        notes.extend(more.iter().cloned());
        // (as a joker's swap says its tied sales: `evaluate_candidate`)
        let sets: Vec<String> = tied.iter().map(|&(_, a, _, b)| [a, b].into_iter().flatten().map(|i| data.name(&base.jokers[i].key)).collect::<Vec<_>>().join(" + ")).filter(|x| !x.is_empty()).collect();
        if !sets.is_empty() {
            notes.push(format!("selling {} instead is as good, as far as the simulated rounds can tell", sets.join(", or ")));
        }
        notes.push("heuristic: valued as one move".into());
        let desc = [first, then].iter().filter_map(|&k| shop_jokers[k].desc.as_ref().map(|d| format!("{}: {d}", name(k)))).collect::<Vec<_>>();
        ShopOption {
            then: Some(ThenBuy { key: o2.joker.key.clone(), cost: o2.cost, offer: then, sell_index: s2, sell_key: s2.and_then(|i| run.jokers.get(i)).map(|j| j.key.clone()) }),
            board: BoardChange::pair(run, base, [(&o1.joker, o1.rental, o1.sells), (&o2.joker, o2.rental, o2.sells)], &sold, Some(lr)),
            hold: None,
            offer: Some(first),
            tied: false,
            rounds: OptionRounds { now: odds.get(round).and_then(|o| o.1.rounds.clone()), next: hz.and_then(|h| odds.get(h)).and_then(|o| o.1.rounds.clone()), next_base: None, before: before.clone(), before_yours: false },
            noise: Default::default(),
            vs_keep: None,
            beats_keep: None,
            rank: None,
            survive: None,
            survive_next: None,
            flex: None,
            reach: reach_at(round),
            sell_index: s1,
            sell_key: s1.and_then(|i| run.jokers.get(i)).map(|j| j.key.clone()),
            label: format!("{} + {}", name(first), name(then)),
            kind: "joker".into(),
            cost: o1.cost + o2.cost,
            p_win: odds.get(round).map_or(now, |o| o.0),
            note: notes.join(" · "),
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: Some(long),
            key: Some(o1.joker.key.clone()),
            desc: (!desc.is_empty()).then(|| desc.join(" · ")),
            next_p: hz.and_then(|h| odds.get(h)).map(|o| o.0),
            next_strength: hz.and_then(|h| {
                let base = base_odds.get(h).map(|o| o.1.mean / ctx.specs[h].start.target.max(1.0))?;
                reach_at(h).map(|r| r / base.max(1e-9))
            }),
        }
    }).collect()
}

/// Board `b`'s rounds `range` for the race between the swaps of a joker (`evaluate_candidate`) or
/// a pair's sales (`pair_options`), with `added` put on and `removed` taken off (what they change
/// in a round: `apply_mods`), its long run `long`: this ante's hardest round, the next ante's boss
/// and the strength there (against your board's mean there, `next_mean`), and where `full` (a
/// joker on offer, as its option reads them; one the shops ahead may show is mostly bought after
/// them) this ante's blinds before its hardest round, each on draws of its own
#[allow(clippy::too_many_arguments)]
fn swap_rounds(ctx: &Ctx, b: &Board, added: &[&Joker], r: &[&Joker], long: f64, range: std::ops::Range<usize>, full: bool, next_mean: f64) -> Vec<SwapRound> {
    let key_round = ctx.specs.iter().rposition(|s| !s.horizon).unwrap_or(0);
    let hz = ctx.specs.iter().position(|x| x.horizon);
    let spec = &ctx.specs[key_round];
    let now = sim::round_results(b, &apply_mods(&spec.start, added, r), range.clone(), ctx.opts.seed);
    let next = |salt: u64| hz.map(|h| sim::round_results(b, &apply_mods(&ctx.specs[h].start, added, r), range.clone(), ctx.opts.seed ^ salt));
    let (next, strength) = (next(NEXT_DRAWS), next(STRENGTH_DRAWS));
    let before: Vec<Vec<sim::RoundResult>> = if full { ctx.before.iter().enumerate().map(|(i, (sp, _))| sim::round_results(b, &apply_mods(&sp.start, added, r), range.clone(), ctx.opts.seed ^ BEFORE_DRAWS.wrapping_mul(i as u64 + 1))).collect() } else { vec![] };
    now.iter()
        .enumerate()
        .map(|(k, x)| {
            let n = next.as_ref().map(|v| &v[k]);
            // (a save spent on a round leaves one for a later round only with another copy:
            // the saves left after the blinds before this round, and after this round)
            let lost = before.iter().filter(|v| !v[k].won).count();
            let left = b.round_saves().saturating_sub(lost);
            SwapRound {
                before: lost == 0 || (before.iter().all(|v| v[k].won || v[k].saved) && lost <= b.round_saves()),
                won: x.won,
                saved: x.saved && left > 0,
                next: n.is_none_or(|n| n.won || (n.saved && left > (!x.won) as usize)),
                strength: strength.as_ref().map_or(1.0, |v| v[k].total / next_mean),
                reach: x.total / spec.start.target.max(1.0),
                long,
            }
        })
        .collect()
}

/// What selling your joker `i` does that isn't modelled, said on every option that sells it,
/// never silently: a joker whose game role is money but whose money the engine doesn't pay
/// (`engine::PAYS_MONEY`: Gift Card's sell values, Credit Card's debt; given up as if it earned
/// nothing), one that acts when it's sold (`Board::sale_acts`), and the jokers left that
/// grow from a sale (`engine::GROWS_FROM_SALES`); a debuffed one does neither
fn sale_unmodelled(ctx: &Ctx, i: usize) -> Vec<String> {
    let (jokers, data) = (&ctx.base.jokers, ctx.data);
    let name = |k: usize| data.name(&jokers[k].key);
    let mut out = vec![];
    if !jokers[i].debuff && roles(&jokers[i]).contains(&"economy") && !crate::engine::PAYS_MONEY.contains(&jokers[i].key.as_str()) {
        out.push(format!("not modelled: {}'s money effect (counted as nothing it would give up)", name(i)));
    }
    if ctx.base.sale_acts(i) {
        out.push(format!("not modelled: what {} does when sold", name(i)));
    }
    for k in (0..jokers.len()).filter(|&k| k != i && !jokers[k].debuff && crate::engine::GROWS_FROM_SALES.contains(&jokers[k].key.as_str())) {
        out.push(format!("not modelled: {}'s growth from the sale", name(k)));
    }
    out
}

/// Whether moving `jokers[i]` around can change a score: it isn't `order_free`, a copy joker
/// (Blueprint, Brainstorm) could copy it, or another joker acts as it's scored
/// (`engine::acts_on_joker`: Baseball Card on an Uncommon). Also what `choices` counts as a joker
/// order the owner chose.
pub fn place_matters(jokers: &[Joker], i: usize) -> bool {
    let copiers = jokers.iter().any(|j| matches!(j.kind, Kind::Blueprint | Kind::Brainstorm));
    copiers || !order_free(&jokers[i]) || jokers.iter().enumerate().any(|(k, j)| k != i && crate::engine::acts_on_joker(j, &jokers[i]))
}

/// Whether this joker's own effect is the same wherever it sits (`place_matters` reads the board
/// beside it).
pub fn order_free(j: &Joker) -> bool {
    use Kind::*;
    let chips_only = matches!(
        j.kind,
        Banner | Stuntman | Castle | BlueJoker | Square | Runner | IceCream | StoneJoker | Bull | Wee | ScaryFace | Arrowhead | OddTodd
    ) || (j.kind == Other && j.t_chips > 0.0 && j.x_mult <= 1.0);
    let no_score = j.kind == Other && j.x_mult <= 1.0 && j.t_mult == 0.0 && j.t_chips == 0.0;
    let rule = matches!(j.kind, FourFingers | Shortcut | Smeared | Splash | Pareidolia | SockAndBuskin | HangingChad | Dusk | Seltzer | Hack | Mime);
    let edition_ok = matches!(j.edition, None | Some(Edition::Foil) | Some(Edition::Negative));
    (chips_only || no_score || rule) && edition_ok
}

/// `order_search`'s finding
#[derive(Clone, Debug)]
struct Found {
    /// The order every board is valued on (indices into the board's jokers): the same board
    /// however its jokers came listed. The jokers whose place can change a score in the order
    /// found, then the others as `joker_order_key` sorts them, in the slots not held (where a
    /// joker's place does what the engine doesn't model, `engine::PLACE_UNMODELLED`, it is
    /// `advice`: the row as it sits is the player's own choice there)
    valued: Vec<usize>,
    /// The order the order advice names: where the gain is asked for, the search run again from
    /// the row as it sits on each deal's play chosen in it (equal orders keep your row but for
    /// the tie-break `valued` has too, ×Mult jokers after the rest; `order_advice` names a move
    /// only past `ORDER_GAIN`), the jokers whose place can change a score in the slots they sit
    /// in, the others where they sit; else `valued`'s jokers whose place matters there
    advice: Vec<usize>,
    /// The advice's gain over the order as it sits, on the same deals and plays (0 where not
    /// asked for); `resting`: the gain as the jokers rest (`OrderAdvice::as_they_rest`)
    gain: f64,
    resting: bool,
}

/// Below this gain on the order search's fixed deals the order advice says "keep the order"
/// (the register); every board is valued on the order found, whatever its gain (`Found::valued`)
const ORDER_GAIN: f64 = 0.005;
/// Every order of the jokers whose place can change a score is tried while there are at most
/// this many of them (720 orders); with more, the best single swap of two is taken until none
/// scores more, from two fixed starts (sorted, and reversed) (the register)
const ORDER_FULL: usize = 6;
/// The order search's fixed deals (the register)
const ORDER_DEALS: usize = 64;

/// What a joker is, as a total order (its whole state but `id`, its place in the save: two
/// jokers alike in it are the same joker wherever they sit), so the order search reads the same
/// jokers the same way however they're listed
fn joker_order_key(j: &Joker) -> String {
    format!("{:?}", Joker { id: 0, ..j.clone() })
}

/// The order a player would arrange `b`'s jokers in, as they'd score most in a round (jokers
/// act left to right, state_events.lua `evaluate_play`, and you can reorder them for free at
/// any time): tried on `ORDER_DEALS` fixed deals of `deck` (dealt with `seed`, the round as
/// `run` starts one, its hands and discards set, no boss's rule: one order for every blind
/// ahead), each deal's play the best in the order the search
/// starts from (the jokers whose place can change a score sorted with the ×Mult ones after the
/// rest, `engine::TIMES_MULT`, then by `joker_order_key`; chosen
/// again in the order found, they moved no order on the owner's 735 boards, the register; the
/// Dagger boards' then searched in other slots), only
/// the scoring pass repeated per order, at the round's first hand and its last (a joker that pays
/// at one moment of the round: Card Sharp, Acrobat, Mystic Summit) and at the rolls' floor and
/// ceiling, averaged (Misprint at its middle, a chance half the time: the same for every order),
/// times the hands the blind's start
/// gives that order (`Board::at_blind_set`: a copy of Burglar's 3). Every order of those jokers
/// while they're at most `ORDER_FULL`, else the best swap of two until none scores more, from
/// the order started from and from those jokers reversed, the better kept; equal values go to the
/// order with fewer ×Mult jokers left of the rest, then the first tried (so a ×Mult that pays at
/// neither moment, Loyalty Card off its count, goes after the +Mult: never worse there). Nothing in it reads the order the jokers are listed in but the gain (`Found`)
/// and, on a board with a joker held where it sits (below), the slots, so the same jokers listed
/// in any order are otherwise arranged alike. The jokers whose place can't change
/// a score (not `place_matters`) go after them; `engine::PLACE_UNMODELLED`'s and their right
/// neighbours are held where they sit, and on such a board the others are searched in the slots
/// they sit in. `None` with fewer than two jokers that can move. `par`: the orders scored on all
/// cores (the analysis's own board; a board an option leaves is already on a worker). `gain`:
/// the order advice wanted: the search run again from the order as it sits, on each deal's play
/// chosen in that order as the player holding it would play, its gain over that order (equal
/// orders keep it but for the same ×Mult tie-break); else the advice is `valued`'s and the gain 0.
fn order_search(b: &Board, deck: &[Card], run: &RunState, seed: u64, par: bool, gain: bool) -> Option<Found> {
    let jokers = &b.jokers;
    let n = jokers.len();
    let held = |i: usize| (0..n).any(|k| crate::engine::PLACE_UNMODELLED.contains(&jokers[k].key.as_str()) && (i == k || i == k + 1));
    let any_held = (0..n).any(held);
    // the slots not held, and the jokers in them that can change a score by their place and those
    // that can't, each sorted by what they are (two alike: by where they sit, the same either way)
    let slots: Vec<usize> = (0..n).filter(|&i| !held(i)).collect();
    if slots.len() < 2 {
        return None;
    }
    // sorted with the ×Mult jokers after the rest (`engine::TIMES_MULT`: never worse there, so
    // equal orders, a joker that pays at neither moment scored, go to that), then by what they are
    // (a Polychrome edition's ×1.5 too: it multiplies at the joker's turn, after what the joker
    // and the jokers acting on it add, state_events.lua `evaluate_play` as the engine's joker pass
    // scores it, so after a +Mult is never worse there either)
    let times = |i: usize| crate::engine::TIMES_MULT.contains(&jokers[i].key.as_str()) || jokers[i].x_mult > 1.0 || jokers[i].edition == Some(Edition::Polychrome);
    let keys: Vec<(bool, String)> = jokers.iter().enumerate().map(|(i, j)| (times(i), joker_order_key(j))).collect();
    let by_key = |v: &mut Vec<usize>| v.sort_by(|&x, &y| keys[x].cmp(&keys[y]).then(x.cmp(&y)));
    let (mut movable, mut free): (Vec<usize>, Vec<usize>) = slots.iter().partition(|&&i| place_matters(jokers, i));
    by_key(&mut movable);
    by_key(&mut free);
    let m = movable.len();
    let current: Vec<usize> = (0..n).collect();
    // `order`'s jokers whose place matters, in the slots they sit in, the others where they sit
    let movable_at: Vec<usize> = slots.iter().copied().filter(|i| movable.contains(i)).collect();
    let advice_of = |order: &[usize]| -> Vec<usize> {
        let mut o = current.clone();
        for (&slot, &j) in movable_at.iter().zip(order.iter().filter(|j| movable.contains(j))) {
            o[slot] = j;
        }
        o
    };
    // `order`'s jokers whose place matters, then the others, in the slots not held
    let valued_of = |order: &[usize]| -> Vec<usize> {
        if any_held {
            return advice_of(order);
        }
        let mut o = current.clone();
        for (&slot, &j) in slots.iter().zip(order.iter().filter(|j| movable.contains(j)).chain(free.iter())) {
            o[slot] = j;
        }
        o
    };
    // the order the search starts from: the jokers whose place matters sorted, the others after;
    // with a joker held, those jokers sorted in the slots they sit in, the others where they sit
    // (so the orders searched are the boards valued)
    let start_order: Vec<usize> = if any_held {
        advice_of(&movable)
    } else {
        let mut o = current.clone();
        for (&slot, &j) in slots.iter().zip(movable.iter().chain(free.iter())) {
            o[slot] = j;
        }
        o
    };
    if m < 2 {
        return Some(Found { valued: valued_of(&start_order), advice: current, gain: 0.0, resting: false });
    }
    // The round as it starts, its blind set on the order started from; the jokers as the round
    // starts (`Board::new_round`: Hit the Road back to ×1), by their index in `b`; what the
    // blind's setup destroys or makes isn't theirs to order (an order for that moment: gap 37)
    let start = RoundStart {
        hand: vec![],
        deck: vec![],
        hand_size: run.hand_size,
        hands: run.round_hands,
        discards: run.round_discards,
        scored: 0.0,
        target: 0.0,
        fresh: true,
        ..Default::default()
    };
    let unset = start.clone();
    let mut b0 = in_order(b.clone(), &start_order);
    let (_, start) = b0.at_blind_set(&start);
    b0.new_round("");
    let mut fresh: Vec<Joker> = jokers.clone();
    for (k, &i) in start_order.iter().enumerate() {
        fresh[i] = b0.jokers[k].clone();
    }
    let size = (start.hand_size.max(1) as usize).min(deck.len());
    b0.hands_left = start.hands.max(1);
    b0.discards_left = start.discards;
    b0.deck_remaining = (deck.len() - size) as i64;
    let with = |order: &[usize]| -> Board {
        let mut b = b0.clone();
        b.jokers = order.iter().map(|&i| fresh[i].clone()).collect();
        b
    };
    // Fixed deals, each deal's play the best in `order`
    let plays_in = |order: &[usize]| -> Vec<(Vec<Card>, Vec<Card>)> {
        let b = with(order);
        let mut rng = crate::engine::Rng::new(seed);
        let mut deck = deck.to_vec();
        let mut plays = Vec::with_capacity(ORDER_DEALS);
        for _ in 0..ORDER_DEALS {
            sim::shuffle(&mut deck, &mut rng);
            let hand = &deck[..size];
            if let Some(p) = sim::best_play(&b, hand) {
                let played = p.cards.iter().map(|&i| hand[i]).collect();
                let held = (0..size).filter(|i| !p.cards.contains(i)).map(|i| hand[i]).collect();
                plays.push((played, held));
            }
        }
        plays
    };
    // an order's worth: its deals' hands, times the hands the blind's start gives it; each hand
    // scored with a copy joker moved for it (`engine::score`, gap 37: a player moves it for free
    // before each hand, and the analysis plays it so), or, `resting`, with the jokers as they
    // rest in the order (`score_jokers_as_they_sit`: what a player who doesn't move them plays,
    // the tie-break below)
    let eval_by = |plays: &[(Vec<Card>, Vec<Card>)], order: &[usize], resting: bool| -> f64 {
        let b = with(order);
        let set_hands = b.at_blind_set(&unset).1.hands;
        let hands = set_hands.max(1) as f64;
        // the round's last hand: no discard left and, where the round has a hand before it, its
        // hand type played before in the round (Card Sharp's, Acrobat's and Mystic Summit's
        // moment; the first hand is Banner's, DNA's); the jokers as the round starts (what its
        // hands before grow or wear down not counted); no boss's rule, as on the first (one
        // order for every blind ahead: The Eye's ban on a hand type played again not read)
        let mut last = b.clone();
        last.hands_left = 1;
        last.discards_left = 0;
        if set_hands >= 2 {
            for l in last.levels.iter_mut().filter(|l| l.played_this_round == 0) {
                l.played_this_round = 1;
                l.played += 1;
            }
        }
        // each deal at the round's first hand and its last, at the rolls' floor and ceiling,
        // averaged: a joker that pays at one moment of the round, or Misprint at its middle and a
        // chance half the time; the same rolls for every order whatever order the jokers draw them in
        let mean = plays
            .iter()
            .map(|(p, h)| {
                // the floor, and the ceiling only where the pass asked for a roll: one that asked
                // none ran the same to its end with every roll succeeding (`FloorAsked`)
                let one = |b: &Board, r: &mut dyn crate::engine::Rolls| if resting { crate::engine::score_jokers_as_they_sit(b, p, h, r).score } else { crate::engine::score(b, p, h, r, false).score };
                let at = |b: &Board| {
                    let mut asked = FloorAsked(false);
                    let floor = one(b, &mut asked);
                    (floor, if asked.0 { one(b, &mut crate::engine::Lucky) } else { floor })
                };
                let ((first, first_up), (end, end_up)) = (at(&b), at(&last));
                (first + first_up + end + end_up) / 4.0
            })
            .sum::<f64>()
            / plays.len().max(1) as f64;
        mean * hands
    };
    let eval = |plays: &[(Vec<Card>, Vec<Card>)], order: &[usize]| eval_by(plays, order, false);
    // where a copy joker can move, orders of equal worth can rest it in different places: the
    // one worth most as the jokers rest first (each worked out once a search, only on a tie)
    let copies = jokers.iter().any(|j| !j.debuff && matches!(j.kind, Kind::Blueprint | Kind::Brainstorm));
    // of equal values, the one worth most with the jokers as they rest (a copy joker beside what
    // it copies best where nobody moves it), then the order with fewer ×Mult jokers left of one
    // whose place matters that isn't (never worse there, as the start's sort), then the first in
    // the order the orders were made in (the one searched from first): one tie-break for the
    // board valued and the order advice, so on a tie the advice names the board the analysis values
    let times_left = |o: &[usize]| -> usize {
        let t: Vec<bool> = o.iter().filter(|j| movable.contains(j)).map(|&j| times(j)).collect();
        (0..t.len()).filter(|&a| t[a]).map(|a| t[a + 1..].iter().filter(|&&x| !x).count()).sum()
    };
    // the best order on `plays` from `from`: every order of the jokers whose place matters in
    // their slots there, or swaps of two
    let search = |plays: &[(Vec<Card>, Vec<Card>)], from: &[usize]| -> (Vec<usize>, f64) {
        let resting = std::cell::RefCell::new(std::collections::HashMap::<Vec<usize>, f64>::new());
        let rest = |o: &[usize]| -> f64 {
            if !copies {
                return 0.0;
            }
            if let Some(&v) = resting.borrow().get(o) {
                return v;
            }
            let v = eval_by(plays, o, true);
            resting.borrow_mut().insert(o.to_vec(), v);
            v
        };
        // (a NaN never counts as more)
        let better = |v: f64, o: &[usize], than: f64, than_o: &[usize]| {
            v > than
                || (v == than && {
                    let (r, than_r) = (rest(o), rest(than_o));
                    r > than_r || (r == than_r && times_left(o) < times_left(than_o))
                })
        };
        let best_of = |orders: &[Vec<usize>], vals: &[f64]| -> (Vec<usize>, f64) {
            let mut k = 0;
            for i in 1..vals.len() {
                if better(vals[i], &orders[i], vals[k], &orders[k]) {
                    k = i;
                }
            }
            (orders[k].clone(), vals[k])
        };
        let score_all = |orders: &[Vec<usize>]| if par { par_map(orders, |o| eval(plays, o)) } else { orders.iter().map(|o| eval(plays, o)).collect::<Vec<f64>>() };
        let at: Vec<usize> = (0..n).filter(|&s| movable.contains(&from[s])).collect();
        if m <= ORDER_FULL {
            let mut perms = Vec::new();
            permute(&mut at.iter().map(|&s| from[s]).collect(), 0, &mut perms);
            let orders: Vec<Vec<usize>> = std::iter::once(from.to_vec())
                .chain(perms.into_iter().map(|p| {
                    let mut o = from.to_vec();
                    for (&slot, &j) in at.iter().zip(&p) {
                        o[slot] = j;
                    }
                    o
                }))
                .collect();
            let vals = score_all(&orders);
            best_of(&orders, &vals)
        } else {
            // a climb of swaps from `from` and from its jokers whose place matters reversed (two
            // fixed starts: a single climb can stop below the order as it sits)
            let climb = |from: Vec<usize>| -> (Vec<usize>, f64) {
                let val = eval(plays, &from);
                let (mut now, mut val) = (from, val);
                loop {
                    let mut orders = vec![now.clone()];
                    for a in 0..at.len() {
                        for c in a + 1..at.len() {
                            let mut o = now.clone();
                            o.swap(at[a], at[c]);
                            orders.push(o);
                        }
                    }
                    let vals = score_all(&orders);
                    let (o, v) = best_of(&orders, &vals);
                    if !better(v, &o, val, &now) {
                        break;
                    }
                    (now, val) = (o, v);
                }
                (now, val)
            };
            let mut reversed = from.to_vec();
            for (&slot, &other) in at.iter().zip(at.iter().rev()) {
                reversed[slot] = from[other];
            }
            let (a, b) = (climb(from.to_vec()), climb(reversed));
            if better(b.1, &b.0, a.1, &a.0) { b } else { a }
        }
    };
    let (best, _) = search(&plays_in(&start_order), &start_order);
    // the order advice: searched again from the row as it sits, on each deal's play chosen in
    // it, so equal orders keep your row but for the ×Mult tie-break, and a move is named only
    // where it scores at least `ORDER_GAIN` more (`order_advice`)
    // (where its hands score no more than your row's below that bar, the order found can still
    // rest a copy joker better: equal orders go to the one worth most as the jokers rest, the
    // tie-break above, so on a board whose orders differ only in where a copy rests that order is
    // named by its gain as they rest, what a player who doesn't move it per hand gains, said so:
    // `OrderAdvice::as_they_rest`)
    let (advice, gain, resting) = if gain {
        let plays = plays_in(&current);
        let cur_val = eval(&plays, &current);
        let (adv, adv_val) = search(&plays, &current);
        let ratio = |a: f64, c: f64| if c > 0.0 { a / c - 1.0 } else { 0.0 };
        let g = ratio(adv_val, cur_val);
        let rest = (copies && g < ORDER_GAIN && adv != current).then(|| ratio(eval_by(&plays, &adv, true), eval_by(&plays, &current, true))).filter(|&r| r >= ORDER_GAIN);
        (advice_of(&adv), rest.unwrap_or(g), rest.is_some())
    } else {
        (advice_of(&best), 0.0, false)
    };
    Some(Found { valued: valued_of(&best), advice, gain, resting })
}

/// `engine::Unlucky`'s rolls, noting whether the scoring pass asked for any: until its first
/// roll a pass runs the same whatever the rolls give, so one that asked none scores the same with
/// every roll succeeding (`engine::Lucky`), and the order search scores it once. Every roll
/// counts as asked, a `pick` too (the engine's own `Asked` doesn't count `Pick::Average`, which
/// `Lucky` answers with `Pick::Best`); a new `Rolls` method is overridden here the same way.
struct FloorAsked(bool);

impl crate::engine::Rolls for FloorAsked {
    fn chance(&mut self, p: f64) -> bool {
        self.0 = true;
        crate::engine::Unlucky.chance(p)
    }
    fn range(&mut self, min: i64, max: i64) -> i64 {
        self.0 = true;
        crate::engine::Unlucky.range(min, max)
    }
    fn unit(&mut self) -> f64 {
        self.0 = true;
        crate::engine::Unlucky.unit()
    }
    fn pick(&mut self, n: usize, k: usize) -> crate::engine::Pick {
        self.0 = true;
        crate::engine::Unlucky.pick(n, k)
    }
}

/// `b`'s jokers as an analysis outside a blind values them (`order_search`'s `Found::valued`) on
/// a fresh round of `deck` (face up, in a fixed order, as `fresh_deck_of`), on the analysis's
/// deals (`Options::default`'s seed): for `whatif`
pub(crate) fn arranged_as_valued(b: Board, run: &RunState, deck: &[Card]) -> Board {
    let order = arranged_order_as_valued(&b, run, deck);
    in_order(b, &order)
}

/// The order `arranged_as_valued` puts `b`'s jokers in (indices into `b.jokers`); public for
/// `tests/blind_odds.rs`, which plays the rounds an analysis simulates
pub fn arranged_order_as_valued(b: &Board, run: &RunState, deck: &[Card]) -> Vec<usize> {
    let mut deck: Vec<Card> = deck.iter().map(|c| Card { face_down: false, debuff: false, ..*c }).collect();
    deck.sort_by_key(Card::order_key);
    match order_search(b, &deck, run, Options::default().seed, true, false) {
        Some(f) => f.valued,
        None => (0..b.jokers.len()).collect(),
    }
}

/// `b` with its jokers in `order` (indices into `b.jokers`)
fn in_order(mut b: Board, order: &[usize]) -> Board {
    let old = std::mem::take(&mut b.jokers);
    b.jokers = order.iter().map(|&i| old[i].clone()).collect();
    b
}

/// The order advice for your board: `order_search` on it (`order_advice`); none where the
/// analysis doesn't arrange your jokers (`Ctx::arrange`: Amber Acorn's blind, which turns them face
/// down and shuffles them, blind.lua `Blind:set_blind`, so no order can be named on them)
fn best_order(ctx: &Ctx) -> Option<OrderAdvice> {
    let jokers = &ctx.base.jokers;
    if jokers.len() < 2 || !ctx.arrange {
        return None;
    }
    Some(order_advice(order_search(&ctx.base, &ctx.fresh_deck, ctx.run, ctx.opts.seed, true, true).as_ref(), &names(ctx, jokers)))
}

/// The order advice from the order search's finding on your row (`names`: your jokers' names as
/// they sit): the order found where it gains at least `ORDER_GAIN`, else "keep the order"
fn order_advice(found: Option<&Found>, names: &[String]) -> OrderAdvice {
    match found {
        Some(f) if f.gain >= ORDER_GAIN => OrderAdvice { order: f.advice.iter().map(|&i| names[i].clone()).collect(), gain: f.gain, is_current: false, as_they_rest: f.resting },
        _ => OrderAdvice { order: names.to_vec(), gain: 0.0, is_current: true, as_they_rest: false },
    }
}

fn names(ctx: &Ctx, js: &[Joker]) -> Vec<String> {
    js.iter().map(|j| ctx.data.name(&j.key).to_string()).collect()
}

fn permute(v: &mut Vec<usize>, k: usize, out: &mut Vec<Vec<usize>>) {
    if k == v.len() {
        out.push(v.clone());
        return;
    }
    for i in k..v.len() {
        v.swap(k, i);
        permute(v, k + 1, out);
        v.swap(k, i);
    }
}

/// Boss effects (texts adapted from balatro-agent's `tools/balatro_state.py` BOSSES).
pub fn boss_effect(key: &str) -> Option<&'static str> {
    Some(match key {
        "bl_hook" => "Discards 2 random held cards after every hand played",
        "bl_ox" => "Playing your most played hand sets money to $0",
        "bl_house" => "First hand is drawn face down",
        "bl_wall" => "Extra large blind (4× base)",
        "bl_wheel" => "1 in 7 cards drawn face down",
        "bl_arm" => "Lowers the level of the hand you play by 1",
        "bl_club" => "All Clubs are debuffed",
        "bl_fish" => "Cards drawn face down after each hand",
        "bl_psychic" => "Must play exactly 5 cards",
        "bl_goad" => "All Spades are debuffed",
        "bl_water" => "Start with 0 discards",
        "bl_window" => "All Diamonds are debuffed",
        "bl_manacle" => "−1 hand size",
        "bl_eye" => "No repeat hand types this round",
        "bl_mouth" => "Only one hand type can be played this round",
        "bl_plant" => "All face cards are debuffed",
        "bl_serpent" => "After a play or discard, always draw exactly 3 cards",
        "bl_pillar" => "Cards played earlier this ante are debuffed",
        "bl_needle" => "Only 1 hand (blind is 1× base)",
        "bl_head" => "All Hearts are debuffed",
        "bl_tooth" => "Lose $1 per card played",
        "bl_flint" => "Base chips and mult are halved",
        "bl_mark" => "All face cards are drawn face down",
        "bl_final_acorn" => "Flips and shuffles all jokers",
        "bl_final_leaf" => "All cards debuffed until 1 joker is sold",
        "bl_final_vessel" => "Very large blind (6× base)",
        "bl_final_heart" => "One random joker disabled every hand",
        "bl_final_bell" => "Forces 1 card to always be selected",
        _ => return None,
    })
}

/// The planets the game can offer now, in a shop or a Celestial pack, and the hand each levels:
/// every Planet but a `softlock` one (Planet X, Ceres, Eris) before its hand was played
/// (common_events.lua `get_current_pool`)
fn offered_planets<'a>(data: &'a GameData, board: &Board) -> Vec<(&'a crate::data::Center, crate::engine::HandType)> {
    data.centers
        .iter()
        .filter(|c| c.set == "Planet")
        .filter_map(|c| {
            let h = crate::engine::HandType::from_name(c.config.get("hand_type")?.as_str()?)?;
            let softlock = c.config.get("softlock").and_then(|v| v.as_bool()).unwrap_or(false);
            (!softlock || board.levels[h as usize].played > 0).then_some((c, h))
        })
        .collect()
}

/// The share of the planets the game offers now (`offered_planets`) that levels `top`, your
/// main hand: what one planet drawn fresh (a pack's card, a shop's) gives it; 0 without a main
/// hand or while the game can't offer its planet yet (a secret hand not played). Not counted
/// (gap 10): the game also leaves out a planet that exists (held or for sale, unless you own
/// Showman: common_events.lua `get_current_pool`, `G.GAME.used_jokers`), so one held and kept
/// never comes, one used first can; and Telescope's first card
fn main_planet_share(data: &GameData, board: &Board, top: Option<crate::engine::HandType>) -> f64 {
    let offered = offered_planets(data, board);
    match top {
        Some(t) if offered.iter().any(|&(_, h)| h == t) => 1.0 / offered.len() as f64,
        _ => 0.0,
    }
}

/// Planets (bought, held or from Celestial packs), Buffoon packs and rerolls, all valued as
/// the win chance for `round` afterwards. Packs and rerolls are expected values: you take
/// the best thing offered, if it beats what you have and you can pay for it.
#[allow(clippy::too_many_arguments)]
fn shop_options(
    ctx: &Ctx,
    lr: &value::LongRun,
    run: &RunState,
    data: &GameData,
    pool: &[Candidate],
    base_odds: &[(f64, Stats)],
    round: usize,
    per_rarity: [usize; 4],
    joker_share: f64,
    shop_jokers: &[Candidate],
    offers: &[Offer],
    pairs: &Pairs,
    shop_holds: &[(String, HeldMoney)],
    first: bool,
    yours: &Yours,
    row_sale: Option<&RowCreateSale>,
) -> (Vec<ShopOption>, Vec<TarotValue>) {
    use crate::engine::HandType;
    let now = base_odds.get(round).map_or(0.0, |o| o.0);
    let Some(spec) = ctx.specs.get(round) else { return (vec![], vec![]) };
    let mut out = Vec::new();

    // Planets the game can offer now
    let planets: Vec<(&crate::data::Center, HandType)> = offered_planets(data, &ctx.base)
        .into_iter()
        // (a first ranking, `first`: the planets on offer, in the open pack or held; the others
        // are read by the packs and tarots it leaves for the full one)
        .filter(|(c, _)| !first || run.shop.iter().flat_map(|s| &s.other_cards).any(|o| o.key == c.key) || run.open_pack.iter().any(|o| o.key == c.key) || run.consumables.iter().any(|o| o.key == c.key))
        .collect();
    let planet_p: Vec<(f64, f64, Option<f64>, OptionRounds)> = par_map(&planets, |(_, h)| {
        let mut b = ctx.base.clone();
        let l = b.levels[*h as usize];
        b.levels[*h as usize] = l.with_level(l.level + 1);
        grow_constellation(&mut b);
        let (p, st) = ctx.odds_one(&b, spec, ctx.opts.sims);
        let next = ctx.specs.iter().find(|x| x.horizon).map(|h| ctx.odds_one(&b, h, (ctx.opts.sims / 2).max(60)).1);
        // (this ante's blinds before its hardest round, for the ranking's survival)
        let before = ctx.before_odds(&b, &[], &[], &[], ctx.opts.sims).into_iter().map(|(p, st)| (p, st.rounds)).collect();
        (p, st.mean / spec.start.target.max(1.0), next.as_ref().map(|n| n.mean), OptionRounds { now: st.rounds, next: next.and_then(|n| n.rounds), next_base: None, before, before_yours: false })
    });
    let next_base = ctx.specs.iter().find(|x| x.horizon).map(|h| ctx.odds_one(&ctx.base, h, (ctx.opts.sims / 2).max(60)).1);
    // (a planet's rounds: its board's, and yours at the next ante's boss on the same count)
    let planet_rounds: Vec<OptionRounds> = planet_p.iter().map(|x| OptionRounds { next_base: next_base.as_ref().and_then(|b| b.rounds.clone()), ..x.3.clone() }).collect();
    let next_base = next_base.map(|b| b.mean);
    let planet_next: Vec<Option<f64>> = planet_p.iter().map(|x| x.2.zip(next_base).map(|(a, b)| a / b.max(1e-9))).collect();
    let planet_reach: Vec<f64> = planet_p.iter().map(|x| x.1).collect();
    let planet_p: Vec<f64> = planet_p.iter().map(|x| x.0).collect();
    let next_of = |key: &str| planets.iter().position(|(c, _)| c.key == key).and_then(|i| planet_next[i]);
    let p_of = |key: &str| planets.iter().position(|(c, _)| c.key == key).map(|i| planet_p[i]);
    let reach_of = |key: &str| planets.iter().position(|(c, _)| c.key == key).map(|i| planet_reach[i]);
    let rounds_of = |key: &str| planets.iter().position(|(c, _)| c.key == key).map(|i| planet_rounds[i].clone());

    let shop_cards = run.shop.as_ref().map(|s| s.other_cards.clone()).unwrap_or_default();
    for c in shop_cards.iter().filter(|c| c.set == "Planet") {
        if let Some(p) = p_of(&c.key) {
            out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: c.name.clone(), kind: "planet".into(), cost: c.cost, money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: None, key: Some(c.key.clone()), desc: None, p_win: p, note: format!("levels up {}", data.center(&c.key).and_then(|x| x.config.get("hand_type")).and_then(|v| v.as_str()).unwrap_or("")) });
        }
    }
    for c in run.open_pack.iter().filter(|c| c.set == "Planet") {
        if let Some(p) = p_of(&c.key) {
            out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: format!("pick {}", c.name), kind: "planet".into(), cost: 0, p_win: p, note: format!("levels up {}", data.center(&c.key).and_then(|x| x.config.get("hand_type")).and_then(|v| v.as_str()).unwrap_or("")), money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: None, key: Some(c.key.clone()), desc: None });
        }
    }
    for c in run.consumables.iter().filter(|c| c.set == "Planet") {
        if let Some(p) = p_of(&c.key) {
            out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: format!("{} (you have it)", c.name), kind: "planet".into(), cost: 0, p_win: p, note: "use it before the blind".into(), money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: None, key: Some(c.key.clone()), desc: None });
        }
    }

    let mut rng = crate::engine::Rng::new(ctx.opts.seed ^ 0x5eed);
    let packs = run.shop.as_ref().map(|s| s.boosters.clone()).unwrap_or_default();
    for pk in &packs {
        let Some((extra, choose)) = pack_size(data, &pk.key) else { continue };
        let pick_note = if choose > 1 { " (you pick 2: your best 1, plus the other's sell value)" } else { "" };
        if pk.key.starts_with("p_celestial") && !planets.is_empty() {
            // Exact: average over every set of `extra` distinct planets of the best one in it.
            let n = planets.len();
            let k = extra.min(n);
            let (mut sum, mut count): (f64, f64) = (0.0, 0.0);
            let mut best_counts = vec![0usize; n];
            // (its chance at each of this ante's blinds before the hardest round: the planet each
            // set picks there, simulated, `planet_rounds`)
            let mut before_sum = vec![0.0f64; ctx.before.len()];
            let mut idx: Vec<usize> = (0..k).collect();
            loop {
                let bi = *idx.iter().max_by(|&&a, &&b| planet_p[a].total_cmp(&planet_p[b])).unwrap();
                sum += planet_p[bi].max(now);
                best_counts[bi] += 1;
                for (s, x) in before_sum.iter_mut().zip(&planet_rounds[bi].before) {
                    *s += x.0;
                }
                count += 1.0;
                // next combination
                let mut i = k;
                while i > 0 && idx[i - 1] == n - k + i - 1 {
                    i -= 1;
                }
                if i == 0 {
                    break;
                }
                idx[i - 1] += 1;
                for j in i..k {
                    idx[j] = idx[j - 1] + 1;
                }
            }
            let top = (0..n).max_by_key(|&i| best_counts[i]).unwrap_or(0);
            // (on the rounds of the planet it picks most often there: a stand-in for the mix,
            // dealt as every board's are)
            let before = before_sum.iter().enumerate().map(|(j, s)| (s / count.max(1.0), planet_rounds[top].before.get(j).and_then(|x| x.1.clone()))).collect();
            out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: OptionRounds { before, ..Default::default() }, noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None,
                money_after: 0.0,
                interest_now: 0,
                interest_after: 0,
                unaffordable: false,
                money_gain: 0.0,
                long_mult: None,
                key: Some(pk.key.clone()),
                desc: None,
                label: pk.name.clone(),
                kind: "pack".into(),
                cost: pk.cost,
                p_win: sum / count.max(1.0),
                note: format!("{extra} planets, best is usually {} ({:.0}% of packs){}", planets[top].0.name, best_counts[top] as f64 * 100.0 / count.max(1.0), if choose > 1 { " (you pick 2: both used)" } else { "" }),
            });
        } else if pk.key.starts_with("p_buffoon") {
            // Jokers picked from a pack are free: no budget limit on what's inside.
            let e = expected_best(ctx, pool, round, now, extra, 1.0, f64::INFINITY, per_rarity, &mut rng);
            out.push(ShopOption { then: None, board: BoardChange::buffoon_pick(run, pk.cost, choose), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: pk.name.clone(), kind: "pack".into(), cost: pk.cost, p_win: e, note: format!("{extra} jokers{pick_note}"), money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: None, key: Some(pk.key.clone()), desc: None });
        }
    }

    // Rerolls: each redraws the shop's card slots (not packs or vouchers).
    if let Some(shop) = &run.shop {
        let slots = run.shop_rates.slots.max(1) as usize;
        let mut spent = 0i64;
        // Only the next reroll: the advisor re-evaluates after each one anyway.
        for k in 1..=1usize {
            spent += shop.reroll_cost + k as i64 - 1;
            if spent as f64 > run.dollars {
                break;
            }
            let budget = run.dollars - spent as f64;
            let e = expected_best(ctx, pool, round, now, slots * k, joker_share, budget, per_rarity, &mut rng);
            out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None,
                money_after: 0.0,
                interest_now: 0,
                interest_after: 0,
                unaffordable: false,
                money_gain: 0.0,
                long_mult: None,
                key: None,
                desc: None,
                label: "reroll".to_string(),
                kind: "reroll".into(),
                cost: spent,
                p_win: e,
                note: format!("{} new cards; buy the best joker if it helps and fits the ${budget:.0} left", slots * k),
            });
        }
    }
    // Vouchers: the ones that change a round are re-simulated; economy ones get exact notes.
    if let Some(shop) = &run.shop {
        for v in shop.vouchers.iter().filter(|v| matches!(v.key.as_str(), "v_directors_cut" | "v_retcon")) {
            let mut o = boss_reroll_option(ctx, run, data, spec, now);
            // (it changes the boss alone: this ante's blinds before it are yours)
            o.rounds.before_yours = true;
            o.label = v.name.clone();
            o.key = Some(v.key.clone());
            o.cost = v.cost;
            let retcon = v.key == "v_retcon";
            o.note = format!("{}: {}", if retcon { "boss rerolls, $10 each" } else { "one boss reroll an ante, $10" }, o.note);
            o.desc = o.desc.map(|d| format!("{}: {d}", if retcon { "Reroll the boss for $10, as often as you like (one reroll a boss counted)" } else { "Reroll the boss once per ante for $10" }));
            out.push(o);
        }
        for v in shop.vouchers.iter().filter(|v| !matches!(v.key.as_str(), "v_directors_cut" | "v_retcon")) {
            // what it changes in a round (`plan::apply_voucher`): this round played with it, the
            // blind's own rules on top as it's set (`Board::at_blind_set`: The Needle's one hand,
            // The Water's no discards), simulated only when the round it's played with changes
            let mut after = run.clone();
            crate::plan::apply_voucher(&mut after, &v.key, data);
            let with_voucher = |spec: &Spec| {
                let mut sp = spec.clone();
                sp.start.hand_size += after.hand_size - run.hand_size;
                sp.start.hands += after.round_hands - run.round_hands;
                sp.start.discards += after.round_discards - run.round_discards;
                sp
            };
            // (whether it changes a round as that blind sets it)
            let changes = |spec: &Spec| {
                let sp = with_voucher(spec);
                sp.start.hand_size != spec.start.hand_size || sp.start.hands_on(&ctx.base) != spec.start.hands_on(&ctx.base)
            };
            let sp = with_voucher(spec);
            let sim = changes(spec);
            // (this ante's blinds before its hardest round, for the ranking's survival: played
            // with it where it changes any of them, so a hand more counts at the Big Blind before
            // The Needle; else yours)
            let sim_before = ctx.before.iter().any(|(b, _)| changes(b));
            let note: String = match v.key.as_str() {
                "v_grabber" | "v_nacho_tong" => "+1 hand every round".into(),
                "v_wasteful" | "v_recyclomancy" => "+1 discard every round".into(),
                "v_paint_brush" | "v_palette" => "+1 hand size".into(),
                "v_antimatter" => "+1 joker slot: add jokers instead of selling one".into(),
                "v_seed_money" => format!("interest cap ${} → $10 per round", run.interest_cap / 5),
                "v_money_tree" => format!("interest cap ${} → $20 per round", run.interest_cap / 5),
                "v_overstock_norm" | "v_overstock_plus" => format!("+1 shop card slot ({} → {} per shop and reroll)", run.shop_rates.slots, run.shop_rates.slots + 1),
                "v_reroll_surplus" | "v_reroll_glut" => "rerolls cost $2 less".into(),
                "v_clearance_sale" => "everything in the shop 25% off".into(),
                "v_liquidation" => "everything in the shop 50% off".into(),
                "v_hieroglyph" => "−1 ante, but −1 hand every round".into(),
                "v_petroglyph" => "−1 ante, but −1 discard every round".into(),
                "v_crystal_ball" => "+1 consumable slot".into(),
                "v_tarot_merchant" | "v_tarot_tycoon" => "more tarots in the shop, so fewer jokers per slot".into(),
                "v_planet_merchant" | "v_planet_tycoon" => "more planets in the shop, so fewer jokers per slot".into(),
                "v_observatory" => "planets you hold give ×1.5 mult for their hand".into(),
                "v_telescope" => "Celestial packs always contain your most played hand's planet".into(),
                _ => "not valued".into(),
            };
            let (p, now_rounds) = if sim { let (p, st) = ctx.odds_one(&ctx.base, &sp, ctx.opts.sims); (p, st.rounds) } else { (now, None) };
            let before = if sim_before { ctx.before.iter().map(|(b, _)| ctx.odds_one(&ctx.base, &with_voucher(b), ctx.opts.sims)).map(|(p, st)| (p, st.rounds)).collect() } else { vec![] };
            // (the next ante's boss played with it too, where it changes that round: on the
            // rounds and seed your board's is (`Ctx::odds`, `spec_rounds`), as a joker bought is,
            // so its own chance there, its scores against yours (the strength) and its rounds for
            // the noise; else yours, as before)
            let hz = ctx.specs.iter().position(|x| x.horizon).filter(|&h| changes(&ctx.specs[h]));
            let next = hz.map(|h| (h, sim::round_odds(&ctx.base, &with_voucher(&ctx.specs[h]).start, spec_rounds(&ctx.specs[h], ctx.opts.sims), ctx.opts.seed)));
            let next_strength = next.as_ref().and_then(|(h, (_, st))| base_odds.get(*h).map(|o| st.mean / o.1.mean.max(1e-9)));
            let next_p = next.as_ref().map(|(_, (p, _))| *p);
            let next_rounds = next.and_then(|(_, (_, st))| st.rounds);
            out.push(ShopOption { then: None, board: BoardChange::voucher(run, &after, Some(lr)), hold: None, offer: None, tied: false, rounds: OptionRounds { now: now_rounds, next: next_rounds, before, before_yours: !sim_before, ..Default::default() }, noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p, next_strength, flex: None, reach: None, label: v.name.clone(), kind: "voucher".into(), cost: v.cost, p_win: p, note, money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: None, key: Some(v.key.clone()), desc: None });
        }
    }
    // Tarots: applied to the deck the way a player sensibly would, then the round re-simulated.
    // (none in a first ranking: every tarot's value comes with the full one)
    let mut tarots = if first { vec![] } else { tarot_values(ctx, lr, run, data, spec, round, now, pool, per_rarity, &planet_p, yours, row_sale) };
    // The Fool makes a copy of the last tarot or planet used: worth what that one is worth.
    if let Some(last) = &run.last_tarot_planet {
        let copied = p_of(last)
            .map(|p| (p, 0.0, None))
            .or_else(|| tarots.iter().find(|t| &t.key == last).map(|t| (t.p_win, t.money_gain, Some(t.reach))));
        if let (Some((p, gain, reach)), Some(fool)) = (copied, tarots.iter_mut().find(|t| t.key == "c_fool")) {
            fool.p_win = p;
            fool.money_gain = gain;
            if let Some(r) = reach {
                fool.reach = r;
            }
            fool.simulated = true;
            // It needs a free consumable slot for the copy; using another card first changes the copy.
            let full = run.consumables.len() as i64 >= run.consumable_slots;
            let creates = matches!(crate::engine::consumable::row_effect(last), Some(crate::engine::consumable::RowEffect::Creates(_)));
            let sale_note = if creates && (run.jokers.len() as i64) >= run.joker_slots {
                match row_sale {
                    Some(rs) if rs.perished => format!("; to use it, sell {} first (perished: debuffed for good)", rs.name),
                    Some(rs) => format!("; to use it, sell {} first", rs.name),
                    None => "; needs a free joker slot, and no sale frees one".into(),
                }
            } else {
                String::new()
            };
            fool.note = format!(
                "makes {} (the last one used){}{sale_note}",
                data.name(last),
                if full { "; needs a free consumable slot, so sell one first (using one would change what it copies)" } else { "; use it before another tarot or planet, or it copies that one" }
            );
        }
    }
    let tarot_p = |key: &str| tarots.iter().find(|t| t.key == key);
    let tarot_sale = |key: &str| -> (Option<usize>, Option<String>, BoardChange) {
        use crate::engine::consumable::{RowEffect, as_used, row_effect};
        // Only consumables that directly create a joker (`Judgement`, `Wraith`, `The Soul`) need
        // a sale before being used; `The Fool` creates the consumable first, so its `sell_index`/
        // `sell_key` stay `None` while its `BoardChange` still reflects the eventual sale.
        let direct = matches!(row_effect(key), Some(RowEffect::Creates(_)));
        let sell = direct.then(|| row_sale.map(|rs| rs.index)).flatten();
        let sell_key = sell.and_then(|i| run.jokers.get(i)).map(|j| j.key.clone());
        let board_sell = matches!(row_effect(as_used(key, run.last_tarot_planet.as_deref())), Some(RowEffect::Creates(_)))
            .then(|| row_sale.map(|rs| rs.index))
            .flatten();
        let board = BoardChange::consumable_selling(run, &ctx.base, data, key, board_sell, Some(lr));
        (sell, sell_key, board)
    };
    let shop_cards = run.shop.as_ref().map(|s| s.other_cards.clone()).unwrap_or_default();
    for c in shop_cards.iter().filter(|c| c.set == "Tarot" || c.set == "Spectral") {
        if let Some(t) = tarot_p(&c.key) {
            // (a money card bought pays on the money its price leaves: card.lua
            // `Card:use_consumeable`, after `G.FUNCS.buy_from_shop` took the price)
            let pays = Pays::of(data, run, &c.key);
            let after_price = run.dollars - c.cost as f64;
            let (money_gain, note) = match pays {
                Some(p) if p.paid(after_price, 0.0) != t.money_gain => (p.paid(after_price, 0.0), p.note(after_price)),
                _ => (t.money_gain, t.note.clone()),
            };
            let (sell_index, sell_key, board) = tarot_sale(&c.key);
            // (Wraith takes what its price and the sale leave)
            let note = if c.key == "c_wraith" {
                let held = run.dollars + sell_index.map_or(0.0, |i| run.jokers[i].sell_value as f64);
                let left = held - c.cost as f64;
                // (one you can't pay for would leave no debt: no money left to take)
                note.replace(&wiped_note(held, sell_index.is_some()), &wiped_note(if held >= 0.0 { left.max(0.0) } else { left }, sell_index.is_some()))
            } else {
                note
            };
            let o = ShopOption { then: None, board, hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index, sell_key, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: c.name.clone(), kind: "tarot".into(), cost: c.cost, p_win: t.p_win, note, money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain, long_mult: None, key: Some(c.key.clone()), desc: None };
            // bought to hold in a slot, where it pays more at a shop ahead (`shop_hold_plans`)
            if let Some(h) = shop_holds.iter().find(|(name, _)| *name == c.name).map(|(_, h)| *h) {
                out.push(ShopOption { label: format!("{} · hold it", c.name), note: hold_note(run, &h), money_gain: 0.0, hold: Some(h), p_win: now, board: BoardChange::default(), sell_index: None, sell_key: None, ..o.clone() });
            }
            out.push(o);
        }
    }
    for c in run.open_pack.iter().filter(|c| c.set == "Tarot" || c.set == "Spectral") {
        if let Some(t) = tarot_p(&c.key) {
            let (sell_index, sell_key, board) = tarot_sale(&c.key);
            out.push(ShopOption { then: None, board, hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index, sell_key, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: format!("pick {}", c.name), kind: "tarot".into(), cost: 0, p_win: t.p_win, note: match ctx.specs.iter().find(|x| x.horizon) { Some(x) => format!("{} · {}", t.note, boss_score(&x.label, t.reach, t.reach_now)), None => t.note.clone() }, money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: t.money_gain, long_mult: None, key: Some(c.key.clone()), desc: None });
        }
    }
    // (one that goes on cards: used here where a hand is dealt, else said to wait for a blind; every
    // other one can be used here, `needs_hand`)
    let waits = |key: &str| !run.screen.deals_hand() && data.center(key).is_some_and(|c| crate::engine::consumable::needs_hand(key, &c.config));
    for c in run.consumables.iter().filter(|c| c.set == "Tarot" || c.set == "Spectral") {
        if let Some(t) = tarot_p(&c.key) {
            let (sell_index, sell_key, board) = tarot_sale(&c.key);
            out.push(ShopOption { then: None, board, hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index, sell_key, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None, label: format!("{} (you have it)", c.name), kind: "tarot".into(), cost: 0, p_win: t.p_win, note: if waits(&c.key) { format!("{} · {IN_A_BLIND}", t.note) } else { t.note.clone() }, money_after: 0.0, interest_now: 0, interest_after: 0, unaffordable: false, money_gain: t.money_gain, long_mult: None, key: Some(c.key.clone()), desc: None });
        }
    }
    for pk in run.shop.as_ref().map(|s| s.boosters.clone()).unwrap_or_default().iter().filter(|p| p.key.starts_with("p_spectral")) {
        let Some((extra, _)) = pack_size(data, &pk.key) else { continue };
        let spectrals: Vec<&TarotValue> = tarots.iter().filter(|t| t.in_pack_pool(data, true)).collect();
        let vals: Vec<f64> = spectrals.iter().map(|t| t.p_win.max(now)).collect();
        let (avg, top) = best_of_subsets(&vals, extra);
        out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None,
            label: pk.name.clone(),
            kind: "pack".into(),
            cost: pk.cost,
            p_win: avg,
            note: format!("{extra} spectral cards, best is usually {}", spectrals.get(top).map_or("?", |t| t.name.as_str())),
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: None,
            key: Some(pk.key.clone()),
            desc: None,
        });
    }
    for pk in run.shop.as_ref().map(|s| s.boosters.clone()).unwrap_or_default().iter().filter(|p| p.key.starts_with("p_arcana")) {
        let Some((extra, choose)) = pack_size(data, &pk.key) else { continue };
        let arcana: Vec<&TarotValue> = tarots.iter().filter(|t| !t.spectral).collect();
        let vals: Vec<f64> = arcana.iter().map(|t| t.p_win.max(now)).collect();
        let (avg, top) = best_of_subsets(&vals, extra);
        out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None,
            label: pk.name.clone(),
            kind: "pack".into(),
            cost: pk.cost,
            p_win: avg,
            note: format!("{extra} tarots, best is usually {}{}", arcana.get(top).map_or("?", |t| t.name.as_str()), if choose > 1 { " (you pick 2; counted as your best 1)" } else { "" }),
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: None,
            key: Some(pk.key.clone()),
            desc: None,
        });
    }
    // Standard packs: valued by the run with their best card in your deck, with the packs' long
    // values (`standard_long`); this ante's rounds played as yours (one card more in your deck:
    // heuristic, `STANDARD_NOTE`)
    for pk in run.shop.as_ref().map(|s| s.boosters.clone()).unwrap_or_default().iter().filter(|p| p.key.starts_with("p_standard")) {
        let Some((extra, choose)) = pack_size(data, &pk.key) else { continue };
        out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None, tied: false, rounds: OptionRounds { before_yours: true, ..Default::default() }, noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None, reach: None,
            label: pk.name.clone(),
            kind: "pack".into(),
            cost: pk.cost,
            p_win: now,
            note: format!("pick {choose} of {extra} playing cards{}", if choose > 1 { " (counted as your best 1)" } else { "" }),
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: None,
            key: Some(pk.key.clone()),
            desc: None,
        });
    }

    // Playing cards in an open Standard pack: the round re-simulated with the card in your deck.
    for c in run.open_pack.iter().filter(|_| !first) {
        let Some(card) = c.card else { continue };
        let with_card = |spec: &Spec| {
            let mut sp = fresh_round(spec, run, &ctx.fresh_deck);
            sp.start.deck.push(card);
            ctx.odds_one(&ctx.base, &sp, ctx.opts.sims)
        };
        let (p, st) = with_card(spec);
        // (this ante's blinds before its hardest round, for the ranking's survival)
        let before = ctx.before.iter().map(|(b, _)| with_card(b)).map(|(p, st)| (p, st.rounds)).collect();
        out.push(ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: OptionRounds { now: st.rounds, before, ..Default::default() }, noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None,
            label: format!("pick {}", card.label()),
            kind: "card".into(),
            cost: 0,
            p_win: p,
            note: "added to your deck".into(),
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: None,
            key: None,
            desc: None,
        });
    }
    // Jokers in the shop (and an open Buffoon pack) are options like any other.
    // (each the card on offer, `offers`: the joker, its price, rental and sale, in the same order)
    for (at, (c, offer)) in shop_jokers.iter().zip(offers).enumerate() {
        let (j, rental, sells) = (&offer.joker, &offer.rental, &offer.sells);
        // Slots are full: "sell X for it" (and where to put it)
        let action = match c.action.strip_prefix("replace ") {
            Some(rest) => match rest.split_once(", ") {
                Some((name, place)) => format!("sell {name} for it, {place}"),
                None => format!("sell {rest} for it"),
            },
            None => String::new(),
        };
        let later = c.reach.iter().zip(&c.reach_delta).zip(&ctx.specs).find(|(_, sp)| sp.horizon).map(|((r, d), sp)| {
            boss_score(&sp.label, *r, r - d)
        });
        let stickers = {
            let mut v = Vec::new();
            if let Some(n) = offer.perishable {
                v.push(format!("perishable: {n} rounds"));
                // (where the money and room would pair it: `pair_sims` leaves it out)
                if pairs.perishable.contains(&at) {
                    v.push("not modelled: bought with another joker on screen".into());
                }
            }
            if offer.rental {
                v.push("rental $3/round".into());
            }
            if offer.joker.eternal {
                v.push("eternal: can't sell".into());
            }
            Some(v.join(", ")).filter(|s| !s.is_empty())
        };
        let note = [stickers, Some(action).filter(|a| !a.is_empty()), c.note.clone(), later].into_iter().flatten().collect::<Vec<_>>().join(" · ");
        let from_pack = offer.from_pack;
        out.push(ShopOption { then: None, board: BoardChange::joker(run, &ctx.base, (j, *rental, *sells), c.sell_index, Some(lr)), hold: None, offer: Some(at), tied: false, rounds: OptionRounds { now: c.rounds.get(round).cloned().flatten(), next: ctx.specs.iter().position(|x| x.horizon).and_then(|h| c.rounds.get(h).cloned().flatten()), next_base: None, before: c.before.clone(), before_yours: false }, noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, survive: None, survive_next: None, flex: None, reach: c.reach.get(round).copied(),
            sell_index: c.sell_index,
            sell_key: c.sell_index.and_then(|i| run.jokers.get(i)).map(|j| j.key.clone()),
            label: {
                let ed = c.edition.map_or(String::new(), |e| format!(" ({e:?})"));
                if from_pack { format!("pick {}{ed}", c.name) } else { format!("{}{ed}", c.name) }
            },
            kind: "joker".into(),
            cost: c.cost,
            p_win: c.p_win.get(round).copied().unwrap_or(now),
            note,
            money_after: 0.0,
            interest_now: 0,
            interest_after: 0,
            unaffordable: false,
            money_gain: 0.0,
            long_mult: c.long_mult,
            key: Some(c.key.clone()),
            desc: c.desc.clone(),
            next_p: ctx.specs.iter().position(|x| x.horizon).and_then(|h| c.p_win.get(h).copied()),
            next_strength: ctx.specs.iter().position(|x| x.horizon).and_then(|h| {
                let base = base_odds.get(h).map(|o| o.1.mean / ctx.specs[h].start.target.max(1.0))?;
                c.reach.get(h).map(|r| r / base.max(1e-9))
            }),
        });
    }
    out.extend(pair_options(ctx, lr, run, data, base_odds, round, shop_jokers, offers, pairs));
    let base_reach = base_odds.get(round).map_or(0.0, |o| o.1.mean / spec.start.target.max(1.0));
    let reachable = sim::hand_reachability(&ctx.base, &ctx.fresh_deck, run.hand_size.max(1) as usize, 400, ctx.opts.seed);
    // Packs: the best of what they hold, at the next ante too
    let tarot_next = |spectral: bool| -> Vec<f64> {
        tarots.iter().filter(|t| t.in_pack_pool(data, spectral) && t.reach_now > 0.0).map(|t| (t.reach / t.reach_now).max(1.0)).collect()
    };
    for o in out.iter_mut().filter(|o| o.kind == "pack") {
        let Some((k, choose)) = o.key.as_deref().and_then(|k| pack_size(data, k)) else { continue };
        let vals: Vec<f64> = if o.label.contains("Celestial") {
            planet_next.iter().map(|v| v.unwrap_or(1.0).max(1.0)).collect()
        } else if o.label.contains("Arcana") {
            tarot_next(false)
        } else if o.label.contains("Spectral") {
            tarot_next(true)
        } else {
            continue;
        };
        if vals.is_empty() {
            continue;
        }
        let mut v = best_of_subsets(&vals, k).0;
        if choose > 1 {
            v *= vals.iter().sum::<f64>() / vals.len() as f64;
        }
        o.next_strength = Some(v);
    }
    for o in &mut out {
        if o.kind == "tarot"
            && let Some(t) = o.key.as_ref().and_then(|k| tarots.iter().find(|t| &t.key == k))
            && t.reach_now > 0.0
        {
            o.next_strength = Some(t.reach / t.reach_now);
        }
        if o.kind == "tarot" && o.key.as_deref() == Some("c_emperor") {
            let made = match emperor_makes(run, o.label.ends_with("(you have it)")) {
                0 => "creates no tarot: no free consumable slot",
                1 => "creates 1 random tarot",
                _ => EMPEROR_NOTE,
            };
            o.note = o.note.replace(EMPEROR_NOTE, made);
        }
        if o.kind == "planet" {
            o.rounds = o.key.as_deref().and_then(rounds_of).unwrap_or_default();
            o.reach = o.key.as_deref().and_then(reach_of);
            o.next_strength = o.key.as_deref().and_then(next_of);
            let hand = o.key.as_ref().and_then(|k| data.center(k)).and_then(|c| c.config.get("hand_type")).and_then(|v| v.as_str()).and_then(HandType::from_name);
            o.flex = hand.map(|h| reachable[h as usize]);
        }
        // (a pair's money is checked step by step where it's made, its sales counted: `pair_options`)
        // The joker sold first for a joker-creating tarot on a full row pays its sell value;
        // Wraith leaves $0 whatever you held, its price, the sale and a debt included (card.lua
        // `Card:use_consumeable`: `ease_dollars(-G.GAME.dollars)`)
        let sale_back = o.committed_sale(run).map_or(0.0, |i| run.jokers[i].sell_value as f64);
        o.unaffordable = o.then.is_none() && o.cost as f64 > run.dollars;
        o.money_after = if o.wipes_money() { 0.0 } else { run.dollars - o.cost as f64 + o.money_gain + sale_back };
        o.interest_now = run.interest(run.dollars, run.interest_amount, run.interest_cap);
        // (a voucher's on the cap it leaves: Seed Money's, Money Tree's, `plan::apply_voucher`)
        let after = o.key.as_deref().filter(|_| o.kind == "voucher").map(|k| {
            let mut a = run.clone();
            crate::plan::apply_voucher(&mut a, k, data);
            a
        });
        o.interest_after = interest_at(o.money_after, after.as_ref().unwrap_or(run), o.board.interest);
    }
    // (no skip among them: the open pack's is added with the other ways of keeping your money)
    rank_options(&mut out, base_reach, now_rounds(ctx), next_rounds(ctx));
    (out, tarots)
}

/// Glass breaks 1 in 4 times it scores, and a card scores about every other round (1.5
/// times an ante). What it's worth is the share of the antes left that it's expected to
/// last, since it does its work on the way to Ante 8, not only at the end:
/// the average of 0.75^(1.5 t) over t in [0, antes left].
fn glass_presence(antes_left: f64) -> f64 {
    let q: f64 = 0.75f64.powf(1.5);
    if antes_left <= 0.0 {
        return 1.0;
    }
    (1.0 - q.powf(antes_left)) / (antes_left * (1.0 / q).ln())
}

/// Like `long_draw`, for the share of this round's target reached: the best joker seen,
/// never below what you reach now.
/// `budget`: only jokers you could pay for count (a pack's are free: pass infinity).
fn reach_draw(pool: &[Candidate], round: usize, now: f64, cards: usize, joker_share: f64, budget: f64, rng: &mut crate::engine::Rng) -> f64 {
    use crate::engine::Rolls;
    let by_rarity: [Vec<f64>; 4] = [0u8, 1, 2, 3].map(|r| {
        pool.iter().filter(|c| c.rarity_n == r).map(|c| if c.cost as f64 <= budget { c.reach.get(round).copied().unwrap_or(now) } else { now }).collect()
    });
    let trials = 2000;
    let mut total = 0.0;
    for _ in 0..trials {
        let mut best = now;
        for _ in 0..cards {
            if !rng.chance(joker_share) {
                continue;
            }
            let roll = rng.unit();
            let list = &by_rarity[if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 }];
            if !list.is_empty() {
                best = best.max(list[rng.below(list.len())]);
            }
        }
        total += best;
    }
    total / trials as f64
}

/// What a voucher adds to your run by Ante 8, from the run before and after it (`plan::apply_voucher`),
/// its price paid once: the changes the projection reads (consumable slots; hand size, hands
/// and discards a round); `None` when it changes none of them. Where a voucher's run change is
/// meant to become a `Gain`; the economy, Hone / Glow Up and Planet Merchant vouchers are still
/// valued by their own blocks in `analyze`, and joker slots aren't read yet (known gap 12).
fn voucher_gain(before: &RunState, after: &RunState, cost: i64) -> Option<Gain> {
    let g = Gain {
        money: -(cost as f64),
        consumable_slots: after.consumable_slots - before.consumable_slots,
        hand_size: after.hand_size - before.hand_size,
        hands: after.round_hands - before.round_hands,
        discards: after.round_discards - before.round_discards,
        ..Default::default()
    };
    (g.consumable_slots != 0 || g.round() != (0, 0, 0)).then_some(g)
}

/// A run's round as it's played now: (hand size, hands, discards), a blind with no boss rule
/// set on it (`RunState::round_at_blind_set`)
fn round_now(run: &RunState) -> (i64, i64, i64) {
    run.round_at_blind_set(Default::default())
}

/// The chance a Blue Seal card is drawn at some point in a round (then you keep it to the
/// end): the cards you see, your hand plus about 3 per hand and discard, over the deck.
/// `round`: hand size, hands, discards (`round_now`, or the projection's: `LongRun::round`).
fn seal_round_chance(round: (i64, i64, i64), deck_len: usize) -> f64 {
    let (hand_size, hands, discards) = round;
    let seen = hand_size as f64 + 3.0 * (hands + discards) as f64;
    (seen / deck_len.max(1) as f64).min(1.0)
}

/// The planets `n` Blue Seal cards in a deck of `deck_len` make in a round: each drawn with
/// `seal_round_chance` (taken as independent) and held for its planet, at most `slots` of them
/// (card.lua `Card:get_end_of_round_effect`: a Blue Seal makes its planet only while there's
/// room among the consumables): the expected min(drawn, slots).
fn seal_planets_a_round(round: (i64, i64, i64), n: usize, deck_len: usize, slots: usize) -> f64 {
    let c = seal_round_chance(round, deck_len);
    if c >= 1.0 {
        return n.min(slots) as f64;
    }
    // P(k drawn), binomial, k = 0..=n
    let mut p = (1.0 - c).powi(n as i32);
    let mut e = 0.0;
    for k in 0..=n {
        e += k.min(slots) as f64 * p;
        p *= (n - k) as f64 / (k + 1) as f64 * c / (1.0 - c);
    }
    e
}

/// Known orderings checked against the run, each with what it gains. Not a search over
/// sequences: a short list of plays where doing one thing first is plainly better.
fn order_tips(run: &RunState, data: &GameData, tarots: &[TarotValue]) -> Vec<String> {
    let mut tips = Vec::new();
    let held = |k: &str| run.consumables.iter().any(|c| c.key == k);
    let offered = |k: &str| {
        run.open_pack.iter().any(|c| c.key == k)
            || run.shop.as_ref().is_some_and(|s| s.other_cards.iter().chain(&s.vouchers).chain(&s.boosters).any(|c| c.key == k))
    };
    let have = |k: &str| held(k) || offered(k);
    let name = |k: &str| data.name(k).to_string();
    // Temperance pays your jokers' sell value: buy a cheap joker first, use it, sell it back.
    // Only a buy the game takes: in the shop with no pack open, a slot free or a Negative
    // joker's own (button_callbacks.lua `G.FUNCS.check_for_buy_space`), money for it and for a
    // Temperance still in the shop (one held costs nothing more), and a joker that sells back
    // (an eternal one doesn't). Its pay past its cap is no gain (`Pays::SellValues`, card.lua
    // `Card:use_consumeable`). On a full row it says nothing: a sale to make room would cost
    // that joker, which this tip doesn't weigh.
    if have("c_temperance")
        && run.screen == crate::save::Screen::Shop
        && run.open_pack.is_empty()
        && let Some(shop) = &run.shop
        && let Some(pays) = value::Pays::of(data, run, "c_temperance")
    {
        let temperance_price = if held("c_temperance") {
            0
        } else {
            shop.other_cards.iter().filter(|c| c.key == "c_temperance").map(|c| c.cost).min().unwrap_or(0)
        };
        let free_slot = (run.jokers.len() as i64) < run.joker_slots;
        for j in &shop.jokers {
            let room = free_slot || j.edition == Some(Edition::Negative);
            if j.eternal {
                continue;
            }
            let more_paid = pays.paid(0.0, j.sell_value as f64) - pays.paid(0.0, 0.0);
            let gain = (more_paid + j.sell_value as f64 - j.cost as f64).round() as i64;
            if gain > 0 && room && (j.cost + temperance_price) as f64 <= run.dollars {
                tips.push(format!("Buy {} (${}) before using Temperance, then sell it back: +${gain}", j.name, j.cost));
            }
        }
    }
    // Hone doubles editions on every joker created after it, packs and rerolls included
    if offered("v_hone") && run.shop.as_ref().is_some_and(|s| !s.boosters.is_empty()) {
        tips.push("Buy Hone before opening packs or rerolling: their jokers get the doubled edition chance".into());
    }
    // Immolate before The Hermit: the $20 comes first, then gets doubled
    if held("c_immolate") && have("c_hermit") {
        let before = run.dollars.clamp(0.0, 20.0);
        let after = (run.dollars + 20.0).clamp(0.0, 20.0);
        if after > before {
            tips.push(format!("Use Immolate before The Hermit: +${:.0} more from The Hermit", after - before));
        }
    }
    // The Fool copies the last tarot used: use your best one first
    if have("c_fool") {
        let value = |k: &str| tarots.iter().find(|t| t.key == k).and_then(|t| t.long_mult).unwrap_or(1.0);
        let last = run.last_tarot_planet.as_deref().map_or(1.0, value);
        if let Some(best) = run.consumables.iter().filter(|c| c.key != "c_fool" && c.set == "Tarot").max_by(|a, b| value(&a.key).total_cmp(&value(&b.key)))
            && value(&best.key) > last + 0.02
        {
            tips.push(format!("Use {} before The Fool, so The Fool makes another one (×{:.2} instead of ×{:.2} for {})", best.name, value(&best.key), last,
                run.last_tarot_planet.as_deref().map_or("nothing".to_string(), name)));
        }
    }
    // A voucher stays in the shop all ante: when a shop before the boss is still to come,
    // its money can work for you there first
    if let Some(shop) = &run.shop {
        let shops_left_before_boss = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming")).count();
        if shops_left_before_boss > 0 {
            for v in &shop.vouchers {
                tips.push(format!("{} stays in the shop all ante: you can buy it in the last shop before the boss and keep the ${} for this shop's other buys or rerolls", v.name, v.cost));
            }
        }
    }
    // Ankh copies a random joker (Hex keeps one): sell the ones you don't want first
    for (k, what) in [("c_ankh", "copies a random joker and destroys the rest"), ("c_hex", "puts Polychrome on a random joker and destroys the rest")] {
        if held(k) {
            tips.push(format!("Before {}: it {what} (eternal ones stay), so sell the jokers you don't want it to pick first", name(k)));
        }
    }
    if held("c_wheel_of_fortune") && held("c_ankh") {
        tips.push("Use The Wheel of Fortune before Ankh: an edition it gives is kept on Ankh's copy".into());
    }
    tips
}

/// Using a planet grows Constellation by ×0.1 (card.lua: Constellation, using_consumeable).
fn grow_constellation(b: &mut Board) {
    for j in b.jokers.iter_mut().filter(|j| j.key == "j_constellation") {
        j.x_mult += 0.1;
    }
}

/// Average over random draws of the best By Ante 8 value among `cards` shop cards (each a
/// joker with chance `joker_share`, rarity 70/25/5), never below `floor`: ×1.00 (a bad one
/// is sold), or skipping the pack when that's worth more.
fn long_draw(pool: &[Candidate], cards: usize, joker_share: f64, floor: f64, rng: &mut crate::engine::Rng) -> f64 {
    use crate::engine::Rolls;
    let by_rarity: [Vec<f64>; 4] = [0u8, 1, 2, 3].map(|r| pool.iter().filter(|c| c.rarity_n == r).map(|c| c.long_mult.unwrap_or(1.0)).collect());
    let trials = 2000;
    let mut total = 0.0;
    for _ in 0..trials {
        let mut best: f64 = floor;
        for _ in 0..cards {
            if !rng.chance(joker_share) {
                continue;
            }
            let roll = rng.unit();
            let list = &by_rarity[if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 }];
            if !list.is_empty() {
                best = best.max(list[rng.below(list.len())]);
            }
        }
        total += best;
    }
    total / trials as f64
}

/// The blind whose skip-or-play is valued here: a blind select's Small or Big still to select;
/// in the shop (no pack open), the next one still to come, whose tag is known from the ante's
/// start. Read by the verdict and by a blind select's answer so far, which names it as not
/// valued until then
fn skip_blind_at(views: &[BlindView], run: &RunState) -> Option<usize> {
    let in_shop = run.screen == crate::save::Screen::Shop && run.open_pack.is_empty();
    views.iter().position(|b| b.slot != "Boss" && (b.state == "Select" || (in_shop && b.state == "Upcoming")))
}

/// The boss reroll valued here (`BossReroll`): at a blind select, this ante's boss with its
/// chance made, a reroll you can use on it and its cost, and bosses to reroll into. Read by the
/// verdict and by a blind select's answer so far, as `skip_blind_at` is
fn boss_reroll_at<'a>(ctx: &'a Ctx, run: &RunState, views: &[BlindView], key_round: usize) -> Option<(usize, &'a Spec)> {
    let bi = views.iter().position(|b| b.slot == "Boss" && b.p_win.is_some())?;
    let spec = ctx.specs.get(key_round)?;
    (run.screen == crate::save::Screen::BlindSelect && reroll_usable(run, None, true) && run.dollars >= BOSS_REROLL_COST && ctx.rerolls_into_any(spec)).then_some((bi, spec))
}

/// The bosses the game can draw at `ante` (common_events.lua `get_new_boss`): those allowed
/// there (a boss's `boss.min` at most the ante, Ante 0 counted as 1; the showdown bosses only at
/// a multiple of the win ante from Ante 2, and then only they), the run's banned keys out, and of
/// the rest only those drawn least so far (`bosses_used`), each as likely
/// (`pseudorandom_element`). The next ante's (`next_boss_pool`) and a reroll's this ante
/// (`Ctx::reroll_into`: the boss shown is counted in `bosses_used` since it was drawn, so it's
/// left out while another is drawn less, and in again once none is, as the game has it).
fn boss_pool<'a>(run: &RunState, data: &'a GameData, ante: i64) -> Vec<&'a crate::data::Blind> {
    let win = run.win_ante.max(1);
    let showdown = ante >= 2 && ante % win == 0;
    let used = |k: &str| run.bosses_used.iter().find(|(x, _)| x == k).map_or(0, |x| x.1);
    let eligible: Vec<&crate::data::Blind> = data
        .blinds
        .iter()
        .filter(|b| !run.banned_keys.contains(&b.key))
        .filter(|b| {
            let sd = b.boss.get("showdown").and_then(|v| v.as_bool()).unwrap_or(false);
            let min = b.boss.get("min").and_then(|v| v.as_i64());
            min.is_some() && if showdown { sd } else { !sd && min.unwrap_or(99) <= ante.max(1) }
        })
        .collect();
    let least = eligible.iter().map(|b| used(&b.key)).min().unwrap_or(0);
    eligible.into_iter().filter(|b| used(&b.key) == least).collect()
}

/// A boss a reroll can draw (`Ctx::reroll_into`): your board's chance against it, and its fit
/// as `Scores::from_odds` reads it
type RerollInto = (f64, (f64, f64));

/// What a boss reroll costs (button_callbacks.lua `G.FUNCS.reroll_boss`, `ease_dollars(-10)`;
/// a Boss Tag's is free and uses Director's Cut's for the ante, `boss_rerolled`)
const BOSS_REROLL_COST: f64 = 10.0;

/// Whether a boss reroll can be used on this ante's boss (`this_ante`) or the next ante's, with
/// the vouchers you hold and `buying` (the one an option buys): Retcon always, Director's Cut
/// once an ante, not when this ante's boss was rerolled (button_callbacks.lua
/// `G.FUNCS.reroll_boss_button`; its $10 is the money's walk's, `Scores::with_reroll`)
fn reroll_usable(run: &RunState, buying: Option<&str>, this_ante: bool) -> bool {
    let has = |k: &str| buying == Some(k) || run.vouchers.iter().any(|v| v == k);
    has("v_retcon") || has("v_directors_cut") && !(this_ante && run.boss_rerolled)
}

/// The voucher a shop option buys, if it's one
fn buying(o: &ShopOption) -> Option<&str> {
    o.key.as_deref().filter(|_| o.kind == "voucher")
}

/// Your board's rounds against each boss the next ante can be (`Ctx::next_bosses`), as a
/// share of that round's own: 1 in 3 (a budget: the change that brought the pool in costs the
/// timing set +6% in a blind's quick pass and −4% in a shop with it, on a busy PC, 2026-11-22)
const NEXT_BOSS_SHARE: usize = 3;

/// The next ante's boss as the game will draw it (`boss_pool` at the next ante, each with its
/// target: its `mult` times the ante's base), for a simulated round to meet one at random
/// (`RoundStart::pool`); none at the win ante unless its boss is beaten (it ends the run, gap 13),
/// or with nothing to draw
pub fn next_boss_pool(run: &RunState, data: &GameData) -> Option<std::sync::Arc<[(String, f64)]>> {
    let ante = run.ante + 1;
    // (at the win ante unless its boss is beaten: the game moves on to the ante after it as the
    // boss's round ends, state_events.lua `end_round`, so a save there reads the next ante)
    if run.ante == run.win_ante && !run.blinds.iter().any(|b| b.slot == "Boss" && b.state == "Defeated") {
        return None;
    }
    let base = crate::save::blind_amount(ante, run.blind_scaling) * run.ante_scaling;
    let pool: Vec<(String, f64)> = boss_pool(run, data, ante).iter().map(|b| (b.key.clone(), base * b.mult)).collect();
    (!pool.is_empty()).then(|| pool.into())
}

/// The next ante's reach in an option's note: a share of that boss's score, not a win chance
fn boss_score(ante: &str, with: f64, now: f64) -> String {
    format!("scores {:.0}% of {ante}'s boss (now {:.0}%)", with * 100.0, now * 100.0)
}

/// Director's Cut / Retcon on offer: an option on your board, its price paid, whose walks
/// through the shops ahead use the reroll on this ante's boss (its blind select still to come,
/// not rerolled this ante) and on the next ante's, where the money left pays the reroll's $10
/// (`Scores::with_reroll`, `money_value_walks`); its note says whether to reroll this ante's boss,
/// its `desc` what a reroll does on your board as it is, over the bosses the game could draw instead (`get_new_boss` in
/// common_events.lua: allowed at this ante, showdown ones only on the final ante, banned ones
/// out, least drawn first; `Ctx::reroll_into`)
fn boss_reroll_option(ctx: &Ctx, run: &RunState, data: &GameData, spec: &Spec, now: f64) -> ShopOption {
    let mut o = ShopOption { then: None, board: Default::default(), hold: None, offer: None,
        tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
        reach: None,
        label: String::new(),
        kind: "voucher".into(),
        cost: 0,
        p_win: now,
        note: String::new(),
        money_after: 0.0,
        interest_now: 0,
        interest_after: 0,
        unaffordable: false,
        money_gain: 0.0,
        long_mult: None,
        key: None,
        desc: None,
    };
    let next = if ctx.specs.iter().any(|s| s.horizon && s.start.pool.is_some()) { "; the next ante's boss too, where your board does worse against it than against the others" } else { "" };
    let counted = format!(" (in the ranking: used at the boss's blind select where the money left after the shops pays it{next})");
    let Some(cur) = data.blinds.iter().find(|b| b.key == spec.blind_key && !b.boss.is_null()).filter(|_| !spec.in_progress()) else {
        o.note = "for later antes".into();
        o.desc = Some(format!("no boss left this ante to reroll{counted}"));
        return o;
    };
    let eligible: Vec<&crate::data::Blind> = boss_pool(run, data, run.ante);
    let into = ctx.reroll_into(spec);
    if eligible.is_empty() || into.is_empty() {
        o.note = format!("would keep {}", cur.name);
        o.desc = Some(format!("no other boss to reroll {} into{counted}", cur.name));
        return o;
    }
    let avg = into.iter().map(|x| x.0).sum::<f64>() / into.len() as f64;
    let rough = eligible.iter().filter(|b| unmodelled_boss(&b.key).is_some()).count();
    let rough_note = if rough > 0 { format!("; {rough} of them have effects that aren't simulated, so the reroll may look better than it is") } else { String::new() };
    // the bosses among them whose rounds deal cards face down: the analysis' note on them
    let turned = eligible.iter().filter(|b| crate::engine::score::turns_cards_down(&b.key)).count();
    let rough_note = if turned > 0 { format!("{rough_note}; {turned} of them deal cards face down, decided over 4 draws of them (heuristic)") } else { rough_note };
    let verb = if avg > now { "worth using on" } else { "keep" };
    let unseen = if rough > 0 { format!(" · {rough} boss{} partly modelled", if rough > 1 { "es" } else { "" }) } else { String::new() };
    // (as the boss's row at a blind select: within 3% is no verdict, `BossReroll`)
    let close = (avg - now).abs() <= 0.03 * avg.max(now);
    o.note = format!("{} {}{unseen}", if close { "a close call on" } else if avg > now { "would reroll" } else { "would keep" }, cur.name);
    o.desc = Some(format!("{verb} {} now ({:.0}% → {:.0}% on average over {} bosses it could become{rough_note}){counted}", cur.name, now * 100.0, avg * 100.0, eligible.len()));
    o
}

/// What no simulated round shows of a shop option's rank, as a share of the higher of two
/// ranks: two options this far apart on the same rounds and shops are just told apart
/// (`clearly_better`, which takes half of it as a standard error). The old tie band's width,
/// not sized to what it stands for, which is of two kinds (the register's "Shop ranking", gap
/// 7). Luck the ranking's error doesn't read: the long run's own rounds (by seed 0.3% of the
/// rank at the median, 1.1% at the 75th percentile, 2.4% at the 90th: 243 jokers, planets,
/// cards and sales in 54 shops on 3 seeds at 4910659, so the margin covers the first two, not
/// the tail), a pack's or a reroll's cards not seen yet. And worth left out, which no number of
/// rounds would show: a tarot's or a voucher's estimate, an effect not modelled, what the long
/// run leaves out of a joker's worth later (gaps 33 and 36 (a)), which a sale gives up for good
const SHOP_TIE: f64 = 0.03;

/// The standard errors a shop option must be ahead by (`clearly_better`), as `compare.rs`
/// asks of Best play's moves
const SHOP_ERRORS: f64 = 2.0;

/// Your board's chance at this ante's hardest round from which an option not simulated before
/// it (a pack, a tarot) is read at the blinds before it from its chance there; below it, from
/// its strength at the next ante's boss. Measured (2026-11-17, seed 42, the 20 of gap 7's 55
/// shops with a blind before the boss under 97%) on the 60 jokers' and planets' chances at those
/// blinds, which are simulated: read from the chance at the hardest round, off by 0.025 on
/// average where that round is 10% or more but 0.090 below it (up to 0.77 at none, a step in its
/// tail); from the next ante's strength 0.048 where it's 10% or more, 0.036 below; so the two
/// joined at any cut from 5% to 50% are off by 0.031-0.032 (the reach at the hardest round,
/// which only a Buffoon Pack and Judgement have of the packs and tarots, 0.030; your board's own
/// chance 0.099)
const BEFORE_READ_FLOOR: f64 = 0.1;

/// The shop ranking's noise, for whatever acts on it (the bot): an option is above another by
/// a finding when it's ahead by more than `standard_errors` of their difference, `tie` counted
/// in as the margin for what no round shows (`clearly_better`). What tells an option from
/// keeping your money is each option's `beats_keep`.
#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
pub struct ShopTie {
    pub tie: f64,
    pub standard_errors: f64,
}

fn shop_tie() -> ShopTie {
    ShopTie { tie: SHOP_TIE, standard_errors: SHOP_ERRORS }
}

/// Whether shop option `a`'s rank is above `b`'s by a finding: by more than two standard
/// errors (`SHOP_ERRORS`) of their difference. The error: what luck may have put `a` above
/// `b` by on the simulated rounds and shops both rest on, paired (`compare::over`), together
/// with what no round shows (an error of its own beside the rounds', so the two add in
/// squares: half of `SHOP_TIE` of the higher rank as its standard error). With nothing in the
/// rounds between them (a sale that is money alone on your board's rounds) the margin alone is
/// the test, as the old band was.
fn clearly_better(a: &ShopOption, b: &ShopOption) -> bool {
    let (x, y) = (a.rank.unwrap_or(0.0), b.rank.unwrap_or(0.0));
    let unseen = SHOP_TIE * x.max(y) / SHOP_ERRORS;
    x - y > SHOP_ERRORS * compare::over(&a.noise, x, &b.noise, y).hypot(unseen)
}

/// Ranked by the chance to get through this ante, times the chance against the next ante's
/// boss (both with the shops before them), times the long-run value (the average of how
/// much stronger it makes you at the next ante and By Ante 8):
/// the long run only counts if you survive to it, so when a round is at risk the win
/// chance dominates, and when it's safe the long run does. The order is anchored on the status
/// quo (leaving the shop, skipping an open pack, holding a card beside one), as a race is (D8): first the options found
/// better than it (`clearly_better`), then it with what it isn't clearly better than, then the
/// rest, so nothing is listed above it that isn't found better or tied with it. Within each,
/// options that can't be told apart are a tie (the best by value and every option not clearly
/// worse than it, then the best of the rest and so on), ordered by value (two planets by the
/// hand easier to make first), then the score reached this round. In its own tie the status
/// quo goes where what it keeps puts it (D8: a choice that can't be told from it is made only
/// when not making it keeps nothing for later): leaving first, and holding; skipping a pack above a
/// pick that leaves less money (it keeps the money that spends), and below the pack's picks
/// worth more by value (it keeps nothing against them: the best estimate leads, as a race's
/// leader does). What isn't a pick isn't ranked against them: `rank_on_screen`. A chance this ante or at the next ante's
/// boss that can't be told from none counts as that much for every option, so a round lost
/// whatever you pick still ranks them by what they leave you: the money they spend counts as in
/// any shop (the score reached is the last tie-break, as everywhere).
fn rank_options(out: &mut [ShopOption], base_reach: f64, now_rounds: usize, next_rounds: usize) {
    // A chance under 3 wins in its rounds (`now_rounds` this ante, `next_rounds` at the next
    // ante's boss) can't be told from none (`three_wins`), so every option counts at least that:
    // a round that's hopeless whatever you pick is the same factor for all and drops out of the
    // ranking (what each option leaves you still counts: its money, the long run, the next
    // ante's strength), and a lucky round or two doesn't zero the rest
    let (now_floor, next_floor) = (three_wins(now_rounds), three_wins(next_rounds));
    // The long run as the average (geometric) of the next ante and Ante 8: a card bought now
    // helps in every blind from here, money only once it's spent on something.
    for o in out.iter_mut() {
        o.rank = Some(option_value(o, now_floor, next_floor));
    }
    let value = |o: &ShopOption| o.rank.unwrap_or(0.0);
    // The status quo every option is told from: leaving the shop, skipping the open pack, or
    // holding the cards you hold
    // Each option against keeping your money: the gap, its error, and whether it's a finding
    let k = out.iter().position(is_status_quo);
    if let Some(k) = k {
        let kept = out[k].clone();
        for (_, o) in out.iter_mut().enumerate().filter(|(i, _)| *i != k) {
            let (x, y) = (value(o), value(&kept));
            o.vs_keep = Some(VsKeep { gap: x - y, error_down: compare::over(&o.noise, x, &kept.noise, y), error_up: compare::over(&kept.noise, y, &o.noise, x) });
            o.beats_keep = Some(clearly_better(o, &kept));
        }
    }
    // The ties among `members`: the best by value and every option not clearly worse than it,
    // then the best of the rest and those not clearly worse than that one, and so on (equal
    // values by label, so the order options are listed in changes nothing)
    // (from tie `t` on; the next tie's number)
    let mut tiers = vec![0usize; out.len()];
    let tie_up = |mut left: Vec<usize>, mut t: usize, tiers: &mut Vec<usize>| -> usize {
        left.sort_by(|&x, &y| value(&out[y]).total_cmp(&value(&out[x])).then(out[x].label.cmp(&out[y].label)));
        while let Some(&lead) = left.first() {
            let (same, rest): (Vec<usize>, Vec<usize>) = left.iter().partition(|&&x| x == lead || !clearly_better(&out[lead], &out[x]));
            for x in same {
                tiers[x] = t;
            }
            left = rest;
            t += 1;
        }
        t
    };
    match k {
        // what is found better than keeping your money, tied among themselves; keeping it, with
        // what it isn't clearly better than; the rest, tied among themselves
        Some(k) => {
            let (better, rest): (Vec<usize>, Vec<usize>) = (0..out.len()).filter(|&i| i != k).partition(|&i| out[i].beats_keep == Some(true));
            let (level, worse): (Vec<usize>, Vec<usize>) = rest.into_iter().partition(|&i| !clearly_better(&out[k], &out[i]));
            let t = tie_up(better, 0, &mut tiers);
            tiers[k] = t;
            for i in level {
                tiers[i] = t;
            }
            tie_up(worse, t + 1, &mut tiers);
        }
        None => {
            tie_up((0..out.len()).collect(), 0, &mut tiers);
        }
    }
    // Each option's place in the status quo's tie, first to last (D8: a choice that can't be
    // told from the status quo is made only when not making it keeps nothing for later). Leaving the shop first: the money it keeps is spent in the
    // shops ahead, a later chance no option holds; holding a card you hold first too: it can be used later. Skipping an open pack keeps your money, but the
    // pack's cards are gone once it closes and its price is paid, so against a pick it keeps
    // nothing (one that sells a joker to make room too: both boards are valued, and only the pick
    // is gone; a sale alone can wait for a later shop), and the picks worth more by value go above it, as a race's leader is taken when
    // the status quo keeps nothing. A joker that grows from the skip (Red Card) is in the skip's
    // own value; a pick valued exactly as the skip (a tarot with no target worth it, a card not
    // valued) isn't worth more, and stays below
    let mut place = vec![1u8; out.len()];
    if let Some(k) = k {
        if out[k].kind != "skip" {
            place[k] = 0;
        } else {
            let skip = value(&out[k]);
            // (a pick that leaves less money, Wraith, spends what skipping keeps)
            let keeps_money = out[k].money_after;
            for i in (0..out.len()).filter(|&i| i != k && tiers[i] == tiers[k]) {
                let pick = out[i].label.starts_with("pick ") && out[i].money_after >= keeps_money;
                place[i] = if pick && value(&out[i]) > skip { 0 } else { 2 };
            }
        }
    }
    let reach = |o: &ShopOption| o.reach.unwrap_or(base_reach);
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by(|&x, &y| {
        let (a, b) = (&out[x], &out[y]);
        let by_reach = reach(b).total_cmp(&reach(a));
        // two planets within noise: the hand that's easier to make first
        let by_flex = match (a.flex, b.flex) {
            (Some(x), Some(y)) => y.total_cmp(&x),
            _ => std::cmp::Ordering::Equal,
        };
        let by_keep = place[x].cmp(&place[y]);
        let by_tier = tiers[x].cmp(&tiers[y]);
        let by_value = value(b).total_cmp(&value(a));
        // (a tie is what the rounds can't tell apart: the value is still the best estimate, and
        // the score reached settles only what it leaves equal)
        let first = by_tier.then(by_keep).then(by_flex).then(by_value).then(by_reach);
        // (then by label and the joker sold, so the order options are listed in changes nothing)
        first.then(b.p_win.total_cmp(&a.p_win)).then(a.label.cmp(&b.label)).then(a.sell_index.cmp(&b.sell_index))
    });
    let sorted: Vec<ShopOption> = order.iter().map(|&i| out[i].clone()).collect();
    out.clone_from_slice(&sorted);
    // Shown as ties: an option in the same tie as the one above it that the one above isn't
    // clearly better than
    for i in 0..out.len() {
        out[i].tied = i > 0 && tiers[order[i]] == tiers[order[i - 1]] && !clearly_better(&out[i - 1], &out[i]);
    }
}

/// Whether an option takes a card of the open pack or skips it: the one choice its screen asks
/// for. The rest (the shop behind it, a card you hold) can be done beside whichever you make
pub(crate) fn takes_the_pack(o: &ShopOption) -> bool {
    o.kind == "skip" || o.label.starts_with("pick ")
}

/// How the label of an option that uses a card you hold ends
const YOU_HAVE_IT: &str = " (you have it)";

/// Said on a card you hold that can't be used on this screen (`engine::consumable::needs_hand`)
const IN_A_BLIND: &str = "not usable here, use it in a blind";

/// Whether an option uses a card you hold
fn uses_a_held_card(o: &ShopOption) -> bool {
    o.label.ends_with(YOU_HAVE_IT)
}

/// Whether an option is the one its list is told from: it changes nothing but what waiting does
fn is_status_quo(o: &ShopOption) -> bool {
    matches!(o.kind.as_str(), "leave" | "skip" | "hold")
}

/// `rank_options` for the screen you're on. With a pack open there are up to three choices, one
/// beside the other, not one or the other, each ranked by itself against its own status quo and
/// listed in this order: what to take from the pack, against skipping it; the cards you hold,
/// against holding them (you stay where you are either way: against leaving the shop, a card worth
/// nothing would read as worth the rest of the shop, and against the skip it would lack Red
/// Card's growth); the shop once the pack closes, as the shop's screen ranks it, against leaving
/// it. The last two are valued on your board as it is, without the pick (heuristic,
/// `BESIDE_PACK_NOTE`; ranked again once the pack closes).
fn rank_on_screen(out: &mut [ShopOption], base_reach: f64, now_rounds: usize, next_rounds: usize) {
    if !out.iter().any(|o| o.kind == "skip") {
        return rank_options(out, base_reach, now_rounds, next_rounds);
    }
    let (pack, rest): (Vec<ShopOption>, Vec<ShopOption>) = out.iter().cloned().partition(takes_the_pack);
    let (held, shop): (Vec<ShopOption>, Vec<ShopOption>) = rest.into_iter().partition(|o| o.kind == "hold" || uses_a_held_card(o));
    let mut lists = [pack, held, shop];
    for l in &mut lists {
        rank_options(l, base_reach, now_rounds, next_rounds);
    }
    out.clone_from_slice(&lists.concat());
}

/// What there is to do beside the open pack's choice, said in the output (`rank_on_screen`)
fn beside_pack_notes(options: &[ShopOption]) -> Vec<&'static str> {
    if !options.iter().any(|o| o.kind == "skip") {
        return vec![];
    }
    let shop = options.iter().any(|o| !takes_the_pack(o) && !uses_a_held_card(o) && !is_status_quo(o));
    // (by the row for holding them, there with a first ranking's tarots still to come too)
    [(options.iter().any(|o| o.kind == "hold"), HELD_BESIDE_PACK_NOTE), (shop, BESIDE_PACK_NOTE)].into_iter().filter(|x| x.0).map(|x| x.1).collect()
}

/// A tag that pays money for a count the run keeps: its rate from the tag's config (data/
/// game.json: `dollars_per_hand`, Handy; `dollars_per_discard`, Garbage), the count, and what
/// it counts.
fn money_per_run_count(data: &GameData, key: &str, run: &RunState) -> Option<(f64, i64, &'static str)> {
    let config = &data.tag(key)?.config;
    let rate = |field: &str| config.get(field).and_then(|v| v.as_f64());
    rate("dollars_per_hand").map(|r| (r, run.hands_played, "hand played")).or_else(|| rate("dollars_per_discard").map(|r| (r, run.unused_discards, "unused discard")))
}

/// A booster pack from what each card in it is worth (`vals`; `k` cards shown, each a draw
/// from them): one pick, the best card or skipping the pack (`skip`); a Mega pack's two
/// (`second`: what its further pick adds, 1.0 when not counted), the best card, then the
/// second pick or the skip. The skip counts once: a pack is skipped once, while a pick is left
/// (card.lua `skip_booster`).
fn pack_value(vals: &[f64], k: usize, second: Option<f64>, skip: f64) -> f64 {
    let floored = |f: f64| vals.iter().map(|v| v.max(f)).collect::<Vec<_>>();
    pack_value_by(|f| best_of_subsets(&floored(f), k).0, second, skip)
}

/// The best of `n` packs, each `k` cards drawn from `vals` without repeats within a pack (the
/// packs drawn apart): the order statistic over the values sorted, a pack's best at most the
/// `i`-th lowest in C(i+1, k) of its C(len, k) draws, all `n` packs' together that to the `n`-th
/// power. One pack is `best_of_subsets`' mean.
fn best_of_packs(vals: &[f64], k: usize, n: usize) -> f64 {
    let mut v = vals.to_vec();
    v.sort_by(f64::total_cmp);
    let len = v.len();
    let k = k.min(len);
    if k == 0 || n == 0 {
        return 0.0;
    }
    let choose = |a: usize| (0..k).fold(1.0f64, |c, j| if a < k { 0.0 } else { c * (a - j) as f64 / (k - j) as f64 });
    let all = choose(len);
    let (mut below, mut sum) = (0.0f64, 0.0);
    for (i, x) in v.iter().enumerate() {
        let upto = (choose(i + 1) / all).min(1.0);
        sum += x * (upto.powi(n as i32) - below.powi(n as i32));
        below = upto;
    }
    sum
}

/// Average over every `k`-subset of `vals` of its maximum, and the index most often best.
fn best_of_subsets(vals: &[f64], k: usize) -> (f64, usize) {
    let n = vals.len();
    let k = k.min(n);
    if k == 0 {
        return (0.0, 0);
    }
    let (mut sum, mut count) = (0.0f64, 0.0f64);
    let mut wins = vec![0usize; n];
    let mut idx: Vec<usize> = (0..k).collect();
    loop {
        let bi = *idx.iter().max_by(|&&a, &&b| vals[a].total_cmp(&vals[b])).unwrap();
        sum += vals[bi];
        wins[bi] += 1;
        count += 1.0;
        let mut i = k;
        while i > 0 && idx[i - 1] == n - k + i - 1 {
            i -= 1;
        }
        if i == 0 {
            break;
        }
        idx[i - 1] += 1;
        for j in i..k {
            idx[j] = idx[j - 1] + 1;
        }
    }
    (sum / count.max(1.0), (0..n).max_by_key(|&i| wins[i]).unwrap_or(0))
}

/// Values every tarot for this run. Card-targeting ones pick targets the way a player
/// sensibly would (heuristic, and in the game only among the cards in hand).
#[allow(clippy::too_many_arguments)]
fn tarot_values(
    ctx: &Ctx,
    lr: &value::LongRun,
    run: &RunState,
    data: &GameData,
    spec: &Spec,
    round: usize,
    now: f64,
    pool: &[Candidate],
    per_rarity: [usize; 4],
    planet_p: &[f64],
    yours: &Yours,
    row_sale: Option<&RowCreateSale>,
) -> Vec<TarotValue> {
    use crate::engine::consumable::CardEffect;
    use crate::model::{Enhancement, Rank, Suit};
    let quick = ctx.opts.quick && run.screen.in_blind();
    let tarots: Vec<&crate::data::Center> =
        data.centers.iter().filter(|c| c.set == "Tarot" || c.set == "Spectral").filter(|c| !quick || run.consumables.iter().any(|h| h.key == c.key))
            // (The Soul, Black Hole: in no pool to dig for them in, so valued where they're on offer or held)
            .filter(|c| !c.hidden || valued_singly(run, &c.key)).collect();
    let total_rate = run.shop_rates.joker + run.shop_rates.tarot + run.shop_rates.planet + run.shop_rates.spectral + run.shop_rates.playing_card;
    let per_card = if total_rate > 0.0 { run.shop_rates.tarot / total_rate / tarots.iter().filter(|c| c.set == "Tarot").count().max(1) as f64 } else { 0.0 };
    let per_shop = 1.0 - (1.0 - per_card).powi(run.shop_rates.slots.max(1) as i32);

    // The blind being played, when one is (`spec`: the round the odds are on, the ante's hardest)
    let live = ctx.specs.iter().find(|x| x.in_progress());
    // A fresh version of the round to re-simulate with the changed deck
    let fresh = fresh_round(spec, run, &ctx.fresh_deck);
    let deck = &ctx.fresh_deck;
    // Card-targeting tarots only reach the cards in hand. When a hand is on screen (a blind or
    // an opened pack), targets are limited to those cards; otherwise any card is assumed.
    let mut in_hand = vec![run.hand.is_empty(); deck.len()];
    // For each card in hand, its place in `deck` (so a changed deck maps back onto the hand)
    let mut hand_idx: Vec<Option<usize>> = Vec::new();
    if !run.hand.is_empty() {
        for h in &run.hand {
            let i = (0..deck.len()).find(|&i| !in_hand[i] && deck[i].same_kind(h));
            if let Some(i) = i {
                in_hand[i] = true;
            }
            hand_idx.push(i);
        }
    }
    let from_hand = !run.hand.is_empty();
    let names = crate::model::hand_labels(&run.hand);

    let horizon = ctx.specs.iter().find(|x| x.horizon).cloned();
    let full = TarotBudget { sims: (ctx.opts.sims / 2).max(100), first: TARGET_FIRST, cap: TARGET_MAX };
    // the race's first batch stays the full one's (a first batch of 8 dropped the best targets:
    // register)
    let screen = TarotBudget { sims: ctx.opts.screen_sims, first: TARGET_FIRST, cap: TAROT_SCREEN_ROUNDS };
    let board_for_deck = |d: &[Card]| board_with_deck(&ctx.base, d);
    // A screened change (fewer rounds) counts what it changes on its own rounds against your
    // deck on the same rounds, on top of your deck's value on the full rounds: paired, so how
    // lucky the screen's rounds are moves nothing. (win chance, mean score)
    let unchanged = board_for_deck(deck);
    let offsets: [std::sync::OnceLock<(f64, f64)>; 3] = Default::default();
    let odds_at = |b: &Board, sp: &Spec, sims: usize| -> (f64, f64) {
        let (p, st) = ctx.odds_one(b, sp, sims);
        if sims >= full.sims {
            return (p, st.mean);
        }
        let (k, base) = if sp.horizon { (2, horizon.as_ref().unwrap_or(sp)) } else if sp.in_progress() { (1, spec) } else { (0, &fresh) };
        let (dp, dm) = *offsets[k].get_or_init(|| {
            let _u = crate::progress::uncounted();
            let (pf, sf) = ctx.odds_one(&unchanged, base, full.sims);
            let (ps, ss) = ctx.odds_one(&unchanged, base, sims);
            (pf - ps, sf.mean - ss.mean)
        });
        ((p + dp).clamp(0.0, 1.0), st.mean + dm)
    };
    // `size`: the hand size the change takes away or adds for the rest of the run (Ouija's −1)
    let reach_sized = |d: &[Card], sims: usize, size: i64| -> f64 {
        let Some(h) = &horizon else { return 0.0 };
        let mut sp = h.clone();
        sp.start.deck = d.to_vec();
        sp.start.hand_size = (sp.start.hand_size + size).max(1);
        odds_at(&board_for_deck(d), &sp, sims).1 / sp.start.target.max(1.0)
    };
    let reach_of = |d: &[Card], sims: usize| reach_sized(d, sims, 0);
    let reach_now = reach_of(deck, full.sims);
    // In a blind, the round being played continues from your hand (changed) and draw pile;
    // otherwise a fresh round with the changed deck. The hand in the round's order (`analyze`'s
    // `hand_order`), where a face-down card the change left alone stays the stand-in each
    // simulated round draws anew (`sim::deal_hidden`), not the card it really is.
    let round_order = crate::model::fixed_order(&run.hand);
    // the places in the round's hand of deck cards `v`, when all are in your hand
    let places_of = |v: &[usize]| -> Option<Vec<usize>> {
        if spec.start.hand.len() != round_order.len() {
            return None;
        }
        v.iter().map(|&i| round_order.iter().position(|&x| hand_idx[x] == Some(i))).collect()
    };
    let down = |places: &[usize]| spec.start.hidden.is_some() && places.iter().any(|&s| run.hand[round_order[s]].face_down);
    // ... when one of them is face down: a card effect on them is done to what each simulated
    // round deals there
    let down_places = |v: &[usize]| places_of(v).filter(|p| down(p));
    // What the face-down cards in your hand could be, for which of them a tarot goes on (gap 25):
    // the hands the first `TARGET_MAX` simulated rounds of this blind meet (`sim::hidden_hands`:
    // one for each round of a target race, the pick itself on the first `TARGET_DRAWS`), each
    // face-down card (its deck index) taken as the deck card drawn there (one not in your hand
    // face up, each once), never the card it really is. Empty without one.
    let down_draws: Vec<Vec<(usize, usize)>> = match &spec.start.hidden {
        Some(_) if spec.in_progress() && spec.start.hand.len() == round_order.len() && run.hand.iter().any(|c| c.face_down) => sim::hidden_hands(&ctx.base, &spec.start, ctx.opts.seed, TARGET_MAX)
            .iter()
            .filter_map(|h| {
                let mut used: Vec<bool> = (0..deck.len()).map(|i| run.hand.iter().zip(&hand_idx).any(|(c, &x)| x == Some(i) && !c.face_down)).collect();
                round_order
                    .iter()
                    .enumerate()
                    .filter(|&(_, &r)| run.hand[r].face_down)
                    .map(|(s, &r)| {
                        let j = (0..deck.len()).find(|&j| !used[j] && deck[j].same_kind(&h[s]))?;
                        used[j] = true;
                        Some((hand_idx[r]?, j))
                    })
                    .collect()
            })
            .collect(),
        _ => vec![],
    };
    // `how`: the card effect and its targets (deck indices) that made `d`, when one effect did;
    // `size`: the hand size it changes for the rest of the run (Ouija's −1)
    let simulate_sized = |d: Vec<Card>, how: Option<(CardEffect, &[usize])>, sims: usize, size: i64| -> (f64, f64) {
        let mut sp = fresh.clone();
        sp.start.deck = d.clone();
        if spec.in_progress() && hand_idx.iter().all(|i| i.is_some()) && spec.start.hand.len() == round_order.len() {
            let mut live = spec.clone();
            // an effect on cards in your hand (not one that destroys them) is done on their
            // places in the round's hand, as Best play's move with it is (`sim::effect_on`); on a
            // face-down card, to what each simulated round deals there (`RoundStart::changes`)
            match how.filter(|(e, _)| *e != CardEffect::Destroy).and_then(|(e, v)| places_of(v).map(|p| (e, p))) {
                Some((e, places)) if down(&places) => {
                    live.start.changes = vec![(e, places)];
                    sp = live;
                }
                Some((e, places)) => {
                    live.start.hand = sim::effect_on(&ctx.base, &spec.start.hand, e, &places);
                    sp = live;
                }
                // the cards it changed aren't all in your hand (a target set of a hand you'd hold):
                // your hand with those of its cards that changed (each with its debuff after,
                // `sim::debuff_after`), a face-down card the stand-in each round draws anew
                None if d.len() == deck.len() => {
                    for (s, &r) in round_order.iter().enumerate() {
                        let j = hand_idx[r].expect("every card in hand");
                        if !run.hand[r].face_down && d[j] != deck[j] {
                            live.start.hand[s] = Card { face_down: false, ..sim::debuff_after(&ctx.base, &live.start.hand[s], d[j], s) };
                        }
                    }
                    sp = live;
                }
                None => {}
            }
        }
        sp.start.hand_size = (sp.start.hand_size + size).max(1);
        (odds_at(&board_for_deck(&d), &sp, sims).0, reach_sized(&d, sims, size))
    };
    let simulate = |d: Vec<Card>, how: Option<(CardEffect, &[usize])>, sims: usize| simulate_sized(d, how, sims, 0);

    let hz_idx = ctx.specs.iter().position(|x| x.horizon);
    let money_gain = |key: &str| -> Option<f64> { Pays::of(data, run, key).map(|p| p.paid(run.dollars, 0.0)) };
    let n_spectral = tarots.iter().filter(|c| c.set == "Spectral" && !c.hidden).count().max(1);
    let spectral_per_shop = if total_rate > 0.0 {
        1.0 - (1.0 - run.shop_rates.spectral / total_rate / n_spectral as f64).powi(run.shop_rates.slots.max(1) as i32)
    } else {
        0.0
    };
    // A changed board (Black Hole, Ankh, Hex, a new joker) on the round and the next ante
    // (the board a card leaves, as you'd arrange it: a joker Wraith, The Soul or Ankh makes, `Ctx::placed`)
    let sim_board = |b: &Board, sims: usize| -> (f64, f64) {
        let b = &ctx.placed(b.clone());
        let sp = if spec.in_progress() { spec.clone() } else { fresh.clone() };
        let r = horizon.as_ref().map_or(0.0, |h| odds_at(b, h, sims).1 / h.start.target.max(1.0));
        (odds_at(b, &sp, sims).0, r)
    };
    // Spectral cards (card.lua Card:use_consumeable), each simulated by what it changes.
    let spectral_value = |t: &crate::data::Center, sims: usize| -> TarotValue {
        let tv = |p: f64, reach: f64, note: String, simulated: bool, deck: Option<Vec<Card>>, gain: f64| TarotValue {
            use_effect: None, target: None, targets: None, targets_later: false, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral: true, deck, key: t.key.clone(), name: t.name.clone(), p_win: p, note, simulated,
            per_shop: if t.hidden { 0.0 } else { spectral_per_shop }, reach, reach_now, money_gain: gain,
        };
        let mut rng = crate::engine::Rng::new(ctx.opts.seed ^ 0x5bec ^ t.order as u64);
        // The cards in hand; with none on screen, a random hand's worth (not the whole deck)
        let hand_cards: Vec<usize> = if from_hand {
            (0..deck.len()).filter(|&i| in_hand[i]).collect()
        } else {
            let mut all: Vec<usize> = (0..deck.len()).collect();
            let mut picked = Vec::new();
            let mut r = crate::engine::Rng::new(ctx.opts.seed ^ 0x4a4d);
            for _ in 0..(run.hand_size.max(1) as usize).min(all.len()) {
                picked.push(all.remove(r.below(all.len())));
            }
            picked
        };
        let free_slot = (run.jokers.len() as i64) < run.joker_slots;
        let random_card = |rng: &mut crate::engine::Rng, ranks: &[u8]| {
            let enh = [Enhancement::Bonus, Enhancement::Mult, Enhancement::Wild, Enhancement::Glass, Enhancement::Steel, Enhancement::Stone, Enhancement::Gold, Enhancement::Lucky];
            let mut c = Card::new(Rank(ranks[rng.below(ranks.len())]), Suit::ALL[rng.below(4)]);
            c.enhancement = Some(enh[rng.below(enh.len())]);
            c
        };
        // face-down cards in your hand: outcome `o` on draw `o` of what they could be (`down_draws`),
        // never the cards they really are
        let draws: &[Vec<(usize, usize)>] = if from_hand { &down_draws } else { &[] };
        let draw_at = |o: usize| draws.get(o % draws.len().max(1)).map_or(&[][..], |x| &x[..]);
        let destroy_random = |d: &mut Vec<Card>, k: usize, o: usize, rng: &mut crate::engine::Rng| {
            let mut from: Vec<usize> = if hand_cards.is_empty() { (0..d.len()).collect() } else { drawn_targets(&hand_cards, draw_at(o)) };
            let mut gone = Vec::new();
            for _ in 0..k.min(from.len()) {
                gone.push(from.remove(rng.below(from.len())));
            }
            gone.sort_unstable_by(|a, b| b.cmp(a));
            for i in gone {
                d.remove(i);
            }
        };
        match t.key.as_str() {
            "c_immolate" => {
                // random: valued over several outcomes (`decks`), not one
                let decks: Vec<(f64, Vec<Card>)> = (0..RANDOM_OUTCOMES)
                    .map(|o| {
                        let mut d = deck.clone();
                        destroy_random(&mut d, 5, o, &mut rng);
                        (1.0 / RANDOM_OUTCOMES as f64, d)
                    })
                    .collect();
                let (p, r) = simulate(decks[0].1.clone(), None, sims);
                TarotValue { decks, ..tv(p, r, "+$20, destroys 5 random cards in your hand".into(), true, None, 20.0) }
            }
            "c_black_hole" => {
                let mut b = board_for_deck(deck);
                for l in b.levels.iter_mut() {
                    *l = l.with_level(l.level + 1);
                }
                let (p, r) = sim_board(&b, sims);
                let use_effect = live.map(|_| sim::Use { levels: [1; 12], ..Default::default() });
                TarotValue { use_effect, ..tv(p, r, "+1 level to every poker hand".into(), true, None, 0.0) }
            }
            "c_familiar" | "c_grim" | "c_incantation" => {
                let (k, ranks, what): (usize, &[u8], &str) = match t.key.as_str() {
                    "c_familiar" => (3, &[11, 12, 13], "3 enhanced face cards"),
                    "c_grim" => (2, &[14], "2 enhanced Aces"),
                    _ => (4, &[2, 3, 4, 5, 6, 7, 8, 9, 10], "4 enhanced numbered cards"),
                };
                // random: valued over several outcomes (`decks`), not one
                let decks: Vec<(f64, Vec<Card>)> = (0..RANDOM_OUTCOMES)
                    .map(|o| {
                        let mut d = deck.clone();
                        destroy_random(&mut d, 1, o, &mut rng);
                        for _ in 0..k {
                            let c = random_card(&mut rng, ranks);
                            d.push(c);
                        }
                        (1.0 / RANDOM_OUTCOMES as f64, d)
                    })
                    .collect();
                let (p, r) = simulate(decks[0].1.clone(), None, sims);
                TarotValue { decks, ..tv(p, r, format!("destroys a random card in hand, adds {what} (random suits and enhancements)"), true, None, 0.0) }
            }
            "c_sigil" | "c_ouija" => {
                // every card in your hand to one random suit or rank (`consumable::hand_outcomes`)
                let (outcomes, size) = crate::engine::consumable::hand_outcomes(&t.key).expect("an effect on the hand");
                let what = if size == 0 { "every card in your hand becomes one random suit" } else { "every card in your hand becomes one random rank" };
                let cost = if size < 0 { format!(", −{} hand size", -size) } else { String::new() };
                if hand_cards.len() < 2 {
                    return tv(now, reach_now, format!("{what}{cost} (use it in a blind, with 2 cards or more in hand)"), false, None, 0.0);
                }
                let (mut p, mut r) = (0.0, 0.0);
                let mut decks = vec![];
                for (k, &(w, e)) in outcomes.iter().enumerate() {
                    let d = drawn_apply(e, deck, &hand_cards, draw_at(k));
                    let (pp, rr) = simulate_sized(d.clone(), Some((e, &hand_cards)), sims, size);
                    p += w * pp;
                    r += w * rr;
                    decks.push((w, d));
                }
                TarotValue { decks, round: (size, 0, 0), ..tv(p, r, format!("{what} (averaged over the {}){cost}", outcomes.len()), true, None, 0.0) }
            }
            "c_wraith" | "c_soul" => {
                if !free_slot && row_sale.is_none() {
                    let msg = if (0..run.jokers.len()).any(|i| !run.jokers[i].eternal && i < ctx.base.jokers.len() && ctx.base.sale_frees_slot(i)) {
                        "creates a joker; needs a free joker slot, so sell one first"
                    } else {
                        "creates a joker; needs a free joker slot, and no sale frees one"
                    };
                    return tv(now, reach_now, msg.into(), false, None, 0.0);
                }
                // (a joker that does nothing for you is sold: never below the board it's made on)
                let (p_floor, r_floor) = match row_sale {
                    Some(rs) => (rs.without_p, rs.without_hz),
                    None => (now, reach_now),
                };
                // For Wraith, read already-simulated Rare jokers from `rs.pool` / `pool` when
                // available (zero extra `sim_board` rounds, matching `c_judgement`'s pool read);
                // only simulate via `sim_board` for `c_soul` (5 Legendaries not in `pool`) or when
                // `pool` is empty (`quick_blind` with a free slot holding Wraith).
                let src = row_sale.map_or(pool, |rs| rs.pool.as_slice());
                let (p, r) = if t.key == "c_wraith" && src.iter().any(|c| c.rarity_n == 3) {
                    let (mut p, mut r, mut k) = (0.0, 0.0, 0.0);
                    for c in src.iter().filter(|c| c.rarity_n == 3) {
                        p += measured_p(ctx, c, round, p_floor).max(p_floor);
                        r += hz_idx.and_then(|h| c.reach.get(h).copied()).unwrap_or(r_floor).max(r_floor);
                        k += 1.0;
                    }
                    (p / k, r / k)
                } else {
                    let keys: Vec<String> = if t.key == "c_soul" {
                        legendary_pool(run, data, row_sale.map(|rs| rs.index)).into_iter().map(|c| c.key.clone()).collect()
                    } else {
                        pool.iter().filter(|c| c.rarity_n == 3).map(|c| c.key.clone()).collect()
                    };
                    let base_board = match row_sale {
                        Some(rs) => without(&board_for_deck(deck), rs.index),
                        None => board_for_deck(deck),
                    };
                    let (mut p, mut r, mut k) = (0.0, 0.0, 0.0);
                    for key in &keys {
                        if let Some(j) = Joker::from_key(key, data) {
                            let mut b = base_board.clone();
                            b.jokers.push(j);
                            let (pp, rr) = sim_board(&b, sims);
                            p += pp.max(p_floor);
                            r += rr.max(r_floor);
                            k += 1.0;
                        }
                    }
                    if k > 0.0 { (p / k, r / k) } else { (p_floor, r_floor) }
                };
                let sale_suffix = row_sale.map_or(String::new(), |rs| {
                    let mut s = if rs.perished {
                        format!("; needs a free joker slot: sell {} first (perished: debuffed for good)", rs.name)
                    } else {
                        format!("; needs a free joker slot: sell {} first", rs.name)
                    };
                    for extra in &rs.extra_notes {
                        s.push_str(" · ");
                        s.push_str(extra);
                    }
                    s
                });
                if t.key == "c_soul" {
                    tv(p, r, format!("creates a random Legendary joker{sale_suffix}"), true, None, 0.0)
                } else {
                    let wiped = run.dollars + row_sale.map_or(0.0, |rs| run.jokers[rs.index].sell_value as f64);
                    tv(p, r, format!("creates a random Rare joker, {}{sale_suffix}", wiped_note(wiped, row_sale.is_some())), true, None, -run.dollars.max(0.0))
                }
            }
            "c_ankh" | "c_hex" => {
                let base = board_for_deck(deck);
                let picks: Vec<usize> = (0..base.jokers.len())
                    .filter(|&i| t.key == "c_ankh" || base.jokers[i].edition.is_none())
                    .collect();
                if picks.is_empty() {
                    return tv(now, reach_now, "no joker it can pick".into(), false, None, 0.0);
                }
                // (Ankh's copy needs a free slot: button_callbacks.lua `G.FUNCS.use_card` stops on
                // `Card:check_use`)
                if t.key == "c_ankh" && !free_slot {
                    return tv(now, reach_now, "copies a random joker, destroys the others; needs a free joker slot".into(), false, None, 0.0);
                }
                let eternal = |i: usize| run.jokers.get(i).is_some_and(|sj| sj.eternal);
                let (mut p, mut r) = (0.0, 0.0);
                for &i in &picks {
                    let mut b = base.clone();
                    let mut chosen = base.jokers[i].clone();
                    let mut js: Vec<Joker> = (0..base.jokers.len()).filter(|&k| k != i && eternal(k)).map(|k| base.jokers[k].clone()).collect();
                    if t.key == "c_ankh" {
                        if chosen.edition == Some(Edition::Negative) {
                            chosen.edition = None;
                        }
                        js.push(base.jokers[i].clone());
                        js.push(chosen);
                    } else {
                        chosen.edition = Some(Edition::Polychrome);
                        js.push(chosen);
                    }
                    b.jokers = js;
                    let (pp, rr) = sim_board(&b, sims);
                    p += pp / picks.len() as f64;
                    r += rr / picks.len() as f64;
                }
                let note = if t.key == "c_ankh" { "copies a random joker, destroys the others (eternal ones stay); averaged over which one" } else { "Polychrome on a random joker without an edition, destroys the others (eternal ones stay); averaged" };
                tv(p, r, note.into(), true, None, 0.0)
            }
            "c_ectoplasm" => tv(now, reach_now, "Negative on a random joker, −1 hand size (not valued)".into(), false, None, 0.0),
            _ => tv(now, reach_now, "not valued".into(), false, None, 0.0),
        }
    };
    // Tarots that don't go on cards (those that do are searched below)
    let tarot_value = |t: &crate::data::Center, sims: usize| -> TarotValue {
        {
            let pays = Pays::of(data, run, &t.key);
            let note = match t.key.as_str() {
                _ if pays.is_some() => pays.map_or_else(String::new, |p| p.note(run.dollars)),
                // (a sale that frees one: not an eternal's, a Negative's or a charged Invisible
                // Joker's, `Board::sale_frees_slot`)
                "c_judgement" if run.jokers.len() as i64 >= run.joker_slots => match row_sale {
                    Some(rs) => {
                        let mut s = if rs.perished {
                            format!("creates a random joker; needs a free joker slot: sell {} first (perished: debuffed for good)", rs.name)
                        } else {
                            format!("creates a random joker; needs a free joker slot: sell {} first", rs.name)
                        };
                        for extra in &rs.extra_notes {
                            s.push_str(" · ");
                            s.push_str(extra);
                        }
                        s
                    }
                    None if (0..run.jokers.len()).any(|i| !run.jokers[i].eternal && i < ctx.base.jokers.len() && ctx.base.sale_frees_slot(i)) => {
                        "creates a random joker; needs a free joker slot, so sell one first".into()
                    }
                    None => "creates a random joker; needs a free joker slot, and no sale frees one".into(),
                },
                "c_judgement" => "creates a random joker".into(),
                "c_high_priestess" => "creates 2 random planets".into(),
                "c_emperor" => EMPEROR_NOTE.into(),
                "c_fool" => "copies the last tarot or planet used".into(),
                "c_wheel_of_fortune" => "1 in 4: a random joker gets Foil/Holo/Polychrome".into(),
                _ => "not valued".into(),
            };
            let p = match t.key.as_str() {
                "c_judgement" => {
                    let mut rng = crate::engine::Rng::new(ctx.opts.seed ^ 0x7a70);
                    let (p, reach, simulated) = if let Some(rs) = row_sale {
                        let p = expected_best(ctx, &rs.pool, round, rs.without_p, 1, 1.0, f64::INFINITY, per_rarity, &mut rng).max(rs.without_p);
                        let reach = hz_idx.map_or(reach_now, |h| reach_draw(&rs.pool, h, rs.without_hz, 1, 1.0, f64::INFINITY, &mut rng));
                        (p, reach, true)
                    } else if run.jokers.len() as i64 >= run.joker_slots {
                        (now, reach_now, false)
                    } else {
                        let reach = pool_reach(pool, 1, &mut rng).unwrap_or(reach_now).max(reach_now);
                        let p = expected_best(ctx, pool, round, now, 1, 1.0, f64::INFINITY, per_rarity, &mut rng).max(now);
                        (p, reach, true)
                    };
                    return TarotValue { use_effect: None, target: None, targets: None, targets_later: false, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral: false, deck: None, key: t.key.clone(), name: t.name.clone(), p_win: p, note, simulated, per_shop, reach, reach_now, money_gain: 0.0 };
                }
                "c_wheel_of_fortune" => {
                    // card.lua: 1 in 4 hits a random joker without an edition; the edition is
                    // poll_edition(guaranteed, no negative): Polychrome 15%, Holo 35%, Foil 50%.
                    let plain: Vec<usize> = ctx.base.jokers.iter().enumerate().filter(|(_, j)| j.edition.is_none()).map(|(i, _)| i).collect();
                    if plain.is_empty() {
                        return TarotValue { use_effect: None, target: None, targets: None, targets_later: false, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral: false, deck: None, key: t.key.clone(), name: t.name.clone(), p_win: now, note: "no joker without an edition to hit".into(), simulated: true, per_shop, reach: reach_now, reach_now, money_gain: 0.0 };
                    }
                    let hit = (run.probability_normal / 4.0).min(1.0);
                    let (mut p, mut r) = (0.0, 0.0);
                    for &i in &plain {
                        for (w, e) in crate::engine::consumable::GUARANTEED_EDITION {
                            let mut b = board_for_deck(deck);
                            b.jokers[i].edition = Some(e);
                            p += w * odds_at(&b, &fresh, sims).0;
                            if let Some(h) = &horizon {
                                r += w * odds_at(&b, h, sims).1 / h.start.target.max(1.0);
                            }
                        }
                    }
                    let k = plain.len() as f64;
                    let p = (1.0 - hit) * now + hit * p / k;
                    let reach = (1.0 - hit) * reach_now + hit * r / k;
                    let note = format!("{:.0}% chance: one of your {} jokers without an edition gets Polychrome 15% / Holo 35% / Foil 50%", hit * 100.0, plain.len());
                    return TarotValue { use_effect: None, target: None, targets: None, targets_later: false, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral: false, deck: None, key: t.key.clone(), name: t.name.clone(), p_win: p, note, simulated: true, per_shop, reach, reach_now, money_gain: 0.0 };
                }
                "c_high_priestess" if !planet_p.is_empty() => best_of_subsets(planet_p, 2).0.max(now),
                _ => now,
            };
            TarotValue { use_effect: None, target: None, targets: None, targets_later: false, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral: false, deck: None, key: t.key.clone(), name: t.name.clone(), p_win: p, note, simulated: p != now, per_shop, reach: reach_now, reach_now, money_gain: 0.0 }
        }
    };
    // With no hand on screen, a card-targeting tarot is valued on hands you'd hold (random
    // hands from your deck: you can only use it on cards in hand), not on any card in the
    // deck. 4 hands for one you can buy, pick or hold now, 1 for the rest of the pool.
    let hands_of = |k: usize, salt: u64| -> Vec<Vec<bool>> {
        sample_hands(deck.len(), run.hand_size, k, ctx.opts.seed, salt)
            .into_iter()
            .map(|h| {
                let mut ih = vec![false; deck.len()];
                h.into_iter().for_each(|i| ih[i] = true);
                ih
            })
            .collect()
    };
    // A consumable that goes on cards you pick (its game data says how many: `engine::
    // consumable`) is valued on the cards that make your run worth most: every set of targets in
    // the hand it's used from, on a quick projection, the best few on the full one (Blue Seal
    // planets counted). The hand is yours when one is on screen, else sampled ones.
    // `real`: `ih` is the hand on screen, where the consumable can be used now
    let search = |t: &crate::data::Center, ih: &[bool], real: bool, budget: TarotBudget| -> Option<TarotValue> {
        let sims = budget.sims;
        use crate::engine::consumable::{self, CardEffect};
        let (outcomes, min, max) = consumable::card_outcomes(&t.key, &t.config)?;
        let spectral = t.set == "Spectral";
        let base = TarotValue {
            use_effect: None, target: None, targets: None, targets_later: !real, kept: vec![], round: (0, 0, 0), long_mult: None, decks: vec![], spectral, deck: None, key: t.key.clone(), name: t.name.clone(), p_win: now,
            note: format!("needs {min} card{} in hand", if min > 1 { "s" } else { "" }), simulated: false,
            per_shop: if spectral { spectral_per_shop } else { per_shop }, reach: reach_now, reach_now, money_gain: 0.0,
        };
        let what = consumable::outcomes_label(&outcomes);
        if !outcomes.iter().all(|&(_, e)| consumable::modelled(e)) {
            return Some(TarotValue { note: format!("{what} (not modelled)"), ..base });
        }
        // what the face-down cards in the hand on screen could be (`down_draws`); a sampled hand
        // has none
        let draws: &[Vec<(usize, usize)>] = if real { &down_draws } else { &[] };
        // the cards in hand it can go on (Aura: only one without an edition; a face-down card
        // where one of what it could be can take it)
        let hand_cards: Vec<usize> = (0..deck.len()).filter(|&i| ih[i] && outcomes.iter().all(|&(_, e)| targetable(e, deck, i, draws))).collect();
        if hand_cards.len() < min {
            // (a Stone card can take it: only what it would turn into can't be told)
            let stones = (0..deck.len()).any(|i| ih[i] && outcomes.iter().any(|&(_, e)| consumable::can_target(e, &deck[i]) && !consumable::outcome_shown(e, &deck[i])));
            let why = if stones { "what it does to a Stone card isn't valued, and no other card can take it" } else { "no card in hand it can go on" };
            return Some(if (0..deck.len()).filter(|&i| ih[i]).count() >= min { TarotValue { note: format!("{what}: {why}"), ..base } } else { base });
        }
        // D8's tie rule is for the use-now decision on the hand on screen of a consumable you'd
        // hold (one you have, a shop's you'd buy), which not using keeps; a sampled hand has no
        // later it's kept for, and one only the open pack offers is gone once the pack closes (a
        // pick from it is used at once), so the best set is taken. A kind you also have or the
        // shop sells shares that one's value, which keeps (on a tie its pick keeps "no target",
        // valued as the skip): no Tarot or Spectral pack of the owner's 347 shows a copy of one
        // they hold
        let pack_only = run.open_pack.iter().any(|c| c.key == t.key)
            && !run.consumables.iter().any(|c| c.key == t.key)
            && !run.shop.as_ref().is_some_and(|s| s.other_cards.iter().any(|c| c.key == t.key));
        let price = UsePrice { keeps: real && !pack_only, ..UsePrice::default() };
        let TargetRanking { sets: mut ranked, as_good: k, .. } = target_race_budget(lr, &outcomes, min, max, deck, &hand_cards, None, price, (budget.first, budget.cap), draws)?;
        ranked.truncate(k);
        // the decks a set leaves, each with its chance: over the outcomes, and on a face-down
        // card over what it could be (`drawn_apply`)
        // (the pick on the first `TARGET_DRAWS` of them)
        let pick_draws = &draws[..draws.len().min(TARGET_DRAWS)];
        let decks_of = |v: &[usize]| -> Vec<(CardEffect, f64, Vec<Card>)> {
            let n = if touches(v, pick_draws) { pick_draws.len() } else { 1 };
            outcomes.iter().flat_map(|&(w, e)| (0..n).map(move |k| (e, w / n as f64, drawn_apply(e, deck, v, pick_draws.get(k).map_or(&[][..], |x| &x[..]))))).collect()
        };
        // this round's odds with the cards changed (copies come into your hand), over those
        // decks; a hand you'd hold only by the deck it leaves (its targets aren't your hand's)
        let odds = |v: &[usize]| -> (f64, f64) {
            decks_of(v).into_iter().fold((0.0, 0.0), |(p, r), (effect, w, d)| {
                let (pp, rr) = simulate(d, real.then_some((effect, v)), sims);
                (p + w * pp, r + w * rr)
            })
        };
        // the leader, and what's as good as it (listed, best first; which of them wins this
        // round isn't weighed: the known gap "one target per consumable")
        let (sets, best) = (&ranked, 0);
        let as_good: Vec<usize> = (1..ranked.len()).collect();
        if sets[best].is_empty() {
            let note = if real { "no target in your hand makes your run worth more now".to_string() } else { "no target worth it in hands you'd hold".to_string() };
            return Some(TarotValue { simulated: true, deck: Some(deck.clone()), note: format!("{what}: {note}"), ..base });
        }
        let (p, r) = odds(&sets[best]);
        // a card of your hand as your hand shows it (`model::hand_labels`: a debuffed one marked,
        // a face-down one by its place and the sorts), never the deck's copy of it (debuffs
        // cleared, `fresh_deck_of`); the deck's label only for a card not in hand
        let card_label = |i: usize| match hand_idx.iter().position(|&h| h == Some(i)) {
            Some(p) => names[p].clone(),
            None => deck[i].label(),
        };
        let label = |v: &[usize]| v.iter().map(|&i| card_label(i)).collect::<Vec<_>>().join(" ");
        // the deck it leaves (a random effect, or one on a face-down card: each outcome's, by its
        // chance)
        let mut decks: Vec<(f64, Vec<Card>)> = decks_of(&sets[best]).into_iter().map(|(_, w, d)| (w, d)).collect();
        let (d, decks) = if decks.len() == 1 { (decks.pop().map(|x| x.1), vec![]) } else { (None, decks) };
        let note = if real {
            let others: Vec<String> = as_good.iter().take(3).map(|&i| if sets[i].is_empty() { "not using it".to_string() } else { label(&sets[i]) }).collect();
            let ties = if others.is_empty() { String::new() } else { format!("; can't be told apart from: {}", others.join(", ")) };
            format!("{what} on {} (the cards worth most to your run{ties})", label(&sets[best]))
        } else {
            format!("{what}, on the cards worth most in hands you'd hold")
        };
        // the effect and its targets, for Best play's move with it (one outcome only)
        let target = (outcomes.len() == 1).then(|| (outcomes[0].1, sets[best].clone()));
        // the same cards as places in your hand, for bots (on the hand on screen only: a sampled
        // hand's cards aren't yours)
        let targets = real.then(|| Targets {
            places: sets[best].iter().filter_map(|&i| hand_idx.iter().position(|&h| h == Some(i))).collect(),
            cards: sets[best].iter().map(|&i| card_label(i)).collect(),
            ordered: outcomes.iter().any(|&(_, e)| e == CardEffect::CopyLeftToRight),
        });
        Some(TarotValue { p_win: p, reach: r, simulated: true, deck: d, decks, note, target, targets, ..base })
    };
    // The deck a consumable kept for later would leave used on each of `KEPT_HANDS` hands you'd
    // hold, on the best targets there (raced as the pool's are, on the screen's rounds; the best
    // taken even on a tie, `UsePrice::keeps`: nothing is kept past them)
    let kept_decks = |t: &crate::data::Center, effect: CardEffect, (min, max): (usize, usize)| -> Vec<Vec<Card>> {
        let price = UsePrice { keeps: false, ..UsePrice::default() };
        par_map(&hands_of(KEPT_HANDS, t.order as u64), |h| {
            let at: Vec<usize> = (0..deck.len()).filter(|&i| h[i]).collect();
            let best = target_race_budget(lr, &[(1.0, effect)], min, max, deck, &at, None, price, (screen.first, screen.cap), &[]).and_then(|r| r.sets.into_iter().next()).unwrap_or_default();
            crate::engine::consumable::apply(effect, deck, &best)
        })
    };
    // A consumable you hold or can pick from the open pack goes on the hand on screen; the
    // rest of the pool on hands you'd hold
    let usable_now = |key: &str| run.consumables.iter().chain(&run.open_pack).any(|c| c.key == key);
    let mut out = par_map(&tarots, |t| {
        let shown = offered(run, &t.key);
        let budget = if valued_singly(run, &t.key) { full } else { screen };
        let targets_cards = crate::engine::consumable::card_outcomes(&t.key, &t.config).is_some();
        if !targets_cards {
            return if t.set == "Spectral" { spectral_value(t, budget.sims) } else { tarot_value(t, budget.sims) };
        }
        if from_hand && usable_now(&t.key) {
            let mut v = search(t, &in_hand, true, budget).expect("a card effect");
            // held in a blind, it can also wait for a later hand (`TarotValue::kept`): one that can
            // be a move (a certain effect; a destroying one not beside a face-down card, below), or
            // goes on one card, which can still come from the draw pile (`RoundGoals::seen`)
            if let Some((live, (effect, min, max))) = live.filter(|_| !run_ends_here(run)).zip(crate::engine::consumable::card_effect(&t.key, &t.config)) {
                let moves = effect != CardEffect::Destroy || live.start.hidden.is_none();
                if run.consumables.iter().any(|c| c.key == t.key) && moves && (v.targets.is_some() || max == 1) {
                    v.kept = kept_decks(t, effect, (min, max));
                }
            }
            return v;
        }
        let vals: Vec<TarotValue> = hands_of(if shown { 4 } else { 1 }, t.order as u64).iter().filter_map(|h| search(t, h, false, budget)).collect();
        let k = vals.len() as f64;
        let mut v = vals[0].clone();
        v.p_win = vals.iter().map(|x| x.p_win).sum::<f64>() / k;
        v.reach = vals.iter().map(|x| x.reach).sum::<f64>() / k;
        // each hand's deck (or its random outcomes), the hands equally likely
        let outs = |x: &TarotValue| -> Option<Vec<(f64, Vec<Card>)>> { if x.decks.is_empty() { x.deck.clone().map(|d| vec![(1.0, d)]) } else { Some(x.decks.clone()) } };
        if vals.len() > 1 && vals.iter().all(|x| outs(x).is_some()) {
            v.decks = vals.iter().flat_map(|x| outs(x).unwrap_or_default().into_iter().map(|(w, d)| (w / k, d))).collect();
            v.deck = None;
        }
        v

    });
    // Money tarots: valued by what the extra money buys (rerolls, then the best joker found)
    for t in &mut out {
        let Some(g) = money_gain(&t.key) else { continue };
        if g <= 0.0 {
            continue;
        }
        t.money_gain = g;
        let mut how = String::new();
        if let Some(h) = hz_idx {
            // (as a share of your board's reach, with your jokers to swap in that unit, read back
            // as reach: the same walk as in reach, a joker of yours's loss its share of it)
            // (the walk is linear in its gains, so a floored share of none reads back exactly)
            let r = reach_now.max(1e-9);
            let v = |c: &Candidate| c.reach.get(h).copied().unwrap_or(0.0) / r;
            let v = Kept::Weighted(&v);
            let (before, after) = (r * money_value(lr, pool, &v, reach_now / r, run.dollars, true, &yours.reach), r * money_value(lr, pool, &v, reach_now / r, run.dollars + g, true, &yours.reach));
            t.reach = reach_now + (after - before).max(0.0);
            how = format!(
                "the extra ${g:.0} adds about {:+.0} points of next-ante reach (your ${:.0} already buys you to ~{:.0}% over the coming shops; ${:.0} → ~{:.0}%)",
                (after - before) * 100.0, run.dollars, before * 100.0, run.dollars + g, after * 100.0
            );
        }
        // (the shop ranking's walk of the same money, `survival_with`'s: `Kept::Chances` on your
        // board's scores in its round, your jokers to swap at their chance-ratios there; its
        // finds' gains added as Chips and Mult, so held to a sure win as that one is)
        if let Some(kept) = yours.kept.as_ref() {
            t.p_win = (now + (money_value(lr, pool, kept, now, run.dollars + g, false, &yours.chance) - money_value(lr, pool, kept, now, run.dollars, false, &yours.chance)).max(0.0)).min(1.0);
        }
        t.simulated = true;
        t.note = if how.is_empty() { t.note.clone() } else { format!("{} · {how}", t.note) };
    }
    // In a blind: what each one does to your hand, read off the deck it leaves (cards in hand
    // changed, copies of one added to it, or the cards you pick destroyed). Random effects and
    // those on your whole hand aren't turned into moves (not modelled in the Best play look-ahead).
    // The round in play, not the one the odds above are on (`spec`: the ante's hardest, the boss
    // while a Small or Big Blind is played), so a held one is a move in every blind.
    if let Some(live) = live.filter(|_| from_hand) {
        for t in out.iter_mut().filter(|t| usable_now(&t.key)) {
            t.use_effect = t.use_effect.take().or_else(|| {
                // on a face-down card: the effect on its places in the round's hand, done to
                // whatever each round deals there (`sim::Use::at`), not to the card it really is
                // (its deck is one for each of what the card could be)
                if let Some((e, places)) = t.target.as_ref().filter(|(e, _)| *e != CardEffect::Destroy).and_then(|(e, v)| down_places(v).map(|p| (*e, p))) {
                    return Some(sim::Use { at: vec![(e, places)], ..Default::default() });
                }
                // one that destroys them (The Hanged Man): your hand without them, until its next
                // draw (`Use::remove`); not with a face-down card in hand, whose place it would
                // move (`sim::Hidden`: not modelled in the look-ahead)
                if let Some((CardEffect::Destroy, v)) = &t.target {
                    return live.start.hidden.is_none().then(|| sim::Use { remove: v.iter().map(|&i| deck[i]).collect(), ..Default::default() });
                }
                let d = t.deck.as_ref()?;
                let n = deck.len();
                if !t.decks.is_empty() || d.len() < n || (0..n).any(|i| !in_hand[i] && d[i] != deck[i]) {
                    return None;
                }
                let add = d[n..].to_vec();
                if !add.iter().all(|c| (0..n).any(|i| in_hand[i] && deck[i] == *c)) {
                    return None;
                }
                let mut swap: Vec<(Card, Card)> = (0..n).filter(|&i| in_hand[i] && d[i] != deck[i]).map(|i| (deck[i], d[i])).collect();
                // copies of a card need it in hand
                for c in &add {
                    if !swap.iter().any(|(f, _)| f == c) {
                        swap.push((*c, *c));
                    }
                }
                // and Death the card it copies (the last of its two), which it leaves as it is: the
                // game uses it on two cards selected in hand (card.lua `Card:can_use_consumeable`)
                if let Some((CardEffect::CopyLeftToRight, v)) = &t.target {
                    swap.extend(v.last().filter(|_| !swap.is_empty()).map(|&i| (deck[i], deck[i])));
                }
                (!swap.is_empty()).then(|| sim::Use { swap, add, ..Default::default() })
            });
            if let Some(u) = &mut t.use_effect {
                u.name = t.name.clone();
                u.key = t.key.clone();
            }
        }
    }
    out
}

/// What a tarot's value is worked out on (`tarot_values`): rounds each change is simulated on
/// this ante and the next, and its target race's first batch and cap (`target_race_budget`).
/// One an option takes as its own value (`valued_singly`) in full; the rest of the pool, whose
/// values only go into averages and bests (the packs that hold them, what money buys,
/// `value::Spending`, The Emperor) and the list, screened: on the joker pool's screen sims
/// (`Options::screen_sims`), raced to at most `TAROT_SCREEN_ROUNDS`, projected to Ante 8 on
/// `TAROT_SCREEN_LONG` (`analyze`'s tarot_long). A cost limit, not a finding (register).
#[derive(Clone, Copy)]
struct TarotBudget {
    sims: usize,
    first: usize,
    cap: usize,
}

/// Whether a consumable is on offer: in the shop, in an open pack, or held
fn offered(run: &RunState, key: &str) -> bool {
    run.shop.iter().flat_map(|s| &s.other_cards).chain(&run.open_pack).chain(&run.consumables).any(|c| c.key == key)
}

/// Whether an option takes a tarot's value as its own: one on offer, and the one The Fool on
/// offer would copy (the last used: its value is The Fool's)
fn valued_singly(run: &RunState, key: &str) -> bool {
    offered(run, key) || (offered(run, "c_fool") && run.last_tarot_planet.as_deref() == Some(key))
}

/// A blind still to come this ante as a round to simulate, drawn with `juggle` Juggle Tags' hand
/// size (the next round played takes the ones you hold)
fn upcoming_spec(bl: &crate::save::BlindSlot, run: &RunState, deck: &[Card], juggle: i64) -> Spec {
    let mut start = blind_from_start(&bl.key, bl.target, run, deck);
    start.juggle = juggle;
    Spec {
        label: if bl.slot == "Boss" { "Boss".into() } else { format!("Next: {}", bl.slot) },
        blind_key: bl.key.clone(),
        blind_name: bl.name.clone(),
        start,
        horizon: false,
    }
}

/// Blind `key` played from the start with `deck`: a round's hands, discards and hand size before
/// the blind is set (`round_resets`). All of blind.lua `Blind:set_blind` (hand-size change,
/// debuffs, The Needle, The Water) and jokers' `setting_blind` (Burglar) come as the round is
/// played (`Board::at_blind_set`).
fn blind_from_start(key: &str, target: f64, run: &RunState, deck: &[Card]) -> RoundStart {
    RoundStart {
        hand: vec![],
        deck: deck.to_vec(),
        hand_size: run.hand_size,
        hands: run.round_hands,
        discards: run.round_discards,
        scored: 0.0,
        target,
        fresh: true,
        blind: key.to_string(),
        disabled: false,
        juggle: 0,
        hidden: None,
        changes: vec![],
        short: 0,
        keep_jokers: false, keep_uses: false,
        pool: None,
        ordered: false,
    }
}

/// The jokers a round changes, grown or faded as the simulated player's rounds leave them
/// (`value::Growths`): yours to Ante 8 and each of `keys` (the jokers the shop could offer or
/// offers now) added to your board as it is, each board's jokers as you'd arrange them
/// (`Ctx::arranged`, gap 26: in a blind too, a projection), one ante and to Ante 8; yours said
/// by where they sit
fn growths_for(ctx: &Ctx, keys: &[&str]) -> value::Growths {
    let (rounds, checkpoints) = value::Growths::plan(value::antes_left(ctx.run));
    let Some((bb, starts)) = growth_rounds(ctx) else { return value::Growths::none() };
    let seed = ctx.opts.seed;
    let order = ctx.arranged_order(&bb);
    let mut owned: Vec<_> = (0..bb.jokers.len()).map(|_| None).collect();
    for (k, g) in sim::grown_over(&in_order(bb.clone(), &order), &starts, &checkpoints, value::GROWTH_CHAINS, seed).into_iter().enumerate() {
        owned[order[k]] = g;
    }
    let mut keys: Vec<&str> = keys.iter().copied().filter(|k| crate::engine::grows_in_rounds(k)).collect();
    keys.sort_unstable();
    keys.dedup();
    let pool = par_map(&keys, |k| {
        let mut with = bb.clone();
        let j = Joker::from_key(k, ctx.data)?;
        let key = joker_order_key(&j);
        with.jokers.push(j);
        let with = ctx.arranged(with);
        // (the one added, or one alike in all but its place in the save: the same joker)
        let at = with.jokers.iter().rposition(|x| joker_order_key(x) == key)?;
        sim::grown_over(&with, &starts, &checkpoints, value::GROWTH_CHAINS, seed).swap_remove(at).map(|g| (k.to_string(), g))
    });
    value::Growths { checkpoints, rounds, owned, pool: pool.into_iter().flatten().collect() }
}

/// `growths` with your jokers measured again (their growth and whether they last) on runs played
/// to the round's goals as Best play's are made (`LongRun::round_goals`: the jokers, Blue Seal
/// planets, a dollar, a hand left; their Ante 8 worths only, not what they do in this ante's
/// blinds still ahead, `value::Ahead`: the runs' rounds are past those), on the same deals as the plain runs: the jokers' worths by the
/// projection that keeps them however they project (`LongRun::played_for`; a joker the plain
/// runs left below a typical find would be replaced there and worth nothing, so nothing would be
/// played for), linear in their numbers without the floor at losing the joker (else every fall
/// below a typical find would be free there too: `JokerWorth::floor`); a dollar without what
/// money held buys. A joker the projection on the result still replaces is dropped from the goals
/// and the runs played once more (not iterated further). The shop's jokers keep the plain runs'
/// growth (no goals of theirs are known). Unchanged without such jokers.
fn played_for(ctx: &Ctx, hand_mix: &[HandShare], growths: value::Growths, pool: &[String], per_rarity: [usize; 4]) -> value::Growths {
    if !growths.owned.iter().any(Option::is_some) {
        return growths;
    }
    let Some((mut bb, starts)) = growth_rounds(ctx) else { return growths };
    let mut goals = {
        let lr = value::LongRun::played_for(ctx, hand_mix, &growths, pool, per_rarity);
        let planets = ctx.fresh_deck.iter().any(|c| c.seal == Some(crate::model::Seal::Blue));
        // a dollar as Best play values one, without what money held buys (`Spending` needs the
        // shop and tarot values that come after the projection)
        let dollar = ((lr.value(&value::Gain::money(10.0)) - 1.0) / 10.0).max(0.0);
        lr.round_goals(planets, dollar, false, None, &bb, (&[], &[]))
    };
    let mut played = growths.clone();
    // a joker still let go by the projection built on what the runs leave is worth nothing to
    // Best play: it's dropped from the goals and the runs played once more without it, so the
    // others aren't measured by a player that gives things up for it (once, not to a fixed point)
    for again in [false, true] {
        if goals.jokers.is_empty() {
            return growths;
        }
        bb.goals = Some(goals.clone());
        played.owned = sim::grown_over(&bb, &starts, &growths.checkpoints, value::GROWTH_CHAINS, ctx.opts.seed);
        if again {
            break;
        }
        let lr = value::LongRun::new(ctx, hand_mix, &played, pool, per_rarity, None);
        let let_go: Vec<u32> = ctx.base.jokers.iter().enumerate().filter(|(i, _)| lr.is_let_go(*i)).map(|(_, j)| j.id).collect();
        if !goals.jokers.iter().any(|w| let_go.contains(&w.id)) {
            break;
        }
        std::sync::Arc::make_mut(&mut goals.jokers).retain(|w| !let_go.contains(&w.id));
    }
    played
}

/// The rounds a joker's growth is measured on (`value::Growths`): this ante's three blinds at
/// their plain sizes (Small, Big, a boss without its rule: ×1, ×1.5, ×2 the ante's base, as
/// game.lua `get_blind_amount` scales them), dealt from your full deck, on your board without
/// the current blind's debuffs (a perishable's that ran out stay). A boss's rule or size isn't
/// every round's: The Psychic would keep Square from ever growing, The Wall would make every
/// round play out all its hands. `None` before a round is known (no rounds simulated).
fn growth_rounds(ctx: &Ctx) -> Option<(Board, Vec<RoundStart>)> {
    ctx.specs.iter().find(|s| !s.horizon)?;
    Some(plain_rounds_of(ctx))
}

/// Your board without the current blind's debuffs (a perishable's that ran out stay) and this
/// ante's three plain blinds (`plain_rounds`): what `growth_rounds` plays, and what a board's
/// money is measured on (`value::LongRun::money_board`)
fn plain_rounds_of(ctx: &Ctx) -> (Board, Vec<RoundStart>) {
    let mut b = ctx.base.clone();
    for (j, sj) in b.jokers.iter_mut().zip(&ctx.run.jokers) {
        j.debuff = sj.perishable == Some(0);
    }
    (b, plain_rounds(ctx.run, &ctx.fresh_deck))
}

/// This ante's three blinds at their plain sizes, dealt from `deck` (`growth_rounds`)
pub(crate) fn plain_rounds(run: &RunState, deck: &[Card]) -> Vec<RoundStart> {
    let base = crate::save::blind_amount(run.ante, run.blind_scaling) * run.ante_scaling;
    [("bl_small", 1.0), ("bl_big", 1.5), ("bl_big", 2.0)].map(|(key, m)| blind_from_start(key, base * m, run, deck)).to_vec()
}

/// The money each round pays on `b` as the game pays it for how it's played
/// (`sim::RoundResult::cash`, `pay`: a hand and a discard left), `n` rounds of each of `starts` in turn;
/// `None` for a round lost: it ends the run, so it pays nothing that's spent (what a board does
/// to the chance of winning is counted as that chance, not as money). Each round's targets drawn
/// anew (`Board::draw_round_targets`: Mail-In Rebate's rank, Castle's suit…), as every round's
/// are; each start on rounds of its own, the same for every board (two boards' rounds are dealt
/// the same; a roll one board's joker adds shifts that round's later rolls).
pub(crate) fn plain_round_cash(b: &Board, starts: &[RoundStart], n: usize, seed: u64, pay: (f64, f64)) -> Vec<Option<f64>> {
    plain_round_cash_dealt(b, starts, n, seed, pay, None)
}

/// `plain_round_cash` with round `i` of start `k` dealt from `deck_of(k, i)` in its order
/// (`None`: the start's own deck, shuffled), the board counting that deck's cards
/// (`Board::count_deck`): a deck change dealt as yours is, card by card, and one with several
/// decks (a random effect's outcomes, what a face-down card could be) measured on one set of
/// rounds, each round from one of them (`value::LongRun::deck_income`)
pub(crate) fn plain_round_cash_dealt(b: &Board, starts: &[RoundStart], n: usize, seed: u64, pay: (f64, f64), deck_of: Option<&(dyn Fn(usize, usize) -> Vec<Card> + Sync)>) -> Vec<Option<f64>> {
    let jobs: Vec<(usize, &RoundStart)> = starts.iter().enumerate().collect();
    par_map(&jobs, |&(k, s)| {
        let salt = (k as u64 + 1).wrapping_mul(0x4d6f_6e65);
        (0..n)
            .map(|i| {
                let mut rng = crate::engine::Rng::new(seed.wrapping_add(i as u64 * 7919) ^ salt);
                let mut bb = b.clone();
                let dealt = deck_of.map(|f| {
                    let d = f(k, i);
                    bb.count_deck(&d);
                    RoundStart { deck: d, ordered: true, ..s.clone() }
                });
                let s = dealt.as_ref().unwrap_or(s);
                bb.draw_round_targets(&s.deck, &mut rng);
                let r = sim::sim_round(&bb, s, &mut rng);
                r.won.then(|| r.cash(pay.0, pay.1))
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}


/// `spec` played from the start: a round in progress begins again as the blind does
/// (`blind_from_start`: your whole deck); one not started is only given `deck`
fn fresh_round(spec: &Spec, run: &RunState, deck: &[Card]) -> Spec {
    let mut fresh = spec.clone();
    if fresh.in_progress() {
        // a blind disabled in its round stays so (Chicot, Luchador's or Verdant Leaf's sale)
        fresh.start = RoundStart { hand_size: run.round_start_hand_size(), disabled: spec.start.disabled, ..blind_from_start(&spec.blind_key, spec.start.target, run, deck) };
    }
    fresh.start.deck = deck.to_vec();
    fresh
}

/// `k` hands you'd hold (`hand_size` cards of a deck of `n`, in the order drawn), the same
/// for the same `salt` (a consumable's game order): what a consumable is valued on when no
/// hand is on screen.
fn sample_hands(n: usize, hand_size: i64, k: usize, seed: u64, salt: u64) -> Vec<Vec<usize>> {
    let mut r = crate::engine::Rng::new(seed ^ 0x4a4d ^ salt.wrapping_mul(0x9e37_79b9));
    (0..k)
        .map(|_| {
            let mut all: Vec<usize> = (0..n).collect();
            (0..(hand_size.max(1) as usize).min(n)).map(|_| all.remove(r.below(all.len()))).collect()
        })
        .collect()
}

/// The cards to use a consumable's effect on (its `outcomes`, each with its chance: one, certain,
/// for most; Aura's edition is random: `engine::consumable::card_outcomes`), among those at
/// `hand` in `deck` it can go on (`consumable::can_target`): every set its game data allows
/// (`min..=max` cards; Death's pairs both ways) and no target; sets that leave the same decks
/// count once (the fewest cards kept, and one without `avoid` if any). Chosen by `compare::race`
/// on the deck projection, a set's value on a round being its outcomes' values on that round,
/// weighted by their chances; on rounds of their own (after the `value::TAROT_ROUNDS` a pick is
/// then valued on, so its luck doesn't inflate its value). `None` if there's no set.
fn target_race(
    lr: &value::LongRun,
    outcomes: &[(f64, crate::engine::consumable::CardEffect)],
    min: usize,
    max: usize,
    deck: &[Card],
    hand: &[usize],
    avoid: Option<usize>,
) -> Option<TargetRanking> {
    target_race_priced(lr, outcomes, min, max, deck, hand, avoid, UsePrice::default())
}

/// What a target search's use costs or lasts beyond the deck it leaves (`target_race_priced`)
#[derive(Debug, Clone, Copy, PartialEq)]
struct UsePrice {
    /// Every set but no target is worth this share of its deck's value (DNA: the hand a copy
    /// spends that round)
    factor: f64,
    /// The share of the run its Blue Seal planets come for (a change made later in the run
    /// makes them only from then on)
    planets_share: f64,
    /// The first round raced on (after the rounds the pick is valued on)
    from: usize,
    /// Not using it keeps something for later (a consumable stays held): on a tie with no
    /// target, the status quo is kept (D8). A chance that's gone if unused (DNA's round) takes
    /// the leader.
    keeps: bool,
}

impl Default for UsePrice {
    fn default() -> UsePrice {
        UsePrice { factor: 1.0, planets_share: 1.0, from: value::TAROT_ROUNDS, keeps: true }
    }
}

/// `target_race` where a use is priced (`UsePrice`)
#[allow(clippy::too_many_arguments)]
fn target_race_priced(
    lr: &value::LongRun,
    outcomes: &[(f64, crate::engine::consumable::CardEffect)],
    min: usize,
    max: usize,
    deck: &[Card],
    hand: &[usize],
    avoid: Option<usize>,
    price: UsePrice,
) -> Option<TargetRanking> {
    target_race_budget(lr, outcomes, min, max, deck, hand, avoid, price, (TARGET_FIRST, TARGET_MAX), &[])
}

/// A set of targets (deck indices) in one draw of the face-down cards (`draw`: each one's deck
/// index and the deck card it is in that draw, `tarot_values`' `down_draws`): the cards drawn in
/// place of the face-down ones
fn drawn_targets(set: &[usize], draw: &[(usize, usize)]) -> Vec<usize> {
    set.iter().map(|&i| draw.iter().find(|x| x.0 == i).map_or(i, |x| x.1)).collect()
}

/// Whether a set holds a face-down card (one `draws` draws)
fn touches(set: &[usize], draws: &[Vec<(usize, usize)>]) -> bool {
    draws.first().is_some_and(|d| set.iter().any(|i| d.iter().any(|x| x.0 == *i)))
}

/// The deck `effect` on `set` leaves in one draw of the face-down cards (`drawn_targets`); in a
/// draw where a card drawn can't take it (Aura on one with an edition, card.lua
/// `Card:can_use_consumeable`), the game doesn't let it be used: the deck as it is
fn drawn_apply(effect: crate::engine::consumable::CardEffect, deck: &[Card], set: &[usize], draw: &[(usize, usize)]) -> Vec<Card> {
    use crate::engine::consumable;
    let t = drawn_targets(set, draw);
    if t.iter().all(|&i| consumable::can_target(effect, &deck[i])) { consumable::apply(effect, deck, &t) } else { deck.to_vec() }
}

/// Whether `effect` can go on deck card `i` and you can tell what it would become
/// (`consumable::outcome_shown`: not a new enhancement on a Stone card); a face-down one
/// (`draws`) when one of what it could be can take it
fn targetable(effect: crate::engine::consumable::CardEffect, deck: &[Card], i: usize, draws: &[Vec<(usize, usize)>]) -> bool {
    use crate::engine::consumable;
    match touches(&[i], draws) {
        true => draws.iter().map(|d| &deck[drawn_targets(&[i], d)[0]]).any(|c| consumable::can_target(effect, c) && consumable::outcome_shown(effect, c)),
        false => consumable::can_target(effect, &deck[i]) && consumable::outcome_shown(effect, &deck[i]),
    }
}

/// `target_race_priced` on `rounds`: its first batch and cap. `draws`: what the face-down cards
/// in `hand` could be (`tarot_values`' `down_draws`; none: every card is the one it is): a set
/// that holds one is played round by round on each of its draws in turn
/// (`LongRun::deck_rounds`), and told apart and ordered by what's drawn, never by the
/// card it really is (gap 25).
#[allow(clippy::too_many_arguments)]
fn target_race_budget(
    lr: &value::LongRun,
    outcomes: &[(f64, crate::engine::consumable::CardEffect)],
    min: usize,
    max: usize,
    deck: &[Card],
    hand: &[usize],
    avoid: Option<usize>,
    price: UsePrice,
    rounds: (usize, usize),
    draws: &[Vec<(usize, usize)>],
) -> Option<TargetRanking> {
    use crate::engine::consumable::CardEffect;
    let hand: Vec<usize> = hand.iter().copied().filter(|&i| outcomes.iter().all(|&(_, e)| targetable(e, deck, i, draws))).collect();
    let draw = |k: usize| draws.get(k).map_or(&[][..], |d| &d[..]);
    // a set's decks per outcome: one for each draw when it holds a face-down card (round i on
    // draw i)
    let decks_of = |e: CardEffect, v: &[usize]| -> Vec<Vec<Card>> { (0..if touches(v, draws) { draws.len() } else { 1 }).map(|k| drawn_apply(e, deck, v, draw(k))).collect() };
    // the draws that differ, for telling sets apart
    let mut distinct: Vec<&Vec<(usize, usize)>> = draws.iter().collect();
    distinct.sort();
    distinct.dedup();
    let distinct = &distinct;
    let mut sets: Vec<Vec<usize>> = vec![vec![]];
    for v in subsets(&hand, min, max) {
        if outcomes.iter().any(|&(_, e)| e == CardEffect::CopyLeftToRight) && v.len() == 2 {
            sets.push(vec![v[1], v[0]]);
        }
        sets.push(v);
    }
    // (a face-down card by what the first draw has there)
    let key = |v: &[usize]| drawn_targets(v, draw(0)).iter().map(|&i| deck[i].order_key()).collect::<Vec<_>>();
    let has = |v: &[usize]| avoid.is_some_and(|a| v.contains(&a));
    sets.sort_by(|a, b| has(a).cmp(&has(b)).then(a.len().cmp(&b.len())).then_with(|| key(a).cmp(&key(b))));
    let mut decks_seen = std::collections::HashSet::new();
    sets.retain(|v| {
        let n = if touches(v, draws) { distinct.len() } else { 1 };
        let decks: Vec<_> = outcomes
            .iter()
            .flat_map(|&(_, e)| (0..n).map(move |k| drawn_apply(e, deck, v, distinct.get(k).map_or(&[][..], |x| &x[..]))))
            .map(|d| {
                let mut d: Vec<_> = d.iter().map(Card::order_key).collect();
                d.sort();
                d
            })
            .collect();
        decks_seen.insert(decks)
    });
    if sets.len() <= 1 {
        return (!sets.is_empty()).then(|| TargetRanking { samples: vec![vec![]; sets.len()], sets, as_good: 1 });
    }
    let budget = |done: usize| TARGET_BUDGET.iter().find(|b| done <= b.0).map_or(TARGET_BUDGET[TARGET_BUDGET.len() - 1].1, |b| b.1);
    let after = price.from;
    // the money a set's cards earn an ante (`LongRun::deck_income`, on this ante's plain blinds,
    // against your deck): no target keeps the deck the race is on (DNA's later rounds, a pack's
    // card added: not always yours). A race of at most `TARGET_FINALISTS` changes is run on each
    // one's own; a set's own, 96 rounds, costs six times the 16 rounds most sets are cut on, so
    // a bigger race cuts on what the effect earns over all its sets (per outcome, each round
    // dealt from one of them), then races its first (up to `TARGET_FINALISTS` changes) with no
    // target again, each on its own money, when that differs: so the pick, and whether to use it
    // at all (D8), are judged with the pick's own money
    let set_decks = |e: CardEffect, v: &[usize]| -> Vec<(f64, Vec<Card>)> {
        let ds = decks_of(e, v);
        let w = 1.0 / ds.len() as f64;
        ds.into_iter().map(|d| (w, d)).collect()
    };
    let kept = lr.deck_income(&[(1.0, deck.to_vec())], (0, 0, 0));
    let own = |g: usize| -> Vec<f64> { outcomes.iter().map(|&(_, e)| if sets[g].is_empty() { kept } else { lr.deck_income(&set_decks(e, &sets[g]), (0, 0, 0)) }).collect() };
    // the race on the sets `idx` (places in `sets`), with set g's money for outcome k
    // `income[g][k]`: the sets best first, how many are as good as the first, each one's rounds
    let rank = |idx: &[usize], income: &[Vec<f64>]| -> (Vec<usize>, usize, Vec<Vec<f64>>) {
        // no target is the status quo: never cut by the budget, and kept when the race can't
        // tell a change from it and not using it keeps something (D8)
        let status_quo = idx.iter().position(|&g| sets[g].is_empty());
        let race = compare::race_keeping(
            idx.len(),
            rounds.0,
            rounds.1,
            budget,
            |i, r| {
                let g = idx[i];
                let mut total = vec![0.0; r.len()];
                for (k, &(w, e)) in outcomes.iter().enumerate() {
                    let (v, _) = lr.deck_rounds(&decks_of(e, &sets[g]), 0.0, after + r.start..after + r.end, Some(income[g][k]), price.planets_share);
                    total.iter_mut().zip(v).for_each(|(t, x)| *t += w * x);
                }
                if !sets[g].is_empty() {
                    total.iter_mut().for_each(|t| *t *= price.factor);
                }
                total
            },
            |x| *x,
            |x| *x,
            |x, y| key(&sets[idx[y]]).cmp(&key(&sets[idx[x]])),
            // a deck's score ratio: graded, no round lost outright
            false,
            status_quo,
        );
        // (at the deadline, with the status quo still in, the advice keeps it: D8, below; the
        // note says so rather than naming the race's leader)
        let kept_quo = race.timed_out.is_some() && status_quo.is_some_and(|q| q != race.leader && race.still[q] && price.keeps);
        race.note_time_up(if kept_quo { "which cards a consumable or DNA's copy goes on (not using it kept: not told apart from it yet)" } else { "which cards a consumable or DNA's copy goes on" });
        // each set's estimate: the leader's mean plus its paired difference to the leader on
        // the rounds both were sampled on (sets cut early have fewer, other rounds than the
        // leader)
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let lead = &race.samples[race.leader];
        let estimate = |i: usize| {
            let k = race.samples[i].len().min(lead.len());
            mean(lead) + mean(&race.samples[i][..k]) - mean(&lead[..k])
        };
        let by_estimate = |a: &usize, b: &usize| estimate(*b).total_cmp(&estimate(*a)).then_with(|| key(&sets[idx[*a]]).cmp(&key(&sets[idx[*b]])));
        // as good: shown equal, or still undecided at the cap (as far as these rounds can
        // tell); at the analysis' deadline the status quo still in too (D8: a held consumable
        // isn't spent on a change not told apart from none), the other sets still in not
        // decided, below the leader
        let even = |i: usize| race.tied[i] || race.undecided[i] || (race.still[i] && Some(i) == status_quo);
        let mut as_good: Vec<usize> = (0..idx.len()).filter(|&i| i != race.leader && even(i)).collect();
        as_good.sort_by(by_estimate);
        let mut rest: Vec<usize> = (0..idx.len()).filter(|&i| i != race.leader && !even(i)).collect();
        rest.sort_by(by_estimate);
        let k = 1 + as_good.len();
        // the status quo first when it's as good as the leader and not using it keeps
        // something (D8): a change that can't be told from no change isn't made
        let first = status_quo.filter(|&q| price.keeps && q != race.leader && even(q)).unwrap_or(race.leader);
        if first != race.leader {
            as_good.retain(|&i| i != first);
            as_good.insert(0, race.leader);
        }
        let order: Vec<usize> = std::iter::once(first).chain(as_good).chain(rest).collect();
        (order.iter().map(|&i| idx[i]).collect(), k, order.iter().map(|&i| race.samples[i].clone()).collect())
    };
    let all: Vec<usize> = (0..sets.len()).collect();
    let changes = sets.iter().filter(|v| !v.is_empty()).count();
    let (order, k, samples) = if changes <= TARGET_FINALISTS {
        let income: Vec<Vec<f64>> = all.iter().map(|&g| own(g)).collect();
        rank(&all, &income)
    } else {
        let pooled: Vec<f64> = outcomes.iter().map(|&(_, e)| lr.deck_income(&sets.iter().filter(|v| !v.is_empty()).flat_map(|v| set_decks(e, v)).collect::<Vec<_>>(), (0, 0, 0))).collect();
        let shared: Vec<Vec<f64>> = sets.iter().map(|v| if v.is_empty() { vec![kept; outcomes.len()] } else { pooled.clone() }).collect();
        let (order, k, samples) = rank(&all, &shared);
        let mut last: Vec<usize> = order.iter().copied().filter(|&g| !sets[g].is_empty()).take(k.min(TARGET_FINALISTS)).collect();
        last.extend(order.iter().copied().find(|&g| sets[g].is_empty()));
        let mut income = shared;
        for &g in &last {
            income[g] = own(g);
        }
        if last.iter().all(|&g| sets[g].is_empty() || income[g] == pooled) {
            (order, k, samples)
        } else {
            // the finalists on their own money first (those as good as their first, then the
            // first race's other sets as good as its first, not raced again: still told apart
            // from none), the rest as the first race left them; each set's rounds the first
            // race's, so every two compared share one money basis
            let (o2, k2, _) = rank(&last, &income);
            let ties: Vec<usize> = order[..k].iter().copied().filter(|g| !last.contains(g)).collect();
            let rest = order[k..].iter().copied().filter(|g| !last.contains(g));
            let o: Vec<usize> = o2[..k2].iter().copied().chain(ties.iter().copied()).chain(o2[k2..].iter().copied()).chain(rest).collect();
            let by_set: std::collections::HashMap<usize, Vec<f64>> = order.into_iter().zip(samples).collect();
            let s = o.iter().map(|g| by_set[g].clone()).collect();
            (o, k2 + ties.len(), s)
        }
    };
    Some(TargetRanking { sets: order.iter().map(|&i| sets[i].clone()).collect(), as_good: k, samples })
}

/// The decks a consumable's `outcomes` leave with its targets `set`, each with its chance
fn outcome_decks(outcomes: &[(f64, crate::engine::consumable::CardEffect)], deck: &[Card], set: &[usize]) -> Vec<(f64, Vec<Card>)> {
    outcomes.iter().map(|&(w, e)| (w, crate::engine::consumable::apply(e, deck, set))).collect()
}


/// `target_race`'s result: every set, the best first, then those as good as it as far as the
/// race can tell (shown within `compare::EQUAL`, or still undecided at its cap: `as_good`
/// counts the best too), then the rest by their paired estimate against the best; and each
/// one's samples (per round, on the same rounds as the others').
struct TargetRanking {
    sets: Vec<Vec<usize>>,
    as_good: usize,
    samples: Vec<Vec<f64>>,
}

/// Every set of `min..=max` of `items` (in their order)
fn subsets(items: &[usize], min: usize, max: usize) -> Vec<Vec<usize>> {
    fn go(items: &[usize], from: usize, max: usize, cur: &mut Vec<usize>, min: usize, out: &mut Vec<Vec<usize>>) {
        if cur.len() >= min {
            out.push(cur.clone());
        }
        if cur.len() == max {
            return;
        }
        for i in from..items.len() {
            cur.push(items[i]);
            go(items, i + 1, max, cur, min, out);
            cur.pop();
        }
    }
    let mut out = vec![];
    go(items, 0, max, &mut vec![], min.max(1), &mut out);
    out
}

/// Expected next-ante reach from `cards` free random jokers (the horizon column of the pool).
fn pool_reach(pool: &[Candidate], cards: usize, rng: &mut crate::engine::Rng) -> Option<f64> {
    use crate::engine::Rolls;
    let hz = |c: &Candidate| c.reach.last().copied();
    let by: [Vec<f64>; 4] = [0u8, 1, 2, 3].map(|r| pool.iter().filter(|c| c.rarity_n == r).filter_map(hz).collect());
    let trials = 2000;
    let mut total = 0.0;
    for _ in 0..trials {
        let mut best: f64 = 0.0;
        for _ in 0..cards {
            let u = rng.unit();
            let r = if u > 0.95 { 3 } else if u > 0.7 { 2 } else { 1 };
            if !by[r].is_empty() {
                best = best.max(by[r][rng.below(by[r].len())]);
            }
        }
        total += best;
    }
    Some(total / trials as f64)
}

/// Expected win chance after seeing `cards` random shop/pack cards (each a joker with
/// probability `joker_share`), buying the best affordable joker if it beats `now`.
#[allow(clippy::too_many_arguments)]
fn expected_best(
    ctx: &Ctx,
    pool: &[Candidate],
    round: usize,
    now: f64,
    cards: usize,
    joker_share: f64,
    budget: f64,
    per_rarity: [usize; 4],
    rng: &mut crate::engine::Rng,
) -> f64 {
    use crate::engine::Rolls;
    let by_rarity: [Vec<&Candidate>; 4] = [0u8, 1, 2, 3].map(|r| pool.iter().filter(|c| c.rarity_n == r).collect());
    let trials = 4000;
    let mut total = 0.0;
    for _ in 0..trials {
        let mut best = now;
        for _ in 0..cards {
            if !rng.chance(joker_share) {
                continue;
            }
            let roll = rng.unit();
            let r = if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 };
            let list = &by_rarity[r];
            if list.is_empty() || per_rarity[r] == 0 {
                continue;
            }
            let c = list[rng.below(list.len())];
            if (c.cost as f64) <= budget {
                best = best.max(measured_p(ctx, c, round, 0.0));
            }
        }
        total += best;
    }
    total / trials as f64
}

/// Shops still to come before a target round: the current one (if you're in it) plus one
/// after each blind before it. `next_ante` adds the shop after this boss and next ante's two.
fn shops_ahead(run: &RunState, next_ante: bool) -> (bool, usize) {
    let in_shop = matches!(run.screen, crate::save::Screen::Shop) || run.screen.in_pack();
    let before_boss = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming" | "Current")).count();
    (in_shop, before_boss + if next_ante { 3 } else { 0 })
}

/// What `money` is worth in `kept`'s terms, spent shop by shop in the shops still to come
/// (`money_value_with`), from your board with your jokers `owned` to swap and each pool joker's
/// joker of yours its simulation replaced, both in `kept`'s units (`Yours`)
fn money_value(lr: &value::LongRun, pool: &[Candidate], kept: &Kept, now: f64, money: f64, next_ante: bool, (owned, replaced): &(Vec<Owned>, Vec<f64>)) -> f64 {
    money_value_with(lr, pool, kept, now, money, Shops::ahead(lr.run, next_ante), BoardChange::default().start(owned, 1.0, board_rent(lr.run), None, replaced))
}

/// Your jokers a find may take the place of on the walks from your board as it is that read a
/// value of your board's (`Kept::Weighted`), each with the pool's jokers' joker of yours their
/// simulation replaced (`replaced_ratios`), in those walks' units: at the next ante's boss a
/// share of its reach there (`reach`: each one's scores there against your board without it), in
/// the shop ranking's round its chance there, read as that ranking's survival reads it (`chance`:
/// each one's multiplier its chance without it gives on your board's scores there, under `kept`,
/// `Kept::Chances` on those scores). Empty in a first ranking's chances, which read no tarot
#[derive(Default)]
struct Yours {
    reach: (Vec<Owned>, Vec<f64>),
    chance: (Vec<Owned>, Vec<f64>),
    kept: Option<Kept<'static>>,
}


/// The rounds a spec's odds are simulated on, from `sims`: the next ante's boss on a third
/// (at least 20), its chances are only compared
fn spec_rounds(spec: &Spec, sims: usize) -> usize {
    if spec.horizon { (sims / 3).max(20) } else { sims }
}

/// The rounds your board's chance at this ante's hardest round is simulated on (the shop
/// ranking's survival rests on them)
fn now_rounds(ctx: &Ctx) -> usize {
    ctx.specs.iter().rfind(|x| !x.horizon).map_or(ctx.opts.sims, |sp| spec_rounds(sp, ctx.opts.sims))
}

/// The rounds your board's chance at the next ante's boss is simulated on
fn next_rounds(ctx: &Ctx) -> usize {
    ctx.specs.iter().find(|x| x.horizon).map_or(ctx.opts.sims, |sp| spec_rounds(sp, ctx.opts.sims))
}

/// The smallest win chance told from none on `n` simulated rounds (heuristic, in the register):
/// 3 wins. With none, a chance up to 3 in n can't be ruled out (the rule of three, as
/// `compare.rs` ties); with 1 or 2 even more.
fn three_wins(n: usize) -> f64 {
    3.0 / n.max(1) as f64
}

/// A candidate's win chance in round `i` as a gain over `none` (your board's): only when it's
/// at least 3 wins in the rounds it was simulated on there (`spec_rounds` of its count), so
/// a joker's lucky round or two isn't a joker worth buying. Every survival and expected-buy
/// estimate reads the pool through this.
fn measured_p(ctx: &Ctx, c: &Candidate, i: usize, none: f64) -> f64 {
    let n = ctx.specs.get(i).map_or(c.sims, |sp| spec_rounds(sp, c.sims));
    c.p_win.get(i).copied().filter(|&p| p >= three_wins(n)).unwrap_or(none)
}

/// Where a shop option leaves you in the shop you're in, for what its money buys after it
/// (`survival_with`): still in it (its rerolls open), out of it (leaving: only the shops after
/// a blind), or rerolling it (a reroll: the money's own chain of rerolls, this shop's next one
/// taken first, so its draw is one of the money's, never on top of them)
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Stay {
    In,
    Out,
    Reroll,
}

impl Stay {
    /// The shops the money walks through from here (`Shops::ahead`, out of this one when leaving,
    /// its next reroll taken when rerolling)
    fn shops(run: &RunState, next_ante: bool, stay: Stay) -> Shops {
        let s = Shops::ahead(run, next_ante);
        Shops { here: s.here && stay != Stay::Out, forced: (stay == Stay::Reroll) as usize, left: s.here && stay == Stay::Out, ..s }
    }

    fn of(o: &ShopOption) -> Stay {
        match o.kind.as_str() {
            // (a money card bought to hold stays too: the shop's own reroll cap, at none past its
            // free rerolls its walk taking only those (with none free, leaving's), spends here only
            // where that pays more than the money held to a shop ahead, `money_walks`)
            "leave" => Stay::Out,
            "reroll" => Stay::Reroll,
            _ => Stay::In,
        }
    }
}

/// The chance of getting through a round with the shops before it: the money spent shop by
/// shop on rerolls and the jokers they show, into your free slots or in place of the jokers
/// `from` lets go (`money_value_with`), from where `stay` leaves you in the shop you're in.
#[allow(clippy::too_many_arguments)]
fn survival_with(lr: &value::LongRun, pool: &[Candidate], kept: &Kept, now: f64, money: f64, next_ante: bool, stay: Stay, from: Start, mut gains: Option<&mut Vec<f64>>) -> f64 {
    let with = money_value_walks(lr, pool, kept, now, money, Stay::shops(lr.run, next_ante, stay), from, gains.as_deref_mut());
    // (sure whatever the shops show: the walks move nothing)
    if let Some(g) = gains.filter(|_| with >= 1.0) {
        g.clear();
    }
    with.min(1.0)
}

/// A joker on offer (`analyze`'s `offers`), as the card the shop or the open pack holds: the
/// joker (its edition, Eternal sticker, To Do List's hand: `Joker::from_save`, `from_pack`), its
/// price (a pack's pick free), its other stickers (common_events.lua `create_card`: the shop's
/// and a pack's jokers alike), what it sells for once yours (a shop's `shop_sells`, a pack's half
/// its own cost, `value::sell_value`), its saved ability (the text it's described by) and whether
/// it's a pack's pick. Read by its place, never by its key: two of one joker (Showman) or a shop's
/// and a pack's are two offers.
pub(super) struct Offer {
    pub joker: Joker,
    pub cost: i64,
    pub rental: bool,
    pub perishable: Option<i64>,
    pub sells: i64,
    pub ability: serde_json::Value,
    pub from_pack: bool,
}

/// A shop joker's sale once yours (`analyze`'s `offers`): the save's `sell_cost`, which the game
/// sets before a coupon or a tag makes it free (card.lua `Card:set_cost`), or by its cost where
/// the save gives none
fn shop_sells(j: &crate::save::JokerCard) -> i64 {
    if j.sell_value > 0 { j.sell_value } else { value::sell_value(j.cost, j.rental) }
}

/// What a shop option does to your joker row, worked out where the option is made, which knows
/// it (a joker bought and the one it replaces, a sale, a pack's pick, a consumable's effect on
/// the row, a voucher's slot): the one description the money's walk starts from (`start`)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BoardChange {
    /// Your jokers (by their place in your row) it takes off the row, sold or destroyed, or of
    /// which it leaves one the walk can't name (Ankh, Hex keep one at random): none of them is one
    /// a find may take the place of
    pub removed: Vec<usize>,
    /// The joker it puts on the row, or the one of yours it keeps of several at random (Ankh,
    /// Hex), where it's one a find may later take the place of (not an Eternal one nor a Negative
    /// one, whose sale frees no slot: card.lua `Card:can_sell_card`, `Board::sale_frees_slot`)
    pub added: Option<AddedJoker>,
    /// The free joker slots it changes
    pub slots: i64,
    /// The rent a round it adds to your board's (a rental put on the row; a Buffoon pack's picks
    /// at the stake's share of rentals) or takes off it (a rental taken off)
    pub rent: f64,
    /// What a round pays on the board it leaves more than on yours, besides the blind's reward
    /// and the interest (`LongRun::round_money_now`'s measure): a sale, or a joker bought in a
    /// free slot or in place of one of yours, the board it leaves against yours as one difference
    /// (`left_round_money`); Ankh's and Hex's row each joker's at its chance of going, Ankh's
    /// copy at the picks' mean (a heuristic). Not counted: what a Buffoon pack's pick or a joker
    /// Judgement creates pays (not seen yet)
    pub money: f64,
    /// What it changes the interest a round pays per $5 held by (To the Moon put on +1, taken off
    /// −1: card.lua `Card:add_to_deck`, `remove_from_deck`; Ankh's and Hex's row at each one's
    /// chance of going): the money's walk pays its interest at that rate (`Start::interest`)
    pub interest: f64,
}

/// `BoardChange::key`: the jokers it takes off, the one it puts on (its numbers, whether it's
/// Ankh's), the slots, and its rent, money and interest
type BoardChangeKey = (Vec<usize>, Option<([u64; 4], bool)>, i64, [u64; 3]);

/// A joker a shop option puts on your row (`BoardChange::added`): what it sells for, and its rent
/// a round, which stops with that sale
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AddedJoker {
    pub sells: f64,
    pub rent: f64,
    /// What it adds to a round's money on the board it's put on (yours without the one it
    /// replaces: `added_round_money`), which stops with that sale
    pub money: f64,
    /// What it adds to the interest rate (`BoardChange::interest`), which stops with that sale
    pub interest: f64,
    /// It's one of yours Ankh kept, its copy beside it: its scores against the board without it
    /// read with the copy still there (`BoardChange::owned`)
    pub copied: bool,
}

/// What your joker at `i` (on `base`, your board) adds to the interest a round pays per $5 held
/// (`Joker::interest_added`: To the Moon)
fn interest_of(base: &Board, i: usize) -> f64 {
    base.jokers.get(i).map_or(0.0, |j| j.interest_added() as f64)
}

/// The rent a round of a joker that is or isn't a rental (card.lua `Card:calculate_rental`)
fn rent_of(rental: bool) -> f64 {
    if rental { value::RENT_PER_ROUND } else { 0.0 }
}

impl BoardChange {
    /// A joker on offer put on your row (bought from the shop, picked from an open pack): in a
    /// free slot (a Negative brings its own: card.lua `Card:add_to_deck`), else in place of your
    /// joker at `sold` (on `base`, your board: a Negative bought keeps the slots that sale frees);
    /// `offer` the card on offer as the shop or the pack has it (`analyze`'s `offers`: the joker
    /// with its edition, Eternal sticker and To Do List's hand, whether it's a rental, what it
    /// sells for), what a round pays with it on the board measured on `lr`'s rounds (none
    /// without), the interest rate it adds or takes off (`Joker::interest_added`)
    fn joker(run: &RunState, base: &Board, offer: (&Joker, bool, i64), sold: Option<usize>, lr: Option<&value::LongRun>) -> BoardChange {
        let (j, rental, sells) = offer;
        let free = run.joker_slots - run.jokers.len() as i64;
        let negative = j.edition == Some(Edition::Negative);
        let placed = free > 0 || sold.is_some();
        let rental = (placed || negative) && rental;
        let eternal = j.eternal;
        let removed: Vec<usize> = sold.into_iter().collect();
        // (what it pays a round on your board without the one it replaces: what stops when it's sold)
        let pays = lr.filter(|_| placed || negative).map_or(0.0, |lr| lr.added_round_money(&removed, j));
        // (the board it leaves against yours, measured as one difference: `LongRun::left_round_money`)
        let money = lr.filter(|_| placed || negative).map_or(0.0, |lr| lr.left_round_money(&removed, Some(j)));
        let rate = if placed || negative { j.interest_added() as f64 } else { 0.0 };
        // (a rental sells for $1, card.lua `Card:set_cost`)
        let added = (placed && !negative && !eternal).then(|| AddedJoker { sells: if rental { 1.0 } else { sells as f64 }, rent: rent_of(rental), money: pays, interest: rate, copied: false });
        let sold_rent = sold.map_or(0.0, |i| rent_of(run.jokers.get(i).is_some_and(|j| j.rental)));
        let slots = if negative { sold.filter(|&i| i < base.jokers.len()).map_or(0, |i| base.slots_freed_by_sale(i)) } else { -((free > 0) as i64) };
        let interest = rate - sold.map_or(0.0, |i| interest_of(base, i));
        BoardChange { removed, added, slots, rent: rent_of(rental) - sold_rent, money, interest }
    }

    /// Two jokers on offer bought together (`pair_options`), each `offer` as `joker` reads one,
    /// your jokers at `sold` (on `base`, your board) sold to make room: the slots they take less
    /// those the sales free, their rent and interest less the sold ones', and what a round pays
    /// on the board they leave against yours as one difference (`left_round_money_with`). Neither
    /// is one a find may later take the place of (`added` none: a heuristic, so the walk never
    /// sells half a pair; it reads the pair low where a find would beat one of them)
    fn pair(run: &RunState, base: &Board, offers: [(&Joker, bool, i64); 2], sold: &[usize], lr: Option<&value::LongRun>) -> BoardChange {
        let negative = |j: &Joker| j.edition == Some(Edition::Negative);
        let freed: i64 = sold.iter().filter(|&&i| i < base.jokers.len()).map(|&i| base.slots_freed_by_sale(i)).sum();
        let taken = offers.iter().filter(|o| !negative(o.0)).count() as i64;
        let rent: f64 = offers.iter().map(|o| rent_of(o.1)).sum::<f64>() - sold.iter().map(|&i| rent_of(run.jokers.get(i).is_some_and(|j| j.rental))).sum::<f64>();
        let interest: f64 = offers.iter().map(|o| o.0.interest_added() as f64).sum::<f64>() - sold.iter().map(|&i| interest_of(base, i)).sum::<f64>();
        let money = lr.map_or(0.0, |lr| lr.left_round_money_with(sold, &[offers[0].0, offers[1].0]));
        let mut removed = sold.to_vec();
        removed.sort_unstable();
        BoardChange { removed, added: None, slots: freed - taken, rent, money, interest }
    }

    /// A Buffoon pack bought: its pick (not seen yet) in a free slot, selling for half the pack's
    /// price (at least $1, card.lua `Card:set_cost`), each of its `choose` picks a rental as often
    /// as the stake makes them (from stake 8: common_events.lua `create_card`)
    fn buffoon_pick(run: &RunState, cost: i64, choose: usize) -> BoardChange {
        let free = run.joker_slots - run.jokers.len() as i64;
        if free <= 0 {
            return BoardChange::default();
        }
        let one = if run.stake >= value::RENTAL_STAKE { value::RENTAL_SHARE * value::RENT_PER_ROUND } else { 0.0 };
        // (the pick on the board holds its own rent, as `joker`'s does, so a walk that sells it
        // for a find stops it; the board's the `choose` picks')
        BoardChange { removed: vec![], added: Some(AddedJoker { sells: (cost / 2).max(1) as f64, rent: one, money: 0.0, interest: 0.0, copied: false }), slots: -1, rent: choose as f64 * one, money: 0.0, interest: 0.0 }
    }

    /// Your joker at `i` sold: the slots its sale frees (`Board::slots_freed_by_sale`: none for a
    /// Negative's, a charged Invisible Joker's copy takes one), its rent and its money a round
    /// (on `lr`'s rounds, your board without it against yours: `LongRun::left_round_money`) and
    /// the interest rate it adds (To the Moon's) stopped
    fn sale(run: &RunState, base: &Board, i: usize, lr: Option<&value::LongRun>) -> BoardChange {
        let slots = if i < base.jokers.len() { base.slots_freed_by_sale(i) } else { 0 };
        BoardChange { removed: vec![i], added: None, slots, rent: -rent_of(run.jokers.get(i).is_some_and(|j| j.rental)), money: lr.map_or(0.0, |lr| lr.left_round_money(&[i], None)), interest: -interest_of(base, i) }
    }

    /// A consumable used: what it does to your row (`consumable::row_effect`; The Fool's, its copy's
    /// as its value takes it, `consumable::as_used`). A joker created
    /// takes a free slot (none free: it can't be used) and sells for what a joker of its rarity
    /// sells for on average (the game's prices, Judgement's rarities at the shop's odds); of a
    /// row that keeps one joker at random, each joker not Eternal is destroyed as often as it
    /// isn't the one kept, the rent at its expected amount (Ankh's copy pays the rent of the one
    /// it copies), and each joker of yours whose sale frees a slot a free slot or the one kept, to
    /// sell (a heuristic: which one isn't known); its money a round as its rent (each joker's on
    /// `lr`'s rounds, `owned_round_money`, summed one by one: a heuristic)
    #[cfg(test)]
    fn consumable(run: &RunState, base: &Board, data: &GameData, key: &str, lr: Option<&value::LongRun>) -> BoardChange {
        Self::consumable_selling(run, base, data, key, None, lr)
    }

    /// `consumable`, with an eligible joker at `sell` sold first to free a slot when the row is
    /// full (full-row Judgement/Wraith/Soul: `RowCreateSale`).
    fn consumable_selling(run: &RunState, base: &Board, data: &GameData, key: &str, sell: Option<usize>, lr: Option<&value::LongRun>) -> BoardChange {
        use crate::engine::consumable::{RowEffect, as_used, row_effect};
        let free = run.joker_slots - run.jokers.len() as i64;
        match row_effect(as_used(key, run.last_tarot_planet.as_deref())) {
            Some(RowEffect::Creates(rarity)) if free > 0 => {
                let mean_sale = |r: u8| {
                    let costs: Vec<f64> = data.centers.iter().filter(|c| c.set == "Joker" && c.rarity == Some(r)).map(|c| value::sell_value(c.cost, false) as f64).collect();
                    costs.iter().sum::<f64>() / costs.len().max(1) as f64
                };
                let sells = match rarity {
                    Some(r) => mean_sale(r),
                    None => (1..=3).map(|r| value::RARITY_ODDS[r] * mean_sale(r as u8)).sum(),
                };
                BoardChange { removed: vec![], added: Some(AddedJoker { sells, rent: 0.0, money: 0.0, interest: 0.0, copied: false }), slots: -1, rent: 0.0, money: 0.0, interest: 0.0 }
            }
            Some(RowEffect::Creates(rarity)) => {
                let Some(s) = sell.filter(|&i| i < run.jokers.len() && i < base.jokers.len() && !run.jokers[i].eternal && base.sale_frees_slot(i)) else {
                    return BoardChange::default();
                };
                let mean_sale = |r: u8| {
                    let costs: Vec<f64> = data.centers.iter().filter(|c| c.set == "Joker" && c.rarity == Some(r)).map(|c| value::sell_value(c.cost, false) as f64).collect();
                    costs.iter().sum::<f64>() / costs.len().max(1) as f64
                };
                let sells = match rarity {
                    Some(r) => mean_sale(r),
                    None => (1..=3).map(|r| value::RARITY_ODDS[r] * mean_sale(r as u8)).sum(),
                };
                BoardChange {
                    removed: vec![s],
                    added: Some(AddedJoker { sells, rent: 0.0, money: 0.0, interest: 0.0, copied: false }),
                    slots: base.slots_freed_by_sale(s) - 1,
                    rent: -rent_of(run.jokers[s].rental),
                    money: lr.map_or(0.0, |lr| lr.left_round_money(&[s], None)),
                    interest: -interest_of(base, s),
                }
            }
            Some(RowEffect::KeepsOne { copies }) => {
                let pick = |j: &crate::save::JokerCard| copies || j.edition.is_none();
                let picks = run.jokers.iter().filter(|j| pick(j)).count();
                // (Ankh needs a free slot for the copy: button_callbacks.lua `G.FUNCS.use_card` stops
                // on `Card:check_use`; Hex a joker without an edition)
                if picks == 0 || (copies && free <= 0) {
                    return BoardChange::default();
                }
                let destroyed = |j: &crate::save::JokerCard| if j.eternal { 0.0 } else { 1.0 - pick(j) as u8 as f64 / picks as f64 };
                // (Ankh's copy keeps the stickers of the one it copies, a rental's rent too:
                // card.lua `copy_card` copies its `ability`)
                let copied: f64 = if copies { run.jokers.iter().map(|j| rent_of(j.rental)).sum::<f64>() / picks as f64 } else { 0.0 };
                let rent: f64 = run.jokers.iter().map(|j| destroyed(j) * rent_of(j.rental)).sum::<f64>() - copied;
                // (each joker's money a round, as its rent: Ankh's copy paying what the one it copies does)
                // (an Eternal one's only read for Ankh's copy: Hex destroys none of them)
                let pays: Vec<f64> = (0..run.jokers.len()).map(|i| if copies || !run.jokers[i].eternal { lr.map_or(0.0, |lr| lr.owned_round_money(i)) } else { 0.0 }).collect();
                let copied_pays: f64 = if copies { pays.iter().sum::<f64>() / picks as f64 } else { 0.0 };
                let money = copied_pays - run.jokers.iter().zip(&pays).map(|(j, m)| destroyed(j) * m).sum::<f64>();
                // (the interest rate likewise: To the Moon's at its chance of going, Ankh's copy's
                // at the picks' mean)
                let rates: Vec<f64> = (0..run.jokers.len()).map(|i| interest_of(base, i)).collect();
                let copied_rate: f64 = if copies { (0..run.jokers.len()).filter(|&i| pick(&run.jokers[i])).map(|i| rates[i]).sum::<f64>() / picks as f64 } else { 0.0 };
                let interest = copied_rate - run.jokers.iter().zip(&rates).map(|(j, r)| destroyed(j) * r).sum::<f64>();
                // Each joker of yours whose sale frees a slot (not Eternal, not a Negative) ends
                // as one place either way: a free slot where it's destroyed, one to sell where
                // it's kept (a Negative destroyed frees none, its slot goes with it; Ankh's copy
                // takes one). Which is kept is random: it's counted as one to sell where such
                // jokers are at least half the picks, at its expected sale and rent (Hex's
                // Polychrome not in its sale; Ankh's copy, though one to sell, isn't counted)
                // (kept, a charged Invisible Joker's sale frees no slot: `Board::sale_frees_slot`)
                let sellable: Vec<usize> = (0..run.jokers.len()).filter(|&i| pick(&run.jokers[i]) && !run.jokers[i].eternal && i < base.jokers.len() && base.sale_frees_slot(i)).collect();
                let added = (2 * sellable.len() >= picks).then(|| AddedJoker {
                    sells: sellable.iter().map(|&i| run.jokers[i].sell_value as f64).sum::<f64>() / picks as f64,
                    rent: sellable.iter().map(|&i| rent_of(run.jokers[i].rental)).sum::<f64>() / picks as f64,
                    money: sellable.iter().map(|&i| pays[i]).sum::<f64>() / picks as f64,
                    interest: sellable.iter().map(|&i| rates[i]).sum::<f64>() / picks as f64,
                    copied: copies,
                });
                let places = run.jokers.iter().filter(|j| !j.eternal && j.edition != Some(Edition::Negative)).count() as i64;
                let removed = (0..run.jokers.len()).filter(|&i| !run.jokers[i].eternal).collect();
                BoardChange { removed, added, slots: places - added.is_some() as i64 - copies as i64, rent: -rent, money, interest }
            }
            _ => BoardChange::default(),
        }
    }

    /// A voucher bought: the joker slots it adds (`plan::apply_voucher` on the run: `after`) and
    /// what its hand size, hands and discards do to a round's money on your board (on `lr`'s
    /// rounds: `LongRun::more_round_money`; none without)
    fn voucher(run: &RunState, after: &RunState, lr: Option<&value::LongRun>) -> BoardChange {
        let more = (after.hand_size - run.hand_size, after.round_hands - run.round_hands, after.round_discards - run.round_discards);
        BoardChange { slots: after.joker_slots - run.joker_slots, money: lr.map_or(0.0, |lr| lr.more_round_money(more)), ..BoardChange::default() }
    }

    /// The change as a key to tell options apart by (`analyze`'s finds' cache): every field, its
    /// numbers by their bits, read through a pattern that names them all, so a field added to
    /// either struct can't be left out of the key
    fn key(&self) -> BoardChangeKey {
        let BoardChange { removed, added, slots, rent, money, interest } = self;
        let added = added.map(|a| {
            let AddedJoker { sells, rent, money, interest, copied } = a;
            ([sells.to_bits(), rent.to_bits(), money.to_bits(), interest.to_bits()], copied)
        });
        (removed.clone(), added, *slots, [rent.to_bits(), money.to_bits(), interest.to_bits()])
    }

    /// The jokers on the board it leaves a find may take the place of (`Start::owned`): yours
    /// (`yours`: each its place in your row and itself on your board) but those it takes off, and
    /// the one it puts on, its scores against that board without it: `ratio` (the board it leaves
    /// over yours) times the ratios of those it takes off (yours over yours without them), so in
    /// the unit of yours; a caller holding the joker's By Ante 8 in that unit already
    /// (`long_mult`) passes it ÷ theirs (`Spending::rerolls`)
    fn owned(&self, yours: &[(usize, Owned)], ratio: f64) -> Vec<Owned> {
        let mut out: Vec<Owned> = yours.iter().filter(|e| !self.removed.contains(&e.0)).map(|e| e.1).collect();
        if let Some(a) = self.added {
            let gone: Vec<f64> = yours.iter().filter(|e| self.removed.contains(&e.0)).map(|e| e.1.ratio).collect();
            // (Ankh's: the board without it still holds its copy, one of those it may be on
            // average)
            let copy = if a.copied && !gone.is_empty() { gone.iter().sum::<f64>() / gone.len() as f64 } else { 1.0 };
            out.push(Owned { ratio: ratio * gone.iter().product::<f64>() / copy, sells: a.sells, rent: a.rent, money: a.money, interest: a.interest });
        }
        out
    }

    /// The money's walk's start on the board it leaves: its scores ×`ratio` yours, the jokers a
    /// find may take the place of there (`owned`, from it), your board's rent a round `rent` with
    /// its change, what a round pays there more than on yours, the money card held, and each
    /// pool joker's joker of yours its simulation replaced (`replaced`: `replaced_ratios`)
    fn start<'a>(&self, owned: &'a [Owned], ratio: f64, rent: f64, card: Option<HeldMoney>, replaced: &'a [f64]) -> Start<'a> {
        Start { ratio, slots: self.slots, owned, rent: rent + self.rent, money: self.money, interest: self.interest, card, replaced }
    }
}

/// Each pool joker's joker of yours its simulation replaced on a full board
/// (`Candidate::sell_index`, `evaluate_candidate`), its scores against your board without it as
/// `owned` reads them in that round (`Owned::ratio`), 1 where it replaced none or one `owned`
/// doesn't hold (`Start::replaced`)
fn replaced_ratios(pool: &[Candidate], owned: &[(usize, Owned)]) -> Vec<f64> {
    pool.iter().map(|c| c.sell_index.and_then(|r| owned.iter().find(|e| e.0 == r)).map_or(1.0, |e| e.1.ratio)).collect()
}

/// Your jokers a find may take the place of on the money's walk past the cap (`Spending`): each
/// at `swappable` with a baseline sold, its ratio a copy of it bought in its own place over your
/// board with it sold for a typical find there (`LongRun::swap_ratios`: the unit a joker bought
/// in its place is read in, `long_mult`); its sale, rent and money in that measure already
fn swap_yours(lr: &value::LongRun, swappable: &[usize]) -> Vec<(usize, Owned)> {
    lr.swap_ratios(swappable).into_iter().map(|(i, ratio)| (i, Owned { ratio, sells: 0.0, rent: 0.0, money: 0.0, interest: 0.0 })).collect()
}

/// The rent your rentals take at each round's end (card.lua `Card:calculate_rental`)
fn board_rent(run: &RunState) -> f64 {
    run.jokers.iter().filter(|j| j.rental).count() as f64 * value::RENT_PER_ROUND
}

/// The money cards on offer worth buying to hold (`hold_plan`), by name: on the money their price
/// leaves (card.lua `Card:use_consumeable`, after `G.FUNCS.buy_from_shop` took the price) and with
/// a slot free for one, a Negative one its own (button_callbacks.lua `G.FUNCS.check_for_buy_space`;
/// bought to use now needs none); planned from the same next-ante reach (`reach`) as one you hold
fn shop_hold_plans(lr: &value::LongRun, run: &RunState, data: &GameData, pool: &[Candidate], reach: f64, yours: &Yours) -> Vec<(String, HeldMoney)> {
    run.shop
        .iter()
        .flat_map(|s| &s.other_cards)
        .filter(|c| (run.consumables.len() as i64) < run.consumable_slots + (c.edition == Some(crate::model::Edition::Negative)) as i64)
        .filter_map(|c| {
            let after_price = run.dollars - c.cost as f64;
            let p = Pays::of(data, run, &c.key).filter(|_| after_price >= 0.0)?;
            Some((c.name.clone(), hold_plan(lr, pool, reach, p, after_price, yours)?))
        })
        .collect()
}

/// Where a money consumable held to a shop ahead pays more than used now with `money` (after its
/// price, where it's bought): the shop the money's walk expects it to pay most, and what it pays
/// there on the walks' mean (`HeldMoney::about`; `money_card_pays`, from the shop you're in, as the option bought to hold walks it (`Stay::of`), through the next ante's boss, the walk spending on
/// the next ante's reach as `tarot_values` values money, from `reach_now`: your board's, the same
/// for a card held and one on offer, `shop_hold_plans`); none where no shop
/// ahead pays a dollar more than now, or with no next ante simulated
fn hold_plan(lr: &value::LongRun, pool: &[Candidate], reach_now: f64, pays: Pays, money: f64, yours: &Yours) -> Option<HeldMoney> {
    let h = lr.ctx.specs.iter().position(|x| x.horizon)?;
    let rent = board_rent(lr.run);
    // (as a share of your board's reach, from your board with your jokers to swap in that unit,
    // `Yours::reach`: what it pays reads no value, only the buys do, which a unit doesn't move)
    let r = reach_now.max(1e-9);
    let v = |c: &Candidate| c.reach.get(h).copied().unwrap_or(0.0) / r;
    let paid = money_card_pays(lr, pool, &Kept::Weighted(&v), reach_now / r, money, Stay::shops(lr.run, true, Stay::In), BoardChange::default().start(&yours.reach.0, 1.0, rent, None, &yours.reach.1), pays);
    hold_at(&paid, pays.paid(money, 0.0)).map(|(at, [about, worth])| HeldMoney { pays, at, about, worth })
}

/// The shop ahead a money card is held to, from what it'd pay at each and what that's worth as
/// money now (`money_card_pays`), and what it pays now: the first whose worth is within $0.50 of
/// the most any is worth (money sooner buys sooner: The Hermit at its cap pays the same at every
/// shop after), if that's a dollar more than now (both heuristic, in the register)
fn hold_at(paid: &[[f64; 2]], now: f64) -> Option<(usize, [f64; 2])> {
    let most = paid.iter().skip(1).map(|p| p[1]).fold(f64::NEG_INFINITY, f64::max);
    (most >= now + 1.0).then(|| paid.iter().enumerate().skip(1).find(|&(_, p)| p[1] >= most - 0.5).map(|(at, &p)| (at, p))).flatten()
}

/// A held money card's note: what it's expected to pay where it's held to
fn hold_note(run: &RunState, h: &HeldMoney) -> String {
    format!("about +${:.0} {}", h.about, shop_after(run, h.at))
}

/// The shop after the `at`th blind played from here (`HeldMoney::at`, at least 1), named by that
/// blind: "after the Big Blind", "after Ante 5's Small Blind"
fn shop_after(run: &RunState, at: usize) -> String {
    let before: Vec<&str> = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming" | "Current")).map(|b| b.slot.as_str()).collect();
    let k = at.max(1) - 1;
    let (ante, slot) = match before.get(k) {
        Some(slot) => (run.ante, *slot),
        // (past this ante's boss: the next ante's blinds, in order)
        None => {
            let r = k - before.len();
            (run.ante + (r as i64 + 2) / 3, ["Boss", "Small", "Big"][r % 3])
        }
    };
    if ante == run.ante { format!("after the {slot} Blind") } else { format!("after Ante {ante}'s {slot} Blind") }
}

/// Play styles, grouped by what each joker's own effect rewards (from its definition in
/// the game data, not from strategy guides). Jokers that help every style (plain ×Mult,
/// +Mult) aren't in any group: this compares directions, not raw power.
pub fn archetypes() -> Vec<(&'static str, &'static [&'static str], &'static [crate::engine::HandType])> {
    use crate::engine::HandType::*;
    vec![
        ("Flushes", &["j_droll", "j_crafty", "j_tribe", "j_smeared", "j_four_fingers", "j_greedy_joker", "j_lusty_joker",
            "j_wrathful_joker", "j_gluttenous_joker", "j_bloodstone", "j_onyx_agate", "j_arrowhead", "j_ancient"], &[Flush, StraightFlush, FlushHouse, FlushFive]),
        ("Pairs & sets", &["j_jolly", "j_sly", "j_duo", "j_mad", "j_clever", "j_trousers", "j_zany", "j_wily", "j_trio", "j_family"],
            &[Pair, TwoPair, ThreeOfAKind, FullHouse, FourOfAKind, FiveOfAKind]),
        ("Straights", &["j_crazy", "j_devious", "j_order", "j_runner", "j_shortcut", "j_four_fingers"], &[Straight, StraightFlush]),
        ("Held cards", &["j_raised_fist", "j_baron", "j_mime", "j_shoot_the_moon", "j_steel_joker", "j_blackboard"], &[HighCard]),
        ("Face cards", &["j_scary_face", "j_smiley", "j_sock_and_buskin", "j_photograph", "j_hanging_chad", "j_pareidolia", "j_triboulet"], &[]),
        ("Small hands", &["j_half", "j_hanging_chad", "j_splash", "j_square"], &[]),
        ("Card ranks", &["j_fibonacci", "j_hack", "j_wee", "j_walkie_talkie", "j_even_steven", "j_odd_todd", "j_scholar"], &[]),
    ]
}

fn archetype_outlook(
    ctx: &Ctx,
    run: &RunState,
    data: &GameData,
    pool: &[Candidate],
    hand_mix: &[HandShare],
) -> Option<Outlook> {
    use crate::engine::HandType;
    // Target: a plain boss two antes ahead
    let ante = run.ante + 2;
    let target = crate::save::blind_amount(ante, run.blind_scaling) * 2.0 * run.ante_scaling;
    let spec = Spec {
        label: format!("Ante {ante}"),
        blind_key: String::new(),
        blind_name: "plain boss".into(),
        start: RoundStart {
            hand: vec![],
            deck: ctx.fresh_deck.clone(),
            hand_size: run.hand_size,
            hands: run.round_hands,
            discards: run.round_discards,
            scored: 0.0,
            target,
            fresh: true,
            blind: String::new(),
            disabled: false,
            juggle: 0,
            hidden: None,
            changes: vec![],
            short: 0,
            keep_jokers: false, keep_uses: false,
            pool: None,
            ordered: false,
        },
        horizon: true,
    };
    // Comparing styles on means, not win odds, so fewer simulations are enough.
    let sims = 32;
    let reach = |b: &Board| ctx.odds_one(b, &spec, sims).1.mean / target;
    let now_reach = reach(&ctx.base);

    // Which style do your points come from now?
    let points_in = |hands: &[HandType]| -> f64 {
        hand_mix.iter().filter(|h| HandType::from_name(&h.hand).is_some_and(|t| hands.contains(&t))).map(|h| h.share).sum()
    };
    let styles_def = archetypes();
    let current = styles_def
        .iter()
        .enumerate()
        .filter(|(_, (_, _, hands))| !hands.is_empty())
        .max_by(|a, b| points_in(a.1 .2).total_cmp(&points_in(b.1 .2)))
        .map(|(i, _)| i);

    let in_pool = |k: &str| pool.iter().find(|c| c.key == k);
    let styles: Vec<Style> = par_map(&styles_def.iter().enumerate().collect::<Vec<_>>(), |(i, (name, members, _))| {
        let owned: Vec<String> =
            ctx.base.jokers.iter().filter(|j| members.contains(&j.key.as_str())).map(|j| data.name(&j.key).to_string()).collect();
        let avail: Vec<&Candidate> = members.iter().filter_map(|k| in_pool(k)).collect();
        // Add a joker: into a free slot, else in place of the non-eternal joker outside this style
        // whose removal costs least (`Ctx::removal_rank`); the board it leaves as you'd arrange
        // it (`Ctx::placed`).
        let add_to = |b: &Board, key: &str, replaced: &mut Vec<String>| -> Option<Board> {
            let j = Joker::from_key(key, data)?;
            if (b.jokers.len() as i64) < b.joker_slots {
                return Some(ctx.placed(with_joker(b, j, b.jokers.len())));
            }
            let weakest = b
                .jokers
                .iter()
                .enumerate()
                .filter(|(_, x)| !members.contains(&x.key.as_str()))
                // one of your jokers by its place (`Joker::id`), as the removal ranks are kept
                .filter(|(_, x)| (x.id as usize).checked_sub(1).and_then(|p| ctx.removal_rank.get()?.get(p)).is_some_and(|&r| r > f64::MIN))
                .min_by(|(ia, a), (ib, bb)| {
                    let rank = |x: &Joker| (x.id as usize).checked_sub(1).and_then(|p| ctx.removal_rank.get()?.get(p)).copied().unwrap_or(0.0);
                    rank(bb).total_cmp(&rank(a)).then(ia.cmp(ib))
                })
                .map(|(i, _)| i)?;
            replaced.push(data.name(&b.jokers[weakest].key).to_string());
            Some(ctx.placed(with_joker(&without(b, weakest), j, weakest)))
        };
        // Greedy: best single, then the best partner for the top few singles.
        // (each with the joker its add replaces on a full row, `add_to`)
        let mut singles: Vec<(f64, &Candidate, Vec<String>)> = avail
            .iter()
            .filter_map(|c| {
                let mut r = Vec::new();
                add_to(&ctx.base, &c.key, &mut r).map(|b| (reach(&b), *c, r))
            })
            .collect();
        singles.sort_by(|a, b| b.0.total_cmp(&a.0));
        let reach_one = singles.first().map_or(now_reach, |s| s.0);
        let mut best: Option<(f64, Vec<&Candidate>, Vec<String>)> =
            singles.first().map(|(r, c, rep)| (*r, vec![*c], rep.clone()));
        for (_, first, _) in singles.iter().take(3) {
            for second in &avail {
                if second.key == first.key {
                    continue;
                }
                let mut replaced = Vec::new();
                let Some(b1) = add_to(&ctx.base, &first.key, &mut replaced) else { continue };
                let Some(b2) = add_to(&b1, &second.key, &mut replaced) else { continue };
                let r = reach(&b2);
                if best.as_ref().is_none_or(|(br, _, _)| r > *br) {
                    best = Some((r, vec![*first, *second], replaced));
                }
            }
        }
        let (reach_two, picks, replaces) = best.unwrap_or((now_reach, vec![], vec![]));
        Style {
            name: name.to_string(),
            current: current == Some(*i),
            points_now: points_in(styles_def[*i].2),
            owned,
            add: picks.iter().map(|c| (c.name.clone(), c.per_shop.unwrap_or(0.0), c.cost)).collect(),
            replaces,
            reach_one,
            reach: reach_two,
        }
    });
    let mut styles = styles;
    styles.sort_by(|a, b| b.reach.total_cmp(&a.reach));
    Some(Outlook { target_label: format!("Ante {ante} boss"), target, now_reach, styles })
}

fn desc_ctx(run: &RunState) -> crate::describe::DescCtx {
    let t = &run.round_targets;
    let full = run.full_deck().len() as i64;
    crate::describe::DescCtx {
        probability: run.probability_normal,
        dollars: run.dollars,
        starting_deck_size: run.starting_deck_size,
        playing_cards: full,
        deck_cards: run.draw_pile.len() as i64,
        jokers: run.jokers.len() as i64,
        tarots_used: run.tarots_used,
        skips: run.skips,
        idol_rank: t.idol.map_or(String::new(), |(r, _)| rank_name(r)),
        idol_suit: t.idol.map_or(String::new(), |(_, s)| s.name().to_string()),
        castle_suit: t.castle_suit.map_or(String::new(), |s| s.name().to_string()),
        ancient_suit: t.ancient_suit.map_or(String::new(), |s| s.name().to_string()),
        mail_rank: t.mail_rank.map_or(String::new(), rank_name),
    }
}

fn rank_name(r: crate::model::Rank) -> String {
    match r.0 {
        11 => "Jack".into(),
        12 => "Queen".into(),
        13 => "King".into(),
        14 => "Ace".into(),
        n => n.to_string(),
    }
}

fn describe(key: &str, ability: &serde_json::Value, ctx: &crate::describe::DescCtx) -> Option<String> {
    crate::describe::texts()?.describe(key, ability, ctx)
}

/// A joker's size one ante (3 rounds) from now; `None` for jokers that don't grow or fade.
/// Labelled everywhere it shows. A joker a round changes: as the simulated player's rounds left
/// it (`value::Growths`). Growth from shop events as in the projection
/// (`value::LongRun::fill_long`): one of each kind you'd do anyway, plus what money held buys
/// when `board` with this joker on it spends it on that event (`value::bought_event`). Else a
/// simple stated assumption (`grow_antes`).
fn grow_one_ante(j: &Joker, growths: &value::Growths, run: &RunState, board: &Board) -> Option<(Joker, String, bool)> {
    let first = growths.checkpoints.first().copied().unwrap_or(0);
    if let Some(g) = growths.pool_after(j, first) {
        return Some(measured_label(j, g, first));
    }
    let mut with = board.clone();
    with.jokers.push(j.clone());
    let bought = value::bought_event(&with, run);
    let mut g = j.clone();
    let mut labels = vec![];
    for ev in RunEvent::ALL {
        let per = j.mult_from(ev);
        if per <= 0.0 || value::event_price(run, ev).is_none() {
            continue;
        }
        // the one done anyway (a reroll; a pack skipped gives up what it holds, so only when
        // bought); what spare money buys is the By Ante 8 projection's (`value::LongRun::fill_long`
        // weighs it against planets), not counted here
        let anyway = if ev == RunEvent::Reroll { 1.0 } else { 0.0 };
        g.grow_from(ev, anyway);
        let per_event = match ev {
            RunEvent::SkipPack => format!("+{per} Mult for each booster pack skipped instead of opened"),
            _ => format!("+{} Mult after 1 ante for the reroll you'd do anyway, +{per} for each more", per * anyway),
        };
        let money = if bought.is_some_and(|b| b.0 == ev) { "spare money buys more when By Ante 8 finds it worth more than planets" } else { "your spare money going to another joker's" };
        labels.push(format!("{per_event} ({money})"));
    }
    if !labels.is_empty() {
        return Some((g, labels.join("; "), false));
    }
    grow_antes(j, 1.0)
}

/// A pool joker as `rounds` measured rounds leave it (`grown`, from `j`; `None`: used up): its
/// label and whether it fades. Used up, it's shown with nothing left to score.
fn measured_label(j: &Joker, grown: Option<Joker>, rounds: usize) -> (Joker, String, bool) {
    let base = j.lasting();
    let gone = grown.is_none();
    let grown = grown.unwrap_or_else(|| {
        let mut g = j.clone();
        (g.kind, g.mult, g.x_mult, g.extra.chips) = (Kind::Other, 0.0, 1.0, 0.0);
        g
    });
    let now = grown.lasting();
    let label = if gone {
        "used up".to_string()
    } else {
        let mut parts = vec![];
        if (now[0] - base[0]).abs() >= 0.05 {
            parts.push(format!("{:+.1} Mult", now[0] - base[0]));
        }
        if (now[1] - base[1]).abs() >= 0.005 {
            parts.push(format!("{:+.2}×", now[1] - base[1]));
        }
        if (now[2] - base[2]).abs() >= 0.5 {
            parts.push(format!("{:+.0} Chips", now[2] - base[2]));
        }
        if parts.is_empty() {
            "no change".to_string()
        } else {
            parts.join(", ")
        }
    };
    let fades = gone || (0..3).any(|f| now[f] < base[f] - 1e-9);
    let label = format!("{label} after {rounds} rounds (as the simulated player plays them on your board, mean of {} runs)", value::GROWTH_CHAINS);
    (grown, label, fades)
}

/// How a joker grows (or fades) over `antes` antes from what neither a round nor a shop
/// event changes (labels describe one ante): a table. The jokers a round changes are measured
/// (`value::Growths`); growth from shop events is the projection's (`value::LongRun::fill_long`).
fn grow_antes(j: &Joker, antes: f64) -> Option<(Joker, String, bool)> {
    let mut g = j.clone();
    let (label, fades) = match j.key.as_str() {
        "j_hologram" => {
            g.x_mult += 0.25 * antes;
            ("+×0.25 after 1 ante, if 1 card is added to your deck".to_string(), false)
        }
        "j_constellation" => {
            g.x_mult += 0.2 * antes;
            ("+×0.2 after 1 ante, if you use 2 planets".to_string(), false)
        }
        "j_madness" => {
            g.x_mult += 1.0 * antes;
            ("+×1 after 1 ante (2 small/big blinds), but destroys a joker each time".to_string(), false)
        }
        "j_campfire" => {
            g.x_mult += 0.5;
            ("+×0.5 if you sell 2 cards before the boss (resets after it)".to_string(), false)
        }
        "j_popcorn" => {
            g.mult = (g.mult - 12.0 * antes).max(0.0);
            (format!("fades: {} Mult after 1 ante (−4 per round)", g.mult), true)
        }
        _ => return None,
    };
    Some((g, label, fades))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(key: &str) -> Joker {
        Joker::from_key(key, GameData::bundled()).unwrap()
    }

    #[test]
    fn fading_jokers_only_go_down() {
        // the table's only fader; the jokers a round changes are measured (`value::Growths`)
        for key in ["j_popcorn"] {
            let base = j(key);
            let size = |x: &Joker| x.mult + x.extra.chips + x.x_mult;
            let mut last = size(&base);
            for antes in [1.0, 2.0, 4.0, 8.0] {
                let (g, _, fades) = grow_antes(&base, antes).unwrap();
                assert!(fades, "{key} should be marked as fading");
                assert!(size(&g) <= last, "{key} grew after {antes} antes");
                last = size(&g);
            }
        }
    }

    #[test]
    fn offered_planets_leave_out_the_secret_hands_until_played() {
        // common_events.lua `get_current_pool`: Planet X, Ceres and Eris only once their hand
        // was played; the 9 others always
        let data = GameData::bundled();
        let mut b = Board::from_run(&shop_run(&[], &[]), data);
        let hands = |b: &Board| offered_planets(data, b).into_iter().map(|(_, h)| h).collect::<Vec<_>>();
        let now = hands(&b);
        assert_eq!(now.len(), 9, "{now:?}");
        assert!(!now.contains(&crate::engine::HandType::FlushFive) && now.contains(&crate::engine::HandType::Pair));
        b.levels[crate::engine::HandType::FlushFive as usize].played = 1;
        let later = hands(&b);
        assert_eq!(later.len(), 10);
        assert!(later.contains(&crate::engine::HandType::FlushFive));
    }

    #[test]
    fn a_main_hands_planet_share_is_one_in_as_many_as_the_game_offers() {
        // what Planet Merchant's extra planets and the Meteor Tag's pack give your main hand
        use crate::engine::HandType;
        let data = GameData::bundled();
        let mut b = Board::from_run(&shop_run(&[], &[]), data);
        assert!((main_planet_share(data, &b, Some(HandType::Flush)) - 1.0 / 9.0).abs() < 1e-12);
        assert_eq!(main_planet_share(data, &b, None), 0.0);
        // a secret hand's planet isn't offered until that hand is played
        assert_eq!(main_planet_share(data, &b, Some(HandType::FlushFive)), 0.0);
        b.levels[HandType::FlushFive as usize].played = 1;
        assert!((main_planet_share(data, &b, Some(HandType::FlushFive)) - 0.1).abs() < 1e-12);
        assert!((main_planet_share(data, &b, Some(HandType::Flush)) - 0.1).abs() < 1e-12);
    }

    #[test]
    fn growing_jokers_only_go_up_and_pay_to_grow_follows_spare_money() {
        // after one ante: no pack skipped for free (it gives up what the pack holds); what
        // spare money buys is the By Ante 8 projection's, which grows it with the money ($30
        // held, $5 above the line, no main hand: it can only go to events)
        let base = j("j_red_card");
        let r = shop_run(&[], &[]);
        let b = Board::from_run(&r, GameData::bundled());
        let (g, label, _) = grow_one_ante(&base, &value::Growths::none(), &r, &b).unwrap();
        assert!(g.mult == base.mult && label.contains("+3 Mult for each booster pack skipped"), "{label}");
        let owned = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        let longer = with_long_run(&owned, |lr| mults(&lr.board_with(&Gain::default()), "j_red_card")[0]);
        assert!(longer > base.mult, "{longer} by Ante 8");
    }

    /// A synthetic run in the shop: a standard deck, the given jokers (key, edition,
    /// perishable rounds left), full slots, and the given jokers for sale.
    #[test]
    fn a_whatif_plan_plays_later_rounds_with_the_hand_size_its_jokers_leave() {
        // Juggler (+1 hand size) sold: every round ahead with 7 cards, not 8; the same rounds
        // (seeds), so each blind's reach is lower. Added back as a copy: no change.
        let r = shop_run(&[("j_juggler", None, None), ("j_joker", None, None)], &[]);
        let sold = crate::whatif::run(&r, GameData::bundled(), &crate::whatif::Plan { sell: vec!["juggler".into()], ..Default::default() }, 200, 3).unwrap();
        for (now, plan) in sold.now.iter().zip(&sold.plan) {
            assert!(plan.reach < now.reach, "{}: {} vs {}", now.label, plan.reach, now.reach);
        }
        let kept = crate::whatif::Plan { jokers: Some(vec!["juggler".into(), "joker".into()]), ..Default::default() };
        let same = crate::whatif::run(&r, GameData::bundled(), &kept, 200, 3).unwrap();
        for (now, plan) in same.now.iter().zip(&same.plan) {
            assert_eq!(plan.reach, now.reach, "{}", now.label);
        }
    }

    #[test]
    fn an_owned_burglar_sets_every_fresh_blind_from_the_board_played() {
        // card.lua `calculate_joker`, `setting_blind`: Burglar takes every discard and adds 3
        // hands as each blind is set, which the save's `round_resets` (4 hands, 3 discards here)
        // never holds. Owned: every fresh round is 7 hands, 0 discards, so Banner (+Chips per
        // discard left) adds nothing; removed: the round the game resets to, not 1 hand.
        let r = shop_run(&[("j_burglar", None, None), ("j_banner", None, None), ("j_joker", None, None)], &[]);
        let data = GameData::bundled();
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck, opts: quick() };
        let fresh = RoundStart { hand: vec![], deck: ctx.fresh_deck.clone(), hand_size: r.hand_size, hands: r.round_hands, discards: r.round_discards, scored: 0.0, target: 1.0, fresh: true, ..Default::default() };
        let no_burglar = without(&ctx.base, 0);
        assert_eq!(fresh.hands_on(&ctx.base), (7, 0));
        assert_eq!(apply_mods(&fresh, &[], &[&ctx.base.jokers[0]]).hands_on(&no_burglar), (4, 3));
        assert_eq!(round_now(&r), (8, 7, 0));
        // a round in progress was set when it started, its first cards dealt or not yet
        let playing = RoundStart { hand: fresh.deck[..8].to_vec(), fresh: false, ..fresh.clone() };
        assert_eq!(playing.hands_on(&ctx.base), (4, 3));
        assert_eq!(RoundStart { fresh: false, ..fresh.clone() }.hands_on(&ctx.base), (4, 3));
        // each copy of it takes the discards and adds its hands too
        let mut copied = ctx.base.clone();
        copied.jokers.insert(0, Joker::from_key("j_blueprint", data).unwrap());
        assert_eq!(fresh.hands_on(&copied), (10, 0));
        // Banner's share of the typical hand: none with Burglar, some without it
        let no_banner = without(&ctx.base, 1);
        let all = ctx.typical(&ctx.base, &[], &[]).mean;
        assert_eq!(ctx.typical(&no_banner, &[], &[&ctx.base.jokers[1]]).mean, all);
        let both_gone = without(&no_burglar, 0);
        assert!(ctx.typical(&both_gone, &[], &[&ctx.base.jokers[0], &ctx.base.jokers[1]]).mean < ctx.typical(&no_burglar, &[], &[&ctx.base.jokers[0]]).mean);
        // the projection's round: 7 hands, 0 discards with it, the reset round without it
        with_long_run(&r, |lr| {
            let b = lr.board_with(&Gain::default());
            assert!(b.jokers.iter().any(|j| j.key == "j_burglar"));
            assert_eq!(lr.long_spec_for(&b, (0, 0, 0)).start.hands_on(&b), (7, 0));
            let sold = Board { jokers: b.jokers.iter().filter(|j| j.key != "j_burglar").cloned().collect(), ..b.clone() };
            assert_eq!(lr.long_spec_for(&sold, (0, 0, 0)).start.hands_on(&sold), (4, 3));
        });
    }

    #[test]
    fn a_deck_change_pays_what_a_round_won_pays_with_it() {
        // A deck change's money is measured as a joker's (`LongRun::deck_income`, through
        // `money_board`): on this ante's plain blinds, the rounds both decks win. A Gold card
        // pays $3 held at a won round's end (state_events.lua `end_round`), which the projected
        // rounds, played with no target and never won, never paid; Cloud 9 pays $1 a 9 in your
        // deck at a won round's end (card.lua `calculate_dollar_bonus`), the deck's 9s counted
        // (`Board::count_deck`). The same deck makes nothing.
        let mut run = shop_run(&[("j_joker", None, None)], &[]);
        run.jokers[0].eternal = true;
        let deck = |f: &dyn Fn(&mut Card)| {
            let mut d = run.full_deck();
            d.sort_by_key(Card::order_key);
            let i = d.iter().position(|c| c.rank.0 == 8 && c.enhancement.is_none()).unwrap();
            f(&mut d[i]);
            vec![(1.0, d)]
        };
        let (same, gold) = with_long_run(&run, |lr| (lr.deck_income(&deck(&|_| {}), (0, 0, 0)), lr.deck_income(&deck(&|c| c.enhancement = Some(crate::model::Enhancement::Gold)), (0, 0, 0))));
        assert_eq!(same, 0.0);
        assert!(gold > 0.0, "{gold}");
        // dealt card by card (`value::dealt_order`): your deck in another order is your deck
        // (the measure, not its shortcut), and a Gold card added pairs with your rounds too
        let (reordered, added) = with_long_run(&run, |lr| {
            let mut d = deck(&|_| {}).remove(0).1;
            d.reverse();
            let mut more = deck(&|_| {}).remove(0).1;
            let mut g = more[0];
            g.enhancement = Some(crate::model::Enhancement::Gold);
            more.push(g);
            (lr.deck_income(&[(1.0, d)], (0, 0, 0)), lr.deck_income(&[(1.0, more)], (0, 0, 0)))
        });
        assert_eq!(reordered, 0.0);
        assert!(added > 0.0, "{added}");
        let mut nine = shop_run(&[("j_cloud_9", None, None)], &[]);
        nine.jokers[0].eternal = true;
        let more_nines = with_long_run(&nine, |lr| lr.deck_income(&deck(&|c| c.rank.0 = 9), (0, 0, 0)));
        // $1 a won round, 3 rounds an ante (and what the 9 changes in how the round's played)
        assert!((more_nines - 3.0).abs() < 1.0, "{more_nines}");
    }

    #[test]
    fn a_card_added_shows_only_in_the_rounds_that_draw_it() {
        // the money rounds dealt in a given order (`RoundStart::ordered`, `play_round`): your
        // deck, and it with one card more at the bottom of the pile (drawn last), play the same
        // rounds until that card is drawn, so most rounds pay the same; shuffled again by the
        // round, the 53 cards would deal other cards on every round
        let run = shop_run(&[("j_joker", None, None)], &[]);
        let (same, all) = with_long_run(&run, |lr| {
            let (b, starts) = plain_rounds_of(lr.ctx);
            let yours = lr.ctx.fresh_deck.clone();
            let pay = (run.money_per_hand, run.money_per_discard);
            let deal = |extra: bool| {
                let yours = yours.clone();
                plain_round_cash_dealt(&b, &starts, 16, 7, pay, Some(&move |k, i| {
                    let mut o = yours.clone();
                    crate::sim::shuffle(&mut o, &mut crate::engine::Rng::new(1 + (k * 100 + i) as u64));
                    if extra {
                        o.insert(0, o[0]);
                    }
                    o
                }))
            };
            let (a, c) = (deal(false), deal(true));
            (a.iter().zip(&c).filter(|(x, y)| x == y).count(), a.len())
        });
        assert!(same * 4 >= all * 3, "{same} of {all}");
    }

    #[test]
    fn a_changed_deck_is_dealt_as_yours_card_by_card() {
        // (`value::dealt_order`): your deck in another order is dealt as yours; a card changed
        // in place (its enhancement, its suit) comes where yours did; a card added, taken out again, leaves your deal
        let mut yours = crate::bench::standard_deck();
        yours.sort_by_key(Card::order_key);
        let deal = |d: &[Card], k: usize, i: usize| value::dealt_order(d, &value::pair_decks(&yours, d), 42, k, i);
        let mut reversed = yours.clone();
        reversed.reverse();
        let mut gold = yours.clone();
        gold[7].enhancement = Some(crate::model::Enhancement::Gold);
        // a suit changed in place (The Sun), into a card your deck has too
        let mut sun = yours.clone();
        sun[7].suit = if sun[7].suit == crate::model::Suit::Hearts { crate::model::Suit::Spades } else { crate::model::Suit::Hearts };
        let mut added = yours.clone();
        added.push(gold[7]);
        for (k, i) in [(0, 0), (1, 5), (2, 31)] {
            let mine = deal(&yours, k, i);
            assert_eq!(deal(&reversed, k, i), mine);
            let changed = deal(&gold, k, i);
            let at = mine.iter().position(|c| *c == yours[7]).unwrap();
            assert_eq!(changed[at], gold[7]);
            assert_eq!(deal(&sun, k, i)[at], sun[7]);
            let mut more = deal(&added, k, i);
            let extra = more.iter().position(|c| c.enhancement.is_some()).unwrap();
            more.remove(extra);
            assert_eq!(more, mine);
        }
    }

    #[test]
    fn a_change_with_several_decks_deals_each_by_its_chance() {
        // (`value::deck_dealt`: the rounds of each blind split by the decks' chances, the split
        // turned for each blind, so up to 96 outcomes each get a round of their own)
        let decks = vec![(0.75, vec![]), (0.25, vec![])];
        for k in 0..3 {
            let second = (0..value::MONEY_ROUNDS).filter(|&i| value::deck_dealt(&decks, k, i) == 1).count();
            assert_eq!(second, value::MONEY_ROUNDS / 4);
        }
        let many: Vec<(f64, Vec<Card>)> = (0..100).map(|_| (1.0, vec![])).collect();
        let dealt: std::collections::BTreeSet<usize> = (0..3).flat_map(|k| (0..value::MONEY_ROUNDS).map(move |i| (k, i))).map(|(k, i)| value::deck_dealt(&many, k, i)).collect();
        assert_eq!(dealt.len(), 3 * value::MONEY_ROUNDS);
        assert_eq!(value::deck_dealt(&[(1.0, vec![])], 2, 5), 0);
    }

    #[test]
    fn an_eternal_slot_is_valued_against_a_strong_ante_8_board() {
        // A slot held for good (docs/design.md gap 27, `LongRun::slot_held`): your first eternal
        // is compared with a typical find, as the long run already does; a third with the third
        // weakest joker of a strong Ante 8 board. One at least that strong, a sellable one and a
        // Negative keep all of their By Ante 8; later in the run less of it is given up.
        let data = GameData::bundled();
        let mut j = Joker::from_key("j_joker", data).unwrap();
        j.eternal = true;
        let row = |owned: &[(&str, Option<Edition>, Option<i64>)], eternals: usize, ante, slots| {
            let mut r = shop_run(owned, &[]);
            (r.ante, r.joker_slots) = (ante, slots);
            for sj in r.jokers.iter_mut().take(eternals) {
                sj.eternal = true;
            }
            r
        };
        let two = [("j_joker", None, None), ("j_mr_bones", None, None)];
        with_long_run(&row(&two, 0, 2, 5), |lr| {
            assert_eq!(lr.slot_held(&j, 0.9, 0), 1.0);
            assert_eq!(lr.slot_held(&j, 2.0, 0), 1.0);
        });
        let w = value::ANTE8_SLOTS[2];
        with_long_run(&row(&two, 2, 2, 5), |lr| {
            assert!(lr.antes_left >= value::ETERNAL_FULL_ANTES);
            assert!((lr.slot_held(&j, 0.9, 0) - 1.0 / w).abs() < 1e-12);
            assert!((lr.slot_held(&j, 1.5, 0) - 1.5 / w).abs() < 1e-12);
            assert_eq!(lr.slot_held(&j, w, 0), 1.0);
            // a pair's second eternal: the fourth slot held
            assert!((lr.slot_held(&j, 0.9, 1) - 1.0 / value::ANTE8_SLOTS[3]).abs() < 1e-12);
            let sellable = Joker { eternal: false, ..j.clone() };
            assert_eq!(lr.slot_held(&sellable, 0.9, 0), 1.0);
            let negative = Joker { edition: Some(Edition::Negative), ..j.clone() };
            assert_eq!(lr.slot_held(&negative, 0.9, 0), 1.0);
            // a pair of eternals (`pair_held`): of the two ways to take the third and fourth
            // slots, the one that keeps more (here ×1.1 the third, ×2.0 the fourth: 0.611 × 0.909
            // against 1 × 0.5), whichever is listed first
            let offer = || Offer { joker: j.clone(), cost: 5, rental: false, perishable: None, sells: 2, ability: serde_json::Value::Null, from_pack: false };
            let held = |r: f64| Candidate {
                key: String::new(), name: String::new(), rarity: String::new(), cost: 5, edition: None, action: "add".into(),
                p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
                rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: None, long_held: Some(r), sell_index: None, sell_tied: vec![],
            };
            let (shop, offers) = ([held(2.0), held(1.1)], [offer(), offer()]);
            let want = 1.1 / value::ANTE8_SLOTS[2] * (2.0 / value::ANTE8_SLOTS[3]);
            assert!((pair_held(lr, &shop, &offers, [0, 1]) - want).abs() < 1e-12);
            assert!((pair_held(lr, &shop, &offers, [1, 0]) - want).abs() < 1e-12);
        });
        // at Ante 6 the antes left find less of a strong board's joker for that slot
        let late = with_long_run(&row(&two, 2, 6, 5), |lr| lr.slot_held(&j, 0.9, 0));
        assert!(late > 1.0 / w && late < 1.0, "{late}");
        // a Negative eternal you hold takes no slot of your row, and a sixth slot is one weak
        // slot more: either way the second slot held
        let second = 1.0 / value::ANTE8_SLOTS[1];
        let negative = [("j_joker", None, None), ("j_mr_bones", Some(Edition::Negative), None)];
        // (the save's `card_limit` counts the Negative's own slot: 6 on a 5-slot row)
        assert!((with_long_run(&row(&negative, 2, 2, 6), |lr| lr.slot_held(&j, 0.9, 0)) - second).abs() < 1e-12);
        assert!((with_long_run(&row(&two, 2, 2, 6), |lr| lr.slot_held(&j, 0.9, 0)) - second).abs() < 1e-12);
    }

    #[test]
    fn an_eternal_on_offer_reads_its_slot_held_for_good() {
        // What the advice reads: on a row holding two eternals at Ante 2, an eternal joker on
        // offer is the third slot held for good (`slot_held`), a pair of two eternals the third
        // and fourth (`pair_held`; which takes which: the test above)
        let data = GameData::bundled();
        let shop = |offers: &[&str], eternal: &[bool]| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_mr_bones", None, None)], offers);
            r.joker_slots = 5;
            r.dollars = 20.0;
            for sj in r.jokers.iter_mut() {
                sj.eternal = true;
            }
            for (sj, &e) in r.shop.as_mut().unwrap().jokers.iter_mut().zip(eternal) {
                sj.eternal = e;
            }
            analyze(&r, data, None, &quick())
        };
        let single = |a: &Analysis, k: &str| a.options.iter().find(|x| x.then.is_none() && x.key.as_deref() == Some(k)).and_then(|x| x.long_mult).unwrap();
        let pair = |a: &Analysis| a.options.iter().find(|x| x.then.is_some()).and_then(|x| x.long_mult).unwrap();
        let plain = shop(&["j_greedy_joker", "j_jolly"], &[false, false]);
        let held = shop(&["j_greedy_joker", "j_jolly"], &[true, true]);
        // (2026-12-11: Greedy 1.10 sellable, 0.67 eternal; Jolly 1.00, 0.54; the pair 0.75, 0.21)
        for k in ["j_greedy_joker", "j_jolly"] {
            let (s, e) = (single(&plain, k), single(&held, k));
            assert!(e < 0.7 * s, "{k}: an eternal third slot is charged below its sellable twin: {e} vs {s}");
        }
        assert!(pair(&held) < 0.4 * pair(&plain), "two eternals take the third and fourth slots: {} vs {}", pair(&held), pair(&plain));
    }

    #[test]
    fn every_money_joker_is_paid_by_the_engine_or_said_not_modelled() {
        // a joker whose game role is money is either paid by the engine on any round
        // (`engine::PAYS_MONEY`, measured as a joker's money) or labelled "not modelled" where
        // it's given up: these, and no other
        let data = GameData::bundled();
        let unpaid: Vec<&str> = data.centers.iter().filter(|c| c.set == "Joker" && economy_key(&c.key)).map(|c| c.key.as_str()).filter(|k| !crate::engine::PAYS_MONEY.contains(k)).collect();
        assert_eq!(unpaid, ["j_credit_card", "j_gift", "j_matador"].iter().copied().filter(|k| unpaid.contains(k)).collect::<Vec<_>>());
        assert_eq!(unpaid.len(), 3, "{unpaid:?}");
        assert!(crate::engine::PAYS_MONEY.iter().all(|k| economy_key(k)));
    }

    #[test]
    fn mail_in_rebate_pays_on_the_discards_of_the_board_valued() {
        // Mail-In Rebate pays $5 a discarded card of its rank (card.lua calculate_joker,
        // discard) and Burglar takes every discard as each blind is set: its money is measured
        // on the rounds of the board valued (`LongRun::money_board`), not read from a table. Mail-In
        // is eternal here, as the projection may swap a sellable one for a typical find (so are
        // the jokers beside it, kept on the board projected).
        let data = GameData::bundled();
        let bought = |key: &str| Joker::from_key(key, data).unwrap();
        let mut both = shop_run(&[("j_burglar", None, None), ("j_mail", None, None)], &[]);
        both.jokers[0].eternal = true;
        both.jokers[1].eternal = true;
        let mut mail = shop_run(&[("j_mail", None, None)], &[]);
        mail.jokers[0].eternal = true;
        // beside Burglar it pays nothing: the rounds with and without it are the same rounds
        with_long_run(&both, |lr| assert_eq!(lr.owned_money(1), 0.0));
        let alone = with_long_run(&mail, |lr| {
            let flow = |added: Option<&Joker>, more| lr.project_as(&|_| true, mail.dollars, 0.0, None, added, more).flow;
            let alone = lr.owned_money(0);
            assert!(alone > 0.0, "{alone}");
            assert!((flow(None, (0, 0, 0)) - 3.0 * alone).abs() < 1e-9);
            // a fourth discard (a Gain's, Wasteful) never costs money (Merry Andy's three more,
            // below, pay more)
            assert!(flow(None, (0, 0, 1)) >= flow(None, (0, 0, 0)));
            // a Burglar bought takes them: what it takes and the hands it adds, measured together
            // on the board it joins, so it earns less beside Mail-In than beside Mr. Bones
            let burglar = lr.added_money(&|_| true, &bought("j_burglar"), lr.antes_left);
            let bones_burglar = with_long_run(&shop_run(&[("j_mr_bones", None, None)], &[]), |lb| lb.added_money(&|_| true, &bought("j_burglar"), lb.antes_left));
            assert!(burglar < bones_burglar, "{burglar} {bones_burglar} {alone}");
            alone
        });
        // a Mail-In bought pays on the board it joins: none beside an owned Burglar
        with_long_run(&both, |lr| assert_eq!(lr.added_money(&|_| true, &bought("j_mail"), lr.antes_left), 0.0));
        // through the paths the advice takes: a Burglar bought beside Mail-In is worth what it is
        // beside a joker that neither scores nor pays (Mr. Bones): Mail-In's money there is gone
        // with the discards; a Mail-In bought earns nothing in the meantime beside a Burglar
        // (`floor_for`)
        let beside = |key: &str| {
            let mut r = shop_run(&[(key, None, None), ("j_joker", None, None)], &[]);
            r.jokers[0].eternal = true;
            r.jokers[1].eternal = true;
            with_long_run(&r, |lr| lr.long_of(&bought("j_burglar"), None, 6, false))
        };
        let (m, b) = (beside("j_mail"), beside("j_mr_bones"));
        assert!((m / b - 1.0).abs() < 1e-9, "{m} {b}");
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let floors = |r: &RunState| with_long_run_mix(r, &mix, |lr| (lr.floor_for(4, 2, false, &bought("j_mail"), None), lr.floor_for(4, 2, false, &bought("j_mr_bones"), None)));
        let (mail_floor, bones_floor) = floors(&shop_run(&[("j_burglar", None, None), ("j_joker", None, None)], &[]));
        assert_eq!(mail_floor, bones_floor);
        let (mail_floor, bones_floor) = floors(&shop_run(&[("j_joker", None, None)], &[]));
        assert!(mail_floor > bones_floor, "{mail_floor} {bones_floor}");
        // The fallback plan holds the joker as it's on offer (`analyze`'s `Offer`): To Do List
        // naming the hand you play pays while held, the game data's (no hand named) doesn't.
        // Fails if `floor_for` rebuilt the joker from its key (`analyze`'s `long_mult` passes it
        // the offer's own `Joker`, the one `long_of` reads)
        let card = crate::save::ItemCard { key: "j_todo_list".into(), name: "To Do List".into(), set: "Joker".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::json!({ "extra": { "dollars": 4, "poker_hand": "Pair" }, "to_do_poker_hand": "Pair" }) };
        let named = Joker::from_pack(&card, GameData::bundled()).unwrap();
        let (on_offer, by_key) = with_long_run_mix(&shop_run(&[("j_joker", None, None)], &[]), &mix, |lr| (lr.floor_for(4, 2, false, &named, None), lr.floor_for(4, 2, false, &bought("j_todo_list"), None)));
        assert!(on_offer > by_key, "{on_offer} {by_key}");
        // Merry Andy's 3 discards more a round: Mail-In pays more beside it
        let mut andy = shop_run(&[("j_merry_andy", None, None), ("j_mail", None, None)], &[]);
        andy.round_discards = 6;
        andy.jokers[0].eternal = true;
        andy.jokers[1].eternal = true;
        let more = with_long_run(&andy, |lr| lr.owned_money(1));
        assert!(more > alone, "{more} {alone}");
        // whatif's money rows: Mail-In sold beside Burglar changes nothing; alone, its money goes
        let sell = crate::whatif::Plan { sell: vec!["mail".into()], ..Default::default() };
        let o = crate::whatif::run(&both, data, &sell, 60, 3).unwrap();
        assert_eq!(o.money.per_round, o.money.per_round_after);
        let o = crate::whatif::run(&mail, data, &sell, 60, 3).unwrap();
        assert!(o.money.per_round > o.money.per_round_after, "{:?}", o.money);
    }

    #[test]
    fn the_bosss_rule_on_hands_and_discards_is_set_as_the_round_named_starts() {
        // blind.lua `Blind:set_blind`: The Needle leaves one hand as it's set, then Burglar's
        // `setting_blind` adds 3 and takes the discards (state_events.lua `new_round`). A blind's
        // start holds the run's `round_resets` and names its blind; `Board::at_blind_set` sets
        // both. A typical hand is a round with no boss rule, even on a board still carrying The
        // Needle in play (Acrobat's ×3 on the last hand would show its one hand).
        let r = shop_run(&[("j_burglar", None, None), ("j_acrobat", None, None)], &[]);
        let data = GameData::bundled();
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck, opts: quick() };
        let set = |b: &Board, key: &str| {
            let start = blind_from_start(key, 1.0, &r, &ctx.fresh_deck);
            assert_eq!((start.hands, start.discards), (4, 3), "{key}: the run's round_resets");
            start.hands_on(b)
        };
        let no_burglar = without(&ctx.base, 0);
        assert_eq!(set(&no_burglar, "bl_needle"), (1, 3));
        assert_eq!(set(&no_burglar, "bl_water"), (4, 0));
        assert_eq!(set(&no_burglar, "bl_big"), (4, 3));
        assert_eq!(set(&ctx.base, "bl_needle"), (4, 0));
        let mut needle = no_burglar.clone();
        needle.new_round("bl_needle");
        assert_eq!(ctx.typical(&needle, &[], &[&ctx.base.jokers[0]]).mean, ctx.typical(&no_burglar, &[], &[&ctx.base.jokers[0]]).mean);
    }

    #[test]
    fn a_fresh_round_starts_from_what_the_game_resets_before_its_blind_is_set() {
        // state_events.lua `new_round`: what lasts only a round is reset before the blind is set.
        // A typical hand on a board saved after a round of Pairs is a fresh round's, where Card
        // Sharp's ×3 (a hand already played this round) isn't on its first Pair.
        let r = shop_run(&[("j_card_sharp", None, None)], &[]);
        let data = GameData::bundled();
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: quick() };
        let mut played = ctx.base.clone();
        played.levels[crate::engine::HandType::Pair as usize].played_this_round = 3;
        assert_eq!(ctx.typical(&played, &[], &[]).mean, ctx.typical(&ctx.base, &[], &[]).mean);
        // The Manacle's round in progress with a Juggle Tag's +3, played from its start: the
        // tag's hand size, and The Manacle's −1 once, as the blind is set (the save's hand size
        // in play has it already)
        let mut m = r.clone();
        m.screen = crate::save::Screen::SelectingHand;
        m.shop = None;
        m.blinds[2].state = "Current".into();
        m.round_hand_size_delta = 3 - 1;
        m.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_manacle".into(), name: "The Manacle".into(), target: 800.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let playing = RoundStart { hand_size: m.round_hand_size(), fresh: false, blind: "bl_manacle".into(), ..blind_from_start("bl_manacle", 800.0, &m, &fresh_deck) };
        let spec = Spec { label: "This blind".into(), blind_key: "bl_manacle".into(), blind_name: "The Manacle".into(), start: playing, horizon: false };
        let again = fresh_round(&spec, &m, &fresh_deck).start;
        assert_eq!(ctx.base.at_blind_set(&again).1.hand_size, m.hand_size + 3 - 1);
        // disabled in the save (its −1 given back), it's replayed disabled, as its round was
        // (Chicot would disable it again; a sale that disabled it is on the board already)
        m.round_hand_size_delta = 3;
        m.current_blind.as_mut().unwrap().disabled = true;
        let spec = Spec { start: RoundStart { hand_size: m.round_hand_size(), disabled: true, ..spec.start.clone() }, ..spec };
        let again = fresh_round(&spec, &m, &fresh_deck).start;
        assert_eq!(ctx.base.at_blind_set(&again).1.hand_size, m.hand_size + 3);
    }

    #[test]
    fn the_pillar_played_again_from_its_start_has_this_rounds_cards_unplayed() {
        // blind.lua `Blind:set_blind` debuffs a card played this ante as The Pillar is set; a
        // card played in its round is marked (state_events.lua
        // `G.FUNCS.play_cards_from_highlighted`) but not debuffed
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        let mut cards = Card::parse_list("AS KS QH 2C").unwrap();
        (cards[0].played_this_ante, cards[0].debuff) = (true, true);
        cards[1].played_this_ante = true;
        cards[3].played_this_ante = true;
        r.draw_pile = vec![cards[0], cards[2]];
        r.discard_pile = vec![cards[1], cards[3]];
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.current_blind = Some(crate::save::CurrentBlind { key: "bl_pillar".into(), name: "The Pillar".into(), target: 800.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None });
        let marked = |r: &RunState| fresh_deck_of(r).iter().filter(|c| c.played_this_ante).map(Card::label).collect::<Vec<_>>();
        assert_eq!(marked(&r), vec!["A♠".to_string()]);
        // the replay is exact (no label) unless a hand scored and a discarded card is marked and
        // debuffed: one played before this blind and discarded, or one played this round and
        // debuffed by the blind set again
        assert!(!pillar_replay_unsure(&r));
        r.current_blind.as_mut().unwrap().scored = 300.0;
        assert!(!pillar_replay_unsure(&r), "the marked and debuffed card is in the draw pile");
        r.discard_pile[0].debuff = true;
        assert!(pillar_replay_unsure(&r));
        r.current_blind.as_mut().unwrap().scored = 0.0;
        assert!(!pillar_replay_unsure(&r), "no hand played this round: every debuffed mark is from before it");
        r.discard_pile[0].debuff = false;
        // before The Pillar is set (no debuffs yet), disabled, or another blind: as the save marks them
        r.screen = crate::save::Screen::BlindSelect;
        assert_eq!(marked(&r).len(), 3);
        r.screen = crate::save::Screen::SelectingHand;
        r.current_blind.as_mut().unwrap().disabled = true;
        assert_eq!(marked(&r).len(), 3);
        r.current_blind.as_mut().unwrap().key = "bl_hook".into();
        r.current_blind.as_mut().unwrap().disabled = false;
        assert_eq!(marked(&r).len(), 3);
    }

    #[test]
    fn the_next_antes_boss_is_drawn_from_the_bosses_the_game_allows_there() {
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        let keys = |v: Vec<&crate::data::Blind>| v.iter().map(|b| b.key.clone()).collect::<std::collections::BTreeSet<_>>();
        // at Ante 7 the next ante is the win ante: its five showdown bosses only, Violet Vessel at 6×
        r.ante = 7;
        let showdown = keys(boss_pool(&r, data, 8));
        assert_eq!(showdown, ["bl_final_acorn", "bl_final_bell", "bl_final_heart", "bl_final_leaf", "bl_final_vessel"].map(String::from).into());
        let pool = next_boss_pool(&r, data).expect("a pool at Ante 8");
        let base = crate::save::blind_amount(8, r.blind_scaling) * r.ante_scaling;
        assert_eq!(pool.iter().find(|(k, _)| k == "bl_final_vessel").unwrap().1, base * 6.0);
        // none at the win ante: the run ends with its boss
        r.ante = 8;
        r.blinds = vec![crate::save::BlindSlot { slot: "Boss".into(), key: "bl_final_vessel".into(), name: "Violet Vessel".into(), state: "Upcoming".into(), target: base * 6.0, reward: 5, skip_tag: None }];
        assert!(next_boss_pool(&r, data).is_none());
        r.blinds.clear();
        assert!(next_boss_pool(&r, data).is_none());
        // at Ante 1 only the bosses allowed there (`boss.min` 1), no showdown one
        let ante1 = keys(boss_pool(&r, data, 1));
        assert!(!ante1.is_empty() && !ante1.contains("bl_final_vessel") && !ante1.contains("bl_wall"), "{ante1:?}");
        // the least drawn so far only, the banned out
        r.bosses_used = vec![("bl_final_acorn".into(), 0), ("bl_final_bell".into(), 1), ("bl_final_heart".into(), 0), ("bl_final_leaf".into(), 0), ("bl_final_vessel".into(), 0)];
        r.banned_keys = vec!["bl_final_heart".into()];
        assert_eq!(keys(boss_pool(&r, data, 8)), ["bl_final_acorn", "bl_final_leaf", "bl_final_vessel"].map(String::from).into());
    }

    #[test]
    fn a_round_with_a_pool_meets_one_boss_by_its_seed() {
        let data = GameData::bundled();
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let b = Board::from_run(&r, data);
        let pool: std::sync::Arc<[(String, f64)]> = vec![("bl_needle".to_string(), 100.0), ("bl_final_vessel".to_string(), 600.0), ("bl_club".to_string(), 200.0)].into();
        let start = RoundStart { deck: fresh_deck_of(&r), hand_size: 8, hands: 4, discards: 3, target: 200.0, fresh: true, pool: Some(pool.clone()), ..Default::default() };
        let met: Vec<(String, f64, i64)> = (0..60).map(|seed| {
            let (bb, s) = b.at_blind_set_drawn(&start, seed);
            (bb.blind.key.clone(), s.target, s.hands)
        }).collect();
        // every boss met, each with its own target and rule; the same seed meets the same one
        for (key, target) in pool.iter() {
            assert!(met.iter().any(|(k, t, _)| k == key && t == target), "{key} not met: {met:?}");
        }
        assert!(met.iter().filter(|(k, ..)| k == "bl_needle").all(|(.., h)| *h == 1));
        // round i meets the same boss on every board (the pick reads the seed alone)
        let other = Board::from_run(&shop_run(&[("j_greedy_joker", None, None), ("j_jolly", None, None)], &[]), data);
        assert!((0..60).all(|seed| other.at_blind_set_drawn(&start, seed).0.blind.key == met[seed as usize].0));
        // set with no seed, it's the plain size it stands for
        assert_eq!(b.at_blind_set(&start).1.target, 200.0);
    }

    #[test]
    fn a_pool_of_bosses_reads_a_stronger_board_by_each_bosss_own_scores() {
        // four bosses your board beats about 90% of the time and one 3× the size it can't beat:
        // anchored at its pooled chance, a much stronger board gets past the four but not the fifth
        let st = Stats { mean: 100.0, p10: 80.0, p50: 100.0, p90: 125.0, n: 100, ..Default::default() };
        let easy = Scores::from_odds(0, 0.9, &st, 80.0).at;
        let hard = Scores::from_odds(0, 0.0, &st, 300.0).at;
        let mix = Scores::mixed(0, 0.72, &st, &[easy, easy, easy, easy, hard]);
        assert!((mix.chance(1.0) - 0.72).abs() < 1e-6, "{}", mix.chance(1.0));
        assert!(mix.chance(1.6) < 0.81 && mix.chance(1.6) > 0.79, "capped by the fifth: {}", mix.chance(1.6));
        // one lognormal through the pooled chance reads the same board near a sure pass
        assert!(Scores::from_odds(0, 0.72, &st, 100.0).chance(1.6) > 0.95);
        // the multiplier that gives a chance, back again; the slopes as the single fit's at one boss
        let x = mix.ratio_of(0.78);
        assert!((mix.chance(x) - 0.78).abs() < 1e-6, "{}", mix.chance(x));
        let one = Scores::from_odds(0, 0.4, &st, 110.0);
        let alone = Scores::mixed(0, 0.4, &st, &[one.at]);
        assert!((alone.chance(1.3) - one.chance(1.3)).abs() < 1e-4 && (alone.chance_slopes(1.3).1 - one.chance_slopes(1.3).1).abs() < 1e-6);
    }

    #[test]
    fn a_boss_reroll_is_used_on_the_boss_your_board_does_worse_against() {
        // The next ante's five bosses, four your board beats about 90% of the time and one it
        // can't: with a reroll in hand the fifth, drawn 1 time in 5, is rerolled into one of the
        // four (button_callbacks.lua `G.FUNCS.reroll_boss`), so about 90% in all
        let st = Stats { mean: 100.0, p10: 80.0, p50: 100.0, p90: 125.0, n: 100, ..Default::default() };
        let easy = Scores::from_odds(0, 0.9, &st, 80.0).at;
        let hard = Scores::from_odds(0, 0.0, &st, 300.0).at;
        let mix = Scores::mixed(0, 0.72, &st, &[easy, easy, easy, easy, hard]).with_reroll(&[], 33);
        assert!(mix.rerolls());
        assert!((mix.chance_rerolled(1.0) - 0.9).abs() < 0.01, "{}", mix.chance_rerolled(1.0));
        // never below the chance without it, and nothing gained where every boss is beaten
        for x in [0.5, 0.8, 1.0, 1.3, 2.0, 5.0] {
            assert!(mix.chance_rerolled(x) >= mix.chance(x) - 1e-9, "×{x}");
        }
        assert!((mix.chance_rerolled(1e3) - mix.chance(1e3)).abs() < 1e-6);
        // a mix of one boss has nothing to reroll into
        assert!(!Scores::mixed(0, 0.4, &st, &[easy]).with_reroll(&[], 33).rerolls());
        // bosses your board meets about alike, their chances apart by less than their rounds'
        // luck (33 rounds each): nothing gained, where the best of the noisy chances would read
        // one. Fails if a boss is rerolled wherever the others' average is above it at all
        let near: Vec<(f64, f64)> = [0.55, 0.6, 0.6, 0.65, 0.6].iter().map(|&p| Scores::from_odds(0, p, &st, 100.0).at).collect();
        let alike = Scores::mixed(0, 0.6, &st, &near).with_reroll(&[], 33);
        assert!((alike.chance_rerolled(1.0) - alike.chance(1.0)).abs() < 1e-3, "{} {}", alike.chance_rerolled(1.0), alike.chance(1.0));
        // this ante's known boss: rerolled into the others' average where it's above your
        // chance against it, kept where it's below
        let known = Scores::from_odds(0, 0.2, &st, 120.0).with_reroll(&[easy, hard], 100);
        assert!((known.chance_rerolled(1.0) - 0.45).abs() < 0.01, "{}", known.chance_rerolled(1.0));
        // (read on the grid: `MIX_POINTS`)
        assert!((known.chance_rerolled(1.6) - known.chance(1.6)).abs() < 1e-3 && known.chance(1.6) > 0.9, "{} {}", known.chance_rerolled(1.6), known.chance(1.6));
        assert!(!Scores::from_odds(0, 0.2, &st, 120.0).with_reroll(&[], 100).rerolls());
    }

    #[test]
    fn a_boss_reroll_is_usable_as_the_game_allows_it() {
        // button_callbacks.lua `G.FUNCS.reroll_boss_button`: Retcon always, Director's Cut once
        // an ante (`boss_rerolled`), a voucher an option buys as if held
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        assert!(!reroll_usable(&r, None, true) && !reroll_usable(&r, None, false));
        assert!(reroll_usable(&r, Some("v_directors_cut"), true));
        r.vouchers.push("v_directors_cut".into());
        assert!(reroll_usable(&r, None, true) && reroll_usable(&r, None, false));
        r.boss_rerolled = true;
        assert!(!reroll_usable(&r, None, true) && reroll_usable(&r, None, false));
        assert!(reroll_usable(&r, Some("v_retcon"), true));
    }

    #[test]
    fn a_find_on_a_full_row_counts_the_joker_it_replaces_once() {
        // Two slots, both full: Joker (its board ×1.2 over the board without it) and Greedy Joker
        // (×1.3). A pool joker simulated in place of Joker (`evaluate_candidate`: its long run
        // ×1.5 over your board is net of Joker, which adds 1 − 1/1.2 of your board) is given that
        // share back: put in Joker's place, the walk takes Joker off again, charging that same
        // share, and reads ×1.5; put in a free slot (a start that sold Joker), the find's own
        // gain over your board, ×1.5 with Joker's share. Fails if a full row's find is net of the
        // joker it replaces twice (×1.33), if taking Joker off charges more than its share (x − 1,
        // the queue's gap 17 card's (f): ×1.47), or if it's given back in that unit (×1.7 in a
        // free slot)
        let mut r = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None)], &[]);
        r.joker_slots = 2;
        let find = Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost: 4, edition: None, action: "replace Joker".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(1.5), long_held: None, sell_index: Some(0), sell_tied: vec![],
        };
        let pool = [find];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let own = |ratio: f64| Owned { ratio, sells: 0.0, rent: 0.0, money: 0.0, interest: 0.0 };
        let owned = [(0, own(1.2)), (1, own(1.3))];
        let yours: Vec<Owned> = owned.iter().map(|e| e.1).collect();
        let replaced = replaced_ratios(&pool, &owned);
        assert_eq!(replaced, vec![1.2]);
        with_long_run(&r, |lr| {
            let v = |replaced: &[f64]| money_value_with(lr, &pool, &Kept::Weighted(&long), 1.0, 30.0, Shops::after(1), BoardChange::default().start(&yours, 1.0, 0.0, None, replaced));
            let m = 1.0 / 1.2;
            assert!((v(&replaced) - 1.5).abs() < 1e-9, "{}", v(&replaced));
            assert!((v(&[]) - (1.5 - (1.0 - m))).abs() < 1e-9, "{}", v(&[]));
            let sold = Start { slots: 1, owned: &yours[1..], ..BoardChange::default().start(&yours, 1.0, 0.0, None, &replaced) };
            let free = money_value_with(lr, &pool, &Kept::Weighted(&long), 1.0, 30.0, Shops::after(1), sold);
            assert!((free - (1.5 + (1.0 - m))).abs() < 1e-9, "{free}");
        });
        // The chances read the same way, in their units: a joker of yours ×x is 1 − 1/x of your
        // board's scores, a pool joker ×x over your board adds x − 1 of them. Fails if the
        // share given back is the walk's other unit (x − 1)
        let st = Stats { mean: 100.0, p10: 60.0, p50: 100.0, p90: 160.0, n: 100, ..Default::default() };
        let scores = Scores::from_odds(0, 0.3, &st, 120.0);
        let found = scores.chance(1.5) - scores.chance(1.0);
        let kept = Kept::Chances(scores);
        let mut order = vec![];
        let mine: Vec<(f64, f64, bool)> = yours.iter().map(|o| kept.owned(o.ratio)).collect();
        let share: f64 = yours.iter().map(|o| 1.0 - 1.0 / o.ratio).sum();
        // (its own gain left out, so the walk's floor, the best find's own simulated gain, reads
        // nothing)
        let (_, x) = kept.given_back((0.0, 1.5), Some(1.2));
        let with = kept.together(&[mine[1], (0.0, x, false)], 1.0, share, &mut order, false);
        assert!((with - found).abs() < 1e-9, "{with} against {found}");
        let without = kept.together(&[mine[1], (0.0, 1.5, false)], 1.0, share, &mut order, false);
        assert!(without < found - 0.01, "{without} against {found}");
    }

    #[test]
    fn only_the_boss_is_rerolled_on_the_walk() {
        // The Small Blind played, then the Big Blind, then the boss, with a boss reroll in hand
        // and its $10: the chance read after the shop before the Big Blind (the Big's lift on
        // skip-or-play's play side) counts no reroll, since only a boss is rerolled
        // (button_callbacks.lua `G.FUNCS.reroll_boss`); the one after the last shop, the boss's,
        // does. Fails if the first reads the reroll
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Current", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let st = Stats { mean: 100.0, p10: 80.0, p50: 100.0, p90: 125.0, n: 100, ..Default::default() };
        let easy = Scores::from_odds(0, 0.9, &st, 80.0).at;
        let hard = Scores::from_odds(0, 0.0, &st, 300.0).at;
        let mix = Scores::mixed(0, 0.72, &st, &[easy, easy, easy, easy, hard]).with_reroll(&[], 33);
        let rerolled = mix.chance_rerolled(1.0);
        let kept = Kept::Chances(mix);
        with_long_run(&r, |lr| {
            let by = value::money_value_by_shop(lr, &[], &kept, 0.72, 20.0, Shops { prepaid: 1, ..Shops::after(2) }, Start::BOARD, None);
            assert_eq!(by.len(), 2, "{by:?}");
            assert!((by[0] - 0.72).abs() < 1e-9 && (by[1] - rerolled).abs() < 1e-6, "{by:?} {rerolled}");
        });
    }

    #[test]
    fn a_boss_reroll_counts_where_the_money_left_pays_it() {
        // No shops before the boss: with $9 the reroll can't be paid (button_callbacks.lua: $10)
        // and the chance is your board's; with $10 it's the rerolled chance
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let st = Stats { mean: 100.0, p10: 80.0, p50: 100.0, p90: 125.0, n: 100, ..Default::default() };
        let easy = Scores::from_odds(0, 0.9, &st, 80.0).at;
        let hard = Scores::from_odds(0, 0.0, &st, 300.0).at;
        let mix = Scores::mixed(0, 0.72, &st, &[easy, easy, easy, easy, hard]).with_reroll(&[], 33);
        let rerolled = mix.chance_rerolled(1.0);
        let kept = Kept::Chances(mix);
        with_long_run(&r, |lr| {
            let v = |money: f64| money_value_with(lr, &[], &kept, 0.72, money, Shops::after(0), Start::BOARD);
            assert!((v(9.0) - 0.72).abs() < 1e-9, "{}", v(9.0));
            assert!((v(10.0) - rerolled).abs() < 1e-6, "{} {rerolled}", v(10.0));
            // the shop's reroll an option makes is paid whatever is kept: from $14 with a $5
            // reroll, $9 is left and the boss stays. Fails if the walk keeping $10 skips it
            let cost = r.shop.as_ref().map_or(0, |s| s.reroll_cost) as f64;
            let forced = Shops { here: true, forced: 1, ..Shops::after(0) };
            let w = money_value_with(lr, &[], &kept, 0.72, 9.0 + cost, forced, Start::BOARD);
            assert!(cost > 0.0 && (w - 0.72).abs() < 1e-9, "${cost}: {w}");
        });
    }

    #[test]
    fn whatif_plays_the_blind_in_play_as_it_stands_before_its_cards_are_dealt() {
        // DrawToHand: the round has started (its blind set, a hand played, 300 scored) but no
        // cards are in hand yet. It's the round in progress, as in advise, not a fresh one.
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::DrawToHand;
        r.shop = None;
        r.blinds[0].state = "Current".into();
        r.hands_left = 3;
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 800.0, scored: 300.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let o = crate::whatif::run(&r, GameData::bundled(), &crate::whatif::Plan::default(), 50, 3).unwrap();
        assert_eq!(o.now[0].label, "Small Blind (in progress)");
    }

    #[test]
    fn a_whatif_plan_reports_the_money_its_jokers_make() {
        // Rocket scores nothing, so the odds can't tell it from an empty slot: the money rows
        // can. Selling it ($2 back) for the shop's Half Joker (its price): $30 → $27; sold alone,
        // Rocket's $1 a won round (a fresh one's) is gone and nothing else moves (it plays no
        // card).
        let r = shop_run(&[("j_rocket", None, None), ("j_joker", None, None)], &["j_half"]);
        let plan = crate::whatif::Plan { sell: vec!["rocket".into()], add: vec!["half_joker".into()], ..Default::default() };
        let o = crate::whatif::run(&r, GameData::bundled(), &plan, 50, 3).unwrap();
        let price = r.shop.as_ref().unwrap().jokers[0].cost as f64;
        assert_eq!(o.money.dollars, 30.0);
        assert_eq!(o.money.dollars_after, 30.0 + 2.0 - price);
        let plan = crate::whatif::Plan { sell: vec!["rocket".into()], ..Default::default() };
        let o = crate::whatif::run(&r, GameData::bundled(), &plan, 50, 3).unwrap();
        // (on the rounds won: Rocket wins none more or fewer, so exactly its $1)
        assert!((o.money.per_round - o.money.per_round_after - 1.0).abs() < 1e-9, "{:?}", o.money);
    }

    #[test]
    fn whatif_arranges_the_jokers_outside_a_blind_as_the_advice_values_them() {
        // Cavendish (×3) owned, a Joker added at the right end: outside a blind the plan's board
        // has the jokers as the advice values them (Joker first, gap 26), the same board as a
        // plan listing them so; `as_listed` keeps both boards as given
        let mut r = shop_run(&[("j_cavendish", None, None)], &["j_joker"]);
        r.joker_slots = 5;
        let data = GameData::bundled();
        let plan = |p: crate::whatif::Plan| crate::whatif::run(&r, data, &p, 60, 3).unwrap();
        let added = plan(crate::whatif::Plan { add: vec!["joker".into()], ..Default::default() });
        assert_eq!(added.jokers, vec!["Joker", "Cavendish"]);
        assert!(added.notes.is_empty() && added.arranged, "{:?}", added.notes);
        let listed = |js: &[&str]| plan(crate::whatif::Plan { jokers: Some(js.iter().map(|s| s.to_string()).collect()), as_listed: true, ..Default::default() });
        let (good, bad) = (listed(&["joker", "cavendish"]), listed(&["cavendish", "joker"]));
        assert_eq!(bad.jokers, vec!["Cavendish", "Joker"]);
        assert!(!bad.arranged);
        for (a, g, b) in added.plan.iter().zip(&good.plan).zip(&bad.plan).map(|((a, g), b)| (a, g, b)) {
            assert_eq!((a.p_win, a.reach), (g.p_win, g.reach), "{}", a.label);
            assert!(g.reach > b.reach, "{}: {} against {}", a.label, g.reach, b.reach);
        }
        // the same jokers listed the other way round arranged alike
        let other = plan(crate::whatif::Plan { jokers: Some(vec!["cavendish".into(), "joker".into()]), ..Default::default() });
        assert_eq!(other.jokers, added.jokers);
    }

    fn shop_run(owned: &[(&str, Option<Edition>, Option<i64>)], for_sale: &[&str]) -> RunState {
        let data = GameData::bundled();
        let card = |key: &str, edition: Option<Edition>, perishable: Option<i64>| crate::save::JokerCard {
            key: key.into(),
            name: data.name(key).to_string(),
            edition,
            eternal: false,
            perishable,
            rental: false,
            debuff: perishable == Some(0),
            cost: data.center(key).map_or(4, |c| c.cost),
            sell_value: 2,
            ability: crate::engine::joker::ability_from_config(&data.center(key).unwrap().config),
            pending_tag_edition: None,
        };
        let mut r: RunState = serde_json::from_value(serde_json::json!({
            "seed": "T", "won": false, "game_version": "", "screen": "shop", "stake": 1, "deck": "Red Deck",
            "ante": 2, "win_ante": 8, "blind_scaling": 1, "ante_scaling": 1.0, "round": 4, "dollars": 30.0,
            "interest_amount": 1, "interest_cap": 25, "money_per_hand": 1.0, "base_reroll_cost": 5, "skips": 0, "hands_played": 0,
            "tarots_used": 0, "starting_deck_size": 52, "most_played_hand": "", "hands_left": 4, "discards_left": 3,
            "round_hands": 4, "round_discards": 3, "hand_size": 8, "joker_slots": owned.len(), "consumable_slots": 2, "probability_normal": 1.0,
            "jokers": [], "consumables": [], "hand": [], "draw_pile": [], "discard_pile": [], "hand_levels": {}, "blinds": [],
            "current_blind": null, "shop": null, "open_pack": [], "vouchers": [], "tags": [],
            "round_targets": {"ancient_suit": null, "castle_suit": null, "idol": null, "mail_rank": null},
            "used_jokers": [], "pool_flags": [], "banned_keys": [],
            "shop_rates": {"joker": 20.0, "tarot": 4.0, "planet": 4.0, "spectral": 0.0, "playing_card": 0.0, "slots": 2},
            "snapshot": {"path": "x", "live": false, "age_secs": null, "caveats": []}
        }))
        .unwrap();
        r.screen = crate::save::Screen::Shop;
        r.draw_pile = crate::bench::standard_deck();
        r.jokers = owned.iter().map(|(k, e, p)| card(k, *e, *p)).collect();
        let blind = |slot: &str, key: &str, target: f64| crate::save::BlindSlot {
            slot: slot.into(), key: key.into(), name: data.blinds.iter().find(|b| b.key == key).map_or(String::new(), |b| b.name.clone()),
            state: "Upcoming".into(), target, reward: 4, skip_tag: None,
        };
        r.blinds = vec![blind("Small", "bl_small", 800.0), blind("Big", "bl_big", 1200.0), blind("Boss", "bl_wall", 3200.0)];
        r.shop = Some(crate::save::Shop {
            jokers: for_sale.iter().map(|k| card(k, None, None)).collect(),
            other_cards: vec![],
            boosters: vec![],
            vouchers: vec![],
            reroll_cost: 5,
            free_rerolls: 0,
        });
        r
    }

    #[test]
    fn two_jokers_on_screen_are_one_option_bought_together() {
        let data = GameData::bundled();
        let pair = |a: &Analysis| a.options.iter().filter(|o| o.then.is_some()).cloned().collect::<Vec<_>>();
        // two free slots, $30: both bought, none sold, the two slots taken
        let mut r = shop_run(&[("j_joker", None, None)], &["j_cavendish", "j_gros_michel"]);
        r.joker_slots = 3;
        let a = analyze(&r, data, None, &quick());
        let p = pair(&a);
        assert_eq!(p.len(), 1, "{:?}", a.options.iter().map(|o| &o.label).collect::<Vec<_>>());
        let (o, t) = (&p[0], p[0].then.as_ref().unwrap());
        assert_eq!((o.label.as_str(), o.key.as_deref(), t.key.as_str(), o.kind.as_str()), ("Cavendish + Gros Michel", Some("j_cavendish"), "j_gros_michel", "joker"));
        assert_eq!((o.cost, o.sell_index, t.sell_index), (data.center("j_cavendish").unwrap().cost + data.center("j_gros_michel").unwrap().cost, None, None));
        assert_eq!((o.board.slots, o.board.removed.clone(), o.board.added), (-2, vec![], None), "{:?}", o.board);
        assert!(o.rank.is_some() && o.long_mult.is_some_and(|m| m > 0.0) && o.next_p.is_some() && o.note.contains("heuristic"), "{o:?}");
        assert!(a.heuristics.contains(&PAIR_NOTE), "{:?}", a.heuristics);
        // the long run with both jokers above either one's alone on the same board (×3 and +15 Mult)
        let single = |k: &str| a.options.iter().find(|x| x.then.is_none() && x.key.as_deref() == Some(k)).and_then(|x| x.long_mult).unwrap();
        assert!(o.long_mult.unwrap() > single("j_cavendish").max(single("j_gros_michel")), "{:?} {} {}", o.long_mult, single("j_cavendish"), single("j_gros_michel"));
        // "as if bought" makes both steps: both on the row, both prices paid
        let (bought, said) = crate::plan::apply(&r, &a, data, std::slice::from_ref(&o.label));
        assert_eq!((bought.jokers.len(), bought.dollars, bought.shop.as_ref().map_or(9, |s| s.jokers.len())), (3, r.dollars - o.cost as f64, 0), "{said:?}");
        // a full row: the perished joker is always one of the two sold (with one other: both here)
        let mut full = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, Some(0))], &["j_cavendish", "j_gros_michel"]);
        full.joker_slots = 2;
        let a = analyze(&full, data, None, &quick());
        let p = pair(&a);
        assert_eq!(p.len(), 1);
        let mut sold: Vec<usize> = [p[0].sell_index, p[0].then.as_ref().unwrap().sell_index].into_iter().flatten().collect();
        sold.sort_unstable();
        assert_eq!((sold, p[0].board.slots), (vec![0, 1], 0), "{:?}", p[0]);
        // no room the sales can make (an eternal one can't be sold): no pair
        full.jokers[0].eternal = true;
        assert!(pair(&analyze(&full, data, None, &quick())).is_empty());
        // one free slot, two of yours that could go: one sold, which one raced (a typical
        // joker, Joker, against one that pays only on Diamonds, Greedy Joker)
        let mut one = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None)], &["j_cavendish", "j_gros_michel"]);
        one.joker_slots = 3;
        let a = analyze(&one, data, None, &quick());
        let p = pair(&a);
        assert_eq!(p.len(), 1);
        let sold: Vec<usize> = [p[0].sell_index, p[0].then.as_ref().unwrap().sell_index].into_iter().flatten().collect();
        assert_eq!((sold.len(), p[0].board.slots, p[0].board.removed.len()), (1, -1, 1), "{:?}", p[0]);
        assert!(p[0].sell_index.is_none(), "the free slot is used first, the sale made for the second buy: {:?}", p[0]);
        // a Negative brings its slot: the same row, nothing sold
        one.shop.as_mut().unwrap().jokers[1].edition = Some(Edition::Negative);
        let p = pair(&analyze(&one, data, None, &quick()));
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].sell_index, p[0].then.as_ref().unwrap().sell_index, p[0].board.slots), (None, None, -1), "{:?}", p[0]);
        // nor the money for both
        let mut poor = shop_run(&[("j_joker", None, None)], &["j_cavendish", "j_gros_michel"]);
        poor.joker_slots = 3;
        poor.dollars = 8.0;
        assert!(pair(&analyze(&poor, data, None, &quick())).is_empty());
    }

    #[test]
    fn a_shops_first_ranking_has_the_finished_numbers_and_changes_nothing() {
        let data = GameData::bundled();
        let caught: std::sync::Arc<std::sync::Mutex<Vec<Analysis>>> = Default::default();
        let into = caught.clone();
        let with_first = Options { first: Some(FirstSink(std::sync::Arc::new(move |a| into.lock().unwrap().push(a)))), ..quick() };
        let plain = |a: &Analysis| {
            let mut v = serde_json::to_value(a).unwrap();
            for k in ["elapsed_ms", "steps_ms"] {
                v.as_object_mut().unwrap().remove(k);
            }
            v
        };
        let option = |o: &ShopOption| {
            let mut v = serde_json::to_value(o).unwrap();
            v.as_object_mut().unwrap().remove("tied");
            v
        };
        // $30, the interest line $25: below the planet-level cap ($55)
        let r = shop_run(&[("j_joker", None, None)], &["j_greedy_joker", "j_jolly"]);
        let full = analyze(&r, data, None, &with_first);
        assert_eq!(plain(&full), plain(&analyze(&r, data, None, &quick())), "the finished analysis is the same with a first ranking asked for");
        let first = caught.lock().unwrap().pop().expect("a first ranking below the cap");
        assert!(first.options.iter().any(|o| o.kind == "joker"), "{:?}", first.options.iter().map(|o| &o.label).collect::<Vec<_>>());
        for o in &first.options {
            let f = full.options.iter().find(|f| f.label == o.label).unwrap_or_else(|| panic!("{}: not a finished option", o.label));
            assert_eq!(option(o), option(f), "{}", o.label);
        }
        assert!(first.pending.contains(&"reroll".to_string()), "{:?}", first.pending);
        assert!(full.options.iter().all(|f| first.options.iter().any(|o| o.label == f.label) || first.pending.contains(&f.label)));
        // past the cap, none
        let mut rich = r.clone();
        rich.dollars = 80.0;
        analyze(&rich, data, None, &with_first);
        assert!(caught.lock().unwrap().is_empty(), "no first ranking past the cap");
    }

    fn quick() -> Options {
        Options { sims: 60, screen_sims: 20, hand_samples: 80, seed: 7, rescue_top: 2, quick: false, reference: false, judge: vec![], judge_rounds: 0, judge_chain: 0, progress: None, first: None }
    }

    fn shop_action(owned: &[(&str, Option<Edition>, Option<i64>)], buy: &str) -> String {
        let a = analyze(&shop_run(owned, &[buy]), GameData::bundled(), None, &quick());
        a.shop.iter().find(|c| c.key == buy).unwrap().action.clone()
    }

    /// `order_search`'s order for `owned` (keys) on a shop board with `slots` joker slots
    fn searched(owned: &[&str], slots: i64) -> Option<(Vec<usize>, f64)> {
        let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = owned.iter().map(|&k| (k, None, None)).collect();
        let mut r = shop_run(&jokers, &[]);
        r.joker_slots = slots;
        order_search(&Board::from_run(&r, GameData::bundled()), &fresh_deck_of(&r), &r, 7, false, true).map(|f| (f.advice, f.gain))
    }

    #[test]
    fn a_swap_puts_x_mult_after_plus_mult() {
        // Selling the weak Joker frees the left slot; Cavendish (×3) must still go last: outside
        // a blind the board the swap leaves is valued as you'd arrange it (gap 26), so the swap
        // is named by the joker sold alone, and that board has Cavendish last
        let action = shop_action(&[("j_joker", None, None), ("j_joker", Some(Edition::Holo), None)], "j_cavendish");
        assert_eq!(action, "replace Joker");
        let r = shop_run(&[("j_joker", None, None), ("j_joker", Some(Edition::Holo), None)], &[]);
        let data = GameData::bundled();
        let ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: true, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck_of(&r), opts: quick() };
        let b = ctx.placed(with_joker(&without(&ctx.base, 0), Joker::from_key("j_cavendish", data).unwrap(), 0));
        assert_eq!(b.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), vec!["j_joker", "j_cavendish"]);
        // in a blind, as it was put
        let ctx = Ctx { arrange: false, ..ctx };
        let b = ctx.placed(with_joker(&without(&ctx.base, 0), Joker::from_key("j_cavendish", data).unwrap(), 0));
        assert_eq!(b.jokers[0].key, "j_cavendish");
    }

    #[test]
    fn the_order_search_puts_plus_mult_before_x_mult() {
        let (order, gain) = searched(&["j_cavendish", "j_joker"], 2).unwrap();
        assert_eq!(order, vec![1, 0]);
        assert!(gain > ORDER_GAIN, "{gain}");
        // Misprint's Mult is rolled (its floor is 0, which no order would move)
        assert_eq!(searched(&["j_cavendish", "j_misprint"], 2).unwrap().0, vec![1, 0]);
        // seven jokers whose place matters: swaps of two from two fixed starts
        let (order, gain) = searched(&["j_cavendish", "j_joker", "j_joker", "j_joker", "j_joker", "j_joker", "j_joker"], 7).unwrap();
        assert_eq!(order.last(), Some(&0), "{order:?}");
        assert!(gain > ORDER_GAIN, "{gain}");
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..7).collect::<Vec<_>>());
    }

    #[test]
    fn the_order_search_arranges_the_same_jokers_alike_however_theyre_listed() {
        // Plays, ties and the swaps' start read the jokers as they are, never where they're
        // listed (gap 26): the same jokers in any listing are valued on the same board, and a
        // board arranged so is searched again to itself. +Mult, ×Mult, a conditional pair, a
        // copy joker, a chips-only joker (Banner: its place changes no score) and two alike
        let data = GameData::bundled();
        let check = |owned: &[(&str, Option<Edition>)], slots: i64| {
            let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = owned.iter().map(|&(k, e)| (k, e, None)).collect();
            let mut r = shop_run(&jokers, &[]);
            r.joker_slots = slots;
            let deck = fresh_deck_of(&r);
            let base = Board::from_run(&r, data);
            let valued = |b: &Board| order_search(b, &deck, &r, 7, false, false).map_or(b.clone(), |f| in_order(b.clone(), &f.valued));
            let row = |b: &Board| b.jokers.iter().map(joker_order_key).collect::<Vec<_>>();
            let first = valued(&base);
            let mut listing: Vec<usize> = (0..base.jokers.len()).collect();
            let mut rng = crate::engine::Rng::new(11);
            for k in 0..6 {
                if k == 0 {
                    listing.reverse();
                } else {
                    sim::shuffle(&mut listing, &mut rng);
                }
                assert_eq!(row(&valued(&in_order(base.clone(), &listing))), row(&first), "{listing:?}");
            }
            let again = order_search(&first, &deck, &r, 7, false, true).unwrap();
            assert_eq!(row(&in_order(first.clone(), &again.valued)), row(&first), "searched again");
            assert!(again.gain.abs() < 1e-12, "{}", again.gain);
        };
        check(&[("j_cavendish", None), ("j_joker", None), ("j_jolly", None), ("j_joker", Some(Edition::Holo)), ("j_banner", None), ("j_joker", None)], 6);
        check(&[("j_blueprint", None), ("j_cavendish", None), ("j_joker", None), ("j_banner", None), ("j_gros_michel", None)], 5);
        // past `ORDER_FULL`: the swaps of two, from the same two starts
        check(&[("j_cavendish", None), ("j_joker", None), ("j_jolly", None), ("j_joker", Some(Edition::Holo)), ("j_gros_michel", None), ("j_half", None), ("j_joker", Some(Edition::Polychrome))], 7);
    }

    #[test]
    fn a_joker_another_acts_on_is_placed_by_what_it_does_there() {
        // Baseball Card's ×1.5 comes as each Uncommon joker scores (card.lua `other_joker`), so
        // Arrowhead (chips only, Uncommon) goes after the +Mult it then multiplies; alone its place
        // changes no score (LK1JWUX3's boards moved 25-150% with the listing, gap 26)
        let data = GameData::bundled();
        let j = |k: &str| Joker::from_key(k, data).unwrap();
        assert!(!place_matters(&[j("j_arrowhead"), j("j_joker")], 0));
        assert!(place_matters(&[j("j_arrowhead"), j("j_joker"), j("j_baseball")], 0));
        let (order, gain) = searched(&["j_arrowhead", "j_joker", "j_baseball"], 3).unwrap();
        let at = |k: usize| order.iter().position(|&i| i == k).unwrap();
        assert!(at(1) < at(0), "Joker before Arrowhead: {order:?}");
        assert!(gain > ORDER_GAIN, "{gain}");
    }

    #[test]
    fn a_polychrome_joker_goes_after_a_mult_the_deals_score_nothing_from() {
        // a Polychrome edition's ×1.5 comes at the joker's turn: a chips-only Arrowhead with it is
        // a ×Mult (its place matters), and on the deals' tie with a +Mult that adds nothing yet
        // (Red Card at +0, no pack skipped) it goes after it, as a ×Mult of its own does (gap 26)
        let data = GameData::bundled();
        for listed in [[("j_arrowhead", Some(Edition::Polychrome)), ("j_red_card", None)], [("j_red_card", None), ("j_arrowhead", Some(Edition::Polychrome))]] {
            let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = listed.iter().map(|&(k, e)| (k, e, None)).collect();
            let r = shop_run(&jokers, &[]);
            let found = order_search(&Board::from_run(&r, data), &fresh_deck_of(&r), &r, 7, false, true).unwrap();
            let red = listed.iter().position(|&(k, _)| k == "j_red_card").unwrap();
            assert_eq!(found.valued[0], red, "{listed:?}: {:?}", found.valued);
            assert!(found.gain.abs() < 1e-12, "a tie on the deals: {}", found.gain);
        }
    }

    #[test]
    fn a_scoring_pass_that_asks_no_roll_scores_the_same_at_the_ceiling() {
        // `FloorAsked`: Joker on a pair asks no roll, so the ceiling (`Lucky`) is the floor and
        // the order search scores it once; Misprint's +Mult and a Lucky card ask one
        let data = GameData::bundled();
        let score = |keys: &[&str], hand: &str, rolls: &mut dyn crate::engine::Rolls| {
            let mut b = Board::empty();
            b.jokers = keys.iter().map(|k| crate::engine::joker::Joker::from_key(k, data).unwrap()).collect();
            crate::engine::score(&b, &Card::parse_list(hand).unwrap(), &[], rolls, false).score
        };
        let mut asked = FloorAsked(false);
        let floor = score(&["j_joker"], "AS AH", &mut asked);
        assert!(!asked.0);
        assert_eq!(floor, score(&["j_joker"], "AS AH", &mut crate::engine::Lucky));
        for (keys, hand) in [(&["j_misprint"][..], "AS AH"), (&["j_joker"][..], "AS:lucky AH")] {
            let mut asked = FloorAsked(false);
            score(keys, hand, &mut asked);
            assert!(asked.0, "{keys:?} {hand}");
        }
    }

    #[test]
    fn the_chained_bosses_play_each_rounds_jokers_arranged_however_listed() {
        // the shop judge's chained rounds (`whatif::chained`) arrange each round's row as the
        // advice values a board outside a blind: Cavendish listed before Joker plays as Joker
        // before Cavendish, the same odds round by round (gap 26)
        let data = GameData::bundled();
        let odds = |listed: [&str; 2]| {
            let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = listed.iter().map(|&k| (k, None, None)).collect();
            let r = shop_run(&jokers, &[]);
            let legs = vec![listed.iter().map(|&k| data.name(k).to_string()).collect::<Vec<_>>(); 8];
            crate::whatif::chained(&r, data, &legs, 300, 11).unwrap().rounds
        };
        let (a, b) = (odds(["j_cavendish", "j_joker"]), odds(["j_joker", "j_cavendish"]));
        assert!(a.iter().any(|(_, p)| *p > 0.02 && *p < 0.98), "a round the order can move: {a:?}");
        assert_eq!(a, b);
    }

    #[test]
    fn a_joker_that_pays_late_in_the_round_goes_after_the_mult_it_multiplies() {
        // Card Sharp's ×3 needs the hand played before in the round, Acrobat's the last hand:
        // neither pays on a round's first hand, so on it alone their place showed nothing and
        // the jokers sorted by what they are put them first (BAVANG03's boss 74% -> 54%)
        for late in ["j_card_sharp", "j_acrobat"] {
            for listed in [[late, "j_joker"], ["j_joker", late]] {
                let (order, _) = searched(&listed, 2).unwrap();
                let joker = listed.iter().position(|&k| k == "j_joker").unwrap();
                assert_eq!(order[0], joker, "{listed:?}: {order:?}");
            }
        }
    }

    #[test]
    fn a_times_mult_joker_goes_after_the_plus_mult_where_its_place_shows_nothing_else() {
        // Mystic Summit's +15 (no discard left) against Cavendish's ×3, whose key sorts first; a
        // ×1 Hit the Road (order-free now, it grows only in the round) after Joker on the board
        // valued, however they're listed
        for (plus, times) in [("j_mystic_summit", "j_cavendish"), ("j_joker", "j_hit_the_road")] {
            for listed in [[plus, times], [times, plus]] {
                let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = listed.iter().map(|&k| (k, None, None)).collect();
                let mut r = shop_run(&jokers, &[]);
                r.joker_slots = 2;
                let f = order_search(&Board::from_run(&r, GameData::bundled()), &fresh_deck_of(&r), &r, 7, false, true).unwrap();
                let p = listed.iter().position(|&k| k == plus).unwrap();
                assert_eq!(f.valued[0], p, "{listed:?}: {:?}", f.valued);
            }
        }
        // Loyalty Card off its count (×1 at both moments) beside Swashbuckler's +Mult, whose key
        // sorts after it: the ×Mult goes after however they're listed, and the order advice from
        // either row names that order on the tie (gain 0: "keep the order" below `ORDER_GAIN`)
        for listed in [["j_loyalty_card", "j_swashbuckler"], ["j_swashbuckler", "j_loyalty_card"]] {
            let jokers: Vec<(&str, Option<Edition>, Option<i64>)> = listed.iter().map(|&k| (k, None, None)).collect();
            let mut r = shop_run(&jokers, &[]);
            r.joker_slots = 2;
            let f = order_search(&Board::from_run(&r, GameData::bundled()), &fresh_deck_of(&r), &r, 7, false, true).unwrap();
            let swash = listed.iter().position(|&k| k == "j_swashbuckler").unwrap();
            assert_eq!(f.valued[0], swash, "{listed:?}: {:?}", f.valued);
            assert_eq!(f.advice[0], swash, "{listed:?}: {:?}", f.advice);
            assert!(f.gain.abs() < 1e-12, "{}", f.gain);
        }
        // Blueprint copies Card Sharp's ×3 (paid on the round's last hand) over Joker's +4 where
        // it rests: each hand moves it for that hand (gap 37), so its resting places are worth
        // the same and the tie goes to the one worth most as the jokers rest; but beside Burglar
        // it rests copying its +3 hands at the blind's start, and still moves to Joker each hand
        let (order, _) = searched(&["j_blueprint", "j_joker", "j_card_sharp"], 3).unwrap();
        let at = |k: usize| order.iter().position(|&i| i == k).unwrap();
        assert_eq!(at(0) + 1, at(2), "Blueprint just left of Card Sharp: {order:?}");
        for listed in [["j_blueprint", "j_joker", "j_burglar"], ["j_blueprint", "j_burglar", "j_joker"], ["j_joker", "j_burglar", "j_blueprint"]] {
            let (order, _) = searched(&listed, 3).unwrap();
            let at = |k: &str| order.iter().position(|&i| listed[i] == k).unwrap();
            assert_eq!(at("j_blueprint") + 1, at("j_burglar"), "{listed:?}: Blueprint just left of Burglar: {order:?}");
        }
    }

    #[test]
    fn the_order_advice_keeps_your_row_where_moving_scores_nothing_more() {
        // two +Mult before a ×Mult score the same in either order: the advice names no move,
        // however they're listed; the ×Mult listed first is moved, the +Mult kept in their order
        for listed in [["j_joker", "j_gros_michel", "j_cavendish"], ["j_gros_michel", "j_joker", "j_cavendish"]] {
            let (order, gain) = searched(&listed, 3).unwrap();
            assert_eq!(order, vec![0, 1, 2], "{listed:?}");
            assert!(gain.abs() < 1e-12, "{gain}");
        }
        let (order, gain) = searched(&["j_cavendish", "j_gros_michel", "j_joker"], 3).unwrap();
        assert_eq!(order[2], 0, "{order:?}");
        assert!(gain > ORDER_GAIN, "{gain}");
    }

    #[test]
    fn a_copy_joker_is_placed_beside_what_it_copies_best() {
        // BAVANG23's Ante 4 shop (gap 26): Blueprint at the right end copies nothing and fills
        // Joker Stencil's empty slot; as you'd arrange them it copies Stencil
        let (order, _) = searched(&["j_fibonacci", "j_stencil", "j_popcorn", "j_blueprint"], 5).unwrap();
        let at = |k: usize| order.iter().position(|&i| i == k).unwrap();
        assert_eq!(at(3) + 1, at(1), "Blueprint just left of Stencil: {order:?}");
        // the hands the blind's start gives count in an order's worth: Blueprint at the right end
        // copies nothing, beside Burglar it copies its +3 hands (4 + 3 + 3 against 4 + 3)
        let (order, gain) = searched(&["j_burglar", "j_blueprint"], 2).unwrap();
        assert_eq!(order, vec![1, 0]);
        assert!((gain - 3.0 / 7.0).abs() < 1e-9, "{gain}");
        // Ceremonial Dagger eats the joker to its right as a blind is set (not modelled): it and
        // its neighbour stay where they sit
        let (order, _) = searched(&["j_blueprint", "j_ceremonial", "j_cavendish", "j_joker"], 4).unwrap();
        assert_eq!(&order[1..3], &[1, 2], "{order:?}");
    }

    #[test]
    fn an_arranged_analysis_names_your_jokers_where_they_sit() {
        // The same jokers in two orders are the same board as you'd arrange them: every option
        // and swap the same, the jokers' list, sales and their places as each run holds them
        let data = GameData::bundled();
        let r = shop_run(&[("j_joker", None, None), ("j_cavendish", None, None), ("j_joker", Some(Edition::Holo), None)], &["j_jolly"]);
        let mut s = r.clone();
        s.jokers.reverse();
        let (a, b) = (analyze(&r, data, None, &quick()), analyze(&s, data, None, &quick()));
        for (x, run) in [(&a, &r), (&b, &s)] {
            assert_eq!(x.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), run.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>());
            assert!(x.options.iter().any(|o| o.sell_index.is_some()));
            for o in x.options.iter().filter(|o| o.sell_index.is_some()) {
                let i = o.sell_index.unwrap();
                assert_eq!(o.sell_key.as_deref(), Some(run.jokers[i].key.as_str()), "{}", o.label);
                if o.label.contains("(place") {
                    assert!(o.label.ends_with(&format!("(place {})", i + 1)), "{}", o.label);
                }
            }
            for c in x.shop.iter().chain(&x.rescue).chain(&x.pool).filter(|c| c.sell_index.is_some()) {
                assert_eq!(c.action, format!("replace {}", data.name(&run.jokers[c.sell_index.unwrap()].key)));
                assert!(c.sell_tied.iter().all(|&t| t < run.jokers.len() && Some(t) != c.sell_index));
            }
        }
        // (the same: the order search reads the jokers as they are, never where they're listed,
        // so both runs are analysed on the same board, gap 26)
        let by_label = |x: &Analysis| -> Vec<(String, f64)> {
            let label = |l: &str| l.split(" (place ").next().unwrap_or(l).to_string();
            let mut v: Vec<(String, f64)> = x.options.iter().map(|o| (label(&o.label), o.rank.unwrap_or(0.0))).collect();
            v.sort_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)));
            v
        };
        let near = |x: f64, y: f64| (x - y).abs() <= 1e-6 * x.abs().max(y.abs()).max(1e-9);
        let (la, lb) = (by_label(&a), by_label(&b));
        assert!(la.len() == lb.len() && la.iter().zip(&lb).all(|(x, y)| x.0 == y.0 && near(x.1, y.1)), "{la:?}\n{lb:?}");
        // the shop's, the pool's and the rescue's chances too, and on a third listing
        let mut t = r.clone();
        t.jokers.rotate_left(1);
        let c = analyze(&t, data, None, &quick());
        assert_eq!(by_label(&c).len(), la.len());
        assert!(by_label(&c).iter().zip(&la).all(|(x, y)| x.0 == y.0 && near(x.1, y.1)), "{:?}\n{la:?}", by_label(&c));
        let chances = |x: &Analysis| -> Vec<(String, Vec<f64>)> {
            let mut v: Vec<(String, Vec<f64>)> = x.shop.iter().chain(&x.pool).chain(&x.rescue).map(|c| (c.key.clone(), c.p_win.clone())).collect();
            v.sort_by(|p, q| p.0.cmp(&q.0));
            v
        };
        for other in [&b, &c] {
            let (x, y) = (chances(&a), chances(other));
            assert!(!x.is_empty() && x.len() == y.len(), "{x:?}\n{y:?}");
            assert!(x.iter().zip(&y).all(|(p, q)| p.0 == q.0 && p.1.iter().zip(&q.1).all(|(u, w)| near(*u, *w))), "{x:?}\n{y:?}");
        }
        assert!(!a.order.as_ref().unwrap().is_current || !b.order.as_ref().unwrap().is_current);
    }

    #[test]
    fn in_a_blind_the_jokers_are_valued_as_youd_arrange_them() {
        let mut r = shop_run(&[("j_cavendish", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KS QS 9C 7H 5D 3S 2S").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 3000.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        // (the order search runs in a blind too since gap 37)
        assert!(a.steps_ms.iter().any(|(s, _)| s == "arrange"));
        let order = a.order.unwrap();
        assert!(!order.is_current && order.order == vec!["Joker".to_string(), "Cavendish".to_string()], "{order:?}");
    }

    #[test]
    fn under_amber_acorn_no_order_is_named() {
        // Amber Acorn turns the jokers face down and shuffles them as the blind is set (blind.lua
        // `Blind:set_blind`): no order search runs and no order is named, the board valued as it
        // sits (gap 37's review, R4). Fails while `analyze_as_given` falls back to `best_order`
        // there (the same board as above names Joker before Cavendish outside it)
        let mut r = shop_run(&[("j_cavendish", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KS QS 9C 7H 5D 3S 2S").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.blinds[2].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_final_acorn".into(), name: "Amber Acorn".into(), target: 3000.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        assert!(!r.jokers_seen());
        let a = analyze(&r, GameData::bundled(), None, &Options { quick: true, ..quick() });
        assert!(a.order.is_none(), "{:?}", a.order);
        assert!(!a.steps_ms.iter().any(|(s, _)| s == "arrange"));
    }

    #[test]
    fn the_order_advice_names_a_copy_jokers_better_resting_place() {
        // BAVANG01-7 a3-r4's shop (gap 37's review, R1): Blueprint at the right end copies nothing.
        // Moved before each hand it copies what scores most wherever it rests, so every order's
        // hands score the same, but a player who leaves it where it rests (the bot, until it
        // moves its jokers per play) has it copy nothing: the order advice names a resting place
        // beside a joker, its gain counted as the jokers rest and said so. Fails while the
        // advice keeps the row on the hands' tie.
        let owned: Vec<(&str, Option<Edition>, Option<i64>)> = ["j_wrathful_joker", "j_photograph", "j_order", "j_blueprint"].iter().map(|&k| (k, None, None)).collect();
        let mut r = shop_run(&owned, &[]);
        r.joker_slots = 5;
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let o = a.order.unwrap();
        assert!(!o.is_current && o.as_they_rest && o.gain >= ORDER_GAIN, "{o:?}");
        assert_ne!(o.order.last().map(String::as_str), Some("Blueprint"), "{o:?}");
        // from the resting place it names, no move is left to name
        let at = |n: &str| owned.iter().position(|j| GameData::bundled().name(j.0) == n).unwrap();
        let moved: Vec<(&str, Option<Edition>, Option<i64>)> = o.order.iter().map(|n| owned[at(n)]).collect();
        let mut r = shop_run(&moved, &[]);
        r.joker_slots = 5;
        let again = analyze(&r, GameData::bundled(), None, &quick()).order.unwrap();
        assert!(again.is_current && !again.as_they_rest, "{again:?}");
    }

    #[test]
    fn a_perished_joker_is_sold_first() {
        // Mr. Bones and the perished Scary Face both score 0: the perished one goes.
        let action = shop_action(&[("j_mr_bones", None, None), ("j_scary_face", None, Some(0)), ("j_joker", Some(Edition::Holo), None)], "j_cavendish");
        assert!(action.starts_with("replace Scary Face"), "{action}");
        // A perished money joker pays nothing: it goes, not the scoring joker beside it
        let action = shop_action(&[("j_golden", None, Some(0)), ("j_joker", None, None)], "j_cavendish");
        assert!(action.starts_with("replace Golden Joker"), "{action}");
    }

    /// The joker `offer` replaces on a board of `owned`, the boss's target `target` (and the full
    /// simulation count, so the race between the swaps can separate them)
    fn sold_for(owned: &[(&str, Option<Edition>, Option<i64>)], offer: &str, target: f64) -> Candidate {
        let mut r = shop_run(owned, &[offer]);
        r.blinds.last_mut().unwrap().target = target;
        let a = analyze(&r, GameData::bundled(), None, &Options { sims: 300, ..quick() });
        a.shop.into_iter().find(|c| c.key == offer).unwrap()
    }

    #[test]
    fn the_joker_given_up_is_chosen_by_what_it_leaves_the_run_not_by_its_name() {
        // Golden Joker pays $4 a round (the long run's money), Credit Card neither scores nor
        // pays: Credit Card goes, though neither scores a point
        let c = sold_for(&[("j_golden", None, None), ("j_credit_card", None, None), ("j_joker", None, None)], "j_cavendish", 3200.0);
        assert!(c.action.starts_with("replace Credit Card"), "{}", c.action);
        // Mr. Bones' save gets you through a boss you lose about half the time by a little
        // (Jolly Joker bought, 5,500 to beat): he stays and the Joker goes. On a boss you always
        // beat his save never comes into play: he goes.
        let owned = [("j_mr_bones", None, None), ("j_joker", None, None), ("j_joker", Some(Edition::Holo), None)];
        let c = sold_for(&owned, "j_jolly", 5500.0);
        assert!(c.action.starts_with("replace Joker"), "{}", c.action);
        let c = sold_for(&owned, "j_cavendish", 3200.0);
        assert!(c.action.starts_with("replace Mr. Bones"), "{}", c.action);
    }

    #[test]
    fn a_save_counts_in_the_shop_rankings_survival() {
        // Mr. Bones and Credit Card neither score nor pay, a slot free, a boss the board loses
        // about half the time by a little, no money: Mr. Bones' save counts in his survival through the
        // rounds ahead (this ante's, then the next ante's boss given it's spent or not), so he
        // ranks above Credit Card; on the board without him nothing changes
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", Some(Edition::Holo), None)], &["j_mr_bones", "j_credit_card"]);
        r.joker_slots += 1;
        // (no money: the shops ahead can't lift both to a sure pass)
        r.dollars = 0.0;
        r.blinds.last_mut().unwrap().target = 5500.0;
        let a = analyze(&r, GameData::bundled(), None, &Options { sims: 300, ..quick() });
        let pos = |label: &str| a.options.iter().position(|o| o.label == label).unwrap();
        let (bones, card) = (&a.options[pos("Mr. Bones")], &a.options[pos("Credit Card")]);
        assert!(bones.survive.unwrap() > card.survive.unwrap() + 0.05, "survival: Mr. Bones {:?}, Credit Card {:?}", bones.survive, card.survive);
        assert!(pos("Mr. Bones") < pos("Credit Card"), "{:?}", a.options.iter().map(|o| (&o.label, o.rank)).collect::<Vec<_>>());
        assert!(!card.note.contains("save counted"), "{}", card.note);
    }

    #[test]
    fn swaps_the_rounds_cant_tell_apart_are_reported_as_ties() {
        // Two Credit Cards (neither scores nor pays): selling either leaves the same board, so the
        // race reports the other as a tie, never ranked by noise
        let c = sold_for(&[("j_credit_card", None, None), ("j_credit_card", None, None), ("j_joker", None, None)], "j_cavendish", 3200.0);
        let sold = c.sell_index.expect("a joker sold");
        assert!(sold < 2 && c.sell_tied == vec![1 - sold], "{:?} {:?}", c.sell_index, c.sell_tied);
        assert!(c.note.as_deref().is_some_and(|n| n.contains("as good")), "{:?}", c.note);
    }

    #[test]
    fn the_joker_given_up_is_picked_by_the_rounds_not_by_its_hand_score() {
        // Burglar scores nothing in a hand (+3 hands a round, every discard taken), Wee Joker
        // next to nothing (+8 Chips per 2 scored, from 0): by the typical hand Burglar is the one
        // to give up, by the round it's Wee Joker. On a boss that Burglar, Joker and Jolly Joker
        // beat about half the time, both the screen (every pool joker) and the full pass (Jolly
        // Joker on offer) give up Wee.
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_burglar", None, None), ("j_joker", None, None), ("j_wee", None, None)], &["j_jolly"]);
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let start = blind_from_start("bl_big", 1e15, &r, &fresh_deck);
        let probe = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: quick() };
        let spec = Spec { label: "Boss".into(), blind_key: "bl_big".into(), blind_name: "Boss".into(), start, horizon: false };
        let bought = with_joker(&without(&probe.base, 2), Joker::from_key("j_jolly", data).unwrap(), 2);
        let target = probe.odds_one(&bought, &spec, 120).1.mean;
        r.blinds = vec![crate::save::BlindSlot { slot: "Boss".into(), key: "bl_big".into(), name: "Boss".into(), state: "Select".into(), target, reward: 5, skip_tag: None }];
        let a = analyze(&r, data, None, &quick());
        let weakest = |c: &Candidate| c.action.split(',').next().unwrap_or("").to_string();
        assert!(a.shop.iter().all(|c| weakest(c) == "replace Wee Joker"), "{:?}", a.shop.iter().map(|c| &c.action).collect::<Vec<_>>());
        let screened: Vec<&Candidate> = a.pool.iter().filter(|c| !c.precise).collect();
        assert!(!screened.is_empty() && screened.iter().all(|c| weakest(c) == "replace Wee Joker"), "{:?}", screened.iter().map(|c| &c.action).collect::<Vec<_>>());
    }

    #[test]
    fn options_rank_by_surviving_times_the_long_run() {
        let opt = |label: &str, p: f64, long: Option<f64>| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None, label: label.into(), kind: "tarot".into(), cost: 0, p_win: p, note: String::new(), money_after: 0.0,
            interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: long, key: None, desc: None,
        };
        // safe round: the long run decides (0.79 × 1.75 beats 0.92 × 0.99)
        let mut v = vec![opt("pack", 0.92, Some(0.99)), opt("immolate", 0.79, Some(1.75))];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(v[0].label, "immolate");
        // a round at real risk: the win chance decides (0.9 × 1.0 beats 0.3 × 1.5)
        let mut v = vec![opt("greedy", 0.3, Some(1.5)), opt("safe", 0.9, None)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(v[0].label, "safe");
        // within noise: 0.984 × 1.09 vs 0.993 × 1.00 isn't a tie, but 0.99 vs 0.985 is
        let mut v = vec![opt("noise", 0.993, None), opt("keeper", 0.984, Some(1.09))];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(v[0].label, "keeper");
        assert!(!v[1].tied);
        // within 3% (`SHOP_TIE`: these carry no rounds): a tie, keeping your money first, and
        // shown as one
        let mut v = vec![opt("tarot", 0.90, None), ShopOption { kind: "leave".into(), ..opt("next round", 0.89, None) }, opt("pack", 0.80, None)];
        rank_options(&mut v, 0.5, 300, 300);
        let shown: Vec<(&str, bool)> = v.iter().map(|o| (o.label.as_str(), o.tied)).collect();
        assert_eq!(shown, [("next round", false), ("tarot", true), ("pack", false)]);
        // a round at low odds is ranked as any: ties shown
        let leave = |p: f64| ShopOption { kind: "leave".into(), ..opt("next round", p, None) };
        let mut v = vec![opt("a", 0.10, None), opt("b", 0.099, None)];
        rank_options(&mut v, 0.5, 300, 300);
        assert!(v[1].tied);
        // a round lost whatever you pick (under 3 wins in its 300 rounds): what each option
        // leaves you ranks them, not the score it reaches; a reroll that only gets closer and
        // costs money in the long run stays below keeping your money
        let reroll = ShopOption { kind: "reroll".into(), reach: Some(0.45), ..opt("reroll", 0.0, Some(0.9)) };
        let mut v = vec![reroll.clone(), leave(0.0), ShopOption { reach: Some(0.4), ..opt("long run", 0.005, Some(1.2)) }];
        rank_options(&mut v, 0.38, 300, 300);
        let labels: Vec<&str> = v.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["long run", "next round", "reroll"]);
        assert!(v[0].beats_keep == Some(true) && v[2].beats_keep == Some(false), "{:?}", v.iter().map(|o| o.beats_keep).collect::<Vec<_>>());
        // (clearly below keeping your money, not in its tie: without the floor both are none)
        assert!(!v[2].tied);
        // one that lifts the chance clear of none still leads for it, whatever it costs, though
        // it gets less close to the score than the reroll
        let mut v = vec![leave(0.0), ShopOption { reach: Some(0.3), ..opt("rescue", 0.12, Some(0.9)) }, reroll];
        rank_options(&mut v, 0.38, 300, 300);
        assert_eq!(v[0].label, "rescue");
        // the next ante's boss out of reach (100 rounds): one option winning 2 there (no more
        // than chance) doesn't rank the rest by tie-breaks, keeping your money first
        let next = |label: &str, kind: &str, p: f64, next: f64, long: f64| ShopOption { kind: kind.into(), survive_next: Some(next), ..opt(label, p, Some(long)) };
        let mut v = vec![
            next("next round", "leave", 0.90, 0.0, 1.0),
            next("golden", "joker", 0.987, 0.0, 1.0),
            next("gros michel", "joker", 0.987, 0.02, 1.12),
        ];
        rank_options(&mut v, 0.5, 300, 100);
        let labels: Vec<&str> = v.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["gros michel", "golden", "next round"]);
        // above that (6 of 100) it counts, and the rest still rank by this ante and the long run
        v[0].survive_next = Some(0.06);
        rank_options(&mut v, 0.5, 300, 100);
        let labels: Vec<&str> = v.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["gros michel", "golden", "next round"]);
        // hopeless for every option: the same order as without the factor
        for o in v.iter_mut() {
            o.survive_next = Some(0.01);
        }
        v.push(next("long shot", "joker", 0.95, 0.0, 1.3));
        rank_options(&mut v, 0.5, 300, 100);
        let labels: Vec<&str> = v.iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["long shot", "gros michel", "golden", "next round"]);
    }

    #[test]
    fn an_open_packs_skip_gives_way_in_its_tie_to_a_pick_worth_more() {
        // (gap 32) These carry no rounds, so within 3% (`SHOP_TIE`) is a tie
        let opt = |label: &str, kind: &str, p: f64| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None, label: label.into(), kind: kind.into(), cost: 0, p_win: p, note: String::new(), money_after: 0.0,
            interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: Some(1.0), key: None, desc: None,
        };
        let shown = |v: &[ShopOption]| v.iter().map(|o| (o.label.clone(), o.tied)).collect::<Vec<_>>();
        let s = |l: &str, t: bool| (l.to_string(), t);
        // the picks worth more than skipping by value go above it (the pack's cards are gone once
        // it closes: it keeps nothing against them), the one found better above them, the one
        // clearly worse below; Saturn, below it by value, stays below it
        let mut v = vec![opt("skip the pack", "skip", 0.90), opt("pick Mercury", "planet", 0.905), opt("pick Saturn", "planet", 0.895), opt("pick Earth", "planet", 0.80), opt("pick Pluto", "planet", 0.99)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("pick Pluto", false), s("pick Mercury", false), s("skip the pack", true), s("pick Saturn", true), s("pick Earth", false)]);
        assert!(v.iter().filter(|o| o.kind != "skip").all(|o| o.beats_keep == Some(o.label == "pick Pluto")), "still each told from skipping");
        // the skip ahead of every pick by value leads (D8: the best estimate is taken when the
        // status quo keeps nothing), as a skip that grows Red Card does, its growth in its value
        let mut v = vec![opt("skip the pack", "skip", 0.90), opt("pick Mars", "planet", 0.899)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("skip the pack", false), s("pick Mars", true)]);
        // a pick valued exactly as the skip, which changes nothing the ranking sees (a tarot with
        // no target worth it), stays below it
        let mut v = vec![opt("skip the pack", "skip", 0.90), opt("pick The Devil", "tarot", 0.90), opt("pick Mercury", "planet", 0.905)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("pick Mercury", false), s("skip the pack", true), s("pick The Devil", true)]);
        // a pick that sells one of yours to make room goes above it too (both boards are valued,
        // and only the pick is gone); one that leaves less money (Wraith) spends what it keeps
        let mut v = vec![opt("skip the pack", "skip", 0.90), opt("pick Red Card", "joker", 0.905), opt("pick Wraith", "spectral", 0.91)];
        v[1].sell_index = Some(0);
        v[0].money_after = 10.0;
        v[1].money_after = 12.0;
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("pick Red Card", false), s("skip the pack", true), s("pick Wraith", true)]);
        // at low odds the same: the pick worth more above the skip in its tie, the one worth less
        // below it, ties shown
        let mut v = vec![opt("skip the pack", "skip", 0.10), opt("pick Mars", "planet", 0.101), opt("pick Venus", "planet", 0.099)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("pick Mars", false), s("skip the pack", true), s("pick Venus", true)]);
        // leaving the shop still leads its tie (D8: it keeps the money for the shops ahead)
        let mut v = vec![opt("pick Mars", "planet", 0.901), opt("next round", "leave", 0.90)];
        rank_options(&mut v, 0.5, 300, 300);
        assert_eq!(shown(&v), [s("next round", false), s("pick Mars", true)]);
    }

    #[test]
    fn what_you_do_beside_an_open_pack_is_ranked_apart_from_its_picks() {
        let opt = |label: &str, kind: &str, p: f64| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: None, survive_next: None, next_p: None, next_strength: None, flex: None,
            reach: None, label: label.into(), kind: kind.into(), cost: 0, p_win: p, note: String::new(), money_after: 0.0,
            interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: Some(1.0), key: None, desc: None,
        };
        let rank = |v: &[&[ShopOption]]| {
            let mut v = v.concat();
            rank_on_screen(&mut v, 0.5, 300, 300);
            v
        };
        let shown = |v: &[ShopOption]| v.iter().map(|o| (o.label.clone(), o.tied)).collect::<Vec<_>>();
        let s = |l: &str, t: bool| (l.to_string(), t);
        let picks = [opt("skip the pack", "skip", 0.80), opt("pick The Sun", "tarot", 0.90), opt("pick The Magician", "tarot", 0.91)];
        // Everything else comes after the pack's choice, however good, and none changes another's
        // order or ties: Grabber beats both picks, the reroll falls between them. The cards you hold
        // come before the shop, told from holding them, not from leaving: Venus clears leaving
        // (0.80) but not holding (0.849), whose tie it's in
        let rest = [opt("Grabber", "voucher", 0.99), opt("reroll", "reroll", 0.905), opt("Venus (you have it)", "planet", 0.85), opt("Joker", "joker", 0.81), opt("next round", "leave", 0.80), opt("Castle", "joker", 0.70), opt("hold Venus", "hold", 0.849)];
        let alone = shown(&rank(&[&picks]));
        assert_eq!(alone, [s("pick The Magician", false), s("pick The Sun", true), s("skip the pack", false)]);
        let held = [s("hold Venus", false), s("Venus (you have it)", true)];
        let mut shop: Vec<ShopOption> = rest.iter().filter(|o| !o.label.contains("Venus")).cloned().collect();
        rank_options(&mut shop, 0.5, 300, 300);
        let both = rank(&[&picks, &rest]);
        assert_eq!(shown(&both), [alone.clone(), held.to_vec(), shown(&shop)].concat());
        let of = |l: &str| both.iter().find(|o| o.label == l).unwrap();
        assert!(of("Joker").beats_keep == Some(false) && of("Grabber").beats_keep == Some(true) && of("Venus (you have it)").beats_keep == Some(false));
        // a tag's pack has no shop behind it: the same, without the shop
        let tag = rank(&[&picks, &rest[2..3], &rest[6..]]);
        assert_eq!(shown(&tag), [alone, held.to_vec()].concat());
        let notes = |v: &[ShopOption]| beside_pack_notes(v);
        assert_eq!((notes(&tag), notes(&both)), (vec![HELD_BESIDE_PACK_NOTE], vec![HELD_BESIDE_PACK_NOTE, BESIDE_PACK_NOTE]));
        assert!(notes(&picks).is_empty() && notes(&rest).is_empty() && notes(&[&picks[..], &rest[4..5]].concat()).is_empty());
    }

    #[test]
    fn a_held_card_that_needs_a_hand_says_so_where_none_is_dealt() {
        // The Lovers goes on a card in hand: a shop deals none, an Arcana pack does, though a save
        // made as it opens holds none yet. The Emperor can be used on either. Fails where the note
        // is read off the hand's cards, or said of every tarot
        let data = GameData::bundled();
        let says = |screen: crate::save::Screen, key: &str| {
            let mut r = shop_run(&[], &["j_jolly"]);
            r.consumables = vec![test_item(data, key, 0)];
            if screen.in_pack() {
                r.open_pack = vec![test_item(data, "c_hermit", 0)];
            }
            r.screen = screen;
            let a = analyze(&r, data, None, &quick());
            a.options.iter().find(|o| uses_a_held_card(o)).unwrap().note.ends_with(IN_A_BLIND)
        };
        use crate::save::Screen::{Shop, TarotPack};
        assert_eq!([says(Shop, "c_lovers"), says(TarotPack, "c_lovers"), says(Shop, "c_emperor")], [true, false, false]);
    }

    #[test]
    fn a_held_card_is_told_from_holding_it_not_from_leaving_or_the_skip() {
        // Beside an open pack a card you hold is told from holding it, from where you are: in the
        // shop it was opened in, or at the blind select a tag's pack goes back to. Fails where it's
        // told from leaving the shop (its rerolls still open to it read as its worth) or from the
        // skip (short of Red Card's growth). What holding is worth is what the skip is, less Red
        // Card's growth
        let data = GameData::bundled();
        let read = |shop: bool| {
            let mut r = shop_run(&[("j_red_card", None, None)], &["j_jolly"]);
            // (slots free and money for the rerolls that leaving gives up)
            (r.dollars, r.joker_slots) = (45.0, 5);
            r.screen = crate::save::Screen::PlanetPack;
            r.open_pack = vec![crate::save::ItemCard { set: "Planet".into(), ..test_item(data, "c_mercury", 0) }];
            r.consumables = vec![crate::save::ItemCard { set: "Planet".into(), ..test_item(data, "c_mars", 0) }];
            if !shop {
                r.shop = None;
            }
            analyze(&r, data, None, &quick())
        };
        for shop in [true, false] {
            let a = read(shop);
            let at = |k: &str| a.options.iter().position(|o| o.kind == k);
            let (skip, hold) = (&a.options[at("skip").unwrap()], &a.options[at("hold").unwrap()]);
            let mars = a.options.iter().find(|o| o.label == "Mars (you have it)").unwrap();
            assert_eq!((hold.label.as_str(), at("leave").is_some()), ("hold Mars", shop));
            assert!(at("hold") > at("skip") && at("leave").is_none_or(|l| Some(l) > at("hold")));
            assert_eq!((hold.survive, hold.survive_next, hold.next_strength), (skip.survive, skip.survive_next, skip.next_strength));
            assert!(skip.rank > hold.rank, "Red Card grows from the skip: {:?} {:?}", skip.rank, hold.rank);
            assert_eq!(mars.vs_keep.as_ref().map(|v| v.gap), Some(mars.rank.unwrap() - hold.rank.unwrap()));
            if let Some(l) = at("leave") {
                assert_ne!(a.options[l].rank, hold.rank, "leaving gives up the rest of the shop");
            }
            assert_eq!(a.heuristics.contains(&BESIDE_PACK_NOTE), shop);
        }
    }

    #[test]
    fn the_shop_behind_an_open_pack_reads_as_it_does_once_it_closes() {
        // Leaving walks out of the shop, skipping the pack stays in it (`Stay`) and grows Red
        // Card: the shop behind the pack is told from leaving, on the same numbers as with no
        // pack open
        let read = |pack: bool| {
            let mut r = shop_run(&[("j_red_card", None, None)], &["j_jolly"]);
            r.dollars = 20.0;
            if pack {
                r.screen = crate::save::Screen::PlanetPack;
                r.open_pack = vec![crate::save::ItemCard { set: "Planet".into(), ..test_item(GameData::bundled(), "c_mercury", 0) }];
            }
            let a = analyze(&r, GameData::bundled(), None, &quick());
            if pack {
                // (your choice is placed among the pack's two, not among the shop's too: the skip
                // put second and untied, so it's read as below the pick)
                let mut a = a.clone();
                a.options[..2].sort_by_key(|o| o.kind == "skip");
                a.options.iter_mut().for_each(|o| o.tied = false);
                let (_, _, grade) = crate::overrides::shop_grade(&a, &crate::choices::Choice::SkipPack);
                assert!(grade == crate::overrides::Grade::Below { place: 2, of: 2 } && a.options.len() > 3, "{grade:?}");
            }
            let shop: Vec<_> = a.options.iter().filter(|o| !takes_the_pack(o) && o.kind != "sell").map(|o| (o.label.clone(), o.rank, o.tied, o.beats_keep, o.vs_keep.as_ref().map(|v| v.gap))).collect();
            (a.options.iter().take_while(|o| takes_the_pack(o)).count(), shop)
        };
        let (open, closed) = (read(true), read(false));
        assert_eq!((open.0, closed.0), (2, 0));
        assert!(open.1.iter().any(|o| o.0 == "next round") && open.1.len() > 1);
        assert_eq!(open.1, closed.1);
    }

    #[test]
    fn a_packs_joker_pick_sells_for_half_its_own_cost() {
        // A pick from a Buffoon pack is free, but sells for half the card's cost (card.lua
        // `Card:set_cost`), as the sale its sell-later floor counts (`floor_for`): Credit Card
        // does nothing on this board, so its floor is its worth, and one costing $40 (a $20 sale,
        // at $0: about two levels) is worth more than one costing $2 ($1). (A few dollars apart
        // is within the floor's own noise: its long run's score on 48 rounds.)
        let pick = |cost: i64| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.joker_slots = 5;
            r.dollars = 0.0;
            r.screen = crate::save::Screen::BuffoonPack;
            r.open_pack = vec![crate::save::ItemCard { key: "j_credit_card".into(), name: "Credit Card".into(), set: "Joker".into(), cost, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.options.into_iter().find(|o| o.kind == "joker" && o.label.starts_with("pick ")).and_then(|o| o.long_mult).expect("the pack's pick")
        };
        let (cheap, dear) = (pick(2), pick(40));
        assert!(dear > cheap * 1.01, "a $20 sale {dear} vs a $1 one {cheap}");
        // a shop joker a coupon or a tag made free sells for what the game set before it did
        // (the save's `sell_cost`), not $1
        let free = |sells: i64| {
            let mut r = shop_run(&[("j_joker", None, None)], &["j_credit_card"]);
            r.joker_slots = 5;
            r.dollars = 0.0;
            let j = &mut r.shop.as_mut().unwrap().jokers[0];
            (j.cost, j.sell_value) = (0, sells);
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.options.into_iter().find(|o| o.kind == "joker" && o.label.contains("Credit Card") && !o.label.starts_with("sell")).and_then(|o| o.long_mult).expect("the shop's Credit Card")
        };
        let (cheap, dear) = (free(1), free(20));
        assert!(dear > cheap * 1.01, "a $20 sale {dear} vs a $1 one {cheap}");
    }

    #[test]
    fn a_random_joker_is_worth_at_least_a_typical_find() {
        let c = |r: u8, m: f64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost: 4, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: r, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let mut rng = crate::engine::Rng::new(1);
        let weak = long_draw(&[c(1, 0.5), c(2, 0.7), c(3, 0.9)], 2, 1.0, 1.0, &mut rng);
        assert!((weak - 1.0).abs() < 1e-9, "bad draws are sold, not kept: {weak}");
        let one = long_draw(&[c(1, 1.5), c(2, 1.5), c(3, 1.5)], 1, 1.0, 1.0, &mut rng);
        assert!((one - 1.5).abs() < 1e-9);
        let rarely = long_draw(&[c(1, 2.0), c(2, 2.0), c(3, 2.0)], 1, 0.2, 1.0, &mut rng);
        assert!(rarely > 1.0 && rarely < 1.4, "a card that's seldom a joker: {rarely}");
        let skipped = long_draw(&[c(1, 0.5), c(2, 0.7), c(3, 1.1)], 2, 1.0, 1.2, &mut rng);
        assert!((skipped - 1.2).abs() < 1e-9, "a pack is worth at least skipping it: {skipped}");
    }

    #[test]
    fn one_off_money_counts_once() {
        // +$12 once must not be worth as much as +$12 every ante would: bounded, above ×1.00.
        let mut r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        r.shop.as_mut().unwrap().other_cards.push(crate::save::ItemCard { key: "c_hermit".into(), name: "The Hermit".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let h = a.options.iter().find(|o| o.label == "The Hermit").expect("Hermit offered");
        let m = h.long_mult.expect("money cards get a By Ante 8 value");
        assert!(m > 1.0 && m < 1.35, "Hermit By Ante 8 ×{m}");
    }

    #[test]
    fn standard_pack_cards_are_picks_and_red_card_can_skip() {
        let mut r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::StandardPack;
        let mut card = crate::model::Card::new(crate::model::Rank(2), crate::model::Suit::Clubs);
        card.edition = Some(Edition::Polychrome);
        r.open_pack = vec![crate::save::ItemCard { key: "c_base".into(), name: "2 of Clubs".into(), set: "Default".into(), cost: 0, edition: None, card: Some(card), rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let pick = a.options.iter().find(|o| o.kind == "card").expect("the pack card is an option");
        assert!(pick.label.starts_with("pick 2♣") && pick.long_mult.is_some(), "{}", pick.label);
        let skip = a.options.iter().find(|o| o.kind == "skip").expect("Red Card makes skipping an option");
        assert!(skip.long_mult.unwrap() > 1.0);
    }

    /// The valuation alone, on a run (no hand mix, no shop pool): enough for `LongRun`.
    fn with_long_run<T>(run: &RunState, f: impl FnOnce(&value::LongRun) -> T) -> T {
        with_long_run_mix(run, &[], f)
    }

    /// `with_long_run` with a hand mix (its first hand is your main hand)
    fn with_long_run_mix<T>(run: &RunState, mix: &[HandShare], f: impl FnOnce(&value::LongRun) -> T) -> T {
        with_long_run_grown(run, mix, None, f)
    }

    /// `with_long_run_mix` with growth in rounds as given (else as measured: none, as no round
    /// is simulated here)
    fn with_long_run_grown<T>(run: &RunState, mix: &[HandShare], growths: Option<value::Growths>, f: impl FnOnce(&value::LongRun) -> T) -> T {
        let data = GameData::bundled();
        let mut fresh_deck = run.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(run, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck, opts: quick() };
        let growths = growths.unwrap_or_else(|| growths_for(&ctx, &[]));
        let lr = value::LongRun::new(&ctx, mix, &growths, &[], [0; 4], None);
        f(&lr)
    }

    #[test]
    fn a_reset_ahead_counts_where_the_shops_lift_a_board_from_near_none() {
        // Ride the Bus at +30 before a blind past nearly every round the board plays as it is,
        // and shops before it that find enough to get through 60% of the time: on the runs as
        // the board is, a reset loses nothing it had; on the board carrying the shops' find, it
        // loses most of what the find gets through
        let data = GameData::bundled();
        let r = shop_run(&[("j_ride_the_bus", None, None)], &[]);
        let mut base = Board::from_run(&r, data);
        base.jokers[0].mult = 30.0;
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let spec = |target: f64| {
            let start = blind_from_start("bl_big", target, &r, &fresh_deck);
            Spec { label: "Next: Big".into(), blind_key: "bl_big".into(), blind_name: "Big Blind".into(), start, horizon: false }
        };
        let mut ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base, specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: Options { sims: 120, ..quick() } };
        // the board's whole rounds (a target no round reaches): past most of them
        let (_, all) = ctx.odds_one(&ctx.base, &spec(1e15), 120);
        let target = all.p90 * 1.5;
        let (p0, _) = ctx.odds_one(&ctx.base, &spec(target), 120);
        assert!(p0 <= 0.05, "{p0}");
        ctx.ahead = vec![spec(target)];
        let shops = |_: f64, _: usize| 0.6;
        let a = value::Ahead::new(&ctx, Some((0.0, &shops as &dyn Fn(f64, usize) -> f64))).unwrap();
        let w = a.joker(0, [true, false, false]);
        let reset = a.share(w.at_none(&ctx.base.jokers[0].lasting()));
        assert!(reset < -0.5, "{reset} {w:?}");
        // and a step up counts there too
        assert!(w.up[0] > 0.0, "{w:?}");
    }

    #[test]
    fn the_cards_a_hand_plays_before_the_pillar_cost_what_their_debuff_does_there() {
        // The Pillar ahead, past about half the rounds the board plays: the Aces and Kings in hand,
        // played this ante, are debuffed there (blind.lua `Blind:debuff_card`), and the board gets
        // through less often; each kind's share adds up to the hand's together
        let data = GameData::bundled();
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let spec = |key: &str, target: f64| {
            let start = blind_from_start(key, target, &r, &fresh_deck);
            Spec { label: key.into(), blind_key: key.into(), blind_name: key.into(), start, horizon: false }
        };
        let mut ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: Options { sims: 200, ..quick() } };
        let (_, all) = ctx.odds_one(&ctx.base, &spec("bl_pillar", 1e15), 200);
        ctx.ahead = vec![spec("bl_pillar", all.p50)];
        let mut hand = Card::parse_list("AS AH AC AD KS KH KC KD").unwrap();
        let a = value::Ahead::new(&ctx, None).unwrap();
        let each = a.played(&hand, &[]);
        // (each a cost within the fit's noise: a plain Joker reads no suit, so the suits' shares
        // differ only by the runs' noise)
        assert!(!each.is_empty() && each.iter().all(|e| e.1 < 0.05), "{each:?}");
        let sum: f64 = each.iter().map(|e| e.1).sum();
        assert!(sum < -0.2, "{each:?}");
        // a card already played this ante, or face down, isn't measured
        hand[0].played_this_ante = true;
        hand[1].face_down = true;
        let fewer = a.played(&hand, &[]);
        assert!(fewer.iter().all(|(c, _)| !c.like(&hand[0]) && !c.like(&hand[1])), "{fewer:?}");
        // a boss that doesn't read what was played: nothing measured
        ctx.ahead = vec![spec("bl_hook", all.p50)];
        assert!(value::Ahead::new(&ctx, None).unwrap().played(&hand, &[]).is_empty());
    }

    #[test]
    fn a_boss_never_beaten_leaves_the_big_blinds_own_chance() {
        // The Big Blind about half the time, then a boss no run beats: what the blinds before
        // the boss do to its chance can't be read off the boss's runs (none won), so it's the
        // chance through the Big Blind alone. Fails if it reads as a sure pass (1.0)
        let data = GameData::bundled();
        let r = shop_run(&[("j_ride_the_bus", None, None)], &[]);
        let mut base = Board::from_run(&r, data);
        base.jokers[0].mult = 30.0;
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let spec = |key: &str, target: f64| {
            let start = blind_from_start(key, target, &r, &fresh_deck);
            Spec { label: key.into(), blind_key: key.into(), blind_name: key.into(), start, horizon: false }
        };
        let mut ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base, specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: Options { sims: 120, ..quick() } };
        let (_, all) = ctx.odds_one(&ctx.base, &spec("bl_big", 1e15), 120);
        ctx.ahead = vec![spec("bl_big", all.p50), spec("bl_big", 1e15)];
        let before = value::Ahead::new(&ctx, None).unwrap().before_boss();
        assert!(before > 0.2 && before < 0.8, "{before}");
    }

    #[test]
    fn the_shops_find_is_sized_shop_by_shop_on_the_boss() {
        // a Small Blind's blinds ahead: the Big Blind, which the board gets through most of the
        // time, then a boss past nearly every round it plays as it is
        let data = GameData::bundled();
        let r = shop_run(&[("j_ride_the_bus", None, None)], &[]);
        let mut base = Board::from_run(&r, data);
        base.jokers[0].mult = 30.0;
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let spec = |key: &str, target: f64| {
            let start = blind_from_start(key, target, &r, &fresh_deck);
            Spec { label: key.into(), blind_key: key.into(), blind_name: key.into(), start, horizon: false }
        };
        let mut ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base, specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: Options { sims: 120, ..quick() } };
        let (_, all) = ctx.odds_one(&ctx.base, &spec("bl_big", 1e15), 120);
        ctx.ahead = vec![spec("bl_big", all.p10 * 0.9), spec("bl_big", all.p90 * 1.5)];
        let find = |ctx: &Ctx, lifts: [f64; 2]| {
            let with = move |_: f64, k: usize| lifts[k - 1];
            value::Ahead::new(ctx, Some((0.0, &with as &dyn Fn(f64, usize) -> f64))).unwrap().find_at()
        };
        // a second shop that finds more: more on the boss than on the Big Blind
        let (two, _) = find(&ctx, [0.3, 0.6]);
        assert!(two[0] > 1.0 && two[1] > two[0], "{two:?}");
        // one that finds nothing more: the first shop's find on both
        let (same, _) = find(&ctx, [0.5, 0.5]);
        assert!(same[0] > 1.0 && same[0] == same[1], "{same:?}");
        // the Big Blind made the one that holds the chain back (the chain short of the boss's
        // 60% with the find): the boss's find is still sized on the boss, not pushed up by a
        // chain it can't lift
        ctx.ahead[0] = spec("bl_big", all.p90 * 1.4);
        let (held, chain) = find(&ctx, [0.3, 0.6]);
        assert!((value::AHEAD_FLOOR - 0.04..0.5).contains(&chain), "{chain}");
        assert!(held[1] == two[1], "{held:?} {two:?}");
        // no shops counted (the quick pass) and a board that gets through less than the floor:
        // every blind raised alike until it gets through about that often
        ctx.ahead = vec![spec("bl_big", all.p90 * 1.5)];
        let (floor, chain) = value::Ahead::new(&ctx, None).unwrap().find_at();
        assert!(floor[0] > 1.0 && (chain - value::AHEAD_FLOOR).abs() < 0.06, "{floor:?} {chain}");
    }

    #[test]
    fn the_hands_a_round_takes_land_loyalty_cards_x_mult_in_the_boss() {
        // A Big Blind a Pair of Aces wins and no other play does, with Loyalty Card (×4 on every
        // 6th hand played since it was bought) and Joker, before a boss of 4 hands the board gets
        // through about half the time with the ×4 on one of them and seldom without it (the
        // history holds no such board: every saved Loyalty state wins its boss whatever the
        // ×4's hand). After 12 hands played, winning now leaves the ×4 for the boss's 5th hand
        // (none); a hand that doesn't win first lands it on its 4th, so Best play plays one first. After 16,
        // winning now lands it on the boss's 1st and a hand more takes it off: it wins now.
        // Fails where the blinds ahead start from the hands played as the analysis started,
        // whatever the round takes (as before Loyalty Card's counter was counted).
        let data = GameData::bundled();
        let run = |played: i64, boss: f64| {
            let mut r = shop_run(&[("j_loyalty_card", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list("AS AH 2C 3D 5H 7S 9C JD").unwrap();
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            r.hands_played = played;
            (r.hands_left, r.discards_left) = (4, 0);
            r.blinds[0].state = "Skipped".into();
            r.blinds[1].state = "Current".into();
            r.blinds[2].target = boss;
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_big".into(), name: "Big Blind".into(), target: 100.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            r
        };
        // the boss's target: where the board gets through about 40% of the time with the ×4 on
        // its 4th hand (14 hands played as it starts), mostly not without (13: the ×4 on a 5th)
        let r = run(0, 0.0);
        let mut deck = r.full_deck();
        deck.sort_by_key(Card::order_key);
        let boss = |played: i64, target: f64| {
            let mut b = Board::from_run(&r, data);
            b.hands_played = played;
            let start = blind_from_start("bl_wall", target, &r, &deck);
            sim::round_odds(&b, &start, 300, 7)
        };
        let all = boss(14, 1e15).1;
        let (mut lo, mut hi) = (all.p10, all.p90 * 2.0);
        for _ in 0..12 {
            let t = (lo + hi) / 2.0;
            if boss(14, t).0 > 0.4 { lo = t } else { hi = t }
        }
        let target = (lo + hi) / 2.0;
        let (hit, miss) = (boss(14, target).0, boss(13, target).0);
        assert!((0.3..0.5).contains(&hit) && miss < hit / 3.0, "{target}: {hit} {miss}");
        let opts = Options { quick: true, ..quick() };
        let bp = analyze(&run(12, target), data, None, &opts).best_play.unwrap();
        assert!(bp.action == "play" && bp.score < 100.0, "{} {:?} {}", bp.action, bp.cards, bp.score);
        let bp = analyze(&run(16, target), data, None, &opts).best_play.unwrap();
        assert!(bp.action == "play" && bp.score >= 100.0, "{} {:?} {}", bp.action, bp.cards, bp.score);
    }

    #[test]
    fn a_dollar_is_what_10_more_adds_to_the_shops_find() {
        // a boss past nearly every round the board plays as it is, and shops before it whose find
        // gets through `lift` more often with the money held and `lift + more` with $10 more
        let data = GameData::bundled();
        let r = shop_run(&[("j_ride_the_bus", None, None)], &[]);
        let mut base = Board::from_run(&r, data);
        base.jokers[0].mult = 30.0;
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let spec = |key: &str, target: f64| {
            let start = blind_from_start(key, target, &r, &fresh_deck);
            Spec { label: key.into(), blind_key: key.into(), blind_name: key.into(), start, horizon: false }
        };
        let mut ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base, specs: vec![], ahead: vec![], before: vec![], fresh_deck: fresh_deck.clone(), opts: Options { sims: 300, ..quick() } };
        let (_, all) = ctx.odds_one(&ctx.base, &spec("bl_big", 1e15), 120);
        ctx.ahead = vec![spec("bl_big", all.p90 * 1.5)];
        let dollar = |ctx: &Ctx, lifts: [f64; 2], more: f64| {
            let d = r.dollars;
            let with = move |m: f64, k: usize| lifts[k - 1] + if m > d { more } else { 0.0 };
            let a = value::Ahead::new(ctx, Some((0.0, &with as &dyn Fn(f64, usize) -> f64))).unwrap();
            (a.dollar(), a.find_at().1)
        };
        let lo = |p: f64| crate::sim::log_odds(p, 300);
        // one blind ahead: a typical $10 lift (0.04: within two standard errors of the chance on
        // 300 runs, which a search sized to the lift with $10 more alone could take to nothing)
        // counts as that lift from where the find put the boss, whether the shops' own lift is
        // 0.3 or 0.6: it doesn't scale with it
        for lift in [0.3, 0.6] {
            let (d, at) = dollar(&ctx, [lift, lift], 0.04);
            let want = (lo(at + 0.04) - lo(at)) / 10.0;
            assert!(d > 0.0 && (d - want).abs() < 1e-12, "lift {lift}: {d} against {want} at {at}");
        }
        // money that adds nothing: nothing
        assert_eq!(dollar(&ctx, [0.3, 0.3], 0.0).0, 0.0);
        // a Small Blind's blinds ahead (the Big Blind the board gets through most of the time):
        // $10 more before both shops counts on the chain, about as much whatever the shops' own
        // lift
        ctx.ahead = vec![spec("bl_big", all.p10 * 0.9), spec("bl_big", all.p90 * 1.5)];
        let (low, _) = dollar(&ctx, [0.2, 0.4], 0.04);
        let (high, _) = dollar(&ctx, [0.3, 0.6], 0.04);
        assert!(low > 0.0 && high > 0.0 && low < 3.0 * high && high < 3.0 * low, "{low} {high}");
        // $10 more that makes the first shop find what both did, the second little more: the
        // Big Blind's find raised, and the boss never carries less (it comes after both shops)
        let ten = |ctx: &Ctx, lifts: [f64; 2], lifts_10: [f64; 2]| {
            let d = r.dollars;
            let with = move |m: f64, k: usize| if m > d { lifts_10[k - 1] } else { lifts[k - 1] };
            let a = value::Ahead::new(ctx, Some((0.0, &with as &dyn Fn(f64, usize) -> f64))).unwrap();
            (a.dollar(), a.find_at(), a.find_10_at())
        };
        // the second shop's lift wide enough for `Ahead`'s 300 simulations to see it (+0.02 read
        // as $0 once the simulated player's last hand moved the board's odds, 2026-10-29)
        let (d, (at, _), (at10, _)) = ten(&ctx, [0.2, 0.5], [0.5, 0.55]);
        assert!(d > 0.0 && at10[0] > at[0] && at10[1] >= at10[0], "{d} {at:?} {at10:?}");
        // a boss the board already gets through about half the time, which the shops' sliver
        // doesn't move (no search, no points to read): $10 more found by a search of its own
        ctx.ahead = vec![spec("bl_big", all.p10 * 0.9), spec("bl_big", all.p50)];
        let (d, (at, chain), (at10, chain10)) = ten(&ctx, [0.005, 0.005], [0.1, 0.1]);
        assert!(at == vec![1.0, 1.0] && at10[0] > 1.0 && d > 0.0 && chain10 > chain, "{d} {at:?} {at10:?} {chain} {chain10}");
        // shops that lift a board past nearly every round barely at all (the floor raises it to
        // 10%): $10 more adds its sliver there, not what the multiplier sized at none would add
        // on the floor's board
        ctx.ahead = vec![spec("bl_big", all.p90 * 1.2), spec("bl_big", all.p90 * 3.0)];
        let (d, at) = dollar(&ctx, [0.002, 0.004], 0.006);
        assert!((value::AHEAD_FLOOR - 0.06..0.2).contains(&at) && d < (lo(at + 0.05) - lo(at)) / 10.0, "{d} at {at}");
    }

    #[test]
    fn a_joker_the_rounds_use_up_is_gone_by_ante_8_and_the_rest_keep_their_places() {
        // Seltzer used up in every run, before Green Joker (grown +20) and a plain Joker: by
        // Ante 8 Seltzer is off the board, worth nothing to keep or lose (as a perishable that
        // runs out), Green Joker grown and itself; the board is the one without Seltzer
        let r = shop_run(&[("j_selzer", None, None), ("j_green_joker", None, None), ("j_joker", None, None)], &[]);
        let (rounds, checkpoints) = value::Growths::plan(value::antes_left(&r));
        let k = checkpoints.len();
        let gone = crate::sim::JokerGrowth { key: "j_selzer".into(), start: [0.0, 1.0, 0.0], at: vec![[0.0, 1.0, 0.0]; k], gone: vec![1.0; k] };
        let green = crate::sim::JokerGrowth { key: "j_green_joker".into(), start: [0.0, 1.0, 0.0], at: vec![[20.0, 1.0, 0.0]; k], gone: vec![0.0; k] };
        let growths = || value::Growths { checkpoints: checkpoints.clone(), rounds, owned: vec![Some(gone.clone()), Some(green.clone()), None], pool: Default::default() };
        let (lasts, worth, keys, greens) = with_long_run_grown(&r, &[], Some(growths()), |lr| {
            let b = lr.board_with(&Gain::default());
            (lr.lasts(0), lr.joker_worth(0), b.jokers.iter().map(|j| j.key.clone()).collect::<Vec<_>>(), mults(&b, "j_green_joker"))
        });
        assert!(!lasts);
        assert_eq!(worth, ([0.0; 3], 0.0));
        // (the plain Joker, weaker than a typical find, is replaced by one: `Fate::Replaced`)
        assert!(!keys.contains(&"j_selzer".to_string()) && keys[0] == "j_green_joker", "{keys:?}");
        assert_eq!(greens, vec![20.0]);
        // the same jokers kept as on the board without Seltzer (none replaced by mistake)
        let without = shop_run(&[("j_green_joker", None, None), ("j_joker", None, None)], &[]);
        let mut g = growths();
        g.owned.remove(0);
        let alone = with_long_run_grown(&without, &[], Some(g), |lr| lr.board_with(&Gain::default()).jokers.iter().map(|j| j.key.clone()).collect::<Vec<_>>());
        assert_eq!(keys, alone);
    }

    #[test]
    fn measured_growth_applies_to_the_joker_measured_and_a_used_up_one_leaves() {
        // Ramen faded to ×1.4 in one ante and used up by Ante 8 (most runs): at one ante it's
        // ×1.4 from where it is (×1.6 from ×2.2), by Ante 8 gone; a typical find put in its
        // place keeps its own numbers; a checkpoint not read gives nothing
        let (rounds, checkpoints) = value::Growths::plan(2.5);
        assert_eq!((rounds, checkpoints.as_slice()), (8, &[3, 8][..]));
        assert_eq!(value::Growths::plan(0.5), (2, vec![2]));
        let g = crate::sim::JokerGrowth { key: "j_ramen".into(), start: [0.0, 2.0, 0.0], at: vec![[0.0, 1.4, 0.0], [0.0, 1.0, 0.0]], gone: vec![0.0, 0.75] };
        let growths = value::Growths { checkpoints, rounds, owned: vec![Some(g.clone())], pool: [("j_ramen".to_string(), g)].into() };
        let ramen = j("j_ramen");
        assert!((growths.pool_after(&ramen, 3).unwrap().unwrap().x_mult - 1.4).abs() < 1e-9);
        let mut bigger = ramen.clone();
        bigger.x_mult = 2.2;
        assert!((growths.pool_after(&bigger, 3).unwrap().unwrap().x_mult - 1.6).abs() < 1e-9);
        assert_eq!(growths.owned_by_end(0, &bigger).map(|o| o.is_none()), Some(true));
        assert!(growths.pool_after(&ramen, 5).is_none());
        let mut find = j("j_joker");
        find.key = "stand-in".into();
        assert!(growths.owned_by_end(0, &find).is_none());
    }

    #[test]
    fn a_jokers_growth_is_worth_what_it_adds_by_ante_8() {
        // Square Joker's Chips last the run: one more is worth something by Ante 8, its Mult
        // and ×Mult nothing (Square has none to grow, and the projection's change scores the
        // same); losing it costs. A perishable one gone before Ante 8 leaves nothing to grow.
        // (At +120 Chips: one not grown is weaker than a typical find, which takes its place.)
        let mut r = shop_run(&[("j_square", None, None), ("j_joker", None, None)], &[]);
        r.jokers[0].ability["extra"]["chips"] = serde_json::json!(120.0);
        let (per, gone) = with_long_run(&r, |lr| lr.joker_worth(0));
        assert!(per[2] > 0.0 && per[0] == 0.0 && per[1] == 0.0 && gone < 0.0, "{per:?} {gone}");
        let r = shop_run(&[("j_square", None, Some(2)), ("j_joker", None, None)], &[]);
        assert_eq!(with_long_run(&r, |lr| lr.joker_worth(0)), ([0.0; 3], 0.0));
    }

    fn mults(b: &Board, key: &str) -> Vec<f64> {
        b.jokers.iter().filter(|j| j.key == key).map(|j| j.mult).collect()
    }

    #[test]
    fn a_shop_event_grows_every_joker_that_grows_from_it_through_gain() {
        // card.lua: every Red Card grows on a skipped pack, every Flash Card on a reroll; a
        // board where nothing grows from it gains exactly nothing
        for (key, ev, per) in [("j_red_card", RunEvent::SkipPack, 3.0), ("j_flash", RunEvent::Reroll, 2.0)] {
            let r = shop_run(&[(key, None, None), (key, None, None), ("j_joker", None, None)], &[]);
            let (before, after) = with_long_run(&r, |lr| (lr.board_with(&Gain::default()), lr.board_with(&Gain::default().with_event(ev, 1.0))));
            let grown: Vec<f64> = mults(&after, key).iter().zip(mults(&before, key)).map(|(a, b)| a - b).collect();
            assert_eq!(grown, vec![per, per], "{key}: both copies grow by their game data");
            let plain = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            assert_eq!(with_long_run(&plain, |lr| (lr.event(ev), lr.value(&Gain::default().with_event(ev, 1.0)))), (1.0, 1.0));
        }
        let r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        assert!(with_long_run(&r, |lr| lr.event(RunEvent::SkipPack)) > 1.0);
    }

    #[test]
    fn money_buys_the_event_the_board_grows_most_from_per_dollar_whatever_the_joker_order() {
        // Red Card (+3 a $4 pack skipped) and Flash Card (+2 a $5 reroll): money held and $20
        // once both buy pack skips, in either order; the jokers' order never decides it, and
        // the same money doesn't also reroll. (No main hand here: the spare money can only go
        // to events.)
        // (both at +20 already and eternal, so both stay on the projected board)
        let grown = |owned: &[(&str, Option<Edition>, Option<i64>)], reroll: i64| {
            let mut r = shop_run(owned, &[]);
            r.base_reroll_cost = reroll;
            for j in r.jokers.iter_mut() {
                j.ability["mult"] = 20.into();
                // (eternal: the projection's let-go choice is another test's)
                j.eternal = true;
            }
            with_long_run(&r, |lr| (lr.board_with(&Gain::default()), lr.board_with(&Gain::money(20.0))))
        };
        for owned in [[("j_flash", None, None), ("j_red_card", None, None)], [("j_red_card", None, None), ("j_flash", None, None)]] {
            let (before, after) = grown(&owned, 5);
            // a reroll an ante a 6.5-ante run does anyway; the spare money ($5 above the line)
            // buys a pack skip an ante, and no pack is skipped for free
            let anyway = |per: f64| 20.0 + per * 6.5;
            assert_eq!(mults(&before, "j_red_card"), vec![20.0 + 3.0 * 6.5], "{owned:?}: money held buys pack skips");
            assert!(mults(&after, "j_red_card")[0] > mults(&before, "j_red_card")[0], "{owned:?}: so does money once");
            assert_eq!(mults(&before, "j_flash"), vec![anyway(2.0)], "{owned:?}: Flash rerolls once an ante, the money doesn't also reroll");
            assert_eq!(mults(&after, "j_flash"), vec![anyway(2.0)], "{owned:?}: nor does money once");
        }
        // with rerolls at $1 (vouchers lower the base cost) Flash's +2 a dollar wins
        let (b, _) = grown(&[("j_red_card", None, None), ("j_flash", None, None)], 1);
        assert!(mults(&b, "j_flash")[0] > 20.0 + 2.0 * 6.5 && mults(&b, "j_red_card") == vec![20.0], "{:?} {:?}", mults(&b, "j_flash"), mults(&b, "j_red_card"));
    }

    #[test]
    fn a_price_takes_back_what_money_buys_then_levels_never_mult_already_earned() {
        // A Red Card at +30 already, in the last ante (half an ante left): a big price takes
        // back what the spare money would buy (pack skips or main-hand levels); never the +30,
        // and never for free
        let mut r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        r.jokers[0].ability["mult"] = 30.into();
        r.ante = 8;
        r.dollars = 100.0;
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let (rich, poor) = with_long_run_mix(&r, &mix, |lr| (lr.board_with(&Gain::default()), lr.board_with(&Gain::money(-100.0))));
        // (all but a sliver: the part of the price above the interest line is spent once at your
        // money now, `spendable`, the part below it on the money's walk)
        let poor_red = mults(&poor, "j_red_card")[0];
        assert!((30.0..30.1).contains(&poor_red), "{poor_red}");
        let pair = |b: &Board| b.levels[crate::engine::HandType::Pair as usize];
        assert!(mults(&rich, "j_red_card")[0] > 30.0 || pair(&poor).mult < pair(&rich).mult, "{:?} {:?}", pair(&poor), pair(&rich));
    }

    #[test]
    fn a_money_joker_the_projection_replaces_pays_nothing_there() {
        // Mail-In Rebate paying next to nothing ($1 a card of its rank), weaker by Ante 8 than a
        // typical find with its money, is replaced on the projected board: its income doesn't
        // buy Red Card pack skips there (the board you'd have is the one money is counted for)
        let red = |extra: i64| {
            let mut r = shop_run(&[("j_red_card", None, None), ("j_mail", None, None), ("j_joker", None, None)], &[]);
            r.dollars = 25.0;
            r.jokers[0].ability["mult"] = 20.into();
            r.jokers[1].ability["extra"] = extra.into();
            with_long_run(&r, |lr| {
                let b = lr.board_with(&Gain::default());
                (mults(&b, "j_red_card")[0], b.jokers.iter().any(|j| j.key == "j_mail"))
            })
        };
        let ((paid, kept), (unpaid, _)) = (red(1), red(0));
        assert!(!kept, "Mail-In is replaced by Ante 8 here");
        assert_eq!(paid, unpaid);
    }

    #[test]
    fn the_projection_replaces_a_money_joker_by_the_runs_value_not_score_alone() {
        // A sellable Golden Joker scores nothing: by score alone a typical find always took its
        // place in the projection, and its income went with it. Judged with its money gone with
        // it, a large payout keeps it on the projected board; none doesn't.
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let kept = |dollars: i64| {
            let mut r = shop_run(&[("j_golden", None, None), ("j_joker", None, None)], &[]);
            r.dollars = 0.0;
            r.jokers[0].ability["extra"] = dollars.into();
            with_long_run_mix(&r, &mix, |lr| !lr.is_let_go(0))
        };
        assert!(kept(20));
        assert!(!kept(0));
    }

    #[test]
    fn the_projection_sells_a_negative_rental_worth_less_than_its_rent() {
        // A Negative rental can't be replaced by a find (its slot goes with it): kept, it costs
        // $9 an ante to Ante 8. Judged by the run's value, the projection sells 8 Ball outright
        // (it scores nothing) and keeps Cavendish (×3 Mult is worth its rent there; the Joker's
        // +4 Mult isn't since the rent costs main-hand levels its money would have bought).
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let let_go = |key: &str| {
            let mut r = shop_run(&[(key, Some(Edition::Negative), None), ("j_joker", None, None)], &[]);
            r.dollars = 5.0;
            r.jokers[0].rental = true;
            with_long_run_mix(&r, &mix, |lr| lr.is_let_go(0))
        };
        assert!(let_go("j_8_ball"));
        assert!(!let_go("j_cavendish"));
    }

    #[test]
    fn the_sell_later_floor_pays_the_rent_while_held() {
        // A sellable joker counts at least as a typical find bought once it's been held and
        // sold (`floor_for`, `held_for`): a rental's rent while held comes off the money that
        // buys that find and the planets, so the floor is below a typical find's ×1.00 on a
        // poor board, below the same joker's without rent, and lower the longer it's held
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.dollars = 5.0;
        let ball = Joker::from_key("j_8_ball", GameData::bundled()).unwrap();
        let (rental, plain, longer) = with_long_run_mix(&r, &mix, |lr| (lr.floor_for(1, 0, true, &ball, None), lr.floor_for(1, 0, false, &ball, None), lr.held_for(1, 0, true, &ball, None, 6.0)));
        assert!(rental < 1.0, "{rental}");
        assert!(rental < plain, "{rental} {plain}");
        assert!(longer < rental, "{longer} {rental}");
    }

    #[test]
    fn what_the_walk_leaves_counts_against_your_boards_leftover() {
        // The money's walk ends at most at the interest line; what it leaves more or less than
        // on your board as it is buys or costs main-hand planets (`left_base`), so the leftover
        // lifts no board's levels by itself, and one-off money below the line moves them both ways
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.jokers[0].eternal = true;
        r.dollars = 15.0;
        let pair = crate::engine::HandType::Pair as usize;
        let (projected, filled, more, less, none) = with_long_run_mix(&r, &mix, |lr| {
            let p = lr.project(&|_| true, r.dollars);
            let projected = p.levels[pair].mult;
            let filled = lr.fill_long(p, None, 0.0).levels[pair].mult;
            (projected, filled, lr.value(&value::Gain::money(6.0)), lr.value(&value::Gain::money(-6.0)), lr.value(&value::Gain::default()))
        });
        assert_eq!(projected, filled);
        assert!((none - 1.0).abs() < 1e-9, "{none}");
        assert!(more > 1.0 && less < 1.0, "{more} {less}");
    }

    #[test]
    fn the_find_a_replaced_joker_leaves_scores_where_you_d_put_it() {
        // Mail-In Rebate paying nothing, leftmost before two +Mult Jokers, is replaced by a
        // typical find (×1.25): the board projected to Ante 8 is scored as you'd arrange it
        // (gap 26), the ×Mult finds after the +Mult, wherever the find was put
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut r = shop_run(&[("j_mail", None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
        r.jokers[0].ability["extra"] = 0.into();
        let keys = with_long_run_mix(&r, &mix, |lr| {
            assert!(lr.is_let_go(0));
            lr.fill_long(lr.project(&|_| true, r.dollars), None, 0.0).jokers.iter().map(|j| j.key.clone()).collect::<Vec<_>>()
        });
        let last_joker = keys.iter().rposition(|k| k == "j_joker").unwrap();
        let first_find = keys.iter().position(|k| k == "stand-in").unwrap();
        assert!(last_joker < first_find, "{keys:?}");
    }

    #[test]
    fn a_negative_joker_gone_by_ante_8_takes_its_slot_with_it() {
        // A perishable that runs out before Ante 8 leaves the projected board; a Negative one
        // takes its slot with it (card.lua `Card:remove_from_deck`), so no stand-in fills it
        let l0 = |edition: Option<Edition>| {
            let mut r = shop_run(&[("j_joker", edition, Some(3)), ("j_joker", None, None)], &[]);
            // (a slot free besides the one an option is compared in)
            r.joker_slots += 1;
            with_long_run(&r, |lr| lr.l0)
        };
        assert!(l0(Some(Edition::Negative)) < l0(None) * 0.99, "{} {}", l0(Some(Edition::Negative)), l0(None));
    }

    #[test]
    fn the_long_runs_finds_are_bought_with_the_money_left_after_rent_and_debt() {
        // Two empty slots besides the one an option is compared in, $12 of blind rewards an
        // ante: with no rent and no debt the money buys a find for each; three rentals' rent
        // ($27 an ante) outruns what an ante pays, and a $300 debt is more than the run pays
        // back by Ante 8, so either leaves them empty (gap 16: rent past what planets take
        // costs finds; a board in debt buys nothing). The typical find in the option's slot is
        // the benchmark, there either way.
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.joker_slots = 4;
        r.dollars = 0.0;
        // (kept: whether the projection replaces it is another test's)
        r.jokers[0].eternal = true;
        let finds = |dollars: f64, rent: f64| {
            let mut r = r.clone();
            r.dollars = dollars;
            with_long_run_mix(&r, &mix, |lr| lr.fill_long(lr.project_rent(&|_| true, dollars, rent), None, 0.0).jokers.iter().filter(|j| j.key == "stand-in").count())
        };
        assert_eq!(finds(0.0, 0.0), 3);
        // one rental's rent: the money still pays for the finds (bought first), the planets pay it
        assert_eq!(finds(0.0, value::RENT_PER_ANTE), 3);
        assert_eq!(finds(0.0, 3.0 * value::RENT_PER_ANTE), 1);
        assert_eq!(finds(-300.0, 0.0), 1);
        // an economy voucher's money buys planets, as its price costs them, not the
        // finds: the board in debt still buys none with $400 of it
        let mut poor = r.clone();
        poor.dollars = -300.0;
        let voucher = with_long_run_mix(&poor, &mix, |lr| {
            lr.board_with(&value::Gain { held: 400.0, ..Default::default() }).jokers.iter().filter(|j| j.key == "stand-in").count()
        });
        assert_eq!(voucher, 1);
    }

    #[test]
    fn a_rental_that_does_nothing_is_offered_for_sale_and_one_that_helps_is_kept() {
        // A perished Greedy Joker with the rental sticker scores nothing and still pays $3 at
        // each round's end (card.lua `Card:calculate_rental`): selling it is an option, its
        // rounds this ante the same as leaving's, and above leaving (its money and no more
        // rent); selling the Joker that scores is below both. (Narrowed in ff02159, blamed on
        // the simulated player's suit map `sim::keep_suit`, which had no caller since e20f9df;
        // the full order holds again at 7176fde, by a change not bisected: gap 7.)
        let mut r = shop_run(&[("j_joker", None, None), ("j_greedy_joker", Some(Edition::Negative), Some(0))], &[]);
        r.jokers[1].rental = true;
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let pos = |label: &str| a.options.iter().position(|o| o.label == label).unwrap_or_else(|| panic!("no {label}: {:?}", a.options.iter().map(|o| &o.label).collect::<Vec<_>>()));
        let (dead, live, leave) = (pos("sell Greedy Joker"), pos("sell Joker"), pos("next round"));
        assert!((a.options[dead].p_win - a.options[leave].p_win).abs() < 0.02);
        assert!(a.options[dead].reach == a.options[leave].reach.or(a.rounds.get(a.options_round).map(|r| r.reach)));
        assert!(dead < leave && leave < live, "{:?}", a.options.iter().map(|o| (&o.label, o.rank)).collect::<Vec<_>>());
        assert_eq!(a.options[dead].sell_key.as_deref(), Some("j_greedy_joker"));
    }

    #[test]
    fn a_charged_invisible_joker_is_never_sold_to_make_room() {
        // On a full row a charged Invisible Joker copies another joker as it's sold (card.lua
        // `Card:calculate_joker`, `selling_self`), so the buy it was sold for is refused: the
        // joker on offer replaces another (uncharged, Invisible scores nothing and was the pick:
        // checked 2026-11-03 to fail without the room check), and the sale says what it does;
        // uncharged it does nothing when sold
        let mut r = shop_run(&[("j_invisible", None, None), ("j_joker", None, None), ("j_greedy_joker", None, None)], &["j_zany"]);
        let sold = |r: &RunState| {
            let a = analyze(r, GameData::bundled(), None, &quick());
            let c = a.shop.iter().find(|c| c.key == "j_zany").expect("Zany Joker on offer").clone();
            let note = a.options.iter().find(|o| o.label == "sell Invisible Joker").map(|o| o.note.clone()).unwrap_or_default();
            (c.sell_index, note)
        };
        let (_, plain_note) = sold(&r);
        assert!(!plain_note.contains("does when sold"), "{plain_note}");
        r.jokers[0].ability["invis_rounds"] = serde_json::json!(2);
        let (charged, charged_note) = sold(&r);
        assert!(charged.is_some_and(|i| i != 0), "{charged:?}");
        assert!(charged_note.contains("what Invisible Joker does when sold"), "{charged_note}");
    }

    #[test]
    fn money_past_the_cap_buys_what_money_held_there_buys() {
        // $90 held, past the planet-level cap ($25 + $30): there a dollar more an ante buys no
        // more levels, so without what money past the cap buys counted (`past_cap: None`) Golden
        // Joker's $4 a round is worth nothing in the long run and a rental's rent costs nothing.
        // Counted (`Spending`, here its packs alone: no pool), Golden Joker on offer is worth more, the
        // same joker as a rental less, and your board as it is stays exactly ×1.00
        let r = RunState { dollars: 90.0, ..shop_run(&[("j_joker", None, None)], &[]) };
        let data = GameData::bundled();
        let mut fresh_deck = r.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run: &r, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: false, orders: Default::default(), data, base: Board::from_run(&r, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck, opts: quick() };
        let growths = growths_for(&ctx, &[]);
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let plain = value::LongRun::new(&ctx, &mix, &growths, &[], [0; 4], None);
        let curve = value::Spending::new(&plain, &[], &[], &[]).curve();
        let past = value::LongRun::new(&ctx, &mix, &growths, &[], [0; 4], Some(curve));
        let golden = Joker::from_key("j_golden", data).unwrap();
        let of = |lr: &value::LongRun, rental: bool| lr.long_of(&golden, None, 6, rental) / lr.l0;
        assert!((past.value(&Gain::default()) - 1.0).abs() < 1e-9, "{}", past.value(&Gain::default()));
        assert!(of(&past, false) > of(&plain, false) * 1.002, "{} {}", of(&past, false), of(&plain, false));
        assert!(of(&past, true) / of(&past, false) < of(&plain, true) / of(&plain, false) - 0.002, "{} {}", of(&past, true) / of(&past, false), of(&plain, true) / of(&plain, false));
    }

    #[test]
    fn selling_a_joker_the_run_lets_go_anyway_saves_the_rounds_rent() {
        // A perished Greedy Joker is gone from the projection either way: selling it now also
        // saves the $3 its sticker would cost at the next round's end (not its sale: the
        // projection sells it by then too)
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let sold = |rental: bool| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, Some(0))], &[]);
            r.jokers[1].rental = rental;
            with_long_run_mix(&r, &mix, |lr| lr.sold_now(1).unwrap())
        };
        let (rental, plain) = (sold(true), sold(false));
        assert!(rental > plain, "{rental} {plain}");
    }

    #[test]
    fn selling_a_joker_the_run_lets_go_anyway_is_worth_only_the_round_it_saves() {
        // Two Negative 8 Balls score nothing and the projection sells both by Ante 8 (their
        // sales in its money, one split of the sum): selling one now leads to the same run, so
        // it's worth ×1 exactly, $23 held (an interest step at $25 the two sales cross together)
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut r = shop_run(&[("j_8_ball", Some(Edition::Negative), None), ("j_8_ball", Some(Edition::Negative), None), ("j_joker", None, None)], &[]);
        r.dollars = 23.0;
        with_long_run_mix(&r, &mix, |lr| {
            assert!(lr.is_sold(0) && lr.is_sold(1));
            assert!((lr.sold_now(0).unwrap() - 1.0).abs() < 1e-9, "{}", lr.sold_now(0).unwrap());
        });
        // a rental's adds the rent of the round it would be held for
        r.jokers[0].rental = true;
        with_long_run_mix(&r, &mix, |lr| assert!(lr.sold_now(0).unwrap() > 1.0 + 1e-9, "{}", lr.sold_now(0).unwrap()));
    }

    #[test]
    fn projection_fates_keep_ties_and_judge_interacting_jokers_jointly() {
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        // In deep debt at Ante 7, selling a Negative joker leaves both walks in debt (`saved == 0`,
        // exact tie on every round): must stay kept, not flipped by `>=`
        let mut debt = shop_run(&[("j_superposition", Some(Edition::Negative), None), ("j_joker", None, None)], &[]);
        debt.ante = 7;
        debt.dollars = -50.0;
        debt.jokers[1].rental = true;
        debt.jokers[1].eternal = true;
        with_long_run_mix(&debt, &mix, |lr| {
            assert!(!lr.is_let_go(0), "exact tie in debt must be kept");
        });
        // On a poor/in-debt board where a dead rental is clearly better let go (saving rent buys
        // part of the benchmark find: `0 < finds < 1`) but leaves 0 finds for the replacement slot
        // (`part == 0`), an exact tie between `Replaced` and `Sold` must prefer `Replaced` so the
        // slot isn't locked permanently empty
        let mut poor_rental = shop_run(&[("j_8_ball", None, None), ("j_joker", None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
        poor_rental.ante = 7;
        poor_rental.dollars = -22.0;
        poor_rental.joker_slots = 4;
        poor_rental.hand_levels.insert(
            "Pair".into(),
            crate::save::HandLevel { level: 20, chips: 295.0, mult: 21.0, s_chips: 10.0, s_mult: 2.0, l_chips: 15.0, l_mult: 1.0, played: 0, played_this_round: 0, visible: true },
        );
        poor_rental.jokers[0].rental = true;
        for j in &mut poor_rental.jokers[1..] {
            j.eternal = true;
        }
        with_long_run_mix(&poor_rental, &mix, |lr| {
            assert!(
                lr.is_let_go(0) && !lr.is_sold(0),
                "tie between Replaced and Sold must keep slot fillable: let_go={} sold={}",
                lr.is_let_go(0),
                lr.is_sold(0)
            );
        });
        // A kept joker whose replacement scores higher (e.g. an eternal dead joker) still has its
        // `joker_worth` destruction loss clamped at <= 0.0
        let mut clamped = shop_run(&[("j_8_ball", None, None), ("j_joker", None, None)], &[]);
        clamped.ante = 4;
        clamped.dollars = 25.0;
        clamped.joker_slots = 2;
        clamped.jokers[0].eternal = true;
        with_long_run_mix(&clamped, &mix, |lr| {
            assert!(!lr.is_let_go(0));
            assert!(lr.joker_worth(0).1 <= 0.0, "kept joker loss must never be positive: {}", lr.joker_worth(0).1);
        });
        // With Joker Stencil beside sellable jokers, each other joker sold boosts Stencil while
        // replacing Stencil alone can beat keeping it: judged jointly, it must never drop both
        // Stencil and all the jokers sold for it
        let mut stencil = shop_run(&[("j_fibonacci", None, None), ("j_popcorn", None, None), ("j_blueprint", None, None), ("j_stencil", None, None)], &[]);
        stencil.ante = 4;
        stencil.dollars = 10.0;
        stencil.joker_slots = 5;
        with_long_run_mix(&stencil, &mix, |lr| {
            assert!(!lr.is_let_go(3), "Stencil must stay kept once a teammate is sold for its empty slot");
            assert!(!(0..4).all(|i| lr.is_let_go(i)), "must not let go every joker on the board");
            for i in 0..4 {
                if !lr.is_let_go(i) {
                    assert!(lr.joker_worth(i).1 <= 0.0, "kept joker {i} loss must never be positive");
                }
            }
        });
    }

    #[test]
    fn projection_fates_count_blue_seals_for_hand_size_jokers() {
        // Drunkard (+1 discard, +5 cards seen a round) adds little on a Pair board without Blue
        // Seals, so a typical ×1.25 find clearly replaces it; with Blue Seals in the deck (and
        // Constellation growing from every planet they make), `round` set before fates credits the
        // extra Blue Seal planets Drunkard sees so it is kept
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut plain = shop_run(&[("j_drunkard", None, None), ("j_constellation", None, None)], &[]);
        plain.ante = 1;
        plain.dollars = 25.0;
        plain.joker_slots = 2;
        plain.consumable_slots = 4;
        plain.jokers[1].eternal = true;
        let mut sealed = plain.clone();
        for c in sealed.draw_pile.iter_mut().take(4) {
            c.seal = Some(crate::model::Seal::Blue);
        }
        let plain_gone = with_long_run_mix(&plain, &mix, |lr| lr.is_let_go(0));
        let sealed_gone = with_long_run_mix(&sealed, &mix, |lr| lr.is_let_go(0));
        assert!(plain_gone, "without Blue Seals Drunkard should be replaced by a find");
        assert!(!sealed_gone, "with Blue Seals Drunkard's extra planets must keep it during fates");
    }

    #[test]
    fn projection_fates_tie_break_is_order_independent_and_sold_now_matches_l0() {
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        // Two Holographic +4/+10 (+14) Mult jokers (one permanent, one perishable(5) that still
        // lasts 1.5 antes to Ante 8) on a Pair level-49 board (base Mult 50): keeping both is 78,
        // replacing one is (50+14)×1.25 = 80 (+2.6% on every round, clearly better), replacing
        // both is 50×1.5625 = 78.125 (worse than keeping the second). Both have exact equal gain
        // on pass 1, and the canonical tie-break lets go the perishable copy whichever order they
        // sit in.
        let make = |a_per: Option<i64>, b_per: Option<i64>| {
            let mut r = shop_run(&[("j_joker", Some(Edition::Holo), a_per), ("j_joker", Some(Edition::Holo), b_per)], &[]);
            r.ante = 7;
            r.dollars = 25.0;
            r.joker_slots = 2;
            r.hand_levels.insert(
                "Pair".into(),
                crate::save::HandLevel { level: 49, chips: 730.0, mult: 50.0, s_chips: 10.0, s_mult: 2.0, l_chips: 15.0, l_mult: 1.0, played: 0, played_this_round: 0, visible: true },
            );
            r
        };
        let ab = make(None, Some(5));
        let ba = make(Some(5), None);
        let f_ab = with_long_run_mix(&ab, &mix, |lr| (lr.is_let_go(0), lr.is_let_go(1)));
        let f_ba = with_long_run_mix(&ba, &mix, |lr| (lr.is_let_go(0), lr.is_let_go(1)));
        assert_eq!(f_ab, (false, true), "permanent Joker first: {f_ab:?}");
        assert_eq!(f_ba, (true, false), "perishable Joker first: {f_ba:?}");
        // Between two lasting perishables at Ante 8 (0.5 antes left, both last), fewer rounds
        // remaining is let go first regardless of slot order
        let mut per_ab = make(Some(5), Some(2));
        per_ab.ante = 8;
        let mut per_ba = make(Some(2), Some(5));
        per_ba.ante = 8;
        assert_eq!(with_long_run_mix(&per_ab, &mix, |lr| (lr.is_let_go(0), lr.is_let_go(1))), (false, true));
        assert_eq!(with_long_run_mix(&per_ba, &mix, |lr| (lr.is_let_go(0), lr.is_let_go(1))), (true, false));
        // Multi-pass rental drops pushing a remaining eternal money joker past the planet-level
        // cap ($55) must still mark `past_reached` true (making `past_reached` depend strictly on
        // `past_kept`, not freezing it after pass 1)
        let mut past_multi = shop_run(&[("j_8_ball", None, None), ("j_superposition", None, None), ("j_golden", None, None)], &[]);
        past_multi.ante = 2;
        past_multi.dollars = 48.0;
        past_multi.joker_slots = 3;
        past_multi.jokers[0].rental = true;
        past_multi.jokers[1].rental = true;
        past_multi.jokers[2].eternal = true;
        with_long_run_mix(&past_multi, &mix, |lr| {
            assert!(lr.past_reached(&[], &[]), "multi-pass rental drop crossing cap must open past_reached");
        });
        // Multi-let-go mixing Sold (Negative) and Replaced: `sold_now` on each non-rental
        // zero-flow let-go joker matches `l0` (×1.00) in a shop (`arrange: true`, as `analyze`
        // runs every shop)
        let mut multi = shop_run(&[("j_8_ball", Some(Edition::Negative), None), ("j_superposition", None, None), ("j_joker", None, None)], &[]);
        multi.ante = 2;
        multi.dollars = 23.0;
        multi.joker_slots = 3;
        let data = GameData::bundled();
        let mut fresh_deck = multi.full_deck();
        fresh_deck.sort_by_key(Card::order_key);
        let ctx = Ctx { run: &multi, removal_rank: Default::default(), next_bosses: Default::default(), reroll_into: Default::default(), arrange: true, orders: Default::default(), data, base: Board::from_run(&multi, data), specs: vec![], ahead: vec![], before: vec![], fresh_deck, opts: quick() };
        let growths = growths_for(&ctx, &[]);
        let lr = value::LongRun::new(&ctx, &mix, &growths, &[], [0; 4], None);
        assert!(lr.is_sold(0) && lr.is_let_go(1) && !lr.is_sold(1), "expected Sold + Replaced");
        assert!((lr.sold_now(0).unwrap() - 1.0).abs() < 1e-9, "sold_now(0)={}", lr.sold_now(0).unwrap());
        assert!((lr.sold_now(1).unwrap() - 1.0).abs() < 1e-9, "sold_now(1)={}", lr.sold_now(1).unwrap());
    }

    #[test]
    fn leaving_the_shop_wins_a_tie_with_a_sale() {
        // Within the ranking's noise, keeping the joker (leaving) goes first (D8: leaving keeps
        // the joker to sell at a later shop)
        let opt = |label: &str, kind: &str, long: f64, reach: Option<f64>| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: Default::default(), vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: Some(0.9), survive_next: None, next_p: None, next_strength: None, flex: None, reach,
            label: label.into(), kind: kind.into(), cost: 0, p_win: 0.9, note: String::new(), money_after: 0.0,
            interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: Some(long), key: None, desc: None,
        };
        let mut v = vec![opt("sell Joker", "sell", 1.005, Some(0.6)), opt("next round", "leave", 1.0, Some(0.6))];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!(v[0].label, "next round");
        assert!(v[1].tied);
        // clearly better, it goes first
        let mut v = vec![opt("sell Joker", "sell", 1.2, Some(0.6)), opt("next round", "leave", 1.0, Some(0.6))];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!(v[0].label, "sell Joker");
    }

    #[test]
    fn leaving_walks_the_shops_a_stay_walks() {
        // The money's walk from a shop you can't afford to reroll ($3, a reroll $5): staying in
        // it and leaving it spend the same, so on the same shops ahead they find the same,
        // walk by walk. Fails if leaving draws shops of its own (its first shop ahead numbered
        // as the shop you're in)
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 3.0;
        let c = |r: u8, m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: r, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(1, 1.2, 4), c(1, 1.5, 6), c(2, 1.8, 7), c(3, 2.5, 8)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            let walk = |stay: Stay| {
                let mut gains = vec![];
                (money_value_walks(lr, &pool, &kept, 1.0, r.dollars, Stay::shops(&r, true, stay), Start::BOARD, Some(&mut gains)), gains)
            };
            let (stay, leave) = (walk(Stay::In), walk(Stay::Out));
            // the value is the mean of the walks it's read on (half of them), and they found something
            assert_eq!(stay.1.len(), value::WALKS / 2);
            assert!((stay.0 - 1.0 - stay.1.iter().sum::<f64>() / stay.1.len() as f64).abs() < 1e-9, "{}", stay.0);
            assert!(stay.1.iter().any(|&g| g > 0.0) && stay.1.iter().any(|&g| g != stay.1[0]), "{}", stay.0);
            assert!(stay == leave, "{} {}", stay.0, leave.0);
            // and the same value without the walks handed back
            assert_eq!(money_value_with(lr, &pool, &kept, 1.0, r.dollars, Stay::shops(&r, true, Stay::In), Start::BOARD), stay.0);
        });
    }


    #[test]
    fn a_stay_rerolls_the_shop_its_in_only_where_that_pays() {
        // The shop you're in has its own reroll cap, apart from the shops ahead. With $12 and a
        // reroll $5, a reroll here leaves $7, under every joker's $8: it finds nothing here and
        // takes $5 from the shops ahead, where rerolls do pay (a joker in fewer of a shop's
        // cards). So staying walks as leaving does, walk by walk. Fails with one cap for every
        // shop: staying, held to the rerolls the shops ahead want, spends the $5 here and reads
        // below leaving (1.85 against 1.92). With $30 and no interest, staying rerolls here and
        // reads above leaving (fails with no cap of the shop's own)
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 12.0;
        r.shop_rates.joker = 6.0;
        let c = |r: u8, m: f64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost: 8, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: r, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(1, 1.2), c(1, 1.5), c(2, 1.8), c(3, 2.5)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            assert_eq!(r.shop.as_ref().map(|s| s.reroll_cost), Some(5));
            let walk = |stay: Stay| {
                let mut gains = vec![];
                (money_value_walks(lr, &pool, &kept, 1.0, r.dollars, Stay::shops(&r, true, stay), Start::BOARD, Some(&mut gains)), gains)
            };
            let (stay, leave) = (walk(Stay::In), walk(Stay::Out));
            assert!(leave.1.iter().any(|&g| g > 0.0), "{}", leave.0);
            assert!(stay == leave, "{} {}", stay.0, leave.0);
        });
        // with $30 and no interest to lose (a reroll here spends before the cash-outs, one ahead
        // after them), staying rerolls here and that pays
        r.dollars = 30.0;
        r.interest_cap = 0;
        with_long_run(&r, |lr| {
            let walk = |stay: Stay| {
                let mut gains = vec![];
                (money_value_walks(lr, &pool, &kept, 1.0, r.dollars, Stay::shops(&r, true, stay), Start::BOARD, Some(&mut gains)), gains)
            };
            let (stay, leave) = (walk(Stay::In), walk(Stay::Out));
            assert!(stay.1 != leave.1, "{} {}", stay.0, leave.0);
            assert!(stay.0 > leave.0, "{} {}", stay.0, leave.0);
        });
    }

    #[test]
    fn a_money_card_is_held_to_where_it_pays_more() {
        // The Hermit pays the money it's used with, at most $20 (card.lua `Card:use_consumeable`).
        // With $4 before the Big Blind and nothing in reach to buy (no pool, rerolls out of reach),
        // the money grows by each cash-out, so held it pays more at a shop ahead; what that's
        // worth as money now is less: the $4 it pays now would have earned interest by then. It's
        // held to the first shop worth within $0.50 of the most. With $30 it pays its cap now, so
        // it isn't held. Fails if a held card's pay is read off the money now, its pay there is
        // counted without the interest using it now earns, or a later shop at the cap is chosen
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.dollars = 4.0;
        r.base_reroll_cost = 99;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Defeated", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        let hermit = Pays::Doubles(20.0);
        with_long_run(&r, |lr| {
            let paid = |money: f64| money_card_pays(lr, &[], &kept, 1.0, money, Shops::after(4), Start::BOARD, hermit);
            // (each shop's money: the one before it cashed out, `LongRun::cashed_out`; used now,
            // its $4 more cashed out with it)
            let (mut m, mut used) = (4.0, 8.0);
            let low = paid(4.0);
            assert_eq!(low.len(), 5);
            for (k, reward) in [4.0, 5.0, 3.0, 4.0].into_iter().enumerate() {
                m = lr.cashed_out(m, 0.0, reward);
                used = lr.cashed_out(used, 0.0, reward);
                let [there, worth] = low[k + 1];
                assert!((there - m.min(20.0)).abs() < 1e-9, "shop {}: {there} against ${m}", k + 1);
                assert!((worth - (4.0 + m.min(20.0) - (used - m))).abs() < 1e-9, "shop {}: {worth} against ${m}, ${used} used now", k + 1);
            }
            assert!(low[1][1] < low[1][0], "the interest counted: {low:?}");
            let (at, [about, worth]) = hold_at(&low, hermit.paid(4.0, 0.0)).expect("held");
            let most = low[1..].iter().map(|p| p[1]).fold(0.0, f64::max);
            assert!(worth >= most - 0.5 && low[1..at].iter().all(|p| p[1] < most - 0.5), "{at} {worth} {low:?}");
            assert!(worth >= 4.0 + 1.0 && about == low[at][0]);
            // capped now: no shop pays more
            let capped = paid(30.0);
            assert!(capped[1..].iter().all(|p| p[0] == 20.0 && p[1] <= 20.0), "{capped:?}");
            assert_eq!(hold_at(&capped, hermit.paid(30.0, 0.0)), None);
        });
        // Used at its shop in the walk, it pays there: a joker priced a dollar past the money the
        // first shop has is bought there only with The Hermit used at that shop (one shop walked),
        // not with it held past it, nor without it
        let mut r2 = r.clone();
        r2.joker_slots = 5;
        with_long_run(&r2, |lr| {
            let price = lr.cashed_out(4.0, 0.0, 4.0).floor() + 1.0;
            let c = Candidate {
                key: String::new(), name: String::new(), rarity: String::new(), cost: price as i64, edition: None, action: "add".into(),
                p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
                rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(2.0), long_held: None, sell_index: None, sell_tied: vec![],
            };
            let walk = |card: Option<HeldMoney>| money_value_walks(lr, std::slice::from_ref(&c), &kept, 1.0, 4.0, Shops::after(1), Start { card, ..Start::BOARD }, None);
            let held = |at: usize| Some(HeldMoney { pays: hermit, at, about: 0.0, worth: 0.0 });
            assert_eq!(walk(None), 1.0, "nothing affordable without it");
            assert_eq!(walk(held(2)), 1.0, "held past the walk's shops");
            assert!(walk(held(1)) > 1.0, "bought where it's used");
        });
    }

    #[test]
    fn money_past_the_cap_walks_the_row_an_option_leaves() {
        // A full row of two jokers, each adding more to your board (×10: 0.9 of it) than a find the
        // pool offers would (×1.5 By Ante 8: 0.5): on your row the rerolls never swap one for a
        // find, on the row a sale leaves they put one in its free slot, so the walks read the two
        // rows apart. Fails if `Spending` walks every row as yours, or (with no jokers of yours to
        // swap, the walk before 2026-12-10) gives a full row a free slot it doesn't have: the two
        // then read the same
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
        r.joker_slots = 2;
        let c = |key: &str| Candidate {
            key: key.into(), name: String::new(), rarity: String::new(), cost: 60, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(1.5), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c("a"), c("b")];
        with_long_run(&r, |lr| {
            let yours = |ratio: f64| (0..2).map(|i| (i, Owned { ratio, sells: 1.0, rent: 0.0, money: 0.0, interest: 0.0 })).collect::<Vec<_>>();
            let spending = |y: Vec<(usize, Owned)>| value::Spending::new(lr, &pool, &[], &[]).with_yours(y);
            let m = value::Spending::starts_at(lr) + 70.0;
            let sale = BoardChange { removed: vec![0], slots: 1, ..BoardChange::default() };
            let strong = spending(yours(10.0));
            let (kept, sold) = (strong.factor(lr, m), strong.factor_on(lr, m, &sale, Some(1.0)));
            assert!(sold > kept, "the sale's free slot: {sold} against your row's {kept}");
            // What the ranking reads (`option_factor`): the money past the cap against none past
            // it, on each row; on your row the factor over your money's, as before. The shops'
            // own income fills the sale's free slot at the cap already, which the sale's long run
            // counts, so it isn't counted again: money past the cap buys the same packs on both
            // rows here, and the same factor (fails if a row's factor is read over your row's at
            // the cap: the free slot ×1.5 again)
            let base = strong.factor(lr, r.dollars);
            let (kept_past, sold_past) = (strong.option_factor(lr, m, &BoardChange::default(), Some(1.0), base), strong.option_factor(lr, m, &sale, Some(1.0), base));
            assert!((sold_past - kept_past).abs() < 1e-9 * kept_past, "money past the cap on the sale's row: {sold_past} against your row's {kept_past}");
            assert!((kept_past - kept / base).abs() < 1e-12, "your row: {kept_past} against {}", kept / base);
            // Finds priced past what the shops' income buys ($300): money past the cap buys one
            // only where the sale freed its slot, so the ranking reads the sale's row higher
            // (fails if `option_factor` reads every row as yours)
            let dear = [Candidate { cost: 300, ..c("a") }, Candidate { cost: 300, ..c("b") }];
            let sp = value::Spending::new(lr, &dear, &[], &[]).with_yours(yours(10.0));
            let (base, mm) = (sp.factor(lr, r.dollars), value::Spending::starts_at(lr) + 300.0);
            let (yours_past, sale_past) = (sp.option_factor(lr, mm, &BoardChange::default(), Some(1.0), base), sp.option_factor(lr, mm, &sale, Some(1.0), base));
            assert!(sale_past > 1.2 * yours_past, "a find money past the cap buys in the sale's slot: {sale_past} against your row's {yours_past}");
            // A swap that puts on a joker worth the one it takes off (its By Ante 8 as the long
            // run reads a joker bought in place of yours, over your board with a typical find in
            // that place: the one taken off's own ratio, 1.2) leaves the walk the same row (fails
            // if that ratio is multiplied by the one taken off's again: 1.44, before 2026-12-12)
            let weak = spending(yours(1.2));
            let swap = BoardChange { removed: vec![0], added: Some(AddedJoker { sells: 1.0, rent: 0.0, money: 0.0, interest: 0.0, copied: false }), ..BoardChange::default() };
            let (same, swapped) = (weak.factor(lr, m), weak.factor_on(lr, m, &swap, Some(1.2)));
            assert!((same - swapped).abs() < 1e-9 * same, "an even swap: {swapped} against your row's {same}");
            // With none of yours to swap on a full row (every joker on it Eternal or a Negative),
            // the walk has no slot for a find: one only a sale frees (fails if a full row reads a
            // slot free that isn't there, as before 2026-12-12)
            let none = spending(vec![]);
            let (yours_m, sold_m) = (none.factor(lr, m), none.factor_on(lr, m, &sale, Some(1.0)));
            assert!(sold_m > yours_m + 1e-6, "a full row with none of yours: {yours_m} against the sale's {sold_m}");
        });
        // With a free slot (none of yours: the long run sees the row not full), a joker bought
        // into it is on the walk to swap: the finds money past the cap buys must beat it there,
        // where your row puts them in the free slot (fails if the joker bought is read as no
        // joker, or as one no find can take the place of)
        r.joker_slots = 3;
        with_long_run(&r, |lr| {
            let none = value::Spending::new(lr, &pool, &[], &[]);
            let m = value::Spending::starts_at(lr) + 70.0;
            let buy = BoardChange { added: Some(AddedJoker { sells: 1.0, rent: 0.0, money: 0.0, interest: 0.0, copied: false }), slots: -1, ..BoardChange::default() };
            let (yours_m, bought) = (none.factor(lr, m), none.factor_on(lr, m, &buy, Some(1.34)));
            assert!(bought < yours_m - 1e-6, "the last free slot bought into: {bought} against your row's {yours_m}");
            // An Eternal one bought there (`added` none: no find takes its place) leaves no slot
            // for a find at all: lower still (fails if it reads a slot that isn't there, as
            // before 2026-12-12, the same as your free one)
            let eternal = BoardChange { slots: -1, ..BoardChange::default() };
            let locked = none.factor_on(lr, m, &eternal, None);
            assert!(locked < bought - 1e-6, "an Eternal in the last free slot: {locked} against a joker to swap there {bought}");
            // what the ranking reads (`option_factor`), with finds the shops' income can't buy
            // ($300): money past the cap puts one in your free slot, but on the row the buy leaves
            // it must beat the joker bought (fails if that row reads your free slot)
            let dear = [Candidate { cost: 300, ..c("a") }, Candidate { cost: 300, ..c("b") }];
            let sp = value::Spending::new(lr, &dear, &[], &[]);
            let (base, mm) = (sp.factor(lr, r.dollars), value::Spending::starts_at(lr) + 300.0);
            let (yours_past, bought_past) = (sp.option_factor(lr, mm, &BoardChange::default(), Some(1.0), base), sp.option_factor(lr, mm, &buy, Some(1.34), base));
            assert!(bought_past < yours_past - 1e-6, "money past the cap on the last free slot bought into: {bought_past} against your row's {yours_past}");
        });
        // A full row's pool joker is read against your board with the joker it replaced sold for
        // a typical find: over your board it's that over the replaced one's ratio, so a find as
        // good as the joker it would replace nets nothing (fails if the walk reads it as found
        // on a free slot)
        let as_good = Candidate { sell_index: Some(0), long_mult: Some(2.0), ..c("c") };
        let mine = [(0, Owned { ratio: 2.0, sells: 0.0, rent: 0.0, money: 0.0, interest: 0.0 })];
        assert_eq!(value::over_yours(std::slice::from_ref(&as_good), &mine), vec![1.0]);
        assert_eq!(value::over_yours(&[as_good], &[]), vec![2.0]);
    }

    /// Your joker to swap on the money's walk past the cap is read grown as the long run grows
    /// yours, not as a pool joker: the pool holds none you hold (`shop_pool`, Showman aside), so until the
    /// independent review of 2026-12-13 a held Green Joker's copy read flat, about 4x low
    #[test]
    fn money_past_the_cap_reads_your_growing_joker_grown() {
        let mut r = shop_run(&[("j_green_joker", None, None), ("j_joker", None, None)], &[]);
        r.joker_slots = 2;
        r.dollars = 90.0;
        let (rounds, checkpoints) = value::Growths::plan(value::antes_left(&r));
        let k = checkpoints.len();
        let g = crate::sim::JokerGrowth { key: "j_green_joker".into(), start: [0.0, 1.0, 0.0], at: vec![[20.0, 1.0, 0.0]; k], gone: vec![0.0; k] };
        let owned = vec![Some(g.clone()), None];
        let mut pool = std::collections::HashMap::new();
        pool.insert("j_green_joker".to_string(), g);
        let ratios = |pool| {
            let gr = value::Growths { checkpoints: checkpoints.clone(), rounds, owned: owned.clone(), pool };
            with_long_run_grown(&r, &[], Some(gr), |lr| {
                assert!(lr.full);
                lr.swap_ratios(&[0, 1])
            })
        };
        // as in play (the pool without it) and with its growth in the pool read alike
        let (played, pooled) = (ratios(Default::default()), ratios(pool));
        assert_eq!(played.len(), 2);
        for (a, b) in played.iter().zip(&pooled) {
            assert_eq!(a.0, b.0);
            assert!((a.1 - b.1).abs() < 1e-9 * b.1.max(1.0), "{played:?} {pooled:?}");
        }
        // and the Green Joker grown to +20 Mult reads well above the plain Joker's +4
        assert!(played[0].1 > 2.0 * played[1].1, "{played:?}");
    }

    #[test]
    fn money_past_the_cap_reads_a_swap_in_the_long_runs_own_unit() {
        // On an analysed full row, the joker an option buys in place of yours carries its By
        // Ante 8 as the shop's options read it (`long_mult`: against your board with that joker
        // sold for a typical find, `LongRun::ratio`, with its floor), and your jokers to swap are
        // in that unit (`swap_yours`: a copy of each bought in its own place over the same
        // baseline): the walk past the cap from the row the buy leaves is the walk from your row
        // with that joker of yours read at the bought one's By Ante 8, and an even swap (a copy
        // of your joker, its price its sale) reads your row. With finds the pool offers between
        // that By Ante 8 and the same ×your joker's ratio (before 2026-12-12 the walk read it so,
        // its ratio taken twice), the two readings buy differently
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None)], &[]);
        r.joker_slots = 2;
        r.dollars = 90.0;
        with_long_run(&r, |lr| {
            assert!(lr.full, "a full row the long run sees full");
            let yours = swap_yours(lr, &[0, 1]);
            assert_eq!(yours.len(), 2, "{yours:?}");
            let (r0, r1) = (yours[0].1.ratio, yours[1].1.ratio);
            // (the option's By Ante 8 as `long_mult` reads a joker on offer that isn't eternal)
            let long_mult = |j: &Joker, cost: i64, sells: i64| lr.ratio(lr.long_of(j, Some(0), cost, false), Some(0)).max(lr.floor_for(cost, sells, false, j, Some(0)));
            let copy = &lr.ctx.base.jokers[0];
            let even = long_mult(copy, r.jokers[0].sell_value, r.jokers[0].sell_value);
            assert!((even - r0).abs() < 1e-9 * r0, "a copy of your joker bought in its place reads its ratio: {even} against {r0}");
            let j = Joker::from_key("j_scary_face", data).unwrap();
            let added = long_mult(&j, 4, 2);
            let twice = added * r0;
            let top = twice.min(r1);
            assert!((r0 - 1.0).abs() > 0.03 && added < top - 0.05, "the jokers' ratios {r0} {r1}, the bought one's By Ante 8 {added}");
            let find = |key: &str| Candidate {
                key: key.into(), name: String::new(), rarity: String::new(), cost: 20, edition: None, action: "add".into(),
                p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
                rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some((added + top) / 2.0), long_held: None, sell_index: None, sell_tied: vec![],
            };
            let pool = [find("a"), find("b")];
            let m = value::Spending::starts_at(lr) + 60.0;
            let sp = value::Spending::new(lr, &pool, &[], &[]).with_yours(yours.clone());
            let row = BoardChange::joker(&r, &lr.ctx.base, (&j, false, 2), Some(0), None);
            let bought = sp.factor_on(lr, m, &row, Some(added));
            let as_yours = |ratio: f64| {
                let mut y = yours.clone();
                y[0].1 = Owned { ratio, sells: 2.0, ..y[0].1 };
                value::Spending::new(lr, &pool, &[], &[]).with_yours(y).factor(lr, m)
            };
            assert!((bought - as_yours(added)).abs() < 1e-9 * bought, "the buy's row: {bought} against your row with it read at {added}: {}", as_yours(added));
            assert!((as_yours(twice) - as_yours(added)).abs() > 1e-3 * bought, "the test can tell the ratio taken twice: {} against {}", as_yours(twice), as_yours(added));
            // (the even swap's row reads your row, its sale's money aside: a copy of yours sold for
            // its sale value, so the same jokers and the same money)
            let swap = BoardChange::joker(&r, &lr.ctx.base, (copy, false, r.jokers[0].sell_value), Some(0), None);
            let (on_swap, on_yours) = (sp.factor_on(lr, m, &swap, Some(even)), sp.factor(lr, m));
            assert!((on_swap - on_yours).abs() < 1e-6 * on_yours, "an even swap's row {on_swap} against yours {on_yours}");
            // Another long run of the same state (`LongRun::past_cap`) walks your row as this one
            // does, your jokers to swap with it (until 2026-12-12 none, and a slot it doesn't have)
            let again = value::Spending::of(lr.antes_left, sp.curve());
            assert!((again.factor(lr, m) - on_yours).abs() < 1e-12 * on_yours, "{} against {on_yours}", again.factor(lr, m));
            let bare = value::Spending::of(lr.antes_left, value::Spending::new(lr, &pool, &[], &[]).curve());
            assert!((bare.factor(lr, m) - on_yours).abs() > 1e-3 * on_yours, "the test can tell a walk with none of yours: {} against {on_yours}", bare.factor(lr, m));
        });
        // A full row holding a perishable that runs out before Ante 8: the long run doesn't see it
        // full, but your joker that lasts is still yours to swap on the walk, and the perishable's
        // slot reads free (`LongRun::runs_out`, `Spending::with_running_out`): a find lands there
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, Some(2))], &[]);
        r.joker_slots = 2;
        r.dollars = 90.0;
        with_long_run(&r, |lr| {
            assert!(!lr.full && lr.sell_base.is_empty(), "the perishable runs out: {}", lr.full);
            assert_eq!(lr.runs_out, vec![1]);
            let yours = swap_yours(lr, &[0, 1]);
            assert_eq!(yours.iter().map(|e| e.0).collect::<Vec<_>>(), vec![0], "{yours:?}");
            let find = |key: &str, sell_index: Option<usize>| Candidate {
                key: key.into(), name: String::new(), rarity: String::new(), cost: 6, edition: None, action: "add".into(),
                p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
                rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(1.3), long_held: None, sell_index, sell_tied: vec![],
            };
            let m = value::Spending::starts_at(lr) + 60.0;
            let walk = |pool: &[Candidate], running_out: bool, mine: &[(usize, Owned)]| {
                let sp = value::Spending::new(lr, pool, &[], &[]);
                let sp = if running_out { sp.with_running_out(lr.runs_out.clone()) } else { sp };
                sp.with_yours(mine.to_vec()).factor(lr, m)
            };
            // (none of yours to swap: the walk buys only where a slot is free, the perishable's)
            let (slot, none) = (walk(&[find("a", None)], true, &[]), walk(&[find("a", None)], false, &[]));
            assert!(slot > none + 1e-6, "a find takes the perishable's slot: {slot} against {none}");
            let free = walk(&[find("a", None)], true, &yours);
            // (the pool read with no sale there: none of yours given back for it, whatever joker
            // of yours it was raced against)
            assert!((walk(&[find("a", Some(0))], true, &yours) - free).abs() < 1e-12 * free, "{} against {free}", walk(&[find("a", Some(0))], true, &yours));
        });
    }

    #[test]
    fn a_money_tarots_reach_walk_reads_the_same_as_a_share_of_your_reach() {
        // The money tarots' and a held money card's walks read next-ante reach as a share of your
        // board's (`tarot_values`, `hold_plan`: so your jokers to swap are in the unit next-ante
        // strength reads them, `Yours::reach`), which rests on the walk being linear in its gains
        // (its buy bar a share of what a shop's joker adds per dollar): with none of yours to
        // swap, the share read back as reach is the walk in reach itself
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.joker_slots = 3;
        r.dollars = 12.0;
        let c = |reach: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![reach], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: None, long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(0.9, 5), c(0.75, 4), c(0.62, 6)];
        let reach_now = 0.6;
        with_long_run(&r, |lr| {
            for money in [0.0, 6.0, 12.0, 30.0] {
                let raw = |c: &Candidate| c.reach[0];
                let share = |c: &Candidate| c.reach[0] / reach_now;
                let a = money_value(lr, &pool, &Kept::Weighted(&raw), reach_now, money, true, &Default::default());
                let b = reach_now * money_value(lr, &pool, &Kept::Weighted(&share), 1.0, money, true, &Default::default());
                assert!((a - b).abs() < 1e-9, "${money}: {a} against {b}");
            }
        });
        // On a full row the money buys a find only in place of one of yours (`Yours::reach`), at
        // that one's loss: a weak Joker of yours is swapped for more than a strong one (fails if
        // the tarots' walk drops your jokers: both read the same)
        r.joker_slots = 1;
        with_long_run(&r, |lr| {
            let share = |c: &Candidate| c.reach[0] / reach_now;
            let one = |ratio: f64| (vec![Owned { ratio, sells: 1.0, rent: 0.0, money: 0.0, interest: 0.0 }], vec![1.0; pool.len()]);
            let weak = money_value(lr, &pool, &Kept::Weighted(&share), 1.0, 12.0, true, &one(1.05));
            let strong = money_value(lr, &pool, &Kept::Weighted(&share), 1.0, 12.0, true, &one(3.0));
            assert!(weak > strong + 0.05, "{weak} against {strong}");
        });
    }

    #[test]
    fn temperance_held_pays_the_jokers_the_walk_buys() {
        // Temperance pays your jokers' sell values (card.lua `Card:use_consumeable`, each one's
        // `sell_cost`: half its price, at least $1). A joker the walk buys in a shop adds its sell
        // value at the shops after it, never before: fails if its pay stays the board's now, or
        // reads a joker bought before it's bought
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.dollars = 20.0;
        r.base_reroll_cost = 99;
        r.joker_slots = 5;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Defeated", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(2.0, 6), c(1.8, 5)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        let now = r.jokers.iter().map(|j| j.sell_value).sum::<i64>() as f64;
        let temperance = Pays::SellValues { cap: 50.0, now };
        with_long_run(&r, |lr| {
            let paid = money_card_pays(lr, &pool, &kept, 1.0, 20.0, Shops::after(3), Start::BOARD, temperance);
            // (the first shop's reading is before its buys)
            let there: Vec<f64> = paid.iter().map(|p| p[0]).collect();
            assert_eq!(there[1], now, "{paid:?}");
            assert!(there[3] > there[1] + 0.5 && there[3] >= there[2], "{paid:?}");
            // each joker found sells for $3 or $2: no more than three bought by then
            assert!(there[3] <= now + 3.0 * 3.0, "{paid:?}");
        });
    }

    #[test]
    fn skipping_walks_the_shops_playing_walks() {
        // Skip-or-play from a shop with $0 before the Big Blind: playing it has its shop after
        // it (its money in the option's: `prepaid`), where $0 buys nothing and rerolls nothing;
        // skipping has no shop there (`dropped`). So from the shop after the Boss on, both walk
        // with the same money and should find the same, walk by walk. Fails if the skip side
        // draws its first shop as the play side's first, the one after the blind it skips
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 0.0;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Defeated", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |r: u8, m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: r, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(1, 1.2, 4), c(1, 1.5, 6), c(2, 1.8, 7), c(3, 2.5, 8)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            let walk = |shops: Shops| {
                let mut gains = vec![];
                (money_value_walks(lr, &pool, &kept, 1.0, 0.0, shops, Start::BOARD, Some(&mut gains)), gains)
            };
            let play = walk(Shops { prepaid: 1, ..Shops::after(2) });
            let skip = walk(Shops { dropped: 1, ..Shops::after(1) });
            assert!(play.1.iter().any(|&g| g > 0.0) && play.1.iter().any(|&g| g != play.1[0]), "{}", play.0);
            assert!(play == skip, "{} {}", play.0, skip.0);
        });
    }

    #[test]
    fn an_investment_tags_money_comes_at_the_bosss_cash_out() {
        // An Investment Tag pays its dollars at the next boss's cash-out (tag.lua
        // `Tag:apply_to_run`, 'eval'): skipping the Small Blind for it, the shops after the boss
        // find more with its $25, the shop after the Big Blind (before the boss) the same. Fails
        // if `Shops::boss_bonus` lands on another cash-out, or on none
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 0.0;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Select", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |r: u8, m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: r, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let pool = [c(1, 1.2, 4), c(1, 1.5, 6), c(2, 1.8, 7), c(3, 2.5, 8)];
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            let skip = |after: usize, bonus: i64| money_value_with(lr, &pool, &kept, 1.0, 0.0, Shops { dropped: 1, boss_bonus: bonus, ..Shops::after(after) }, Start::BOARD);
            // this ante: the shop after the Big Blind alone, before the boss pays it
            assert_eq!(skip(1, 25), skip(1, 0));
            // the shops after the boss: the boss's reward and the $25
            assert!(skip(3, 25) > skip(3, 0) + 0.01, "{} vs {}", skip(3, 25), skip(3, 0));
        });
    }

    #[test]
    fn a_weak_find_leaves_the_money_for_a_better_one() {
        // A shop more with $4 before the Big Blind, where only a weak $3 find is in reach, and
        // after it the same shops with the same money: a player can pass a find, so the walk's
        // policies with it find no less (`BUY_BARS`; read without the shop left as a whole,
        // `money_walks`' leave, which would hide them). Fails if every walk buys whatever adds
        // anything: the weak find there leaves $3 short of the strong $11 one after the Big Blind
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 4.0;
        r.base_reroll_cost = 99;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        // (the Small Blind the one played: the first shop after it, its money in the $4, the
        // second after the Big Blind's $4)
        r.blinds = vec![blind("Small", "Current", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            // (the strong one in reach after the Big Blind's cash-out only with the $4 kept)
            let after = 4.0 + 4.0 + lr.round_money_now();
            let strong = after.floor() as i64;
            assert!(4.0 - 3.0 + 4.0 + lr.round_money_now() < strong as f64, "${strong}");
            let pool = [c(1.01, 3), c(2.0, strong)];
            let policies = value::walk_policies(lr, &pool, &kept, 1.0, 4.0, Shops { prepaid: 1, ..Shops::after(2) }, Start::BOARD, None, None, None);
            let with = 1.0 + policies.map_or(0.0, |b| b.1) / (value::WALKS / 2) as f64;
            let without = money_value_with(lr, &pool, &kept, 1.0, 4.0, Shops { dropped: 1, ..Shops::after(1) }, Start::BOARD);
            assert!(without > 1.1, "the strong find bought: {without}");
            assert!(with >= without - 0.005, "a shop more: {with} against {without}");
        });
    }

    #[test]
    fn a_find_worth_its_price_can_wait_for_a_better_one() {
        // As above, but the $3 find clears every bar (it adds more for each dollar than the
        // strong one does), so no bar leaves it: only leaving that shop as it comes keeps the $4
        // for the strong find after the Big Blind (`money_walks`: a shop paid for up front can be
        // left, the walk from there the one without it). Fails if the walk with a shop more up
        // front must shop in it
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 4.0;
        r.base_reroll_cost = 99;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Current", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            let strong = (4.0 + 4.0 + lr.round_money_now()).floor() as i64;
            assert!(4.0 - 3.0 + 4.0 + lr.round_money_now() < strong as f64, "${strong}");
            assert!(0.6 / 3.0 > 1.4 / strong as f64);
            let pool = [c(1.6, 3), c(2.4, strong)];
            let with = money_value_with(lr, &pool, &kept, 1.0, 4.0, Shops { prepaid: 1, ..Shops::after(2) }, Start::BOARD);
            let without = money_value_with(lr, &pool, &kept, 1.0, 4.0, Shops { dropped: 1, ..Shops::after(1) }, Start::BOARD);
            assert!(without > 1.8, "the strong find bought: {without}");
            assert!(with >= without - 0.01, "a shop more: {with} against {without}");
            // the shop left: the Big Blind gets the board the walk started with
            let by = value::money_value_by_shop(lr, &pool, &kept, 1.0, 4.0, Shops { prepaid: 1, ..Shops::after(2) }, Start::BOARD, None);
            assert!(by.len() == 2 && by[0] == 1.0 && (by[1] - with).abs() < 1e-9, "{by:?} {with}");
        });
    }

    #[test]
    fn the_walk_reads_the_chance_after_each_shop() {
        // The shop before the Big Blind, then the one after it: what's kept after the first lifts
        // the Big Blind (skip-or-play's play side), the last is the walk's own value. Fails if the
        // first is read after the last shop, or the last isn't `money_value_with`'s
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        // (a free slot for the walk's finds: `Start::BOARD` has none of yours to swap, so a full
        // row has no slot for them, `walk_policies`' `open_slots`; before 2026-12-12 it read one)
        r.joker_slots = 2;
        r.dollars = 10.0;
        r.base_reroll_cost = 99;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Current", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let c = |m: f64, cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(m), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        let kept = Kept::Weighted(&long);
        with_long_run(&r, |lr| {
            let shops = Shops { prepaid: 1, ..Shops::after(2) };
            let pool = [c(1.5, 4), c(1.5, 5)];
            let by = value::money_value_by_shop(lr, &pool, &kept, 1.0, 10.0, shops, Start::BOARD, None);
            let all = money_value_with(lr, &pool, &kept, 1.0, 10.0, shops, Start::BOARD);
            assert_eq!(by.len(), 2, "{by:?}");
            assert!((by[1] - all).abs() < 1e-9, "{by:?} {all}");
            assert!(by[0] > 1.2 && by[0] <= by[1] + 1e-9, "{by:?}");
            // nothing in reach before the Big Blind: it's lifted by nothing
            let by = value::money_value_by_shop(lr, &pool, &kept, 1.0, 0.0, shops, Start::BOARD, None);
            assert_eq!(by[0], 1.0, "{by:?}");
            assert!(by[1] > 1.0, "{by:?}");
        });
    }

    #[test]
    fn the_walk_pays_what_a_round_pays_on_your_board() {
        // Golden Joker pays $4 at a won round's end (card.lua `calculate_dollar_bonus`), on top
        // of the hands left: from $0, the shop after the Big Blind has its $4 and the round's
        // money to spend, no more (rerolls out of reach). Fails if a round pays the blind's
        // reward and a flat hand's money ($5), or the reward twice
        let mut r = shop_run(&[("j_golden", None, None), ("j_joker", None, None)], &[]);
        r.ante = 1;
        r.dollars = 0.0;
        r.joker_slots = 3;
        r.base_reroll_cost = 99;
        let blind = |slot: &str, state: &str, reward: i64| crate::save::BlindSlot { slot: slot.into(), key: String::new(), name: slot.into(), state: state.into(), target: 300.0, reward, skip_tag: None };
        r.blinds = vec![blind("Small", "Defeated", 3), blind("Big", "Upcoming", 4), blind("Boss", "Upcoming", 5)];
        let find = |cost: i64| Candidate {
            key: String::new(), name: String::new(), rarity: String::new(), cost, edition: None, action: "add".into(),
            p_win: vec![], p_win_delta: vec![], reach: vec![], reach_delta: vec![], score_gain: 0.0, missing_gold: false,
            rarity_n: 1, precise: false, sims: 0, rounds: vec![], before: vec![], per_shop: None, roles: vec![], note: None, desc: None, growth: None, long_mult: Some(1.5), long_held: None, sell_index: None, sell_tied: vec![],
        };
        let long = |c: &Candidate| c.long_mult.unwrap_or(1.0);
        with_long_run(&r, |lr| {
            let round = lr.round_money_now();
            assert!(round >= 5.0, "Golden Joker's $4 and a hand left at least: {round}");
            let v = |cost: i64| money_value_with(lr, &[find(cost)], &Kept::Weighted(&long), 1.0, 0.0, Shops::after(1), Start::BOARD);
            // the Big Blind's $4, no interest on $0, the round's money
            let paid = (4.0 + round).floor() as i64;
            assert!(v(paid) > 1.0, "a ${paid} find: {}", v(paid));
            assert_eq!(v(paid + 1), 1.0, "a ${} find", paid + 1);
            // the rent off first, the interest on what's left
            assert_eq!(lr.cashed_out(12.0, 3.0, 4.0), 9.0 + 4.0 + 1.0 + round);
            // Golden Joker sold for its $2: its $4 a round stops, so the shop after the Big Blind
            // has $4 less from the round. Fails if the walk pays your board's round money on the
            // board an option leaves
            let data = GameData::bundled();
            let sale = BoardChange::sale(&r, &Board::from_run(&r, data), 0, Some(lr));
            assert!((sale.money + 4.0).abs() < 0.5, "{sale:?}");
            let sold = |cost: i64| money_value_with(lr, &[find(cost)], &Kept::Weighted(&long), 1.0, 2.0, Shops::after(1), sale.start(&[], 1.0, 0.0, None, &[]));
            let paid_sold = (2.0 + 4.0 + round + sale.money).floor() as i64;
            assert!(paid_sold < paid, "${paid_sold} against ${paid}");
            assert!(sold(paid_sold) > 1.0, "a ${paid_sold} find: {}", sold(paid_sold));
            assert_eq!(sold(paid_sold + 1), 1.0, "a ${} find", paid_sold + 1);
            // a board whose round money falls below nothing (each measure on the rounds it wins)
            // is paid nothing for the round, not charged: the shop has the $2 and the Big
            // Blind's $4. Fails if the walk takes a round's money below $0
            let mut broke = sale.start(&[], 1.0, 0.0, None, &[]);
            broke.money = -(round + 10.0);
            let poor = |cost: i64| money_value_with(lr, &[find(cost)], &Kept::Weighted(&long), 1.0, 2.0, Shops::after(1), broke);
            assert!(poor(6) > 1.0, "a $6 find: {}", poor(6));
            assert_eq!(poor(7), 1.0, "a $7 find");
            // and one bought pays its $4 on the board it joins
            let mut shop = shop_run(&[("j_joker", None, None)], &["j_golden"]);
            shop.ante = 1;
            shop.joker_slots = 3;
            with_long_run(&shop, |lb| {
                let buy = BoardChange::joker(&shop, &Board::from_run(&shop, data), (&Joker::from_key("j_golden", data).unwrap(), false, 3), None, Some(lb));
                assert!((buy.money - 4.0).abs() < 0.5 && buy.added.is_some_and(|a| a.money == buy.money), "{buy:?}");
            });
            // a joker bought in place of one of yours: the board it leaves against yours as one
            // difference. At 50 cents a hand left, what a stronger board's hands left add (about
            // $0.10 a round here) can't pass the draws' threshold on its own ($0.5 an ante),
            // while Golden Joker's $4 always does. Fails if the swap's money is the sum of the two
            // measures (−$4 exactly: the hands left dropped)
            let mut full = shop_run(&[("j_golden", None, None), ("j_joker", None, None)], &["j_cavendish"]);
            full.ante = 1;
            full.joker_slots = 2;
            full.money_per_hand = 0.5;
            with_long_run(&full, |lf| {
                assert_eq!(lf.owned_round_money(0), 4.0);
                let swap = BoardChange::joker(&full, &Board::from_run(&full, data), (&Joker::from_key("j_cavendish", data).unwrap(), false, 2), Some(0), Some(lf));
                assert_eq!(swap.added.map(|a| a.money), Some(0.0), "{swap:?}");
                assert!(swap.money > -3.97 && swap.money < -3.5, "{swap:?}");
            });
            // To the Moon sold: the board it leaves pays $1 less interest for each $5 (the run's
            // rate, 2 with it, back to 1), on whatever the walk holds then, apart from the round's
            // money, which the cash-out floors at $0: at $25 with a round that pays nothing, $5
            // less. Fails if its interest is a round's money (the floor takes it) or is left with
            // the run's rate
            let mut moon = shop_run(&[("j_to_the_moon", None, None), ("j_joker", None, None)], &[]);
            moon.ante = 1;
            moon.dollars = 25.0;
            moon.interest_amount = 2;
            with_long_run(&moon, |lm| {
                let sale = BoardChange::sale(&moon, &Board::from_run(&moon, data), 0, Some(lm));
                assert_eq!(sale.interest, -1.0, "{sale:?}");
                assert_eq!(sale.start(&[], 1.0, 0.0, None, &[]).interest, -1.0);
                assert_eq!(lm.cash_out(25.0, 0.0, 0.0, -100.0, 0.0) - lm.cash_out(25.0, 0.0, 0.0, -100.0, sale.interest), 5.0);
                // and one bought adds its $1 for each $5 at $40, up to the cap's 5 of them: $5 a round
                let buy = BoardChange::joker(&moon, &Board::from_run(&moon, data), (&Joker::from_key("j_to_the_moon", data).unwrap(), false, 2), Some(1), Some(lm));
                assert_eq!(buy.interest, 1.0 - 0.0, "{buy:?}");
                assert_eq!(lm.cash_out(40.0, 0.0, 0.0, 0.0, buy.interest) - lm.cash_out(40.0, 0.0, 0.0, 0.0, 0.0), 5.0);
            });
            // on a deck that pays no interest (Green Deck, `RunState::interest`), neither the
            // run's rate nor To the Moon's raise pays any, and nothing changes when it's sold.
            // Fails if the cash-out reads the rate without the deck's rule
            let mut green = moon.clone();
            green.no_interest = true;
            with_long_run(&green, |lg| {
                let sale = BoardChange::sale(&green, &Board::from_run(&green, data), 0, Some(lg));
                assert_eq!(lg.cash_out(25.0, 0.0, 4.0, 0.0, 0.0), 29.0);
                assert_eq!(lg.cash_out(25.0, 0.0, 4.0, 0.0, sale.interest), 29.0);
                assert_eq!(lg.cashed_out(25.0, 0.0, 4.0), 29.0 + lg.round_money_now().max(0.0));
            });
            // and the round goals Best play and the simulated player play to price a discard
            // left at the deck's rate, a hand left at its own. Fails if `round_goals` drops
            // the run's `money_per_discard`
            green.money_per_discard = 1.0;
            green.money_per_hand = 2.0;
            with_long_run(&green, |lg| {
                let g = lg.round_goals(false, 0.0, false, None, &Board::from_run(&green, data), (&[], &[]));
                assert_eq!((g.per_hand, g.per_discard), (2.0, 1.0));
            });
            // and the walk pays it so: from $25, the shop after the Big Blind has its $4, the
            // round's money and $10 of interest on your board, $5 on the board without To the
            // Moon. Fails if the walk leaves a board's interest at the run's rate
            moon.blinds = r.blinds.clone();
            moon.base_reroll_cost = 99;
            moon.joker_slots = 3;
            with_long_run(&moon, |lm| {
                let round = lm.round_money_now().max(0.0);
                let paid = (25.0 + 4.0 + 10.0 + round).floor() as i64;
                let walk = |cost: i64, from: Start| money_value_with(lm, &[find(cost)], &Kept::Weighted(&long), 1.0, 25.0, Shops::after(1), from);
                assert!(walk(paid, Start::BOARD) > 1.0, "a ${paid} find: {}", walk(paid, Start::BOARD));
                let lower = Start { interest: -1.0, ..Start::BOARD };
                assert_eq!(walk(paid, lower), 1.0, "a ${paid} find without To the Moon");
                assert!(walk(paid - 5, lower) > 1.0, "a ${} find without To the Moon", paid - 5);
            });
            // To Do List on offer pays on the hand the shop's card names (Two Pair: about $1.25 a
            // round on this board), not on none. Fails if the walk measures the game data's
            // joker, not the card on offer
            let mut todo = shop_run(&[("j_joker", None, None)], &["j_todo_list"]);
            todo.ante = 1;
            todo.joker_slots = 2;
            if let Some(j) = todo.shop.as_mut().and_then(|s| s.jokers.first_mut()) {
                j.ability["to_do_poker_hand"] = "Two Pair".into();
            }
            with_long_run(&todo, |lt| {
                let buy = BoardChange::joker(&todo, &Board::from_run(&todo, data), (&Joker::from_save(&todo.shop.as_ref().unwrap().jokers[0], data), false, 2), None, Some(lt));
                assert!(buy.money > 0.75, "{buy:?}");
            });
            // and the same card in an open pack, read from its save as the shop's is. Fails if a
            // pack's joker is the game data's (no hand: it pays nothing)
            let card = crate::save::ItemCard { key: "j_todo_list".into(), name: "To Do List".into(), set: "Joker".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::json!({ "extra": { "dollars": 4, "poker_hand": "Two Pair" }, "to_do_poker_hand": "Two Pair" }) };
            let picked = Joker::from_pack(&card, data).unwrap();
            assert_eq!(picked.to_do_hand, Joker::from_save(&todo.shop.as_ref().unwrap().jokers[0], data).to_do_hand);
            assert!(picked.to_do_hand.is_some());
            // Grabber's hand a round: a round won pays a hand more left over. Fails if a
            // voucher leaves the walk's round money as yours
            let grab = shop_run(&[("j_joker", None, None)], &[]);
            with_long_run(&grab, |lg| {
                let after = { let mut a = grab.clone(); a.round_hands += 1; a };
                let v = BoardChange::voucher(&grab, &after, Some(lg));
                assert!(v.money > 0.5 && v.money < 1.5, "{v:?}");
            });
        });
    }

    #[test]
    fn a_slope_never_takes_an_estimate_past_where_it_can_go() {
        // An estimate that is nothing up to a chance of 2% and climbs steeply from there (the
        // next ante's survival with the shops ahead, near none), read at 3 wins in 100 rounds:
        // the chance's standard error is 1.7%, two of them reach below no chance at all
        let f = |x: f64| (x - 0.02).max(0.0) * 10.0;
        let (down, up) = slope_at(f, f(0.03), 0.03, 100);
        let se = (0.03f64 * 0.97 / 100.0).sqrt();
        // two standard errors down take it to what it is at no chance (0), not below: with the
        // slope at the point (10) they'd take it to -0.24. Fails if the slope is read at the
        // point, or over the part of the range inside 0..1 only
        assert!((2.0 * se * down - f(0.03)).abs() < 1e-9, "{down}");
        // and up by what it gains over the two above
        assert!((2.0 * se * up - (f(0.03 + 2.0 * se) - f(0.03))).abs() < 1e-9, "{up}");
        // a chance none of whose rounds was won has no rounds' luck below it
        assert_eq!(slope_at(f, 0.0, 0.0, 100).0, 0.0);
    }

    #[test]
    fn shop_options_are_told_apart_on_their_paired_rounds() {
        // Each option's rank with what it owes to its simulated rounds' luck (`compare::Noise`):
        // `luck` is each round's part as a share of the rank, the same rounds for every option
        let opt = |label: &str, kind: &str, long: f64, luck: &[f64]| ShopOption { then: None, board: Default::default(), hold: None, offer: None,
            tied: false, rounds: Default::default(), noise: compare::Noise { parts: vec![(ROUNDS, luck.iter().map(|&x| [x, x]).collect())] }, vs_keep: None, beats_keep: None, rank: None, sell_index: None, sell_key: None, survive: Some(0.9), survive_next: None, next_p: None, next_strength: None, flex: None, reach: Some(0.6),
            label: label.into(), kind: kind.into(), cost: 0, p_win: 0.9, note: String::new(), money_after: 0.0,
            interest_now: 0, interest_after: 0, unaffordable: false, money_gain: 0.0, long_mult: Some(long), key: None, desc: None,
        };
        // your board's rounds: each moves the rank by up to 0.2% of it, 100 of them (an error of
        // 2% of the rank, were it not shared)
        let yours: Vec<f64> = (0..100).map(|i| if i % 2 == 0 { 0.002 } else { -0.002 }).collect();
        // a sale that changes no round (the same rounds' luck) and is money alone, 4% of the rank
        // (long run 1.08, half of it in the rank): told from leaving at the margin for what no
        // round shows (3%), though each rank's own error is 2%. Fails if the two aren't paired
        // round by round (their difference's error would be near 3% of the rank, two of them 6%)
        let mut v = vec![opt("next round", "leave", 1.0, &yours), opt("sell Joker", "sell", 1.08, &yours)];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!((v[0].label.as_str(), v[0].beats_keep, v[1].tied), ("sell Joker", Some(true), false), "{:?}", v[0].vs_keep);
        // under the margin, it's a tie and leaving goes first (D8)
        let mut v = vec![opt("next round", "leave", 1.0, &yours), opt("sell Joker", "sell", 1.04, &yours)];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!((v[0].label.as_str(), v[1].beats_keep, v[1].tied), ("next round", Some(false), true));
        // a joker 5% ahead on rounds of its own (it wins some yours lose and loses others: the
        // difference's error about 3% of the rank): not a finding, leaving first; the old 3% band
        // took it. The same gap on rounds that differ little is one
        let other: Vec<f64> = (0..100).map(|i| if i % 4 < 2 { 0.002 } else { -0.002 }).collect();
        let mut v = vec![opt("next round", "leave", 1.0, &yours), opt("Joker", "joker", 1.10, &other)];
        rank_options(&mut v, 0.6, 300, 300);
        let VsKeep { gap, error_down: error, .. } = v[1].vs_keep.unwrap();
        assert!(gap > 0.04 && error > 0.025, "{gap} {error}");
        assert_eq!((v[0].label.as_str(), v[1].beats_keep, v[1].tied), ("next round", Some(false), true));
        let near: Vec<f64> = yours.iter().enumerate().map(|(i, x)| if i < 4 { -x } else { *x }).collect();
        let mut v = vec![opt("next round", "leave", 1.0, &yours), opt("Joker", "joker", 1.10, &near)];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!((v[0].label.as_str(), v[0].beats_keep), ("Joker", Some(true)), "{:?}", v[0].vs_keep);
        // nothing is listed above keeping your money that isn't found better than it: a pack
        // under it in value whose own luck is wide (so the joker leading the list can't be told
        // from it) goes below, shown tied with keeping your money. Fails if ties are made from
        // the top down alone (the pack would share the joker's tie, above leaving)
        let wide: Vec<f64> = (0..100).map(|i| if i % 4 < 2 { 0.004 } else { -0.004 }).collect();
        let mut v = vec![opt("Arcana Pack", "pack", 0.98, &wide), opt("Joker", "joker", 1.10, &yours), opt("next round", "leave", 1.0, &yours)];
        assert!(!clearly_better(&{ let mut j = v[1].clone(); j.rank = Some(option_value(&j, 0.01, 0.03)); j }, &{ let mut p = v[0].clone(); p.rank = Some(option_value(&p, 0.01, 0.03)); p }));
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!(v.iter().map(|o| (o.label.as_str(), o.tied)).collect::<Vec<_>>(), [("Joker", false), ("next round", false), ("Arcana Pack", true)]);
        // what is found better than keeping your money, then keeping it, then the rest: the
        // sale isn't shown tied with leaving, the pack just above leaving in value is
        let mut v = vec![opt("Buffoon Pack", "pack", 1.05, &yours), opt("next round", "leave", 1.0, &yours), opt("sell Joker", "sell", 1.08, &yours)];
        rank_options(&mut v, 0.6, 300, 300);
        assert_eq!(v.iter().map(|o| (o.label.as_str(), o.tied)).collect::<Vec<_>>(), [("sell Joker", false), ("next round", false), ("Buffoon Pack", true)]);
        // the order they're listed in changes nothing
        let mut w = vec![opt("sell Joker", "sell", 1.08, &yours), opt("next round", "leave", 1.0, &yours), opt("Buffoon Pack", "pack", 1.05, &yours)];
        rank_options(&mut w, 0.6, 300, 300);
        assert_eq!(v.iter().map(|o| &o.label).collect::<Vec<_>>(), w.iter().map(|o| &o.label).collect::<Vec<_>>());
    }

    #[test]
    fn a_sale_says_what_it_does_that_isnt_modelled() {
        // Campfire grows when a card is sold (card.lua `selling_card`), not modelled: said on the
        // option that sells the Joker next to it, not when Campfire is debuffed
        let note = |debuff: bool| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_campfire", None, None)], &[]);
            r.jokers[1].debuff = debuff;
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.options.iter().find(|o| o.label == "sell Joker").unwrap().note.clone()
        };
        assert!(note(false).contains("not modelled: Campfire's growth from the sale"), "{}", note(false));
        assert!(!note(true).contains("Campfire"));
    }

    #[test]
    fn the_spare_money_choice_is_made_on_the_board_you_will_have() {
        // Red Card at +20, Golden Joker (replaced by Ante 8: weaker than a typical find), $45,
        // a Pair main hand. On the projected board the skips clearly beat the levels, so Red Card
        // grows; deciding on a board from before replacements (Golden still there, its income
        // spent twice) picked levels and kept it at +20.
        let mut r = shop_run(&[("j_red_card", None, None), ("j_golden", None, None), ("j_joker", None, None)], &[]);
        r.jokers[0].ability["mult"] = 20.into();
        r.dollars = 45.0;
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let red = with_long_run_mix(&r, &mix, |lr| mults(&lr.board_with(&Gain::default()), "j_red_card")[0]);
        assert!(red > 20.0, "{red}");
    }

    #[test]
    fn a_kept_money_jokers_income_is_spent_once() {
        // An eternal Golden Joker (kept: $12 an ante) next to Red Card, a High Card main hand
        // (weak levels: the spare money goes to pack skips). $37 held plus Golden's income is
        // $49, as much spare money as $49 held with a joker that neither scores nor pays in its
        // place (Mr. Bones: a joker that scores earns money too, the hands it leaves at the
        // cash-out): the same skips, and the same levels (the income is in the spare money that
        // bought the skips; it doesn't level again).
        let high = |b: &Board| b.levels[crate::engine::HandType::HighCard as usize].mult;
        let mix = [HandShare { hand: "High Card".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let board = |golden: bool, dollars: f64| {
            let other = if golden { "j_golden" } else { "j_mr_bones" };
            let mut r = shop_run(&[("j_red_card", None, None), (other, None, None), ("j_joker", None, None)], &[]);
            r.jokers[0].ability["mult"] = 30.into();
            r.jokers[1].eternal = true;
            // (kept too: a joker let go nets its sale less a find's price, worth more or less at
            // $37 than at $49; this compares the income alone)
            r.jokers[2].eternal = true;
            r.dollars = dollars;
            with_long_run_mix(&r, &mix, |lr| lr.board_with(&Gain::default()))
        };
        let (paid, held) = (board(true, 37.0), board(false, 49.0));
        assert!(mults(&paid, "j_red_card")[0] > 30.0, "the spare money buys pack skips: {:?}", mults(&paid, "j_red_card"));
        assert_eq!((mults(&paid, "j_red_card"), high(&paid)), (mults(&held, "j_red_card"), high(&held)));
    }

    #[test]
    fn spare_money_buys_levels_or_events_never_both() {
        // $45 held, $20 above the interest line (less than levels can use), a Red Card and a
        // Pair main hand: the spare money buys pack skips or Pair levels, whichever the
        // projection scores higher, never both with the same dollars. Against the same run
        // with no spare money, exactly one grew.
        let pair = |b: &Board| b.levels[crate::engine::HandType::Pair as usize].mult;
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let board = |dollars: f64| {
            let mut r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
            r.jokers[0].ability["mult"] = 30.into();
            // (kept: a joker let go nets its sale less a find's price, which costs more at $25,
            // an interest step lower, than at $45; this compares the spare money alone)
            r.jokers[1].eternal = true;
            r.dollars = dollars;
            with_long_run_mix(&r, &mix, |lr| lr.board_with(&Gain::default()))
        };
        let (rich, poor) = (board(45.0), board(25.0));
        let skipped = mults(&rich, "j_red_card")[0] > mults(&poor, "j_red_card")[0];
        let levelled = pair(&rich) > pair(&poor);
        assert!(skipped != levelled, "skips {skipped} ({:?} vs {:?}), levels {levelled} ({} vs {})", mults(&rich, "j_red_card"), mults(&poor, "j_red_card"), pair(&rich), pair(&poor));
    }

    #[test]
    fn a_growers_label_counts_only_what_it_does_anyway() {
        // A Flash Card for sale: after one ante it grows by the reroll you'd do anyway (that's
        // what its next-ante reach counts); what spare money buys is left to By Ante 8. Next to
        // your Red Card the spare money would go to Red Card's skips, and the label says so.
        let r = shop_run(&[("j_red_card", None, None)], &[]);
        let b = Board::from_run(&r, GameData::bundled());
        let (g, label, _) = grow_one_ante(&j("j_flash"), &value::Growths::none(), &r, &b).unwrap();
        assert_eq!(g.mult, 2.0, "{label}");
        assert!(label.contains("another joker's"), "{label}");
        let alone = Board::from_run(&shop_run(&[("j_joker", None, None)], &[]), GameData::bundled());
        let (g, label, _) = grow_one_ante(&j("j_flash"), &value::Growths::none(), &r, &alone).unwrap();
        assert!(g.mult == 2.0 && label.contains("worth more than planets"), "{label}");
    }

    #[test]
    fn a_pack_counts_its_skip_once() {
        // Cards worth less than skipping: one pick, the skip; a Mega pack's second pick given
        // up for the skip after the first, never two skips
        let worse = [0.9, 0.95, 0.97];
        assert!((pack_value(&worse, 3, None, 1.1) - 1.1).abs() < 1e-12);
        assert!((pack_value(&worse, 3, Some(1.0), 1.1) - 1.1).abs() < 1e-12);
        assert!((pack_value(&[1.3, 0.9], 2, Some(1.2), 1.1) - 1.3 * 1.2).abs() < 1e-12);
        assert!((pack_value(&[1.3, 1.3], 2, Some(1.0), 1.1) - 1.3 * 1.1).abs() < 1e-12);
    }

    #[test]
    fn money_skip_tags_pay_for_the_run_counts() {
        // Handy ($1 a hand played this run) and Garbage ($1 a discard left unused) on the Small
        // blind: $30 now, the same skip side as an Economy tag paying $30 (your $30 doubled)
        let blind_select = |tag: &str| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.blinds[0].state = "Select".into();
            r.blinds[0].skip_tag = Some(tag.into());
            r.hands_played = 30;
            r.unused_discards = 30;
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.blinds.iter().find_map(|b| b.skip.clone()).expect("skip or play")
        };
        let economy = blind_select("tag_economy");
        assert!(economy.tag.contains("+$30 now"), "{}", economy.tag);
        for tag in ["tag_handy", "tag_garbage"] {
            let s = blind_select(tag);
            assert!(s.valued && s.tag.starts_with("+$30 now"), "{tag}: {}", s.tag);
            assert_eq!((s.skip_survive, s.skip_next, s.skip_long), (economy.skip_survive, economy.skip_next, economy.skip_long), "{tag}");
        }
    }

    #[test]
    fn a_skip_grows_the_board_for_the_bosses_ahead() {
        // Throwback at ×2 (4 blinds skipped) against a twin that scores the same now and doesn't
        // grow from a skip (Constellation at ×2); no joker in the pool and no money on the
        // skip side, so the skip side's chances are the board's own. Skipping makes Throwback
        // ×2.25 for this ante's boss and the next ante's.
        let skip = |twin: &str| {
            let mut r = shop_run(&[(twin, None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.blinds[0].state = "Select".into();
            r.blinds[0].skip_tag = Some("tag_boss".into());
            r.skips = 4;
            r.jokers[0].ability["x_mult"] = 2.0.into();
            r.dollars = 0.0;
            // (a boss the board, its +Mult before its ×Mult, doesn't always beat)
            for b in r.blinds.iter_mut() {
                b.target *= 3.0;
            }
            r.banned_keys = GameData::bundled().centers.iter().filter(|c| c.key.starts_with("j_")).map(|c| c.key.clone()).collect();
            let a = analyze(&r, GameData::bundled(), None, &Options { sims: 300, ..quick() });
            a.blinds.iter().find_map(|b| b.skip.clone()).expect("skip or play")
        };
        let (grows, twin) = (skip("j_throwback"), skip("j_constellation"));
        assert_eq!((grows.play_survive, grows.play_next), (twin.play_survive, twin.play_next), "the twins play the same");
        assert!(grows.skip_survive > twin.skip_survive, "this ante's boss: {} vs {}", grows.skip_survive, twin.skip_survive);
        assert!(grows.skip_next > twin.skip_next, "the next ante's boss: {} vs {}", grows.skip_next, twin.skip_next);
        assert!(!grows.tag.contains("not modelled"), "{}", grows.tag);
    }

    #[test]
    fn the_shop_shows_skip_or_play_for_the_next_blind() {
        // In the shop, the next blind still to come (Small, Upcoming) gets its skip-or-play;
        // with a pack open, none
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.blinds[0].skip_tag = Some("tag_economy".into());
        r.blinds[1].skip_tag = Some("tag_boss".into());
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let with: Vec<&str> = a.blinds.iter().filter(|b| b.skip.is_some()).map(|b| b.slot.as_str()).collect();
        assert_eq!(with, ["Small"]);
        let skip = a.blinds[0].skip.as_ref().unwrap();
        assert!(skip.tag.contains("+$30 now"), "with the money you have now: {}", skip.tag);
        r.open_pack = vec![crate::save::ItemCard { key: "c_pluto".into(), name: "Pluto".into(), set: "Planet".into(), cost: 0, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        let a = analyze(&r, GameData::bundled(), None, &quick());
        assert!(a.blinds.iter().all(|b| b.skip.is_none()), "a pack is open");
    }

    #[test]
    fn skipping_a_blind_grows_throwback() {
        // card.lua: Throwback ×0.25 for every blind skipped (G.GAME.skips)
        let mut r = shop_run(&[("j_throwback", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.blinds[0].state = "Select".into();
        r.blinds[0].skip_tag = Some("tag_economy".into());
        r.skips = 4; // ×2 already, so it stays on the projected board
        assert!(with_long_run(&r, |lr| lr.event(RunEvent::SkipBlind)) > 1.0);
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let skip = a.blinds.iter().find_map(|b| b.skip.as_ref()).expect("skip or play");
        assert!(skip.tag.contains("skipping grows Throwback +×0.25"), "{}", skip.tag);
    }

    #[test]
    fn every_pack_and_reroll_counts_the_jokers_that_grow_from_it() {
        // Any booster pack can be skipped (card.lua skipping_booster), so every kind is worth at
        // least skipping it (free here, so no price comes off); a reroll counts Flash Card's growth
        let pack = |key: &str, name: &str| crate::save::ItemCard { key: key.into(), name: name.into(), set: "Booster".into(), cost: 0, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
        for (owned, note) in [("j_red_card", "or skip it for Red Card +3 Mult"), ("j_flash", "Flash Card +2 Mult")] {
            let mut r = shop_run(&[(owned, None, None), ("j_joker", None, None)], &[]);
            r.shop.as_mut().unwrap().boosters = vec![
                pack("p_celestial_normal_1", "Celestial Pack"),
                pack("p_arcana_normal_1", "Arcana Pack"),
                pack("p_buffoon_normal_1", "Buffoon Pack"),
                pack("p_spectral_normal_1", "Spectral Pack"),
                pack("p_standard_normal_1", "Standard Pack"),
            ];
            let a = analyze(&r, GameData::bundled(), None, &quick());
            let kinds: Vec<&ShopOption> = a.options.iter().filter(|o| o.kind == "pack" || o.kind == "reroll").collect();
            assert_eq!(kinds.len(), 6, "{:?}", a.options.iter().map(|o| &o.label).collect::<Vec<_>>());
            for o in kinds {
                let counted = o.note.contains(note);
                let expect = (owned == "j_red_card") == (o.kind == "pack");
                assert_eq!(counted, expect, "{owned}, {}: {}", o.label, o.note);
                if counted && o.kind == "pack" {
                    let skip: f64 = o.note.split("(×").nth(1).and_then(|x| x.split(' ').next()).and_then(|x| x.parse().ok()).expect("the skip's value");
                    let v = o.long_mult.expect("a pack's value");
                    assert!(v >= skip - 0.005, "{}: ×{v:.3} below skipping it (×{skip})", o.label);
                }
            }
        }
    }

    #[test]
    fn a_standard_packs_cards_hold_the_games_odds() {
        // card.lua `Card:open`: no enhancement 60%, no seal 80%, no edition 92% at the base rate
        // (`poll_edition` ×2: Foil 4%, Holo 2.8%, Polychrome 1.2%), 68% with Glow Up (×4), each
        // its own roll: every kind at the chance a card has it, and the drawn cards at the game's
        use crate::model::{Edition, Seal, Suit};
        let plain = |c: &Card| c.enhancement.is_none() && c.edition.is_none() && c.seal.is_none();
        for (r, editions) in [(1.0, 0.08), (2.0, 0.16), (4.0, 0.32)] {
            let ks = standard_pack_kinds(r);
            assert_eq!(ks.len(), 13 + 8 + 3 + 4);
            let plain_p = 0.6 * 0.8 * (1.0 - editions);
            assert!(ks[..13].iter().all(|(p, cs)| (p - plain_p / 13.0).abs() < 1e-12 && cs.iter().all(|(_, c)| plain(c))), "a plain card at the game's odds, a kind per rank");
            assert!(ks[13..].iter().all(|(_, cs)| cs.iter().all(|(_, c)| [c.enhancement.is_some(), c.edition.is_some(), c.seal.is_some()].iter().filter(|x| **x).count() == 1)), "a modified kind has one of the three alone");
            let kind = |f: &dyn Fn(&Card) -> bool| ks.iter().position(|(_, cs)| f(&cs[0].1)).expect("a kind");
            let (blue, poly) = (kind(&|c| c.seal == Some(Seal::Blue)), kind(&|c| c.edition == Some(Edition::Polychrome)));
            assert!((ks[blue].0 - 0.05).abs() < 1e-12 && (ks[poly].0 - 0.012 * r).abs() < 1e-12, "a Blue Seal at 5%, Polychrome at 1.2%·r");
            assert!(ks.iter().flat_map(|(_, cs)| cs).all(|(_, c)| c.edition != Some(Edition::Negative) && (2..=14).contains(&c.rank.0)));
            for (p, cs) in &ks {
                assert!((cs.iter().map(|(w, _)| w).sum::<f64>() - 1.0).abs() < 1e-9, "each kind's cards add up to it");
                let within = |f: &dyn Fn(&Card) -> bool| cs.iter().filter(|(_, c)| f(c)).map(|(w, _)| w).sum::<f64>();
                for suit in Suit::ALL {
                    assert!((within(&|c| c.suit == suit) - 0.25).abs() < 1e-9, "a {p} kind's {suit:?}");
                }
                if cs.iter().all(|(_, c)| !plain(c)) {
                    // every rank 1/13 within each modifier (nothing rides on the order they're listed in)
                    for rank in 2..=14u8 {
                        assert!((within(&|c| c.rank.0 == rank) - 1.0 / 13.0).abs() < 1e-9, "a {p} kind's rank {rank}");
                    }
                }
            }
            assert!((2..=14u8).all(|rank| ks[..13].iter().filter(|(_, cs)| cs[0].1.rank.0 == rank).count() == 1), "a plain kind per rank");
            // the drawn cards: their chances add to 1, each kind's card comes at its own chance
            // (one marked kind worth 2, the rest 1), and two marked: the card with both is the
            // better of them, either at 1 − (1 − p)(1 − q)
            let marked = |m: &[(usize, f64)]| {
                let mut v = vec![1.0; ks.len()];
                m.iter().for_each(|&(i, x)| v[i] = x);
                standard_pack_draws(r, &v)
            };
            let at = |d: &[(f64, f64)], f: &dyn Fn(f64) -> bool| d.iter().filter(|(_, v)| f(*v)).map(|(p, _)| p).sum::<f64>();
            assert!((at(&marked(&[]), &|_| true) - 1.0).abs() < 1e-12, "the chances add to 1");
            for (i, (p, _)) in ks.iter().enumerate() {
                assert!((at(&marked(&[(i, 2.0)]), &|v| v > 1.5) - p).abs() < 1e-12, "kind {i} at its chance {p}");
            }
            let both = marked(&[(blue, 3.0), (poly, 2.0)]);
            assert!((at(&both, &|v| v > 2.5) - 0.05).abs() < 1e-12 && (at(&both, &|v| v > 1.5) - (1.0 - 0.95 * (1.0 - 0.012 * r))).abs() < 1e-12);
        }
        // the expected best of k draws: one card worth 2 at chance 0.1, the rest 1: 1 + (1 − 0.9^k)
        let kinds = [(0.9, 1.0), (0.1, 2.0)];
        for k in [1, 3, 5] {
            assert!((best_of_drawn(&kinds, k, 0.0) - (2.0 - 0.9f64.powi(k as i32))).abs() < 1e-12);
        }
        assert!((best_of_drawn(&kinds, 3, 1.5) - (1.5 + 0.5 * (1.0 - 0.9f64.powi(3)))).abs() < 1e-12, "each at least the floor");
    }

    #[test]
    fn a_standard_pack_is_an_option_and_a_bigger_one_worth_no_less() {
        // Every pack on offer is an option ("unmodelled is reported as not modelled"): a Standard
        // pack by the best of its playing cards added to your deck, or skipping it; free here, so
        // the Jumbo's five cards are worth at least the normal pack's three
        let pack = |key: &str, name: &str| crate::save::ItemCard { key: key.into(), name: name.into(), set: "Booster".into(), cost: 0, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.shop.as_mut().unwrap().boosters = vec![pack("p_standard_normal_1", "Standard Pack"), pack("p_standard_jumbo_1", "Jumbo Standard Pack"), pack("p_standard_mega_1", "Mega Standard Pack")];
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let get = |label: &str| a.options.iter().find(|o| o.label == label).unwrap_or_else(|| panic!("{label} is an option: {:?}", a.options.iter().map(|o| &o.label).collect::<Vec<_>>()));
        let (normal, jumbo, mega) = (get("Standard Pack"), get("Jumbo Standard Pack"), get("Mega Standard Pack"));
        assert!(normal.note.starts_with("pick 1 of 3 playing cards") && jumbo.note.starts_with("pick 1 of 5 playing cards"), "{} / {}", normal.note, jumbo.note);
        assert!(mega.note.starts_with("pick 2 of 5 playing cards (counted as your best 1)"), "{}", mega.note);
        let (n, j) = (normal.long_mult.expect("valued"), jumbo.long_mult.expect("valued"));
        assert!(n >= 1.0 - 1e-9 && j >= n - 1e-9, "skipping ×1.00 ≤ normal ×{n:.4} ≤ jumbo ×{j:.4}");
        assert!(a.heuristics.contains(&STANDARD_NOTE));
    }

    #[test]
    fn a_skip_tags_pack_can_be_skipped_too() {
        // Skipping the blind for a Charm tag gives a Mega Arcana pack, which Red Card can skip
        let mut r = shop_run(&[("j_red_card", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.blinds[0].state = "Select".into();
        r.blinds[0].skip_tag = Some("tag_charm".into());
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let skip = a.blinds.iter().find_map(|b| b.skip.as_ref()).expect("skip or play");
        assert!(skip.tag.contains("or skip it for Red Card +3 Mult"), "{}", skip.tag);
    }

    #[test]
    fn a_pack_card_is_valued_with_a_consumable_you_hold_on_it() {
        // A Blue Seal card in a Standard pack and Cryptid held: picked, then copied twice once
        // it's drawn (more Blue Seals, more planets) is worth more than the card alone, even
        // counting the Cryptid used up. Any held consumable that goes on one card counts.
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::StandardPack;
        let card = Card::parse_list("3S:blue").unwrap()[0];
        r.open_pack = vec![crate::save::ItemCard { key: "c_base".into(), name: "3 of Spades".into(), set: "Default".into(), cost: 0, edition: None, card: Some(card), rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.consumables = vec![crate::save::ItemCard { key: "c_cryptid".into(), name: "Cryptid".into(), set: "Spectral".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let pick = a.options.iter().find(|o| o.kind == "card").expect("the pack card is an option");
        assert!(pick.note.contains("with your Cryptid"), "{}", pick.note);
    }

    fn pack_pick(card: &str, held: (&str, &str, &str)) -> ShopOption {
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::StandardPack;
        let card = Card::parse_list(card).unwrap()[0];
        r.open_pack = vec![crate::save::ItemCard { key: "c_base".into(), name: card.label(), set: "Default".into(), cost: 0, edition: None, card: Some(card), rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.consumables = vec![crate::save::ItemCard { key: held.0.into(), name: held.1.into(), set: held.2.into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        let a = analyze(&r, GameData::bundled(), None, &quick());
        a.options.into_iter().find(|o| o.kind == "card").expect("the pack card is an option")
    }

    #[test]
    fn a_consumable_for_two_cards_counts_on_a_pack_card() {
        // Death (exactly two cards: one becomes a copy of the other) with a Blue Seal card in
        // the pack: copied onto a card in a hand you'd hold, one more Blue Seal
        let pick = pack_pick("3S:blue", ("c_death", "Death", "Tarot"));
        assert!(pick.note.contains("with your Death"), "{}", pick.note);
    }

    #[test]
    fn a_consumable_as_good_elsewhere_isnt_credited_to_a_pack_card() {
        // Talisman's Gold Seal on a plain 7♦ from the pack is worth about what it's worth on a
        // card you'd hold anyway: picking the 7♦ isn't credited with it
        let pick = pack_pick("7D", ("c_talisman", "Talisman", "Spectral"));
        assert!(!pick.note.contains("Talisman"), "{}", pick.note);
    }

    #[test]
    fn a_consumable_that_changes_nothing_on_a_pack_card_isnt_credited() {
        // The Empress (Mult) and a pack card that's already Mult: using it "on" the card is
        // using it on the others, so the card gets no credit for it
        let pick = pack_pick("7D:mult", ("c_empress", "The Empress", "Tarot"));
        assert!(!pick.note.contains("Empress"), "{}", pick.note);
    }

    #[test]
    fn a_change_the_search_cant_tell_from_no_change_isnt_made() {
        // D8: Bonus (+30 chips) on a 2♣ in a plain 52-card deck is too small to tell from no
        // target on the race's rounds; the status quo is kept, not whichever led on noise
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let mut deck = crate::bench::standard_deck();
        deck.sort_by_key(Card::order_key);
        let two = deck.iter().position(|c| c.label() == "2♣").unwrap();
        let bonus = crate::engine::consumable::CardEffect::Enhance(crate::model::Enhancement::Bonus);
        let ranked = with_long_run(&r, |lr| target_race(lr, &[(1.0, bonus)], 1, 1, &deck, &[two], None)).unwrap();
        assert!(ranked.sets[0].is_empty(), "{:?}", ranked.sets);
    }

    #[test]
    fn a_smaller_deck_draws_your_blue_seals_more() {
        // Three Blue Seal cards; destroying five plain cards (Immolate) leaves the same seals in
        // a smaller deck, drawn more often: more of their planets a round, not none
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        for c in r.draw_pile.iter_mut().filter(|c| c.rank.0 == 9).take(3) {
            c.seal = Some(crate::model::Seal::Blue);
        }
        let more = with_long_run(&r, |lr| {
            let mut d: Vec<Card> = r.full_deck();
            d.sort_by_key(Card::order_key);
            let mut gone = 0;
            d.retain(|c| {
                let drop = gone < 5 && c.seal.is_none() && c.rank.0 == 2;
                gone += drop as usize;
                !drop
            });
            lr.seal_planets_round(&d)
        });
        assert!(more > 0.0, "{more}");
    }

    #[test]
    fn glass_counts_for_the_antes_it_lasts() {
        assert!((glass_presence(0.0) - 1.0).abs() < 1e-9);
        let (one, four) = (glass_presence(1.0), glass_presence(4.5));
        assert!(one > four && four > 0.75f64.powf(1.5 * 4.5), "{one} {four}");
        assert!((0.4..0.5).contains(&four), "{four}");
    }

    #[test]
    fn a_weak_eternal_counts_below_the_same_joker_you_could_sell() {
        let long = |eternal: bool| {
            let mut r = shop_run(&[("j_cavendish", None, None), ("j_joker", None, None)], &["j_joker"]);
            r.joker_slots = 5;
            r.shop.as_mut().unwrap().jokers[0].eternal = eternal;
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.shop.iter().find(|c| c.key == "j_joker").and_then(|c| c.long_mult).unwrap()
        };
        let (sellable, eternal) = (long(false), long(true));
        assert!(sellable > eternal, "sellable ×{sellable:.2}, eternal ×{eternal:.2}");
        assert!(sellable > 0.9, "a sellable joker is worth about a typical find less its net price: ×{sellable:.2}");
    }

    #[test]
    fn skip_or_play_compares_a_blind_against_its_tag() {
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.joker_slots = 5;
        r.blinds[0].state = "Select".into();
        r.blinds[0].skip_tag = Some("tag_economy".into());
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let s = a.blinds[0].skip.as_ref().expect("the blind being chosen gets a skip-or-play comparison");
        for p in [s.play_survive, s.skip_survive] {
            assert!((0.0..=1.0).contains(&p), "{p}");
        }
        assert!(s.valued && s.tag.contains('$'), "{}", s.tag);
        assert!(["play", "skip", "close"].contains(&s.verdict.as_str()));
    }

    #[test]
    fn skip_or_play_counts_a_double_tags_copies_against_keeping_them() {
        // Each Double Tag you hold copies the tag a skip takes (tag.lua 'tag_add'): with two, a
        // Handy Tag pays three times (the owner's BAVANG15 a3: $13 → $39), and playing keeps
        // them for a later tag, counted in playing's long run
        let skip_at = |tag: &str, slot: usize, doubles: usize, boss: f64, sims: usize| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.joker_slots = 5;
            r.dollars = 12.0;
            r.hands_played = 13;
            r.tags = vec!["tag_double".to_string(); doubles];
            for b in r.blinds.iter_mut().take(slot) {
                b.state = "Skipped".into();
            }
            r.blinds[slot].state = "Select".into();
            r.blinds[slot].skip_tag = Some(tag.into());
            for (b, t) in r.blinds.iter_mut().zip([300.0, 450.0, boss]) {
                b.target = t;
            }
            let a = analyze(&r, GameData::bundled(), None, &Options { sims, ..quick() });
            a.blinds[slot].skip.clone().expect("skip or play")
        };
        // (the money and the text don't depend on the rounds: the quick count)
        let skip = |tag: &str, slot: usize, doubles: usize| skip_at(tag, slot, doubles, 600.0, quick().sims);
        let (one, three) = (skip("tag_handy", 0, 0), skip("tag_handy", 0, 2));
        assert!(one.copies == 1 && one.kept == 1.0 && one.tag.contains("+$13 now"), "{one:?}");
        assert!(three.copies == 3 && three.tag.contains("+$39 now") && three.tag.contains("3 times"), "{three:?}");
        assert!(three.skip_long > one.skip_long, "the copies' money: {} vs {}", three.skip_long, one.skip_long);
        // (playing keeps the two for a later tag: its long run times `kept`, more than nothing)
        assert!(three.kept > 1.0 && (three.play_long / one.play_long - three.kept).abs() < 1e-9, "{three:?} vs {one:?}");
        // A Juggle Tag on the Big Blind, copied twice: +9 hand size for the boss (one the
        // board doesn't always beat, so the copies show)
        let juggle = skip_at("tag_juggle", 1, 2, 5000.0, 300);
        assert!(juggle.copies == 3 && juggle.tag.contains("+9 hand size for the boss"), "{juggle:?}");
        let once = skip_at("tag_juggle", 1, 0, 5000.0, 300);
        assert!(once.skip_survive < 0.99 && juggle.skip_survive > once.skip_survive, "{juggle:?} vs {once:?}");
        // At the win ante no blind comes after its boss: at the Big Blind nothing kept; at the
        // Small, the Big Blind's tag, as often as it's skipped for (Investment: 10 in 18), and
        // one whose effect isn't valued (Orbital) as the valued ones
        let last = |slot: usize, big: &str| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.ante = r.win_ante;
            r.hands_played = 13;
            r.tags = vec!["tag_double".to_string(); 2];
            for b in r.blinds.iter_mut().take(slot) {
                b.state = "Skipped".into();
            }
            r.blinds[slot].state = "Select".into();
            r.blinds[slot].skip_tag = Some("tag_handy".into());
            r.blinds[1].skip_tag = Some(big.into());
            if slot == 0 {
                r.blinds[1].state = "Upcoming".into();
            }
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.blinds[slot].skip.clone().expect("skip or play")
        };
        let at_big = last(1, "tag_handy");
        assert!(at_big.copies == 3 && at_big.kept == 1.0 && at_big.tag.contains("no later blind before the run ends"), "{at_big:?}");
        let (investment, orbital) = (last(0, "tag_investment"), last(0, "tag_orbital"));
        assert!(investment.kept > 1.0 && investment.tag.contains("the Big Blind's Investment Tag 56%"), "{investment:?}");
        assert!(orbital.kept > 1.0 && orbital.tag.contains("Orbital Tag (not valued: as the other tags' average) 29%"), "{orbital:?}");
        // A tag whose effect isn't valued: its copies said, nothing kept, no verdict
        let boss = skip("tag_boss", 0, 2);
        assert!(boss.copies == 3 && boss.kept == 1.0 && boss.verdict == "not modelled", "{boss:?}");
    }

    #[test]
    fn skip_or_play_counts_a_double_tags_copies_tag_by_tag() {
        let skip_at = |tag: &str, slot: usize, doubles: usize, dollars: f64| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.joker_slots = 5;
            r.dollars = dollars;
            r.hands_played = 13;
            r.tags = vec!["tag_double".to_string(); doubles];
            for b in r.blinds.iter_mut().take(slot) {
                b.state = "Skipped".into();
            }
            r.blinds[slot].state = "Select".into();
            r.blinds[slot].skip_tag = Some(tag.into());
            for (b, t) in r.blinds.iter_mut().zip([300.0, 450.0, 600.0]) {
                b.target = t;
            }
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.blinds[slot].skip.clone().expect("skip or play")
        };
        // Each Economy copy doubles the money it then finds, at most $40 (the owner's saves: $16
        // with one Double Tag became $64): $12, then $24, then $40 of $48
        let economy = skip_at("tag_economy", 0, 2, 12.0);
        assert!(economy.tag.contains("+$76 now"), "{economy:?}");
        // An Investment Tag's copies pay after the boss, each its $25 (tag.lua 'eval'), counted
        // in the skip side's money as one sum with the money cards'
        let one_sum = |tag: &str| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.dollars = 12.0;
            r.skips = 4;
            r.consumables = vec![crate::save::ItemCard { key: "c_hermit".into(), name: "The Hermit".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            r.blinds[0].state = "Select".into();
            r.blinds[0].skip_tag = Some(tag.into());
            let a = analyze(&r, GameData::bundled(), None, &quick());
            a.blinds[0].skip.clone().expect("skip or play")
        };
        // (an Investment Tag's $25 and a Speed Tag's $25 at 4 skips: the same money, the same
        // long run, the Hermit's money held either way)
        let (inv, speed) = (one_sum("tag_investment"), one_sum("tag_skip"));
        assert!(inv.tag.contains("+$25 after the boss") && speed.tag.contains("+$25 now"), "{inv:?} {speed:?}");
        assert!((inv.skip_long / speed.skip_long - 1.0).abs() < 1e-9, "{} vs {}", inv.skip_long, speed.skip_long);
        // Playing keeps the Doubles: what they add to the next tag's one copy, its money from
        // the money after the round (with none held now, the Big Blind's Economy Tag at the win
        // ante still finds the round's cash-out to double; at the win ante, where gap 13's fix
        // may count money's long run near nothing: an earlier ante's later blinds would carry the
        // other tags' mix, which reads above 1 from $0 as well)
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.ante = r.win_ante;
        r.dollars = 0.0;
        r.hands_played = 13;
        r.tags = vec!["tag_double".to_string(); 2];
        r.blinds[0].state = "Select".into();
        r.blinds[0].skip_tag = Some("tag_handy".into());
        r.blinds[1].skip_tag = Some("tag_economy".into());
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let s = a.blinds[0].skip.clone().expect("skip or play");
        assert!(s.kept > 1.0 && s.tag.contains("the Big Blind's Economy Tag 22%"), "{s:?}");
        // Copied packs are drawn apart: the best of five Mega Arcana packs is the best card only
        // when one of them shows it (1 - (17/22)^5), not every time
        let mut vals = vec![0.0; 21];
        vals.push(1.0);
        let p = best_of_packs(&vals, 5, 5);
        assert!((p - (1.0 - (17.0f64 / 22.0).powi(5))).abs() < 1e-9, "{p}");
        let xs = [0.1, 0.5, 0.2, 0.9, 0.3, 0.3, 0.7];
        assert!((best_of_packs(&xs, 3, 1) - best_of_subsets(&xs, 3).0).abs() < 1e-12);
        assert!(best_of_packs(&xs, 3, 2) > best_of_packs(&xs, 3, 1) && best_of_packs(&xs, 3, 2) < 0.9);
    }

    #[test]
    fn skip_or_play_counts_chances_under_three_wins_as_three_wins() {
        // A boss the board beats now and then, under 3 wins in its rounds both ways: this ante
        // counts the same both ways (`three_wins`), so the rest decides and the copies' lucky win
        // or two doesn't
        let at = |boss: f64, doubles: usize| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.dollars = 5.0;
            r.tags = vec!["tag_double".to_string(); doubles];
            r.blinds[0].state = "Defeated".into();
            r.blinds[1].state = "Select".into();
            r.blinds[1].skip_tag = Some("tag_juggle".into());
            for (b, t) in r.blinds.iter_mut().zip([300.0, 300.0, boss]) {
                b.target = t;
            }
            let opts = Options { sims: 300, ..quick() };
            let a = analyze(&r, GameData::bundled(), None, &opts);
            a.blinds[1].skip.clone().expect("skip or play")
        };
        // (two Juggle Tags, one Double: about 0.2% playing, 0.7% skipping, both under 3 wins in
        // the boss's 300 rounds; a floor near none would read playing 3 times worse here. A
        // change to the rounds' draws can move these: pick the boss again so both stay above
        // none and under three wins, never loosen the ratio. The money is $5 since 2026-12-10,
        // when playing's walk, its shop before the boss, began to swap the row's two Jokers for
        // finds (at $12, 0.8%: skipping the Big Blind has no shop before the boss))
        let s = at(9000.0, 1);
        let floor = three_wins(300);
        assert!(s.play_survive > 0.0 && s.play_survive < floor && s.skip_survive > 1.5 * s.play_survive && s.skip_survive < floor, "{s:?}");
        let rest = |next: f64, long: f64, strength: f64| next * (long * strength).sqrt();
        let ratio = (s.play_value / s.skip_value) / (rest(s.play_next, s.play_long, s.play_strength) / rest(s.skip_next, s.skip_long, s.skip_strength));
        assert!((ratio - 1.0).abs() < 1e-6, "{ratio} {s:?}");
    }

    #[test]
    fn skip_or_play_counts_the_big_blind_between() {
        // The Small Blind on offer: both sides play the Big Blind before the boss (playing with
        // the shop after the Small before it, skipping with none), so a Big Blind the board
        // rarely beats lowers both sides' chance this ante, where only the boss counted before
        let skip = |big: f64, tag: &str| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.blinds[0].state = "Select".into();
            r.blinds[0].skip_tag = Some(tag.into());
            for (b, t) in r.blinds.iter_mut().zip([300.0, big, 600.0]) {
                b.target = t;
            }
            let a = analyze(&r, GameData::bundled(), None, &Options { sims: 300, ..quick() });
            a.blinds[0].skip.clone().expect("skip or play")
        };
        let (easy, hard) = (skip(450.0, "tag_economy"), skip(6000.0, "tag_economy"));
        assert!(hard.skip_survive < 0.8 * easy.skip_survive, "skipping meets the Big Blind: {} vs {}", hard.skip_survive, easy.skip_survive);
        assert!(hard.play_survive < 0.8 * easy.play_survive, "playing meets it too: {} vs {}", hard.play_survive, easy.play_survive);
        // A Juggle Tag taken on the Small Blind acts at the Big Blind, the next round played
        // (against a tag that adds nothing counted: the Boss Tag, not valued)
        let (juggle, none) = (skip(6000.0, "tag_juggle"), skip(6000.0, "tag_boss"));
        assert!(juggle.valued && juggle.verdict != "not modelled" && juggle.tag.contains("Big Blind"), "{juggle:?}");
        assert!(juggle.skip_survive > none.skip_survive, "+3 hand size at the Big Blind: {} vs {}", juggle.skip_survive, none.skip_survive);
    }

    #[test]
    fn skip_or_play_is_valued_and_told_apart_as_shop_options() {
        // Both sides on the shop ranking's measure (`shop_measure`): this ante × the next ante's
        // boss × √(the long run × the strength at the next ante's boss), not the long run whole;
        // and close unless clearly better by the shop's test, two standard errors of the sides'
        // luck (`error`) and 1.5% of the larger added in squares
        let skip = |tag: &str| {
            let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::BlindSelect;
            r.shop = None;
            r.joker_slots = 5;
            r.dollars = 12.0;
            r.blinds[0].state = "Select".into();
            r.blinds[0].skip_tag = Some(tag.into());
            for (b, t) in r.blinds.iter_mut().zip([300.0, 450.0, 600.0]) {
                b.target = t;
            }
            let a = analyze(&r, GameData::bundled(), None, &Options { sims: 300, ..quick() });
            a.blinds[0].skip.clone().expect("skip or play")
        };
        let s = skip("tag_economy");
        let floor = three_wins(300);
        assert!(s.play_survive > floor && s.play_next > floor && s.skip_survive > floor && s.skip_next > floor, "{s:?}");
        let play = s.play_survive * s.play_next * (s.play_long * s.play_strength).sqrt();
        let skipped = s.skip_survive * s.skip_next * (s.skip_long * s.skip_strength).sqrt();
        assert!((s.play_value - play).abs() < 1e-9 && (s.skip_value - skipped).abs() < 1e-9, "{s:?}");
        assert!(s.play_strength == 1.0 && s.skip_strength > 0.0, "{s:?}");
        let (hi, lo) = (s.play_value.max(s.skip_value), s.play_value.min(s.skip_value));
        let told = hi - lo > SHOP_ERRORS * s.error.hypot(SHOP_TIE * hi / SHOP_ERRORS);
        assert_eq!(s.verdict == "close", !told, "{s:?}");
        // Meteor's planets level your main hand for the next ante's boss: the skip side is
        // stronger there than skipping for a tag that changes nothing there (the Boss Tag, not
        // valued); a Rare Tag's joker counts in its long run, and in this ante's walks from the
        // board the skip leaves (`tag_joker`), but at the next ante's boss in neither the chance
        // nor the strength (gap 39): its strength there isn't counted, so on that walk's board it
        // would only take a slot and charge its rent (fails if the next ante's chance walk starts
        // from the board with it: before 2026-12-12 it did, the Rare's chance there higher)
        let (meteor, rare, none) = (skip("tag_meteor"), skip("tag_rare"), skip("tag_boss"));
        assert!(meteor.skip_strength > none.skip_strength, "{} vs {}", meteor.skip_strength, none.skip_strength);
        assert!(rare.skip_long > none.skip_long, "{rare:?} vs {none:?}");
        assert!((rare.skip_next - none.skip_next).abs() < 1e-9 && (rare.skip_strength - none.skip_strength).abs() < 1e-9, "{rare:?} vs {none:?}");
    }

    #[test]
    fn skip_or_play_leaves_a_round_hopeless_both_ways_to_the_rest() {
        // Each round's chance counts at least 3 wins in its rounds (`three_wins`, the
        // register's "Skip-or-play close"): with a boss neither side can beat, this ante counts
        // the same both ways and the next ante and the long run decide, not a chance of 0
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.dollars = 12.0;
        r.blinds[0].state = "Defeated".into();
        r.blinds[1].state = "Select".into();
        r.blinds[1].skip_tag = Some("tag_economy".into());
        for (b, t) in r.blinds.iter_mut().zip([300.0, 300.0, 1e12]) {
            b.target = t;
        }
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let s = a.blinds[1].skip.clone().expect("skip or play");
        assert!(s.play_survive == 0.0 && s.skip_survive == 0.0 && s.play_value > 0.0 && s.skip_value > 0.0, "{s:?}");
        // (this ante's factor the same floor both ways, the Big Blind beaten playing)
        let rest = |next: f64, long: f64, strength: f64| next * (long * strength).sqrt();
        let ratio = (s.play_value / s.skip_value) / (rest(s.play_next, s.play_long, s.play_strength) / rest(s.skip_next, s.skip_long, s.skip_strength));
        assert!((ratio - 1.0).abs() < 0.02, "{ratio} {s:?}");
    }

    #[test]
    fn short_plays_take_junk_along_to_dig() {
        let hand = Card::parse_list("KS KH 2C 3D 7S:steel 9H 9H 4H").unwrap();
        let b = crate::bench::sample_board(&["j_joker"]);
        let play = sim::with_fillers(&b, &hand, &[0, 1]);
        let picked: Vec<String> = play.iter().map(|&i| hand[i].label()).collect();
        // the pair plus junk: not the Steel card, not the paired 9s, not the Hearts you hold 4 of… 
        assert_eq!(play.len(), 4, "{picked:?}");
        assert!(picked.contains(&"2♣".to_string()) && picked.contains(&"3♦".to_string()), "{picked:?}");
        // Half Joker wants 3 cards or fewer: no fillers
        let half = crate::bench::sample_board(&["j_half"]);
        assert_eq!(sim::with_fillers(&half, &hand, &[0, 1]), vec![0, 1]);
    }

    #[test]
    fn an_empty_board_takes_a_cheap_joker_over_keeping_the_money() {
        // Early run, no jokers, this ante already safe: a plain Joker still beats leaving,
        // because the next ante's boss needs something on the board.
        let mut r = shop_run(&[], &["j_joker"]);
        r.joker_slots = 5;
        r.dollars = 6.0;
        r.ante = 1;
        // eternal: no "sell it later" floor, so By Ante 8 alone says it's weaker than a find
        r.shop.as_mut().unwrap().jokers[0].eternal = true;
        for (b, t) in r.blinds.iter_mut().zip([100.0, 150.0, 200.0]) {
            b.target = t;
            b.key = if b.slot == "Boss" { "bl_hook".into() } else { b.key.clone() };
        }
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let pos = |kind: &str| a.options.iter().position(|o| o.kind == kind).unwrap();
        let (o, keep) = (&a.options[pos("joker")], &a.options[pos("leave")]);
        assert!(o.survive_next > keep.survive_next, "next-ante survival: joker {:?} vs keeping the money {:?}", o.survive_next, keep.survive_next);
        assert!(keep.survive_next.unwrap() < 1.0, "survival with shops ahead must not saturate");
        assert!(pos("joker") < pos("leave"), "joker {:?} next {:?}", (o.p_win, o.survive, o.survive_next, o.long_mult), keep.survive_next);
    }

    #[test]
    fn the_moneys_walk_pays_the_rent_of_the_board_each_option_leaves() {
        // Rent comes off at each round's end, before the cash-out's interest (card.lua
        // `Card:calculate_rental` in state_events.lua `end_round`): money a rental takes is
        // money the shops ahead can't spend, whether the rental is yours or the one bought
        let run = |yours_rental: bool, offer_rental: bool| {
            // (Egg scores nothing: buying it differs from leaving by its money alone)
            let mut r = shop_run(&[("j_joker", None, None)], &["j_egg"]);
            r.joker_slots = 5;
            r.dollars = 9.0;
            r.ante = 2;
            r.jokers[0].rental = yours_rental;
            let offer = &mut r.shop.as_mut().unwrap().jokers[0];
            offer.rental = offer_rental;
            offer.cost = 1;
            // (targets the next ante's boss isn't sure to be beaten at, with the joker bought or not)
            for (b, t) in r.blinds.iter_mut().zip([1200.0, 1800.0, 2400.0]) {
                b.target = t;
            }
            analyze(&r, GameData::bundled(), None, &quick())
        };
        let next = |a: &Analysis, kind: &str| a.options.iter().find(|o| o.kind == kind).and_then(|o| o.survive_next).unwrap();
        let (plain, renting) = (run(false, false), run(true, false));
        assert!(next(&plain, "joker") < 1.0 && next(&plain, "leave") < 1.0 && next(&plain, "leave") > 0.0, "survival must not saturate");
        // selling the rental stops its rent: the same walk as selling a joker that pays none
        assert_eq!(next(&renting, "sell"), next(&plain, "sell"), "a sale ends the rent");
        assert!(next(&renting, "leave") < next(&plain, "leave"), "leaving: your rental {} vs none {}", next(&renting, "leave"), next(&plain, "leave"));
        let bought = run(false, true);
        assert!(next(&bought, "joker") < next(&plain, "joker"), "buying: a rental {} vs not {}", next(&bought, "joker"), next(&plain, "joker"));
    }

    #[test]
    fn a_packs_rental_pick_pays_its_rent_and_says_so() {
        // A pack's jokers get the shop's stickers (common_events.lua `create_card`,
        // `area == G.pack_cards`): while the pack is open its picks are the offers, whatever
        // the shop holds under the same key (here the same joker, not rental)
        let pick = |rental: bool| {
            let mut r = shop_run(&[("j_joker", None, None)], &["j_egg"]);
            r.joker_slots = 5;
            r.dollars = 9.0;
            r.screen = crate::save::Screen::BuffoonPack;
            r.open_pack = vec![
                crate::save::ItemCard { key: "j_egg".into(), name: "Egg".into(), set: "Joker".into(), cost: 0, edition: None, card: None, rental, eternal: false, perishable: None, ability: serde_json::Value::Null },
                crate::save::ItemCard { key: "j_todo_list".into(), name: "To Do List".into(), set: "Joker".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::json!({ "extra": { "dollars": 4, "poker_hand": "Pair" }, "to_do_poker_hand": "Pair" }) },
            ];
            for (b, t) in r.blinds.iter_mut().zip([1200.0, 1800.0, 2400.0]) {
                b.target = t;
            }
            let a = analyze(&r, GameData::bundled(), None, &quick());
            (a.options.iter().find(|o| o.kind == "joker" && o.label.starts_with("pick ") && o.key.as_deref() == Some("j_egg")).cloned().expect("the pack's pick"), a)
        };
        let ((plain, a), (rental, _)) = (pick(false), pick(true));
        assert!(plain.survive_next.unwrap() < 1.0, "survival must not saturate");
        assert!(rental.survive_next < plain.survive_next, "a rental pick {:?} vs not {:?}", rental.survive_next, plain.survive_next);
        assert!(rental.note.contains("rental $3/round") && !plain.note.contains("rental"), "{} / {}", rental.note, plain.note);
        // The shop's Egg beside the pack's is the shop's, not a "pick"; To Do List picked from
        // the pack pays on the hand its card names (`Joker::from_pack`) and is described by it,
        // through the whole analysis. Fails if a row reads its pack by the joker's key, or the
        // pack's card as the game data's joker (no hand: no money)
        let eggs: Vec<&str> = a.options.iter().filter(|o| o.kind == "joker" && o.key.as_deref() == Some("j_egg")).map(|o| o.label.as_str()).collect();
        assert_eq!(eggs.iter().filter(|l| l.starts_with("pick ")).count(), 1, "{eggs:?}");
        let todo = a.options.iter().find(|o| o.kind == "joker" && o.key.as_deref() == Some("j_todo_list")).expect("the pack's To Do List");
        assert!(todo.label.starts_with("pick ") && todo.board.money > 0.2, "{} {:?}", todo.label, todo.board);
        // The description is read from the player's own Balatro.exe (describe.rs): checked only
        // where it loads, as `describes_from_the_local_install` is
        if crate::describe::texts().is_some() {
            assert!(todo.desc.as_deref().is_some_and(|d| d.contains("Pair")), "{:?}", todo.desc);
        }
    }

    #[test]
    fn each_joker_on_offer_is_its_own_card() {
        // Two of one joker on offer (Showman's), one a rental: each row says its own stickers
        // (`Offer`, `ShopOption::offer`). Fails if a row reads its stickers by the joker's key
        // (both rows the first's)
        let mut r = shop_run(&[("j_joker", None, None)], &["j_egg", "j_egg"]);
        r.joker_slots = 5;
        r.dollars = 9.0;
        r.shop.as_mut().unwrap().jokers[1].rental = true;
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let egg = |at: usize| a.options.iter().find(|o| o.kind == "joker" && o.offer == Some(at)).expect("each Egg's row");
        let (plain, rental) = (egg(0), egg(1));
        assert_eq!((plain.key.as_deref(), rental.key.as_deref()), (Some("j_egg"), Some("j_egg")));
        assert!(rental.note.contains("rental $3/round") && !plain.note.contains("rental"), "{} / {}", rental.note, plain.note);
    }

    #[test]
    fn the_long_run_pays_to_the_moon_on_the_money_its_walk_holds() {
        // To the Moon pays its interest on the money the walk holds each round, at the rate the
        // projected board leaves (`Projected::rate`, `LongRun::walk`), not as income at your
        // money now: bought, it pays no round money (the same `flow`), and its rate's money
        // counts where the advice reads it, below the interest line in what the walk leaves and
        // past it as spare money every ante (`fill_split`'s walk against your board's rate,
        // `past_of`), so it's worth more than a joker of its price that pays nothing (Credit
        // Card, on a board that never goes into debt) at $30, past the line from the start, and
        // at $4, below it. Fails if its interest is income at $4 (nothing for the whole run) or
        // its money past the line cancels against a walk at its own rate
        let data = GameData::bundled();
        let moon = Joker::from_key("j_to_the_moon", data).unwrap();
        let credit = Joker::from_key("j_credit_card", data).unwrap();
        // (money buys main-hand planets: a hand mix names the main hand)
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        for dollars in [30.0, 4.0] {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.ante = 1;
            r.dollars = dollars;
            with_long_run_mix(&r, &mix, |lr| {
                let with = lr.project_as(&|_| true, r.dollars, 0.0, None, Some(&moon), (0, 0, 0));
                let without = lr.project_as(&|_| true, r.dollars, 0.0, None, None, (0, 0, 0));
                assert_eq!((with.flow, with.rate, without.rate), (without.flow, 1.0, 0.0));
                let (m, c) = (lr.long_of(&moon, None, 5, false), lr.long_of(&credit, None, 5, false));
                assert!(m > c * 1.01, "${dollars}: To the Moon {m} vs Credit Card {c}");
            });
        }
        // and past the levels' cap ($25 + $30), its interest is money every ante there
        // (`past_of`, at your money now): at $60 it moves what's past the cap, a joker that pays
        // nothing doesn't. Fails if `past_of` leaves the rate out
        let mut rich = shop_run(&[("j_joker", None, None)], &[]);
        rich.ante = 1;
        rich.dollars = 60.0;
        // (yours Eternal: no sale of it moves what's past the cap either)
        rich.jokers[0].eternal = true;
        with_long_run_mix(&rich, &mix, |lr| {
            assert!(lr.past_reached(&[(moon.clone(), None, false)], &[]));
            assert!(!lr.past_reached(&[(credit.clone(), None, false)], &[]));
        });
        // Yours, the projection doesn't let it go at $30; one it doesn't keep takes its 1 off
        // the rate, and its interest isn't in the jokers' income
        let mut own = shop_run(&[("j_to_the_moon", None, None), ("j_joker", None, None)], &[]);
        own.ante = 1;
        own.dollars = 30.0;
        own.interest_amount = 2;
        with_long_run_mix(&own, &mix, |lr| {
            assert!(!lr.gone_anyway(0), "To the Moon let go");
            let (all, but) = (lr.project_as(&|_| true, own.dollars, 0.0, None, None, (0, 0, 0)), lr.project_as(&|k| k != 0, own.dollars, 0.0, None, None, (0, 0, 0)));
            assert_eq!((all.rate, but.rate), (0.0, -1.0));
            assert_eq!(all.flow, but.flow);
        });
        // Its interest is money every ante, counted once: let go at $80, far past the levels'
        // cap, it costs what `past_of` counts there and no main-hand levels besides (they stay
        // at the cap on both boards). Fails if the walk's spare money takes it off the levels too
        let mut rich_own = own.clone();
        rich_own.dollars = 80.0;
        // (Eternal: the projection keeps it there, where it would replace it by a find)
        rich_own.jokers[0].eternal = true;
        let pair = crate::engine::HandType::Pair as usize;
        with_long_run_mix(&rich_own, &mix, |lr| {
            let (all, but) = (lr.project_as(&|_| true, rich_own.dollars, 0.0, None, None, (0, 0, 0)), lr.project_as(&|k| k != 0, rich_own.dollars, 0.0, None, None, (0, 0, 0)));
            assert_eq!((all.rate, but.rate), (0.0, -1.0));
            assert!(lr.past_of(&but) < lr.past_of(&all), "{} {}", lr.past_of(&but), lr.past_of(&all));
            let (a, b) = (lr.fill_long(all, None, 0.0).levels[pair], lr.fill_long(but, None, 0.0).levels[pair]);
            assert!((a.chips - b.chips).abs() < 1e-9 && (a.mult - b.mult).abs() < 1e-9, "{a:?} {b:?}");
        });
        // (`shop_run`'s slots are the jokers owned: the one let go leaves no slot for a find, so
        // both walks want the same finds.) At $45, between the line and the cap, its $15 an ante
        // takes you $5 past the cap: let go, it costs that $5 there (`past_of`, your board's
        // with your To the Moon's interest) and the other $10 in main-hand levels, half a level
        // an ante at $20 a level. Fails if `past_of` leaves your own To the Moon out (the whole
        // $15 in levels) or the walk's spare counts it too
        rich_own.dollars = 45.0;
        with_long_run_mix(&rich_own, &mix, |lr| {
            let (all, but) = (lr.project_as(&|_| true, rich_own.dollars, 0.0, None, None, (0, 0, 0)), lr.project_as(&|k| k != 0, rich_own.dollars, 0.0, None, None, (0, 0, 0)));
            assert!((lr.past_of(&all) - lr.past_of(&but) - 5.0).abs() < 1e-9, "{} {}", lr.past_of(&all), lr.past_of(&but));
            let (a, b) = (lr.fill_long(all, None, 0.0).levels[pair], lr.fill_long(but, None, 0.0).levels[pair]);
            let lost = (a.chips - b.chips) / a.l_chips / lr.antes_left;
            assert!((lost - 0.5).abs() < 1e-6, "{lost} levels an ante: {a:?} {b:?}");
        });
        // And it buys main-hand levels as a joker's money every ante does, not planets that
        // grow Constellation (which grows at its own rate an ante): bought, it leaves
        // Constellation as a joker of no money does and lifts the levels more, below the
        // interest line ($4) and past it ($30). Fails if the rate's money is spent as one-off
        // money (`spend_once`'s planets)
        for dollars in [4.0, 30.0] {
            let mut r = shop_run(&[("j_constellation", None, None)], &[]);
            r.ante = 1;
            r.dollars = dollars;
            with_long_run_mix(&r, &mix, |lr| {
                let filled = |j: &Joker| lr.fill_long(lr.project_as(&|_| true, r.dollars, 0.0, None, Some(j), (0, 0, 0)), Some(j.clone()), 0.0);
                let (m, c) = (filled(&moon), filled(&credit));
                let x = |b: &crate::engine::Board| b.jokers.iter().find(|j| j.key == "j_constellation").unwrap().x_mult;
                assert!((x(&m) - x(&c)).abs() < 1e-9, "${dollars}: Constellation ×{} vs ×{}", x(&m), x(&c));
                assert!(m.levels[pair].chips > c.levels[pair].chips + 1e-6, "${dollars}: {:?} vs {:?}", m.levels[pair], c.levels[pair]);
            });
        }
    }

    #[test]
    fn your_to_the_moon_the_projection_drops_sets_your_boards_rate() {
        // A perishable To the Moon of yours that runs out before Ante 8 is off your board's
        // projection (rate -1: its interest gone with it, as the game drops it, card.lua
        // `Card:remove_from_deck`), so a board holding it values every offer as one holding a
        // perishable that pays nothing (Credit Card, the run's interest one less): a joker that
        // pays nothing, its walk at your board's rate, and a To the Moon, its rate 0 against
        // your board's -1 (the option's rate apart from yours: `left_base`, `past_of`). Below
        // the interest line ($4) and past it ($30). Fails if the reference walk keeps rate 0
        // there (at $4, Credit Card 1,884 against 4,299), or if the walk pays the To the Moons
        // the projection drops (3,911)
        let data = GameData::bundled();
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let (moon, credit) = (Joker::from_key("j_to_the_moon", data).unwrap(), Joker::from_key("j_credit_card", data).unwrap());
        for dollars in [4.0, 30.0] {
            let valued = |key: &str, interest: i64| {
                let mut r = shop_run(&[("j_constellation", None, None), (key, None, Some(2))], &[]);
                r.ante = 1;
                r.dollars = dollars;
                r.interest_amount = interest;
                with_long_run_mix(&r, &mix, |lr| {
                    assert!(lr.gone_anyway(1), "{key} runs out");
                    let p = lr.project_as(&|_| true, r.dollars, 0.0, None, None, (0, 0, 0));
                    (p.rate, lr.long_of(&credit, None, 5, false), lr.long_of(&moon, None, 5, false))
                })
            };
            let (own, plain) = (valued("j_to_the_moon", 2), valued("j_credit_card", 1));
            assert_eq!((own.0, plain.0), (-1.0, 0.0));
            assert!((own.1 - plain.1).abs() < 1e-9, "${dollars}: Credit Card {} vs {}", own.1, plain.1);
            assert!((own.2 - plain.2).abs() < 1e-9, "${dollars}: To the Moon {} vs {}", own.2, plain.2);
        }
    }

    #[test]
    fn a_boss_in_the_outcome_only_says_what_isnt_simulated() {
        // The Tooth's money (engine `score`) is in the round's outcome, not in the simulated
        // player's choices: said so. The Hook's discard is in both and in the scores shown (the
        // engine's press-play step), so nothing is said
        assert!(unmodelled_boss("bl_tooth").is_some_and(|s| s.contains("choices") && s.contains("outcome")));
        assert!(unmodelled_boss("bl_hook").is_none());
        assert!(unmodelled_boss("bl_serpent").is_some());
    }

    #[test]
    fn every_growing_joker_is_grown_or_says_it_isnt() {
        // A joker that grows over the run is projected (shop events, `grow_antes`, measured
        // from rounds: `value::Growths`) or labelled (as not modelled, or by what of it is
        // simulated); Hit the Road only grows within a round (reset at its end), which the
        // simulated round plays.
        let data = GameData::bundled();
        let in_round = ["j_hit_the_road"];
        for c in data.centers.iter().filter(|c| c.set == "Joker" && scaling_key(&c.key)) {
            let j = Joker::from_key(&c.key, data).unwrap();
            let events = RunEvent::ALL.iter().any(|&ev| j.mult_from(ev) > 0.0 || j.xmult_from(ev) > 0.0);
            let table = grow_antes(&j, 1.0).is_some() || crate::engine::grows_in_rounds(&c.key);
            // labelled: growth not projected, or a non-score value that says what's simulated
            let said = unprojected_growth(&c.key).is_some() || non_scoring_note(&c.key).is_some();
            assert!(!(unprojected_growth(&c.key).is_some() && non_scoring_note(&c.key).is_some()), "{}: two labels, only the first shows", c.key);
            assert!(events || table || said || in_round.contains(&c.key.as_str()), "{} grows but isn't projected or labelled", c.key);
            assert!(!(said && (events || table)), "{} is projected and labelled as not", c.key);
        }
    }

    #[test]
    fn a_held_consumable_goes_on_the_cards_worth_most() {
        // Wrathful Joker (+Mult per scored Spade) and The World (up to 3 cards become Spades)
        // in a blind: every target set in hand is valued, and the best turns three non-Spades
        // (here one Club, one Heart, one Diamond: no single suit has three).
        let mut r = shop_run(&[("j_wrathful_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KS QS 9C 7H 5D 3S 2S").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_world".into(), name: "The World".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 3000.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_world").unwrap();
        let targets = t.note.split(" on ").nth(1).unwrap_or("").split(" (").next().unwrap_or("");
        let cards: Vec<&str> = targets.split(' ').filter(|x| !x.is_empty()).collect();
        assert_eq!(cards.len(), 3, "{}", t.note);
        assert!(cards.iter().all(|c| !c.contains('♠')), "{}", t.note);
    }

    #[test]
    fn every_card_in_a_big_hand_can_be_a_target() {
        // 15 cards in hand (Juggler, Troubadour…): every set of 1 to 3 of them, the last ones too
        let hand: Vec<usize> = (0..15).collect();
        let sets = subsets(&hand, 1, 3);
        assert_eq!(sets.len(), 15 + 105 + 455);
        assert!(sets.contains(&vec![14]) && sets.contains(&vec![12, 13, 14]));
        assert!(subsets(&hand, 2, 2).iter().all(|v| v.len() == 2));
    }

    /// A blind on the Small Blind with `hand` on screen, the rest of a standard deck and
    /// `extra` in the draw pile, and `held` held (key, name, set)
    fn blind_run(owned: &[(&str, Option<Edition>, Option<i64>)], hand: &str, extra: &str, held: (&str, &str, &str), target: f64) -> RunState {
        let mut r = shop_run(owned, &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list(hand).unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.draw_pile.extend(Card::parse_list(extra).unwrap());
        r.consumables = vec![crate::save::ItemCard { key: held.0.into(), name: held.1.into(), set: held.2.into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        r
    }

    #[test]
    fn best_play_races_each_sale_under_verdant_leaf() {
        // Verdant Leaf debuffs every card until a joker is sold (blind.lua `Blind:debuff_card`,
        // card.lua `Card:sell_card`). Joker (+4 Mult) and Jolly Joker (+8 on a Pair), one hand
        // left, a Pair of Aces the only hand: kept debuffed it scores 10 × 14 = 140, after Jolly's
        // sale 32 × 6 = 192, after Joker's 32 × 10 = 320. At 300 only selling Joker first wins:
        // Best play says so, its move shown on the lifted board (no card debuffed, the Pair's
        // 320). At 100 the debuffed Pair wins too: a sale nothing needs isn't made (it can't be
        // told from keeping them all), the move shown debuffed. With Joker eternal it's
        // never named. Fails while the sale isn't a step Best play races (its moves played after
        // the simulated player's sale but shown debuffed), when a sale nothing needs is made, or
        // when it names a joker that can't be sold.
        let leaf = |eternal: bool, target: f64| {
            let mut r = blind_run(&[("j_joker", None, None), ("j_jolly", None, None)], "AS AH 2C 5D 7H 9S JC 4D", "", ("c_pluto", "Pluto", "Planet"), target);
            r.consumables.clear();
            // (the board reads it from the card's ability, as the game saves it)
            r.jokers[0].eternal = eternal;
            r.jokers[0].ability["eternal"] = serde_json::Value::Bool(eternal);
            r.hands_left = 1;
            r.discards_left = 0;
            r.current_blind = Some(crate::save::CurrentBlind { key: "bl_final_leaf".into(), name: "Verdant Leaf".into(), target, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None });
            r.hand.iter_mut().chain(r.draw_pile.iter_mut()).for_each(|c| c.debuff = true);
            analyze(&r, GameData::bundled(), None, &Options { quick: true, ..quick() }).best_play.unwrap()
        };
        let bp = leaf(false, 300.0);
        assert_eq!((bp.sell_first.as_deref(), bp.sell_index, bp.sell_key.as_deref()), (Some("Joker"), Some(0), Some("j_joker")), "{bp:?}");
        assert_eq!((bp.action.as_str(), bp.hand.as_str(), bp.score), ("play", "Pair", 320.0), "{bp:?}");
        assert!(bp.p_win.is_some_and(|p| p > 0.99) && bp.cards.iter().all(|c| !c.contains("DEBUFFED")), "{bp:?}");
        assert_eq!(bp.first_steps(), "sell Joker");
        let bp = leaf(false, 100.0);
        assert!(bp.sell_first.is_none() && bp.p_win.is_some_and(|p| p > 0.99), "{bp:?}");
        assert!(bp.action == "play" && bp.cards.iter().all(|c| c.contains("DEBUFFED")) && bp.score == 140.0, "{bp:?}");
        let bp = leaf(true, 300.0);
        assert!(bp.sell_first.as_deref() != Some("Joker") && bp.alternatives.iter().all(|o| o.sell_first.as_deref() != Some("Joker")), "{bp:?}");
        assert!(bp.p_win.is_some_and(|p| p < 0.01), "{bp:?}");
    }

    #[test]
    fn the_judge_plays_named_moves_against_the_pick_by_their_places_in_hand() {
        // `Options::judge` (D12), on a hand out of the sorted order (positions aren't the
        // search's indices): the pick judged against itself is a tie by construction (the same
        // rounds, 0 ± 0); a move named by positions is judged; one with a consumable used first
        // that isn't among the moves, or one the game doesn't allow, can't be. Fails if moves
        // are matched by the search's own indices or the judged rounds aren't paired.
        let r = blind_run(&[("j_joker", None, None)], "4C 7D AS 2S 7C KH 3D 7H", "", ("c_pluto", "Pluto", "Planet"), 900.0);
        let base = analyze(&r, GameData::bundled(), None, &Options { quick: true, ..quick() }).best_play.unwrap();
        let mut ix = base.indices.clone();
        ix.sort();
        let me = format!("{} {} [{}]", base.action, ix.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","), base.first_steps());
        let judge = vec![me, "discard 0 []".to_string(), "play 0,1 [Nowhere]".to_string(), "play 0,0 []".to_string(), "play 0,1,2,3,4,5 []".to_string()];
        let opts = Options { quick: true, judge, judge_rounds: 16, ..quick() };
        let bp = analyze(&r, GameData::bundled(), None, &opts).best_play.unwrap();
        assert_eq!((bp.action.as_str(), &bp.indices), (base.action.as_str(), &base.indices), "judging changed the pick");
        assert_eq!(bp.judged[0].1, Some((0.0, 0.0)), "{:?}", bp.judged);
        assert!(bp.judged[1].1.is_some_and(|(d, se)| d.is_finite() && se.is_finite()), "{:?}", bp.judged);
        assert!(bp.judged[2..].iter().all(|j| j.1.is_none()), "{:?}", bp.judged);
    }

    #[test]
    fn a_big_hands_moves_are_listed_on_the_hand_a_consumable_used_first_leaves() {
        // 14 cards, one face down (a 9♠ the sorts place between K♠ and 7♠, 8♠ in the pile), and
        // Cryptid used first on it: its two copies at the hand's end. The big hand's moves are
        // drawn on the hand they're named on (copies included), never read from the stand-in:
        // with the 8♠ as the stand-in the moves are the same. Fails if the draws miss the
        // copies or the moves read the face-down card itself (gap 25 (c)).
        use crate::engine::consumable::CardEffect;
        let r = blind_run(&[("j_joker", None, None)], "AS KS 9S 7S 2S AH KH QH 7H 7D 6D 5C 4C 3C", "", ("c_pluto", "Pluto", "Planet"), 5000.0);
        let b = Board::from_run(&r, GameData::bundled());
        let all: Vec<String> = "AKQJT98765432".chars().flat_map(|r| "SHDC".chars().map(move |s| format!("{r}{s}"))).collect();
        let fifty_two = Card::parse_list(&all.join(" ")).unwrap();
        let moves = |stand: &str| {
            let mut hand = Card::parse_list(&format!("AS KS {stand} 7S 2S AH KH QH 7H 7D 6D 5C 4C 3C")).unwrap();
            hand[2].face_down = true;
            let deck: Vec<Card> = fifty_two.iter().filter(|c| !hand.iter().any(|x| x.same_kind(c))).copied().collect();
            let mut h = sim::Hidden::new(&hand, &[2], vec![2], false);
            h.stand = vec![hand[2]];
            let start = RoundStart { hand: hand.clone(), deck, hand_size: 14, hands: 4, discards: 3, target: 5000.0, hidden: Some(std::sync::Arc::new(h)), ..Default::default() };
            let used = RoundStart { changes: vec![(CardEffect::Copies(2), vec![2])], ..start.clone() };
            (play::moves_of(&start, &b, 42), play::moves_of(&used, &b, 42), play::move_hand(&used, &b).len())
        };
        let (plain, used, n) = moves("9S");
        assert_eq!(n, 16);
        // a move holding a copy (at 14 or 15), and none past the hand
        let idx = |m: &sim::Move| match m { sim::Move::Play(v) | sim::Move::Discard(v) => v.clone() };
        assert!(used.iter().any(|m| idx(m).iter().any(|&i| i >= 14)));
        assert!(used.iter().all(|m| idx(m).iter().all(|&i| i < 16)));
        assert!(plain.iter().any(|m| matches!(m, sim::Move::Play(v) if v.contains(&2))));
        let (plain8, used8, _) = moves("8S");
        assert_eq!((plain, used), (plain8, used8));
    }

    #[test]
    fn the_judge_plays_a_move_the_search_no_longer_considers() {
        // In a hand bigger than `sim::ALL_MOVES_MAX` the moves come from its structure: a
        // discard of scattered cards isn't among them, and the judge plays it as it is (an old
        // pick the moves tried no longer give). Fails if such a move can't be judged.
        let r = blind_run(&[("j_joker", None, None)], "AS AH KS KH 9C 9D 7S 6H 5C 4D 3S 2H QC JD", "", ("c_pluto", "Pluto", "Planet"), 900.0);
        assert!(r.hand.len() > sim::ALL_MOVES_MAX);
        let opts = Options { quick: true, judge: vec!["discard 0,4,9,13 []".to_string()], judge_rounds: 16, ..quick() };
        let bp = analyze(&r, GameData::bundled(), None, &opts).best_play.unwrap();
        assert!(!bp.alternatives.iter().any(|o| o.action == "discard" && { let mut v = o.indices.clone(); v.sort(); v == [0, 4, 9, 13] }));
        assert!(bp.judged[0].1.is_some_and(|(d, se)| d.is_finite() && se.is_finite()), "{:?}", bp.judged);
    }

    #[test]
    fn the_judge_through_the_ante_judges_each_move_against_the_first_named() {
        // `Options::judge_chain` (gap 15): a Small Blind before The Pillar, two named moves,
        // each played through the Big Blind and The Pillar from the board its round ends on;
        // the first named is the yardstick (0 ± 0), the others judged against it on paired runs:
        // the first named again is exactly 0 ± 0. Fails if the yardstick is still the pick or the
        // runs aren't paired (the boards the rounds end on:
        // `sim::a_rounds_end_board_carries_the_cards_it_played_this_ante`).
        let mut r = blind_run(&[("j_joker", None, None)], "AS AH AD KS KH QC 3D 2C", "", ("c_pluto", "Pluto", "Planet"), 300.0);
        r.blinds[2].key = "bl_pillar".into();
        r.blinds[2].name = "The Pillar".into();
        r.blinds[2].target = 1600.0;
        let judge = vec!["play 0,1,2 []".to_string(), "play 3,4 []".to_string(), "play 0,1,2 []".to_string()];
        let opts = Options { quick: true, judge, judge_rounds: 16, judge_chain: 4, ..quick() };
        let bp = analyze(&r, GameData::bundled(), None, &opts).best_play.unwrap();
        assert_eq!(bp.judged[0].1, Some((0.0, 0.0)), "{:?}", bp.judged);
        let through = bp.judged[1].1.expect("judged");
        assert!(through.0.is_finite() && through.1.is_finite() && through != (0.0, 0.0), "{:?}", bp.judged);
        assert_eq!(bp.judged[2].1, Some((0.0, 0.0)), "the yardstick against itself: {:?}", bp.judged);
    }

    #[test]
    fn the_judge_through_the_ante_sees_the_pillars_cost() {
        // The positive control for `Options::judge_chain` (gap 15): a Big Blind any play wins at
        // once (the Joker's +4 Mult), before a Pillar at 1000 that only Aces not yet played this
        // ante can pass. 13 cards: the four Aces and nine other ranks once each (2 3 4 6 7 8 10 J
        // Q, at most 4 of a suit): no pair besides the Aces, no straight, no flush; the planet
        // held (Neptune, Straight Flush) levels nothing. Debuffed cards still make the hand
        // (`engine::hand::card_id`) but score no chips: the debuffed Aces' Four of a Kind is
        // 60 x 11 = 660, three high cards about 75 each, about 875 in four hands; the Aces
        // undebuffed are 1144 alone. Playing the Aces now leaves them debuffed there; playing
        // the 2 doesn't. Through the ante the Aces lose the run, and the boards always marked
        // different cards; the round goals, which count each card's cost there (`Ahead::played`),
        // put them far behind too (both win at once with the same hands left: without that cost
        // they'd be even). Fails if the judge doesn't carry the cards a line played into The
        // Pillar, or the round goals don't charge them.
        let mut r = blind_run(&[("j_joker", None, None)], "AS AH AD AC 2S 4D 6S 8D", "", ("c_neptune", "Neptune", "Planet"), 10.0);
        r.draw_pile = Card::parse_list("3H 7C TH JC QH").unwrap();
        r.blinds[0].state = "Defeated".into();
        r.blinds[1].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind { key: "bl_big".into(), name: "Big Blind".into(), target: 10.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None });
        r.blinds[2].key = "bl_pillar".into();
        r.blinds[2].name = "The Pillar".into();
        r.blinds[2].target = 1000.0;
        let judge = vec!["play 4 []".to_string(), "play 0,1,2,3 []".to_string()];
        let judged = |chain: usize| analyze(&r, GameData::bundled(), None, &Options { quick: true, judge: judge.clone(), judge_rounds: 32, judge_chain: chain, ..quick() }).best_play.unwrap().judged;
        let through = judged(8);
        let (d, se) = through[1].1.expect("judged");
        assert!(d + 2.0 * se < -0.5, "the Aces played over the 2, through The Pillar: {through:?}");
        assert_eq!(through[1].2, Some(1.0), "{through:?}");
        let goals = judged(0);
        let (d0, se0) = goals[1].1.expect("judged");
        assert!(d0 + 2.0 * se0 < -0.5 && goals[1].2.is_none(), "by the round goals: {goals:?}");
    }

    #[test]
    fn auras_edition_goes_on_the_card_the_search_finds_worth_most() {
        // A deck full of 7s (Four of a Kind is the hand you play): Aura's edition is worth most
        // on a 7, which scores in nearly every hand, not on the highest plain card (A♠, which
        // the old fixed ranking picked). Its value covers its three editions.
        // Fails if Aura's target comes from a hand-written ranking instead of `target_race`.
        let r = blind_run(&[("j_joker", None, None)], "AS KH 7C 7D 7H 2S 3D 4C", "7S 7C 7D 7H 7S 7C 7D 7H 7S 7C", ("c_aura", "Aura", "Spectral"), 3000.0);
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_aura").unwrap();
        // the pick, and the cards the race can't tell apart from it
        let pick = t.note.split(" on ").nth(1).unwrap_or("").split(" (").next().unwrap_or("");
        let ties: Vec<&str> = t.note.split("can't be told apart from: ").nth(1).map_or(vec![], |x| x.trim_end_matches(')').split(", ").collect());
        let best: Vec<&str> = std::iter::once(pick).chain(ties).collect();
        assert!(!pick.is_empty() && !best.contains(&"A♠"), "{}", t.note);
        assert!(best.iter().any(|c| c.starts_with('7')), "{}", t.note);
        assert!(t.note.starts_with("Polychrome 15% / Holo 35% / Foil 50%"), "{}", t.note);
        assert_eq!(t.decks.iter().map(|x| x.0).collect::<Vec<_>>(), vec![0.15, 0.35, 0.5]);
    }

    #[test]
    fn a_random_effect_never_goes_on_a_card_it_cant_take() {
        // Aura only goes on a card without an edition (card.lua can_use_consumeable): the Foil
        // A♠ is in no target set, the plain cards are. Fails without `can_target` in the race.
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let deck = Card::parse_list("AS:foil KH QD 9C 7S 5H 4D 2C").unwrap();
        let (outs, min, max) = crate::engine::consumable::card_outcomes("c_aura", &GameData::bundled().center("c_aura").unwrap().config).unwrap();
        let t = with_long_run(&r, |lr| target_race(lr, &outs, min, max, &deck, &(0..deck.len()).collect::<Vec<_>>(), None)).unwrap();
        assert!(t.sets.iter().all(|v| !v.contains(&0)), "{:?}", t.sets);
        assert_eq!(t.sets.len(), 8, "the 7 plain cards and no target: {:?}", t.sets);
    }

    #[test]
    fn dna_copies_what_the_search_picks_in_the_hand_you_hold() {
        // Baron (held Kings ×1.5) and four Steel Kings (held ×1.5 more), each with a Blue Seal,
        // and a Purple Seal 2♣. Each round's copy comes from that round's hand; a round holding
        // a Steel King nearly always copies one; a round without one mostly copies nothing (no
        // card the race finds better than none), where a fixed ranking (any seal, then any
        // enhancement, then rank) copies something every round. The race's leader is taken as
        // for a consumable, so a plain card leading on noise is copied now and then. Each
        // round's copy is that round's race, priced by `round_price`.
        // Fails if DNA's card comes from a ranking or a pick that ignores the hand, instead of
        // `target_race` on that round's hand at its price, or if the planets are the last
        // deck's all run.
        use crate::model::{Enhancement, Seal, Suit};
        let mut r = shop_run(&[("j_baron", None, None), ("j_joker", None, None)], &["j_dna"]);
        for c in r.draw_pile.iter_mut() {
            if c.rank.0 == 13 {
                c.enhancement = Some(Enhancement::Steel);
                c.seal = Some(Seal::Blue);
            }
            if c.rank.0 == 2 && c.suit == Suit::Clubs {
                c.seal = Some(Seal::Purple);
            }
        }
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let salt = (GameData::bundled().center("j_dna").unwrap().order as u64) << 16;
        let (change, end, races) = with_long_run_mix(&r, &mix, |lr| {
            let c = lr.round_decks("j_dna").unwrap();
            let end = lr.deck_value(c.decks.last().unwrap(), 0.0, value::TAROT_ROUNDS);
            // each round's race again, at the price `round_price` gives that round
            let n = c.decks.len() - 1;
            let price = lr.round_price(3, n, c.hand);
            assert!(price.factor < 1.0 && price.planets_share < 1.0 && price.from > value::TAROT_ROUNDS, "{price:?}");
            let copy = [(1.0, crate::engine::consumable::CardEffect::Copies(1))];
            let races: Vec<Vec<usize>> = (0..n)
                .map(|i| {
                    let hand = sample_hands(c.decks[i].len(), r.hand_size, 1, quick().seed, salt + i as u64).remove(0);
                    target_race_priced(lr, &copy, 1, 1, &c.decks[i], &hand, None, lr.round_price(i, n, c.hand)).unwrap().sets[0].clone()
                })
                .collect();
            (c, end, races)
        });
        let decks = &change.decks;
        for (i, set) in races.iter().enumerate() {
            let expect = crate::engine::consumable::apply(crate::engine::consumable::CardEffect::Copies(1), &decks[i], set);
            let mut expect = expect;
            expect.sort_by_key(Card::order_key);
            assert_eq!(expect, decks[i + 1], "round {i}: the deck isn't that round's race");
        }
        assert_eq!(decks.len(), 1 + 19, "a deck after each of 3 × 6.5 antes' rounds");
        let king = |c: &Card| c.rank.0 == 13 && c.enhancement == Some(Enhancement::Steel);
        let (mut with_king, mut king_copied, mut without, mut other_copied) = (0, 0, 0, 0);
        for (i, w) in decks.windows(2).enumerate() {
            let hand = sample_hands(w[0].len(), r.hand_size, 1, quick().seed, salt + i as u64).remove(0);
            let mut left = w[0].clone();
            let added: Vec<Card> = w[1].iter().filter(|c| match left.iter().position(|x| x == *c) { Some(k) => { left.remove(k); false } None => true }).copied().collect();
            let labels = added.iter().map(Card::label).collect::<Vec<_>>();
            assert!(added.len() <= 1 && added.iter().all(|c| hand.iter().any(|&k| w[0][k].same_kind(c))), "round {i}: {labels:?} not from its hand");
            if hand.iter().any(|&k| king(&w[0][k])) {
                with_king += 1;
                king_copied += added.iter().filter(|c| king(c)).count();
            } else {
                without += 1;
                other_copied += added.len();
            }
        }
        assert!(4 * king_copied >= 3 * with_king && with_king >= 3, "Steel Kings copied in {king_copied} of {with_king} rounds holding one");
        assert!(2 * other_copied <= without, "a card copied in {other_copied} of {without} rounds without a Steel King");
        // valued as the deck it ends with, its Blue Seal planets counted round by round as the
        // copies come: worth more than your deck, less than that deck held all run (whose
        // planets count every round)
        assert!(change.value > 1.0 && change.value < end, "by Ante 8 ×{:.3}, the last deck all run ×{end:.3}", change.value);
        assert!(change.share > 0.0 && change.share <= 1.0 && change.hand < 1.0);
    }

    #[test]
    fn dna_pays_its_hand_in_the_rounds_it_copies() {
        // DNA's board pays a hand fewer in the share of rounds it copies: below the board as it
        // is times its deck change. Fails if `round_effect_long` doesn't charge the hand.
        let mut r = shop_run(&[("j_baron", None, None), ("j_joker", None, None)], &["j_dna"]);
        r.draw_pile.iter_mut().filter(|c| c.rank.0 == 13).for_each(|c| c.enhancement = Some(crate::model::Enhancement::Steel));
        let (v, without_hand, change) = with_long_run(&r, |lr| {
            let b = lr.fill_long(lr.project(&|_| true, r.dollars), None, 0.0);
            let c = lr.round_decks("j_dna").unwrap();
            (lr.round_effect_long(b.clone(), "j_dna"), lr.long_score(&b) * c.value, c)
        });
        assert!(change.share > 0.0 && change.hand < 1.0, "share {}, hand {}", change.share, change.hand);
        assert!(v < without_hand, "{v:.0} vs {without_hand:.0}");
    }

    #[test]
    fn a_race_on_a_deck_not_yours_keeps_that_decks_money_for_no_target() {
        // A race on a deck that isn't yours (DNA's later rounds, an open pack's card added):
        // changing nothing keeps that deck, and its money (Gold cards', here), on the same
        // rounds as `deck_rounds` plays it (the money buys the main hand's levels: a hand mix
        // gives one). Fails if no target is credited nothing.
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let mut deck = crate::bench::standard_deck();
        deck.sort_by_key(Card::order_key);
        for i in 0..4 {
            let mut gold = deck[i];
            gold.enhancement = Some(crate::model::Enhancement::Gold);
            deck.push(gold);
        }
        let hand: Vec<usize> = (0..8).map(|k| k * 6).collect();
        let star = [(1.0, crate::engine::consumable::CardEffect::Suit(crate::model::Suit::Spades))];
        let price = UsePrice::default();
        let (kept, quo, again, none) = with_long_run_mix(&r, &mix, |lr| {
            let kept = lr.deck_income(&[(1.0, deck.clone())], (0, 0, 0));
            let t = target_race_priced(lr, &star, 1, 1, &deck, &hand, None, price).unwrap();
            let q = t.sets.iter().position(|v| v.is_empty()).unwrap();
            let on = |inc: f64| lr.deck_rounds(std::slice::from_ref(&deck), 0.0, price.from..price.from + t.samples[q].len(), Some(inc), price.planets_share).0;
            (kept, t.samples[q].clone(), on(kept), on(0.0))
        });
        assert!(kept > 0.0, "{kept}");
        assert_ne!(again, none, "the money moves nothing here: the test can't tell");
        assert_eq!(quo, again);
    }

    #[test]
    fn a_priced_use_is_weighed_against_changing_nothing() {
        // A copy of a plain card changes little; priced at half its deck's value (a cost the
        // deck doesn't show), changing nothing leads. Fails if the race ignores the price.
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let mut deck = crate::bench::standard_deck();
        deck.sort_by_key(Card::order_key);
        let hand: Vec<usize> = (0..8).map(|k| k * 6).collect();
        let copy = [(1.0, crate::engine::consumable::CardEffect::Copies(1))];
        let price = UsePrice { factor: 0.5, ..UsePrice::default() };
        let t = with_long_run(&r, |lr| target_race_priced(lr, &copy, 1, 1, &deck, &hand, None, price)).unwrap();
        assert!(t.sets[0].is_empty(), "{:?}", t.sets[0]);
    }

    #[test]
    fn blue_seal_planets_come_for_the_share_of_the_run_asked() {
        // A deck with more Blue Seals than yours, its planets for none of the run against all
        // of it (a change made late makes them only from then on): fewer planets, a lower value
        // on every round. Fails if `deck_rounds` ignores the share.
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let mut deck = crate::bench::standard_deck();
        deck.sort_by_key(Card::order_key);
        deck.iter_mut().step_by(13).for_each(|c| c.seal = Some(crate::model::Seal::Blue));
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let (none, all) = with_long_run_mix(&r, &mix, |lr| (lr.deck_rounds(std::slice::from_ref(&deck), 0.0, 0..32, None, 0.0).0, lr.deck_rounds(std::slice::from_ref(&deck), 0.0, 0..32, None, 1.0).0));
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        assert!(mean(&none) < mean(&all), "{:.3} vs {:.3}", mean(&none), mean(&all));
    }

    #[test]
    fn blue_seal_planets_a_round_are_the_expected_planets_that_fit() {
        // n Blue Seals each drawn with chance c: n·c while they always fit, E[min(drawn, slots)]
        // past that (less than min(n·c, slots): some rounds draw more than fit, some fewer)
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let c = seal_round_chance(round_now(&r), 52);
        assert!((seal_planets_a_round(round_now(&r), 2, 52, 2) - 2.0 * c).abs() < 1e-12);
        let three = seal_planets_a_round(round_now(&r), 3, 52, 2);
        assert!(three < (3.0 * c).min(2.0) && three > 2.0 * c, "{three} with c {c}");
        assert_eq!(seal_planets_a_round(round_now(&r), 5, 52, 0), 0.0);
    }

    #[test]
    fn blue_seal_planets_stop_at_your_consumable_slots() {
        // A Blue Seal makes its planet only while a consumable slot is free (card.lua
        // get_end_of_round_effect): a deck where half the cards have one and a deck where all do
        // both fill the slots your other consumables leave free at round end (2 less
        // `HELD_AT_ROUND_END`) nearly every round (3 rounds an ante), and a single one is under
        // the cap. Fails without the cap in `seal_planets` (DNA's copies, Cryptid, Trance…).
        let r = shop_run(&[("j_joker", None, None)], &[]);
        let deck = |every: usize| -> Vec<Card> {
            let mut d = crate::bench::standard_deck();
            d.sort_by_key(Card::order_key);
            d.iter_mut().enumerate().filter(|(i, _)| i % every == 0).for_each(|(_, c)| c.seal = Some(crate::model::Seal::Blue));
            d
        };
        let (one, half, all, antes) = with_long_run(&r, |lr| (lr.seal_planets(&deck(52)), lr.seal_planets(&deck(2)), lr.seal_planets(&deck(1)), lr.antes_left));
        let cap = (2.0 - value::HELD_AT_ROUND_END) * 3.0 * antes;
        assert!((half - cap).abs() < 1e-3 * cap && (all - cap).abs() < 1e-3 * cap, "half {half:.2}, all {all:.2}, cap {cap:.2}");
        assert!(one > 0.0 && one < 3.0 * antes, "one Blue Seal: {one:.2}");
    }

    /// A run in the shop with `blue` Blue Seal cards in a standard deck (the 9s first)
    fn blue_seal_run(blue: usize) -> RunState {
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        for c in r.draw_pile.iter_mut().filter(|c| c.rank.0 == 9 || c.rank.0 == 10).take(blue) {
            c.seal = Some(crate::model::Seal::Blue);
        }
        r
    }

    #[test]
    fn a_consumable_slot_more_is_worth_the_planets_your_blue_seals_make_with_it() {
        // Five Blue Seals draw more than 2 slots hold in many rounds: one slot more makes some
        // more planets by Ante 8, worth what those planets are worth on your main hand (one
        // measure: `Gain`). Without Blue Seals it changes nothing. Fails if the projection keeps
        // today's slots (`board_with` ignoring `Gain::consumable_slots`).
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let (planets, slot, as_planets) = with_long_run_mix(&blue_seal_run(5), &mix, |lr| {
            let n = lr.seal_planets_for(&lr.board_with(&Gain::default()), (0, 0, 0), 1);
            (n, lr.value(&Gain { consumable_slots: 1, ..Default::default() }), lr.value(&Gain { planets: vec![(crate::engine::HandType::Pair, n)], ..Default::default() }))
        });
        assert!(planets > 0.5, "{planets}");
        assert!(slot > 1.0 && (slot - as_planets).abs() < 1e-12, "slot ×{slot}, its planets ×{as_planets}");
        let (none, plain) = with_long_run_mix(&blue_seal_run(0), &mix, |lr| (lr.seal_planets_for(&lr.board_with(&Gain::default()), (0, 0, 0), 1), lr.value(&Gain { consumable_slots: 1, ..Default::default() })));
        assert_eq!(none, 0.0);
        assert!((plain - 1.0).abs() < 1e-12, "{plain}");
    }

    #[test]
    fn a_negative_consumables_slot_isnt_one_you_keep() {
        // A Negative consumable adds a slot only while you hold it (card.lua set_edition /
        // remove): the slots by Ante 8 are the others
        let mut r = blue_seal_run(3);
        r.consumable_slots = 3;
        r.consumables = vec![crate::save::ItemCard { key: "c_moon".into(), name: "The Moon".into(), set: "Tarot".into(), cost: 3, edition: Some(Edition::Negative), card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        assert_eq!(with_long_run(&r, |lr| lr.consumable_slots(0)), 2);
        r.consumables[0].edition = None;
        assert_eq!(with_long_run(&r, |lr| lr.consumable_slots(1)), 4);
    }

    #[test]
    fn crystal_ball_is_worth_the_blue_seal_planets_it_makes_room_for() {
        // Crystal Ball (+1 consumable slot, card.lua apply_to_run) goes through the projection:
        // with five Blue Seals it's worth more than its price alone, without any it's its price
        // (below keeping the money). Fails while it has no By Ante 8 value.
        let long = |blue: usize| {
            let mut r = blue_seal_run(blue);
            r.shop.as_mut().unwrap().vouchers = vec![crate::save::ItemCard { key: "v_crystal_ball".into(), name: "Crystal Ball".into(), set: "Voucher".into(), cost: 10, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            let a = analyze(&r, GameData::bundled(), None, &quick());
            let o = a.options.iter().find(|o| o.key.as_deref() == Some("v_crystal_ball")).unwrap();
            (o.long_mult.expect("Crystal Ball gets a By Ante 8 value"), o.note.clone(), with_long_run(&r, |lr| lr.seal_planets_for(&lr.board_with(&Gain::default()), (0, 0, 0), 1)))
        };
        let ((seals, note, planets), (none, _, _)) = (long(5), long(0));
        assert!(seals > none, "five Blue Seals ×{seals:.3}, none ×{none:.3}");
        assert!(none < 1.0, "{none}");
        // the planets it's valued on are the projection's one slot more
        assert!(planets > 1.0 && note.contains(&format!("about {planets:.1} more Blue Seal planets")), "{planets:.2}: {note}");
    }

    /// Voucher `key` offered alone in `r`'s shop at $10: its By Ante 8 value and note
    fn voucher_option(r: &RunState, key: &str) -> (Option<f64>, String) {
        let data = GameData::bundled();
        let mut r = r.clone();
        r.shop.as_mut().unwrap().vouchers = vec![crate::save::ItemCard { key: key.into(), name: data.name(key).to_string(), set: "Voucher".into(), cost: 10, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        let a = analyze(&r, data, None, &quick());
        let o = a.options.iter().find(|o| o.key.as_deref() == Some(key)).unwrap();
        (o.long_mult, o.note.clone())
    }

    /// A voucher that changes a round plays the next ante's boss with its change (gap 12): its
    /// own chance there and its rounds, on as many as your board's; one that changes no round
    /// (Overstock) reads your board's chance there, as before
    #[test]
    fn a_round_voucher_plays_the_next_antes_boss_with_it() {
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
        let card = |key: &str| crate::save::ItemCard { key: key.into(), name: data.name(key).to_string(), set: "Voucher".into(), cost: 10, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
        r.shop.as_mut().unwrap().vouchers = vec![card("v_grabber"), card("v_overstock_norm")];
        let a = analyze(&r, data, None, &quick());
        let of = |key: &str| a.options.iter().find(|o| o.key.as_deref() == Some(key)).unwrap_or_else(|| panic!("{key} on offer"));
        let (grabber, overstock) = (of("v_grabber"), of("v_overstock_norm"));
        assert!(grabber.next_p.is_some(), "Grabber's own chance at the next ante's boss");
        let rounds = grabber.rounds.next.as_ref().map_or(0, |r| r.len());
        assert_eq!(rounds, spec_rounds(&Spec { label: String::new(), blind_key: String::new(), blind_name: String::new(), start: Default::default(), horizon: true }, quick().sims), "on the next ante's rounds");
        assert!(overstock.next_p.is_none() && overstock.rounds.next.is_none(), "Overstock changes no round");
    }

    /// A round voucher (`plan::apply_voucher`: hand size, hands or discards every round) by Ante
    /// 8: `voucher_gain` carries its change as `more` (hand size, hands, discards), the projected
    /// round is played with it and the money it pays comes with it (`value` against the same
    /// board scored on a round with `more` added by hand), and the shop gives it that value with
    /// its price. Returns the value of
    /// `more` without a price, and the shop's.
    fn round_voucher_by_ante_8(key: &str, more: (i64, i64, i64)) -> (f64, f64) {
        let r = shop_run(&[("j_joker", None, None), ("j_joker", None, None)], &[]);
        let mut after = r.clone();
        assert!(crate::plan::apply_voucher(&mut after, key, GameData::bundled()));
        let g = voucher_gain(&r, &after, 10).unwrap_or_else(|| panic!("{key}: a Gain"));
        assert_eq!(g.round(), more, "{key}");
        // a main hand, so the price buys something (its levels)
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        let (v, by_hand, price) = with_long_run_mix(&r, &mix, |lr| {
            // the board with what the round more pays (a hand or discard left at the cash-out,
            // `LongRun::income`), played on the round with it
            let g0 = Gain { hand_size: more.0, hands: more.1, discards: more.2, ..Default::default() };
            let b = lr.board_with(&g0);
            let mut sp = lr.long_spec_for(&b, (0, 0, 0));
            sp.start.hand_size += more.0;
            sp.start.hands += more.1;
            sp.start.discards += more.2;
            let by_hand = lr.ctx.odds_one(&b, &sp, 48).1.mean / lr.l0;
            (lr.value(&Gain { hand_size: more.0, hands: more.1, discards: more.2, ..Default::default() }), by_hand, lr.value(&g))
        });
        assert!((v - by_hand).abs() < 1e-12, "{key}: ×{v} against ×{by_hand} on the round by hand");
        assert!(price < v, "{key}: its price is paid: ×{price} against ×{v}");
        let (long, note) = voucher_option(&r, key);
        let long = long.unwrap_or_else(|| panic!("{key} gets a By Ante 8 value: {note}"));
        eprintln!("{key}: ×{v:.4} without its price, ×{price:.4} with it (LongRun), shop ×{long:.4}");
        (v, long)
    }

    #[test]
    fn grabber_is_worth_a_hand_more_every_round_by_ante_8() {
        // card.lua apply_to_run: Grabber +1 hand a round. Fails without `Gain::hands` read by
        // the projection or filled by `voucher_gain` (it had only this round's odds).
        let (v, shop) = round_voucher_by_ante_8("v_grabber", (0, 1, 0));
        // a fifth hand on four: about a quarter more score in a round played out, and the $1 it
        // leaves at a won round's cash-out ($3 an ante: levels of the main hand on this weak
        // board, about ×1.2 more)
        assert!(v > 1.35 && v < 1.65, "×{v}");
        assert!(shop > 1.0, "×{shop}");
    }

    #[test]
    fn wasteful_is_worth_a_discard_more_every_round_by_ante_8() {
        // Wasteful +1 discard a round: a dig more. Fails without `Gain::discards` read by the
        // projection or filled by `voucher_gain`.
        // What a discard more scores is the simulated player's in rounds played out with no
        // target: on two plain Jokers about nothing (×1.00 on 400 rounds; known gap 12), so no
        // more than that it costs nothing
        let (v, _) = round_voucher_by_ante_8("v_wasteful", (0, 0, 1));
        assert!(v > 0.98, "×{v}");
    }

    #[test]
    fn paint_brush_is_worth_a_card_more_in_hand_by_ante_8() {
        // Paint Brush +1 hand size. Fails without `Gain::hand_size` read by the projection or
        // filled by `voucher_gain`.
        let (v, _) = round_voucher_by_ante_8("v_paint_brush", (1, 0, 0));
        assert!(v > 1.01, "×{v}");
    }

    #[test]
    fn a_joker_that_grows_the_round_sees_your_blue_seals_as_a_voucher_that_does() {
        // Juggler (+1 hand size while owned) and Paint Brush (+1 hand size) make the same round:
        // the same Blue Seal planets by Ante 8, on whatever board is scored (`long_score`: a
        // joker you'd buy, one you'd sell). Fails if only a `Gain`'s round counts.
        let mix = [HandShare { hand: "Pair".into(), share: 1.0, played: 1.0, mean: 1.0 }];
        with_long_run_mix(&blue_seal_run(5), &mix, |lr| {
            let yours = lr.board_with(&Gain::default());
            let mut juggler = yours.clone();
            juggler.jokers.push(Joker::from_key("j_juggler", GameData::bundled()).unwrap());
            let (j, brush) = (lr.seal_planets_for(&juggler, (0, 0, 0), 0), lr.seal_planets_for(&yours, (1, 0, 0), 0));
            assert!(j > 0.1 && (j - brush).abs() < 1e-12, "Juggler {j}, Paint Brush {brush}");
            let raw = lr.ctx.odds_one(&juggler, &lr.long_spec_for(&juggler, (0, 0, 0)), 48).1.mean.max(1.0);
            assert!(lr.long_score(&juggler) > raw, "its planets are on the board scored");
            assert_eq!(lr.seal_planets_for(&yours, (0, 0, 0), 0), 0.0);
        });
    }

    #[test]
    fn blue_seals_are_seen_in_the_projected_round() {
        // A round with more cards seen (a hand, a discard, a card in hand more) draws your Blue
        // Seals more often: more planets by Ante 8, none without Blue Seals. And the cards seen
        // are the projected round's, not today's: Turtle Bean's hand size has shrunk away by
        // then (`long_spec_for`), so a run holding it now sees its Blue Seals as one without.
        // Fails if `seal_round_chance` reads today's round in the projection.
        let mut seals = blue_seal_run(5);
        for more in [(1, 0, 0), (0, 1, 0), (0, 0, 1)] {
            let p = with_long_run(&seals, |lr| lr.seal_planets_for(&lr.board_with(&Gain::default()), more, 0));
            assert!(p > 0.1, "{more:?}: {p}");
            assert_eq!(with_long_run(&blue_seal_run(0), |lr| lr.seal_planets_for(&lr.board_with(&Gain::default()), more, 0)), 0.0);
        }
        let deck = |r: &RunState| {
            let mut d = r.full_deck();
            for c in d.iter_mut().filter(|c| c.rank.0 == 2).take(3) {
                c.seal = Some(crate::model::Seal::Blue);
            }
            d.sort_by_key(Card::order_key);
            d
        };
        let plain = with_long_run(&seals, |lr| lr.seal_planets_round(&deck(&seals)));
        seals.jokers.push(shop_run(&[("j_turtle_bean", None, None)], &[]).jokers.remove(0));
        seals.joker_slots += 1;
        seals.hand_size += 5;
        let bean = with_long_run(&seals, |lr| lr.seal_planets_round(&deck(&seals)));
        assert!(plain > 0.0 && (bean - plain).abs() < 1e-12, "Turtle Bean now: {bean}, without: {plain}");
    }

    #[test]
    fn a_consumable_with_no_good_target_isnt_used() {
        // Spade jokers, a hand of only Spades and The Star (cards become Diamonds): every
        // target hurts, so the search answers "no target" and Best play gets no move for it.
        let mut r = shop_run(&[("j_wrathful_joker", None, None), ("j_arrowhead", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KS QS JS 9S 7S 5S 3S").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_star".into(), name: "The Star".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 3000.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_star").unwrap();
        assert!(t.note.contains("no target"), "{}", t.note);
        assert!(t.use_effect.is_none());
    }

    #[test]
    fn a_tarot_you_dont_hold_isnt_valued_on_the_hand_on_screen() {
        // In a blind, Death (not held) can't be used on this hand: it's valued on hands you'd
        // hold, and Best play gets no move for it. (Not quick: the whole pool is valued.)
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KH QD 9C 7S 5H 4D 3S:blue").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 1500.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &Options { sims: 100, seed: 42, ..Default::default() });
        let t = a.tarots.iter().find(|t| t.key == "c_death").unwrap();
        assert!(t.note.contains("hands you'd hold"), "{}", t.note);
        assert!(t.use_effect.is_none());
        // no cards of this hand named: they're chosen in the hand it's used on (gap 31)
        assert!(t.targets.is_none() && t.targets_later);
    }

    #[test]
    fn a_held_tarot_names_the_cards_it_was_valued_on_in_the_games_order() {
        // Death held in a blind, with Baron (held Kings x1.5) and a Steel King to copy: the cards
        // its value chose are named by their places in the hand and as the hand shows them, and
        // in Death's order: the first becomes a copy of the second (the deck it was valued with
        // holds the second card at the first's place; the game copies the rightmost, card.lua
        // `Card:use_consumeable`). Fails if the places, the labels or the order come from
        // anything but the set its value was worked out on.
        let mut r = shop_run(&[("j_baron", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("KS:steel QH 9C 7S 5H 4D 3S 2C").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_death".into(), name: "Death".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 1500.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_death").unwrap();
        let x = t.targets.as_ref().unwrap_or_else(|| panic!("no cards named: {}", t.note));
        assert!(x.ordered && !t.targets_later);
        assert!(x.places.len() == 2 && x.places[0] != x.places[1], "{x:?}");
        let names = crate::model::hand_labels(&r.hand);
        assert_eq!(x.cards, x.places.iter().map(|&p| names[p].clone()).collect::<Vec<_>>());
        // the deck cards its value was worked out on are the hand's cards at those places (in a
        // blind the race's deck is `fresh_deck_of` the run), and the deck it leaves holds the
        // second at the first's place
        let ((_, v), d, before) = (t.target.as_ref().unwrap(), t.deck.as_ref().unwrap(), fresh_deck_of(&r));
        for k in 0..2 {
            assert!(before[v[k]].same_kind(&r.hand[x.places[k]]), "{x:?}: deck card {} valued for place {}", before[v[k]].label(), x.places[k]);
        }
        assert!(d[v[0]].same_kind(&r.hand[x.places[1]]), "{x:?}: {} at the first's place", d[v[0]].label());
    }

    #[test]
    fn a_held_tarot_is_used_in_a_small_blind_when_its_deck_pays_later() {
        // A Small Blind won without Death, held with Baron (held Kings ×1.5). With the deck's
        // only Steel King in hand to copy, Best play uses it; with none in hand but a dozen in
        // the draw pile, a later hand's cards are worth clearly more and it's held for them.
        // Fails where a use counts only this blind, where keeping it counts nothing, or where only
        // the boss's round has uses.
        let best = |hand: &str, pile: &str| {
            let mut r = shop_run(&[("j_baron", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(hand).unwrap();
            let steel = Card::parse_list(pile).unwrap();
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().chain(&steel).any(|h| h.rank == c.rank && h.suit == c.suit)).chain(steel.clone()).collect();
            r.consumables = vec![crate::save::ItemCard { key: "c_death".into(), name: "Death".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_small".into(), name: "Small Blind".into(), target: 100.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            let a = analyze(&r, GameData::bundled(), None, &quick());
            (a.best_play.unwrap(), a.tarots.into_iter().find(|t| t.key == "c_death").unwrap())
        };
        let (bp, t) = best("KS:steel QH QC 9C 7S 5H 4D 2C", "");
        assert!(bp.use_first.as_deref() == Some("Death"), "{bp:?} {}", t.note);
        assert_eq!(bp.use_targets.as_ref().map(|x| &x.places), t.targets.as_ref().map(|x| &x.places));
        // the use needs the card it copies in hand, as the one it changes
        let (u, b) = (t.use_effect.as_ref().unwrap(), Board::empty());
        let hand = Card::parse_list("KS:steel QH QC 9C 7S 5H 4D 2C").unwrap();
        assert!(u.apply(&b, &hand).is_some() && u.apply(&b, &hand[1..]).is_none(), "{u:?}");
        let (bp, t) = best("QS QH QC 9C 7S 5H 4D 2C", &["KS:steel KH:steel KC:steel KD:steel"; 3].join(" "));
        assert!(bp.use_first.is_none(), "{bp:?} {}", t.note);
        assert!(bp.tip.as_ref().is_some_and(|x| x.contains("Keep for a later hand: Death")), "{bp:?} {}", t.note);
    }

    #[test]
    fn at_the_win_antes_boss_a_deck_left_for_later_counts_nothing() {
        // The Chariot (one card made Steel) with Baron, the four Kings in the draw pile: at Ante
        // 7's boss they are worth drawing for it; at Ante 8's, winning ends the run, so nothing
        // is worth drawing for the deck nor kept for later.
        let best = |ante: i64| {
            let mut r = shop_run(&[("j_baron", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.ante = ante;
            r.hand = Card::parse_list("QS QH QC 9C 7S 5H 4D 2C").unwrap();
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            r.consumables = vec![crate::save::ItemCard { key: "c_chariot".into(), name: "The Chariot".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            for b in r.blinds.iter_mut() {
                b.state = if b.slot == "Boss" { "Current" } else { "Defeated" }.into();
            }
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_hook".into(), name: "The Hook".into(), target: 100.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap()
        };
        let bp = best(7);
        assert!(!bp.worth_drawing.is_empty(), "{bp:?}");
        let bp = best(8);
        assert!(bp.worth_drawing.is_empty() && bp.deck_left == 0.0 && bp.tip.as_ref().is_none_or(|t| !t.contains("Keep") && !t.contains("Not used")), "{bp:?}");
    }

    #[test]
    fn black_hole_held_is_a_move_in_a_small_blind() {
        // It lifts every hand a level: a move in any blind, not only the boss's, never one to keep
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("QS QH QC 9C 7S 5H 4D 2C").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_black_hole".into(), name: "Black Hole".into(), set: "Spectral".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.hands_left = 1;
        r.discards_left = 0;
        // Three Queens score (30+30)×(3+4) = 420 without it and (50+30)×(5+4) = 720 with it
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 600.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let bp = analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap();
        assert!(bp.use_first.as_deref() == Some("Black Hole") && bp.p_win == Some(1.0) && bp.deck_left == 0.0 && bp.tip.is_none(), "{bp:?}");
    }

    #[test]
    fn using_a_consumable_now_is_told_from_keeping_it_by_the_rounds() {
        // With Baron: a deck of four more Steel Kings against yours as it is on each later hand is
        // clearly worth more used now, the other way round clearly less, the same decks as good
        // (0); and keeping one that would only hurt is worth your deck as it is.
        let r = shop_run(&[("j_baron", None, None)], &[]);
        with_long_run(&r, |lr| {
            let yours = lr.ctx.fresh_deck.clone();
            let kings: Vec<Card> = yours.iter().cloned().enumerate().map(|(i, c)| if i < 4 { Card::parse("KS:steel").unwrap() } else { c }).collect();
            let stones: Vec<Card> = yours.iter().map(|_| Card::parse("2C:stone").unwrap()).collect();
            let (now, kept) = (|d: &Vec<Card>| vec![d.clone()], |d: &Vec<Card>| vec![d.clone(); 4]);
            let u = lr.use_or_keep(&now(&kings), &kept(&yours));
            assert!(u.shown > 0.01 && u.shown == u.ratio && (u.kept - 1.0).abs() < 1e-9, "{u:?}");
            let u = lr.use_or_keep(&now(&yours), &kept(&kings));
            assert!(u.shown < -0.01 && u.kept > 1.0, "{u:?}");
            assert_eq!(lr.use_or_keep(&now(&kings), &kept(&kings)).shown, 0.0);
            assert!((lr.use_or_keep(&now(&yours), &kept(&stones)).kept - 1.0).abs() < 1e-9);
        });
    }

    #[test]
    fn the_hanged_man_is_a_move_and_the_play_after_it_names_your_hands_places() {
        // A deck of Steel Kings with Baron (held Kings ×1.5) but for 2♣ and 3♦, both in hand: a
        // later hand rarely holds both, so The Hanged Man goes on them now, and the move after it
        // is named by its places in the hand you see, none of them a destroyed card's.
        let mut r = shop_run(&[("j_baron", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("KS:steel 2C KH:steel 3D KS:steel KH:steel KC:steel KC:steel").unwrap();
        r.draw_pile = Card::parse_list("KS:steel KH:steel KC:steel KD:steel").unwrap().repeat(4);
        r.consumables = vec![crate::save::ItemCard { key: "c_hanged_man".into(), name: "The Hanged Man".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 300.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_hanged_man").unwrap();
        let mut places = t.targets.as_ref().unwrap_or_else(|| panic!("no cards named: {}", t.note)).places.clone();
        places.sort();
        assert_eq!(places, vec![1, 3]);
        let bp = a.best_play.unwrap();
        assert!(bp.use_first.as_deref() == Some("The Hanged Man"), "{bp:?} {}", t.note);
        let names = crate::model::hand_labels(&r.hand);
        assert!(!bp.indices.is_empty() && bp.indices.iter().all(|i| ![1, 3].contains(i)), "{bp:?}");
        assert_eq!(bp.cards, bp.indices.iter().map(|&i| names[i].clone()).collect::<Vec<_>>());
    }

    #[test]
    fn a_consumable_isnt_put_on_the_cards_it_would_hurt() {
        // Spade jokers and The Star (cards become Diamonds) in a blind: of all its target sets,
        // the one chosen leaves the Spades alone (the race must not cut the good sets on a
        // few lucky rounds).
        let mut r = shop_run(&[("j_wrathful_joker", None, None), ("j_arrowhead", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KS QS JS 9S 7D 5H 3C").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_star".into(), name: "The Star".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 3000.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_star").unwrap();
        let targets = t.note.split(" on ").nth(1).unwrap_or("").split(" (").next().unwrap_or("");
        assert!(!targets.is_empty() && !targets.contains('♠'), "{}", t.note);
    }

    #[test]
    fn a_card_the_star_turns_from_a_club_is_freed_under_the_club() {
        // The Club debuffs A♣ K♣ Q♣; Greedy Joker (+3 Mult a scored Diamond) makes Diamonds worth
        // having, and The Star (up to 3 cards) turns cards into them, which the game frees from
        // the debuff (card.lua `Card:set_base` → blind.lua `Blind:debuff_card`). On the last hand,
        // 1300 needs a Flush with at least two of the clubs freed: A♦ K♦ 9♦ 7♦ 5♦ scores 77 × 19
        // = 1463, A♦ K♦ Q♦ 9♦ 7♦ 82 × 19 = 1558; with them still debuffed (no chips, no Mult)
        // at most 728, and a Flush of the low cards 63 × 19 = 1197. Fails if a changed card
        // keeps its debuff.
        let mut r = shop_run(&[("j_greedy_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AC:debuff KC:debuff QC:debuff 9D 7D 5H 4S 3S").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).map(|c| Card { debuff: c.suit == crate::model::Suit::Clubs, ..c }).collect();
        r.consumables = vec![crate::save::ItemCard { key: "c_star".into(), name: "The Star".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        (r.hands_left, r.discards_left) = (1, 0);
        r.blinds[2].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_club".into(), name: "The Club".into(), target: 1300.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let t = a.tarots.iter().find(|t| t.key == "c_star").unwrap();
        // the tarot's own odds this blind, on its places in your hand (`sim::effect_on`)
        assert!(t.p_win > 0.99, "{} {}", t.p_win, t.note);
        let bp = a.best_play.unwrap();
        assert!(bp.use_first.as_deref().is_some_and(|u| u.contains("The Star")) && bp.hand == "Flush" && bp.p_win.is_some_and(|p| p > 0.99), "{} {bp:?}", t.note);
    }

    #[test]
    fn a_better_target_in_the_pile_is_worth_drawing() {
        // Cryptid held, no Blue Seal card in hand, one in the draw pile: Best play lists it as
        // worth drawing (Cryptid's copies of it make planets), from the deck valuation alone.
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS KH QD 9C 7S 5H 4D 2C").unwrap();
        let seal = Card::parse_list("3S:blue").unwrap()[0];
        let mut pile: Vec<Card> = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit) && !(c.rank == seal.rank && c.suit == seal.suit)).collect();
        pile.push(seal);
        r.draw_pile = pile;
        r.consumables = vec![crate::save::ItemCard { key: "c_cryptid".into(), name: "Cryptid".into(), set: "Spectral".into(), cost: 4, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 1500.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let bp = analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap();
        assert!(bp.worth_drawing.iter().any(|(c, by, g)| c == &seal.label() && by == "Cryptid" && *g > 0.0), "{:?}", bp.worth_drawing);
    }

    #[test]
    fn a_hand_of_only_face_down_cards_still_has_a_best_play() {
        // The House's first hand, every card face down, with no discard left (Burglar): the
        // game allows a play, so Best play has one (it panicked with no move: BAVANG10, Ante
        // 4). Every play is tried, valued over what the cards could be (gap 25), and the one
        // shown names the hands it makes and its score range over those draws, never one
        // stand-in's score; noted as a heuristic. Fails if face-down cards give no move again.
        let make_in = |discards: i64, hand: &str| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(hand).unwrap();
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            r.hand.iter_mut().for_each(|c| c.face_down = true);
            r.hands_left = 4;
            r.discards_left = discards;
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_house".into(), name: "The House".into(), target: 600.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            r
        };
        let make = |discards: i64| make_in(discards, "AS KH QD 9C 7S 5H 4D 2C");
        let a = analyze(&make(0), GameData::bundled(), None, &quick());
        // the tip says it in a line; how it's worked out is in the heuristics
        assert!(a.heuristics.iter().any(|h| h.starts_with("Face-down cards") && h.contains("heuristic")), "{:?}", a.heuristics);
        let bp = a.best_play.unwrap();
        let all: Vec<&PlayOption> = bp.alternatives.iter().collect();
        assert_eq!(bp.action, "play", "{:?}", bp.cards);
        let (lo, hi) = bp.score_range.unwrap();
        assert!(bp.blind && !bp.hand.is_empty() && bp.score == lo && lo <= hi && hi > 0.0, "{:?} {} {:?}", bp.cards, bp.hand, bp.score_range);
        // each card named by its place and its order in the rank sort (gap 35)
        assert!(bp.cards.iter().all(|c| c.starts_with("face-down card, ") && c.ends_with("by the rank sort")), "{:?}", bp.cards);
        assert!(all.iter().all(|o| o.action == "play" && o.blind && o.score_range.is_some()), "{all:?}");
        assert!(bp.tip.as_deref().is_some_and(|t| t.starts_with(play::FACE_DOWN_TIP)), "{:?}", bp.tip);
        let r = make(0);
        let mut chosen: Vec<_> = bp.indices.iter().map(|&i| r.hand[i].order_key()).collect();
        chosen.sort();
        // the hand listed in another order (as sorted by suit): the same cards
        let r2 = make_in(0, "2C 5H 7S AS 4D KH 9C QD");
        let bp2 = analyze(&r2, GameData::bundled(), None, &quick()).best_play.unwrap();
        let mut played: Vec<_> = bp2.indices.iter().map(|&i| r2.hand[i].order_key()).collect();
        played.sort();
        assert_eq!(played, chosen);
        // with a discard left too; and the simulated round from such a hand isn't lost at its
        // first decision (the policy stopped there: `sim::decide_cards`)
        let a = analyze(&make(2), GameData::bundled(), None, &quick());
        assert!(a.best_play.is_some());
        assert!(a.rounds[0].p_win > 0.5, "{:?}", a.rounds[0]);
    }

    #[test]
    fn a_tarot_on_a_face_down_card_never_reads_what_it_really_is() {
        // The Wheel turned one card down: a 9♠ in one run, an 8♠ or a 9♥ in the others, the
        // rest in the draw pile instead. Each sits between the K♣ and the 7♦ in the rank sort
        // and between the A♠ and the 4♥ in the suit sort, so you can tell them apart by nothing
        // (gap 25 (b)): which cards Strength and Cryptid go on, what they, Sigil and Ouija (on
        // your whole hand) are worth this blind and by Ante 8, and Best play's moves come out
        // the same. Fails if a target race, this blind's odds or a deck left reads the face-down
        // card's real self (its rank, or its suit: Ouija keeps it).
        let make = |down: &str| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(&format!("AS KC {down} 4H 3D 2C 7D 5C")).unwrap();
            r.hand[2].face_down = true;
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            r.hands_left = 3;
            r.discards_left = 2;
            r.consumable_slots = 4;
            let held = |key: &str, name: &str, set: &str| crate::save::ItemCard { key: key.into(), name: name.into(), set: set.into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
            r.consumables = vec![held("c_strength", "Strength", "Tarot"), held("c_cryptid", "Cryptid", "Spectral"), held("c_sigil", "Sigil", "Spectral"), held("c_ouija", "Ouija", "Spectral")];
            // the boss in play (only a boss turns cards down)
            r.blinds[0].state = "Defeated".into();
            r.blinds[1].state = "Defeated".into();
            r.blinds[2].state = "Current".into();
            (r.blinds[2].key, r.blinds[2].name) = ("bl_wheel".into(), "The Wheel".into());
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_wheel".into(), name: "The Wheel".into(), target: 900.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            r
        };
        let a = analyze(&make("9S"), GameData::bundled(), None, &quick());
        let names = |r: &RunState| crate::model::hand_labels(&r.hand);
        for other in ["8S", "9H"] {
            // what you can see of the two hands is the same
            assert_eq!(names(&make("9S")), names(&make(other)));
            let b = analyze(&make(other), GameData::bundled(), None, &quick());
            // every tarot and spectral, held or not (the destroyers' random cards too)
            for x in &a.tarots {
                let y = b.tarots.iter().find(|t| t.key == x.key).unwrap();
                assert_eq!((&x.note, x.p_win, x.reach, x.long_mult), (&y.note, y.p_win, y.reach, y.long_mult), "{} against {other}", x.key);
            }
            for key in ["c_strength", "c_cryptid", "c_sigil", "c_ouija", "c_immolate"] {
                assert!(a.tarots.iter().any(|t| t.key == key && t.simulated), "{key}");
            }
            let (pa, pb) = (a.best_play.as_ref().unwrap(), b.best_play.unwrap());
            let moves = |p: &PlayOption| (p.action.clone(), p.cards.clone(), p.first_steps(), p.p_win);
            assert_eq!(pa.alternatives.iter().map(moves).collect::<Vec<_>>(), pb.alternatives.iter().map(moves).collect::<Vec<_>>(), "against {other}");
        }
        // Ouija: valued over its 13 ranks with its −1 hand size for the rest of the run
        let ouija = a.tarots.iter().find(|t| t.key == "c_ouija").unwrap();
        assert!(ouija.note.contains("averaged over the 13") && ouija.note.contains("−1 hand size"), "{}", ouija.note);
        // The Emperor held with only spectrals in a blind's quick pass (no tarot valued to
        // average): at least ×1.00, as a sale makes it (it read ×0.00)
        let mut e = make("9S");
        e.consumables.push(crate::save::ItemCard { key: "c_emperor".into(), name: "The Emperor".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null });
        e.consumables.retain(|c| c.key != "c_strength");
        e.consumable_slots = 4;
        let q = analyze(&e, GameData::bundled(), None, &Options { quick: true, ..quick() });
        assert!(q.tarots.iter().find(|t| t.key == "c_emperor").and_then(|t| t.long_mult).is_some_and(|l| l >= 1.0), "{:?}", q.tarots.iter().map(|t| (&t.key, t.long_mult)).collect::<Vec<_>>());
    }

    #[test]
    fn best_plays_fallback_picks_over_what_a_face_down_card_could_be() {
        // No blind in the save (nothing to simulate: Best play's fallback), a face-down card
        // between the Q♠ and the 6♠ in the suit sort and the Q♠ and the 8♥ in the rank sort: a
        // spade from 8 to Q, whether a 9♠ or a 10♠
        // (gap 25 (f)). The play is picked over draws of what it could be, the same for both, and
        // shows the hands it makes and its score's range over them, never one draw's.
        let make = |down: &str| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(&format!("AS QS {down} 6S 4S 3D 2C 8H")).unwrap();
            r.hand[2].face_down = true;
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            r.current_blind = None;
            r
        };
        let plays: Vec<PlayAdvice> = ["9S", "TS"].iter().map(|d| analyze(&make(d), GameData::bundled(), None, &quick()).best_play.unwrap()).collect();
        let shown = |p: &PlayAdvice| (p.cards.clone(), p.hand.clone(), p.score, p.score_range, p.blind);
        assert_eq!(shown(&plays[0]), shown(&plays[1]));
        let p = &plays[0];
        assert!(p.blind && p.hand.starts_with("Flush"), "{:?}", shown(p));
        let (lo, hi) = p.score_range.unwrap();
        assert!(lo < hi && p.score == lo, "{:?}", shown(p));
        assert!(p.tip.as_deref().is_some_and(|t| t.contains("average score")), "{:?}", p.tip);
    }

    #[test]
    fn best_plays_fallback_scores_a_face_up_play_over_the_face_down_card_it_holds() {
        // Best play's fallback again, with Baron (×1.5 Mult for each King held) and a face-down
        // card between the A♦ and the 9♣ in the rank sort and the A♠ and the A♥ in the suit sort
        // (the hand sits in neither): a spade from 9 to K, so it may be a King. Four Aces leave
        // it held, so the score it shows is over what it could be, a range, never one draw's.
        let mut r = shop_run(&[("j_baron", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS AH AD AC KS 9D 9C 3H").unwrap();
        r.hand[4].face_down = true;
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.current_blind = None;
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let p = a.best_play.unwrap();
        assert!(!p.blind && p.hand == "Four of a Kind", "{:?}", (&p.cards, &p.hand, p.blind));
        let (lo, hi) = p.score_range.expect("a range over the draws");
        assert!(lo < hi && p.score == lo, "{:?}", p.score_range);
        // the analysis' heuristics say which path ran: no round was simulated
        assert!(a.heuristics.iter().any(|h| h.contains("no round was simulated")) && !a.heuristics.iter().any(|h| h.contains("drawn anew in each simulated round")));
    }

    #[test]
    fn best_plays_fallback_never_throws_high_cards_as_kickers_on_a_tie() {
        // Best play's fallback with a plain Joker: a Pair of 5s scores the same with A K Q
        // played along (they don't score), and the face-down card (below the 5♦ in the rank
        // sort: a 2, 3 or 4) pairs nothing. On that exact tie the fewest cards are played.
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AC KH QD 9C 7H 5S 5D 2D").unwrap();
        r.hand[7].face_down = true;
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.current_blind = None;
        let p = analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap();
        assert!(p.hand == "Pair" && p.cards.len() == 2 && !p.blind, "{:?}", (&p.cards, &p.hand));
    }

    #[test]
    fn a_round_you_cant_win_still_gets_your_best_hand() {
        // Last hand, no discards, a target far out of reach: every move loses, so the value
        // can't separate them, and the best you can do is score the most (points toward the
        // target decide). AAA KK is a Full House; nothing in this hand scores more.
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.screen = crate::save::Screen::SelectingHand;
        r.shop = None;
        r.hand = Card::parse_list("AS AH AD KS KH 2C 3D 4H").unwrap();
        r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
        r.hands_left = 1;
        r.discards_left = 0;
        r.blinds[0].state = "Current".into();
        r.current_blind = Some(crate::save::CurrentBlind {
            key: "bl_small".into(), name: "Small Blind".into(), target: 1e9, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
        });
        let bp = analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap();
        assert_eq!((bp.action.as_str(), bp.hand.as_str()), ("play", "Full House"), "{:?}", bp.cards);
    }

    #[test]
    fn the_advice_doesnt_depend_on_how_cards_are_ordered() {
        // The same blind with the hand, draw pile and discards in another order, and a
        // face-down card: everything but the positions in your hand must come out the same.
        let make = |hand: &str, reversed: bool| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(hand).unwrap();
            for c in r.hand.iter_mut().filter(|c| c.label() == "5♥") {
                c.face_down = true;
            }
            let mut pile: Vec<Card> = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).collect();
            let mut discards = pile.split_off(pile.len() - 5);
            if reversed {
                pile.reverse();
                discards.reverse();
            }
            r.draw_pile = pile;
            r.discard_pile = discards;
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_small".into(), name: "Small Blind".into(), target: 1500.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            let mut a = serde_json::to_value(analyze(&r, GameData::bundled(), None, &quick())).unwrap();
            fn strip(v: &mut serde_json::Value) {
                match v {
                    serde_json::Value::Object(m) => {
                        for k in ["indices", "elapsed_ms", "steps_ms", "save_age_secs", "live"] {
                            m.remove(k);
                        }
                        m.values_mut().for_each(strip);
                    }
                    serde_json::Value::Array(xs) => xs.iter_mut().for_each(strip),
                    _ => {}
                }
            }
            strip(&mut a);
            // a face-down card's name says its place (`model::hand_labels`): a position too
            fn unplace(v: &mut serde_json::Value) {
                match v {
                    serde_json::Value::String(s) if s.starts_with("face-down card, ") => {
                        *s = s.split_once(": ").map_or(s.clone(), |(_, what)| format!("face-down card: {what}"));
                    }
                    serde_json::Value::Object(m) => m.values_mut().for_each(unplace),
                    serde_json::Value::Array(xs) => xs.iter_mut().for_each(unplace),
                    _ => {}
                }
            }
            unplace(&mut a);
            a
        };
        assert!(make("AH 9H 5H KS 7S 3D QC 2C", false) == make("2C QC 3D 7S KS 5H 9H AH", true), "the advice changed with the order of the cards");
    }

    #[test]
    fn the_advice_doesnt_read_a_stone_cards_front() {
        // A Stone card in hand, draw pile and discards with The Magician held, the Stones' real
        // fronts (which the game never shows) two different sets: the whole answer is the same, and
        // says none of them. Fails if any text or value reads a Stone's front (gap 24).
        let make = |fronts: [&str; 3]| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            let stone = |f: &str| Card::parse(&format!("{f}:stone")).unwrap();
            r.hand = Card::parse_list("AH 9H 5H KS 7S 3D QC").unwrap();
            r.hand.push(stone(fronts[0]));
            let mut pile: Vec<Card> = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.iter().any(|h| h.rank == c.rank && h.suit == c.suit)).filter(|c| !["2♣", "2♦", "K♥", "8♣", "9♦"].contains(&c.label().as_str())).collect();
            r.discard_pile = pile.split_off(pile.len() - 5);
            pile.push(stone(fronts[1]));
            r.draw_pile = pile;
            r.discard_pile.push(stone(fronts[2]));
            r.consumables = vec![crate::save::ItemCard { key: "c_magician".into(), name: "The Magician".into(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }];
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_small".into(), name: "Small Blind".into(), target: 1500.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            let mut a = serde_json::to_value(analyze(&r, GameData::bundled(), None, &quick())).unwrap();
            for k in ["elapsed_ms", "steps_ms", "save_age_secs"] {
                a.as_object_mut().unwrap().remove(k);
            }
            a
        };
        let (a, b) = (make(["2C", "2D", "KH"]), make(["KH", "8C", "9D"]));
        assert!(a == b, "the advice changed with what a Stone card hides");
        let text = a.to_string();
        assert!(text.contains("Stone") && ["2♣", "2♦"].iter().all(|f| !text.contains(f)), "a Stone card named by its front");
    }

    #[test]
    fn the_suggested_play_doesnt_depend_on_how_the_hand_is_sorted() {
        let in_blind = |hand: &str| {
            let mut r = shop_run(&[("j_joker", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(hand).unwrap();
            let pile: Vec<Card> = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.contains(c)).collect();
            r.draw_pile = pile;
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_small".into(), name: "Small Blind".into(), target: 800.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            let a = analyze(&r, GameData::bundled(), None, &quick());
            let bp = a.best_play.unwrap();
            let mut cards = bp.cards.clone();
            cards.sort();
            // the positions point at the same cards in this ordering
            for (i, c) in bp.indices.iter().zip(&bp.cards) {
                assert_eq!(&r.hand[*i].label(), c);
            }
            (bp.action, cards)
        };
        let by_suit = in_blind("AH 9H 5H KS 7S 3D QC 2C");
        let by_rank = in_blind("AH KS QC 9H 7S 5H 3D 2C");
        assert_eq!(by_suit, by_rank);
    }

    #[test]
    fn best_play_says_how_to_arrange_the_cards_kept() {
        // Shoot the Moon (+13 a held Queen) and Baron (×1.5 a held King): the Queens are held
        // left of the Kings, as a player drags them, whichever way the hand is sorted
        let in_blind = |hand: &str| {
            let mut r = shop_run(&[("j_shoot_the_moon", None, None), ("j_baron", None, None)], &[]);
            r.screen = crate::save::Screen::SelectingHand;
            r.shop = None;
            r.hand = Card::parse_list(hand).unwrap();
            r.draw_pile = crate::bench::standard_deck().into_iter().filter(|c| !r.hand.contains(c)).collect();
            r.blinds[0].state = "Current".into();
            r.current_blind = Some(crate::save::CurrentBlind {
                key: "bl_small".into(), name: "Small Blind".into(), target: 800.0, scored: 0.0, disabled: false, hands_seen: vec![], only_hand: None,
            });
            analyze(&r, GameData::bundled(), None, &quick()).best_play.unwrap()
        };
        let kings_first = in_blind("KS KH KD QS QH QD 7C 2C");
        // among the cards kept, every Queen left of every King
        let kept: String = kings_first.arrange.iter().skip(kings_first.cards.len()).map(|c| &c[..1]).filter(|c| *c == "K" || *c == "Q").collect();
        assert!(kept.contains('Q') && kept.contains('K') && !kept.contains("KQ"), "{:?} then {:?}", kings_first.cards, kings_first.arrange);
        // the positions point at the same cards
        let hand = Card::parse_list("KS KH KD QS QH QD 7C 2C").unwrap();
        assert_eq!(kings_first.arrange_indices.iter().map(|&i| hand[i].label()).collect::<Vec<_>>(), kings_first.arrange);
        // already sitting that way: nothing to arrange, and the same play and score
        let queens_first = in_blind("QS QH QD KS KH KD 7C 2C");
        assert!(queens_first.arrange.is_empty(), "{:?}", queens_first.arrange);
        assert_eq!((kings_first.score, &kings_first.cards), (queens_first.score, &queens_first.cards));
    }

    #[test]
    fn order_tips_spot_plays_where_order_matters() {
        let item = |k: &str| crate::save::ItemCard { key: k.into(), name: GameData::bundled().name(k).to_string(), set: "Tarot".into(), cost: 3, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
        let mut r = shop_run(&[("j_joker", None, None)], &["j_joker"]);
        r.joker_slots = 5;
        r.dollars = 6.0;
        r.consumables = vec![item("c_immolate"), item("c_hermit"), item("c_temperance")];
        r.shop.as_mut().unwrap().jokers[0].cost = 1;
        r.shop.as_mut().unwrap().jokers[0].sell_value = 1;
        let tips = order_tips(&r, GameData::bundled(), &[]);
        assert!(tips.iter().any(|t| t.contains("Immolate before The Hermit") && t.contains("+$14")), "{tips:?}");
        assert!(tips.iter().any(|t| t.contains("before using Temperance") && t.contains("+$1")), "{tips:?}");
        // nothing to say when nothing applies
        let plain = shop_run(&[("j_joker", None, None)], &[]);
        assert!(order_tips(&plain, GameData::bundled(), &[]).is_empty());
    }

    #[test]
    fn temperance_tip_only_for_a_buy_the_game_takes() {
        // button_callbacks.lua `G.FUNCS.check_for_buy_space`: a joker needs a free slot, a
        // Negative one brings its own; Temperance pays at most its cap (card.lua
        // `Card:use_consumeable`)
        let data = GameData::bundled();
        let item = |k: &str, cost: i64| crate::save::ItemCard { key: k.into(), name: data.name(k).to_string(), set: "Tarot".into(), cost, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null };
        let tipped = |r: &RunState| order_tips(r, data, &[]).iter().any(|t| t.contains("before using Temperance"));
        let mut r = shop_run(&[("j_joker", None, None)], &["j_joker"]);
        r.dollars = 6.0;
        r.consumables = vec![item("c_temperance", 3)];
        r.shop.as_mut().unwrap().jokers[0].cost = 1;
        r.shop.as_mut().unwrap().jokers[0].sell_value = 1;
        // a free slot: tipped
        r.joker_slots = 5;
        assert!(tipped(&r));
        // the row full: the game refuses the buy, no tip
        r.joker_slots = r.jokers.len() as i64;
        assert!(!tipped(&r));
        // a Negative joker on offer brings its own slot
        r.shop.as_mut().unwrap().jokers[0].edition = Some(Edition::Negative);
        assert!(tipped(&r));
        r.shop.as_mut().unwrap().jokers[0].edition = None;
        r.joker_slots = 5;
        // your jokers' sell values already at the cap: its pay doesn't grow, the buy loses
        let cap = match value::Pays::of(data, &r, "c_temperance") {
            Some(value::Pays::SellValues { cap, .. }) => cap,
            other => panic!("{other:?}"),
        };
        r.jokers[0].sell_value = cap as i64;
        assert!(!tipped(&r));
        r.jokers[0].sell_value = 1;
        // Temperance still in the shop: the money must cover it and the joker
        r.consumables.clear();
        r.shop.as_mut().unwrap().other_cards = vec![item("c_temperance", 6)];
        assert!(!tipped(&r), "$6 buys Temperance or the joker, not both");
        r.dollars = 7.0;
        assert!(tipped(&r));
        // an eternal joker doesn't sell back
        r.shop.as_mut().unwrap().jokers[0].eternal = true;
        assert!(!tipped(&r));
        r.shop.as_mut().unwrap().jokers[0].eternal = false;
        // a pack open: no shop buy until it closes
        r.open_pack = vec![item("c_fool", 0)];
        assert!(!tipped(&r));
    }

    #[test]
    fn card_sharps_share_counts_the_rounds_later_hands() {
        // card.lua: Card Sharp pays ×3 on a hand type already played this round, never on a
        // round's first hand; its share of the typical hand counts the round's later hands
        let r = shop_run(&[("j_joker", None, None), ("j_card_sharp", None, None)], &[]);
        let a = analyze(&r, GameData::bundled(), None, &quick());
        let sharp = a.jokers.iter().find(|j| j.key == "j_card_sharp").expect("owned");
        assert!(sharp.score_share > 0.1, "{}", sharp.score_share);
    }

    #[test]
    fn a_face_down_deck_still_scores() {
        // The save marks the whole draw pile face down (it's a deck): that mustn't stop plays
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        for c in &mut r.draw_pile {
            c.face_down = true;
        }
        let a = analyze(&r, GameData::bundled(), None, &quick());
        assert!(a.typical_hand.mean > 0.0 && a.jokers[0].score_share > 0.0, "{:?}", a.typical_hand);
    }

    #[test]
    fn interest_matches_the_game() {
        assert_eq!(interest(4.0, 1, 25), 0);
        assert_eq!(interest(13.0, 1, 25), 2);
        assert_eq!(interest(80.0, 1, 25), 5); // capped at $25 held
        assert_eq!(interest(80.0, 1, 50), 10); // Seed Money
    }

    #[test]
    fn a_shop_option_changes_the_row_as_the_game_does() {
        // (the money's walk starts from what each option does to your row: `BoardChange`, set
        // where the option is made, not read from its kind)
        let data = GameData::bundled();
        // one free slot of three: Judgement creates a joker in it, Antimatter adds one
        let mut r = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None)], &[]);
        r.joker_slots = 3;
        let jud = BoardChange::consumable(&r, &Board::from_run(&r, data), data, "c_judgement", None);
        assert_eq!((jud.slots, jud.removed.len(), jud.rent), (-1, 0, 0.0));
        assert!(jud.added.is_some_and(|a| a.sells > 0.0 && a.rent == 0.0), "{jud:?}");
        let mut after = r.clone();
        assert!(crate::plan::apply_voucher(&mut after, "v_antimatter", data));
        assert_eq!(BoardChange::voucher(&r, &after, None).slots, 1);
        // the row full: Judgement can't be used, and changes nothing
        r.joker_slots = 2;
        assert_eq!(BoardChange::consumable(&r, &Board::from_run(&r, data), data, "c_judgement", None), BoardChange::default());
        // Hex keeps one of two at random and destroys the other: one slot freed on average, and
        // the one kept a joker a find may take the place of, at their mean sale (which one isn't
        // known)
        let kept = Some(AddedJoker { sells: 2.0, rent: 0.0, money: 0.0, interest: 0.0, copied: false });
        let hex = BoardChange::consumable(&r, &Board::from_run(&r, data), data, "c_hex", None);
        assert_eq!((hex.slots, hex.removed.clone(), hex.added), (1, vec![0, 1], kept));
        // (so the walk starts with one slot free and the one kept to sell, as the game leaves it)
        let own = |ratio: f64, rent: f64| Owned { ratio, sells: 2.0, rent, money: 0.0, interest: 0.0 };
        let yours = [(0, own(1.5, 0.0)), (1, own(1.2, 0.0))];
        assert_eq!(hex.owned(&yours, 1.0), vec![own(1.5 * 1.2, 0.0)]);
        // Ankh needs a free slot for the copy
        assert_eq!(BoardChange::consumable(&r, &Board::from_run(&r, data), data, "c_ankh", None), BoardChange::default());
        // an Eternal joker isn't destroyed: the other is destroyed half the time (a slot free) and
        // kept the other half (one to sell), so one place either way, counted as the one to sell
        // at half its sale
        r.jokers[1].eternal = true;
        let hex = BoardChange::consumable(&r, &Board::from_run(&r, data), data, "c_hex", None);
        assert_eq!((hex.slots, hex.removed, hex.added), (0, vec![0], Some(AddedJoker { sells: 1.0, rent: 0.0, money: 0.0, interest: 0.0, copied: false })));
        // the only joker Hex can pick is kept (the rest Eternal): no slot freed, and it stays one
        // a find may take the place of, so a full row reads as full
        let mut one = r.clone();
        one.jokers[1].edition = Some(Edition::Foil);
        let hex = BoardChange::consumable(&one, &Board::from_run(&one, data), data, "c_hex", None);
        assert_eq!((hex.slots, hex.removed.clone(), hex.added), (0, vec![0], kept));
        assert_eq!(hex.owned(&yours[..1], 1.0).len(), 1);
        // Ankh on one joker with a slot free: the copy takes it and pays the rental's rent; the
        // original stays one a find may take the place of
        let mut solo = shop_run(&[("j_joker", None, None)], &[]);
        solo.joker_slots = 3;
        solo.jokers[0].rental = true;
        let ankh = BoardChange::consumable(&solo, &Board::from_run(&solo, data), data, "c_ankh", None);
        let rental = Some(AddedJoker { sells: 2.0, rent: value::RENT_PER_ROUND, money: 0.0, interest: 0.0, copied: true });
        assert_eq!((ankh.slots, ankh.removed.clone(), ankh.added, ankh.rent), (-1, vec![0], rental, value::RENT_PER_ROUND));
        // (what it adds is read with its copy still on the row: on a board that holds it twice,
        // one of the two adds about nothing)
        assert_eq!(ankh.owned(&[(0, own(1.5, value::RENT_PER_ROUND))], 1.0), vec![own(1.0, value::RENT_PER_ROUND)]);
        // Hex on two plain jokers and a Negative (its own slot, counted in the row's): the
        // Negative (not one it can pick) is destroyed and frees no slot, each plain one half the
        // time, one slot
        let mut neg = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None), ("j_joker", None, None)], &[]);
        neg.jokers[2].edition = Some(Edition::Negative);
        neg.joker_slots = 3;
        let hex = BoardChange::consumable(&neg, &Board::from_run(&neg, data), data, "c_hex", None);
        assert_eq!((hex.slots, hex.removed, hex.added), (1, vec![0, 1, 2], kept));
        // Hex on To the Moon and Joker: To the Moon destroyed half the time, its +1 to the interest
        // rate with it; Ankh copying one of the two: the copy's +1 half the time, none destroyed
        // of those it copies. Fails if Ankh's or Hex's row leaves the rate as yours
        let mut moon = shop_run(&[("j_to_the_moon", None, None), ("j_joker", None, None)], &[]);
        moon.joker_slots = 3;
        let hex = BoardChange::consumable(&moon, &Board::from_run(&moon, data), data, "c_hex", None);
        assert_eq!(hex.interest, -0.5, "{hex:?}");
        assert_eq!(hex.added.map(|a| a.interest), Some(0.5));
        let ankh = BoardChange::consumable(&moon, &Board::from_run(&moon, data), data, "c_ankh", None);
        assert_eq!(ankh.interest, 0.5 - 0.5, "{ankh:?}");
        // (the one Ankh keeps, to sell later, is To the Moon half the time: its rate goes with
        // that sale. Fails if the kept one's rate is left out)
        assert_eq!(ankh.added.map(|a| a.interest), Some(0.5), "{ankh:?}");
        // The finds' cache tells two options apart by every field of what they do to the row:
        // To the Moon bought against a joker at its price that pays nothing else. Fails if the
        // key leaves out the rate, of the row or of the joker put on it
        let plain = BoardChange { added: Some(AddedJoker { sells: 2.0, rent: 0.0, money: 0.0, interest: 0.0, copied: false }), slots: -1, ..BoardChange::default() };
        let moon_bought = BoardChange { interest: 1.0, added: plain.added.map(|a| AddedJoker { interest: 1.0, ..a }), ..plain.clone() };
        assert_ne!(plain.key(), moon_bought.key());
        assert_ne!(plain.key(), BoardChange { interest: 1.0, ..plain.clone() }.key());
        assert_ne!(plain.key(), BoardChange { added: moon_bought.added, ..plain.clone() }.key());
        assert_eq!(plain.key(), plain.clone().key());
        // The Fool used after Judgement makes a joker as Judgement does
        let mut fool = solo.clone();
        fool.last_tarot_planet = Some("c_judgement".into());
        assert_eq!(BoardChange::consumable(&fool, &Board::from_run(&fool, data), data, "c_fool", None), BoardChange::consumable(&solo, &Board::from_run(&solo, data), data, "c_judgement", None));
        // a sale frees its slot and stops its rent
        r.jokers[0].rental = true;
        let sale = BoardChange::sale(&r, &Board::from_run(&r, data), 0, None);
        assert_eq!((sale.slots, sale.removed, sale.rent), (1, vec![0], -value::RENT_PER_ROUND));
        // Full-row Judgement selling an eligible rental joker: removes it, stops its rent, puts
        // the created joker in its slot (0 net slots), and refuses eternal/Negative sales.
        let mut full_row = shop_run(&[("j_joker", None, None), ("j_greedy_joker", None, None)], &[]);
        full_row.joker_slots = 2;
        full_row.jokers[0].rental = true;
        full_row.jokers[1].eternal = true;
        let sold_jud = BoardChange::consumable_selling(&full_row, &Board::from_run(&full_row, data), data, "c_judgement", Some(0), None);
        assert_eq!((sold_jud.slots, sold_jud.removed.clone(), sold_jud.rent), (0, vec![0], -value::RENT_PER_ROUND));
        assert!(sold_jud.added.is_some_and(|a| a.sells > 0.0 && a.rent == 0.0), "{sold_jud:?}");
        assert_eq!(BoardChange::consumable_selling(&full_row, &Board::from_run(&full_row, data), data, "c_judgement", Some(1), None), BoardChange::default());
        full_row.jokers[0].edition = Some(Edition::Negative);
        assert_eq!(BoardChange::consumable_selling(&full_row, &Board::from_run(&full_row, data), data, "c_judgement", Some(0), None), BoardChange::default());
    }

    fn test_item(data: &GameData, k: &str, cost: i64) -> crate::save::ItemCard {
        crate::save::ItemCard { key: k.into(), name: data.name(k).to_string(), set: "Tarot".into(), cost, edition: None, card: None, rental: false, eternal: false, perishable: None, ability: serde_json::Value::Null }
    }

    #[test]
    fn full_row_judgement_names_its_committed_sale_and_maps_save_index() {
        let data = GameData::bundled();
        // Full row with a perished duplicate joker at index 1 AND a ×Mult joker placed left of a
        // +Mult joker so `order_search` reorders the row: `sell_index`, `sell_key` and the note's
        // `(place N)` must all agree on the save's index 1 (place 2).
        let mut r = shop_run(&[("j_duo", None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
        r.joker_slots = 3;
        r.dollars = 10.0;
        r.jokers[1].perishable = Some(0);
        r.jokers[1].debuff = true;
        r.jokers[1].sell_value = 2;
        r.shop.as_mut().unwrap().other_cards = vec![test_item(data, "c_judgement", 3)];
        r.consumables = vec![test_item(data, "c_judgement", 0)];
        let a = analyze(&r, data, None, &quick());
        for label in ["Judgement", "Judgement (you have it)"] {
            let o = a.options.iter().find(|o| o.label == label).unwrap_or_else(|| panic!("missing {label}"));
            assert_eq!(o.sell_index, Some(1), "{label}: {o:?}");
            assert_eq!(o.sell_key.as_deref(), Some("j_joker"), "{label}: {o:?}");
            assert!(o.note.contains("sell Joker (place 2) first (perished: debuffed for good)"), "{label}: {}", o.note);
            let expected_after = if label == "Judgement" { 9.0 } else { 12.0 };
            assert!((o.money_after - expected_after).abs() < 1e-6, "{label}: money_after={} expected {expected_after}", o.money_after);
        }
        // Free slot: no sale named, and `c_soul` still gets Legendary long_mult (> 1.0).
        let mut free = r.clone();
        free.joker_slots = 4;
        free.consumables = vec![test_spectral(data, "c_soul", 0)];
        let a_free = analyze(&free, data, None, &quick());
        let o_free = a_free.options.iter().find(|o| o.label == "Judgement").expect("Judgement option");
        assert_eq!((o_free.sell_index, o_free.sell_key.as_deref()), (None, None));
        assert_eq!(o_free.note, "creates a random joker");
        let soul_free = a_free.tarots.iter().find(|t| t.key == "c_soul").expect("free-slot Soul");
        assert!(soul_free.long_mult.is_some_and(|l| l > 1.05), "free-slot Soul should project Legendaries, got {:?}", soul_free.long_mult);
    }

    #[test]
    fn full_row_all_eternal_judgement_never_beats_leave() {
        let data = GameData::bundled();
        let mut et = shop_run(&[("j_duo", None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
        et.joker_slots = 3;
        et.dollars = 10.0;
        for j in &mut et.jokers {
            j.eternal = true;
        }
        et.shop.as_mut().unwrap().other_cards = vec![test_item(data, "c_judgement", 3)];
        let a_et = analyze(&et, data, None, &quick());
        let o_et = a_et.options.iter().find(|o| o.label == "Judgement").expect("Judgement option");
        assert_eq!((o_et.sell_index, o_et.sell_key.as_deref()), (None, None));
        assert!(o_et.note.contains("no sale frees one"), "{}", o_et.note);
        assert_ne!(o_et.beats_keep, Some(true), "unusable Judgement must not beat leave: {o_et:?}");

        et.shop.as_mut().unwrap().other_cards.clear();
        et.consumables = vec![test_item(data, "c_judgement", 0)];
        let a_et_held = analyze(&et, data, None, &quick());
        let o_et_held = a_et_held.options.iter().find(|o| o.label == "Judgement (you have it)").expect("held Judgement");
        assert_eq!((o_et_held.sell_index, o_et_held.sell_key.as_deref()), (None, None));
        assert_ne!(o_et_held.beats_keep, Some(true), "unusable held Judgement must not beat leave: {o_et_held:?}");
    }

    #[test]
    fn full_row_pack_creators_wraith_wipe_and_mixed_perishable() {
        let data = GameData::bundled();
        let mut pack = shop_run(&[("j_duo", None, None), ("j_joker", None, None), ("j_joker", None, None)], &[]);
        pack.joker_slots = 3;
        pack.dollars = 10.0;
        pack.jokers[1].perishable = Some(0);
        pack.jokers[1].debuff = true;
        pack.jokers[1].sell_value = 2;
        pack.screen = crate::save::Screen::TarotPack;
        pack.last_tarot_planet = Some("c_judgement".into());
        pack.open_pack = vec![
            test_item(data, "c_judgement", 0),
            crate::save::ItemCard { set: "Spectral".into(), ..test_item(data, "c_wraith", 0) },
            crate::save::ItemCard { set: "Spectral".into(), ..test_item(data, "c_soul", 0) },
            test_item(data, "c_fool", 0),
        ];
        let a_pack = analyze(&pack, data, None, &quick());
        for label in ["pick Judgement", "pick Wraith", "pick The Soul"] {
            let o = a_pack.options.iter().find(|o| o.label == label).unwrap_or_else(|| panic!("missing {label}"));
            assert_eq!(o.sell_index, Some(1), "{label}: {o:?}");
            assert_eq!(o.sell_key.as_deref(), Some("j_joker"), "{label}: {o:?}");
            assert!(o.note.contains("sell Joker (place 2) first (perished: debuffed for good)"), "{label}: {}", o.note);
            if label == "pick Wraith" {
                assert!((o.money_after - 0.0).abs() < 1e-6, "Wraith wipes cash after sale: {}", o.money_after);
                assert!(o.note.contains("($12, the sale's included)"), "Wraith note should include wiped sale ($10 + $2): {}", o.note);
            } else {
                assert!((o.money_after - 12.0).abs() < 1e-6, "{label}: money_after={}", o.money_after);
            }
        }
        let o_fool = a_pack.options.iter().find(|o| o.label == "pick The Fool").expect("pick The Fool");
        assert_eq!((o_fool.sell_index, o_fool.sell_key.as_deref()), (None, None), "Fool creates Judgement first, does not sell immediately");
        assert!(o_fool.note.contains("to use it, sell Joker (place 2) first (perished: debuffed for good)"), "{}", o_fool.note);

        // Full-row Wraith with a high-sell-value perished joker wipes that $30 sale too, so relative
        // to keeping/selling it normally (`l0`), Wraith must be strictly worse than on a $2 joker.
        let mut rich_sell = pack.clone();
        rich_sell.jokers[1].sell_value = 30;
        let a_low = a_pack.tarots.iter().find(|t| t.key == "c_wraith").unwrap().long_mult.unwrap();
        let a_high = analyze(&rich_sell, data, None, &quick()).tarots.iter().find(|t| t.key == "c_wraith").unwrap().long_mult.unwrap();
        assert!(a_high < a_low - 0.05, "Wraith wipes $30 sale proceeds, so must drop vs $2 ($2 -> {a_low}, $30 -> {a_high})");

        // `!lr.full` full row selling a LASTING joker (other joker is perishable so lr.full == false).
        let mut mix = shop_run(&[("j_duo", None, None), ("j_duo", None, None), ("j_joker", None, None)], &[]);
        mix.joker_slots = 3;
        mix.dollars = 10.0;
        mix.jokers[0].eternal = true;
        mix.jokers[1].perishable = Some(2);
        mix.shop.as_mut().unwrap().other_cards = vec![test_item(data, "c_judgement", 3)];
        let a_mix = analyze(&mix, data, None, &quick());
        let o_mix = a_mix.options.iter().find(|o| o.label == "Judgement").expect("Judgement");
        assert_eq!((o_mix.sell_index, o_mix.sell_key.as_deref()), (Some(2), Some("j_joker")));
        assert!(o_mix.note.contains("sell Joker first"), "{}", o_mix.note);
    }

    fn test_spectral(data: &GameData, k: &str, cost: i64) -> crate::save::ItemCard {
        crate::save::ItemCard { set: "Spectral".into(), ..test_item(data, k, cost) }
    }

    fn option<'a>(a: &'a Analysis, label: &str) -> &'a ShopOption {
        a.options.iter().find(|o| o.label == label).unwrap_or_else(|| panic!("no {label}: {:?}", a.options.iter().map(|o| &o.label).collect::<Vec<_>>()))
    }

    #[test]
    fn a_spectral_pack_is_drawn_from_the_pool_the_game_draws_it_from() {
        // common_events.lua `get_current_pool` leaves The Soul and Black Hole out. The Soul's own
        // value (a Legendary) stays, where it's on offer
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_blueprint", None, None), ("j_joker", None, None)], &[]);
        r.joker_slots = 5;
        r.shop.as_mut().unwrap().boosters = vec![crate::save::ItemCard { set: "Booster".into(), ..test_item(data, "p_spectral_normal_1", 0) }];
        // nothing to dig for where they're not on offer
        assert!(!analyze(&r, data, None, &quick()).tarots.iter().any(|t| ["c_soul", "c_black_hole"].contains(&t.key.as_str())));
        r.consumables = vec![test_spectral(data, "c_soul", 0), test_spectral(data, "c_black_hole", 0)];
        let a = analyze(&r, data, None, &quick());
        let long = |k: &str| a.tarots.iter().find(|t| t.key == k).unwrap().long_mult.unwrap();
        let drawn: Vec<f64> = a.tarots.iter().filter(|t| t.spectral && !["c_soul", "c_black_hole"].contains(&t.key.as_str())).map(|t| t.long_mult.unwrap()).collect();
        assert_eq!(drawn.len(), 16);
        let pack = a.options.iter().find(|o| o.kind == "pack").expect("the Spectral pack");
        let want = pack_value(&drawn, 2, None, 1.0);
        assert!((pack.long_mult.unwrap() - want).abs() < 1e-9, "{:?} against {want}", pack.long_mult);
        let with_soul: Vec<f64> = drawn.iter().copied().chain([long("c_soul"), long("c_black_hole")]).collect();
        assert!(pack_value(&with_soul, 2, None, 1.0) > want + 0.01, "The Soul ×{:.2} would show", long("c_soul"));
        // its chance this ante and its strength at the next, of the same cards
        let of = |f: &dyn Fn(&TarotValue) -> f64| best_of_subsets(&a.tarots.iter().filter(|t| t.in_pack_pool(data, true)).map(f).collect::<Vec<_>>(), 2).0;
        let now = a.rounds[a.options_round].p_win;
        assert!((pack.p_win - of(&|t| t.p_win.max(now))).abs() < 1e-9, "{} against {}", pack.p_win, of(&|t| t.p_win.max(now)));
        assert!((pack.next_strength.unwrap() - of(&|t| (t.reach / t.reach_now).max(1.0))).abs() < 1e-9, "{:?}", pack.next_strength);
        // an Ethereal Tag's pack, and the copies a Double Tag makes of it (`take`)
        r.screen = crate::save::Screen::BlindSelect;
        r.shop = None;
        r.blinds[0].state = "Select".into();
        r.blinds[0].skip_tag = Some("tag_ethereal".into());
        r.tags = vec!["tag_double".into()];
        let a = analyze(&r, data, None, &quick());
        let drawn: Vec<f64> = a.tarots.iter().filter(|t| t.in_pack_pool(data, true)).map(|t| t.long_mult.unwrap()).collect();
        let s = a.blinds[0].skip.as_ref().expect("skip or play");
        assert!((s.skip_long - pack_value(&drawn, 2, None, 1.0).powi(2)).abs() < 1e-6, "{} against {}", s.skip_long, pack_value(&drawn, 2, None, 1.0).powi(2));
    }

    #[test]
    fn hex_and_ankh_pay_nothing_for_the_jokers_they_destroy() {
        // card.lua `Card:use_consumeable` dissolves them; only a joker sold pays
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_arrowhead", None, None)], &[]);
        r.dollars = 14.0;
        r.screen = crate::save::Screen::SpectralPack;
        r.open_pack = vec![test_spectral(data, "c_hex", 0), test_spectral(data, "c_ankh", 0), test_spectral(data, "c_soul", 0)];
        // one joker they'd destroy, a slot free and the row full
        for slots in [5, 1] {
            r.joker_slots = slots;
            let a = analyze(&r, data, None, &quick());
            for label in ["pick Hex", "pick Ankh"] {
                assert_eq!(option(&a, label).money_after, 14.0, "{label}, {slots} slots");
                assert_eq!(option(&a, label).sell_index, None);
            }
            assert_eq!(option(&a, "pick The Soul").money_after, if slots == 1 { 16.0 } else { 14.0 });
            assert_eq!(a.heuristics.contains(&ROW_SALE_NOTE), slots == 1, "the sale is named as a heuristic only on a full row");
        }
    }

    #[test]
    fn wraith_leaves_no_money_and_no_debt() {
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_duo", None, None), ("j_joker", None, None)], &[]);
        r.shop.as_mut().unwrap().other_cards = vec![test_spectral(data, "c_wraith", 4)];
        r.consumables = vec![test_spectral(data, "c_wraith", 0)];
        // (money, slots, the note bought, held: the price paid first, the $2 sale on a full row)
        for (dollars, slots, bought, held) in [(10.0, 5, "all your money ($6)", "all your money ($10)"), (10.0, 2, "all your money ($8, the sale's included)", "all your money ($12, the sale's included)"), (-10.0, 5, "clears your debt ($14)", "clears your debt ($10)"), (-10.0, 2, "clears your debt ($12 after the sale)", "clears your debt ($8 after the sale)")] {
            r.dollars = dollars;
            r.joker_slots = slots;
            let a = analyze(&r, data, None, &quick());
            let own = a.tarots.iter().find(|t| t.key == "c_wraith").unwrap().long_mult.unwrap();
            for (label, note) in [("Wraith", bought), ("Wraith (you have it)", held)] {
                let o = option(&a, label);
                assert_eq!(o.money_after, 0.0, "{label} at ${dollars}");
                assert!(o.note.contains(note), "{label} at ${dollars}: {}", o.note);
                // its price is money it would have taken anyway: not charged again
                assert!((o.long_mult.unwrap() - own).abs() < 1e-9, "{label} at ${dollars}: {:?} against {own}", o.long_mult);
            }
        }
        // a debt cleared is worth something: more than the same card with no money to take
        let long = |dollars: f64| {
            let mut x = r.clone();
            (x.dollars, x.joker_slots) = (dollars, 5);
            analyze(&x, data, None, &quick()).tarots.iter().find(|t| t.key == "c_wraith").unwrap().long_mult.unwrap()
        };
        assert!(long(-10.0) > long(0.0), "{} against {}", long(-10.0), long(0.0));
    }

    #[test]
    fn a_creator_in_a_free_slot_is_never_below_the_board_it_joins() {
        // a joker it makes that does nothing for you can be sold, and one with too few wins to
        // tell from none (`measured_p`) leaves your chance as it was
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.joker_slots = 5;
        r.consumables = vec![test_spectral(data, "c_wraith", 0), test_spectral(data, "c_soul", 0)];
        // (Wraith left one Rare to make, Invisible Joker, which scores nothing)
        r.banned_keys = data.jokers().filter(|c| c.rarity == Some(3) && c.key != "j_invisible").map(|c| c.key.clone()).collect();
        // a boss your board always beats, where a Legendary can cost a round, and one it beats
        // less often than the pool's rounds can show
        for (target, chance) in [(1100.0, 1.0..=1.0), (2200.0, 0.01..=0.14)] {
            for b in &mut r.blinds {
                b.target = target;
            }
            let a = analyze(&r, data, None, &quick());
            let now = a.rounds[a.options_round].p_win;
            assert!(chance.contains(&now), "{target}: {now}");
            for k in ["c_wraith", "c_soul"] {
                let t = a.tarots.iter().find(|t| t.key == k).unwrap();
                assert!(t.p_win >= now - 1e-9 && t.reach >= t.reach_now - 1e-9, "{k} at {target}: {} against {now}, reach {} against {}", t.p_win, t.reach, t.reach_now);
            }
        }
    }

    #[test]
    fn the_soul_makes_no_legendary_you_hold() {
        let data = GameData::bundled();
        let keys = |r: &RunState, sold: Option<usize>| legendary_pool(r, data, sold).into_iter().map(|c| c.key.clone()).collect::<Vec<_>>();
        let r = shop_run(&[("j_joker", None, None), ("j_perkeo", None, None)], &[]);
        assert_eq!(keys(&r, None), ["j_caino", "j_triboulet", "j_yorick", "j_chicot"]);
        // sold first, it can come back (card.lua `Card:remove`)
        assert_eq!(keys(&r, Some(1)).len(), 5);
        let showman = shop_run(&[("j_ring_master", None, None), ("j_perkeo", None, None)], &[]);
        assert_eq!((keys(&showman, None).len(), keys(&showman, Some(0)).len()), (5, 4), "Showman lets it, sold it doesn't");
    }

    #[test]
    fn the_emperors_note_and_the_fool_copying_it_count_the_slots() {
        let data = GameData::bundled();
        let mut r = shop_run(&[("j_joker", None, None)], &[]);
        r.joker_slots = 5;
        r.screen = crate::save::Screen::TarotPack;
        r.last_tarot_planet = Some("c_emperor".into());
        r.open_pack = vec![test_item(data, "c_emperor", 0), test_item(data, "c_fool", 0)];
        for (held, note) in [(0, "creates 2 random tarots"), (1, "creates 1 random tarot"), (2, "creates no tarot: no free consumable slot")] {
            r.consumables = (0..held).map(|_| test_item(data, "c_hermit", 0)).collect();
            let a = analyze(&r, data, None, &quick());
            let (emperor, fool) = (option(&a, "pick The Emperor"), option(&a, "pick The Fool"));
            assert!(emperor.note.starts_with(note) && (held != 1 || !emperor.note.contains("tarots")), "{held} held: {}", emperor.note);
            assert_eq!(fool.long_mult, emperor.long_mult, "{held} held");
        }
        // one you hold leaves its own slot
        r.consumables = vec![test_item(data, "c_emperor", 0), test_item(data, "c_hermit", 0)];
        let own = option(&analyze(&r, data, None, &quick()), "The Emperor (you have it)").note.clone();
        assert!(own.starts_with("creates 1 random tarot") && !own.contains("tarots"), "{own}");
    }

    #[test]
    fn emperor_scales_with_available_consumable_slots() {
        let data = GameData::bundled();
        let mut emp = shop_run(&[("j_joker", None, None)], &[]);
        emp.joker_slots = 5;
        emp.consumable_slots = 2;
        emp.screen = crate::save::Screen::TarotPack;
        emp.open_pack = vec![test_item(data, "c_emperor", 0)];
        let l2 = analyze(&emp, data, None, &quick()).options.into_iter().find(|o| o.label == "pick The Emperor").unwrap().long_mult.unwrap();
        emp.consumables = vec![test_item(data, "c_hermit", 0)];
        let l1 = analyze(&emp, data, None, &quick()).options.into_iter().find(|o| o.label == "pick The Emperor").unwrap().long_mult.unwrap();
        emp.consumables = vec![test_item(data, "c_hermit", 0), test_item(data, "c_temperance", 0)];
        let l0 = analyze(&emp, data, None, &quick()).options.into_iter().find(|o| o.label == "pick The Emperor").unwrap().long_mult.unwrap();
        assert!((l0 - 1.0).abs() < 1e-6, "0 free slots -> 0 tarots -> x1.00, got {l0}");
        assert!((l1 * l1 - l2).abs() < 1e-5, "1 free slot ({l1}) should be sqrt of 2 free slots ({l2})");
        assert!(l2 > l1 && l1 > l0, "expected l2 ({l2}) > l1 ({l1}) > l0 ({l0})");
    }
}
