//! Reveal role privat per pemain.

use crate::app::{App, PassPurpose, Screen};
use crate::core::Role;
use crate::ui::{theme, ButtonStyle};

use super::common::{menu_button, player_name, BTN_H};

fn role_color(role: Role) -> macroquad::color::Color {
    match role {
        Role::Undercover => theme::DANGER,
        Role::MrWhite => macroquad::color::Color::new(0.85, 0.85, 0.9, 1.0),
        Role::Doctor => theme::SUCCESS,
        Role::Detective => theme::WARN,
        Role::Civilian => theme::ACCENT_HI,
    }
}

pub fn draw(app: &mut App, player: usize, shown: bool) {
    menu_button(app);
    let name = player_name(app, player);
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let footer = app.ui.footer_top(1, BTN_H);

    if !shown {
        let y = app.ui.h * 0.25;
        app.ui.text_center(&name, cx, y, 30.0, theme::TEXT);
        app.ui.paragraph_center(
            "Ketuk kartu untuk melihat role dan kata rahasiamu.",
            cx,
            y + 50.0,
            w - 20.0,
            16.0,
            theme::MUTED,
        );
        let (cw, ch) = (w * 0.75, 170.0);
        let card_y = y + 110.0;
        app.ui
            .rounded(cx - cw / 2.0, card_y, cw, ch, 16.0, theme::ACCENT);
        app.ui
            .text_center("?", cx, card_y + 40.0, 70.0, theme::TEXT);
        let tapped_card = app.ui.tapped(cx - cw / 2.0, card_y, cw, ch);
        if app
            .ui
            .button(x, footer, w, BTN_H, "Tampilkan", ButtonStyle::Primary)
            || tapped_card
        {
            let res = match app.session.as_mut() {
                Some(s) => s.reveal_role(&mut app.db, player),
                None => return,
            };
            match res {
                Ok(r) => {
                    app.reveal = Some(r);
                    app.screen = Screen::Reveal {
                        player,
                        shown: true,
                    };
                }
                Err(e) => app.toast(e.to_string()),
            }
        }
        return;
    }

    let Some((true_role, word)) = app.reveal.clone() else {
        app.route_by_phase();
        return;
    };
    // Undercover tidak diberi tahu perannya.
    let role = true_role.shown_to_self();
    let mut y = app.ui.h * 0.12;
    app.ui.text_center(&name, cx, y, 20.0, theme::MUTED);
    y += 40.0;
    app.ui.text_center("ROLE KAMU", cx, y, 14.0, theme::MUTED);
    y += 22.0;
    app.ui
        .text_center(role.label(), cx, y, 36.0, role_color(role));
    y += 60.0;
    app.ui.rounded(x, y, w, 110.0, 12.0, theme::PANEL);
    app.ui
        .text_center("KATA RAHASIA", cx, y + 16.0, 14.0, theme::MUTED);
    match &word {
        Some(wd) => app.ui.text_center(wd, cx, y + 46.0, 34.0, theme::TEXT),
        None => app
            .ui
            .text_center("(tidak ada kata)", cx, y + 52.0, 22.0, theme::MUTED),
    };
    y += 130.0;
    app.ui
        .paragraph_center(role.description(), cx, y, w - 10.0, 15.0, theme::TEXT);

    if app.ui.button(
        x,
        footer,
        w,
        BTN_H,
        "Sembunyikan & Lanjut",
        ButtonStyle::Primary,
    ) {
        app.reveal = None;
        let next = app.session.as_ref().and_then(|s| {
            let g = &s.game;
            (0..g.players.len()).find(|id| !g.revealed_players.contains(id))
        });
        match next {
            Some(id) => app.go(Screen::PassDevice(PassPurpose::Reveal(id))),
            None => app.route_by_phase(),
        }
    }
}
