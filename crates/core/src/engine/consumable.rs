//! What a consumable does to the cards you pick (card.lua `Card:use_consumeable`), read from its
//! game data (`config`), and the jokers that do the same to a card each round (DNA). An effect
//! with a random result on the chosen cards (Aura's edition) is listed as its outcomes, each
//! with its chance (`card_outcomes`). Random effects on cards nobody picks (Familiar's new
//! cards, Sigil's suit, Immolate's destroyed cards) aren't here.

use crate::model::{Card, Edition, Enhancement, Rank, Seal, Suit};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CardEffect {
    /// `mod_conv` = an enhancement key (The Magician, The Chariot, …)
    Enhance(Enhancement),
    /// `extra` = a seal name (Talisman, Deja Vu, Trance, Medium)
    Seal(Seal),
    /// `suit_conv` (The Star, The Moon, The Sun, The World)
    Suit(Suit),
    /// `mod_conv = "up_rank"` (Strength): +1 rank, Ace wraps to 2
    UpRank,
    /// `mod_conv = "card"` (Death): the left card becomes a copy of the right one
    CopyLeftToRight,
    /// `remove_card` with chosen cards (The Hanged Man)
    Destroy,
    /// Cryptid: `extra` copies of the card
    Copies(usize),
    /// An edition on the card (one of Aura's outcomes)
    Edition(Edition),
    /// The card's rank set, its suit kept (one of Ouija's outcomes: every card in hand becomes
    /// one random rank, card.lua `Card:use_consumeable`, `set_base`)
    Rank(Rank),
}

/// What a consumable pays in money when it's used (card.lua `Card:use_consumeable`), its cap
/// its `config.extra`
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MoneyEffect {
    /// The money you hold, at most the cap (The Hermit: `ease_dollars(max(0, min(dollars, extra)))`)
    Doubles(f64),
    /// Your jokers' sell values added up, at most the cap (Temperance: `ability.money`, each
    /// joker's `sell_cost` summed in `Card:update`)
    SellValues(f64),
}

/// A consumable's money effect, if it has one
pub fn money_effect(key: &str, config: &serde_json::Value) -> Option<MoneyEffect> {
    let cap = config.get("extra").and_then(|v| v.as_f64())?;
    match key {
        "c_hermit" => Some(MoneyEffect::Doubles(cap)),
        "c_temperance" => Some(MoneyEffect::SellValues(cap)),
        _ => None,
    }
}

/// What a consumable does to your joker row when used (card.lua `Card:use_consumeable`)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RowEffect {
    /// Creates a joker in a free slot (`Card:can_use_consumeable` needs one), of this rarity
    /// (1-4), or of any by the shop's odds (`create_card('Joker', ...)`): Judgement any, Wraith a
    /// Rare (its `0.99` rarity roll), The Soul a Legendary
    Creates(Option<u8>),
    /// Keeps one of your jokers at random (`pseudorandom_element`) and destroys every other one
    /// that isn't Eternal; `copies`: the one kept is picked among all of them and a copy of it is
    /// added beside it, a Negative's without its edition (Ankh); else it's picked among those
    /// without an edition and gets Polychrome (Hex)
    KeepsOne { copies: bool },
}

/// The consumable whose effect `key`'s stands for: The Fool's is the copy it makes of the last
/// tarot or planet used (`last`, `G.GAME.last_tarot_planet`: card.lua `Card:use_consumeable`),
/// valued as that card used; every other one its own
pub fn as_used<'a>(key: &'a str, last: Option<&'a str>) -> &'a str {
    if key == "c_fool" { last.unwrap_or(key) } else { key }
}

/// A consumable's effect on your joker row, if it has one
pub fn row_effect(key: &str) -> Option<RowEffect> {
    match key {
        "c_judgement" => Some(RowEffect::Creates(None)),
        "c_wraith" => Some(RowEffect::Creates(Some(3))),
        "c_soul" => Some(RowEffect::Creates(Some(4))),
        "c_ankh" => Some(RowEffect::KeepsOne { copies: true }),
        "c_hex" => Some(RowEffect::KeepsOne { copies: false }),
        _ => None,
    }
}

