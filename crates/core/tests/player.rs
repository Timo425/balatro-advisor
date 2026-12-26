//! How strong the simulated player is (`sim::decide`, the policy every simulated round plays
//! by). These tests are slow and print; they assert nothing. Run:
//! `cargo test --release --test player -- --ignored --nocapture` (`BAV_N`: rounds per board).
//! Each board's rounds play across all cores (`play`), with the same results as one by one.

#[path = "common/stamp.rs"]
mod stamp;

use balatro_advisor::{bench, data::GameData, engine::score::Board, model::Card, save::RunState, sim};
use serde_json::Value;

/// One board per play style, 8 cards in hand: its jokers, whether its deck is `ENHANCED` (else
/// the standard 52) and its boss ("" for none). The first twelve are plain play styles; the
/// rest have what those lack and real runs have: jokers that grow during the round, a few
/// strong cards among plain ones, a boss that debuffs cards, jokers that read the round's memory
/// of the hands played (Card Sharp, Acrobat, Obelisk; The Eye), jokers that fade, and The Hook
/// (held cards discarded before each hand scores) on boards that read held cards, hold seals
/// and Steel, or grow by discards; and jokers that grow in the round by the cards discarded
/// (Hit the Road's Jacks, Castle's suit).
const BOARDS: &[(&str, &[&str], bool, &str)] = &[
    ("plain", &[], false, ""),
    ("pairs", &["j_jolly", "j_duo", "j_sly"], false, ""),
    ("trips", &["j_zany", "j_trio", "j_wily"], false, ""),
    ("straight", &["j_crazy", "j_order", "j_devious"], false, ""),
    ("straight_easy", &["j_crazy", "j_order", "j_shortcut", "j_four_fingers"], false, ""),
    ("flush", &["j_droll", "j_tribe", "j_crafty"], false, ""),
    ("flush_smeared", &["j_droll", "j_tribe", "j_smeared"], false, ""),
    ("faces", &["j_scary_face", "j_smiley", "j_photograph"], false, ""),
    ("high_card", &["j_joker", "j_cavendish", "j_misprint"], false, ""),
    ("held", &["j_baron", "j_shoot_the_moon", "j_raised_fist"], false, ""),
    ("discards", &["j_banner", "j_mystic_summit", "j_joker"], false, ""),
    ("ranks", &["j_fibonacci", "j_odd_todd", "j_even_steven"], false, ""),
    ("trousers", &["j_trousers", "j_trousers", "j_mad"], false, ""),
    ("growers", &["j_green_joker", "j_ride_the_bus", "j_runner"], false, ""),
    ("enhanced", &["j_jolly", "j_duo", "j_joker"], true, ""),
    ("trousers_goad", &["j_trousers", "j_trousers", "j_joker"], true, "bl_goad"),
    ("flush_club", &["j_droll", "j_tribe", "j_crafty"], false, "bl_club"),
    ("memory", &["j_card_sharp", "j_acrobat", "j_obelisk"], false, ""),
    ("trousers_eye", &["j_trousers", "j_trousers", "j_joker"], false, "bl_eye"),
    ("faders", &["j_ice_cream", "j_selzer", "j_joker"], false, ""),
    ("held_hook", &["j_baron", "j_shoot_the_moon", "j_raised_fist"], false, "bl_hook"),
    ("enhanced_hook", &["j_jolly", "j_duo", "j_joker"], true, "bl_hook"),
    ("growers_hook", &["j_green_joker", "j_ride_the_bus", "j_runner"], false, "bl_hook"),
    ("hit_road", &["j_hit_the_road", "j_greedy_joker", "j_joker"], false, ""),
    ("castle", &["j_castle", "j_droll", "j_joker"], false, ""),
    // the bosses that deal cards face down (blind.lua `Blind:stay_flipped`)
    ("flush_house", &["j_droll", "j_tribe", "j_crafty"], false, "bl_house"),
    ("faces_mark", &["j_scary_face", "j_smiley", "j_photograph"], false, "bl_mark"),
    ("pairs_wheel", &["j_jolly", "j_duo", "j_sly"], false, "bl_wheel"),
    ("straight_fish", &["j_crazy", "j_order", "j_devious"], false, "bl_fish"),
    // the boss that takes only the hand type played first (blind.lua `Blind:debuff_hand`)
    ("pairs_mouth", &["j_jolly", "j_duo", "j_sly"], false, "bl_mouth"),
    ("flush_mouth", &["j_droll", "j_tribe", "j_crafty"], false, "bl_mouth"),
    ("memory_mouth", &["j_card_sharp", "j_acrobat", "j_obelisk"], false, "bl_mouth"),
    // the boss that draws 3 cards after every play or discard (state_events.lua
    // `G.FUNCS.draw_from_deck_to_hand`)
    ("pairs_serpent", &["j_jolly", "j_duo", "j_sly"], false, "bl_serpent"),
    ("flush_serpent", &["j_droll", "j_tribe", "j_crafty"], false, "bl_serpent"),
    ("growers_serpent", &["j_green_joker", "j_ride_the_bus", "j_runner"], false, "bl_serpent"),
];

