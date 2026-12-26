//! A blind's shown chance on saved states, played again with many more rounds: by the simulated
//! player (what the page shows, there from 100 or 300 rounds) and by the oracle (`sim::set_oracle`:
//! each decision searched on futures of its own). The measures assert nothing about the advice. Run
//! one by its name (`--exact`: the two write different columns):
//! `BAV_BLINDS=<file: a .jkr path a line> BAV_OUT=<tsv> cargo test --release --test blind_odds --
//! --ignored --exact --nocapture blind_odds`; `BAV_N` rounds for the player (default 2000), `BAV_ON`
//! for the oracle (default 200, 0: none; at most `BAV_N`), `BAV_R` futures an alternative (default
//! 24), `BAV_SEED` (default 42, the analysis' own: the first 100 rounds are then the ones the bot's
//! page showed). The rows are kept as they're made (`stamp::Partial`, beside `BAV_OUT`): the same
//! command run again after the run was cut short carries on, one with other settings or code
//! starts over. `BAV_OUT` is written when the last state is done, its first lines (`#`) the check,
//! the code, the settings and the columns; one already there is set aside (`<name>.previous.<ext>`).
//! At a blind select the blind on offer from its start; in a blind the round from the state saved.
//! `blind_odds_best_play`: the same with Best play choosing every move, on the boards it can carry.
//! `pile_order_moves_nothing` asserts: the quick pass gives one answer whatever order the save holds
//! the draw pile in (minutes a state). Results of 2026-12-22 (from the version before the round
//! was carried whole, `Carried`): docs/design.md gap 6.

use std::collections::BTreeMap;
use std::path::Path;

#[path = "common/stamp.rs"]
mod stamp;

use balatro_advisor::{
    advise,
    data::GameData,
    engine::{Joker, Rng, hand::HandType, joker::ability_from_config, score, score::Board},
    model::Card,
    save, sim,
};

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

/// The blind on offer from its start, or the round in progress, as the advice simulates it: the run
/// with its jokers in the order the analysis values them on (the bot arranges them before it selects
/// a blind too), its board and the round's start; none where the save holds neither
fn start_of(run: &save::RunState, seed: u64) -> Option<(save::RunState, Board, sim::RoundStart)> {
    let data = GameData::bundled();
    // As the analysis reads it: a Stone card's rank and suit stay unknown (`advise.rs` `analyze`)
    let run = &*run.fronts_hidden();
    // `advise.rs` `analyze_ordered`: arranged, but not face down (Amber Acorn's blind)
    let arranged = if run.jokers_seen() {
        let order = advise::arranged_order_as_valued(&Board::from_run(run, data), run, &run.full_deck());
        save::RunState { jokers: order.iter().map(|&i| run.jokers[i].clone()).collect(), ..run.clone() }
    } else {
        run.clone()
    };
    let run = &arranged;
    let b = Board::from_run(run, data);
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
    Some((arranged, b, start))
}

/// A joker's card as the game data has it (`Joker::from_save` reads it back as `j`)
fn card_of(j: &Joker) -> save::JokerCard {
    let data = GameData::bundled();
    let c = data.center(&j.key).expect("a joker the data holds");
    save::JokerCard { key: j.key.clone(), name: data.name(&j.key).to_string(), edition: j.edition, eternal: false, perishable: None, rental: false, debuff: j.debuff, cost: c.cost, sell_value: j.sell_value as i64, ability: ability_from_config(&c.config), pending_tag_edition: None }
}

/// Cards made comparable as a set: sorted, the mark a play leaves taken off
fn same_cards(v: &mut [Card]) {
    v.iter_mut().for_each(|c| c.played_this_ante = false);
    v.sort_by_key(|c| c.order_key());
}

/// A round played move by move with its state held twice: the board the engine plays on (`b`, the
/// truth: `Board::discard` and `Board::after_hand` change it) and the run an analysis is given
/// (`r`), written from it after every move (`write`) and read back to check that nothing was left
/// behind (`Carried::apart`)
struct Carried {
    b: Board,
    r: save::RunState,
    /// Your jokers' cards, by `Joker::id`: the board keeps the id wherever a joker sits
    cards: BTreeMap<u32, save::JokerCard>,
    /// Every card owned in the round (`same_cards`)
    owned: Vec<Card>,
    hand: Vec<Card>,
    deck: Vec<Card>,
    size: usize,
    scored: f64,
    target: f64,
    rng: Rng,
}

