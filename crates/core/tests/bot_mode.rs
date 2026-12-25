//! What the bot acts on is the same with `advise::Options::bot` as without it (tools/botrun.py
//! passes `analyze --bot`): both analyses of each state, compared on all but the parts that
//! mode leaves out, and what each took.

#[path = "common/filter.rs"]
mod filter;
#[path = "common/stamp.rs"]
mod stamp;

use balatro_advisor::{advise, data::GameData, save::RunState};
use serde_json::Value;

/// An analysis less what `Options::bot` leaves out on its screen, and its times: everything
/// else must match, read by the bot or not
fn kept(a: &advise::Analysis, run: &RunState) -> Value {
    let mut v = serde_json::to_value(a).unwrap();
    let o = v.as_object_mut().unwrap();
    for k in ["elapsed_ms", "work", "steps_ms", "save_age_secs", "live", "heuristics", "outlook"] {
        o.remove(k);
    }
    for c in o["pool"].as_array_mut().unwrap() {
        c.as_object_mut().unwrap().remove("growth");
    }
    let (pack, shop) = (!run.open_pack.is_empty() || run.screen.in_pack(), a.screen == "Shop");
    let rows = o["options"].as_array_mut().unwrap();
    rows.retain(|r| {
        let (kind, label) = (r["kind"].as_str().unwrap(), r["label"].as_str().unwrap());
        if pack { kind == "skip" || kind == "hold" || label.starts_with("pick ") || label.ends_with("(you have it)") } else { shop }
    });
    if rows.is_empty() {
        o.remove("shop_tie");
    }
    // a blind that can't be skipped: the blinds' chances and the joker order alone
    let on_deck = a.blinds.iter().find(|b| b.state == "Select");
    if a.screen == "BlindSelect" && !pack && on_deck.is_none_or(|b| b.skip.is_none()) {
        o.retain(|k, _| ["order", "rounds", "blinds"].contains(&k.as_str()));
        for b in o["blinds"].as_array_mut().unwrap() {
            b.as_object_mut().unwrap().remove("reroll");
        }
    }
    v
}

/// The states: every fixture (`BAV_ONLY`, `BAV_HOLDS`), or with `BAV_BOT_STATES=<file>` the saved
/// games it lists, one path a line (the bot's kept moments, `bot/shops/<run>/*.jkr`)
fn states() -> Vec<(String, RunState)> {
    if let Some(list) = std::env::var_os("BAV_BOT_STATES") {
        let text = std::fs::read_to_string(&list).unwrap();
        return text
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| {
                let p = std::path::Path::new(l.trim());
                let name = format!("{}/{}", p.parent().unwrap().file_name().unwrap().to_string_lossy(), p.file_stem().unwrap().to_string_lossy());
                (name, balatro_advisor::save::load(p, GameData::bundled()).unwrap())
            })
            .collect();
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private");
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    let all: Vec<(String, Value)> = files.iter().map(|f| (f.file_stem().unwrap().to_string_lossy().to_string(), serde_json::from_str::<Value>(&std::fs::read_to_string(f).unwrap()).unwrap()["state"].clone())).collect();
    filter::keep(all, |(name, _)| name.clone(), |(_, s)| Some(s.clone())).into_iter().map(|(n, s)| (n, serde_json::from_value(s).unwrap())).collect()
}

/// Run: `BAV_BOT_OUT=<dir> cargo test --release --test bot_mode -- --ignored --nocapture`, at the bot's
/// simulations and seed (`BAV_BOT_STATES` or the fixtures: `states`). Writes `bot_mode.tsv` (state,
/// screen, ms without the mode, ms with it, `same` or what differs) and fails if any differs; killed
/// midway, the same command carries on
#[test]
#[ignore]
fn the_bot_reads_the_same_with_its_mode() {
    let out = std::path::PathBuf::from(std::env::var_os("BAV_BOT_OUT").expect("set BAV_BOT_OUT"));
    std::fs::create_dir_all(&out).unwrap();
    let stamped = stamp::start("bot_mode", Some(&out));
    let mut part = stamp::Partial::open(&out, "bot_mode", &stamped);
    let (mut lines, mut differ) = (vec![], 0);
    for (i, (name, run)) in states().iter().enumerate() {
        let line = if let Some([line]) = part.get(name) {
            line.clone()
        } else {
            let analyze = |bot: bool| {
                let t = std::time::Instant::now();
                let a = advise::analyze(run, GameData::bundled(), None, &advise::Options { sims: 100, quick: run.screen.in_blind(), bot, ..Default::default() });
                (kept(&a, run), t.elapsed().as_millis(), a.blinds.iter().any(|b| b.skip.is_some()))
            };
            // (each first in turn, so neither always meets the warmer machine)
            let (full, bot) = if i % 2 == 0 { let f = analyze(false); (f, analyze(true)) } else { let b = analyze(true); (analyze(false), b) };
            stamped.item(name, std::time::Duration::from_millis((full.1 + bot.1) as u64));
            let (f, b) = (full.0.as_object().unwrap(), bot.0.as_object().unwrap());
            let off: Vec<&String> = f.keys().chain(b.keys().filter(|k| !f.contains_key(*k))).filter(|k| f.get(*k) != b.get(*k)).collect();
            let screen = if format!("{:?}", run.screen) == "BlindSelect" { if full.2 { "BlindSelect skip" } else { "BlindSelect no skip" }.to_string() } else { format!("{:?}", run.screen) };
            let line = format!("{name}\t{screen}\t{}\t{}\t{}", full.1, bot.1, if off.is_empty() { "same".to_string() } else { format!("{off:?}") });
            part.put(name, &[&line]);
            line
        };
        println!("{line}");
        differ += !line.ends_with("\tsame") as usize;
        lines.push(line);
    }
    std::fs::write(out.join("bot_mode.tsv"), lines.join("\n") + "\n").unwrap();
    part.finish();
    assert_eq!(differ, 0, "states where something the bot reads differs");
}
