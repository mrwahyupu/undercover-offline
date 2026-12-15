# UNDERCOVER OFFLINE — Rust Edition

Game pass-and-play 4–16 pemain dalam satu perangkat Android. **100% offline**: tanpa server,
API, akun, iklan, analytics, maupun permission `INTERNET`. Semua data disimpan di SQLite lokal.

## Stack
- Rust stable + Macroquad 0.4 (UI)
- rusqlite 0.32 dengan SQLite *bundled* (dikompilasi ke dalam aplikasi)
- rand, serde/serde_json, libc (zona waktu lokal)
- Font DejaVu Sans (di-embed, lisensi di `assets/fonts/LICENSE-DejaVu.txt`)

Tidak ada crate HTTP/socket/TLS di dependency tree (`cargo tree --target aarch64-linux-android`).

## Arsitektur
```
src/
├── core/            # Game engine murni (tanpa UI/DB)
│   ├── model.rs     # Player, GameConfig (validasi 4–16 pemain & komposisi)
│   ├── role.rs      # Role, Team, mapping TEXT database
│   ├── game.rs      # Game, GamePhase, GameResult, GameError, reveal, urutan fase
│   ├── action.rs    # Doctor protect, Detective investigate
│   ├── voting.rs    # Vote, revote, eliminasi, tebakan Mr. White
│   ├── round.rs     # Transisi ronde
│   ├── victory.rs   # Kondisi menang + skor
│   ├── words.rs     # Katalog kata (di-embed dari assets/words/id.json)
│   └── tests.rs     # Unit test aturan
├── data/            # SQLite lokal
│   ├── database.rs  # Koneksi, PRAGMA, fallback in-memory
│   ├── migrations.rs# DDL ERD (PRAGMA user_version)
│   └── repositories/{word,session,player,round,statistics}_repository.rs
├── service/         # GameSession: engine + transaksi DB per aksi, resume sesi
├── ui/              # Toolkit UI immediate-mode (skala layar, scroll, input teks)
├── screens/         # Semua layar Macroquad
├── app.rs           # State aplikasi & navigasi
└── main.rs
```
Engine berjalan di memori. Database hanya ditulis saat aksi gameplay terjadi (bukan per frame).

## Fitur
- Setup 4–16 pemain (nama unik, diingat dari sesi terakhir), komposisi role + rekomendasi, pilihan kategori kata.
- Reveal role privat per pemain dengan layar “Serahkan perangkat ke …”.
- Diskusi dengan urutan bicara bergilir, aksi Doctor & Detective (layar privat),   buka kartu pemain yang dipilih kelompok, tebakan Mr. White, layar hasil dengan skor.
- Statistik per nama pemain, riwayat 100 permainan, katalog kata (aktif/nonaktif, tambah pasangan sendiri).
- Permainan tersimpan otomatis dan bisa dilanjutkan setelah aplikasi ditutup.

## Aturan v1.0
- Civilian, Doctor, dan Detective berada di tim Civilian dan menerima kata Civilian.
- Undercover menerima kata alternatif tetapi tidak diberi tahu perannya (layar reveal menampilkan
  CIVILIAN); perannya baru terbuka saat dikeluarkan. Mr. White tidak menerima kata.
- Doctor melindungi satu pemain hidup **lain** per ronde dari eliminasi voting.
- Detective memeriksa satu pemain hidup selain dirinya; role tepat hanya tampil di layar privat Detective.
- **Buka Kartu** (mulai v1.2): kelompok memutuskan secara lisan siapa yang dikeluarkan, pemandu
  memilih nama pemain itu dan kartunya dibuka (role diumumkan). Bisa juga “Tidak Ada yang Dikeluarkan”.
  Perlindungan Doctor tetap berlaku. (Engine masih menyimpan aturan voting rahasia + revote,
  tetapi tidak dipakai di UI.)
- Mr. White yang tereliminasi menebak kata Civilian; benar → Mr. White menang.
- Civilian menang jika tidak ada Undercover dan Mr. White yang hidup.
- Undercover menang jika Undercover hidup ≥ seluruh pemain non-Undercover yang hidup.
- Skor: pemenang +2 (+1 jika masih hidup); Mr. White yang menebak benar +3.

## Build, test, jalankan (desktop)
```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --release
```
Lokasi database desktop: `$XDG_DATA_HOME/undercover-offline/undercover.db`, atau
`~/.local/share/undercover-offline/undercover.db` (bisa di-override dengan env `UNDERCOVER_DB`).
Kontrol: klik/ketuk, geser untuk scroll, Esc = kembali/jeda.

Alat cek visual: `UNDERCOVER_DB=/tmp/tour.db cargo run --example screenshot_tour -- /tmp/tour`
merender semua layar ke PNG.

## Android
Lihat [docs/ANDROID.md](docs/ANDROID.md). Ringkas: `cargo quad-apk build --release`
(target `aarch64-linux-android`, tanpa permission apa pun).

## Catatan perubahan dari prototipe
Lihat [docs/CHANGES.md](docs/CHANGES.md).
