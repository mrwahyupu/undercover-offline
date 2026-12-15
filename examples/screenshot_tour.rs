//! Alat pengembangan: merender setiap layar ke PNG untuk pemeriksaan visual.
//! Jalankan: `UNDERCOVER_DB=/tmp/tour.db cargo run --example screenshot_tour -- <folder_output>`

use macroquad::prelude::*;
use undercover::app::{App, PassPurpose, Screen};
use undercover::core::{Game, Role, WordPair};
use undercover::service::GameSession;

fn window_conf() -> Conf {
    Conf {
        window_title: "UNDERCOVER tour".to_owned(),
        window_width: 400,
        window_height: 820,
        ..Default::default()
    }
}

async fn shot(app: &mut App, out: &str, name: &str) {
    for _ in 0..3 {
        app.frame();
        next_frame().await;
    }
    app.frame();
    get_screen_data().export_png(&format!("{out}/{name}.png"));
    next_frame().await;
}

#[macroquad::main(window_conf)]
async fn main() {
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/tour".into());
    std::fs::create_dir_all(&out).unwrap();
    let mut app = App::new();
    shot(&mut app, &out, "01_home").await;
    app.go(Screen::Setup);
    shot(&mut app, &out, "02_setup").await;
    app.go(Screen::Roles);
    shot(&mut app, &out, "03_roles").await;

    use Role::*;
    let names: Vec<String> = ["Ani", "Budi", "Citra", "Dodi", "Eka", "Fajar", "Gita"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let game = Game::with_roles(
        names,
        vec![
            Undercover, Doctor, Detective, MrWhite, Civilian, Civilian, Civilian,
        ],
        WordPair::new("Makanan", "Bakso", "Mie ayam"),
    )
    .unwrap();
    app.session = Some(GameSession::create(&mut app.db, game).unwrap());
    app.route_by_phase();
    shot(&mut app, &out, "04_pass_reveal").await;
    app.go(Screen::Reveal {
        player: 0,
        shown: false,
    });
    shot(&mut app, &out, "05_reveal_hidden").await;
    let r = app
        .session
        .as_mut()
        .unwrap()
        .reveal_role(&mut app.db, 0)
        .unwrap();
    app.reveal = Some(r);
    app.go(Screen::Reveal {
        player: 0,
        shown: true,
    });
    shot(&mut app, &out, "06_reveal_shown").await;
    for id in 1..7 {
        app.session
            .as_mut()
            .unwrap()
            .reveal_role(&mut app.db, id)
            .unwrap();
    }
    app.route_by_phase();
    shot(&mut app, &out, "07_discussion").await;
    app.session
        .as_mut()
        .unwrap()
        .end_discussion(&mut app.db)
        .unwrap();
    app.route_by_phase();
    shot(&mut app, &out, "08_doctor_gate").await;
    app.go(Screen::DoctorAction { selected: Some(4) });
    shot(&mut app, &out, "09_doctor_action").await;
    app.session
        .as_mut()
        .unwrap()
        .doctor_protect(&mut app.db, 1, 4)
        .unwrap();
    let role = app
        .session
        .as_mut()
        .unwrap()
        .detective_investigate(&mut app.db, 2, 0)
        .unwrap();
    app.detective_result = Some((0, role));
    app.go(Screen::DetectiveResult);
    shot(&mut app, &out, "10_detective_result").await;
    app.route_by_phase();
    shot(&mut app, &out, "11_pass_vote").await;
    app.go(Screen::Vote {
        voter: 0,
        selected: Some(3),
    });
    shot(&mut app, &out, "12_ballot").await;
    app.go(Screen::Vote {
        voter: 3,
        selected: None,
    });
    shot(&mut app, &out, "13_ballot_mrwhite").await;
    for (v, t) in [(0, 3), (1, 3), (2, 3), (4, 3), (5, 0), (6, 3)] {
        app.session.as_mut().unwrap().cast_vote(v, t).unwrap();
    }
    app.vote_queue = vec![0];
    app.vote_pos = 0;
    app.next_voter();
    shot(&mut app, &out, "14_vote_result").await;
    app.route_by_phase();
    shot(&mut app, &out, "15_mrwhite_guess").await;
    app.session
        .as_mut()
        .unwrap()
        .mr_white_guess(&mut app.db, 3, "Mie")
        .unwrap();
    app.last_guess_correct = Some(false);
    app.go(Screen::MrWhiteResult);
    shot(&mut app, &out, "16_mrwhite_result").await;
    // Ronde 2: eliminasi Undercover.
    app.session
        .as_mut()
        .unwrap()
        .end_discussion(&mut app.db)
        .unwrap();
    app.session
        .as_mut()
        .unwrap()
        .skip_doctor_action(&mut app.db)
        .unwrap();
    app.session
        .as_mut()
        .unwrap()
        .skip_detective_action(&mut app.db)
        .unwrap();
    for (v, t) in [(0, 1), (1, 0), (2, 0), (4, 0), (5, 0), (6, 0)] {
        app.session.as_mut().unwrap().cast_vote(v, t).unwrap();
    }
    app.next_voter();
    app.route_by_phase();
    shot(&mut app, &out, "17_result").await;
    app.go(Screen::Stats);
    shot(&mut app, &out, "18_stats").await;
    app.go(Screen::History);
    shot(&mut app, &out, "19_history").await;
    app.go(Screen::Words);
    shot(&mut app, &out, "20_words").await;
    app.go(Screen::Rules);
    shot(&mut app, &out, "21_rules").await;
    app.screen = Screen::QuitConfirm(Box::new(Screen::PassDevice(PassPurpose::Reveal(0))));
    shot(&mut app, &out, "22_quit").await;
    std::process::exit(0);
}
