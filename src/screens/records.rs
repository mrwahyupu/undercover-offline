//! Statistik pemain dan riwayat permainan (data dari SQLite lokal).

use crate::app::{App, Screen};
use crate::data::format_local;
use crate::data::repositories::session_repository::{self, SessionStatus};
use crate::data::repositories::statistics_repository;
use crate::ui::{theme, ButtonStyle};

use super::common::BTN_H;

pub fn draw_stats(app: &mut App) {
    let top = app.ui.header(
        "Statistik",
        Some("Dihitung per nama pemain di perangkat ini."),
    );
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    if app.stats.is_empty() {
        app.ui.paragraph_center(
            "Belum ada permainan yang selesai.",
            x + w / 2.0,
            y + 40.0,
            w,
            16.0,
            theme::MUTED,
        );
    }
    for st in &app.stats {
        let h = 62.0;
        app.ui.rounded(x, y, w, h, 8.0, theme::PANEL);
        app.ui
            .text(&st.display_name, x + 12.0, y + 9.0, 17.0, theme::TEXT);
        let summary = format!(
            "Main {}  -  Menang {}  ({:.0}%)",
            st.games_played,
            st.games_won,
            st.win_rate()
        );
        app.ui
            .text(&summary, x + 12.0, y + 34.0, 13.0, theme::MUTED);
        let roles = format!(
            "C {}  U {}  MW {}",
            st.civilian_wins, st.undercover_wins, st.mr_white_wins
        );
        let tw = app.ui.measure(&roles, 13.0);
        app.ui
            .text(&roles, x + w - tw - 12.0, y + 11.0, 13.0, theme::ACCENT_HI);
        y += h + 6.0;
    }
    app.ui.end_scroll(y);
    let armed = app.armed == Some("reset_stats");
    let label = if armed {
        "Ketuk lagi untuk menghapus"
    } else {
        "Reset Statistik"
    };
    if app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        label,
        ButtonStyle::Danger,
        !app.stats.is_empty(),
    ) {
        if armed {
            if let Err(e) = statistics_repository::reset_stats(&app.db.conn) {
                app.toast(e.to_string());
            }
            app.go(Screen::Stats);
        } else {
            app.armed = Some("reset_stats");
        }
    }
    if app.ui.button(
        x,
        footer + BTN_H + 10.0,
        w,
        BTN_H,
        "Kembali",
        ButtonStyle::Secondary,
    ) {
        app.go(Screen::Home);
    }
}

pub fn draw_history(app: &mut App) {
    let top = app.ui.header("Riwayat", Some("100 permainan terakhir."));
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    if app.history.is_empty() {
        app.ui.paragraph_center(
            "Riwayat masih kosong.",
            x + w / 2.0,
            y + 40.0,
            w,
            16.0,
            theme::MUTED,
        );
    }
    for h in &app.history {
        let card_h = 78.0;
        app.ui.rounded(x, y, w, card_h, 8.0, theme::PANEL);
        let (title, color) = match (h.status, h.winning_team.as_deref()) {
            (SessionStatus::Abandoned, _) => ("Dihentikan".to_string(), theme::MUTED),
            (_, Some("CIVILIAN")) => ("Civilian menang".to_string(), theme::ACCENT_HI),
            (_, Some("UNDERCOVER")) => ("Undercover menang".to_string(), theme::DANGER),
            (_, Some("MR_WHITE")) => (
                format!(
                    "Mr. White menang ({})",
                    h.winner_name.clone().unwrap_or_default()
                ),
                theme::TEXT,
            ),
            _ => ("Selesai".to_string(), theme::MUTED),
        };
        app.ui.text(&title, x + 12.0, y + 9.0, 16.0, color);
        let date = format_local(&h.created_at);
        let dw = app.ui.measure(&date, 12.0);
        app.ui
            .text(&date, x + w - dw - 12.0, y + 11.0, 12.0, theme::MUTED);
        app.ui.text(
            &format!(
                "{} vs {}  ({})",
                h.civilian_word, h.undercover_word, h.category
            ),
            x + 12.0,
            y + 33.0,
            14.0,
            theme::TEXT,
        );
        app.ui.text(
            &format!("{} pemain  -  {} ronde", h.player_count, h.rounds),
            x + 12.0,
            y + 54.0,
            12.0,
            theme::MUTED,
        );
        y += card_h + 6.0;
    }
    app.ui.end_scroll(y);
    let armed = app.armed == Some("clear_history");
    let label = if armed {
        "Ketuk lagi untuk menghapus"
    } else {
        "Hapus Riwayat"
    };
    if app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        label,
        ButtonStyle::Danger,
        !app.history.is_empty(),
    ) {
        if armed {
            if let Err(e) = session_repository::clear_history(&app.db.conn) {
                app.toast(e.to_string());
            }
            app.go(Screen::History);
        } else {
            app.armed = Some("clear_history");
        }
    }
    if app.ui.button(
        x,
        footer + BTN_H + 10.0,
        w,
        BTN_H,
        "Kembali",
        ButtonStyle::Secondary,
    ) {
        app.go(Screen::Home);
    }
}
