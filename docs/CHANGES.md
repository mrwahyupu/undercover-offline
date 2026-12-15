# Perubahan dari prototipe awal

## Bug & ketidaksesuaian yang diperbaiki
1. **Mr. White ikut voting** — engine lama menghitung Mr. White sebagai pemilih, bertentangan dengan
   aturan ERD/README. Sekarang `can_vote` menolak Mr. White dan `resolve_votes` hanya menunggu pemilih sah.
   Di UI Mr. White tetap mendapat giliran layar (tanpa suara) agar identitasnya tidak terbongkar.
2. **Doctor melindungi diri sendiri** — DDL `player_action` punya `CHECK (actor_player_id <> target_player_id)`,
   jadi aksi ini akan gagal disimpan. Engine kini menolaknya.
3. **`start_next_round` rusak** — memeriksa fase `Discussion` lalu menyetel `Discussion` lagi dan
   menaikkan ronde dua kali. Dihapus; transisi ronde hanya lewat `finish_round`.
4. **Komposisi yang langsung dimenangkan Undercover** (mis. 4 pemain, 2 Undercover) diterima.
   `GameConfig::validate` sekarang mensyaratkan Undercover < non-Undercover.
5. **`VoteOutcome::Tie` ambigu** — dipisah menjadi `TieRevote` dan `TieNoElimination`.
6. **`HashMap` untuk suara** membuat urutan tidak deterministik; diganti `BTreeMap` dan rekap suara disimpan
   untuk layar hasil.
7. Pesan `GameError` kini dalam Bahasa Indonesia (sebelumnya `{:?}`).
8. Tebakan kosong Mr. White tidak pernah dianggap benar; normalisasi kata juga merapatkan spasi ganda.

## Ditambahkan
- Lapisan SQLite lengkap sesuai ERD (semua 10 tabel, constraint, index) dengan migrasi `user_version`.
- Transaksi voting persis urutan ERD §6 (simpan suara ballot aktif → hitung → revote/eliminasi →
  tebakan Mr. White → cek kemenangan → `game_result` → commit).
- Pemulihan sesi `IN_PROGRESS` (termasuk perlindungan Doctor, hasil Detective, dan Mr. White yang belum menebak).
- 41 unit test (engine, database, service end-to-end).
