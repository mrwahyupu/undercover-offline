//! Domain/game engine murni: tidak bergantung pada UI maupun database.

pub mod action;
pub mod game;
pub mod model;
pub mod role;
pub mod round;
pub mod victory;
pub mod voting;
pub mod words;

#[cfg(test)]
mod tests;

pub use action::ActionType;
pub use game::{Game, GameError, GamePhase, GameResult};
pub use model::{GameConfig, Player, PlayerId, MAX_PLAYERS, MIN_PLAYERS};
pub use role::{Role, Team};
pub use victory::{evaluate_victory, is_winner};
pub use voting::VoteOutcome;
pub use words::{WordPair, WordSet};