/// A deck as a run has it by Ante 3 or 4: the standard 52 with these cards changed (Bonus 3s,
/// a few Glass, Steel and Mult cards, seals) and two more 3s.
const ENHANCED: &[&str] = &[
    "3S:bonus", "3H:bonus:goldseal", "3C:bonus", "3D:bonus", "KH:glass", "7C:glass", "9D:glass", "QS:steel", "JD:steel",
    "5H:mult", "TC:mult", "8D:goldseal", "AS:blue",
];
const ENHANCED_EXTRA: &[&str] = &["3H", "3C"];

fn enhanced_deck() -> Vec<Card> {
    let mut deck = bench::standard_deck();
    for t in ENHANCED {
        let c = Card::parse(t).unwrap();
        *deck.iter_mut().find(|d| d.rank == c.rank && d.suit == c.suit).unwrap() = c;
    }
    deck.extend(ENHANCED_EXTRA.iter().map(|t| Card::parse(t).unwrap()));
    deck
}

/// Each board's round (4 hands, 3 or 1 discards) at the score the player of 3cfb122 (the
/// rulebook before dig plans) won half the time (the boards added later: the player of their
/// day): fixed, so later players compare on the same rounds.
const TARGETS: &[(&str, f64)] = &[
    ("plain_4h3d", 876.0),
    ("plain_4h1d", 676.0),
    ("pairs_4h3d", 8621.0),
    ("pairs_4h1d", 7808.0),
    ("trips_4h3d", 1152.0),
    ("trips_4h1d", 896.0),
    ("straight_4h3d", 8336.0),
    ("straight_4h1d", 896.0),
    ("straight_easy_4h3d", 21360.0),
    ("straight_easy_4h1d", 17281.0),
    ("flush_4h3d", 8896.0),
    ("flush_4h1d", 4779.0),
    ("flush_smeared_4h3d", 8372.0),
    ("flush_smeared_4h1d", 7812.0),
    ("faces_4h3d", 7739.0),
    ("faces_4h1d", 5714.0),
    ("high_card_4h3d", 7296.0),
    ("high_card_4h1d", 6225.0),
    ("held_4h3d", 5554.0),
    ("held_4h1d", 5150.0),
    ("discards_4h3d", 4752.0),
    ("discards_4h1d", 4563.0),
    ("ranks_4h3d", 12213.0),
    ("ranks_4h1d", 9091.0),
    // the boards added 2026-10-09: the half points of the player at d4195a0 (`player_targets`)
    ("trousers_4h3d", 3672.0),
    ("trousers_4h1d", 2884.0),
    ("growers_4h3d", 1726.0),
    ("growers_4h1d", 1474.0),
    ("enhanced_4h3d", 7450.0),
    ("enhanced_4h1d", 5991.0),
    ("trousers_goad_4h3d", 3600.0),
    ("trousers_goad_4h1d", 2918.0),
    ("flush_club_4h3d", 8808.0),
    ("flush_club_4h1d", 4788.0),
    // one hand and 3 discards (The Needle), added 2026-10-10: the half points of the first
    // player that digs before its last hand (before it, a one-hand round was its first deal)
    ("plain_1h3d", 316.0),
    ("pairs_1h3d", 3096.0),
    ("trips_1h3d", 8544.0),
    ("straight_1h3d", 8352.0),
    ("straight_easy_1h3d", 8640.0),
    ("flush_1h3d", 4368.0),
    ("flush_smeared_1h3d", 2380.0),
    ("faces_1h3d", 4788.0),
    ("high_card_1h3d", 2691.0),
    ("held_1h3d", 2844.0),
    ("discards_1h3d", 1817.0),
    ("ranks_1h3d", 5868.0),
    ("trousers_1h3d", 1208.0),
    ("growers_1h3d", 470.0),
    ("enhanced_1h3d", 2976.0),
    ("trousers_goad_1h3d", 1248.0),
    ("flush_club_1h3d", 4368.0),
    // the boards added 2026-10-11 (the round's memory, fading jokers): the half points of the
    // player at 73d6808 (before playing on counted growth)
    ("memory_4h3d", 1811.0),
    ("memory_4h1d", 1591.0),
    ("memory_1h3d", 948.0),
    ("trousers_eye_4h3d", 2672.0),
    ("trousers_eye_4h1d", 2072.0),
    ("trousers_eye_1h3d", 876.0),
    ("faders_4h3d", 5690.0),
    ("faders_4h1d", 4898.0),
    ("faders_1h3d", 1800.0),
    // the boards added 2026-10-15 (The Hook): the half points of the player at 04410bb (before
    // its estimates counted the Hook)
    ("held_hook_4h3d", 4752.0),
    ("held_hook_4h1d", 3920.0),
    ("held_hook_1h3d", 1200.0),
    ("enhanced_hook_4h3d", 7336.0),
    ("enhanced_hook_4h1d", 5872.0),
    ("enhanced_hook_1h3d", 2880.0),
    ("growers_hook_4h3d", 1508.0),
    ("growers_hook_4h1d", 1099.0),
    ("growers_hook_1h3d", 470.0),
    // the boards added 2026-10-28 (jokers that grow by the cards discarded): the half points of
    // the player at 9e86250 (before a dig plan was valued on the board its discard leaves), on
    // these rounds (the round's targets drawn as `rounds` draws them)
    ("hit_road_4h3d", 3960.0),
    ("hit_road_4h1d", 2660.0),
    ("hit_road_1h3d", 1896.0),
    ("castle_4h3d", 3696.0),
    ("castle_4h1d", 2564.0),
    ("castle_1h3d", 1530.0),
    // set where the simulated round deals face down the cards these bosses turn down (gap 25);
    // gap 25's measurement of that change ran on the targets set on 16810dd, every card face up
    ("flush_house_4h3d", 8768.0),
    ("flush_house_4h1d", 4628.0),
    ("flush_house_1h3d", 4312.0),
    ("faces_mark_4h3d", 7428.0),
    ("faces_mark_4h1d", 5371.0),
    ("faces_mark_1h3d", 3335.0),
    ("pairs_wheel_4h3d", 8480.0),
    ("pairs_wheel_4h1d", 7440.0),
    ("pairs_wheel_1h3d", 2928.0),
    ("straight_fish_4h3d", 8856.0),
    ("straight_fish_4h1d", 8027.0),
    ("straight_fish_1h3d", 8592.0),
    // the boards added 2026-12-24 (The Mouth): the half points of the player at a581a45 (before it
    // picked the hand it locks by how often it comes back)
    ("pairs_mouth_4h3d", 7260.0),
    ("pairs_mouth_4h1d", 6120.0),
    ("pairs_mouth_1h3d", 3144.0),
    ("flush_mouth_4h3d", 8708.0),
    ("flush_mouth_4h1d", 336.0),
    ("flush_mouth_1h3d", 4368.0),
    ("memory_mouth_4h3d", 1376.0),
    ("memory_mouth_4h1d", 1164.0),
    ("memory_mouth_1h3d", 972.0),
    // the boards added 2026-12-25 (The Serpent): the half points of the first player that digs one
    // card at a time there
    ("pairs_serpent_4h3d", 9392.0),
    ("pairs_serpent_4h1d", 6289.0),
    ("pairs_serpent_1h3d", 3264.0),
    ("flush_serpent_4h3d", 12580.0),
    ("flush_serpent_4h1d", 8418.0),
    ("flush_serpent_1h3d", 4396.0),
    ("growers_serpent_4h3d", 2236.0),
    ("growers_serpent_4h1d", 1519.0),
    ("growers_serpent_1h3d", 510.0),
];

