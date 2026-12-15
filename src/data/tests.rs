use super::repositories::{
    player_repository, session_repository, statistics_repository, word_repository,
};
use super::*;
use crate::core::{GameResult, Player, Role, WordPair, WordSet};

fn db() -> Database {
    Database::open_in_memory().unwrap()
}

fn table_names(db: &Database) -> Vec<String> {
    let mut stmt = db
        .conn
        .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
        .unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .map(|r| r.unwrap())
        .collect()
}

#[test]
fn migrations_create_all_erd_tables() {
    let db = db();
    let tables = table_names(&db);
    for t in [
        "game_player",
        "game_result",
        "game_round",
        "game_session",
        "player_action",
        "player_elimination",
        "player_stat",
        "vote",
        "word_category",
        "word_pair",
    ] {
        assert!(tables.contains(&t.to_string()), "tabel {t} tidak ada");
    }
    assert_eq!(
        migrations::schema_version(&db.conn).unwrap(),
        migrations::MIGRATIONS.len() as u32
    );
    let fk: i64 = db
        .conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
}

#[test]
fn file_database_reopens_without_duplicating_seed() {
    let path = std::env::temp_dir().join(format!("undercover-test-{}.db", new_id()));
    {
        let db = Database::open(&path).unwrap();
        assert!(db.is_persistent());
        let pairs = word_repository::list_pairs(&db.conn, None).unwrap();
        word_repository::set_pair_enabled(&db.conn, &pairs[0].pair.id, false).unwrap();
    }
    {
        let db = Database::open(&path).unwrap();
        let pairs = word_repository::list_pairs(&db.conn, None).unwrap();
        assert_eq!(pairs.len(), WordSet::default().pairs.len());
        assert_eq!(
            pairs.iter().filter(|p| !p.enabled).count(),
            1,
            "status nonaktif dipertahankan"
        );
    }
    for suffix in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
    }
}

#[test]
fn word_catalog_toggle_and_random_pick() {
    let db = db();
    let cats = word_repository::list_categories(&db.conn).unwrap();
    assert!(cats.len() >= 5);
    let hewan = cats.iter().find(|c| c.name == "Hewan").unwrap();
    assert_eq!(hewan.total, hewan.enabled);

    word_repository::set_category_enabled(&db.conn, &hewan.category_id, false).unwrap();
    assert_eq!(
        word_repository::count_enabled(&db.conn, Some(&hewan.category_id)).unwrap(),
        0
    );
    assert!(
        word_repository::random_enabled_pair(&db.conn, Some(&hewan.category_id))
            .unwrap()
            .is_none()
    );
    for _ in 0..20 {
        let p = word_repository::random_enabled_pair(&db.conn, None)
            .unwrap()
            .unwrap();
        assert_ne!(p.category, "Hewan");
    }

    let custom = WordPair::new("Kustom", "Kopi", "Teh");
    assert!(word_repository::insert_pair(&db.conn, &custom).unwrap());
    assert!(
        !word_repository::insert_pair(&db.conn, &custom).unwrap(),
        "tidak duplikat"
    );
    assert_eq!(
        word_repository::get_pair(&db.conn, &custom.id)
            .unwrap()
            .unwrap(),
        custom
    );
}

#[test]
fn ddl_constraints_are_enforced() {
    let db = db();
    // Pasangan kata identik ditolak CHECK.
    let cat = word_repository::upsert_category(&db.conn, "Uji").unwrap();
    assert!(db
        .conn
        .execute(
            "INSERT INTO word_pair VALUES ('x', ?1, 'Sama', ' sama ', 1)",
            [&cat],
        )
        .is_err());

    let pair = word_repository::random_enabled_pair(&db.conn, None)
        .unwrap()
        .unwrap();
    let sid = session_repository::insert_session(
        &db.conn,
        4,
        &pair.id,
        session_repository::SessionStatus::InProgress,
    )
    .unwrap();
    // Mr. White wajib tanpa kata.
    let bad = Player {
        id: 0,
        name: "A".into(),
        role: Role::MrWhite,
        alive: true,
        score: 0,
        secret_word: Some("x".into()),
    };
    assert!(player_repository::insert_players(&db.conn, &sid, &[bad]).is_err());
    // Jumlah pemain di luar 4-16 ditolak.
    assert!(session_repository::insert_session(
        &db.conn,
        3,
        &pair.id,
        session_repository::SessionStatus::InProgress
    )
    .is_err());
    // Foreign key word_pair.
    assert!(session_repository::insert_session(
        &db.conn,
        5,
        "tidak-ada",
        session_repository::SessionStatus::InProgress
    )
    .is_err());
}

#[test]
fn statistics_accumulate_by_normalized_name() {
    let db = db();
    let mk = |id, name: &str, role| Player {
        id,
        name: name.into(),
        role,
        alive: true,
        score: 0,
        secret_word: None,
    };
    let players = vec![
        mk(0, "Budi", Role::Undercover),
        mk(1, "Sari", Role::Civilian),
        mk(2, "Andi", Role::MrWhite),
    ];
    statistics_repository::record_game(&db.conn, &players, &GameResult::Civilian).unwrap();
    let players2 = vec![
        mk(0, " budi ", Role::Undercover),
        mk(1, "SARI", Role::Doctor),
        mk(2, "Andi", Role::MrWhite),
    ];
    statistics_repository::record_game(&db.conn, &players2, &GameResult::Undercover).unwrap();
    statistics_repository::record_game(&db.conn, &players, &GameResult::MrWhite(2)).unwrap();

    let stats = statistics_repository::list_stats(&db.conn).unwrap();
    assert_eq!(stats.len(), 3);
    let get = |n: &str| {
        stats
            .iter()
            .find(|s| statistics_repository::name_key(&s.display_name) == n)
            .unwrap()
    };
    let budi = get("budi");
    assert_eq!(
        (budi.games_played, budi.games_won, budi.undercover_wins),
        (3, 1, 1)
    );
    let sari = get("sari");
    assert_eq!(
        (sari.games_played, sari.games_won, sari.civilian_wins),
        (3, 1, 1)
    );
    let andi = get("andi");
    assert_eq!((andi.games_won, andi.mr_white_wins), (1, 1));
}

#[test]
fn time_helpers() {
    let iso = now_iso();
    assert!(iso.ends_with('Z'));
    assert!(format_local(&iso).contains(' '));
    assert_eq!(format_local("bukan tanggal"), "bukan tanggal");
}

#[test]
fn ids_are_uuid_v4_shaped_and_unique() {
    let a = new_id();
    assert_eq!(a.len(), 36);
    assert_eq!(&a[14..15], "4");
    assert!(matches!(&a[19..20], "8" | "9" | "a" | "b"));
    assert_ne!(a, new_id());
}

#[test]
fn utc_roundtrip() {
    for secs in [0i64, 951_782_400, 1_765_765_000, 4_102_444_799] {
        let iso = format_utc(secs);
        assert_eq!(parse_utc(&iso), Some(secs), "{iso}");
    }
    assert_eq!(format_utc(1_765_765_000), "2025-12-15T02:16:40Z");
    assert_eq!(parse_utc("2026-13-01T00:00:00Z"), None);
}
