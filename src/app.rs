//! State aplikasi dan navigasi antar layar.

use std::path::PathBuf;

use crate::core::{GameConfig, GamePhase, PlayerId, Role, VoteOutcome};
use crate::data::repositories::session_repository::HistoryEntry;
use crate::data::repositories::statistics_repository::PlayerStat;
use crate::data::repositories::word_repository::{CategorySummary, StoredPair};
use crate::data::repositories::{
    player_repository, session_repository, statistics_repository, word_repository,
};
use crate::data::{database::DB_FILE_NAME, Database};
use crate::screens;
use crate::service::GameSession;
use crate::ui::Ui;

/// Nama paket Android (harus sama dengan `[package.metadata.android] package_name`).
pub const ANDROID_PACKAGE: &str = "com.undercoverwoi.undercover";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassPurpose {
    Reveal(PlayerId),
    Vote(PlayerId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    Home,
    Setup,
    Roles,
    Words,
    WordPairs {
        category_id: String,
        name: String,
    },
    Stats,
    History,
    Rules,
    /// Layar netral "serahkan perangkat ke ...".
    PassDevice(PassPurpose),
    /// Layar privat reveal role.
    Reveal {
        player: PlayerId,
        shown: bool,
    },
    Discussion,
    /// Layar netral sebelum aksi Doctor/Detective.
    RoleGate(Role),
    DoctorAction {
        selected: Option<PlayerId>,
    },
    DetectiveAction {
        selected: Option<PlayerId>,
    },
    DetectiveResult,
    /// Layar netral setelah aksi privat.
    Handback,
    Vote {
        voter: PlayerId,
        selected: Option<PlayerId>,
    },
    VoteResult,
    MrWhiteGuess,
    MrWhiteResult,
    Result,
    QuitConfirm(Box<Screen>),
}

impl Screen {
    /// Layar yang memuat informasi rahasia (tidak boleh ditinggal terbuka).
    pub fn is_in_game(&self) -> bool {
        !matches!(
            self,
            Screen::Home
                | Screen::Setup
                | Screen::Roles
                | Screen::Words
                | Screen::WordPairs { .. }
                | Screen::Stats
                | Screen::History
                | Screen::Rules
                | Screen::Result
                | Screen::QuitConfirm(_)
        )
    }
}

pub struct SetupState {
    pub names: Vec<String>,
    pub config: GameConfig,
    /// `(category_id, name)`; `None` = semua kategori.
    pub category: Option<(String, String)>,
    pub error: Option<String>,
    /// Jumlah pemain saat `config` terakhir disesuaikan.
    pub config_players: usize,
}

#[derive(Default)]
pub struct WordsState {
    pub categories: Vec<CategorySummary>,
    pub pairs: Vec<StoredPair>,
    pub new_category: String,
    pub new_civilian: String,
    pub new_undercover: String,
    pub message: Option<String>,
}

pub struct App {
    pub ui: Ui,
    pub db: Database,
    pub session: Option<GameSession>,
    pub screen: Screen,
    pub setup: SetupState,
    pub words: WordsState,
    pub stats: Vec<PlayerStat>,
    pub history: Vec<HistoryEntry>,
    pub can_resume: bool,
    pub toast: Option<(String, f64)>,
    /// Hasil reveal untuk layar privat yang sedang terbuka.
    pub reveal: Option<(Role, Option<String>)>,
    pub vote_queue: Vec<PlayerId>,
    pub vote_pos: usize,
    pub last_outcome: Option<VoteOutcome>,
    pub guess_input: String,
    pub last_guess_correct: Option<bool>,
    pub detective_result: Option<(PlayerId, Role)>,
    /// Kunci tombol konfirmasi dua kali ketuk (mis. reset statistik).
    pub armed: Option<&'static str>,
}

impl App {
    pub fn new() -> Self {
        let db = Database::open_first(&db_candidates());
        let mut app = Self {
            ui: Ui::new(),
            db,
            session: None,
            screen: Screen::Home,
            setup: SetupState {
                names: Vec::new(),
                config: GameConfig::recommended(5),
                category: None,
                error: None,
                config_players: 5,
            },
            words: WordsState::default(),
            stats: Vec::new(),
            history: Vec::new(),
            can_resume: false,
            toast: None,
            reveal: None,
            vote_queue: Vec::new(),
            vote_pos: 0,
            last_outcome: None,
            guess_input: String::new(),
            last_guess_correct: None,
            detective_result: None,
            armed: None,
        };
        app.go(Screen::Home);
        app
    }

    /// Satu frame: input -> render layar aktif.
    pub fn frame(&mut self) {
        self.ui.begin_frame();
        self.ui.clear();
        if self.ui.back_pressed && !self.ui.has_focus() {
            self.back();
        }
        screens::draw(self);
        self.draw_toast();
        self.ui.end_frame();
    }

    pub fn go(&mut self, screen: Screen) {
        self.ui.reset_screen();
        self.armed = None;
        // Muat data dari database hanya saat masuk layar, bukan setiap frame.
        match &screen {
            Screen::Home => {
                self.can_resume = session_repository::latest_in_progress(&self.db.conn)
                    .ok()
                    .flatten()
                    .is_some();
            }
            Screen::Setup if self.setup.names.is_empty() => {
                let names =
                    player_repository::last_session_names(&self.db.conn).unwrap_or_default();
                self.setup.names = if names.len() >= crate::core::MIN_PLAYERS {
                    names
                } else {
                    (1..=5).map(|i| format!("Pemain {i}")).collect()
                };
                self.setup.config = GameConfig::recommended(self.setup.names.len());
                self.setup.config_players = self.setup.names.len();
            }
            Screen::Roles | Screen::Words => self.reload_categories(),
            Screen::WordPairs { category_id, .. } => {
                self.words.pairs = word_repository::list_pairs(&self.db.conn, Some(category_id))
                    .unwrap_or_default();
            }
            Screen::Stats => {
                self.stats = statistics_repository::list_stats(&self.db.conn).unwrap_or_default()
            }
            Screen::History => {
                self.history = session_repository::history(&self.db.conn, 100).unwrap_or_default()
            }
            _ => {}
        }
        self.screen = screen;
    }

    pub fn reload_categories(&mut self) {
        self.words.categories = word_repository::list_categories(&self.db.conn).unwrap_or_default();
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), macroquad::time::get_time() + 2.5));
    }

    fn draw_toast(&mut self) {
        let warning = self.session.as_mut().and_then(|s| s.warning.take());
        if let Some(w) = warning {
            self.toast(w);
        }
        if let Some((msg, until)) = &self.toast {
            if macroquad::time::get_time() > *until {
                self.toast = None;
                return;
            }
            let (x, w) = self.ui.column();
            let lines = self.ui.wrap(msg, w - 24.0, 14.0);
            let h = lines.len() as f32 * 19.0 + 18.0;
            let y = self.ui.h - h - 90.0;
            self.ui.rounded(x, y, w, h, 8.0, crate::ui::theme::PANEL_HI);
            self.ui.paragraph(
                msg,
                x + 12.0,
                y + 9.0,
                w - 24.0,
                14.0,
                crate::ui::theme::TEXT,
            );
        }
    }

    /// Tombol kembali (Esc di desktop).
    pub fn back(&mut self) {
        let target = match &self.screen {
            Screen::Setup
            | Screen::Words
            | Screen::Stats
            | Screen::History
            | Screen::Rules
            | Screen::Result => Some(Screen::Home),
            Screen::Roles => Some(Screen::Setup),
            Screen::WordPairs { .. } => Some(Screen::Words),
            Screen::QuitConfirm(prev) => Some((**prev).clone()),
            Screen::Home => None,
            other => Some(Screen::QuitConfirm(Box::new(other.clone()))),
        };
        if let Some(t) = target {
            if matches!(t, Screen::QuitConfirm(_)) {
                // Sembunyikan info privat saat dialog keluar muncul.
                self.screen = t;
                self.ui.reset_screen();
            } else {
                self.go(t);
            }
        }
    }

    // ---------- alur permainan ----------

    pub fn start_game(&mut self, names: Vec<String>) {
        let config = self.setup.config.clone();
        let category = self.setup.category.as_ref().map(|(id, _)| id.clone());
        match GameSession::start(&mut self.db, names, config, category.as_deref()) {
            Ok(s) => {
                self.session = Some(s);
                self.setup.error = None;
                self.route_by_phase();
            }
            Err(e) => self.setup.error = Some(e.to_string()),
        }
    }

    pub fn resume_game(&mut self) {
        match GameSession::resume(&mut self.db) {
            Ok(Some(s)) => {
                self.session = Some(s);
                self.route_by_phase();
            }
            Ok(None) => {
                self.toast("Tidak ada permainan yang bisa dilanjutkan.");
                self.go(Screen::Home);
            }
            Err(e) => self.toast(format!("Gagal memuat permainan: {e}")),
        }
    }

    pub fn abandon_game(&mut self) {
        if let Some(mut s) = self.session.take() {
            s.abandon(&mut self.db);
        }
        self.go(Screen::Home);
    }

    /// Menentukan layar berikutnya berdasarkan fase engine.
    pub fn route_by_phase(&mut self) {
        let Some(s) = &self.session else {
            self.go(Screen::Home);
            return;
        };
        let g = &s.game;
        let next = match g.phase {
            GamePhase::Reveal => {
                let first = (0..g.players.len())
                    .find(|id| !g.revealed_players.contains(id))
                    .unwrap_or(0);
                Screen::PassDevice(PassPurpose::Reveal(first))
            }
            GamePhase::Discussion => Screen::Discussion,
            GamePhase::DoctorAction => Screen::RoleGate(Role::Doctor),
            GamePhase::DetectiveAction => Screen::RoleGate(Role::Detective),
            GamePhase::Voting | GamePhase::Revote => {
                self.vote_queue = g.alive_players();
                self.vote_pos = 0;
                match self.vote_queue.first() {
                    Some(&v) => Screen::PassDevice(PassPurpose::Vote(v)),
                    None => Screen::Discussion,
                }
            }
            GamePhase::MrWhiteGuess => {
                self.guess_input.clear();
                Screen::MrWhiteGuess
            }
            GamePhase::Finished => Screen::Result,
        };
        self.go(next);
    }

    /// Dipanggil setelah satu pemain memberi suara (atau melewati giliran Mr. White).
    pub fn next_voter(&mut self) {
        self.vote_pos += 1;
        if let Some(&v) = self.vote_queue.get(self.vote_pos) {
            self.go(Screen::PassDevice(PassPurpose::Vote(v)));
            return;
        }
        let Some(s) = self.session.as_mut() else {
            return;
        };
        match s.resolve_votes(&mut self.db) {
            Ok(outcome) => {
                self.last_outcome = Some(outcome);
                self.go(Screen::VoteResult);
            }
            Err(e) => {
                self.toast(e.to_string());
                self.route_by_phase();
            }
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

/// Lokasi file database lokal yang dicoba berurutan.
pub fn db_candidates() -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = std::env::var("UNDERCOVER_DB") {
        out.push(PathBuf::from(p));
    }
    if cfg!(target_os = "android") {
        // Nama proses aplikasi Android = nama paket, jadi folder data privat bisa
        // ditemukan tanpa JNI dan tetap benar jika package_name diubah.
        if let Some(pkg) = android_process_package() {
            out.push(PathBuf::from(format!(
                "/data/data/{pkg}/files/{DB_FILE_NAME}"
            )));
        }
        out.push(PathBuf::from(format!(
            "/data/data/{ANDROID_PACKAGE}/files/{DB_FILE_NAME}"
        )));
        out.push(PathBuf::from(format!(
            "/data/user/0/{ANDROID_PACKAGE}/files/{DB_FILE_NAME}"
        )));
    } else {
        if let Ok(dir) = std::env::var("XDG_DATA_HOME") {
            out.push(
                PathBuf::from(dir)
                    .join("undercover-offline")
                    .join(DB_FILE_NAME),
            );
        }
        if let Ok(dir) = std::env::var("APPDATA") {
            out.push(
                PathBuf::from(dir)
                    .join("undercover-offline")
                    .join(DB_FILE_NAME),
            );
        }
        if let Ok(home) = std::env::var("HOME") {
            out.push(
                PathBuf::from(home)
                    .join(".local/share/undercover-offline")
                    .join(DB_FILE_NAME),
            );
        }
        out.push(PathBuf::from(DB_FILE_NAME));
    }
    out
}

/// Membaca nama paket dari `/proc/self/cmdline` (hanya berarti di Android).
fn android_process_package() -> Option<String> {
    let raw = std::fs::read("/proc/self/cmdline").ok()?;
    let first = raw.split(|b| *b == 0).next()?;
    let name = String::from_utf8_lossy(first).trim().to_string();
    let valid = !name.is_empty()
        && !name.contains('/')
        && name.contains('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
    valid.then_some(name)
}
