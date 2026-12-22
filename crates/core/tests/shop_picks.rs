//! The shop ranking's top options on a list of saved shop states, each with the option the shop
//! judge plays for it (`shop_playon.rs`, gap 17 in docs/design.md: "How the picks were judged"),
//! for judging the top picks a change moved (`shop_playon.rs` `shop_judge`). Uses only
//! long-stable API, so it can be copied into a `git worktree` of an older base commit (with
//! `common/stamp.rs` and `common/source_hash.rs`) and run there:
//! `BAV_SHOP_PICKS=/tmp/before cargo test --release --test shop_picks -- --ignored shop_picks
//! --nocapture`. The states: `BAV_SHOP_STATES` (default the 144 shops of
//! `tests/fixtures/private/shop_judge_states.txt`), one path a line; a path that isn't on this
//! machine is looked up by its last two parts (`<seed>/<state>.jkr`) in the saved history
//! (`BAV_HISTORY`, else the live page's folder), so a list made on another machine runs here.
//! `BAV_ONLY=a,b` keeps the states whose path contains any of these. Each state is analysed as
//! `balatro-advisor analyze --file` does (`advise::Options::default()`, the full analysis),
//! about 10-60 s a shop. `BAV_SHOP_TOP` options a state (default 3). Killed midway, the same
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
//! card you hold before it (`held:c_pluto+@`; holding them, the pick alone: `@`), the shop's after
//! it (`voucher:v_grabber:10` as `@+voucher:v_grabber:10`; leaving, `@+leave`), and the judge
//! fills in the pick (`with_pick`: the same on both sides where it didn't move), so that a moved
//! choice beside it is judged as that alone. A Mega pack's second pick isn't played. A pick into a
//! full row is written with the sale the advice names (`sell:j_a+pick:j_b`).

#![allow(dead_code)]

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
    let p = PathBuf::from(line.trim());
    let parts: Vec<String> = p.iter().map(|s| s.to_string_lossy().to_string()).collect();
    let name = parts[parts.len().saturating_sub(2)..].join("/");
    if p.exists() {
        return (name, Some(p));
    }
    let dir = std::env::var_os("BAV_HISTORY").map(PathBuf::from).or_else(|| calibration::default_dir().map(|d| d.join("history")));
    (name.clone(), dir.map(|d| d.join(&name)).filter(|q| q.exists()))
}

/// The listed states `BAV_ONLY` keeps, by name, in the list's order
pub fn states() -> Vec<(String, Option<PathBuf>)> {
    let only: Vec<String> = std::env::var("BAV_ONLY").map(|s| s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()).unwrap_or_default();
    let text = std::fs::read_to_string(list()).unwrap_or_else(|e| panic!("{}: {e}", list().display()));
    text.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#')).filter(|l| only.is_empty() || only.iter().any(|o| l.contains(o.as_str()))).map(resolve).collect()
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
    played_as_fresh(run.shop.iter().flat_map(|s| &s.jokers).find(|c| c.key == k).map(|c| Joker::from_save(c, data)), k, data)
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
/// against leaving, before that against the skip, which stands in for it, at its place in the
/// ranking: a card or a shop's item it ranked below that was one it said not to use or buy. Read
/// wrong for a tag's pack from 9f586b8 to 2026-12-22: the cards held were a list of their own
/// after the skip there, with nothing to tell them from, so the first of them led it.)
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

/// What the judge plays for a side whose advice listed nothing in a list beside the pick (a shop
/// it didn't see behind the pack): doing nothing there
pub fn nothing_there(list: &str) -> String {
    if list == HELD { PICK.into() } else { format!("{PICK}+leave") }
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
        // (by what you hold, so both sides of a move read it alike: which code plans it isn't in every
        // base's options)
        if list == HELD && run.consumables.iter().any(|c| matches!(c.key.as_str(), "c_hermit" | "c_temperance")) {
            return Err("a money card held for a later shop: the judge doesn't use it there".into());
        }
        return Ok(nothing_there(list));
    }
    let own = own_step(o, run, data)?;
    Ok(match list {
        HELD => format!("{own}+{PICK}"),
        BESIDE => format!("{PICK}+{own}"),
        _ => own,
    })
}

