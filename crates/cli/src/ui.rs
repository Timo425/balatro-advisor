//! `balatro-advisor ui`: a local page that re-analyses the run whenever the game saves.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use anyhow::Result;
use balatro_advisor::advise::{self, Options};
use balatro_advisor::data::GameData;
use balatro_advisor::progress::{self, Progress};
use balatro_advisor::{gold, save};

const PAGE: &str = include_str!("ui.html");

/// The time limit a blind's quick pass answers by (`ui --deadline`), when none is given: the
/// owner's call (2026-11-23: "go with 30s"; 97% of the quick passes in a blind logged
/// 2026-10-09..11-13 ended within it). Only the quick pass has one: it's a state's first answer
/// in a blind. A shop's or an open pack's first answer is its first ranking, shown within seconds
/// (`advise::FirstSink`), and a full pass only adds to an answer on screen, so it runs on until a
/// newer state stops it (Best play decided there replaces the quick pass's)
pub const DEFAULT_DEADLINE_S: Option<f64> = Some(30.0);

#[derive(Default)]
struct Shared {
    version: u64,
    /// JSON body served at /api/analysis
    body: String,
    busy: bool,
    /// The analysis running, and since when
    running: Option<(Progress, Instant)>,
    /// Shop options ticked "as if bought" (labels), and a counter that changes with them
    plan: Vec<String>,
    plan_version: u64,
    /// The time limit a blind's quick pass answers by (`ui --deadline`, `DEFAULT_DEADLINE_S`)
    deadline: Option<Duration>,
}

