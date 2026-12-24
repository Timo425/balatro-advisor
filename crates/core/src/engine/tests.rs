//! Engine tests. Expected scores are worked out by hand from the game rules
//! (state_events.lua `evaluate_play`, card.lua `calculate_joker`); each comment shows the arithmetic.

use super::*;
use crate::data::GameData;
use crate::model::{Card, Edition, Suit};

fn j(key: &str) -> Joker {
    Joker::from_key(key, GameData::bundled()).unwrap_or_else(|| panic!("unknown joker {key}"))
}

fn board(keys: &[&str]) -> Board {
    let mut b = Board::empty();
    b.jokers = keys.iter().map(|k| j(k)).collect();
    b
}

fn cards(s: &str) -> Vec<Card> {
    Card::parse_list(s).unwrap()
}

fn sc(b: &Board, played: &str, held: &str) -> f64 {
    score(b, &cards(played), &cards(held), &mut Unlucky, false).score
}

#[test]
fn no_jokers() {
    let b = Board::empty();
    assert_eq!(sc(&b, "AS", ""), 16.0); // (5 + 11) × 1
    assert_eq!(sc(&b, "KS KH", ""), 60.0); // (10 + 10 + 10) × 2
    assert_eq!(sc(&b, "KS KH 3D", ""), 60.0); // kicker doesn't score
    // Full House L1 40/4: (40 + 30 + 6) × 4
    assert_eq!(sc(&b, "KS KH KD 3C 3D", ""), 304.0);
}

#[test]
fn joker_order_matters_for_plus_then_times() {
    // +4 then ×3: (2 + 4) × 3 = 18 → 540; ×3 then +4: 2 × 3 + 4 = 10 → 300
    assert_eq!(sc(&board(&["j_joker", "j_cavendish"]), "KS KH", ""), 540.0);
    assert_eq!(sc(&board(&["j_cavendish", "j_joker"]), "KS KH", ""), 300.0);
}

#[test]
fn joker_editions() {
    let mut b = board(&["j_jolly"]);
    assert_eq!(sc(&b, "KS KH", ""), 300.0); // 30 × (2 + 8)
    b.jokers[0].edition = Some(Edition::Polychrome);
    assert_eq!(sc(&b, "KS KH", ""), 450.0); // 30 × (10 × 1.5): poly after the joker's own effect
    b.jokers[0].edition = Some(Edition::Holo);
    assert_eq!(sc(&b, "KS KH", ""), 600.0); // 30 × (2 + 10 + 8)
    b.jokers[0].edition = Some(Edition::Foil);
    assert_eq!(sc(&b, "KS KH", ""), 800.0); // 80 × 10
}

#[test]
fn card_enhancements_editions_seals() {
    let b = Board::empty();
    assert_eq!(sc(&b, "KS:glass KH", ""), 120.0); // 30 × (2 × 2)
    assert_eq!(sc(&b, "KS:mult KH:glass", ""), 360.0); // 30 × ((2 + 4) × 2)
    // as played, Glass first: 30 × (2 × 2 + 4); arranged, the Mult card goes first
    let (glass_first, mult_first) = (cards("KS:glass KH:mult"), cards("KS:mult KH:glass"));
    assert_eq!(score_as_played(&b, &glass_first, &[], &mut Unlucky, false).score, 240.0);
    let o = score(&b, &glass_first, &[], &mut Unlucky, false);
    assert_eq!((o.score, o.played_order), (360.0, Some(vec![1, 0])));
    assert_eq!(score(&b, &mult_first, &[], &mut Unlucky, false).played_order, None);
    assert_eq!(sc(&b, "KS:bonus KH", ""), 120.0); // 60 × 2
    assert_eq!(sc(&b, "KS:red KH", ""), 80.0); // (10 + 20 + 10) × 2
    assert_eq!(sc(&b, "KS:foil KH:holo", ""), 80.0 * 12.0); // (30 + 50) × (2 + 10)
    assert_eq!(sc(&b, "KS KH 5D:stone", ""), 160.0); // stone always scores +50
    assert_eq!(sc(&b, "KS:debuff KH", ""), 40.0); // still a pair, the debuffed K scores nothing
    let lucky = score(&b, &cards("KS:lucky KH"), &[], &mut Lucky, false).score;
    assert_eq!(lucky, 660.0); // 30 × (2 + 20)
}

#[test]
fn held_cards() {
    let b = Board::empty();
    assert_eq!(sc(&b, "KS KH", "5C:steel"), 90.0); // 30 × 3
    assert_eq!(sc(&board(&["j_mime"]), "KS KH", "5C:steel"), 135.0); // 30 × 2 × 1.5 × 1.5
    assert_eq!(sc(&board(&["j_mime"]), "KS KH", "5C"), 60.0); // nothing to retrigger
    assert_eq!(sc(&board(&["j_baron"]), "KS KH", "KD"), 90.0);
    assert_eq!(sc(&board(&["j_baron"]), "KS KH", "KD:debuff"), 60.0);
    assert_eq!(sc(&board(&["j_raised_fist"]), "KS KH", "7D 3C 9S"), 240.0); // +2×3 → 30 × 8
    assert_eq!(sc(&board(&["j_shoot_the_moon"]), "KS KH", "QD QC"), 30.0 * 28.0);
}

