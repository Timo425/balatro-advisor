//! The shop ranking's top options on a list of saved shop states, each with the option the shop
//! judge plays for it (`shop_playon.rs`, gap 17 in docs/design.md: "How the picks were judged"),
//! for judging the top picks a change moved (`shop_playon.rs` `shop_judge`). Uses only
//! long-stable API, so it can be copied into a `git worktree` of an older base commit (with
//! `common/stamp.rs` and `common/source_hash.rs`) and run there:
//! `BAV_SHOP_PICKS=/tmp/before cargo test --release --test shop_picks -- --ignored shop_picks
//! --nocapture`. The states: `BAV_SHOP_STATES` (default the 144 shops of
//! `tests/fixtures/private/shop_judge_states.txt`), one path a line; a path that isn't on this
//! machine is looked up in this machine's data folder (`resolve`), so a list made on another
//! machine runs here, the bot's shops in it too.
//! `BAV_ONLY=a,b` keeps the states whose path contains any of these. Each state is analysed as
//! `balatro-advisor analyze --file` does (`advise::Options::default()`, the full analysis),
//! about 10-60 s a shop. `BAV_SHOP_TOP` options a state (default 3), of those the run can pay for
//! (`rows_of`). Killed midway, the same
//! command run again carries on where it stopped (`stamp::Partial`).
//!
//! The judge's option is read from the option's own fields and the shop it's in (its kind, key,
//! price, the joker it sells; a joker's edition from the shop's card of that key; a pack's
//! size and picks from the game's data), never from its label: `joker:<key>[:<edition>]`,
//! `sell:<key>[:<place>]` (its place in your row where you hold it twice), `reroll`, `leave`,
//! `skip` and `pick:<key>[:<edition>]` (an open pack skipped, a joker picked from it), `held:<key>`
//! (a consumable you hold used now),
//! `pack:<jokers>:<price>[:<picks>]` (Buffoon), `celestial:<planets>:<price>[:<picks>]`,
//! `arcana:` / `spectral:<cards>:<price>[:<picks>]`,
//! `planet:<hand>:<price>`, `tarot:<key>:<price>`, `voucher:<key>:<price>` (one that changes only
//! the interest cap or a round's hand size, hands or discards, `judged_voucher`: Seed Money, Money
//! Tree, Grabber, Nacho Tong, Wasteful, Recyclomancy, Paint Brush, Palette). What the judge can't
//! play is written `-` with the reason (a Standard pack, a playing card picked from an open pack,
//! any other voucher).
//!
//! With a pack open, its picks and skipping it are one list, the cards you hold another and the
//! shop behind it a third, the last two under the state's name with `HELD` and `BESIDE` after it,
//! each in the ranking's order with a top of its own: one is done beside the other, not instead of
//! it (`lists`). An option of those two is written with `PICK` where the pack's pick is played, a
//! card you hold before it (`held:c_pluto+@`; holding them, the pick alone: `@`; one that waits for a
//! blind isn't judged there, `USED_LATER`), the shop's after
//! it (`voucher:v_grabber:10` as `@+voucher:v_grabber:10`; leaving, `@+leave`), and the judge
//! fills in the pick (`with_pick`: the same on both sides where it didn't move), so that a moved
//! choice beside it is judged as that alone. A Mega pack's second pick isn't played. A pick into a
//! full row is written with the sale the advice names (`sell:j_a+pick:j_b`), and so is a card that
//! makes a joker into one (`sell:j_a+tarot:c_judgement:3`, `sell:j_a+held:c_wraith`).

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use balatro_advisor::engine::joker::Joker;
use balatro_advisor::model::Edition;
use balatro_advisor::{advise, calibration, data::GameData, save};

#[path = "common/stamp.rs"]
pub mod stamp;

/// The list `BAV_SHOP_STATES` names, else the fixtures' 144 judge shops
pub fn list() -> PathBuf {
    std::env::var_os("BAV_SHOP_STATES").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private/shop_judge_states.txt"))
}

/// A listed state's name (`<seed>/<state>.jkr`) and where it is on this machine (none: not found)
pub fn resolve(line: &str) -> (String, Option<PathBuf>) {
    resolve_in(line, calibration::default_dir().as_deref(), std::env::var_os("BAV_HISTORY").map(PathBuf::from).as_deref())
}

/// `resolve` with the data folder `data`: the path as listed, else the same place in `data` (a
/// bot's folders hold other runs' saves under the same seed and state names, so which folder it was
/// counts), else, unless the line names such a folder, by its name in the saved history (`history`,
/// else `data`'s) and then in the bot's shops (`bot/shops`)
fn resolve_in(line: &str, data: Option<&Path>, history: Option<&Path>) -> (String, Option<PathBuf>) {
    let p = PathBuf::from(line.trim());
    let parts: Vec<String> = p.iter().map(|s| s.to_string_lossy().to_string()).collect();
    let name = parts[parts.len().saturating_sub(2)..].join("/");
    let same_place = data.and_then(|d| {
        let at = parts.iter().rposition(|x| Some(x.as_str()) == d.file_name().and_then(|f| f.to_str()))?;
        Some(parts[at + 1..].iter().fold(d.to_path_buf(), |q, x| q.join(x)))
    });
    // (a line from another bot folder that isn't here: by its name alone it would be another run's save)
    let folder: Vec<&str> = parts.iter().rev().skip(2).take(2).map(String::as_str).collect();
    let by_name = !(folder.first() == Some(&"shops") && folder.get(1).is_some_and(|b| *b != "bot"));
    let named = [history.map(Path::to_path_buf).or_else(|| data.map(|d| d.join("history"))), data.map(|d| d.join("bot/shops"))].map(|d| d.filter(|_| by_name));
    let found = [Some(p), same_place].into_iter().chain(named.map(|d| d.map(|d| d.join(&name)))).flatten().find(|q| q.is_file());
    (name, found)
}

#[test]
fn a_listed_state_is_found_in_the_bots_shops_too() {
    if module_path!().contains("::") {
        return;
    }
    let data = std::env::temp_dir().join(format!("shop-picks-resolve-{}", std::process::id())).join("balatro-advisor");
    let put = |at: &str| {
        let p = data.join(at);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "").unwrap();
        p
    };
    let (owner, bot, other) = (put("history/S1/1-a1-r1-Shop.jkr"), put("bot/shops/S2/a1-r1-001-shop.jkr"), put("bot-b2/shops/S2/a1-r1-001-shop.jkr"));
    let at = |line: &str| resolve_in(line, Some(&data), None);
    let there = "/home/elsewhere/.local/share/balatro-advisor";
    assert_eq!(at(&format!("{there}/history/S1/1-a1-r1-Shop.jkr")), ("S1/1-a1-r1-Shop.jkr".into(), Some(owner.clone())));
    assert_eq!(at("S2/a1-r1-001-shop.jkr").1, Some(bot.clone()));
    // (another batch's save of the same seed and state name isn't this machine's bot's)
    assert_eq!(at(&format!("{there}/bot-b2/shops/S2/a1-r1-001-shop.jkr")).1, Some(other));
    // (nor is it this one's where that batch isn't here)
    let b3 = format!("{there}/bot-b3/shops/S2/a1-r1-001-shop.jkr");
    assert_eq!((at(&b3).1, resolve_in(&b3, Some(&data), Some(&data.join("bot/shops"))).1), (None, None));
    assert_eq!(at(&format!("{there}-old/bot/shops/S2/a1-r1-001-shop.jkr")).1, Some(bot.clone()));
    assert_eq!(at("S3/a1-r1-001-shop.jkr"), ("S3/a1-r1-001-shop.jkr".into(), None));
    // (`BAV_HISTORY` in the history's place)
    assert_eq!(resolve_in("S1/1-a1-r1-Shop.jkr", Some(&data), Some(&data.join("bot-b2/shops"))).1, None);
    std::fs::remove_dir_all(data.parent().unwrap()).unwrap();
}

