//! Model pemain dan konfigurasi permainan.

use serde::{Deserialize, Serialize};

use super::role::Role;

/// Index pemain di dalam `Game::players` (sama dengan `seat_order - 1`).
pub type PlayerId = usize;

pub const MIN_PLAYERS: usize = 4;
pub const MAX_PLAYERS: usize = 16;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub role: Role,
    pub alive: bool,
    pub score: u32,
    /// Disimpan di state lokal. UI hanya boleh menampilkannya ke pemilik.
    pub secret_word: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub undercover_count: usize,
    pub mr_white_count: usize,
    pub doctor_count: usize,
    pub detective_count: usize,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            undercover_count: 1,
            mr_white_count: 1,
            doctor_count: 0,
            detective_count: 0,
        }
    }
}

impl GameConfig {
    pub fn special_count(&self) -> usize {
        self.undercover_count + self.mr_white_count + self.doctor_count + self.detective_count
    }

    /// Konfigurasi yang disarankan untuk jumlah pemain tertentu.
    pub fn recommended(player_count: usize) -> Self {
        let undercover_count = match player_count {
            0..=6 => 1,
            7..=10 => 2,
            11..=13 => 3,
            _ => 4,
        };
        Self {
            undercover_count,
            mr_white_count: usize::from(player_count >= 5),
            doctor_count: usize::from(player_count >= 6),
            detective_count: usize::from(player_count >= 7),
        }
    }

    pub fn validate(&self, player_count: usize) -> Result<(), String> {
        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&player_count) {
            return Err(format!(
                "Jumlah pemain harus antara {MIN_PLAYERS} dan {MAX_PLAYERS}."
            ));
        }
        if self.undercover_count == 0 {
            return Err("Minimal harus ada 1 Undercover.".into());
        }
        if self.doctor_count > 1 || self.detective_count > 1 {
            return Err("Versi 1.0 mendukung maksimal 1 Doctor dan 1 Detective.".into());
        }
        if self.mr_white_count > 1 {
            return Err("Versi 1.0 mendukung maksimal 1 Mr. White.".into());
        }
        if self.special_count() >= player_count {
            return Err("Komposisi harus menyisakan minimal 1 Civilian.".into());
        }
        // Tanpa aturan ini Undercover langsung menang sebelum ronde pertama.
        if self.undercover_count * 2 >= player_count {
            return Err("Undercover harus lebih sedikit dari pemain non-Undercover.".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_limits() {
        let c = GameConfig::default();
        assert!(c.validate(3).is_err());
        assert!(c.validate(4).is_ok());
        assert!(c.validate(16).is_ok());
        assert!(c.validate(17).is_err());
    }

    #[test]
    fn rejects_bad_compositions() {
        let base = GameConfig::default();
        assert!(GameConfig {
            undercover_count: 0,
            ..base.clone()
        }
        .validate(8)
        .is_err());
        assert!(GameConfig {
            doctor_count: 2,
            ..base.clone()
        }
        .validate(8)
        .is_err());
        assert!(GameConfig {
            detective_count: 2,
            ..base.clone()
        }
        .validate(8)
        .is_err());
        assert!(GameConfig {
            mr_white_count: 2,
            ..base.clone()
        }
        .validate(8)
        .is_err());
        // 4 pemain, semua slot khusus terisi -> tidak ada Civilian.
        let full = GameConfig {
            undercover_count: 1,
            mr_white_count: 1,
            doctor_count: 1,
            detective_count: 1,
        };
        assert!(full.validate(4).is_err());
        // Undercover >= non-Undercover sejak awal.
        assert!(GameConfig {
            undercover_count: 2,
            mr_white_count: 0,
            ..base
        }
        .validate(4)
        .is_err());
    }

    #[test]
    fn recommended_is_always_valid() {
        for n in MIN_PLAYERS..=MAX_PLAYERS {
            assert!(GameConfig::recommended(n).validate(n).is_ok(), "n={n}");
        }
    }
}
