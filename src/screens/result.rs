//! Hasil akhir permainan: semua role dan kata dibuka.

use crate::app::{App, Screen};
use crate::core::{is_winner, GameResult};
use crate::ui::{theme, ButtonStyle};

use super::common::{avatar, BTN_H};

pub fn draw(app: &mut App) {
    let Some(s) = app.session.as_ref() else {
        app.go(Screen::Home);
        return;
    };
    let g = &s.game;
    let Some(result) = g.result.clone() else {
        app.route_by_phase();
        return;
    };
    let rows: Vec<(String, &'static str, bool, u32, bool)> = g
        .players
        .iter()
        .map(|p| {
            (
                p.name.clone(),
                p.role.label(),
                p.alive,
                p.score,
                is_winner(p, &result),
            )
        })
        .collect();
    let civ = g.word_pair.civilian.clone();
    let uc = g.word_pair.undercover.clone();
    let rounds = g.round;
    let guess = g.mr_white_guess.clone();
    let color = match result {
        GameResult::Civilian => theme::ACCENT_HI,
        GameResult::Undercover => theme::DANGER,
        GameResult::MrWhite(_) => theme::TEXT,
    };

    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    app.ui
        .text_center("PERMAINAN SELESAI", cx, 20.0, 14.0, theme::MUTED);
    app.ui.text_center(result.label(), cx, 42.0, 28.0, color);
    let top = 90.0;
    let footer = app.ui.footer_top(2, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top;
    let half = (w - 10.0) / 2.0;
    for (i, (label, word)) in [("Kata Civilian", &civ), ("Kata Undercover", &uc)]
        .into_iter()
        .enumerate()
    {
        let bx = x + i as f32 * (half + 10.0);
        app.ui.rounded(bx, y, half, 70.0, 10.0, theme::PANEL);
        app.ui
            .text_center(label, bx + half / 2.0, y + 10.0, 13.0, theme::MUTED);
        app.ui
            .text_center(word, bx + half / 2.0, y + 34.0, 22.0, theme::TEXT);
    }
    y += 82.0;
    let mut info = format!("{rounds} ronde.");
    if let Some((text, ok)) = &guess {
        info.push_str(&format!(
            " Tebakan Mr. White: \"{text}\" ({}).",
            if *ok { "benar" } else { "salah" }
        ));
    }
    y += app.ui.paragraph(&info, x, y, w, 14.0, theme::MUTED) + 8.0;
    for (name, role, alive, score, won) in &rows {
        let h = 52.0;
        app.ui.rounded(
            x,
            y,
            w,
            h,
            8.0,
            if *won { theme::PANEL_HI } else { theme::PANEL },
        );
        avatar(app, x + 26.0, y + h / 2.0, 16.0, name);
        app.ui.text(name, x + 52.0, y + 9.0, 16.0, theme::TEXT);
        let status = if *alive { "hidup" } else { "tereliminasi" };
        app.ui.text(
            &format!("{role} - {status}"),
            x + 52.0,
            y + 30.0,
            12.0,
            theme::MUTED,
        );
        let badge = if *won {
            format!("MENANG +{score}")
        } else {
            "-".to_string()
        };
        let tw = app.ui.measure(&badge, 13.0);
        app.ui.text(
            &badge,
            x + w - tw - 12.0,
            y + 19.0,
            13.0,
            if *won { theme::SUCCESS } else { theme::MUTED },
        );
        y += h + 6.0;
    }
    app.ui.end_scroll(y);

    if app.ui.button(
        x,
        footer,
        w,
        BTN_H,
        "Main Lagi (pemain sama)",
        ButtonStyle::Primary,
    ) {
        let names: Vec<String> = rows.iter().map(|r| r.0.clone()).collect();
        app.setup.names = names.clone();
        app.start_game(names);
        if let Some(err) = app.setup.error.clone() {
            app.toast(err);
            app.go(Screen::Roles);
        }
    }
    if app.ui.button(
        x,
        footer + BTN_H + 10.0,
        w,
        BTN_H,
        "Menu Utama",
        ButtonStyle::Secondary,
    ) {
        app.session = None;
        app.go(Screen::Home);
    }
}
