//! Unit test aturan gameplay.

use super::*;

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("Pemain {}", i + 1)).collect()
}

fn pair() -> WordPair {
    WordPair::new("Hewan", "Kucing", "Anjing")
}

/// Membuat game dengan role tertentu dan langsung melewati fase reveal.
fn game_with(roles: &[Role]) -> Game {
    let mut g = Game::with_roles(names(roles.len()), roles.to_vec(), pair()).unwrap();
    for id in 0..roles.len() {
        g.reveal_role(id).unwrap();
    }
    assert_eq!(g.phase, GamePhase::Discussion);
    g
}

/// Semua pemilih sah memilih target sesuai fungsi `pick`.
fn vote_all(g: &mut Game, pick: impl Fn(PlayerId) -> PlayerId) {
    for v in g.eligible_voters() {
        g.cast_vote(v, pick(v)).unwrap();
    }
}

use Role::{Civilian as C, Detective as Det, Doctor as Doc, MrWhite as MW, Undercover as U};

#[test]
fn creates_game_with_16_players() {
    let g = Game::new(names(16), GameConfig::recommended(16), &WordSet::default()).unwrap();
    assert_eq!(g.players.len(), 16);
    assert_eq!(g.phase, GamePhase::Reveal);
}

#[test]
fn rejects_player_counts_outside_limits() {
    assert!(Game::new(names(3), GameConfig::default(), &WordSet::default()).is_err());
    assert!(Game::new(names(17), GameConfig::default(), &WordSet::default()).is_err());
    assert!(Game::new(names(4), GameConfig::default(), &WordSet::default()).is_ok());
}

#[test]
fn empty_word_set_is_error() {
    let empty = WordSet { pairs: vec![] };
    assert_eq!(
        Game::new(names(5), GameConfig::default(), &empty).unwrap_err(),
        GameError::EmptyWordSet
    );
}

#[test]
fn role_distribution_and_words() {
    let config = GameConfig {
        undercover_count: 2,
        mr_white_count: 1,
        doctor_count: 1,
        detective_count: 1,
    };
    for _ in 0..50 {
        let g = Game::new(names(8), config.clone(), &WordSet::default()).unwrap();
        let count = |r: Role| g.players.iter().filter(|p| p.role == r).count();
        assert_eq!(count(U), 2);
        assert_eq!(count(MW), 1);
        assert_eq!(count(Doc), 1);
        assert_eq!(count(Det), 1);
        assert_eq!(count(C), 3);
        for p in &g.players {
            match p.role {
                MW => assert_eq!(p.secret_word, None),
                U => assert_eq!(
                    p.secret_word.as_deref(),
                    Some(g.word_pair.undercover.as_str())
                ),
                _ => assert_eq!(
                    p.secret_word.as_deref(),
                    Some(g.word_pair.civilian.as_str())
                ),
            }
        }
    }
}

#[test]
fn reveal_moves_to_discussion_only_after_everyone() {
    let mut g = Game::with_roles(names(4), vec![U, C, C, C], pair()).unwrap();
    for id in 0..3 {
        g.reveal_role(id).unwrap();
        assert_eq!(g.phase, GamePhase::Reveal);
    }
    let (role, word) = g.reveal_role(3).unwrap();
    assert_eq!(role, C);
    assert_eq!(word.as_deref(), Some("Kucing"));
    assert_eq!(g.phase, GamePhase::Discussion);
    assert_eq!(g.reveal_role(0), Err(GameError::InvalidPhase));
}

#[test]
fn phase_order_skips_missing_roles() {
    let mut g = game_with(&[U, C, C, C, C]);
    assert_eq!(g.end_discussion().unwrap(), GamePhase::Voting);

    let mut g = game_with(&[U, Doc, Det, C, C, C]);
    assert_eq!(g.end_discussion().unwrap(), GamePhase::DoctorAction);
    g.skip_doctor_action().unwrap();
    assert_eq!(g.phase, GamePhase::DetectiveAction);
    g.skip_detective_action().unwrap();
    assert_eq!(g.phase, GamePhase::Voting);

    let mut g = game_with(&[U, Det, C, C, C]);
    assert_eq!(g.end_discussion().unwrap(), GamePhase::DetectiveAction);
}

