//! Tabel `game_session` dan `game_result`.

use rusqlite::{params, Connection, OptionalExtension, Result};

use crate::data::{new_id, now_iso};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Setup,
    InProgress,
    Finished,
    Abandoned,
}

impl SessionStatus {
    pub fn as_db_str(self) -> &'static str {
        match self {
            SessionStatus::Setup => "SETUP",
            SessionStatus::InProgress => "IN_PROGRESS",
            SessionStatus::Finished => "FINISHED",
            SessionStatus::Abandoned => "ABANDONED",
        }
    }

    pub fn from_db_str(s: &str) -> Option<Self> {
        [
            Self::Setup,
            Self::InProgress,
            Self::Finished,
            Self::Abandoned,
        ]
        .into_iter()
        .find(|v| v.as_db_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionRow {
    pub session_id: String,
    pub status: SessionStatus,
    pub player_count: u32,
    pub word_pair_id: String,
    pub current_round: u32,
    pub created_at: String,
    pub finished_at: Option<String>,
}

pub fn insert_session(
    conn: &Connection,
    player_count: usize,
    word_pair_id: &str,
    status: SessionStatus,
) -> Result<String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO game_session (session_id, status, player_count, word_pair_id, current_round, created_at)
         VALUES (?1, ?2, ?3, ?4, 1, ?5)",
        params![id, status.as_db_str(), player_count as i64, word_pair_id, now_iso()],
    )?;
    Ok(id)
}

pub fn set_status(conn: &Connection, session_id: &str, status: SessionStatus) -> Result<()> {
    let finished = matches!(status, SessionStatus::Finished | SessionStatus::Abandoned);
    conn.execute(
        "UPDATE game_session SET status = ?2,
            finished_at = CASE WHEN ?3 THEN COALESCE(finished_at, ?4) ELSE finished_at END
         WHERE session_id = ?1",
        params![session_id, status.as_db_str(), finished, now_iso()],
    )?;
    Ok(())
}

pub fn set_current_round(conn: &Connection, session_id: &str, round: u32) -> Result<()> {
    conn.execute(
        "UPDATE game_session SET current_round = ?2 WHERE session_id = ?1",
        params![session_id, round],
    )?;
    Ok(())
}

/// Menandai seluruh sesi yang masih berjalan sebagai ABANDONED.
pub fn abandon_in_progress(conn: &Connection) -> Result<usize> {
    conn.execute(
        "UPDATE game_session SET status = 'ABANDONED', finished_at = ?1
         WHERE status IN ('SETUP', 'IN_PROGRESS')",
        params![now_iso()],
    )
}

fn map_session(r: &rusqlite::Row<'_>) -> Result<SessionRow> {
    let status_s: String = r.get(1)?;
    Ok(SessionRow {
        session_id: r.get(0)?,
        status: SessionStatus::from_db_str(&status_s)
            .ok_or_else(|| crate::data::invalid_text(1, &status_s))?,
        player_count: r.get(2)?,
        word_pair_id: r.get(3)?,
        current_round: r.get(4)?,
        created_at: r.get(5)?,
        finished_at: r.get(6)?,
    })
}

const SESSION_SELECT: &str = "SELECT session_id, status, player_count, word_pair_id, current_round, created_at, finished_at FROM game_session";

pub fn get_session(conn: &Connection, session_id: &str) -> Result<Option<SessionRow>> {
    conn.query_row(
        &format!("{SESSION_SELECT} WHERE session_id = ?1"),
        params![session_id],
        map_session,
    )
    .optional()
}

pub fn latest_in_progress(conn: &Connection) -> Result<Option<SessionRow>> {
    conn.query_row(
        &format!("{SESSION_SELECT} WHERE status = 'IN_PROGRESS' ORDER BY created_at DESC, rowid DESC LIMIT 1"),
        [],
        map_session,
    )
    .optional()
}

pub fn insert_result(
    conn: &Connection,
    session_id: &str,
    winning_team: &str,
    winning_player_id: Option<&str>,
    civilian_word: &str,
    undercover_word: &str,
) -> Result<String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO game_result (result_id, session_id, winning_team, winning_player_id, civilian_word, undercover_word, completed_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, session_id, winning_team, winning_player_id, civilian_word, undercover_word, now_iso()],
    )?;
    Ok(id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryEntry {
    pub session_id: String,
    pub status: SessionStatus,
    pub created_at: String,
    pub player_count: u32,
    pub rounds: u32,
    pub winning_team: Option<String>,
    pub winner_name: Option<String>,
    pub civilian_word: String,
    pub undercover_word: String,
    pub category: String,
}

/// Riwayat sesi yang sudah selesai/ditinggalkan, terbaru dulu.
pub fn history(conn: &Connection, limit: u32) -> Result<Vec<HistoryEntry>> {
    let mut stmt = conn.prepare(
        "SELECT s.session_id, s.status, s.created_at, s.player_count, s.current_round,
                r.winning_team, wp.display_name, p.civilian_word, p.undercover_word, c.name
         FROM game_session s
         JOIN word_pair p ON p.word_pair_id = s.word_pair_id
         JOIN word_category c ON c.category_id = p.category_id
         LEFT JOIN game_result r ON r.session_id = s.session_id
         LEFT JOIN game_player wp ON wp.game_player_id = r.winning_player_id
         WHERE s.status IN ('FINISHED', 'ABANDONED')
         ORDER BY s.created_at DESC, s.rowid DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |r| {
        let status_s: String = r.get(1)?;
        Ok(HistoryEntry {
            session_id: r.get(0)?,
            status: SessionStatus::from_db_str(&status_s)
                .ok_or_else(|| crate::data::invalid_text(1, &status_s))?,
            created_at: r.get(2)?,
            player_count: r.get(3)?,
            rounds: r.get(4)?,
            winning_team: r.get(5)?,
            winner_name: r.get(6)?,
            civilian_word: r.get(7)?,
            undercover_word: r.get(8)?,
            category: r.get(9)?,
        })
    })?;
    rows.collect()
}

pub fn clear_history(conn: &Connection) -> Result<usize> {
    // ON DELETE CASCADE menghapus pemain, ronde, aksi, suara, eliminasi, dan hasil.
    conn.execute(
        "DELETE FROM game_session WHERE status IN ('FINISHED', 'ABANDONED')",
        [],
    )
}
