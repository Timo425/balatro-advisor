//! The history check's judge (D12): for each saved state whose Best play pick moved between
//! two runs of `history_picks.rs` (before and after a change), the old pick against the new
//! one: the yardstick is this code's own pick, made with no time limit, so "after" must be this
//! code without one; a pick made at a limit (`BAV_DEADLINE`) goes in `BAV_PICKS_BEFORE`, judged
//! against waiting (`advise::Options::judge`: the oracle makes the policy's decisions that aren't a win on
//! the table; the valuation, the engine, the finish and consumable use are the code's own, so
//! a change to those is half judging itself: read the verdicts with that in mind). Slow;
//! prints. Run on the change:
//! `BAV_PICKS_BEFORE=/tmp/before BAV_PICKS_AFTER=/tmp/after cargo test --release --test
//! history -- --ignored history_judge --nocapture` (the same `BAV_SAMPLE`/`BAV_ONLY`/`BAV_HOLDS`
//! as the picks, on the same UTC day: the sample leaves out that day's states, but `BAV_SAMPLE=0`
//! takes them too, so states saved between the two runs show as "only after"; `BAV_JUDGE_ROUNDS`,
//! default 400). A pick moves when the cards' places in your hand
//! change (a new arrangement of the same cards isn't a move), or, with a consumable used first,
//! the cards it changes or adds. Worst first: BETTER / WORSE: clearly apart and by more than
//! the search's tie margin (`advise::TIE_MARGIN`); tie: within it both ways; unclear: neither;
//! ?: can't be judged (a consumable's old target can't be rebuilt, or the move isn't one now);
//! LOST: the change lost the pick. Every WORSE, unclear, ? and LOST is worth a look.
//!
//! Through the ante (`BAV_JUDGE_CHAIN=n`, e.g. 8): for a Small or Big Blind pick whose cost lies
//! in the blinds after it (The Pillar debuffs the cards played this ante, gap 15; a pick in the
//! boss has no blind ahead, and is judged as the round goals judge it). Each pick's
//! round, once won, is played on from the board it ends on (its jokers as it left them, the
//! cards it played marked) through this ante's blinds still ahead, on `n` chained runs a round
//! carrying the shops' find, paired across the two picks (`advise::Options::judge_chain`,
//! `value::Ahead::through`); its long-run value by Ante 8 and what its money and planets add
//! ahead stay the round goals'. Run on the full analysis (not the quick pass), so the blinds
//! ahead carry the shops before them as Best play's full pass counts them; the new pick is
//! judged against the old one directly, so the code's own pick isn't the yardstick and the
//! judge runs on any code, one without the change included, read as always (`BAV_PICKS_BEFORE`
//! the base's picks, `BAV_PICKS_AFTER` the change's). It shares `value::Ahead`, the simulated player
//! and the engine with the advice: it tests whether a cost read per card is right where the
//! runs play it, not whether the player plays to the cost or whether `Ahead` is right. The rest
//! of each pick's round is played by a player that doesn't weigh the cost (the oracle on the
//! round goals), so a pick that keeps a card out of this hand gains nothing in the rounds where
//! a later hand plays it anyway: each verdict says in what share of the rounds both won the two
//! boards marked different cards (none: it can't speak to the cost). Stops at this ante's boss:
//! the board The Pillar's round leaves (a joker's growth spent there, its money) isn't valued,
//! the next ante is the round goals' long-run value.

#[path = "history_picks.rs"]
mod history_picks;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use balatro_advisor::{advise, data::GameData, save};
use history_picks::{by_positions, name, states};

/// A pick: by positions in your hand ("action p,q,r [use first]", or "none", "load error"), and
/// as shown
type Pick = (String, String);

/// Each state's pick
fn picks(dir: &str) -> BTreeMap<String, Pick> {
    let text = std::fs::read_to_string(Path::new(dir).join("picks.tsv")).unwrap_or_else(|e| panic!("{dir}/picks.tsv: {e}"));
    text.lines()
        .filter_map(|l| {
            let mut f = l.splitn(3, '\t');
            Some((f.next()?.to_string(), (f.next()?.to_string(), f.next()?.to_string())))
        })
        .collect()
}

/// The cards a pick shows, in any order
fn cards_of(shown: &str) -> String {
    let mut v: Vec<&str> = shown.split_whitespace().collect();
    v.sort();
    v.join(" ")
}

