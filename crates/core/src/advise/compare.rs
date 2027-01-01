//! **Noise**: choosing between options whose values come from simulation. Every option is
//! sampled on the same draws (round i draws the same cards whatever the option), in batches
//! that double, each batch on fresh rounds: an option clearly worse than the leader (paired
//! difference, 95%; where a round can be lost outright, also past what a rare round not yet
//! seen could make up) stops, one provably as good (within `EQUAL` of the leader's value) is a
//! tie and stops, the rest go on, up to `MAX` rounds. Simulation goes where options are
//! close, and what can't be told apart is reported as a tie, never ranked by noise.
//!
//! When more options are still undecided than the budget allows (`budget`, by rounds done),
//! those least shown worse than the leader stay (the bound "clearly worse" uses: an option
//! whose rounds differ more from the leader's is less shown worse than a steady one just as
//! far behind), on exact ties by value, then a secondary value (e.g. points toward the target,
//! which still separates options in a round you almost always lose). That cut is a budget
//! limit, not a finding: those options aren't reported as worse or as ties.
//!
//! A tie is with the leader of its batch. If that leader is later found clearly worse, so is
//! what tied with it: a tie only stands when it leads, through ties, to the final leader.
//!
//! An analysis with a deadline (`progress`) ends the race once it's past: between batches, or
//! inside one at the last round every option still in has (a race sampled by round, its first
//! batch too: every option keeps at least its first piece of it) or at the batch before (one
//! sampled by range, never before every option has its first batch). The leader so far stands; the options still in are `still`: not decided, neither ties nor
//! undecided at the cap, ordered by their estimate below the leader (`Race::timed_out` says so:
//! the leader so far, not decided).

use crate::progress::par_map_split;