pub fn run(save_dir: PathBuf, profile: u8, port: u16, open: bool, deadline: Option<Duration>) -> Result<()> {
    lower_priority();
    let shared = Arc::new(Mutex::new(Shared { body: r#"{"status":"starting"}"#.into(), deadline, ..Default::default() }));

    let beat_dir = save_dir.clone();
    // Hands log: each state kept in the history goes to a thread of its own, which pairs it with
    // the one before and logs the hand played between them (`handlog`), off the analysis' path
    let hands = balatro_advisor::calibration::default_dir().map(|dir| {
        let (tx, rx) = std::sync::mpsc::channel::<PathBuf>();
        std::thread::spawn(move || {
            let mut logger = balatro_advisor::handlog::Logger::default();
            for kept in rx {
                logger.observe(&kept, &dir, GameData::bundled());
            }
        });
        tx
    });
    // Watcher: poll the save's mtime; re-analyse after it settles (the game writes several times).
    {
        let shared = shared.clone();
        std::thread::spawn(move || {
            let data = GameData::bundled();
            // Calibration log: predictions at blind start, and how each blind ended
            let mut tracker = balatro_advisor::calibration::default_dir().map(balatro_advisor::calibration::Tracker::new);
            let mut last: Option<(PathBuf, Option<SystemTime>)> = None;
            let mut last_fp: Option<String> = None;
            let mut last_plan = 0u64;
            // The real state's analysis, reused when only the plan changes
            let mut real: Option<(save::RunState, advise::Analysis, Option<gold::GoldReport>)> = None;
            let stamp = || {
                let p = save::run_path(&save_dir, profile);
                let m = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                (p, m)
            };
            // Whether the game has written a state other than `fp` since `seen` (settled; a
            // reordered hand is the same state): what makes an analysis running stale
            let newer = |mut seen: Option<SystemTime>, fp: String| {
                move || {
                    let (p, m) = stamp();
                    if m == seen {
                        return false;
                    }
                    std::thread::sleep(Duration::from_millis(150));
                    if stamp().1 != m {
                        return false;
                    }
                    seen = m;
                    save::load(&p, data).map_or(true, |r| fingerprint(&r) != fp)
                }
            };
            let plan_changed_from = |v: u64| {
                let shared = shared.clone();
                move || shared.lock().unwrap().plan_version != v
            };
            loop {
                let m = Some(stamp());
                let (plan, plan_v) = {
                    let s = shared.lock().unwrap();
                    (s.plan.clone(), s.plan_version)
                };
                if m == last && plan_v != last_plan {
                    last_plan = plan_v;
                    if let Some((r, a, g)) = &real {
                        shared.lock().unwrap().busy = true;
                        let mut stale = (newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default()), plan_changed_from(plan_v));
                        let body = planned_body(r, a, g.as_ref(), data, &plan, &shared, move || stale.0() || stale.1());
                        let mut s = shared.lock().unwrap();
                        if let Some(body) = body {
                            s.body = body;
                            s.version += 1;
                        }
                        s.busy = false;
                    }
                    continue;
                }
                if m != last {
                    std::thread::sleep(Duration::from_millis(150));
                    let settled = Some(stamp());
                    if settled != m {
                        continue;
                    }
                    last = m.clone();
                    let plan_changed = plan_v != last_plan;
                    last_plan = plan_v;
                    shared.lock().unwrap().busy = true;
                    let save_path = save::run_path(&save_dir, profile);
                    // Keep a copy of the state being analysed until it finishes: if the
                    // analysis ever hangs or panics, `last-analysed.jkr` holds the state that did it.
                    let keep = balatro_advisor::calibration::default_dir().map(|d| d.join("last-analysed.jkr"));
                    if let Some(k) = &keep {
                        let _ = std::fs::create_dir_all(k.parent().unwrap_or(k));
                        let _ = std::fs::copy(&save_path, k);
                    }
                    // Reordering your hand changes the file but not the run: skip those.
                    let loaded = save::load(&save_path, data);
                    if let Ok(r) = &loaded {
                        let fp = fingerprint(r);
                        if last_fp.as_deref() == Some(fp.as_str()) && !plan_changed {
                            shared.lock().unwrap().busy = false;
                            std::thread::sleep(Duration::from_millis(400));
                            continue;
                        }
                        if last_fp.as_deref() != Some(fp.as_str()) {
                            let kept = keep_history(&save_path, r);
                            if let (Some(kept), Some(tx)) = (kept, &hands) {
                                let _ = tx.send(kept);
                            }
                        }
                        last_fp = Some(fp);
                    }
                    let body = match loaded {
                        Ok(r) => {
                            let g = gold::load(&save_dir, profile, data).ok();
                            // In a blind, the quick pass first: what the play needs, in a second or
                            // two (`Options::quick`), shown while the full analysis works out the rest
                            // (the dig list, the outlook), which takes far longer and is often
                            // overtaken by your next play
                            if r.screen.in_blind() && plan.is_empty() {
                                let stale = newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default());
                                match stoppable(&shared, &r, "quick", stale, |p| advise::analyze(&r, data, g.as_ref(), &Options { progress: Some(p), quick: true, ..Default::default() })) {
                                    Ok(Some(a)) => {
                                        let mut s = shared.lock().unwrap();
                                        s.body = serde_json::json!({ "status": "ok", "analysis": a, "gold": g, "partial": true }).to_string();
                                        s.version += 1;
                                    }
                                    Ok(None) => {
                                        if let Some(k) = &keep {
                                            let _ = std::fs::remove_file(k);
                                        }
                                        last_fp = None;
                                        continue;
                                    }
                                    // the full analysis tries again, and says so if it crashes too
                                    Err(_) => {}
                                }
                            }
                            let stale = newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default());
                            // In a shop or an open pack, the first ranking is shown as soon as the
                            // analysis has it (`advise::FirstSink`: the options whose numbers are
                            // final once the joker pool is screened), the full analysis replacing it
                            let first = (!r.screen.in_blind() && plan.is_empty()).then(|| {
                                let (shared, g) = (shared.clone(), g.clone());
                                advise::FirstSink(Arc::new(move |a| {
                                    let mut s = shared.lock().unwrap();
                                    s.body = serde_json::json!({ "status": "ok", "analysis": a, "gold": g, "partial": true, "first": true }).to_string();
                                    s.version += 1;
                                }))
                            });
                            let analysed = stoppable(&shared, &r, "full", stale, |p| advise::analyze(&r, data, g.as_ref(), &Options { progress: Some(p), first, ..Default::default() }));
                            match analysed {
                                Ok(Some(a)) => {
                                    if let Some(k) = &keep {
                                        let _ = std::fs::remove_file(k);
                                    }
                                    if let Some(t) = tracker.as_mut() {
                                        let p = a.blinds.iter().find(|b| b.state == "Current").and_then(|b| b.p_win);
                                        t.observe(Some(&r), p);
                                    }
                                    // Ticked options bought for real, or no longer on offer, drop out
                                    let plan: Vec<String> = plan.into_iter().filter(|l| a.options.iter().any(|o| &o.label == l)).collect();
                                    {
                                        let mut s = shared.lock().unwrap();
                                        if s.plan_version == plan_v {
                                            s.plan = plan.clone();
                                        }
                                    }
                                    let mut stale = (newer(m.as_ref().and_then(|x| x.1), last_fp.clone().unwrap_or_default()), plan_changed_from(plan_v));
                                    let body = planned_body(&r, &a, g.as_ref(), data, &plan, &shared, move || stale.0() || stale.1());
                                    real = Some((r.clone(), a, g));
                                    // a plan stopped by a newer state or plan: the next turn of the
                                    // loop works that one out
                                    let Some(body) = body else { continue };
                                    body
                                }
                                // The game wrote a newer state: analyse that one (the page
                                // keeps the last analysis until then)
                                Ok(None) => {
                                    if let Some(k) = &keep {
                                        let _ = std::fs::remove_file(k);
                                    }
                                    last_fp = None;
                                    continue;
                                }
                                Err(_) => serde_json::json!({
                                    "status": "error",
                                    "message": format!("the analysis crashed on this state (a copy is kept as {})", keep.as_ref().map_or(String::new(), |k| k.display().to_string())),
                                })
                                .to_string(),
                            }
                        }
                        Err(e) => {
                            if let (Some(t), balatro_advisor::Error::NoRun(_)) = (tracker.as_mut(), &e) {
                                t.observe(None, None);
                            }
                            let g = gold::load(&save_dir, profile, data).ok();
                            serde_json::json!({ "status": "no_run", "message": e.to_string(), "gold": g }).to_string()
                        }
                    };
                    let mut s = shared.lock().unwrap();
                    s.body = body;
                    s.version += 1;
                    s.busy = false;
                }
                std::thread::sleep(Duration::from_millis(400));
            }
        });
    }

    // Changes on every start, so an open page can tell it's talking to a new build and reload
    let boot = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let addr = format!("127.0.0.1:{port}");
    let server = tiny_http::Server::http(&addr).map_err(|e| anyhow::anyhow!("can't listen on {addr}: {e}"))?;
    let url = format!("http://{addr}/");
    println!("Balatro advisor running at {url} (Ctrl+C to stop). It updates whenever the game saves.");
    if open {
        open_window(&url);
    }
    for mut req in server.incoming_requests() {
        let path = req.url().split('?').next().unwrap_or("/").to_string();
        let resp = match path.as_str() {
            // The ticked "as if bought" options: a JSON list of option labels
            "/api/plan" => {
                let mut body = String::new();
                let _ = std::io::Read::read_to_string(req.as_reader(), &mut body);
                match serde_json::from_str::<Vec<String>>(&body) {
                    Ok(plan) => {
                        let mut s = shared.lock().unwrap();
                        s.plan = plan;
                        s.plan_version += 1;
                        s.busy = true;
                        tiny_http::Response::from_string("ok")
                    }
                    Err(e) => tiny_http::Response::from_string(format!("bad plan: {e}")).with_status_code(400),
                }
            }
            // "Let it finish": the pass running goes on past its time limit
            "/api/more" => {
                if let Some((p, _)) = &shared.lock().unwrap().running {
                    p.lift_deadline();
                }
                tiny_http::Response::from_string("ok")
            }
            "/" => tiny_http::Response::from_string(PAGE)
                .with_header(header("Content-Type", "text/html; charset=utf-8")),
            "/api/analysis" => {
                let s = shared.lock().unwrap();
                // Heartbeat from the advisor-live mod: tells a running game from a closed or crashed one.
                let seen = std::fs::metadata(beat_dir.join(profile.to_string()).join("live.beat"))
                    .and_then(|m| m.modified())
                    .ok()
                    .and_then(|t| SystemTime::now().duration_since(t).ok())
                    .map_or("null".to_string(), |d| d.as_secs().to_string());
                // The game's "high contrast cards" setting picks its suit palette.
                let high_contrast = balatro_advisor::jkr::read(&beat_dir.join("settings.jkr"))
                    .ok()
                    .is_some_and(|v| v.get("colourblind_option").truthy());
                // How far the analysis running has got: steps done of all, seconds so far
                let running = s.running.as_ref().map_or("null".to_string(), |(p, t)| {
                    let deadline = p.deadline().map_or("null".to_string(), |d| format!("{:.0}", d.as_secs_f64()));
                    format!(r#"{{"steps":{},"of":{},"secs":{},"deadline":{deadline}}}"#, p.steps_done(), progress::STEPS, t.elapsed().as_secs())
                });
                let body = format!(
                    r#"{{"boot":"{boot}","version":{},"busy":{},"running":{running},"game_seen_secs":{seen},"high_contrast":{high_contrast},"data":{}}}"#,
                    s.version, s.busy, s.body
                );
                tiny_http::Response::from_string(body).with_header(header("Content-Type", "application/json"))
            }
            _ => tiny_http::Response::from_string("not found").with_status_code(404),
        };
        let _ = req.respond(resp);
    }
    Ok(())
}

/// The page's JSON for a state: the analysis as it is, or with the ticked options already
/// bought (the plan's notes say what was applied). None when that analysis went stale
/// (`stale`) and was stopped.
fn planned_body(
    r: &save::RunState,
    a: &advise::Analysis,
    g: Option<&gold::GoldReport>,
    data: &GameData,
    plan: &[String],
    shared: &Mutex<Shared>,
    stale: impl FnMut() -> bool + Send,
) -> Option<String> {
    if plan.is_empty() {
        return Some(serde_json::json!({ "status": "ok", "analysis": a, "gold": g }).to_string());
    }
    let (state, notes) = balatro_advisor::plan::apply(r, a, data, plan);
    let planned = stoppable(shared, &state, "planned", stale, |p| advise::analyze(&state, data, g, &Options { progress: Some(p), ..Default::default() }));
    Some(match planned {
        Ok(Some(p)) => serde_json::json!({ "status": "ok", "analysis": p, "gold": g, "plan": { "items": plan, "notes": notes } }).to_string(),
        Ok(None) => return None,
        Err(_) => serde_json::json!({ "status": "ok", "analysis": a, "gold": g, "plan": { "items": plan, "notes": ["the planned state crashed the analysis; showing the real one"] } }).to_string(),
    })
}

/// Runs an analysis of `run` (`analyse`, given its `Progress`) while a watcher thread checks
/// every 400 ms whether it went stale (`stale`: the game wrote another state, the plan
/// changed) and then stops it. `pass` names it in the log. `Ok(None)` when it was stopped, `Err` when it crashed. The page
/// shows how far it got (`Shared::running`); each one is logged (`log_timing`).
fn stoppable(
    shared: &Mutex<Shared>,
    run: &save::RunState,
    pass: &str,
    mut stale: impl FnMut() -> bool + Send,
    analyse: impl FnOnce(Progress) -> advise::Analysis,
) -> std::thread::Result<Option<advise::Analysis>> {
    let started = Instant::now();
    // the time limit: a blind's quick pass only (`DEFAULT_DEADLINE_S`)
    let p = Progress::with_deadline(shared.lock().unwrap().deadline.filter(|_| pass == "quick"));
    shared.lock().unwrap().running = Some((p.clone(), Instant::now()));
    let done = std::sync::atomic::AtomicBool::new(false);
    let out = std::thread::scope(|s| {
        s.spawn(|| {
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(400));
                if !done.load(std::sync::atomic::Ordering::Relaxed) && stale() {
                    p.stop();
                    return;
                }
            }
        });
        let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| analyse(p.clone())));
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        out
    });
    shared.lock().unwrap().running = None;
    let how = match &out {
        Ok(a) => Ok(a),
        Err(e) if progress::is_stopped(&**e) => Err("stopped"),
        Err(_) => Err("crashed"),
    };
    log_timing(run, pass, how, p.steps_done(), started.elapsed());
    match out {
        Ok(a) => Ok(Some(a)),
        Err(e) if progress::is_stopped(&*e) => Ok(None),
        Err(e) => Err(e),
    }
}

