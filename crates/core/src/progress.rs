//! How far an analysis has got, and stopping one that's no longer wanted (the live page's,
//! when the game writes a newer state). An analysis given a `Progress` (`advise::Options`)
//! counts its steps on it and, once `stop` is asked, unwinds at its next checkpoint (every
//! simulated decision, every item of its parallel work) with `Stopped`: catch it with
//! `std::panic::catch_unwind` and tell it from a crash by its payload (`is_stopped`).
//! The threads an analysis spreads its work over carry its `Progress` too (`current`, `enter`).
//!
//! A `Progress` can also carry a deadline (`with_deadline`): past it, each stage that can stop
//! does, with what it has (`time_up`: a race keeps its leader so far, `compare`; once a shop's
//! first ranking or a blind select's answer so far is held, the analysis unwinds with `TimeUp`
//! and `advise::analyze` answers with that), saying so (`note`); the stages that can't stop yet
//! run on and say how far past it they ran. With no deadline nothing changes. The deadline can be lifted while the
//! analysis runs (`lift_deadline`: the live page's "let it finish").
//!
//! In place of a deadline, a work budget (`with_budget`): the same stops, at a count of simulated
//! decisions (`decision`) in place of a time, so an analysis at a budget answers the same on any
//! machine and load (the bot's runs, D22; the live page keeps seconds). The count can't be one
//! shared tally: threads add to it in whatever order the load gives them. Each thread reads its
//! own (`Clock`): the count where its piece of work was handed out, plus its own work since, as if
//! every piece handed out with it were as far along (`Fork`: `scale`); once they're joined, their
//! work is added up where they were handed out. The pieces a thread count splits by the cores
//! (each thread a run of the simulations, `sim::over_runs`, a race's rounds split between the
//! cores) read only where they were handed out (`exact`: false), so the count read never depends
//! on the machine's cores. A cache's fill, which whichever piece meets it first does, isn't
//! counted (`uncounted`). Each piece of one fan-out so gets an equal share of what's left: a
//! costly piece's race is cut sooner than a cheap one's (a deadline cuts all at once), and a piece
//! with nothing to do (an item a `par_map` returns `None` for) takes its share too, the budget it
//! leaves unspent once joined rather than given to the rest. A race
//! stops only between its batches, its last one sized to the budget left, each of its rounds
//! counting one besides its decisions (`compare::race_with`). Once one checkpoint unwinds with
//! `TimeUp` every other does (`timed_up`): the answer is the held one.

use std::cell::{Cell, RefCell, UnsafeCell};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The steps `advise::analyze` counts (`step`): one per stage it reports with `BAV_TIMING`
pub const STEPS: usize = 19;

struct Inner {
    stop: AtomicBool,
    steps: AtomicUsize,
    /// When it started (the deadline counts from here)
    start: Instant,
    /// The deadline, in ms after `start` (`NONE`: none)
    deadline_ms: AtomicU64,
    /// A fallback answer is held (a shop's first ranking, a blind select's answer so far): past
    /// the deadline, checkpoints
    /// unwind with `TimeUp`
    fallback: AtomicBool,
    /// What stopped at the deadline, with what it kept (`note`)
    notes: Mutex<Vec<String>>,
    /// How many notes there were when the fallback was held (`hold_fallback`)
    notes_at_hold: AtomicUsize,
    /// The work budget, in simulated decisions (`NONE`: none)
    budget: AtomicU64,
    /// The simulated decisions the analysis counted, once it's left (`enter`)
    work: AtomicU64,
    /// A checkpoint unwound with `TimeUp`: the answer is the one held, so every other checkpoint
    /// does too (at a budget, a piece of work handed out beside it reads a count of its own)
    timed_up: AtomicBool,
    /// The simulated player's decisions made so far (`known`)
    decisions: crate::known::Decisions,
}

const NONE: u64 = u64::MAX;

/// The bot's two named work budgets (`analyze --budget small|large`, botrun's `--budget`), in
/// simulated decisions: counts sized once from what about 3 s (`small`) and the live page's 30 s
/// (`large`) held on the quiet main PC, fixed since (their names say nothing about time: the
/// work is the same on any machine, only the time it takes moves). Sized 2026-12-07 on 56 states
/// with no limit at 100 simulations on the main PC (24 shops, 10 packs and 10 blind selects of
/// the bot's bench-gold-8faf446 batch, 12 of the owner's hands, quick; no other heavy job): 19,000
/// decisions a second over their time in all (a state's own rate 4,400-70,000: a decision's cost
/// varies), so 3 s and 30 s hold about 57,000 and 570,000 pooled, not state by state
pub const BUDGETS: [(&str, u64); 2] = [("small", 57_000), ("large", 570_000)];

/// A named work budget's count (`BUDGETS`)
pub fn named_budget(name: &str) -> Option<u64> {
    BUDGETS.iter().find(|b| b.0 == name).map(|b| b.1)
}

impl Default for Inner {
    fn default() -> Inner {
        Inner { stop: AtomicBool::new(false), steps: AtomicUsize::new(0), start: Instant::now(), deadline_ms: AtomicU64::new(NONE), fallback: AtomicBool::new(false), notes: Mutex::new(vec![]), notes_at_hold: AtomicUsize::new(0), budget: AtomicU64::new(NONE), work: AtomicU64::new(0), timed_up: AtomicBool::new(false), decisions: Default::default() }
    }
}

