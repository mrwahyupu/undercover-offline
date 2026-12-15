//! Voting rahasia per pemain dan pengumuman hasil.

use crate::app::{App, Screen};
use crate::core::{GamePhase, VoteOutcome};
use crate::ui::{theme, ButtonStyle};

use super::common::{menu_button, player_name, BTN_H};

pub fn draw_ballot(app: &mut App, voter: usize, selected: Option<usize>) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let g = &s.game;
    let name = player_name(app, voter);
    let can_vote = g.can_vote(voter);
    let ballot = g.ballot_number();
    let targets: Vec<(usize, String)> = g
        .vote_targets(voter)
        .into_iter()
        .map(|id| (id, g.players[id].name.clone()))
        .collect();
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(1, BTN_H);

    if !can_vote {
        // Layar privat Mr. White: tetap mendapat giliran agar identitas tidak terbongkar.
        let cx = x + w / 2.0;
        let y = app.ui.h * 0.25;
        app.ui.text_center(&name, cx, y, 26.0, theme::TEXT);
        app.ui.paragraph_center(
            "Sebagai Mr. White, suaramu tidak dihitung pada voting. Tunggu sebentar agar giliranmu terlihat normal, lalu tekan Lanjut.",
            cx,
            y + 50.0,
            w - 20.0,
            16.0,
            theme::MUTED,
        );
        if app
            .ui
            .button(x, footer, w, BTN_H, "Lanjut", ButtonStyle::Primary)
        {
            app.next_voter();
        }
        return;
    }

    let title = if ballot == 2 { "Revote" } else { "Voting" };
    let top = app.ui.header(
        title,
        Some(&format!("{name}, pilih pemain yang kamu curigai.")),
    );
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    for (id, target_name) in &targets {
        if app
            .ui
            .select_row(x, y, w, 50.0, target_name, None, selected == Some(*id))
        {
            app.screen = Screen::Vote {
                voter,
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
        "Kirim Suara",
        ButtonStyle::Danger,
        selected.is_some(),
    ) {
        if let (Some(target), Some(s)) = (selected, app.session.as_mut()) {
            match s.cast_vote(voter, target) {
                Ok(()) => app.next_voter(),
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
                format!("{} tereliminasi", p.name),
                format!("Role-nya adalah {}.", p.role.label()),
                theme::DANGER,
            )
        }
        Some(VoteOutcome::Protected(id)) => (
            format!("{} selamat!", g.players[id].name),
            "Pemain dengan suara terbanyak dilindungi Doctor. Tidak ada eliminasi ronde ini."
                .to_string(),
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
    let top = app.ui.header("Hasil Voting", None);
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    y += app.ui.paragraph_center(&headline, cx, y, w, 26.0, color) + 6.0;
    y += app
        .ui
        .paragraph_center(&detail, cx, y, w - 10.0, 15.0, theme::TEXT)
        + 16.0;
    app.ui.text("Rekap suara", x, y, 15.0, theme::MUTED);
    y += 24.0;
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
