use super::*;
use crate::core::{Role::*, WordPair};

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("Pemain {}", i + 1)).collect()
}

fn session(db: &mut Database, roles: &[Role]) -> GameSession {
    let game = Game::with_roles(
        names(roles.len()),
        roles.to_vec(),
        WordPair::new("Hewan", "Kucing", "Anjing"),
    )
    .unwrap();
    let mut s = GameSession::create(db, game).unwrap();
    for id in 0..roles.len() {
        s.reveal_role(db, id).unwrap();
    }
    s
}

fn count(db: &Database, sql: &str, p: &str) -> i64 {
    db.conn.query_row(sql, [p], |r| r.get(0)).unwrap()
}

fn vote(s: &mut GameSession, pairs: &[(PlayerId, PlayerId)]) {
    for (v, t) in pairs {
        s.cast_vote(*v, *t).unwrap();
    }
}

#[test]
fn start_picks_enabled_word_and_persists_session() {
    let mut db = Database::open_in_memory().unwrap();
    let s = GameSession::start(&mut db, names(6), GameConfig::recommended(6), None).unwrap();
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM game_player WHERE session_id=?1",
            &s.session_id
        ),
        6
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM game_round WHERE session_id=?1",
            &s.session_id
        ),
        1
    );
    let status: String = db
        .conn
        .query_row(
            "SELECT status FROM game_session WHERE session_id=?1",
            [&s.session_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "IN_PROGRESS");
    assert!(GameSession::start(&mut db, names(3), GameConfig::default(), None).is_err());
}

#[test]
fn starting_new_session_abandons_previous() {
    let mut db = Database::open_in_memory().unwrap();
    let a = GameSession::start(&mut db, names(5), GameConfig::default(), None).unwrap();
    let _b = GameSession::start(&mut db, names(5), GameConfig::default(), None).unwrap();
    let status: String = db
        .conn
        .query_row(
            "SELECT status FROM game_session WHERE session_id=?1",
            [&a.session_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(status, "ABANDONED");
}

#[test]
fn full_game_with_revote_protection_and_result_is_persisted() {
    let mut db = Database::open_in_memory().unwrap();
    // 0=U 1=Doc 2=Det 3..=5 C
    let mut s = session(
        &mut db,
        &[Undercover, Doctor, Detective, Civilian, Civilian, Civilian],
    );

    // Ronde 1: Doctor melindungi 3, Detective memeriksa 0, semua memilih 3 -> terlindungi.
    s.end_discussion(&mut db).unwrap();
    s.doctor_protect(&mut db, 1, 3).unwrap();
    assert_eq!(s.detective_investigate(&mut db, 2, 0).unwrap(), Undercover);
    vote(&mut s, &[(0, 3), (1, 3), (2, 3), (3, 0), (4, 3), (5, 3)]);
    let r1 = s.current_round_id.clone();
    assert_eq!(s.resolve_votes(&mut db).unwrap(), VoteOutcome::Protected(3));
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM player_action WHERE round_id=?1",
            &r1
        ),
        2
    );
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM vote WHERE round_id=?1", &r1),
        6
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM player_elimination WHERE round_id=?1",
            &r1
        ),
        0
    );
    let result_role: String = db.conn.query_row(
        "SELECT result_role FROM player_action WHERE round_id=?1 AND action_type='DETECTIVE_INVESTIGATE'", [&r1], |r| r.get(0)).unwrap();
    assert_eq!(result_role, "UNDERCOVER");
    assert_ne!(s.current_round_id, r1);
    assert_eq!(
        count(
            &db,
            "SELECT current_round FROM game_session WHERE session_id=?1",
            &s.session_id
        ),
        2
    );

    // Ronde 2: seri -> revote -> eliminasi Undercover.
    let r2 = s.current_round_id.clone();
    s.end_discussion(&mut db).unwrap();
    s.skip_doctor_action(&mut db).unwrap();
    s.skip_detective_action(&mut db).unwrap();
    vote(&mut s, &[(0, 1), (1, 0), (2, 0), (3, 1), (4, 1), (5, 0)]);
    assert_eq!(
        s.resolve_votes(&mut db).unwrap(),
        VoteOutcome::TieRevote(vec![0, 1])
    );
    assert_eq!(
        count(
            &db,
            "SELECT revote_used FROM game_round WHERE round_id=?1",
            &r2
        ),
        1
    );
    assert_eq!(
        count(
            &db,
            "SELECT phase = 'REVOTE' FROM game_round WHERE round_id=?1",
            &r2
        ),
        1
    );
    vote(&mut s, &[(0, 1), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);
    assert_eq!(
        s.resolve_votes(&mut db).unwrap(),
        VoteOutcome::Eliminated(0)
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM vote WHERE round_id=?1 AND ballot_number=2",
            &r2
        ),
        6
    );
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM player_elimination WHERE round_id=?1",
            &r2
        ),
        1
    );
    assert_eq!(count(&db, "SELECT COUNT(*) FROM game_round WHERE round_id=?1 AND ended_at IS NOT NULL AND phase='FINISHED'", &r2), 1);

    // Hasil, status, pemain, statistik.
    assert_eq!(s.game.result, Some(GameResult::Civilian));
    assert!(s.warning.is_none(), "{:?}", s.warning);
    let team: String = db
        .conn
        .query_row(
            "SELECT winning_team FROM game_result WHERE session_id=?1",
            [&s.session_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(team, "CIVILIAN");
    assert_eq!(count(&db, "SELECT COUNT(*) FROM game_session WHERE session_id=?1 AND status='FINISHED' AND finished_at IS NOT NULL", &s.session_id), 1);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM game_player WHERE session_id=?1 AND is_alive=0",
            &s.session_id
        ),
        1
    );
    assert_eq!(
        count(
            &db,
            "SELECT SUM(games_won) FROM player_stat WHERE games_played = ?1",
            "1"
        ),
        5
    );
    let history = session_repository::history(&db.conn, 10).unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].winning_team.as_deref(), Some("CIVILIAN"));
    assert_eq!(history[0].rounds, 2);
}