/// Each board's rounds; a board without a target yet gets 0 (`player_targets` finds it). The
/// round's targets (Castle's suit, Mail-In Rebate's rank…) drawn once for each board, from a
/// fixed seed: only a joker that reads one sees it.
fn rounds() -> Vec<(String, Board, sim::RoundStart)> {
    let mut out = vec![];
    for (name, keys, enhanced, boss) in BOARDS {
        let mut b = bench::sample_board(keys);
        b.draw_round_targets(&bench::standard_deck(), &mut balatro_advisor::engine::Rng::new(5));
        assert_eq!(b.jokers.len(), keys.len(), "{name}: unknown joker key");
        let deck = if *enhanced { enhanced_deck() } else { bench::standard_deck() };
        // a round of 4 hands with 3 or 1 discards, and The Needle's one hand with 3
        for (hands, discards) in [(4, 3), (4, 1), (1, 3)] {
            let key = format!("{name}_{hands}h{discards}d");
            let target = TARGETS.iter().find(|t| t.0 == key).map_or(0.0, |t| t.1);
            out.push((key, b.clone(), sim::RoundStart {
                hidden: None,
                changes: vec![],
                hand: vec![],
                deck: deck.clone(),
                hand_size: 8,
                hands,
                discards,
                scored: 0.0,
                target,
                fresh: true,
                blind: boss.to_string(),
                disabled: false,
                juggle: 0,
                short: 0,
                keep_jokers: false, keep_uses: false,
                pool: None,
                ordered: false,
                later: None,
            }));
        }
    }
    out
}

