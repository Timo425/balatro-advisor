//! Best play's pick on the owner's saved states, for the history check (D12, `history.rs`
//! judges the picks a change moved). Uses only long-stable API, so it can be copied into a
//! `git worktree` of an older base commit (with `common/stamp.rs`, `common/source_hash.rs` and
//! `common/filter.rs`) and run there:
//! `BAV_PICKS=/tmp/before cargo test --release --test history_picks -- --ignored history_picks
//! --nocapture` (without it, a filter's "n of 350 kept" line doesn't show).
//! A fixed-size sample of the states the live page saved (`~/.local/share/balatro-advisor/
//! history/<seed>/*.jkr`, never in the repo; `BAV_HISTORY` for another folder), whatever the
//! history's size: `BAV_SAMPLE` states (default 350, over a third of them in a blind; 0: all,
//! today's too), the quick pass as the live page shows first on those in a blind, 1-60 s a
//! state by the Ante, about 15 minutes a run (136 in a blind in 13 min on 2026-10-17);
//! `BAV_ONLY=a,b` for the sampled states whose path contains any of these, `BAV_HOLDS` for those
//! holding what a change can reach (`common/filter.rs`: a face-down card, a boss, a joker...),
//! each a part of the full run's states with the same picks; `BAV_SEED` for another seed
//! than the analysis' default (what noise alone moves: a placebo for a check's moved picks);
//! `BAV_DEADLINE=<s>` for the quick pass answering by then (the live page's time limit:
//! `progress::Progress::with_deadline`; this needs the code of 2026-11-23 on), each state's time
//! and whether it answered at the limit in `$BAV_PICKS/times.tsv`. A pick moved at a limit is
//! partly the machine's load (how many rounds fit by then): say the load with the result (D22); such
//! picks are judged against waiting as `BAV_PICKS_BEFORE` (`history.rs`: the judge names both
//! picks, at seeds of its own, not the picks' `BAV_SEED`). Killed midway, the same command run again carries on
//! where it stopped (`stamp::Partial`).

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use balatro_advisor::{advise, calibration, data::GameData, save};

#[path = "common/stamp.rs"]
pub mod stamp;
#[path = "common/filter.rs"]
pub mod filter;

pub fn states() -> Vec<PathBuf> {
    sample(std::env::var("BAV_SAMPLE").ok().and_then(|s| s.parse().ok()).unwrap_or(350))
}

/// `size` of the saved states, chosen by name (0: all, today's too), then those `BAV_ONLY` and
/// `BAV_HOLDS` keep (`filter::keep`, after the sample, so a filtered run's states are among the
/// full run's); `BAV_HISTORY` as for `states`
pub fn sample(size: usize) -> Vec<PathBuf> {
    let dir = std::env::var_os("BAV_HISTORY").map(PathBuf::from).or_else(|| calibration::default_dir().map(|d| d.join("history")));
    let Some(dir) = dir else { return vec![] };
    let mut out = vec![];
    for run in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        for f in std::fs::read_dir(run.path()).into_iter().flatten().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|x| x == "jkr") {
                out.push(p);
            }
        }
    }
    if size > 0 {
        // the `size` states lowest by the hash of their name (FNV-1a) among those saved before
        // today (UTC, by the time the live page names them with, crates/cli/src/ui.rs
        // `keep_history`; a name without one counts as old): the cost stays the same however
        // much is played, and the before and after runs of a check on the same day pick the
        // same states, since states saved in between aren't candidates yet (a fixed hash
        // threshold would keep a fixed share, growing with the history; the lowest hashes of
        // all states would let a new state push one out between the runs)
        const DAY_MS: u128 = 86_400_000;
        let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()) / DAY_MS * DAY_MS;
        let saved = |p: &Path| p.file_name().and_then(|n| n.to_string_lossy().split('-').next()?.parse::<u128>().ok());
        let fnv = |s: &str| s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        out.retain(|p| saved(p).is_none_or(|ms| ms < today));
        out.sort_by_cached_key(|p| (fnv(&name(p)), name(p)));
        out.truncate(size);
    }
    out.sort();
    filter::keep(out, |p| p.to_string_lossy().to_string(), |p| save::load(p, GameData::bundled()).ok().and_then(|r| serde_json::to_value(r).ok()))
}

pub fn name(p: &Path) -> String {
    let run = p.parent().and_then(|d| d.file_name()).map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    format!("{run}/{}", p.file_name().unwrap().to_string_lossy())
}

/// A pick by positions in your hand, sorted: the same move whatever order its cards are played
/// in ("action p,q,r [first steps]")
pub fn by_positions(bp: &advise::PlayAdvice) -> String {
    let mut ix = bp.indices.clone();
    ix.sort();
    format!("{} {} [{}]", bp.action, ix.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","), first_steps(bp))
}

