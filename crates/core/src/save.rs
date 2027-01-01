//! `save.jkr` → `RunState`.
//!
//! Field meanings verified against a real 1.0.1o save and the game source
//! (`card.lua` `Card:save`, `blind.lua` `Blind:set_blind`, `misc_functions.lua`
//! `get_blind_amount`/`save_run`). The "what the snapshot can't show" notes and the
//! pending-edition-tag logic are adapted from balatro-agent's `tools/balatro_state.py`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::data::GameData;
use crate::lua::Value;
use crate::model::*;
use crate::Error;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunState {
    /// The run's seed (`GAME.pseudorandom.seed`): identifies a run.
    #[serde(default)]
    pub seed: String,
    /// The run has been won (`GAME.won`).
    #[serde(default)]
    pub won: bool,
    pub game_version: String,
    pub screen: Screen,
    pub stake: u8,
    pub deck: String,
    pub ante: i64,
    pub win_ante: i64,
    /// `GAME.modifiers.scaling` (blind size table) and the deck's `ante_scaling`.
    pub blind_scaling: i64,
    pub ante_scaling: f64,
    pub round: i64,
    pub dollars: f64,
    pub interest_amount: i64,
    pub interest_cap: i64,
    /// Cash per unused hand at cash-out (`modifiers.money_per_hand`, default 1).
    pub money_per_hand: f64,
    /// Cash per unused discard at cash-out (`modifiers.money_per_discard`: Green Deck's; none
    /// otherwise)
    #[serde(default)]
    pub money_per_discard: f64,
    /// The deck pays no interest (`modifiers.no_interest`: Green Deck's; state_events.lua
    /// `G.FUNCS.evaluate_round` pays none with it, a raised `interest_amount` included):
    /// `RunState::interest`
    #[serde(default)]
    pub no_interest: bool,
    /// What a shop's first reroll costs (`GAME.base_reroll_cost`; vouchers lower it).
    pub base_reroll_cost: i64,
    pub skips: i64,
    /// Hands played this run (`GAME.hands_played`, Loyalty Card).
    pub hands_played: i64,
    /// Discards left unused at the end of the rounds played this run (`GAME.unused_discards`,
    /// Garbage Tag; added in state_events.lua `end_round`, paid in tag.lua `Tag:apply_to_run`).
    #[serde(default)]
    pub unused_discards: i64,
    /// Tarots used this run (Fortune Teller).
    pub tarots_used: i64,
    /// Kinds of planet used this run (the Planet entries of `GAME.consumeable_usage`: Satellite)
    #[serde(default)]
    pub planets_used: i64,
    /// What The Fool would copy (`GAME.last_tarot_planet`).
    #[serde(default)]
    pub last_tarot_planet: Option<String>,
    /// Erosion compares the deck against this.
    pub starting_deck_size: i64,
    /// The Ox.
    pub most_played_hand: String,
    pub hands_left: i64,
    pub discards_left: i64,
    /// Discards used this round (`current_round.discards_used`: Burnt Joker, Trading Card and
    /// Delayed Gratification look at it)
    #[serde(default)]
    pub discards_used: i64,
    /// Hands and discards a fresh round starts with before its blind is set (`round_resets`:
    /// the boss's rule and Burglar's change come then, `round_at_blind_set`).
    pub round_hands: i64,
    pub round_discards: i64,
    /// A fresh round's hand size: the hand size now without what only the round in play has
    /// (`round_hand_size_delta`). Not modelled: Turtle Bean's -1 at each round's end (card.lua
    /// `calculate_joker`, `end_of_round`), and a hand-size joker debuffed by Crimson Heart (its
    /// size is out of the limit until the round ends).
    pub hand_size: i64,
    /// What the round in play adds to `hand_size` (it's played with both: `round_hand_size`),
    /// gone when it ends: a Juggle Tag's +3 each (`round_resets.temp_handsize`, taken back in
    /// state_events.lua `end_round`) and The Manacle's -1 (blind.lua `set_blind`, given back on
    /// `defeat` or `disable`; the vanilla save on the round's cash-out screen is written before
    /// `defeat`, so it still has it there).
    #[serde(default)]
    pub round_hand_size_delta: i64,
    pub joker_slots: i64,
    pub consumable_slots: i64,
    /// `G.GAME.probabilities.normal` (2 with Oops! All 6s).
    pub probability_normal: f64,
    pub jokers: Vec<JokerCard>,
    pub consumables: Vec<ItemCard>,
    pub hand: Vec<Card>,
    /// The places in `hand` (0 = leftmost) of the cards marked as the one Cerulean Bell keeps
    /// selected (blind.lua `Blind:drawn_to_hand` marks the card itself, so of two alike only one
    /// is): one a hand, and any card made a copy of it since. Read them through `forced_cards`
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forced_selection: Vec<usize>,
    pub draw_pile: Vec<Card>,
    pub discard_pile: Vec<Card>,
    pub hand_levels: BTreeMap<String, HandLevel>,
    pub blinds: Vec<BlindSlot>,
    pub current_blind: Option<CurrentBlind>,
    pub shop: Option<Shop>,
    pub open_pack: Vec<ItemCard>,
    pub vouchers: Vec<String>,
    pub tags: Vec<String>,
    pub round_targets: RoundTargets,
    /// Jokers seen this run (`GAME.used_jokers`): the shop won't offer them again without Showman.
    pub used_jokers: Vec<String>,
    pub pool_flags: Vec<String>,
    pub banned_keys: Vec<String>,
    /// Times each boss has been drawn this run (`GAME.bosses_used`): rerolls pick among the least used.
    #[serde(default)]
    pub bosses_used: Vec<(String, i64)>,
    /// This ante's boss was rerolled (`round_resets.boss_rerolled`, set by button_callbacks.lua
    /// `G.FUNCS.reroll_boss`, a Boss Tag's reroll too; cleared as an ante's blinds are reset,
    /// common_events.lua `reset_blinds`): Director's Cut can't reroll it again this ante
    #[serde(default)]
    pub boss_rerolled: bool,
    pub shop_rates: ShopRates,
    pub snapshot: Snapshot,
}

impl RunState {
    /// The run as the game shows it: every Stone card's front hidden (`Card::front_hidden`), in
    /// your hand and deck, an open pack and the shop. The advice is worked out on this run
    /// (`advise::analyze`, `whatif`), so nothing in it can read a front you can't see.
    pub fn fronts_hidden(&self) -> std::borrow::Cow<'_, RunState> {
        let shop_cards = self.shop.iter().flat_map(|s| &s.other_cards);
        let mut cards = self.hand.iter().chain(&self.draw_pile).chain(&self.discard_pile).chain(self.open_pack.iter().chain(shop_cards).filter_map(|c| c.card.as_ref()));
        if !cards.any(Card::is_stone) {
            return std::borrow::Cow::Borrowed(self);
        }
        let mut run = self.clone();
        let items = run.open_pack.iter_mut().chain(run.shop.iter_mut().flat_map(|s| &mut s.other_cards)).filter_map(|c| c.card.as_mut());
        for c in run.hand.iter_mut().chain(&mut run.draw_pile).chain(&mut run.discard_pile).chain(items) {
            *c = c.front_hidden();
        }
        std::borrow::Cow::Owned(run)
    }
}

