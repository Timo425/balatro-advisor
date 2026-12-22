//! A blind's shown chance on saved states, played again with many more rounds: by the simulated
//! player (what the page shows, there from 100 or 300 rounds) and by the oracle (`sim::set_oracle`:
//! each decision searched on futures of its own). It measures and asserts nothing. Run:
//! `BAV_BLINDS=<file: a .jkr path a line> BAV_OUT=<tsv> cargo test --release --test blind_odds --
//! --ignored --nocapture`; `BAV_N` rounds for the player (default 2000), `BAV_ON` for the oracle
//! (default 200, 0: none), `BAV_R` futures an alternative (default 24), `BAV_SEED` (default 42, the
//! analysis' own: the first 100 rounds are then the ones the bot's page showed). A state already in
//! the output is skipped, so a run cut short carries on.
//! At a blind select the blind on offer from its start; in a blind the round from the state saved.
//! `blind_odds_best_play`: the same with Best play choosing every move, on the boards it can carry.
//! `pile_order_moves_nothing` asserts: the quick pass gives one answer whatever order the save holds
//! the draw pile in (minutes a state). Results of 2026-12-22: docs/design.md gap 6.

use std::io::Write;

#[path = "common/stamp.rs"]
mod stamp;

use balatro_advisor::{advise, data::GameData, engine::score::Board, save, sim};

/// Rounds `0..n` as `sim::round_results` plays them, over all cores, the oracle at `oracle` futures
/// an alternative (0: the simulated player alone)
fn play(b: &Board, start: &sim::RoundStart, n: usize, seed: u64, oracle: usize) -> Vec<bool> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut out: Vec<(usize, bool)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    sim::set_oracle(oracle);
                    let mut mine = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= n {
                            break mine;
                        }
                        mine.extend(sim::round_results(b, start, i..i + 1, seed).into_iter().map(|r| (i, r.won)));
                    }
                })
            })
            .collect();
        hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// The blind on offer from its start, or the round in progress, as the advice simulates it (with
/// its board); none where the save holds neither
fn start_of(run: &save::RunState, seed: u64) -> Option<(Board, sim::RoundStart)> {
    let b = Board::from_run(run, GameData::bundled());
    let start = if let Some(cb) = run.blind_in_play() {
        // `advise.rs` `analyze_as_given`
        let order = balatro_advisor::model::fixed_order(&run.hand);
        let mut pile = run.draw_pile.clone();
        pile.sort_by_key(|c| c.order_key());
        let (hand, deck, hidden) = advise::face_down_drawn(run, &b, &run.hand, &order, &pile, seed);
        sim::RoundStart { hand, deck, hidden, hand_size: run.round_hand_size(), hands: run.hands_left, discards: run.discards_left, scored: cb.scored, target: cb.target, blind: cb.key.clone(), disabled: cb.disabled, ..Default::default() }.dealt()
    } else {
        // `advise.rs` `blind_from_start`, `fresh_deck_of`
        let bl = run.blinds.iter().find(|b| b.state == "Select")?;
        let mut deck = run.full_deck();
        for c in &mut deck {
            c.face_down = false;
            c.debuff = false;
        }
        deck.sort_by_key(|c| c.order_key());
        sim::RoundStart { deck, hand_size: run.hand_size, hands: run.round_hands, discards: run.round_discards, target: bl.target, fresh: true, blind: bl.key.clone(), juggle: run.round_start_tags(), ..Default::default() }
    };
    Some((b, start))
}