/// Whether the judge's joker of that key, a fresh one (`Joker::from_key`), is the card on offer:
/// one that came with something of its own (To Do List's hand) isn't
///
/// What the engine doesn't score that joker by is no difference: the hands played by then that the
/// game writes on every card it makes (card.lua `Card:set_ability` `hands_played_at_create`), which
/// only a Loyalty Card reads, and the counts it keeps up on a joker on offer (`Card:update`: Joker
/// Stencil's, Swashbuckler's, Throwback's), which the engine works out from the board
/// (engine/score.rs, the ×Mult the game keeps live, and Swashbuckler's own arm).
fn played_as_fresh(card: Option<Joker>, key: &str, data: &GameData) -> Result<(), String> {
    let (Some(mut card), Some(fresh)) = (card, Joker::from_key(key, data)) else { return Ok(()) };
    // (its edition and stickers are the judge's own, `Held`)
    (card.edition, card.eternal, card.sell_value, card.debuff) = (fresh.edition, fresh.eternal, fresh.sell_value, fresh.debuff);
    if key != "j_loyalty_card" {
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
    if let Some(k) = key.filter(|_| uses_held(o)) {
        return Ok(format!("held:{k}"));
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
            played_as_fresh(card.and_then(|c| Joker::from_pack(c, data)), k, data)?;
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
        ("tarot", Some(k)) => Ok(format!("tarot:{k}:{}", o.cost)),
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
/// why it can't be judged
pub type Row = (String, usize, String, String, String);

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

/// Writes each listed shop's top options (of each of its `lists`) to `$BAV_SHOP_PICKS/picks.tsv` (state, place from 1,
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
            continue;
        };
        let run = match save::load(&path, data) {
            Ok(r) => r,
            Err(e) => {
                lines += &format!("{name}\t0\t-\t\tload error: {e}\n");
                continue;
            }
        };
        let t = std::time::Instant::now();
        let a = advise::analyze(&run, data, None, &advise::Options::default());
        eprintln!("{name} {:.1?}", t.elapsed());
        let time = format!("{name}\t{}\n", t.elapsed().as_millis());
        n += 1;
        let mut rows = String::new();
        if a.options.is_empty() {
            rows += &format!("{name}\t0\t-\t\tno shop options\n");
        }
        for (of, list) in lists(&a.options) {
            for (i, o) in list.into_iter().take(top).enumerate() {
                let (judged, why) = match judge_option(o, of, &run, data) {
                    Ok(s) => (s, String::new()),
                    Err(e) => ("-".into(), e),
                };
                rows += &format!("{name}{of}\t{}\t{judged}\t{}\t{why}\n", i + 1, o.label.replace('\t', " "));
            }
        }
        part.put(&name, &[&rows, &time]);
        (lines, times) = (lines + &rows, times + &time);
    }
    std::fs::write(out.join("picks.tsv"), lines).unwrap();
    std::fs::write(out.join("times.tsv"), times).unwrap();
    part.finish();
    println!("{n} states ({:.0?})", t0.elapsed());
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
    // (the shop's voucher listed first, as before 2026-12-22, and the skip last)
    let mut mixed = a.options.clone();
    mixed.sort_by_key(|o| (o.kind != "voucher", o.kind == "skip"));
    let of = lists(&mixed);
    let step = |label: &str| {
        let (list, o) = of.iter().find_map(|(l, os)| Some((*l, *os.iter().find(|o| o.label == label)?))).unwrap_or_else(|| panic!("{label}: {:?}", mixed.iter().map(|o| &o.label).collect::<Vec<_>>()));
        judge_option(o, list, &run, data).unwrap()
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
    let nothing = |of: &[(&str, Vec<&advise::ShopOption>)], kind: &str| [1, 2].map(|i| judge_option(of[i].1.iter().find(|o| o.kind == kind).unwrap(), of[i].0, &run, data).unwrap());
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
    let run: save::RunState = serde_json::from_value(v).unwrap();
    let mut o = advise::analyze(&run, data, None, &advise::Options { sims: 4, ..Default::default() }).options.into_iter().find(|o| o.kind == "skip").unwrap();
    let mut step = |kind: &str, label: &str, key: &str, sale: Option<(usize, &str)>| {
        (o.kind, o.label, o.key) = (kind.into(), label.into(), Some(key.into()));
        (o.sell_index, o.sell_key) = (sale.map(|s| s.0), sale.map(|s| s.1.to_string()));
        judge_option(&o, "", &run, data)
    };
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", Some((1, "j_stencil"))).unwrap(), "sell:j_stencil+pick:j_blueprint");
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", Some((2, "j_joker"))).unwrap(), "sell:j_joker:3+pick:j_blueprint");
    assert_eq!(step("joker", "pick Blueprint", "j_blueprint", None).unwrap(), "pick:j_blueprint");
    assert_eq!(step("joker", "pick Throwback", "j_throwback", None).unwrap(), "pick:j_throwback");
    assert!(step("joker", "pick Loyalty Card", "j_loyalty_card", None).unwrap_err().contains("fresh one"));
    assert!(step("joker", "pick To Do List", "j_todo_list", None).unwrap_err().contains("fresh one"));
}