/// How much `keep_history` keeps: the newest runs up to this many bytes in all (a run is a
/// few MB; a run restarted on Ante 1 a few KB, so restarts don't push real runs out), however
/// old: the history is the advice's evidence (the history check, fixtures, the timing set), so
/// a break from playing deletes none of it (an age limit would have, at the first state after it)
const HISTORY_BYTES: u64 = 500 << 20;

/// A copy of every state the page analyses (`history/<seed>/`, next to the calibration log,
/// never in the repo), named by time, ante, round and screen, so a moment can be found again
/// and replayed as a fixture after the game has moved on. The newest runs (by their newest
/// state) are kept up to `HISTORY_BYTES`; older ones are deleted. Returns the
/// copy's path.
fn keep_history(save: &std::path::Path, r: &save::RunState) -> Option<PathBuf> {
    let dir = balatro_advisor::calibration::default_dir()?.join("history");
    let seed: String = r.seed.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let run_dir = dir.join(if seed.is_empty() { "unknown".to_string() } else { seed });
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let kept = run_dir.join(format!("{now}-a{}-r{}-{:?}.jkr", r.ante, r.round, r.screen));
    if std::fs::create_dir_all(&run_dir).is_err() || std::fs::copy(save, &kept).is_err() {
        return None;
    }
    // the runs, newest first by their latest state (with their size); past the limits, the rest go
    let files = |p: &std::path::Path| std::fs::read_dir(p).ok().into_iter().flatten().filter_map(|e| e.ok()?.metadata().ok()).collect::<Vec<_>>();
    let mut runs: Vec<(Option<SystemTime>, u64, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .map(|p| {
            let f = files(&p);
            (f.iter().filter_map(|m| m.modified().ok()).max(), f.iter().map(|m| m.len()).sum(), p)
        })
        .collect();
    runs.sort_by_key(|r| std::cmp::Reverse(r.0));
    let mut total = 0;
    for (_, size, run) in runs {
        total += size;
        // the run just written is always kept
        if run != run_dir && total > HISTORY_BYTES {
            let _ = std::fs::remove_dir_all(run);
        }
    }
    Some(kept)
}

/// One line per analysis in `timings.jsonl` (next to the calibration log): when, which state
/// (ante, round, screen, cards in hand, jokers, consumables), which pass (`quick`: a blind's
/// first look; `full`; `planned`: with the ticked options bought),
/// how it ended ("done", "time limit": answered at it, "stopped", "crashed"), its total and each step's time (ms). For finding where real analyses spend
/// their time; nothing reads it back.
fn log_timing(run: &save::RunState, pass: &str, how: Result<&advise::Analysis, &str>, steps_done: usize, took: Duration) {
    let Some(dir) = balatro_advisor::calibration::default_dir() else { return };
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let line = serde_json::json!({
        "time": now,
        "seed": run.seed,
        "ante": run.ante,
        "round": run.round,
        "screen": format!("{:?}", run.screen),
        "hand": run.hand.len(),
        "jokers": run.jokers.len(),
        "consumables": run.consumables.len(),
        "planned": pass == "planned",
        "pass": pass,
        "ended": how.as_ref().map_or_else(|e| e.to_string(), |a| if a.time_limit.is_some() { "time limit" } else { "done" }.to_string()),
        "steps_done": steps_done,
        "total_ms": took.as_millis(),
        "steps_ms": how.ok().map(|a| a.steps_ms.clone()),
        "threads": std::thread::available_parallelism().map_or(0, |n| n.get()),
    });
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("timings.jsonl")) {
        let _ = std::io::Write::write_all(&mut f, format!("{line}\n").as_bytes());
    }
}

