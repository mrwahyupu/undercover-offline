//! Setup pemain dan konfigurasi role.

use crate::app::{App, Screen};
use crate::core::words::normalize_word;
use crate::core::{GameConfig, MAX_PLAYERS, MIN_PLAYERS};
use crate::data::repositories::word_repository;
use crate::ui::{theme, ButtonStyle};

use super::common::BTN_H;

pub const MAX_NAME_CHARS: usize = 16;

/// Validasi nama: tidak kosong dan unik (statistik dicatat per nama).
pub fn validate_names(names: &[String]) -> Result<Vec<String>, String> {
    let cleaned: Vec<String> = names
        .iter()
        .map(|n| n.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect();
    if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&cleaned.len()) {
        return Err(format!("Jumlah pemain harus {MIN_PLAYERS}-{MAX_PLAYERS}."));
    }
    if let Some(i) = cleaned.iter().position(|n| n.is_empty()) {
        return Err(format!("Nama pemain #{} masih kosong.", i + 1));
    }
    for (i, n) in cleaned.iter().enumerate() {
        if cleaned[..i]
            .iter()
            .any(|m| normalize_word(m) == normalize_word(n))
        {
            return Err(format!("Nama \"{n}\" dipakai lebih dari sekali."));
        }
    }
    Ok(cleaned)
}

