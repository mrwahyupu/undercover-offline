//! Tabel `player_stat`: statistik lokal per nama pemain (bukan akun).

use rusqlite::{params, Connection, Result};

use crate::core::words::{fnv1a, normalize_word};
use crate::core::{is_winner, GameResult, Player};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerStat {
    pub display_name: String,
    pub games_played: u32,
    pub games_won: u32,
    pub civilian_wins: u32,
    pub undercover_wins: u32,
    pub mr_white_wins: u32,
}

impl PlayerStat {
    pub fn win_rate(&self) -> f32 {
        if self.games_played == 0 {
            0.0
        } else {
            self.games_won as f32 * 100.0 / self.games_played as f32
        }
    }
}

pub fn name_key(name: &str) -> String {
    normalize_word(name)
}

/// Menambah statistik untuk seluruh pemain satu sesi yang selesai.
pub fn record_game(conn: &Connection, players: &[Player], result: &GameResult) -> Result<()> {
    let mut stmt = conn.prepare(
        "INSERT INTO player_stat (stat_id, player_name_key, display_name, games_played, games_won,
                                  civilian_wins, undercover_wins, mr_white_wins)
         VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6, ?7)
         ON CONFLICT(player_name_key) DO UPDATE SET
            display_name = excluded.display_name,
            games_played = games_played + 1,
            games_won = games_won + excluded.games_won,
            civilian_wins = civilian_wins + excluded.civilian_wins,
            undercover_wins = undercover_wins + excluded.undercover_wins,
            mr_white_wins = mr_white_wins + excluded.mr_white_wins",
    )?;
    for p in players {
        let key = name_key(&p.name);
        let won = is_winner(p, result);
        let (civ, uc, mw) = match (won, result) {
            (false, _) => (0, 0, 0),
            (true, GameResult::Civilian) => (1, 0, 0),
            (true, GameResult::Undercover) => (0, 1, 0),
            (true, GameResult::MrWhite(_)) => (0, 0, 1),
        };
        stmt.execute(params![
            format!("ps_{:016x}", fnv1a(&key)),
            key,
            p.name.trim(),
            u32::from(won),
            civ,
            uc,
            mw
        ])?;
    }
    Ok(())
}

pub fn list_stats(conn: &Connection) -> Result<Vec<PlayerStat>> {
    let mut stmt = conn.prepare(
        "SELECT display_name, games_played, games_won, civilian_wins, undercover_wins, mr_white_wins
         FROM player_stat ORDER BY games_won DESC, games_played DESC, display_name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PlayerStat {
            display_name: r.get(0)?,
            games_played: r.get(1)?,
            games_won: r.get(2)?,
            civilian_wins: r.get(3)?,
            undercover_wins: r.get(4)?,
            mr_white_wins: r.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn reset_stats(conn: &Connection) -> Result<usize> {
    conn.execute("DELETE FROM player_stat", [])
}
