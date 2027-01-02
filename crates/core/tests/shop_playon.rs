//! A shop option played on against leaving the shop, for judging what the shop ranking says
//! about spending (gap 17 in docs/design.md, measured with it 2026-10-24). From a saved shop
//! state: the option taken (a joker from the shop, a reroll, a pack, a tarot, or a sequence of
//! them, `a+b+c`, played in order in this shop: "buy A, sell B, buy C") and then, since
//! 2026-12-04, the rest of this shop shopped by the policy below (its jokers still on screen at
//! their prices, its rerolls from the price the option left: a reroll the option made counts,
//! its unbought cards stay on screen), or not (leaving walks out, as the advice's "leave"
//! means; before 2026-12-04 every option walked out after itself, so a $4 pack at $104 never
//! rerolled there), then the shops up to the next ante's boss played by one fixed policy in
//! both branches, the same
//! shop cards for both and every branch's rounds dealt from its deck in one fixed order, the
//! advice's sorted deck (paired; since 2026-11-19, before it the save's draw pile), each branch's chances at this ante's boss and the next ante's
//! boss simulated by `whatif` (the engine's rounds; which boss the save doesn't say, so each round
//! meets one the game could draw, `advise::next_boss_pool`: Ante 8's are its finishers): since 2026-12-03 on the rounds before
//! each boss played one after another on the boards the branch held at each (`whatif::chained`:
//! a Green Joker bought now meets the boss grown by the blinds before it, Ice Cream melted by
//! them, Popcorn and a perishable's rounds counted down at each round's end; docs/design.md gap
//! 28), every round played, a lost one too, so each boss's own chance is over every run as before. A
//! verdict goes by the run's chance to be alive after the last of them (since 2027-01-02, H139; before
//! it the product of the two bosses' own chances, which left out a blind lost before one, Mr. Bones'
//! save, and squared Ante 8's): every round up to it beaten, or the one he saves;
//! `BAV_PLAYON_ALONE=1` reads each boss from the board held at it alone, as the judge did
//! before (its cache rows apart). The policy still picks on each board's chances read alone
//! (`Judge::aim`), the same heuristic in both branches. Money with the game's interest and
//! the blinds' rewards, each rental's $3 rent off at each round's end, an Investment Tag's $25 with the
//! next boss beaten; a Credit Card lends, and Chaos the Clown gives its free reroll, until a perishable
//! one's rounds run out (`Held::works`). It shares the engine with the advice, not its valuation: the jokers are
//! held, not valued; each board picked on one set of rounds and scored on another, 400
//! rounds, so a pick's own noise isn't counted as its gain. The policy is a heuristic: in each shop, buy the joker that most raises
//! the boss's chance ahead (this ante's × the next ante's, at least 3 wins in its rounds, before this boss), in a free slot or
//! for the joker whose sale leaves the most, rerolling up to 3 times; "spend" buys and rerolls
//! while it can pay, "cap" keeps the interest cap (buys below it only for 5 points or more,
//! pays for rerolls only above it); a free reroll (Chaos the Clown's: `Here::row_now`) is taken
//! by both at any money, after what they'd buy, as the game lets you (until 2026-12-25 "cap" took
//! none below the cap, and "spend" none in debt). Each round pays its blind's reward, the interest on the money held
//! before it, and what a round won pays on the board the branch holds then, as the advice
//! measures a board's round money (`whatif`'s `Money::per_round_after` with its rent added back:
//! the mean over this ante's three plain blinds' rounds won of scoring, discards, the round's end
//! with the jokers' money, hands and discards left, plus Egg's sell value and To the Moon's
//! interest; on the rounds the policy picks by, memoised with their chances; a board's money
//! within the noise of yours is yours, `money_difference`). To the Moon's interest comes once,
//! in the interest rate of the board held (card.lua `Card:add_to_deck` raises
//! `G.GAME.interest_amount`, which the save's `interest_amount` holds), not in the round's money.
//! Not counted:
//! editions, packs, planets and tarots in later shops, vouchers but Seed Money's and Money
//! Tree's cap and the round's hand, discard or hand size (Grabber, Nacho Tong, Wasteful,
//! Recyclomancy, Paint Brush, Palette: in every round the branch plays from the shop it's bought in), skips, stickers on the jokers the judge draws (the shops ahead's, a reroll's or a Buffoon pack's: none is a rental, though from stake 8 3 in 10 are, common_events.lua `create_card`), a boss's rule in a round's money (each round paid at this ante's
//! plain blinds' rate), anything after the next ante's boss (the money left there is printed).
//!
//! A tarot or spectral (bought, picked from a pack, made by The Emperor or copied by The Fool) is
//! used at once (one you hold or buy that needs a hand: in the next blind, below), as the advice uses
//! it (`advise::TarotValue`, the shop's own analysis): a card
//! effect on the deck the advice's target race left (its sampled hands' decks, one per trial:
//! the hand you'd hold it in, not any card in the deck), Sigil, Ouija, Immolate, Familiar, Grim
//! and Incantation on the decks it valued them by, Ouija's hand size; the rest by the game's own
//! effect (card.lua `Card:use_consumeable`, `Card:can_use_consumeable`): The Hermit's and
//! Temperance's money, Judgement's, Wraith's and The Soul's joker (into a full row only after a sale,
//! made before anyone sees the joker: the option's, `sell:j_joker+tarot:c_judgement`, or with none
//! named, for a card a pack bought here deals or The Emperor makes and in code before a8cc104, the one
//! that leaves the most; what comes is kept, or sold where the row does better without
//! it; Wraith takes the sale's money with the rest), The Wheel of Fortune's, Hex's and
//! Ectoplasm's edition on a random joker without one (Hex destroying the rest, Ectoplasm −1 hand
//! size), Ankh's copy, Black Hole's levels, The High Priestess's 2 random planets, The Emperor's
//! 2 random tarots (each used when the advice values it above ×1.00, else sold for $1) up to the
//! consumable slots you have free. An Arcana or Spectral pack (`arcana:` / `spectral:`) shows
//! its cards drawn from the game's pool (not one you hold, Omen Globe's spectral in an Arcana
//! pack, The Soul and Black Hole at the game's 0.3%), and its pick is the advice's (the card it
//! values most by Ante 8, `TarotValue::long_mult`, The Soul and Black Hole as if on offer in this shop
//! (`Judge::tarot`), none below ×1.00, nor a card that makes a joker for a row full only since the
//! save (`Judge::worth_using`): the skip; the advice's own
//! skip is `SkipPack`'s worth, above 1 with Red Card, and it counts no Mega pack's second pick,
//! which this plays), used as above.
//! Only a use the game allows is played (`Judge::cant_use`, `use_card`): one without its free slot,
//! a joker it can go on, a card for The Fool to copy or a card in hand worth using it on leaves the
//! board, the slots and the last card used as they were, and an option that names it isn't judged.
//! A card you hold that goes on cards, on a screen that deals no hand (the shop, a Buffoon, Celestial
//! or Standard pack), and one bought from the shop wait for a blind, in a slot (`Judge::as_usable`):
//! used on the hands you'd hold once the rest of this shop is shopped, before the next blind's cash.
//! So the rest of the shop is picked on your deck as it is, which leaves out what a player knows is
//! coming (a heuristic: the hand it will be used on isn't known in the shop, and a policy that saw the
//! trial's own would be picking on what it can't know). Not one The Emperor makes or The Fool copies
//! there: it's used at once, so the shop is picked on the deck it leaves.
//! A use the advice doesn't simulate (Medium's Purple Seal, a tarot it gives no deck) can't be
//! played: the option says so and isn't judged. Not counted: a held tarot saved for a better
//! moment (used at once here, or in the next blind), a second deck change on a first that destroyed or added cards
//! (one that turned up in a pack is counted as not played, one the option names leaves it
//! unjudged), a tarot's sell value but The Emperor's, a perishable joker on offer perishing.
//!
//! Slow (a board with full slots tries every swap):
//! `BAV_PLAYON=list.txt cargo test --release --test shop_playon -- --ignored --nocapture`, a
//! list of lines `<state.jkr> <option>`: `joker:<key>[:<edition>]`, `reroll`, `skip` and
//! `pick:<key>[:<edition>]` (with a pack open: nothing taken from it, or a joker, free, into a full
//! row after the sale that makes room, `sell:j_joker+pick:j_blueprint`; a planet or
//! tarot picked is `planet:` or `tarot:` at $0; a shop item behind the pack follows the pick,
//! `pick:j_joker+voucher:v_grabber:10`), `held:<key>` (a consumable you hold, used now), `pack:<jokers>:<price>[:<picks>]`
//! (a Buffoon pack), `celestial:<planets>:<price>[:<picks>]` (a Celestial pack, the best one picked, a Mega
//! pack's two: the hands they level counted for the rest of the branch), `planet:<hand>:<price>`, `tarot:<key>[:<price>]`
//! (a tarot or spectral from the shop, used at once, or in the next blind where it needs a hand), `arcana:<tarots>:<price>[:<picks>]`,
//! `spectral:<cards>:<price>[:<picks>]`, `voucher:<key>:<price>` (Seed Money, Money Tree, Grabber,
//! Nacho Tong, Wasteful, Recyclomancy, Paint Brush, Palette),
//! `sell:<key>[:<place in your row, from 1>]` (an eternal can't be sold), any of these joined by
//! `+` (`sell:j_joker+joker:j_hanging_chad+joker:j_photograph`: each step paid from what the
//! steps before left as the game lets it (`save::payable`: a free one whatever is owed, else
//! down to $0, −$20 for each Credit Card still held), a joker the shop's card of that key
//! still on screen (gone once bought, replaced by a reroll; not there, or no room in a full row
//! of eternals: not played), a sale at the save's sell value, a later step's pack or
//! tarot drawn apart from the first's; `?` before each of its last steps: what the other side of a
//! move takes, done too where it still can be (`each_first`); a sequence is cached as its own option), `leave` (the
//! money you hold played on through the shops ahead, from your
//! board's chances), `money` (the same with this shop's rerolls first, not its cards on
//! screen); `leave` also last in a sequence (walking out after its steps), else both only alone, with
//! "spend8", rerolling up to 8 times a shop as the advice's money walk may;
//! each option but leaving is played twice, the second time walking out after it (`+leave`: what
//! it's worth without the rest of the shop, beside leaving, which shops nothing here);
//! `BAV_PLAYON_PACE`: four policies more, for how fast money past the cap is best spent: "0then8",
//! "1then8" and "3then8" pay for up to 0, 1 or 3 rerolls a shop before this ante's boss and up to 8
//! after it, "never" for none (each buys what "spend" would);
//! `BAV_PLAYON_TRIALS` (24), `BAV_PLAYON_SIMS` (150); `BAV_PLAYON_LEGS`: each trial's chances at
//! both bosses, the rerolls it made in this shop, and each branch's jokers and money at each round ahead; `BAV_PLAYON_SHOW`: each deck change a
//! tarot makes, and your board's chances on that deck (to check against `whatif --card`).
//!
//! `shop_judge`: a change's moved top picks judged by this, from two runs of `shop_picks.rs`
//! (before and after the change).

#[path = "shop_picks.rs"]
mod shop_picks;
use shop_picks::stamp;

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use balatro_advisor::engine::consumable::{GUARANTEED_EDITION, card_outcomes, creates_joker, needs_hand};
use balatro_advisor::engine::joker::Joker;
use balatro_advisor::model::{Card, Edition};
use balatro_advisor::{advise, data::GameData, save, whatif};

/// The rounds a branch's boards are scored on
const SCORE_SIMS: usize = 400;
/// A rental's rent at each round's end (card.lua `Card:calculate_rental`, `G.GAME.rental_rate`)
const RENT: f64 = 3.0;
/// The side stream a held joker is drawn again on
const SIDE: u64 = 0x5eed_51de;

/// A seeded stream for the shops' cards (splitmix64)
struct Stream(u64);

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream(seed ^ 0x9e37_79b9_7f4a_7c15)
    }
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.unit() * n as f64) as usize).min(n.saturating_sub(1))
    }
}

#[derive(Clone)]
struct Held {
    key: String,
    /// its edition, as `whatif` names one ("foil", "holo", "poly", "negative")
    ed: Option<&'static str>,
    sell: i64,
    eternal: bool,
    /// a rental: $3 at each round's end (`RENT`)
    rental: bool,
    /// a charged Invisible Joker: its sale copies another joker into the row (`Judge::copies`)
    copies: bool,
    /// the rounds a perishable one still works (0: perished, or debuffed in the save), counted down at
    /// each round's end; none for one that lasts
    left: Option<i64>,
}

impl Held {
    /// whether it does what it does while held: lends (Credit Card), gives its free reroll (Chaos the
    /// Clown). One that perished is off the deck (card.lua `Card:set_debuff`)
    fn works(&self) -> bool {
        self.left != Some(0)
    }

    /// a round's end for a perishable (card.lua `Card:calculate_perishable`)
    fn round_over(&mut self) {
        self.left = self.left.map(|n| (n - 1).max(0));
    }

    /// the copy the game makes of it (common_events.lua `copy_card`): as it is, but a Negative one's
    /// has no edition, and sells for what it's then worth (card.lua `Card:set_cost`: half its price, the
    /// edition's $5 off it, what it has gained on top kept; a rental's price is $1 either way). Scored
    /// as Negative still, sale value and slot: a row is named to `whatif` by key and edition (`spec`),
    /// which can't say a copy of yours has none (no saved shop holds the two it takes)
    fn copied(&self, price: i64) -> Held {
        let half = |cost: i64| (cost / 2).max(1);
        match self.ed {
            Some("negative") => Held { ed: None, sell: if self.rental { self.sell } else { (self.sell - half(price + 5) + half(price)).max(1) }, ..self.clone() },
            _ => self.clone(),
        }
    }

    /// the joker as `whatif` names it, with its edition
    fn spec(&self) -> String {
        self.ed.map_or_else(|| self.key.clone(), |e| format!("{}:{e}", self.key))
    }
}

fn negative(c: &save::ItemCard) -> bool {
    c.edition == Some(Edition::Negative)
}

fn ed_name(e: Edition) -> &'static str {
    match e {
        Edition::Foil => "foil",
        Edition::Holo => "holo",
        Edition::Polychrome => "poly",
        Edition::Negative => "negative",
    }
}

/// A branch's board besides its jokers: the hands a planet levelled up (once each time named),
/// the deck a tarot changed (none: yours as it is), the hand size a spectral took away or a
/// voucher added, the hands and discards a round a voucher added
#[derive(Clone, Default)]
struct Rest {
    lv: Vec<String>,
    deck: Option<Vec<Card>>,
    size: i64,
    hands: i64,
    discards: i64,
}

/// Key for a branch's board besides its jokers: (sorted hand levels, deck hash, (size, hands, discards))
type RestKey = (Vec<String>, u64, (i64, i64, i64));

/// Key for a branch's board: (joker specs, sorted hand levels, deck hash, (size, hands, discards))
type BoardKey = (Vec<String>, Vec<String>, u64, (i64, i64, i64));

/// Lazily populated simulation results for one board at a fixed `(sims, seed)`:
/// this ante's boss, the next ante's boss (or last upcoming blind at the win ante), and round money
/// before rent. Each is computed only when requested.
#[derive(Default, Clone, Copy)]
struct MemoVals {
    this_boss: Option<f64>,
    next_boss: Option<f64>,
    round_money: Option<f64>,
}

type Memo = Mutex<HashMap<BoardKey, MemoVals>>;

/// `Bosses` on the rounds played one after another, memoised by (the
/// jokers at each round, the hands levelled up, the deck changed, the round: hand size, hands,
/// discards)
type ChainMemo = Mutex<HashMap<(Vec<Vec<String>>, Vec<String>, u64, (i64, i64, i64)), Bosses>>;

/// What a branch's rounds come to (`Judge::bosses`): each boss's own chance, whatever the rounds before
/// it did (this ante's, the next ante's: at the win ante the same one), and the run's chances to be
/// alive after each (`Branch::alive`)
type Bosses = ((f64, f64), (f64, f64));

/// Whether a branch's bosses are read from the board it holds at each boss alone (`BAV_PLAYON_ALONE`
/// set: the judge before 2026-12-03, every blind ahead from your board as it is, docs/design.md
/// gap 28) rather than from the rounds before it played on the boards the branch held
fn alone() -> bool {
    std::env::var_os("BAV_PLAYON_ALONE").is_some_and(|v| !v.is_empty() && v != "0")
}

/// The Spectrals no pool holds: a pack's card is one only on a roll of its own (game.lua's `hidden`)
const HIDDEN: [&str; 2] = ["c_soul", "c_black_hole"];

/// `run` with `HIDDEN` on offer: in the shop, or in the open pack where there is none
fn with_the_hidden(run: &save::RunState, data: &GameData) -> save::RunState {
    let mut run = run.clone();
    let cards = HIDDEN.iter().filter_map(|k| data.center(k)).map(|c| serde_json::from_value(serde_json::json!({"key": c.key, "name": c.name, "set": c.set, "cost": c.cost, "edition": null, "card": null})).expect("an item"));
    match run.shop.as_mut() {
        Some(s) => s.other_cards.extend(cards),
        None => run.open_pack.extend(cards),
    }
    run
}

struct Judge {
    run: save::RunState,
    data: &'static GameData,
    sims: usize,
    /// reusable `whatif::Session` per unique `Rest` (caches current-board setup, arrangement, and
    /// plain-round money baseline across all candidate plans on that `Rest`)
    sessions: Mutex<HashMap<RestKey, Arc<whatif::Session<'static>>>>,
    /// prepared plans (jokers resolved and arranged once per unique board)
    plans: Mutex<HashMap<BoardKey, Arc<whatif::PreparedPlan>>>,
    /// the chances and round money the policy picks by, and the ones a branch's boards are scored
    /// on (another seed, more rounds: a pick's own noise isn't counted as its gain)
    memo: Memo,
    scored: Memo,
    chained: ChainMemo,
    /// cached initial board boss chances `(b0, n0)` for this state
    b0_n0: OnceLock<(f64, f64)>,
    /// cached leaving branches `(policy_name, trial) -> Branch` shared across options on this state
    leave_cache: Mutex<HashMap<(&'static str, usize), Branch>>,
    /// the shop pool by rarity (1 Common, 2 Uncommon, 3 Rare): key, price
    pool: [Vec<(String, i64)>; 4],
    boss: String,
    boss_reward: i64,
    /// your joker slots without the Negatives you hold (each of them adds one: card.lua
    /// `Card:add_to_deck`)
    base_slots: i64,
    /// how the advice values each tarot and spectral on this shop (`analyze`'s `tarots`), computed
    /// lazily only when an option reads tarot values
    tarots: OnceLock<Vec<advise::TarotValue>>,
    /// the same for The Soul and Black Hole (`Judge::tarot`)
    hidden: OnceLock<Vec<advise::TarotValue>>,
    /// the deck those values changed (`advise`'s fresh deck: the full deck in its fixed order)
    fresh: Vec<Card>,
    /// the hands a random planet levels (a secret hand's once played)
    planets: Vec<String>,
    /// your jokers as the save holds them
    held: Vec<Held>,
}

impl Judge {
    /// The same, on rounds of their own: what a branch's board is scored on
    fn score(&self, js: &[Held], r: &Rest) -> (f64, f64) {
        let b = self.this_boss_on(&self.scored, js, r, SCORE_SIMS, 0x5c0e);
        let n = self.next_boss_on(&self.scored, js, r, SCORE_SIMS, 0x5c0e);
        (b, n)
    }

    /// What a round won pays on a board of these jokers besides its reward and interest, before
    /// rent (the module's doc), on the policy's rounds
    fn round_money(&self, js: &[Held], r: &Rest) -> f64 {
        let (key, rk) = Self::board_key(js, r);
        if let Some(m) = self.memo.lock().unwrap().get(&key).and_then(|v| v.round_money) {
            return m;
        }
        let session = self.session_for(r, &rk);
        let plan = self.prepared_for(&key, &session);
        let o = session.plan_money(&plan, self.sims, 42);
        let m = o.per_round_after + o.rent_after;
        self.memo.lock().unwrap().entry(key).or_default().round_money = Some(m);
        m
    }

    /// What a memo keys a branch's board besides its jokers: the hands levelled up, the deck
    /// changed (a hash; 0 for yours), the round (hand size, hands, discards)
    fn rest_key(r: &Rest) -> RestKey {
        let mut levels = r.lv.clone();
        levels.sort();
        let deck = r.deck.as_ref().map_or(0, |d| {
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{d:?}").hash(&mut h);
            h.finish() | 1
        });
        (levels, deck, (r.size, r.hands, r.discards))
    }

    fn board_key(js: &[Held], r: &Rest) -> (BoardKey, RestKey) {
        let keys: Vec<String> = js.iter().map(Held::spec).collect();
        let rk = Self::rest_key(r);
        let key = (keys, rk.0.clone(), rk.1, rk.2);
        (key, rk)
    }

    fn session_for(&self, r: &Rest, rk: &RestKey) -> Arc<whatif::Session<'static>> {
        if let Some(s) = self.sessions.lock().unwrap().get(rk) {
            return Arc::clone(s);
        }
        let s = Arc::new(whatif::Session::owned(self.run_for(r), self.data));
        let mut map = self.sessions.lock().unwrap();
        Arc::clone(map.entry(rk.clone()).or_insert(s))
    }

    fn prepared_for(&self, key: &BoardKey, session: &whatif::Session<'static>) -> Arc<whatif::PreparedPlan> {
        if let Some(p) = self.plans.lock().unwrap().get(key) {
            return Arc::clone(p);
        }
        let plan = whatif::Plan { jokers: Some(key.0.clone()), ..Default::default() };
        let p = Arc::new(session.prepare(&plan).expect("whatif"));
        let mut map = self.plans.lock().unwrap();
        Arc::clone(map.entry(key.clone()).or_insert(p))
    }

    fn this_boss_on(&self, memo: &Memo, js: &[Held], r: &Rest, sims: usize, seed: u64) -> f64 {
        let (key, rk) = Self::board_key(js, r);
        if let Some(b) = memo.lock().unwrap().get(&key).and_then(|v| v.this_boss) {
            return b;
        }
        let session = self.session_for(r, &rk);
        let plan = self.prepared_for(&key, &session);
        let b = session.plan_blind_odds(&plan, &self.boss, sims, seed).map_or(1.0, |o| o.p_win);
        let mut map = memo.lock().unwrap();
        let entry = map.entry(key).or_default();
        entry.this_boss = Some(b);
        if session.blind_is_last(&self.boss) {
            entry.next_boss = Some(b);
        }
        b
    }

    fn next_boss_on(&self, memo: &Memo, js: &[Held], r: &Rest, sims: usize, seed: u64) -> f64 {
        let (key, rk) = Self::board_key(js, r);
        if let Some(n) = memo.lock().unwrap().get(&key).and_then(|v| v.next_boss) {
            return n;
        }
        let session = self.session_for(r, &rk);
        let plan = self.prepared_for(&key, &session);
        let n = session.plan_last_odds(&plan, sims, seed).map_or(0.0, |o| o.p_win);
        let mut map = memo.lock().unwrap();
        let entry = map.entry(key).or_default();
        entry.next_boss = Some(n);
        if session.blind_is_last(&self.boss) {
            entry.this_boss = Some(n);
        }
        n
    }

    /// A branch's two bosses, as its boards are scored (`score`'s rounds and seed): `legs` the
    /// jokers it holds at each round ahead (this ante's blinds still to come, its boss, the next
    /// ante's Small and Big Blind and its boss: `whatif::chained_rounds`), each boss read on the
    /// rounds before it played one after another on those boards (`whatif::chained`: what a round
    /// does to the jokers, its end's steps included, carried into the next; a joker the shops
    /// between bought comes fresh), or with `alone()` from the board held at it alone
    fn bosses(&self, legs: &[Vec<Held>], r: &Rest, at_boss: usize) -> Bosses {
        if alone() {
            let (b, n) = (self.score(&legs[at_boss], r).0, self.score(legs.last().expect("a leg"), r).1);
            return ((b, n), (b, if self.last_ante() { b } else { b * n }));
        }
        let specs: Vec<Vec<String>> = legs.iter().map(|l| l.iter().map(Held::spec).collect()).collect();
        let (levels, deck, size) = Self::rest_key(r);
        let key = (specs, levels, deck, size);
        if let Some(v) = self.chained.lock().unwrap().get(&key) {
            return *v;
        }
        let o = whatif::chained(&self.run_for(r), self.data, &key.0, SCORE_SIMS, 0x5c0e).expect("chained");
        assert_eq!(o.boss, at_boss, "the chained rounds' boss is the judge's");
        let boss = o.rounds[o.boss].1;
        // (at the win ante no next ante: its boss, as `on` reads `whatif`'s last blind)
        let v = ((boss, o.next_boss.map_or(boss, |k| o.rounds[k].1)), (o.through[o.boss], o.through[o.next_boss.unwrap_or(o.boss)]));
        self.chained.lock().unwrap().insert(key, v);
        v
    }