/// The listed states `BAV_ONLY` keeps, by name, in the list's order
pub fn states() -> Vec<(String, Option<PathBuf>)> {
    let only: Vec<String> = std::env::var("BAV_ONLY").map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    let text = std::fs::read_to_string(list()).unwrap_or_else(|e| panic!("{}: {e}", list().display()));
    let found: Vec<(String, Option<PathBuf>)> = text.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')).filter(|l| only.is_empty() || only.iter().any(|o| l.contains(o.as_str()))).map(resolve).collect();
    // (rows and the judge tell states by name: two batches' saves of one seed can share it)
    let mut named: BTreeMap<&str, &Option<PathBuf>> = BTreeMap::new();
    for (name, path) in &found {
        assert!(named.insert(name, path).is_none_or(|p| p == path), "{name}: listed from two folders, whose picks would be taken for one: check them apart");
    }
    found
}

/// A pack's cards and picks (the game's `config.extra`, `config.choose`)
fn pack_size(data: &GameData, key: &str) -> Option<(i64, i64)> {
    let c = data.center(key)?;
    Some((c.config.get("extra")?.as_i64()?, c.config.get("choose").and_then(|v| v.as_i64()).unwrap_or(1)))
}

/// The judge's sale of your joker `key` (at `index` in your row): its place (from 1) named where
/// you hold that joker more than once
fn sell_step(key: Option<&str>, index: Option<usize>, run: &save::RunState) -> Option<String> {
    let k = key?;
    let twice = run.jokers.iter().filter(|j| j.key == k).count() > 1;
    Some(match index.filter(|_| twice) {
        Some(i) => format!("sell:{k}:{}", i + 1),
        None => format!("sell:{k}"),
    })
}

/// The judge's buy of the shop's joker `k`: its edition from the shop's card of that key, the one
/// at `cost` first where given
fn joker_step(k: &str, cost: Option<i64>, run: &save::RunState) -> String {
    let shop = run.shop.as_ref().map(|s| s.jokers.as_slice()).unwrap_or_default();
    let card = shop.iter().filter(|c| c.key == k).min_by_key(|c| (Some(c.cost) != cost) as u8);
    format!("joker:{k}{}", card.and_then(|c| c.edition).map_or("", ed_step))
}

/// `played_as_fresh` for the shop's joker `k`
fn joker_as_fresh(k: &str, run: &save::RunState, data: &GameData) -> Result<(), String> {
    played_as_fresh(run.shop.iter().flat_map(|s| &s.jokers).find(|c| c.key == k).map(|c| Joker::from_save(c, data)), k, run.hands_played, data)
}

/// A joker's edition as the judge's steps name it
fn ed_step(e: Edition) -> &'static str {
    match e {
        Edition::Foil => ":foil",
        Edition::Holo => ":holo",
        Edition::Polychrome => ":poly",
        Edition::Negative => ":negative",
    }
}

/// What voucher `key` changes that the shop judge plays, by the advice's own list of voucher
/// effects (`plan::apply_voucher`, card.lua `Card:apply_to_run`): the interest cap it leaves
/// and what it adds to a round's hand size, hands and discards; none when it changes anything
/// else (the shop's rates or slots, rerolls, joker or consumable slots) or isn't modelled
pub fn judged_voucher(run: &save::RunState, key: &str, data: &GameData) -> Option<(i64, i64, i64, i64)> {
    let mut a = run.clone();
    if !balatro_advisor::plan::apply_voucher(&mut a, key, data) {
        return None;
    }
    let got = (a.interest_cap, a.hand_size - run.hand_size, a.round_hands - run.round_hands, a.round_discards - run.round_discards);
    (a.interest_cap, a.hand_size, a.round_hands, a.round_discards) = (run.interest_cap, run.hand_size, run.round_hands, run.round_discards);
    (serde_json::to_value(&a).ok()? == serde_json::to_value(run).ok()?).then_some(got)
}

/// Whether the option takes a card of the open pack, or skips it (only one of them is made)
fn takes_the_pack(o: &advise::ShopOption) -> bool {
    o.kind == "skip" || o.label.starts_with("pick ")
}

/// Whether the option uses a card you hold (`advise.rs` names it so)
fn uses_held(o: &advise::ShopOption) -> bool {
    o.label.ends_with("(you have it)")
}

/// After a state's name: its rows are the shop behind an open pack
pub const BESIDE: &str = " beside the pack";

/// After a state's name: its rows are the cards you hold beside an open pack
pub const HELD: &str = " held beside the pack";

/// In a judge's option: the pack's pick, filled in by `with_pick`
pub const PICK: &str = "@";

/// The analysis's options in the lists you choose from, by what follows the state's name, each in
/// the ranking's order: with a pack open, its picks and the skip, the cards you hold, the shop;
/// else one list. What each of the two beside the pick is told from, doing nothing there, is in it:
/// holding, leaving. (Code from before 2026-12-22 has no option for one or both: it ranked them
/// against leaving, before that against the skip, which stands in for it (`STAND_IN`), at its
/// place in the ranking: a card or a shop's item it ranked below that was one it said not to use or
/// buy. Not so for a tag's pack from 9f586b8 to 2026-12-22: the cards held were a list of their own
/// after the skip there, with nothing to tell them from, so the page led with the first of them
/// where the skip leads here: such a list isn't judged, `LED_UNKNOWN`.)
pub fn lists(options: &[advise::ShopOption]) -> Vec<(&'static str, Vec<&advise::ShopOption>)> {
    if !options.iter().any(|o| o.kind == "skip") {
        return vec![("", options.iter().collect())];
    }
    let of = |f: &dyn Fn(&advise::ShopOption) -> bool| options.iter().filter(|o| f(o)).collect::<Vec<_>>();
    // (a list with nothing in it but doing nothing, as a tag's pack with no card held: none)
    let beside = |mine: &dyn Fn(&advise::ShopOption) -> bool, nothing: &[&str]| {
        let nothing = nothing.iter().find(|k| options.iter().any(|o| o.kind == **k)).expect("the skip, at least");
        if options.iter().any(mine) { of(&|o| mine(o) || o.kind == *nothing) } else { vec![] }
    };
    let shop = |o: &advise::ShopOption| !takes_the_pack(o) && !uses_held(o) && !matches!(o.kind.as_str(), "hold" | "leave");
    vec![("", of(&takes_the_pack)), (HELD, beside(&uses_held, &["hold", "leave", "skip"])), (BESIDE, beside(&shop, &["leave", "skip"]))]
}