/// Rounds `range` as `sim::round_results` plays them (round i from its own seed), spread over
/// all cores: each worker takes the next round in turn, with the oracle (`sim::set_oracle`, set
/// per thread) at `oracle` futures, so the results are one thread's, in the same order.
fn play(b: &Board, start: &sim::RoundStart, range: std::ops::Range<usize>, seed: u64, oracle: usize) -> Vec<sim::RoundResult> {
    let next = std::sync::atomic::AtomicUsize::new(range.start);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(range.len()).max(1);
    let mut out: Vec<(usize, sim::RoundResult)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    sim::set_oracle(oracle);
                    let mut mine = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= range.end {
                            break mine;
                        }
                        mine.extend(sim::round_results(b, start, i..i + 1, seed).into_iter().map(|r| (i, r)));
                    }
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// The score the player wins about half the time at, over rounds `0..n` from `seed`.
fn half_point(b: &Board, start: &sim::RoundStart, n: usize, seed: u64) -> f64 {
    let mut start = start.clone();
    let (mut lo, mut hi) = (1.0f64, 1e12f64);
    for _ in 0..30 {
        start.target = (lo * hi).sqrt();
        let w = play(b, &start, 0..n, seed, 0).iter().filter(|r| r.won).count();
        if 2 * w > n { lo = start.target } else { hi = start.target }
    }
    (lo * hi).sqrt()
}

