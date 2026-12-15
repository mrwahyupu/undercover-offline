//! Tabel `game_player`.

use rusqlite::{params, Connection, Result};

use crate::core::{Player, Role};
use crate::data::{invalid_text, new_id};

/// Menyimpan snapshot pemain sesi. Mengembalikan `game_player_id` sesuai urutan `players`.
pub fn insert_players(
    conn: &Connection,
    session_id: &str,
    players: &[Player],
) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "INSERT INTO game_player (game_player_id, session_id, seat_order, display_name, role, secret_word, is_alive, score)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    let mut ids = Vec::with_capacity(players.len());
    for p in players {
        let id = new_id();
        stmt.execute(params![
            id,
            session_id,
            p.id as i64 + 1,
            p.name,
            p.role.as_db_str(),
            p.secret_word,
            p.alive,
            p.score
        ])?;
        ids.push(id);
    }
    Ok(ids)
}

pub fn update_state(
    conn: &Connection,
    game_player_id: &str,
    alive: bool,
    score: u32,
) -> Result<()> {
    conn.execute(
        "UPDATE game_player SET is_alive = ?2, score = ?3 WHERE game_player_id = ?1",
        params![game_player_id, alive, score],
    )?;
    Ok(())
}

/// Memuat pemain sesi berurutan berdasarkan kursi: `(game_player_id, Player)`.
pub fn load_players(conn: &Connection, session_id: &str) -> Result<Vec<(String, Player)>> {
    let mut stmt = conn.prepare(
        "SELECT game_player_id, seat_order, display_name, role, secret_word, is_alive, score
         FROM game_player WHERE session_id = ?1 ORDER BY seat_order",
    )?;
    let rows = stmt.query_map(params![session_id], |r| {
        let seat: i64 = r.get(1)?;
        let role_s: String = r.get(3)?;
        let role = Role::from_db_str(&role_s).ok_or_else(|| invalid_text(3, &role_s))?;
        Ok((
            r.get::<_, String>(0)?,
            Player {
                id: (seat - 1) as usize,
                name: r.get(2)?,
                role,
                secret_word: r.get(4)?,
                alive: r.get(5)?,
                score: r.get(6)?,
            },
        ))
    })?;
    rows.collect()
}

/// Nama pemain dari sesi terakhir (untuk mengisi ulang layar setup).
pub fn last_session_names(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT display_name FROM game_player WHERE session_id =
            (SELECT session_id FROM game_session ORDER BY created_at DESC, rowid DESC LIMIT 1)
         ORDER BY seat_order",
    )?;
    let rows = stmt.query_map([], |r| r.get(0))?;
    rows.collect()
}
