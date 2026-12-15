//! Aksi privat Detective dan hasil investigasi (hanya di layar privat).

use crate::app::{App, Screen};
use crate::core::Role;
use crate::ui::{theme, ButtonStyle};

use super::common::{menu_button, player_name, BTN_H};

pub fn draw(app: &mut App, selected: Option<usize>) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(detective) = s.game.alive_with_role(Role::Detective) else {
        app.route_by_phase();
        return;
    };
    let targets: Vec<(usize, String)> = s
        .game
        .action_targets(detective)
        .into_iter()
        .map(|id| (id, s.game.players[id].name.clone()))
        .collect();

    let top = app.ui.header(
        "Detective",
        Some("Pilih satu pemain untuk diperiksa. Role tepatnya hanya akan tampil di layar ini."),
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
            app.screen = Screen::DetectiveAction {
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
        "Periksa",
        ButtonStyle::Primary,
        selected.is_some(),
    ) {
        if let (Some(target), Some(s)) = (selected, app.session.as_mut()) {
            match s.detective_investigate(&mut app.db, detective, target) {
                Ok(role) => {
                    app.detective_result = Some((target, role));
                    app.go(Screen::DetectiveResult);
                }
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
            match s.skip_detective_action(&mut app.db) {
                Ok(()) => app.go(Screen::Handback),
                Err(e) => app.toast(e.to_string()),
            }
        }
    }
}

pub fn draw_result(app: &mut App) {
    let Some((target, role)) = app.detective_result else {
        app.go(Screen::Handback);
        return;
    };
    let name = player_name(app, target);
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let y = app.ui.h * 0.22;
    app.ui
        .text_center("HASIL INVESTIGASI (RAHASIA)", cx, y, 14.0, theme::MUTED);
    app.ui
        .paragraph_center(&name, cx, y + 40.0, w, 28.0, theme::TEXT);
    app.ui
        .text_center("adalah", cx, y + 90.0, 16.0, theme::MUTED);
    app.ui
        .text_center(role.label(), cx, y + 120.0, 36.0, theme::WARN);
    app.ui.paragraph_center(
        "Ingat hasil ini, lalu sembunyikan sebelum mengembalikan perangkat.",
        cx,
        y + 190.0,
        w - 20.0,
        14.0,
        theme::MUTED,
    );
    let footer = app.ui.footer_top(1, BTN_H);
    if app.ui.button(
        x,
        footer,
        w,
        BTN_H,
        "Sembunyikan & Lanjut",
        ButtonStyle::Primary,
    ) {
        app.detective_result = None;
        app.go(Screen::Handback);
    }
}