/// The jokers that read the counts `Board::count_deck` sets beside the deck's size: Steel Joker
/// (`steel_tally`), Stone Joker (`stone_tally`), Driver's License (`driver_tally`), Cloud 9
/// (`nine_tally`)
const TALLY_READERS: [&str; 4] = ["j_steel_joker", "j_stone", "j_drivers_license", "j_cloud_9"];

impl Carried {
    /// Round `i` of `sim::round_results(_, start, _, seed)` as `sim::play_round` sets and deals it
    /// (the same draws: the blind's random setup, the pile), from `run` with its jokers as they sit.
    /// `Err`: a board this can't carry from hand to hand.
    fn set(run: &save::RunState, start: &sim::RoundStart, i: usize, seed: u64) -> Result<Carried, String> {
        let data = GameData::bundled();
        if !run.consumables.is_empty() || start.hidden.is_some() || ["bl_hook", "bl_house", "bl_mark", "bl_wheel", "bl_fish", "bl_final_acorn", "bl_final_leaf", "bl_final_heart", "bl_final_bell"].contains(&start.blind.as_str()) {
            return Err("consumables or a boss not carried".into());
        }
        // `sim::round_results`' own stream (`sim::rng` draws once first, which deals another round)
        let mut rng = Rng::new(seed.wrapping_add(i as u64 * 7919));
        let fresh = start.fresh;
        // (`sim.rs` `set_seed`)
        let (mut b, start) = Board::from_run(run, data).at_blind_set_drawn(start, rng.clone().next_u64() ^ 0x626c_696e_6400);
        // refused by the joker, before a card is played: refused once its numbers moved, a board
        // would count only where every round was won first
        if let Some(j) = b.jokers.iter().find(|j| !j.debuff && (balatro_advisor::engine::CHANGE_IN_ROUND.contains(&j.key.as_str()) || j.key == "j_hit_the_road")) {
            return Err(format!("{}: its numbers move in the round", j.key));
        }
        // a card Trading Card destroys leaves the deck's counts here (`Carried::discard` counts the
        // deck again) but not in the simulated player's round (`Board::discard_eating` lowers only
        // `playing_cards`, `sim::play_round` counts nothing again): with a joker reading those
        // counts the two would score different boards after the same discard
        if b.jokers.iter().any(|j| j.key == "j_trading")
            && let Some(j) = b.jokers.iter().find(|j| TALLY_READERS.contains(&j.key.as_str()))
        {
            return Err(format!("j_trading beside {}: the deck's counts after its destroyed card not carried alike", j.key));
        }
        let mut r = run.clone();
        r.screen = save::Screen::SelectingHand;
        if fresh {
            // what the jokers made as the blind was set give for good, then the round's own
            r.hand_size += b.round_resets.0;
            r.round_hands += b.round_resets.1;
            r.round_discards += b.round_resets.2;
            r.tags.retain(|t| t != "tag_juggle");
            r.discard_pile.clear();
            let bl = r.blinds.iter_mut().find(|b| b.state == "Select").ok_or("no blind")?;
            bl.state = "Current".into();
            r.current_blind = Some(save::CurrentBlind { key: bl.key.clone(), name: bl.name.clone(), target: start.target, scored: 0.0, disabled: b.blind.disabled, hands_seen: vec![], only_hand: None });
        }
        r.round_hand_size_delta = start.hand_size - r.hand_size;
        let mut cards: BTreeMap<u32, save::JokerCard> = (1..).zip(run.jokers.iter().cloned()).collect();
        for j in b.jokers.iter().filter(|j| j.id as usize > run.jokers.len()) {
            // made as the blind was set (Riff-raff): as the game data has it. One made that is refused
            // above drops the whole blind, so with a free slot few get through many rounds
            cards.insert(j.id, card_of(j));
        }
        let (hand, mut deck, size) = (start.hand.clone(), start.deck.clone(), start.hand_size.max(1) as usize);
        sim::shuffle(&mut deck, &mut rng);
        (b.hands_left, b.discards_left) = (start.hands, start.discards);
        let mut owned: Vec<Card> = hand.iter().chain(&deck).chain(&r.discard_pile).copied().collect();
        same_cards(&mut owned);
        // (Hologram, a Stone card Marble Joker added; any other is a card written wrong)
        if let Some(j) = b.jokers.iter().find(|j| Joker { id: j.id, ..Joker::from_save(&cards[&j.id], data) } != **j) {
            assert_eq!(j.key, "j_hologram", "a joker's card isn't the joker the board plays");
            return Err(format!("{}: its numbers move as the blind is set", j.key));
        }
        let mut c = Carried { b, r, cards, owned, hand, deck, size, scored: start.scored, target: start.target, rng };
        // a hand short since its last draw plays as it is (`RoundStart::first_fill`)
        c.draw(if c.hand.is_empty() { size } else { size.saturating_sub(start.short) });
        c.write();
        Ok(c)
    }