    /// The run a branch's board is played on: the hands levelled up, the deck changed, in its
    /// fixed order, the hand size, the hands and discards a round
    fn run_for(&self, r: &Rest) -> save::RunState {
        let mut run = self.run.clone();
        for h in &r.lv {
            if let Some(l) = run.hand_levels.get_mut(h) {
                l.level += 1;
                l.chips += l.l_chips;
                l.mult += l.l_mult;
            }
        }
        // every branch on its deck in the fixed order, yours unchanged too: the rounds are dealt
        // from the deck's order, so a change of one card keeps the rest of the rounds the same
        // (on the save's order, the 1RVL49LQ a4-r8 shop's next ante read 0.007, on the same deck
        // in the fixed order 0.028: the pairing was lost). In a shop every card is in the deck.
        run.draw_pile = r.deck.as_ref().unwrap_or(&self.fresh).clone();
        run.hand.clear();
        run.discard_pile.clear();
        run.hand_size = (run.hand_size + r.size).max(1);
        run.round_hands = (run.round_hands + r.hands).max(1);
        run.round_discards = (run.round_discards + r.discards).max(0);
        run
    }

    /// Whether this ante's boss ends the run
    fn last_ante(&self) -> bool {
        advise::next_boss_pool(&self.run, self.data).is_none()
    }

    fn max_aim(&self, boss_done: bool) -> f64 {
        if boss_done {
            1.0
        } else if self.sims == 0 {
            f64::INFINITY
        } else {
            (3.0 / self.sims as f64).max(1.0)
        }
    }

    /// What the policy plays for: both bosses on score before this ante's, then the next ante's. Mr.
    /// Bones' save isn't in it, so it can sell him while he'd still save a round, and for his price after
    /// the rounds have used him up; counting his save at each boss helped on one shop and hurt on
    /// another, where a blind before the boss takes it (H139)
    /// (a next ante hopeless on every board, under 3 wins in the policy's rounds, counts that
    /// much, as the shop ranking's floor does: else no joker would be bought for this boss)
    fn aim(&self, js: &[Held], r: &Rest, boss_done: bool) -> f64 {
        self.aim_if(js, r, boss_done, |_| true).expect("unbounded aim")
    }

    /// Exact branch-and-bound `aim`: evaluates `this_boss` first when `!boss_done` and skips the
    /// slower `next_boss` simulation whenever `this_boss == 0.0` (exact result `0.0`) or `this_boss`
    /// alone (an exact upper bound on `aim` for `sims >= 3`) cannot satisfy the monotone predicate
    /// `can_win`.
    fn aim_if(&self, js: &[Held], r: &Rest, boss_done: bool, can_win: impl Fn(f64) -> bool) -> Option<f64> {
        if boss_done {
            let n = self.next_boss_on(&self.memo, js, r, self.sims, 42);
            return can_win(n).then_some(n);
        }
        let b = self.this_boss_on(&self.memo, js, r, self.sims, 42);
        if b == 0.0 && self.sims > 0 {
            return can_win(0.0).then_some(0.0);
        }
        if self.sims >= 3 && !can_win(b) {
            return None;
        }
        let n = self.next_boss_on(&self.memo, js, r, self.sims, 42);
        let a = b * n.max(3.0 / self.sims as f64);
        can_win(a).then_some(a)
    }

    fn slots(&self, js: &[Held]) -> i64 {
        self.base_slots + js.iter().filter(|h| h.ed == Some("negative")).count() as i64
    }

    /// Whether selling `js[i]` puts a copy of another joker in the row, and the free slots that sale
    /// leaves there are (`Board::sale_copies`, `Board::slots_freed_by_sale`)
    fn copies(&self, js: &[Held], i: usize) -> bool {
        js[i].copies && js.len() > 1 && js.len() as i64 <= self.slots(js)
    }

    /// `js[i]` sold: off the row, with the copy of another a charged Invisible Joker makes put at
    /// the right end, one of the others at random (`Board::sale_rows`, `Held::copied`). Returns its
    /// money
    fn sell(&self, js: &mut Vec<Held>, i: usize, s: &mut Stream) -> i64 {
        let copies = self.copies(js, i);
        let sold = js.remove(i);
        if copies {
            let of = &js[s.below(js.len())];
            js.push(Held { copies: false, ..of.copied(self.price(&of.key) as i64) });
        }
        sold.sell
    }

    fn free_after_sale(&self, js: &[Held], i: usize) -> i64 {
        self.slots(js) - js.len() as i64 + 1 - (js[i].ed == Some("negative")) as i64 - self.copies(js, i) as i64
    }

    /// Your jokers whose sale makes room for another (card.lua `Card:can_sell_card`: no eternal)
    fn makes_room<'a>(&'a self, js: &'a [Held]) -> impl Iterator<Item = usize> + 'a {
        (0..js.len()).filter(|&i| !js[i].eternal && self.free_after_sale(js, i) > 0)
    }

    /// Whether `c` has a slot in the row as it is
    fn has_room(&self, js: &[Held], c: &Held) -> bool {
        (js.len() as i64) < self.slots(js) || c.ed == Some("negative")
    }

    /// Why `c` can't be put on the row, if it can't: none of yours makes room, or the option's own
    /// sale just before it (`sold`) didn't
    fn no_room(&self, js: &[Held], c: &Held, sold: bool) -> Option<&'static str> {
        if self.has_room(js, c) {
            None
        } else if sold {
            Some("no room after its sale")
        } else {
            self.makes_room(js).next().is_none().then_some("no room (no joker whose sale makes any)")
        }
    }

    /// The consumables of yours a branch hasn't used: of two of one key, the one without an edition is
    /// used first (a Negative one takes its slot with it)
    fn yours_left(&self, b: &Branch) -> Vec<&save::ItemCard> {
        let mut left: Vec<&save::ItemCard> = self.run.consumables.iter().collect();
        for u in &b.used {
            if let Some(i) = left.iter().position(|c| c.key == *u && !negative(c)).or_else(|| left.iter().position(|c| c.key == *u)) {
                left.remove(i);
            }
        }
        left
    }

    /// The consumables you still hold on a branch: yours, and the bought ones that wait for a blind
    fn holding<'a>(&'a self, b: &'a Branch) -> Vec<&'a str> {
        self.yours_left(b).into_iter().map(|c| c.key.as_str()).chain(b.waiting.iter().map(String::as_str)).collect()
    }

    /// A planet used on a branch: its hand a level up, the last tarot or planet used
    /// (misc_functions.lua `set_consumeable_usage`, what The Fool copies)
    fn level(&self, b: &mut Branch, hand: &str) {
        b.rest.lv.push(hand.to_string());
        b.last = self.data.centers.iter().find(|c| c.set == "Planet" && c.config.get("hand_type").and_then(|h| h.as_str()) == Some(hand)).map(|c| c.key.clone());
    }

    /// The money a row lets you pay down to (`RunState::debt_floor`): −$20 for each Credit Card in
    /// it that still works
    fn debt_floor(&self, js: &[Held]) -> f64 {
        -20.0 * js.iter().filter(|h| h.key == "j_credit_card" && h.works()).count() as f64
    }

    /// The Chaos the Clowns in a row that give a shop its free reroll (`Here::row_now`; a perished one
    /// gives none: state_events.lua `new_round`'s `find_joker` skips it)
    fn chaos(js: &[Held]) -> i64 {
        js.iter().filter(|h| h.key == "j_chaos" && h.works()).count() as i64
    }

    /// The board with `c` added (in a free slot, else for the joker whose sale leaves the
    /// most), the money that sale gives, and what it aims at
    fn with(&self, js: &[Held], r: &Rest, c: &Held, boss_done: bool) -> (Vec<Held>, i64, f64) {
        self.with_if(js, r, c, boss_done, |_, _| true, |_| true).unwrap_or_else(|| (js.to_vec(), 0, self.aim(js, r, boss_done)))
    }

    /// Like `with`, pruning any swap whose exact upper bound cannot satisfy `can_win` or beat the
    /// best swap already found. Returns `None` if no valid swap satisfies `can_win`. `can_pay`:
    /// whether `c` can be paid for, told the sale's money and the row's debt limit after that sale
    /// (`debt_floor`: a Credit Card sold for its room lends nothing, nor does one being bought).
    fn with_if(&self, js: &[Held], r: &Rest, c: &Held, boss_done: bool, can_pay: impl Fn(f64, f64) -> bool, can_win: impl Fn(f64) -> bool) -> Option<(Vec<Held>, i64, f64)> {
        if !can_win(self.max_aim(boss_done)) {
            return None;
        }
        if self.has_room(js, c) {
            if !can_pay(0.0, self.debt_floor(js)) {
                return None;
            }
            let mut v = js.to_vec();
            v.push(c.clone());
            let a = self.aim_if(&v, r, boss_done, &can_win)?;
            return Some((v, 0, a));
        }
        let mut best: Option<(Vec<Held>, i64, f64)> = None;
        for i in self.makes_room(js) {
            let mut v = js.to_vec();
            let sold = v.remove(i).sell;
            if !can_pay(sold as f64, self.debt_floor(&v)) {
                continue;
            }
            v.push(c.clone());
            let best_a = best.as_ref().map(|b| b.2);
            if let Some(a) = self.aim_if(&v, r, boss_done, |a| can_win(a) && best_a.is_none_or(|ba| a > ba)) {
                best = Some((v, sold, a));
            }
        }
        best
    }

    /// One shop card: a joker with the shop's joker share, by rarity 70/25/5 as the advice's
    /// walk (`money_value_with`), none you hold: drawn from the whole pool on `s`, a held one
    /// drawn again on `side`, so `s` moves the same in both branches and their other cards stay
    /// the same
    fn draw(&self, s: &mut Stream, side: &mut Stream, share: f64, held: &[Held]) -> Option<Held> {
        if s.unit() >= share {
            return None;
        }
        let roll = s.unit();
        self.draw_from(&self.pool[if roll > 0.95 { 3 } else if roll > 0.7 { 2 } else { 1 }], s, side, held)
    }

    /// `n` shop or pack cards dealt together (`draw`), none a joker of `there` nor one dealt before it:
    /// the game deals no joker that exists already, held, on the shop's screen or beside it (card.lua
    /// `Card:set_ability` marks it in `used_jokers`, `Card:remove` clears it; common_events.lua
    /// `get_current_pool` leaves it out). Not modelled: with Showman held the game deals them again
    fn deal(&self, n: usize, s: &mut Stream, side: &mut Stream, share: f64, mut there: Vec<Held>) -> Vec<Held> {
        let had = there.len();
        for _ in 0..n {
            there.extend(self.draw(s, side, share, &there));
        }
        there.split_off(had)
    }

    /// The jokers a branch in this shop can't be dealt again: its own, the ones on screen and an open
    /// pack's
    fn there(b: &Branch) -> Vec<Held> {
        b.js.iter().cloned().chain(b.here.cards.iter().map(|x| x.0.clone())).chain(b.pack.iter().cloned()).collect()
    }

    /// One of `list`, none you hold (a held one drawn again on `side`)
    fn draw_from(&self, list: &[(String, i64)], s: &mut Stream, side: &mut Stream, held: &[Held]) -> Option<Held> {
        if list.is_empty() {
            return None;
        }
        let mut pick = s.below(list.len());
        for _ in 0..32 {
            if !held.iter().any(|h| h.key == list[pick].0) {
                let (k, c) = &list[pick];
                return Some(Held { key: k.clone(), ed: None, sell: (c / 2).max(1), eternal: false, rental: false, copies: false, left: None });
            }
            pick = side.below(list.len());
        }
        None
    }

    fn price(&self, key: &str) -> f64 {
        self.data.center(key).map_or(5, |c| c.cost) as f64
    }

    /// Room for the joker a consumable is about to make (Judgement, Wraith, The Soul: card.lua
    /// `Card:can_use_consumeable` needs a free slot first): on a full row the joker whose sale leaves
    /// the most, sold before anyone sees what comes (an option that names its sale has made it), of
    /// those after which the card can be paid for: `can_pay`, told the sale's money and the debt limit
    /// of the row it leaves
    fn make_room(&self, b: &mut Branch, can_pay: impl Fn(f64, f64) -> bool) {
        if (b.js.len() as i64) < self.slots(&b.js) {
            return;
        }
        // (level, as on a board that never beats this boss: the next ante's boss alone, then the one
        // that sells for less, then by name, never by its place in the row)
        let mut best: Option<(usize, (f64, f64))> = None;
        for i in self.makes_room(&b.js) {
            let mut v = b.js.clone();
            let sold = v.remove(i);
            if !can_pay(sold.sell as f64, self.debt_floor(&v)) {
                continue;
            }
            let Some(a) = self.aim_if(&v, &b.rest, false, |a| best.is_none_or(|x| a >= x.1.0)) else { continue };
            let leaves = (a, self.next_boss_on(&self.memo, &v, &b.rest, self.sims, 42));
            let better = best.is_none_or(|(k, x)| {
                let was = &b.js[k];
                leaves > x || leaves == x && (sold.sell, &sold.key) < (was.sell, &was.key)
            });
            if better {
                best = Some((i, leaves));
            }
        }
        if let Some((i, _)) = best {
            b.money += b.js.remove(i).sell as f64;
            // (told before what comes: another Chaos the Clown may, with a free reroll of its own)
            b.here.row_now(Self::chaos(&b.js));
        }
    }

    /// The joker a consumable made, in the slot free for it: kept, or sold again where the row does
    /// better without it (one made this way has no sticker: common_events.lua `create_card`)
    fn keep_or_sell(&self, b: &mut Branch, c: Held) {
        let without = self.aim(&b.js, &b.rest, false);
        let sell = c.sell;
        b.js.push(c);
        if self.aim(&b.js, &b.rest, false) < without {
            b.js.pop();
            b.money += sell as f64;
        }
    }

    /// The analysis whose `tarots` value `key` for the judge: the shop's own, or for The Soul and
    /// Black Hole, which it values only where they're on offer or held (`advise.rs` `tarot_values`),
    /// one of the same shop with both on offer, made when a pack first deals one
    fn tarot(&self, key: &str) -> Option<&advise::TarotValue> {
        let values = |run: &save::RunState| advise::analyze(run, self.data, None, &advise::Options::default()).tarots;
        let own = self.tarots.get_or_init(|| values(&self.run)).iter().find(|t| t.key == key);
        if own.is_some() || !HIDDEN.contains(&key) {
            return own;
        }
        self.hidden.get_or_init(|| values(&with_the_hidden(&self.run, self.data))).iter().find(|t| t.key == key)
    }

    /// The advice's value of a tarot or spectral that turned up (dealt by a pack, made by The Emperor),
    /// where it's worth using on branch `b`: above ×1.00 by Ante 8. The values are read on the row as
    /// saved: Judgement's, Wraith's or The Soul's with a slot free there (The Fool's, copying one, too) says nothing of selling a
    /// joker for what comes, so on a row full since it's none.
    fn worth_using(&self, b: &Branch, key: &str) -> Option<f64> {
        let full = |js: &[Held]| js.len() as i64 >= self.slots(js);
        if creates_joker(key, b.last.as_deref()) && full(&b.js) && !full(&self.held) {
            return None;
        }
        self.tarot(key)?.long_mult.filter(|&m| m > 1.0)
    }

    /// The consumable slots free on a branch (one being used no longer counted in them: `Branch::used`).
    /// A Negative one you used took its slot with it (card.lua `Card:remove_from_deck`), but not
    /// before what it makes is made (`Branch::leaving`)
    fn free_slots(&self, b: &Branch) -> usize {
        let negatives = |v: &[&save::ItemCard]| v.iter().filter(|c| negative(c)).count() as i64;
        let gone = negatives(&self.run.consumables.iter().collect::<Vec<_>>()) - negatives(&self.yours_left(b));
        (self.run.consumable_slots - gone + b.leaving as i64 - self.holding(b).len() as i64).max(0) as usize
    }

    /// Whether `key` is used only with a hand dealt (`needs_hand`)
    fn on_a_hand(&self, key: &str) -> bool {
        self.data.center(key).is_some_and(|c| needs_hand(key, &c.config))
    }

    /// Whether an option's step uses a card that waits for a blind: one that goes on cards, with no hand
    /// dealt for it. One you hold, on a screen that deals none (`Screen::deals_hand`: the shop, a
    /// Buffoon, Celestial or Standard pack); one bought from the shop, always (behind an Arcana or
    /// Spectral pack too: the hand goes with the pack), but not one the open pack shows, used from it:
    /// told by its `place` (`sequence`), as a shop's card can be free too (a Coupon Tag's)
    fn waits(&self, place: usize, step: &str) -> bool {
        if let Some(k) = step.strip_prefix("held:") {
            return !self.run.screen.deals_hand() && self.on_a_hand(k);
        }
        step.strip_prefix("tarot:").is_some_and(|r| {
            let (k, given) = r.split_once(':').map_or((r, None), |(k, c)| (k, Some(c)));
            self.on_a_hand(k) && !(place < BESIDE_PLACE && given == Some("0") && self.run.open_pack.iter().any(|c| c.key == k))
        })
    }

    /// An option's steps when the game lets you make them: those made here, and the uses that wait for
    /// a blind (`waits`), made once you've left the shop, on what the rest of it left. Until then the
    /// card's slot is full, the last card used is as it was and Immolate's $20 isn't there to spend. A
    /// step `waits` buys is in both: bought here, used there. Each step still draws by its own place
    /// (`sequence`).
    fn as_usable<'a>(&self, steps: Steps<'a>) -> (Steps<'a>, Steps<'a>) {
        let plain = |s: &'a str| s.trim_start_matches(TOO);
        let later: Steps = steps.iter().filter(|x| self.waits(x.0, plain(x.1))).map(|&(i, s)| (i, plain(s))).collect();
        (steps.into_iter().filter(|&(i, s)| !(plain(s).starts_with("held:") && self.waits(i, plain(s)))).collect(), later)
    }

    /// Why the game wouldn't let `key` be used on branch `b` (card.lua `Card:can_use_consumeable`;
    /// Ankh's copy: `Card:check_use`, on which button_callbacks.lua `G.FUNCS.use_card` stops), if it
    /// wouldn't. Whether one that goes on cards has any to go on: `use_card`.
    fn cant_use(&self, b: &Branch, key: &str) -> Option<&'static str> {
        let full = b.js.len() as i64 >= self.slots(&b.js);
        match key {
            "c_fool" if b.last.as_deref().is_none_or(|l| l == "c_fool") => Some("nothing for it to copy"),
            "c_fool" | "c_emperor" | "c_high_priestess" if self.free_slots(b) == 0 => Some("no free consumable slot"),
            "c_wheel_of_fortune" | "c_hex" | "c_ectoplasm" if b.js.iter().all(|h| h.ed.is_some()) => Some("no joker without an edition"),
            "c_ankh" if b.js.is_empty() => Some("no joker to copy"),
            "c_ankh" if full => Some("no free joker slot for the copy"),
            // (into a full row: for the joker `make_room` sells first)
            "c_judgement" | "c_wraith" | "c_soul" if full && self.makes_room(&b.js).next().is_none() => Some("no free joker slot, and no joker whose sale makes one"),
            _ => None,
        }
    }

    /// A tarot or spectral used on branch `b` at once, as the module's doc says; `s` draws its
    /// random outcomes (paired: the same trial draws the same); `named`: the option's own card, not
    /// one that turned up. Whether it was used: one the game wouldn't let you use, or that has no
    /// card worth going on, leaves the branch as it was. Err: what it can't play, a named card that
    /// can't be used among it.
    fn use_card(&self, b: &mut Branch, key: &str, s: &mut Stream, depth: usize, named: bool) -> Result<bool, String> {
        let run = &self.run;
        let kept = |why: &str| if named { Err(format!("{key}: can't be used: {why}")) } else { Ok(false) };
        if let Some(why) = self.cant_use(b, key) {
            return kept(why);
        }
        // the consumable slots free once this one is used (yours still held stay)
        let holding: Vec<String> = self.holding(b).into_iter().map(str::to_string).collect();
        let free = self.free_slots(b);
        b.leaving = false;
        // (misc_functions.lua `set_consumeable_usage`: a tarot is the last one used from now on,
        // The Fool too, which copies the one before it and never another Fool; one that goes on
        // cards only once it has some, below)
        let last = b.last.clone();
        let used = |b: &mut Branch| {
            if self.data.center(key).is_some_and(|c| c.set == "Tarot") {
                b.last = Some(key.to_string());
            }
        };
        if !self.on_a_hand(key) {
            used(b);
        }
        let mut side = Stream::new(s.0 ^ SIDE);
        match key {
            "c_hermit" => b.money += b.money.clamp(0.0, 20.0),
            "c_temperance" => b.money += b.js.iter().map(|h| h.sell).sum::<i64>().min(50) as f64,
            "c_judgement" | "c_wraith" | "c_soul" => {
                self.make_room(b, |_, _| true); // (paid for already)
                let c = match key {
                    "c_judgement" => self.draw(s, &mut side, 1.0, &Self::there(b)),
                    // (common_events.lua `create_card`: Wraith's rarity 0.99, a Rare; The Soul's
                    // a Legendary)
                    "c_wraith" => self.draw_from(&self.pool[3], s, &mut side, &Self::there(b)),
                    _ => {
                        let legends: Vec<(String, i64)> = self.data.jokers().filter(|c| c.rarity == Some(4)).map(|c| (c.key.clone(), c.cost)).collect();
                        self.draw_from(&legends, s, &mut side, &Self::there(b))
                    }
                };
                // (all you have when the joker's made, its slot's sale in it)
                if key == "c_wraith" {
                    b.money = 0.0;
                }
                if let Some(c) = c {
                    self.keep_or_sell(b, c);
                }
            }
            "c_wheel_of_fortune" | "c_hex" | "c_ectoplasm" => {
                let plain: Vec<usize> = (0..b.js.len()).filter(|&i| b.js[i].ed.is_none()).collect();
                if key == "c_wheel_of_fortune" && s.unit() >= run.probability_normal / 4.0 {
                    return Ok(true); // (used, and nothing came of it)
                }
                let i = plain[s.below(plain.len())];
                b.js[i].ed = Some(match key {
                    "c_hex" => "poly",
                    "c_ectoplasm" => "negative",
                    _ => {
                        let (roll, mut acc) = (s.unit(), 0.0);
                        GUARANTEED_EDITION.iter().find(|(w, _)| {
                            acc += w;
                            roll < acc
                        }).map_or("foil", |&(_, e)| ed_name(e))
                    }
                });
                if key == "c_hex" {
                    b.js = b.js.iter().enumerate().filter(|&(k, h)| k == i || h.eternal).map(|(_, h)| h.clone()).collect();
                }
                if key == "c_ectoplasm" {
                    b.rest.size -= 1;
                }
            }
            "c_ankh" => {
                let i = s.below(b.js.len());
                let copy = b.js[i].copied(self.price(&b.js[i].key) as i64);
                b.js = b.js.iter().enumerate().filter(|&(k, h)| k == i || h.eternal).map(|(_, h)| h.clone()).collect();
                b.js.push(copy);
            }
            "c_black_hole" => b.rest.lv.extend(run.hand_levels.keys().cloned()),
            "c_high_priestess" => {
                for _ in 0..free.min(2) {
                    if !self.planets.is_empty() {
                        let hand = self.planets[s.below(self.planets.len())].clone();
                        self.level(b, &hand);
                    }
                }
            }
            "c_emperor" | "c_fool" => {
                let made: Vec<String> = if key == "c_emperor" {
                    let all: Vec<&str> = self.data.centers.iter().filter(|c| c.set == "Tarot" && !holding.contains(&c.key)).map(|c| c.key.as_str()).collect();
                    (0..free.min(2)).map(|_| all[s.below(all.len())].to_string()).collect()
                } else {
                    last.iter().filter(|k| k.as_str() != "c_fool" && free > 0).cloned().collect()
                };
                // (a named Fool's copy of a card that makes a joker: the option's sale for it is made)
                let sale_made = |k: &str| named && key == "c_fool" && creates_joker(k, None);
                for k in made {
                    if let Some(h) = self.data.center(&k).filter(|c| c.set == "Planet").and_then(|c| c.config.get("hand_type")?.as_str()) {
                        self.level(b, h);
                    } else if depth < 2 && self.cant_use(b, &k).is_none() && (sale_made(&k) || self.worth_using(b, &k).is_some()) {
                        self.use_card(b, &k, s, depth + 1, named && key == "c_fool")?;
                    } else {
                        b.money += 1.0;
                    }
                }
            }
            _ => {
                let t = self.tarot(key).ok_or_else(|| format!("{key}: not valued by the advice"))?;
                let d = if t.decks.is_empty() {
                    t.deck.clone()
                } else {
                    let (roll, mut acc) = (s.unit(), 0.0);
                    t.decks.iter().find(|(w, _)| {
                        acc += w;
                        roll < acc
                    }).or(t.decks.last()).map(|x| x.1.clone())
                };
                let Some(d) = d else { return Err(format!("{}: not played ({})", t.name, t.note)) };
                // one that goes on cards you pick needs one (card.lua `Card:can_use_consumeable`: at
                // least `min_highlighted`, else 1): the target race kept it in the hand on screen
                // (`TarotValue::targets`), or in the hand you'd hold that this trial draws, whose deck
                // is then yours unchanged. No trial finds one: a named card is never used.
                if self.data.center(key).is_some_and(|c| card_outcomes(key, &c.config).is_some()) {
                    let none = |d: &[Card]| d == self.fresh;
                    let never = if t.targets_later { t.deck.iter().chain(t.decks.iter().map(|x| &x.1)).all(|d| none(d)) } else { t.targets.is_none() };
                    if never {
                        return kept("no card in hand worth using it on");
                    }
                    if t.targets_later && none(&d) {
                        return Ok(false);
                    }
                }
                if std::env::var_os("BAV_PLAYON_SHOW").is_some() {
                    let changed: Vec<String> = (0..self.fresh.len().min(d.len())).filter(|&i| d[i] != self.fresh[i]).map(|i| format!("{} → {}", self.fresh[i].label(), d[i].label())).collect();
                    let on = self.score(&b.js, &Rest { deck: Some(d.clone()), ..b.rest.clone() });
                    let sorted = self.score(&b.js, &Rest { deck: Some(self.fresh.clone()), ..b.rest.clone() });
                    // the same change through `whatif`'s own cards changed, on the save's deck order
                    let set_cards: Vec<(Card, Card)> = (0..self.fresh.len().min(d.len())).filter(|&i| d[i] != self.fresh[i]).map(|i| (self.fresh[i], d[i])).collect();
                    let plan = whatif::Plan { jokers: Some(b.js.iter().map(Held::spec).collect()), set_cards, ..Default::default() };
                    let w = whatif::run(run, self.data, &plan, SCORE_SIMS, 0x5c0e).map(|o| (o.plan.iter().find(|x| x.label == self.boss).map_or(1.0, |x| x.p_win), o.plan.last().map_or(0.0, |x| x.p_win)));
                    eprintln!(
                        "  {}: {} ({} cards → {}); your board on that deck: {} {:.3}, next ante {:.3} · on your deck in its fixed order {:.3}, {:.3} · whatif with the cards changed {w:.3?}",
                        t.name, changed.join(", "), self.fresh.len(), d.len(), self.boss, on.0, on.1, sorted.0, sorted.1
                    );
                }
                // a second deck change on a first that destroyed or added cards isn't played: the
                // option's own card leaves it unjudged; one that turned up in a pack is kept unused,
                // so one branch hitting it doesn't
                let Some(deck) = compose(&self.fresh, b.rest.deck.as_deref(), &d) else {
                    return if named { Err(format!("{}: a second change to a deck that lost or gained cards isn't played", t.name)) } else { Ok(false) };
                };
                used(b);
                b.rest.deck = Some(deck);
                b.rest.size += t.round.0;
                if key == "c_immolate" {
                    b.money += 20.0;
                }
            }
        }
        Ok(true)
    }
}