/// For each state whose pick moved between `$BAV_PICKS_BEFORE` and `$BAV_PICKS_AFTER`: the
/// old pick against this code's own (the new one, when "after" is this code with no time limit),
/// judged by the oracle (`advise::Options::judge`), worst first.
#[test]
#[ignore]
fn history_judge() {
    let _run = history_picks::stamp::start("history_judge", None);
    let (Ok(before), Ok(after)) = (std::env::var("BAV_PICKS_BEFORE"), std::env::var("BAV_PICKS_AFTER")) else { panic!("set BAV_PICKS_BEFORE and BAV_PICKS_AFTER") };
    let rounds: usize = std::env::var("BAV_JUDGE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let chain: usize = std::env::var("BAV_JUDGE_CHAIN").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    let (before, after) = (picks(&before), picks(&after));
    let by_name: BTreeMap<String, PathBuf> = states().into_iter().map(|p| (name(&p), p)).collect();
    // a consumable used first: a first step that isn't only a joker sold ("[sell X]", Verdant
    // Leaf: its sale is rebuilt by name; "[sell X, Y]" sells then uses Y)
    let consumable = |p: &Pick| p.0.split_once(" [").and_then(|(_, f)| f.strip_suffix(']')).is_some_and(|f| !f.is_empty() && (!f.starts_with("sell ") || f.contains(", ")));
    let moved: Vec<(&String, &Pick, &Pick)> = after
        .iter()
        .filter_map(|(k, new)| before.get(k).filter(|old| old.0 != new.0 || (consumable(old) && cards_of(&old.1) != cards_of(&new.1))).map(|old| (k, old, new)))
        .collect();
    let only = |a: &BTreeMap<String, Pick>, b: &BTreeMap<String, Pick>| a.keys().filter(|k| !b.contains_key(*k)).cloned().collect::<Vec<_>>();
    let (only_before, only_after) = (only(&before, &after), only(&after, &before));
    println!("{} states in both, {} picks moved; only before: {} {:?}; only after: {} {:?}", after.keys().filter(|k| before.contains_key(*k)).count(), moved.len(), only_before.len(), only_before.iter().take(5).collect::<Vec<_>>(), only_after.len(), only_after.iter().take(5).collect::<Vec<_>>());
    let mut rows: Vec<(f64, String)> = vec![];
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for (k, old, new) in &moved {
        let line = format!("{k}: {} -> {}", old.1, new.1);
        let lost = matches!(new.0.as_str(), "none" | "load error");
        if lost || matches!(old.0.as_str(), "none" | "load error") || old.0 == new.0 {
            let (verdict, why) = if lost {
                ("LOST", "the change lost the pick")
            } else if old.0 == new.0 {
                ("?", "the same move with a consumable whose target or added cards changed: the old one can't be rebuilt")
            } else {
                ("new", "a pick where there was none")
            };
            *count.entry(verdict).or_default() += 1;
            rows.push((f64::NEG_INFINITY, format!("{verdict:7} {line}: {why}")));
            continue;
        }
        let today = if consumable(old) || (chain > 0 && consumable(new)) { " (its consumable's target as the code now chooses it)" } else { "" };
        let Some(p) = by_name.get(*k) else {
            *count.entry("state gone").or_default() += 1;
            rows.push((f64::NEG_INFINITY, format!("GONE    {line}: the state isn't in the history now")));
            continue;
        };
        let run = save::load(p, GameData::bundled()).unwrap();
        // through the ante: both picks named, the new judged against the old (the full analysis)
        let opts = if chain > 0 {
            advise::Options { judge: vec![old.0.clone(), new.0.clone()], judge_rounds: rounds, judge_chain: chain, ..Default::default() }
        } else {
            advise::Options { quick: true, judge: vec![old.0.clone()], judge_rounds: rounds, ..Default::default() }
        };
        let bp = advise::analyze(&run, GameData::bundled(), None, &opts).best_play.unwrap();
        let note = if chain > 0 || by_positions(&bp) == new.0 { String::new() } else { format!(" (this code picks {}: not the code \"after\" was made on)", by_positions(&bp)) };
        // (the yardstick is this code's pick: an old pick that is it measures nothing)
        if chain == 0 && by_positions(&bp) == old.0 {
            *count.entry("judged against itself").or_default() += 1;
            rows.push((f64::NEG_INFINITY, format!("self    {line}: the old pick is this code's own pick: judged against itself, not a measurement{note}")));
            continue;
        }
        let judged = if chain > 0 { bp.judged.get(1).filter(|_| bp.judged[0].1.is_some()) } else { bp.judged.first() };
        let Some((_, Some((d, se)), apart)) = judged.cloned() else {
            // (through the ante the new pick is named too: say which can't be judged)
            let which = if chain > 0 && bp.judged.first().is_some_and(|j| j.1.is_some()) { "new" } else { "old" };
            *count.entry("unjudged").or_default() += 1;
            rows.push((f64::NEG_INFINITY, format!("?       {line}: the {which} pick isn't a move that can be judged now{note}")));
            continue;
        };
        // against the pick, the old pick's worth over the new one's, so the new pick's gain is
        // its negative; through the ante, the new one's over the old one's
        let (gain, tie) = (if chain > 0 { d } else { -d }, advise::TIE_MARGIN);
        let verdict = if gain + 2.0 * se < 0.0 && gain < -tie {
            "WORSE"
        } else if gain - 2.0 * se > 0.0 && gain > tie {
            "BETTER"
        } else if gain - 2.0 * se >= -tie && gain + 2.0 * se <= tie {
            "tie"
        } else {
            "unclear"
        };
        *count.entry(verdict).or_default() += 1;
        // through the ante: how often the two lines left The Pillar different cards to debuff
        let apart = apart.map_or(String::new(), |a| format!(" (marks apart in {:.0}% of the rounds both won)", 100.0 * a));
        rows.push((gain, format!("{verdict:7} {line}: {:+.2}% ± {:.2}%{apart}{note}{today}", 100.0 * gain, 100.0 * se)));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, r) in &rows {
        println!("{r}");
    }
    println!("moved {}: {}", moved.len(), count.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
}
