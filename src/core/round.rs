//! Transisi antar ronde.

use super::game::{Game, GamePhase};

impl Game {
    /// Menutup ronde: cek kemenangan, lalu siapkan ronde berikutnya jika belum selesai.
    pub(crate) fn finish_round(&mut self) {
        if self.check_victory().is_some() {
            return;
        }
        self.round += 1;
        self.protected_player = None;
        self.investigated_player = None;
        self.investigation_result = None;
        self.revote_used = false;
        self.votes.clear();
        self.phase = GamePhase::Discussion;
        self.shuffle_speaking_order();
    }
}
