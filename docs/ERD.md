# UNDERCOVER OFFLINE — ERD & Implementasi Data
Versi dokumen: 1.0  
Target: Android offline, Rust + Macroquad  
Database: SQLite lokal (opsional untuk tahap persistence); tidak ada server/API/network.

## 1. Tujuan dokumen

Dokumen ini menjadi spesifikasi data untuk implementasi UNDERCOVER OFFLINE oleh Claude atau developer lain. ERD ini memodelkan data yang perlu disimpan secara lokal: konfigurasi, daftar pemain, role, pasangan kata, sesi permainan, ronde, aksi karakter, voting, eliminasi, dan hasil.

**Penting:** game engine tetap berjalan di memori. Database hanya untuk menyimpan katalog kata, pengaturan, statistik, dan riwayat. Tidak ada sinkronisasi online.

## 2. Aturan gameplay yang menjadi dasar

- 4–16 pemain per sesi.
- Role: `CIVILIAN`, `UNDERCOVER`, `MR_WHITE`, `DOCTOR`, `DETECTIVE`.
- Civilian, Doctor, dan Detective menerima kata Civilian.
- Undercover menerima kata Undercover.
- Mr. White tidak menerima kata.
- Doctor dapat melindungi satu pemain hidup per ronde.
- Detective dapat memeriksa satu pemain hidup selain dirinya per ronde. Hasil role hanya ditampilkan kepada Detective.
- Semua pemain hidup kecuali Mr. White memberikan satu suara kepada pemain hidup lain.
- Pemain dengan suara terbanyak dieliminasi.
- Jika hasil tertinggi seri, lakukan satu revote. Jika masih seri, tidak ada eliminasi.
- Jika target terlindungi Doctor, target tidak tereliminasi.
- Mr. White yang tereliminasi mendapat satu kesempatan menebak kata Civilian. Tebakan benar membuat Mr. White menang.
- Civilian menang jika tidak ada Undercover dan Mr. White yang hidup.
- Undercover menang jika jumlah Undercover hidup >= jumlah seluruh pemain non-Undercover yang hidup.
- Doctor dan Detective menang bersama tim Civilian.

## 3. ERD (Mermaid)

```mermaid
erDiagram
    GAME_SESSION ||--o{ GAME_PLAYER : contains
    GAME_SESSION ||--o{ GAME_ROUND : has
    GAME_SESSION ||--o| GAME_RESULT : produces
    WORD_CATEGORY ||--o{ WORD_PAIR : groups
    WORD_PAIR ||--o{ GAME_SESSION : selected_for
    GAME_PLAYER ||--o{ PLAYER_ACTION : performs
    GAME_ROUND ||--o{ PLAYER_ACTION : records
    GAME_PLAYER ||--o{ VOTE : casts
    GAME_ROUND ||--o{ VOTE : contains
    GAME_PLAYER ||--o{ PLAYER_ELIMINATION : may_be_target
    GAME_ROUND ||--o| PLAYER_ELIMINATION : resolves
    GAME_PLAYER ||--o{ PLAYER_STAT : accumulates

    GAME_SESSION {
        TEXT session_id PK
        TEXT status
        INTEGER player_count
        TEXT word_pair_id FK
        TEXT created_at
        TEXT finished_at
        INTEGER current_round
    }

    GAME_PLAYER {
        TEXT game_player_id PK
        TEXT session_id FK
        INTEGER seat_order
        TEXT display_name
        TEXT role
        TEXT secret_word
        INTEGER is_alive
        INTEGER score
    }

    GAME_ROUND {
        TEXT round_id PK
        TEXT session_id FK
        INTEGER round_number
        TEXT phase
        INTEGER revote_used
        TEXT started_at
        TEXT ended_at
    }

    WORD_CATEGORY {
        TEXT category_id PK
        TEXT name
    }

    WORD_PAIR {
        TEXT word_pair_id PK
        TEXT category_id FK
        TEXT civilian_word
        TEXT undercover_word
        INTEGER is_enabled
    }

    PLAYER_ACTION {
        TEXT action_id PK
        TEXT round_id FK
        TEXT actor_player_id FK
        TEXT target_player_id FK
        TEXT action_type
        TEXT result_role
        TEXT created_at
    }

    VOTE {
        TEXT vote_id PK
        TEXT round_id FK
        TEXT voter_player_id FK
        TEXT target_player_id FK
        INTEGER ballot_number
    }

    PLAYER_ELIMINATION {
        TEXT elimination_id PK
        TEXT round_id FK
        TEXT player_id FK
        TEXT reason
        TEXT revealed_role
        TEXT mr_white_guess
        INTEGER mr_white_guess_correct
    }

    GAME_RESULT {
        TEXT result_id PK
        TEXT session_id FK
        TEXT winning_team
        TEXT winning_player_id FK
        TEXT civilian_word
        TEXT undercover_word
        TEXT completed_at
    }

    PLAYER_STAT {
        TEXT stat_id PK
        TEXT player_name_key
        INTEGER games_played
        INTEGER games_won
        INTEGER civilian_wins
        INTEGER undercover_wins
        INTEGER mr_white_wins
    }
```