    fn draw(&mut self, to: usize) {
        while self.hand.len() < to {
            match self.deck.pop() {
                Some(c) => self.hand.push(c),
                None => break,
            }
        }
        self.b.deck_remaining = self.deck.len() as i64;
    }

    /// The run as the board leaves it, checked: something left behind is this test's fault, so it
    /// panics
    fn write(&mut self) {
        let (b, r) = (&self.b, &mut self.r);
        // the pile given sorted: nothing of the order this round is dealt in reaches the advice
        let mut pile = self.deck.clone();
        pile.sort_by_key(|c| c.order_key());
        (r.hand, r.draw_pile) = (self.hand.clone(), pile);
        (r.hands_left, r.discards_left, r.discards_used) = (b.hands_left, b.discards_left, b.discards_used);
        (r.dollars, r.hands_played, r.joker_slots) = (b.dollars, b.hands_played, b.joker_slots);
        r.jokers = b.jokers.iter().map(|j| self.cards[&j.id].clone()).collect();
        for (name, h) in r.hand_levels.iter_mut() {
            if let Some(t) = HandType::from_name(name) {
                let l = &b.levels[t as usize];
                (h.level, h.chips, h.mult, h.played, h.played_this_round, h.visible) = (l.level, l.chips, l.mult, l.played, l.played_this_round, l.visible);
            }
        }
        let cb = r.current_blind.as_mut().expect("a blind in play");
        cb.scored = self.scored;
        cb.hands_seen = HandType::ALL.iter().filter(|h| b.blind.eye_seen & h.bit() != 0).map(|h| h.name().into()).collect();
        cb.only_hand = b.blind.mouth_only.map(|h| h.name().into());
        let apart = self.apart();
        assert!(apart.is_empty(), "the run given to Best play isn't the board played on: {apart:?}");
        // what the board doesn't hold
        let cb = self.r.current_blind.as_ref().unwrap();
        assert_eq!((self.r.round_hand_size().max(1) as usize, cb.scored, cb.target), (self.size, self.scored, self.target), "the hand size, the score and the target");
        let mut cards = self.r.full_deck();
        same_cards(&mut cards);
        assert!(cards == self.owned, "the run's cards aren't the round's");
    }

    /// The fields in which the board read from the run (`Board::from_run`) isn't the board played
    /// on. Left out: what only the simulated rounds keep (`Board::added_cards`, `round_resets`,
    /// `played_ante`, `ante_over`; `goals` and `Joker::id` aren't serialized).
    fn apart(&self) -> Vec<String> {
        let fields = |b: &Board| match serde_json::to_value(b) {
            Ok(serde_json::Value::Object(mut m)) => {
                for k in ["added_cards", "round_resets", "played_ante", "ante_over"] {
                    m.remove(k);
                }
                m
            }
            other => panic!("a board is an object: {other:?}"),
        };
        let (here, read) = (fields(&self.b), fields(&Board::from_run(&self.r, GameData::bundled())));
        here.keys().chain(read.keys().filter(|k| !here.contains_key(*k))).filter(|k| here.get(*k) != read.get(*k)).cloned().collect()
    }

    /// Your jokers put in this order (their places as they sit; empty: left), as a player drags them
    /// before the move and leaves them
    fn arrange(&mut self, order: &[usize]) {
        if !order.is_empty() {
            assert!(order.len() == self.b.jokers.len() && (0..order.len()).all(|i| order.contains(&i)), "not an order of the row: {order:?}");
            self.b.jokers = order.iter().map(|&i| self.b.jokers[i].clone()).collect();
        }
    }