/// Round `i` of `sim::round_results` (the same deal) with every move Best play's own: the quick pass
/// at `sims` rounds a decision, as the bot runs it, on the run as the round leaves it. `Err`: a
/// board this can't carry from hand to hand (a joker's numbers move in the round, or the save
/// holds a consumable or a boss rule the run here isn't given).
fn best_play_round(run: &save::RunState, start: &sim::RoundStart, i: usize, seed: u64, sims: usize) -> Result<bool, String> {
    let data = GameData::bundled();
    // `sim::round_results`' own stream (`sim::rng` draws once first, which deals another round)
    let mut rng = balatro_advisor::engine::Rng::new(seed.wrapping_add(i as u64 * 7919));
    let (mut b, start) = Board::from_run(run, data).at_blind_set(start);
    if !run.consumables.is_empty() || start.hidden.is_some() || ["bl_hook", "bl_serpent", "bl_house", "bl_mark", "bl_wheel", "bl_fish", "bl_final_acorn", "bl_final_leaf", "bl_final_heart", "bl_final_bell"].contains(&start.blind.as_str()) {
        return Err("consumables or a boss not carried".into());
    }
    let mut r = run.clone();
    let (mut hand, mut deck, size) = (start.hand.clone(), start.deck.clone(), start.hand_size.max(1) as usize);
    sim::shuffle(&mut deck, &mut rng);
    r.screen = save::Screen::SelectingHand;
    r.round_hand_size_delta = start.hand_size - r.hand_size;
    if r.current_blind.is_none() || !run.screen.in_blind() {
        let bl = r.blinds.iter_mut().find(|b| b.state == "Select").ok_or("no blind")?;
        bl.state = "Current".into();
        r.current_blind = Some(save::CurrentBlind { key: bl.key.clone(), name: bl.name.clone(), target: start.target, scored: 0.0, disabled: b.blind.disabled, hands_seen: vec![], only_hand: None });
        r.discard_pile.clear();
        r.discards_used = 0;
        for h in r.hand_levels.values_mut() {
            h.played_this_round = 0;
        }
    }
    let (mut hands, mut discards, mut total) = (start.hands, start.discards, start.scored);
    while hands > 0 {
        while hand.len() < size {
            match deck.pop() {
                Some(c) => hand.push(c),
                None => break,
            }
        }
        if hand.is_empty() {
            break;
        }
        // the pile given sorted: nothing of the order this round is dealt in reaches the advice
        let mut pile = deck.clone();
        pile.sort_by_key(|c| c.order_key());
        (r.hand, r.draw_pile, r.hands_left, r.discards_left) = (hand.clone(), pile, hands, discards);
        r.current_blind.as_mut().unwrap().scored = total;
        let from = Board::from_run(&r, data);
        if from.jokers != b.jokers {
            return Err("a joker's numbers move in the round".into());
        }
        (b.hands_left, b.discards_left, b.deck_remaining) = (hands, discards, deck.len() as i64);
        let a = advise::analyze(&r, data, None, &advise::Options { quick: true, sims, ..Default::default() });
        let m = a.best_play.ok_or("no best play")?;
        let idx = m.indices.clone();
        let picked: Vec<_> = idx.iter().map(|&k| hand[k]).collect();
        if std::env::var("BAV_TRACE").is_ok() {
            // the board built from the run as it stands scores the move too (a board carried wrongly shows)
            let kept: Vec<_> = (0..hand.len()).filter(|k| !idx.contains(k)).map(|k| hand[k]).collect();
            let fresh = if m.action == "discard" { 0.0 } else { balatro_advisor::engine::score::score_pressed(&from, &picked, &kept, &mut sim::rng(1), false).score };
            let l = |v: &[balatro_advisor::model::Card]| v.iter().map(|c| c.label()).collect::<Vec<_>>().join(" ");
            println!("  round {i}: {total:.0} of {:.0}, {hands} hands {discards} discards, {} {} | held {} (scores {fresh:.0})", start.target, m.action, l(&picked), l(&kept));
        }
        hand = (0..hand.len()).filter(|k| !idx.contains(k)).map(|k| hand[k]).collect();
        if m.action == "discard" {
            b.discard(&picked);
            r.discards_used += 1;
            discards -= 1;
        } else {
            let o = balatro_advisor::engine::score::score_pressed(&b, &picked, &hand, &mut rng, false);
            total += o.score;
            hands -= 1;
            if total >= start.target {
                return Ok(true);
            }
            let _ = b.after_hand(&o);
            let cb = r.current_blind.as_mut().unwrap();
            if !cb.hands_seen.iter().any(|h| h == o.hand.name()) {
                cb.hands_seen.push(o.hand.name().into());
            }
            cb.only_hand.get_or_insert_with(|| o.hand.name().into());
            // (the levels and the hands' counts as the engine leaves them: The Arm, Space Joker)
            for (name, h) in r.hand_levels.iter_mut() {
                if let Some(t) = balatro_advisor::engine::hand::HandType::from_name(name) {
                    let l = &b.levels[t as usize];
                    (h.level, h.chips, h.mult, h.played, h.played_this_round) = (l.level, l.chips, l.mult, l.played, l.played_this_round);
                }
            }
            (r.dollars, r.hands_played) = (b.dollars, b.hands_played);
        }
        r.discard_pile.extend(picked);
    }
    Ok(false)
}