/// What the judge plays for doing nothing in a list beside the pick, or why it can't: holding what
/// you hold, leaving the shop. By what you hold, so both sides of a move read it alike, an option of
/// its own, one standing in for it (`STAND_IN`) or a list the side didn't have (`fill_unseen`):
/// which code plans to hold a money card isn't in every base's options.
pub fn nothing_there(list: &str, run: &save::RunState) -> Result<String, String> {
    if list != HELD {
        return Ok(format!("{PICK}+leave"));
    }
    if run.consumables.iter().any(|c| matches!(c.key.as_str(), "c_hermit" | "c_temperance")) {
        return Err(MONEY_HELD.into());
    }
    Ok(PICK.into())
}

/// Why holding what you hold isn't judged, on any side (`nothing_there`)
pub const MONEY_HELD: &str = "a money card held for a later shop: the judge doesn't use it there";

/// Said on the skip where it's in a list beside the pick (`lists`): code with no option of the list's
/// own for doing nothing there
pub const STAND_IN: &str = "the skip, standing in for doing nothing there";

/// Why a list of cards held isn't judged on a side where it's led by the skip (`STAND_IN`) with no
/// list of the shop's beside it (a tag's pack, or a shop bought empty that the code didn't see): the
/// code before 9f586b8 said to use none of them there, the code from it to 9aa1710 showed the first
/// of them on top, told from nothing, and the options don't say which
pub const LED_UNKNOWN: &str = "code from before 2026-12-22, whose options don't say whether it led with holding them or with the first card";

/// One side's picks for the judge: each list's leader (`LED_UNKNOWN` where nobody can say which it
/// was; any other list led by the skip or by leaving was told from it: its first row is what the code
/// said to do), and apart from it what the page listed there where the side had no such list
/// (`fill_unseen`), so that a change of what's listed isn't read as one of what you do, nor lost where
/// you do the same.
#[derive(Clone, Debug, Default)]
pub struct Side {
    pub top: BTreeMap<String, Row>,
    pub shown: BTreeMap<String, String>,
}

/// Why a state has no pick though it was analysed (a place-0 row, as for one that wasn't)
const NO_OPTIONS: &str = "no shop options";

/// Why a row stands for no analysis at all: its state wasn't on that machine, or didn't load
pub fn not_analysed(r: &Row) -> Option<&str> {
    (r.1 == 0 && r.4 != NO_OPTIONS).then_some(&r.4)
}

/// The listed states not analysed on both sides, each with why, in the list's order: no state to
/// compare, so in no count
pub fn left_out(listed: &[String], before: &Side, after: &Side) -> Vec<(String, String)> {
    let why = |s: &Side, name: &str| s.top.get(name).map_or(Some("no row".to_string()), |r| not_analysed(r).map(str::to_string));
    listed
        .iter()
        .filter_map(|name| {
            let sides = [("before", why(before, name)), ("after", why(after, name))];
            let said: Vec<String> = sides.into_iter().filter_map(|(at, w)| Some(format!("{at}: {}", w?))).collect();
            (!said.is_empty()).then(|| (name.clone(), said.join(", ")))
        })
        .collect()
}

#[test]
fn a_state_not_analysed_is_left_out_and_named() {
    if module_path!().contains("::") {
        return;
    }
    let row = |name: &str, place: usize, why: &str| -> Row { (name.into(), place, if place == 0 { "-".into() } else { "leave".into() }, String::new(), why.into()) };
    let gone = "not found on this machine";
    let before = side(vec![row("S/a", 1, ""), row("S/b", 0, gone), row("S/c", 0, gone), row("S/d", 0, NO_OPTIONS), row("S/e", 1, "")]);
    let after = side(vec![row("S/a", 1, ""), row("S/b", 0, gone), row("S/c", 1, ""), row("S/d", 0, NO_OPTIONS)]);
    let listed = ["S/a", "S/b", "S/c", "S/d", "S/e"].map(String::from);
    let out = left_out(&listed, &before, &after);
    assert_eq!(out.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["S/b", "S/c", "S/e"]);
    assert_eq!(out[1].1, format!("before: {gone}"));
    assert_eq!(out[2].1, "after: no row");
}

/// `picks.tsv`'s rows as a side
pub fn side(rows: Vec<Row>) -> Side {
    let mut out = Side::default();
    for r in rows.into_iter().filter(|r| r.1 <= 1) {
        out.top.insert(r.0.clone(), r);
    }
    let shops: Vec<String> = out.top.keys().filter(|k| **k == format!("{}{BESIDE}", state_of(k))).map(|k| state_of(k).to_string()).collect();
    for (k, top) in out.top.iter_mut().filter(|(k, t)| k.ends_with(HELD) && t.4.ends_with(STAND_IN)) {
        if !shops.iter().any(|s| s == state_of(k)) {
            (top.2, top.4) = ("-".into(), LED_UNKNOWN.into());
        }
    }
    out
}

/// An open pack's list beside its pick on one side only: the other side's advice listed nothing
/// there, so it had you do nothing (`run`: the state's, by its name). How many were filled in.
pub fn fill_unseen(before: &mut Side, after: &mut Side, run: impl Fn(&str) -> Result<save::RunState, String>) -> usize {
    let mut n = 0;
    let had = [before.top.keys().cloned().collect::<Vec<_>>(), after.top.keys().cloned().collect()];
    for (keys, other) in had.iter().zip([&mut *after, &mut *before]) {
        for k in keys {
            let state = state_of(k);
            if state == k || !other.top.contains_key(state) || other.top.contains_key(k) {
                continue;
            }
            let (option, why) = match run(state).and_then(|r| nothing_there(&k[state.len()..], &r)) {
                Ok(s) => (s, String::new()),
                Err(e) => ("-".into(), e),
            };
            other.top.insert(k.clone(), (k.clone(), 1, option, "nothing listed there".into(), why));
            other.shown.insert(k.clone(), "nothing listed there".into());
            n += 1;
        }
    }
    n
}

impl Side {
    /// What the page listed first in list `k`
    pub fn first(&self, k: &str) -> &str {
        self.shown.get(k).or_else(|| self.top.get(k).map(|r| if r.3.is_empty() { &r.2 } else { &r.3 })).map_or("", |s| s)
    }
}

/// What a row has you do: its judge's option, its label where it has none (holding a money card is
/// one thing to do, whatever row says it)
pub fn id(r: &Row) -> String {
    match r.2.as_str() {
        "-" if r.4.starts_with(MONEY_HELD) => MONEY_HELD.into(),
        "-" => format!("label {}", r.3),
        o => o.into(),
    }
}

/// The lists beside a pick that one side didn't have (`Side::shown`), where the other has you do
/// nothing too: no moved pick, and said rather than dropped
pub fn relisted(before: &Side, after: &Side) -> Vec<String> {
    let differs = |k: &&String| (before.shown.contains_key(*k) || after.shown.contains_key(*k)) && before.first(k) != after.first(k);
    after.top.iter().filter(|(k, new)| before.top.get(*k).is_some_and(|old| id(old) == id(new)) && differs(k)).map(|(k, _)| k.clone()).collect()
}

/// A row's state, its list's `HELD` or `BESIDE` left off
pub fn state_of(name: &str) -> &str {
    name.strip_suffix(HELD).or_else(|| name.strip_suffix(BESIDE)).unwrap_or(name)
}

