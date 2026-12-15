//! Migrasi skema SQLite (versi disimpan di `PRAGMA user_version`).

use rusqlite::{Connection, Result};

/// Daftar migrasi berurutan. Index + 1 = versi skema.
pub const MIGRATIONS: &[&str] = &[MIGRATION_001_INITIAL];

/// Skema awal, identik dengan DDL di `docs/ERD.md` bagian 5.
pub const MIGRATION_001_INITIAL: &str = r#"
CREATE TABLE IF NOT EXISTS word_category (
    category_id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS word_pair (
    word_pair_id TEXT PRIMARY KEY,
    category_id TEXT NOT NULL,
    civilian_word TEXT NOT NULL,
    undercover_word TEXT NOT NULL,
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    FOREIGN KEY (category_id) REFERENCES word_category(category_id),
    CHECK (lower(trim(civilian_word)) <> lower(trim(undercover_word)))
);

CREATE TABLE IF NOT EXISTS game_session (
    session_id TEXT PRIMARY KEY,
    status TEXT NOT NULL CHECK (status IN ('SETUP','IN_PROGRESS','FINISHED','ABANDONED')),
    player_count INTEGER NOT NULL CHECK (player_count BETWEEN 4 AND 16),
    word_pair_id TEXT NOT NULL,
    current_round INTEGER NOT NULL DEFAULT 1 CHECK (current_round >= 1),
    created_at TEXT NOT NULL,
    finished_at TEXT,
    FOREIGN KEY (word_pair_id) REFERENCES word_pair(word_pair_id)
);

CREATE TABLE IF NOT EXISTS game_player (
    game_player_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    seat_order INTEGER NOT NULL CHECK (seat_order BETWEEN 1 AND 16),
    display_name TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    secret_word TEXT,
    is_alive INTEGER NOT NULL DEFAULT 1 CHECK (is_alive IN (0, 1)),
    score INTEGER NOT NULL DEFAULT 0 CHECK (score >= 0),
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    UNIQUE (session_id, seat_order),
    CHECK (
        (role = 'MR_WHITE' AND secret_word IS NULL) OR
        (role <> 'MR_WHITE' AND secret_word IS NOT NULL)
    )
);

CREATE TABLE IF NOT EXISTS game_round (
    round_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    round_number INTEGER NOT NULL CHECK (round_number >= 1),
    phase TEXT NOT NULL CHECK (phase IN (
        'REVEAL','DISCUSSION','DOCTOR_ACTION','DETECTIVE_ACTION',
        'VOTING','REVOTE','MR_WHITE_GUESS','FINISHED'
    )),
    revote_used INTEGER NOT NULL DEFAULT 0 CHECK (revote_used IN (0, 1)),
    started_at TEXT NOT NULL,
    ended_at TEXT,
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    UNIQUE (session_id, round_number)
);

CREATE TABLE IF NOT EXISTS player_action (
    action_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    actor_player_id TEXT NOT NULL,
    target_player_id TEXT NOT NULL,
    action_type TEXT NOT NULL CHECK (action_type IN ('DOCTOR_PROTECT','DETECTIVE_INVESTIGATE')),
    result_role TEXT CHECK (result_role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    created_at TEXT NOT NULL,
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (actor_player_id) REFERENCES game_player(game_player_id),
    FOREIGN KEY (target_player_id) REFERENCES game_player(game_player_id),
    CHECK (actor_player_id <> target_player_id)
);

CREATE TABLE IF NOT EXISTS vote (
    vote_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    voter_player_id TEXT NOT NULL,
    target_player_id TEXT NOT NULL,
    ballot_number INTEGER NOT NULL CHECK (ballot_number IN (1, 2)),
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (voter_player_id) REFERENCES game_player(game_player_id),
    FOREIGN KEY (target_player_id) REFERENCES game_player(game_player_id),
    CHECK (voter_player_id <> target_player_id),
    UNIQUE (round_id, ballot_number, voter_player_id)
);

CREATE TABLE IF NOT EXISTS player_elimination (
    elimination_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    player_id TEXT NOT NULL,
    reason TEXT NOT NULL CHECK (reason IN ('VOTE')),
    revealed_role TEXT NOT NULL CHECK (revealed_role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    mr_white_guess TEXT,
    mr_white_guess_correct INTEGER CHECK (mr_white_guess_correct IN (0, 1)),
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (player_id) REFERENCES game_player(game_player_id),
    UNIQUE (round_id, player_id)
);

CREATE TABLE IF NOT EXISTS game_result (
    result_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL UNIQUE,
    winning_team TEXT NOT NULL CHECK (winning_team IN ('CIVILIAN','UNDERCOVER','MR_WHITE')),
    winning_player_id TEXT,
    civilian_word TEXT NOT NULL,
    undercover_word TEXT NOT NULL,
    completed_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    FOREIGN KEY (winning_player_id) REFERENCES game_player(game_player_id)
);

CREATE TABLE IF NOT EXISTS player_stat (
    stat_id TEXT PRIMARY KEY,
    player_name_key TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    games_played INTEGER NOT NULL DEFAULT 0,
    games_won INTEGER NOT NULL DEFAULT 0,
    civilian_wins INTEGER NOT NULL DEFAULT 0,
    undercover_wins INTEGER NOT NULL DEFAULT 0,
    mr_white_wins INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_game_player_session ON game_player(session_id);
CREATE INDEX IF NOT EXISTS idx_game_round_session ON game_round(session_id);
CREATE INDEX IF NOT EXISTS idx_vote_round ON vote(round_id, ballot_number);
CREATE INDEX IF NOT EXISTS idx_action_round ON player_action(round_id);
"#;

pub fn schema_version(conn: &Connection) -> Result<u32> {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
}

/// Menjalankan migrasi yang belum diterapkan, masing-masing dalam satu transaksi.
pub fn run(conn: &mut Connection) -> Result<u32> {
    let current = schema_version(conn)? as usize;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as u32)?;
        tx.commit()?;
    }
    schema_version(conn)
}