#[test]
fn cards_are_arranged_as_the_player_would() {
    // Shoot the Moon (+13 Mult a held Queen) and Baron (×1.5 a held King) score held cards
    // in hand order (state_events.lua `evaluate_play`, `G.hand.cards`): Queens first.
    // High Card A: 16 chips; Queens first (1 + 13 + 13) × 1.5 × 1.5 = 60.75 → 972;
    // Kings first 1 × 1.5 × 1.5 + 26 = 28.25 → 452
    let b = board(&["j_shoot_the_moon", "j_baron"]);
    let (play, kings_first, queens_first) = (cards("AS"), cards("KD KC QD QH"), cards("QD QH KD KC"));
    assert_eq!(score_as_played(&b, &play, &kings_first, &mut Unlucky, false).score, 452.0);
    assert_eq!(score_as_played(&b, &play, &queens_first, &mut Unlucky, false).score, 972.0);
    let o = score(&b, &play, &kings_first, &mut Unlucky, false);
    assert_eq!((o.score, o.held_order), (972.0, Some(vec![2, 3, 0, 1])));
    let o = score(&b, &play, &queens_first, &mut Unlucky, false);
    assert_eq!((o.score, o.held_order), (972.0, None));
    // A card's whole effect moves as one: a Red Seal Steel Queen with Shoot the Moon is
    // (m × 1.5 + 13) twice (its own ×1.5 first, then the joker's), m → 2.25m + 32.5, which
    // goes before a plain Steel card (×1.5 alone):
    // 2.25 + 32.5 = 34.75 → × 1.5 = 52.125 → 16 × 52.125 = 834 (the other way: 1.5 → 35.875 → 574)
    let b = board(&["j_shoot_the_moon"]);
    let held = cards("5C:steel QD:steel:red");
    assert_eq!(score_as_played(&b, &play, &held, &mut Unlucky, false).score, 574.0);
    let o = score(&b, &play, &held, &mut Unlucky, true);
    assert_eq!((o.score, o.held_order), (834.0, Some(vec![1, 0])));
    // the trace follows the order applied
    assert_eq!(o.trace.last().map(|s| s.mult), Some(52.125));
    // Photograph reads which face card comes first: the Mult card first takes its ×2 and the
    // Glass card's ×2 after it: (2 + 4) × 2 × 2 = 24 → 720 (as given, Glass first: 360)
    let b = board(&["j_photograph"]);
    let glass_first = cards("KS:glass KH:mult");
    assert_eq!(score_as_played(&b, &glass_first, &[], &mut Unlucky, false).score, 360.0);
    let o = score(&b, &glass_first, &[], &mut Unlucky, false);
    assert_eq!((o.score, o.played_order), (720.0, Some(vec![1, 0])));
    // Raised Fist goes on the last held card of the lowest rank, wherever it ends up: with
    // Baron, K K held, the +20 is always on the second King: 1 × 1.5 × 1.5 + 20 = 22.25 → 356
    // (counted on the King it was worked out on and moved first: 516, which no order gives)
    let b = board(&["j_baron", "j_raised_fist"]);
    let o = score(&b, &play, &cards("KD KC"), &mut Unlucky, false);
    assert_eq!((o.score, o.held_order), (356.0, None));
    // An order is judged on the whole hand: Hanging Chad retriggers the first card, so its
    // chips move with the order, and Jolly (+8) and Gros Michel (+15) come after the cards.
    // Glass Foil King first: 200 chips × (2 × 2 × 2 × 2 + 10 = 26 → + 23) = 9,800; the Holo
    // King first leads after the cards (100 × 64) but loses after the jokers (100 × 87 = 8,700)
    let b = board(&["j_hanging_chad", "j_jolly", "j_gros_michel"]);
    let given = cards("KS:glass:foil KH:holo");
    let o = score(&b, &given, &[], &mut Unlucky, false);
    assert_eq!((o.score, o.played_order), (9800.0, None));
}

#[test]
fn a_face_down_card_past_the_64th_closes_the_whole_mask() {
    // `down_mask` holds 64 bits: a face-down card past them must not read as face up, or the
    // arrangement would move it and propose an order checked on what it really is (gap 25)
    let mut hand = cards(&"2C ".repeat(70));
    assert_eq!(score::down_mask(hand.iter()), 0);
    hand[3].face_down = true;
    assert_eq!(score::down_mask(hand.iter()), 1 << 3);
    hand[66].face_down = true;
    assert_eq!(score::down_mask(hand.iter()), u64::MAX);
}

#[test]
fn a_face_down_card_keeps_its_place_when_the_cards_are_arranged() {
    // The player arranging can't see what a face-down card does (gap 25), so it stays where it
    // sits and the face-up cards are arranged round it by what they show, whatever it is.
    // Fails if the arrangement reads a face-down card's real enhancement.
    let b = Board::empty();
    let down = |s: &str| Card { face_down: true, ..cards(s)[0] };
    // Glass, a face-down King, a Mult card: the two face up swap round it, the same order
    // whether it's plain, Glass, a Mult card or a Lucky card (whose roll makes the real cards'
    // maps inexact: the order is then chosen on a pass where it does nothing, the same way)
    for mid in ["KD", "KD:glass", "KD:mult", "KD:lucky"] {
        let played = vec![cards("KS:glass")[0], down(mid), cards("KH:mult")[0]];
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, Some(vec![2, 1, 0]), "{mid}");
    }
    // face down first, then a Mult card: as it sits, a Glass card there too (face up it goes last)
    for first in ["KS", "KS:glass"] {
        let played = vec![down(first), cards("KH:mult")[0]];
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, None, "{first}");
    }
    assert_eq!(score(&b, &cards("KS:glass KH:mult"), &[], &mut Unlucky, false).played_order, Some(vec![1, 0]));
    // held: Baron's ×1.5 on a face-down King stays ahead of Shoot the Moon's Queen (face up,
    // the Queen goes first: `cards_are_arranged_as_the_player_would`)
    let b = board(&["j_shoot_the_moon", "j_baron"]);
    let held = vec![down("KD"), cards("QD")[0]];
    assert_eq!(score(&b, &cards("AS"), &held, &mut Unlucky, false).held_order, None);
    // where the maps aren't exact (Photograph reads the first face card), the order is checked
    // on a pass where the face-down card does nothing, never on what it really scores: the
    // same whether it's plain, Glass or Lucky
    let b = board(&["j_photograph"]);
    for mid in ["KD", "KD:glass", "KD:lucky"] {
        let played = vec![cards("KS:glass")[0], down(mid), cards("KH:mult")[0]];
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, Some(vec![2, 1, 0]), "{mid}");
    }
    let played = vec![down("KS:glass"), cards("KH:mult")[0]];
    assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, None);
    // nor by what other cards' effects would read of it: a face-down heart, a 2 or a Queen,
    // gets the same order (a Flush, all scoring; the face-up King, Photograph's, goes last
    // after the Mult 5; before gap 25 (h) a face-down 2 was sorted in among them)
    for mid in ["2H", "QH"] {
        let played = vec![cards("KH")[0], down(mid), cards("5H:mult")[0], cards("7H")[0], cards("9H")[0]];
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, Some(vec![2, 1, 3, 4, 0]), "{mid}");
    }
    // nor is whether to check found on the real cards: a face-down King first would take
    // Photograph there and leave nothing to arrange, a face-down 2 leave it to the Queen; either
    // way the Queen Photograph multiplies goes last, after the Mult 5
    for first in ["KH", "2H"] {
        let played = vec![down(first), cards("QH:mult")[0], cards("5H:mult")[0], cards("7H")[0], cards("9H")[0]];
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, Some(vec![0, 2, 3, 4, 1]), "{first}");
    }
    // held: Raised Fist doubles the lowest rank held, so a 3 held goes ahead of a Steel King's
    // ×1.5, whether a face-down card held may be lower than it or not
    let b = board(&["j_raised_fist"]);
    for first in ["2C", "QC"] {
        let held = vec![down(first), cards("KS:steel")[0], cards("3S")[0]];
        assert_eq!(score(&b, &cards("AS"), &held, &mut Unlucky, false).held_order, Some(vec![0, 2, 1]), "{first}");
    }
    // the order is chosen as if the face-down card did nothing, but the hand is then scored on
    // the real cards with the real rolls: a face-down Lucky card pays its $20, alone or with
    // face-up cards arranged round it
    for played in [vec![down("KD:lucky")], vec![cards("KS:glass")[0], down("KD:lucky"), cards("KH:mult")[0]]] {
        assert_eq!(score(&b, &played, &[], &mut Lucky, false).dollars, 20.0);
        assert_eq!(score(&b, &played, &[], &mut Unlucky, false).dollars, 0.0);
    }
    // and an order that scores less on what shows is kept out: Hanging Chad retriggers the
    // Glass King first; moving the Mult card ahead of it would hand the retriggers to the +4
    let b = board(&["j_hanging_chad"]);
    let played = vec![cards("KH:glass")[0], down("9H"), cards("QH:mult")[0], cards("5H")[0], cards("3H")[0]];
    assert_eq!(score(&b, &played, &[], &mut Unlucky, false).played_order, None);
}

