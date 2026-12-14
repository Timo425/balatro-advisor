//! Gap 37's measurement, kept to run again: what an order chosen for each hand adds over one
//! order for the round, on the saved states played in a blind (`BAV_HISTORY`, else the live
//! page's folder). For each state with 2-6 jokers whose place can change a score
//! (`advise::place_matters`), every order of those jokers is scored by the simulated player's
//! best play for the hand held (`sim::best_play`, which takes the engine's per-hand copy moves:
//! `engine::score`'s `copy_arrangements`). States are grouped by run and joker set; the group's
//! one order is the one whose scores, each as a share of its state's best, sum highest. Prints
//! per group: the states where the hand's own best order beats that one order (by over 0.1%),
//! where it wins the hand (the chips still needed) and that one order doesn't, and where it wins
//! it and the row as it sat doesn't. Slow on boards with many such jokers (6! orders a state):
//! `cargo test --release --test joker_order_moments -- --ignored --nocapture` (`BAV_ONLY=<seed>`
//! for one run's states).
use balatro_advisor::{advise::place_matters, calibration, data::GameData, engine::Board, save, sim};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

fn perms(v: &[usize]) -> Vec<Vec<usize>> {
    if v.is_empty() {
        return vec![vec![]];
    }
    let mut out = vec![];
    for p in perms(&v[1..]) {
        for i in 0..=p.len() {
            let mut q = p.clone();
            q.insert(i, v[0]);
            out.push(q);
        }
    }
    out
}

struct Seen {
    name: String,
    scores: Vec<f64>,
    sit: f64,
    need: f64,
}

#[test]
#[ignore]
fn joker_order_moments() {
    let dir = std::env::var_os("BAV_HISTORY").map(PathBuf::from).or_else(|| calibration::default_dir().map(|d| d.join("history"))).expect("no history folder");
    let only: Vec<String> = std::env::var("BAV_ONLY").map(|s| s.split(',').map(str::to_string).collect()).unwrap_or_default();
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("history folder")
        .flatten()
        .filter(|e| only.is_empty() || only.iter().any(|o| e.file_name().to_string_lossy() == *o))
        .flat_map(|e| std::fs::read_dir(e.path()).into_iter().flatten().flatten().map(|f| f.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "jkr"))
        .collect();
    files.sort();
    let data = GameData::bundled();
    let next = Mutex::new(0usize);
    let groups: Mutex<BTreeMap<String, Vec<Seen>>> = Mutex::new(BTreeMap::new());
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| loop {
                let i = {
                    let mut n = next.lock().unwrap();
                    *n += 1;
                    *n - 1
                };
                let Some(f) = files.get(i) else { break };
                let Ok(s) = save::load(f, data) else { continue };
                if s.blind_in_play().is_none() || s.hand.is_empty() {
                    continue;
                }
                let b0 = Board::from_run(&s, data);
                let movable: Vec<usize> = (0..b0.jokers.len()).filter(|&k| place_matters(&b0.jokers, k)).collect();
                if movable.len() < 2 || movable.len() > 6 {
                    continue;
                }
                let need = s.current_blind.as_ref().map_or(0.0, |c| c.target - c.scored);
                let ps = perms(&movable);
                let mut scores = vec![];
                let mut sit = 0.0;
                for p in &ps {
                    let mut b = b0.clone();
                    for (slot, &j) in movable.iter().zip(p) {
                        b.jokers[*slot] = b0.jokers[j].clone();
                    }
                    let v = sim::best_play(&b, &s.hand).map_or(0.0, |pl| pl.mean);
                    if *p == movable {
                        sit = v;
                    }
                    scores.push(v);
                }
                let mut keys: Vec<String> = b0.jokers.iter().map(|j| j.key.clone()).collect();
                keys.sort();
                let seed = f.parent().and_then(|d| d.file_name()).map_or(String::new(), |d| d.to_string_lossy().to_string());
                let name = f.file_name().map_or(String::new(), |d| d.to_string_lossy().to_string());
                groups.lock().unwrap().entry(format!("{seed} {}", keys.join(","))).or_default().push(Seen { name, scores, sit, need });
            });
        }
    });
    let (mut states, mut lossy_all, mut fixed_all, mut sit_all) = (0, 0, 0, 0);
    for (g, mut v) in groups.into_inner().unwrap() {
        v.sort_by(|a, b| a.name.cmp(&b.name));
        let n = v[0].scores.len();
        let share = |o: usize| v.iter().map(|x| x.scores[o] / x.scores.iter().cloned().fold(1e-9, f64::max)).sum::<f64>();
        let fixed = (0..n).max_by(|&a, &b| share(a).total_cmp(&share(b))).unwrap();
        let (mut lossy, mut flips_fixed, mut flips_sit) = (0, 0, 0);
        for x in &v {
            let best = x.scores.iter().cloned().fold(0.0, f64::max);
            let fx = x.scores[fixed];
            lossy += (fx < best * 0.999) as usize;
            flips_fixed += (fx < x.need && best >= x.need) as usize;
            flips_sit += (x.sit < x.need && best >= x.need) as usize;
        }
        println!("{g}: {} states; the hand's own order beats the one order on {lossy}, wins the hand where it doesn't on {flips_fixed}, where the row as it sat doesn't on {flips_sit}", v.len());
        states += v.len();
        lossy_all += lossy;
        fixed_all += flips_fixed;
        sit_all += flips_sit;
    }
    println!("all: {states} states; the hand's own order beats the one order on {lossy_all}, wins the hand where it doesn't on {fixed_all}, where the row as it sat doesn't on {sit_all}");
}
