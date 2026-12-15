use crate::app::{App, Screen};
use crate::ui::{theme, ButtonStyle};

use super::common::BTN_H;

const RULES: &[(&str, &str)] = &[
    ("Persiapan", "4-16 pemain memakai satu perangkat. Setiap pemain melihat role dan katanya secara rahasia, lalu menyerahkan perangkat ke pemain berikutnya."),
    ("Role", "CIVILIAN menerima kata Civilian. UNDERCOVER menerima kata yang mirip tetapi berbeda, dan TIDAK diberi tahu bahwa ia Undercover (layarnya menampilkan CIVILIAN); perannya baru terlihat saat kartunya dibuka. MR. WHITE tidak menerima kata. DOCTOR dan DETECTIVE menerima kata Civilian dan menang bersama tim Civilian."),
    ("Diskusi", "Bergiliran, setiap pemain hidup menjelaskan katanya dengan satu petunjuk tanpa menyebut kata itu."),
    ("Doctor", "Setiap ronde Doctor boleh melindungi satu pemain hidup lain. Jika kartu pemain itu dibuka, ia selamat dan tidak keluar."),
    ("Detective", "Setiap ronde Detective boleh memeriksa satu pemain hidup lain dan melihat role tepatnya. Hasil hanya muncul di layar privat Detective."),
    ("Buka Kartu", "Setelah diskusi, semua pemain memutuskan bersama secara lisan (misalnya menunjuk serentak) siapa yang dicurigai. Pemandu memilih nama pemain itu di layar lalu membuka kartunya: role-nya diumumkan dan ia keluar dari permainan. Jika tidak ada kesepakatan, pilih \"Tidak Ada yang Dikeluarkan\"."),
    ("Mr. White", "Jika Mr. White tereliminasi, ia mendapat satu kesempatan menebak kata Civilian. Tebakan benar membuat Mr. White menang sendirian."),
    ("Kemenangan", "Tim Civilian menang jika tidak ada Undercover dan Mr. White yang hidup. Undercover menang jika jumlah Undercover hidup sama dengan atau lebih dari seluruh pemain non-Undercover yang hidup."),
    ("Skor", "Pemenang mendapat 2 poin, +1 jika masih hidup di akhir permainan. Mr. White yang menebak benar mendapat 3 poin."),
    ("Offline", "Aplikasi tidak memakai internet, server, akun, maupun iklan. Semua data (kata, riwayat, statistik) disimpan di SQLite lokal perangkat ini."),
];

pub fn draw(app: &mut App) {
    let top = app.ui.header("Aturan Main", Some("Versi 1.0"));
    let (x, w) = app.ui.column();
    let footer = app.ui.footer_top(1, BTN_H);
    app.ui.begin_scroll(top, footer - 10.0);
    let mut y = top + 4.0;
    for (title, body) in RULES {
        app.ui.text(title, x, y, 18.0, theme::ACCENT_HI);
        y += 26.0;
        y += app.ui.paragraph(body, x, y, w, 15.0, theme::TEXT);
        y += 14.0;
    }
    app.ui.end_scroll(y);
    if app
        .ui
        .button(x, footer, w, BTN_H, "Kembali", ButtonStyle::Secondary)
    {
        app.go(Screen::Home);
    }
}