/// What the run is, as far as the advice goes: reordering your hand changes the file but not
/// this (unless a card is face down: then the order tells you something)
fn fingerprint(r: &save::RunState) -> String {
    // (as the advice reads it: two Stone cards that look the same are the same)
    let mut same = r.fronts_hidden().into_owned();
    if !same.hand.iter().any(|c| c.face_down) {
        // (the cards Cerulean Bell keeps selected by what they are: their places move with the order)
        let mut hand: Vec<_> = same.hand.iter().enumerate().map(|(i, c)| (c.label(), !same.forced_selection.contains(&i), *c)).collect();
        hand.sort_by_key(|(label, free, _)| (label.clone(), *free));
        same.forced_selection = (0..hand.len()).filter(|&i| !hand[i].1).collect();
        same.hand = hand.into_iter().map(|x| x.2).collect();
    }
    same.snapshot.age_secs = None;
    same.snapshot.live = false;
    serde_json::to_string(&same).unwrap_or_default()
}

/// The analysis runs at a lower CPU priority (nice 10), so a long one doesn't slow the game or
/// anything else on the machine: it gets what they leave. Threads started after this inherit
/// it (Linux sets it per thread).
fn lower_priority() {
    #[cfg(unix)]
    // SAFETY: setpriority only reads its arguments
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 10);
    }
}