/// The judge's option with the pack's pick filled in, each of its steps marked as that
/// (`@sell:j_joker+@pick:j_blueprint`: the judge draws a pick's cards the same wherever it stands)
pub fn with_pick(option: &str, pick: &str) -> String {
    option.replace(PICK, &pick.split('+').map(|s| format!("{PICK}{s}")).collect::<Vec<_>>().join("+"))
}

/// What the shop judge plays for `o` in its list (`lists`), or why it can't: with a pack open, an
/// option beside its pick is played with one (`PICK`)
pub fn judge_option(o: &advise::ShopOption, list: &str, run: &save::RunState, data: &GameData) -> Result<String, String> {
    if !list.is_empty() && matches!(o.kind.as_str(), "hold" | "leave" | "skip") {
        return nothing_there(list, run);
    }
    if list == HELD && o.key.as_deref().is_some_and(|k| waits_for_a_blind(k, run, data)) {
        return Err(USED_LATER.into());
    }
    let own = own_step(o, run, data)?;
    Ok(match list {
        HELD => format!("{own}+{PICK}"),
        BESIDE => format!("{PICK}+{own}"),
        _ => own,
    })
}

/// Why a held card that goes on cards isn't judged beside a pack that deals no hand (`judge_option`)
pub const USED_LATER: &str = "it goes on cards, used in a blind: here the same as holding it";

/// Whether a card you hold waits for a blind on this screen, which deals no hand (the shop, a Buffoon,
/// Celestial or Standard pack) where the card needs one (card.lua `Card:can_use_consumeable`). The
/// library's own `needs_hand` and `Screen::deals_hand`, written out for the older bases this file is
/// copied into (`shop_playon.rs` tests that they agree)
pub fn waits_for_a_blind(key: &str, run: &save::RunState, data: &GameData) -> bool {
    use save::Screen::*;
    let on_cards = data.center(key).is_some_and(|c| c.config.get("max_highlighted").is_some()) || matches!(key, "c_aura" | "c_familiar" | "c_grim" | "c_incantation" | "c_immolate" | "c_sigil" | "c_ouija");
    on_cards && !matches!(run.screen, SelectingHand | HandPlayed | DrawToHand | PlayTarot | TarotPack | SpectralPack)
}

/// Whether two options of a shop's own list are the same to do there: leaving, and "using" a card
/// that waits for a blind (`waits_for_a_blind`), after which you leave holding what you hold either
/// way. Played on they differ, as the judge uses the one named and never the others, but nobody
/// chose between them
pub fn no_choice(a: &str, b: &str, run: &save::RunState, data: &GameData) -> bool {
    let nothing_now = |o: &str| o == "leave" || o.strip_prefix("held:").is_some_and(|k| waits_for_a_blind(k, run, data));
    nothing_now(a) && nothing_now(b)
}

/// The judge's sale that frees the slot a card makes its joker in (Judgement, Wraith, The Soul; The
/// Fool copying one), as the advice names it: sold before the card is used, so before anyone sees the
/// joker. By the board it leaves where the option has no sale of its own (The Fool's: it makes the
/// copy first; the order changes nothing); none named (code before a8cc104): the judge picks one
fn sale_before(o: &advise::ShopOption, k: &str, run: &save::RunState) -> Option<String> {
    let used = if k == "c_fool" { run.last_tarot_planet.as_deref()? } else { k };
    if !matches!(used, "c_judgement" | "c_wraith" | "c_soul") {
        return None;
    }
    let i = o.sell_index.or_else(|| o.board.removed.first().copied())?;
    sell_step(run.jokers.get(i).map(|j| j.key.as_str()), Some(i), run)
}

/// Whether the judge's joker of that key, a fresh one (`Joker::from_key`), is the card on offer:
/// one that came with something of its own (To Do List's hand) isn't
///
/// The judge's is made at the run's hands played (`whatif`'s `Joker::made`), as the game writes on
/// every card it makes (card.lua `Card:set_ability` `hands_played_at_create`) and only a Loyalty Card
/// reads: one whose count stands elsewhere isn't fresh. What the engine doesn't score a joker by is no
/// difference: that count on every other, and the counts the game keeps up on a joker on offer
/// (`Card:update`: Joker Stencil's, Swashbuckler's, Throwback's), which the engine works out from the
/// board (engine/score.rs, the ×Mult the game keeps live, and Swashbuckler's own arm).
fn played_as_fresh(card: Option<Joker>, key: &str, hands_played: i64, data: &GameData) -> Result<(), String> {
    let (Some(mut card), Some(fresh)) = (card, Joker::from_key(key, data)) else { return Ok(()) };
    // (its edition and stickers are the judge's own, `Held`)
    (card.edition, card.eternal, card.sell_value, card.debuff) = (fresh.edition, fresh.eternal, fresh.sell_value, fresh.debuff);
    if key != "j_loyalty_card" || card.hands_played_at_create == hands_played as f64 {
        card.hands_played_at_create = fresh.hands_played_at_create;
    }
    if matches!(key, "j_stencil" | "j_swashbuckler" | "j_throwback") {
        (card.mult, card.x_mult) = (fresh.mult, fresh.x_mult);
    }
    if format!("{card:?}") == format!("{fresh:?}") { Ok(()) } else { Err(format!("{key}: the judge plays a fresh one, not the card's own (its hand, its count)")) }
}