/// Weights the shop uses to pick what each card slot is (`create_card_for_shop`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopRates {
    pub joker: f64,
    pub tarot: f64,
    pub planet: f64,
    pub spectral: f64,
    pub playing_card: f64,
    /// Card slots per shop (`GAME.shop.joker_max`).
    pub slots: i64,
}

impl RunState {
    /// This ante's blinds still to play from their start, in order: those on offer or behind it,
    /// and at a blind select the one you've just picked (button_callbacks.lua `select_blind` makes
    /// it Current; the screen stays blind select until its first cards are drawn, and the
    /// advisor-live mod can save in between; what a joker does as a blind is set, Marble Joker's
    /// Stone card, may be in that save already and counts again). A blind in play isn't one
    /// (`blind_in_play`).
    pub fn blinds_to_play(&self) -> impl Iterator<Item = &BlindSlot> {
        self.blinds.iter().filter(|b| matches!(b.state.as_str(), "Select" | "Upcoming") || (b.state == "Current" && self.screen == Screen::BlindSelect))
    }

    /// The interest this run pays on `money` at `amount` a $5 up to `cap` (`advise::interest`),
    /// none on a deck that pays none (`no_interest`): the one place the cash-out's interest is
    /// read, whatever rate or cap a board or voucher would give it
    pub fn interest(&self, money: f64, amount: i64, cap: i64) -> i64 {
        if self.no_interest {
            return 0;
        }
        crate::advise::interest(money, amount, cap)
    }

    /// Whether the game lets you pay `cost` now (`payable`), or right after selling the joker
    /// `sold`: with its sale's money, and without the $20 a Credit Card sold lent
    pub fn can_pay(&self, cost: i64, sold: Option<usize>) -> bool {
        let sale = sold.and_then(|i| self.jokers.get(i)).map_or(0, |j| j.sell_value);
        payable(cost as f64, self.dollars + sale as f64, self.debt_floor(sold.as_slice()))
    }

    /// The money the game lets you pay down to (`GAME.bankrupt_at`): $0, less $20 for each Credit
    /// Card in your row that isn't debuffed (card.lua `Card:add_to_deck`, `remove_from_deck`,
    /// `set_debuff`), without the jokers `sold`. Worked out from the row, so it follows a joker
    /// sold or bought in a plan.
    pub fn debt_floor(&self, sold: &[usize]) -> f64 {
        let cards = self.jokers.iter().enumerate().filter(|(i, j)| !sold.contains(i) && j.key == "j_credit_card" && !j.debuff);
        cards.map(|(_, j)| -j.ability.get("extra").and_then(|v| v.as_f64()).unwrap_or(20.0)).sum()
    }
}

/// Whether the game lets you pay `cost` with `money` where it can go down to `floor`: always what
/// costs nothing, whatever you owe (button_callbacks.lua `G.FUNCS.can_buy`, `can_buy_and_use`,
/// `can_open`; `can_redeem` makes no exception, but no voucher is free)
pub fn payable(cost: f64, money: f64, floor: f64) -> bool {
    cost <= 0.0 || cost <= money - floor
}

