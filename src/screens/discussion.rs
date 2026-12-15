//! Fase diskusi (layar publik).

use crate::app::App;
use crate::ui::{theme, ButtonStyle};

use super::common::{avatar, menu_button, BTN_H};

pub fn draw(app: &mut App) {
    menu_button(app);
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let g = &s.game;
    let alive = g.alive_players();
    let round = g.round;
    // Baris: (nama, hidup, role jika sudah dibuka, nomor giliran).
    let mut rows: Vec<(String, bool, Option<&'static str>, Option<usize>)> = g
        .speaking_order
        .iter()
        .enumerate()
        .filter(|(_, id)| g.players[**id].alive)
        .map(|(i, id)| (g.players[*id].name.clone(), true, None, Some(i + 1)))
        .collect();
    // Pemain hidup yang belum ada di urutan (mis. data lama) ditaruh di akhir.
    for id in &alive {
        if !g.speaking_order.contains(id) {
            rows.push((
                g.players[*id].name.clone(),
                true,
                None,
                Some(rows.len() + 1),
            ));
        }
    }
    rows.extend(
        g.players
            .iter()
            .filter(|p| !p.alive)
            .map(|p| (p.name.clone(), false, Some(p.role.label()), None)),
    );
    let alive_count = alive.len();

    let top = app.ui.header(
        &format!("Ronde {round}"),
        Some(&format!("{alive_count} pemain hidup. Urutan giliran diacak tiap ronde. Beri satu petunjuk tentang katamu tanpa menyebutnya.")),
    );
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    for (name, is_alive, role, turn) in &rows {
        let h = 50.0;
        app.ui.rounded(
            x,
            y,
            w,
            h,
            8.0,
            if *is_alive { theme::PANEL } else { theme::BG },
        );
        avatar(app, x + 26.0, y + h / 2.0, 16.0, name);
        let color = if *is_alive {
            theme::TEXT
        } else {
            theme::DISABLED
        };
        app.ui.text(name, x + 52.0, y + 15.0, 17.0, color);
        if let Some(r) = role {
            app.ui.rect(
                x + 52.0,
                y + 25.0,
                app.ui.measure(name, 17.0),
                1.5,
                theme::DISABLED,
            );
            let tw = app.ui.measure(r, 13.0);
            app.ui
                .text(r, x + w - tw - 12.0, y + 18.0, 13.0, theme::DANGER);
        } else if let Some(n) = turn {
            let label = if *n == 1 {
                "MULAI".to_string()
            } else {
                format!("#{n}")
            };
            let tw = app.ui.measure(&label, 13.0);
            app.ui
                .text(&label, x + w - tw - 12.0, y + 18.0, 13.0, theme::ACCENT_HI);
        }
        y += h + 6.0;
    }
    app.ui.end_scroll(y);

    if app
        .ui
        .button(x, footer, w, BTN_H, "Selesai Diskusi", ButtonStyle::Primary)
    {
        let res = app.session.as_mut().map(|s| s.end_discussion(&mut app.db));
        match res {
            Some(Ok(_)) => app.route_by_phase(),
            Some(Err(e)) => app.toast(e.to_string()),
            None => {}
        }
    }
}
