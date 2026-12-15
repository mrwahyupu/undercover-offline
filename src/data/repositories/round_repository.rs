//! Tabel `game_round`, `player_action`, `vote`, dan `player_elimination`.

use rusqlite::{params, Connection, OptionalExtension, Result};

use crate::core::{ActionType, GamePhase, Role};
use crate::data::{invalid_text, new_id, now_iso};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundRow {
    pub round_id: String,
    pub round_number: u32,
    pub phase: GamePhase,
    pub revote_used: bool,
}

pub fn insert_round(
    conn: &Connection,
    session_id: &str,
    number: u32,
    phase: GamePhase,
) -> Result<String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO game_round (round_id, session_id, round_number, phase, revote_used, started_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5)",
        params![id, session_id, number, phase.as_db_str(), now_iso()],
    )?;
    Ok(id)
}

pub fn update_round(
    conn: &Connection,
    round_id: &str,
    phase: GamePhase,
    revote_used: bool,
) -> Result<()> {
    conn.execute(
        "UPDATE game_round SET phase = ?2, revote_used = ?3 WHERE round_id = ?1",
        params![round_id, phase.as_db_str(), revote_used],
    )?;
    Ok(())
}

pub fn close_round(
    conn: &Connection,
    round_id: &str,
    phase: GamePhase,
    revote_used: bool,
) -> Result<()> {
    conn.execute(
        "UPDATE game_round SET phase = ?2, revote_used = ?3, ended_at = COALESCE(ended_at, ?4) WHERE round_id = ?1",
        params![round_id, phase.as_db_str(), revote_used, now_iso()],
    )?;
    Ok(())
}

pub fn get_round(conn: &Connection, session_id: &str, number: u32) -> Result<Option<RoundRow>> {
    conn.query_row(
        "SELECT round_id, round_number, phase, revote_used FROM game_round
         WHERE session_id = ?1 AND round_number = ?2",
        params![session_id, number],
        |r| {
            let phase_s: String = r.get(2)?;
            Ok(RoundRow {
                round_id: r.get(0)?,
                round_number: r.get(1)?,
                phase: GamePhase::from_db_str(&phase_s).ok_or_else(|| invalid_text(2, &phase_s))?,
                revote_used: r.get(3)?,
            })
        },
    )
    .optional()
}

pub fn count_rounds(conn: &Connection, session_id: &str) -> Result<u32> {
    conn.query_row(
        "SELECT COUNT(*) FROM game_round WHERE session_id = ?1",
        params![session_id],
        |r| r.get(0),
    )
}

pub fn insert_action(
    conn: &Connection,
    round_id: &str,
    actor: &str,
    target: &str,
    action: ActionType,
    result_role: Option<Role>,
) -> Result<String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO player_action (action_id, round_id, actor_player_id, target_player_id, action_type, result_role, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![id, round_id, actor, target, action.as_db_str(), result_role.map(Role::as_db_str), now_iso()],
    )?;
    Ok(id)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRow {
    pub actor_player_id: String,
    pub target_player_id: String,
    pub action_type: String,
    pub result_role: Option<Role>,
}

pub fn actions_for_round(conn: &Connection, round_id: &str) -> Result<Vec<ActionRow>> {
    let mut stmt = conn.prepare(
        "SELECT actor_player_id, target_player_id, action_type, result_role
         FROM player_action WHERE round_id = ?1 ORDER BY created_at, rowid",
    )?;
    let rows = stmt.query_map(params![round_id], |r| {
        let role: Option<String> = r.get(3)?;
        Ok(ActionRow {
            actor_player_id: r.get(0)?,
            target_player_id: r.get(1)?,
            action_type: r.get(2)?,
            result_role: role.as_deref().and_then(Role::from_db_str),
        })
    })?;
    rows.collect()
}

pub fn insert_vote(
    conn: &Connection,
    round_id: &str,
    voter: &str,
    target: &str,
    ballot: u8,
) -> Result<()> {
    conn.execute(
        "INSERT INTO vote (vote_id, round_id, voter_player_id, target_player_id, ballot_number)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![new_id(), round_id, voter, target, ballot],
    )?;
    Ok(())
}

pub fn count_votes(conn: &Connection, round_id: &str, ballot: u8) -> Result<u32> {
    conn.query_row(
        "SELECT COUNT(*) FROM vote WHERE round_id = ?1 AND ballot_number = ?2",
        params![round_id, ballot],
        |r| r.get(0),
    )
}

pub fn insert_elimination(
    conn: &Connection,
    round_id: &str,
    player_id: &str,
    role: Role,
) -> Result<String> {
    let id = new_id();
    conn.execute(
        "INSERT INTO player_elimination (elimination_id, round_id, player_id, reason, revealed_role)
         VALUES (?1, ?2, ?3, 'VOTE', ?4)",
        params![id, round_id, player_id, role.as_db_str()],
    )?;
    Ok(id)
}

pub fn record_mr_white_guess(
    conn: &Connection,
    round_id: &str,
    player_id: &str,
    guess: &str,
    correct: bool,
) -> Result<()> {
    conn.execute(
        "UPDATE player_elimination SET mr_white_guess = ?3, mr_white_guess_correct = ?4
         WHERE round_id = ?1 AND player_id = ?2",
        params![round_id, player_id, guess, correct],
    )?;
    Ok(())
}

/// Mr. White yang tereliminasi pada ronde ini dan belum menebak.
pub fn pending_mr_white(conn: &Connection, round_id: &str) -> Result<Option<String>> {
    conn.query_row(
        "SELECT player_id FROM player_elimination
         WHERE round_id = ?1 AND revealed_role = 'MR_WHITE' AND mr_white_guess_correct IS NULL",
        params![round_id],
        |r| r.get(0),
    )
    .optional()
}