impl ShopRates {
    pub fn joker_share(&self) -> f64 {
        let total = self.joker + self.tarot + self.planet + self.spectral + self.playing_card;
        if total > 0.0 { self.joker / total } else { 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    SelectingHand,
    HandPlayed,
    DrawToHand,
    GameOver,
    Shop,
    PlayTarot,
    BlindSelect,
    RoundEval,
    TarotPack,
    PlanetPack,
    Menu,
    SpectralPack,
    StandardPack,
    BuffoonPack,
    NewRound,
    Other(i64),
}

impl Screen {
    /// `G.STATES` numbers from globals.lua.
    fn from_state(n: i64) -> Screen {
        use Screen::*;
        match n {
            1 => SelectingHand,
            2 => HandPlayed,
            3 => DrawToHand,
            4 => GameOver,
            5 => Shop,
            6 => PlayTarot,
            7 => BlindSelect,
            8 => RoundEval,
            9 => TarotPack,
            10 => PlanetPack,
            11 => Menu,
            15 => SpectralPack,
            17 => StandardPack,
            18 => BuffoonPack,
            19 => NewRound,
            n => Other(n),
        }
    }

    /// Whether a hand is dealt on this screen: a blind, or an Arcana or Spectral pack (game.lua
    /// `Game:update_arcana_pack`, `update_spectral_pack`). By the screen, not by the cards: a pack
    /// saved as it opens has none dealt yet. (PLAY_TAROT, a card being used, is a shop's too, but no
    /// save is made in it)
    pub fn deals_hand(self) -> bool {
        matches!(self, Screen::SelectingHand | Screen::HandPlayed | Screen::DrawToHand | Screen::PlayTarot | Screen::TarotPack | Screen::SpectralPack)
    }

    pub fn in_pack(self) -> bool {
        matches!(self, Screen::TarotPack | Screen::PlanetPack | Screen::SpectralPack | Screen::StandardPack | Screen::BuffoonPack)
    }

    pub fn in_blind(self) -> bool {
        matches!(self, Screen::SelectingHand | Screen::HandPlayed | Screen::DrawToHand)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JokerCard {
    pub key: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<Edition>,
    pub eternal: bool,
    /// Rounds left if perishable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perishable: Option<i64>,
    pub rental: bool,
    pub debuff: bool,
    pub cost: i64,
    pub sell_value: i64,
    /// The raw `ability` table: scaling counters live here (`mult`, `x_mult`, `extra`…).
    pub ability: serde_json::Value,
    /// Set on shop jokers that an edition tag will change right after this save.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_tag_edition: Option<Edition>,
}

/// Consumables, vouchers, packs and non-joker shop cards.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemCard {
    pub key: String,
    pub name: String,
    pub set: String,
    pub cost: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<Edition>,
    /// For playing cards offered in packs / shop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card: Option<Card>,
    /// A joker's stickers: a pack's jokers get them as the shop's do (common_events.lua
    /// `create_card`, `area == G.pack_cards`)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rental: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub eternal: bool,
    /// Rounds left if perishable
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub perishable: Option<i64>,
    /// A joker's raw `ability` table, which the game saves for a pack's cards as for the row's
    /// (card.lua `Card:save`): To Do List's hand, a counter set as it's made; `Null` for other
    /// cards (`JokerCard::ability`)
    #[serde(default, skip_serializing_if = "serde_json::Value::is_null")]
    pub ability: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandLevel {
    pub level: i64,
    pub chips: f64,
    pub mult: f64,
    /// Level 1 values and per-level gains (`s_chips`, `l_chips`, … in the save).
    pub s_chips: f64,
    pub s_mult: f64,
    pub l_chips: f64,
    pub l_mult: f64,
    pub played: i64,
    pub played_this_round: i64,
    pub visible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlindSlot {
    pub slot: String,
    pub key: String,
    pub name: String,
    /// `Select`, `Upcoming`, `Current`, `Defeated`, `Skipped`.
    pub state: String,
    pub target: f64,
    /// Cash for beating it (0 for the Small Blind from Red Stake up).
    pub reward: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_tag: Option<String>,
    /// The hand an Orbital Tag taken here levels (UI_definitions.lua `create_UIBox_blind_choice`
    /// draws it the first time the ante's blind select shows, `GAME.orbital_choices`, whatever the
    /// tag); `None` before that, in the shop after a boss
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orbital_hand: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CurrentBlind {
    pub key: String,
    pub name: String,
    pub target: f64,
    pub scored: f64,
    pub disabled: bool,
    /// The Eye: hand types already played this round.
    pub hands_seen: Vec<String>,
    /// The Mouth: the only hand type allowed this round, once one was played.
    pub only_hand: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shop {
    pub jokers: Vec<JokerCard>,
    /// Non-joker cards in the card row (tarots, planets, playing cards).
    pub other_cards: Vec<ItemCard>,
    pub boosters: Vec<ItemCard>,
    pub vouchers: Vec<ItemCard>,
    pub reroll_cost: i64,
    /// Free rerolls left in this shop (`current_round.free_rerolls`: one for each Chaos the Clown
    /// at the round's start, state_events.lua `new_round`)
    #[serde(default)]
    pub free_rerolls: i64,
}

/// Per-round targets that live in `GAME.current_round`, not on the joker.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoundTargets {
    pub ancient_suit: Option<Suit>,
    pub castle_suit: Option<Suit>,
    pub idol: Option<(Rank, Suit)>,
    pub mail_rank: Option<Rank>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub path: PathBuf,
    /// Read from the advisor-live mod's `live.jkr` (current to the half second).
    pub live: bool,
    pub age_secs: Option<u64>,
    /// What this snapshot cannot show (the game saves only at checkpoints).
    pub caveats: Vec<String>,
}

pub fn save_path(save_dir: &Path, profile: u8) -> PathBuf {
    save_dir.join(profile.to_string()).join("save.jkr")
}

/// `save.jkr`, or the advisor-live mod's `live.jkr` when it is at least as new.
/// A run only counts while `save.jkr` exists (the game deletes it when a run ends).
pub fn run_path(save_dir: &Path, profile: u8) -> PathBuf {
    let save = save_path(save_dir, profile);
    let live = save_dir.join(profile.to_string()).join("live.jkr");
    let mtime = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok();
    // While the advisor-live mod is running (fresh heartbeat), its file is the current
    // state even when the game's own save is newer: the game saves the moment a pack
    // opens, before the pack's cards exist.
    let beat = save_dir.join(profile.to_string()).join("live.beat");
    let running = mtime(&beat).and_then(|t| std::time::SystemTime::now().duration_since(t).ok()).is_some_and(|d| d.as_secs() < 10);
    match (mtime(&save), mtime(&live)) {
        (_, Some(_)) if running => live,
        (Some(s), Some(l)) if l >= s => live,
        _ => save,
    }
}

pub fn load(path: &Path, data: &GameData) -> Result<RunState, Error> {
    if !path.is_file() {
        return Err(Error::NoRun(path.to_path_buf()));
    }
    let v = crate::jkr::read(path)?;
    from_value(&v, data, path, age_secs(path))
}

fn age_secs(path: &Path) -> Option<u64> {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .map(|d| d.as_secs())
}

/// Each card's id in the hand and in the round's discard pile, in the order of `RunState::hand`
/// and `RunState::discard_pile`, so a card can be followed from one save to the next:
/// `params.playing_card`, the number the game gives a playing card when it makes it (card.lua
/// `Card:init`, from `G.playing_card`), or for a card made without it (`params` empty) its
/// `sort_id` (saved and restored, `Card:save` / `Card:load`), negated to keep the two apart.
/// `None` for a card saved with neither.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CardIds {
    pub hand: Vec<Option<i64>>,
    pub discard: Vec<Option<i64>>,
}

impl CardIds {
    /// The hand's ids, if every card has one
    pub fn hand_ids(&self) -> Option<Vec<i64>> {
        self.hand.iter().copied().collect()
    }

    /// The discard pile's ids, if every card has one
    pub fn discard_ids(&self) -> Option<Vec<i64>> {
        self.discard.iter().copied().collect()
    }
}

/// `load`, with the cards' ids (`CardIds`) from the same read.
pub fn load_with_ids(path: &Path, data: &GameData) -> Result<(RunState, CardIds), Error> {
    if !path.is_file() {
        return Err(Error::NoRun(path.to_path_buf()));
    }
    with_ids(&crate::jkr::read(path)?, data, path, age_secs(path))
}

/// `load_with_ids` from a save's text, not deflated (`return {...}`, as the game's `STR_PACK`
/// writes it before compressing); `path` names it in errors.
pub fn from_text_with_ids(src: &str, data: &GameData, path: &Path) -> Result<(RunState, CardIds), Error> {
    with_ids(&crate::lua::parse(src)?, data, path, None)
}

fn with_ids(v: &Value, data: &GameData, path: &Path, age: Option<u64>) -> Result<(RunState, CardIds), Error> {
    let r = from_value(v, data, path, age)?;
    let ids = |name: &str| area(v, name).into_iter().filter(|c| playing_card(c).is_some()).map(|c| c.at("params.playing_card").int().or_else(|| c.get("sort_id").int().map(|i| -i))).collect::<Vec<_>>();
    let mut discard = ids("discard");
    discard.extend(ids("play"));
    Ok((r, CardIds { hand: ids("hand"), discard }))
}

fn num(v: &Value) -> f64 {
    v.num().unwrap_or(0.0)
}

fn int(v: &Value) -> i64 {
    v.int().unwrap_or(0)
}

fn center_key(c: &Value) -> String {
    c.at("save_fields.center").str().unwrap_or_default().to_string()
}

fn edition(c: &Value) -> Option<Edition> {
    c.at("edition.type").str().and_then(Edition::from_type)
}

pub(crate) fn playing_card(c: &Value) -> Option<Card> {
    let rank = Rank::from_value_name(c.at("base.value").str()?)?;
    let suit = Suit::from_name(c.at("base.suit").str()?)?;
    Some(Card {
        rank,
        suit,
        enhancement: Enhancement::from_key(&center_key(c)),
        edition: edition(c),
        seal: c.get("seal").str().and_then(Seal::from_name),
        perma_bonus: num(c.at("ability.perma_bonus")),
        debuff: c.get("debuff").truthy(),
        // face down and unseen: drawn flipped by a boss (cardarea.lua `CardArea:emplace` sets
        // `ability.wheel_flipped`), never turned up since (card.lua `Card:flip` clears it: a
        // tarot flips the cards it changes face up and back, `Card:use_consumeable`, so you've
        // seen those); a card you've seen is read as what it is (gap 25)
        face_down: c.get("facing").str() == Some("back") && c.at("ability.wheel_flipped").truthy(),
        played_this_ante: c.at("ability.played_this_ante").truthy(),
    })
}

fn joker_card(c: &Value, data: &GameData) -> JokerCard {
    let key = center_key(c);
    let ab = c.get("ability");
    JokerCard {
        name: data.center(&key).map_or_else(|| ab.get("name").str().unwrap_or(&key).to_string(), |x| x.name.clone()),
        edition: edition(c),
        eternal: ab.get("eternal").truthy(),
        perishable: ab.get("perishable").truthy().then(|| int(ab.get("perish_tally"))),
        rental: ab.get("rental").truthy(),
        debuff: c.get("debuff").truthy(),
        cost: int(c.get("cost")),
        sell_value: int(c.get("sell_cost")),
        ability: ab.to_json(),
        pending_tag_edition: None,
        key,
    }
}

fn item_card(c: &Value, data: &GameData) -> ItemCard {
    let key = center_key(c);
    let set = c.at("ability.set").str().unwrap_or_default().to_string();
    let is_playing = matches!(set.as_str(), "Default" | "Enhanced");
    let is_joker = set == "Joker";
    ItemCard {
        name: data.center(&key).map_or_else(
            || c.get("label").str().or(c.at("ability.name").str()).unwrap_or(&key).to_string(),
            |x| x.name.clone(),
        ),
        set,
        cost: int(c.get("cost")),
        edition: edition(c),
        card: if is_playing { playing_card(c) } else { None },
        rental: c.at("ability.rental").truthy(),
        eternal: c.at("ability.eternal").truthy(),
        perishable: c.at("ability.perishable").truthy().then(|| int(c.at("ability.perish_tally"))),
        ability: if is_joker { c.get("ability").to_json() } else { serde_json::Value::Null },
        key,
    }
}

fn area<'a>(g: &'a Value, name: &str) -> Vec<&'a Value> {
    g.at("cardAreas").get(name).get("cards").list()
}

/// `get_blind_amount(ante)` from misc_functions.lua. `scaling` is `GAME.modifiers.scaling`
/// (1 by default, 2 from Green Stake, 3 from Purple Stake).
pub fn blind_amount(ante: i64, scaling: i64) -> f64 {
    let amounts: [f64; 8] = match scaling {
        2 => [300., 900., 2600., 8000., 20000., 36000., 60000., 100000.],
        3 => [300., 1000., 3200., 9000., 25000., 60000., 110000., 200000.],
        _ => [300., 800., 2000., 5000., 11000., 20000., 35000., 50000.],
    };
    if ante < 1 {
        return 100.0;
    }
    if ante <= 8 {
        return amounts[(ante - 1) as usize];
    }
    let (k, a, b, c) = (0.75, amounts[7], 1.6, (ante - 8) as f64);
    let d = 1.0 + 0.2 * c;
    let amount = (a * (b + (k * c).powf(d)).powf(c)).floor();
    let unit = 10f64.powf((amount.log10() - 1.0).floor());
    amount - amount % unit
}

/// Keys of a `{key = true}` set table.
fn true_keys(v: &Value) -> Vec<String> {
    v.table().map_or_else(Vec::new, |t| {
        t.entries
            .iter()
            .filter(|(_, v)| v.truthy())
            .filter_map(|(k, _)| match k {
                crate::lua::Key::Str(s) => Some(s.clone()),
                crate::lua::Key::Int(_) => None,
            })
            .collect()
    })
}

/// How often each boss was drawn (`GAME.bosses_used`): `{bl_hook = 1, ...}` in the game (game.lua
/// `Game:init_game_object`); Steamodded, which the bot plays on, keeps one such table for each kind of
/// blind, `{boss = {bl_hook = 1, ...}, small = {...}, big = {...}}`, and draws the bosses by `boss`
/// (its src/game_objects/blind.lua `SMODS.normalize_bosses_used_table`, `SMODS.get_new_blind`)
fn bosses_used(v: &Value) -> Vec<(String, i64)> {
    let of_bosses = v.get("boss");
    let counts = if of_bosses.table().is_some() { of_bosses } else { v };
    counts.table().map_or_else(Vec::new, |t| {
        t.entries
            .iter()
            .filter_map(|(k, v)| match k {
                crate::lua::Key::Str(s) => Some((s.clone(), v.int().unwrap_or(0))),
                crate::lua::Key::Int(_) => None,
            })
            .collect()
    })
}

fn suit_at(v: &Value) -> Option<Suit> {
    v.get("suit").str().and_then(Suit::from_name)
}

fn rank_at(v: &Value) -> Option<Rank> {
    v.get("rank").str().and_then(Rank::from_value_name)
}

pub fn from_value(g: &Value, data: &GameData, path: &Path, age_secs: Option<u64>) -> Result<RunState, Error> {
    let game = g.get("GAME");
    if game.is_nil() {
        return Err(Error::Format("save has no GAME table".into()));
    }
    let cr = game.get("current_round");
    let rr = game.get("round_resets");
    let screen = Screen::from_state(int(g.get("STATE")));
    let ante = int(rr.get("ante"));
    let scaling = game.at("modifiers.scaling").int().unwrap_or(1);
    let ante_scaling = game.at("starting_params.ante_scaling").num().unwrap_or(1.0);

    let blinds = ["Small", "Big", "Boss"]
        .iter()
        .filter_map(|slot| {
            let key = rr.at("blind_choices").get(slot).str()?.to_string();
            let info = data.blind(&key);
            Some(BlindSlot {
                slot: slot.to_string(),
                name: info.map_or_else(|| key.clone(), |b| b.name.clone()),
                target: blind_amount(ante, scaling) * info.map_or(1.0, |b| b.mult) * ante_scaling,
                state: rr.at("blind_states").get(slot).str().unwrap_or_default().to_string(),
                reward: if game.at("modifiers.no_blind_reward").get(slot).truthy() {
                    0
                } else {
                    info.map_or(0, |b| b.dollars)
                },
                skip_tag: rr.at("blind_tags").get(slot).str().map(str::to_string),
                orbital_hand: game.get("orbital_choices").table().map_or(&Value::Nil, |t| t.get_int(ante)).get(slot).str().map(str::to_string),
                key,
            })
        })
        .collect();

    let blind = g.get("BLIND");
    let current_blind = blind.get("name").str().filter(|n| !n.is_empty()).map(|name| CurrentBlind {
        key: blind.get("config_blind").str().unwrap_or_default().to_string(),
        name: name.to_string(),
        target: num(blind.get("chips")),
        scored: num(game.get("chips")),
        disabled: blind.get("disabled").truthy(),
        hands_seen: blind.get("hands").table().map_or_else(Vec::new, |t| {
            t.entries
                .iter()
                .filter(|(_, v)| v.truthy())
                .filter_map(|(k, _)| match k {
                    crate::lua::Key::Str(s) => Some(s.clone()),
                    crate::lua::Key::Int(_) => None,
                })
                .collect()
        }),
        only_hand: blind.get("only_hand").str().map(str::to_string),
    });

    let hand_levels = game
        .get("hands")
        .table()
        .map(|t| {
            t.entries
                .iter()
                .filter_map(|(k, h)| {
                    let crate::lua::Key::Str(name) = k else { return None };
                    Some((
                        name.clone(),
                        HandLevel {
                            level: int(h.get("level")),
                            chips: num(h.get("chips")),
                            mult: num(h.get("mult")),
                            s_chips: num(h.get("s_chips")),
                            s_mult: num(h.get("s_mult")),
                            l_chips: num(h.get("l_chips")),
                            l_mult: num(h.get("l_mult")),
                            played: int(h.get("played")),
                            played_this_round: int(h.get("played_this_round")),
                            visible: h.get("visible").truthy(),
                        },
                    ))
                })
                .collect()
        })
        .unwrap_or_default();

    let cards = |name: &str| area(g, name).into_iter().filter_map(playing_card).collect::<Vec<_>>();
    let mut hand = Vec::new();
    let mut forced_selection = vec![];
    for c in area(g, "hand") {
        if let Some(card) = playing_card(c) {
            if c.at("ability.forced_selection").truthy() {
                forced_selection.push(hand.len());
            }
            hand.push(card);
        }
    }
    // Only a card in your hand can be "face down" in the boss sense: the draw pile is face
    // down because it's a deck.
    let unflip = |mut v: Vec<Card>| {
        for c in &mut v {
            c.face_down = false;
        }
        v
    };
    let draw_pile = unflip(cards("deck"));
    // Cards mid-play (saved during HAND_PLAYED) go back into the round's discard.
    let mut discard_pile = unflip(cards("discard"));
    discard_pile.extend(unflip(cards("play")));

    let mut tags: Vec<String> = g
        .get("tags")
        .list()
        .iter()
        .filter_map(|t| t.get("key").str().map(str::to_string))
        .collect();

    // The shop you're in: its own screen, or a pack opened in it (button_callbacks.lua
    // `G.FUNCS.use_card` keeps the screen a pack was opened from, `G.FUNCS.end_consumeable` goes
    // back to it), its card row bought empty or not. A tag's pack goes back to the blind select
    let opened_from = Screen::from_state(int(game.get("PACK_INTERRUPT")));
    let shop = (screen == Screen::Shop || screen.in_pack() && opened_from == Screen::Shop).then(|| {
        let row = area(g, "shop_jokers");
        let made_free = if screen == Screen::Shop { apply_pending_store_tags(g, &row, &mut tags, data) } else { 0 };
        let mut jokers = Vec::new();
        let mut other_cards = Vec::new();
        for (i, c) in row.iter().enumerate() {
            if c.at("ability.set").str() == Some("Joker") {
                jokers.push(JokerCard { cost: if i < made_free { 0 } else { int(c.get("cost")) }, ..joker_card(c, data) });
            } else {
                other_cards.push(item_card(c, data));
            }
        }
        if screen == Screen::Shop {
            apply_pending_edition_tags(&mut jokers, &mut tags);
        }
        Shop {
            jokers,
            other_cards,
            boosters: area(g, "shop_booster").into_iter().map(|c| item_card(c, data)).collect(),
            vouchers: area(g, "shop_vouchers").into_iter().map(|c| item_card(c, data)).collect(),
            reroll_cost: int(cr.get("reroll_cost")),
            free_rerolls: int(cr.get("free_rerolls")),
        }
    });

    let areas = g.get("cardAreas");
    // Steamodded saves (the bot bench) keep sizes in card_limits.total_slots instead
    let limit = |name: &str| {
        let c = areas.get(name).get("config");
        c.get("card_limit").int().or_else(|| c.at("card_limits.total_slots").int()).unwrap_or(0)
    };
    // on every screen: outside a round `temp_handsize` is nil and BLIND has no name
    let manacle = current_blind.as_ref().is_some_and(|b| b.key == "bl_manacle" && !b.disabled);
    let round_hand_size_delta = int(rr.get("temp_handsize")) - manacle as i64;
    let state = RunState {
        seed: game.at("pseudorandom.seed").str().unwrap_or_default().to_string(),
        won: game.get("won").truthy(),
        game_version: g.get("VERSION").str().unwrap_or_default().to_string(),
        screen,
        stake: game.get("stake").int().unwrap_or(1) as u8,
        deck: g.at("BACK.name").str().unwrap_or_default().to_string(),
        ante,
        win_ante: int(game.get("win_ante")),
        blind_scaling: scaling,
        ante_scaling,
        round: int(game.get("round")),
        dollars: num(game.get("dollars")),
        interest_amount: int(game.get("interest_amount")),
        interest_cap: int(game.get("interest_cap")),
        money_per_hand: game.at("modifiers.money_per_hand").num().unwrap_or(1.0),
        money_per_discard: game.at("modifiers.money_per_discard").num().unwrap_or(0.0),
        no_interest: game.at("modifiers.no_interest").truthy(),
        base_reroll_cost: game.get("base_reroll_cost").int().unwrap_or(5),
        skips: int(game.get("skips")),
        hands_played: int(game.get("hands_played")),
        unused_discards: int(game.get("unused_discards")),
        tarots_used: int(game.at("consumeable_usage_total.tarot")),
        planets_used: game.get("consumeable_usage").table().map_or(0, |t| t.entries.iter().filter(|(_, v)| v.get("set").str() == Some("Planet")).count() as i64),
        last_tarot_planet: game.get("last_tarot_planet").str().filter(|k| *k != "c_fool").map(str::to_string),
        starting_deck_size: game.get("starting_deck_size").int().unwrap_or(52),
        most_played_hand: cr.get("most_played_poker_hand").str().unwrap_or_default().to_string(),
        hands_left: int(cr.get("hands_left")),
        discards_left: int(cr.get("discards_left")),
        discards_used: int(cr.get("discards_used")),
        round_hands: int(rr.get("hands")),
        round_discards: int(rr.get("discards")),
        hand_size: limit("hand") - round_hand_size_delta,
        round_hand_size_delta,
        joker_slots: limit("jokers"),
        consumable_slots: limit("consumeables"),
        probability_normal: game.at("probabilities.normal").num().unwrap_or(1.0),
        jokers: area(g, "jokers").into_iter().map(|c| joker_card(c, data)).collect(),
        consumables: area(g, "consumeables").into_iter().map(|c| item_card(c, data)).collect(),
        hand,
        forced_selection,
        draw_pile,
        discard_pile,
        hand_levels,
        blinds,
        current_blind,
        shop,
        open_pack: area(g, "pack_cards").into_iter().map(|c| item_card(c, data)).collect(),
        vouchers: game.get("used_vouchers").table().map_or_else(Vec::new, |t| {
            t.entries
                .iter()
                .filter(|(_, v)| v.truthy())
                .filter_map(|(k, _)| match k {
                    crate::lua::Key::Str(s) => Some(s.clone()),
                    crate::lua::Key::Int(_) => None,
                })
                .collect()
        }),
        tags,
        round_targets: RoundTargets {
            ancient_suit: suit_at(cr.get("ancient_card")),
            castle_suit: suit_at(cr.get("castle_card")),
            idol: rank_at(cr.get("idol_card")).zip(suit_at(cr.get("idol_card"))),
            mail_rank: rank_at(cr.get("mail_card")),
        },
        used_jokers: true_keys(game.get("used_jokers")),
        pool_flags: true_keys(game.get("pool_flags")),
        banned_keys: true_keys(game.get("banned_keys")),
        bosses_used: bosses_used(game.get("bosses_used")),
        boss_rerolled: rr.get("boss_rerolled").truthy(),
        shop_rates: ShopRates {
            joker: game.get("joker_rate").num().unwrap_or(20.0),
            tarot: game.get("tarot_rate").num().unwrap_or(4.0),
            planet: game.get("planet_rate").num().unwrap_or(4.0),
            spectral: num(game.get("spectral_rate")),
            playing_card: num(game.get("playing_card_rate")),
            slots: game.at("shop.joker_max").int().unwrap_or(2),
        },
        snapshot: {
            let live = path.file_name().is_some_and(|n| n == "live.jkr");
            Snapshot { path: path.to_path_buf(), live, age_secs, caveats: if live { vec![] } else { caveats(g, screen) } }
        },
    };
    Ok(state)
}

/// Rare and Uncommon Tags make a shop's new cards free a moment after a reroll's save, so the
/// save still shows them held and their jokers at full price (as `apply_pending_edition_tags`
/// for the edition tags). The reroll queues the event that makes the new row, then its save
/// (button_callbacks.lua `G.FUNCS.reroll_shop`); each new card asks the held tags in order,
/// the first that answers making it (UI_definitions.lua `create_card_for_shop`, tag.lua
/// `store_joker_create`): a joker of its rarity, made free (`couponed`, card.lua
/// `Card:set_cost`) and the tag gone in its `Tag:yep` events, queued when that event runs:
/// behind the save. A Rare Tag
/// answers nothing when you own every rare (`self:nope()`: it goes, and the next tag is
/// asked). Entering a shop saves after the events of the tags that make or change the shop
/// as a whole (game.lua `Game:update_shop` queues `save_run` behind them: Rare, Uncommon, D6,
/// Voucher, Coupon), but before an edition tag acts on an ordinary card (its event queued
/// later, `apply_pending_edition_tags`). Not read: a run continued from a reroll's save keeps
/// the tag's card at full price and the tag held, read here as free. A card already free, or not a
/// joker of the tag's rarity, wasn't made by the tag held (more such tags than the row's
/// slots: it waits for the next reroll): it and the tags after it are kept. Returns how many of
/// the row's first cards were made so.
fn apply_pending_store_tags(g: &Value, row: &[&Value], tags: &mut Vec<String>, data: &GameData) -> usize {
    // the rares you own against every rare in the game (`G.P_JOKER_RARITY_POOLS[3]`)
    let mut rares: Vec<String> = area(g, "jokers").into_iter().map(center_key).filter(|k| data.center(k).and_then(|c| c.rarity) == Some(3)).collect();
    rares.sort();
    rares.dedup();
    let every_rare = rares.len() >= data.jokers().filter(|c| c.rarity == Some(3)).count();
    let (mut i, mut made) = (0, 0);
    while i < tags.len() && made < row.len() {
        let rarity = match tags[i].as_str() {
            "tag_rare" => 3,
            "tag_uncommon" => 2,
            _ => {
                i += 1;
                continue;
            }
        };
        if rarity == 3 && every_rare {
            tags.remove(i);
            continue;
        }
        let c = row[made];
        if c.at("ability.set").str() != Some("Joker")
            || c.at("ability.couponed").truthy()
            || data.center(&center_key(c)).and_then(|x| x.rarity) != Some(rarity)
        {
            break;
        }
        tags.remove(i);
        made += 1;
    }
    made
}

/// Edition tags turn shop jokers into Foil/Holo/Poly/Negative (and free) right *after*
/// the shop save, so the save still shows plain jokers and unused tags. Mirrors
/// `create_card_for_shop` → `store_joker_modify`: each edition-less joker takes the
/// first unused edition tag.
fn apply_pending_edition_tags(jokers: &mut [JokerCard], tags: &mut Vec<String>) {
    let edition_of = |t: &str| match t {
        "tag_negative" => Some(Edition::Negative),
        "tag_foil" => Some(Edition::Foil),
        "tag_holo" => Some(Edition::Holo),
        "tag_polychrome" => Some(Edition::Polychrome),
        _ => None,
    };
    for j in jokers.iter_mut().filter(|j| j.edition.is_none()) {
        let Some(i) = tags.iter().position(|t| edition_of(t).is_some()) else { break };
        let tag = tags.remove(i);
        j.pending_tag_edition = edition_of(&tag);
        j.cost = 0;
    }
}

fn caveats(g: &Value, screen: Screen) -> Vec<String> {
    let action = g.get("ACTION");
    if action.get("type").str() == Some("use_card") {
        return vec!["Saved the moment a pack was opened: its contents are not in the save.".into()];
    }
    match screen {
        Screen::Shop => vec![
            "Saved on entering the shop (or the last reroll). Anything bought, sold or used since then \
             is not reflected: shop cards may be gone, money and jokers may differ."
                .into(),
        ],
        s if s.in_blind() => vec![
            "Saved at the start of this hand or after the last discard. Consumables used since then \
             are not reflected."
                .into(),
        ],
        Screen::BlindSelect => vec!["Saved on reaching blind select. A pack opened from a skip tag is not in the save.".into()],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blind_amounts_match_game_tables() {
        assert_eq!(blind_amount(1, 1), 300.0);
        assert_eq!(blind_amount(8, 3), 200000.0);
        assert_eq!(blind_amount(0, 1), 100.0);
        // Ante 9 white: floor(50000*(1.6+0.75^1.2)) = 115405, cut to 2 significant digits.
        let a9 = blind_amount(9, 1);
        assert_eq!(a9, 110000.0);
    }

    fn synthetic_save() -> Value {
        crate::lua::parse(SYNTHETIC).unwrap()
    }

    const SYNTHETIC: &str = r#"return {["STATE"]=5,["VERSION"]="1.0.1o-FULL",["BACK"]={["name"]="Red Deck",},
            ["tags"]={[1]={["key"]="tag_foil",},[2]={["key"]="tag_double",},},
            ["BLIND"]={["name"]="",["chips"]=0,},
            ["GAME"]={["stake"]=8,["orbital_choices"]={[1]={["Big"]="Pair",},[2]={["Big"]="Flush",},},["dollars"]=12,["win_ante"]=8,["round"]=3,["chips"]=0,
              ["modifiers"]={["scaling"]=3,},["starting_params"]={["ante_scaling"]=1,},
              ["probabilities"]={["normal"]=1,},["used_vouchers"]={["v_grabber"]=true,},
              ["round_resets"]={["ante"]=2,["blind_choices"]={["Small"]="bl_small",["Big"]="bl_big",["Boss"]="bl_club",},
                ["blind_states"]={["Small"]="Defeated",["Big"]="Select",["Boss"]="Upcoming",},["blind_tags"]={["Big"]="tag_foil",},},
              ["current_round"]={["hands_left"]=4,["discards_left"]=3,["reroll_cost"]=5,
                ["ancient_card"]={["suit"]="Hearts",},["idol_card"]={["rank"]="Ace",["suit"]="Spades",["id"]=14,},},
              ["hands"]={["Pair"]={["level"]=2,["chips"]=25,["mult"]=3,["played"]=4,["played_this_round"]=0,["visible"]=true,},},},
            ["cardAreas"]={
              ["jokers"]={["cards"]={[1]={["save_fields"]={["center"]="j_green_joker",},["ability"]={["name"]="Green Joker",["set"]="Joker",["mult"]=3,["eternal"]=true,},["cost"]=4,["sell_cost"]=2,["edition"]={["type"]="holo",["holo"]=true,},},},["config"]={["card_limit"]=5,},},
              ["hand"]={["cards"]={},["config"]={["card_limit"]=8,},},
              ["consumeables"]={["cards"]={},["config"]={["card_limit"]=2,},},
              ["deck"]={["cards"]={[1]={["save_fields"]={["center"]="m_glass",["card"]="H_K",},["base"]={["value"]="King",["suit"]="Hearts",},["ability"]={["perma_bonus"]=5,["set"]="Enhanced",["played_this_ante"]=true,},["seal"]="Red",},},},
              ["shop_jokers"]={["cards"]={[1]={["save_fields"]={["center"]="j_jolly",},["ability"]={["name"]="Jolly Joker",["set"]="Joker",},["cost"]=3,},},},
            },}"#;

    #[test]
    fn the_bosses_met_are_read_from_the_games_table_and_steamoddeds() {
        let used = |table: &str| {
            let save = SYNTHETIC.replacen(r#"["GAME"]={"#, &format!(r#"["GAME"]={{["bosses_used"]={table},"#), 1);
            let mut b = from_value(&crate::lua::parse(&save).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap().bosses_used;
            b.sort();
            b
        };
        let met = vec![("bl_club".to_string(), 1), ("bl_hook".to_string(), 0), ("bl_wall".to_string(), 2)];
        // the game's own
        assert_eq!(used(r#"{["bl_hook"]=0,["bl_club"]=1,["bl_wall"]=2,}"#), met);
        // Steamodded's, one table for each kind of blind
        assert_eq!(used(r#"{["boss"]={["bl_hook"]=0,["bl_club"]=1,["bl_wall"]=2,},["small"]={["bl_small"]=3,},["big"]={["bl_big"]=3,},}"#), met);
        assert!(used("{}").is_empty());
    }

    #[test]
    fn forced_selection_is_a_place_among_playing_cards_even_with_twins() {
        let src = SYNTHETIC.replace(r#"["hand"]={["cards"]={}"#, r#"["hand"]={["cards"]={
            [1]={},[2]={base={value="King",suit="Hearts"}},
            [3]={base={value="King",suit="Hearts"},ability={forced_selection=true}}}"#);
        let s = from_value(&crate::lua::parse(&src).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap();
        assert_eq!(s.hand.len(), 2);
        assert_eq!(s.forced_selection, [1]);
    }

    #[test]
    fn reads_synthetic_save() {
        let s = from_value(&synthetic_save(), GameData::bundled(), Path::new("x"), None).unwrap();
        assert_eq!(s.screen, Screen::Shop);
        assert_eq!(s.stake, 8);
        assert_eq!(s.jokers[0].key, "j_green_joker");
        assert_eq!(s.jokers[0].edition, Some(Edition::Holo));
        assert!(s.jokers[0].eternal);
        assert_eq!(s.jokers[0].ability["mult"], 3);
        let k = &s.draw_pile[0];
        assert_eq!((k.rank, k.suit, k.enhancement, k.seal), (Rank::KING, Suit::Hearts, Some(Enhancement::Glass), Some(Seal::Red)));
        assert_eq!(k.perma_bonus, 5.0);
        assert!(k.played_this_ante);
        // Big blind on ante 2, purple+ scaling: 1000 * 1.5
        assert_eq!(s.blinds[1].target, 1500.0);
        assert_eq!(s.blinds[2].name, "The Club");
        assert_eq!(s.hand_levels["Pair"].level, 2);
        assert_eq!(s.round_targets.idol, Some((Rank::ACE, Suit::Spades)));
        // the hand an Orbital Tag at the Big Blind would level: this ante's, not the last one's
        assert_eq!((s.blinds[0].orbital_hand.as_deref(), s.blinds[1].orbital_hand.as_deref()), (None, Some("Flush")));
        // Foil tag lands on the shop joker; the Double tag stays.
        let shop = s.shop.unwrap();
        assert_eq!(shop.jokers[0].pending_tag_edition, Some(Edition::Foil));
        assert_eq!(shop.jokers[0].cost, 0);
        assert_eq!(s.tags, vec!["tag_double"]);
        assert_eq!((s.hand_size, s.round_hand_size_delta), (8, 0));
    }

    #[test]
    fn a_pack_has_the_shop_it_was_opened_in_behind_it_whatever_is_left_on_its_row() {
        // `STATE` 9 an Arcana pack, `PACK_INTERRUPT` the screen it goes back to: 5 the shop, 7 the
        // blind select (a tag's pack: the save has no shop areas). Fails if the shop is told by
        // its row having cards: a row bought empty still has its vouchers, packs and rerolls
        let read = |state: i64, from: &str, row: bool| {
            let mut text = SYNTHETIC.replace(r#"["STATE"]=5"#, &format!(r#"["STATE"]={state}"#)).replace(r#"["GAME"]={"#, &format!(r#"["GAME"]={{{from}"#));
            if !row {
                let (at, end) = (text.find(r#"["shop_jokers"]"#).unwrap(), text.rfind("},}").unwrap());
                text.replace_range(at..end, r#"["shop_jokers"]={["cards"]={},},["shop_vouchers"]={["cards"]={[1]={["save_fields"]={["center"]="v_grabber",},["ability"]={["set"]="Voucher",},["cost"]=10,},},},"#);
            }
            from_value(&crate::lua::parse(&text).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap().shop
        };
        let shop = r#"["PACK_INTERRUPT"]=5,"#;
        let empty = read(9, shop, false).expect("the shop behind the pack, its row empty");
        assert_eq!((empty.jokers.len(), empty.vouchers[0].key.as_str(), empty.reroll_cost), (0, "v_grabber", 5));
        assert_eq!(read(9, shop, true).expect("with a joker on its row").jokers[0].key, "j_jolly");
        assert!(read(9, r#"["PACK_INTERRUPT"]=7,"#, false).is_none(), "a tag's pack has none");
        assert!(read(5, "", false).is_some() && read(7, "", false).is_none());
    }

    #[test]
    fn green_decks_cash_out_is_read() {
        // Green Deck (back.lua `Back:apply_to_run`): $1 a discard left at the cash-out and no
        // interest (state_events.lua `G.FUNCS.evaluate_round`), whatever the rate or cap. Fails
        // if `modifiers.no_interest` isn't read, or a run without it pays none
        let green = SYNTHETIC.replace(r#"["modifiers"]={["scaling"]=3,}"#, r#"["modifiers"]={["scaling"]=3,["money_per_hand"]=2,["money_per_discard"]=1,["no_interest"]=true,}"#);
        let s = from_value(&crate::lua::parse(&green).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap();
        assert_eq!((s.money_per_hand, s.money_per_discard, s.no_interest), (2.0, 1.0, true));
        assert_eq!((s.interest(80.0, 2, 50), s.interest(25.0, 1, s.interest_cap)), (0, 0));
        let plain = from_value(&synthetic_save(), GameData::bundled(), Path::new("x"), None).unwrap();
        assert!(!plain.no_interest);
        assert_eq!((plain.interest(80.0, 1, 25), plain.interest(80.0, 2, 50)), (5, 20));
    }

    #[test]
    fn a_hand_size_change_that_lasts_the_round_isnt_a_fresh_rounds() {
        // in a blind: `limit` cards in hand now, a Juggle Tag's `temp`, the blind
        let read = |limit: i64, temp: Option<i64>, blind: &str, disabled: bool, state: i64| {
            let text = SYNTHETIC
                .replace(r#"["STATE"]=5"#, &format!(r#"["STATE"]={state}"#))
                .replace(r#"["card_limit"]=8"#, &format!(r#"["card_limit"]={limit}"#))
                .replace(r#"["round_resets"]={"#, &temp.map_or(r#"["round_resets"]={"#.to_string(), |t| format!(r#"["round_resets"]={{["temp_handsize"]={t},"#)))
                .replace(r#"["BLIND"]={["name"]="","#, &format!(r#"["BLIND"]={{["name"]="B",["config_blind"]="{blind}",["disabled"]={disabled},"#));
            let s = from_value(&crate::lua::parse(&text).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap();
            (s.hand_size, s.round_hand_size_delta)
        };
        // two Juggle Tags: 14 cards this round, 8 the next
        assert_eq!(read(14, Some(6), "bl_small", false, 1), (8, 6));
        // The Manacle: one card less while it's on
        assert_eq!(read(7, None, "bl_manacle", false, 1), (8, -1));
        assert_eq!(read(8, None, "bl_manacle", true, 1), (8, 0));
        assert_eq!(read(13, Some(6), "bl_manacle", false, 2), (8, 5));
        // the vanilla save on the cash-out screen is written before The Manacle is defeated
        assert_eq!(read(7, None, "bl_manacle", false, 8), (8, -1));
    }

    /// The synthetic shop save with these tags held, this card row (Lua `cards` entries), these
    /// owned jokers' keys and these `GAME` fields.
    fn shop_save(tags: &[&str], row: &[(&str, &str, i64, bool)], owned: &[&str], game: &str) -> RunState {
        let lua_list = |items: Vec<String>| items.iter().enumerate().map(|(i, x)| format!("[{}]={x},", i + 1)).collect::<String>();
        let tags = lua_list(tags.iter().map(|t| format!(r#"{{["key"]="{t}",}}"#)).collect());
        let card = |key: &str, set: &str, cost: i64, couponed: bool| {
            format!(r#"{{["save_fields"]={{["center"]="{key}",}},["ability"]={{["set"]="{set}",["couponed"]={couponed},}},["cost"]={cost},}}"#)
        };
        let row = lua_list(row.iter().map(|&(k, set, cost, c)| card(k, set, cost, c)).collect());
        let owned = lua_list(owned.iter().map(|k| card(k, "Joker", 1, false)).collect());
        let text = SYNTHETIC
            .replace(r#"["tags"]={[1]={["key"]="tag_foil",},[2]={["key"]="tag_double",},},"#, &format!(r#"["tags"]={{{tags}}},"#))
            .replace(r#"["GAME"]={"#, &format!(r#"["GAME"]={{{game}"#))
            .replace(r#"["shop_jokers"]={["cards"]={[1]={["save_fields"]={["center"]="j_jolly",},["ability"]={["name"]="Jolly Joker",["set"]="Joker",},["cost"]=3,},},},"#,
                &format!(r#"["shop_jokers"]={{["cards"]={{{row}}},}},["shop_booster"]={{["cards"]={{{}}},}},["shop_vouchers"]={{["cards"]={{{}}},}},"#,
                    card("p_arcana_normal_1", "Booster", 4, false), card("v_grabber", "Voucher", 10, false)))
            .replace(r#"["jokers"]={["cards"]={[1]={["save_fields"]={["center"]="j_green_joker",},["ability"]={["name"]="Green Joker",["set"]="Joker",["mult"]=3,["eternal"]=true,},["cost"]=4,["sell_cost"]=2,["edition"]={["type"]="holo",["holo"]=true,},},},"#,
                &format!(r#"["jokers"]={{["cards"]={{{owned}}},"#));
        from_value(&crate::lua::parse(&text).unwrap(), GameData::bundled(), Path::new("x"), None).unwrap()
    }

    fn row_costs(s: &RunState) -> Vec<i64> {
        let shop = s.shop.as_ref().unwrap();
        shop.jokers.iter().map(|j| j.cost).chain(shop.other_cards.iter().map(|c| c.cost)).collect()
    }

    #[test]
    fn a_free_card_can_be_paid_for_in_debt_and_a_priced_one_down_to_credit_cards_limit() {
        // button_callbacks.lua `can_buy`: `cost > dollars - bankrupt_at and cost > 0` is refused
        let run = |cards: usize, dollars: f64| {
            let mut r = shop_save(&[], &[], &vec!["j_credit_card"; cards], "");
            r.dollars = dollars;
            r
        };
        assert!(run(0, -13.0).can_pay(0, None) && !run(0, -13.0).can_pay(1, None));
        assert!(run(0, 5.0).can_pay(5, None) && !run(0, 4.0).can_pay(5, None));
        assert!(run(1, -15.0).can_pay(5, None) && !run(1, -16.0).can_pay(5, None));
        // two of them (Showman) lend $40; one sold first, or debuffed, lends nothing
        let mut two = run(2, -30.0);
        two.jokers.iter_mut().for_each(|j| j.sell_value = 2);
        assert!(two.can_pay(10, None) && !two.can_pay(11, None) && !two.can_pay(5, Some(0)));
        two.jokers[1].debuff = true;
        assert!(!two.can_pay(5, None));
        // a sale before the buy pays its money first
        two.dollars = -17.0;
        assert!(!two.can_pay(5, None) && !two.can_pay(5, Some(0)) && two.can_pay(5, Some(1)));
    }

    #[test]
    fn a_rare_or_uncommon_tag_held_in_a_shop_save_made_the_rows_first_joker_free() {
        let row = [("j_order", "Joker", 8, false), ("j_blueprint", "Joker", 10, false)];
        // a reroll's save with two Rare Tags held (and a Double Tag): each made one of the
        // row's two rares
        let s = shop_save(&["tag_rare", "tag_rare", "tag_double"], &row, &[], "");
        assert_eq!(row_costs(&s), vec![0, 0]);
        assert_eq!(s.tags, vec!["tag_double"]);
        // a third waits for the next new card (a reroll); the tags are asked in the order held
        let s = shop_save(&["tag_rare", "tag_juggle", "tag_rare", "tag_rare"], &row, &[], "");
        assert_eq!((row_costs(&s), s.tags), (vec![0, 0], vec!["tag_juggle".to_string(), "tag_rare".to_string()]));
        // an Uncommon Tag makes an uncommon; a common first in the row wasn't made by a tag
        let s = shop_save(&["tag_uncommon"], &[("j_hack", "Joker", 6, false), ("j_jolly", "Joker", 3, false)], &[], "");
        assert_eq!((row_costs(&s), s.tags), (vec![0, 3], vec![]));
        let s = shop_save(&["tag_uncommon"], &[("j_jolly", "Joker", 3, false), ("j_hack", "Joker", 6, false)], &[], "");
        assert_eq!((row_costs(&s), s.tags), (vec![3, 6], vec!["tag_uncommon".to_string()]));
        // a card already free (`couponed`, its cost not yet zeroed here) is one a tag made and
        // left: the tag held hasn't acted on this row, nothing is made free
        let s = shop_save(&["tag_rare"], &[("j_order", "Joker", 8, true), ("j_blueprint", "Joker", 10, false)], &[], "");
        assert_eq!((row_costs(&s), s.tags), (vec![8, 10], vec!["tag_rare".to_string()]));
        // owning every rare, a Rare Tag gives nothing and goes; the next tag makes the card
        let rares: Vec<&str> = GameData::bundled().jokers().filter(|c| c.rarity == Some(3)).map(|c| c.key.as_str()).collect();
        let s = shop_save(&["tag_rare", "tag_uncommon"], &[("j_hack", "Joker", 6, false), ("j_jolly", "Joker", 3, false)], &rares, "");
        assert_eq!((row_costs(&s), s.tags), (vec![0, 3], vec![]));
    }

    #[test]
    fn d6_coupon_and_voucher_tags_held_in_a_shop_save_are_the_next_shops() {
        // entering a shop saves after these act (game.lua `Game:update_shop`), and each acts
        // once a shop: one held in a shop save waits for the next shop, whatever this shop's
        // flags say (`shop_d6ed`, `shop_free`: set by the one that acted)
        let row = [("j_jolly", "Joker", 3, false), ("c_fool", "Tarot", 3, false)];
        let s = shop_save(&["tag_d_six", "tag_coupon", "tag_voucher"], &row, &[], r#"["shop_d6ed"]=true,["shop_free"]=true,"#);
        let shop = s.shop.as_ref().unwrap();
        assert_eq!((row_costs(&s), shop.boosters[0].cost, shop.reroll_cost), (vec![3, 3], 4, 5));
        assert_eq!(s.tags, vec!["tag_d_six", "tag_coupon", "tag_voucher"]);
    }
}
