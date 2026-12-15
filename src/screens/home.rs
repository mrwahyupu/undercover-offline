use crate::app::{App, Screen};
use crate::ui::{theme, ButtonStyle};

use super::common::BTN_H;

pub fn draw(app: &mut App) {
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let top = app.ui.h * 0.14;
    app.ui.text_center("UNDERCOVER", cx, top, 44.0, theme::TEXT);
    app.ui.text_center(
        "TRUST NO ONE. FIND THE IMPOSTOR.",
        cx,
        top + 52.0,
        13.0,
        theme::MUTED,
    );
    app.ui.text_center(
        "MODE OFFLINE - 4-16 PEMAIN - 1 PERANGKAT",
        cx,
        top + 74.0,
        12.0,
        theme::ACCENT_HI,
    );

    let gap = 10.0;
    let n = if app.can_resume { 6 } else { 5 };
    let mut y = (app.ui.h - n as f32 * (BTN_H + gap) - 30.0).max(top + 110.0);
    if app.can_resume {
        if app
            .ui
            .button(x, y, w, BTN_H, "Lanjutkan Permainan", ButtonStyle::Success)
        {
            app.resume_game();
            return;
        }
        y += BTN_H + gap;
    }
    if app
        .ui
        .button(x, y, w, BTN_H, "Main Baru", ButtonStyle::Primary)
    {
        app.go(Screen::Setup);
    }
    y += BTN_H + gap;
    let half = (w - gap) / 2.0;
    if app
        .ui
        .button(x, y, half, BTN_H, "Statistik", ButtonStyle::Secondary)
    {
        app.go(Screen::Stats);
    }
    if app.ui.button(
        x + half + gap,
        y,
        half,
        BTN_H,
        "Riwayat",
        ButtonStyle::Secondary,
    ) {
        app.go(Screen::History);
    }
    y += BTN_H + gap;
    if app
        .ui
        .button(x, y, half, BTN_H, "Kata", ButtonStyle::Secondary)
    {
        app.go(Screen::Words);
    }
    if app.ui.button(
        x + half + gap,
        y,
        half,
        BTN_H,
        "Aturan",
        ButtonStyle::Secondary,
    ) {
        app.go(Screen::Rules);
    }
    let storage = if app.db.is_persistent() {
        "Data tersimpan lokal di perangkat ini"
    } else {
        "Penyimpanan sementara (memori)"
    };
    app.ui
        .text_center(storage, cx, app.ui.h - 26.0, 12.0, theme::MUTED);
}