## 4. Definisi tabel dan relasi

### 4.1 `word_category`
Kategori pasangan kata, misalnya Hewan, Makanan, Pendidikan, Tempat.

### 4.2 `word_pair`
Menyimpan dua kata yang saling berkaitan:
- `civilian_word`: kata untuk Civilian, Doctor, Detective.
- `undercover_word`: kata untuk Undercover.
- Mr. White tidak mendapatkan kata apa pun.

### 4.3 `game_session`
Satu pertandingan dari mulai setup hingga selesai. Menyimpan pasangan kata terpilih, status sesi, jumlah pemain, dan ronde terakhir.

### 4.4 `game_player`
Snapshot pemain di dalam satu sesi. Role dan secret word disimpan di sini untuk memulihkan sesi yang belum selesai. Jangan pernah menampilkan seluruh record pemain ke layar publik.

### 4.5 `game_round`
Satu putaran diskusi dan voting. `revote_used` memastikan revote hanya dilakukan satu kali dalam ronde yang sama.

### 4.6 `player_action`
Mencatat aksi role:
- `DOCTOR_PROTECT`
- `DETECTIVE_INVESTIGATE`
Aksi harus memiliki aktor dan target. Hasil investigasi disimpan lokal dan hanya boleh ditampilkan pada layar privat Detective.

### 4.7 `vote`
Satu suara dari satu pemain hidup pada satu ballot. `ballot_number=1` adalah voting pertama dan `ballot_number=2` adalah revote. Mr. White yang sudah dieliminasi tidak dapat memilih.

### 4.8 `player_elimination`
Mencatat hasil eliminasi setelah voting. Jika target dilindungi Doctor, tidak dibuat record eliminasi. Jika target adalah Mr. White, simpan tebakan dan status benar/salah.

### 4.9 `game_result`
Satu hasil akhir untuk setiap sesi:
- `CIVILIAN`
- `UNDERCOVER`
- `MR_WHITE`

### 4.10 `player_stat`
Statistik lokal berdasarkan nama pemain yang dinormalisasi. Statistik bersifat opsional dan bukan identitas akun.

## 5. SQLite DDL

DDL berikut dapat dijalankan pada SQLite lokal. Gunakan foreign key dan transaksi untuk setiap penyelesaian voting/ronde.