/// The judge's step for `o` alone
fn own_step(o: &advise::ShopOption, run: &save::RunState, data: &GameData) -> Result<String, String> {
    let key = o.key.as_deref();
    if o.hold.is_some() {
        return Err("bought to hold for a later shop: the judge uses a card at once".into());
    }
    let sold_first = |k: &str, step: String| sale_before(o, k, run).map_or(step.clone(), |s| format!("{s}+{step}"));
    if let Some(k) = key.filter(|_| uses_held(o)) {
        return Ok(sold_first(k, format!("held:{k}")));
    }
    match (o.kind.as_str(), key) {
        ("leave", _) => Ok("leave".into()),
        ("reroll", _) => Ok("reroll".into()),
        ("sell", _) => sell_step(o.sell_key.as_deref(), o.sell_index, run).ok_or_else(|| "a sale without its joker's key".to_string()),
        ("skip", _) => Ok("skip".into()),
        ("joker", Some(k)) if o.label.starts_with("pick ") => {
            // (the one of its edition where the pack holds two: "pick Joker (Foil)")
            let named = |c: &save::ItemCard| o.label == format!("pick {}{}", c.name, c.edition.map_or(String::new(), |e| format!(" ({e:?})")));
            let card = run.open_pack.iter().filter(|c| c.key == k).min_by_key(|c| !named(c));
            played_as_fresh(card.and_then(|c| Joker::from_pack(c, data)), k, run.hands_played, data)?;
            // (into a full row: the sale the advice makes room with, first)
            let pick = format!("pick:{k}{}", card.and_then(|c| c.edition).map_or("", ed_step));
            Ok(sell_step(o.sell_key.as_deref(), o.sell_index, run).map_or(pick.clone(), |s| format!("{s}+{pick}")))
        }
        // a pair bought together (`ShopOption::then`): each joker's sale first, then its buy
        ("joker", Some(k)) if o.then.is_some() => {
            let t = o.then.as_ref().expect("a pair's second buy");
            // (the second sale's place in the row as it is then: one fewer below it where the
            // first sale was below it; the joker bought goes to the right end)
            let second = t.sell_index.map(|i| i - o.sell_index.is_some_and(|f| f < i) as usize);
            joker_as_fresh(k, run, data).and_then(|()| joker_as_fresh(&t.key, run, data))?;
            let steps = [sell_step(o.sell_key.as_deref(), o.sell_index, run), Some(joker_step(k, Some(o.cost - t.cost), run)), sell_step(t.sell_key.as_deref(), second, run), Some(joker_step(&t.key, Some(t.cost), run))];
            Ok(steps.into_iter().flatten().collect::<Vec<_>>().join("+"))
        }
        ("joker", Some(k)) => joker_as_fresh(k, run, data).map(|()| joker_step(k, Some(o.cost), run)),
        ("planet", Some(k)) => {
            let hand = data.center(k).and_then(|c| c.config.get("hand_type")?.as_str().map(str::to_string)).ok_or_else(|| format!("{k}: no hand"))?;
            Ok(format!("planet:{hand}:{}", o.cost))
        }
        ("tarot", Some(k)) => Ok(sold_first(k, format!("tarot:{k}:{}", o.cost))),
        ("voucher", Some(k)) if judged_voucher(run, k, data).is_some() => Ok(format!("voucher:{k}:{}", o.cost)),
        ("voucher", Some(k)) => Err(format!("{k}: a voucher the judge doesn't play")),
        ("pack", Some(k)) => {
            let (n, picks) = pack_size(data, k).ok_or_else(|| format!("{k}: no pack size"))?;
            let more = if picks > 1 { format!(":{picks}") } else { String::new() };
            if k.starts_with("p_buffoon") {
                Ok(format!("pack:{n}:{}{more}", o.cost))
            } else if k.starts_with("p_celestial") {
                Ok(format!("celestial:{n}:{}{more}", o.cost))
            } else if k.starts_with("p_arcana") {
                Ok(format!("arcana:{n}:{}{more}", o.cost))
            } else if k.starts_with("p_spectral") {
                Ok(format!("spectral:{n}:{}{more}", o.cost))
            } else {
                Err(format!("{k}: a pack the judge doesn't play"))
            }
        }
        ("card", _) => Err("a playing card picked from an open pack".into()),
        (kind, _) => Err(format!("a {kind} option the judge doesn't play")),
    }
}

/// A `picks.tsv` row: the state, the option's place, the judge's option (`-`: none), the label,
/// why it can't be judged (or, beside an option it plays, `STAND_IN`)
pub type Row = (String, usize, String, String, String);

/// The rows of state `name`: the first `top` options of each of its `lists` that the run can pay for
/// (`ShopOption::unaffordable`, greyed out on the page and passed over by the bot), so a row's place is
/// among those and the first is a choice you have. What a list holds is told by all of them (`side`
/// reads whether there is a shop behind the pack). The flag is the analysed code's own: before b7a6bf3
/// (2026-12-23) a free card in debt was out of reach
fn rows_of(name: &str, options: &[advise::ShopOption], run: &save::RunState, data: &GameData, top: usize) -> Vec<Row> {
    if options.iter().all(|o| o.unaffordable) {
        return vec![(name.into(), 0, "-".into(), String::new(), NO_OPTIONS.into())];
    }
    let row = |of: &str, i: usize, o: &advise::ShopOption| {
        let (judged, why) = match judge_option(o, of, run, data) {
            Ok(s) => (s, String::new()),
            Err(e) => ("-".into(), e),
        };
        let stands_in = !of.is_empty() && o.kind == "skip";
        let why = [why.as_str(), if stands_in { STAND_IN } else { "" }].iter().filter(|w| !w.is_empty()).copied().collect::<Vec<_>>().join("; ");
        (format!("{name}{of}"), i + 1, judged, o.label.replace('\t', " "), why)
    };
    lists(options).iter().flat_map(|(of, list)| list.iter().filter(|o| !o.unaffordable).take(top).enumerate().map(|(i, o)| row(of, i, o)).collect::<Vec<_>>()).collect()
}

/// `$dir/picks.tsv`'s rows
pub fn read(dir: &Path) -> Vec<Row> {
    let text = std::fs::read_to_string(dir.join("picks.tsv")).unwrap_or_else(|e| panic!("{}/picks.tsv: {e}", dir.display()));
    text.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Some((f.first()?.to_string(), f.get(1)?.parse().ok()?, f.get(2)?.to_string(), f.get(3).unwrap_or(&"").to_string(), f.get(4).unwrap_or(&"").to_string()))
        })
        .collect()
}

/// Writes each listed shop's top options (of each of its `lists`, those the run can pay for) to `$BAV_SHOP_PICKS/picks.tsv` (state, place from 1,
/// the judge's option or `-`, label, why not judged; a state that won't load or isn't found
/// gets a place-0 row saying so) and each state's time to `times.tsv`. An earlier run's file is
/// moved aside first (`picks.previous.tsv`).
#[test]
#[ignore]
fn shop_picks() {
    let Some(out) = std::env::var_os("BAV_SHOP_PICKS") else { panic!("set BAV_SHOP_PICKS") };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let _run = stamp::start("shop_picks", Some(&out));
    stamp::set_aside(&out, "picks.tsv");
    let top: usize = std::env::var("BAV_SHOP_TOP").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let data = GameData::bundled();
    let t0 = std::time::Instant::now();
    let (mut lines, mut times) = (String::new(), String::new());
    let mut n = 0;
    let mut unread: Vec<String> = vec![];
    // each state's rows and time kept as they're made: the same command run again carries on (stamp::Partial)
    let mut part = stamp::Partial::open(&out, "shop_picks", &_run);
    for (name, path) in states() {
        if let Some([rows, time]) = part.get(&name) {
            n += usize::from(!time.is_empty());
            (lines, times) = (lines + rows, times + time);
            continue;
        }
        let Some(path) = path else {
            lines += &format!("{name}\t0\t-\t\tnot found on this machine\n");
            unread.push(name);
            continue;
        };
        let run = match save::load(&path, data) {
            Ok(r) => r,
            Err(e) => {
                lines += &format!("{name}\t0\t-\t\tload error: {e}\n");
                unread.push(name);
                continue;
            }
        };
        let t = std::time::Instant::now();
        let a = advise::analyze(&run, data, None, &advise::Options::default());
        eprintln!("{name} {:.1?}", t.elapsed());
        let time = format!("{name}\t{}\n", t.elapsed().as_millis());
        n += 1;
        let rows: String = rows_of(&name, &a.options, &run, data, top).into_iter().map(|r| format!("{}\t{}\t{}\t{}\t{}\n", r.0, r.1, r.2, r.3, r.4)).collect();
        part.put(&name, &[&rows, &time]);
        (lines, times) = (lines + &rows, times + &time);
    }
    std::fs::write(out.join("picks.tsv"), lines).unwrap();
    std::fs::write(out.join("times.tsv"), times).unwrap();
    part.finish();
    let unread = if unread.is_empty() { String::new() } else { format!("; {} more not analysed (not found here, or not loaded): {}", unread.len(), unread.join(", ")) };
    println!("{n} states ({:.0?}){unread}", t0.elapsed());
}

/// A run at a shop's round end, for the tests
pub const TEST_RUN: &str = r#"{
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
}"#;