/// Prints each board's half point by the player now (`BAV_N` rounds, default 2000;
/// `BAV_ONLY`): how a new board's `TARGETS` are set.
#[test]
#[ignore]
fn player_targets() {
    let _run = stamp::start("player_targets", None);
    let n: usize = std::env::var("BAV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let only = std::env::var("BAV_ONLY").ok();
    for (key, b, start) in rounds() {
        if only.as_ref().is_some_and(|o| !o.split(',').filter(|o| !o.is_empty()).any(|o| key.contains(o))) {
            continue;
        }
        println!("(\"{key}\", {:.0}.0),", half_point(&b, &start, n, 42));
    }
}

/// The player's win rate on each board's round (3cfb122: 50.1% on average, by construction;
/// with dig plans: 62.5%; with straight flush plans: 63.75%).
#[test]
#[ignore]
fn player_win_rates() {
    let _run = stamp::start("player_win_rates", None);
    let n: usize = std::env::var("BAV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let t0 = std::time::Instant::now();
    let all = rounds();
    let mut wins = vec![];
    for (key, b, start) in &all {
        let t = std::time::Instant::now();
        let w = play(b, start, 0..n, 42, 0).iter().filter(|r| r.won).count() as f64 / n as f64;
        wins.push(w);
        println!("{key}: {:.1}% ({:.2?})", 100.0 * w, t.elapsed());
    }
    let mean = |keep: &dyn Fn(&str) -> bool| {
        let w: Vec<f64> = all.iter().zip(&wins).filter(|(r, _)| keep(&r.0)).map(|(_, w)| *w).collect();
        100.0 * w.iter().sum::<f64>() / w.len().max(1) as f64
    };
    // the plain play styles' 4-hand rounds stay comparable with the history above
    let plain = |k: &str| BOARDS[..12].iter().any(|b| k.starts_with(&format!("{}_4h", b.0)));
    println!(
        "mean {:.2}% (plain styles {:.2}%, the boards added since {:.2}%, one hand {:.2}%) ({:.2?})",
        mean(&|_| true),
        mean(&plain),
        mean(&|k| !plain(k) && !k.ends_with("_1h3d")),
        mean(&|k| k.ends_with("_1h3d")),
        t0.elapsed()
    );
}

/// The player against the oracle (`sim::set_oracle`, `BAV_R` futures per alternative, default
/// 24): on each board's round, and on each private fixture's board (the round in progress, one
/// holding a face-down card also at the score the player wins it half the time, and a fresh
/// round at that score). A gap well above its standard
/// error is a decision the player gets wrong; the oracle's choices are where to look.
/// `BAV_ONLY=a,b`: the cases whose name contains any of these (the long run in parts; `x live`
/// also takes `x live-mid`); `BAV_MID`:
/// a face-down board's mid target given (above); `BAV_R=0`, the player alone, and
/// `BAV_WINS_OUT`/`BAV_WINS_BEFORE` (below), two player versions paired round by round.
#[test]
#[ignore]
fn player_against_oracle() {
    let _run = stamp::start("player_against_oracle", std::env::var_os("BAV_WINS_OUT").as_deref().map(std::path::Path::new));
    let n: usize = std::env::var("BAV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(200);
    let r: usize = std::env::var("BAV_R").ok().and_then(|s| s.parse().ok()).unwrap_or(24);
    let mut cases = rounds();
    // `BAV_ONLY`: before a case's target is worked out (`half_point` plays 30 × 200 rounds)
    let only = std::env::var("BAV_ONLY").ok();
    let wanted = |key: &str| only.as_ref().is_none_or(|o| o.split(',').filter(|o| !o.is_empty()).any(|o| key.contains(o)));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private");
    let mut files: Vec<_> = std::fs::read_dir(&dir).map(|e| e.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect()).unwrap_or_default();
    files.sort();
    for f in &files {
        let name = f.file_stem().unwrap().to_string_lossy().to_string();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let run: RunState = serde_json::from_value(v["state"].clone()).unwrap();
        // (a Stone card's front hidden, as the advice plays the board)
        let run = run.fronts_hidden().into_owned();
        let b = Board::from_run(&run, GameData::bundled());
        if let (true, Some(cb)) = (run.screen.in_blind(), &run.current_blind) {
            // face-down cards drawn as the advice draws them (`advise::face_down_drawn`)
            let order: Vec<usize> = (0..run.hand.len()).collect();
            let (hand, deck, hidden) = balatro_advisor::advise::face_down_drawn(&run, &b, &run.hand, &order, &run.draw_pile, 42);
            let live = sim::RoundStart { hand, deck, hand_size: run.round_hand_size(), hands: run.hands_left, discards: run.discards_left, scored: cb.scored, target: cb.target, fresh: false, blind: cb.key.clone(), disabled: cb.disabled, juggle: 0, hidden, changes: vec![], short: 0, keep_jokers: false, keep_uses: false, pool: None, ordered: false, later: None }.dealt();
            // with a face-down card in hand, also at the score the player wins it half the time
            // from there: the real target can leave it near sure or near hopeless, where no
            // decision moves the odds
            if run.hand.iter().any(|c| c.face_down) && wanted(&format!("{name} live-mid")) {
                let mut mid = live.clone();
                // `BAV_MID=name=target,…`: that board's at a target given, so two player
                // versions meet the same one
                let given = std::env::var("BAV_MID").ok().and_then(|m| m.split(',').find_map(|x| x.split_once('=').filter(|(k, _)| *k == name).and_then(|(_, t)| t.parse::<f64>().ok())));
                mid.target = given.unwrap_or_else(|| half_point(&b, &live, 200, 7).max(cb.scored + 1.0));
                cases.push((format!("{name} live-mid"), b.clone(), mid));
            }
            cases.push((format!("{name} live"), b.clone(), live));
        }
        if !wanted(&format!("{name} fresh")) {
            continue;
        }
        let fresh = b.clone();
        let mut deck = run.full_deck();
        for c in &mut deck {
            c.face_down = false;
            c.debuff = false;
        }
        deck.sort_by_key(|c| c.order_key());
        let mut start = sim::RoundStart { hand: vec![], deck, hand_size: run.hand_size, hands: run.round_hands, discards: run.round_discards, scored: 0.0, target: 1.0, fresh: true, blind: String::new(), disabled: false, juggle: 0, hidden: None, changes: vec![], short: 0, keep_jokers: false, keep_uses: false, pool: None, ordered: false, later: None };
        start.target = half_point(&fresh, &start, 200, 7);
        cases.push((format!("{name} fresh"), fresh, start));
    }
    for (key, b, start) in cases {
        if !wanted(&key) {
            continue;
        }
        let t0 = std::time::Instant::now();
        let a = play(&b, &start, 0..n, 42, 0);
        let ta = t0.elapsed();
        // the player's rounds, round by round, so two player versions compare paired (the same
        // rounds): `BAV_WINS_OUT=dir` writes them, `BAV_WINS_BEFORE=dir` prints the difference
        let file = format!("{}.txt", key.replace(' ', "_"));
        if let Some(dir) = std::env::var_os("BAV_WINS_OUT") {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(std::path::Path::new(&dir).join(&file), a.iter().map(|x| if x.won { '1' } else { '0' }).collect::<String>()).unwrap();
        }
        if let Some(old) = std::env::var_os("BAV_WINS_BEFORE").and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join(&file)).ok()) {
            let d: Vec<f64> = a.iter().zip(old.chars()).map(|(x, o)| x.won as u8 as f64 - (o == '1') as u8 as f64).collect();
            let m = d.iter().sum::<f64>() / d.len() as f64;
            let se = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() - 1) as f64).sqrt() / (d.len() as f64).sqrt();
            println!("{key}: against before {:+.1} ± {:.1} points ({} rounds differ)", 100.0 * m, 100.0 * se, d.iter().filter(|x| **x != 0.0).count());
        }
        // `BAV_R=0`: the player alone
        if r == 0 {
            let win = 100.0 * a.iter().filter(|x| x.won).count() as f64 / n as f64;
            println!("{key} (target {:.0}): player {win:.1}% ({ta:.2?})", start.target);
            continue;
        }
        let t1 = std::time::Instant::now();
        let o = play(&b, &start, 0..n, 42, r);
        let to = t1.elapsed();
        let d: Vec<f64> = a.iter().zip(&o).map(|(x, y)| y.won as u8 as f64 - x.won as u8 as f64).collect();
        let m = d.iter().sum::<f64>() / n as f64;
        let se = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt() / (n as f64).sqrt();
        let win = |v: &[sim::RoundResult]| 100.0 * v.iter().filter(|x| x.won).count() as f64 / n as f64;
        println!("{key} (target {:.0}): player {:.1}% oracle {:.1}%, gap {:+.1} ± {:.1} ({ta:.2?} vs {to:.2?})", start.target, win(&a), win(&o), 100.0 * m, 100.0 * se);
    }
}