/// The steps a pick takes before its move, as `advise::first_steps` names them (a joker sold,
/// then a consumable used), read through the pick's JSON so this file still builds on a base
/// older than `sell_first` (2026-11-30)
fn first_steps(bp: &advise::PlayAdvice) -> String {
    let json = serde_json::to_value(bp).unwrap_or_default();
    match (json["sell_first"].as_str(), bp.use_first.as_deref()) {
        (Some(s), Some(u)) => format!("sell {s}, {u}"),
        (Some(s), None) => format!("sell {s}"),
        (None, u) => u.unwrap_or_default().to_string(),
    }
}

/// The cards the consumable a pick uses first goes on, by their places in your hand ("1,4";
/// "4>1" where their order matters: the first becomes a copy of the second), and " +n" where the
/// move plays or discards n cards it added, which have no place yet (Cryptid's copies): what the
/// judge plays that use on (`advise::Options::judge`). None for a pick that uses none on cards.
/// Read through the pick's JSON, as `first_steps`
pub fn use_places(bp: &advise::PlayAdvice) -> Option<String> {
    let json = serde_json::to_value(bp).unwrap_or_default();
    let t = &json["use_targets"];
    let mut places: Vec<u64> = t["places"].as_array()?.iter().filter_map(|x| x.as_u64()).collect();
    let ordered = t["ordered"].as_bool() == Some(true);
    if !ordered {
        places.sort();
    }
    let on = places.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(if ordered { ">" } else { "," });
    let added = bp.cards.len().saturating_sub(bp.indices.len());
    Some(if added > 0 { format!("{on} +{added}") } else { on })
}

/// Writes Best play's pick on every saved state in a blind to `$BAV_PICKS/picks.tsv`: the
/// state, the pick by positions, the pick as shown, and for one that uses a consumable on cards
/// first, the cards it goes on (`use_places`; files older than 2026-12-24 have none) (a state that won't load or has no pick
/// gets a row saying so, so a change that loses picks shows). An earlier run's file is moved
/// aside first (`picks.previous.tsv`).
#[test]
#[ignore]
fn history_picks() {
    let Some(out) = std::env::var_os("BAV_PICKS") else { panic!("set BAV_PICKS") };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let _run = stamp::start("history_picks", Some(&out));
    stamp::set_aside(&out, "picks.tsv");
    let t0 = std::time::Instant::now();
    let deadline: Option<f64> = std::env::var("BAV_DEADLINE").ok().and_then(|s| s.parse().ok()).filter(|d: &f64| *d > 0.0);
    let mut times = String::new();
    let mut lines = String::new();
    let mut n = 0;
    // each state's row and time kept as it's made: the same command run again carries on (stamp::Partial)
    let mut part = stamp::Partial::open(&out, "history_picks", &_run);
    for p in states() {
        let item = name(&p);
        if let Some([line, time]) = part.get(&item) {
            n += usize::from(!time.is_empty());
            (lines, times) = (lines + line, times + time);
            continue;
        }
        let (line, time) = match save::load(&p, GameData::bundled()) {
            Err(e) => (format!("{item}\tload error\t{e}\n"), String::new()),
            Ok(run) if !run.screen.in_blind() || run.hand.is_empty() => (String::new(), String::new()),
            Ok(run) => {
                let t = std::time::Instant::now();
                let progress = deadline.map(|d| balatro_advisor::progress::Progress::with_deadline(Some(std::time::Duration::from_secs_f64(d))));
                let a = advise::analyze(&run, GameData::bundled(), None, &advise::Options { quick: true, seed: std::env::var("BAV_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(advise::Options::default().seed), progress, ..Default::default() });
                eprintln!("{item} {:.1?}", t.elapsed());
                n += 1;
                let line = match a.best_play {
                    Some(bp) => format!("{item}\t{}\t{} {} [{}]{}\n", by_positions(&bp), bp.action, bp.cards.join(" "), first_steps(&bp), use_places(&bp).map_or(String::new(), |on| format!("\t{on}"))),
                    None => format!("{item}\tnone\tno Best play\n"),
                };
                (line, format!("{item}\t{}\t{}\n", t.elapsed().as_millis(), a.time_limit.as_ref().map_or(String::new(), |l| l.note.clone())))
            }
        };
        part.put(&item, &[&line, &time]);
        (lines, times) = (lines + &line, times + &time);
    }
    std::fs::write(out.join("picks.tsv"), lines).unwrap();
    std::fs::write(out.join("times.tsv"), times).unwrap();
    part.finish();
    println!("{n} states ({:.0?})", t0.elapsed());
}