/// The judge plays a voucher as the advice lists its effect (`plan::apply_voucher`): the cap
/// Seed Money leaves, the hand, discard or hand size a round voucher adds, and none of the
/// vouchers that change anything else
#[test]
fn the_judge_plays_a_voucher_as_the_advice_lists_it() {
    let data = GameData::bundled();
    let run: save::RunState = serde_json::from_str(TEST_RUN).unwrap();
    // (the interest cap left, hand size, hands, discards added)
    for (key, want) in [("v_seed_money", (50, 0, 0, 0)), ("v_money_tree", (100, 0, 0, 0)), ("v_grabber", (25, 0, 1, 0)), ("v_nacho_tong", (25, 0, 1, 0)), ("v_wasteful", (25, 0, 0, 1)), ("v_recyclomancy", (25, 0, 0, 1)), ("v_paint_brush", (25, 1, 0, 0)), ("v_palette", (25, 1, 0, 0))] {
        assert_eq!(judged_voucher(&run, key, data), Some(want), "{key}");
    }
    for key in ["v_overstock_norm", "v_crystal_ball", "v_antimatter", "v_reroll_surplus", "v_tarot_merchant", "v_hieroglyph", "v_directors_cut"] {
        assert_eq!(judged_voucher(&run, key, data), None, "{key}");
    }
}

/// A Buffoon pack open in a shop with Grabber, Pluto held, and its analysis (made once for the tests)
fn pack_beside_a_shop() -> &'static (save::RunState, advise::Analysis) {
    static PACK: std::sync::OnceLock<(save::RunState, advise::Analysis)> = std::sync::OnceLock::new();
    PACK.get_or_init(|| {
        let data = GameData::bundled();
        let item = |key: &str, set: &str, cost: i64| serde_json::json!({"key": key, "name": data.center(key).unwrap().name, "set": set, "cost": cost});
        let mut foil = item("j_joker", "Joker", 5);
        foil["edition"] = "foil".into();
        let mut v: serde_json::Value = serde_json::from_str(TEST_RUN).unwrap();
        v["screen"] = "buffoon_pack".into();
        v["consumables"] = vec![item("c_pluto", "Planet", 3)].into();
        v["open_pack"] = vec![item("j_joker", "Joker", 2), foil].into();
        v["shop"] = serde_json::json!({"jokers": [], "vouchers": [item("v_grabber", "Voucher", 10)], "boosters": [], "other_cards": [], "reroll_cost": 5});
        v["blinds"] = vec![serde_json::json!({"slot": "Small", "key": "bl_small", "name": "Small Blind", "state": "Upcoming", "reward": 3, "target": 800.0})].into();
        let deck = ["Clubs", "Diamonds", "Hearts", "Spades"].iter().flat_map(|s| (2..15).map(move |r| serde_json::json!({"rank": r, "suit": s})));
        v["draw_pile"] = deck.collect::<Vec<_>>().into();
        let run: save::RunState = serde_json::from_value(v).unwrap();
        let a = advise::analyze(&run, data, None, &advise::Options { sims: 4, ..Default::default() });
        (run, a)
    })
}

/// `run` with its first consumable a Temperance
fn with_a_money_card(run: &save::RunState) -> save::RunState {
    let mut money = run.clone();
    money.consumables[0].key = "c_temperance".into();
    money
}

/// With a pack open, the judge plays the pack's pick, then the shop's option (or leaving) after
/// it, and a card you hold before it (holding it: the pick alone); the pack's picks and the skip,
/// the cards you hold and the shop are a list each, however the ranking orders them against each
/// other
#[test]
fn the_judge_plays_the_shop_behind_an_open_pack_after_its_pick() {
    // (`shop_playon.rs` holds this file as a module: once is enough)
    if module_path!().contains("::") {
        return;
    }
    let data = GameData::bundled();
    let (run, a) = pack_beside_a_shop();
    // (the shop's voucher listed first, as before 2026-12-22, and the skip last)
    let mut mixed = a.options.clone();
    mixed.sort_by_key(|o| (o.kind != "voucher", o.kind == "skip"));
    let of = lists(&mixed);
    let step = |label: &str| {
        let (list, o) = of.iter().find_map(|(l, os)| Some((*l, *os.iter().find(|o| o.label == label)?))).unwrap_or_else(|| panic!("{label}: {:?}", mixed.iter().map(|o| &o.label).collect::<Vec<_>>()));
        judge_option(o, list, run, data).unwrap()
    };
    assert_eq!((step("skip the pack").as_str(), step("pick Joker").as_str(), step("pick Joker (Foil)").as_str()), ("skip", "pick:j_joker", "pick:j_joker:foil"));
    assert_eq!((step("Pluto (you have it)").as_str(), step("hold Pluto").as_str(), step("next round").as_str()), ("held:c_pluto+@", "@", "@+leave"));
    assert_eq!(with_pick(&step("Grabber"), "pick:j_joker"), "@pick:j_joker+voucher:v_grabber:10");
    assert_eq!(of.iter().map(|x| x.0).collect::<Vec<_>>(), ["", HELD, BESIDE]);
    assert!(of[0].1.len() == 3 && of[1].1.len() == 2 && of[2].1[0].label == "Grabber");
    assert_eq!(of.iter().map(|x| x.1.len()).sum::<usize>(), mixed.len());
    assert_eq!([HELD, BESIDE, ""].map(|s| state_of(&format!("S/a.jkr{s}")).to_string()), ["S/a.jkr"; 3].map(String::from));
    // code from before the cards you hold had an option of their own to hold them: told from leaving
    let old: Vec<_> = mixed.iter().filter(|o| o.kind != "hold").cloned().collect();
    let old = lists(&old);
    assert!(old[1].1.iter().any(|o| o.kind == "leave") && old[2].1.iter().any(|o| o.kind == "leave"));
    let nothing = |of: &[(&str, Vec<&advise::ShopOption>)], kind: &str| [1, 2].map(|i| judge_option(of[i].1.iter().find(|o| o.kind == kind).unwrap(), of[i].0, run, data).unwrap());
    assert_eq!(nothing(&old, "leave"), ["@", "@+leave"]);
    // and before leaving was one: told from the skip, at its place in both lists
    let older: Vec<_> = mixed.iter().filter(|o| !matches!(o.kind.as_str(), "hold" | "leave")).cloned().collect();
    let older = lists(&older);
    assert_eq!(nothing(&older, "skip"), ["@", "@+leave"]);
    assert!(older[2].1[0].label == "Grabber" && older[2].1.last().unwrap().kind == "skip" && older[0].1.len() == 3);
    // a money card held is worth its use at a later shop, which the judge doesn't play: not read as
    // held for nothing, on either side
    let mut money = run.clone();
    money.consumables[0].key = "c_hermit".into();
    for (of, kind) in [(&of[1], "hold"), (&older[1], "skip")] {
        assert!(judge_option(of.1.iter().find(|o| o.kind == kind).unwrap(), HELD, &money, data).unwrap_err().contains("money card"));
    }
    // a shop with nothing to do beside the pick but leave it is no list
    let bare: Vec<_> = a.options.iter().filter(|o| takes_the_pack(o)).cloned().collect();
    assert!(lists(&bare)[1..].iter().all(|l| l.1.is_empty()));
}

