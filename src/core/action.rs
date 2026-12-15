//! Aksi role khusus: Doctor dan Detective.

use super::game::{Game, GameError, GamePhase};
use super::model::PlayerId;
use super::role::Role;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    DoctorProtect,
    DetectiveInvestigate,
}

impl ActionType {
    pub fn as_db_str(self) -> &'static str {
        match self {
            ActionType::DoctorProtect => "DOCTOR_PROTECT",
            ActionType::DetectiveInvestigate => "DETECTIVE_INVESTIGATE",
        }
    }
}

impl Game {
    /// Target yang boleh dipilih Doctor/Detective: pemain hidup selain dirinya.
    pub fn action_targets(&self, actor: PlayerId) -> Vec<PlayerId> {
        self.alive_players()
            .into_iter()
            .filter(|id| *id != actor)
            .collect()
    }

    /// Doctor melindungi satu pemain hidup lain dari eliminasi voting ronde ini.
    /// (DDL `player_action` melarang aktor = target, jadi Doctor tidak bisa melindungi diri sendiri.)
    pub fn doctor_protect(&mut self, doctor: PlayerId, target: PlayerId) -> Result<(), GameError> {
        if self.phase != GamePhase::DoctorAction {
            return Err(GameError::InvalidPhase);
        }
        let d = self.player(doctor)?;
        if !d.alive || d.role != Role::Doctor {
            return Err(GameError::InvalidTarget);
        }
        if self.protected_player.is_some() {
            return Err(GameError::AlreadyActed);
        }
        if target == doctor {
            return Err(GameError::InvalidTarget);
        }
        if !self.player(target)?.alive {
            return Err(GameError::PlayerDead);
        }
        self.protected_player = Some(target);
        self.phase = self.phase_after(GamePhase::DoctorAction);
        Ok(())
    }

    pub fn skip_doctor_action(&mut self) -> Result<(), GameError> {
        if self.phase != GamePhase::DoctorAction {
            return Err(GameError::InvalidPhase);
        }
        self.phase = self.phase_after(GamePhase::DoctorAction);
        Ok(())
    }

    /// Detective memeriksa role tepat satu pemain hidup lain. Hasil hanya untuk layar privat.
    pub fn detective_investigate(
        &mut self,
        detective: PlayerId,
        target: PlayerId,
    ) -> Result<Role, GameError> {
        if self.phase != GamePhase::DetectiveAction {
            return Err(GameError::InvalidPhase);
        }
        let d = self.player(detective)?;
        if !d.alive || d.role != Role::Detective {
            return Err(GameError::InvalidTarget);
        }
        if self.investigated_player.is_some() {
            return Err(GameError::AlreadyActed);
        }
        if target == detective {
            return Err(GameError::InvalidTarget);
        }
        let t = self.player(target)?;
        if !t.alive {
            return Err(GameError::PlayerDead);
        }
        let role = t.role;
        self.investigated_player = Some(target);
        self.investigation_result = Some(role);
        self.phase = GamePhase::Voting;
        Ok(role)
    }

    pub fn skip_detective_action(&mut self) -> Result<(), GameError> {
        if self.phase != GamePhase::DetectiveAction {
            return Err(GameError::InvalidPhase);
        }
        self.phase = GamePhase::Voting;
        Ok(())
    }
}