#[test]
fn retriggers() {
    assert_eq!(sc(&board(&["j_hanging_chad"]), "KS KH", ""), 100.0); // KS ×3: (10 + 30 + 10) × 2
    assert_eq!(sc(&board(&["j_sock_and_buskin"]), "KS KH", ""), 100.0); // both faces ×2
    let mut b = board(&["j_dusk"]);
    b.hands_left = 1; // this is the last hand
    assert_eq!(sc(&b, "KS KH", ""), 100.0);
    b.hands_left = 2;
    assert_eq!(sc(&b, "KS KH", ""), 60.0);
    // Hiker adds +5 perma after the card's own chips, so the retrigger already has it
    assert_eq!(sc(&board(&["j_hiker"]), "KS:red KH", ""), 90.0); // (10 + 10 + 15 + 10) × 2
}

#[test]
fn blueprint_and_brainstorm() {
    assert_eq!(sc(&board(&["j_blueprint", "j_cavendish"]), "KS KH", ""), 540.0); // 2 × 3 × 3
    assert_eq!(sc(&board(&["j_cavendish", "j_brainstorm"]), "KS KH", ""), 540.0);
    // as they sit (the game's score): nothing to its right
    assert_eq!(score_as_played(&board(&["j_cavendish", "j_blueprint"]), &cards("KS KH"), &[], &mut Unlucky, false).score, 180.0);
    assert_eq!(sc(&board(&["j_blueprint", "j_blueprint", "j_joker"]), "KS KH", ""), 30.0 * 14.0);
}

#[test]
fn a_copy_joker_is_moved_beside_what_it_copies_for_the_hand() {
    // Blueprint at the right end copies nothing (180, above); a player moves it left of
    // Cavendish before playing: (10 + 10 + 10) × 2 × 3 × 3 = 540 (gap 37)
    let b = board(&["j_cavendish", "j_blueprint"]);
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order.clone()), (540.0, Some(vec![1, 0])));
    // the outcome is the row's: each joker's state at its own place
    assert_eq!(o.jokers.len(), 2);
    // what the hand scores if they stay as they sit
    assert_eq!(score_jokers_as_they_sit(&b, &cards("KS KH"), &[], &mut Unlucky).score, 180.0);
    // beside the joker that scores most for the hand: Cavendish's ×3, (2 + 4) × 3 × 3 = 54,
    // against Joker's +4, (2 + 4 + 4) × 3 = 30
    let b = board(&["j_joker", "j_cavendish", "j_blueprint"]);
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order), (30.0 * 54.0, Some(vec![0, 2, 1])));
    // Brainstorm copies the leftmost: the row's copy of Joker (2 + 4) × 3 + 4 = 22; Cavendish
    // moved to the front, 2 × 3 + 4 = 10, then its copy's ×3 = 30
    let b = board(&["j_joker", "j_cavendish", "j_brainstorm"]);
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order), (30.0 * 30.0, Some(vec![1, 0, 2])));
    // a row already best keeps it
    let o = score(&board(&["j_blueprint", "j_cavendish"]), &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order), (540.0, None));
    // without a copy the row stays, even where another order scores more: one order for the
    // round, the order search's (×3 before +4: 2 × 3 + 4 = 10)
    let o = score(&board(&["j_cavendish", "j_joker"]), &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order), (300.0, None));
}

#[test]
fn a_copy_of_a_joker_that_pays_by_chance_is_chosen_by_its_odds_too() {
    // A Hearts flush with Bloodstone (×1.5 per Heart scored, 1 in 2) and Joker (+4): on the
    // floor a copy of Joker adds most (4 + 4 + 4 = 12 against 4 + 4 = 8), but at half its odds a
    // copy of Bloodstone doubles every ×1.5 (ceiling 4 × 1.5^10 + 4 against 4 × 1.5^5 + 8), so
    // Blueprint goes left of Bloodstone, not of Joker
    let b = board(&["j_joker", "j_bloodstone", "j_blueprint"]);
    let o = score(&b, &cards("AH KH QH JH 9H"), &[], &mut Unlucky, false);
    assert_eq!(o.joker_order, Some(vec![0, 2, 1]));
}

#[test]
fn a_joker_moved_for_the_hand_keeps_its_own_state_at_its_place_in_the_row() {
    // Blueprint copies Cavendish for the hand ([Blueprint, Cavendish, Green Joker]); Green
    // Joker's +1 for the hand played lands on Green Joker, the row's second
    let mut b = board(&["j_cavendish", "j_green_joker", "j_blueprint"]);
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, false);
    assert_eq!(o.joker_order, Some(vec![2, 0, 1]));
    let before = b.jokers[1].mult;
    b.after_hand(&o);
    assert_eq!((b.jokers[1].key.as_str(), b.jokers[1].mult), ("j_green_joker", before + 1.0));
    assert_eq!(b.jokers[0].mult, j("j_cavendish").mult);
}

#[test]
fn rule_changers() {
    let b = Board::empty();
    assert_eq!(sc(&b, "2H 7H 9H JH 3S", ""), 15.0); // high card J
    // Flush L1 35/4 with Four Fingers: (35 + 2 + 7 + 9 + 10) × 4
    assert_eq!(sc(&board(&["j_four_fingers"]), "2H 7H 9H JH 3S", ""), 252.0);
    // Straight L1 30/4 with Shortcut: (30 + 30) × 4
    assert_eq!(sc(&board(&["j_shortcut"]), "2S 4H 6D 8C 10D", ""), 240.0);
    assert_eq!(sc(&board(&["j_smeared"]), "2H 7D 9H JD KH", ""), (35.0 + 38.0) * 4.0);
    assert_eq!(sc(&board(&["j_splash"]), "KS KH 3D", ""), 66.0); // kicker scores too
    // Pareidolia: every card is a face
    assert_eq!(sc(&board(&["j_pareidolia", "j_smiley"]), "5S 5H", ""), 20.0 * 12.0);
}