pub fn draw_players(app: &mut App) {
    let count = app.setup.names.len();
    let top = app.ui.header(
        "Pemain",
        Some(&format!(
            "{count} pemain (min {MIN_PLAYERS}, maks {MAX_PLAYERS}). Ketuk nama untuk mengubah."
        )),
    );
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    let err_h = if app.setup.error.is_some() { 26.0 } else { 0.0 };
    app.ui.begin_scroll(top, footer - 10.0 - err_h);
    let mut y = top + 4.0;
    let row_h = 50.0;
    let mut remove = None;
    for i in 0..count {
        app.ui.text_center(
            &format!("{}", i + 1),
            x + 14.0,
            y + 16.0,
            16.0,
            theme::MUTED,
        );
        let mut name = std::mem::take(&mut app.setup.names[i]);
        app.ui.text_field(
            i as u32 + 1,
            x + 32.0,
            y,
            w - 32.0 - 54.0,
            row_h - 8.0,
            &mut name,
            "Nama pemain",
            MAX_NAME_CHARS,
        );
        app.setup.names[i] = name;
        if app.ui.button_enabled(
            x + w - 46.0,
            y,
            46.0,
            row_h - 8.0,
            "X",
            ButtonStyle::Ghost,
            count > MIN_PLAYERS,
        ) {
            remove = Some(i);
        }
        y += row_h;
    }
    if count < MAX_PLAYERS {
        if app.ui.button(
            x,
            y + 4.0,
            w,
            46.0,
            "+ Tambah Pemain",
            ButtonStyle::Secondary,
        ) {
            app.setup.names.push(format!("Pemain {}", count + 1));
        }
        y += 54.0;
    }
    app.ui.end_scroll(y);
    if let Some(i) = remove {
        app.setup.names.remove(i);
    }
    if let Some(err) = &app.setup.error {
        app.ui
            .paragraph_center(err, x + w / 2.0, footer - 30.0, w, 14.0, theme::DANGER);
    }
    if app.ui.button(
        x,
        footer,
        w,
        BTN_H,
        "Lanjut: Atur Role",
        ButtonStyle::Primary,
    ) {
        match validate_names(&app.setup.names) {
            Ok(names) => {
                if names.len() != app.setup.names.len()
                    || app.setup.config.validate(names.len()).is_err()
                {
                    app.setup.config = GameConfig::recommended(names.len());
                }
                app.setup.names = names;
                app.setup.error = None;
                app.go(Screen::Roles);
            }
            Err(e) => app.setup.error = Some(e),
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
        app.setup.error = None;
        app.go(Screen::Home);
    }
}

pub fn draw_roles(app: &mut App) {
    let n = app.setup.names.len();
    let top = app
        .ui
        .header("Komposisi Role", Some(&format!("{n} pemain")));
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(2, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    let c = app.setup.config.clone();
    let max_uc = (n - 1) / 2;
    if let Some(v) = app
        .ui
        .stepper(x, y, w, "Undercover", c.undercover_count, 1, max_uc.max(1))
    {
        app.setup.config.undercover_count = v;
    }
    y += 60.0;
    if let Some(v) = app.ui.stepper(x, y, w, "Mr. White", c.mr_white_count, 0, 1) {
        app.setup.config.mr_white_count = v;
    }
    y += 60.0;
    if let Some(v) = app.ui.stepper(x, y, w, "Doctor", c.doctor_count, 0, 1) {
        app.setup.config.doctor_count = v;
    }
    y += 60.0;
    if let Some(v) = app
        .ui
        .stepper(x, y, w, "Detective", c.detective_count, 0, 1)
    {
        app.setup.config.detective_count = v;
    }
    y += 60.0;
    let civ = n.saturating_sub(app.setup.config.special_count());
    app.ui.rounded(x, y, w, 46.0, 8.0, theme::PANEL);
    app.ui.text(
        "Civilian (otomatis)",
        x + 14.0,
        y + 14.0,
        17.0,
        theme::MUTED,
    );
    app.ui
        .text_center(&civ.to_string(), x + w - 74.0, y + 12.0, 22.0, theme::TEXT);
    y += 56.0;
    if app
        .ui
        .button(x, y, w, 42.0, "Gunakan Rekomendasi", ButtonStyle::Ghost)
    {
        app.setup.config = GameConfig::recommended(n);
    }
    y += 56.0;

    // Pilihan kategori kata.
    app.ui.text("Kategori kata", x, y, 16.0, theme::MUTED);
    y += 26.0;
    let label = match &app.setup.category {
        Some((_, name)) => name.clone(),
        None => "Semua kategori".to_string(),
    };
    let enabled = word_repository::count_enabled(
        &app.db.conn,
        app.setup.category.as_ref().map(|(id, _)| id.as_str()),
    )
    .unwrap_or(0);
    if app.ui.select_row(
        x,
        y,
        w,
        52.0,
        &format!("{label}  >"),
        Some(&format!(
            "{enabled} pasangan kata aktif - ketuk untuk ganti"
        )),
        false,
    ) {
        cycle_category(app);
    }
    y += 62.0;
    let error = app
        .setup
        .config
        .validate(n)
        .err()
        .or_else(|| app.setup.error.clone());
    if let Some(err) = &error {
        y += app.ui.paragraph(err, x, y, w, 14.0, theme::DANGER);
    }
    app.ui.end_scroll(y + 10.0);

    let valid = app.setup.config.validate(n).is_ok() && enabled > 0;
    if app.ui.button_enabled(
        x,
        footer,
        w,
        BTN_H,
        "Mulai Permainan",
        ButtonStyle::Primary,
        valid,
    ) {
        let names = app.setup.names.clone();
        app.start_game(names);
    }
    if app.ui.button(
        x,
        footer + BTN_H + 10.0,
        w,
        BTN_H,
        "Kembali",
        ButtonStyle::Secondary,
    ) {
        app.go(Screen::Setup);
    }
}

fn cycle_category(app: &mut App) {
    let cats: Vec<_> = app
        .words
        .categories
        .iter()
        .filter(|c| c.enabled > 0)
        .collect();
    let current = app.setup.category.as_ref().map(|(id, _)| id.clone());
    let idx = current.and_then(|id| cats.iter().position(|c| c.category_id == id));
    app.setup.category = match idx {
        None => cats
            .first()
            .map(|c| (c.category_id.clone(), c.name.clone())),
        Some(i) if i + 1 < cats.len() => {
            Some((cats[i + 1].category_id.clone(), cats[i + 1].name.clone()))
        }
        Some(_) => None,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_validation() {
        let n = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(validate_names(&n(&["A", "B", "C"])).is_err());
        assert!(validate_names(&n(&["A", "B", "C", " "])).is_err());
        assert!(validate_names(&n(&["Ani", "Budi", "ani ", "Cici"])).is_err());
        assert_eq!(
            validate_names(&n(&[" Ani  Sari", "B", "C", "D"])).unwrap()[0],
            "Ani Sari"
        );
    }
}