/// One analysis' progress and its stop request (clones share them)
#[derive(Clone, Default)]
pub struct Progress(Arc<Inner>);

impl std::fmt::Debug for Progress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Progress({}/{STEPS}{})", self.steps_done(), if self.stop_asked() { ", stop asked" } else { "" })
    }
}

impl Progress {
    pub fn new() -> Progress {
        Progress::default()
    }

    /// A progress whose analysis answers by `limit` from now (`None`: no deadline) with what it
    /// has (see the module's doc)
    pub fn with_deadline(limit: Option<Duration>) -> Progress {
        let p = Progress::default();
        if let Some(l) = limit {
            p.0.deadline_ms.store(l.as_millis().min(NONE as u128 - 1) as u64, Ordering::Relaxed);
        }
        p
    }

    /// A progress whose analysis answers at `budget` simulated decisions (`None`: no budget) with
    /// what it has, as `with_deadline` does at a time (see the module's doc)
    pub fn with_budget(budget: Option<u64>) -> Progress {
        let p = Progress::default();
        if let Some(b) = budget {
            p.0.budget.store(b.min(NONE - 1), Ordering::Relaxed);
        }
        p
    }

    /// The work budget, in simulated decisions (`None`: none, or lifted)
    pub fn budget(&self) -> Option<u64> {
        let b = self.0.budget.load(Ordering::Relaxed);
        (b != NONE).then_some(b)
    }

    /// Whether a deadline or a work budget is set
    pub fn has_limit(&self) -> bool {
        self.deadline().is_some() || self.budget().is_some()
    }

    /// The simulated decisions the analysis counted (`decision`), once it has left
    /// (`advise::analyze`): those on its own thread and in the pieces of work joined there; an
    /// answer held at a limit counts up to where it stopped (the pieces cut then aren't joined)
    pub fn work(&self) -> u64 {
        self.0.work.load(Ordering::Relaxed)
    }

    /// The deadline, from the start (`None`: none, or lifted)
    pub fn deadline(&self) -> Option<Duration> {
        let ms = self.0.deadline_ms.load(Ordering::Relaxed);
        (ms != NONE).then(|| Duration::from_millis(ms))
    }

    /// No deadline (nor budget) from now on: the analysis runs to its end (stages already
    /// stopped stay so)
    pub fn lift_deadline(&self) {
        self.0.deadline_ms.store(NONE, Ordering::Relaxed);
        self.0.budget.store(NONE, Ordering::Relaxed);
        self.0.timed_up.store(false, Ordering::Relaxed);
    }

    /// Time since the start
    pub fn elapsed(&self) -> Duration {
        self.0.start.elapsed()
    }

    /// Whether a deadline is set and past
    pub fn past_deadline(&self) -> bool {
        self.deadline().is_some_and(|d| self.elapsed() >= d)
    }

    /// Whether the deadline is past or, on this thread's count (`Clock`), the budget spent
    fn past_limit(&self) -> bool {
        self.past_deadline() || self.budget().is_some_and(|b| CLOCK.with(Cell::get).now() >= b)
    }

    /// The analysis now holds a fallback answer: past the deadline it unwinds with `TimeUp` at
    /// its next checkpoint
    pub(crate) fn hold_fallback(&self) {
        let n = self.0.notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len();
        self.0.notes_at_hold.store(n, Ordering::Relaxed);
        self.0.fallback.store(true, Ordering::Relaxed);
    }

    /// The notes made before the fallback was held: what the fallback answer itself rests on
    pub(crate) fn notes_before_hold(&self) -> Vec<String> {
        let mut v = self.notes();
        v.truncate(self.0.notes_at_hold.load(Ordering::Relaxed));
        v
    }

    /// What stopped at the deadline, in the order it did (`note`)
    pub fn notes(&self) -> Vec<String> {
        self.0.notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    /// Ask the analysis to stop at its next checkpoint
    pub fn stop(&self) {
        self.0.stop.store(true, Ordering::Relaxed);
    }

    pub fn stop_asked(&self) -> bool {
        self.0.stop.load(Ordering::Relaxed)
    }

    /// Steps done (of `STEPS`)
    pub fn steps_done(&self) -> usize {
        self.0.steps.load(Ordering::Relaxed)
    }
}

/// What a stopped analysis unwinds with
pub struct Stopped;

/// Whether a caught panic's payload is a stop (`Stopped`) rather than a crash
pub fn is_stopped(payload: &(dyn std::any::Any + Send)) -> bool {
    payload.is::<Stopped>()
}

/// What an analysis past its deadline unwinds with once it holds a fallback answer
/// (`hold_fallback`); `advise::analyze` catches it and answers with that
pub struct TimeUp;

/// Whether a caught panic's payload is `TimeUp`
pub fn is_time_up(payload: &(dyn std::any::Any + Send)) -> bool {
    payload.is::<TimeUp>()
}

thread_local! {
    static CURRENT: RefCell<Option<Progress>> = const { RefCell::new(None) };
    static CLOCK: Cell<Clock> = const { Cell::new(Clock::START) };
}

/// The work an analysis has done as this thread reads it, in simulated decisions (the module's
/// doc): `base` where this thread's piece was handed out, plus `own` (its own decisions since,
/// and those of the pieces it handed out once joined) times `scale` (as if the pieces handed out
/// with it, and with each of its forebears, were as far along)
#[derive(Clone, Copy)]
struct Clock {
    base: u64,
    scale: u64,
    own: u64,
    /// false where the pieces were split by the cores: reads only `base`
    exact: bool,
}

impl Clock {
    const START: Clock = Clock { base: 0, scale: 1, own: 0, exact: true };