/// Boards for `player_values`: what a round leaves you beyond winning it counts on these (the
/// round's goals, `sim::RoundGoals`, fixed here as an analysis would set them): jokers that grow
/// in the round, Blue Seal cards (a planet each, the last hand's) and Gold cards ($3 each) held
/// at the end. Each: its jokers, each joker's worth per Mult, ×Mult and Chip (`JokerWorth::per`,
/// about the sizes `LongRun::joker_worth` measured, design.md's register), its deck's changed
/// cards and its boss ("" for none).
type GoalBoard = (&'static str, &'static [(&'static str, [f64; 3])], &'static [&'static str], &'static str);
const GOAL_BOARDS: &[GoalBoard] = &[
    ("square", &[("j_square", [0.0, 0.0, 0.0037]), ("j_joker", [0.0; 3])], &[], ""),
    ("growers", &[("j_green_joker", [0.019, 0.0, 0.0]), ("j_ride_the_bus", [0.012, 0.0, 0.0]), ("j_runner", [0.0, 0.0, 0.002])], &[], ""),
    ("trousers", &[("j_trousers", [0.0048, 0.0, 0.0]), ("j_trousers", [0.0048, 0.0, 0.0]), ("j_joker", [0.0; 3])], &[], ""),
    ("seals", &[("j_joker", [0.0; 3]), ("j_droll", [0.0; 3])], &["3S:blue", "7H:blue", "KD:blue", "2C:blue", "5D:gold", "9C:gold", "QS:gold"], ""),
    ("seals_growers", &[("j_green_joker", [0.019, 0.0, 0.0]), ("j_square", [0.0, 0.0, 0.0037])], &["3S:blue", "7H:blue", "KD:blue", "5D:gold", "9C:gold"], ""),
    ("castle", &[("j_castle", [0.0, 0.0, 0.0037]), ("j_joker", [0.0; 3])], &[], ""),
    // under The House, its first deal face down (blind.lua `Blind:stay_flipped`): the player's
    // first decisions are over draws of those cards (`sim::decide_unseen`, gap 25 (a)), each
    // draw's decision made for the round's goals: the jokers' growth (Ride the Bus's turns on
    // whether a face-down card is a face card), the seals and Gold cards held, Mail-In Rebate's
    // discards
    ("growers_house", &[("j_green_joker", [0.019, 0.0, 0.0]), ("j_ride_the_bus", [0.012, 0.0, 0.0]), ("j_runner", [0.0, 0.0, 0.002])], &[], "bl_house"),
    ("seals_house", &[("j_joker", [0.0; 3]), ("j_droll", [0.0; 3])], &["3S:blue", "7H:blue", "KD:blue", "2C:blue", "5D:gold", "9C:gold", "QS:gold"], "bl_house"),
    ("mail_house", &[("j_mail", [0.0; 3]), ("j_joker", [0.0; 3])], &[], "bl_house"),
];

/// The targets of the `GOAL_BOARDS` with a boss, set once (by `half_point` as `player_values`
/// finds the others', on b4c8c8b): a change to how the player decides over face-down cards
/// moves its half point without goals too, so a target found anew each run would differ between
/// the two versions compared (as a live-mid board's without `BAV_MID`)
const GOAL_TARGETS: &[(&str, f64)] = &[
    ("growers_house_4h3d", 1435.0),
    ("growers_house_4h1d", 1189.0),
    ("seals_house_4h3d", 3000.0),
    ("seals_house_4h1d", 2028.0),
    ("mail_house_4h3d", 1647.0),
    ("mail_house_4h1d", 1319.0),
];

/// The simulated player's rounds valued as Best play values them (`RoundGoals::value`: 0 lost,
/// else 1 plus the planets, money, hands left and jokers' growth it leaves), with its win rate,
/// on `GOAL_BOARDS` (4 hands, 3 or 1 discards) at the score the player without goals wins half
/// the time (the same rounds for any player that plays goal-less boards alike). The game and
/// the measure are the same code for any player version, so a version that plays toward the
/// goals better scores higher here; `player_win_rates` can't see it (its boards have no goals).
/// `BAV_N` rounds per board (default 2000). `BAV_VALUES_OUT=dir` writes each round's value and
/// win (`<board>.tsv`), so two versions compare paired, round by round (the same rounds):
/// `BAV_VALUES_BEFORE=dir` prints the paired difference against such a dir. `BAV_ONLY=a,b`: the
/// boards (`<board>_<hands>h<discards>d`) whose name contains any of these. A board with a boss
/// plays at its target in `GOAL_TARGETS`; one not there yet gets its half point, printed.
#[test]
#[ignore]
fn player_values() {
    let _run = stamp::start("player_values", std::env::var_os("BAV_VALUES_OUT").as_deref().map(std::path::Path::new));
    let n: usize = std::env::var("BAV_N").ok().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let only = std::env::var("BAV_ONLY").ok();
    let wanted = |key: &str| only.as_ref().is_none_or(|o| o.split(',').filter(|o| !o.is_empty()).any(|o| key.contains(o)));
    let mut planet = [0.03; 12];
    planet[5] = 0.06; // Flush
    planet[2] = 0.05; // Two Pair
    planet[4] = 0.05; // Straight
    let (mut values, mut wins) = (vec![], vec![]);
    let t0 = std::time::Instant::now();
    for (name, jokers, cards, boss) in GOAL_BOARDS {
        let keys: Vec<&str> = jokers.iter().map(|j| j.0).collect();
        let mut b = bench::sample_board(&keys);
        assert_eq!(b.jokers.len(), keys.len(), "{name}: unknown joker key");
        // the round's targets as the game draws them (Castle's suit)
        b.draw_round_targets(&bench::standard_deck(), &mut balatro_advisor::engine::Rng::new(1));
        b.planet_slots = 2;
        for (i, j) in b.jokers.iter_mut().enumerate() {
            j.id = i as u32 + 1;
        }
        let worth: Vec<sim::JokerWorth> = b.jokers.iter().zip(*jokers).filter(|(_, w)| w.1.iter().any(|&x| x > 0.0)).map(|(j, w)| sim::JokerWorth::new(j, b.hands_played, w.1, -0.3, true, Default::default())).collect();
        let goals = sim::RoundGoals { planet, dollar: 0.005, per_hand: 1.0, jokers: std::sync::Arc::new(worth), ..Default::default() };
        let mut deck = bench::standard_deck();
        for t in *cards {
            let c = Card::parse(t).unwrap();
            *deck.iter_mut().find(|d| d.rank == c.rank && d.suit == c.suit).unwrap() = c;
        }
        for (hands, discards) in [(4, 3), (4, 1)] {
            let key = format!("{name}_{hands}h{discards}d");
            if !wanted(&key) {
                continue;
            }
            let mut start = sim::RoundStart { hand: vec![], deck: deck.clone(), hand_size: 8, hands, discards, scored: 0.0, target: 1.0, fresh: true, blind: boss.to_string(), ..Default::default() };
            start.target = match GOAL_TARGETS.iter().find(|t| t.0 == key) {
                Some(t) => t.1,
                None => {
                    let t = half_point(&b, &start, 400, 7);
                    if !boss.is_empty() {
                        println!("(\"{key}\", {t:.0}.0), not in GOAL_TARGETS yet");
                    }
                    t
                }
            };
            let mut gb = b.clone();
            gb.goals = Some(goals.clone());
            let t = std::time::Instant::now();
            let rs = play(&gb, &start, 0..n, 42, 0);
            let v: Vec<f64> = rs
                .iter()
                .map(|r| {
                    let o = sim::Outcome { won: r.won as u8 as f64, total: r.total, spare: r.hands_left as f64, spare_discards: r.discards_left as f64, cash: r.money, planets: r.planets, next: None, seen: r.seen, last: r.plays.last().map(|p| p.0), grown: r.grown };
                    goals.value(&o)
                })
                .collect();
            let m = v.iter().sum::<f64>() / n as f64;
            let se = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1) as f64).sqrt() / (n as f64).sqrt();
            let w = rs.iter().filter(|r| r.won).count() as f64 / n as f64;
            println!("{key} (target {:.0}): value {m:.4} ± {se:.4}, won {:.1}% ({:.2?})", start.target, 100.0 * w, t.elapsed());
            if let Some(dir) = std::env::var_os("BAV_VALUES_OUT") {
                std::fs::create_dir_all(&dir).unwrap();
                let rows: String = v.iter().zip(&rs).map(|(x, r)| format!("{x}\t{}\n", r.won as u8)).collect();
                std::fs::write(std::path::Path::new(&dir).join(format!("{key}.tsv")), rows).unwrap();
            }
            if let Some(text) = std::env::var_os("BAV_VALUES_BEFORE").and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join(format!("{key}.tsv"))).ok()) {
                let old: Vec<(f64, f64)> = text.lines().map(|l| {
                    let mut f = l.split('\t').map(|x| x.parse::<f64>().unwrap());
                    (f.next().unwrap(), f.next().unwrap())
                }).collect();
                let paired = |d: Vec<f64>| {
                    let m = d.iter().sum::<f64>() / d.len() as f64;
                    (m, (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() - 1) as f64).sqrt() / (d.len() as f64).sqrt())
                };
                let (dv, sv) = paired(v.iter().zip(&old).map(|(x, o)| x - o.0).collect());
                let (dw, sw) = paired(rs.iter().zip(&old).map(|(r, o)| r.won as u8 as f64 - o.1).collect());
                println!("    against before: value {dv:+.4} ± {sv:.4}, won {:+.2} ± {:.2} points", 100.0 * dw, 100.0 * sw);
            }
            values.push(m);
            wins.push(w);
        }
    }
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    println!("mean value {:.4}, won {:.2}% ({:.2?})", mean(&values), 100.0 * mean(&wins), t0.elapsed());
}