#[test]
fn per_card_jokers() {
    assert_eq!(sc(&board(&["j_photograph"]), "KS KH", ""), 120.0); // first face ×2
    assert_eq!(sc(&board(&["j_scholar"]), "AS AH", ""), 72.0 * 10.0); // (10 + 31 + 31) × (2 + 4 + 4)
    let mut b = board(&["j_idol"]);
    b.idol = Some((13, Suit::Spades));
    assert_eq!(sc(&b, "KS KH", ""), 120.0);
    let mut b = board(&["j_ancient"]);
    b.ancient_suit = Some(Suit::Hearts);
    assert_eq!(sc(&b, "KH KD", ""), 90.0);
    assert_eq!(sc(&board(&["j_greedy_joker"]), "KD KH", ""), 30.0 * 5.0);
    assert_eq!(sc(&board(&["j_even_steven", "j_odd_todd"]), "8S 8H", ""), 26.0 * 10.0);
}

#[test]
fn scaling_jokers_update_before_scoring() {
    let mut b = board(&["j_green_joker"]);
    b.jokers[0].mult = 3.0;
    assert_eq!(sc(&b, "KS KH", ""), 180.0); // +1 before scoring → 30 × (2 + 4)
    let mut b = board(&["j_ride_the_bus"]);
    b.jokers[0].mult = 5.0;
    assert_eq!(sc(&b, "KS KH", ""), 60.0); // a face resets it to 0
    assert_eq!(sc(&b, "5S 5H", ""), 20.0 * 8.0); // 5 + 1
    let b = board(&["j_square"]);
    assert_eq!(sc(&b, "KS KH 3D 4C", ""), (30.0 + 4.0) * 2.0);
}

#[test]
fn state_dependent_jokers() {
    assert_eq!(sc(&board(&["j_abstract", "j_credit_card", "j_egg"]), "KS KH", ""), 30.0 * 11.0);
    let mut b = board(&["j_blue_joker"]);
    b.deck_remaining = 40;
    assert_eq!(sc(&b, "KS KH", ""), 220.0);
    let mut b = board(&["j_card_sharp"]);
    assert_eq!(sc(&b, "KS KH", ""), 60.0);
    b.levels[HandType::Pair as usize].played_this_round = 1;
    assert_eq!(sc(&b, "KS KH", ""), 180.0);
    let mut b = board(&["j_supernova"]);
    b.levels[HandType::Pair as usize].played = 4;
    assert_eq!(sc(&b, "KS KH", ""), 210.0); // counts this hand: 2 + 5
    let mut b = board(&["j_loyalty_card"]);
    b.hands_played = 5; // the 6th hand since it was bought
    assert_eq!(sc(&b, "KS KH", ""), 240.0);
    b.hands_played = 4;
    assert_eq!(sc(&b, "KS KH", ""), 60.0);
    let mut b = board(&["j_throwback"]);
    b.skips = 4;
    assert_eq!(sc(&b, "KS KH", ""), 120.0);
    let mut b = board(&["j_mystic_summit"]);
    b.discards_left = 0;
    assert_eq!(sc(&b, "KS KH", ""), 30.0 * 17.0);
    // Stencil: 5 slots, 1 joker → ×5
    assert_eq!(sc(&board(&["j_stencil"]), "KS KH", ""), 300.0);
    // Swashbuckler: + Jolly's sell value ($1)
    assert_eq!(sc(&board(&["j_swashbuckler", "j_jolly"]), "KS KH", ""), 30.0 * 11.0);
    let mut b = board(&["j_bootstraps", "j_bull"]);
    b.dollars = 12.0;
    assert_eq!(sc(&b, "KS KH", ""), 54.0 * 6.0); // +2×2 mult, +2×12 chips
    // Duo counts a pair inside a full house
    assert_eq!(sc(&board(&["j_duo"]), "KS KH KD 3C 3D", ""), 608.0);
    // Baseball: ×1.5 for each Uncommon
    assert_eq!(sc(&board(&["j_four_fingers", "j_baseball", "j_mime"]), "KS KH", ""), 135.0);
}

#[test]
fn bosses_and_decks() {
    let mut b = Board::empty();
    b.blind.key = "bl_flint".into();
    assert_eq!(sc(&b, "KS KH", ""), 25.0); // base halved to 5 × 1
    b.blind.key = "bl_psychic".into();
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, false);
    assert!(o.debuffed_hand && o.score == 0.0);
    b.blind.disabled = true;
    assert_eq!(sc(&b, "KS KH", ""), 60.0);
    let mut b = Board::empty();
    b.plasma = true;
    assert_eq!(sc(&b, "KS KH", ""), 256.0); // (30 + 2) / 2 = 16 each
    let mut b = Board::empty();
    b.observatory = true;
    b.planets_held = vec![HandType::Pair];
    assert_eq!(sc(&b, "KS KH", ""), 90.0);
    let mut b = Board::empty();
    b.blind.key = "bl_arm".into();
    b.levels[HandType::Pair as usize] = Level::base(HandType::Pair).with_level(3);
    assert_eq!(sc(&b, "KS KH", ""), (25.0 + 20.0) * 3.0); // played at level 2
}

#[test]
fn trace_ends_at_the_score() {
    let b = board(&["j_joker", "j_cavendish"]);
    let o = score(&b, &cards("KS KH"), &[], &mut Unlucky, true);
    let last = o.trace.last().unwrap();
    assert_eq!(last.chips * last.mult, o.score);
    assert!(o.trace.iter().any(|s| s.source == "Cavendish"));
}

#[test]
fn jokers_grow_from_shop_events_by_their_game_data() {
    // card.lua: Red Card +extra (3) Mult per booster pack skipped, Flash Card +extra (2) per
    // reroll; the amounts come from data/game.json, nothing else grows from them
    for (key, ev, per) in [("j_red_card", RunEvent::SkipPack, 3.0), ("j_flash", RunEvent::Reroll, 2.0)] {
        let mut x = j(key);
        assert_eq!(x.mult_from(ev), per, "{key}");
        let other = RunEvent::ALL.into_iter().find(|&e| e != ev).unwrap();
        assert_eq!(x.mult_from(other), 0.0, "{key} on {other:?}");
        x.grow_from(ev, 2.0);
        assert_eq!(x.mult, 2.0 * per);
        x.debuff = true;
        assert_eq!(x.mult_from(ev), 0.0, "a debuffed {key} doesn't grow");
    }
    for key in ["j_joker", "j_blueprint", "j_constellation", "j_green_joker", "j_throwback"] {
        assert!(RunEvent::ALL.iter().all(|&e| j(key).mult_from(e) == 0.0), "{key}");
    }
}

