//! The history check's judge (D12): for each saved state whose Best play pick moved between
//! two runs of `history_picks.rs` (before and after a change), the new pick against the old, both
//! named (`advise::Options::judge`, `judge_first`: the oracle makes the policy's decisions that
//! aren't a win on the table; the valuation, the engine, the finish and consumable use are this
//! code's own, so a change to those is half judging itself: read the verdicts with that in mind).
//! It runs on any code, the base's or the change's, and at seeds of its own (`BAV_JUDGE_SEEDS`,
//! default 44,45), never the picks' (42): the values a judge plays on (the round's goals, a
//! consumable's target and the deck it leaves) carry the noise of the seed they're worked out
//! at, a pick made at that seed won on that noise, and a judge there leans to it (H89: at a
//! pick's own seed, 32 pairs read for that side against 16; docs/design-history.md H91). A
//! verdict stands where every seed gives it, else it's unclear: one seed's ± counts its rounds,
//! not that noise, so this is a heuristic that cuts false verdicts, not a bound on them (a pair
//! whose values' noise is large can read clearly the same way at both seeds by chance). A
//! consumable a pick uses first goes on the cards the judge's analysis chooses at that seed, one
//! target for every move using it, not the pick's own: each row says where it went at each
//! seed, and seeds that chose differently (or whose choice isn't among the moves shown) judged
//! different moves (unclear). Where both seeds agree on the cards, that is still one target for
//! both picks: it misjudges a pick made on another, and a pick using the consumable against one
//! that doesn't keeps the lean of a target chosen and then played on by the same values, at both
//! seeds alike (the queue's "The history judge plays each pick's own consumable target"). It runs on the
//! code given; for a change to the valuation or the simulated player, whose verdicts half judge
//! themselves, a verdict that decides the change can be read on the base's code too (a
//! `git worktree`, the same two picks files). Optional on purpose: where the change values something
//! the base gives no worth (keeping a tarot, 5423f8f), the base's judge can disagree only for lack of the
//! fix, so its WORSE is a reason to look, not a verdict. A pick made at a limit (`BAV_DEADLINE`) goes in `BAV_PICKS_BEFORE`, judged
//! against waiting. Slow (a quick pass a seed a moved pick); prints. Run on the change:
//! `BAV_PICKS_BEFORE=/tmp/before BAV_PICKS_AFTER=/tmp/after cargo test --release --test
//! history -- --ignored history_judge --nocapture` (the same `BAV_SAMPLE`/`BAV_ONLY`/`BAV_HOLDS`
//! as the picks, on the same UTC day: the sample leaves out that day's states, but `BAV_SAMPLE=0`
//! takes them too, so states saved between the two runs show as "only after"; `BAV_JUDGE_ROUNDS`,
//! default 400, a seed). A pick moves when the cards' places in your hand
//! change (a new arrangement of the same cards isn't a move), or, with a consumable used first,
//! the cards it changes or adds. Worst first: BETTER / WORSE: at every seed clearly apart and by
//! more than the search's tie margin (`advise::TIE_MARGIN`); tie: within it both ways at every
//! seed; unclear: the rest; ?: can't be judged at some seed (a consumable's old target can't be
//! rebuilt, or the move isn't one there: a move using a consumable is found among the moves at
//! one seed and not another), the other seeds' readings shown; LOST: the change lost the pick. Every WORSE, unclear, ? and LOST is
//! worth a look.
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
//! judged against the old one at the judge's seeds as above. It shares `value::Ahead`, the simulated player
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
use history_picks::{name, states};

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

/// The consumable a pick uses first, by name ("[Death]", "[sell Egg, Death]"; none for "[sell
/// Egg]" alone)
fn used(p: &Pick) -> Option<&str> {
    let first = p.0.split_once(" [")?.1.strip_suffix(']')?;
    let u = if first.starts_with("sell ") { first.split_once(", ")?.1 } else { first };
    (!u.is_empty()).then_some(u)
}

