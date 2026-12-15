//! UNDERCOVER OFFLINE: game pass-and-play 4-16 pemain, 100% offline.
//!
//! - [`core`]: game engine murni (aturan, fase, voting, kemenangan).
//! - [`data`]: penyimpanan SQLite lokal (migrasi + repository).
//! - [`service`]: menghubungkan engine dengan database (transaksi per aksi).
//! - [`ui`] / [`screens`] / [`app`]: tampilan Macroquad.

pub mod app;
pub mod core;
pub mod data;
pub mod screens;
pub mod service;
pub mod ui;

pub use crate::core::{
    Game, GameConfig, GameError, GamePhase, GameResult, Player, PlayerId, Role, Team, VoteOutcome,
    WordPair, WordSet,
};