/// `d`, a change of `fresh`, done to `cur` (an earlier change of `fresh`, none: `fresh` itself):
/// cards changed in place carried over one by one, cards added at the end added; `None` when one
/// of them destroyed or added cards and the other isn't only added to
fn compose(fresh: &[Card], cur: Option<&[Card]>, d: &[Card]) -> Option<Vec<Card>> {
    let Some(cur) = cur else { return Some(d.to_vec()) };
    let n = fresh.len();
    if cur.len() < n || d.len() < n {
        return None;
    }
    let mut out = cur.to_vec();
    for i in 0..n {
        if d[i] != fresh[i] {
            out[i] = d[i];
        }
    }
    out.extend_from_slice(&d[n..]);
    Some(out)
}

#[derive(Clone, Copy)]
struct Policy {
    name: &'static str,
    /// money kept back: buys below it only for `big` or more, rerolls never below it
    reserve: f64,
    big: f64,
    /// paid rerolls a shop at most, and in the shops before this ante's boss (`BAV_PLAYON_PACE`)
    rerolls: usize,
    before: usize,
}

impl Policy {
    /// Whether it rerolls again, `paid` paid ones made, with nothing on screen to buy: one that costs
    /// nothing (Chaos the Clown's, a D6 Tag's first) whatever money is held, as the game lets you
    /// (button_callbacks.lua `G.FUNCS.can_reroll`)
    fn rerolls_again(&self, cost: f64, paid: usize, money: f64, boss_done: bool) -> bool {
        cost <= 0.0 || paid < if boss_done { self.rerolls } else { self.before } && money - cost >= self.reserve
    }
}

#[test]
fn a_free_reroll_is_taken_at_any_money() {
    let cap = Policy { name: "cap", reserve: 25.0, big: 0.05, rerolls: 3, before: 3 };
    assert!(cap.rerolls_again(0.0, 0, 4.0, false) && cap.rerolls_again(0.0, 3, -7.0, true));
    assert!(!cap.rerolls_again(5.0, 0, 29.0, false) && cap.rerolls_again(5.0, 0, 30.0, false) && !cap.rerolls_again(5.0, 3, 99.0, true));
    // (`BAV_PLAYON_PACE`: its own count before this ante's boss, then the rest)
    let pace = Policy { name: "1then8", reserve: 0.0, big: 0.0, rerolls: 8, before: 1 };
    assert!(pace.rerolls_again(5.0, 0, 99.0, false) && !pace.rerolls_again(6.0, 1, 99.0, false) && pace.rerolls_again(6.0, 1, 99.0, true) && !pace.rerolls_again(13.0, 8, 99.0, true));
}

#[derive(Clone)]
struct Branch {
    js: Vec<Held>,
    rest: Rest,
    money: f64,
    /// the interest cap (Seed Money's, Money Tree's)
    cap: i64,
    boss: f64,
    next: f64,
    /// the chances, a save counted, to get through every round up to this ante's boss and up to the
    /// next ante's (at the win ante the same one)
    alive: (f64, f64),
    /// the shop you're in as the option's steps left it
    here: Here,
    /// the jokers the open pack shows, until its pick is made and the pack goes
    pack: Vec<Held>,
    /// the consumables you held that its steps used
    used: Vec<String>,
    /// the last tarot or planet used (The Fool's copy)
    last: Option<String>,
    /// the consumables bought here that wait for a blind (`Judge::as_usable`), each in a slot
    waiting: Vec<String>,
    /// whether the card being used is a Negative one: its slot is still there while it makes its own
    /// (button_callbacks.lua `G.FUNCS.use_card` queues what it does, `Card:use_consumeable`, before the
    /// `Card:start_dissolve` that ends in `Card:remove_from_deck`), and gone for what those do
    leaving: bool,
}

impl Branch {
    /// A branch before any step
    fn start(js: &[Held], run: &save::RunState, money: f64, here: Here) -> Branch {
        Branch { js: js.to_vec(), rest: Rest::default(), money, cap: run.interest_cap, boss: 0.0, next: 0.0, alive: (0.0, 0.0), here, pack: vec![], used: vec![], last: run.last_tarot_planet.clone(), waiting: vec![], leaving: false }
    }
}

/// Whether the policy can pay `price` from `money` (`Judge::with_if`'s `can_pay`): the game's rule
/// (`save::payable`), the sale's money left out (heuristic: it buys only what it holds the money for)
fn pays(money: f64, price: f64) -> impl Fn(f64, f64) -> bool {
    move |_sale, floor| save::payable(price, money, floor)
}

/// The shop you're in, as a branch's steps leave it: its jokers on screen, each with its price
/// (the save's, edition and sticker included; a reroll's: its base price), the rerolls done
/// in it, free and paid, and the free ones left (`Here::row_now`), counted on `chaos` Chaos the
/// Clowns in the row. A shop ahead starts at the default: its first `row_now` gives the round's own
#[derive(Clone, Default)]
struct Here {
    cards: Vec<(Held, f64)>,
    free: usize,
    paid: usize,
    left: i64,
    chaos: i64,
}

impl Here {
    /// The row now holds `chaos` Chaos the Clowns: one free reroll more for each that came, one fewer
    /// for each sold, never below 0 (card.lua `Card:add_to_deck`, `Card:remove_from_deck`; the floor:
    /// common_events.lua `calculate_reroll_cost`), so selling one whose reroll is used takes nothing
    /// and one bought after that brings its own. Told after each buy or sale, and between them where a
    /// card that makes a joker sells for its room (`Judge::make_room`); a shop's joker bought for the
    /// room a sale makes is told as one, which reads a Chaos the Clown sold for another (it takes
    /// Showman) as no change
    fn row_now(&mut self, chaos: i64) {
        self.left = (self.left + chaos - self.chaos).max(0);
        self.chaos = chaos;
    }

    /// The next reroll here: whether it's free, and its price, one more for each paid one before it
    /// (`calculate_reroll_cost`: a free one doesn't raise it) from `start`
    fn next_reroll(&self, start: f64) -> (bool, f64) {
        if self.left > 0 { (true, 0.0) } else { (false, start + self.paid as f64) }
    }

    fn rerolled(&mut self, free: bool) {
        if free {
            self.free += 1;
            self.left -= 1;
        } else {
            self.paid += 1;
        }
    }
}

/// `row_now` against the game's own steps
#[test]
fn chaos_the_clowns_free_reroll_is_counted_as_the_game_does() {
    let shop = |left, chaos| Here { left, chaos, ..Here::default() };
    // a shop ahead: one for each held at the round's start (state_events.lua `new_round`)
    let mut h = shop(0, 0);
    h.row_now(2);
    assert_eq!(h.left, 2);
    // one bought: free now, and again at the price the shop had before it
    let mut h = shop(0, 0);
    h.rerolled(false);
    h.row_now(1);
    assert_eq!(h.next_reroll(5.0), (true, 0.0));
    h.rerolled(true);
    assert_eq!((h.next_reroll(5.0), h.free, h.paid), ((false, 6.0), 1, 1));
    // sold with its reroll unused: gone with it; used: nothing more to take, and another one bought
    // after that is free again
    let mut h = shop(1, 1);
    h.row_now(0);
    assert_eq!(h.next_reroll(5.0), (false, 5.0));
    for used_here in [true, false] {
        let mut h = shop(used_here as i64, 1);
        if used_here {
            h.rerolled(true);
        }
        h.row_now(0);
        assert_eq!(h.left, 0);
        h.row_now(1);
        assert_eq!(h.next_reroll(5.0), (true, 0.0));
    }
}

/// Where a branch shops (`judge_trials`'s `shop`): a shop ahead, drawn fresh; the shop you're in
/// with its rerolls only (the money's play-on, `money`, as the advice's walk buys them); the shop
/// you're in as the option left it, its jokers on screen and its rerolls (the rest of the shop
/// after an option)
#[derive(Clone, Copy, PartialEq)]
enum Visit {
    Ahead,
    Money,
    Rest,
}

/// An option's steps, each with the place its draws are seeded by (`sequence`)
type Steps<'a> = Vec<(usize, &'a str)>;

/// Whether step `n` is a sale there's nothing to make: the advice names one in each of its lists for
/// that list's own card or joker, each read on the row as saved (`last`: the last tarot or planet used
/// there). One named on both sides of an open pack's pick (`BESIDE_PLACE`) is made once (a Judgement
/// held and the pack's joker, the pack's Judgement and the shop's joker behind it); the next step then
/// sells as one nobody named a sale for. Two under one name on one side are two (a pair, each sold for
/// its own room). And one for the joker The Fool's copy would have made isn't made where a card used
/// before it is what he copies now
fn sale_not_made(steps: &[(usize, &str)], n: usize, b: &Branch, last: Option<&str>) -> bool {
    let (place, sale) = steps[n];
    if !sale.starts_with("sell:") {
        return false;
    }
    let made = steps[..n].iter().any(|x| x.1 == sale && (x.0 < BESIDE_PLACE) != (place < BESIDE_PLACE));
    let fool = steps.get(n + 1).is_some_and(|x| x.1.strip_prefix("held:").or(x.1.strip_prefix("tarot:")).is_some_and(|r| r.split(':').next() == Some("c_fool")));
    made || fool && creates_joker("c_fool", last) && !creates_joker("c_fool", b.last.as_deref())
}

/// Before each of an option's last steps: what the other side of a move takes, done too after the
/// option itself (`each_first`), as one thing, where the game still lets you (else none of it)
const TOO: &str = "?";

/// The place the first step beside an open pack's pick draws by (`sequence`): past any pick's steps
const BESIDE_PLACE: usize = 16;

/// An option's steps in order (`a+b+c`), each with the place its draws are seeded by
/// (`step_seed`), and whether it walks out after them (`leave` last: the rest of the shop not
/// shopped). The steps marked as an open pack's pick (`shop_picks::PICK` before each, `with_pick`)
/// draw as the first ones wherever they stand, and those beside it by their own order from
/// `BESIDE_PLACE`, so each turns up the same cards whatever the other is: a held card used before
/// the pick or the shop's after it, a pick of one step or of a sale and a pick. A sale takes no
/// place (which joker an Invisible Joker copies is drawn on a seed of its own), so a card turns up the
/// same whether or not the option names the sale that makes its room (older code doesn't). What is done
/// too (`TOO`) draws as it does on its own side of the move, by its own order. `money` only alone, `leave` alone or last.
fn sequence(option: &str) -> Result<(Steps<'_>, bool), String> {
    let mut steps: Vec<&str> = option.split('+').map(str::trim).collect();
    let walks_out = steps.len() > 1 && steps.last() == Some(&"leave");
    if walks_out {
        steps.pop();
    }
    if (steps.len() > 1 || walks_out) && steps.iter().any(|s| matches!(*s, "leave" | "money")) {
        return Err("money only alone, leave alone or last".into());
    }
    let marked = |s: &str| s.starts_with(shop_picks::PICK);
    let beside = if steps.iter().any(|s| marked(s)) { BESIDE_PLACE } else { 0 };
    let sale = |s: &str| s.trim_start_matches(shop_picks::PICK).trim_start_matches(TOO).starts_with("sell:");
    let role = |s: &str| (marked(s), s.starts_with(TOO));
    let place = |i: usize| steps[..i].iter().filter(|s| role(s) == role(steps[i]) && !sale(s)).count() + if marked(steps[i]) { 0 } else { beside };
    Ok((steps.iter().enumerate().map(|(i, s)| (place(i), s.trim_start_matches(shop_picks::PICK))).collect(), walks_out))
}

/// A pack's step
fn opens_a_pack(step: &str) -> bool {
    ["pack:", "celestial:", "arcana:", "spectral:"].iter().any(|k| step.starts_with(k))
}

/// The two options of a move where one opens a pack and the other something else, each asked as what
/// comes first: each side then does what the other takes too (`TOO`), so the two part by the order and
/// by what the money no longer pays for. Without it the policy, shopping on, buys jokers and rerolls
/// but never opens a pack, uses a card or buys a voucher, which leans to one side or the other. None
/// where either leaves, or both or neither open a pack
fn each_first(a: &str, b: &str) -> Option<(String, String)> {
    let own = |o: &str| o.split('+').filter(|s| !s.starts_with(shop_picks::PICK)).map(|s| format!("+{TOO}{s}")).collect::<String>();
    let pack = |o: &str| o.split('+').any(opens_a_pack);
    (!leaves(a) && !leaves(b) && pack(a) != pack(b) && !own(a).is_empty() && !own(b).is_empty()).then(|| (format!("{a}{}", own(b)), format!("{b}{}", own(a))))
}

/// A pack set against something else: each side does both, its own first, on the cards it draws as its
/// own, where the money pays and a joker bought after the pack doesn't cost the row; else as if not named
#[test]
fn a_pack_and_another_option_are_each_done_first() {
    assert_eq!(each_first("arcana:3:4", "joker:j_a"), Some(("arcana:3:4+?joker:j_a".into(), "joker:j_a+?arcana:3:4".into())));
    assert_eq!(each_first("sell:j_a+joker:j_b", "pack:4:8:2"), Some(("sell:j_a+joker:j_b+?pack:4:8:2".into(), "pack:4:8:2+?sell:j_a+?joker:j_b".into())));
    // (behind an open pack the pick stays each side's own)
    assert_eq!(each_first("@pick:j_a+pack:2:4", "@pick:j_a+tarot:c_hermit:3"), Some(("@pick:j_a+pack:2:4+?tarot:c_hermit:3".into(), "@pick:j_a+tarot:c_hermit:3+?pack:2:4".into())));
    assert!([("leave", "arcana:3:4"), ("arcana:3:4", "@pick:j_a+leave"), ("arcana:3:4", "celestial:3:4"), ("reroll", "joker:j_a"), ("@pick:j_a", "@pick:j_a+pack:2:4")].iter().all(|x| each_first(x.0, x.1).is_none()));
    assert_eq!(sequence("pack:2:4+?sell:j_a+?joker:j_b+?reroll"), Ok((vec![(0, "pack:2:4"), (0, "?sell:j_a"), (0, "?joker:j_b"), (1, "?reroll")], false)));
    assert_eq!(sequence("@pick:j_a+joker:j_b+?pack:2:4+leave"), Ok((vec![(0, "pick:j_a"), (16, "joker:j_b"), (16, "?pack:2:4")], true)));
    let takes = |cost: i64, row: &[(&str, Option<&str>, i64)], held: &[&str], o: &str| {
        let mut j = test_judge(row, held, row.len().max(2) as i64);
        (j.run.dollars, j.sims) = (10.0, 60);
        j.run.shop = Some(shop_of(&[("j_duo", cost, cost / 2)]));
        j.judge_option("test", o, 3).1.map(|v| v.into_iter().map(|t| t.take).collect::<Vec<_>>())
    };
    let plain = [("j_joker", None, 0)];
    let with = |cost: i64, o: &str| takes(cost, &plain, &[], o).unwrap();
    // $10: a $6 joker leaves the pack's $4, a $7 one doesn't, whichever comes first
    assert_eq!(with(7, "joker:j_duo+?celestial:3:4+leave"), with(7, "joker:j_duo+leave"));
    assert_eq!(with(7, "celestial:3:4+?joker:j_duo+leave"), with(7, "celestial:3:4+leave"));
    assert_eq!(with(6, "joker:j_duo+?celestial:3:4+leave"), with(6, "joker:j_duo+celestial:3:4+leave"));
    assert_eq!(with(6, "celestial:3:4+?joker:j_duo+leave"), with(6, "celestial:3:4+joker:j_duo+leave"));
    assert_ne!(with(6, "joker:j_duo+?celestial:3:4+leave"), with(6, "joker:j_duo+leave"));
    // all of it or none: a sale whose joker then can't be paid for isn't made
    assert_eq!(with(8, "celestial:3:4+?sell:j_joker+?joker:j_duo+leave"), with(8, "celestial:3:4+leave"));
    // a sale whose joker is gone already: the joker is bought all the same, for room or by another sale
    // (told by all it prints, the money left too)
    let text = |j: &Judge, o: &str| j.judge_option("test", o, 3).0.lines().skip(1).map(String::from).collect::<Vec<_>>();
    let mut full = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &[], 2);
    (full.run.dollars, full.sims) = (10.0, 60);
    full.run.shop = Some(shop_of(&[("j_duo", 6, 3)]));
    let sold = |o: &str| text(&full, o);
    assert_eq!(sold("sell:j_joker+celestial:3:4+?sell:j_joker+?joker:j_duo+leave"), sold("sell:j_joker+celestial:3:4+joker:j_duo+leave"));
    assert_ne!(sold("sell:j_joker+celestial:3:4+?sell:j_joker+?joker:j_duo+leave"), sold("sell:j_joker+celestial:3:4+leave"));
    // a joker the row does worse with (Joker Stencil's empty slot) isn't bought after the pack
    let mut j = test_judge(&[("j_stencil", None, 0)], &[], 5);
    (j.run.dollars, j.sims) = (10.0, 60);
    j.run.shop = Some(shop_of(&[("j_credit_card", 1, 1)]));
    let text = |o: &str| text(&j, o);
    assert_eq!(text("celestial:3:4+?joker:j_credit_card+leave"), text("celestial:3:4+leave"));
    assert_ne!(text("celestial:3:4+joker:j_credit_card+leave"), text("celestial:3:4+leave"));
    // a card that waits for a blind: one held is used there, one there's no slot to buy into isn't
    assert!(takes(6, &plain, &["c_mercury", "c_venus"], "celestial:3:4+?tarot:c_death:3").is_ok());
    let j = test_judge(&plain, &["c_magician"], 5);
    assert_eq!(j.as_usable(sequence("celestial:3:4+?held:c_magician").unwrap().0), (vec![(0, "celestial:3:4")], vec![(0, "held:c_magician")]));
}

#[test]
fn a_sequences_steps_draw_by_their_role_and_it_can_walk_out_last() {
    assert_eq!(sequence("sell:j_a+joker:j_b+reroll"), Ok((vec![(0, "sell:j_a"), (0, "joker:j_b"), (1, "reroll")], false)));
    let filled = |o: &str| shop_picks::with_pick(o, "tarot:c_judgement:0");
    // the pack's pick draws the same with a held card before it, the shop's card after it, or leaving
    let (held, shop, out) = (filled("held:c_mercury+@"), filled("@+voucher:v_grabber:10"), filled("@+leave"));
    assert_eq!(sequence(&held), Ok((vec![(16, "held:c_mercury"), (0, "tarot:c_judgement:0")], false)));
    assert_eq!(sequence(&shop), Ok((vec![(0, "tarot:c_judgement:0"), (16, "voucher:v_grabber:10")], false)));
    assert_eq!(sequence(&out), Ok((vec![(0, "tarot:c_judgement:0")], true)));
    // holding what you hold: the pick alone
    assert_eq!(sequence(&filled("@")), Ok((vec![(0, "tarot:c_judgement:0")], false)));
    // a pick with the sale that makes room for it: both its steps the pick's, and what stands beside
    // it draws as it does beside a pick of one step
    let sold = |o: &str| shop_picks::with_pick(o, "sell:j_a+pick:j_b");
    assert_eq!(sold("@+reroll"), "@sell:j_a+@pick:j_b+reroll");
    assert_eq!(sequence(&sold("held:c_emperor+@")), Ok((vec![(16, "held:c_emperor"), (0, "sell:j_a"), (0, "pick:j_b")], false)));
    assert_eq!(sequence(&sold("@+tarot:c_wraith:3+reroll")), Ok((vec![(0, "sell:j_a"), (0, "pick:j_b"), (16, "tarot:c_wraith:3"), (17, "reroll")], false)));
    assert_eq!(sequence("leave"), Ok((vec![(0, "leave")], false)));
    assert!(sequence("leave+reroll").is_err() && sequence("reroll+money").is_err() && sequence("money+leave").is_err());
}

/// A judge on the tests' run with these jokers (key, edition, rounds an Invisible Joker was held)
/// and consumables
#[cfg(test)]
fn test_judge(jokers: &[(&str, Option<&str>, i64)], consumables: &[&str], slots: i64) -> Judge {
    test_judge_dealt(jokers, consumables, slots, &[], &[])
}