#[test]
fn mr_white_guess_is_recorded() {
    let mut db = Database::open_in_memory().unwrap();
    let mut s = session(
        &mut db,
        &[Undercover, MrWhite, Civilian, Civilian, Civilian, Civilian],
    );
    s.end_discussion(&mut db).unwrap();
    vote(&mut s, &[(0, 1), (2, 1), (3, 1), (4, 1), (5, 1)]);
    assert_eq!(
        s.resolve_votes(&mut db).unwrap(),
        VoteOutcome::Eliminated(1)
    );
    let round = s.current_round_id.clone();
    assert!(s.mr_white_guess(&mut db, 1, "kucing").unwrap());
    let (guess, ok): (String, bool) = db.conn.query_row(
        "SELECT mr_white_guess, mr_white_guess_correct FROM player_elimination WHERE round_id=?1", [&round], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!((guess.as_str(), ok), ("kucing", true));
    let winner: String = db.conn.query_row(
        "SELECT p.display_name FROM game_result r JOIN game_player p ON p.game_player_id = r.winning_player_id WHERE r.session_id=?1",
        [&s.session_id], |r| r.get(0)).unwrap();
    assert_eq!(winner, "Pemain 2");
}

#[test]
fn resume_restores_in_progress_session() {
    let mut db = Database::open_in_memory().unwrap();
    let mut s = session(
        &mut db,
        &[
            Undercover, Doctor, MrWhite, Civilian, Civilian, Civilian, Civilian,
        ],
    );
    s.end_discussion(&mut db).unwrap();
    s.doctor_protect(&mut db, 1, 4).unwrap();

    let r = GameSession::resume(&mut db)
        .unwrap()
        .expect("sesi berjalan");
    assert_eq!(r.session_id, s.session_id);
    assert_eq!(r.game.phase, GamePhase::Voting);
    assert_eq!(r.game.protected_player, Some(4));
    assert_eq!(r.game.players, s.game.players);
    assert_eq!(r.game.word_pair.civilian, "Kucing");

    // Mr. White tereliminasi lalu aplikasi ditutup sebelum menebak.
    vote(&mut s, &[(0, 2), (1, 2), (3, 2), (4, 2), (5, 2), (6, 2)]);
    s.resolve_votes(&mut db).unwrap();
    let r = GameSession::resume(&mut db).unwrap().unwrap();
    assert_eq!(r.game.phase, GamePhase::MrWhiteGuess);
    assert_eq!(r.game.pending_mr_white, Some(2));
    assert!(!r.game.players[2].alive);

    // Sesi yang ditinggalkan tidak bisa dilanjutkan.
    s.abandon(&mut db);
    assert!(GameSession::resume(&mut db).unwrap().is_none());
}

#[test]
fn reveal_phase_is_restored_from_start() {
    let mut db = Database::open_in_memory().unwrap();
    let game = Game::with_roles(
        names(4),
        vec![Undercover, Civilian, Civilian, Civilian],
        WordPair::new("Hewan", "Kucing", "Anjing"),
    )
    .unwrap();
    let mut s = GameSession::create(&mut db, game).unwrap();
    s.reveal_role(&mut db, 0).unwrap();
    let r = GameSession::resume(&mut db).unwrap().unwrap();
    assert_eq!(r.game.phase, GamePhase::Reveal);
    assert!(r.game.revealed_players.is_empty());
}

#[test]
fn open_card_is_persisted() {
    let mut db = Database::open_in_memory().unwrap();
    let mut s = session(
        &mut db,
        &[Undercover, MrWhite, Civilian, Civilian, Civilian, Civilian],
    );
    s.end_discussion(&mut db).unwrap();
    let r1 = s.current_round_id.clone();
    assert_eq!(s.skip_elimination(&mut db).unwrap(), VoteOutcome::Skipped);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM player_elimination WHERE round_id=?1",
            &r1
        ),
        0
    );
    s.end_discussion(&mut db).unwrap();
    let r2 = s.current_round_id.clone();
    assert_eq!(s.open_card(&mut db, 0).unwrap(), VoteOutcome::Eliminated(0));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM player_elimination WHERE round_id=?1 AND revealed_role='UNDERCOVER'", &r2), 1);
    assert!(s.game.result.is_none(), "Mr. White masih hidup");
    s.end_discussion(&mut db).unwrap();
    assert_eq!(s.open_card(&mut db, 1).unwrap(), VoteOutcome::Eliminated(1));
    assert!(!s.mr_white_guess(&mut db, 1, "salah").unwrap());
    assert_eq!(s.game.result, Some(GameResult::Civilian));
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM game_result WHERE session_id=?1 AND winning_team='CIVILIAN'",
            &s.session_id
        ),
        1
    );
}