/// Best play's own win rate against the simulated player's and the oracle's on the same deals (each
/// draws from the pile in the same order; the figures of 2026-12-22 had Best play on deals of its own), on
/// the states `best_play_round` can carry: `BAV_BLINDS`, `BAV_OUT` as `blind_odds`; the deals from
/// `BAV_SEED` (default 1000003: not the analysis' own 42, whose simulated rounds would share them);
/// `BAV_ON` rounds (default 40), `BAV_R` the oracle's futures, `BAV_SIMS` Best play's (default 100,
/// the bot's); `BAV_TRACE` set prints every move of
/// Best play's (the simulated player's aren't printed)
#[test]
#[ignore]
fn blind_odds_best_play() {
    let (n, r, seed, sims) = (setting("BAV_ON", 40), setting("BAV_R", 24), setting("BAV_SEED", 1_000_003) as u64, setting("BAV_SIMS", 100));
    let list = std::fs::read_to_string(std::env::var("BAV_BLINDS").expect("BAV_BLINDS: a file of .jkr paths")).unwrap();
    let path = std::env::var("BAV_OUT").expect("BAV_OUT: the output file");
    let _run = stamp::start("blind_odds_best_play", Some(std::path::Path::new(&path)));
    let done = std::fs::read_to_string(&path).unwrap_or_default();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap();
    for f in list.lines().filter(|f| !f.is_empty()) {
        if done.lines().any(|l| l.split('\t').next() == Some(f)) {
            continue;
        }
        let Ok(run) = save::load(std::path::Path::new(f), GameData::bundled()) else { continue };
        let Some((b, start)) = start_of(&run, seed) else { continue };
        let t = std::time::Instant::now();
        let bp: Result<Vec<bool>, String> = (0..n).map(|i| best_play_round(&run, &start, i, seed, sims)).collect();
        match bp {
            Err(e) => {
                writeln!(out, "{f}\t{}\tskipped: {e}", start.blind).unwrap();
                println!("{f}: skipped, {e}");
            }
            Ok(bp) => {
                let took = t.elapsed().as_secs_f64();
                let (a, o) = (play(&b, &start, n, seed, 0), play(&b, &start, n, seed, r));
                let w = |v: &[bool]| v.iter().map(|w| if *w { '1' } else { '0' }).collect::<String>();
                let c = |v: &[bool]| v.iter().filter(|w| **w).count();
                writeln!(out, "{f}\t{}\t{n}\t{}\t{}\t{}\t{took:.1}", start.blind, w(&a), w(&o), w(&bp)).unwrap();
                println!("{f} ({}): of {n} player {} oracle {} Best play {} ({took:.1} s)", start.blind, c(&a), c(&o), c(&bp));
            }
        }
    }
}

fn setting(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

#[test]
#[ignore]
fn blind_odds() {
    let (n, on, r, seed) = (setting("BAV_N", 2000), setting("BAV_ON", 200), setting("BAV_R", 24), setting("BAV_SEED", 42) as u64);
    let list = std::fs::read_to_string(std::env::var("BAV_BLINDS").expect("BAV_BLINDS: a file of .jkr paths")).unwrap();
    let path = std::env::var("BAV_OUT").expect("BAV_OUT: the output file");
    let _run = stamp::start("blind_odds", Some(std::path::Path::new(&path)));
    let done = std::fs::read_to_string(&path).unwrap_or_default();
    let mut out = std::fs::OpenOptions::new().create(true).append(true).open(&path).unwrap();
    for f in list.lines().filter(|f| !f.is_empty()) {
        if done.lines().any(|l| l.split('\t').next() == Some(f)) {
            continue;
        }
        let run = match save::load(std::path::Path::new(f), GameData::bundled()) {
            Ok(r) => r,
            Err(e) => {
                println!("{f}: not read ({e:?})");
                continue;
            }
        };
        let Some((b, start)) = start_of(&run, seed) else {
            println!("{f}: no blind on offer or in play");
            continue;
        };
        let t = std::time::Instant::now();
        let a = play(&b, &start, n, seed, 0);
        let ta = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        let o = play(&b, &start, on, seed, r);
        let to = t.elapsed().as_secs_f64();
        let wins = |v: &[bool]| v.iter().filter(|w| **w).count();
        let first = &a[..a.len().min(100)];
        // the player's wins on the oracle's own rounds too, so the two compare paired
        let same = &a[..on.min(a.len())];
        writeln!(out, "{f}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{ta:.1}\t{to:.1}", start.blind, start.target, run.consumables.len(), first.len(), wins(first), n, wins(&a), wins(same), format_args!("{on}\t{}", wins(&o))).unwrap();
        println!("{f}: player {:.3} ({n}), first 100 {:.2}; oracle {}/{on} against {} ({ta:.1} s, {to:.1} s)", wins(&a) as f64 / n.max(1) as f64, wins(first) as f64 / first.len().max(1) as f64, wins(&o), wins(same));
    }
}

/// Whether the quick pass's answer in a blind moves with the draw pile's own order, which you can't
/// see: each state of `BAV_BLINDS` analysed with the pile as saved, reversed and shuffled
#[test]
#[ignore]
fn pile_order_moves_nothing() {
    let list = std::fs::read_to_string(std::env::var("BAV_BLINDS").expect("BAV_BLINDS: a file of .jkr paths")).unwrap();
    let mut moved = vec![];
    for f in list.lines().filter(|f| !f.is_empty()) {
        let Ok(run) = save::load(std::path::Path::new(f), GameData::bundled()) else { continue };
        let seen = |r: &save::RunState| {
            let a = advise::analyze(r, GameData::bundled(), None, &advise::Options { quick: true, sims: 100, ..Default::default() });
            a.best_play.map(|m| (m.action, m.indices, m.p_win, m.score))
        };
        let mut back = run.clone();
        back.draw_pile.reverse();
        let mut mixed = run.clone();
        sim::shuffle(&mut mixed.draw_pile, &mut sim::rng(7));
        let (a, b, c) = (seen(&run), seen(&back), seen(&mixed));
        println!("{f}: {} {a:?}", if a == b && a == c { "same" } else { "MOVED" });
        if a != b || a != c {
            println!("    reversed {b:?}\n    shuffled {c:?}");
            moved.push(f.to_string());
        }
    }
    assert!(moved.is_empty(), "the advice read the draw pile's order: {moved:?}");
}
