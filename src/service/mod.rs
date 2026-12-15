//! Menghubungkan game engine (memori) dengan SQLite lokal.
//!
//! Setiap aksi gameplay dijalankan pada engine lalu disimpan dalam satu transaksi.
//! Jika penyimpanan gagal, permainan tetap berjalan di memori dan `warning` diisi
//! (tanpa memuat kata rahasia atau hasil investigasi).

use rusqlite::{Connection, Result as SqlResult};

use crate::core::{
    ActionType, Game, GameConfig, GameError, GamePhase, GameResult, PlayerId, Role, VoteOutcome,
};
use crate::data::repositories::session_repository::SessionStatus;
use crate::data::repositories::{
    player_repository, round_repository, session_repository, statistics_repository, word_repository,
};
use crate::data::Database;

#[derive(Debug)]
pub enum ServiceError {
    Game(GameError),
    Db(rusqlite::Error),
}

impl std::fmt::Display for ServiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ServiceError::Game(e) => write!(f, "{e}"),
            ServiceError::Db(e) => write!(f, "Database lokal: {e}"),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<GameError> for ServiceError {
    fn from(e: GameError) -> Self {
        ServiceError::Game(e)
    }
}

impl From<rusqlite::Error> for ServiceError {
    fn from(e: rusqlite::Error) -> Self {
        ServiceError::Db(e)
    }
}

/// Snapshot kecil sebelum aksi, dipakai untuk menutup ronde lama dengan benar.
#[derive(Clone, Copy)]
struct Before {
    round: u32,
    phase: GamePhase,
    revote_used: bool,
}

pub struct GameSession {
    pub game: Game,
    pub session_id: String,
    /// `game_player_id` per `PlayerId`.
    pub player_ids: Vec<String>,
    pub current_round_id: String,
    result_saved: bool,
    /// Pesan jika penyimpanan lokal gagal (game tetap berjalan).
    pub warning: Option<String>,
}

impl GameSession {
    /// Memulai sesi baru: pilih kata dari katalog aktif, bagi role, simpan sesi + pemain + ronde 1.
    pub fn start(
        db: &mut Database,
        names: Vec<String>,
        config: GameConfig,
        category_id: Option<&str>,
    ) -> Result<Self, ServiceError> {
        config
            .validate(names.len())
            .map_err(GameError::InvalidConfig)?;
        let pair = word_repository::random_enabled_pair(&db.conn, category_id)?
            .ok_or(GameError::EmptyWordSet)?;
        let game = Game::with_pair(names, config, pair)?;
        Self::create(db, game)
    }

    /// Menyimpan game yang sudah dibuat sebagai sesi baru.
    pub fn create(db: &mut Database, game: Game) -> Result<Self, ServiceError> {
        let tx = db.conn.transaction()?;
        session_repository::abandon_in_progress(&tx)?;
        word_repository::insert_pair(&tx, &game.word_pair)?;
        let pair_id = if game.word_pair.id.is_empty() {
            game.word_pair.stable_id()
        } else {
            game.word_pair.id.clone()
        };
        let session_id = session_repository::insert_session(
            &tx,
            game.players.len(),
            &pair_id,
            SessionStatus::InProgress,
        )?;
        let player_ids = player_repository::insert_players(&tx, &session_id, &game.players)?;
        let round_id = round_repository::insert_round(&tx, &session_id, game.round, game.phase)?;
        tx.commit()?;
        Ok(Self {
            game,
            session_id,
            player_ids,
            current_round_id: round_id,
            result_saved: false,
            warning: None,
        })
    }