    /// The cards at `idx` taken out of the hand
    fn pick(&mut self, idx: &[usize]) -> Vec<Card> {
        let picked = idx.iter().map(|&k| self.hand[k]).collect();
        self.hand = (0..self.hand.len()).filter(|k| !idx.contains(k)).map(|k| self.hand[k]).collect();
        picked
    }

    fn discard(&mut self, idx: &[usize]) {
        let picked = self.pick(idx);
        let owned = self.b.playing_cards;
        self.b.discard(&picked);
        if self.b.playing_cards == owned {
            self.r.discard_pile.extend(picked);
        } else {
            // Trading Card destroyed it: out of the deck, and of the counts jokers read (the
            // engine's step lowers only the deck's size)
            let left: Vec<Card> = self.hand.iter().chain(&self.deck).chain(&self.r.discard_pile).copied().collect();
            assert_eq!(left.len() as i64, self.b.playing_cards, "the cards left");
            self.b.count_deck(&left);
            let (gone, mut one) = (picked[0], picked.clone());
            same_cards(&mut one);
            let at = self.owned.iter().position(|c| *c == one[0]).unwrap_or_else(|| panic!("{} wasn't owned", gone.label()));
            self.owned.remove(at);
        }
        self.draw(score::refilled(&self.b, self.hand.len(), self.size));
        self.write();
    }

    /// Plays the cards at `idx`: what they scored. The round is won once `scored` reaches `target`;
    /// nothing is drawn or written then.
    fn play(&mut self, idx: &[usize]) -> f64 {
        let picked = self.pick(idx);
        let o = score::score_pressed_in(&self.b, None, &picked, &self.hand, &mut self.rng, false);
        self.scored += o.score;
        if self.scored < self.target {
            let _ = self.b.after_hand(&o);
            self.r.discard_pile.extend(picked.into_iter().map(|c| Card { played_this_ante: true, ..c }));
            self.draw(score::refilled(&self.b, self.hand.len(), self.size));
            self.write();
        }
        o.score
    }
}

/// Round `i` of `sim::round_results` (the same deal) with every move Best play's own: the quick
/// pass, as the bot runs it, on the run as the round leaves it, the jokers put in the order it names
/// for the move. `Err`: a board `Carried` can't carry, or a move with a sale or a use first.
/// Not carried, as the engine's rounds don't have them either: what a joker or a seal makes in the
/// round (8 Ball, Superposition, a Purple Seal's Tarot) and a card a hand changes or destroys (Glass,
/// Vampire, Hiker, Sixth Sense, DNA).
fn best_play_round(run: &save::RunState, start: &sim::RoundStart, i: usize, seed: u64) -> Result<bool, String> {
    let mut c = Carried::set(run, start, i, seed)?;
    while c.b.hands_left > 0 && !c.hand.is_empty() {
        // (`sims` is the rest of the quick pass's, as the bot runs it: how many rounds Best play
        // races its moves on is its own budget, `advise/play.rs` `SEARCH_BUDGET`)
        let a = advise::analyze(&c.r, GameData::bundled(), None, &advise::Options { quick: true, sims: 100, ..Default::default() });
        let m = a.best_play.ok_or("no best play")?;
        if m.sell_first.is_some() || m.use_first.is_some() {
            return Err("a sale or a use before the move".into());
        }
        c.arrange(&m.joker_indices);
        let (before, hands, discards) = (c.scored, c.b.hands_left, c.b.discards_left);
        let labels = |v: &mut dyn Iterator<Item = usize>| v.map(|k| c.hand[k].label()).collect::<Vec<_>>().join(" ");
        let shown = std::env::var("BAV_TRACE").is_ok().then(|| (labels(&mut m.indices.iter().copied()), labels(&mut (0..c.hand.len()).filter(|k| !m.indices.contains(k)))));
        let made = if m.action == "discard" {
            c.discard(&m.indices);
            0.0
        } else {
            c.play(&m.indices)
        };
        if let Some((cards, held)) = shown {
            println!("  round {i}: {before:.0} of {:.0}, {hands} hands {discards} discards, {} {cards} | held {held}{} (scored {made:.0}, Best play's {:.0})", c.target, m.action, if m.jokers.is_empty() { String::new() } else { format!(" | jokers {}", m.jokers.join(", ")) }, m.score);
        }
        if c.scored >= c.target {
            return Ok(true);
        }
    }
    Ok(false)
}