    fn now(&self) -> u64 {
        if self.exact { self.base.saturating_add(self.scale.saturating_mul(self.own)) } else { self.base }
    }
}

/// The progress of the analysis this thread works for, if any
pub(crate) fn current() -> Option<Progress> {
    CURRENT.with(|c| c.borrow().clone())
}

/// This thread works for the analysis `p` until the guard drops (then for whatever it did
/// before). Entering an analysis other than the one this thread works for starts its count
/// (`Clock`) at 0, and leaving it records the count (`Progress::work`)
pub(crate) fn enter(p: Option<Progress>) -> impl Drop {
    struct Guard(Option<Progress>, Option<(Progress, Clock)>);
    impl Drop for Guard {
        fn drop(&mut self) {
            if let Some((p, before)) = self.1.take() {
                p.0.work.store(CLOCK.with(Cell::get).now(), Ordering::Relaxed);
                CLOCK.with(|c| c.set(before));
            }
            let prev = self.0.take();
            CURRENT.with(|c| *c.borrow_mut() = prev);
        }
    }
    let fresh = p.as_ref().filter(|p| !current().is_some_and(|c| Arc::ptr_eq(&c.0, &p.0))).map(|p| (p.clone(), CLOCK.with(|c| c.replace(Clock::START))));
    Guard(CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), p)), fresh)
}

/// Work handed out from this thread to `items` pieces (`fork`), each run by a thread that
/// `enter`s it: what it reads of the work done is counted from here (`Clock`); `join` adds what
/// they did to this thread's count once they're done
pub(crate) struct Fork {
    p: Option<Progress>,
    base: u64,
    scale: u64,
    exact: bool,
    done: AtomicU64,
}

/// `items` pieces of work handed out from this thread; `exact`: false where the pieces are split
/// by the cores (`Clock::exact`)
pub(crate) fn fork(items: usize, exact: bool) -> Fork {
    let c = CLOCK.with(Cell::get);
    Fork { p: current(), base: c.now(), scale: c.scale.saturating_mul(items.max(1) as u64), exact: c.exact && exact, done: AtomicU64::new(0) }
}

/// The work done until the guard drops isn't counted: a cache's fill (`LongRun`'s, `Ahead`'s,
/// `Ctx`'s, the draws a round's moves share, `sim::leaf_choice`'s), which whichever piece of work
/// gets there first does, or more than one when they meet it at once: counted, the count would
/// depend on the threads. It reads the count as a piece split by the cores at 0 (no stop at a
/// budget, nor a race cut there; a deadline stops it as anywhere), and its work, the pieces it
/// hands out included, is dropped. A cache whose fill makes no simulated decision (a draw's
/// odds) needs none
pub(crate) fn uncounted() -> impl Drop {
    struct Guard(Clock);
    impl Drop for Guard {
        fn drop(&mut self) {
            CLOCK.with(|c| c.set(self.0));
        }
    }
    Guard(CLOCK.with(|c| c.replace(Clock { base: 0, scale: 1, own: 0, exact: false })))
}

/// `f` run here as a piece split by the cores would be (`Clock::exact` false): where work is split
/// by the cores and one core is all there is, or too little work to split, it reads the count
/// as it would split, so what it reads never depends on the cores
pub(crate) fn as_split<R>(f: impl FnOnce() -> R) -> R {
    let k = fork(1, false);
    let r = {
        let _p = k.enter();
        f()
    };
    k.join();
    r
}

impl Fork {
    /// This thread runs one piece until the guard drops: it works for the analysis that handed
    /// it out, its count read from where it was
    pub(crate) fn enter(&self) -> impl Drop + '_ {
        struct Guard<'f>(&'f Fork, Option<Progress>, Clock);
        impl Drop for Guard<'_> {
            fn drop(&mut self) {
                let own = CLOCK.with(|c| c.replace(self.2)).own;
                self.0.done.fetch_add(own, Ordering::Relaxed);
                let prev = self.1.take();
                CURRENT.with(|c| *c.borrow_mut() = prev);
            }
        }
        let before = CLOCK.with(|c| c.replace(Clock { base: self.base, scale: self.scale, own: 0, exact: self.exact }));
        Guard(self, CURRENT.with(|c| std::mem::replace(&mut *c.borrow_mut(), self.p.clone())), before)
    }

    /// Every piece done: their work counted on this thread
    pub(crate) fn join(self) {
        let done = self.done.into_inner();
        CLOCK.with(|c| c.set(Clock { own: c.get().own.saturating_add(done), ..c.get() }));
    }
}

/// One step of the analysis done
pub(crate) fn step() {
    CURRENT.with(|c| {
        if let Some(p) = c.borrow().as_ref() {
            p.0.steps.fetch_add(1, Ordering::Relaxed);
        }
    });
}