#[test]
fn a_skipped_blind_is_counted_where_throwback_scores_from_it() {
    // G.GAME.skips +1 per skipped blind; Throwback ×(1 + 0.25 per skip)
    let mut b = board(&["j_throwback"]);
    assert!(b.changes_with(RunEvent::SkipBlind) && !board(&["j_joker"]).changes_with(RunEvent::SkipBlind));
    assert_eq!(sc(&b, "KS KH", ""), 60.0);
    b.after(RunEvent::SkipBlind, 2.0);
    assert_eq!(sc(&b, "KS KH", ""), 60.0 * 1.5);
    let mut r = board(&["j_red_card", "j_red_card"]);
    r.after(RunEvent::SkipPack, 1.0);
    assert!(r.jokers.iter().all(|x| x.mult == 3.0) && r.changes_with(RunEvent::SkipPack));
}

#[test]
fn the_hooks_discard_uses_no_discard_and_burnt_joker_skips_it() {
    // state_events.lua `G.FUNCS.discard_cards_from_highlighted` with `hook`: no discard used;
    // card.lua Burnt Joker checks `not context.hook`; the rest react as to any discard
    let mut b = board(&["j_burnt", "j_green_joker"]);
    b.jokers[1].mult = 5.0;
    b.discards_left = 3;
    let before = b.levels[HandType::Pair as usize].level;
    b.discard_by(&cards("KS KH"), true);
    assert_eq!((b.discards_used, b.discards_left), (0, 3));
    assert_eq!(b.levels[HandType::Pair as usize].level, before, "Burnt Joker levelled the Hook's discard");
    assert_eq!(b.jokers[1].mult, 4.0, "Green Joker loses Mult on the Hook's discard too");
    // the first discard of your own then still levels with Burnt Joker
    b.discard(&cards("QS QH"));
    assert_eq!((b.discards_used, b.discards_left), (1, 2));
    assert_eq!(b.levels[HandType::Pair as usize].level, before + 1);
}

#[test]
fn the_jokers_a_round_changes_for_good_are_the_listed_ones() {
    // Every joker alone, on hands and discards that reach each arm that changes a joker's own
    // numbers (`CHANGE_IN_ROUND`): four cards and Two Pair with 2s, a straight, faces, a Lucky
    // card (with every roll won), enhanced cards, a hand other than the most played (Obelisk),
    // discards of the round's Castle suit, a Jack (Hit the Road: back at the round's end), the
    // last of Yorick's discards, a Seltzer on its last use. A joker is changed when its numbers
    // as they'll stand after the round (`Joker::lasting`) moved, or it's gone.
    let data = GameData::bundled();
    let plays = ["2S 2H 5D 5C", "2S 3H 4D 5C 6S", "KS KH QD", "AS:lucky", "9S:glass 9H:mult 9D:bonus"];
    let discards = ["KS QS JS 2S 5H", "3D"];
    let mut changed: Vec<String> = vec![];
    for c in data.centers.iter().filter(|c| c.set == "Joker") {
        let Some(mut k) = Joker::from_key(&c.key, data) else { continue };
        k.yorick_discards = 1.0;
        if k.kind == Kind::Seltzer {
            k.extra.n = 1.0;
        }
        let mut b = Board::empty();
        b.jokers = vec![k];
        b.hands_left = 3;
        b.discards_left = 3;
        b.castle_suit = Some(Suit::Spades);
        b.levels[HandType::HighCard as usize].played = 10;
        let moved = |before: &Board, after: &Board| after.jokers.len() != before.jokers.len() || after.jokers[0].lasting() != before.jokers[0].lasting();
        let mut any = false;
        for p in plays {
            for lucky in [false, true] {
                let mut a = b.clone();
                let o = if lucky { score(&a, &cards(p), &[], &mut crate::engine::Lucky, false) } else { score(&a, &cards(p), &[], &mut Unlucky, false) };
                a.after_hand(&o);
                any |= moved(&b, &a);
            }
        }
        for d in discards {
            let mut a = b.clone();
            a.discard(&cards(d));
            any |= moved(&b, &a);
        }
        if any {
            changed.push(c.key.clone());
        }
    }
    changed.sort();
    let mut listed: Vec<String> = CHANGE_IN_ROUND.iter().map(|k| k.to_string()).collect();
    listed.sort();
    assert_eq!(changed, listed);
}

#[test]
fn the_hooks_discard_moves_yoricks_count_on_both_paths() {
    // The Hook takes 2 held cards before the hand: scored with its press-play step (`score`, as
    // an estimate does) and the board stepped on (`after_hand`), Yorick at 2 crosses its step and
    // starts a new turn, as on the simulated round's path (`discard_by` the cards, then
    // `score_pressed`); both leave it alike, ×Mult and count. Fails where `after_hand` carries
    // only the ×Mult (the count left at 2).
    let mut b = board(&["j_yorick"]);
    b.jokers[0].yorick_discards = 2.0;
    b.blind.key = "bl_hook".into();
    let (played, held) = (cards("AS"), cards("2C 3D"));
    let mut est = b.clone();
    let o = score(&est, &played, &held, &mut Unlucky, false);
    assert_eq!(o.hooked.len(), 2);
    est.after_hand(&o);
    let mut sim = b.clone();
    sim.discard_by(&held, true);
    let o = score_pressed(&sim, &played, &[], &mut Unlucky, false);
    sim.after_hand(&o);
    let y = |b: &Board| (b.jokers[0].x_mult, b.jokers[0].yorick_discards);
    assert_eq!(y(&est), y(&sim));
    assert_eq!(y(&est), (2.0, 23.0));
}

