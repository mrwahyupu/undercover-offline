//! Aksi privat Doctor.

use crate::app::{App, Screen};
use crate::core::Role;
use crate::ui::ButtonStyle;

use super::common::{menu_button, BTN_H};

pub fn draw(app: &mut App, selected: Option<usize>) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(doctor) = s.game.alive_with_role(Role::Doctor) else {
        app.route_by_phase();
        return;
    };
    let targets: Vec<(usize, String)> = s
        .game
        .action_targets(doctor)
        .into_iter()
        .map(|id| (id, s.game.players[id].name.clone()))
        .collect();

    let top = app.ui.header(
        "Doctor",
        Some("Pilih satu pemain yang ingin kamu lindungi dari eliminasi voting ronde ini."),
    );
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    for (id, name) in &targets {
        if app
            .ui
            .select_row(x, y, w, 50.0, name, None, selected == Some(*id))
        {
            app.screen = Screen::DoctorAction {
                selected: Some(*id),
            };
        }
        y += 56.0;
    }
    app.ui.end_scroll(y);

    if app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        "Lindungi",
        ButtonStyle::Success,
        selected.is_some(),
    ) {
        if let (Some(target), Some(s)) = (selected, app.session.as_mut()) {
            match s.doctor_protect(&mut app.db, doctor, target) {
                Ok(()) => app.go(Screen::Handback),
                Err(e) => app.toast(e.to_string()),
            }
        }
    }
    if app.ui.button(
        x,
        footer + BTN_H + 10.0,
        w,
        BTN_H,
        "Lewati",
        ButtonStyle::Secondary,
    ) {
        if let Some(s) = app.session.as_mut() {
            match s.skip_doctor_action(&mut app.db) {
                Ok(()) => app.go(Screen::Handback),
                Err(e) => app.toast(e.to_string()),
            }
        }
    }
}