/// One simulated decision: counted (`Clock`), then a `checkpoint`
pub(crate) fn decision() {
    CLOCK.with(|c| c.set(Clock { own: c.get().own.saturating_add(1), ..c.get() }));
    checkpoint();
}

/// `f` on the decisions this thread's analysis has made (`known::Decisions`); none outside one
pub(crate) fn decisions<R>(f: impl FnOnce(&crate::known::Decisions) -> R) -> Option<R> {
    CURRENT.with(|c| c.borrow().as_ref().map(|p| f(&p.0.decisions)))
}

/// `n` simulated decisions made before and asked again, counted as they were then, with a
/// `checkpoint`; false, with nothing counted, where a work budget would end among them: made again,
/// they stop where they would have
pub(crate) fn again(n: u64) -> bool {
    if budget_left().is_some_and(|(left, scale)| scale.saturating_mul(n) >= left) {
        return false;
    }
    add_work(n);
    checkpoint();
    true
}

/// Unwind with `Stopped` if this thread's analysis was asked to stop, with `TimeUp` if it's past
/// its deadline or budget holding a fallback answer (no panic message: neither is a crash)
pub(crate) fn checkpoint() {
    let (stop, time_up) = CURRENT.with(|c| {
        c.borrow().as_ref().map_or((false, false), |p| {
            let up = p.0.timed_up.load(Ordering::Relaxed) || (p.0.fallback.load(Ordering::Relaxed) && p.past_limit());
            if up {
                p.0.timed_up.store(true, Ordering::Relaxed);
            }
            (p.stop_asked(), up)
        })
    });
    if stop {
        std::panic::resume_unwind(Box::new(Stopped));
    }
    if time_up {
        std::panic::resume_unwind(Box::new(TimeUp));
    }
}

/// Whether this thread's analysis has a deadline or a work budget
pub(crate) fn has_limit() -> bool {
    CURRENT.with(|c| c.borrow().as_ref().is_some_and(Progress::has_limit))
}

/// Whether this thread's analysis has a deadline (a race then samples in pieces it can stop
/// between: `compare`)
pub(crate) fn has_deadline() -> bool {
    CURRENT.with(|c| c.borrow().as_ref().is_some_and(|p| p.deadline().is_some()))
}

/// Whether this thread's analysis is past its deadline or, on this thread's count, its budget: a
/// stage that can stop does
pub(crate) fn time_up() -> bool {
    CURRENT.with(|c| c.borrow().as_ref().is_some_and(Progress::past_limit))
}

/// With a work budget: what's left of it on this thread's count, and that count's `scale` (one
/// more decision here counts as `scale`; 0 in a piece split by the cores, whose count doesn't
/// move); `None` without one
pub(crate) fn budget_left() -> Option<(u64, u64)> {
    let b = CURRENT.with(|c| c.borrow().as_ref().and_then(Progress::budget))?;
    let c = CLOCK.with(Cell::get);
    Some((b.saturating_sub(c.now()), if c.exact { c.scale } else { 0 }))
}

/// `n` units of work counted here as decisions are (a race's rounds: `compare::race_with`)
pub(crate) fn add_work(n: u64) {
    CLOCK.with(|c| c.set(Clock { own: c.get().own.saturating_add(n), ..c.get() }));
}

/// This thread's own decisions so far (`Clock::own`): the work a stage did, read before and
/// after it
pub(crate) fn own_work() -> u64 {
    CLOCK.with(Cell::get).own
}

/// What this thread's analysis' limit is called in what it says it stopped at: "the time limit",
/// or "the work budget" (`with_budget`)
pub(crate) fn limit_words() -> &'static str {
    if CURRENT.with(|c| c.borrow().as_ref().is_some_and(|p| p.budget().is_some())) { "the work budget" } else { "the time limit" }
}

/// Say what stopped at the deadline and what it kept (for the analysis' `time_limit`)
pub(crate) fn note(what: String) {
    CURRENT.with(|c| {
        if let Some(p) = c.borrow().as_ref() {
            p.0.notes.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(what);
        }
    });
}


/// Every worker joined, their results in order; where some panicked, a stop (`Stopped`,
/// `TimeUp`) is passed on before any other panic: a worker that unwound with one while holding
/// a lock leaves it poisoned, and another worker's panic on that lock is its echo, not a crash
#[cfg(test)]
pub(crate) fn joined_all<'s, R>(handles: impl IntoIterator<Item = std::thread::ScopedJoinHandle<'s, R>>) -> Vec<R> {
    let results: Vec<std::thread::Result<R>> = handles.into_iter().map(|h| h.join()).collect();
    if results.iter().any(|r| r.is_err()) {
        let mut errors: Vec<Box<dyn std::any::Any + Send>> = results.into_iter().filter_map(|r| r.err()).collect();
        let at = errors.iter().position(|e| is_stopped(&**e) || is_time_up(&**e)).unwrap_or(0);
        std::panic::resume_unwind(errors.swap_remove(at));
    }
    results.into_iter().map(|r| r.unwrap_or_else(|_| unreachable!())).collect()
}