#[test]
fn a_counters_worth_spreads_a_turns_step_evenly() {
    // Every joker with a counter (`Joker::counter`), alone, played on by hands and by one-card
    // discards: its numbers (`Joker::lasting`) plus its counter's worth in them
    // (`Joker::counter_lasting` × the counter) move by the same amount every move of a kind, so
    // no move (the discard that crosses Yorick's step) gets a turn's whole change; over a whole
    // turn (the counter back where it started) that is what the turn added to its numbers, as
    // the engine's steps leave them; a counter that never comes back (Seltzer's hands, down to
    // used up) is worth nothing: there's no step it makes progress toward. Loyalty Card's turn
    // and Seltzer come out at nothing.
    let data = GameData::bundled();
    let mut checked: Vec<String> = vec![];
    for c in data.centers.iter().filter(|c| c.set == "Joker") {
        let Some(k) = Joker::from_key(&c.key, data) else { continue };
        let mut b = Board::empty();
        b.jokers = vec![k];
        b.hands_left = 100;
        b.discards_left = 100;
        b.hands_played = 7;
        if b.jokers[0].counter(b.hands_played).is_none() {
            continue;
        }
        checked.push(c.key.clone());
        let at = |b: &Board| -> Option<[f64; 3]> {
            let j = b.jokers.first()?;
            let (n, per, v) = (j.lasting(), j.counter_lasting(), j.counter(b.hands_played)?);
            Some(std::array::from_fn(|f| n[f] + per[f] * v))
        };
        let start = b.jokers[0].counter(b.hands_played).unwrap();
        let mut back = false;
        for by_hand in [true, false] {
            let mut a = b.clone();
            let mut steps: Vec<[f64; 3]> = vec![];
            let mut moved = false;
            for m in 1..=60 {
                let Some(before) = at(&a) else { break };
                if by_hand {
                    let o = score(&a, &cards("KS"), &[], &mut Unlucky, false);
                    a.after_hand(&o);
                } else {
                    a.discard(&cards("3D"));
                }
                let Some(after) = at(&a) else { break };
                steps.push(std::array::from_fn(|f| after[f] - before[f]));
                // a whole turn: the counter back at its start, after it moved
                let now = a.jokers[0].counter(a.hands_played).unwrap();
                moved |= now != start;
                if moved && now == start && !back {
                    back = true;
                    let turned: [f64; 3] = std::array::from_fn(|f| a.jokers[0].lasting()[f] - b.jokers[0].lasting()[f]);
                    for f in 0..3 {
                        assert!((steps[0][f] * m as f64 - turned[f]).abs() < 1e-9, "{}: {:?} a move, {turned:?} a turn of {m}", c.key, steps[0]);
                    }
                }
            }
            for s in &steps {
                for f in 0..3 {
                    assert!((s[f] - steps[0][f]).abs() < 1e-9, "{} ({}): {steps:?}", c.key, if by_hand { "hands" } else { "discards" });
                }
            }
        }
        if !back {
            assert_eq!(b.jokers[0].counter_lasting(), [0.0; 3], "{}: a counter that never turns", c.key);
        }
    }
    checked.sort();
    assert_eq!(checked, ["j_loyalty_card", "j_selzer", "j_yorick"]);
}