/// The most rounds an option gets by default, and how close (as a share of the leader's value) counts
/// as equally good.
pub(super) const MAX: usize = 3200;
pub const EQUAL: f64 = 0.01;
pub(super) struct Race<T> {
    /// Each option's samples (as many as it got)
    pub samples: Vec<Vec<T>>,
    pub leader: usize,
    /// Shown to be as good as the leader (within `EQUAL`)
    pub tied: Vec<bool>,
    /// Still in at the round cap: neither worse nor shown equal. Every caller reports these
    /// as ties (as good as far as these rounds can tell), never ranks them by noise
    pub undecided: Vec<bool>,
    /// How each option that stopped left: the rounds done then, and why ("worse", "equal" or
    /// "budget": cut to keep the race's cost, not a finding)
    pub left: Vec<Option<(usize, &'static str)>>,
    /// Ended at the analysis' deadline after this many rounds (the most any option got): the
    /// leader so far, those still in `still`
    pub timed_out: Option<usize>,
    /// Still in when the race ended at the deadline: not decided, neither shown as good nor
    /// undecided at the cap (a caller doesn't report them as ties)
    pub still: Vec<bool>,
}

impl<T> Race<T> {
    /// What a race ended at the deadline says, for the analysis' `time_limit` (`progress::note`):
    /// `what` names the race
    pub(super) fn note_time_up(&self, what: &str) {
        if let Some(n) = self.timed_out {
            let still = self.still.iter().filter(|u| **u).count();
            crate::progress::note(format!(
                "{what}: stopped at {} after {n} rounds, the leader so far{} (not decided)",
                crate::progress::limit_words(),
                if still > 0 { format!(", {still} other{} still in", if still == 1 { "" } else { "s" }) } else { String::new() }
            ));
        }
    }
}

/// Whether `a` is clearly better than `b` on the rounds both were sampled on (paired, 95%;
/// rounds of a graded measure, none lost outright: see `paired`)
pub(super) fn clearly_better(a: &[f64], b: &[f64]) -> bool {
    let k = a.len().min(b.len());
    k > 1 && paired(&a[..k], &b[..k], 1.0, false).0 > 0.0
}

/// Whether `a` is clearly better than `b` on multiplicative round scores (paired, 95%): the mean
/// is higher and the paired log-ratios (`ln(a/b)`) are clearly above 0, so a heavy-tailed board's
/// score spread doesn't hide a steady multiplicative gain
pub(super) fn clearly_better_ratio(a: &[f64], b: &[f64]) -> bool {
    let k = a.len().min(b.len());
    if k <= 1 {
        return false;
    }
    let ma = a[..k].iter().sum::<f64>() / k as f64;
    let mb = b[..k].iter().sum::<f64>() / k as f64;
    if !ma.is_finite() || !mb.is_finite() || ma <= mb {
        return false;
    }
    let la: Vec<f64> = a[..k].iter().map(|x| x.max(1.0).ln()).collect();
    let lb: Vec<f64> = b[..k].iter().map(|x| x.max(1.0).ln()).collect();
    clearly_better(&la, &lb)
}

/// The mean of `d` and its standard error
fn mean_se(d: &[f64]) -> (f64, f64) {
    let k = d.len() as f64;
    let m = d.iter().sum::<f64>() / k;
    (m, (d.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (k - 1.0).max(1.0) / k).sqrt())
}

/// How far `a` is shown better than `b` on the same draws (`better_by`: above 0 is clearly
/// better, paired difference, 95%), and whether they're provably within `EQUAL` (as a share of `scale`) of each other. Equal always
/// needs enough rounds (better too, where a round can be lost outright: below): a round where
/// the two part ways (one wins, the other loses) can be rare and worth up to the largest value
/// seen in a round, and when none has turned up in n rounds it may still happen up to 3 in n
/// (95%, the rule of three), so the rounds not yet seen could still move the difference by
/// 3 · largest / n. Equal needs that within
/// `EQUAL` · scale: about 300 rounds when a round is worth about the leader's value, many
/// more for a round you usually lose (a small leader's value). With every round seen worth
/// nothing (a round you rarely win, none won yet) nothing is shown equal: the round that would
/// part them could be worth anything.
///
/// `lost_outright`: a round can be lost outright (worth 0, as Best play's are), so the round
/// where they part ways is a jump worth up to the largest round value. Better then counts one
/// such round in `b`'s favour as if it had happened: with no spread in the rounds seen, that
/// asks for a difference past about 3 · largest / n (the rule of three), so a steady small edge
/// (say money) isn't a finding on a few rounds; once real parting rounds are in, their spread
/// is in the test and the extra round matters less. A graded measure (a deck's score ratio,
/// no such jump) is tested as it is.
fn paired(a: &[f64], b: &[f64], scale: f64, lost_outright: bool) -> (f64, bool) {
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let k = d.len() as f64;
    let (m, se) = mean_se(&d);
    let largest = a.iter().chain(b).fold(0.0f64, |x, y| x.max(y.abs()));
    (better_by(a, b, lost_outright), largest > 0.0 && 3.0 * largest <= k * EQUAL * scale && m.abs() + 2.0 * se < EQUAL * scale)
}

/// Whether `a` reads below `b` on the same draws, however little (paired difference, 95%): between
/// two shown as good (`paired`), one a steady small step under the other
pub(super) fn dips_below(a: &[f64], b: &[f64]) -> bool {
    let d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    let (m, se) = mean_se(&d);
    d.len() > 1 && m + 2.0 * se < 0.0
}

/// What each of `n` options is worth on rounds `0..all`, those that can't be the best stopped at
/// `first` (the search reference's moves, `play.rs`), and which were: one more than `EQUAL` of the
/// best's value below the best of those first rounds, paired, with four standard errors to spare
/// and the round not yet seen counted for it (`better_by`'s: a rare round the best loses). A
/// stopped one reads as that best on every round plus their paired difference on the first, never
/// its own mean on them (they can be lucky), so it never passes that best. It can still read above
/// another option played on every round.
pub(super) fn means_stopping<F: Fn(usize, std::ops::Range<usize>) -> Vec<f64> + Sync>(n: usize, first: usize, all: usize, values: F) -> (Vec<f64>, Vec<bool>) {
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let idx: Vec<usize> = (0..n).collect();
    let head = super::par_map(&idx, |&c| values(c, 0..first));
    let Some(best) = (0..n).max_by(|&x, &y| mean(&head[x]).total_cmp(&mean(&head[y]))) else { return (vec![], vec![]) };
    let below = |c: usize| head[c].iter().zip(&head[best]).map(|(x, y)| x - y).collect::<Vec<f64>>();
    let stopped: Vec<bool> = (0..n)
        .map(|c| {
            let mut d = below(c);
            d.push(head[c].iter().chain(&head[best]).fold(0.0f64, |x, y| x.max(y.abs())));
            let (m, se) = mean_se(&d);
            m + 4.0 * se < -EQUAL * mean(&head[best])
        })
        .collect();
    let full = super::par_map(&idx, |&c| if stopped[c] { 0.0 } else { mean(&[&head[c][..], &values(c, first..all)[..]].concat()) });
    ((0..n).map(|c| if stopped[c] { full[best] + mean(&below(c)) } else { full[c] }).collect(), stopped)
}

/// How far `a` is shown better than `b` (`paired`'s test: the paired difference less 2
/// standard errors, with the round not yet seen counted in `b`'s favour where a round can be
/// lost outright): above 0 is clearly better
pub(super) fn better_by(a: &[f64], b: &[f64], lost_outright: bool) -> f64 {
    let mut d: Vec<f64> = a.iter().zip(b).map(|(x, y)| x - y).collect();
    if lost_outright {
        d.push(-a.iter().chain(b).fold(0.0f64, |x, y| x.max(y.abs())));
    }
    let (m, se) = mean_se(&d);
    m - 2.0 * se
}

/// What an estimate's own samples say of its error, where it isn't a mean of rounds but worked
/// out from several (the shop ranking's measure: `advise` `rank_options`): for each set of
/// simulated rounds it rests on (`parts`: which set, then each round's influence on the
/// estimate as a share of it: its slope on that set's mean × the round's distance from the
/// mean ÷ the rounds, over the estimate), so the estimate's variance is the sum of the squares
/// (× the estimate squared). Round i of a set is the same draw for
/// every option, so two options' influences pair up round by round (`apart`): what both owe to
/// the same lucky round cancels, as in `paired`.
#[derive(Debug, Clone, Default)]
pub struct Noise {
    /// (the set, each round's influence: read with the estimate's slope were its luck good,
    /// the truth below it, and were it bad; then the first as it is before a floor the estimate is
    /// read at cuts its fall short, which tells whose luck it is: `add_cut`)
    pub parts: Vec<(u8, Vec<[f64; 3]>)>,
}

impl Noise {
    /// `rounds`' influence on an estimate whose slope on their mean is `slope` (below the
    /// mean, above it: the same where the estimate is a straight line in it): one more part
    /// (added to the part of the same set, round by round, when there is one)
    pub(super) fn add(&mut self, set: u8, slope: (f64, f64), rounds: impl ExactSizeIterator<Item = f64>) {
        self.add_cut(set, (slope.0, slope.1, slope.0), rounds);
    }