/// `test_judge` with these cards dealt from the deck, beside an open Arcana pack of these tarots
#[cfg(test)]
fn test_judge_dealt(jokers: &[(&str, Option<&str>, i64)], consumables: &[&str], slots: i64, hand: &[(i64, &str)], pack: &[&str]) -> Judge {
    let mut v: serde_json::Value = serde_json::from_str(shop_picks::TEST_RUN).unwrap();
    v["jokers"] = jokers.iter().map(|(k, e, n)| serde_json::json!({"key": k, "name": k, "edition": e, "eternal": false, "perishable": null, "rental": false, "debuff": false, "cost": 2, "sell_value": 1, "ability": {"invis_rounds": n, "extra": 2}})).collect::<Vec<_>>().into();
    v["consumables"] = consumables.iter().map(|k| serde_json::json!({"key": k, "name": k, "set": GameData::bundled().center(k).unwrap().set, "cost": 3, "edition": null, "card": null})).collect::<Vec<_>>().into();
    v["joker_slots"] = slots.into();
    v["last_tarot_planet"] = "c_pluto".into();
    v["blinds"] = serde_json::json!([{"slot": "Small", "key": "bl_small", "name": "Small Blind", "state": "Defeated", "reward": 3, "target": 800.0}, {"slot": "Big", "key": "bl_big", "name": "Big Blind", "state": "Defeated", "reward": 4, "target": 1200.0}, {"slot": "Boss", "key": "bl_hook", "name": "The Hook", "state": "Upcoming", "reward": 5, "target": 1600.0}]);
    v["draw_pile"] = ["Clubs", "Diamonds", "Hearts", "Spades"].iter().flat_map(|s| (2..15).map(move |r| (r, *s))).filter(|c| !hand.contains(c)).map(|(r, s)| serde_json::json!({"rank": r, "suit": s})).collect::<Vec<_>>().into();
    if !hand.is_empty() {
        v["screen"] = "tarot_pack".into();
        v["hand"] = hand.iter().map(|(r, s)| serde_json::json!({"rank": r, "suit": s})).collect::<Vec<_>>().into();
        v["open_pack"] = pack.iter().map(|k| serde_json::json!({"key": k, "name": k, "set": "Tarot", "cost": 3, "edition": null, "card": null})).collect::<Vec<_>>().into();
    }
    v["hand_levels"] = ["High Card", "Pair"].iter().map(|h| (h.to_string(), serde_json::json!({"level": 1, "chips": 5.0, "mult": 1.0, "s_chips": 5.0, "s_mult": 1.0, "l_chips": 10.0, "l_mult": 1.0, "played": 1, "played_this_round": 0, "visible": true}))).collect::<serde_json::Map<_, _>>().into();
    Judge::of_run("test", serde_json::from_value(v).unwrap(), 10).map_err(|e| e.0).unwrap()
}

/// With Telescope, the hand whose planet comes first in a Celestial pack: of the hands you can see
/// the most played, the first of equals as the game lists them (card.lua `Card:open`); none played,
/// none
fn telescope(run: &save::RunState) -> Option<String> {
    let played = |h: &str| run.hand_levels.get(h).filter(|l| l.visible).map_or(0, |l| l.played);
    let most = balatro_advisor::engine::HandType::ALL.iter().map(|h| h.name()).fold(None, |best: Option<&str>, h| if played(h) > best.map_or(0, played) { Some(h) } else { best });
    most.filter(|_| run.vouchers.iter().any(|v| v == "v_telescope")).map(str::to_string)
}

/// The planets of a Celestial pack of `n`, by the hands they level: Telescope's (`telescope`) and
/// then different ones of `hands`, each as likely
fn celestial(run: &save::RunState, mut hands: Vec<String>, n: usize, s: &mut Stream) -> Vec<String> {
    let mut shown: Vec<String> = telescope(run).and_then(|f| hands.iter().position(|h| *h == f)).map(|i| hands.remove(i)).into_iter().collect();
    while shown.len() < n && !hands.is_empty() {
        shown.push(hands.remove(s.below(hands.len())));
    }
    shown
}

/// Telescope's rule is the judge's own, not read from the advice it judges
#[test]
fn a_celestial_pack_starts_with_telescopes_planet() {
    let mut run = test_judge(&[("j_joker", None, 0)], &[], 5).run;
    let level = run.hand_levels["Pair"].clone();
    for (h, played, visible) in [("High Card", 2, true), ("Pair", 5, true), ("Flush", 5, true), ("Flush Five", 9, false)] {
        let mut l = level.clone();
        (l.played, l.visible) = (played, visible);
        run.hand_levels.insert(h.into(), l);
    }
    assert_eq!(telescope(&run), None, "no Telescope");
    let hands: Vec<String> = ["High Card", "Pair", "Flush", "Straight"].map(str::to_string).into();
    assert!((0..20).any(|seed| celestial(&run, hands.clone(), 3, &mut Stream::new(seed))[0] != "Flush"));
    run.vouchers.push("v_telescope".into());
    // (as played as Pair and listed before it: globals.lua `G.handlist`)
    assert_eq!(telescope(&run).as_deref(), Some("Flush"));
    for seed in 0..20 {
        let shown = celestial(&run, hands.clone(), 3, &mut Stream::new(seed));
        assert!(shown.len() == 3 && shown[0] == "Flush" && !shown[1..].contains(&shown[0]) && shown[1] != shown[2], "{shown:?}");
    }
    assert_eq!(celestial(&run, hands, 9, &mut Stream::new(1)).len(), 4);
    run.hand_levels.values_mut().for_each(|l| l.played = 0);
    assert_eq!(telescope(&run), None, "none played");
}

/// A shop with these jokers on screen (key, price, what each sells for)
#[cfg(test)]
fn shop_of(jokers: &[(&str, i64, i64)]) -> save::Shop {
    let card = |&(k, cost, sells): &(&str, i64, i64)| serde_json::json!({"key": k, "name": k, "edition": null, "eternal": false, "perishable": null, "rental": false, "debuff": false, "cost": cost, "sell_value": sells, "ability": {}});
    serde_json::from_value(serde_json::json!({"jokers": jokers.iter().map(card).collect::<Vec<_>>(), "other_cards": [], "vouchers": [], "boosters": [], "reroll_cost": 5, "free_rerolls": 0})).unwrap()
}

/// A perishable Credit Card lends until its rounds run out and one the save holds debuffed never, each
/// told by itself: selling the dead one leaves the working one's $20. A Chaos the Clown alike
#[test]
fn a_perished_joker_lends_and_rerolls_nothing() {
    let run = |cards: &[(&str, Option<i64>, bool)]| {
        let mut r = test_judge(&cards.iter().map(|c| (c.0, None, 0)).collect::<Vec<_>>(), &[], 5).run;
        for (j, c) in r.jokers.iter_mut().zip(cards) {
            (j.perishable, j.debuff) = (c.1, c.2);
        }
        Judge::of_run("test", r, 10).map_err(|e| e.0).unwrap()
    };
    let j = run(&[("j_credit_card", Some(0), true), ("j_credit_card", Some(2), false), ("j_chaos", Some(1), false)]);
    let mut js = j.held.clone();
    assert_eq!((j.debt_floor(&js), j.debt_floor(&js[1..]), j.debt_floor(&js[..1])), (-20.0, -20.0, 0.0));
    assert_eq!(Judge::chaos(&js), 1);
    js.iter_mut().for_each(Held::round_over);
    assert_eq!((j.debt_floor(&js), Judge::chaos(&js)), (-20.0, 0));
    js.iter_mut().for_each(Held::round_over);
    assert_eq!((j.debt_floor(&js), js[0].left, js[1].left), (0.0, Some(0), Some(0)));
    // (one that lasts)
    let lasts = run(&[("j_credit_card", None, false)]);
    let mut js = lasts.held.clone();
    js.iter_mut().for_each(Held::round_over);
    assert_eq!(lasts.debt_floor(&js), -20.0);
}

/// Through a branch's rounds: a perishable Credit Card and To the Moon stop with their last round
#[test]
fn a_perishable_stops_paying_on_the_way() {
    let money = |key: &str, dollars: f64, left: Option<i64>, dead: bool, scaling: f64| {
        let mut r = test_judge(&[(key, None, 0)], &[], 5).run;
        (r.jokers[0].perishable, r.jokers[0].debuff, r.dollars, r.base_reroll_cost) = (left, dead, dollars, 1000);
        r.ante_scaling = scaling;
        // (the $1 the game's To the Moon adds, as the judge reads it)
        r.jokers[0].ability["extra"] = 1.into();
        r.interest_amount = 1 + (key == "j_to_the_moon" && !dead) as i64;
        let mut j = Judge::of_run("test", r, 60).map_err(|e| e.0).unwrap();
        // (a joker that helps, in every shop ahead; for the Moon none)
        j.pool = if key == "j_credit_card" { std::array::from_fn(|_| vec![("j_duo".to_string(), 8)]) } else { Default::default() };
        j.run.blinds[2].target = 300.0;
        j.run.shop_rates.joker = 1e9;
        let text = j.judge_option("test", "leave", 1).0;
        text.lines().find(|l| l.contains("spend:")).unwrap().rsplit('$').next().unwrap().parse::<f64>().unwrap()
    };
    // (in debt at the next ante's shops, whose blinds some size of which the joker helps to beat)
    let owes: Vec<(f64, f64)> = [0.02, 0.05, 0.1, 0.2].map(|x| (money("j_credit_card", -18.0, None, false, x), money("j_credit_card", -18.0, Some(1), false, x))).into();
    assert!(owes.iter().any(|(lasts, perishes)| lasts < perishes), "{owes:?}");
    // ($100: the interest is $5 a round, $5 more with the Moon; three rounds to the next boss)
    let moon = |left, dead| money("j_to_the_moon", 100.0, left, dead, 1.0);
    assert_eq!((moon(None, false) - moon(Some(1), false), moon(None, false) - moon(Some(0), true)), (15.0, 15.0));
}

/// The Mouth's deals in the chained rounds: a Loyalty Card added as The Mouth comes up, after two
/// blinds of a hand each, plays there as one added in a run that starts at it, on the same draws
#[test]
fn a_loyalty_card_added_at_the_mouth_counts_from_there() {
    let mut run = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &[], 5).run;
    (run.blinds[2].key, run.blinds[2].name) = ("bl_mouth".into(), "The Mouth".into());
    for h in balatro_advisor::engine::HandType::ALL {
        run.hand_levels.entry(h.name().into()).or_insert_with(|| serde_json::from_value(serde_json::json!({"level": 1, "chips": 20.0, "mult": 2.0, "s_chips": 20.0, "s_mult": 2.0, "l_chips": 10.0, "l_mult": 1.0, "played": 1, "played_this_round": 0, "visible": true})).unwrap());
    }
    let odds = |run: &save::RunState, before: usize, seed: u64| {
        let n = whatif::chained_rounds(run, GameData::bundled()).unwrap().len();
        let row = |k: usize| ["j_joker", "j_jolly", "j_loyalty_card"][..if k < before { 2 } else { 3 }].iter().map(|s| s.to_string()).collect::<Vec<_>>();
        whatif::chained(run, GameData::bundled(), &(0..n).map(row).collect::<Vec<_>>(), 400, seed).unwrap().rounds[before].1
    };
    // (a target won now and then)
    let mut alone = run.clone();
    let won = |alone: &mut save::RunState, t: f64| {
        alone.blinds[2].target = t;
        (0.2..0.8).contains(&odds(alone, 0, 7 + 2 * 0x9e37_79b9))
    };
    let target = (1..30).map(|k| k as f64 * 50.0).find(|&t| won(&mut alone, t)).expect("a target");
    run.blinds[2].target = target;
    for b in &mut run.blinds[..2] {
        (b.state, b.target) = ("Upcoming".into(), 1.0);
    }
    // (each round's draws are seeded by its place: `whatif::chained`)
    let (after, first) = (odds(&run, 2, 7), odds(&alone, 0, 7 + 2 * 0x9e37_79b9));
    assert_eq!(after, first);
}

/// An Investment Tag held pays its $25 once, with this ante's boss: in the money left at the next one
#[test]
fn an_investment_tag_pays_with_the_boss() {
    let at_the_next_boss = |tags: &[&str]| {
        let mut j = test_judge(&[("j_joker", None, 0)], &[], 5);
        // (nothing to buy: what comes in stays, past the interest cap)
        j.pool = Default::default();
        (j.run.dollars, j.run.tags) = (100.0, tags.iter().map(|t| t.to_string()).collect());
        let text = j.judge_option("test", "leave", 2).0;
        let line = text.lines().find(|l| l.contains("spend:")).unwrap().to_string();
        line.rsplit('$').next().unwrap().parse::<f64>().unwrap()
    };
    let none = at_the_next_boss(&[]);
    assert_eq!(at_the_next_boss(&["tag_investment"]) - none, 25.0);
    assert_eq!(at_the_next_boss(&["tag_investment", "tag_juggle", "tag_investment"]) - none, 50.0);
}

/// A joker on screen sells for what the save says, a free one not for $1
#[test]
fn a_free_joker_on_screen_sells_for_its_worth() {
    let mut j = test_judge(&[], &[], 5);
    j.pool = Default::default();
    // (no interest and no reroll to pay: the sale's money alone)
    (j.run.dollars, j.run.interest_cap, j.run.base_reroll_cost) = (3.0, 0, 1000);
    j.run.shop = Some(shop_of(&[("j_duo", 0, 4)]));
    let text = j.judge_option("test", "joker:j_duo+sell:j_duo+leave", 2).0;
    assert!(text.contains("(+4.0)"), "{text}");
}

/// The sale nobody named for a card that makes a joker is one that pays for the card, where one does
#[test]
fn a_sale_for_a_made_jokers_room_pays_for_the_card() {
    let played = |dollars: f64, row: [(&str, i64); 2]| {
        let mut j = test_judge(&row.map(|r| (r.0, None, 0)), &[], 2);
        j.run.dollars = dollars;
        j.held.iter_mut().zip(row).for_each(|(h, r)| h.sell = r.1);
        j.judge_option("test", "tarot:c_judgement:3", 2).1
    };
    assert!(played(1.0, [("j_egg", 1), ("j_joker", 3)]).is_ok());
    // in debt on a Credit Card, not the card itself
    assert!(played(-5.0, [("j_credit_card", 1), ("j_joker", 1)]).is_ok());
    assert!(played(0.0, [("j_egg", 1), ("j_joker", 1)]).unwrap_err().contains("$3 with $0 left"));
    // (not on the credit of the card its room sells)
    let mut only = test_judge(&[("j_credit_card", None, 0)], &[], 1);
    only.run.dollars = -5.0;
    assert!(only.judge_option("test", "tarot:c_judgement:3", 2).1.unwrap_err().contains("$3 with $-5 left"));
}

/// A sale named for two lists' own cards is made once, whatever the second is for; two of one list
/// are two; and one for the joker The Fool would have copied isn't made where he copies something else
#[test]
fn a_sale_two_lists_name_is_made_once() {
    let pack = |j: &mut Judge, k: &str| {
        j.run.screen = save::Screen::BuffoonPack;
        j.run.open_pack = vec![serde_json::from_value(serde_json::json!({"key": k, "name": k, "set": "Joker", "cost": 4, "edition": null, "card": null})).unwrap()];
    };
    let mut j = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &["c_judgement"], 2);
    pack(&mut j, "j_duo");
    let played = |j: &Judge, o: &str| j.judge_option("test", o, 2).1;
    assert!(played(&j, "sell:j_joker+held:c_judgement+@sell:j_joker+@pick:j_duo").is_ok());
    // the pack's pick and the shop's joker behind it
    j.run.shop = Some(shop_of(&[("j_trio", 4, 2)]));
    assert!(played(&j, "@sell:j_joker+@pick:j_duo+sell:j_joker+joker:j_trio").is_ok());
    // (a pair's two copies sold under one name, each for its own room)
    let two = test_judge(&[("j_joker", None, 0), ("j_joker", None, 0)], &[], 2);
    let skipped = |o: &str, b: &Branch, last: Option<&str>| {
        let steps = sequence(o).unwrap().0;
        (0..steps.len()).filter(|&n| sale_not_made(&steps, n, b, last)).collect::<Vec<_>>()
    };
    assert_eq!(skipped("sell:j_joker+joker:j_duo+sell:j_joker+joker:j_trio", &branch_of(&two), None), [0; 0]);
    // The Fool: Mercury used before it is what he copies, where the save's last was a Judgement
    let fool = "held:c_mercury+@sell:j_joker+@tarot:c_fool:0";
    let used = |last: &str| Branch { last: Some(last.into()), ..branch_of(&two) };
    assert_eq!(skipped(fool, &used("c_mercury"), Some("c_judgement")), [1]);
    assert_eq!(skipped(fool, &used("c_judgement"), Some("c_judgement")), [0; 0]);
}

/// A shop's card a Coupon Tag made free isn't the same card in the open pack: it's bought into a slot
/// and used in a blind
#[test]
fn a_free_shop_card_is_not_the_packs() {
    let j = test_judge_dealt(&[("j_joker", None, 0)], &[], 5, &[(14, "Spades"), (13, "Clubs")], &["c_death", "c_fool"]);
    let waiting = |o: &str| j.as_usable(sequence(o).unwrap().0).1.len();
    assert_eq!((waiting("tarot:c_death:0"), waiting("@tarot:c_death:0"), waiting("@tarot:c_fool:0+tarot:c_death:0")), (0, 0, 1));
}

/// The copy of a Negative sells for half its own price, what it gained on top kept
#[test]
fn a_negatives_copy_sells_for_half_its_price() {
    let held = |ed: Option<&'static str>, sell: i64, rental: bool| Held { key: "j_x".into(), ed, sell, eternal: false, rental, copies: false, left: Some(3) };
    // (an $8 joker: $4, Negative $6; a $4 one: $2, Negative $4)
    let copy = |h: Held, price: i64| { let c = h.copied(price); (c.ed, c.sell, c.left) };
    assert_eq!(copy(held(Some("negative"), 6, false), 8), (None, 4, Some(3)));
    assert_eq!(copy(held(Some("negative"), 4, false), 4), (None, 2, Some(3)));
    assert_eq!(copy(held(Some("negative"), 13, false), 4), (None, 11, Some(3)));
    assert_eq!(copy(held(Some("negative"), 1, true), 8), (None, 1, Some(3)));
    assert_eq!(copy(held(Some("foil"), 5, false), 8), (Some("foil"), 5, Some(3)));
}

/// A used Chaos the Clown sold for a card's joker, and another one made: the new one's reroll is free
#[test]
fn a_chaos_the_clown_sold_and_made_in_one_step_brings_its_reroll() {
    let mut j = test_judge(&[("j_chaos", None, 0)], &[], 1);
    j.pool = std::array::from_fn(|_| vec![("j_chaos".to_string(), 4)]);
    let mut b = Branch { here: Here { chaos: 1, ..Here::default() }, ..branch_of(&j) };
    assert_eq!(j.use_card(&mut b, "c_judgement", &mut Stream::new(1), 0, true), Ok(true));
    b.here.row_now(Judge::chaos(&b.js));
    assert_eq!((b.js.len(), b.here.left), (1, 1));
}

/// A full row has room only by a sale that frees a slot (`Board::slots_freed_by_sale`): not a
/// Negative's, whose slot goes with it, nor a charged Invisible Joker's, whose copy takes it; and
/// an option's own sale that frees none isn't followed by another nobody named
#[test]
fn a_full_row_has_room_only_by_a_sale_that_frees_a_slot() {
    let c = Held { key: "j_blueprint".into(), ed: None, sell: 5, eternal: false, rental: false, copies: false, left: None };
    let room = |jokers: &[(&str, Option<&str>, i64)], slots: i64| {
        let j = test_judge(jokers, &[], slots);
        let frees: Vec<usize> = j.makes_room(&j.held).collect();
        (frees, j.no_room(&j.held, &c, false).is_none(), j.no_room(&j.held, &c, true).is_none())
    };
    assert_eq!(room(&[("j_joker", None, 0), ("j_jolly", Some("negative"), 0)], 2), (vec![0], true, false));
    assert_eq!(room(&[("j_invisible", None, 2), ("j_jolly", Some("negative"), 0)], 2), (vec![], false, false), "neither makes room");
    assert_eq!(room(&[("j_invisible", None, 1), ("j_jolly", Some("negative"), 0)], 2), (vec![0], true, false), "not charged yet");
    assert_eq!(room(&[("j_invisible", None, 2)], 1), (vec![0], true, false), "nothing to copy");
    assert_eq!(room(&[("j_joker", None, 0)], 2), (vec![0], true, true));
    // as the engine counts it
    let j = test_judge(&[("j_invisible", None, 2), ("j_jolly", Some("negative"), 0), ("j_joker", None, 0)], &[], 3);
    let board = balatro_advisor::engine::score::Board::from_run(&j.run, j.data);
    assert_eq!((0..3).map(|i| j.free_after_sale(&j.held, i)).collect::<Vec<_>>(), (0..3).map(|i| board.slots_freed_by_sale(i)).collect::<Vec<_>>());
}

/// No joker dealt is one you hold, one on the shop's screen or another of the same deal
#[test]
fn no_joker_is_dealt_twice() {
    let mut j = test_judge(&[("j_joker", None, 0)], &[], 5);
    let keys = ["j_joker", "j_sly", "j_half", "j_jolly", "j_zany"];
    j.pool = std::array::from_fn(|_| keys.map(|k| (k.to_string(), 4)).to_vec());
    let mut b = branch_of(&j);
    b.here.cards = vec![(Held { key: "j_sly".into(), ..j.held[0].clone() }, 4.0)];
    for t in 0..50 {
        let mut dealt: Vec<String> = j.deal(3, &mut Stream::new(t), &mut Stream::new(t ^ SIDE), 1.0, Judge::there(&b)).into_iter().map(|h| h.key).collect();
        dealt.sort();
        assert_eq!(dealt, ["j_half", "j_jolly", "j_zany"], "trial {t}");
    }
    // (nor one an open pack shows)
    b.pack = vec![Held { key: "j_zany".into(), ..j.held[0].clone() }];
    assert_eq!(j.deal(3, &mut Stream::new(1), &mut Stream::new(2), 1.0, Judge::there(&b)).len(), 2);
}

/// A charged Invisible Joker sold leaves a copy of one of the others, each as likely, a Negative's
/// without its edition; any other sale only takes the joker off
#[test]
fn a_charged_invisible_jokers_sale_leaves_a_copy() {
    let j = test_judge(&[("j_invisible", None, 2), ("j_jolly", Some("negative"), 0), ("j_joker", None, 0)], &[], 3);
    let mut made = [0; 2];
    for t in 0..200 {
        let mut js = j.held.clone();
        assert_eq!(j.sell(&mut js, 0, &mut Stream::new(step_seed(0xc09, t, 0))), 1);
        assert_eq!((js.len(), js[2].ed), (3, None));
        made[(js[2].key == "j_joker") as usize] += 1;
    }
    assert!(made.iter().all(|&n| (70..=130).contains(&n)), "{made:?}");
    let mut js = j.held.clone();
    j.sell(&mut js, 2, &mut Stream::new(1));
    assert_eq!(js.iter().map(|h| h.key.as_str()).collect::<Vec<_>>(), ["j_invisible", "j_jolly"]);
}

/// The advice's values of the tarots and spectrals, on few rounds and few jokers left for the shops to
/// offer (`Judge::tarot` reads the full analysis: a minute)
#[cfg(test)]
fn quick_tarots(run: &save::RunState) -> Vec<advise::TarotValue> {
    let data = GameData::bundled();
    let mut run = run.clone();
    run.banned_keys = data.jokers().filter(|c| c.rarity != Some(4) && !matches!(c.key.as_str(), "j_sly" | "j_duo" | "j_half")).map(|c| c.key.clone()).collect();
    advise::analyze(&run, data, None, &advise::Options { sims: 4, screen_sims: 4, hand_samples: 20, ..Default::default() }).tarots
}

/// A branch of `j` before any step, with $10
#[cfg(test)]
fn branch_of(j: &Judge) -> Branch {
    Branch::start(&j.held, &j.run, 10.0, Here::default())
}

/// What a use can change on a branch
#[cfg(test)]
type Left = (Vec<String>, Vec<String>, Option<usize>, f64, Vec<String>, Option<String>);

#[cfg(test)]
fn left(b: &Branch) -> Left {
    (b.js.iter().map(Held::spec).collect(), b.rest.lv.clone(), b.rest.deck.as_ref().map(Vec::len), b.money, b.used.clone(), b.last.clone())
}

/// A card you hold used before the pack's pick leaves its slot free and is the last one used
#[test]
fn a_held_card_used_first_changes_what_the_next_card_does() {
    let j = test_judge(&[("j_joker", None, 0)], &["c_mercury", "c_temperance"], 5);
    let fool = |b: &mut Branch| j.use_card(b, "c_fool", &mut Stream::new(1), 0, true);
    // both slots full: The Fool has none to make its copy in, so the game doesn't let you use it,
    // and what it would copy stays the save's Pluto
    let mut b = branch_of(&j);
    assert!(fool(&mut b).unwrap_err().contains("no free consumable slot"));
    assert_eq!((b.rest.lv.len(), b.last.as_deref()), (0, Some("c_pluto")));
    // Mercury used first: a slot free, and Mercury copied, not Pluto
    let mut b = branch_of(&j);
    b.used.push("c_mercury".into());
    j.level(&mut b, "Pair");
    assert_eq!((j.holding(&b), b.last.as_deref()), (vec!["c_temperance"], Some("c_mercury")));
    assert_eq!(fool(&mut b), Ok(true));
    assert_eq!((b.rest.lv, b.last.as_deref()), (vec!["Pair".to_string(); 2], Some("c_mercury")));
}

