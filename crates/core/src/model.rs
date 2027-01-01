//! Plain data types shared by the save reader and (later) the scoring engine.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds];

    pub fn from_name(s: &str) -> Option<Suit> {
        Some(match s {
            "Spades" => Suit::Spades,
            "Hearts" => Suit::Hearts,
            "Clubs" => Suit::Clubs,
            "Diamonds" => Suit::Diamonds,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Suit::Spades => "Spades",
            Suit::Hearts => "Hearts",
            Suit::Clubs => "Clubs",
            Suit::Diamonds => "Diamonds",
        }
    }

    pub fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }
}

/// Rank id as the game uses it: 2..=10, Jack 11, Queen 12, King 13, Ace 14.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Rank(pub u8);

impl Rank {
    pub const JACK: Rank = Rank(11);
    pub const QUEEN: Rank = Rank(12);
    pub const KING: Rank = Rank(13);
    pub const ACE: Rank = Rank(14);

    pub fn from_value_name(s: &str) -> Option<Rank> {
        Some(Rank(match s {
            "Jack" => 11,
            "Queen" => 12,
            "King" => 13,
            "Ace" => 14,
            n => n.parse().ok().filter(|n| (2..=10).contains(n))?,
        }))
    }

    /// Chips a scored card of this rank gives (`base.nominal` in the game).
    pub fn chips(self) -> f64 {
        match self.0 {
            14 => 11.0,
            11..=13 => 10.0,
            n => f64::from(n),
        }
    }

    pub fn is_face(self) -> bool {
        (11..=13).contains(&self.0)
    }

