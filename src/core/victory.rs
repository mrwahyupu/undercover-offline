//! Kondisi kemenangan dan skor.

use super::game::{Game, GamePhase, GameResult};
use super::model::{Player, PlayerId};
use super::role::{Role, Team};

/// Evaluasi kondisi menang dari daftar pemain (tanpa efek samping).
/// - Civilian menang jika tidak ada Undercover dan Mr. White yang hidup.
/// - Undercover menang jika Undercover hidup >= seluruh pemain non-Undercover yang hidup.
pub fn evaluate_victory(players: &[Player]) -> Option<GameResult> {
    let alive: Vec<&Player> = players.iter().filter(|p| p.alive).collect();
    let undercover = alive
        .iter()
        .filter(|p| p.role.team() == Team::Undercover)
        .count();
    let non_undercover = alive.len() - undercover;
    let mr_white_alive = alive.iter().any(|p| p.role == Role::MrWhite);

    if undercover == 0 && !mr_white_alive {
        Some(GameResult::Civilian)
    } else if undercover > 0 && undercover >= non_undercover {
        Some(GameResult::Undercover)
    } else {
        None
    }
}

/// Apakah pemain termasuk pemenang untuk hasil tertentu.
pub fn is_winner(player: &Player, result: &GameResult) -> bool {
    match result {
        GameResult::Civilian => player.role.team() == Team::Civilian,
        GameResult::Undercover => player.role.team() == Team::Undercover,
        GameResult::MrWhite(id) => player.id == *id,
    }
}

impl Game {
    pub fn check_victory(&mut self) -> Option<GameResult> {
        if self.result.is_some() {
            return self.result.clone();
        }
        if let Some(result) = evaluate_victory(&self.players) {
            self.declare_result(result);
        }
        self.result.clone()
    }

    pub fn winners(&self) -> Vec<PlayerId> {
        match &self.result {
            Some(r) => self
                .players
                .iter()
                .filter(|p| is_winner(p, r))
                .map(|p| p.id)
                .collect(),
            None => Vec::new(),
        }
    }

    /// Menetapkan hasil akhir dan memberi skor:
    /// pemenang +2, pemenang yang masih hidup +1 bonus, Mr. White yang menebak benar +3.
    pub(crate) fn declare_result(&mut self, result: GameResult) {
        for p in &mut self.players {
            if is_winner(p, &result) {
                p.score += match result {
                    GameResult::MrWhite(_) => 3,
                    _ => 2 + u32::from(p.alive),
                };
            }
        }
        self.result = Some(result);
        self.phase = GamePhase::Finished;
        self.votes.clear();
    }
}