/// Whether `key` (as used: `as_used`) puts a new joker on your row, so it needs a free slot
/// first (card.lua `Card:can_use_consumeable`) and, on a full row, a joker of yours sold. Not
/// Ankh or Hex, which destroy jokers and pay nothing for them (`Card:use_consumeable`)
pub fn creates_joker(key: &str, last: Option<&str>) -> bool {
    matches!(row_effect(as_used(key, last)), Some(RowEffect::Creates(_)))
}

/// The edition `poll_edition(key, nil, no_negative, guaranteed)` gives (common_events.lua: the
/// poll's thresholds 1 − 0.006·25 for Polychrome and 1 − 0.02·25 for Holo, Foil below): Aura's
/// edition, and The Wheel of Fortune's on a joker. Chances sum to 1.
pub const GUARANTEED_EDITION: [(f64, Edition); 3] = [(0.15, Edition::Polychrome), (0.35, Edition::Holo), (0.5, Edition::Foil)];

/// An effect's outcomes, each with its chance
pub type Outcomes = Vec<(f64, CardEffect)>;

/// A consumable's effect on chosen cards as its outcomes, each with its chance (one, certain,
/// for every effect `card_effect` reads; Aura's edition: `GUARANTEED_EDITION` on one card, a
/// game fact: its `config` is empty, card.lua `Card:use_consumeable`), and how many cards it
/// takes (at least, at most).
pub fn card_outcomes(key: &str, config: &serde_json::Value) -> Option<(Outcomes, usize, usize)> {
    if key == "c_aura" {
        return Some((GUARANTEED_EDITION.iter().map(|&(w, e)| (w, CardEffect::Edition(e))).collect(), 1, 1));
    }
    let (e, min, max) = card_effect(key, config)?;
    Some((vec![(1.0, e)], min, max))
}

/// A spectral's effect on every card in your hand (card.lua `Card:use_consumeable`) as its
/// outcomes, each with its chance, and the hand size it changes for the rest of the run: Sigil
/// turns them all into one random suit (ranks kept), Ouija into one random rank (suits kept) and
/// takes 1 hand size (`G.hand:change_size(-1)`). Either is usable with more than one card in
/// hand (`Card:can_use_consumeable`).
pub fn hand_outcomes(key: &str) -> Option<(Outcomes, i64)> {
    match key {
        "c_sigil" => Some((Suit::ALL.iter().map(|&s| (0.25, CardEffect::Suit(s))).collect(), 0)),
        "c_ouija" => Some(((2..=14).map(|r| (1.0 / 13.0, CardEffect::Rank(Rank(r)))).collect(), -1)),
        _ => None,
    }
}

/// Whether a consumable is used only with a hand dealt (card.lua `Card:can_use_consumeable`: a
/// blind, or an Arcana or Spectral pack open): one that goes on cards you pick there, or on your
/// whole hand. Every other one can be used in the shop too, or with any pack open.
pub fn needs_hand(key: &str, config: &serde_json::Value) -> bool {
    config.get("max_highlighted").is_some() || matches!(key, "c_aura" | "c_familiar" | "c_grim" | "c_incantation" | "c_immolate" | "c_sigil" | "c_ouija")
}

/// A joker's effect on a card you pick each round, as a consumable's (`card_effect`), and how
/// many cards: DNA (card.lua `Card:calculate_joker`, `context.before`): when the first hand of
/// the round is a single card, a copy of it is added to your deck and hand (`copy_card`, so its
/// enhancement, seal and edition too).
pub fn round_card_effect(key: &str) -> Option<(CardEffect, usize, usize)> {
    (key == "j_dna").then_some((CardEffect::Copies(1), 1, 1))
}

/// Whether the effect can go on `card` (card.lua `Card:can_use_consumeable`: Aura only on a
/// card without an edition)
pub fn can_target(effect: CardEffect, card: &Card) -> bool {
    !matches!(effect, CardEffect::Edition(_)) || card.edition.is_none()
}