#[test]
fn doctor_protection_prevents_elimination() {
    // 0=U 1=Doc 2..=5 Civilian
    let mut g = game_with(&[U, Doc, C, C, C, C]);
    g.end_discussion().unwrap();
    assert_eq!(
        g.doctor_protect(1, 1),
        Err(GameError::InvalidTarget),
        "tidak boleh diri sendiri"
    );
    assert_eq!(
        g.doctor_protect(2, 3),
        Err(GameError::InvalidTarget),
        "bukan Doctor"
    );
    g.doctor_protect(1, 2).unwrap();
    assert_eq!(g.phase, GamePhase::Voting);
    vote_all(&mut g, |v| if v == 2 { 0 } else { 2 });
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Protected(2));
    assert!(g.players[2].alive);
    assert_eq!(g.round, 2);
    assert_eq!(g.phase, GamePhase::Discussion);
    assert_eq!(g.protected_player, None, "perlindungan reset tiap ronde");
}

#[test]
fn doctor_cannot_protect_dead_player() {
    let mut g = game_with(&[U, Doc, C, C, C, C]);
    g.players[3].alive = false;
    g.end_discussion().unwrap();
    assert_eq!(g.doctor_protect(1, 3), Err(GameError::PlayerDead));
}

#[test]
fn detective_investigation_returns_exact_role() {
    let mut g = game_with(&[U, Det, MW, C, C, C]);
    g.end_discussion().unwrap();
    assert_eq!(g.detective_investigate(1, 1), Err(GameError::InvalidTarget));
    assert_eq!(g.detective_investigate(3, 0), Err(GameError::InvalidTarget));
    assert_eq!(g.detective_investigate(1, 2).unwrap(), MW);
    assert_eq!(g.investigation_result, Some(MW));
    assert_eq!(g.phase, GamePhase::Voting);
    assert_eq!(g.detective_investigate(1, 0), Err(GameError::InvalidPhase));
}

#[test]
fn mr_white_cannot_vote() {
    let mut g = game_with(&[U, MW, C, C, C]);
    g.end_discussion().unwrap();
    assert!(!g.can_vote(1));
    assert_eq!(g.cast_vote(1, 0), Err(GameError::NotAllowedToVote));
    assert_eq!(g.eligible_voters(), vec![0, 2, 3, 4]);
}

#[test]
fn voting_validation() {
    let mut g = game_with(&[U, C, C, C, C]);
    assert_eq!(g.cast_vote(0, 1), Err(GameError::InvalidPhase));
    g.end_discussion().unwrap();
    assert_eq!(g.cast_vote(0, 0), Err(GameError::InvalidTarget));
    g.cast_vote(0, 1).unwrap();
    assert_eq!(g.cast_vote(0, 2), Err(GameError::AlreadyActed));
    assert_eq!(g.resolve_votes(), Err(GameError::MissingVotes));
}

#[test]
fn majority_eliminates_and_civilians_win() {
    let mut g = game_with(&[U, C, C, C, C]);
    g.end_discussion().unwrap();
    vote_all(&mut g, |v| if v == 0 { 1 } else { 0 });
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Eliminated(0));
    assert!(!g.players[0].alive);
    assert_eq!(g.result, Some(GameResult::Civilian));
    assert_eq!(g.phase, GamePhase::Finished);
    assert_eq!(g.winners(), vec![1, 2, 3, 4]);
    assert!(g.players[1].score > 0 && g.players[0].score == 0);
}

#[test]
fn tie_triggers_single_revote_then_no_elimination() {
    // 0=U, 1..=4 Civilian. Suara 2-2 antara pemain 1 dan 2.
    let mut g2 = game_with(&[U, C, C, C, C]);
    g2.end_discussion().unwrap();
    for (v, t) in [(0, 1), (1, 2), (2, 1), (3, 2), (4, 0)] {
        g2.cast_vote(v, t).unwrap();
    }
    assert_eq!(
        g2.resolve_votes().unwrap(),
        VoteOutcome::TieRevote(vec![1, 2])
    );
    assert_eq!(g2.phase, GamePhase::Revote);
    assert_eq!(g2.ballot_number(), 2);
    assert!(g2.revote_used);
    for (v, t) in [(0, 1), (1, 2), (2, 1), (3, 2), (4, 0)] {
        g2.cast_vote(v, t).unwrap();
    }
    assert_eq!(
        g2.resolve_votes().unwrap(),
        VoteOutcome::TieNoElimination(vec![1, 2])
    );
    assert!(g2.players.iter().all(|p| p.alive));
    assert_eq!(g2.round, 2);
    assert_eq!(g2.phase, GamePhase::Discussion);
    assert!(!g2.revote_used, "revote reset untuk ronde baru");
}