/// Persistent scoped worker pool shared across all `par_map` / `par_chunks_split` calls.
///
/// Reuses `N - 1` background worker threads alongside the calling thread (for `N` logical cores
/// total), eliminating per-call OS thread creation (`clone3`) and nested-parallelism
/// oversubscription while preserving full multi-core help on uneven stragglers: idle workers
/// scan active jobs oldest-first (FIFO), so outer `par_map`s fan out across separate items first
/// and any cores that finish early immediately steal chunks from remaining inner jobs.
struct Pool {
    n_threads: usize,
    state: Mutex<PoolState>,
    cv: Condvar,
}

struct PoolState {
    jobs: Vec<Arc<Job>>,
    idle: usize,
}

struct Job {
    len: usize,
    next: AtomicUsize,
    active: Mutex<usize>,
    done_cv: Condvar,
    ctx: *const (),
    call: unsafe fn(*const (), usize),
    errors: Mutex<Vec<Box<dyn std::any::Any + Send>>>,
}

// SAFETY: `ctx` points to a `&F` where `F: Sync`, and `Job` is strictly scoped: `pool_for_each`
// removes `Job` from `PoolState::jobs` under the pool lock and waits until `*job.active == 0`
// (via a Drop guard) before returning, so no worker can dereference `ctx` after `F` ends.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    /// Claims and executes tasks from this job until none remain, catching any panic (including
    /// `Stopped` / `TimeUp`) so worker threads remain alive and clean.
    fn drain(&self) {
        loop {
            let i = self.next.fetch_add(1, Ordering::Relaxed);
            if i >= self.len {
                break;
            }
            let _oracle = crate::sim::with_oracle_guard(0);
            let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| unsafe {
                (self.call)(self.ctx, i);
            }));
            drop(_oracle);
            if let Err(err) = res {
                self.errors.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(err);
                // Stop claiming further tasks on any panic (in-flight workers still finish and
                // report any `Stopped`/`TimeUp`, which `pool_for_each` prioritizes over crashes).
                self.next.store(self.len, Ordering::Relaxed);
                break;
            }
        }
    }

    fn finish_worker(&self) {
        let mut a = self.active.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        *a -= 1;
        if *a == 0 {
            self.done_cv.notify_all();
        }
    }
}

static POOL: OnceLock<Arc<Pool>> = OnceLock::new();

fn pool() -> &'static Arc<Pool> {
    POOL.get_or_init(|| {
        let n_threads = std::thread::available_parallelism().map_or(4, |n| n.get()).max(1);
        let p = Arc::new(Pool {
            n_threads,
            state: Mutex::new(PoolState { jobs: Vec::new(), idle: 0 }),
            cv: Condvar::new(),
        });
        // Spawn `n_threads - 1` persistent background workers (the caller thread itself is the Nth).
        for _ in 1..n_threads {
            let worker_pool = Arc::clone(&p);
            std::thread::Builder::new()
                .name("bav-pool".into())
                .spawn(move || worker_loop(worker_pool))
                .expect("spawn pool worker");
        }
        p
    })
}

fn worker_loop(p: Arc<Pool>) {
    loop {
        let job = {
            let mut st = p.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            loop {
                // FIFO scan: prefer oldest job that still has unclaimed tasks so outer fan-outs
                // stay independent, and idle workers automatically help inner straggler jobs once
                // all outer items have been claimed.
                let found = st.jobs.iter().find(|j| j.next.load(Ordering::Relaxed) < j.len).cloned();
                if let Some(job) = found {
                    *job.active.lock().unwrap_or_else(std::sync::PoisonError::into_inner) += 1;
                    break job;
                }
                st.idle += 1;
                st = p.cv.wait(st).unwrap_or_else(std::sync::PoisonError::into_inner);
                st.idle -= 1;
            }
        };
        struct ActiveGuard<'a>(&'a Job);
        impl Drop for ActiveGuard<'_> {
            fn drop(&mut self) {
                self.0.finish_worker();
            }
        }
        let _guard = ActiveGuard(&job);
        job.drain();
    }
}