/// A card the game wouldn't let you use (card.lua `Card:can_use_consumeable`, Ankh's `check_use`)
/// changes nothing on the branch: an option that names it isn't judged, one that turned up in a
/// pack is kept
#[test]
fn a_card_the_game_wont_let_you_use_changes_nothing() {
    let eternal = |mut j: Judge| {
        j.held.iter_mut().for_each(|h| h.eternal = true);
        j
    };
    let (foil, plain) = (("j_joker", Some("foil"), 0), ("j_joker", None, 0));
    let (free, full) = (test_judge(&[plain], &[], 5), test_judge(&[plain], &["c_mercury", "c_venus"], 5));
    let (editions, none) = (test_judge(&[foil], &[], 5), test_judge(&[], &[], 5));
    let (row, stuck) = (test_judge(&[plain], &[], 1), eternal(test_judge(&[plain], &[], 1)));
    // each with no room, nothing to go on or nothing to copy, and where it can be used
    let cases = [
        ("c_fool", &full, "no free consumable slot", &free),
        ("c_emperor", &full, "no free consumable slot", &free),
        ("c_high_priestess", &full, "no free consumable slot", &free),
        ("c_wheel_of_fortune", &editions, "no joker without an edition", &free),
        ("c_hex", &editions, "no joker without an edition", &free),
        ("c_ectoplasm", &none, "no joker without an edition", &free),
        ("c_ankh", &none, "no joker to copy", &free),
        ("c_ankh", &row, "no free joker slot", &free),
        ("c_judgement", &stuck, "no joker whose sale makes one", &row),
        ("c_wraith", &stuck, "no joker whose sale makes one", &free),
        ("c_soul", &stuck, "no joker whose sale makes one", &free),
    ];
    for (key, cant, why, can) in cases {
        let mut b = branch_of(cant);
        let e = cant.use_card(&mut b, key, &mut Stream::new(1), 0, true).unwrap_err();
        assert!(e.contains(why), "{key}: {e}");
        assert_eq!(cant.use_card(&mut b, key, &mut Stream::new(1), 0, false), Ok(false), "{key}");
        assert_eq!(left(&b), left(&branch_of(cant)), "{key}");
        assert_eq!(can.cant_use(&branch_of(can), key), None, "{key}");
    }
    // The Fool copies the last tarot or planet used, never another Fool
    for last in [None, Some("c_fool".to_string())] {
        let mut b = Branch { last: last.clone(), ..branch_of(&free) };
        assert!(free.use_card(&mut b, "c_fool", &mut Stream::new(1), 0, true).unwrap_err().contains("nothing for it to copy"));
        assert_eq!(b.last, last);
    }
}

/// A card that goes on cards in hand is used only where one is worth it: The Lovers, kept by its
/// target race, is as if never named; The Hanged Man destroys its two, and a second card changing
/// that deck isn't played. A card valued on the hands you'd hold is used in the trials whose hand has
/// a card for it, and kept in the others
#[test]
fn a_card_on_cards_is_used_only_where_one_is_worth_it() {
    use balatro_advisor::engine::consumable::{apply, card_effect};
    let hand = [(14, "Spades"), (13, "Clubs"), (3, "Clubs"), (2, "Diamonds")];
    let j = test_judge_dealt(&[("j_joker", None, 0)], &["c_lovers", "c_hanged_man"], 5, &hand, &["c_magician"]);
    // the advice's values as its target race writes them (`TarotValue::targets`, `deck`): on the hand
    // dealt with cards or none, on the hands you'd hold a deck for each
    let on = |key: &str, at: &[usize]| apply(card_effect(key, &j.data.center(key).unwrap().config).unwrap().0, &j.fresh, at);
    let value = |key: &str, at: &[usize]| {
        advise::TarotValue {
            key: key.into(), name: key.into(), p_win: 0.5, note: String::new(), simulated: true, per_shop: 0.0, reach: 0.5, reach_now: 0.5, money_gain: 0.0,
            deck: Some(on(key, at)), spectral: false, decks: vec![], long_mult: None, target: None, use_effect: None, offered: None, round: (0, 0, 0), kept: vec![], targets_later: false,
            targets: (!at.is_empty()).then(|| advise::Targets { places: vec![0; at.len()], cards: vec![String::new(); at.len()], ordered: false }),
        }
    };
    let hands = advise::TarotValue { targets_later: true, targets: None, deck: None, decks: vec![(0.5, j.fresh.clone()), (0.5, on("c_chariot", &[5]))], ..value("c_chariot", &[5]) };
    let nowhere = advise::TarotValue { decks: vec![(0.5, j.fresh.clone()); 2], ..hands.clone() };
    assert!(j.tarots.set(vec![value("c_lovers", &[]), value("c_hanged_man", &[0, 13]), value("c_magician", &[12]), hands]).is_ok());
    let mut b = branch_of(&j);
    assert!(j.use_card(&mut b, "c_lovers", &mut Stream::new(1), 0, true).unwrap_err().contains("no card in hand worth"));
    assert_eq!(j.use_card(&mut b, "c_lovers", &mut Stream::new(1), 0, false), Ok(false));
    assert_eq!(left(&b), left(&branch_of(&j)));
    assert_eq!(j.use_card(&mut b, "c_hanged_man", &mut Stream::new(1), 0, true), Ok(true));
    assert_eq!((b.rest.deck.as_ref().map(Vec::len), b.last.as_deref()), (Some(j.fresh.len() - 2), Some("c_hanged_man")));
    // (the pick after it: named, the option isn't judged; the last card used stays the one that was)
    assert!(j.use_card(&mut b, "c_magician", &mut Stream::new(1), 0, true).unwrap_err().contains("isn't played"));
    assert_eq!((b.rest.deck.as_ref().map(Vec::len), b.last.as_deref()), (Some(j.fresh.len() - 2), Some("c_hanged_man")));
    // on the hands you'd hold: used in some trials, kept in the rest, by the hand each draws
    let trials: Vec<(bool, Option<String>)> = (0..16)
        .map(|t| {
            let mut b = branch_of(&j);
            (j.use_card(&mut b, "c_chariot", &mut Stream::new(t), 0, true).unwrap(), b.last)
        })
        .collect();
    assert!(trials.iter().all(|(used, last)| last.as_deref() == Some(if *used { "c_chariot" } else { "c_pluto" })), "{trials:?}");
    assert!(trials.iter().any(|x| x.0) && trials.iter().any(|x| !x.0));
    let none = test_judge(&[("j_joker", None, 0)], &[], 5);
    assert!(none.tarots.set(vec![nowhere]).is_ok());
    assert!(none.use_card(&mut branch_of(&none), "c_chariot", &mut Stream::new(1), 0, true).unwrap_err().contains("no card in hand worth"));
    // through the option as the picks write it (both slots full: one the pack shows is used from it)
    assert_eq!(j.free_slots(&branch_of(&j)), 0);
    assert!(j.judge_option("test", "tarot:c_magician:0", 2).1.is_ok());
    let played = |o: &str| j.judge_option("test", o, 2).1;
    assert!(played("held:c_lovers+@tarot:c_magician:0").unwrap_err().contains("c_lovers: can't be used"));
    assert!(played("held:c_hanged_man+@tarot:c_magician:0").unwrap_err().contains("isn't played"));
    assert!(played("held:c_hanged_man+@skip").is_ok());
}

/// With no hand dealt, a card that goes on cards waits for a blind, one you hold and one bought here: it
/// comes after the pack's pick, the shop's steps and the rest of the shop, its slot full and the last
/// card used as they were for them; it draws the same cards there. Every other one is used first, as
/// with a hand dealt
#[test]
fn a_held_card_that_needs_a_hand_waits_for_a_blind() {
    let shop = test_judge(&[("j_joker", None, 0)], &["c_magician", "c_temperance"], 5);
    let dealt = test_judge_dealt(&[("j_joker", None, 0)], &["c_magician", "c_temperance"], 5, &[(14, "Spades"), (13, "Clubs")], &["c_fool"]);
    let named = |v: Steps| v.into_iter().map(|(i, s)| (i, s.to_string())).collect::<Vec<_>>();
    // (the steps made here, the uses that wait)
    let order = |j: &Judge, o: &str| {
        let (here, later) = j.as_usable(sequence(o).unwrap().0);
        (named(here), named(later))
    };
    let s = |i: usize, s: &str| (i, s.to_string());
    let beside = "held:c_magician+@pick:j_ice_cream";
    assert_eq!(order(&shop, beside), (vec![s(0, "pick:j_ice_cream")], vec![s(16, "held:c_magician")]));
    assert_eq!(order(&dealt, beside), (vec![s(16, "held:c_magician"), s(0, "pick:j_ice_cream")], vec![]));
    assert_eq!(order(&shop, "held:c_temperance+@pick:j_ice_cream"), (vec![s(16, "held:c_temperance"), s(0, "pick:j_ice_cream")], vec![]));
    // one bought waits too, behind a pack that dealt a hand as well; one that pack shows doesn't
    let death = "tarot:c_death:3";
    assert_eq!(order(&shop, death), (vec![s(0, death)], vec![s(0, death)]));
    assert_eq!(order(&dealt, "@tarot:c_fool:0+tarot:c_death:3"), (vec![s(0, "tarot:c_fool:0"), s(16, death)], vec![s(16, death)]));
    let own = test_judge_dealt(&[("j_joker", None, 0)], &[], 5, &[(14, "Spades"), (13, "Clubs")], &["c_death"]);
    assert_eq!(order(&own, "@tarot:c_death:0"), (vec![s(0, "tarot:c_death:0")], vec![]));
    // by the screen, not the cards on it: a pack saved as it opens has no hand dealt yet, and deals one
    let mut opening = test_judge(&[("j_joker", None, 0)], &["c_magician"], 5);
    opening.run.screen = save::Screen::TarotPack;
    assert_eq!(order(&opening, "held:c_magician+@tarot:c_fool:0"), (vec![s(16, "held:c_magician"), s(0, "tarot:c_fool:0")], vec![]));
    // one bought needs a slot to wait in, one that needs no hand is used from the shop
    let bought = |j: &Judge, o: &str| j.judge_option("test", o, 2).1;
    assert!(bought(&shop, "tarot:c_death:3").unwrap_err().contains("no free consumable slot to buy it into"));
    assert!(bought(&shop, "tarot:c_hermit:3").is_ok());
    // The Fool after it: both slots still full, where a used card would have left it one
    let e = shop.judge_option("test", "held:c_magician+tarot:c_fool:3", 2).1.unwrap_err();
    assert!(e.contains("c_fool: can't be used: no free consumable slot"), "{e}");
}

/// What a card pays in a blind isn't there to spend in the shop before it: Immolate's $20, held or
/// bought with the last dollars, buys no joker and no reroll here, so shopping on is walking out
#[test]
fn immolates_money_comes_after_the_shop() {
    let at = |held: &[&str], dollars: f64, option: &str| {
        let mut j = test_judge(&[("j_joker", None, 0)], held, 5);
        j.run.dollars = dollars;
        j.run.shop = Some(serde_json::from_value(serde_json::json!({"jokers": [{"key": "j_duo", "name": "The Duo", "edition": null, "eternal": false, "perishable": null, "rental": false, "debuff": false, "cost": 8, "sell_value": 4, "ability": {}}], "other_cards": [], "vouchers": [], "boosters": [], "reroll_cost": 5, "free_rerolls": 0})).unwrap());
        assert!(j.tarots.set(quick_tarots(&j.run)).is_ok());
        let take = |o: &str| j.judge_option("test", o, 4).1.unwrap().into_iter().map(|t| t.take).collect::<Vec<_>>();
        (take(option), take(&format!("{option}+leave")))
    };
    for (held, dollars, option) in [(&["c_immolate"][..], 0.0, "held:c_immolate"), (&[], 4.0, "tarot:c_immolate:4")] {
        let (shopped, out) = at(held, dollars, option);
        assert_eq!(shopped, out, "{option}");
    }
    // (with the money in hand there is something to buy: else this shows nothing)
    let (shopped, out) = at(&["c_immolate"], 20.0, "held:c_immolate");
    assert_ne!(shopped, out);
}

/// On a full row the sale that makes room for Judgement's, Wraith's or The Soul's joker comes before
/// anyone sees it: the same joker goes whatever comes, the one named where the option names one, and
/// nobody sells a second. Wraith takes the sale's money too
#[test]
fn a_card_that_makes_a_joker_sells_before_the_roll() {
    // (the save's own jokers do nothing here, their abilities empty: a Joker not among them is a real one)
    let mut j = test_judge(&[("j_egg", None, 0), ("j_credit_card", None, 0)], &[], 2);
    j.held[0].key = "j_joker".into();
    (j.sims, j.run.blinds[2].target) = (60, 1000.0);
    let rolls = |key: &str, first: &str| -> Vec<Branch> {
        (0..12)
            .map(|t| {
                let mut b = branch_of(&j);
                if !first.is_empty() {
                    let i = b.js.iter().position(|h| h.key == first).unwrap();
                    b.money += b.js.remove(i).sell as f64;
                }
                assert_eq!(j.use_card(&mut b, key, &mut Stream::new(t), 0, true), Ok(true));
                b
            })
            .collect()
    };
    for key in ["c_judgement", "c_wraith"] {
        // the one that does nothing for you goes, on every roll; named, the other
        // (the one sold can come again: it's back in the pool)
        for (first, stays) in [("", "j_joker"), ("j_joker", "j_credit_card")] {
            let bs = rolls(key, first);
            assert!(bs.iter().all(|b| b.js[0].key == stays && b.js.len() <= 2), "{key} {first}: {:?}", bs.iter().map(|b| left(b).0).collect::<Vec<_>>());
            assert!(bs.iter().map(|b| b.js.last().unwrap().key.clone()).collect::<std::collections::HashSet<_>>().len() > 3, "{key}: each roll its own");
            // ($10 and the sale's $1; Wraith leaves none of it: only what its joker sold for, if it did)
            for b in &bs {
                let (base, sold) = (if key == "c_wraith" { 0.0 } else { 11.0 }, b.js.len() < 2);
                assert!(if sold { b.money > base } else { b.money == base }, "{key} {first}: ${} with {}", b.money, b.js.len());
            }
        }
    }
    // a named sale that frees no slot isn't followed by another nobody named
    let neg = test_judge(&[("j_joker", None, 0), ("j_jolly", Some("negative"), 0)], &["c_judgement"], 2);
    let played = |o: &str| neg.judge_option("test", o, 2).1;
    for o in ["sell:j_jolly+held:c_judgement", "sell:j_jolly+tarot:c_judgement:3"] {
        assert!(played(o).unwrap_err().contains("no room after its sale"), "{o}");
    }
    assert!(played("sell:j_joker+held:c_judgement").is_ok());
}

/// A card draws the same joker with its sale named as without, and where every sale leaves the same (a
/// board that never beats the boss) the one sold doesn't go by its place in the row
#[test]
fn a_sale_changes_no_roll_and_ties_go_by_no_place() {
    let first = |o: &str| sequence(o).unwrap().0.last().unwrap().0;
    assert_eq!(first("sell:j_a+tarot:c_judgement:3"), first("tarot:c_judgement:3"));
    assert_eq!(first("sell:j_a+held:c_wraith"), first("held:c_wraith"));
    let left_of = |row: [&str; 2]| {
        let mut j = test_judge(&row.map(|k| (k, None, 0)), &[], 2);
        (j.sims, j.run.blinds[2].target) = (60, 1e30);
        let mut b = branch_of(&j);
        j.make_room(&mut b, |_, _| true);
        left(&b).0
    };
    assert_eq!(left_of(["j_egg", "j_credit_card"]), left_of(["j_credit_card", "j_egg"]));
}

/// A card that turns up and makes a joker is left alone on a row full only since the save (its value
/// is a free slot's), used on one full in the save
#[test]
fn a_made_card_sells_nothing_for_a_value_read_on_a_free_slot() {
    for (slots, used) in [(3, false), (2, true)] {
        let mut j = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &[], slots);
        j.run.last_tarot_planet = Some("c_judgement".into());
        assert!(j.tarots.set(quick_tarots(&j.run)).is_ok());
        assert!(j.tarot("c_judgement").and_then(|t| t.long_mult).is_some_and(|m| m > 1.0), "{slots} slots");
        let mut b = branch_of(&j);
        while (b.js.len() as i64) < slots {
            b.js.push(b.js[0].clone());
        }
        assert_eq!(j.worth_using(&b, "c_judgement").is_some(), used, "{slots} slots");
        // (The Fool copying one the same)
        assert!(j.tarot("c_fool").and_then(|t| t.long_mult).is_some_and(|m| m > 1.0), "{slots} slots");
        assert_eq!(j.worth_using(&b, "c_fool").is_some(), used, "{slots} slots: The Fool");
    }
}

/// Two cards that make a joker name the same sale, each read alone: the second sells what's best to
/// sell then. And a sale nobody named pays its part of the card's price, as a joker's does
#[test]
fn a_second_card_that_makes_a_joker_sells_another() {
    let mut j = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &["c_judgement"], 2);
    let (twice, one) = ("sell:j_joker+held:c_judgement+@sell:j_joker+@tarot:c_judgement:0", "sell:j_joker+held:c_judgement+sell:j_joker");
    let played = |j: &Judge, o: &str| j.judge_option("test", o, 2).1;
    assert!(played(&j, twice).is_ok(), "{:?}", played(&j, twice));
    assert!(played(&j, one).unwrap_err().contains("no j_joker to sell"));
    // of two copies of a joker one is sold by name: the other isn't taken for it
    let steps = sequence("sell:j_joker:2+held:c_judgement+@sell:j_joker:2+@tarot:c_judgement:0").unwrap().0;
    let two = test_judge(&[("j_joker", None, 0), ("j_joker", None, 0)], &["c_judgement"], 2);
    assert_eq!((0..steps.len()).map(|n| sale_not_made(&steps, n, &branch_of(&two), None)).collect::<Vec<_>>(), [false, false, true, false]);
    // $2 and a sale for a $3 card; a free slot, no sale: not paid
    j.run.dollars = 2.0;
    assert!(j.held.iter().all(|h| h.sell >= 1));
    assert!(played(&j, "tarot:c_judgement:3").is_ok());
    let mut free = test_judge(&[("j_joker", None, 0), ("j_jolly", None, 0)], &[], 3);
    free.run.dollars = 2.0;
    assert!(played(&free, "tarot:c_judgement:3").unwrap_err().contains("$3 with $2 left"));
}

/// The joker a card made is sold where the row does better without it (a Joker Stencil's empty slot),
/// kept where it does no worse
#[test]
fn a_made_joker_that_costs_you_is_sold() {
    let mut j = test_judge(&[("j_stencil", None, 0)], &[], 5);
    j.sims = 60;
    let c = |k: &str| Held { key: k.into(), ed: None, sell: 3, eternal: false, rental: false, copies: false, left: None };
    let with = |k: &str| {
        let mut b = branch_of(&j);
        j.keep_or_sell(&mut b, c(k));
        (b.js.len(), b.money)
    };
    assert_eq!((with("j_credit_card"), with("j_trio")), ((1, 13.0), (2, 10.0)));
}

/// The Soul and Black Hole, which a pack deals on a roll of its own, have a value for the judge to pick
/// them by, and leave the other cards' values as the shop's own analysis has them
#[test]
fn every_card_a_pack_deals_has_a_value() {
    let j = test_judge(&[("j_joker", None, 0)], &[], 5);
    assert!(j.tarots.set(quick_tarots(&j.run)).is_ok() && j.hidden.set(quick_tarots(&with_the_hidden(&j.run, j.data))).is_ok());
    let long = |k: &str| j.tarot(k).unwrap_or_else(|| panic!("{k}: no value")).long_mult;
    assert!(HIDDEN.iter().all(|k| long(k).is_some_and(|m| m > 1.0)), "{:?}", HIDDEN.map(long));
    assert!(j.tarots.get().unwrap().iter().all(|t| !HIDDEN.contains(&t.key.as_str())));
    assert!(j.data.centers.iter().filter(|c| c.set == "Tarot" || c.set == "Spectral").all(|c| j.tarot(&c.key).is_some()));
}

/// A Negative card used takes its slot with it, but only once what it makes is made: held with every
/// slot full, a Negative Emperor makes one tarot, and after a Negative Mercury The Fool has no room
#[test]
fn a_negative_cards_slot_goes_after_what_it_makes() {
    let with = |keys: &[&str], neg: usize| {
        let mut j = test_judge(&[("j_joker", None, 0)], keys, 5);
        j.run.consumables[neg].edition = Some(Edition::Negative);
        j.run.consumable_slots = 3;
        j
    };
    let j = with(&["c_mercury", "c_venus", "c_mars"], 0);
    let after = |used: &str| j.free_slots(&Branch { used: vec![used.into()], ..branch_of(&j) });
    assert_eq!((j.free_slots(&branch_of(&j)), after("c_mercury"), after("c_venus")), (0, 0, 1));
    let fool = |o: &str| j.judge_option("test", o, 2).1;
    assert!(fool("held:c_mercury+tarot:c_fool:3").unwrap_err().contains("no free consumable slot"));
    assert!(fool("held:c_venus+tarot:c_fool:3").is_ok());
    // of two of one key the plain one is used first
    let two = with(&["c_mercury", "c_mercury", "c_mars"], 0);
    assert_eq!(two.free_slots(&Branch { used: vec!["c_mercury".into()], ..branch_of(&two) }), 1);
    // while it's used its slot is still there
    let e = with(&["c_emperor", "c_venus", "c_mars"], 0);
    assert!(e.tarots.set(vec![]).is_ok());
    let used = Branch { used: vec!["c_emperor".into()], leaving: true, ..branch_of(&e) };
    assert_eq!((e.free_slots(&used), e.cant_use(&used, "c_emperor")), (1, None));
    assert!(e.judge_option("test", "held:c_emperor", 2).1.is_ok());
}

/// `shop_picks.rs` tells which cards wait for a blind as the library does (it is copied into older
/// bases that can't), and what two rows of a shop's list have you do alike
#[test]
fn the_picks_know_which_cards_wait_for_a_blind() {
    use save::Screen::*;
    let mut j = test_judge(&[("j_joker", None, 0)], &[], 5);
    for screen in [Shop, BlindSelect, SelectingHand, HandPlayed, DrawToHand, PlayTarot, TarotPack, SpectralPack, PlanetPack, StandardPack, BuffoonPack] {
        j.run.screen = screen;
        for c in j.data.centers.iter().filter(|c| matches!(c.set.as_str(), "Tarot" | "Spectral" | "Planet")) {
            assert_eq!(shop_picks::waits_for_a_blind(&c.key, &j.run, j.data), !screen.deals_hand() && needs_hand(&c.key, &c.config), "{} on {screen:?}", c.key);
        }
    }
    j.run.screen = Shop;
    let same = |a: &str, b: &str| shop_picks::no_choice(a, b, &j.run, j.data);
    assert!(same("leave", "held:c_magician") && same("held:c_death", "held:c_magician"));
    assert!(!same("leave", "held:c_temperance") && !same("reroll", "held:c_magician") && !same("leave", "tarot:c_magician:3"));
}

/// A second card changing a deck that lost cards isn't played: said so where the option names it,
/// kept unused where it turned up in a pack
#[test]
fn a_second_change_to_a_deck_that_lost_cards_is_not_played() {
    let j = test_judge(&[("j_joker", None, 0)], &["c_magician"], 5);
    let used = |lost: bool, named: bool| {
        let mut b = Branch { last: None, ..branch_of(&j) };
        if lost {
            b.rest.deck = Some(j.fresh[1..].to_vec());
        }
        j.use_card(&mut b, "c_magician", &mut Stream::new(1), 0, named).map(|_| b.rest.deck.map(|d| (d.len(), d.iter().zip(&j.fresh).filter(|(a, b)| a != b).count())))
    };
    let (len, changed) = used(false, true).unwrap().expect("a deck of its own");
    assert!(len == j.fresh.len() && changed > 0, "the first change is played: {changed}");
    assert!(used(true, true).unwrap_err().contains("isn't played"));
    assert_eq!(used(true, false).unwrap().unwrap().0, j.fresh.len() - 1);
}

/// The rest of the visit is shopped only where there's a shop: a pack opened from a tag at the
/// blind select has none behind it, so skipping it is leaving
#[test]
fn a_tags_pack_has_no_shop_to_go_on_in() {
    let mut j = test_judge(&[("j_joker", None, 0)], &[], 5);
    let same = |j: &Judge| j.judge_option("test", "skip", 6).1.unwrap().iter().all(|t| t.take == t.leave);
    assert!(j.run.shop.is_none() && same(&j), "a tag's pack");
    j.run.shop = Some(serde_json::from_value(serde_json::json!({"jokers": [], "other_cards": [], "vouchers": [], "boosters": [], "reroll_cost": 5, "free_rerolls": 0})).unwrap());
    j.leave_cache.lock().unwrap().clear();
    assert!(!same(&j), "a shop to reroll with $30");
}