    /// `add` for an estimate read no lower than at a floor: `slope`'s third is its slope below the
    /// mean were there no floor. At the floor it can't fall, but it was the same rounds that put
    /// it there, so how far it shares its luck with another is told by that one (`over`)
    pub(super) fn add_cut(&mut self, set: u8, slope: (f64, f64, f64), rounds: impl ExactSizeIterator<Item = f64>) {
        let n = rounds.len().max(1) as f64;
        let x: Vec<f64> = rounds.collect();
        let mean = x.iter().sum::<f64>() / n;
        let at = match self.parts.iter().position(|p| p.0 == set) {
            Some(at) => at,
            None => {
                self.parts.push((set, vec![]));
                self.parts.len() - 1
            }
        };
        let part = &mut self.parts[at].1;
        if part.len() < x.len() {
            part.resize(x.len(), [0.0; 3]);
        }
        for (p, v) in part.iter_mut().zip(&x) {
            p[0] += slope.0 * (v - mean) / n;
            p[1] += slope.1 * (v - mean) / n;
            p[2] += slope.2 * (v - mean) / n;
        }
    }
}

/// How far luck alone may have put estimate `a` (its value `at`) above `b` (`bt`): the standard
/// error of their difference from their rounds' influences (each a share of its estimate),
/// paired set by set and round by round (a set or a round only one rests on counts whole).
/// With slopes the same both ways this is the paired standard error of the difference. Where
/// an estimate bends, two readings, weighed by how far the two share their luck (the
/// correlation of their influences falling, before a floor cuts a fall short; none below 0):
/// - luck of their own: `a` was lucky and `b` unlucky, so `a` falls by its slope below and `b`
///   rises by its slope above;
/// - one luck (two options on one board's rounds): both were lucky, and `a` falls further than
///   `b` (counted where `a`'s fall is the larger), or both unlucky, and `b` rises further
///   (where `b`'s rise is the larger). A sure thing and a chance near none on the same rounds
///   aren't parted by the one's fall against the other's rise, which one luck can't do.
pub(super) fn over(a: &Noise, at: f64, b: &Noise, bt: f64) -> f64 {
    fn part(n: &Noise, set: u8) -> &[[f64; 3]] {
        n.parts.iter().find(|p| p.0 == set).map_or(&[], |p| p.1.as_slice())
    }
    let mut var = 0.0;
    let mut sets: Vec<u8> = a.parts.iter().chain(&b.parts).map(|p| p.0).collect();
    sets.sort_unstable();
    sets.dedup();
    for set in sets {
        let (x, y) = (part(a, set), part(b, set));
        // (a's fall against b's rise; both falling; both rising; then for the share of luck
        // they have in common: the uncut falls' product and each one's size)
        let (mut apart, mut lucky, mut unlucky) = (0.0, 0.0, 0.0);
        let (mut dot, mut fall_a, mut fall_b, mut rise_a, mut rise_b) = (0.0, 0.0, 0.0, 0.0, 0.0);
        let (mut luck_a, mut luck_b) = (0.0, 0.0);
        for i in 0..x.len().max(y.len()) {
            let (x, y) = (x.get(i).map_or([0.0; 3], |v| v.map(|v| v * at)), y.get(i).map_or([0.0; 3], |v| v.map(|v| v * bt)));
            apart += (x[0] - y[1]) * (x[0] - y[1]);
            lucky += (x[0] - y[0]) * (x[0] - y[0]);
            unlucky += (y[1] - x[1]) * (y[1] - x[1]);
            dot += x[2] * y[2];
            luck_a += x[2] * x[2];
            luck_b += y[2] * y[2];
            fall_a += x[0] * x[0];
            fall_b += y[0] * y[0];
            rise_a += x[1] * x[1];
            rise_b += y[1] * y[1];
        }
        let shared = if luck_a > 0.0 && luck_b > 0.0 { (dot / (luck_a * luck_b).sqrt()).clamp(0.0, 1.0) } else { 0.0 };
        let one_luck = (if fall_a >= fall_b { lucky } else { 0.0 }).max(if rise_b >= rise_a { unlucky } else { 0.0 });
        var += (1.0 - shared) * apart + shared * one_luck;
    }
    var.sqrt()
}

/// A budget for `race` (`budget(rounds done)`): `table` ((up to this many rounds done, at most
/// this many options still undecided), its last row beyond), and with many options at least
/// half of the `n` raced for each doubling of the rounds after the `first` batch (successive
/// halving: `n` options, n/2 after the first batch, n/4 after twice its rounds, …, each stage
/// costing about half the first batch while the halving is above the table). A fixed cut on
/// the first batch alone drops good options where many share the same results on few rounds
/// (a round won or lost) or one trails by luck.
pub(super) fn halving(table: &'static [(usize, usize)], first: usize, n: usize) -> impl Fn(usize) -> usize {
    move |done: usize| {
        let fixed = table.iter().find(|b| done <= b.0).map_or(table[table.len() - 1].1, |b| b.1);
        fixed.max((n * first).div_ceil(2 * done.max(1)))
    }
}

/// `sample(i, range)`: option i's samples for rounds `range`; `value`: a sample's value;
/// `secondary`: what orders options the value can't separate; `first`: rounds in the first
/// batch; `max`: the most rounds an option gets (`MAX` unless the samples are costlier); `budget(rounds done)`: the most options still sampled after that many rounds;
/// `tie_order(x, y)`: how options with exactly equal means are ordered (`Greater` = x first),
/// so the result never depends on the order options are listed in; `lost_outright`: whether a
/// round can be lost outright (`paired`).
#[allow(clippy::too_many_arguments)]
pub(super) fn race<T: Send + Sync>(
    n: usize,
    first: usize,
    max: usize,
    budget: impl Fn(usize) -> usize,
    sample: impl Fn(usize, std::ops::Range<usize>) -> Vec<T> + Sync,
    value: impl Fn(&T) -> f64,
    secondary: impl Fn(&T) -> f64,
    tie_order: impl Fn(usize, usize) -> std::cmp::Ordering,
    lost_outright: bool,
) -> Race<T> {
    race_with(n, first, max, budget, sample, value, secondary, tie_order, lost_outright, None, 0)
}

/// `race`, where each round is sampled on its own (`sample_round(i, round)`: no round reads
/// another's), so a batch with few options still in for the cores (under four each) also splits each
/// option's rounds between them: the same race, the cores it leaves idle otherwise (Best play's last
/// batches keep a few moves for hundreds of rounds) put to work
#[allow(clippy::too_many_arguments)]
pub(super) fn race_by_round<T: Send + Sync>(
    n: usize,
    first: usize,
    max: usize,
    budget: impl Fn(usize) -> usize,
    sample_round: impl Fn(usize, usize) -> T + Sync,
    value: impl Fn(&T) -> f64,
    secondary: impl Fn(&T) -> f64,
    tie_order: impl Fn(usize, usize) -> std::cmp::Ordering,
    lost_outright: bool,
) -> Race<T> {
    let sample = |c: usize, rounds: std::ops::Range<usize>| rounds.map(|i| sample_round(c, i)).collect();
    race_with(n, first, max, budget, sample, value, secondary, tie_order, lost_outright, None, std::thread::available_parallelism().map_or(4, |c| c.get()))
}

/// `race`, where option `keep` (the status quo: changing nothing) is never cut by the budget:
/// it leaves only on a finding (clearly worse, or shown equal), so "still in" or "as good"
/// says what the rounds showed about it, not what the budget dropped
#[allow(clippy::too_many_arguments)]
pub(super) fn race_keeping<T: Send + Sync>(
    n: usize,
    first: usize,
    max: usize,
    budget: impl Fn(usize) -> usize,
    sample: impl Fn(usize, std::ops::Range<usize>) -> Vec<T> + Sync,
    value: impl Fn(&T) -> f64,
    secondary: impl Fn(&T) -> f64,
    tie_order: impl Fn(usize, usize) -> std::cmp::Ordering,
    lost_outright: bool,
    keep: Option<usize>,
) -> Race<T> {
    race_with(n, first, max, budget, sample, value, secondary, tie_order, lost_outright, keep, 0)
}

/// `race_keeping`; `cores`: with fewer options still in than four for each of these, each option's rounds split
/// between them, as `race_by_round` does (0: never; with a deadline always in pieces, 8 or more, as it stops between rows)
#[allow(clippy::too_many_arguments)]
fn race_with<T: Send + Sync>(
    n: usize,
    first: usize,
    max: usize,
    budget: impl Fn(usize) -> usize,
    sample: impl Fn(usize, std::ops::Range<usize>) -> Vec<T> + Sync,
    value: impl Fn(&T) -> f64,
    secondary: impl Fn(&T) -> f64,
    tie_order: impl Fn(usize, usize) -> std::cmp::Ordering,
    lost_outright: bool,
    keep: Option<usize>,
    cores: usize,
) -> Race<T> {
    let mut samples: Vec<Vec<T>> = (0..n).map(|_| Vec::new()).collect();
    let mut alive: Vec<usize> = (0..n).collect();
    let mut tied = vec![false; n];
    // whom each tied option was found as good as
    let mut anchor: Vec<Option<usize>> = vec![None; n];
    let mut left: Vec<Option<(usize, &'static str)>> = vec![None; n];
    let mean = |v: &[T], f: &dyn Fn(&T) -> f64| v.iter().map(f).sum::<f64>() / v.len().max(1) as f64;
    let (mut done, mut batch) = (0usize, first.max(1));
    let mut leader = 0usize;
    // a deadline (`progress`): the race ends once it's past, with the rounds every option has
    let timed = crate::progress::has_deadline();
    // a work budget (`progress`): the same between batches, on the count of simulated decisions
    // this thread reads, the batch cut to what's left of it (read by the decisions an option's
    // round took so far): every option on the same rounds, the same cut on any machine and load
    let budgeted = !timed && crate::progress::has_limit();
    let (mut race_work, mut option_rounds) = (0u64, 0u64);
    let mut timed_out = None;
    while done < max && !alive.is_empty() {
        if done > 0 && (timed || budgeted) && crate::progress::time_up() {
            timed_out = Some(done);
            break;
        }
        let mut to = (done + batch).min(max);
        // (a race in a piece split by the cores reads a count its work doesn't move: no cut but
        // at the batch's start, `time_up`)
        if let Some((left, scale)) = crate::progress::budget_left().filter(|&(_, scale)| budgeted && done > 0 && option_rounds > 0 && scale > 0) {
            let per_round = race_work as f64 / option_rounds as f64 * alive.len() as f64;
            let fit = ((left / scale) as f64 / per_round.max(1.0)).floor() as usize;
            to = to.min(done + fit.max(1));
        }
        let work_before = crate::progress::own_work();
        // a first batch sampled by range is always done whole: cut part way, its options would
        // stand on different rounds (each samples its own range), and with none before it there
        // is nothing whole to fall back on; sampled by round, the pieces are taken in rows, so a
        // cut keeps every option on the same first rounds, and every option gets its first piece
        let first_batch = done == 0;
        let new: Vec<Vec<T>> = if timed && cores > 0 {
            // with a deadline, each option's rounds in pieces taken round by round (every
            // option's first piece, then every option's second, …: the same samples, `sample`
            // reading no other round), so a stop keeps the rounds every option has
            let pieces = if alive.len() < cores { (4 * cores).div_ceil(alive.len()) } else { 1 }.max(8);
            let size = (to - done).div_ceil(pieces).max(1);
            let starts: Vec<usize> = (done..to).step_by(size).collect();
            let tasks: Vec<(usize, std::ops::Range<usize>)> = starts.iter().flat_map(|&a| (0..alive.len()).map(move |k| (k, a..(a + size).min(to)))).collect();
            let got = crate::progress::par_map_until(&tasks, if first_batch { alive.len() } else { 0 }, crate::progress::time_up, |(k, r)| sample(alive[*k], r.clone()));
            // the pieces done before the first one not done, in whole rows of every option
            let rows = got.iter().take_while(|g| g.is_some()).count() / alive.len();
            if rows < starts.len() {
                to = starts.get(rows).copied().unwrap_or(to);
                timed_out = Some(to);
            }
            let mut out: Vec<Vec<T>> = alive.iter().map(|_| vec![]).collect();
            for ((k, _), v) in tasks.iter().zip(got).take(rows * alive.len()) {
                out[*k].extend(v.expect("a piece of a whole row"));
            }
            out
        } else if timed {
            // sampled by range: a batch stopped part way is dropped (its options' rounds
            // aren't all there), the race ending on the batches before
            let got = crate::progress::par_map_until(&alive, if first_batch { alive.len() } else { 0 }, crate::progress::time_up, |&c| sample(c, done..to));
            if got.iter().any(Option::is_none) {
                timed_out = Some(done);
                break;
            }
            got.into_iter().flatten().collect()
        } else if alive.len() < 4 * cores {
            // each option's rounds in pieces, about four for each core: put back together in order
            let pieces = (4 * cores).div_ceil(alive.len());
            let size = (to - done).div_ceil(pieces).max(1);
            let tasks: Vec<(usize, std::ops::Range<usize>)> = (0..alive.len()).flat_map(|k| (done..to).step_by(size).map(move |a| (k, a..(a + size).min(to)))).collect();
            let mut out: Vec<Vec<T>> = alive.iter().map(|_| vec![]).collect();
            for ((k, _), v) in tasks.iter().zip(par_map_split(&tasks, |(k, r)| sample(alive[*k], r.clone()))) {
                out[*k].extend(v);
            }
            out
        } else {
            par_map_split(&alive, |&c| sample(c, done..to))
        };
        // (each option's round counts one besides the decisions it made: a race whose rounds make
        // none, Best play's last hand, still moves the count and stops at a budget)
        let sampled = (alive.len() * (to - done)) as u64;
        crate::progress::add_work(sampled);
        race_work += crate::progress::own_work() - work_before;
        option_rounds += sampled;
        for (&c, v) in alive.iter().zip(new) {
            samples[c].extend(v);
        }
        done = to;
        batch = done;
        // best first: by value, then the secondary value, then a fixed order
        alive.sort_by(|&x, &y| {
            mean(&samples[y], &value).total_cmp(&mean(&samples[x], &value)).then(mean(&samples[y], &secondary).total_cmp(&mean(&samples[x], &secondary))).then(tie_order(y, x))
        });
        leader = alive[0];
        // a first batch cut at the deadline is too few rounds to stand on: no option leaves on
        // them, the leader so far stands and the rest are still in
        if first_batch && timed_out.is_some() {
            break;
        }
        let lead: Vec<f64> = samples[leader].iter().map(&value).collect();
        let scale = mean(&samples[leader], &value).abs().max(1e-9);
        // how far the leader is shown better than each option (`better_by`)
        let mut shown = vec![f64::MIN; n];
        alive.retain(|&c| {
            if c == leader {
                return true;
            }
            let vals: Vec<f64> = samples[c].iter().map(&value).collect();
            let (by, equal) = paired(&lead, &vals, scale, lost_outright);
            shown[c] = by;
            if by > 0.0 {
                left[c] = Some((done, "worse"));
                return false;
            }
            if equal {
                tied[c] = true;
                anchor[c] = Some(leader);
                left[c] = Some((done, "equal"));
                return false;
            }
            true
        });
        // over the budget: keep the options least shown worse than the leader (`better_by`),
        // not the best by value so far, which on few rounds is a steady edge (say money)
        // before the rare round that separates them could show
        let room = budget(done).max(1);
        if alive.len() > room {
            alive.sort_by(|&x, &y| shown[x].total_cmp(&shown[y]));
        }
        let mut k = 0;
        alive.retain(|&c| {
            k += 1;
            let stays = k <= room || Some(c) == keep;
            if !stays {
                left[c] = Some((done, "budget"));
            }
            stays
        });
        if alive.len() == 1 || timed_out.is_some() {
            break;
        }
    }
    // a race that would have ended here anyway didn't end at the deadline
    if alive.len() <= 1 {
        timed_out = None;
    }
    // still in at the cap: undecided (not worse, not shown equal); at the deadline: still in,
    // not decided
    let mut undecided = vec![false; n];
    let mut still = vec![false; n];
    for &c in &alive {
        if c != leader {
            if timed_out.is_some() {
                still[c] = true;
            } else {
                undecided[c] = true;
            }
        }
    }
    // a tie with an option that didn't end as (or as good as) the leader doesn't stand
    let stands = |c: usize, anchor: &[Option<usize>]| {
        let mut x = c;
        for _ in 0..n {
            match anchor[x] {
                Some(a) if a == leader => return true,
                Some(a) => x = a,
                None => return false,
            }
        }
        false
    };
    let tied: Vec<bool> = (0..n).map(|c| c != leader && tied[c] && stands(c, &anchor)).collect();
    Race { samples, leader, tied, undecided, left, timed_out, still }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reference_move_stopped_early_never_passes_the_move_that_led_then() {
        // The first 200 rounds are lucky: the best wins 60% of them and 50% after. A move worth 10%
        // less every won round stops there; its own mean on them (0.54) is above the best's on all
        // 1,600 (0.5125), yet it reads below it. One whose rounds part both ways plays them all.
        let won = |i: usize| if i < 200 { i % 5 < 3 } else { i.is_multiple_of(2) };
        let v = |c: usize, r: std::ops::Range<usize>| -> Vec<f64> {
            r.map(|i| match c {
                0 => f64::from(won(i)),
                1 => 0.9 * f64::from(won(i)),
                _ => 0.98 * f64::from(won(i + 1)),
            })
            .collect()
        };
        let (m, stopped) = means_stopping(3, 200, 1600, v);
        assert_eq!(stopped, vec![false, true, false]);
        assert!((m[0] - 0.5125).abs() < 1e-9 && m[1] < 0.99 * m[0], "{m:?}");
        // a steady small deficit isn't a finding on the first rounds: the best may lose a rare one
        // outright (`better_by`), and that one plays them all
        let (_, stopped) = means_stopping(2, 200, 1600, |c, r| r.map(|_| if c == 0 { 1.0 } else { 0.988 }).collect());
        assert_eq!(stopped, vec![false, false]);
    }

    #[test]
    fn a_steady_small_loss_dips_below_and_noise_doesnt() {
        // Worth 0.3% less on every round: as good (within `EQUAL`), and still below. The same
        // size either way by turns, or no difference at all: not below.
        let b = vec![1.0; 400];
        let steady: Vec<f64> = b.iter().map(|x| x - 0.003).collect();
        assert!(paired(&steady, &b, 1.0, true).1 && dips_below(&steady, &b) && !dips_below(&b, &steady));
        let either: Vec<f64> = (0..400).map(|i| if i % 2 == 0 { 1.003 } else { 0.997 }).collect();
        assert!(!dips_below(&either, &b) && !dips_below(&b, &b));
    }

    #[test]
    fn estimates_on_the_same_rounds_are_apart_only_by_what_differs() {
        // an estimate with slope 2 on a chance from 100 rounds, half of them won: its own error
        // is 2 × 0.05; another on the same rounds with the same slope isn't apart from it at
        // all, one with slope 1 by the difference's error, one on other rounds (a set of its
        // own) by both errors together
        let won = |from: usize| (0..100).map(move |i| ((i + from) % 2) as f64);
        let noise = |set: u8, slope: (f64, f64), from: usize| {
            let mut n = Noise::default();
            n.add(set, slope, won(from));
            n
        };
        let a = noise(0, (2.0, 2.0), 0);
        assert!((over(&a, 1.0, &Noise::default(), 1.0) - 0.1).abs() < 1e-9);
        assert!(over(&a, 1.0, &noise(0, (2.0, 2.0), 0), 1.0) < 1e-12);
        assert!((over(&a, 1.0, &noise(0, (1.0, 1.0), 0), 1.0) - 0.05).abs() < 1e-9);
        assert!((over(&a, 1.0, &noise(1, (2.0, 2.0), 0), 1.0) - 0.1 * 2f64.sqrt()).abs() < 1e-9);
        // rounds that go the other way double it (one wins where the other loses)
        assert!((over(&a, 1.0, &noise(0, (2.0, 2.0), 1), 1.0) - 0.2).abs() < 1e-9);
        // two parts on one set add round by round, a shorter one's rounds the first of the set
        // (each of its 50 rounds weighs twice a round of 100: slope −1 there cancels the first
        // half of slope 2 on all 100)
        let mut both = noise(0, (2.0, 2.0), 0);
        both.add(0, (-1.0, -1.0), (0..50).map(|i| (i % 2) as f64));
        assert!((over(&both, 1.0, &Noise::default(), 1.0) - 0.1 * 0.5f64.sqrt()).abs() < 1e-9, "{}", over(&both, 1.0, &Noise::default(), 1.0));
        // an estimate that bends (slope 0.5 below its chance, 4 above: a chance near none):
        // luck can have put it above a sure thing by its slope below only, and the sure thing
        // above it by its slope above. Fails if one slope serves both ways
        let bent = noise(0, (0.5, 4.0), 0);
        assert!((over(&bent, 1.0, &Noise::default(), 1.0) - 0.025).abs() < 1e-9);
        assert!((over(&Noise::default(), 1.0, &bent, 1.0) - 0.2).abs() < 1e-9);
        // two on the same rounds bend the same way: one luck moved both, so they're apart by
        // how their slopes differ on one side of it (the larger), not by one's fall against
        // the other's rise
        assert!((over(&bent, 1.0, &noise(0, (0.4, 4.0), 0), 1.0) - 0.005).abs() < 1e-9);
        // and by the larger fall where only that differs (slope 2 against 1 below, 2 above for
        // both): not nothing, as one's fall against the other's rise would have it
        assert!((over(&a, 1.0, &noise(0, (1.0, 2.0), 0), 1.0) - 0.05).abs() < 1e-9);
        // one that can't fall (its value at the floor it is read at; a slope of 1 without it) shares
        // that luck all the same: the other's fall counts whole, not against its rise. On other rounds
        // it's luck of their own, the fall and the rise together
        let floored = |set: u8| {
            let mut n = Noise::default();
            n.add_cut(set, (0.0, 2.0, 1.0), won(0));
            n
        };
        assert!((over(&a, 1.0, &floored(0), 1.0) - 0.1).abs() < 1e-9);
        assert!((over(&a, 1.0, &floored(1), 1.0) - 0.1 * 2f64.sqrt()).abs() < 1e-9);
        // and with another blind's rounds in the set, which leave it a fall of their own (a skip-or-play
        // side at its floor whose blind on offer isn't always won): at least most of the other's fall
        let mut mixed = floored(0);
        mixed.add(0, (0.2, 0.2), (0..100).map(|i| (i / 2 % 2) as f64));
        assert!(over(&a, 1.0, &mixed, 1.0) > 0.09, "{}", over(&a, 1.0, &mixed, 1.0));
        // each a share of its estimate: twice the estimate, twice the error
        assert!((over(&a, 2.0, &Noise::default(), 1.0) - 0.2).abs() < 1e-9);
    }

    #[test]
    fn options_that_part_ways_rarely_arent_called_equal_on_a_few_rounds() {
        // B is A except for a lost round 1 in 40 (2.5% worse): identical on the first rounds,
        // where a tie would be called on no evidence about the rare round
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> { r.map(|i| if o == 1 && i % 40 == 39 { 0.0 } else { 1.0 }).collect() };
        let race = race(2, 16, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        assert_eq!(race.leader, 0);
        assert!(!race.tied[1] && !race.undecided[1]);
    }

    #[test]
    fn options_that_win_rarely_arent_called_equal_before_a_round_is_won() {
        // A wins 1 round in 40, from round 20; B never wins. On the first 16 rounds both are
        // worth nothing every round: nothing there says how far apart they are, so they mustn't
        // be called equal (the race would end on it, B as good as A)
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> { r.map(|i| if o == 0 && i % 40 == 20 { 1.0 } else { 0.0 }).collect() };
        let race = race(2, 16, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        assert_eq!(race.leader, 0, "{:?}", race.left);
        assert!(!race.tied[1], "{:?}", race.left);
    }

    #[test]
    fn the_halving_budget_keeps_half_of_many_options_each_time_the_rounds_double() {
        // 436 moves from a first batch of 16: 218 after it, 109 after 32 rounds, 55 after 64;
        // never fewer than the table's, so a few options are cut by the table alone
        let table: &'static [(usize, usize)] = &[(32, 48), (64, 24), (128, 12), (256, 8)];
        let b = halving(table, 16, 436);
        assert_eq!((b(16), b(32), b(64), b(128), b(256), b(512), b(1024)), (218, 109, 55, 28, 14, 8, 8));
        let few = halving(table, 16, 60);
        assert_eq!((few(16), few(32), few(64), few(512)), (48, 48, 24, 8));
    }

    #[test]
    fn a_steady_small_edge_isnt_clearly_better_before_a_rare_round_could_show() {
        // A earns a little more every round (0.5%) but loses 1 round in 50, from round 49:
        // B is better by 1.5%. On the first 32 rounds A leads on every one, with no spread at
        // all; calling B clearly worse there would drop the better option before the round that
        // separates them could turn up. The same with B a hair ahead in one round, which adds
        // no real spread
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> {
            r.map(|i| if o == 1 { 0.995 } else if i % 50 == 49 { 0.0 } else if i == 7 { 0.994 } else { 1.0 }).collect()
        };
        let race = race(2, 32, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        assert_eq!(race.leader, 1, "{:?}", race.left);
    }

    #[test]
    fn the_budget_keeps_what_isnt_shown_worse_over_a_steady_small_edge() {
        // A and C earn steadily (C 0.1% less) but lose 1 round in 50, from round 49; B swings
        // (0.895 or 1.095, 0.995 on average) and never loses: the best, by 1.5%. After 32
        // rounds, with room for 2, B is last by value, but C's edge over it is a steady one
        // before C's rare lost round could show, while B's rounds differ from the leader's:
        // B is the one less shown worse, so it stays. Fails if the cut is by value
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> {
            r.map(|i| match o {
                1 => if i % 2 == 0 { 0.895 } else { 1.095 },
                _ if i % 50 == 49 => 0.0,
                0 => 1.0,
                _ => 0.999,
            })
            .collect()
        };
        let race = race(3, 32, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        assert_eq!(race.leader, 1, "{:?}", race.left);
    }

    #[test]
    fn a_race_by_round_is_the_race_with_each_options_rounds_split_between_the_cores() {
        // options whose every round is its own (a value of the option and the round alone):
        // `race_by_round` splits a batch's rounds between the cores once fewer options are left
        // than cores (here 8 cores asked for, and after the first batch room for 2), and finds
        // what `race` finds, sample for sample; on this machine's own cores too
        let noise = |o: usize, i: usize| ((i.wrapping_mul(2_654_435_761) ^ o.wrapping_mul(40_503)).wrapping_mul(2_246_822_519) % 1000) as f64 / 1000.0 - 0.5;
        let round = |o: usize, i: usize| 1.0 + 0.4 * noise(o, i) - 0.003 * o as f64;
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> { r.map(|i| round(o, i)).collect() };
        let a = race(6, 16, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        let b = race_with(6, 16, MAX, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), true, None, 8);
        let c = race_by_round(6, 16, MAX, |_| 2, round, |x| *x, |x| *x, |x, y| y.cmp(&x), true);
        assert_eq!((&c.samples, c.leader, &c.left), (&a.samples, a.leader, &a.left));
        assert!(a.samples.iter().any(|v| v.len() > 16), "{:?}", a.left);
        assert_eq!((a.samples, a.leader, a.tied, a.undecided, a.left), (b.samples, b.leader, b.tied, b.undecided, b.left));
    }

    #[test]
    fn the_status_quo_isnt_cut_by_the_budget() {
        // Five noisy options around the same value (changing nothing a little lower, not
        // clearly) and a budget of 2: the budget cuts on noise,
        // but option 0 (changing nothing) stays until a finding, so it ends in, not dropped.
        // Fails if `keep` is cut like the rest.
        let noise = |o: usize, i: usize| ((i.wrapping_mul(2_654_435_761) ^ o.wrapping_mul(40_503)).wrapping_mul(2_246_822_519) % 1000) as f64 / 1000.0 - 0.5;
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> { r.map(|i| 1.0 + 0.6 * noise(o, i) - if o == 0 { 0.02 } else { 0.0 }).collect() };
        let race = race_keeping(5, 16, 128, |_| 2, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), false, Some(0));
        assert_eq!(race.samples[0].len(), 128, "{:?}", race.samples.iter().map(|v| v.len()).collect::<Vec<_>>());
        assert!(race.leader == 0 || race.tied[0] || race.undecided[0]);
    }

    #[test]
    fn a_tie_with_an_early_leader_that_falls_behind_doesnt_stand() {
        // E leads for its first 600 rounds by luck and C ties with it there (equal on every
        // round, enough of them); F (noisy, so still in) takes the lead later and E turns out
        // clearly worse. C was only as good as E.
        let f = |i: usize| 1.0 + 0.6 * (i as f64 * 1.7).sin();
        let sample = |o: usize, r: std::ops::Range<usize>| -> Vec<f64> {
            r.map(|i| match o {
                0 | 1 => if i < 600 { 1.02 } else { 0.70 },  // E, C
                _ => f(i),                                   // F
            })
            .collect()
        };
        let race = race(3, 16, MAX, |_| 3, sample, |x| *x, |x| *x, |x, y| y.cmp(&x), false);
        assert_eq!(race.leader, 2, "{:?}", race.samples.iter().map(|v| v.len()).collect::<Vec<_>>());
        assert!(!race.tied[0] && !race.tied[1] && !race.undecided[1], "{:?}", race.tied);
    }

    #[test]
    fn a_race_with_a_deadline_ends_on_the_rounds_every_option_has_and_keeps_its_leader() {
        use crate::progress::{enter, Progress};
        use std::time::Duration;
        // three options a hair apart, never told apart before the cap: with no deadline the race
        // runs to MAX; a deadline far off changes nothing (the same samples, sampled in other
        // pieces); one already past ends it on the first piece of the first batch (16 rounds in
        // at least 8 pieces, by the cores), with no finding on so few rounds: its leader the
        // full race's leader there, the others still in, not decided, every option on the same
        // rounds
        let round = |o: usize, i: usize| 1.0 - 0.0001 * o as f64 + if (i + o).is_multiple_of(3) { 0.01 } else { 0.0 };
        let run = |deadline: Option<Option<Duration>>| {
            let _g = enter(deadline.map(Progress::with_deadline));
            race_by_round(3, 16, MAX, |_| 3, round, |x| *x, |x| *x, |x, y| y.cmp(&x), false)
        };
        let free = run(None);
        let far = run(Some(Some(Duration::from_secs(3600))));
        assert!(free.timed_out.is_none() && far.timed_out.is_none());
        assert_eq!(free.samples, far.samples);
        assert_eq!((free.leader, &free.undecided), (far.leader, &far.undecided));
        let past = run(Some(Some(Duration::ZERO)));
        let k = past.timed_out.expect("ended at the deadline");
        assert!((1..=2).contains(&k), "{k} {:?}", past.left);
        assert!(past.samples.iter().zip(&free.samples).all(|(v, f)| v.len() == k && v[..] == f[..k]));
        assert!(past.left.iter().all(Option::is_none), "{:?}", past.left);
        assert_eq!(past.leader, 0);
        assert_eq!(past.still.iter().filter(|u| **u).count(), 2);
        assert!(!past.undecided.iter().any(|u| *u));
        // a race sampled by range ends after its whole first batch
        let _g = enter(Some(Progress::with_deadline(Some(Duration::ZERO))));
        let by_range = race(3, 16, MAX, |_| 3, |o: usize, r: std::ops::Range<usize>| r.map(|i| round(o, i)).collect(), |x| *x, |x| *x, |x, y| y.cmp(&x), false);
        assert_eq!(by_range.timed_out, Some(16));
        assert!(by_range.samples.iter().all(|v| v.len() == 16));
    }

    #[test]
    fn a_race_at_a_work_budget_ends_on_its_count_alike_however_its_rounds_are_split() {
        use crate::progress::{enter, Progress};
        // three options a hair apart (never told apart before the cap), each round 10 simulated
        // decisions and the round itself, 11: at a budget of 1000 the first batch (16 rounds × 3
        // options, 528) runs whole, the second is cut to the 14 rounds that fit (990), one more
        // round as none fits but some is left (1023), and the race ends there at 31 rounds, on
        // the same rounds as with no budget. By round (split by the cores) and by range alike
        let round = |o: usize, i: usize| {
            for _ in 0..10 {
                crate::progress::decision();
            }
            1.0 - 0.0001 * o as f64 + if (i + o).is_multiple_of(3) { 0.01 } else { 0.0 }
        };
        let free = race_by_round(3, 16, MAX, |_| 3, round, |x| *x, |x| *x, |x, y| y.cmp(&x), false);
        let by_round = {
            let _g = enter(Some(Progress::with_budget(Some(1000))));
            race_by_round(3, 16, MAX, |_| 3, round, |x| *x, |x| *x, |x, y| y.cmp(&x), false)
        };
        let by_range = {
            let _g = enter(Some(Progress::with_budget(Some(1000))));
            race(3, 16, MAX, |_| 3, |o: usize, r: std::ops::Range<usize>| r.map(|i| round(o, i)).collect(), |x| *x, |x| *x, |x, y| y.cmp(&x), false)
        };
        for b in [&by_round, &by_range] {
            assert_eq!(b.timed_out, Some(31), "{:?}", b.samples.iter().map(Vec::len).collect::<Vec<_>>());
            assert!(b.samples.iter().zip(&free.samples).all(|(v, f)| v.len() == 31 && v[..] == f[..31]));
            assert_eq!(b.leader, 0);
            assert_eq!(b.still.iter().filter(|u| **u).count(), 2);
        }
        // a budget not reached changes nothing
        let _g = enter(Some(Progress::with_budget(Some(u64::MAX / 2))));
        let far = race_by_round(3, 16, MAX, |_| 3, round, |x| *x, |x| *x, |x, y| y.cmp(&x), false);
        assert!(far.timed_out.is_none());
        assert_eq!((free.samples, free.leader, free.undecided), (far.samples, far.leader, far.undecided));
    }

    #[test]
    fn clearly_better_ratio_handles_heavy_tailed_multiplicative_and_additive_gains() {
        // One 50× outlier round in 48 gives CV >= sqrt(48)/2: linear `clearly_better` rejects
        // even a deterministic ×1.25 gain on every round, while `clearly_better_ratio` catches it
        let mut base = vec![1_000.0; 48];
        base[47] = 50_000.0;
        let mult: Vec<f64> = base.iter().map(|x| x * 1.25).collect();
        assert!(!clearly_better(&mult, &base), "linear test is fooled by heavy-tailed CV");
        assert!(clearly_better_ratio(&mult, &base), "ratio test must catch deterministic ×1.25");
        // Steady additive gain across all 48 rounds also passes
        let add: Vec<f64> = base.iter().map(|x| x + 100.0).collect();
        assert!(clearly_better_ratio(&add, &base));
        // Exact tie, single-outlier jump, and mean-lowering flip must all stay false
        assert!(!clearly_better_ratio(&base, &base));
        let mut one_jump = base.clone();
        one_jump[47] *= 2.0;
        assert!(!clearly_better_ratio(&one_jump, &base));
        // Arithmetic mean drops (97_000 -> 94_050) while paired log-ratios are strongly positive
        // (+0.132, m - 2*SE > 0): must stay false because of the `ma <= mb` mean guard
        let mut mean_drop: Vec<f64> = base.iter().map(|x| x * 1.15).collect();
        mean_drop[47] = base[47] * 0.8;
        assert!(!clearly_better_ratio(&mean_drop, &base));
    }
}
