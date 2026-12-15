//! Tebakan terakhir Mr. White.

use crate::app::{App, Screen};
use crate::ui::{theme, ButtonStyle};

use super::common::{menu_button, BTN_H};

pub fn draw_guess(app: &mut App) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(mw) = s.game.pending_mr_white else {
        app.route_by_phase();
        return;
    };
    let name = s.game.players[mw].name.clone();
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let mut y = app.ui.h * 0.12;
    app.ui
        .text_center("MR. WHITE TERTANGKAP", cx, y, 15.0, theme::MUTED);
    y += 30.0;
    y += app.ui.paragraph_center(&name, cx, y, w, 30.0, theme::TEXT) + 10.0;
    y += app.ui.paragraph_center(
        "Satu kesempatan terakhir: tebak kata milik Civilian. Jika benar, Mr. White menang!",
        cx,
        y,
        w - 10.0,
        15.0,
        theme::MUTED,
    ) + 20.0;
    let mut guess = std::mem::take(&mut app.guess_input);
    let submit = app
        .ui
        .text_field(900, x, y, w, 52.0, &mut guess, "Ketik tebakan...", 32);
    app.guess_input = guess;

    let footer = app.ui.footer_top(1, BTN_H);
    let ready = !app.guess_input.trim().is_empty();
    if (app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        "Kirim Tebakan",
        ButtonStyle::Primary,
        ready,
    ) || (submit && ready))
        && app.session.is_some()
    {
        let guess = app.guess_input.clone();
        let res = app
            .session
            .as_mut()
            .map(|s| s.mr_white_guess(&mut app.db, mw, &guess));
        match res {
            Some(Ok(correct)) => {
                app.last_guess_correct = Some(correct);
                app.guess_input.clear();
                app.go(Screen::MrWhiteResult);
            }
            Some(Err(e)) => app.toast(e.to_string()),
            None => {}
        }
    }
}

pub fn draw_result(app: &mut App) {
    let correct = app.last_guess_correct.unwrap_or(false);
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let y = app.ui.h * 0.3;
    if correct {
        app.ui
            .text_center("TEBAKAN BENAR!", cx, y, 32.0, theme::SUCCESS);
        app.ui.paragraph_center(
            "Mr. White berhasil menebak kata Civilian.",
            cx,
            y + 50.0,
            w,
            16.0,
            theme::TEXT,
        );
    } else {
        app.ui
            .text_center("TEBAKAN SALAH", cx, y, 32.0, theme::DANGER);
        app.ui.paragraph_center(
            "Mr. White gagal menebak dan tetap tereliminasi.",
            cx,
            y + 50.0,
            w,
            16.0,
            theme::TEXT,
        );
    }
    let finished = app.session.as_ref().is_some_and(|s| s.game.is_finished());
    let footer = app.ui.footer_top(1, BTN_H);
    let label = if finished {
        "Lihat Hasil Akhir"
    } else {
        "Ronde Berikutnya"
    };
    if app
        .ui
        .button(x, footer, w, BTN_H, label, ButtonStyle::Primary)
    {
        app.last_guess_correct = None;
        app.route_by_phase();
    }
}