/// Whether you can tell what the effect makes of `card`: not another enhancement, a rank or a
/// suit on a Stone card, whose own rank and suit you can't see (`Card::front_hidden`): the
/// enhancement would turn up a card you don't know (one that's Stone again wouldn't), the others
/// change a front that stays hidden. `apply` leaves such a Stone the card it is.
pub fn outcome_shown(effect: CardEffect, card: &Card) -> bool {
    !card.is_stone() || !matches!(effect, CardEffect::Enhance(e) if e != Enhancement::Stone) && !matches!(effect, CardEffect::Suit(_) | CardEffect::UpRank | CardEffect::Rank(_))
}

/// What a set of outcomes does, for a note ("Steel", "Polychrome 15% / Holo 35% / Foil 50%")
pub fn outcomes_label(outcomes: &[(f64, CardEffect)]) -> String {
    match outcomes {
        [(_, e)] => e.label(),
        _ => outcomes.iter().map(|(w, e)| format!("{} {:.0}%", e.label(), w * 100.0)).collect::<Vec<_>>().join(" / "),
    }
}

/// A consumable's effect on chosen cards, and how many cards it takes (at least, at most).
pub fn card_effect(key: &str, config: &serde_json::Value) -> Option<(CardEffect, usize, usize)> {
    let max = config.get("max_highlighted").and_then(|v| v.as_u64())? as usize;
    let min = config.get("min_highlighted").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
    let effect = if let Some(m) = config.get("mod_conv").and_then(|v| v.as_str()) {
        match m {
            "up_rank" => CardEffect::UpRank,
            "card" => CardEffect::CopyLeftToRight,
            _ => CardEffect::Enhance(Enhancement::from_key(m)?),
        }
    } else if let Some(s) = config.get("suit_conv").and_then(|v| v.as_str()) {
        CardEffect::Suit(Suit::from_name(s)?)
    } else if config.get("remove_card").and_then(|v| v.as_bool()).unwrap_or(false) {
        CardEffect::Destroy
    } else if let Some(s) = config.get("extra").and_then(|v| v.as_str()) {
        CardEffect::Seal(Seal::from_name(s)?)
    } else if key == "c_cryptid" {
        CardEffect::Copies(config.get("extra").and_then(|v| v.as_u64()).unwrap_or(2) as usize)
    } else {
        return None;
    };
    Some((effect, min.max(1), max.max(1)))
}

impl CardEffect {
    pub fn label(self) -> String {
        match self {
            CardEffect::Enhance(e) => format!("{e:?}"),
            CardEffect::Seal(x) => format!("{x:?} Seal"),
            CardEffect::Suit(x) => format!("→ {}", x.name()),
            CardEffect::UpRank => "+1 rank".into(),
            CardEffect::CopyLeftToRight => "the first becomes a copy of the second".into(),
            CardEffect::Destroy => "destroys".into(),
            CardEffect::Copies(k) => format!("{k} copies"),
            CardEffect::Edition(e) => format!("{e:?}"),
            CardEffect::Rank(r) => format!("→ {}", r.short()),
        }
    }
}

/// Whether the simulation plays out what the effect changes. A Purple Seal's tarot when
/// discarded isn't simulated, so it can't be valued.
pub fn modelled(effect: CardEffect) -> bool {
    effect != CardEffect::Seal(Seal::Purple)
}

