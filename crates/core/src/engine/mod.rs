//! Scoring engine: hand detection and the scoring pass, ported from the game source.

pub mod board;
pub mod consumable;
pub(crate) mod floors;
pub mod hand;
pub mod joker;
pub mod rng;
pub mod score;

pub use hand::{HandInfo, HandType, RuleFlags};
pub use joker::{grows_in_rounds, in_joker_pool, Joker, Kind, RunEvent, ACTS_WHEN_SOLD, CHANGE_IN_ROUND, GROWS_BY_PLAYS, GROWS_BY_TAKING_CARDS, GROWS_FROM_SALES, PAYS_MONEY, PLACE_UNMODELLED, TIMES_MULT};
pub use rng::{Given, Lucky, Pick, Rng, Rolls, Unlucky};
pub use score::{acts_on_joker, discard_money, held_for_every_set, won_round_money, BlindRules, Board, Level, Outcome, Step, hook_pick_matters, hook_sets, hook_takes, joker_order_before_press, score, score_as_played, score_jokers_as_they_sit, score_pressed, score_pressed_in, score_seen_as_they_sit};
#[cfg(test)]
mod tests;
