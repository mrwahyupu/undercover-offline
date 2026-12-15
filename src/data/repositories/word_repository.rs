//! Tabel `word_category` dan `word_pair`.

use rusqlite::{params, Connection, OptionalExtension, Result};

use crate::core::words::{category_id, WordPair};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorySummary {
    pub category_id: String,
    pub name: String,
    pub total: u32,
    pub enabled: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredPair {
    pub pair: WordPair,
    pub enabled: bool,
}

pub fn upsert_category(conn: &Connection, name: &str) -> Result<String> {
    let id = category_id(name);
    conn.execute(
        "INSERT OR IGNORE INTO word_category (category_id, name) VALUES (?1, ?2)",
        params![id, name.trim()],
    )?;
    Ok(id)
}

/// Menyimpan pasangan kata jika belum ada. Mengembalikan `true` jika baris baru dibuat.
pub fn insert_pair(conn: &Connection, pair: &WordPair) -> Result<bool> {
    let cat = upsert_category(conn, &pair.category)?;
    let id = if pair.id.is_empty() {
        pair.stable_id()
    } else {
        pair.id.clone()
    };
    let n = conn.execute(
        "INSERT OR IGNORE INTO word_pair (word_pair_id, category_id, civilian_word, undercover_word, is_enabled)
         VALUES (?1, ?2, ?3, ?4, 1)",
        params![id, cat, pair.civilian.trim(), pair.undercover.trim()],
    )?;
    Ok(n > 0)
}

/// Seed katalog bawaan (idempoten: pasangan yang dinonaktifkan pengguna tetap nonaktif).
pub fn seed_pairs(conn: &Connection, pairs: &[WordPair]) -> Result<usize> {
    let mut inserted = 0;
    for p in pairs.iter().filter(|p| p.is_valid()) {
        if insert_pair(conn, p)? {
            inserted += 1;
        }
    }
    Ok(inserted)
}

pub fn list_categories(conn: &Connection) -> Result<Vec<CategorySummary>> {
    let mut stmt = conn.prepare(
        "SELECT c.category_id, c.name, COUNT(p.word_pair_id), COALESCE(SUM(p.is_enabled), 0)
         FROM word_category c LEFT JOIN word_pair p ON p.category_id = c.category_id
         GROUP BY c.category_id ORDER BY c.name COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(CategorySummary {
            category_id: r.get(0)?,
            name: r.get(1)?,
            total: r.get(2)?,
            enabled: r.get(3)?,
        })
    })?;
    rows.collect()
}

fn map_pair(r: &rusqlite::Row<'_>) -> Result<StoredPair> {
    Ok(StoredPair {
        pair: WordPair {
            id: r.get(0)?,
            category: r.get(1)?,
            civilian: r.get(2)?,
            undercover: r.get(3)?,
        },
        enabled: r.get(4)?,
    })
}

const PAIR_SELECT: &str =
    "SELECT p.word_pair_id, c.name, p.civilian_word, p.undercover_word, p.is_enabled
     FROM word_pair p JOIN word_category c ON c.category_id = p.category_id";

pub fn list_pairs(conn: &Connection, category_id: Option<&str>) -> Result<Vec<StoredPair>> {
    let sql = format!(
        "{PAIR_SELECT} WHERE (?1 IS NULL OR p.category_id = ?1)
         ORDER BY c.name COLLATE NOCASE, p.civilian_word COLLATE NOCASE"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![category_id], map_pair)?;
    rows.collect()
}

pub fn get_pair(conn: &Connection, word_pair_id: &str) -> Result<Option<WordPair>> {
    let sql = format!("{PAIR_SELECT} WHERE p.word_pair_id = ?1");
    conn.query_row(&sql, params![word_pair_id], map_pair)
        .optional()
        .map(|o| o.map(|s| s.pair))
}

/// Memilih satu pasangan aktif secara acak (opsional per kategori).
pub fn random_enabled_pair(
    conn: &Connection,
    category_id: Option<&str>,
) -> Result<Option<WordPair>> {
    let sql = format!(
        "{PAIR_SELECT} WHERE p.is_enabled = 1 AND (?1 IS NULL OR p.category_id = ?1)
         ORDER BY RANDOM() LIMIT 1"
    );
    conn.query_row(&sql, params![category_id], map_pair)
        .optional()
        .map(|o| o.map(|s| s.pair))
}

pub fn count_enabled(conn: &Connection, category_id: Option<&str>) -> Result<u32> {
    conn.query_row(
        "SELECT COUNT(*) FROM word_pair WHERE is_enabled = 1 AND (?1 IS NULL OR category_id = ?1)",
        params![category_id],
        |r| r.get(0),
    )
}

pub fn set_pair_enabled(conn: &Connection, word_pair_id: &str, enabled: bool) -> Result<()> {
    conn.execute(
        "UPDATE word_pair SET is_enabled = ?2 WHERE word_pair_id = ?1",
        params![word_pair_id, enabled],
    )?;
    Ok(())
}

pub fn set_category_enabled(conn: &Connection, category_id: &str, enabled: bool) -> Result<()> {
    conn.execute(
        "UPDATE word_pair SET is_enabled = ?2 WHERE category_id = ?1",
        params![category_id, enabled],
    )?;
    Ok(())
}