```sql
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS word_category (
    category_id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE
);

CREATE TABLE IF NOT EXISTS word_pair (
    word_pair_id TEXT PRIMARY KEY,
    category_id TEXT NOT NULL,
    civilian_word TEXT NOT NULL,
    undercover_word TEXT NOT NULL,
    is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0, 1)),
    FOREIGN KEY (category_id) REFERENCES word_category(category_id),
    CHECK (lower(trim(civilian_word)) <> lower(trim(undercover_word)))
);

CREATE TABLE IF NOT EXISTS game_session (
    session_id TEXT PRIMARY KEY,
    status TEXT NOT NULL CHECK (status IN ('SETUP','IN_PROGRESS','FINISHED','ABANDONED')),
    player_count INTEGER NOT NULL CHECK (player_count BETWEEN 4 AND 16),
    word_pair_id TEXT NOT NULL,
    current_round INTEGER NOT NULL DEFAULT 1 CHECK (current_round >= 1),
    created_at TEXT NOT NULL,
    finished_at TEXT,
    FOREIGN KEY (word_pair_id) REFERENCES word_pair(word_pair_id)
);

CREATE TABLE IF NOT EXISTS game_player (
    game_player_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    seat_order INTEGER NOT NULL CHECK (seat_order BETWEEN 1 AND 16),
    display_name TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    secret_word TEXT,
    is_alive INTEGER NOT NULL DEFAULT 1 CHECK (is_alive IN (0, 1)),
    score INTEGER NOT NULL DEFAULT 0 CHECK (score >= 0),
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    UNIQUE (session_id, seat_order),
    CHECK (
        (role = 'MR_WHITE' AND secret_word IS NULL) OR
        (role <> 'MR_WHITE' AND secret_word IS NOT NULL)
    )
);

CREATE TABLE IF NOT EXISTS game_round (
    round_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL,
    round_number INTEGER NOT NULL CHECK (round_number >= 1),
    phase TEXT NOT NULL CHECK (phase IN (
        'REVEAL','DISCUSSION','DOCTOR_ACTION','DETECTIVE_ACTION',
        'VOTING','REVOTE','MR_WHITE_GUESS','FINISHED'
    )),
    revote_used INTEGER NOT NULL DEFAULT 0 CHECK (revote_used IN (0, 1)),
    started_at TEXT NOT NULL,
    ended_at TEXT,
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    UNIQUE (session_id, round_number)
);

CREATE TABLE IF NOT EXISTS player_action (
    action_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    actor_player_id TEXT NOT NULL,
    target_player_id TEXT NOT NULL,
    action_type TEXT NOT NULL CHECK (action_type IN ('DOCTOR_PROTECT','DETECTIVE_INVESTIGATE')),
    result_role TEXT CHECK (result_role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    created_at TEXT NOT NULL,
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (actor_player_id) REFERENCES game_player(game_player_id),
    FOREIGN KEY (target_player_id) REFERENCES game_player(game_player_id),
    CHECK (actor_player_id <> target_player_id)
);

CREATE TABLE IF NOT EXISTS vote (
    vote_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    voter_player_id TEXT NOT NULL,
    target_player_id TEXT NOT NULL,
    ballot_number INTEGER NOT NULL CHECK (ballot_number IN (1, 2)),
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (voter_player_id) REFERENCES game_player(game_player_id),
    FOREIGN KEY (target_player_id) REFERENCES game_player(game_player_id),
    CHECK (voter_player_id <> target_player_id),
    UNIQUE (round_id, ballot_number, voter_player_id)
);

CREATE TABLE IF NOT EXISTS player_elimination (
    elimination_id TEXT PRIMARY KEY,
    round_id TEXT NOT NULL,
    player_id TEXT NOT NULL,
    reason TEXT NOT NULL CHECK (reason IN ('VOTE')),
    revealed_role TEXT NOT NULL CHECK (revealed_role IN ('CIVILIAN','UNDERCOVER','MR_WHITE','DOCTOR','DETECTIVE')),
    mr_white_guess TEXT,
    mr_white_guess_correct INTEGER CHECK (mr_white_guess_correct IN (0, 1)),
    FOREIGN KEY (round_id) REFERENCES game_round(round_id) ON DELETE CASCADE,
    FOREIGN KEY (player_id) REFERENCES game_player(game_player_id),
    UNIQUE (round_id, player_id)
);

CREATE TABLE IF NOT EXISTS game_result (
    result_id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL UNIQUE,
    winning_team TEXT NOT NULL CHECK (winning_team IN ('CIVILIAN','UNDERCOVER','MR_WHITE')),
    winning_player_id TEXT,
    civilian_word TEXT NOT NULL,
    undercover_word TEXT NOT NULL,
    completed_at TEXT NOT NULL,
    FOREIGN KEY (session_id) REFERENCES game_session(session_id) ON DELETE CASCADE,
    FOREIGN KEY (winning_player_id) REFERENCES game_player(game_player_id)
);

CREATE TABLE IF NOT EXISTS player_stat (
    stat_id TEXT PRIMARY KEY,
    player_name_key TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    games_played INTEGER NOT NULL DEFAULT 0,
    games_won INTEGER NOT NULL DEFAULT 0,
    civilian_wins INTEGER NOT NULL DEFAULT 0,
    undercover_wins INTEGER NOT NULL DEFAULT 0,
    mr_white_wins INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_game_player_session ON game_player(session_id);
CREATE INDEX IF NOT EXISTS idx_game_round_session ON game_round(session_id);
CREATE INDEX IF NOT EXISTS idx_vote_round ON vote(round_id, ballot_number);
CREATE INDEX IF NOT EXISTS idx_action_round ON player_action(round_id);
```

## 6. Aturan transaksi penting

### Voting dan eliminasi
Proses berikut harus dijalankan dalam satu transaksi database:
1. Validasi semua pemilih masih hidup dan bukan Mr. White yang tereliminasi.
2. Simpan seluruh suara untuk ballot aktif.
3. Hitung jumlah suara per target.
4. Jika seri pada ballot pertama, tandai `revote_used=1` dan mulai ballot kedua.
5. Jika seri pada ballot kedua, tidak ada eliminasi.
6. Jika ada pemenang suara tertinggi, cek apakah target dilindungi Doctor.
7. Jika tidak terlindungi, ubah `game_player.is_alive=0` dan buat `player_elimination`.
8. Jika target Mr. White, pindahkan phase ke `MR_WHITE_GUESS`.
9. Periksa kondisi kemenangan dan simpan `game_result` jika game berakhir.
10. Commit transaksi.