    /// Memulihkan sesi IN_PROGRESS terakhir (jika ada).
    pub fn resume(db: &mut Database) -> Result<Option<Self>, ServiceError> {
        let conn = &db.conn;
        let Some(session) = session_repository::latest_in_progress(conn)? else {
            return Ok(None);
        };
        let Some(pair) = word_repository::get_pair(conn, &session.word_pair_id)? else {
            return Ok(None);
        };
        let rows = player_repository::load_players(conn, &session.session_id)?;
        let Some(round) =
            round_repository::get_round(conn, &session.session_id, session.current_round)?
        else {
            return Ok(None);
        };
        let player_ids: Vec<String> = rows.iter().map(|(id, _)| id.clone()).collect();
        let players: Vec<_> = rows.into_iter().map(|(_, p)| p).collect();
        let names = players.iter().map(|p| p.name.clone()).collect();
        let roles = players.iter().map(|p| p.role).collect();
        let mut game = Game::with_roles(names, roles, pair)?;
        game.players = players;
        game.round = round.round_number;
        game.revote_used = round.revote_used;
        game.phase = round.phase;

        let index_of = |gid: &str| player_ids.iter().position(|x| x == gid);
        for action in round_repository::actions_for_round(conn, &round.round_id)? {
            let Some(target) = index_of(&action.target_player_id) else {
                continue;
            };
            if action.action_type == ActionType::DoctorProtect.as_db_str() {
                game.protected_player = Some(target);
            } else if action.action_type == ActionType::DetectiveInvestigate.as_db_str() {
                game.investigated_player = Some(target);
                game.investigation_result = action.result_role;
            }
        }
        if game.phase == GamePhase::MrWhiteGuess {
            game.pending_mr_white = round_repository::pending_mr_white(conn, &round.round_id)?
                .and_then(|gid| index_of(&gid));
            if game.pending_mr_white.is_none() {
                game.phase = GamePhase::Discussion;
            }
        }
        if game.phase == GamePhase::Finished {
            return Ok(None);
        }
        game.shuffle_speaking_order();
        Ok(Some(Self {
            game,
            session_id: session.session_id,
            player_ids,
            current_round_id: round.round_id,
            result_saved: false,
            warning: None,
        }))
    }

    fn before(&self) -> Before {
        Before {
            round: self.game.round,
            phase: self.game.phase,
            revote_used: self.game.revote_used,
        }
    }

    fn report(&mut self, res: SqlResult<()>) {
        if let Err(e) = res {
            self.warning = Some(format!("Gagal menyimpan ke database lokal: {e}"));
        }
    }

    /// Menyinkronkan ronde, status pemain, hasil, dan statistik setelah aksi engine.
    fn sync(&mut self, conn: &Connection, before: Before) -> SqlResult<()> {
        let g = &self.game;
        if g.round != before.round {
            round_repository::close_round(
                conn,
                &self.current_round_id,
                before.phase,
                before.revote_used,
            )?;
            self.current_round_id =
                round_repository::insert_round(conn, &self.session_id, g.round, g.phase)?;
            session_repository::set_current_round(conn, &self.session_id, g.round)?;
        } else if g.phase == GamePhase::Finished {
            round_repository::close_round(
                conn,
                &self.current_round_id,
                GamePhase::Finished,
                g.revote_used,
            )?;
        } else {
            round_repository::update_round(conn, &self.current_round_id, g.phase, g.revote_used)?;
        }
        for (p, gid) in g.players.iter().zip(&self.player_ids) {
            player_repository::update_state(conn, gid, p.alive, p.score)?;
        }
        if let (Some(result), false) = (&g.result, self.result_saved) {
            let winner = match result {
                GameResult::MrWhite(id) => self.player_ids.get(*id).map(String::as_str),
                _ => None,
            };
            session_repository::insert_result(
                conn,
                &self.session_id,
                result.as_db_str(),
                winner,
                &g.word_pair.civilian,
                &g.word_pair.undercover,
            )?;
            session_repository::set_status(conn, &self.session_id, SessionStatus::Finished)?;
            statistics_repository::record_game(conn, &g.players, result)?;
            self.result_saved = true;
        }
        Ok(())
    }

    /// Jalankan `op` pada salinan game; jika sukses, simpan dalam satu transaksi.
    fn apply<T>(
        &mut self,
        db: &mut Database,
        op: impl FnOnce(&mut Game) -> Result<T, GameError>,
        persist: impl FnOnce(&Self, &Connection, &T) -> SqlResult<()>,
    ) -> Result<T, GameError> {
        let before = self.before();
        let mut next = self.game.clone();
        let value = op(&mut next)?;
        self.game = next;
        let prev_round_id = self.current_round_id.clone();
        let prev_saved = self.result_saved;
        let res = (|| {
            let tx = db.conn.transaction()?;
            // Aksi dicatat pada ronde tempat aksi terjadi (sebelum ronde berganti).
            persist(self, &tx, &value)?;
            self.sync(&tx, before)?;
            tx.commit()
        })();
        if res.is_err() {
            // Transaksi di-rollback; ID ronde/flag dikembalikan agar konsisten dengan DB.
            self.current_round_id = prev_round_id;
            self.result_saved = prev_saved;
        }
        self.report(res);
        Ok(value)
    }

    pub fn reveal_role(
        &mut self,
        db: &mut Database,
        id: PlayerId,
    ) -> Result<(Role, Option<String>), GameError> {
        self.apply(db, |g| g.reveal_role(id), |_, _, _| Ok(()))
    }