/// An option the run can't pay for is no row: what it led is led by the first one you can take, in a
/// shop and behind an open pack, where a shop with nothing you can pay for is still one to leave
#[test]
fn an_option_the_run_cant_pay_for_is_no_pick() {
    if module_path!().contains("::") {
        return;
    }
    let data = GameData::bundled();
    let labels = |rows: &[Row], of: &str| rows.iter().filter(|r| r.0 == format!("S/a.jkr{of}")).map(|r| (r.1, r.3.clone())).collect::<Vec<_>>();
    // ($4 held, Grabber $10: the advice's own flag, and the ranking led by it)
    let mut v: serde_json::Value = serde_json::from_str(TEST_RUN).unwrap();
    let item = |key: &str, set: &str, cost: i64| serde_json::json!({"key": key, "name": data.center(key).unwrap().name, "set": set, "cost": cost});
    v["dollars"] = 4.0.into();
    v["shop"] = serde_json::json!({"jokers": [{"key": "j_joker", "name": "Joker", "edition": null, "eternal": false, "perishable": null, "rental": false, "debuff": false, "cost": 2, "sell_value": 1, "ability": {}}], "vouchers": [item("v_grabber", "Voucher", 10)], "boosters": [], "other_cards": [], "reroll_cost": 5});
    v["blinds"] = pack_beside_a_shop().0.blinds.iter().map(|b| serde_json::to_value(b).unwrap()).collect::<Vec<_>>().into();
    v["draw_pile"] = serde_json::to_value(&pack_beside_a_shop().0.draw_pile).unwrap();
    let run: save::RunState = serde_json::from_value(v).unwrap();
    let mut o = advise::analyze(&run, data, None, &advise::Options { sims: 4, ..Default::default() }).options;
    o.sort_by_key(|o| (o.kind != "voucher", o.kind != "joker"));
    assert!(o[0].label == "Grabber" && o[0].unaffordable && !o[1].unaffordable, "{:?}", o.iter().map(|o| (&o.label, o.unaffordable)).collect::<Vec<_>>());
    let rows = rows_of("S/a.jkr", &o, &run, data, 3);
    assert_eq!(labels(&rows, ""), [(1, "Joker".to_string()), (2, "next round".to_string())]);
    assert_eq!(side(rows).first("S/a.jkr"), "Joker");
    // (counted after they're left out: a top all out of reach doesn't drop the shop)
    assert_eq!(labels(&rows_of("S/a.jkr", &o, &run, data, 1), ""), [(1, "Joker".to_string())]);
    // (nothing to take at all: said, not left out)
    o.iter_mut().for_each(|o| o.unaffordable = true);
    assert_eq!(rows_of("S/a.jkr", &o, &run, data, 3)[0].4, NO_OPTIONS);

    // behind an open pack: leaving leads where Grabber did, and the pack's list keeps its own
    let (run, a) = pack_beside_a_shop();
    let mut o = a.options.clone();
    o.sort_by_key(|o| o.kind != "voucher");
    let before = rows_of("S/a.jkr", &o, run, data, 3);
    // (the shop's every option but leaving: the list stays, led by it)
    let shop: Vec<String> = lists(&o).iter().find(|l| l.0 == BESIDE).unwrap().1.iter().filter(|o| o.kind != "leave").map(|o| o.label.clone()).collect();
    assert!(shop.len() > 1, "Grabber and the reroll: {shop:?}");
    o.iter_mut().filter(|o| shop.contains(&o.label)).for_each(|o| o.unaffordable = true);
    let after = rows_of("S/a.jkr", &o, run, data, 3);
    assert_eq!((labels(&before, BESIDE)[0].1.as_str(), labels(&after, BESIDE)), ("Grabber", vec![(1, "next round".to_string())]));
    assert_eq!([labels(&before, ""), labels(&before, HELD)], [labels(&after, ""), labels(&after, HELD)]);
}

/// What a list beside the pack showed first is kept apart from what the judge plays for it: code whose
/// options don't say what it led with isn't judged there, code that didn't list it at all
/// (`fill_unseen`) is told from one that says to hold or to leave, and a money card held is no hold the
/// judge plays on either
#[test]
fn what_a_list_showed_is_kept_apart_from_what_is_played() {
    if module_path!().contains("::") {
        return;
    }
    let data = GameData::bundled();
    let (run, a) = pack_beside_a_shop();
    // a tag's pack, no shop behind it: the pack's own first, then the cards held, by the code since
    // 2026-12-22 and, with no option to hold them, by the code from 9f586b8 to it
    let of = |without: &[&str]| -> Side {
        let mut o: Vec<_> = a.options.iter().filter(|o| (takes_the_pack(o) || uses_held(o) || o.kind == "hold") && !without.contains(&o.kind.as_str())).cloned().collect();
        o.sort_by_key(|o| !takes_the_pack(o));
        side(rows_of("S/a.jkr", &o, run, data, 3))
    };
    let held = format!("S/a.jkr{HELD}");
    let (now, window) = (of(&[]), of(&["hold"]));
    // (the older code's options don't say which it led with: nothing to judge, on either side of a move)
    assert_eq!((window.top[&held].2.as_str(), window.top[&held].4.as_str()), ("-", LED_UNKNOWN));
    assert!(id(&window.top[&held]) != id(&now.top[&held]) && relisted(&window, &now).is_empty() && relisted(&window, &window).is_empty());
    // (a money card among them: not judged, and still said)
    let money = |of: &str| rows_of("S/a.jkr", &a.options.iter().filter(|o| takes_the_pack(o) || uses_held(o) || o.kind == of).cloned().collect::<Vec<_>>(), &with_a_money_card(run), data, 3);
    let (skips, holds) = (money("skip").into_iter().find(|r| r.0 == held && r.4.ends_with(STAND_IN)).unwrap(), money("hold").into_iter().find(|r| r.0 == held && r.2 == "-").unwrap());
    assert!(skips.2 == "-" && skips.4.starts_with(MONEY_HELD) && id(&skips) == id(&holds) && skips.3 != holds.3, "{skips:?} {holds:?}");
    assert!(now.shown.is_empty() && now.top[&held].2 != "-");
    // with the shop's list beside it, a list led by the skip or by leaving was told from it: that is
    // what the code said to do, and all there is to say (`leave` in the held cards' list, 9f586b8)
    for without in [&["hold"][..], &["hold", "leave"][..]] {
        let mut o: Vec<_> = a.options.iter().filter(|o| !without.contains(&o.kind.as_str())).cloned().collect();
        o.sort_by_key(|o| (!takes_the_pack(o), o.kind != "leave"));
        let told = side(rows_of("S/a.jkr", &o, run, data, 3));
        assert_eq!((told.top[&held].2.as_str(), told.shown.len()), ("@", 0), "{without:?}: {told:?}");
    }

    // a list on one side only: doing nothing there on the other, listed as nothing
    let bare = |lists: &[&str]| Side { top: ["", HELD, BESIDE].iter().filter(|l| l.is_empty() || lists.contains(l)).map(|l| format!("S/a.jkr{l}")).map(|k| (k.clone(), (k, 1, if lists == [BESIDE] { "@+leave".into() } else { "@".into() }, "next round".into(), String::new()))).collect(), ..Default::default() };
    let shop = format!("S/a.jkr{BESIDE}");
    let (mut before, mut after) = (bare(&[]), bare(&[BESIDE]));
    assert_eq!(fill_unseen(&mut before, &mut after, |_| Ok(run.clone())), 1);
    assert_eq!((before.top[&shop].2.as_str(), before.first(&shop), relisted(&before, &after)), ("@+leave", "nothing listed there", vec![shop]));
    // the cards held: holding them, but for a money card, held for a later shop
    let money = with_a_money_card(run);
    for (r, option) in [(run, "@"), (&money, "-")] {
        let (mut before, mut after) = (bare(&[]), bare(&[HELD]));
        assert_eq!(fill_unseen(&mut before, &mut after, |_| Ok(r.clone())), 1);
        let row = &before.top[&held];
        assert_eq!((row.2.as_str(), row.4.contains("money card")), (option, option == "-"));
        // (and the other way round)
        let (mut before, mut after) = (bare(&[HELD]), bare(&[]));
        fill_unseen(&mut before, &mut after, |_| Ok(r.clone()));
        assert_eq!(after.top[&held].2, option);
    }
    let (mut before, mut after) = (bare(&[]), bare(&[HELD]));
    fill_unseen(&mut before, &mut after, |_| Err("gone".into()));
    assert_eq!((before.top[&held].2.as_str(), before.top[&held].4.as_str()), ("-", "gone"));
}

