//! Real game states the advice once got wrong, with what it must say now. They live in
//! tests/fixtures/private/ (git-ignored: real runs aren't committed); each file is
//! {"note", "state": `balatro-advisor state --json`, "expect": {...}}. Skipped when empty.
//! A fixture whose full expectation waits on a known gap keeps it in "pending_expect" (with
//! "pending_gap", the gap in docs/design.md): the test fails once all of it holds, so the fix
//! that closes the gap moves it back into "expect".

#[path = "common/stamp.rs"]
mod stamp;
#[path = "common/first.rs"]
mod first;
#[path = "common/filter.rs"]
mod filter;

use balatro_advisor::{advise, data::GameData, save::RunState};
use serde_json::Value;

/// The fixtures a check runs on, sorted by name: (file, name, the fixture) for each that
/// `BAV_ONLY` (by name) and `BAV_HOLDS` (by its state) keep (`filter::keep`); none without the
/// fixtures' folder
fn fixtures() -> Vec<(std::path::PathBuf, String, Value)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private");
    let Ok(entries) = std::fs::read_dir(&dir) else { return vec![] };
    let mut files: Vec<_> = entries.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    files.sort();
    let all = files
        .into_iter()
        .map(|f| {
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
            (f.clone(), f.file_stem().unwrap().to_string_lossy().to_string(), v)
        })
        .collect();
    filter::keep(all, |(_, name, _)| name.clone(), |(_, _, v)| Some(v["state"].clone()))
}