/// The cards the analysis put a consumable on (`PlayOption::use_targets`: one target a consumable
/// for every move that uses it first), "A → B" where the first becomes a copy of the second
fn target_of(bp: &advise::PlayAdvice, name: &str) -> Option<String> {
    let t = std::iter::once((bp.use_first.as_deref(), bp.use_targets.as_ref())).chain(bp.alternatives.iter().map(|o| (o.use_first.as_deref(), o.use_targets.as_ref()))).find(|(u, t)| *u == Some(name) && t.is_some())?.1?;
    Some(t.cards.join(if t.ordered { " → " } else { ", " }))
}

/// A consumable that goes on cards in your hand (its center's `max_highlighted`: The Empress,
/// Death...), by name
fn goes_on_cards(name: &str) -> bool {
    GameData::bundled().centers.iter().any(|c| c.name == name && c.config.get("max_highlighted").is_some())
}

/// The history judge's seeds (`BAV_JUDGE_SEEDS`), neither the picks' own (42, the default) nor
/// the seed H89 and H91 made the noise yardstick's picks at (43)
const JUDGE_SEEDS: [u64; 2] = [44, 45];

/// For each state whose pick moved between `$BAV_PICKS_BEFORE` and `$BAV_PICKS_AFTER`: the
/// new pick against the old, judged by the oracle at each of the judge's seeds
/// (`advise::Options::judge`, `judge_first`), worst first.
#[test]
#[ignore]
fn history_judge() {
    let _run = history_picks::stamp::start("history_judge", None);
    let (Ok(before), Ok(after)) = (std::env::var("BAV_PICKS_BEFORE"), std::env::var("BAV_PICKS_AFTER")) else { panic!("set BAV_PICKS_BEFORE and BAV_PICKS_AFTER") };
    let rounds: usize = std::env::var("BAV_JUDGE_ROUNDS").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let chain: usize = std::env::var("BAV_JUDGE_CHAIN").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
    // the judge's own seeds, none the picks' (`history_picks` picks at the default's): the
    // picks are named, the new judged against the old, once at each (H91)
    let seeds: Vec<u64> = std::env::var("BAV_JUDGE_SEEDS").ok().map_or(JUDGE_SEEDS.to_vec(), |s| s.split(',').map(|x| x.trim().parse().expect("BAV_JUDGE_SEEDS: numbers")).collect());
    // (a placebo's picks made at `BAV_SEED` take it here too: no judge at the picks' own seed)
    let picks_seed: Vec<u64> = std::iter::once(advise::Options::default().seed).chain(std::env::var("BAV_SEED").ok().and_then(|s| s.parse().ok())).collect();
    assert!(!seeds.is_empty() && !seeds.iter().any(|s| picks_seed.contains(s)), "BAV_JUDGE_SEEDS: one or more seeds, none the picks' own ({picks_seed:?})");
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
        let today = if consumable(old) || consumable(new) { " (its consumable's target as the code now chooses it)" } else { "" };
        let Some(p) = by_name.get(*k) else {
            *count.entry("state gone").or_default() += 1;
            rows.push((f64::NEG_INFINITY, format!("GONE    {line}: the state isn't in the history now")));
            continue;
        };
        let run = save::load(p, GameData::bundled()).unwrap();
        // at each of the judge's seeds, the new pick's worth over the old one's (the quick pass;
        // through the ante the full analysis), or which pick can't be judged
        let mut at: Vec<(u64, f64, f64, Option<f64>)> = vec![];
        // per seed: the targets its consumables went on (the judge's own choice at that seed,
        // one for every move using that consumable: not the pick's own, H91), and which pick it
        // couldn't judge
        let mut targets: Vec<String> = vec![];
        let mut unjudged: Vec<(u64, &str)> = vec![];
        let mut hidden: Vec<u64> = vec![];
        for &seed in &seeds {
            let judge = vec![old.0.clone(), new.0.clone()];
            let opts = if chain > 0 {
                advise::Options { judge, judge_rounds: rounds, judge_chain: chain, seed, ..Default::default() }
            } else {
                advise::Options { quick: true, judge, judge_rounds: rounds, judge_first: true, seed, ..Default::default() }
            };
            let bp = advise::analyze(&run, GameData::bundled(), None, &opts).best_play.unwrap();
            let mut names: Vec<&str> = [used(old), used(new)].into_iter().flatten().collect();
            names.dedup();
            // (one that goes on cards whose target isn't among the moves shown: "not shown", and
            // no verdict, since the seeds may have put it on different cards)
            for u in &names {
                if goes_on_cards(u) && target_of(&bp, u).is_none() {
                    hidden.push(seed);
                }
            }
            targets.push(names.into_iter().map(|u| format!("{u} on {}", target_of(&bp, u).unwrap_or_else(|| if goes_on_cards(u) { "cards not shown".into() } else { "nothing".into() }))).collect::<Vec<_>>().join(", "));
            match (bp.judged.first().map(|j| j.1), bp.judged.get(1)) {
                (Some(Some(_)), Some((_, Some((d, se)), apart))) => at.push((seed, *d, *se, *apart)),
                (old_ok, _) => unjudged.push((seed, if matches!(old_ok, Some(Some(_))) { "new" } else { "old" })),
            }
        }
        let on = |seed: u64| targets.get(seeds.iter().position(|s| *s == seed).unwrap_or(0)).filter(|t| !t.is_empty()).map_or(String::new(), |t| format!(", {t}"));
        let shown: Vec<String> = at
            .iter()
            .map(|&(seed, d, se, apart)| format!("{:+.2}% ± {:.2}% (seed {seed}{}{})", 100.0 * d, 100.0 * se, on(seed), apart.map_or(String::new(), |a| format!(", marks apart in {:.0}% of the rounds both won", 100.0 * a))))
            .collect();
        if !unjudged.is_empty() {
            *count.entry("unjudged").or_default() += 1;
            let why: Vec<String> = unjudged.iter().map(|(seed, which)| format!("the {which} pick isn't a move that can be judged at seed {seed}")).collect();
            let rest = if shown.is_empty() { String::new() } else { format!("; {}", shown.join(", ")) };
            rows.push((f64::NEG_INFINITY, format!("?       {line}: {}{rest}", why.join(", "))));
            continue;
        }
        // a verdict where every seed gives it: one seed's ± counts its rounds, not the noise in
        // the values it plays on (two seeds agree in sign on about half the pairs, H91)
        let tie = advise::TIE_MARGIN;
        let one = |gain: f64, se: f64| {
            if gain + 2.0 * se < 0.0 && gain < -tie {
                "WORSE"
            } else if gain - 2.0 * se > 0.0 && gain > tie {
                "BETTER"
            } else if gain - 2.0 * se >= -tie && gain + 2.0 * se <= tie {
                "tie"
            } else {
                "unclear"
            }
        };
        let each: Vec<&str> = at.iter().map(|&(_, d, se, _)| one(d, se)).collect();
        // seeds that put a consumable on different cards judged different moves: no verdict
        let apart = targets.iter().any(|t| *t != targets[0]) || !hidden.is_empty();
        let verdict = if !apart && each.iter().all(|v| *v == each[0]) { each[0] } else { "unclear" };
        *count.entry(verdict).or_default() += 1;
        let gain = at.iter().map(|a| a.1).sum::<f64>() / at.len() as f64;
        let apart = if !hidden.is_empty() {
            " (a consumable's cards aren't among the moves shown: the seeds may have judged different moves)"
        } else if apart {
            " (the seeds put a consumable on different cards: different moves)"
        } else {
            ""
        };
        rows.push((gain, format!("{verdict:7} {line}: {}{apart}{today}", shown.join(", "))));
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, r) in &rows {
        println!("{r}");
    }
    println!("moved {}: {}", moved.len(), count.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
}
