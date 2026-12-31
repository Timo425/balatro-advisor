//! Building a scoring `Board` from a parsed save.

use super::hand::HandType;
use super::joker::Joker;
use super::score::{BlindRules, Board, Level};
use crate::data::GameData;
use crate::model::{Card, Enhancement, Rank, Suit};
use crate::save::RunState;

impl Board {
    pub fn from_run(s: &RunState, data: &GameData) -> Board {
        let mut levels = HandType::ALL.map(Level::base);
        for (name, h) in &s.hand_levels {
            if let Some(t) = HandType::from_name(name) {
                levels[t as usize] = Level {
                    level: h.level,
                    chips: h.chips,
                    mult: h.mult,
                    s_chips: h.s_chips,
                    s_mult: h.s_mult,
                    l_chips: h.l_chips,
                    l_mult: h.l_mult,
                    played: h.played,
                    played_this_round: h.played_this_round,
                    visible: h.visible,
                };
            }
        }
        let full = s.full_deck();
        let blind = s.current_blind.as_ref().map_or_else(BlindRules::default, |b| BlindRules {
            key: b.key.clone(),
            disabled: b.disabled,
            eye_seen: b.hands_seen.iter().filter_map(|h| HandType::from_name(h)).fold(0, |m, h| m | h.bit()),
            mouth_only: b.only_hand.as_deref().and_then(HandType::from_name),
            // a save is written once the draw after a play is done (`Blind:drawn_to_hand`)
            prepped: false,
        });
        let mut b = Board {
            // each told apart from its copies by its place (`Joker::id`)
            jokers: s.jokers.iter().enumerate().map(|(i, j)| Joker { id: i as u32 + 1, ..Joker::from_save(j, data) }).collect(),
            joker_slots: s.joker_slots,
            levels,
            planets_held: s
                .consumables
                .iter()
                .filter(|c| c.set == "Planet")
                .filter_map(|c| {
                    let hand = data.center(&c.key)?.config.get("hand_type")?.as_str()?.to_string();
                    HandType::from_name(&hand)
                })
                .collect(),
            observatory: s.vouchers.iter().any(|v| v == "v_observatory"),
            hands_left: s.hands_left,
            discards_left: s.discards_left,
            discards_used: s.discards_used,
            dollars: s.dollars,
            skips: s.skips,
            hands_played: s.hands_played,
            tarots_used: s.tarots_used,
            starting_deck_size: s.starting_deck_size,
            playing_cards: 0,
            deck_remaining: s.draw_pile.len() as i64,
            steel_tally: 0,
            stone_tally: 0,
            driver_tally: 0,
            nine_tally: 0,
            planets_used: s.planets_used,
            probability: s.probability_normal,
            idol: s.round_targets.idol.map(|(r, suit): (Rank, Suit)| (r.0, suit)),
            ancient_suit: s.round_targets.ancient_suit,
            most_played: HandType::from_name(&s.most_played_hand),
            blind,
            plasma: s.deck == "Plasma Deck",
            mail_rank: s.round_targets.mail_rank.map(|r| r.0),
            castle_suit: s.round_targets.castle_suit,
            planet_slots: (s.consumable_slots - s.consumables.len() as i64).max(0),
            goals: None,
            lock_deals: None,
            played_ante: Vec::new(),
            ante_over: false,
            round_resets: (0, 0, 0),
            added_cards: Vec::new(),
            pool_flags: s.pool_flags.clone(),
        };
        b.count_deck(&full);
        b
    }

    /// The counts the jokers that read the full deck see, from deck `d` (`#G.playing_cards`,
    /// card.lua `Card:update`'s tallies: Steel and Stone cards, enhanced cards, 9s that aren't
    /// Stone): set again whenever the deck changes
    pub fn count_deck(&mut self, d: &[Card]) {
        let tally = |f: &dyn Fn(&Card) -> bool| d.iter().filter(|c| f(c)).count() as i64;
        self.steel_tally = tally(&|c| c.enhancement == Some(Enhancement::Steel));
        self.stone_tally = tally(&|c| c.enhancement == Some(Enhancement::Stone));
        self.driver_tally = tally(&|c| c.enhancement.is_some());
        self.nine_tally = tally(&|c| c.rank.0 == 9 && c.enhancement != Some(Enhancement::Stone));
        self.playing_cards = d.len() as i64;
    }
}

