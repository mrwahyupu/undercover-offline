//! Repository per kelompok tabel. Semua fungsi menerima `&Connection`
//! sehingga bisa dipanggil di dalam `Transaction` (deref ke `Connection`).

pub mod player_repository;
pub mod round_repository;
pub mod session_repository;
pub mod statistics_repository;
pub mod word_repository;