/// The seed a sequence's `i`th step draws on (`0x7a0` a tarot's, `0xce1` a Celestial pack's,
/// `0xabc` a Buffoon pack's): the first step's as a single option's, the later ones apart
fn step_seed(base: u64, t: usize, i: usize) -> u64 {
    base ^ (t as u64).wrapping_mul(977) ^ (i as u64).wrapping_mul(0x517c_c1b7_2722_0a95)
}

/// The seed the shop you're in rerolls on after an option (`Visit::Rest`, and a `reroll` step:
/// its `k`th reroll draws on this seed and `k`, as a shop's rerolls do), the same in every
/// branch of trial `t`
fn here_seed(t: usize) -> u64 {
    (t as u64) << 20 | 0xfffe
}

fn judge(path: &str, option: &str, trials: usize, sims: usize) -> String {
    judge_trials(path, option, trials, sims).0
}

/// One policy's trials, each the run's chance to get through every round up to the next ante's boss
/// (`Branch::alive`) with the option taken and with leaving (the same for `leave`), trial by trial on
/// the same shops and rounds
#[derive(Clone, Debug)]
struct Trials {
    policy: String,
    take: Vec<f64>,
    leave: Vec<f64>,
}

/// Result of loading a state into a reusable [`Judge`], or `(printable_text, error_reason)`
type OpenedState = Result<Judge, (String, String)>;

impl Judge {
    /// Load a shop state once so multiple options on it share sessions, prepared plans, memoized
    /// odds/money, chained scores, tarot values, and leaving branches.
    fn open(path: &str, sims: usize) -> OpenedState {
        let data = GameData::bundled();
        let run = save::load(std::path::Path::new(path), data).expect("load");
        Self::of_run(path, run, sims)
    }

    /// `open` on a save's bytes as read once (`path` names it): what's judged is what a cache
    /// key hashed (`shop_judge`), even when the file is saved again in between
    fn of_bytes(path: &str, bytes: &[u8], sims: usize) -> OpenedState {
        match run_of_bytes(path, bytes) {
            Ok(run) => Self::of_run(path, run, sims),
            Err(e) => Err((format!("{path}: can't read: {e}\n"), format!("can't read: {e}"))),
        }
    }

    /// `open` on a run already loaded
    fn of_run(path: &str, run: save::RunState, sims: usize) -> OpenedState {
        // (the decks compared with the advice's, `compose`: a Stone card's front hidden as there)
        let run = run.fronts_hidden().into_owned();
        let data = GameData::bundled();
        let mut pool: [Vec<(String, i64)>; 4] = Default::default();
        for k in advise::shop_pool(&run, data) {
            if let Some(c) = data.center(&k) {
                pool[c.rarity.unwrap_or(1).min(3) as usize].push((k.clone(), c.cost));
            }
        }
        let Some(boss) = run.blinds.iter().find(|b| b.slot == "Boss") else {
            return Err((format!("{path}: no boss"), "no boss".into()));
        };
        let (boss_name, boss_reward) = (boss.name.clone(), boss.reward);
        // the chained rounds' boss is the judge's (`Judge::bosses`): a state they can't start from (a
        // blind in play) or whose boss is elsewhere isn't judged
        if !alone() {
            let ahead = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming")).count();
            match whatif::chained_rounds(&run, data) {
                Ok(r) if r.iter().position(|r| r.boss) == Some(ahead) => {}
                Ok(_) => return Err((format!("{path}: can't judge: the rounds ahead don't reach this ante's boss\n"), "the rounds ahead don't reach this ante's boss".into())),
                Err(e) => return Err((format!("{path}: can't judge: {e}\n"), e)),
            }
        }
        let negatives = run.jokers.iter().filter(|sj| sj.edition == Some(Edition::Negative)).count() as i64;
        // the hands a Celestial pack's planets level: every planet's, a secret hand's once played
        let planets: Vec<String> = data
            .centers
            .iter()
            .filter(|c| c.set == "Planet")
            .filter_map(|c| c.config.get("hand_type")?.as_str().map(str::to_string))
            .filter(|h| run.hand_levels.get(h).is_some_and(|l| l.played > 0 || !matches!(h.as_str(), "Five of a Kind" | "Flush House" | "Flush Five")))
            .collect();
        // (advise.rs `fresh_deck_of`)
        let mut fresh = run.full_deck();
        for c in &mut fresh {
            c.face_down = false;
            c.debuff = false;
        }
        fresh.sort_by_key(Card::order_key);
        let base_slots = run.joker_slots - negatives;
        let held = run
            .jokers
            .iter()
            .map(|sj| Held { key: sj.key.clone(), ed: sj.edition.map(ed_name), sell: sj.sell_value, eternal: sj.eternal, rental: sj.rental, copies: !sj.debuff && Joker::from_save(sj, data).charged(), left: if sj.debuff { Some(0) } else { sj.perishable } })
            .collect();
        Ok(Judge {
            held,
            run,
            data,
            sims,
            sessions: Mutex::new(HashMap::new()),
            plans: Mutex::new(HashMap::new()),
            memo: Mutex::new(HashMap::new()),
            scored: Mutex::new(HashMap::new()),
            chained: Mutex::new(HashMap::new()),
            b0_n0: OnceLock::new(),
            leave_cache: Mutex::new(HashMap::new()),
            pool,
            boss: boss_name,
            boss_reward,
            base_slots,
            tarots: OnceLock::new(),
            hidden: OnceLock::new(),
            fresh,
            planets,
        })
    }

    fn judge_option(&self, path: &str, option: &str, trials: usize) -> (String, Result<Vec<Trials>, String>) {
        let j = self;
        let run = &self.run;
        let data = self.data;
        let held0 = &self.held;
        // the shop's jokers on screen, at their prices, each selling for what the save says (card.lua
        // `Card:set_cost` works it out before a Coupon Tag makes the joker free; an eternal one stays,
        // its rent with it: `Card:can_sell_card`)
        let screen: Vec<(Held, f64)> = run
            .shop
            .as_ref()
            .map(|s| s.jokers.as_slice())
            .unwrap_or_default()
            .iter()
            .map(|x| (Held { key: x.key.clone(), ed: x.edition.map(ed_name), sell: x.sell_value.max(1), eternal: x.eternal, rental: x.rental, copies: false, left: x.perishable }, x.cost as f64))
            .collect();
        // the jokers an open pack shows
        let open_jokers: Vec<Held> = run.open_pack.iter().filter(|c| c.set == "Joker").map(|c| Held { key: c.key.clone(), ed: None, sell: 1, eternal: false, rental: false, copies: false, left: None }).collect();
        // what a pack's joker sells for: half its own cost, a rental's $1 (card.lua `Card:set_cost`;
        // `value::sell_value`, private to the crate)
        let sells = |cost: i64, rental: bool| if rental { 1 } else { (cost / 2).max(1) };
        let planets = &self.planets;
        let share = run.shop_rates.joker_share();
        let slots = run.shop_rates.slots.max(1) as usize;
        // the blinds still to play this ante before its boss; the next ante's rewards as this one's
        let ahead: Vec<i64> = run.blinds.iter().filter(|b| b.slot != "Boss" && matches!(b.state.as_str(), "Select" | "Upcoming")).map(|b| b.reward).collect();
        let next_ante: Vec<i64> = run.blinds.iter().filter(|b| b.slot != "Boss").map(|b| b.reward).collect();
        let reroll_now = run.shop.as_ref().map_or(run.base_reroll_cost, |s| s.reroll_cost) as f64;
        // the free rerolls left in the shop you're in (`Here::left`)
        let free_now = run.shop.as_ref().map_or(0, |s| s.free_rerolls.max(0));
    // a round's reward, the interest on the money before it, and what the round pays on the
    // board that played it (the module's doc)
    // To the Moon's raise of the interest: the save's rate holds yours (card.lua
    // `Card:add_to_deck`), a board's is the rate without them plus its own; the round's money
    // counts it at the money you hold now (`payout_besides`), so it's taken out of that
    let moon_n = data.center("j_to_the_moon").and_then(|c| c.config.get("extra")?.as_i64()).unwrap_or(1);
    // (a perished one raises nothing; `whatif` counts one that perishes on the way as working still)
    let moons = |js: &[Held]| js.iter().filter(|h| h.key == "j_to_the_moon" && h.works()).count() as i64 * moon_n;
    let perished = run.jokers.iter().filter(|x| x.key == "j_to_the_moon" && x.debuff).count();
    let moons_read = |js: &[Held]| js.iter().filter(|h| h.key == "j_to_the_moon").count().saturating_sub(perished) as i64 * moon_n;
    let base_interest = run.interest_amount - moons(held0);
    // each rental's rent comes off at the round's end, before the cash-out reads the money for
    // its interest (state_events.lua `end_round` calls card.lua `Card:calculate_rental`, then
    // `G.FUNCS.evaluate_round` pays the interest), into debt if need be
    let cash = |b: &mut Branch, reward: i64| {
        b.money -= RENT * b.js.iter().filter(|h| h.rental).count() as f64;
        b.js.iter_mut().for_each(Held::round_over);
        let besides = run.interest(run.dollars, moons_read(&b.js), run.interest_cap) as f64;
        b.money += reward as f64 + j.round_money(&b.js, &b.rest) - besides + run.interest(b.money, base_interest + moons(&b.js), b.cap) as f64;
    };
    // a shop's `k`th reroll's jokers, each at its base price, drawn on `seed` and `k`
    let reroll_cards = |seed: u64, k: usize, held: &[Held]| -> Vec<(Held, f64)> {
        let mut s = Stream::new(seed ^ (k as u64).wrapping_mul(0x1234_5677));
        let mut side = Stream::new(seed ^ (k as u64).wrapping_mul(0x1234_5677) ^ SIDE);
        j.deal(slots, &mut s, &mut side, share, held.to_vec()).into_iter().map(|h| {
            let p = j.price(&h.key);
            (h, p)
        }).collect()
    };
    // what the tags you hold pay with the cash-out of the next boss beaten, once (tag.lua
    // `Tag:apply_to_run`, `eval`: an Investment Tag's $25), after the interest is read
    let tag_pays = |k: &String| data.tag(k).filter(|t| t.config.get("type").and_then(|t| t.as_str()) == Some("eval")).and_then(|t| t.config.get("dollars")?.as_f64());
    let tags_pay: f64 = run.tags.iter().filter_map(tag_pays).sum();
    // what a shop's paid rerolls start from: the price in the shop you're in, a shop ahead's the base
    // (with a free reroll left the save's price is $0 and says nothing of paid ones made before it:
    // read as none)
    let reroll_start = |here: bool| if here && free_now == 0 { reroll_now } else { run.base_reroll_cost as f64 };
    // one visit to a shop (`Visit`), the policy buying and rerolling as the module's doc says
    let shop = |b: &mut Branch, pol: Policy, boss_done: bool, seed: u64, visit: Visit| {
        let here = visit != Visit::Ahead;
        let mut h = match visit {
            Visit::Ahead => Here { cards: reroll_cards(seed, 0, &b.js), ..Here::default() },
            Visit::Money => Here { cards: vec![], ..std::mem::take(&mut b.here) },
            Visit::Rest => std::mem::take(&mut b.here),
        };
        h.row_now(Judge::chaos(&b.js));
        // (the paid rerolls the policy makes here, past the ones the option's steps made)
        let paid0 = h.paid;
        loop {
            let now = j.aim(&b.js, &b.rest, boss_done);
            let max_a = j.max_aim(boss_done);
            let mut best: Option<(usize, Vec<Held>, i64, f64)> = None;
            if max_a - now > 0.005 {
                for (i, (c, price)) in h.cards.iter().enumerate() {
                    let best_a = best.as_ref().map(|x| x.3);
                    let ok = |a: f64| {
                        let gain = a - now;
                        gain > 0.005 && (b.money - price >= pol.reserve || gain >= pol.big) && best_a.is_none_or(|ba| a > ba)
                    };
                    if let Some((v, sold, a)) = j.with_if(&b.js, &b.rest, c, boss_done, pays(b.money, *price), ok) {
                        best = Some((i, v, sold, a));
                    }
                }
            }
            if let Some((i, v, sold, _)) = best {
                let (_, price) = h.cards.remove(i);
                b.money += sold as f64 - price;
                b.js = v;
                h.row_now(Judge::chaos(&b.js));
                continue;
            }
            let (free, cost) = h.next_reroll(reroll_start(here));
            if pol.rerolls_again(cost, h.paid - paid0, b.money, boss_done) {
                b.money -= cost;
                h.rerolled(free);
                h.cards = reroll_cards(seed, h.free + h.paid, &b.js);
                continue;
            }
            break;
        }
        if here {
            b.here = h; // (a shop ahead's rerolls aren't this one's)
        }
    };
    // the shop's price of a card it sells, else the one given, else its base price
    // the price given (a card you hold or pick from a pack: 0), else the shop's, else its base price
    let shop_cost = |key: &str, given: Option<&str>| -> f64 {
        given.and_then(|g| g.parse().ok()).or_else(|| run.shop.as_ref().and_then(|s| s.other_cards.iter().chain(&s.vouchers).find(|x| x.key == key)).map(|x| x.cost as f64)).unwrap_or_else(|| j.price(key))
    };
    // An Arcana or Spectral pack's cards (card.lua `Card:open`; common_events.lua `create_card`:
    // its pool leaves out a card you hold unless you have Showman, `get_current_pool`; The Soul
    // and Black Hole come only by the 0.3% roll, game.lua's `hidden`)
    let showman = run.jokers.iter().any(|j| j.key == "j_ring_master");
    let deal = |set: &str, n: usize, s: &mut Stream, holding: &[&str]| -> Vec<String> {
        let omen = set == "Tarot" && run.vouchers.iter().any(|v| v == "v_omen_globe");
        let mut shown: Vec<String> = vec![];
        for _ in 0..n {
            let set = if omen && s.unit() > 0.8 { "Spectral" } else { set };
            let soul = s.unit() > 0.997;
            let hole = set == "Spectral" && s.unit() > 0.997;
            let forced = if soul { Some("c_soul") } else if hole { Some("c_black_hole") } else { None };
            let free: Vec<&str> = data
                .centers
                .iter()
                .filter(|c| c.set == set && !HIDDEN.contains(&c.key.as_str()))
                .filter(|c| showman || (!holding.contains(&c.key.as_str()) && !shown.contains(&c.key)))
                .map(|c| c.key.as_str())
                .collect();
            match forced {
                Some(k) => shown.push(k.to_string()),
                None if !free.is_empty() => shown.push(free[s.below(free.len())].to_string()),
                None => {}
            }
        }
        shown
    };
    // what a step can pay (`save::payable`), on the row it's paid from
    let pay = |b: &mut Branch, what: &str, cost: f64| -> Result<(), String> {
        if !save::payable(cost, b.money + 1e-9, j.debt_floor(&b.js)) {
            return Err(format!("{what}: ${cost} with ${} left", b.money));
        }
        b.money -= cost;
        Ok(())
    };
    // one step of the option (`judge_trials`'s doc), drawing by place `i` (`sequence`), in trial
    // `t`; `sold`: the step before it was a sale
    let step = |b: &mut Branch, opt: &str, t: usize, i: usize, sold: bool| -> Result<(), String> {
        if let Some(spec) = opt.strip_prefix("joker:") {
            let (k, ed) = match spec.split_once(':') {
                Some((k, e)) => (k, Some(match e { "foil" => "foil", "holo" => "holo", "poly" | "polychrome" => "poly", "negative" => "negative", other => return Err(format!("unknown edition {other}")) })),
                None => (spec, None),
            };
            // the shop's card of that key and edition, else of that key, still on screen (one
            // bought by an earlier step is gone, a reroll's replaced); none: not played
            let at = b.here.cards.iter().position(|x| x.0.key == k && x.0.ed == ed).or_else(|| b.here.cards.iter().position(|x| x.0.key == k));
            let Some(at) = at else { return Err(format!("{opt}: not on the shop's screen")) };
            if let Some(why) = j.no_room(&b.js, &b.here.cards[at].0, sold) {
                return Err(format!("{opt}: {why}"));
            }
            let (held, cost) = b.here.cards.remove(at);
            // (the sale that makes its room comes first: its money pays its part)
            let swap = j.with_if(&b.js, &b.rest, &held, false, |sale, floor| save::payable(cost, b.money + sale + 1e-9, floor), |_| true);
            let Some((v, sold, _)) = swap else { return Err(format!("{opt}: ${cost} with ${} left", b.money)) };
            b.js = v;
            b.money += sold as f64 - cost;
        } else if opt == "skip" {
            // the open pack skipped: nothing taken, the shop behind it played on. What a joker
            // grows from it (card.lua `calculate_joker` `skipping_booster`: Red Card) isn't
            // played: the board is read as saved
            if b.js.iter().any(|h| h.key == "j_red_card") {
                return Err("skip: Red Card's growth isn't played".into());
            }
        } else if let Some(spec) = opt.strip_prefix("pick:") {
            // a joker picked from the open pack, free: in a free slot, else for the joker whose
            // sale leaves the most, as one bought; it sells for half its own cost (`sells`)
            let (k, ed) = spec.split_once(':').map_or((spec, None), |(k, e)| (k, Some(e)));
            let at = run.open_pack.iter().find(|c| c.key == k && c.edition.map(ed_name) == ed);
            let Some(c) = at else { return Err(format!("{opt}: not in the open pack")) };
            let held = Held { key: c.key.clone(), ed: c.edition.map(ed_name), sell: sells(c.cost, c.rental), eternal: c.eternal, rental: c.rental, copies: false, left: c.perishable };
            if let Some(why) = j.no_room(&b.js, &held, sold) {
                return Err(format!("{opt}: {why}"));
            }
            let (v, sold, _) = j.with(&b.js, &b.rest, &held, false);
            b.js = v;
            b.money += sold as f64;
        } else if let Some(r) = opt.strip_prefix("sell:") {
            // `sell:<key>[:<place in your row, from 1>]`; an eternal can't be sold
            // (card.lua `Card:can_sell_card`)
            let (k, place) = r.split_once(':').map_or((r, None), |(k, p)| (k, p.parse::<usize>().ok()));
            let at = place.and_then(|p| p.checked_sub(1)).filter(|&i| b.js.get(i).is_some_and(|h| h.key == k));
            // (which joker a charged Invisible Joker copies: `Judge::sell`)
            let mut copy = Stream::new(step_seed(0xc09, t, i));
            let Some(i) = at.or_else(|| b.js.iter().position(|h| h.key == k && !h.eternal)) else {
                return Err(if b.js.iter().any(|h| h.key == k) { format!("{opt}: {k} is eternal") } else { format!("{opt}: no {k} to sell") });
            };
            if b.js[i].eternal {
                return Err(format!("{opt}: {k} is eternal"));
            }
            b.money += j.sell(&mut b.js, i, &mut copy) as f64;
        } else if let Some((hand, cost)) = opt.strip_prefix("planet:").and_then(|r| r.rsplit_once(':')) {
            pay(b, opt, cost.parse::<f64>().unwrap_or(3.0))?;
            j.level(b, hand);
        } else if let Some(k) = opt.strip_prefix("held:") {
            // a consumable you hold, used now: its slot is free from here
            if !j.holding(b).contains(&k) {
                return Err(format!("{opt}: you don't hold it"));
            }
            if sold && creates_joker(k, b.last.as_deref()) && b.js.len() as i64 >= j.slots(&b.js) {
                return Err(format!("{opt}: no room after its sale"));
            }
            let negatives = j.yours_left(b).iter().filter(|c| negative(c)).count();
            b.used.push(k.to_string());
            b.leaving = j.yours_left(b).iter().filter(|c| negative(c)).count() < negatives;
            match data.center(k).filter(|c| c.set == "Planet").and_then(|c| c.config.get("hand_type")?.as_str()) {
                Some(hand) => j.level(b, hand),
                None => {
                    if !j.use_card(b, k, &mut Stream::new(step_seed(0x7a0, t, i)), 0, true)? {
                        b.used.pop(); // (this trial's hand has no card for it: still held)
                    }
                }
            }
            b.leaving = false;
        } else if let Some(r) = opt.strip_prefix("tarot:") {
            let (k, given) = r.split_once(':').map_or((r, None), |(k, c)| (k, Some(c)));
            // (one that needs a hand is bought into a slot, to be used in a blind: button_callbacks.lua
            // `G.FUNCS.check_for_buy_space`; one the open pack shows is used from it)
            if j.waits(i, opt) {
                if j.free_slots(b) == 0 {
                    return Err(format!("{opt}: no free consumable slot to buy it into"));
                }
                pay(b, opt, shop_cost(k, given))?;
                b.waiting.push(k.to_string());
                return Ok(());
            }
            // (its own sale, named just before it, made no room: not followed by another nobody named)
            if sold && creates_joker(k, b.last.as_deref()) && b.js.len() as i64 >= j.slots(&b.js) {
                return Err(format!("{opt}: no room after its sale"));
            }
            // (a sale nobody named comes first here too, one whose money pays its part)
            let cost = shop_cost(k, given);
            if creates_joker(k, b.last.as_deref()) && j.cant_use(b, k).is_none() {
                let held = b.money + 1e-9;
                j.make_room(b, |sale, floor| save::payable(cost, held + sale, floor));
                if b.js.len() as i64 >= j.slots(&b.js) {
                    return Err(format!("{opt}: ${cost} with ${} left, after any sale that makes its room", b.money));
                }
            }
            pay(b, opt, cost)?;
            j.use_card(b, k, &mut Stream::new(step_seed(0x7a0, t, i)), 0, true)?;
        } else if let Some((k, cost)) = opt.strip_prefix("voucher:").and_then(|r| r.split_once(':')) {
            // what it changes, by the advice's own list (`plan::apply_voucher`, card.lua
            // `Card:apply_to_run`): the interest cap (Seed Money, Money Tree), a round's hand size,
            // hands and discards (Paint Brush, Grabber, Wasteful and their upgrades), in every round
            // the branch plays from here; one that changes anything else isn't played
            let Some((cap, size, hands, discards)) = shop_picks::judged_voucher(&j.run, k, j.data) else { return Err(format!("{k}: a voucher the judge doesn't play")) };
            pay(b, opt, shop_cost(k, Some(cost)))?;
            b.cap = b.cap.max(cap);
            b.rest.size += size;
            b.rest.hands += hands;
            b.rest.discards += discards;
        } else if let Some((set, r)) = opt.strip_prefix("arcana:").map(|r| ("Tarot", r)).or_else(|| opt.strip_prefix("spectral:").map(|r| ("Spectral", r))) {
            let parts: Vec<&str> = r.split(':').collect();
            let n = parts.first().and_then(|x| x.parse().ok()).unwrap_or(3usize);
            pay(b, opt, parts.get(1).and_then(|x| x.parse().ok()).unwrap_or(4.0))?;
            let picks = parts.get(2).and_then(|x| x.parse().ok()).unwrap_or(1usize);
            let mut s = Stream::new(step_seed(0x7a0, t, i));
            let mut shown = deal(set, n, &mut s, &j.holding(b));
            for _ in 0..picks {
                // the advice's pick: the card it values most by Ante 8, none under ×1.00, of those the
                // game lets you use
                let best = shown.iter().enumerate().filter(|(_, k)| j.cant_use(b, k).is_none()).filter_map(|(i, k)| Some((i, j.worth_using(b, k)?))).max_by(|x, y| x.1.total_cmp(&y.1));
                let Some((i, _)) = best else { break };
                let k = shown.remove(i);
                j.use_card(b, &k, &mut s, 0, false)?;
            }
        } else if let Some(r) = opt.strip_prefix("celestial:") {
            // a Celestial pack, `celestial:<planets>:<price>[:<picks>]`: `n` planets of the
            // hands you can level (`celestial`), the best picked (a Mega pack: two)
            let parts: Vec<&str> = r.split(':').collect();
            let n = parts.first().and_then(|x| x.parse().ok()).unwrap_or(3usize);
            pay(b, opt, parts.get(1).and_then(|x| x.parse::<f64>().ok()).unwrap_or(4.0))?;
            let picks = parts.get(2).and_then(|x| x.parse().ok()).unwrap_or(1usize);
            let mut s = Stream::new(step_seed(0xce1, t, i));
            let mut shown = celestial(&j.run, planets.clone(), n, &mut s);
            for _ in 0..picks {
                let now = j.aim(&b.js, &b.rest, false);
                let mut pick: Option<(f64, Rest, usize)> = None;
                if j.max_aim(false) > now {
                    for (i, h) in shown.iter().enumerate() {
                        let mut r = b.rest.clone();
                        r.lv.push(h.clone());
                        let best_a = pick.as_ref().map(|p| p.0);
                        // match `Iterator::max_by(total_cmp)`: ties prefer the later planet (`>=`)
                        if let Some(a) = j.aim_if(&b.js, &r, false, |a| a > now && best_a.is_none_or(|ba| a.total_cmp(&ba) != std::cmp::Ordering::Less)) {
                            pick = Some((a, r, i));
                        }
                    }
                }
                let Some((_, r, i)) = pick else { break };
                b.rest = r;
                b.rest.lv.pop();
                j.level(b, &shown.remove(i));
            }
        } else if opt == "reroll" || opt.starts_with("pack:") {
            // a reroll's cards are bought (the rest stay on screen), a Buffoon pack's picked
            // free (a Mega pack: two picks; the rest go with the pack)
            let reroll = opt == "reroll";
            let (mut cards, pay_cards, picks) = if reroll {
                let (free, cost) = b.here.next_reroll(reroll_start(true));
                pay(b, opt, cost)?;
                b.here.rerolled(free);
                (reroll_cards(here_seed(t), b.here.free + b.here.paid, &b.js), true, 1)
            } else {
                let parts: Vec<&str> = opt["pack:".len()..].split(':').collect();
                let n = parts.first().and_then(|x| x.parse().ok()).unwrap_or(2);
                pay(b, opt, parts.get(1).and_then(|x| x.parse().ok()).unwrap_or(4.0))?;
                let picks = parts.get(2).and_then(|p| p.parse().ok()).unwrap_or(1);
                let mut s = Stream::new(step_seed(0xabc, t, i));
                let mut side = Stream::new(step_seed(0xabc, t, i) ^ SIDE);
                (j.deal(n, &mut s, &mut side, 1.0, Judge::there(b)).into_iter().map(|h| (h, 0.0)).collect(), false, picks)
            };
            for _ in 0..picks {
                let now = j.aim(&b.js, &b.rest, false);
                let mut best: Option<(usize, Vec<Held>, i64, f64)> = None;
                if j.max_aim(false) > now + 0.005 {
                    for (i, (c, price)) in cards.iter().enumerate() {
                        let best_a = best.as_ref().map(|x| x.3);
                        if let Some((v, sold, a)) = j.with_if(&b.js, &b.rest, c, false, pays(b.money, *price), |a| a > now + 0.005 && best_a.is_none_or(|ba| a > ba)) {
                            best = Some((i, v, sold, a));
                        }
                    }
                }
                let Some((i, v, sold, _)) = best else { break };
                let (_, price) = cards.remove(i);
                b.js = v;
                b.money += sold as f64 - price;
            }
            if pay_cards {
                b.here.cards = cards;
            }
        } else {
            return Err(format!("unknown option {opt}"));
        }
        Ok(())
    };
    let ((steps, later), walks_out) = match sequence(option) {
        Ok((steps, out)) => (j.as_usable(steps), out),
        Err(why) => return (format!("{path} {option}: can't judge: {why}\n"), Err(why)),
    };
    // a step's card that waited for a blind (`Judge::as_usable`) used there: one bought here leaves its
    // slot then, one you held is `step`'s
    let use_later = |b: &mut Branch, opt: &str, t: usize, i: usize| -> Result<(), String> {
        let Some(k) = opt.strip_prefix("tarot:").map(|r| r.split(':').next().unwrap_or(r)) else { return step(b, opt, t, i, false) };
        // (not bought: the other side's card, which there was no money or slot for: `TOO`)
        let Some(at) = b.waiting.iter().position(|w| w == k) else { return Ok(()) };
        b.waiting.remove(at);
        if !j.use_card(b, k, &mut Stream::new(step_seed(0x7a0, t, i)), 0, true)? {
            b.waiting.push(k.to_string()); // (this trial's hand has no card for it: still held)
        }
        Ok(())
    };
    let show_legs = std::env::var_os("BAV_PLAYON_LEGS").is_some();
    let show_tarot = std::env::var_os("BAV_PLAYON_SHOW").is_some();
    let cache_leave = option != "money" && !show_legs;
    let par_trials = !show_legs && !show_tarot;
    let play = |pol: Policy, take: bool, t: usize| -> Result<Branch, String> {
        if !take && cache_leave
            && let Some(b) = j.leave_cache.lock().unwrap().get(&(pol.name, t))
        {
            return Ok(b.clone());
        }
        let mut b = Branch::start(held0, run, run.dollars, Here { cards: screen.clone(), left: free_now, chaos: Judge::chaos(held0), ..Here::default() });
        if take {
            b.pack = open_jokers.clone();
            let mut sold = false;
            for (n, &(i, s)) in steps.iter().enumerate() {
                // (the pack goes with its pick)
                if steps[n..].iter().all(|x| x.0 >= BESIDE_PLACE) {
                    b.pack.clear();
                }
                if s.starts_with(TOO) {
                    // (the rest of the steps, as one: what the game no longer lets you do isn't done. A sale
                    // whose joker went with the option's own steps, or that there's nothing to make for, is
                    // left out: the buy after it sells as one nobody named a sale for. Nor is a joker bought
                    // or sold where the row then does worse by the policy's aim (heuristic: you see what the
                    // first option left you before you choose), told only where nothing is drawn: a pack, a
                    // reroll, a card that rolls or an Invisible Joker's copy isn't taken back once seen)
                    let plain: Steps = steps.iter().map(|&(i, s)| (i, s.trim_start_matches(TOO))).collect();
                    let (mut c, mut sold) = (b.clone(), false);
                    let done = (n..plain.len()).try_for_each(|m| {
                        let (i, s) = plain[m];
                        let gone = s.strip_prefix("sell:").is_some_and(|r| !c.js.iter().any(|h| Some(h.key.as_str()) == r.split(':').next()));
                        if gone || sale_not_made(&plain, m, &c, run.last_tarot_planet.as_deref()) {
                            return Ok(());
                        }
                        step(&mut c, s, t, i, std::mem::replace(&mut sold, s.starts_with("sell:")))?;
                        c.here.row_now(Judge::chaos(&c.js));
                        Ok::<(), String>(())
                    });
                    let seen = !b.js.iter().any(|h| h.copies) && plain[n..].iter().all(|x| x.1.starts_with("sell:") || x.1.starts_with("joker:"));
                    if done.is_ok() && !(seen && j.aim(&c.js, &c.rest, false) < j.aim(&b.js, &b.rest, false)) {
                        b = c;
                    }
                    break;
                }
                if sale_not_made(&steps, n, &b, run.last_tarot_planet.as_deref()) {
                    continue; // (`sold` as it was: no sale of its own)
                }
                step(&mut b, s, t, i, sold)?;
                b.here.row_now(Judge::chaos(&b.js));
                sold = s.starts_with("sell:");
            }
            b.pack.clear();
            // the rest of the shop you're in, as the policy shops it (a tag's pack has none behind
            // it: button_callbacks.lua `G.FUNCS.end_consumeable` goes back to the blind select)
            if !walks_out && run.shop.is_some() {
                shop(&mut b, pol, false, here_seed(t), Visit::Rest);
            }
            // (then the blind: the cards that waited for one, before its cash)
            for &(i, s) in &later {
                use_later(&mut b, s, t, i)?;
            }
        }
        let mut k = 0u64;
        let mut tags = tags_pay;
        let mut next_shop = |b: &mut Branch, reward: i64, boss_done: bool| {
            cash(b, reward);
            if boss_done {
                b.money += std::mem::take(&mut tags);
            }
            k += 1;
            shop(b, pol, boss_done, (t as u64) << 20 | k, Visit::Ahead);
        };
        if option == "money" && run.shop.is_some() {
            // this shop's rerolls first, as the advice's money buys them
            shop(&mut b, pol, false, (t as u64) << 20 | 0xffff, Visit::Money);
        }
        // the jokers held at each round ahead (`Judge::bosses`)
        let mut legs: Vec<Vec<Held>> = vec![];
        let mut held_money = vec![];
        for (n, &r) in ahead.iter().chain([&j.boss_reward]).chain(&next_ante).enumerate() {
            legs.push(b.js.clone());
            held_money.push(b.money);
            next_shop(&mut b, r, n >= ahead.len());
        }
        legs.push(b.js.clone());
        held_money.push(b.money);
        ((b.boss, b.next), b.alive) = j.bosses(&legs, &b.rest, ahead.len());
        if show_legs {
            let row = |(l, m): (&Vec<Held>, &f64)| format!("{} ${m}", l.iter().map(|h| h.key.trim_start_matches("j_")).collect::<Vec<_>>().join(","));
            eprintln!("{} {} trial {t}: {:.3} × {:.3}, {} free and {} paid rerolls here: {}", pol.name, if take { option } else { "(leaving)" }, b.boss, b.next, b.here.free, b.here.paid, legs.iter().zip(&held_money).map(row).collect::<Vec<_>>().join(" | "));
        }
        if !take && cache_leave {
            j.leave_cache.lock().unwrap().insert((pol.name, t), b.clone());
        }
        Ok(b)
    };
    let &(b0, n0) = j.b0_n0.get_or_init(|| j.bosses(&vec![held0.clone(); ahead.len() + 4], &Rest::default(), ahead.len()).0);
    let mut out = format!("{path} {option}: ante {} ${} · now {} {b0:.3}, next ante {n0:.3}\n", run.ante, run.dollars, j.boss);
    let policies = [
        Policy { name: "spend", reserve: 0.0, big: 0.0, rerolls: 3, before: 3 },
        Policy { name: "cap", reserve: run.interest_cap as f64, big: 0.05, rerolls: 3, before: 3 },
    ];
    // the money's own play-on also rerolls up to 8 times a shop, as the advice's walk may
    let more = [Policy { name: "spend8", reserve: 0.0, big: 0.0, rerolls: 8, before: 8 }];
    let mut policies: Vec<Policy> = policies.into_iter().chain(if option == "money" || option == "leave" { more.to_vec() } else { vec![] }).collect();
    // (how fast money past the cap is spent, gap 13: 0, 1 or 3 paid rerolls a shop before this
    // ante's boss, then up to 8, beside "spend8"'s 8 all along; and never one)
    if std::env::var_os("BAV_PLAYON_PACE").is_some() {
        let pace = |name, before, rerolls| Policy { name, reserve: 0.0, big: 0.0, rerolls, before };
        policies.extend([pace("0then8", 0, 8), pace("1then8", 1, 8), pace("3then8", 3, 8), pace("never", 0, 0)]);
    }
    let mut kept: Vec<Trials> = vec![];
    for pol in policies {
        if option == "leave" || option == "money" {
            // leaving alone: what the shops ahead add with the money you hold, played on
            let res: Vec<Branch> = run_trials(trials, par_trials, |t| play(pol, false, t)).expect("leaving plays");
            let (db, seb) = mean_se(&res.iter().map(|b| b.boss - b0).collect::<Vec<_>>());
            let (dn, sen) = mean_se(&res.iter().map(|b| b.next - n0).collect::<Vec<_>>());
            let (m, _) = mean_se(&res.iter().map(|b| b.money).collect::<Vec<_>>());
            out += &format!("  {:5}: this boss {db:+.3} ± {seb:.3}, next {dn:+.3} ± {sen:.3} from the shops ahead; money at the next boss ${m:.1}\n", pol.name);
            let both: Vec<f64> = res.iter().map(|b| b.alive.1).collect();
            kept.push(Trials { policy: pol.name.into(), take: both.clone(), leave: both });
            continue;
        }
        let res: Result<Vec<(Branch, Branch)>, String> = run_trials(trials, par_trials, |t| Ok((play(pol, true, t)?, play(pol, false, t)?)));
        let res = match res {
            Ok(r) => r,
            Err(e) => {
                // what it can't play isn't judged
                out += &format!("  can't judge: {e}\n");
                return (out, Err(e));
            }
        };
        let stat = |f: &dyn Fn(&Branch, &Branch) -> f64| {
            let v: Vec<f64> = res.iter().map(|(a, b)| f(a, b)).collect();
            let m = v.iter().sum::<f64>() / v.len() as f64;
            let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt();
            (m, sd / (v.len() as f64).sqrt())
        };
        let (d, se) = stat(&|a, b| a.alive.1 - b.alive.1);
        let (dt, set) = stat(&|a, b| a.alive.0 - b.alive.0);
        let (db, seb) = stat(&|a, b| a.boss - b.boss);
        let (dn, sen) = stat(&|a, b| a.next - b.next);
        let (ma, _) = stat(&|a, _| a.money);
        let (dm, _) = stat(&|a, b| a.money - b.money);
        out += &format!(
            "  {:5}: alive after both bosses {d:+.3} ± {se:.3} against leaving, after this one {dt:+.3} ± {set:.3} (each boss alone: this {db:+.3} ± {seb:.3}, next {dn:+.3} ± {sen:.3}); money at the next boss ${ma:.1} ({dm:+.1})\n",
            pol.name
        );
        kept.push(Trials { policy: pol.name.into(), take: res.iter().map(|(a, _)| a.alive.1).collect(), leave: res.iter().map(|(_, b)| b.alive.1).collect() });
    }
    (out, Ok(kept))
    }
}