fn setting(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

/// A measure's rows, one a state of `BAV_BLINDS`, written to `BAV_OUT` (the module's text): `row`
/// gives a state's cells after its path
fn rows(check: &str, columns: &str, row: impl Fn(&save::RunState) -> String) {
    let list = std::fs::read_to_string(std::env::var("BAV_BLINDS").expect("BAV_BLINDS: a file of .jkr paths")).unwrap();
    let path = std::path::absolute(std::env::var("BAV_OUT").expect("BAV_OUT: the output file")).unwrap();
    let (dir, file) = (path.parent().unwrap(), path.file_name().unwrap().to_str().unwrap());
    let run = stamp::start(check, Some(&path));
    let mut part = stamp::Partial::open(dir, &format!("{file}.{check}"), &run);
    let mut settings: Vec<String> = std::env::vars().filter(|(k, _)| k.starts_with("BAV_")).map(|(k, v)| format!("{k}={v}")).collect();
    settings.sort();
    let mut out = format!("# {check} on source {}: {}\n# file\t{columns}\n", stamp::source_hash(Path::new(env!("CARGO_MANIFEST_DIR"))), settings.join(" "));
    for f in list.lines().filter(|f| !f.is_empty()) {
        if part.get(f).is_none() {
            let cells = match save::load(Path::new(f), GameData::bundled()) {
                Ok(r) => row(&r),
                Err(e) => format!("skipped: not read ({e:?})"),
            };
            println!("{f}: {cells}");
            part.put(f, &[&cells]);
        }
        out += &format!("{f}\t{}\n", part.get(f).unwrap()[0]);
    }
    stamp::set_aside(dir, file);
    std::fs::write(&path, out).unwrap();
    part.finish();
}

fn wins(v: &[bool]) -> usize {
    v.iter().filter(|w| **w).count()
}

/// Best play's own win rate against the simulated player's and the oracle's on the same deals (each
/// draws from the pile in the same order; the 26 boards of 2026-12-22 had Best play on deals of its
/// own), on the states `best_play_round` can carry: `BAV_BLINDS`, `BAV_OUT` as `blind_odds`; the
/// deals from `BAV_SEED` (default 1000003: not the analysis' own 42, whose simulated rounds would
/// share them); `BAV_ON` rounds (default 40), `BAV_R` the oracle's futures; `BAV_TRACE` set prints
/// every move of Best play's (the simulated player's aren't printed)
#[test]
#[ignore]
fn blind_odds_best_play() {
    let (n, r, seed) = (setting("BAV_ON", 40), setting("BAV_R", 24), setting("BAV_SEED", 1_000_003) as u64);
    rows("blind_odds_best_play", "boss\trounds\tplayer (1: that round won)\toracle\tBest play\tBest play's seconds", |run| {
        let Some((run, b, start)) = start_of(run, seed) else { return "skipped: no blind on offer or in play".into() };
        let t = std::time::Instant::now();
        match (0..n).map(|i| best_play_round(&run, &start, i, seed)).collect::<Result<Vec<bool>, String>>() {
            Err(e) => format!("{}\tskipped: {e}", start.blind),
            Ok(bp) => {
                let took = t.elapsed().as_secs_f64();
                let (a, o) = (play(&b, &start, n, seed, 0), play(&b, &start, n, seed, r));
                println!("of {n} player {} oracle {} Best play {}", wins(&a), wins(&o), wins(&bp));
                let w = |v: &[bool]| v.iter().map(|w| if *w { '1' } else { '0' }).collect::<String>();
                format!("{}\t{n}\t{}\t{}\t{}\t{took:.1}", start.blind, w(&a), w(&o), w(&bp))
            }
        }
    });
}

#[test]
#[ignore]
fn blind_odds() {
    let (n, on, r, seed) = (setting("BAV_N", 2000), setting("BAV_ON", 200), setting("BAV_R", 24), setting("BAV_SEED", 42) as u64);
    assert!(n >= on, "BAV_N ({n}) below BAV_ON ({on}): the player's wins on the oracle's rounds need them played");
    rows("blind_odds", "boss\ttarget\tconsumables\tfirst rounds\twon of them\trounds\twon\twon of the oracle's rounds\toracle's rounds\toracle won\tseconds\toracle's seconds", |run| {
        let Some((run, b, start)) = start_of(run, seed) else { return "skipped: no blind on offer or in play".into() };
        let t = std::time::Instant::now();
        let a = play(&b, &start, n, seed, 0);
        let ta = t.elapsed().as_secs_f64();
        let t = std::time::Instant::now();
        let o = play(&b, &start, on, seed, r);
        let to = t.elapsed().as_secs_f64();
        let first = &a[..n.min(100)];
        // the player's wins on the oracle's own rounds too, so the two compare paired
        format!("{}\t{}\t{}\t{}\t{}\t{n}\t{}\t{}\t{on}\t{}\t{ta:.1}\t{to:.1}", start.blind, start.target, run.consumables.len(), first.len(), wins(first), wins(&a), wins(&a[..on]), wins(&o))
    });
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

/// A run in a blind's round, or (`fresh`) at its blind select: a plain deck, these jokers, `hand`
/// held and the rest in the pile, 4 hands and 3 discards, hand size 8
fn run_with(jokers: &[&str], hand: &[Card], target: f64, fresh: bool) -> save::RunState {
    let data = GameData::bundled();
    let mut r: save::RunState = serde_json::from_str(
        r#"{
            "seed": "T", "won": false, "game_version": "", "screen": "selecting_hand", "stake": 1, "deck": "Red Deck",
            "ante": 2, "win_ante": 8, "blind_scaling": 1, "ante_scaling": 1.0, "round": 4, "dollars": 10.0,
            "interest_amount": 1, "interest_cap": 25, "money_per_hand": 1.0, "base_reroll_cost": 5, "skips": 0, "hands_played": 0,
            "tarots_used": 0, "starting_deck_size": 52, "most_played_hand": "", "hands_left": 4, "discards_left": 3,
            "round_hands": 4, "round_discards": 3, "hand_size": 8, "joker_slots": 5, "consumable_slots": 2, "probability_normal": 1.0,
            "jokers": [], "consumables": [], "hand": [], "draw_pile": [], "discard_pile": [], "hand_levels": {},
            "blinds": [
                {"slot": "Small", "key": "bl_small", "name": "Small Blind", "state": "Current", "target": 800.0, "reward": 3},
                {"slot": "Big", "key": "bl_big", "name": "Big Blind", "state": "Upcoming", "target": 1200.0, "reward": 4},
                {"slot": "Boss", "key": "bl_wall", "name": "The Wall", "state": "Upcoming", "target": 3200.0, "reward": 5}
            ],
            "current_blind": {"key": "bl_small", "name": "Small Blind", "target": 800.0, "scored": 0.0, "disabled": false, "hands_seen": [], "only_hand": null},
            "shop": null, "open_pack": [], "vouchers": [], "tags": [],
            "round_targets": {"ancient_suit": null, "castle_suit": null, "idol": null, "mail_rank": null},
            "used_jokers": [], "pool_flags": [], "banned_keys": [],
            "shop_rates": {"joker": 20.0, "tarot": 4.0, "planet": 4.0, "spectral": 0.0, "playing_card": 0.0, "slots": 2},
            "snapshot": {"path": "x", "live": false, "age_secs": null, "caveats": []}
        }"#,
    )
    .unwrap();
    for h in HandType::ALL {
        let l = score::Level::base(h);
        r.hand_levels.insert(h.name().into(), save::HandLevel { level: l.level, chips: l.chips, mult: l.mult, s_chips: l.s_chips, s_mult: l.s_mult, l_chips: l.l_chips, l_mult: l.l_mult, played: 0, played_this_round: 0, visible: l.visible });
    }
    r.jokers = jokers.iter().map(|k| card_of(&Joker::from_key(k, data).unwrap())).collect();
    r.hand = hand.to_vec();
    r.draw_pile = balatro_advisor::bench::standard_deck();
    r.draw_pile.retain(|c| !hand.iter().any(|h| (h.rank, h.suit) == (c.rank, c.suit)));
    r.blinds[0].target = target;
    r.current_blind.as_mut().unwrap().target = target;
    if fresh {
        r.screen = save::Screen::BlindSelect;
        r.blinds[0].state = "Select".into();
        r.current_blind = None;
    }
    r
}

/// Cards by rank, spades first, then hearts, clubs and diamonds for a rank listed again
fn cards(ranks: &[u8]) -> Vec<Card> {
    use balatro_advisor::model::{Rank, Suit};
    let suits = [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];
    ranks.iter().enumerate().map(|(i, &r)| Card::new(Rank(r), suits[ranks[..i].iter().filter(|x| **x == r).count()])).collect()
}

fn carried(r: &save::RunState, i: usize) -> Carried {
    Carried::set(r, &start_of(r, 42).unwrap().2, i, 7).unwrap()
}

/// `best_play_round` 0 as `blind_odds_best_play` plays it
fn best_play_on(r: &save::RunState) -> Result<bool, String> {
    let (run, _, start) = start_of(r, 42).unwrap();
    best_play_round(&run, &start, 0, 7)
}

// (every step below also passes `Carried::write`'s own check: the run read back is the board)

#[test]
fn a_discards_money_and_level_reach_the_run() {
    let mut r = run_with(&["j_mail", "j_faceless", "j_burnt"], &cards(&[13, 13, 13, 9, 7, 5, 3, 2]), 800.0, false);
    r.round_targets.mail_rank = Some(balatro_advisor::model::Rank(13));
    let mut c = carried(&r, 0);
    c.discard(&[0, 1, 2]);
    // Mail-In Rebate's $5 a King, Faceless Joker's $5 for three faces, on $10
    assert_eq!((c.r.dollars, c.r.discards_left, c.r.discards_used), (30.0, 2, 1));
    assert_eq!(c.r.hand_levels["Three of a Kind"].level, 2, "Burnt Joker levels the first discard's hand");
    assert_eq!((c.r.hand.len(), c.r.discard_pile.len(), c.r.draw_pile.len()), (8, 3, 41));
    // the second discard levels nothing
    c.discard(&[0]);
    assert_eq!(c.r.hand_levels.values().map(|h| h.level).sum::<i64>(), 13);
}

#[test]
fn a_card_trading_card_destroys_leaves_the_deck() {
    let mut hand = cards(&[13, 12, 9, 7, 6, 5, 3, 2]);
    hand[7].enhancement = Some(balatro_advisor::model::Enhancement::Steel);
    let mut c = carried(&run_with(&["j_trading"], &hand, 800.0, false), 0);
    assert_eq!((c.b.steel_tally, c.b.driver_tally), (1, 1));
    c.discard(&[7]);
    assert_eq!((c.r.dollars, c.r.full_deck().len(), c.r.discard_pile.len()), (13.0, 51, 0));
    assert_eq!((c.b.steel_tally, c.b.driver_tally, c.b.playing_cards), (0, 0, 51));
    // a later single discard is thrown, not destroyed
    c.discard(&[0]);
    assert_eq!((c.r.dollars, c.r.full_deck().len(), c.r.discard_pile.len()), (13.0, 51, 1));
}

#[test]
fn trading_card_beside_a_deck_count_reader_is_not_carried() {
    let hand = cards(&[13, 12, 9, 7, 6, 5, 3, 2]);
    for reader in TALLY_READERS {
        let r = run_with(&["j_trading", reader], &hand, 800.0, false);
        let err = Carried::set(&r, &start_of(&r, 42).unwrap().2, 0, 7).err().unwrap_or_else(|| panic!("{reader} carried"));
        assert!(err.starts_with("j_trading beside"), "{reader}: {err}");
        // and so Best play's round isn't played either
        assert!(best_play_on(&r).is_err(), "{reader}");
        // each alone is carried
        for alone in [&["j_trading"][..], &[reader][..]] {
            let r = run_with(alone, &hand, 800.0, false);
            assert!(Carried::set(&r, &start_of(&r, 42).unwrap().2, 0, 7).is_ok(), "{alone:?}");
        }
    }
}

#[test]
fn a_hand_short_since_its_last_draw_fills_after_its_next_move() {
    let r = run_with(&[], &cards(&[13, 13, 9, 7, 5, 3]), 800.0, false);
    let mut c = carried(&r, 0);
    assert_eq!((c.r.hand.len(), c.r.draw_pile.len()), (6, 46), "no draw is owed before the first move");
    c.play(&[0, 1]);
    assert_eq!((c.r.hand.len(), c.r.draw_pile.len(), c.r.hands_left), (8, 42, 3));
    // none dealt yet: the first draw fills it
    assert_eq!(carried(&run_with(&[], &[], 800.0, false), 0).r.hand.len(), 8);
}

#[test]
fn a_blinds_random_setup_and_deal_are_the_simulated_rounds() {
    // one hand of one card and no discard: the simulated player can only play it, so the points are
    // the jokers' Riff-raff made and the card dealt
    let mut r = run_with(&["j_riff_raff"], &[], 1e9, true);
    (r.hand_size, r.round_hands, r.round_discards) = (1, 1, 0);
    let (_, b, start) = start_of(&r, 42).unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let mut same = 0;
    for i in 0..100 {
        let mut c = match Carried::set(&r, &start, i, 7) {
            Ok(c) => c,
            // a joker made whose numbers move
            Err(e) if e.ends_with("its numbers move in the round") => continue,
            Err(e) => panic!("round {i}: {e}"),
        };
        assert_eq!(c.r.jokers.len(), 3, "Riff-raff makes two");
        seen.extend(c.r.jokers.iter().map(|j| j.key.clone()));
        // (a Juggler or a Drunkard made: the player has a choice)
        if c.hand.len() > 1 || c.b.discards_left > 0 {
            continue;
        }
        assert_eq!(c.play(&[0]), sim::round_results(&b, &start, i..i + 1, 7)[0].total, "round {i}: {:?}", c.r.jokers.iter().map(|j| &j.key).collect::<Vec<_>>());
        same += 1;
    }
    assert!(seen.len() > 20 && same > 30, "{} kinds of joker, {same} rounds compared", seen.len());
}

#[test]
fn jokers_are_played_in_the_order_named_and_stay_there() {
    // The Duo ×2 on a Pair; Blueprint copies its right neighbour, so at the row's right end nothing
    let r = run_with(&["j_duo", "j_blueprint"], &cards(&[13, 13, 9, 7, 5, 4, 3, 2]), 1e9, false);
    let (mut row, mut set) = (carried(&r, 0), carried(&r, 0));
    set.arrange(&[1, 0]);
    let (a, b) = (row.play(&[0, 1]), set.play(&[0, 1]));
    assert_eq!(b, 2.0 * a);
    assert_eq!(set.r.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_blueprint", "j_duo"]);
    // the round's last hand, won by the Pair only in that order: Best play names it and wins
    let mut last = run_with(&["j_duo", "j_blueprint"], &r.hand, a + 1.0, false);
    (last.hands_left, last.discards_left) = (1, 0);
    assert_eq!(best_play_on(&last), Ok(true));
}

#[test]
fn the_board_simulated_is_the_one_the_analysis_arranges() {
    // +4 Mult before ×2 scores more
    let (run, b, _) = start_of(&run_with(&["j_duo", "j_joker"], &[], 800.0, true), 42).unwrap();
    assert_eq!(b.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_joker", "j_duo"]);
    assert_eq!(run.jokers.iter().map(|j| j.key.as_str()).collect::<Vec<_>>(), ["j_joker", "j_duo"], "Best play's row too");
}

#[test]
fn best_play_plays_a_round_out() {
    let (won, mut lost) = (run_with(&["j_mail"], &[], 100.0, true), run_with(&["j_mail"], &[], 1e9, true));
    (lost.round_hands, lost.round_discards) = (2, 1);
    assert_eq!(best_play_on(&won), Ok(true));
    assert_eq!(best_play_on(&lost), Ok(false));
}

#[test]
fn a_joker_whose_numbers_move_is_refused_however_the_round_goes() {
    // a target the first hand reaches too: whether the numbers got to move doesn't decide
    for target in [1.0, 1e9] {
        for k in balatro_advisor::engine::CHANGE_IN_ROUND.iter().chain(&["j_hit_the_road"]) {
            assert_eq!(best_play_on(&run_with(&[k], &[], target, true)), Err(format!("{k}: its numbers move in the round")));
        }
    }
    let marble = run_with(&["j_hologram", "j_marble"], &[], 1.0, true);
    assert_eq!(best_play_on(&marble), Err("j_hologram: its numbers move as the blind is set".into()));
}
