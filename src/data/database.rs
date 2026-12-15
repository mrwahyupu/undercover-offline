//! Koneksi SQLite lokal. Tidak ada sinkronisasi atau akses jaringan.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, Result};

use super::migrations;
use super::repositories::word_repository;
use crate::core::WordSet;

pub const DB_FILE_NAME: &str = "undercover.db";

pub struct Database {
    pub conn: Connection,
    /// `None` jika database berjalan di memori (fallback saat file tidak bisa dibuat).
    pub path: Option<PathBuf>,
}

impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let conn = Connection::open(path)?;
        Self::init(conn, Some(path.to_path_buf()))
    }

    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?, None)
    }

    fn init(mut conn: Connection, path: Option<PathBuf>) -> Result<Self> {
        conn.pragma_update(None, "foreign_keys", "ON")?;
        // Android tidak selalu punya direktori temp yang bisa ditulis.
        conn.pragma_update(None, "temp_store", "MEMORY")?;
        if path.is_some() {
            // journal_mode mengembalikan baris, jadi gunakan query_row.
            let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
        }
        migrations::run(&mut conn)?;
        let tx = conn.transaction()?;
        word_repository::seed_pairs(&tx, &WordSet::default().pairs)?;
        tx.commit()?;
        Ok(Self { conn, path })
    }

    /// Membuka database di lokasi kandidat pertama yang berhasil;
    /// jika semuanya gagal, memakai database di memori agar game tetap bisa dimainkan.
    pub fn open_first(candidates: &[PathBuf]) -> Self {
        for path in candidates {
            if let Ok(db) = Self::open(path) {
                return db;
            }
        }
        Self::open_in_memory().expect("SQLite in-memory harus tersedia")
    }

    pub fn is_persistent(&self) -> bool {
        self.path.is_some()
    }
}