### Privasi informasi
- `secret_word` dan `role` hanya boleh diberikan ke layar reveal milik pemain yang sedang memegang perangkat.
- `result_role` investigasi Detective tidak boleh ditampilkan pada layar umum.
- Setelah reveal, tampilkan layar transisi netral: "Serahkan perangkat ke pemain berikutnya".
- Jangan log kata rahasia atau hasil investigasi ke console produksi.

## 7. Mapping ERD ke struktur Rust

```text
src/
├── data/
│   ├── mod.rs
│   ├── database.rs
│   ├── migrations.rs
│   └── repositories/
│       ├── word_repository.rs
│       ├── session_repository.rs
│       ├── player_repository.rs
│       └── statistics_repository.rs
├── core/
│   ├── model.rs
│   ├── role.rs
│   ├── game.rs
│   ├── round.rs
│   ├── action.rs
│   ├── voting.rs
│   └── victory.rs
└── screens/
    ├── role_reveal.rs
    ├── doctor_action.rs
    ├── detective_action.rs
    ├── voting.rs
    └── result.rs
```

### Mapping tipe

| Database | Rust |
|---|---|
| TEXT ID | `String` |
| INTEGER boolean | `bool` |
| INTEGER count | `u32` / `usize` |
| Role TEXT | `enum Role` |
| phase TEXT | `enum GamePhase` |
| winning_team TEXT | `enum GameResult` |
| nullable TEXT | `Option<String>` |

Gunakan `serde` para derives untuk serialisasi. Gunakan ID lokal deterministik/UUID v4 untuk entitas yang disimpan. Jika menambahkan UUID, tambahkan crate `uuid` dengan fitur `v4` dan `serde`.

## 8. Prompt eksekusi untuk Claude

Salin instruksi berikut bersama folder project `undercover-rust` dan file ini:

> Baca seluruh project Rust UNDERCOVER dan `docs/ERD.md`. Implementasikan aplikasi berdasarkan ERD dan aturan gameplay di dokumen tersebut.
>
> Ketentuan wajib:
> 1. Pertahankan Rust + Macroquad. Jangan migrasi ke Kotlin, Flutter, Unity, atau backend.
> 2. Aplikasi harus 100% offline. Jangan menambahkan HTTP client, server, WebSocket, Firebase, analytics, telemetry, atau permission INTERNET.
> 3. Implementasikan semua tabel SQLite lokal menggunakan migrasi dan repository. Database hanya untuk data lokal.
> 4. Pisahkan domain/game engine dari rendering/UI.
> 5. Implementasikan setup 4–16 pemain, konfigurasi role, pemilihan kata, role reveal manual, layar serah perangkat, diskusi, aksi Doctor, aksi Detective, voting, revote, eliminasi, tebakan Mr. White, kondisi menang, hasil, statistik, dan riwayat.
> 6. Implementasikan aturan transaksi voting/eliminasi persis seperti dokumen.
> 7. Lindungi informasi rahasia pada perangkat bersama. Jangan tampilkan role/secret word/investigasi di layar publik.
> 8. Tambahkan unit test untuk distribusi role, batas pemain, perlindungan Doctor, investigasi Detective, voting seri, revote, Mr. White guess, dan semua kondisi kemenangan.
> 9. Perbaiki ketidaksesuaian atau bug pada source yang ada; jangan sekadar menambahkan kode tanpa mengintegrasikannya.
> 10. Pastikan `cargo fmt`, `cargo clippy`, dan `cargo test` berhasil. Kemudian siapkan build Android ARM64 dan dokumentasikan langkah packaging APK.
>
> Kerjakan bertahap, periksa compile error setelah setiap tahap, dan jangan menyatakan APK selesai sebelum APK benar-benar berhasil dibangun dan diuji.

## 9. Catatan desain yang perlu dipertahankan

ERD di atas adalah model persistensi relasional. Engine permainan dapat tetap memakai struct Rust di memori dan repository SQLite sebagai lapisan penyimpanan. Jangan membuat query database untuk setiap frame render. Simpan perubahan saat aksi gameplay terjadi atau saat checkpoint sesi dibuat.