/// Runs `f(i)` for every `i in 0..len` on the persistent pool, returning when all tasks finish
/// (or re-unwinding with the prioritized error, `Stopped`/`TimeUp` first).
fn pool_for_each<F: Fn(usize) + Sync>(len: usize, f: &F) {
    if len == 0 {
        return;
    }
    if len == 1 {
        let _oracle = crate::sim::with_oracle_guard(0);
        f(0);
        return;
    }
    unsafe fn trampoline<F: Fn(usize) + Sync>(ctx: *const (), idx: usize) {
        let f = unsafe { &*(ctx as *const F) };
        f(idx);
    }

    let p = pool();
    if p.n_threads <= 1 {
        for i in 0..len {
            let _oracle = crate::sim::with_oracle_guard(0);
            f(i);
        }
        return;
    }
    let job = Arc::new(Job {
        len,
        next: AtomicUsize::new(0),
        active: Mutex::new(0),
        done_cv: Condvar::new(),
        ctx: (f as *const F).cast(),
        call: trampoline::<F>,
        errors: Mutex::new(Vec::new()),
    });

    // Guard guarantees `job` is removed from the pool and all active workers have exited before
    // `pool_for_each` returns or unwinds (soundness of the erased `&F` lifetime).
    struct ScopeGuard<'a> {
        pool: &'a Pool,
        job: Arc<Job>,
    }
    impl Drop for ScopeGuard<'_> {
        fn drop(&mut self) {
            {
                let mut st = self.pool.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                if let Some(pos) = st.jobs.iter().position(|j| Arc::ptr_eq(j, &self.job)) {
                    st.jobs.remove(pos);
                }
            }
            let mut a = self.job.active.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            while *a > 0 {
                a = self.job.done_cv.wait(a).unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
    }

    {
        let mut st = p.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        st.jobs.push(Arc::clone(&job));
        let wake = (len - 1).min(st.idle);
        if wake >= st.idle && wake > 0 {
            p.cv.notify_all();
        } else {
            for _ in 0..wake {
                p.cv.notify_one();
            }
        }
    }
    let guard = ScopeGuard { pool: p, job: Arc::clone(&job) };
    job.drain();
    drop(guard);

    let mut errors = std::mem::take(&mut *job.errors.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
    if !errors.is_empty() {
        let at = errors.iter().position(|e| is_stopped(&**e) || is_time_up(&**e)).unwrap_or(0);
        std::panic::resume_unwind(errors.swap_remove(at));
    }
}

/// Per-index output slots written once by the unique thread that claims index `i`.
struct SyncSlots<R>(Vec<UnsafeCell<Option<R>>>);
unsafe impl<R: Send> Sync for SyncSlots<R> {}

impl<R: Send> SyncSlots<R> {
    fn new(len: usize) -> Self {
        let mut v = Vec::with_capacity(len);
        for _ in 0..len {
            v.push(UnsafeCell::new(None));
        }
        Self(v)
    }

    #[inline]
    unsafe fn write(&self, i: usize, val: R) {
        unsafe { *self.0[i].get() = Some(val) };
    }

    fn into_vec(self) -> Vec<R> {
        self.0.into_iter().map(|c| c.into_inner().expect("pool slot written")).collect()
    }
}

/// Runs `f` over `items` on all cores, keeping order: the analysis' fan-out (`advise`) and a big
/// hand's screen (`sim::big_hand_moves`). Each worker takes the next item not yet taken, so items
/// that cost more than others don't leave cores idle. The workers work for this thread's
/// analysis: a stop reaches them (`checkpoint`), and a worker's panic passes on as it was
/// (`joined_all`).
pub(crate) fn par_map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    par_map_as(items, true, f)
}

/// `par_map` over pieces split by the cores (a race's rounds, `compare`): their work is counted,
/// but they read only the count where they were handed out (`Clock::exact`)
pub(crate) fn par_map_split<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    par_map_as(items, false, f)
}

fn par_map_as<T: Sync, R: Send>(items: &[T], exact: bool, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if items.is_empty() {
        return Vec::new();
    }
    let fork = fork(items.len(), exact);
    let slots = SyncSlots::new(items.len());
    pool_for_each(items.len(), &|i| {
        let _p = fork.enter();
        checkpoint();
        let val = f(&items[i]);
        // SAFETY: `pool_for_each` visits each index `0..items.len()` at most once.
        unsafe { slots.write(i, val) };
    });
    fork.join();
    slots.into_vec()
}

/// Runs `f(i)` for every `i in 0..len` in parallel chunks (`Clock::exact` false: split by the
/// cores, for `sim::round_odds`, `sim::over_runs`, `sim::joker_growth`), keeping exact `0..len`
/// order. Small `len` runs inline via `as_split`.
pub(crate) fn par_chunks_split<R: Send>(len: usize, min_par: usize, f: impl Fn(usize) -> R + Sync) -> Vec<R> {
    if len == 0 {
        return Vec::new();
    }
    let n_threads = pool().n_threads;
    if n_threads <= 1 || len < min_par {
        return as_split(|| (0..len).map(f).collect());
    }
    let chunk = (len / (n_threads * 4)).clamp(1, 8);
    let chunks = len.div_ceil(chunk);
    let fork = fork(chunks, false);
    let slots = SyncSlots::new(len);
    pool_for_each(chunks, &|c| {
        let _p = fork.enter();
        let start = c * chunk;
        let end = (start + chunk).min(len);
        for i in start..end {
            let val = f(i);
            // SAFETY: chunks `[start, end)` partition `0..len` disjointly.
            unsafe { slots.write(i, val) };
        }
    });
    fork.join();
    slots.into_vec()
}

/// `f(i)` for every `i in 0..len`, each a simulated round (or more), split between the cores that have
/// nothing else to do, in the place of a loop here. This thread reads the work they did once they're all
/// done, and stops there if the loop would have stopped on the way: later, with more counted. So only
/// where a stop drops the count with the answer, as every caller is: inside a piece handed out
/// (`par_map`), or `uncounted`
pub(crate) fn par_rounds<R: Send>(len: usize, f: impl Fn(usize) -> R + Sync) -> Vec<R> {
    if crate::sim::oracle_rollouts() > 0 {
        // (this thread's own: `sim::with_oracle_guard`)
        return (0..len).map(f).collect();
    }
    let out = par_chunks_split(len, 2, f);
    checkpoint();
    out
}