/// `option` with the shop left after it instead of shopped on by the policy (`sequence`'s `leave`
/// last): beside leaving, which shops nothing here, it says what the option itself is worth, without
/// what the policy does after it. None where that's what `option` is, or no shop is behind it.
fn then_walk_out(option: &str, run: &save::RunState) -> Option<String> {
    (run.shop.is_some() && !leaves(option) && option != "money").then(|| format!("{option}+leave"))
}

/// Whether an option ends with you out of the shop: `leave`, alone or last
fn leaves(option: &str) -> bool {
    option == "leave" || option.ends_with("+leave")
}

/// Whether an option takes more than one thing (its sales not counted): jokers bought together, say.
/// The policy, shopping on after the other side of a move, may take the same ones
fn takes_several(option: &str) -> bool {
    option.split('+').filter(|s| !s.starts_with("sell:") && *s != "leave").count() > 1
}

#[test]
fn an_option_is_also_read_walking_out_after_it() {
    let run = test_judge(&[], &[], 5).run;
    let shop = save::RunState { shop: Some(serde_json::from_value(serde_json::json!({"jokers": [], "other_cards": [], "boosters": [], "vouchers": [], "reroll_cost": 5})).unwrap()), ..run.clone() };
    let none = save::RunState { shop: None, ..run };
    assert_eq!(then_walk_out("sell:j_a+joker:j_b", &shop).as_deref(), Some("sell:j_a+joker:j_b+leave"));
    assert!(["leave", "reroll+leave", "@skip+leave", "money"].iter().all(|o| then_walk_out(o, &shop).is_none()));
    assert_eq!(then_walk_out("reroll", &none), None);
    assert!(takes_several("sell:j_a+joker:j_b+sell:j_c+joker:j_d") && !takes_several("sell:j_a+joker:j_b+leave") && !takes_several("leave"));
}

/// `judge`'s text, and its trials, or why it can't play the option
fn judge_trials(path: &str, option: &str, trials: usize, sims: usize) -> (String, Result<Vec<Trials>, String>) {
    match Judge::open(path, sims) {
        Ok(j) => j.judge_option(path, option, trials),
        Err((msg, err)) => (msg, Err(err)),
    }
}

/// Run `0..trials` in deterministic order; when `parallel` is true, trial 0 runs first to fail
/// fast and warm shared caches, and trials `1..trials` run across up to 4 scoped worker threads.
fn run_trials<T: Send>(trials: usize, parallel: bool, f: impl Fn(usize) -> Result<T, String> + Sync) -> Result<Vec<T>, String> {
    if trials == 0 {
        return Ok(vec![]);
    }
    let first = f(0)?;
    if trials == 1 || !parallel {
        let mut out = Vec::with_capacity(trials);
        out.push(first);
        for t in 1..trials {
            out.push(f(t)?);
        }
        return Ok(out);
    }
    let max_workers = std::thread::available_parallelism().map_or(4, usize::from).min(4);
    let workers = (trials - 1).min(max_workers);
    let next = AtomicUsize::new(1);
    let slots: Vec<Mutex<Option<Result<T, String>>>> = (0..trials).map(|_| Mutex::new(None)).collect();
    *slots[0].lock().unwrap() = Some(Ok(first));
    std::thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let t = next.fetch_add(1, Ordering::Relaxed);
                    if t >= trials {
                        break;
                    }
                    *slots[t].lock().unwrap() = Some(f(t));
                }
            });
        }
    });
    slots.into_iter().map(|slot| slot.into_inner().unwrap().expect("trial slot filled")).collect()
}

/// The mean of `v` and its standard error
fn mean_se(v: &[f64]) -> (f64, f64) {
    let m = v.iter().sum::<f64>() / v.len().max(1) as f64;
    let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt();
    (m, sd / (v.len().max(1) as f64).sqrt())
}

#[test]
#[ignore]
fn shop_playon() {
    let _run = stamp::start("shop_playon", None);
    let Some(list) = std::env::var_os("BAV_PLAYON") else { panic!("set BAV_PLAYON to a list of `<state.jkr> <option>` lines") };
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (trials, sims) = (num("BAV_PLAYON_TRIALS", 24), num("BAV_PLAYON_SIMS", 150));
    let mut last: Option<(String, OpenedState)> = None;
    for line in std::fs::read_to_string(list).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let (path, option) = line.trim().split_once(' ').expect("`<state.jkr> <option>`");
        let state = match &last {
            Some((p, j)) if p == path => j,
            _ => {
                last = Some((path.to_string(), Judge::open(path, sims)));
                &last.as_ref().expect("just set").1
            }
        };
        let option = option.trim();
        let out = match state {
            Ok(j) => {
                let (mut out, played) = j.judge_option(path, option, trials);
                if let (Ok(_), Some(o)) = (played, then_walk_out(option, &j.run)) {
                    out += &j.judge_option(path, &o, trials).0;
                }
                out
            }
            Err((msg, _)) => msg.clone(),
        };
        print!("{out}");
    }
}

/// A save's run from its bytes as read (`path` names it; its age reported as unknown, which the
/// judge never reads): `save::load` without reading the file again
fn run_of_bytes(path: &str, bytes: &[u8]) -> Result<save::RunState, String> {
    let src = balatro_advisor::jkr::decode(bytes).map_err(|e| e.to_string())?;
    let v = balatro_advisor::lua::parse(&src).map_err(|e| e.to_string())?;
    save::from_value(&v, GameData::bundled(), std::path::Path::new(path), None).map_err(|e| e.to_string())
}

/// The shop judge's one read of a state (`Judge::of_bytes`, `run_of_bytes`) loads what
/// `save::load` loads from the file: the first shop states on this machine
/// (`shop_picks::states`), compared whole (`Debug`). Fails while the judge reads a state's
/// bytes another way than the advice reads its file.
/// `cargo test --release --test shop_playon -- --ignored one_read_loads_what_the_file_loads`
#[test]
#[ignore]
fn one_read_loads_what_the_file_loads() {
    let found: Vec<std::path::PathBuf> = shop_picks::states().into_iter().filter_map(|s| s.1).take(5).collect();
    assert!(!found.is_empty(), "no shop state on this machine");
    for p in &found {
        let mut file = save::load(p, GameData::bundled()).unwrap();
        let mut read = run_of_bytes(&p.to_string_lossy(), &std::fs::read(p).unwrap()).unwrap();
        // (the file's age, which `save::load` reads from it and the judge never reads)
        file.snapshot.age_secs = None;
        read.snapshot.age_secs = None;
        assert_eq!(format!("{read:?}"), format!("{file:?}"), "{}", p.display());
    }
}

/// Where the judge pass keeps what it played (`BAV_SHOP_JUDGE_CACHE`, else
/// `shop_judge_cache.tsv` in the live page's folder): a row per option played, keyed by the
/// code it was played on (the library's inputs and this file), the state, the option, the
/// trials and the rounds, so a check judged again, or another check moving the same pick on the
/// same code, plays nothing twice
fn cache_path() -> std::path::PathBuf {
    std::env::var_os("BAV_SHOP_JUDGE_CACHE").map(std::path::PathBuf::from).unwrap_or_else(|| {
        let dir = balatro_advisor::calibration::default_dir().unwrap_or_else(std::env::temp_dir);
        let _ = std::fs::create_dir_all(&dir);
        dir.join("shop_judge_cache.tsv")
    })
}

/// The code the judge plays on: the library's inputs, this file's text and `shop_picks.rs`'s (the
/// vouchers it plays and how a pick is filled in), all as this program was built from them (`BAV_SOURCE`, which `stamp::start` checked against the tree; the tree's
/// hash only where the build gave none), so a change landing on the tree after the check keys no
/// result the program played
fn judge_code() -> String {
    let fnv = |s: &str| s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    let mode = if alone() { "-alone" } else { "" };
    let library = option_env!("BAV_SOURCE").map_or_else(|| stamp::source_hash(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))), str::to_string);
    format!("{library}-{:08x}{mode}", fnv(concat!(include_str!("shop_playon.rs"), include_str!("shop_picks.rs"))) as u32)
}

type Played = Result<Vec<Trials>, String>;

/// The cache's rows for `code`: (state, option, trials, rounds) → what was played
fn read_cache(code: &str) -> HashMap<(String, String, usize, usize), Played> {
    let mut out: HashMap<(String, String, usize, usize), Played> = HashMap::new();
    let nums = |s: &str| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse::<f64>().unwrap_or(f64::NAN)).collect::<Vec<f64>>();
    for l in std::fs::read_to_string(cache_path()).unwrap_or_default().lines() {
        let f: Vec<&str> = l.split('\t').collect();
        if f.len() < 7 || f[0] != code {
            continue;
        }
        let (Ok(t), Ok(s)) = (f[3].parse(), f[4].parse()) else { continue };
        let k = (f[1].to_string(), f[2].to_string(), t, s);
        if f[5] == "ERR" {
            out.insert(k, Err(f[6].to_string()));
            continue;
        }
        // (a row cut short by a killed run is skipped: its option is played again)
        let (take, leave) = (nums(f[6]), nums(f.get(7).copied().unwrap_or("")));
        if take.is_empty() || take.len() != leave.len() || take.iter().chain(&leave).any(|x| x.is_nan()) {
            continue;
        }
        if let Ok(v) = out.entry(k).or_insert_with(|| Ok(vec![])) {
            v.push(Trials { policy: f[5].to_string(), take, leave });
        }
    }
    out
}

fn write_cache(code: &str, name: &str, option: &str, trials: usize, sims: usize, played: &Played) {
    use std::io::Write;
    let head = format!("{code}\t{name}\t{option}\t{trials}\t{sims}");
    let csv = |v: &[f64]| v.iter().map(|x| format!("{x:.6}")).collect::<Vec<_>>().join(",");
    let rows = match played {
        Err(e) => format!("{head}\tERR\t{}\n", e.replace(['\t', '\n'], " ")),
        Ok(ts) => ts.iter().map(|t| format!("{head}\t{}\t{}\t{}\n", t.policy, csv(&t.take), csv(&t.leave))).collect(),
    };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(cache_path()) {
        let _ = f.write_all(rows.as_bytes());
    }
}

/// A difference `d` told from none at two standard errors: its word and its place in the counts
fn verdict(d: f64, se: f64) -> (&'static str, usize) {
    if d - 2.0 * se > 0.0 {
        ("BETTER", 0)
    } else if d + 2.0 * se < 0.0 {
        ("WORSE", 1)
    } else {
        ("within", 2)
    }
}

/// The judged policies (the two every option is played by: "spend8" is only leaving's, and
/// `BAV_PLAYON_PACE`'s are a reading of their own), and per trial the mean over them of `f`'s gain against leaving
fn per_trial(a: &[Trials], b: Option<&[Trials]>) -> Vec<f64> {
    let gain = |t: &Trials, i: usize| t.take[i] - t.leave[i];
    let pols: Vec<&Trials> = a.iter().filter(|t| ["spend", "cap"].contains(&&*t.policy)).collect();
    let n = pols.iter().map(|t| t.take.len()).min().unwrap_or(0);
    (0..n)
        .map(|i| {
            let v: Vec<f64> = pols
                .iter()
                .map(|t| {
                    let old = b.and_then(|b| b.iter().find(|o| o.policy == t.policy)).map_or(0.0, |o| gain(o, i));
                    gain(t, i) - old
                })
                .collect();
            v.iter().sum::<f64>() / v.len().max(1) as f64
        })
        .collect()
}