#[test]
fn revote_can_eliminate() {
    let mut g = game_with(&[U, C, C, C, C]);
    g.end_discussion().unwrap();
    for (v, t) in [(0, 1), (1, 2), (2, 1), (3, 2), (4, 0)] {
        g.cast_vote(v, t).unwrap();
    }
    g.resolve_votes().unwrap();
    for (v, t) in [(0, 1), (1, 0), (2, 0), (3, 0), (4, 0)] {
        g.cast_vote(v, t).unwrap();
    }
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Eliminated(0));
    assert_eq!(g.result, Some(GameResult::Civilian));
}

#[test]
fn mr_white_correct_guess_wins() {
    let mut g = game_with(&[U, MW, C, C, C, C]);
    g.end_discussion().unwrap();
    vote_all(&mut g, |v| if v == 1 { 0 } else { 1 });
    // Mr. White tidak memilih, jadi semua suara -> pemain 1.
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Eliminated(1));
    assert_eq!(g.phase, GamePhase::MrWhiteGuess);
    assert_eq!(g.mr_white_guess(2, "x"), Err(GameError::NoPendingMrWhite));
    assert!(g.mr_white_guess(1, "  kUCing ").unwrap());
    assert_eq!(g.result, Some(GameResult::MrWhite(1)));
    assert_eq!(g.winners(), vec![1]);
    assert_eq!(g.phase, GamePhase::Finished);
}

#[test]
fn mr_white_wrong_guess_continues_or_ends() {
    // Undercover masih hidup -> lanjut ronde.
    let mut g = game_with(&[U, MW, C, C, C, C]);
    g.end_discussion().unwrap();
    vote_all(&mut g, |_| 1);
    g.resolve_votes().unwrap();
    assert!(!g.mr_white_guess(1, "Anjing").unwrap());
    assert_eq!(g.result, None);
    assert_eq!(g.phase, GamePhase::Discussion);
    assert_eq!(g.round, 2);

    // Undercover sudah habis -> Civilian menang setelah tebakan salah.
    let mut g = game_with(&[U, MW, C, C, C, C]);
    g.players[0].alive = false;
    g.end_discussion().unwrap();
    vote_all(&mut g, |_| 1);
    g.resolve_votes().unwrap();
    assert_eq!(
        g.phase,
        GamePhase::MrWhiteGuess,
        "hasil ditunda sampai Mr. White menebak"
    );
    assert!(!g.mr_white_guess(1, "").unwrap());
    assert_eq!(g.result, Some(GameResult::Civilian));
}

#[test]
fn undercover_wins_on_parity() {
    // 2 U vs 3 non-U. Eliminasi satu Civilian -> 2 vs 2 -> Undercover menang.
    let mut g = game_with(&[U, U, C, C, C, C, C]);
    g.players[5].alive = false;
    g.players[6].alive = false;
    g.end_discussion().unwrap();
    vote_all(&mut g, |v| if v == 2 { 3 } else { 2 });
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Eliminated(2));
    assert_eq!(g.result, Some(GameResult::Undercover));
    assert_eq!(g.winners(), vec![0, 1]);
}

#[test]
fn mr_white_counts_as_non_undercover_and_blocks_civilian_win() {
    let mut players = game_with(&[U, MW, C, C, C]).players;
    // U & MW & 1 C hidup: 1 U < 2 non-U -> lanjut.
    players[3].alive = false;
    players[4].alive = false;
    assert_eq!(evaluate_victory(&players), None);
    // U mati, MW hidup -> belum menang.
    players[0].alive = false;
    assert_eq!(evaluate_victory(&players), None);
    // MW mati juga -> Civilian menang.
    players[1].alive = false;
    assert_eq!(evaluate_victory(&players), Some(GameResult::Civilian));
}

#[test]
fn doctor_and_detective_win_with_civilians() {
    let mut g = game_with(&[U, Doc, Det, C, C, C]);
    g.end_discussion().unwrap();
    g.skip_doctor_action().unwrap();
    g.detective_investigate(2, 0).unwrap();
    vote_all(&mut g, |v| if v == 0 { 3 } else { 0 });
    g.resolve_votes().unwrap();
    assert_eq!(g.result, Some(GameResult::Civilian));
    assert_eq!(g.winners(), vec![1, 2, 3, 4, 5]);
}

