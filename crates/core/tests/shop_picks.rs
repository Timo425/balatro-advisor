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
//! `skip` and `pick:<key>[:<edition>]` (an open pack skipped, a joker picked from it),
//! `pack:<jokers>:<price>[:<picks>]` (Buffoon), `celestial:<planets>:<price>[:<picks>]`,
//! `arcana:` / `spectral:<cards>:<price>[:<picks>]`,
//! `planet:<hand>:<price>`, `tarot:<key>:<price>`, `voucher:<key>:<price>` (one that changes only
//! the interest cap or a round's hand size, hands or discards, `judged_voucher`: Seed Money, Money
//! Tree, Grabber, Nacho Tong, Wasteful, Recyclomancy, Paint Brush, Palette). What the judge can't
//! play is written `-` with the reason (a Standard pack, a playing card picked from an open pack,
//! any other voucher).
//!
//! With a pack open, its picks and skipping it are one list, and the rest (the shop behind it, a
//! card you hold) another, under the state's name with `BESIDE` after it, each in the ranking's
//! order with a top of its own: one is done beside the other, not instead of it (`lists`). An
//! option of the rest is written with `PICK` where the pack's pick is played, a card you hold
//! before it, the shop's after it (`voucher:v_grabber:10` as `@+voucher:v_grabber:10`; leaving,
//! `@+leave`), and the judge fills in one pick for both sides (`with_pick`), so that a moved shop
//! choice is judged as that alone. A Mega pack's second pick isn't played.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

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

/// After a state's name: its rows are what stands beside an open pack's pick
pub const BESIDE: &str = " beside the pack";

/// In a judge's option: the pack's pick, filled in by `with_pick`
pub const PICK: &str = "@";

/// The analysis's options in the lists you choose from, each in the ranking's order: with a pack
/// open, its picks and the skip, then the rest; else one list
pub fn lists(options: &[advise::ShopOption]) -> (Vec<&advise::ShopOption>, Vec<&advise::ShopOption>) {
    let open = options.iter().any(|o| o.kind == "skip");
    options.iter().partition(|o| !open || takes_the_pack(o))
}

/// A row's state, its list's `BESIDE` left off
pub fn state_of(name: &str) -> &str {
    name.strip_suffix(BESIDE).unwrap_or(name)
}

/// The judge's option with the pack's pick filled in, marked as that (`@tarot:c_judgement:0`: the
/// judge draws its cards the same on both sides)
pub fn with_pick(option: &str, pick: &str) -> String {
    option.replace(PICK, &format!("{PICK}{pick}"))
}

/// What the shop judge plays for `o`, or why it can't: with a pack open, an option beside its pick
/// is played with one (`PICK`)
pub fn judge_option(o: &advise::ShopOption, run: &save::RunState, data: &GameData) -> Result<String, String> {
    let own = own_step(o, run, data)?;
    Ok(if run.open_pack.is_empty() || takes_the_pack(o) {
        own
    } else if uses_held(o) {
        format!("{own}+{PICK}")
    } else {
        format!("{PICK}+{own}")
    })
}

/// The judge's step for `o` alone
fn own_step(o: &advise::ShopOption, run: &save::RunState, data: &GameData) -> Result<String, String> {
    let key = o.key.as_deref();
    match (o.kind.as_str(), key) {
        ("leave", _) => Ok("leave".into()),
        ("reroll", _) => Ok("reroll".into()),
        ("sell", _) => sell_step(o.sell_key.as_deref(), o.sell_index, run).ok_or_else(|| "a sale without its joker's key".to_string()),
        ("skip", _) => Ok("skip".into()),
        ("joker", Some(k)) if o.label.starts_with("pick ") => {
            // (the one of its edition where the pack holds two: "pick Joker (Foil)")
            let named = |c: &save::ItemCard| o.label == format!("pick {}{}", c.name, c.edition.map_or(String::new(), |e| format!(" ({e:?})")));
            let card = run.open_pack.iter().filter(|c| c.key == k).min_by_key(|c| !named(c));
            Ok(format!("pick:{k}{}", card.and_then(|c| c.edition).map_or("", ed_step)))
        }
        // a pair bought together (`ShopOption::then`): each joker's sale first, then its buy
        ("joker", Some(k)) if o.then.is_some() => {
            let t = o.then.as_ref().expect("a pair's second buy");
            // (the second sale's place in the row as it is then: one fewer below it where the
            // first sale was below it; the joker bought goes to the right end)
            let second = t.sell_index.map(|i| i - o.sell_index.is_some_and(|f| f < i) as usize);
            let steps = [sell_step(o.sell_key.as_deref(), o.sell_index, run), Some(joker_step(k, Some(o.cost - t.cost), run)), sell_step(t.sell_key.as_deref(), second, run), Some(joker_step(&t.key, Some(t.cost), run))];
            Ok(steps.into_iter().flatten().collect::<Vec<_>>().join("+"))
        }
        ("joker", Some(k)) => Ok(joker_step(k, Some(o.cost), run)),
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
        let (first, beside) = lists(&a.options);
        for (list, of) in [(first, ""), (beside, BESIDE)] {
            for (i, o) in list.into_iter().take(top).enumerate() {
                let (judged, why) = match judge_option(o, &run, data) {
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
const TEST_RUN: &str = r#"{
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
/// it, and a card you hold before it; the pack's picks and the skip are one list and the rest
/// another, however the ranking orders them against each other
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
    let step = |label: &str| mixed.iter().find(|o| o.label == label).map(|o| judge_option(o, &run, data).unwrap()).unwrap_or_else(|| panic!("{label}: {:?}", mixed.iter().map(|o| &o.label).collect::<Vec<_>>()));
    assert_eq!((step("skip the pack").as_str(), step("pick Joker").as_str(), step("pick Joker (Foil)").as_str()), ("skip", "pick:j_joker", "pick:j_joker:foil"));
    assert_eq!((step("Pluto (you have it)").as_str(), step("next round").as_str()), ("planet:High Card:0+@", "@+leave"));
    assert_eq!(with_pick(&step("Grabber"), "pick:j_joker"), "@pick:j_joker+voucher:v_grabber:10");
    let (picks, beside) = lists(&mixed);
    assert!(picks.len() == 3 && picks.iter().all(|o| takes_the_pack(o)) && !beside.iter().any(|o| takes_the_pack(o)));
    assert!(beside[0].label == "Grabber" && picks.len() + beside.len() == mixed.len());
    assert_eq!((state_of("S/a.jkr"), state_of(&format!("S/a.jkr{BESIDE}"))), ("S/a.jkr", "S/a.jkr"));
}