    pub fn end_discussion(&mut self, db: &mut Database) -> Result<GamePhase, GameError> {
        self.apply(db, Game::end_discussion, |_, _, _| Ok(()))
    }

    pub fn doctor_protect(
        &mut self,
        db: &mut Database,
        doctor: PlayerId,
        target: PlayerId,
    ) -> Result<(), GameError> {
        self.apply(
            db,
            |g| g.doctor_protect(doctor, target),
            |s, conn, _| {
                round_repository::insert_action(
                    conn,
                    &s.current_round_id,
                    &s.player_ids[doctor],
                    &s.player_ids[target],
                    ActionType::DoctorProtect,
                    None,
                )
                .map(|_| ())
            },
        )
    }

    pub fn skip_doctor_action(&mut self, db: &mut Database) -> Result<(), GameError> {
        self.apply(db, Game::skip_doctor_action, |_, _, _| Ok(()))
    }

    pub fn detective_investigate(
        &mut self,
        db: &mut Database,
        detective: PlayerId,
        target: PlayerId,
    ) -> Result<Role, GameError> {
        self.apply(
            db,
            |g| g.detective_investigate(detective, target),
            |s, conn, role| {
                round_repository::insert_action(
                    conn,
                    &s.current_round_id,
                    &s.player_ids[detective],
                    &s.player_ids[target],
                    ActionType::DetectiveInvestigate,
                    Some(*role),
                )
                .map(|_| ())
            },
        )
    }

    pub fn skip_detective_action(&mut self, db: &mut Database) -> Result<(), GameError> {
        self.apply(db, Game::skip_detective_action, |_, _, _| Ok(()))
    }

    /// Suara disimpan di memori sampai ballot diselesaikan (lihat `resolve_votes`).
    pub fn cast_vote(&mut self, voter: PlayerId, target: PlayerId) -> Result<(), GameError> {
        self.game.cast_vote(voter, target)
    }

    /// Transaksi voting sesuai ERD bagian 6: validasi, simpan seluruh suara ballot aktif,
    /// hitung, tandai revote / eliminasi / tebakan Mr. White, cek kemenangan, commit.
    pub fn resolve_votes(&mut self, db: &mut Database) -> Result<VoteOutcome, GameError> {
        let ballot = self.game.ballot_number();
        let votes: Vec<(PlayerId, PlayerId)> =
            self.game.votes.iter().map(|(v, t)| (*v, *t)).collect();
        self.apply(db, Game::resolve_votes, move |s, conn, outcome| {
            for (voter, target) in &votes {
                round_repository::insert_vote(
                    conn,
                    &s.current_round_id,
                    &s.player_ids[*voter],
                    &s.player_ids[*target],
                    ballot,
                )?;
            }
            if let VoteOutcome::Eliminated(id) = outcome {
                round_repository::insert_elimination(
                    conn,
                    &s.current_round_id,
                    &s.player_ids[*id],
                    s.game.players[*id].role,
                )?;
            }
            Ok(())
        })
    }

    /// Mode "Buka Kartu": eliminasi langsung pemain yang dipilih kelompok (satu transaksi).
    pub fn open_card(
        &mut self,
        db: &mut Database,
        target: PlayerId,
    ) -> Result<VoteOutcome, GameError> {
        self.apply(
            db,
            |g| g.open_card(target),
            |s, conn, outcome| {
                if let VoteOutcome::Eliminated(id) = outcome {
                    round_repository::insert_elimination(
                        conn,
                        &s.current_round_id,
                        &s.player_ids[*id],
                        s.game.players[*id].role,
                    )?;
                }
                Ok(())
            },
        )
    }

    pub fn skip_elimination(&mut self, db: &mut Database) -> Result<VoteOutcome, GameError> {
        self.apply(db, Game::skip_elimination, |_, _, _| Ok(()))
    }

    pub fn mr_white_guess(
        &mut self,
        db: &mut Database,
        player: PlayerId,
        guess: &str,
    ) -> Result<bool, GameError> {
        let guess_owned = guess.trim().to_string();
        self.apply(
            db,
            |g| g.mr_white_guess(player, guess),
            move |s, conn, correct| {
                round_repository::record_mr_white_guess(
                    conn,
                    &s.current_round_id,
                    &s.player_ids[player],
                    &guess_owned,
                    *correct,
                )
            },
        )
    }

    /// Menghentikan sesi yang belum selesai.
    pub fn abandon(&mut self, db: &mut Database) {
        if self.game.is_finished() {
            return;
        }
        let res =
            session_repository::set_status(&db.conn, &self.session_id, SessionStatus::Abandoned);
        self.report(res);
    }
}

#[cfg(test)]
mod tests;