#[test]
fn dead_roles_are_skipped_in_next_round() {
    let mut g = game_with(&[U, U, Doc, C, C, C, C, C]);
    g.end_discussion().unwrap();
    g.skip_doctor_action().unwrap();
    vote_all(&mut g, |v| if v == 2 { 3 } else { 2 });
    assert_eq!(g.resolve_votes().unwrap(), VoteOutcome::Eliminated(2));
    assert_eq!(g.result, None);
    assert_eq!(g.end_discussion().unwrap(), GamePhase::Voting);
}

#[test]
fn dead_player_cannot_vote_or_be_targeted() {
    let mut g = game_with(&[U, C, C, C, C, C]);
    g.players[5].alive = false;
    g.end_discussion().unwrap();
    assert_eq!(g.cast_vote(5, 0), Err(GameError::PlayerDead));
    assert_eq!(g.cast_vote(0, 5), Err(GameError::InvalidTarget));
    assert!(!g.vote_targets(0).contains(&5));
}

#[test]
fn open_card_eliminates_directly() {
    let mut g = game_with(&[U, C, C, C, C]);
    assert_eq!(g.open_card(1), Err(GameError::InvalidPhase));
    g.end_discussion().unwrap();
    assert_eq!(g.open_card(2).unwrap(), VoteOutcome::Eliminated(2));
    assert!(!g.players[2].alive);
    assert_eq!(g.round, 2);
    g.end_discussion().unwrap();
    assert_eq!(g.open_card(2), Err(GameError::PlayerDead));
    assert_eq!(g.open_card(0).unwrap(), VoteOutcome::Eliminated(0));
    assert_eq!(g.result, Some(GameResult::Civilian));
}

#[test]
fn open_card_respects_doctor_and_mr_white() {
    let mut g = game_with(&[U, Doc, MW, C, C, C]);
    g.end_discussion().unwrap();
    g.doctor_protect(1, 3).unwrap();
    assert_eq!(g.open_card(3).unwrap(), VoteOutcome::Protected(3));
    assert!(g.players[3].alive);
    g.end_discussion().unwrap();
    g.skip_doctor_action().unwrap();
    assert_eq!(g.open_card(2).unwrap(), VoteOutcome::Eliminated(2));
    assert_eq!(g.phase, GamePhase::MrWhiteGuess);
}

#[test]
fn skip_elimination_moves_to_next_round() {
    let mut g = game_with(&[U, C, C, C, C]);
    g.end_discussion().unwrap();
    assert_eq!(g.skip_elimination().unwrap(), VoteOutcome::Skipped);
    assert_eq!(g.round, 2);
    assert_eq!(g.phase, GamePhase::Discussion);
    assert!(g.players.iter().all(|p| p.alive));
}

#[test]
fn speaking_order_is_random_alive_and_mr_white_never_first() {
    let mut firsts = std::collections::BTreeSet::new();
    for _ in 0..200 {
        let mut g = game_with(&[U, MW, C, C, C, C]);
        let mut order = g.speaking_order.clone();
        assert_ne!(order[0], 1, "Mr. White tidak boleh pertama");
        firsts.insert(order[0]);
        order.sort();
        assert_eq!(order, vec![0, 1, 2, 3, 4, 5]);
        // Ronde baru: urutan diacak ulang dan hanya berisi pemain hidup.
        g.end_discussion().unwrap();
        g.open_card(3).unwrap();
        let mut order = g.speaking_order.clone();
        order.sort();
        assert_eq!(order, vec![0, 1, 2, 4, 5]);
    }
    assert!(
        firsts.len() >= 4,
        "giliran pertama harus bervariasi: {firsts:?}"
    );
}

#[test]
fn undercover_and_mr_white_seats_are_random() {
    let mut uc_seats = std::collections::BTreeSet::new();
    let mut mw_seats = std::collections::BTreeSet::new();
    for _ in 0..300 {
        let g = Game::new(names(8), GameConfig::default(), &WordSet::default()).unwrap();
        for p in &g.players {
            match p.role {
                U => {
                    uc_seats.insert(p.id);
                }
                MW => {
                    mw_seats.insert(p.id);
                }
                _ => {}
            }
        }
    }
    assert_eq!(uc_seats.len(), 8, "Undercover bisa di kursi mana pun");
    assert_eq!(mw_seats.len(), 8, "Mr. White bisa di kursi mana pun");
}
