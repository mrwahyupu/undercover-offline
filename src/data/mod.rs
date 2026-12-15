//! Lapisan penyimpanan SQLite lokal (katalog kata, sesi, riwayat, statistik).

pub mod database;
pub mod migrations;
pub mod repositories;

pub use database::Database;

use chrono::{DateTime, Local, SecondsFormat, Utc};

/// Timestamp UTC format RFC 3339 untuk kolom `*_at`.
pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Format timestamp untuk tampilan (zona waktu perangkat).
pub fn format_local(iso: &str) -> String {
    const BULAN: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];
    match DateTime::parse_from_rfc3339(iso) {
        Ok(dt) => {
            let local = dt.with_timezone(&Local);
            use chrono::{Datelike, Timelike};
            format!(
                "{} {} {} {:02}:{:02}",
                local.day(),
                BULAN[local.month0() as usize],
                local.year(),
                local.hour(),
                local.minute()
            )
        }
        Err(_) => iso.to_string(),
    }
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Error konversi untuk nilai enum TEXT yang tidak dikenal.
pub(crate) fn invalid_text(col: usize, value: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        col,
        rusqlite::types::Type::Text,
        format!("nilai tidak dikenal: {value}").into(),
    )
}

#[cfg(test)]
mod tests;