/// `deck` with the effect used on the cards at `targets` (in the order you'd pick them; for
/// Death the left one first). Copies are added at the end; destroyed cards are removed. A Stone
/// card it would change into one you can't tell (`outcome_shown`) stays as it is: exact for a new
/// rank or suit (still a Stone, nothing to see), not modelled for a new enhancement.
pub fn apply(effect: CardEffect, deck: &[Card], targets: &[usize]) -> Vec<Card> {
    let mut d = deck.to_vec();
    let shown: Vec<usize>;
    let targets = if targets.iter().all(|&i| outcome_shown(effect, &d[i])) {
        targets
    } else {
        shown = targets.iter().copied().filter(|&i| outcome_shown(effect, &d[i])).collect();
        &shown
    };
    match effect {
        // card.lua `Card:set_ability` rebuilds the card's `ability`, keeping only its
        // `perma_bonus`: a card played this ante is one no longer (The Pillar's debuff leaves it)
        CardEffect::Enhance(e) => targets.iter().for_each(|&i| (d[i].enhancement, d[i].played_this_ante) = (Some(e), false)),
        CardEffect::Seal(s) => targets.iter().for_each(|&i| d[i].seal = Some(s)),
        CardEffect::Suit(s) => targets.iter().for_each(|&i| d[i].suit = s),
        CardEffect::Edition(e) => targets.iter().for_each(|&i| d[i].edition = Some(e)),
        CardEffect::Rank(r) => targets.iter().for_each(|&i| d[i].rank = r),
        CardEffect::UpRank => targets.iter().for_each(|&i| d[i].rank = Rank(if d[i].rank.0 >= 14 { 2 } else { d[i].rank.0 + 1 })),
        CardEffect::CopyLeftToRight => {
            if let [l, r] = targets {
                d[*l] = d[*r];
            }
        }
        CardEffect::Destroy => {
            let mut gone = targets.to_vec();
            gone.sort_unstable_by(|a, b| b.cmp(a));
            for i in gone {
                d.remove(i);
            }
        }
        CardEffect::Copies(n) => {
            if let Some(&i) = targets.first() {
                let c = d[i];
                d.extend(std::iter::repeat_n(c, n));
            }
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::GameData;

    fn effect(key: &str) -> (CardEffect, usize, usize) {
        card_effect(key, &GameData::bundled().center(key).unwrap().config).unwrap()
    }

    #[test]
    fn effects_follow_the_game() {
        let deck = Card::parse_list("AS 5H KD 2C").unwrap();
        // Death (2 cards exactly): the first becomes a copy of the second
        let (death, min, max) = effect("c_death");
        assert_eq!((death, min, max), (CardEffect::CopyLeftToRight, 2, 2));
        assert_eq!(apply(death, &deck, &[1, 2])[1].label(), "K♦");
        // Strength: +1 rank, an Ace wraps to 2
        let (strength, _, max) = effect("c_strength");
        assert_eq!(max, 2);
        let up = apply(strength, &deck, &[0, 1]);
        assert_eq!((up[0].rank.0, up[1].rank.0), (2, 6));
        // Cryptid: two copies added
        let (cryptid, _, _) = effect("c_cryptid");
        let d = apply(cryptid, &deck, &[2]);
        assert_eq!(d.len(), 6);
        assert_eq!((d[4].label(), d[5].label()), ("K♦".to_string(), "K♦".to_string()));
        // The Hanged Man: destroys
        let (hanged, _, _) = effect("c_hanged_man");
        assert_eq!(apply(hanged, &deck, &[0, 3]).iter().map(Card::label).collect::<Vec<_>>(), vec!["5♥", "K♦"]);
        // seals, suits, enhancements
        assert_eq!(effect("c_trance").0, CardEffect::Seal(Seal::Blue));
        assert_eq!(effect("c_world").0, CardEffect::Suit(Suit::Spades));
        assert_eq!(effect("c_chariot").0, CardEffect::Enhance(Enhancement::Steel));
        // random effects on cards nobody picks aren't here
        assert!(data_effect("c_familiar").is_none() && data_effect("c_sigil").is_none() && data_effect("c_ouija").is_none());
        // Ouija's outcome: the rank set, the suit kept
        let q = apply(CardEffect::Rank(Rank::QUEEN), &deck, &[0, 1]);
        assert_eq!((q[0].label(), q[1].label(), q[2].label()), ("Q♠".to_string(), "Q♥".to_string(), "K♦".to_string()));
        assert_eq!(CardEffect::Rank(Rank(10)).label(), "→ 10");
        // Sigil's 4 suits, Ouija's 13 ranks and its −1 hand size, each outcome as likely
        let (sigil, size) = hand_outcomes("c_sigil").unwrap();
        assert_eq!((sigil.len(), size), (4, 0));
        let (ouija, size) = hand_outcomes("c_ouija").unwrap();
        assert_eq!((ouija.len(), size, ouija[0].1, ouija[12].1), (13, -1, CardEffect::Rank(Rank(2)), CardEffect::Rank(Rank(14))));
        assert!((ouija.iter().map(|o| o.0).sum::<f64>() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn what_becomes_of_a_stone_card_is_known_only_where_its_front_isnt_read() {
        // The Magician on a Stone card turns up a rank and suit you never saw (gap 24); a seal, an
        // edition, copies and destroying read none of it. Fails if an enhancement's outcome on a
        // Stone is taken for known.
        let cards = Card::parse_list("2D:stone 2D:glass").unwrap();
        for k in ["c_magician", "c_chariot", "c_world", "c_strength"] {
            assert!(!outcome_shown(effect(k).0, &cards[0]) && outcome_shown(effect(k).0, &cards[1]), "{k}");
        }
        for k in ["c_trance", "c_cryptid", "c_hanged_man", "c_death"] {
            assert!(outcome_shown(effect(k).0, &cards[0]), "{k}");
        }
        assert!(outcome_shown(CardEffect::Edition(Edition::Foil), &cards[0]));
        // the Stone stays one, whatever the draw of a face-down card made it (`sim::effect_on`);
        // the other card changes
        let lucky = apply(effect("c_magician").0, &cards, &[0, 1]);
        assert_eq!((lucky[0], lucky[1].enhancement), (cards[0], Some(Enhancement::Lucky)));
        // The Tower on a Stone card is a Stone again, no longer one played this ante (The Pillar)
        let mut played = cards.clone();
        played[0].played_this_ante = true;
        assert!(!apply(effect("c_tower").0, &played, &[0])[0].played_this_ante);
    }

    #[test]
    fn aura_is_a_random_edition_on_one_card_without_one() {
        // fails if Aura isn't searched (no outcomes), or its chances aren't the game's
        let (outs, min, max) = card_outcomes("c_aura", &GameData::bundled().center("c_aura").unwrap().config).unwrap();
        assert_eq!((min, max), (1, 1));
        assert_eq!(outs, vec![(0.15, CardEffect::Edition(Edition::Polychrome)), (0.35, CardEffect::Edition(Edition::Holo)), (0.5, CardEffect::Edition(Edition::Foil))]);
        let deck = Card::parse_list("AS 5H").unwrap();
        assert_eq!(apply(outs[0].1, &deck, &[1])[1].edition, Some(Edition::Polychrome));
        // only a card without an edition (card.lua can_use_consumeable)
        let mut foil = deck[0];
        foil.edition = Some(Edition::Foil);
        assert!(!can_target(outs[2].1, &foil) && can_target(outs[2].1, &deck[0]));
        // a certain effect is one outcome
        assert_eq!(card_outcomes("c_chariot", &GameData::bundled().center("c_chariot").unwrap().config).unwrap().0, vec![(1.0, CardEffect::Enhance(Enhancement::Steel))]);
        // DNA copies one card a round, as Cryptid does with one copy
        assert_eq!(round_card_effect("j_dna"), Some((CardEffect::Copies(1), 1, 1)));
    }

    #[test]
    fn a_card_that_needs_a_hand_is_told_from_one_used_anywhere() {
        let data = GameData::bundled();
        let of = |set: &str, hand: bool| data.centers.iter().filter(|c| c.set == set && needs_hand(&c.key, &c.config) == hand).map(|c| c.key.as_str()).collect::<std::collections::BTreeSet<_>>();
        assert_eq!(of("Tarot", false), ["c_emperor", "c_fool", "c_hermit", "c_high_priestess", "c_judgement", "c_temperance", "c_wheel_of_fortune"].into());
        assert_eq!(of("Spectral", false), ["c_ankh", "c_black_hole", "c_ectoplasm", "c_hex", "c_soul", "c_wraith"].into());
        assert!(of("Planet", true).is_empty());
        // everything that goes on cards you pick is one of them
        assert!(data.centers.iter().all(|c| card_outcomes(&c.key, &c.config).is_none() || needs_hand(&c.key, &c.config)));
    }

    fn data_effect(key: &str) -> Option<(CardEffect, usize, usize)> {
        card_effect(key, &GameData::bundled().center(key).unwrap().config)
    }
}
