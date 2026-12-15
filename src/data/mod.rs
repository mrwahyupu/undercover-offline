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

/// ID acak format UUID v4 (122 bit acak dari OS RNG lewat `rand`).
pub fn new_id() -> String {
    let mut b: [u8; 16] = rand::random();
    b[6] = (b[6] & 0x0f) | 0x40; // versi 4
    b[8] = (b[8] & 0x3f) | 0x80; // varian RFC 4122
    let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    )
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
