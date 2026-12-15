//! State utama permainan (berjalan di memori, terpisah dari UI dan database).

use rand::seq::SliceRandom;
use rand::thread_rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use super::model::{GameConfig, Player, PlayerId};
use super::role::Role;
use super::words::{WordPair, WordSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GamePhase {
    Reveal,
    Discussion,
    DoctorAction,
    DetectiveAction,
    Voting,
    Revote,
    MrWhiteGuess,
    Finished,
}

impl GamePhase {
    pub const ALL: [GamePhase; 8] = [
        GamePhase::Reveal,
        GamePhase::Discussion,
        GamePhase::DoctorAction,
        GamePhase::DetectiveAction,
        GamePhase::Voting,
        GamePhase::Revote,
        GamePhase::MrWhiteGuess,
        GamePhase::Finished,
    ];

    pub fn as_db_str(self) -> &'static str {
        match self {
            GamePhase::Reveal => "REVEAL",
            GamePhase::Discussion => "DISCUSSION",
            GamePhase::DoctorAction => "DOCTOR_ACTION",
            GamePhase::DetectiveAction => "DETECTIVE_ACTION",
            GamePhase::Voting => "VOTING",
            GamePhase::Revote => "REVOTE",
            GamePhase::MrWhiteGuess => "MR_WHITE_GUESS",
            GamePhase::Finished => "FINISHED",
        }
    }

    pub fn from_db_str(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.as_db_str() == s)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameResult {
    Civilian,
    Undercover,
    MrWhite(PlayerId),
}

impl GameResult {
    pub fn as_db_str(&self) -> &'static str {
        match self {
            GameResult::Civilian => "CIVILIAN",
            GameResult::Undercover => "UNDERCOVER",
            GameResult::MrWhite(_) => "MR_WHITE",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            GameResult::Civilian => "TIM CIVILIAN MENANG",
            GameResult::Undercover => "UNDERCOVER MENANG",
            GameResult::MrWhite(_) => "MR. WHITE MENANG",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    InvalidConfig(String),
    InvalidPhase,
    UnknownPlayer,
    PlayerDead,
    InvalidTarget,
    AlreadyActed,
    NotAllowedToVote,
    MissingVotes,
    EmptyWordSet,
    NoPendingMrWhite,
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            GameError::InvalidConfig(m) => m.as_str(),
            GameError::InvalidPhase => "Aksi tidak valid pada fase ini.",
            GameError::UnknownPlayer => "Pemain tidak ditemukan.",
            GameError::PlayerDead => "Pemain sudah tereliminasi.",
            GameError::InvalidTarget => "Target tidak valid.",
            GameError::AlreadyActed => "Aksi sudah dilakukan.",
            GameError::NotAllowedToVote => "Pemain ini tidak boleh memilih.",
            GameError::MissingVotes => "Belum semua pemain memberikan suara.",
            GameError::EmptyWordSet => "Tidak ada pasangan kata yang aktif.",
            GameError::NoPendingMrWhite => "Tidak ada Mr. White yang menunggu tebakan.",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for GameError {}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub players: Vec<Player>,
    pub word_pair: WordPair,
    pub round: u32,
    pub phase: GamePhase,
    pub result: Option<GameResult>,
    pub protected_player: Option<PlayerId>,
    pub investigated_player: Option<PlayerId>,
    pub investigation_result: Option<Role>,
    pub pending_mr_white: Option<PlayerId>,
    pub mr_white_guess: Option<(String, bool)>,
    pub last_eliminated: Option<PlayerId>,
    pub revote_used: bool,
    /// Suara ballot aktif: pemilih -> target.
    pub votes: BTreeMap<PlayerId, PlayerId>,
    /// Rekap suara ballot terakhir yang sudah diselesaikan (untuk layar hasil).
    pub last_tally: Vec<(PlayerId, usize)>,
    pub revealed_players: BTreeSet<PlayerId>,
    /// Urutan giliran bicara ronde ini (diacak setiap ronde, Mr. White tidak pernah pertama).
    #[serde(default)]
    pub speaking_order: Vec<PlayerId>,
}

impl Game {
    /// Membuat permainan baru dengan role diacak.
    pub fn new(
        names: Vec<String>,
        config: GameConfig,
        word_set: &WordSet,
    ) -> Result<Self, GameError> {
        let pair = word_set.random_pair().ok_or(GameError::EmptyWordSet)?;
        Self::with_pair(names, config, pair)
    }

    /// Membuat permainan baru dengan pasangan kata yang sudah dipilih.
    pub fn with_pair(
        names: Vec<String>,
        config: GameConfig,
        pair: WordPair,
    ) -> Result<Self, GameError> {
        config
            .validate(names.len())
            .map_err(GameError::InvalidConfig)?;
        let mut roles = Vec::with_capacity(names.len());
        roles.extend(std::iter::repeat_n(
            Role::Undercover,
            config.undercover_count,
        ));
        roles.extend(std::iter::repeat_n(Role::MrWhite, config.mr_white_count));
        roles.extend(std::iter::repeat_n(Role::Doctor, config.doctor_count));
        roles.extend(std::iter::repeat_n(Role::Detective, config.detective_count));
        roles.extend(std::iter::repeat_n(
            Role::Civilian,
            names.len() - roles.len(),
        ));
        roles.shuffle(&mut thread_rng());
        Self::with_roles(names, roles, pair)
    }

    /// Membuat permainan dengan role yang ditentukan (dipakai test dan pemulihan sesi).
    pub fn with_roles(
        names: Vec<String>,
        roles: Vec<Role>,
        pair: WordPair,
    ) -> Result<Self, GameError> {
        if names.len() != roles.len() {
            return Err(GameError::InvalidConfig(
                "Jumlah nama dan role berbeda.".into(),
            ));
        }
        let config = GameConfig {
            undercover_count: roles.iter().filter(|r| **r == Role::Undercover).count(),
            mr_white_count: roles.iter().filter(|r| **r == Role::MrWhite).count(),
            doctor_count: roles.iter().filter(|r| **r == Role::Doctor).count(),
            detective_count: roles.iter().filter(|r| **r == Role::Detective).count(),
        };
        config
            .validate(names.len())
            .map_err(GameError::InvalidConfig)?;
        if !pair.is_valid() {
            return Err(GameError::EmptyWordSet);
        }

        let players = names
            .into_iter()
            .zip(roles)
            .enumerate()
            .map(|(id, (name, role))| Player {
                id,
                name: name.trim().to_string(),
                role,
                alive: true,
                score: 0,
                secret_word: secret_word_for(role, &pair),
            })
            .collect();

        Ok(Self {
            players,
            word_pair: pair,
            round: 1,
            phase: GamePhase::Reveal,
            result: None,
            protected_player: None,
            investigated_player: None,
            investigation_result: None,
            pending_mr_white: None,
            mr_white_guess: None,
            last_eliminated: None,
            revote_used: false,
            votes: BTreeMap::new(),
            last_tally: Vec::new(),
            revealed_players: BTreeSet::new(),
            speaking_order: Vec::new(),
        })
    }

    pub fn player(&self, id: PlayerId) -> Result<&Player, GameError> {
        self.players.get(id).ok_or(GameError::UnknownPlayer)
    }

    pub fn alive_players(&self) -> Vec<PlayerId> {
        self.players
            .iter()
            .filter(|p| p.alive)
            .map(|p| p.id)
            .collect()
    }

    pub fn alive_with_role(&self, role: Role) -> Option<PlayerId> {
        self.players
            .iter()
            .find(|p| p.alive && p.role == role)
            .map(|p| p.id)
    }

    pub fn is_finished(&self) -> bool {
        self.phase == GamePhase::Finished
    }

    /// Reveal privat untuk satu pemain. Fase pindah ke Discussion setelah semua melihat.
    pub fn reveal_role(&mut self, id: PlayerId) -> Result<(Role, Option<String>), GameError> {
        if self.phase != GamePhase::Reveal {
            return Err(GameError::InvalidPhase);
        }
        let p = self.player(id)?;
        if !p.alive {
            return Err(GameError::PlayerDead);
        }
        let answer = (p.role, p.secret_word.clone());
        self.revealed_players.insert(id);
        if self.revealed_players.len() == self.players.len() {
            self.phase = GamePhase::Discussion;
            self.shuffle_speaking_order();
        }
        Ok(answer)
    }

    /// Mengacak urutan giliran bicara pemain hidup. Mr. White (yang tidak punya kata)
    /// tidak pernah mendapat giliran pertama, selama masih ada pemain lain.
    pub fn shuffle_speaking_order(&mut self) {
        let mut order = self.alive_players();
        order.shuffle(&mut thread_rng());
        if let Some(pos) = order
            .iter()
            .position(|id| self.players[*id].role != Role::MrWhite)
        {
            order.swap(0, pos);
        }
        self.speaking_order = order;
    }

    /// Mengakhiri diskusi dan masuk ke aksi role (Doctor -> Detective) lalu voting.
    pub fn end_discussion(&mut self) -> Result<GamePhase, GameError> {
        if self.phase != GamePhase::Discussion {
            return Err(GameError::InvalidPhase);
        }
        self.phase = self.phase_after(GamePhase::Discussion);
        Ok(self.phase)
    }

    /// Fase berikutnya dalam urutan Discussion -> Doctor -> Detective -> Voting,
    /// melewati aksi yang role-nya sudah tidak hidup.
    pub(crate) fn phase_after(&self, current: GamePhase) -> GamePhase {
        let doctor = self.alive_with_role(Role::Doctor).is_some();
        let detective = self.alive_with_role(Role::Detective).is_some();
        match current {
            GamePhase::Discussion if doctor => GamePhase::DoctorAction,
            GamePhase::Discussion | GamePhase::DoctorAction if detective => {
                GamePhase::DetectiveAction
            }
            _ => GamePhase::Voting,
        }
    }
}

pub(crate) fn secret_word_for(role: Role, pair: &WordPair) -> Option<String> {
    if role.receives_civilian_word() {
        Some(pair.civilian.clone())
    } else if role == Role::Undercover {
        Some(pair.undercover.clone())
    } else {
        None
    }
}