/// A held card that goes on cards has no option of its own beside a pack that deals no hand: used in a
/// blind, here it's held like the rest
#[test]
fn a_held_card_that_waits_is_no_choice_beside_a_pack() {
    if module_path!().contains("::") {
        return;
    }
    let data = GameData::bundled();
    let (run, a) = pack_beside_a_shop();
    let mut o = a.options.iter().find(|o| uses_held(o)).unwrap().clone();
    let mut held = |run: &save::RunState, key: &str| {
        (o.kind, o.key) = ("tarot".into(), Some(key.into()));
        judge_option(&o, HELD, run, data)
    };
    let mut dealt = run.clone();
    dealt.screen = save::Screen::SpectralPack;
    assert_eq!((held(run, "c_magician"), held(run, "c_immolate")), (Err(USED_LATER.into()), Err(USED_LATER.into())));
    assert_eq!((held(&dealt, "c_magician"), held(run, "c_hermit")), (Ok("held:c_magician+@".into()), Ok("held:c_hermit+@".into())));
}

/// The judge plays the sale the advice makes room with, not one of its own choosing, and says so
/// where it can't play what's on offer: a To Do List with a hand of its own, a card bought to hold
#[test]
fn a_pick_keeps_its_sale_and_whats_not_played_is_said() {
    let data = GameData::bundled();
    let mut v: serde_json::Value = serde_json::from_str(TEST_RUN).unwrap();
    v["screen"] = "buffoon_pack".into();
    let card = |key: &str, ability: serde_json::Value| serde_json::json!({"key": key, "name": key, "set": "Joker", "cost": 4, "edition": null, "card": null, "ability": ability});
    // (the hands played by then are on every card the game makes, and only a Loyalty Card reads them)
    let made = serde_json::json!({"name": "Blueprint", "set": "Joker", "effect": "Copycat", "mult": 0, "h_mult": 0, "h_x_mult": 0, "h_dollars": 0, "p_dollars": 0, "t_mult": 0, "t_chips": 0, "x_mult": 1, "h_size": 0, "d_size": 0, "bonus": 0, "order": 123, "type": "", "hands_played_at_create": 12});
    let throwback = serde_json::json!({"x_mult": 1.5, "hands_played_at_create": 12, "extra": 0.25});
    let loyalty = serde_json::json!({"x_mult": 1, "hands_played_at_create": 12, "extra": {"Xmult": 4, "every": 5, "remaining": "5 remaining"}});
    v["open_pack"] = serde_json::json!([card("j_blueprint", made), card("j_loyalty_card", loyalty), card("j_throwback", throwback), card("j_todo_list", serde_json::json!({"to_do_poker_hand": "Straight", "extra": {"dollars": 4, "poker_hand": "High Card"}}))]);
    let owned = |k: &str| serde_json::json!({"key": k, "name": k, "edition": null, "eternal": false, "perishable": null, "rental": false, "debuff": false, "cost": 2, "sell_value": 1, "ability": {}});
    v["jokers"] = serde_json::json!([owned("j_joker"), owned("j_stencil"), owned("j_joker")]);
    v["hands_played"] = 12.into();
    let mut run: save::RunState = serde_json::from_value(v).unwrap();
    let mut o = advise::analyze(&run, data, None, &advise::Options { sims: 4, ..Default::default() }).options.into_iter().find(|o| o.kind == "skip").unwrap();
    // (The Fool names no sale of its own: the joker its copy's board sells)
    let fool = |last: &str, removed: Vec<usize>| {
        let run = save::RunState { last_tarot_planet: Some(last.into()), ..run.clone() };
        let mut f = o.clone();
        (f.kind, f.label, f.key, f.board.removed) = ("tarot".into(), "The Fool".into(), Some("c_fool".into()), removed);
        judge_option(&f, "", &run, data).unwrap()
    };
    assert_eq!((fool("c_judgement", vec![1]).as_str(), fool("c_judgement", vec![]).as_str(), fool("c_mars", vec![]).as_str()), ("sell:j_stencil+tarot:c_fool:0", "tarot:c_fool:0", "tarot:c_fool:0"));
    let mut step = |kind: &str, label: &str, key: &str, sale: Option<(usize, &str)>| {
        (o.kind, o.label, o.key) = (kind.into(), label.into(), Some(key.into()));
        (o.sell_index, o.sell_key) = (sale.map(|s| s.0), sale.map(|s| s.1.to_string()));
        judge_option(&o, "", &run, data)
    };
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", Some((1, "j_stencil"))).unwrap(), "sell:j_stencil+pick:j_blueprint");
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", Some((2, "j_joker"))).unwrap(), "sell:j_joker:3+pick:j_blueprint");
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", None).unwrap(), "pick:j_blueprint");
    assert_eq!(step("joker", "pick Throwback", "j_throwback", None).unwrap(), "pick:j_throwback");
    // a card that makes a joker: its sale first, on the shop's screen, from the pack and held; none
    // named (a free slot, older code) none written; one that destroys jokers names none
    assert_eq!(step("tarot", "Judgement", "c_judgement", Some((1, "j_stencil"))).unwrap(), "sell:j_stencil+tarot:c_judgement:0");
    assert_eq!(step("tarot", "Judgement (you have it)", "c_judgement", Some((2, "j_joker"))).unwrap(), "sell:j_joker:3+held:c_judgement");
    assert_eq!(step("tarot", "pick Wraith", "c_wraith", None).unwrap(), "tarot:c_wraith:0");
    assert_eq!(step("joker", "pick Loyalty Card", "j_loyalty_card", None).unwrap(), "pick:j_loyalty_card");
    assert!(step("joker", "pick To Do List", "j_todo_list", None).unwrap_err().contains("fresh one"));
    // (a Loyalty Card some hands into its cycle isn't the fresh one the judge plays)
    run.hands_played = 14;
    (o.label, o.key) = ("pick Loyalty Card".into(), Some("j_loyalty_card".into()));
    assert!(judge_option(&o, "", &run, data).unwrap_err().contains("fresh one"));
}
