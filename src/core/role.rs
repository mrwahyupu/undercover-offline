//! Role dan tim pemain.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    Civilian,
    Undercover,
    MrWhite,
    Doctor,
    Detective,
}

impl Role {
    pub const ALL: [Role; 5] = [
        Role::Civilian,
        Role::Undercover,
        Role::MrWhite,
        Role::Doctor,
        Role::Detective,
    ];

    /// Label yang ditampilkan di UI.
    pub fn label(self) -> &'static str {
        match self {
            Role::Civilian => "CIVILIAN",
            Role::Undercover => "UNDERCOVER",
            Role::MrWhite => "MR. WHITE",
            Role::Doctor => "DOCTOR",
            Role::Detective => "DETECTIVE",
        }
    }

    /// Nilai TEXT yang disimpan di SQLite (lihat CHECK constraint di ERD).
    pub fn as_db_str(self) -> &'static str {
        match self {
            Role::Civilian => "CIVILIAN",
            Role::Undercover => "UNDERCOVER",
            Role::MrWhite => "MR_WHITE",
            Role::Doctor => "DOCTOR",
            Role::Detective => "DETECTIVE",
        }
    }

    pub fn from_db_str(s: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|r| r.as_db_str() == s)
    }

    /// Penjelasan singkat untuk layar reveal privat.
    pub fn description(self) -> &'static str {
        match self {
            Role::Civilian => "Jelaskan katamu tanpa terlalu jelas. Hati-hati: ada Undercover yang katanya sedikit berbeda (dan ia sendiri tidak tahu), serta Mr. White yang tidak punya kata.",
            Role::Undercover => "Katamu berbeda dari Civilian. Berbaurlah dan bertahan sampai jumlahmu menyamai lawan.",
            Role::MrWhite => "Kamu tidak punya kata. Dengarkan pemain lain. Jika tereliminasi, tebak kata Civilian untuk menang.",
            Role::Doctor => "Tim Civilian. Setiap ronde kamu boleh melindungi satu pemain lain dari eliminasi voting.",
            Role::Detective => "Tim Civilian. Setiap ronde kamu boleh memeriksa role tepat satu pemain lain secara rahasia.",
        }
    }

    /// Role yang ditampilkan ke pemilik kartu saat reveal privat.
    /// Undercover tidak diberi tahu perannya: ia melihat dirinya sebagai Civilian
    /// (dengan kata Undercover) dan baru tahu saat kartunya dibuka.
    pub fn shown_to_self(self) -> Role {
        match self {
            Role::Undercover => Role::Civilian,
            other => other,
        }
    }

    pub fn team(self) -> Team {
        match self {
            Role::Undercover => Team::Undercover,
            Role::MrWhite => Team::Independent,
            Role::Civilian | Role::Doctor | Role::Detective => Team::Civilian,
        }
    }

    pub fn receives_civilian_word(self) -> bool {
        matches!(self, Role::Civilian | Role::Doctor | Role::Detective)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Team {
    Civilian,
    Undercover,
    Independent,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_roundtrip() {
        for r in Role::ALL {
            assert_eq!(Role::from_db_str(r.as_db_str()), Some(r));
        }
        assert_eq!(Role::from_db_str("X"), None);
    }

    #[test]
    fn undercover_does_not_see_own_role() {
        assert_eq!(Role::Undercover.shown_to_self(), Role::Civilian);
        for r in [Role::Civilian, Role::MrWhite, Role::Doctor, Role::Detective] {
            assert_eq!(r.shown_to_self(), r);
        }
    }

    #[test]
    fn word_and_team_mapping() {
        assert!(Role::Doctor.receives_civilian_word());
        assert!(Role::Detective.receives_civilian_word());
        assert!(!Role::Undercover.receives_civilian_word());
        assert!(!Role::MrWhite.receives_civilian_word());
        assert_eq!(Role::Doctor.team(), Team::Civilian);
        assert_eq!(Role::Detective.team(), Team::Civilian);
        assert_eq!(Role::MrWhite.team(), Team::Independent);
    }
}
