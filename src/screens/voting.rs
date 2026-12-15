//! Voting rahasia per pemain dan pengumuman hasil.

use crate::app::{App, Screen};
use crate::core::{GamePhase, VoteOutcome};
use crate::ui::{theme, ButtonStyle};

use super::common::{menu_button, BTN_H};

/// Layar publik "Buka Kartu": kelompok memilih secara lisan siapa yang dikeluarkan,
/// lalu pemandu mengetuk nama pemain itu dan membuka kartunya.
pub fn draw_open_card(app: &mut App, selected: Option<usize>) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let g = &s.game;
    let round = g.round;
    let targets: Vec<(usize, String)> = g
        .alive_players()
        .into_iter()
        .map(|id| (id, g.players[id].name.clone()))
        .collect();
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    let top = app.ui.header(
        "Buka Kartu",
        Some(&format!(
            "Ronde {round}. Putuskan bersama siapa yang dikeluarkan, lalu pilih namanya."
        )),
    );
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    for (id, name) in &targets {
        if app
            .ui
            .select_row(x, y, w, 50.0, name, None, selected == Some(*id))
        {
            app.screen = Screen::OpenCard {
                selected: Some(*id),
            };
            app.armed = None;
        }
        y += 56.0;
    }
    app.ui.end_scroll(y);

    let armed = app.armed == Some("open_card");
    let label = match (selected, armed) {
        (Some(id), true) => format!("Yakin? Buka kartu {}", g.players[id].name),
        (Some(id), false) => format!("Buka Kartu {}", g.players[id].name),
        (None, _) => "Pilih pemain dulu".to_string(),
    };
    if app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        &label,
        ButtonStyle::Danger,
        selected.is_some(),
    ) {
        if !armed {
            app.armed = Some("open_card");
        } else if let (Some(target), Some(s)) = (selected, app.session.as_mut()) {
            match s.open_card(&mut app.db, target) {
                Ok(outcome) => {
                    app.last_outcome = Some(outcome);
                    app.go(Screen::VoteResult);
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
        "Tidak Ada yang Dikeluarkan",
        ButtonStyle::Secondary,
    ) {
        if let Some(s) = app.session.as_mut() {
            match s.skip_elimination(&mut app.db) {
                Ok(outcome) => {
                    app.last_outcome = Some(outcome);
                    app.go(Screen::VoteResult);
                }
                Err(e) => app.toast(e.to_string()),
            }
        }
    }
}

pub fn draw_result(app: &mut App) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let g = &s.game;
    let names = |ids: &[usize]| {
        ids.iter()
            .map(|i| g.players[*i].name.clone())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let (headline, detail, color) = match app.last_outcome.clone() {
        Some(VoteOutcome::Eliminated(id)) => {
            let p = &g.players[id];
            (
                format!("Kartu {} dibuka", p.name),
                format!("Role-nya adalah {}.", p.role.label()),
                theme::DANGER,
            )
        }
        Some(VoteOutcome::Protected(id)) => (
            format!("{} selamat!", g.players[id].name),
            "Pemain ini dilindungi Doctor. Tidak ada eliminasi ronde ini.".to_string(),
            theme::SUCCESS,
        ),
        Some(VoteOutcome::TieRevote(ids)) => (
            "Suara seri".to_string(),
            format!("Seri antara {}. Lakukan satu kali revote.", names(&ids)),
            theme::WARN,
        ),
        Some(VoteOutcome::TieNoElimination(ids)) => (
            "Masih seri".to_string(),
            format!(
                "Revote tetap seri antara {}. Tidak ada eliminasi ronde ini.",
                names(&ids)
            ),
            theme::WARN,
        ),
        Some(VoteOutcome::Skipped) => (
            "Tidak ada yang dikeluarkan".to_string(),
            "Permainan lanjut ke ronde berikutnya.".to_string(),
            theme::MUTED,
        ),
        Some(VoteOutcome::NoVotes) | None => {
            ("Tidak ada suara".to_string(), String::new(), theme::MUTED)
        }
    };
    let tally: Vec<(String, usize)> = g
        .last_tally
        .iter()
        .map(|(id, c)| (g.players[*id].name.clone(), *c))
        .collect();
    let next_label = match g.phase {
        GamePhase::Revote => "Mulai Revote",
        GamePhase::MrWhiteGuess => "Tebakan Mr. White",
        GamePhase::Finished => "Lihat Hasil Akhir",
        _ => "Ronde Berikutnya",
    };

    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let top = app.ui.header("Hasil", None);
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    y += app.ui.paragraph_center(&headline, cx, y, w, 26.0, color) + 6.0;
    y += app
        .ui
        .paragraph_center(&detail, cx, y, w - 10.0, 15.0, theme::TEXT)
        + 16.0;
    if !tally.is_empty() {
        app.ui.text("Rekap suara", x, y, 15.0, theme::MUTED);
        y += 24.0;
    }
    let max = tally.first().map(|t| t.1).unwrap_or(1).max(1);
    for (name, count) in &tally {
        app.ui.rounded(x, y, w, 40.0, 8.0, theme::PANEL);
        let bar = (w - 120.0) * (*count as f32 / max as f32);
        app.ui
            .rounded(x + 110.0, y + 12.0, bar.max(6.0), 16.0, 6.0, theme::ACCENT);
        app.ui.text(name, x + 12.0, y + 11.0, 15.0, theme::TEXT);
        app.ui.text(
            &count.to_string(),
            x + w - 26.0,
            y + 11.0,
            16.0,
            theme::TEXT,
        );
        y += 46.0;
    }
    app.ui.end_scroll(y);
    if app
        .ui
        .button(x, footer, w, BTN_H, next_label, ButtonStyle::Primary)
    {
        app.last_outcome = None;
        app.route_by_phase();
    }
}