/// The shop judge on a change's moved top picks (gap 17's "How the picks were judged"): for
/// each state whose top option moved between two runs of `shop_picks.rs` (`BAV_SHOP_PICKS_BEFORE`
/// and `BAV_SHOP_PICKS_AFTER`, each made on its own code: a base's in a worktree), the old and
/// the new top option each played on against leaving (`judge_trials`: both policies, trial by
/// trial on the same shops and rounds), and the new less the old, trial by trial, averaged
/// over the two policies: better or worse where that's over two standard errors from zero,
/// else within. A pick moves when its judge option changes (its label where either can't be
/// played). With a pack open, the shop behind it and the cards you hold each have a top pick of
/// their own (`shop_picks.rs` `lists`; a card held that waits for a blind has no option there, and in
/// a shop's own list a move between it and leaving is no choice, `no_choice`), each side played with the pack's pick its own code leads
/// with: the same one where that didn't move, so the difference is the choice beside it alone, else
/// the two moves as one (said in the row and counted apart: the pick's own move is judged by itself
/// too). A side whose advice saw nothing in such a list (a shop bought empty, which the code before
/// 2026-12-22 didn't read) is played as doing nothing there, and that is said beside the move, or on a
/// `same` line where both have you do the same (`relisted`); one whose code doesn't say which row it
/// led with isn't judged (`LED_UNKNOWN`). The rest of
/// the shop is shopped after it but where the choice is to leave, or no shop is behind the pack. A
/// move to or from leaving so credits the option with what the policy does after it: it is also
/// read with the option's side walking out, on the row and counted beside the verdicts (the counts
/// and the sum stay the first reading's). So is a move where a side takes several things (a pair),
/// on the row only: shopping on, the other side may buy the same ones. A move between a pack and
/// something else is judged as what to do first: each side takes the other's too, after its own, where
/// it still can (`each_first`; H139).
/// What the judge can't play is counted apart with its reason. Slow: an option played
/// is 1-10 minutes at the default 24 trials (`BAV_PLAYON_TRIALS`, `BAV_PLAYON_SIMS` as for
/// `shop_playon`), kept in the cache (`cache_path`) so nothing is played twice on the same
/// code; `BAV_ONLY` as for the picks.
/// `BAV_SHOP_PICKS_BEFORE=/tmp/before BAV_SHOP_PICKS_AFTER=/tmp/after cargo test --release
/// --test shop_playon -- --ignored shop_judge --nocapture`
#[test]
#[ignore]
fn shop_judge() {
    let _run = stamp::start("shop_judge", None);
    let (Some(before), Some(after)) = (std::env::var_os("BAV_SHOP_PICKS_BEFORE"), std::env::var_os("BAV_SHOP_PICKS_AFTER")) else { panic!("set BAV_SHOP_PICKS_BEFORE and BAV_SHOP_PICKS_AFTER") };
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (trials, sims) = (num("BAV_PLAYON_TRIALS", 24), num("BAV_PLAYON_SIMS", 150));
    assert!(trials >= 2, "BAV_PLAYON_TRIALS: at least 2 trials, for a standard error");
    let paths: HashMap<String, Option<std::path::PathBuf>> = shop_picks::states().into_iter().collect();
    let read = |dir: &std::ffi::OsStr| {
        let rows = shop_picks::read(std::path::Path::new(dir));
        shop_picks::side(rows.into_iter().filter(|r| paths.contains_key(shop_picks::state_of(&r.0))).collect())
    };
    let (mut old_side, mut new_side) = (read(&before), read(&after));
    // An open pack's list beside its pick written on one side only: the other side's advice listed
    // nothing there, so it had you do nothing
    let unseen = shop_picks::fill_unseen(&mut old_side, &mut new_side, |state| {
        let path = paths.get(state).cloned().flatten().ok_or("the state isn't on this machine")?;
        save::load(&path, GameData::bundled()).map_err(|e| format!("load error: {e}"))
    });
    let relisted = shop_picks::relisted(&old_side, &new_side);
    let (before, after) = (&old_side.top, &new_side.top);
    let id = shop_picks::id;
    let listed: Vec<String> = shop_picks::states().into_iter().map(|s| s.0).collect();
    let left_out = shop_picks::left_out(&listed, &old_side, &new_side);
    let both = listed.len() - left_out.len();
    let moved: Vec<(&String, &shop_picks::Row, &shop_picks::Row)> =
        after.iter().filter_map(|(k, new)| before.get(k).filter(|old| id(old) != id(new)).map(|old| (k, old, new))).filter(|m| !left_out.iter().any(|x| x.0 == shop_picks::state_of(m.0))).collect();
    let beside = moved.iter().filter(|m| shop_picks::state_of(m.0) != m.0).count();
    if unseen > 0 {
        println!("{unseen} open packs' choices beside the pick are on one side only: the other side's played as doing nothing there (both sides' picks must be this shop_picks.rs's)");
    }
    for k in &relisted {
        println!("same   {k}: {} -> {} (listed, not moved: both played as {})", old_side.first(k), new_side.first(k), id(&after[k]));
    }
    println!("{both} states in both, {} top picks moved, {beside} of them beside an open pack's pick ({trials} trials a policy, {sims} rounds)", moved.len());
    let code = judge_code();
    let mut cache = read_cache(&code);
    // (the state is keyed by its name and its file's hash: the same name from another history
    // folder, or a file saved again under it, is played again; the file is read once for both
    // its options, and the bytes hashed are the bytes judged)
    let mut play = |name: &str, path: &std::path::Path, bytes: &[u8], option: &str, state: &mut Option<OpenedState>| -> Played {
        let fnv = |b: &[u8]| b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &x| (h ^ x as u64).wrapping_mul(0x100_0000_01b3));
        let name = &format!("{name}@{:016x}", fnv(bytes));
        let k = (name.to_string(), option.to_string(), trials, sims);
        if let Some(p) = cache.get(&k) {
            return p.clone();
        }
        let t = std::time::Instant::now();
        let path_str = path.to_string_lossy();
        let j = state.get_or_insert_with(|| Judge::of_bytes(&path_str, bytes, sims));
        let played = match j {
            Ok(j) => j.judge_option(&path_str, option, trials).1,
            Err((_, e)) => Err(e.clone()),
        };
        eprintln!("{name} {option}: played in {:.0?}", t.elapsed());
        write_cache(&code, name, option, trials, sims, &played);
        cache.insert(k, played.clone());
        played
    };
    let mut rows: Vec<(f64, String)> = vec![];
    let mut unjudged: Vec<String> = vec![];
    let (mut better, mut worse, mut within, mut up, mut down, mut even, mut sum) = (0, 0, 0, 0, 0, 0, 0.0);
    // (a choice beside the pick judged with the pick's own move in it, which has a row of its own:
    // better, worse, within, left out of the counts and the sum so that no move is in them twice)
    let mut joint = [0; 3];
    // (the moves to or from leaving read walking out after the option: better, worse, within; and how
    // many of them read otherwise than with the rest of the shop)
    let (mut out_alone, mut apart) = ([0; 3], 0);
    // (the moves between a pack and something else, judged as what to do first)
    let mut pack_first = 0;
    for (name, old, new) in &moved {
        let line = format!("{name}: {} -> {}", if old.3.is_empty() { &old.2 } else { &old.3 }, if new.3.is_empty() { &new.2 } else { &new.3 });
        // (a side that didn't have the list)
        let line = [("before", &old_side), ("after", &new_side)].iter().filter_map(|(at, s)| Some((at, s.shown.get(*name)?))).fold(line, |l, (at, shown)| format!("{l} ({at}: {shown})"));
        // (a list beside an open pack's: its state's name)
        let beside = shop_picks::state_of(name) != *name;
        let name = shop_picks::state_of(name);
        let Some(Some(path)) = paths.get(name) else {
            unjudged.push(format!("{line}: the state isn't on this machine"));
            continue;
        };
        if let Some(r) = [old, new].iter().find(|r| r.2 == "-") {
            unjudged.push(format!("{line}: {} ({})", r.3, if r.4.is_empty() { "not played" } else { &r.4 }));
            continue;
        }
        // what stands beside the pack's pick: each side played with the pick its own code leads with
        let picks = [before.get(name).filter(|_| beside), after.get(name).filter(|_| beside)];
        if let Some(p) = picks.iter().flatten().find(|p| p.2 == "-") {
            unjudged.push(format!("{line}: beside {} ({})", p.3, p.4));
            continue;
        }
        let pick_moved = matches!(picks, [Some(a), Some(b)] if id(a) != id(b));
        let line = if let [Some(a), Some(b)] = picks && pick_moved { format!("{line} (with the pick's own move: {} -> {})", a.3, b.3) } else { line };
        let option = |r: &shop_picks::Row, pick: Option<&shop_picks::Row>| pick.map_or_else(|| r.2.clone(), |p| shop_picks::with_pick(&r.2, &p.2));
        let (old_option, new_option) = (option(old, picks[0]), option(new, picks[1]));
        let bytes = match std::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                unjudged.push(format!("{line}: {e}"));
                continue;
            }
        };
        let same = !beside && run_of_bytes(&path.to_string_lossy(), &bytes).is_ok_and(|r| shop_picks::no_choice(&old_option, &new_option, &r, GameData::bundled()));
        if same {
            unjudged.push(format!("{line}: not a choice: you leave holding the card either way, to use in a blind"));
            continue;
        }
        let mut state = None;
        // (a pack against something else: what to do first, each side doing both)
        let shop_behind = || run_of_bytes(&path.to_string_lossy(), &bytes).is_ok_and(|r| r.shop.is_some());
        let first = each_first(&old_option, &new_option).filter(|_| shop_behind());
        let (old_played, new_played) = first.clone().unwrap_or((old_option.clone(), new_option.clone()));
        pack_first += first.is_some() as usize;
        let (a, b) = (play(name, path, &bytes, &old_played, &mut state), play(name, path, &bytes, &new_played, &mut state));
        let (a, b) = match (a, b) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(e), _) | (_, Err(e)) => {
                unjudged.push(format!("{line}: {e}"));
                continue;
            }
        };
        let (d, se) = mean_se(&per_trial(&b, Some(&a)));
        let (vo, so) = mean_se(&per_trial(&a, None));
        let (vn, sn) = mean_se(&per_trial(&b, None));
        let (verdict, i) = verdict(d, se);
        // One side leaves and the other shops the rest of this shop, which leaving doesn't: the other
        // side played again walking out after its option, so the two part by the option alone. The
        // same where a side takes several things, which the other's shopping on may buy as well
        // (I6XKKH65's pair, bought after the pack too); on the row only, not in that count
        let mut out_too = String::new();
        let to_leaving = leaves(&old_option) != leaves(&new_option);
        if to_leaving || !beside && (takes_several(&old_option) || takes_several(&new_option)) {
            let run = run_of_bytes(&path.to_string_lossy(), &bytes);
            // (the options themselves, no pack opened after them)
            let mut walked = |o: &str| play(name, path, &bytes, &run.as_ref().ok().and_then(|r| then_walk_out(o, r)).unwrap_or_else(|| o.to_string()), &mut state);
            match (walked(&old_option), walked(&new_option)) {
                (Ok(a), Ok(b)) => {
                    let (d, se) = mean_se(&per_trial(&b, Some(&a)));
                    let (v, k) = self::verdict(d, se);
                    if !pick_moved && to_leaving {
                        out_alone[k] += 1;
                        apart += (k != i) as usize;
                    }
                    out_too = format!("; walking out after it: {v} {d:+.3} ± {se:.3}");
                }
                (Err(e), _) | (_, Err(e)) => out_too = format!("; walking out after it: can't judge: {e}"),
            }
        }
        if pick_moved {
            joint[i] += 1;
        } else {
            *[&mut better, &mut worse, &mut within][i] += 1;
            sum += d;
            match d.total_cmp(&0.0) {
                std::cmp::Ordering::Greater => up += 1,
                std::cmp::Ordering::Less => down += 1,
                std::cmp::Ordering::Equal => even += 1,
            }
        }
        rows.push((d, format!("{verdict:6} {line} ({old_played} -> {new_played}): {d:+.3} ± {se:.3} (against leaving {vo:+.3} ± {so:.3} -> {vn:+.3} ± {sn:.3}){out_too}")));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, r) in &rows {
        println!("{r}");
    }
    for u in &unjudged {
        println!("can't   {u}");
    }
    println!(
        "moved {}, judged {}: {better} better, {worse} worse, {within} within two standard errors, summing {sum:+.3} ({up} up, {down} down, {even} even); {} not judged",
        moved.len(),
        rows.len() - joint.iter().sum::<usize>(),
        unjudged.len()
    );
    if pack_first > 0 {
        println!("{pack_first} of the judged or unplayable ones between a pack and something else, as what to do first: each side takes the other's after its own where it still can ({TOO})");
    }
    if out_alone != [0; 3] {
        println!("{} of them to or from leaving; walking out after the option instead of shopping on: {} better, {} worse, {} within, {apart} of them another verdict", out_alone.iter().sum::<usize>(), out_alone[0], out_alone[1], out_alone[2]);
    }
    if joint != [0; 3] {
        println!("and {} choices beside a pick that moved too, judged with it: {} better, {} worse, {} within (not in the counts above)", joint.iter().sum::<usize>(), joint[0], joint[1], joint[2]);
    }
    if !left_out.is_empty() {
        println!("{} listed states not analysed on both sides, in no count: {}", left_out.len(), left_out.iter().map(|(name, why)| format!("{name} ({why})")).collect::<Vec<_>>().join("; "));
    }
}

/// What the shop ranking's money's finds are made of, on one shop state (gap 17): the
/// advice's lift from the money you hold (leaving's survival less its chance, this ante's
/// hardest round and the next ante's boss), and the joker pool's chances as screened against
/// the same boards simulated again on rounds of their own (`FRESH` rounds, another seed), each
/// a gain over your board's on the same rounds; then the same money played on as leaving
/// spends it (`judge`'s "leave": the shops ahead, not this one's rerolls, as the advice's
/// "next round" walks out of the shop, `Stay::Out`).
const FRESH: usize = 400;

fn money_finds(path: &str, trials: usize, sims: usize) -> String {
    let data = GameData::bundled();
    let run = save::load(std::path::Path::new(path), data).expect("load");
    let a = advise::analyze(&run, data, None, &advise::Options::default());
    let key = a.options_round;
    let Some(hz) = a.rounds.iter().position(|r| r.horizon) else { return format!("{path}: no next ante\n") };
    let Some(leave) = a.options.iter().find(|o| o.kind == "leave") else { return format!("{path}: no leaving\n") };
    let (p_now, p_next) = (a.rounds[key].p_win, a.rounds[hz].p_win);
    // (on a board holding a joker that saves a lost round, `survive` also has the save's lift,
    // `save_lift`: none of the states measured so far holds one)
    let lift = (leave.survive.unwrap_or(p_now) - p_now, leave.survive_next.unwrap_or(p_next) - p_next);
    let mut out = format!(
        "{path}: ante {} ${} {}/{} jokers · {} {p_now:.3}, next ante {p_next:.3} · advice's lift from the money: this boss {:+.3}, next {:+.3}\n",
        run.ante, run.dollars, run.jokers.len(), run.joker_slots, a.rounds[key].blind, lift.0, lift.1
    );
    if std::env::var_os("BAV_FINDS_QUICK").is_some() {
        out += &judge(path, "leave", trials, sims).lines().skip(1).map(|l| format!("  played on {}\n", l.trim())).collect::<String>();
        return out;
    }
    // the pool simulated again: each board as the screen built it
    let boss = a.rounds[key].blind.clone();
    let owned: Vec<String> = run.jokers.iter().map(|j| j.key.clone()).collect();
    let session = whatif::Session::new(&run, data);
    let boss_is_last = session.blind_is_last(&boss);
    let fresh = |keys: Vec<String>| {
        let plan = whatif::Plan { jokers: Some(keys), ..Default::default() };
        let prep = session.prepare(&plan).expect("whatif");
        let b = session.plan_blind_odds(&prep, &boss, FRESH, 0xf2e5).map_or(1.0, |o| o.p_win);
        let n = if boss_is_last { b } else { session.plan_last_odds(&prep, FRESH, 0xf2e5).map_or(0.0, |o| o.p_win) };
        (b, n)
    };
    let (fb, fnx) = fresh(owned.clone());
    let pool = &a.pool;
    let again: Vec<(f64, f64)> = pool
        .iter()
        .map(|c| {
            let mut keys = owned.clone();
            match c.sell_index {
                Some(i) if c.action.contains("rightmost") => {
                    keys.remove(i);
                    keys.push(c.key.clone());
                }
                Some(i) => keys[i] = c.key.clone(),
                None if c.action.contains("leftmost") => keys.insert(0, c.key.clone()),
                None => keys.push(c.key.clone()),
            }
            fresh(keys)
        })
        .collect();
    // the screen's gains as the advice reads them (`measured_p`: at least 3 wins' share of the
    // rounds each was simulated on), the fresh ones
    let rounds = |i: usize, r: usize| pool[i].rounds.get(r).and_then(|x| x.as_ref()).map_or(1, |x| x.len());
    let screened = |i: usize, r: usize, p0: f64| pool[i].p_win.get(r).copied().filter(|&p| p >= 3.0 / rounds(i, r) as f64).map_or(0.0, |p| (p - p0).max(0.0));
    let g_key: Vec<f64> = (0..pool.len()).map(|i| screened(i, key, p_now)).collect();
    let g_hz: Vec<f64> = (0..pool.len()).map(|i| screened(i, hz, p_next)).collect();
    let f_key: Vec<f64> = again.iter().map(|x| (x.0 - fb).max(0.0)).collect();
    let f_hz: Vec<f64> = again.iter().map(|x| (x.1 - fnx).max(0.0)).collect();
    // each mean's standard error: a chance on n rounds has p(1-p)/n, the gains' chances and your
    // board's taken as unpaired (the rounds share a seed, and a screened chance is read beside your
    // board's on them, `beside_yours`: an upper bound only while the pool's boards covary with each
    // other less than with yours); the 12 are picked by the screened gain
    // itself, so its selection's bias and the clamp at 0 aren't in it (the run again tests those)
    let var = |p: f64, n: usize| p * (1.0 - p) / n as f64;
    let top = |g: &[f64], f: &[f64], k: usize, screen_p: &dyn Fn(usize) -> (f64, usize), again_p: &dyn Fn(usize) -> f64, base: (f64, usize), again_base: f64| {
        let mut ix: Vec<usize> = (0..g.len()).collect();
        ix.sort_by(|&x, &y| g[y].total_cmp(&g[x]));
        let ix: Vec<usize> = ix.into_iter().take(k).collect();
        let k = k as f64;
        let se_s = (ix.iter().map(|&i| { let (p, n) = screen_p(i); var(p, n) }).sum::<f64>() / (k * k) + var(base.0, base.1)).sqrt();
        let se_f = (ix.iter().map(|&i| var(again_p(i), FRESH)).sum::<f64>() / (k * k) + var(again_base, FRESH)).sqrt();
        (ix.iter().map(|&i| g[i]).sum::<f64>() / k, se_s, ix.iter().map(|&i| f[i]).sum::<f64>() / k, se_f)
    };
    let sp = |i: usize, r: usize| (pool[i].p_win.get(r).copied().unwrap_or(0.0), rounds(i, r));
    let (s12, ss12, f12, sf12) = top(&g_key, &f_key, 12, &|i| sp(i, key), &|i| again[i].0, (p_now, 300), fb);
    let (sn12, ssn12, fn12, sfn12) = top(&g_hz, &f_hz, 12, &|i| sp(i, hz), &|i| again[i].1, (p_next, 100), fnx);
    out += &format!(
        "  your board again: this boss {fb:.3}, next {fnx:.3} · the 12 best screened gains: this boss {s12:+.3} ± {ss12:.3} → {f12:+.3} ± {sf12:.3} again, next {sn12:+.3} ± {ssn12:.3} → {fn12:+.3} ± {sfn12:.3} again\n"
    );
    out += &judge(path, "leave", trials, sims).lines().skip(1).map(|l| format!("  played on {}\n", l.trim())).collect::<String>();
    out
}

/// `BAV_FINDS=list.txt cargo test --release --test shop_playon -- --ignored --nocapture
/// money_finds`: a list of shop states, one per line (`BAV_FINDS_QUICK`: the lifts and the
/// play-on only, not the pool simulated again); at the end, the advice's lift less each policy's
/// played on, on average and on average apart from its sign (gap 17's measure reads "spend8",
/// whose rerolls are the walk's budget; its states are
/// `tests/fixtures/private/money_finds_states.txt`)
#[test]
#[ignore]
fn money_finds_test() {
    let _run = stamp::start("money_finds", None);
    let Some(list) = std::env::var_os("BAV_FINDS") else { panic!("set BAV_FINDS to a list of shop states") };
    let num = |k: &str, d: usize| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (trials, sims) = (num("BAV_PLAYON_TRIALS", 24), num("BAV_PLAYON_SIMS", 150));
    // the first number after `key` in `line`
    let after = |line: &str, key: &str| line.split(key).nth(1).and_then(|r| r.split([',', ' ']).find(|t| !t.is_empty())).and_then(|t| t.parse::<f64>().ok());
    let mut errors: HashMap<String, Vec<(f64, f64)>> = HashMap::new();
    for line in std::fs::read_to_string(list).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let out = money_finds(line.trim(), trials, sims);
        print!("{out}");
        let advice = out.lines().next().and_then(|l| l.split("lift from the money:").nth(1)).and_then(|l| Some((after(l, "this boss ")?, after(l, "next ")?)));
        // (each policy's line: "  played on <name>: this boss …, next … from the shops ahead")
        for l in out.lines().filter(|l| l.contains("from the shops ahead")) {
            let name = l.trim().trim_start_matches("played on ").split(':').next().unwrap_or("").trim().to_string();
            if let (Some(a), Some(b), Some(n)) = (advice, after(l, "this boss "), after(l, "next ")) {
                errors.entry(name).or_default().push((a.0 - b, a.1 - n));
            }
        }
    }
    let mut names: Vec<&String> = errors.keys().collect();
    names.sort();
    for name in names {
        let e = &errors[name];
        let mean = |f: &dyn Fn(&(f64, f64)) -> f64| e.iter().map(f).sum::<f64>() / e.len().max(1) as f64;
        println!(
            "{name}, {} states: the advice less played on, this boss {:+.3} (apart from sign {:.3}), next ante's boss {:+.3} ({:.3})",
            e.len(),
            mean(&|e| e.0),
            mean(&|e| e.0.abs()),
            mean(&|e| e.1),
            mean(&|e| e.1.abs())
        );
    }
}

#[test]
fn run_trials_preserves_order_and_lowest_index_error() {
    assert_eq!(run_trials(0, true, Ok::<_, String>).unwrap(), Vec::<usize>::new());
    assert_eq!(run_trials(1, true, |t| Ok::<_, String>(t * 10)).unwrap(), vec![0]);
    for parallel in [false, true] {
        let got = run_trials(12, parallel, |t| Ok(t * t)).unwrap();
        let want: Vec<usize> = (0..12).map(|t| t * t).collect();
        assert_eq!(got, want);
        // Errors at t = 3 and t = 7 must return t = 3's error deterministically
        let err = run_trials(12, parallel, |t| {
            if t == 3 || t == 7 {
                Err(format!("fail-{t}"))
            } else {
                Ok(t)
            }
        })
        .unwrap_err();
        assert_eq!(err, "fail-3");
        // Trial 0 failure fails fast without running t > 0
        let ran = AtomicUsize::new(0);
        let err0 = run_trials(8, parallel, |t| {
            ran.fetch_add(1, Ordering::Relaxed);
            if t == 0 { Err("fail-0".into()) } else { Ok(t) }
        })
        .unwrap_err();
        assert_eq!(err0, "fail-0");
        assert_eq!(ran.load(Ordering::Relaxed), 1);
    }
}

#[test]
fn celestial_tie_break_matches_iterator_max_by() {
    let vals = [0.25_f64, 0.5, 0.5, 0.4];
    let now = 0.2_f64;
    let via_max_by = vals
        .iter()
        .enumerate()
        .map(|(i, &a)| (a, i))
        .max_by(|x, y| x.0.total_cmp(&y.0))
        .filter(|p| p.0 > now);
    let mut via_pruned: Option<(f64, usize)> = None;
    for (i, &a) in vals.iter().enumerate() {
        let best_a = via_pruned.map(|p| p.0);
        if a > now && best_a.is_none_or(|ba| a.total_cmp(&ba) != std::cmp::Ordering::Less) {
            via_pruned = Some((a, i));
        }
    }
    assert_eq!(via_pruned, via_max_by);
    assert_eq!(via_pruned, Some((0.5, 2)));
}