impl RunState {
    /// The blind being played, from the moment it's set (its first cards dealt or not) until
    /// it's won: the screen is in a blind and the save has one. The one test of "a round in
    /// progress" for the advice, whatif and calibration.
    pub fn blind_in_play(&self) -> Option<&crate::save::CurrentBlind> {
        self.current_blind.as_ref().filter(|_| self.screen.in_blind())
    }

    /// The places in your hand of the cards Cerulean Bell keeps selected (`RunState::forced_selection`):
    /// every play, discard and use on cards takes them too, whatever else is picked (blind.lua
    /// `Blind:drawn_to_hand`, cardarea.lua `CardArea:remove_from_highlighted`), until the boss is
    /// disabled. One card. A copy takes its mark (common_events.lua `copy_card`), and the save
    /// doesn't say which marked cards are selected: Death's copy was, so of two marked both are
    /// kept; Cryptid's two weren't and come after the card itself, which the game keeps (with
    /// nothing selected it selects the first marked, `CardArea:update`), so of three or more only
    /// the first is. Not so after Death on the kept card and the run loaded again (its copy free),
    /// after The Hanged Man on the card itself (Cryptid's copies left, one of them kept), or with
    /// both used, Cryptid then Death (its copy kept too): gap 15
    pub fn forced_cards(&self) -> Vec<usize> {
        if self.blind_in_play().is_none_or(|b| b.disabled) {
            return vec![];
        }
        let marked: Vec<usize> = self.forced_selection.iter().copied().filter(|&i| i < self.hand.len()).collect();
        if marked.len() > 2 { marked[..1].to_vec() } else { marked }
    }

    /// Whether your jokers can be arranged now: not in a blind Amber Acorn turned them face down
    /// and shuffled (blind.lua `Blind:set_blind`), where you can't tell which is which
    pub fn jokers_seen(&self) -> bool {
        !self.blind_in_play().is_some_and(|c| c.key == "bl_final_acorn" && !c.disabled)
    }

    /// Every playing card the run owns (draw pile, hand, discard).
    pub fn full_deck(&self) -> Vec<Card> {
        self.draw_pile.iter().chain(&self.hand).chain(&self.discard_pile).copied().collect()
    }

    /// The hand size the round in play is played with (`hand_size` is a fresh round's): what
    /// every simulation of the round in progress starts from
    pub fn round_hand_size(&self) -> i64 {
        self.hand_size + self.round_hand_size_delta
    }

    /// The hand size the round in play started from before its blind was set: `round_hand_size`
    /// without The Manacle's −1 (`round_hand_size_delta`), which the blind sets again as the
    /// round is played from its start (`Board::at_blind_set`); a Juggle Tag's +3 stays
    pub fn round_start_hand_size(&self) -> i64 {
        self.round_hand_size() + self.current_blind.as_ref().is_some_and(|b| b.key == "bl_manacle" && !b.disabled) as i64
    }

    /// The Juggle Tags the next round played starts with (tag.lua `round_start_bonus`, used as
    /// a round's first cards are drawn: none while one is in play)
    pub fn round_start_tags(&self) -> i64 {
        if self.blind_in_play().is_some() { 0 } else { self.tags.iter().filter(|t| *t == "tag_juggle").count() as i64 }
    }

    /// The hand size, hands and discards a fresh round is played with: `hand_size`,
    /// `round_hands` and `round_discards` as `blind` is set (`BlindRules::default()`: a round
    /// with no boss rule) and then the jokers you own in your slots (`Board::at_blind_set`: The
    /// Needle's, Burglar's; a random pick drawn from seed 0)
    pub fn round_at_blind_set(&self, blind: BlindRules) -> (i64, i64, i64) {
        let jokers = self.jokers.iter().map(|j| Joker { debuff: j.debuff, ..Joker::from_ability(&j.key, &j.ability, 0) }).collect();
        let b = Board { jokers, joker_slots: self.joker_slots, ..Board::empty() };
        let start = crate::sim::RoundStart { hand_size: self.hand_size, hands: self.round_hands, discards: self.round_discards, fresh: true, blind: blind.key, disabled: blind.disabled, ..Default::default() };
        let (_, s) = b.at_blind_set(&start);
        (s.hand_size, s.hands, s.discards)
    }
}
