//! Voting, revote, eliminasi, dan tebakan Mr. White.

use std::collections::BTreeMap;

use super::game::{Game, GameError, GamePhase, GameResult};
use super::model::PlayerId;
use super::role::Role;
use super::words::normalize_word;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VoteOutcome {
    /// Pemain tereliminasi.
    Eliminated(PlayerId),
    /// Seri pada ballot pertama: revote dimulai.
    TieRevote(Vec<PlayerId>),
    /// Seri pada revote: tidak ada eliminasi.
    TieNoElimination(Vec<PlayerId>),
    /// Target suara terbanyak dilindungi Doctor.
    Protected(PlayerId),
    /// Tidak ada suara sah.
    NoVotes,
    /// Kelompok memutuskan tidak mengeluarkan siapa pun ronde ini.
    Skipped,
}

impl Game {
    /// Nomor ballot aktif: 1 = voting pertama, 2 = revote.
    pub fn ballot_number(&self) -> u8 {
        if self.phase == GamePhase::Revote {
            2
        } else {
            1
        }
    }

    /// Pemain hidup selain Mr. White yang memberi suara.
    pub fn can_vote(&self, id: PlayerId) -> bool {
        self.players
            .get(id)
            .is_some_and(|p| p.alive && p.role != Role::MrWhite)
    }

    pub fn eligible_voters(&self) -> Vec<PlayerId> {
        self.alive_players()
            .into_iter()
            .filter(|id| self.can_vote(*id))
            .collect()
    }

    pub fn vote_targets(&self, voter: PlayerId) -> Vec<PlayerId> {
        self.alive_players()
            .into_iter()
            .filter(|id| *id != voter)
            .collect()
    }

    pub fn all_votes_cast(&self) -> bool {
        self.eligible_voters()
            .iter()
            .all(|v| self.votes.contains_key(v))
    }

    pub fn cast_vote(&mut self, voter: PlayerId, target: PlayerId) -> Result<(), GameError> {
        if !matches!(self.phase, GamePhase::Voting | GamePhase::Revote) {
            return Err(GameError::InvalidPhase);
        }
        if !self.player(voter)?.alive {
            return Err(GameError::PlayerDead);
        }
        if !self.can_vote(voter) {
            return Err(GameError::NotAllowedToVote);
        }
        if voter == target || !self.player(target)?.alive {
            return Err(GameError::InvalidTarget);
        }
        if self.votes.contains_key(&voter) {
            return Err(GameError::AlreadyActed);
        }
        self.votes.insert(voter, target);
        Ok(())
    }

    /// Menghitung ballot aktif sesuai aturan:
    /// seri pertama -> revote, seri kedua -> tanpa eliminasi,
    /// target terlindungi -> tanpa eliminasi, Mr. White tereliminasi -> fase tebakan.
    pub fn resolve_votes(&mut self) -> Result<VoteOutcome, GameError> {
        if !matches!(self.phase, GamePhase::Voting | GamePhase::Revote) {
            return Err(GameError::InvalidPhase);
        }
        if !self.all_votes_cast() {
            return Err(GameError::MissingVotes);
        }

        let mut counts: BTreeMap<PlayerId, usize> = BTreeMap::new();
        for target in self.votes.values() {
            *counts.entry(*target).or_insert(0) += 1;
        }
        self.votes.clear();
        let mut tally: Vec<(PlayerId, usize)> = counts.into_iter().collect();
        tally.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        self.last_tally = tally.clone();
        self.last_eliminated = None;

        let Some(&(_, max_votes)) = tally.first() else {
            self.finish_round();
            return Ok(VoteOutcome::NoVotes);
        };
        let leaders: Vec<PlayerId> = tally
            .iter()
            .filter(|(_, c)| *c == max_votes)
            .map(|(id, _)| *id)
            .collect();

        if leaders.len() > 1 {
            if !self.revote_used {
                self.revote_used = true;
                self.phase = GamePhase::Revote;
                return Ok(VoteOutcome::TieRevote(leaders));
            }
            self.finish_round();
            return Ok(VoteOutcome::TieNoElimination(leaders));
        }

        Ok(self.eliminate(leaders[0]))
    }

    /// Mode "Buka Kartu": kelompok berdiskusi/memilih secara lisan, lalu pemandu
    /// langsung membuka kartu pemain yang dipilih (tanpa voting per pemain).
    /// Perlindungan Doctor, tebakan Mr. White, dan cek kemenangan tetap berlaku.
    pub fn open_card(&mut self, target: PlayerId) -> Result<VoteOutcome, GameError> {
        if !matches!(self.phase, GamePhase::Voting | GamePhase::Revote) {
            return Err(GameError::InvalidPhase);
        }
        if !self.player(target)?.alive {
            return Err(GameError::PlayerDead);
        }
        self.votes.clear();
        self.last_tally.clear();
        self.last_eliminated = None;
        Ok(self.eliminate(target))
    }

    /// Mode "Buka Kartu": tidak ada yang dikeluarkan ronde ini.
    pub fn skip_elimination(&mut self) -> Result<VoteOutcome, GameError> {
        if !matches!(self.phase, GamePhase::Voting | GamePhase::Revote) {
            return Err(GameError::InvalidPhase);
        }
        self.votes.clear();
        self.last_tally.clear();
        self.last_eliminated = None;
        self.finish_round();
        Ok(VoteOutcome::Skipped)
    }

    fn eliminate(&mut self, target: PlayerId) -> VoteOutcome {
        if self.protected_player == Some(target) {
            self.finish_round();
            return VoteOutcome::Protected(target);
        }
        self.players[target].alive = false;
        self.last_eliminated = Some(target);
        if self.players[target].role == Role::MrWhite {
            self.pending_mr_white = Some(target);
            self.phase = GamePhase::MrWhiteGuess;
        } else {
            self.finish_round();
        }
        VoteOutcome::Eliminated(target)
    }

    /// Mr. White yang tereliminasi menebak kata Civilian. Benar -> Mr. White menang.
    pub fn mr_white_guess(&mut self, player: PlayerId, guess: &str) -> Result<bool, GameError> {
        if self.phase != GamePhase::MrWhiteGuess {
            return Err(GameError::InvalidPhase);
        }
        if self.pending_mr_white != Some(player) {
            return Err(GameError::NoPendingMrWhite);
        }
        let correct = !guess.trim().is_empty()
            && normalize_word(guess) == normalize_word(&self.word_pair.civilian);
        self.pending_mr_white = None;
        self.mr_white_guess = Some((guess.trim().to_string(), correct));
        if correct {
            self.declare_result(GameResult::MrWhite(player));
        } else {
            self.finish_round();
        }
        Ok(correct)
    }
}
