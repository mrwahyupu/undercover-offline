//! Layar netral untuk perangkat bersama: serah perangkat, gerbang aksi, konfirmasi keluar.

use crate::app::{App, PassPurpose, Screen};
use crate::core::Role;
use crate::ui::{theme, ButtonStyle};

pub const BTN_H: f32 = 54.0;

/// Tombol kecil "Menu" di pojok kanan atas layar permainan.
pub fn menu_button(app: &mut App) {
    let w = 74.0;
    if app.ui.button(
        app.ui.w - w - 10.0,
        10.0,
        w,
        34.0,
        "Menu",
        ButtonStyle::Ghost,
    ) {
        let current = app.screen.clone();
        app.screen = Screen::QuitConfirm(Box::new(current));
        app.ui.reset_screen();
    }
}

pub fn player_name(app: &App, id: usize) -> String {
    app.session
        .as_ref()
        .and_then(|s| s.game.players.get(id))
        .map(|p| p.name.clone())
        .unwrap_or_default()
}

/// Ikon bulat sederhana dengan inisial nama.
pub fn avatar(app: &App, cx: f32, cy: f32, r: f32, name: &str) {
    let ui = &app.ui;
    let hue = (crate::core::words::fnv1a(name) % 360) as f32 / 360.0;
    let color = macroquad::color::hsl_to_rgb(hue, 0.45, 0.45);
    ui.rounded(cx - r, cy - r, r * 2.0, r * 2.0, r, color);
    let initial: String = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_default();
    ui.text_center(&initial, cx, cy - r * 0.45, r * 0.9, theme::TEXT);
}

pub fn draw_pass_device(app: &mut App, purpose: PassPurpose) {
    let (id, title, note) = match purpose {
        PassPurpose::Reveal(id) => (
            id,
            "LIHAT ROLE",
            "Pastikan tidak ada pemain lain yang melihat layar sebelum menekan tombol.",
        ),
        PassPurpose::Vote(id) => (
            id,
            if app
                .session
                .as_ref()
                .is_some_and(|s| s.game.ballot_number() == 2)
            {
                "REVOTE RAHASIA"
            } else {
                "VOTING RAHASIA"
            },
            "Pilihanmu tidak akan ditampilkan ke pemain lain.",
        ),
    };
    let name = player_name(app, id);
    menu_button(app);
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let mut y = app.ui.h * 0.16;
    app.ui.text_center(title, cx, y, 15.0, theme::MUTED);
    y += 30.0;
    app.ui
        .text_center("Serahkan perangkat ke", cx, y, 18.0, theme::MUTED);
    y += 50.0;
    avatar(app, cx, y + 30.0, 34.0, &name);
    y += 80.0;
    app.ui.paragraph_center(&name, cx, y, w, 30.0, theme::TEXT);
    y += 60.0;
    app.ui
        .paragraph_center(note, cx, y, w - 20.0, 14.0, theme::MUTED);

    if let Some(s) = &app.session {
        let progress = match purpose {
            PassPurpose::Reveal(_) => format!(
                "{} / {} pemain sudah melihat",
                s.game.revealed_players.len(),
                s.game.players.len()
            ),
            PassPurpose::Vote(_) => {
                format!("Suara {} / {}", app.vote_pos + 1, app.vote_queue.len())
            }
        };
        app.ui
            .text_center(&progress, cx, app.ui.h - 130.0, 14.0, theme::MUTED);
    }

    let by = app.ui.footer_top(1, BTN_H);
    if app.ui.button(
        x,
        by,
        w,
        BTN_H,
        &format!("Saya {name}"),
        ButtonStyle::Primary,
    ) {
        match purpose {
            PassPurpose::Reveal(player) => app.go(Screen::Reveal {
                player,
                shown: false,
            }),
            PassPurpose::Vote(voter) => app.go(Screen::Vote {
                voter,
                selected: None,
            }),
        }
    }
}

pub fn draw_role_gate(app: &mut App, role: Role) {
    menu_button(app);
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let mut y = app.ui.h * 0.18;
    let (title, body) = match role {
        Role::Doctor => (
            "GILIRAN DOCTOR",
            "Semua pemain tutup mata. Serahkan perangkat kepada DOCTOR secara diam-diam. Doctor memilih satu pemain lain untuk dilindungi dari eliminasi voting ronde ini.",
        ),
        _ => (
            "GILIRAN DETECTIVE",
            "Semua pemain tutup mata. Serahkan perangkat kepada DETECTIVE secara diam-diam. Detective memeriksa role satu pemain lain.",
        ),
    };
    app.ui.text_center("MALAM", cx, y, 15.0, theme::MUTED);
    y += 30.0;
    app.ui.text_center(title, cx, y, 28.0, theme::TEXT);
    y += 60.0;
    app.ui
        .paragraph_center(body, cx, y, w - 10.0, 16.0, theme::MUTED);
    let by = app.ui.footer_top(1, BTN_H);
    if app.ui.button(
        x,
        by,
        w,
        BTN_H,
        &format!("Saya {}", role.label()),
        ButtonStyle::Primary,
    ) {
        match role {
            Role::Doctor => app.go(Screen::DoctorAction { selected: None }),
            _ => app.go(Screen::DetectiveAction { selected: None }),
        }
    }
}

pub fn draw_handback(app: &mut App) {
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let y = app.ui.h * 0.3;
    app.ui
        .text_center("Aksi tersimpan", cx, y, 26.0, theme::TEXT);
    app.ui.paragraph_center(
        "Kembalikan perangkat ke tengah. Semua pemain boleh membuka mata.",
        cx,
        y + 50.0,
        w - 20.0,
        16.0,
        theme::MUTED,
    );
    let by = app.ui.footer_top(1, BTN_H);
    if app
        .ui
        .button(x, by, w, BTN_H, "Lanjut", ButtonStyle::Primary)
    {
        app.route_by_phase();
    }
}

pub fn draw_quit_confirm(app: &mut App, prev: Screen) {
    let (x, w) = app.ui.column();
    let cx = x + w / 2.0;
    let y = app.ui.h * 0.22;
    app.ui
        .text_center("Jeda Permainan", cx, y, 26.0, theme::TEXT);
    app.ui.paragraph_center(
        "Permainan tersimpan otomatis di perangkat ini dan bisa dilanjutkan dari menu utama.",
        cx,
        y + 46.0,
        w - 20.0,
        15.0,
        theme::MUTED,
    );
    let by = app.ui.footer_top(3, BTN_H);
    if app
        .ui
        .button(x, by, w, BTN_H, "Lanjutkan Permainan", ButtonStyle::Primary)
    {
        // Kembali ke layar netral agar info privat tidak langsung terlihat.
        if prev.is_in_game() {
            app.route_by_phase();
        } else {
            app.go(prev);
        }
    }
    if app.ui.button(
        x,
        by + BTN_H + 10.0,
        w,
        BTN_H,
        "Simpan & Keluar ke Menu",
        ButtonStyle::Secondary,
    ) {
        app.session = None;
        app.go(Screen::Home);
    }
    let armed = app.armed == Some("abandon");
    let label = if armed {
        "Ketuk lagi untuk mengakhiri"
    } else {
        "Akhiri Permainan"
    };
    if app.ui.button(
        x,
        by + 2.0 * (BTN_H + 10.0),
        w,
        BTN_H,
        label,
        ButtonStyle::Danger,
    ) {
        if armed {
            app.abandon_game();
        } else {
            app.armed = Some("abandon");
        }
    }
}