/// `par_map`, where a worker takes no more items once `stop()` says so (from item `min` on: the
/// items before it are always done). The items done are those before the first `None`; an
/// item after a hole may be done too (`stop` can turn false again: a lifted deadline).
pub(crate) fn par_map_until<T: Sync, R: Send>(items: &[T], min: usize, stop: impl Fn() -> bool + Sync, f: impl Fn(&T) -> R + Sync) -> Vec<Option<R>> {
    let idx: Vec<usize> = (0..items.len()).collect();
    let halted = AtomicBool::new(false);
    par_map_split(&idx, |&i| {
        if i >= min && (halted.load(Ordering::Relaxed) || stop()) {
            halted.store(true, Ordering::Relaxed);
            return None;
        }
        Some(f(&items[i]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn par_map_keeps_the_items_order_whatever_each_costs() {
        // the workers take items one at a time, the costly ones (every seventh) taking longer
        let items: Vec<u64> = (0..300).collect();
        let out = par_map(&items, |&x| {
            let mut s = x;
            for _ in 0..if x % 7 == 0 { 200_000 } else { 10 } {
                s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            }
            (x, s)
        });
        assert!(out.iter().enumerate().all(|(i, o)| o.0 == i as u64));
    }

    #[test]
    fn a_stop_reaches_the_threads_and_unwinds_as_stopped() {
        let p = Progress::new();
        let _g = enter(Some(p.clone()));
        step();
        assert_eq!(p.steps_done(), 1);
        checkpoint();
        p.stop();
        let inherited = current();
        let r = std::thread::scope(|s| {
            let h = s.spawn(move || {
                let _g = enter(inherited);
                checkpoint();
            });
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| joined_all([h])))
        });
        assert!(r.is_err_and(|e| is_stopped(&*e)));
        // a thread working for no analysis never stops
        std::thread::spawn(checkpoint).join().unwrap();
    }

    #[test]
    fn a_deadline_is_past_once_its_time_is_up_and_unwinds_only_with_a_fallback_held() {
        let p = Progress::with_deadline(Some(Duration::ZERO));
        let _g = enter(Some(p.clone()));
        assert!(has_deadline() && time_up());
        // no fallback held: the checkpoint lets the analysis run on (the stages that can stop do)
        checkpoint();
        p.hold_fallback();
        let r = std::panic::catch_unwind(checkpoint);
        assert!(r.is_err_and(|e| is_time_up(&*e) && !is_stopped(&*e)));
        // lifted: no deadline, nothing past it
        p.lift_deadline();
        assert!(!has_deadline() && !time_up());
        checkpoint();
        // no deadline set at all: never past it
        let q = Progress::with_deadline(None);
        assert!(q.deadline().is_none() && !q.past_deadline());
    }

    #[test]
    fn a_budget_is_read_on_each_threads_count_and_the_pieces_work_adds_up_once_joined() {
        // 10 decisions here, then 4 pieces of 30 each: a piece reads where it was handed out
        // plus its own work as if the other three were as far along (10 + 4 × 30 = 130, past a
        // budget of 100 by its own count, the same whichever thread runs it and when); pieces
        // split by the cores read only where they were handed out (10). Joined, all 130 count
        let p = Progress::with_budget(Some(100));
        let _g = enter(Some(p.clone()));
        for _ in 0..10 {
            decision();
        }
        assert!(!time_up() && budget_left() == Some((90, 1)));
        let seen = par_map(&[0, 1, 2, 3], |_| {
            let before = time_up();
            for _ in 0..30 {
                decision();
            }
            (before, time_up(), budget_left())
        });
        assert!(seen.iter().all(|s| *s == (false, true, Some((0, 4)))), "{seen:?}");
        assert!(time_up() && own_work() == 130);
        let split = par_map_split(&[0, 1], |_| {
            for _ in 0..100 {
                decision();
            }
            budget_left()
        });
        assert!(split.iter().all(|s| *s == Some((0, 0))), "{split:?}");
        assert_eq!(own_work(), 330);
        // leaving the analysis records its count, and a fresh one starts at 0
        drop(_g);
        assert_eq!(p.work(), 330);
        let q = Progress::with_budget(Some(100));
        let _h = enter(Some(q.clone()));
        assert_eq!((own_work(), budget_left()), (0, Some((100, 1))));
        // the same analysis entered again (a stage's own `enter`) keeps its count
        decision();
        let _i = enter(Some(q.clone()));
        assert_eq!(own_work(), 1);
    }

    #[test]
    fn rounds_split_between_the_cores_stop_an_analysis_their_loop_would_have_stopped() {
        let p = Progress::with_budget(Some(100));
        let _g = enter(Some(p.clone()));
        p.hold_fallback();
        let round = |i: usize| {
            decision();
            i
        };
        assert_eq!(par_rounds(60, round), (0..60).collect::<Vec<_>>());
        assert_eq!(own_work(), 60);
        // past the budget: once they're joined, not among them
        let r = std::panic::catch_unwind(|| par_rounds(60, round));
        assert!(r.is_err_and(|e| is_time_up(&*e)) && own_work() == 120);
    }

    #[test]
    fn par_map_until_does_the_items_before_min_and_stops_taking_after() {
        let items: Vec<usize> = (0..100).collect();
        let out = par_map_until(&items, 10, || true, |&x| x);
        assert!(out[..10].iter().enumerate().all(|(i, o)| *o == Some(i)));
        assert!(out[10..].iter().all(Option::is_none));
        let all = par_map_until(&items, 0, || false, |&x| x);
        assert!(all.iter().enumerate().all(|(i, o)| *o == Some(i)));
    }

    #[test]
    fn nested_pool_calls_preserve_order_work_and_recover_after_stop() {
        let p = Progress::new();
        let _g = enter(Some(p.clone()));
        let outer: Vec<usize> = (0..12).collect();
        let out = par_map(&outer, |&k| {
            par_chunks_split(64, 16, |i| {
                decision();
                k * 100 + i
            })
        });
        assert_eq!(out.len(), 12);
        for (k, row) in out.iter().enumerate() {
            assert_eq!(row.len(), 64);
            assert!(row.iter().enumerate().all(|(i, &v)| v == k * 100 + i));
        }
        assert_eq!(own_work(), 12 * 64);

        // Unwinding with Stopped in nested pool work leaves the pool healthy for later calls.
        let p2 = Progress::new();
        let _g2 = enter(Some(p2.clone()));
        p2.stop();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_map(&[0, 1, 2, 3], |_| par_chunks_split(32, 8, |_| decision()));
        }));
        assert!(r.is_err_and(|e| is_stopped(&*e)));

        let p3 = Progress::new();
        let _g3 = enter(Some(p3.clone()));
        let ok = par_chunks_split(40, 8, |i| i * 3);
        assert!(ok.iter().enumerate().all(|(i, &v)| v == i * 3));

        // `par_chunks_split` under `with_budget` matches `as_split` work count and budget reads.
        let pb = Progress::with_budget(Some(50));
        let _gb = enter(Some(pb.clone()));
        for _ in 0..10 {
            decision();
        }
        let got_split = par_chunks_split(40, 8, |_| {
            decision();
            budget_left()
        });
        assert!(got_split.iter().all(|s| *s == Some((40, 0))));
        assert_eq!(own_work(), 50);
        drop(_gb);
        assert_eq!(pb.work(), 50);

        // Unwinding with TimeUp and a non-stop panic leaves the pool healthy for later calls.
        let pt = Progress::with_deadline(Some(Duration::ZERO));
        pt.hold_fallback();
        let _gt = enter(Some(pt.clone()));
        let rt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_chunks_split(32, 8, |_| decision());
        }));
        assert!(rt.is_err_and(|e| is_time_up(&*e)));
        drop(_gt);

        let rp = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_chunks_split(64, 8, |i| if i == 3 { panic!("boom") } else { i });
        }));
        assert!(rp.is_err());

        let after = par_chunks_split(32, 8, |i| i + 1);
        assert!(after.iter().enumerate().all(|(i, &v)| v == i + 1));
    }

    #[test]
    fn pool_isolates_and_restores_oracle_across_caller_and_unwinds() {
        // Caller has oracle enabled: pooled tasks (whether on persistent workers or drained by the
        // calling thread) must enter with ORACLE == 0 and restore prior state on normal exit or
        // unwind (Stopped / panic), never leaking ORACLE onto persistent workers or the caller.
        let _caller = crate::sim::with_oracle_guard(8);
        let items: Vec<usize> = (0..64).collect();
        let seen = par_map(&items, |_| crate::sim::oracle_rollouts());
        assert!(seen.iter().all(|&v| v == 0), "pooled tasks saw caller oracle: {seen:?}");
        assert_eq!(crate::sim::oracle_rollouts(), 8);

        // Simulate a task setting ORACLE = 24 (like advise::play::oracle_block) and unwinding via
        // Stopped or panic without manual cleanup.
        let p = Progress::new();
        let _g = enter(Some(p.clone()));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_map(&items, |&i| {
                crate::sim::set_oracle(24);
                if i == 0 {
                    p.stop();
                }
                checkpoint();
            });
        }));
        assert!(r.is_err_and(|e| is_stopped(&*e)));
        drop(_g);
        assert_eq!(crate::sim::oracle_rollouts(), 8, "caller oracle must be restored after unwind");

        let rp = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_map(&items, |&i| {
                crate::sim::set_oracle(24);
                if i % 7 == 0 {
                    panic!("simulated task panic");
                }
            });
        }));
        assert!(rp.is_err());
        assert_eq!(crate::sim::oracle_rollouts(), 8);

        // `len == 1` fast path must also isolate from caller oracle and restore on normal return or unwind.
        let single_seen = par_map(&[0usize], |_| {
            let entry = crate::sim::oracle_rollouts();
            crate::sim::set_oracle(24);
            entry
        });
        assert_eq!(single_seen, vec![0], "len == 1 pooled task saw caller oracle");
        assert_eq!(crate::sim::oracle_rollouts(), 8, "caller oracle leaked from len == 1 task");
        let single_unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            par_map(&[0usize], |_| {
                crate::sim::set_oracle(24);
                panic!("len == 1 panic");
            });
        }));
        assert!(single_unwind.is_err());
        assert_eq!(crate::sim::oracle_rollouts(), 8, "caller oracle leaked after len == 1 unwind");

        // Subsequent pooled tasks across all persistent workers must still start with ORACLE == 0.
        let after = par_map(&items, |_| crate::sim::oracle_rollouts());
        assert!(after.iter().all(|&v| v == 0), "persistent worker leaked oracle after unwind: {after:?}");
    }
}