/// A chromeless app window (Edge `--app`: it comes with Windows). `start` finds Edge through
/// App Paths, which a plain spawn doesn't search.
#[cfg(windows)]
fn open_window(url: &str) {
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", "msedge", &format!("--app={url}"), "--window-size=1150,1000"])
        .spawn();
}

/// A chromeless app window (Chrome/Chromium `--app`), else the default browser.
#[cfg(not(windows))]
fn open_window(url: &str) {
    for browser in ["google-chrome", "chromium", "chromium-browser", "brave-browser"] {
        let ok = std::process::Command::new(browser)
            .arg(format!("--app={url}"))
            .arg("--window-size=1150,1000")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok();
        if ok {
            return;
        }
    }
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn header(k: &str, v: &str) -> tiny_http::Header {
    tiny_http::Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("static header")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reordering your hand is no news to the advice, and the card Cerulean Bell keeps selected
    /// moves with it; another card selected is news
    #[test]
    fn reordering_the_hand_keeps_the_fingerprint() {
        let run = |hand: &str, forced: &[usize]| -> save::RunState {
            let mut r: save::RunState = serde_json::from_str(r#"{
                "seed": "T", "won": false, "game_version": "", "screen": "shop", "stake": 1, "deck": "Red Deck",
                "ante": 8, "win_ante": 8, "blind_scaling": 1, "ante_scaling": 1.0, "round": 24, "dollars": 30.0,
                "interest_amount": 1, "interest_cap": 25, "money_per_hand": 1.0, "base_reroll_cost": 5, "skips": 0, "hands_played": 0,
                "tarots_used": 0, "starting_deck_size": 52, "most_played_hand": "", "hands_left": 4, "discards_left": 3,
                "round_hands": 4, "round_discards": 3, "hand_size": 8, "joker_slots": 5, "consumable_slots": 2, "probability_normal": 1.0,
                "jokers": [], "consumables": [], "hand": [], "draw_pile": [], "discard_pile": [], "hand_levels": {}, "blinds": [],
                "current_blind": null, "shop": null, "open_pack": [], "vouchers": [], "tags": [],
                "round_targets": {"ancient_suit": null, "castle_suit": null, "idol": null, "mail_rank": null},
                "used_jokers": [], "pool_flags": [], "banned_keys": [],
                "shop_rates": {"joker": 20.0, "tarot": 4.0, "planet": 4.0, "spectral": 0.0, "playing_card": 0.0, "slots": 2},
                "snapshot": {"path": "x", "live": false, "age_secs": null, "caveats": []}
            }"#)
            .unwrap();
            r.hand = balatro_advisor::model::Card::parse_list(hand).unwrap();
            r.forced_selection = forced.to_vec();
            r
        };
        let kept = fingerprint(&run("AS KH 2C 2C", &[2]));
        assert_eq!(kept, fingerprint(&run("2C AS 2C KH", &[2])));
        assert_eq!(kept, fingerprint(&run("2C AS 2C KH", &[0])), "the other of two alike");
        assert_ne!(kept, fingerprint(&run("2C AS 2C KH", &[1])));
        assert_ne!(kept, fingerprint(&run("2C AS 2C KH", &[])));
    }
}