#[test]
fn every_joker_with_an_xmult_in_its_config_is_a_times_mult_joker() {
    // `TIMES_MULT` holds every joker whose game config carries an `Xmult` (itself or under
    // `extra`), the ones card.lua's own code gives a ×Mult besides (Acrobat, Canio, Madness, ...)
    let data = GameData::bundled();
    let missing: Vec<&str> = data
        .centers
        .iter()
        .filter(|c| c.set == "Joker")
        .filter(|c| c.config.get("Xmult").is_some() || c.config.get("extra").and_then(|e| e.get("Xmult")).is_some())
        .map(|c| c.key.as_str())
        .filter(|k| !crate::engine::TIMES_MULT.contains(k))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn every_counter_a_round_moves_is_a_jokers_counter() {
    // Every joker alone, on the hands and discards of the test above: what a hand or a discard
    // leaves on the joker for the next round (after the round-end reset, `Board::new_round`),
    // beyond its three numbers (`Joker::lasting`), is its counter (`Joker::counter`), moved as
    // `counter_after` says; and a joker whose score reads the hands played in the run (the
    // board's `hands_played`, which every hand moves) has one. Fails when the engine's steps
    // move something on a joker that `counter` doesn't name.
    let data = GameData::bundled();
    let plays = ["2S 2H 5D 5C", "2S 3H 4D 5C 6S", "KS KH QD", "AS:lucky", "9S:glass 9H:mult 9D:bonus"];
    let discards = ["KS QS JS 2S 5H", "3D"];
    let mut with: Vec<String> = vec![];
    for c in data.centers.iter().filter(|c| c.set == "Joker") {
        let Some(mut k) = Joker::from_key(&c.key, data) else { continue };
        k.yorick_discards = 2.0;
        if k.kind == Kind::Seltzer {
            k.extra.n = 3.0;
        }
        let mut b = Board::empty();
        b.jokers = vec![k];
        b.hands_left = 3;
        b.discards_left = 3;
        b.hands_played = 7;
        b.castle_suit = Some(Suit::Spades);
        b.levels[HandType::HighCard as usize].played = 10;
        let left = |before: &Board, after: &Board, hands: i64, cards: i64| {
            let j = &before.jokers[0];
            let Some(a) = after.jokers.first() else {
                // used up: no counter left (Seltzer's last hand)
                assert_eq!(j.counter_after(before.hands_played, hands, cards), None, "{}: used up", c.key);
                return;
            };
            assert_eq!(a.counter(after.hands_played), j.counter_after(before.hands_played, hands, cards), "{}: counter after {hands} hands, {cards} cards", c.key);
            // both with their numbers and counters alike (a counter set as one at none)
            let (mut a, mut j) = (a.clone(), j.clone());
            (a.mult, a.x_mult, a.extra.chips) = (j.mult, j.x_mult, j.extra.chips);
            a.set_counter(0, 0.0);
            j.set_counter(0, 0.0);
            let (mut x, mut y) = (before.clone(), after.clone());
            (x.jokers, y.jokers) = (vec![j], vec![a]);
            x.new_round("bl_small");
            y.new_round("bl_small");
            assert_eq!(y.jokers[0], x.jokers[0], "{}: a hand or a discard left more than its numbers and counter", c.key);
        };
        // hands one after another (past Loyalty Card's whole cycle and Seltzer's last), and
        // discards, your own and The Hook's
        for p in plays {
            let mut a = b.clone();
            for k in 1..=7 {
                if a.jokers.is_empty() {
                    break;
                }
                let o = score(&a, &cards(p), &[], &mut Unlucky, false);
                a.after_hand(&o);
                left(&b, &a, k, 0);
            }
        }
        for d in discards {
            for by_hook in [false, true] {
                let mut a = b.clone();
                for k in 1..=3 {
                    a.discard_by(&cards(d), by_hook);
                    left(&b, &a, 0, k * cards(d).len() as i64);
                }
            }
        }
        let reads_hands = (0..12).map(|h| sc(&Board { hands_played: h, ..b.clone() }, "KS KH", "")).collect::<Vec<f64>>().windows(2).any(|w| w[0] != w[1]);
        if b.jokers[0].counter(b.hands_played).is_some() {
            with.push(c.key.clone());
        }
        assert!(!reads_hands || b.jokers[0].counter(0).is_some(), "{} reads the hands played but has no counter", c.key);
    }
    with.sort();
    assert_eq!(with, ["j_loyalty_card", "j_selzer", "j_yorick"]);
    // Loyalty Card's ×4 on exactly the hands its counter is at the cycle's end (card.lua
    // `loyalty_remaining == every`), from any hands played and bought at any point
    let mut b = board(&["j_loyalty_card"]);
    b.jokers[0].hands_played_at_create = 3.0;
    for h in 0..15 {
        b.hands_played = h;
        let fires = sc(&b, "KS KH", "") == 240.0;
        assert_eq!(fires, b.jokers[0].counter(h) == Some(b.jokers[0].extra.every), "{h} hands played");
    }
}

#[test]
fn only_the_listed_jokers_answer_the_contexts_few_do() {
    // Unit tests ask every joker in every context (`Pass::asked`) and fail when one answers a
    // context its kind isn't listed for (`Answers`): every joker, alone and copied, on hands
    // that reach each context (faces, Kings and Queens held, 2-5s, Aces, the last hand for Dusk,
    // a held Steel card for Mime, an uncommon joker beside it for Baseball Card)
    let data = GameData::bundled();
    let uncommon = j("j_steel_joker");
    assert_eq!(uncommon.rarity, 2);
    let hands = [
        ("KS KH QD", "KC QC 2D 9S"),
        ("2S 3H 4D 5C 6S", "KD QH JS"),
        ("AS AH", "KS 3C 7D"),
        ("JS JH JD 10C 10S", "QS KH 2C"),
        ("9H", "KC KD QH 4S"),
        ("7S 7H", "8C:steel 9D"),
    ];
    let mut checked = 0;
    for c in data.centers.iter().filter(|c| c.set == "Joker") {
        let Some(k) = Joker::from_key(&c.key, data) else { continue };
        let boards = [vec![k.clone()], vec![j("j_blueprint"), k.clone()], vec![k.clone(), j("j_brainstorm")], vec![k.clone(), j("j_runner")], vec![k.clone(), uncommon.clone()]];
        for jokers in boards {
            for last in [true, false] {
                let mut b = Board::empty();
                b.jokers = jokers.clone();
                b.hands_left = if last { 1 } else { 3 };
                for (played, held) in hands {
                    score(&b, &cards(played), &cards(held), &mut Unlucky, false);
                    score(&b, &cards(played), &cards(held), &mut crate::engine::Lucky, false);
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 1000, "{checked}");
}


#[test]
fn under_the_hook_a_copy_joker_is_moved_too_its_order_chosen_without_the_discard() {
    // The Hook takes 2 of the 3 held cards before scoring; the copy's order is measured on the
    // hand without that discard (`jokers_arranged`'s `pick`), then scored with it averaged
    let mut b = board(&["j_cavendish", "j_blueprint"]);
    b.blind.key = "bl_hook".into();
    let (played, held) = (cards("KS KH"), cards("2C 3D 4H"));
    let o = score(&b, &played, &held, &mut Unlucky, false);
    assert_eq!((o.score, o.joker_order.clone()), (540.0, Some(vec![1, 0])));
    assert_eq!(score_jokers_as_they_sit(&b, &played, &held, &mut Unlucky).score, 180.0);
    assert_eq!(o.hooked.len(), 2);
}

#[test]
fn the_hook_discards_before_the_hand_scores_and_its_pick_is_a_roll() {
    // blind.lua `Blind:press_play`: 2 held cards discarded once the played ones left the hand,
    // before scoring. High Card A: 5 + 11 = 16 Chips, ×1.5 a Steel card held
    let mut b = Board::empty();
    b.blind.key = "bl_hook".into();
    let (played, held) = (cards("AS"), cards("KH:steel 2C 3D"));
    // an estimate averages the pairs it could take (gap 15): 2 of 3 lose the Steel card, so
    // (16 + 16 + 24) / 3; what it surely scores is the pair that costs most, and the cards it
    // names are that pair's; every roll for you keeps it
    let est = score(&b, &played, &held, &mut Unlucky, false);
    assert!((est.score - 56.0 / 3.0).abs() < 1e-9, "{}", est.score);
    assert_eq!((est.sure, est.hooked.len()), (16.0, 2));
    assert!(est.hooked.contains(&0));
    assert_eq!(score(&b, &played, &held, &mut Lucky, false).score, 24.0);
    // a random stream averages the pick too (only the other rolls are drawn)
    assert!((score(&b, &played, &held, &mut Rng::new(7), false).score - 56.0 / 3.0).abs() < 1e-9);
    // a pick given is scored as it is
    assert_eq!(score(&b, &played, &held, &mut Given(vec![1, 2]), false).score, 24.0);
    // as many as are held; none when it's disabled (Chicot, Luchador)
    let one = score(&b, &played, &cards("KH:steel"), &mut Unlucky, false);
    assert_eq!((one.score, one.sure), (16.0, 16.0));
    b.blind.disabled = true;
    assert_eq!(score(&b, &played, &held, &mut Unlucky, false).score, 24.0);
    // the round's own pick already ran: `score_pressed` scores what's left as it is
    b.blind.disabled = false;
    assert_eq!(score_pressed(&b, &played, &held, &mut Unlucky, false).score, 24.0);
}

#[test]
fn under_the_hook_the_held_order_told_is_one_for_every_pair() {
    // Kings (Baron, ×1.5 each) and Queens (Shoot the Moon, +13 each) held under The Hook: `score`
    // arranges what each pair leaves, and its order is the costliest pair's with that pair put
    // last, so another pair leaves a King before a Queen (blind.lua `Blind:press_play` discards,
    // then state_events.lua `evaluate_play` scores in the order held). Queens first scores every
    // pair as the engine does. Fails where the order told is one pair's
    let mut b = board(&["j_joker", "j_cavendish", "j_misprint", "j_baron", "j_shoot_the_moon"]);
    b.blind.key = "bl_hook".into();
    let (played, held) = (cards("AS AH"), cards("KS KH QS QH QC"));
    let as_told = |o: &Outcome, held: &[Card]| {
        let order = o.held_order.clone().unwrap_or((0..held.len()).collect());
        let at = |i: &usize| held[*i];
        let x = score_as_played(&b, &played, &order.iter().map(at).collect::<Vec<_>>(), &mut Unlucky, false);
        (x.score, x.sure)
    };
    let o = score(&b, &played, &held, &mut Unlucky, false);
    assert!(as_told(&o, &held).1 < o.sure, "the costliest pair's order: {:?} against {}", as_told(&o, &held), o.sure);
    let one = held_for_every_set(&b, &played, &held, o.clone());
    assert_eq!((one.score, one.sure, as_told(&one, &held)), (o.score, o.sure, (o.score, o.sure)));
    assert_eq!(one.held_order, Some(vec![2, 3, 4, 0, 1]));
    // held that way already: nothing to move
    let queens_first = cards("QS QH QC KS KH");
    let o = score(&b, &played, &queens_first, &mut Unlucky, false);
    assert_eq!(held_for_every_set(&b, &played, &queens_first, o).held_order, None);
    // without The Hook the engine's own order stands
    b.blind.disabled = true;
    let o = score(&b, &played, &held, &mut Unlucky, false);
    let same = held_for_every_set(&b, &played, &held, o.clone());
    assert_eq!((same.score, same.held_order), (o.score, o.held_order));
}

#[test]
fn the_hooks_pick_asks_no_roll_when_any_cards_would_do() {
    // plain cards held on a board that reads none of them: whichever go, the hand scores the
    // same, so no roll is asked (a floor that rolled nothing is the play's average)
    struct Never;
    impl Rolls for Never {
        fn chance(&mut self, _: f64) -> bool {
            panic!("asked")
        }
        fn range(&mut self, _: i64, _: i64) -> i64 {
            panic!("asked")
        }
        fn unit(&mut self) -> f64 {
            panic!("asked")
        }
        fn pick(&mut self, _: usize, _: usize) -> super::rng::Pick {
            panic!("asked")
        }
    }
    let mut b = board(&["j_joker"]);
    b.blind.key = "bl_hook".into();
    let o = score(&b, &cards("AS"), &cards("2C 3D 4H"), &mut Never, false);
    assert_eq!((o.score, o.hooked.clone()), (16.0 * 5.0, vec![0, 1]));
    // Green Joker loses a Mult to the discard before the hand adds one: (5 + 11) × (1 + 4 - 1 + 1),
    // where without the Hook it's × 6
    let mut b = board(&["j_green_joker"]);
    b.jokers[0].mult = 4.0;
    b.blind.key = "bl_hook".into();
    let o = score(&b, &cards("AS"), &cards("2C 3D"), &mut Never, false);
    assert_eq!(o.score, 16.0 * 5.0);
    assert!(o.held_used, "fewer cards held is another discard");
    // a Ramen eaten by the discard is gone after the hand, and every other joker keeps its own
    // state by its place (two Ramens, the first eaten: the second loses ×0.02, 2 cards)
    let mut b = board(&["j_joker", "j_ramen", "j_ramen"]);
    b.jokers[1].x_mult = 1.005;
    b.jokers[2].x_mult = 1.5;
    b.blind.key = "bl_hook".into();
    let o = score(&b, &cards("AS"), &cards("2C 3D"), &mut Unlucky, false);
    // (5 + 11) × (1 + 4) × 1.48, the Joker first
    assert_eq!(o.score, (16.0 * 5.0 * 1.48f64).floor());
    let mut after = b.clone();
    let _ = after.after_hand(&o);
    let left: Vec<(&str, f64)> = after.jokers.iter().map(|j| (j.key.as_str(), j.x_mult)).collect();
    assert_eq!(left.len(), 2);
    assert_eq!(left[1].0, "j_ramen");
    assert!((left[1].1 - 1.48).abs() < 1e-9, "{left:?}");
}

#[test]
fn a_charged_invisible_jokers_sale_frees_no_slot() {
    // card.lua `Card:calculate_joker`, `selling_self`: charged (`invis_rounds >= extra`, 2), it
    // copies another joker before it leaves, the row counted with it in: full or not, the copy
    // takes the slot its sale would free
    let mut b = board(&["j_invisible", "j_joker"]);
    b.joker_slots = 2;
    assert!(b.sale_frees_slot(0) && b.sale_frees_slot(1));
    b.jokers[0].invis_rounds = 2.0;
    assert!(!b.sale_frees_slot(0) && b.sale_frees_slot(1));
    b.joker_slots = 5;
    assert!(!b.sale_frees_slot(0));
    // debuffed it does nothing when sold; alone it has nothing to copy
    b.jokers[0].debuff = true;
    assert!(b.sale_frees_slot(0));
    let mut alone = board(&["j_invisible"]);
    alone.jokers[0].invis_rounds = 2.0;
    assert!(alone.sale_frees_slot(0));
    // a Negative's slot goes with it (card.lua `Card:remove_from_deck`)
    b.jokers[1].edition = Some(Edition::Negative);
    assert!(!b.sale_frees_slot(1));
    // a Negative charged Invisible: its slot goes and the copy takes another
    b.jokers[0].debuff = false;
    b.jokers[0].edition = Some(Edition::Negative);
    assert_eq!(b.slots_freed_by_sale(0), -1);
    assert!(b.sale_acts(0));
    // over the limit it makes no copy, and its sale does nothing of its own
    b.joker_slots = 1;
    assert!(!b.sale_copies(0) && !b.sale_acts(0));
}

#[test]
fn a_charged_invisible_jokers_sale_leaves_its_copy_in_the_row() {
    // card.lua `Card:calculate_joker`, `selling_self`: a copy of one of the others, each as
    // likely, put at the right end (`G.jokers:emplace`); common_events.lua `copy_card`: a Negative
    // without its edition, an Invisible Joker's rounds from none
    let mut b = board(&["j_invisible", "j_joker", "j_greedy_joker"]);
    b.joker_slots = 3;
    b.jokers[2].edition = Some(Edition::Negative);
    b.jokers[2].sell_value = 5.0;
    let keys = |b: &Board| b.jokers.iter().map(|j| j.key.clone()).collect::<Vec<_>>();
    // not charged, its sale is any joker's
    assert_eq!((b.sale_copies_after(0), b.sale_copies_after(1)), (Some(2), None));
    let plain = b.sale_rows(0);
    assert_eq!((plain.len(), keys(&plain[0]), plain[0].joker_slots), (1, vec!["j_joker".to_string(), "j_greedy_joker".into()], 3));
    b.jokers[0].invis_rounds = 2.0;
    assert_eq!(b.sale_copies_after(0), Some(0));
    let rows = b.sale_rows(0);
    assert_eq!(rows.iter().map(|r| r.jokers[2].key.as_str()).collect::<Vec<_>>(), ["j_joker", "j_greedy_joker"]);
    let copy = &rows[1].jokers[2];
    assert_eq!((copy.edition, copy.sell_value, rows[1].jokers[1].edition, rows[1].joker_slots), (None, 1.0, Some(Edition::Negative), 3));
    // a Negative sold takes its slot with it
    assert_eq!(b.sale_rows(2)[0].joker_slots, 2);
    // another Invisible Joker's copy starts its rounds again
    let mut two = board(&["j_invisible", "j_invisible"]);
    two.joker_slots = 2;
    two.jokers.iter_mut().for_each(|j| j.invis_rounds = 2.0);
    assert_eq!(two.sale_rows(0)[0].jokers.iter().map(|j| j.invis_rounds).collect::<Vec<_>>(), [2.0, 0.0]);
}

#[test]
fn a_negative_joker_sold_takes_its_slot_with_it() {
    // card.lua `Card:remove_from_deck`: the joker limit −1, so Joker Stencil sees no empty slot
    let mut b = board(&["j_stencil", "j_joker", "j_joker"]);
    b.joker_slots = 3;
    b.jokers[1].edition = Some(Edition::Negative);
    b.jokers[1].sell_value = 4.0;
    let money = b.dollars;
    assert_eq!(b.sell_joker(1, None), 4.0);
    assert_eq!((b.joker_slots, b.jokers.len(), b.dollars - money), (2, 2, 4.0));
    b.sell_joker(1, None);
    assert_eq!((b.joker_slots, b.jokers.len()), (2, 1));
}