#[test]
fn replayed_states_give_the_expected_advice() {
    // the fixtures `BAV_ONLY` and `BAV_HOLDS` keep (`fixtures`), so a cloud session runs them in
    // parts that a VM replaced midway doesn't lose together (CLAUDE.md, "Cloud sessions")
    let files = fixtures();
    // `BAV_SNAPSHOT_DIR`: each fixture's analysis written there as `snapshot` writes it (its
    // options, with a shop's first ranking caught, as `snapshot` does with `BAV_SNAPSHOT_FIRST`),
    // so the "after" side of step 4's snapshot diff is this run's (D12, amended 2026-11-29),
    // parts by `BAV_ONLY` or `BAV_HOLDS` writing theirs into the same folder (`tools/checks.py`
    // counts them as its runs); logged with each fixture's time, for `tools/checks.py --times`
    let out = std::env::var_os("BAV_SNAPSHOT_DIR").map(std::path::PathBuf::from);
    if let Some(o) = &out {
        for k in ["BAV_SEED", "BAV_SNAPSHOT_DEADLINE"] {
            assert!(std::env::var_os(k).is_none(), "{k} is set: the replay test writes each fixture's snapshot at seed 42 with no deadline; run `snapshot` for that");
        }
        std::fs::create_dir_all(o).unwrap();
    }
    let stamped = stamp::start("replay_fixtures", out.as_deref());
    let data = GameData::bundled();
    let opts = advise::Options { sims: 300, seed: 42, ..Default::default() };
    let mut failures = vec![];
    for (f, name, v) in &files {
        let name = name.clone();
        let run: RunState = serde_json::from_value(v["state"].clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        // (with a shop's first ranking asked for: each option in it must have the numbers the
        // finished analysis gives it, `advise::FirstSink`)
        let started = std::time::Instant::now();
        let (with_first, caught) = first::catching(&opts, started);
        let analysis = advise::analyze(&run, data, None, &with_first);
        stamped.item(&name, started.elapsed());
        if let Some((_, early)) = caught.lock().unwrap().as_ref() {
            failures.extend(first::differences(early, &analysis).into_iter().map(|d| format!("{name}: first ranking: {d}")));
        }
        let a = serde_json::to_value(analysis).unwrap();
        if let Some(o) = &out {
            std::fs::write(o.join(f.file_name().unwrap()), snapshot_text(a.clone())).unwrap();
        }
        // no text names a Stone card by the rank and suit the game hides (gap 24): it's "Stone",
        // never "2♦ [stone]" (that nothing is worked out from them either is the unit test's:
        // advise.rs `the_advice_doesnt_read_a_stone_cards_front`)
        if a.to_string().contains("[stone]") {
            failures.push(format!("{name}: a Stone card named by its hidden front"));
        }
        // every target the advice names (a tarot's, a Best play "use X first"'s) is a place in
        // your hand labelled as the hand shows that card (`hand_labels`: debuffs marked, face-down
        // ones by place), one place a card, as a bot would select it. (Which deck card was valued
        // there is the unit test's: advise.rs `a_held_tarot_names_the_cards_it_was_valued_on_…`.)
        let names = balatro_advisor::model::hand_labels(&run.hand);
        let mut check_targets = |what: String, t: &Value| {
            let (places, cards) = (t["places"].as_array().unwrap(), t["cards"].as_array().unwrap());
            let at: Vec<Option<&String>> = places.iter().map(|p| names.get(p.as_u64().unwrap() as usize)).collect();
            if places.len() != cards.len() || at.iter().zip(cards).any(|(n, c)| n.is_none_or(|n| c.as_str() != Some(n.as_str()))) {
                failures.push(format!("{name}: {what}'s targets {t} aren't the hand's cards at those places ({names:?})"));
            }
        };
        for t in a["tarots"].as_array().into_iter().flatten().filter(|t| !t["targets"].is_null()) {
            check_targets(t["name"].as_str().unwrap_or("?").to_string(), &t["targets"]);
        }
        for o in std::iter::once(&a["best_play"]).chain(a["best_play"]["alternatives"].as_array().into_iter().flatten()).filter(|o| !o["use_targets"].is_null()) {
            check_targets(format!("use {}", o["use_first"]), &o["use_targets"]);
        }
        // the card Cerulean Bell keeps selected is in every move Best play lists, by its place
        // (`RunState::forced_cards`): the game takes it whatever else is picked. A consumable used
        // first goes on it too; The Hanged Man then takes it from your hand, and Death's copy of it
        // is kept as well (common_events.lua `copy_card`)
        for i in run.forced_cards().into_iter().map(|i| i as u64) {
            for o in std::iter::once(&a["best_play"]).chain(a["best_play"]["alternatives"].as_array().into_iter().flatten()) {
                let places = |v: &serde_json::Value| v.as_array().map(|v| v.iter().filter_map(|x| x.as_u64()).collect::<Vec<u64>>());
                let (moved, on, used) = (places(&o["indices"]).unwrap_or_default(), places(&o["use_targets"]["places"]), o["use_first"].as_str().unwrap_or(""));
                if on.as_ref().is_some_and(|on| !on.contains(&i)) {
                    failures.push(format!("{name}: {used} goes on {on:?}, without the card the boss keeps selected (place {i})"));
                }
                let mut kept = if used == "The Hanged Man" && on.is_some() { vec![] } else { vec![i] };
                kept.extend(on.filter(|on| used == "Death" && on.get(1) == Some(&i)).map(|on| on[0]));
                if kept.iter().any(|k| !moved.contains(k)) {
                    failures.push(format!("{name}: {used} {} {} leaves out a card the boss keeps selected (places {kept:?})", o["action"], o["cards"]));
                }
            }
        }
        // Best play's jokers for its play (`jokers`) are your jokers at the places it gives
        // (`joker_indices`, your row as it sits for the play: without the joker its move sells
        // first, `sell_index`; a consumable used first adds or removes no joker in a blind,
        // `sim::Use`), each place once
        {
            let (names, places) = (&a["best_play"]["jokers"], &a["best_play"]["joker_indices"]);
            let sold = a["best_play"]["sell_index"].as_u64().map(|i| i as usize);
            let row: Vec<&Value> = a["jokers"].as_array().map_or(vec![], |v| v.iter().enumerate().filter(|(i, _)| Some(*i) != sold).map(|(_, j)| &j["name"]).collect());
            let (names, places) = (names.as_array().cloned().unwrap_or_default(), places.as_array().cloned().unwrap_or_default());
            let mut at: Vec<usize> = places.iter().filter_map(|p| p.as_u64().map(|p| p as usize)).collect();
            at.sort_unstable();
            let each_once = places.is_empty() || (at.len() == places.len() && at.iter().enumerate().all(|(k, &p)| k == p) && at.len() == row.len());
            if names.len() != places.len() || !each_once || names.iter().zip(&places).any(|(n, p)| p.as_u64().and_then(|p| row.get(p as usize)).is_none_or(|r| *r != n)) {
                failures.push(format!("{name}: Best play's jokers {names:?} aren't your row's at {places:?} (sold {sold:?})"));
            }
        }
        // Every shop/pack option that names a sale (`sell_index` / `sell_key`) must agree on a
        // valid, non-eternal joker in `a["jokers"]` (and non-Negative when selling to make room,
        // i.e. `kind != "sell"`), and a tarot option's note (shown on the page) must name it too.
        if let (Some(opts), Some(owned)) = (a["options"].as_array(), a["jokers"].as_array()) {
            for o in opts {
                let si = o.get("sell_index").and_then(|v| v.as_u64()).map(|i| i as usize);
                let sk = o.get("sell_key").and_then(|v| v.as_str());
                if si.is_some() || sk.is_some() {
                    let needs_slot = o["kind"].as_str() != Some("sell");
                    let ok = si.zip(sk).and_then(|(i, k)| {
                        owned.get(i).filter(|j| {
                            j["key"].as_str() == Some(k)
                                && !j["eternal"].as_bool().unwrap_or(false)
                                && (!needs_slot || j["edition"].as_str().is_none_or(|e| !e.eq_ignore_ascii_case("negative")))
                        })
                    });
                    match ok {
                        None => failures.push(format!("{name}: option {:?} has mismatched/ineligible sale sell_index={si:?} sell_key={sk:?}", o["label"])),
                        Some(j) if o["kind"].as_str() == Some("tarot") => {
                            let jname = j["name"].as_str().unwrap_or("");
                            let note = o["note"].as_str().unwrap_or("");
                            if !note.contains(jname) {
                                failures.push(format!("{name}: tarot option {:?} sells {jname} ({sk:?}) but its note doesn't name it: {note:?}", o["label"]));
                            }
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        // Hex and Ankh destroy jokers and pay nothing; Wraith leaves $0 (card.lua
        // `Card:use_consumeable`): the money each option leaves says so
        for o in a["options"].as_array().into_iter().flatten().filter(|o| o["kind"] == "tarot") {
            let want = match o["key"].as_str() {
                Some("c_hex" | "c_ankh") => a["dollars"].as_f64().unwrap_or(0.0) - o["cost"].as_f64().unwrap_or(0.0),
                Some("c_wraith") => 0.0,
                _ => continue,
            };
            if o["money_after"].as_f64() != Some(want) {
                failures.push(format!("{name}: {} leaves ${}, expected ${want}", o["label"], o["money_after"]));
            }
        }
        let bp = &a["best_play"];
        // whether the best move uses card `c`: a label ("9♠"), or "#n", the nth card from the left
        // of your hand as it sits (a face-down card, or one of two alike: by its place, through
        // the move's `indices`)
        let uses = |c: &Value| match c.as_str().and_then(|s| s.strip_prefix('#')) {
            Some(n) => {
                let k = n.parse::<u64>().ok().and_then(|n| n.checked_sub(1)).unwrap_or_else(|| panic!("{name}: {c} is no place (\"#1\" is the leftmost card)"));
                bp["indices"].as_array().is_some_and(|v| v.iter().any(|i| i.as_u64() == Some(k)))
            }
            None => bp["cards"].as_array().is_some_and(|v| v.contains(c)),
        };
        let plays = bp["action"] == "play";
        // the expectations in `exp` that don't hold, each as "key = got, expected want"
        let missed = |exp: &Value| -> Vec<String> {
            let mut out = vec![];
            for (k, want) in exp.as_object().unwrap() {
                let got = match k.as_str() {
                    "best_action" => bp["action"].clone(),
                    "best_hand" => bp["hand"].clone(),
                    "best_use_first" => bp["use_first"].clone(),
                    // how many cards the best move plays or discards
                    "best_size" => Value::from(bp["cards"].as_array().map_or(0, Vec::len)),
                    "top_option" => a["options"][0]["label"].clone(),
                    // the blind on offer's skip-or-play verdict ("play", "skip", "close" or "not
                    // modelled"; null when no blind shows one), or a list of those any of which
                    // holds (["close", "play"]: not skip)
                    "skip_verdict" => a["blinds"].as_array().and_then(|b| b.iter().find(|b| !b["skip"].is_null())).map_or(Value::Null, |b| b["skip"]["verdict"].clone()),
                    // the hand that carries most of your points ("Hands that score your points")
                    "top_hand" => a["hand_mix"][0]["hand"].clone(),
                    // the hand the planets ahead are counted on by Ante 8 (no boss's rule)
                    "run_hand" => a["run_hand"].clone(),
                    // cards the best move must not use (play or discard)
                    "best_not_cards" => Value::Bool(want.as_array().unwrap().iter().all(|c| !uses(c))),
                    // cards the best move must not play (discarding them is fine)
                    "best_not_played" => Value::Bool(want.as_array().unwrap().iter().all(|c| !(plays && uses(c)))),
                    // cards the best move must play
                    "best_played" => Value::Bool(want.as_array().unwrap().iter().all(|c| plays && uses(c))),
                    // ["A", "B"]: the jokers Best play puts in order for its play (`jokers`) have
                    // joker A directly left of joker B (a Blueprint beside what it copies)
                    "best_jokers_beside" => {
                        let j = bp["jokers"].as_array().cloned().unwrap_or_default();
                        Value::Bool(j.windows(2).any(|w| w[0] == want[0] && w[1] == want[1]))
                    }
                    // the options the game lets you pay for now, and those it doesn't (each on offer)
                    "can_pay" | "cannot_pay" => {
                        let opts = a["options"].as_array().unwrap();
                        Value::Bool(want.as_array().unwrap().iter().all(|l| opts.iter().any(|o| &o["label"] == l && o["unaffordable"] == Value::Bool(k == "cannot_pay"))))
                    }
                    // ["A", "B"]: option A ranks above option B
                    "above" => {
                        let pos = |l: &Value| a["options"].as_array().unwrap().iter().position(|o| &o["label"] == l);
                        let (x, y) = (pos(&want[0]), pos(&want[1]));
                        Value::Bool(x.is_some() && (y.is_none() || x < y))
                    }
                    // ["A", "B"]: option A's `rank` (the ranking's value) above option B's, whatever
                    // the bands of ties put first: for an expectation about how options are
                    // valued, which a band's edge moving with the top option mustn't decide
                    "rank_above" => {
                        let rank = |l: &Value| a["options"].as_array().unwrap().iter().find(|o| &o["label"] == l).and_then(|o| o["rank"].as_f64());
                        Value::Bool(rank(&want[0]).zip(rank(&want[1])).is_some_and(|(x, y)| x > y))
                    }
                    // {"Joker": x}: the joker's `score_share` (the typical best hand's drop
                    // without it, a fraction) is below x
                    "share_below" => {
                        let jokers = a["jokers"].as_array().unwrap();
                        Value::Bool(want.as_object().unwrap().iter().all(|(j, x)| jokers.iter().any(|r| r["name"] == j.as_str() && r["score_share"].as_f64().is_some_and(|s| s < x.as_f64().unwrap()))))
                    }
                    // {"j_key": "Joker name"}: the joker on offer (in the shop or an open pack,
                    // else among the shop pool's, else a shop/pack option such as `c_judgement`)
                    // replaces that joker (its pick, not a tie)
                    "sells" => {
                        let owned = a["jokers"].as_array().unwrap();
                        Value::Bool(want.as_object().unwrap().iter().all(|(key, sold)| {
                            let c = a["shop"].as_array().unwrap().iter().chain(a["pool"].as_array().unwrap()).find(|c| c["key"] == key.as_str());
                            let matches = |c: &Value| c["sell_index"].as_u64().is_some_and(|i| owned.get(i as usize).is_some_and(|j| j["name"] == *sold));
                            match c {
                                Some(c) => matches(c),
                                None => a["options"].as_array().unwrap().iter().filter(|o| o["key"] == key.as_str() && o["hold"].is_null()).any(matches),
                            }
                        }))
                    }
                    // {"j_key": "Joker name"}: the joker on offer is never shown replacing that
                    // joker (one whose sale frees no slot)
                    "sells_not" => {
                        let owned = a["jokers"].as_array().unwrap();
                        Value::Bool(want.as_object().unwrap().iter().all(|(key, sold)| {
                            let c = a["shop"].as_array().unwrap().iter().chain(a["pool"].as_array().unwrap()).find(|c| c["key"] == key.as_str());
                            let not_sold = |c: &Value| c["sell_index"].as_u64().is_none_or(|i| owned.get(i as usize).is_none_or(|j| j["name"] != *sold));
                            match c {
                                Some(c) => not_sold(c),
                                None => {
                                    let opts: Vec<_> = a["options"].as_array().unwrap().iter().filter(|o| o["key"] == key.as_str()).collect();
                                    !opts.is_empty() && opts.into_iter().all(not_sold)
                                }
                            }
                        }))
                    }
                    other => panic!("{name}: unknown expectation {other}"),
                };
                let want = if matches!(k.as_str(), "above" | "rank_above" | "best_not_cards" | "best_not_played" | "best_played" | "best_jokers_beside" | "share_below" | "sells" | "sells_not" | "can_pay" | "cannot_pay") { &Value::Bool(true) } else { want };
                let holds = match (k.as_str(), want) {
                    ("skip_verdict", Value::Array(any)) => any.contains(&got),
                    _ => &got == want,
                };
                if !holds {
                    out.push(format!("{k} = {got}, expected {want}"));
                }
            }
            out
        };
        // a pending expectation that can never tell its gap is closed is a mistake, not a skip
        for k in v.as_object().unwrap().keys().filter(|k| k.starts_with("pending")) {
            assert!(k == "pending_expect" || k == "pending_gap", "{name}: unknown key {k}");
        }
        if !v["pending_expect"].is_null() {
            assert!(v["pending_expect"].as_object().is_some_and(|o| !o.is_empty()), "{name}: pending_expect must be a non-empty object");
        }
        // a list of verdicts holds when any does: an empty one never would, and a verdict the
        // advice never gives would never match
        for exp in [&v["expect"], &v["pending_expect"]] {
            if let Some(any) = exp["skip_verdict"].as_array() {
                assert!(!any.is_empty() && any.iter().all(|x| matches!(x.as_str(), Some("play" | "skip" | "close" | "not modelled"))), "{name}: skip_verdict lists play, skip, close or not modelled, at least one");
            }
        }
        let note = v["note"].as_str().unwrap_or("");
        failures.extend(missed(&v["expect"]).into_iter().map(|m| format!("{name}: {m} ({note})")));
        if v["pending_expect"].is_object() && missed(&v["pending_expect"]).is_empty() {
            failures.push(format!("{name}: its pending expectation holds now: move \"pending_expect\" back into \"expect\" and mark {} closed for it ({note})", v["pending_gap"].as_str().unwrap_or("its gap")));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// `BAV_HOLDS`'s terms on a built state (`common/filter.rs`)
#[test]
fn holds_terms() {
    use filter::{Term, parse};
    assert_eq!(parse("face_down, boss,hand:13,j_blackboard,"), vec![Term::FaceDown, Term::Boss, Term::Hand(13), Term::Key("j_blackboard".into())]);
    let s = serde_json::json!({
        "hand": [{"rank": 14, "suit": "Spades", "face_down": true}, {"rank": 2, "suit": "Clubs"}],
        "jokers": [{"key": "j_blackboard", "name": "Blackboard"}],
        "used_jokers": ["j_burglar"],
        "current_blind": {"key": "bl_house"},
        "shop": {"boosters": [{"key": "p_arcana_normal_3"}]},
        "tags": ["tag_double"],
    });
    let holds = |t: &str| parse(t)[0].holds(&s);
    assert!(holds("face_down") && holds("boss") && holds("hand:2") && !holds("hand:3"));
    assert!(holds("j_blackboard") && holds("p_arcana") && holds("tag_double") && holds("bl_house"));
    assert!(!holds("j_burglar"), "the run's history isn't what a state holds");
    let small = serde_json::json!({"hand": [{"rank": 2, "suit": "Clubs"}], "current_blind": {"key": "bl_small"}});
    assert!(!parse("boss")[0].holds(&small) && !parse("face_down")[0].holds(&small));
    let shop = serde_json::json!({"hand": [], "current_blind": null});
    assert!(!parse("boss")[0].holds(&shop));
    assert!(std::panic::catch_unwind(|| parse("facedown")).is_err());
    assert!(std::panic::catch_unwind(|| parse("hand:many")).is_err());
}

/// An analysis as the snapshot holds it: the timing fields dropped, pretty JSON (written by
/// `snapshot` and, with `BAV_SNAPSHOT_DIR` set, by the replay test, so the two compare)
fn snapshot_text(mut a: Value) -> String {
    for k in ["elapsed_ms", "work", "steps_ms", "save_age_secs", "live"] {
        a.as_object_mut().unwrap().remove(k);
    }
    serde_json::to_string_pretty(&a).unwrap()
}

/// `snapshot_text`, the simulated decisions counted (`work`) kept: at a work budget they're the
/// same on any machine and load, and part of what a snapshot at one shows
fn snapshot_text_with_work(a: Value) -> String {
    let work = a.get("work").cloned();
    let mut v: Value = serde_json::from_str(&snapshot_text(a)).unwrap();
    if let Some(w) = work {
        v.as_object_mut().unwrap().insert("work".into(), w);
    }
    serde_json::to_string_pretty(&v).unwrap()
}

/// For refactoring: writes the full analysis of every fixture (timing fields dropped) to
/// `$BAV_SNAPSHOT_DIR`, so the output before and after a change can be compared with
/// `diff -r`. Run: `BAV_SNAPSHOT_DIR=/tmp/before cargo test --release --test replay -- --ignored snapshot`
/// (`BAV_ONLY=a,b` for the fixtures whose name contains any of these, `BAV_HOLDS` for those
/// holding what a change can reach, `common/filter.rs`; `BAV_SEED` for another seed than 42:
/// what noise alone changes; `BAV_SNAPSHOT_FIRST`, `BAV_SNAPSHOT_DEADLINE`, `BAV_SNAPSHOT_BUDGET` below). Killed midway,
/// the same command run again carries on where it stopped (`stamp::Partial`)
#[test]
#[ignore]
fn snapshot() {
    let Some(out) = std::env::var_os("BAV_SNAPSHOT_DIR") else { panic!("set BAV_SNAPSHOT_DIR") };
    let out = std::path::PathBuf::from(out);
    std::fs::create_dir_all(&out).unwrap();
    let stamped = stamp::start("snapshot", Some(&out));
    let seed: u64 = std::env::var("BAV_SEED").ok().and_then(|s| s.trim().parse().ok()).unwrap_or(42);
    // the fixtures written so far kept by name: the same command run again carries on (stamp::Partial)
    let mut part = stamp::Partial::open(&out, "snapshot", &stamped);
    for (f, name, v) in &fixtures() {
        if part.get(name).is_some() && out.join(f.file_name().unwrap()).exists() {
            continue;
        }
        let started = std::time::Instant::now();
        let run: RunState = serde_json::from_value(v["state"].clone()).unwrap();
        // `BAV_SNAPSHOT_FIRST=1`: with a shop's first ranking asked for (discarded), so the
        // snapshot shows the finished analysis is the same either way (`advise::FirstSink`)
        let opts = advise::Options { sims: 300, seed, ..Default::default() };
        let opts = if std::env::var_os("BAV_SNAPSHOT_FIRST").is_some() { first::catching(&opts, std::time::Instant::now()).0 } else { opts };
        // `BAV_SNAPSHOT_DEADLINE=<s>`: with a deadline the analysis doesn't reach (an hour, say),
        // so the snapshot shows that one not reached changes nothing (D22: the races sample in
        // pieces they could stop between, a first ranking is held)
        let deadline: Option<f64> = std::env::var("BAV_SNAPSHOT_DEADLINE").ok().and_then(|s| s.trim().parse().ok());
        // `BAV_SNAPSHOT_BUDGET=<n>`: the same with a work budget (`progress::Progress::with_budget`)
        let budget: Option<u64> = std::env::var("BAV_SNAPSHOT_BUDGET").ok().and_then(|s| s.trim().parse().ok());
        let progress = match (deadline, budget) {
            (Some(d), _) => Some(balatro_advisor::progress::Progress::with_deadline(Some(std::time::Duration::from_secs_f64(d)))),
            (None, b) => b.map(|b| balatro_advisor::progress::Progress::with_budget(Some(b))),
        };
        let opts = advise::Options { progress, ..opts };
        let a = serde_json::to_value(advise::analyze(&run, GameData::bundled(), None, &opts)).unwrap();
        stamped.item(name, started.elapsed());
        std::fs::write(out.join(f.file_name().unwrap()), if budget.is_some() { snapshot_text_with_work(a) } else { snapshot_text(a) }).unwrap();
        part.put(name, &[]);
    }
    part.finish();
}

/// An analysis past its deadline answers with what it has, labelled (D22): with a deadline of
/// none at all, a shop or an open pack that makes a first ranking answers with it (its
/// `pending` named), a blind select with the blinds' chances (skip-or-play and the boss reroll
/// named as not valued; the second given Director's Cut and $10, so the reroll is valued), its
/// answer before the outlook the full one but for it, and Best play in a blind with its leader
/// so far, saying so. On a few fixtures of each kind (fewer simulations: a stop's labels, not the
/// advice, are what's tested): `DEADLINE_FIRST` first, then the rest by name, each kind until it
/// has its count (a fixture that doesn't reach its case, a small hand done before it's cut on a
/// fast machine, is passed over for the next)
/// The deadline test's fixtures to try first: the cheapest of each kind that reach its cases on
/// the Windows laptop (2026-11-28: a shop's full analysis 42-47 s, a hand's 52-59 s, a blind
/// select's 62-90 s at 300 simulations; the first by name took 42 minutes in all, 20 of them
/// the one Buffoon pack's). Others by name follow, so a fixture that stops reaching its case
/// costs time, not the check (`tools/checks.py --times deadline_labels` shows which ran). The
/// open pack is the first shop's board in a Buffoon pack (`DEADLINE_PACK`): only a pack with a
/// joker in it makes a first ranking, and the fixtures' one is the slowest of them all
const DEADLINE_PACK: &str = "shop_eternal_rental_on_a_renting_board";
const DEADLINE_FIRST: [&str; 7] = [
    "shop_eternal_rental_on_a_renting_board",
    "shop_third_rental_into_debt",
    "boss_hook_ante1",
    "goad_digs_gold_three",
    "head_flush_draw_keeps_offsuit_queen",
    "skip_or_play_this_ante_lost_both_ways_plays",
    "skip_or_play_standard_tag_weak_board",
];

#[test]
fn a_deadline_past_answers_with_what_it_has_said_so() {
    use balatro_advisor::progress::Progress;
    let mut all = fixtures();
    if all.is_empty() {
        return;
    }
    let stamped = stamp::start("deadline_labels", None);
    let (mut shops, mut blinds, mut selects, mut packs) = (0, 0, 0, 0);
    all.sort_by_key(|(_, name, _)| DEADLINE_FIRST.iter().position(|n| n == name).unwrap_or(DEADLINE_FIRST.len()));
    // the open pack: the first shop's board in a Buffoon pack holding one joker
    let pack = all.iter().find(|(_, name, _)| name == DEADLINE_PACK).map(|(f, name, v)| {
        let mut v = v.clone();
        v["state"]["screen"] = "buffoon_pack".into();
        v["state"]["open_pack"] = serde_json::json!([{ "key": "j_credit_card", "name": "Credit Card", "set": "Joker", "cost": 1 }]);
        (f.clone(), format!("{name} in a Buffoon pack"), v)
    });
    let with_pack = pack.is_some();
    if !with_pack {
        eprintln!("deadline test: {DEADLINE_PACK} not among the fixtures, so no open pack is checked");
    }
    all.splice(0..0, pack);
    for (_, name, v) in &all {
        if shops >= 3 && blinds >= 3 && selects >= 2 && (packs > 0 || !with_pack) {
            break;
        }
        let started = std::time::Instant::now();
        let mut run: RunState = serde_json::from_value(v["state"].clone()).unwrap();
        let in_shop = run.screen == balatro_advisor::save::Screen::Shop || run.screen.in_pack();
        let in_blind = run.screen.in_blind() && !run.hand.is_empty();
        let in_select = run.screen == balatro_advisor::save::Screen::BlindSelect;
        if (in_shop && shops >= 3) || (in_blind && blinds >= 3) || (in_select && selects >= 2) || !(in_shop || in_blind || in_select) {
            continue;
        }
        let reroll_given = in_select && selects == 1 && !run.vouchers.iter().any(|k| k == "v_directors_cut" || k == "v_retcon");
        if reroll_given {
            run.vouchers.push("v_directors_cut".into());
            run.dollars = run.dollars.max(10.0);
        }
        let opts = |progress| advise::Options { sims: 60, quick: in_blind, progress, ..Default::default() };
        let a = advise::analyze(&run, GameData::bundled(), None, &opts(Some(Progress::with_deadline(Some(std::time::Duration::ZERO)))));
        let Some(tl) = &a.time_limit else {
            // (nothing cut and done within a second of the deadline counts as in time,
            // `TimeLimit::of`: a fast machine on a small state; a cut race always says so)
            assert!(a.best_play.as_ref().is_none_or(|b| b.time_limit.is_none()), "{name}: past its deadline and not said");
            stamped.item(name, started.elapsed());
            continue;
        };
        if in_select {
            // the blinds as the full analysis has them, their chances included, with nothing
            // valued that the full one values after them: its verdicts named as not valued
            // (with an hour's limit: the same answer as none, its last answer held caught)
            let (made, caught) = first::catching(&opts(Some(Progress::with_deadline(Some(std::time::Duration::from_secs(3600))))), std::time::Instant::now());
            let full = advise::analyze(&run, GameData::bundled(), None, &made);
            assert!(tl.held && !tl.first_ranking, "{name}: {tl:?}");
            assert_eq!(a.blinds.iter().map(|b| (&b.slot, b.p_win)).collect::<Vec<_>>(), full.blinds.iter().map(|b| (&b.slot, b.p_win)).collect::<Vec<_>>(), "{name}");
            assert!(a.blinds.iter().all(|b| b.skip.is_none() && b.reroll.is_none()), "{name}");
            assert_eq!(a.pending.contains(&"skip or play".to_string()), full.blinds.iter().any(|b| b.skip.is_some()), "{name}: {:?}", a.pending);
            assert_eq!(a.pending.contains(&"the boss reroll".to_string()), full.blinds.iter().any(|b| b.reroll.is_some()), "{name}: {:?}", a.pending);
            assert!(full.time_limit.is_none(), "{name}");
            // (the voucher given reaches a boss reroll, so the line above tests that half)
            assert!(!reroll_given || full.blinds.iter().any(|b| b.reroll.is_some()), "{name}: Director's Cut given, no boss reroll valued");
            // every part the full answer fills that the first one leaves empty is named
            let parts = [
                (a.jokers.is_empty() && !full.jokers.is_empty(), "your jokers' shares"),
                (a.hand_mix.is_empty() && !full.hand_mix.is_empty(), "the hands that score"),
                (a.tarots.is_empty() && !full.tarots.is_empty(), "the tarots' values"),
                (a.pool.is_empty() && a.rescue.is_empty() && !(full.pool.is_empty() && full.rescue.is_empty()), "the jokers the shop can offer"),
                (a.long_assumptions.is_empty() && !full.long_assumptions.is_empty(), "what By Ante 8 assumes"),
                (a.outlook.is_none() && full.outlook.is_some(), "the outlook"),
            ];
            for (left_out, part) in parts {
                assert!(!left_out || a.pending.contains(&part.to_string()), "{name}: {part} left out, not named: {:?}", a.pending);
            }
            // the answer held before the outlook: the full one but for the outlook, named
            let (_, before) = caught.lock().unwrap().take().expect("a blind select with a deadline holds its answer");
            assert_eq!(before.pending, vec!["the outlook".to_string()], "{name}");
            let fields = |a: &advise::Analysis| {
                let mut v = serde_json::to_value(a).unwrap();
                for k in ["outlook", "pending", "elapsed_ms", "work", "steps_ms", "time_limit"] {
                    v.as_object_mut().unwrap().remove(k);
                }
                v
            };
            assert_eq!(fields(&before), fields(&full), "{name}");
            selects += 1;
        } else if in_shop {
            // a first ranking when one is made (none past the planet-level cap, nor in a pack none
            // of whose picks it holds): then it's the answer, the rest named
            let (made, caught) = first::catching(&opts(None), std::time::Instant::now());
            let full = advise::analyze(&run, GameData::bundled(), None, &made);
            if let Some((_, f)) = caught.lock().unwrap().take() {
                assert!(tl.first_ranking, "{name}: {tl:?}");
                assert_eq!(a.pending, f.pending, "{name}");
                assert_eq!(a.options.iter().map(|o| &o.label).collect::<Vec<_>>(), f.options.iter().map(|o| &o.label).collect::<Vec<_>>(), "{name}");
                assert!(full.time_limit.is_none(), "{name}");
                shops += 1;
                packs += usize::from(run.screen.in_pack() && name.ends_with(" in a Buffoon pack"));
            }
        } else if let Some(bp) = a.best_play.as_ref().filter(|b| b.time_limit.is_some()) {
            // (a race the first batch decides, one move left, isn't cut: nothing to say)
            assert!(tl.stopped.iter().any(|s| s.starts_with("Best play")), "{name}: {tl:?} {:?}", bp.time_limit);
            blinds += 1;
        }
        stamped.item(name, started.elapsed());
    }
    assert!(shops > 0 && blinds > 0 && selects > 0, "a first ranking answered on {shops} shops, Best play cut on {blinds} blinds, a blind select's answer so far on {selects}");
    assert!(packs > 0 || !with_pack, "{DEADLINE_PACK} in a Buffoon pack made no first ranking");
}

/// Measures the search (`compare::race` in Best play) against a reference: every move it
/// considered (those after a first step its screen dropped too) played on `compare::MAX` rounds of
/// its own, one that can't be the best on fewer, the best chosen there, and the pick
/// compared with it on another `compare::MAX` rounds (paired, with its standard error). For
/// each fixture in a blind and each seed in `BAV_SEEDS` (default 42,43,44): how far the pick
/// is below the best, its rank, and how many moves are within the 1% tie margin. A pick
/// passes when it could be within the tie margin: gap − 2·se ≤ 1%. Prints; fails only when it compared no hand.
/// Slow (`BAV_ONLY=a,b`, `BAV_HOLDS` as for `snapshot`, for some fixtures). `BAV_REF_STATES`: a
/// folder of saved states (`<seed>/*.jkr`) read instead, on the quick pass a hand's first answer
/// is; `BAV_HISTORY`'s own layout, so a copied set serves both checks.
/// Run: `cargo test --release --test replay -- --ignored search_against_reference --nocapture`
#[test]
#[ignore]
fn search_against_reference() {
    let _run = stamp::start("search_against_reference", None);
    let seeds: Vec<u64> = std::env::var("BAV_SEEDS").unwrap_or_else(|_| "42,43,44".into()).split(',').filter_map(|s| s.trim().parse().ok()).collect();
    let saved = std::env::var_os("BAV_REF_STATES").map(std::path::PathBuf::from);
    let runs: Vec<(String, RunState)> = match &saved {
        Some(dir) => {
            let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir).unwrap().flatten().flat_map(|d| std::fs::read_dir(d.path()).into_iter().flatten().flatten()).map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "jkr")).collect();
            files.sort();
            let name = |p: &std::path::Path| format!("{}/{}", p.parent().and_then(|d| d.file_name()).unwrap().to_string_lossy(), p.file_name().unwrap().to_string_lossy());
            let all: Vec<(String, RunState)> = files.iter().map(|p| (name(p), balatro_advisor::save::load(p, GameData::bundled()).unwrap_or_else(|e| panic!("{}: {e}", p.display())))).collect();
            filter::keep(all, |(n, _)| n.clone(), |(_, r)| serde_json::to_value(r).ok())
        }
        None => fixtures().into_iter().map(|(_, name, v)| (name, serde_json::from_value(v["state"].clone()).unwrap())).collect(),
    };
    let mut compared = 0;
    for (name, run) in &runs {
        for &seed in &seeds {
            let a = advise::analyze(run, GameData::bundled(), None, &advise::Options { sims: 300, seed, reference: true, quick: saved.is_some(), ..Default::default() });
            let Some(bp) = a.best_play else { continue };
            let Some((gap, se)) = bp.reference_gap else { continue };
            compared += 1;
            let best = bp.reference[0].1;
            let pick = format!("{} {} [{}]", bp.action, bp.cards.join(" "), bp.first_steps());
            let rank = bp.reference.iter().position(|(l, ..)| l == &pick);
            let within = bp.reference.iter().take_while(|(_, x, _)| *x >= best * 0.99).count();
            let verdict = if gap - 2.0 * se <= 0.01 { "ok" } else { "MISS" };
            println!("{verdict} {name} seed {seed}: pick {pick}: {:.2}% ± {:.2}% below the best, rank {:?} of {}, {within} within 1%", 100.0 * gap, 100.0 * se, rank.map(|r| r + 1), bp.reference.len());
            // `BAV_REF_TOP`: how many of the reference's moves to show (default 3)
            let top: usize = std::env::var("BAV_REF_TOP").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
            for (l, x, fate) in bp.reference.iter().take(top) {
                println!("    {x:.4} {l} ({fate})");
            }
        }
    }
    // (without the private fixtures there is nothing to compare: `fixtures`)
    assert!(compared > 0 || saved.is_none() && runs.is_empty(), "no hand compared: {} states read{}", runs.len(), saved.as_ref().map_or(String::new(), |d| format!(" from {} (<seed>/*.jkr there)", d.display())));
}

/// Times the analysis of a built big face-down hand (gap 20, gap 25 (c)): the first House hand of
/// `house_all_face_down_burglar` (BAVANG10, Burglar: no discards) with the next six cards the
/// game would draw (the pile's last, cardarea.lua `CardArea:remove_card`), 14 cards in the rank
/// sort with the round's hand size raised to hold them, all face down, then the same cards face
/// up. Prints each pass's time, its steps and Best play's pick, and with `BAV_SNAPSHOT_DIR` writes
/// each analysis there as `snapshot` does (timings left out); asserts nothing. `BAV_FULL`: the
/// full pass, else the quick one the live page shows first; `BAV_WHICH=down` or `up`: one of them.
/// Run: `cargo test --release --test replay -- --ignored big_face_down_hand_timing --nocapture`
#[test]
#[ignore]
fn big_face_down_hand_timing() {
    let _run = stamp::start("big_face_down_hand_timing", std::env::var_os("BAV_SNAPSHOT_DIR").as_deref().map(std::path::Path::new));
    let f = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/private/house_all_face_down_burglar.json");
    let Ok(text) = std::fs::read_to_string(f) else { return };
    let v: Value = serde_json::from_str(&text).unwrap();
    let full = std::env::var_os("BAV_FULL").is_some();
    let which = std::env::var("BAV_WHICH").ok();
    for down in [true, false] {
        let name = if down { "down" } else { "up" };
        if which.as_ref().is_some_and(|w| w != name) {
            continue;
        }
        let mut s = v["state"].clone();
        let pile = s["draw_pile"].as_array().unwrap().clone();
        let n = pile.len();
        let mut hand = s["hand"].as_array().unwrap().clone();
        hand.extend(pile[n - 6..].iter().rev().cloned());
        // the game's rank sort: rank, then Spades, Hearts, Clubs, Diamonds (card.lua `Card:get_nominal`)
        let suit = |c: &Value| ["Diamonds", "Clubs", "Hearts", "Spades"].iter().position(|x| c["suit"] == *x).unwrap();
        hand.sort_by_key(|c| std::cmp::Reverse((c["rank"].as_i64().unwrap(), suit(c))));
        for c in hand.iter_mut() {
            c["face_down"] = Value::Bool(down);
        }
        s["hand"] = Value::Array(hand);
        s["draw_pile"] = Value::Array(pile[..n - 6].to_vec());
        s["round_hand_size_delta"] = 6.into();
        let run: RunState = serde_json::from_value(s).unwrap();
        let t = std::time::Instant::now();
        let a = advise::analyze(&run, GameData::bundled(), None, &advise::Options { quick: !full, ..Default::default() });
        let pick = a.best_play.as_ref().map(|b| format!("{} {} ({:.1}%)", b.action, b.cards.join(" "), 100.0 * b.p_win.unwrap_or(0.0))).unwrap_or_default();
        println!("{name}, {} pass: {:.1} s; Best play {pick}", if full { "full" } else { "quick" }, t.elapsed().as_secs_f64());
        println!("  {:?}", a.steps_ms);
        if let Some(dir) = std::env::var_os("BAV_SNAPSHOT_DIR") {
            let mut j = serde_json::to_value(&a).unwrap();
            for k in ["elapsed_ms", "steps_ms", "save_age_secs", "live"] {
                j.as_object_mut().unwrap().remove(k);
            }
            std::fs::create_dir_all(&dir).unwrap();
            let file = format!("big_face_down_hand_{name}_{}.json", if full { "full" } else { "quick" });
            std::fs::write(std::path::Path::new(&dir).join(file), serde_json::to_string_pretty(&j).unwrap()).unwrap();
        }
    }
}