    pub fn short(self) -> &'static str {
        ["?", "?", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K", "A"][self.0 as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Enhancement {
    Bonus,
    Mult,
    Wild,
    Glass,
    Steel,
    Stone,
    Gold,
    Lucky,
}

impl Enhancement {
    /// From a center key (`m_glass`); `c_base` and unknown keys → `None`.
    pub fn from_key(k: &str) -> Option<Enhancement> {
        Some(match k {
            "m_bonus" => Enhancement::Bonus,
            "m_mult" => Enhancement::Mult,
            "m_wild" => Enhancement::Wild,
            "m_glass" => Enhancement::Glass,
            "m_steel" => Enhancement::Steel,
            "m_stone" => Enhancement::Stone,
            "m_gold" => Enhancement::Gold,
            "m_lucky" => Enhancement::Lucky,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edition {
    Foil,
    Holo,
    Polychrome,
    Negative,
}

impl Edition {
    /// From the save's `edition.type` (`foil`, `holo`, `polychrome`, `negative`).
    pub fn from_type(s: &str) -> Option<Edition> {
        Some(match s {
            "foil" => Edition::Foil,
            "holo" => Edition::Holo,
            "polychrome" => Edition::Polychrome,
            "negative" => Edition::Negative,
            _ => return None,
        })
    }

    /// What it adds to a card's price (card.lua `Card:set_cost`: Holographic $3, Foil $2,
    /// Polychrome and Negative $5), before the discount
    pub fn extra_cost(self) -> i64 {
        match self {
            Edition::Foil => 2,
            Edition::Holo => 3,
            Edition::Polychrome | Edition::Negative => 5,
        }
    }

    /// Its name as the game shows it
    pub fn name(self) -> &'static str {
        match self {
            Edition::Foil => "Foil",
            Edition::Holo => "Holographic",
            Edition::Polychrome => "Polychrome",
            Edition::Negative => "Negative",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Seal {
    Red,
    Blue,
    Gold,
    Purple,
}

impl Seal {
    pub fn from_name(s: &str) -> Option<Seal> {
        Some(match s {
            "Red" => Seal::Red,
            "Blue" => Seal::Blue,
            "Gold" => Seal::Gold,
            "Purple" => Seal::Purple,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enhancement: Option<Enhancement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition: Option<Edition>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seal: Option<Seal>,
    /// Permanent extra chips (Hiker, etc.).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub perma_bonus: f64,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub debuff: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub face_down: bool,
    /// Played this ante (`ability.played_this_ante`: state_events.lua
    /// `G.FUNCS.play_cards_from_highlighted` sets it on each card played, `end_round` clears it on
    /// every card once a boss is beaten); The Pillar debuffs it (`Board::at_blind_set`)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub played_this_ante: bool,
}

fn is_zero(x: &f64) -> bool {
    *x == 0.0
}

impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Card {
        Card { rank, suit, enhancement: None, edition: None, seal: None, perma_bonus: 0.0, debuff: false, face_down: false, played_this_ante: false }
    }

    /// A Stone card, its front hidden (`front_hidden`): what Marble Joker adds
    pub fn stone() -> Card {
        Card { enhancement: Some(Enhancement::Stone), ..Card::new(Rank::ACE, Suit::Spades) }
    }

    pub fn is_stone(&self) -> bool {
        self.enhancement == Some(Enhancement::Stone)
    }

    /// The card as the game shows it: a Stone card's rank and suit, which the save keeps and the
    /// card doesn't show (card.lua `Card:draw` draws no front on one, common_events.lua
    /// `generate_card_ui` names only the enhancement), replaced by one fixed front, the same for
    /// every Stone, so nothing can read the real one (gap 24). Nothing may read the fixed one as
    /// a rank or a suit either: a Stone has none in play (`Card:get_id`, `Card:is_suit`), and
    /// its chips are `own_chips`. What still does: a Stone taken off by Vampire or Midas Mask in a
    /// simulated round (the register, docs/design.md), and `order_key`, which puts Stones first, so
    /// they're among the 32 cards a bigger hand's best play is looked for in (`sim::best_play`):
    /// 50 Chips that always score.
    pub fn front_hidden(self) -> Card {
        if self.is_stone() { Card { rank: Rank::ACE, suit: Suit::Spades, ..self } } else { self }
    }

    /// The chips the card scores by what it is, before its enhancement's, edition's and permanent
    /// bonuses: its rank's, a Stone card's 50 (card.lua `Card:get_chip_bonus`), for the orders
    /// that throw or keep the lowest cards first. A debuffed Stone's are none: it scores nothing
    /// and has no rank or suit to make a hand with, where another debuffed card still pairs
    /// (Verdant Leaf's debuff ends at a joker's sale; until then it counts as dead too).
    pub fn own_chips(&self) -> f64 {
        match (self.is_stone(), self.debuff) {
            (true, true) => 0.0,
            (true, false) => 50.0,
            _ => self.rank.chips(),
        }
    }

    /// The same card as far as play goes (rank, suit, enhancement, seal, edition), whatever its
    /// debuff or face-down state.
    pub fn same_kind(&self, other: &Card) -> bool {
        self.rank == other.rank && self.suit == other.suit && self.enhancement == other.enhancement && self.seal == other.seal && self.edition == other.edition
    }

    /// The same kind (`same_kind`) with the same bonus chips: how a card played this ante is
    /// found again among the cards (`Board::played_ante`, `sim::RoundGoals::played_ahead`)
    pub fn like(&self, other: &Card) -> bool {
        self.same_kind(other) && self.perma_bonus == other.perma_bonus
    }

    /// A fixed order over every field (rank high first, then suit, then the rest): whatever
    /// order cards come in, sorting by this gives the same result, so the advice never
    /// depends on how a hand or pile happened to be ordered.
    pub fn order_key(&self) -> (std::cmp::Reverse<u8>, u8, String) {
        (
            std::cmp::Reverse(self.rank.0),
            self.suit as u8,
            // a card played this ante marked only on it: every other card's key as it was (The Hook's
            // pick hashes it, `sim` `boss_takes_held`)
            format!("{:?}|{:?}|{:?}|{}|{}|{}{}", self.enhancement, self.seal, self.edition, self.perma_bonus, self.debuff, self.face_down, if self.played_this_ante { "|played" } else { "" }),
        )
    }

    /// `order_key`'s order without building the key: rank and suit first, then the other fields as
    /// the key writes them. For hot loops.
    pub fn order_cmp(&self, other: &Card) -> std::cmp::Ordering {
        // (an enum's names in the order they're written, none before all of them: "None" < "Some(")
        let enhancement = |c: &Card| {
            c.enhancement.map(|e| match e {
                Enhancement::Bonus => 0u8,
                Enhancement::Glass => 1,
                Enhancement::Gold => 2,
                Enhancement::Lucky => 3,
                Enhancement::Mult => 4,
                Enhancement::Steel => 5,
                Enhancement::Stone => 6,
                Enhancement::Wild => 7,
            })
        };
        let seal = |c: &Card| {
            c.seal.map(|s| match s {
                Seal::Blue => 0u8,
                Seal::Gold => 1,
                Seal::Purple => 2,
                Seal::Red => 3,
            })
        };
        let edition = |c: &Card| {
            c.edition.map(|e| match e {
                Edition::Foil => 0u8,
                Edition::Holo => 1,
                Edition::Negative => 2,
                Edition::Polychrome => 3,
            })
        };
        // bonus chips as they're written, "10|" before "5|" (rarely both cards' alike to here)
        let bonus = || {
            let written = |c: &Card| format!("{}|", c.perma_bonus);
            if self.perma_bonus.to_bits() == other.perma_bonus.to_bits() { std::cmp::Ordering::Equal } else { written(self).cmp(&written(other)) }
        };
        (other.rank.0, self.suit as u8)
            .cmp(&(self.rank.0, other.suit as u8))
            .then_with(|| enhancement(self).cmp(&enhancement(other)))
            .then_with(|| seal(self).cmp(&seal(other)))
            .then_with(|| edition(self).cmp(&edition(other)))
            .then_with(bonus)
            .then_with(|| (self.debuff, self.face_down, self.played_this_ante).cmp(&(other.debuff, other.face_down, other.played_this_ante)))
    }

    /// Whether the two cards have the same `order_key`, without building it (every field equal;
    /// `perma_bonus` as it prints: by its bits, every NaN alike).
    pub fn order_eq(&self, other: &Card) -> bool {
        let bonus = self.perma_bonus.to_bits() == other.perma_bonus.to_bits() || (self.perma_bonus.is_nan() && other.perma_bonus.is_nan());
        self.same_kind(other) && bonus && self.debuff == other.debuff && self.face_down == other.face_down && self.played_this_ante == other.played_this_ante
    }

    /// `K♠ [glass] (foil) <Red seal>`; a Stone card, which shows no rank or suit, `Stone (foil)
    /// <Red seal>`
    pub fn label(&self) -> String {
        // A face-down card (The House, Wheel, Mark, Fish) stays unknown: the save knows it,
        // the player doesn't, so neither does the advisor
        if self.face_down {
            return "face-down card".into();
        }
        let sym = match self.suit {
            Suit::Spades => "♠",
            Suit::Hearts => "♥",
            Suit::Clubs => "♣",
            Suit::Diamonds => "♦",
        };
        let mut s = if self.is_stone() { "Stone".to_string() } else { format!("{}{}", self.rank.short(), sym) };
        if let Some(e) = self.enhancement.filter(|_| !self.is_stone()) {
            s += &format!(" [{e:?}]").to_lowercase();
        }
        if let Some(e) = self.edition {
            s += &format!(" ({e:?})").to_lowercase();
        }
        if let Some(seal) = self.seal {
            s += &format!(" <{seal:?} seal>");
        }
        if self.perma_bonus != 0.0 {
            s += &format!(" +{} perma", self.perma_bonus);
        }
        if self.debuff {
            s += " DEBUFFED";
        }
        s
    }

    /// Where the game's sort puts this card, highest first (card.lua `Card:get_nominal`,
    /// cardarea.lua `CardArea:sort`: by rank, or by suit with `by_suit`). A Stone card sorts
    /// below every other in both. Left out: the tie-breaks between cards alike (the original
    /// suit's ten-thousandth, `unique_val`).
    pub fn sort_nominal(&self, by_suit: bool) -> f64 {
        let suit = match self.suit {
            Suit::Spades => 0.04,
            Suit::Hearts => 0.03,
            Suit::Clubs => 0.02,
            Suit::Diamonds => 0.01,
        };
        let face = match self.rank.0 {
            14 => 0.4,
            13 => 0.3,
            12 => 0.2,
            11 => 0.1,
            _ => 0.0,
        };
        let mult = if self.enhancement == Some(Enhancement::Stone) {
            -1000.0
        } else if by_suit {
            1000.0
        } else {
            1.0
        };
        self.rank.chips() + suit * mult + face
    }
}

/// `n` as "1st", "2nd", "3rd", "4th", … "11th", "12th", "13th", "21st"
pub(crate) fn ordinal(n: usize) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// For each card of `hand` (as it sits, left to right), the keys (`Card::sort_nominal`) of the
/// face-up cards just below and above it in the rank sort (`[0]`) and the suit sort (`[1]`), those
/// both sides included (it may be a card alike): what the two sorts bound a face-down card by
/// (`hand_labels`, and the advice's draws of what it could be, `sim::Hidden`). Each sort is the
/// one the game shows (cardarea.lua `CardArea:sort`): highest key first, cards alike (the same
/// key) in the order they sit. The game breaks their tie by the card's original suit, then
/// `unique_val` (card.lua `Card:get_nominal`; the second isn't in the save), the same way in both
/// sorts, so a hand that sits in either sort shows that order and is bounded by its neighbours as
/// the screen shows them. In a hand you rearranged (in neither sort) the order they sit is taken
/// for it (gap 35: the screen after a sort may put a card alike on the other side), so the bounds
/// never depend on which card alike a face-down card is.
pub fn sort_bounds(hand: &[Card]) -> Vec<[(f64, f64); 2]> {
    let mut out = vec![[(f64::NEG_INFINITY, f64::INFINITY); 2]; hand.len()];
    for by_suit in [false, true] {
        let key = |i: usize| hand[i].sort_nominal(by_suit);
        let mut order: Vec<usize> = (0..hand.len()).collect();
        // highest first; a stable sort, so cards alike keep the order they sit in
        order.sort_by(|&a, &b| key(b).total_cmp(&key(a)));
        for (k, &i) in order.iter().enumerate() {
            let above = order[..k].iter().rev().find(|&&j| !hand[j].face_down).map_or(f64::INFINITY, |&j| key(j));
            let below = order[k + 1..].iter().find(|&&j| !hand[j].face_down).map_or(f64::NEG_INFINITY, |&j| key(j));
            out[i][by_suit as usize] = (below, above);
        }
    }
    out
}

/// `hand`'s places (as it sits) in the fixed order the analysis works on (`advise::analyze`):
/// the face-up cards by `Card::order_key`, so how your hand is sorted never changes the advice,
/// and each face-down card right after the face-up card the game's rank sort shows just above
/// it (first if none is; several in one spot in the order that sort shows them, cards alike in
/// the order they sit, as `sort_bounds` reads it): what you can see (the sort button shows it
/// whatever order the hand sits in), never the card's own key (gap 25). With none face down,
/// `order_key`'s order.
pub fn fixed_order(hand: &[Card]) -> Vec<usize> {
    let mut up: Vec<usize> = (0..hand.len()).filter(|&i| !hand[i].face_down).collect();
    up.sort_by_key(|&i| hand[i].order_key());
    if up.len() == hand.len() {
        return up;
    }
    let mut by_rank: Vec<usize> = (0..hand.len()).collect();
    by_rank.sort_by(|&a, &b| hand[b].sort_nominal(false).total_cmp(&hand[a].sort_nominal(false)));
    // each face-down card after the face-up card just above it in the rank sort (`None`: first),
    // several after one in the order that sort shows them
    let mut after: Vec<(Option<usize>, usize)> = vec![];
    let mut last_up = None;
    for &i in &by_rank {
        if hand[i].face_down {
            after.push((last_up, i));
        } else {
            last_up = Some(i);
        }
    }
    let put = |out: &mut Vec<usize>, at: Option<usize>| out.extend(after.iter().filter(|&&(a, _)| a == at).map(|&(_, j)| j));
    let mut out = Vec::with_capacity(hand.len());
    put(&mut out, None);
    for &i in &up {
        out.push(i);
        put(&mut out, Some(i));
    }
    out
}

/// Each card of `hand` (as it sits, left to right) by what you can see of it: a face-up card by
/// its `Card::label`, a face-down one (The House, Wheel, Mark, Fish) by its place in the hand and
/// what the game's two sorts show of it ("face-down card, 1st from left: ♠ 10 to A").
///
/// The game sorts face-down cards by their real key (cardarea.lua `CardArea:sort`), so switching
/// between the rank and suit sort shows where each lands among the face-up cards (the sort only
/// reorders, so a raised card stays raised and can be followed). Those two places bound it: the
/// cards it can be are every rank and suit (or a Stone card) whose key fits between its face-up
/// neighbours in both sorts (`sort_bounds`): in the sort your hand sits in, the ones on screen;
/// in the other, the ones the sort would show, cards alike (the same key) in the order they sit,
/// the order the game's tie-break gives a hand that sits in either sort. In a hand you
/// rearranged that order is taken for it (gap 35: where the game puts a card alike on the other
/// side, the screen after a sort bounds it by the neighbour on that side, and the name is the
/// side the order they sit gives, still holding the card but not what that screen shows). When the face-up cards bound it nowhere (every card face down) or
/// bound another face-down card the same way, it's also named by its order among the face-down
/// cards in the rank sort ("the 2nd highest by the rank sort"), which the sort shows too. Never
/// the card itself: only what you can see. The boss's own rule (The Mark turns down only face
/// cards) isn't named here; the advice's draws of what the cards could be read it (`sim::Hidden`).
pub fn hand_labels(hand: &[Card]) -> Vec<String> {
    // (a Stone card's place among the Stones says nothing you can read)
    let hand: &[Card] = &hand.iter().map(|c| c.front_hidden()).collect::<Vec<_>>();
    let up: Vec<&Card> = hand.iter().filter(|c| !c.face_down).collect();
    let all_bounds = sort_bounds(hand);
    let bounds = |i: usize, by_suit: bool| all_bounds[i][by_suit as usize];
    let suits = [(Suit::Spades, '♠'), (Suit::Hearts, '♥'), (Suit::Clubs, '♣'), (Suit::Diamonds, '♦')];
    // what the two sorts leave `c` to be, in words; None when they leave it anything
    let pinned = |i: usize| -> Option<String> {
        let (r, s) = (bounds(i, false), bounds(i, true));
        let fits = |x: &Card| {
            let (kr, ks) = (x.sort_nominal(false), x.sort_nominal(true));
            (r.0..=r.1).contains(&kr) && (s.0..=s.1).contains(&ks)
        };
        let mut parts = vec![];
        let mut every = true;
        for (suit, sym) in suits {
            let ranks: Vec<u8> = (2..=14).filter(|&n| fits(&Card::new(Rank(n), suit))).collect();
            every &= ranks.len() == 13;
            // one contiguous run per suit: both bounds are intervals of the same order within it
            match (ranks.first(), ranks.last()) {
                (Some(_), Some(_)) if ranks.len() == 13 => parts.push(format!("any {sym}")),
                (Some(&lo), Some(&hi)) if lo == hi => parts.push(format!("{}{sym}", Rank(lo).short())),
                (Some(&lo), Some(&hi)) => parts.push(format!("{sym} {} to {}", Rank(lo).short(), Rank(hi).short())),
                _ => {}
            }
        }
        let stone = (2..=14).any(|n| suits.iter().any(|&(suit, _)| fits(&Card { enhancement: Some(Enhancement::Stone), ..Card::new(Rank(n), suit) })));
        if every {
            // (at most a face-up Stone card below it: nothing worth a word)
            return None;
        }
        if stone {
            parts.push("a Stone card".into());
        }
        Some(parts.join(" or "))
    };
    let down: Vec<usize> = (0..hand.len()).filter(|&i| hand[i].face_down).collect();
    let pins: Vec<Option<String>> = (0..hand.len()).map(|i| if hand[i].face_down { pinned(i) } else { None }).collect();
    // highest first by the rank sort; cards alike keep their places' order
    let mut by_rank = down.clone();
    by_rank.sort_by(|&a, &b| hand[b].sort_nominal(false).total_cmp(&hand[a].sort_nominal(false)).then(a.cmp(&b)));
    (0..hand.len())
        .map(|i| {
            if !hand[i].face_down {
                return hand[i].label();
            }
            let mut what = vec![];
            if let Some(p) = &pins[i] {
                what.push(p.clone());
            }
            let shared = down.iter().any(|&j| j != i && pins[j] == pins[i]);
            if shared || pins[i].is_none() {
                let k = by_rank.iter().position(|&j| j == i).unwrap_or(0);
                let nth = if k == 0 { "the highest".into() } else { format!("the {} highest", ordinal(k + 1)) };
                // among the face-down cards (with every card face down, of them all)
                let of = if up.is_empty() { "" } else { " face-down card" };
                what.push(format!("{nth}{of} by the rank sort"));
            }
            format!("face-down card, {} from left: {}", ordinal(i + 1), what.join(", "))
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stake {
    White = 1,
    Red,
    Green,
    Black,
    Blue,
    Purple,
    Orange,
    Gold,
}

impl Stake {
    pub fn from_number(n: i64) -> Option<Stake> {
        use Stake::*;
        Some([White, Red, Green, Black, Blue, Purple, Orange, Gold][usize::try_from(n - 1).ok().filter(|&i| i < 8)?])
    }

    pub fn number(self) -> u8 {
        self as u8
    }
}

/// Poker hand names exactly as the save uses them (`GAME.hands` keys).
pub const POKER_HANDS: [&str; 12] = [
    "Flush Five",
    "Flush House",
    "Five of a Kind",
    "Straight Flush",
    "Four of a Kind",
    "Full House",
    "Flush",
    "Straight",
    "Three of a Kind",
    "Two Pair",
    "Pair",
    "High Card",
];

impl Card {
    /// Parses `KH`, `10S:glass:foil:red`, `AD:stone`, `5C:+30`.
    /// Modifiers: bonus mult wild glass steel stone gold lucky · foil holo poly ·
    /// red blue goldseal purple · debuff · +N (perma chips).
    pub fn parse(token: &str) -> Result<Card, String> {
        let mut parts = token.split(':');
        let body = parts.next().unwrap_or_default().to_ascii_uppercase();
        if body.len() < 2 {
            return Err(format!("bad card '{token}'"));
        }
        let (r, s) = body.split_at(body.len() - 1);
        let rank = match r {
            "A" => 14,
            "K" => 13,
            "Q" => 12,
            "J" => 11,
            "T" => 10,
            n => n.parse().ok().filter(|n| (2..=10).contains(n)).ok_or_else(|| format!("bad rank in '{token}'"))?,
        };
        let suit = match s {
            "S" => Suit::Spades,
            "H" => Suit::Hearts,
            "C" => Suit::Clubs,
            "D" => Suit::Diamonds,
            _ => return Err(format!("bad suit in '{token}'")),
        };
        let mut c = Card::new(Rank(rank), suit);
        for m in parts {
            match m.to_ascii_lowercase().as_str() {
                "bonus" => c.enhancement = Some(Enhancement::Bonus),
                "mult" => c.enhancement = Some(Enhancement::Mult),
                "wild" => c.enhancement = Some(Enhancement::Wild),
                "glass" => c.enhancement = Some(Enhancement::Glass),
                "steel" => c.enhancement = Some(Enhancement::Steel),
                "stone" => c.enhancement = Some(Enhancement::Stone),
                "gold" => c.enhancement = Some(Enhancement::Gold),
                "lucky" => c.enhancement = Some(Enhancement::Lucky),
                "foil" => c.edition = Some(Edition::Foil),
                "holo" => c.edition = Some(Edition::Holo),
                "poly" | "polychrome" => c.edition = Some(Edition::Polychrome),
                "red" => c.seal = Some(Seal::Red),
                "blue" => c.seal = Some(Seal::Blue),
                "goldseal" => c.seal = Some(Seal::Gold),
                "purple" => c.seal = Some(Seal::Purple),
                "debuff" => c.debuff = true,
                p if p.starts_with('+') => {
                    c.perma_bonus = p[1..].parse().map_err(|_| format!("bad perma bonus in '{token}'"))?
                }
                other => return Err(format!("unknown modifier '{other}' in '{token}'")),
            }
        }
        Ok(c)
    }

    /// Space-separated list of `Card::parse` tokens.
    pub fn parse_list(spec: &str) -> Result<Vec<Card>, String> {
        spec.split_whitespace().map(Card::parse).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn order_cmp_is_the_order_of_the_keys() {
        // `Card::order_cmp` works out field by field what comparing two `order_key`s gives: every
        // pair of the cards that differ in anything but rank and suit, and some of those
        let of = |rank: u8, suit: Suit| -> Vec<Card> {
            let mut v = vec![];
            for enhancement in ["m_bonus", "m_mult", "m_wild", "m_glass", "m_steel", "m_stone", "m_gold", "m_lucky", "c_base"].map(Enhancement::from_key) {
                for seal in [None, Some(Seal::Red), Some(Seal::Blue), Some(Seal::Gold), Some(Seal::Purple)] {
                    for edition in [None, Some(Edition::Foil), Some(Edition::Holo), Some(Edition::Polychrome), Some(Edition::Negative)] {
                        v.push(Card { enhancement, seal, edition, ..Card::new(Rank(rank), suit) });
                    }
                }
            }
            for perma_bonus in [0.0, -0.0, 5.0, 10.0, 50.0, 55.0, 100.0, 7.5] {
                for flags in 0..8 {
                    v.push(Card { perma_bonus, debuff: flags & 1 != 0, face_down: flags & 2 != 0, played_this_ante: flags & 4 != 0, ..Card::new(Rank(rank), suit) });
                }
            }
            v
        };
        let mut cards = of(9, Suit::Hearts);
        cards.extend(of(9, Suit::Clubs).into_iter().step_by(23));
        cards.extend(of(14, Suit::Hearts).into_iter().step_by(23));
        let keys: Vec<_> = cards.iter().map(Card::order_key).collect();
        for (a, ka) in cards.iter().zip(&keys) {
            for (b, kb) in cards.iter().zip(&keys) {
                assert_eq!(a.order_cmp(b), ka.cmp(kb), "{a:?} {b:?}");
            }
        }
    }

    /// `Card::parse_list` tokens, a leading `?` turning that card face down
    fn hand(spec: &str) -> Vec<Card> {
        spec.split_whitespace()
            .map(|t| {
                let mut c = Card::parse(t.trim_start_matches('?')).unwrap();
                c.face_down = t.starts_with('?');
                c
            })
            .collect()
    }

    #[test]
    fn the_analysis_places_a_face_down_card_by_what_the_sorts_show() {
        // A face-down card between the 2♣ and a Stone card in both sorts: a 2♦ or a Stone card.
        // `order_key` would put a Stone 9♥ among the 9s; the analysis' order puts either right
        // after the 2♣, the face-up card the rank sort shows just above it.
        // Fails if a face-down card's place reads its real key.
        let (a, b) = (hand("AS KC 7D 4H 3D 2C ?2D QS:stone"), hand("AS KC 7D 4H 3D 2C ?9H:stone QS:stone"));
        assert_eq!(hand_labels(&a), hand_labels(&b));
        assert_eq!(fixed_order(&a), fixed_order(&b));
        // the face-up cards by `order_key` (the Stone Q♠ by its rank), the face-down one after the 2♣
        assert_eq!(fixed_order(&a), vec![0, 1, 7, 2, 3, 4, 5, 6]);
        // nothing above it in the rank sort: first
        assert_eq!(fixed_order(&hand("KC ?AS 2C")), vec![1, 0, 2]);
        // with none face down, `order_key`'s order; and how the hand sits doesn't move it
        let up = hand("2C AS 7D");
        assert_eq!(fixed_order(&up), vec![1, 2, 0]);
        let by_suit = hand("AS 3D ?2D 7D 4H 2C KC QS:stone");
        let at = |h: &[Card]| fixed_order(h).iter().map(|&i| h[i].order_key()).collect::<Vec<_>>();
        assert_eq!(at(&by_suit), at(&a));
    }

    #[test]
    fn a_stone_card_is_shown_and_read_without_its_front() {
        // The game draws no front on a Stone card and its tooltip names no rank or suit (gap 24):
        // two Stones with different fronts are named and read the same, edition and seal kept.
        // Fails if a Stone's name or its hidden form says its front again.
        let (a, b) = (hand("2D:stone:holo")[0], hand("KS:stone:holo")[0]);
        assert_eq!((a.label(), b.label()), ("Stone (holo)".to_string(), "Stone (holo)".to_string()));
        assert_eq!(a.front_hidden(), b.front_hidden());
        assert_eq!(a.front_hidden().edition, Some(Edition::Holo));
        assert_eq!(hand("2D")[0].front_hidden(), hand("2D")[0], "any other card shows its front");
        assert_eq!(hand("KS:glass")[0].label(), "K♠ [glass]");
        assert_eq!((a.own_chips(), hand("KS:glass")[0].own_chips()), (50.0, 10.0));
    }

    #[test]
    fn a_face_down_card_is_named_by_its_place_and_what_the_sorts_show() {
        // The Mark at Ante 4 (run Q84UC3NR, docs/design.md gap 25), sorted by suit: ? 9♠ 8♠ 4♠
        // ? 9♥ 2♥ ?. The leftmost lands above 9♠ in both sorts, so it's a spade from 9 (a
        // second 9♠) up; the next sits between 4♠ and 9♥ by suit and above every face-up card
        // by rank, so a heart from 10; the last is below 2♥ by suit and above 9♠ by rank: a
        // Club or Diamond from 10. Named only by that: never the card (K♠, J♥, Q♣).
        let h = hand("?KS 9S 8S 4S ?JH 9H 2H ?QC");
        let names = hand_labels(&h);
        assert_eq!(names[0], "face-down card, 1st from left: ♠ 9 to A");
        assert_eq!(names[4], "face-down card, 5th from left: ♥ 10 to A");
        assert_eq!(names[7], "face-down card, 8th from left: ♣ 10 to A or ♦ 10 to A");
        assert_eq!(names[1], "9♠");
        // the same cards in the rank sort (K♠ Q♣ J♥ by their keys): each keeps what it is, at
        // its new place
        let h2 = hand("?KS ?QC ?JH 9S 9H 8S 4S 2H");
        let names2 = hand_labels(&h2);
        assert_eq!(names2[0], "face-down card, 1st from left: ♠ 9 to A");
        assert_eq!(names2[1], "face-down card, 2nd from left: ♣ 10 to A or ♦ 10 to A");
        assert_eq!(names2[2], "face-down card, 3rd from left: ♥ 10 to A");
    }

    #[test]
    fn a_face_down_card_next_to_one_alike_is_named_by_where_it_sits() {
        // 10♠ ? 9♠ 8♠ in both sorts: whether it's the second 9♠ or the second 10♠, it sits
        // between them on screen, and that's all its name says (by key alone each would be
        // bounded differently: a name that told them apart would read the hidden card)
        for real in ["?9S", "?TS"] {
            let h = hand(&format!("TS {real} 9S 8S"));
            assert_eq!(hand_labels(&h)[1], "face-down card, 2nd from left: ♠ 9 to 10", "{real}");
        }
    }

    #[test]
    fn a_rearranged_hand_names_a_face_down_card_by_what_the_sorts_show_not_which_card_alike_it_is() {
        // 2♦ ? 5♣, in no sort: the face-down card right of the 2♦ sorts below it in both sorts
        // whether it's a second 2♦ (cards alike taken in the order they sit, `sort_bounds`) or a
        // Stone card, so both get one name and one set of bounds the draws read (`sim::Hidden`).
        // Before, the 2♦ bounded nothing for its twin alone, which widened its name: the width
        // told which it was.
        let names: Vec<String> = ["?2D", "?3H:stone"].iter().map(|d| hand_labels(&hand(&format!("2D {d} 5C")))[1].clone()).collect();
        assert_eq!(names, ["face-down card, 2nd from left: 2♦ or a Stone card"; 2]);
        let bounds: Vec<_> = ["?2D", "?3H:stone"].iter().map(|d| sort_bounds(&hand(&format!("2D {d} 5C")))[1]).collect();
        assert_eq!(bounds[0], bounds[1]);
        // and two face-down cards alike are ordered as they sit, as a pair the sorts show in the
        // same order is: 4♥ ? ? 9♠ (in no sort) with the two a pair of 7♣ or a 7♣ above a 6♣ (a
        // guard: so before too)
        let lists: Vec<Vec<String>> = ["?7C ?7C", "?7C ?6C"].iter().map(|d| hand_labels(&hand(&format!("4H {d} 9S")))).collect();
        assert_eq!(lists[0], lists[1]);
    }

    #[test]
    fn face_down_cards_the_sorts_cant_tell_apart_are_named_by_their_order() {
        // every card face down (The House's first hand): nothing bounds them but their order
        // among themselves, which the rank sort shows
        let h = hand("?7C ?AS ?2S ?KH ?7D");
        let names = hand_labels(&h);
        assert_eq!(
            names,
            [
                "face-down card, 1st from left: the 3rd highest by the rank sort",
                "face-down card, 2nd from left: the highest by the rank sort",
                "face-down card, 3rd from left: the 5th highest by the rank sort",
                "face-down card, 4th from left: the 2nd highest by the rank sort",
                "face-down card, 5th from left: the 4th highest by the rank sort",
            ]
        );
        // two in the same gap between face-up cards (above 9♥, below A♠ in both sorts): the
        // gap, and their order among the face-down cards
        let h = hand("?QS AS ?JS 9H");
        let names = hand_labels(&h);
        assert_eq!(names[0], "face-down card, 1st from left: ♠ 9 to A or ♥ 9 to A, the highest face-down card by the rank sort");
        assert_eq!(names[2], "face-down card, 3rd from left: ♠ 9 to A or ♥ 9 to A, the 2nd highest face-down card by the rank sort");
    }

    #[test]
    fn a_stone_card_sorts_last_in_both_orders() {
        // card.lua `Card:get_nominal`: a Stone card's key is below every other card's in both
        // sorts, so one face down at the bottom of both might be one
        let h = hand("?3H:stone 2D 5C");
        assert_eq!(hand_labels(&h)[0], "face-down card, 1st from left: 2♦ or a Stone card");
        // left of a face-up card alike in a hand that sits in no sort, taken as above that card
        // in the sorts (cards alike in the order they sit), so the name leaves a Stone card out
        let h = hand("?2D 2D 5C");
        assert_eq!(hand_labels(&h)[0], "face-down card, 1st from left: ♣ 2 to 5 or ♦ 2 to 5");
        // above every card but a face-up Stone card: the sorts say nothing, so its order does
        let h = hand("?8H 3H:stone");
        assert_eq!(hand_labels(&h)[0], "face-down card, 1st from left: the highest face-down card by the rank sort");
        assert_eq!(ordinal(11), "11th");
        assert_eq!(ordinal(22), "22nd");
    }
}
