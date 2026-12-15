//! Layar-layar Macroquad. Setiap layar hanya membaca state engine dan
//! memanggil `GameSession` untuk aksi; aturan permainan ada di `core`.

pub mod common;
pub mod detective_action;
pub mod discussion;
pub mod doctor_action;
pub mod home;
pub mod mr_white;
pub mod records;
pub mod result;
pub mod role_reveal;
pub mod rules;
pub mod setup;
pub mod voting;
pub mod words;

use crate::app::{App, Screen};

pub fn draw(app: &mut App) {
    match app.screen.clone() {
        Screen::Home => home::draw(app),
        Screen::Setup => setup::draw_players(app),
        Screen::Roles => setup::draw_roles(app),
        Screen::Words => words::draw_categories(app),
        Screen::WordPairs { category_id, name } => words::draw_pairs(app, &category_id, &name),
        Screen::Stats => records::draw_stats(app),
        Screen::History => records::draw_history(app),
        Screen::Rules => rules::draw(app),
        Screen::PassDevice(purpose) => common::draw_pass_device(app, purpose),
        Screen::Reveal { player, shown } => role_reveal::draw(app, player, shown),
        Screen::Discussion => discussion::draw(app),
        Screen::RoleGate(role) => common::draw_role_gate(app, role),
        Screen::DoctorAction { selected } => doctor_action::draw(app, selected),
        Screen::DetectiveAction { selected } => detective_action::draw(app, selected),
        Screen::DetectiveResult => detective_action::draw_result(app),
        Screen::Handback => common::draw_handback(app),
        Screen::Vote { voter, selected } => voting::draw_ballot(app, voter, selected),
        Screen::VoteResult => voting::draw_result(app),
        Screen::MrWhiteGuess => mr_white::draw_guess(app),
        Screen::MrWhiteResult => mr_white::draw_result(app),
        Screen::Result => result::draw(app),
        Screen::QuitConfirm(prev) => common::draw_quit_confirm(app, *prev),
    }
}
