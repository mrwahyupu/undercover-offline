//! Pengelolaan katalog kata lokal (aktif/nonaktif, tambah pasangan).

use crate::app::{App, Screen};
use crate::core::WordPair;
use crate::data::repositories::word_repository;
use crate::ui::{theme, ButtonStyle};

use super::common::BTN_H;

pub fn draw_categories(app: &mut App) {
    let top = app.ui.header(
        "Katalog Kata",
        Some("Aktifkan kategori atau tambah pasangan kata sendiri."),
    );
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    let cats = app.words.categories.clone();
    let mut changed = false;
    for c in &cats {
        let h = 56.0;
        let open = app.ui.select_row(
            x,
            y,
            w - 70.0,
            h,
            &c.name,
            Some(&format!(
                "{}/{} aktif - ketuk untuk detail",
                c.enabled, c.total
            )),
            false,
        );
        if open {
            app.go(Screen::WordPairs {
                category_id: c.category_id.clone(),
                name: c.name.clone(),
            });
            return;
        }
        if app.ui.toggle(x + w - 58.0, y + 14.0, c.enabled > 0) {
            let _ =
                word_repository::set_category_enabled(&app.db.conn, &c.category_id, c.enabled == 0);
            changed = true;
        }
        y += h + 6.0;
    }

    y += 14.0;
    app.ui
        .text("Tambah pasangan kata", x, y, 17.0, theme::ACCENT_HI);
    y += 30.0;
    let fields: [(u32, &str); 3] = [
        (501, "Kategori (mis. Hewan)"),
        (502, "Kata Civilian"),
        (503, "Kata Undercover"),
    ];
    for (id, placeholder) in fields {
        let target = match id {
            501 => &mut app.words.new_category,
            502 => &mut app.words.new_civilian,
            _ => &mut app.words.new_undercover,
        };
        let mut value = std::mem::take(target);
        app.ui
            .text_field(id, x, y, w, 46.0, &mut value, placeholder, 24);
        match id {
            501 => app.words.new_category = value,
            502 => app.words.new_civilian = value,
            _ => app.words.new_undercover = value,
        }
        y += 54.0;
    }
    if let Some(msg) = &app.words.message {
        y += app.ui.paragraph(msg, x, y, w, 14.0, theme::MUTED) + 4.0;
    }
    if app
        .ui
        .button(x, y, w, 46.0, "Simpan Pasangan", ButtonStyle::Success)
    {
        let pair = WordPair::new(
            &app.words.new_category,
            &app.words.new_civilian,
            &app.words.new_undercover,
        );
        app.words.message = Some(if !pair.is_valid() {
            "Isi ketiga kolom, dan kedua kata harus berbeda.".to_string()
        } else {
            match word_repository::insert_pair(&app.db.conn, &pair) {
                Ok(true) => {
                    app.words.new_civilian.clear();
                    app.words.new_undercover.clear();
                    changed = true;
                    format!("Tersimpan: {} / {}", pair.civilian, pair.undercover)
                }
                Ok(false) => "Pasangan ini sudah ada.".to_string(),
                Err(e) => format!("Gagal menyimpan: {e}"),
            }
        });
    }
    y += 56.0;
    app.ui.end_scroll(y);
    if changed {
        app.reload_categories();
    }
    if app
        .ui
        .button(x, footer, w, BTN_H, "Kembali", ButtonStyle::Secondary)
    {
        app.words.message = None;
        app.go(Screen::Home);
    }
}

pub fn draw_pairs(app: &mut App, category_id: &str, name: &str) {
    let top = app.ui.header(name, Some("Kata Civilian / kata Undercover"));
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    let mut toggled = None;
    for (i, sp) in app.words.pairs.iter().enumerate() {
        let h = 50.0;
        app.ui.rounded(x, y, w, h, 8.0, theme::PANEL);
        let color = if sp.enabled {
            theme::TEXT
        } else {
            theme::DISABLED
        };
        app.ui.text(
            &format!("{} / {}", sp.pair.civilian, sp.pair.undercover),
            x + 12.0,
            y + 16.0,
            16.0,
            color,
        );
        y += h + 6.0;
        let _ = i;
    }
    // Toggle digambar setelah teks agar berada di atas kartu.
    let mut ty = top + 4.0;
    for i in 0..app.words.pairs.len() {
        let on = app.words.pairs[i].enabled;
        if app.ui.toggle(x + w - 62.0, ty + 11.0, on) {
            toggled = Some(i);
        }
        ty += 56.0;
    }
    app.ui.end_scroll(y);
    if let Some(i) = toggled {
        let sp = &mut app.words.pairs[i];
        sp.enabled = !sp.enabled;
        if let Err(e) = word_repository::set_pair_enabled(&app.db.conn, &sp.pair.id, sp.enabled) {
            app.toast(e.to_string());
        }
    }
    if app
        .ui
        .button(x, footer, w, BTN_H, "Kembali", ButtonStyle::Secondary)
    {
        let _ = category_id;
        app.go(Screen::Words);
    }
}
