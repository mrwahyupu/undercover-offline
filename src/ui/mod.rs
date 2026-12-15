//! Toolkit UI immediate-mode kecil di atas Macroquad.
//!
//! Semua koordinat memakai unit logis (lebar ±420) yang diskalakan ke layar,
//! sehingga tampilan sama di desktop dan ponsel Android (portrait).

use macroquad::prelude::*;

pub mod theme {
    use macroquad::prelude::Color;

    pub const BG: Color = Color::new(0.055, 0.051, 0.090, 1.0);
    pub const PANEL: Color = Color::new(0.110, 0.102, 0.172, 1.0);
    pub const PANEL_HI: Color = Color::new(0.165, 0.153, 0.255, 1.0);
    pub const ACCENT: Color = Color::new(0.439, 0.275, 0.745, 1.0);
    pub const ACCENT_HI: Color = Color::new(0.541, 0.380, 0.851, 1.0);
    pub const DANGER: Color = Color::new(0.780, 0.243, 0.290, 1.0);
    pub const SUCCESS: Color = Color::new(0.196, 0.647, 0.420, 1.0);
    pub const WARN: Color = Color::new(0.937, 0.690, 0.235, 1.0);
    pub const TEXT: Color = Color::new(0.95, 0.94, 0.98, 1.0);
    pub const MUTED: Color = Color::new(0.62, 0.60, 0.70, 1.0);
    pub const DISABLED: Color = Color::new(0.30, 0.29, 0.36, 1.0);
}

pub const LOGICAL_WIDTH: f32 = 420.0;
pub const MIN_LOGICAL_HEIGHT: f32 = 640.0;
const DRAG_THRESHOLD: f32 = 10.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    Primary,
    Secondary,
    Danger,
    Success,
    Ghost,
}

#[derive(Default)]
struct ScrollArea {
    top: f32,
    bottom: f32,
}

pub struct Ui {
    pub scale: f32,
    /// Lebar/tinggi layar dalam unit logis.
    pub w: f32,
    pub h: f32,
    mouse: Vec2,
    press_pos: Vec2,
    last_drag_y: f32,
    pressed: bool,
    down: bool,
    released: bool,
    dragging: bool,
    press_in_scroll: bool,
    pub scroll: f32,
    max_scroll: f32,
    area: Option<ScrollArea>,
    area_bounds: (f32, f32),
    focused: Option<u32>,
    keyboard_shown: bool,
    chars: Vec<char>,
    backspace: bool,
    enter: bool,
    pub back_pressed: bool,
    clicked_any: bool,
    font: Option<Font>,
    bold: Option<Font>,
}

const FONT_REGULAR: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
const FONT_BOLD: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf");

fn load_font(bytes: &[u8]) -> Option<Font> {
    let font = load_ttf_font_from_bytes(bytes).ok()?;
    Some(font)
}

impl Default for Ui {
    fn default() -> Self {
        Self::new()
    }
}

impl Ui {
    pub fn new() -> Self {
        Self {
            scale: 1.0,
            w: LOGICAL_WIDTH,
            h: MIN_LOGICAL_HEIGHT,
            mouse: Vec2::ZERO,
            press_pos: Vec2::ZERO,
            last_drag_y: 0.0,
            pressed: false,
            down: false,
            released: false,
            dragging: false,
            press_in_scroll: false,
            scroll: 0.0,
            max_scroll: 0.0,
            area: None,
            area_bounds: (0.0, 0.0),
            focused: None,
            keyboard_shown: false,
            chars: Vec::new(),
            backspace: false,
            enter: false,
            back_pressed: false,
            clicked_any: false,
            font: load_font(FONT_REGULAR),
            bold: load_font(FONT_BOLD),
        }
    }

    /// Dipanggil sekali di awal setiap frame.
    pub fn begin_frame(&mut self) {
        let sw = screen_width().max(1.0);
        let sh = screen_height().max(1.0);
        self.scale = (sw / LOGICAL_WIDTH).min(sh / MIN_LOGICAL_HEIGHT).max(0.3);
        self.w = sw / self.scale;
        self.h = sh / self.scale;

        let (mx, my) = mouse_position();
        self.mouse = vec2(mx, my) / self.scale;
        self.pressed = is_mouse_button_pressed(MouseButton::Left);
        self.released = is_mouse_button_released(MouseButton::Left);
        self.down = is_mouse_button_down(MouseButton::Left);
        if self.pressed {
            self.press_pos = self.mouse;
            self.last_drag_y = self.mouse.y;
            self.dragging = false;
            let (t, b) = self.area_bounds;
            self.press_in_scroll = self.mouse.y >= t && self.mouse.y <= b;
        }
        if self.down && !self.pressed && self.press_in_scroll {
            if !self.dragging && (self.mouse.y - self.press_pos.y).abs() > DRAG_THRESHOLD {
                self.dragging = true;
            }
            if self.dragging {
                self.scroll -= self.mouse.y - self.last_drag_y;
            }
        }
        self.last_drag_y = self.mouse.y;
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.scroll -= wheel.signum() * 40.0;
        }
        self.scroll = self.scroll.clamp(0.0, self.max_scroll);

        self.chars.clear();
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                self.chars.push(c);
            }
        }
        self.backspace = is_key_pressed(KeyCode::Backspace);
        self.enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        self.back_pressed = is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Back);
        self.clicked_any = false;
        self.area_bounds = (0.0, 0.0);
    }

    /// Dipanggil di akhir frame: menutup keyboard jika tidak ada field fokus.
    pub fn end_frame(&mut self) {
        if self.released && !self.dragging && !self.clicked_any {
            self.focused = None;
        }
        let want = self.focused.is_some();
        if want != self.keyboard_shown {
            macroquad::miniquad::window::show_keyboard(want);
            self.keyboard_shown = want;
        }
        if self.released {
            self.dragging = false;
            self.press_in_scroll = false;
        }
    }

    /// Reset state saat berpindah layar.
    pub fn reset_screen(&mut self) {
        self.scroll = 0.0;
        self.max_scroll = 0.0;
        self.focused = None;
        self.dragging = false;
    }

    pub fn has_focus(&self) -> bool {
        self.focused.is_some()
    }

    // ---------- konversi & primitif ----------

    fn px(&self, v: f32) -> f32 {
        v * self.scale
    }

    fn offset(&self) -> f32 {
        if self.area.is_some() {
            self.scroll
        } else {
            0.0
        }
    }

    pub fn clear(&self) {
        clear_background(theme::BG);
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let y = y - self.offset();
        draw_rectangle(self.px(x), self.px(y), self.px(w), self.px(h), color);
    }

    pub fn rounded(&self, x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
        let y = y - self.offset();
        let (x, y, w, h, r) = (
            self.px(x),
            self.px(y),
            self.px(w),
            self.px(h),
            self.px(r).min(h / 2.0).min(w / 2.0),
        );
        draw_rectangle(x + r, y, w - 2.0 * r, h, color);
        draw_rectangle(x, y + r, r, h - 2.0 * r, color);
        draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, color);
        for (cx, cy) in [
            (x + r, y + r),
            (x + w - r, y + r),
            (x + r, y + h - r),
            (x + w - r, y + h - r),
        ] {
            draw_circle(cx, cy, r, color);
        }
    }

    pub fn outline(&self, x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
        let y = y - self.offset();
        draw_rectangle_lines(
            self.px(x),
            self.px(y),
            self.px(w),
            self.px(h),
            self.px(thickness),
            color,
        );
    }

    fn font_px(&self, size: f32) -> u16 {
        (size * self.scale).round().clamp(6.0, 400.0) as u16
    }

    /// Ukuran >= 20 memakai huruf tebal (judul).
    fn font_for(&self, size: f32) -> Option<&Font> {
        if size >= 20.0 {
            self.bold.as_ref().or(self.font.as_ref())
        } else {
            self.font.as_ref()
        }
    }

    pub fn measure(&self, s: &str, size: f32) -> f32 {
        measure_text(s, self.font_for(size), self.font_px(size), 1.0).width / self.scale
    }

    /// Menggambar teks; `y` adalah sisi atas baris.
    pub fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color) {
        let y = y - self.offset();
        draw_text_ex(
            s,
            self.px(x),
            self.px(y + size * 0.8),
            TextParams {
                font: self.font_for(size),
                font_size: self.font_px(size),
                color,
                ..Default::default()
            },
        );
    }

    pub fn text_center(&self, s: &str, cx: f32, y: f32, size: f32, color: Color) {
        let w = self.measure(s, size);
        self.text(s, cx - w / 2.0, y, size, color);
    }

    /// Memecah teks per kata agar muat di lebar `w`.
    pub fn wrap(&self, s: &str, w: f32, size: f32) -> Vec<String> {
        let mut lines = Vec::new();
        for para in s.split('\n') {
            let mut line = String::new();
            for word in para.split_whitespace() {
                let candidate = if line.is_empty() {
                    word.to_string()
                } else {
                    format!("{line} {word}")
                };
                if self.measure(&candidate, size) > w && !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    line = word.to_string();
                } else {
                    line = candidate;
                }
            }
            lines.push(line);
        }
        lines
    }

    /// Teks multi-baris; mengembalikan tinggi yang dipakai.
    pub fn paragraph(&self, s: &str, x: f32, y: f32, w: f32, size: f32, color: Color) -> f32 {
        let lh = size * 1.35;
        let lines = self.wrap(s, w, size);
        for (i, line) in lines.iter().enumerate() {
            self.text(line, x, y + i as f32 * lh, size, color);
        }
        lines.len() as f32 * lh
    }

    pub fn paragraph_center(
        &self,
        s: &str,
        cx: f32,
        y: f32,
        w: f32,
        size: f32,
        color: Color,
    ) -> f32 {
        let lh = size * 1.35;
        let lines = self.wrap(s, w, size);
        for (i, line) in lines.iter().enumerate() {
            self.text_center(line, cx, y + i as f32 * lh, size, color);
        }
        lines.len() as f32 * lh
    }

    // ---------- area scroll ----------

    /// Memulai area konten yang bisa digulir antara `top` dan `bottom`.
    pub fn begin_scroll(&mut self, top: f32, bottom: f32) {
        self.area = Some(ScrollArea { top, bottom });
        self.area_bounds = (top, bottom);
        let s = self.scale;
        // SAFETY: akses QuadGl internal macroquad di thread utama untuk clipping.
        unsafe {
            get_internal_gl().quad_gl.scissor(Some((
                0,
                (top * s) as i32,
                screen_width() as i32,
                ((bottom - top) * s) as i32,
            )));
        }
    }

    /// Menutup area scroll; `content_bottom` = koordinat y terbawah konten (tanpa offset).
    pub fn end_scroll(&mut self, content_bottom: f32) {
        if let Some(area) = self.area.take() {
            self.max_scroll = (content_bottom - area.bottom + 12.0).max(0.0);
            self.scroll = self.scroll.clamp(0.0, self.max_scroll);
            // SAFETY: lihat begin_scroll.
            unsafe {
                get_internal_gl().quad_gl.scissor(None);
            }
            if self.max_scroll > 0.0 {
                let track = area.bottom - area.top;
                let thumb = (track * track / (track + self.max_scroll)).max(24.0);
                let pos = area.top + (track - thumb) * (self.scroll / self.max_scroll);
                draw_rectangle(
                    self.px(self.w - 4.0),
                    self.px(pos),
                    self.px(3.0),
                    self.px(thumb),
                    theme::PANEL_HI,
                );
            }
        }
    }

    // ---------- interaksi ----------

    fn visible(&self, y: f32) -> bool {
        match &self.area {
            Some(a) => y >= a.top && y <= a.bottom,
            None => true,
        }
    }

    fn hit(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let y = y - self.offset();
        let m = self.mouse;
        m.x >= x && m.x <= x + w && m.y >= y && m.y <= y + h && self.visible(m.y)
    }

    /// `true` jika area diketuk (tekan + lepas di area yang sama, bukan geser).
    pub fn tapped(&mut self, x: f32, y: f32, w: f32, h: f32) -> bool {
        if !self.released || self.dragging {
            return false;
        }
        let off = self.offset();
        let p = self.press_pos;
        let pressed_inside = p.x >= x && p.x <= x + w && p.y >= y - off && p.y <= y - off + h;
        let hit = pressed_inside && self.hit(x, y, w, h);
        if hit {
            self.clicked_any = true;
            // Mengetuk widget lain melepas fokus field teks.
            self.focused = None;
        }
        hit
    }

    fn hovered_down(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.down && !self.dragging && self.hit(x, y, w, h)
    }

    pub fn button(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        style: ButtonStyle,
    ) -> bool {
        self.button_enabled(x, y, w, h, label, style, true)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn button_enabled(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        style: ButtonStyle,
        enabled: bool,
    ) -> bool {
        let pressed = enabled && self.hovered_down(x, y, w, h);
        let (bg, fg) = match (enabled, style) {
            (false, _) => (theme::PANEL, theme::DISABLED),
            (_, ButtonStyle::Primary) => (
                if pressed {
                    theme::ACCENT_HI
                } else {
                    theme::ACCENT
                },
                theme::TEXT,
            ),
            (_, ButtonStyle::Secondary) => (
                if pressed {
                    theme::ACCENT
                } else {
                    theme::PANEL_HI
                },
                theme::TEXT,
            ),
            (_, ButtonStyle::Danger) => (
                if pressed {
                    theme::ACCENT
                } else {
                    theme::DANGER
                },
                theme::TEXT,
            ),
            (_, ButtonStyle::Success) => (
                if pressed {
                    theme::ACCENT
                } else {
                    theme::SUCCESS
                },
                theme::TEXT,
            ),
            (_, ButtonStyle::Ghost) => (
                if pressed { theme::PANEL_HI } else { theme::BG },
                theme::MUTED,
            ),
        };
        if style == ButtonStyle::Ghost && !pressed {
            self.rounded(x, y, w, h, 10.0, theme::PANEL_HI);
            self.rounded(x + 1.5, y + 1.5, w - 3.0, h - 3.0, 9.0, bg);
        } else {
            self.rounded(x, y, w, h, 10.0, bg);
        }
        let size = (h * 0.34).clamp(12.0, 19.0);
        let mut text = label.to_string();
        while self.measure(&text, size) > w - 16.0 && text.chars().count() > 3 {
            text.pop();
        }
        self.text_center(&text, x + w / 2.0, y + (h - size) / 2.0, size, fg);
        enabled && self.tapped(x, y, w, h)
    }

    /// Kartu pilihan (mis. daftar target). Mengembalikan `true` saat diketuk.
    #[allow(clippy::too_many_arguments)]
    pub fn select_row(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        label: &str,
        sub: Option<&str>,
        selected: bool,
    ) -> bool {
        let bg = if selected {
            theme::ACCENT
        } else {
            theme::PANEL
        };
        self.rounded(x, y, w, h, 8.0, bg);
        if self.hovered_down(x, y, w, h) && !selected {
            self.rounded(x, y, w, h, 8.0, theme::PANEL_HI);
        }
        let size = 17.0;
        match sub {
            Some(sub) => {
                self.text(label, x + 14.0, y + h / 2.0 - size + 1.0, size, theme::TEXT);
                self.text(
                    sub,
                    x + 14.0,
                    y + h / 2.0 + 2.0,
                    13.0,
                    if selected { theme::TEXT } else { theme::MUTED },
                );
            }
            None => self.text(label, x + 14.0, y + (h - size) / 2.0, size, theme::TEXT),
        }
        if selected {
            self.text("OK", x + w - 34.0, y + (h - 15.0) / 2.0, 15.0, theme::TEXT);
        }
        self.tapped(x, y, w, h)
    }

    /// Field teks satu baris. Mengembalikan `true` jika Enter ditekan saat fokus.
    #[allow(clippy::too_many_arguments)]
    pub fn text_field(
        &mut self,
        id: u32,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        value: &mut String,
        placeholder: &str,
        max_chars: usize,
    ) -> bool {
        if self.tapped(x, y, w, h) {
            self.focused = Some(id);
        }
        let focused = self.focused == Some(id);
        self.rounded(
            x,
            y,
            w,
            h,
            8.0,
            if focused {
                theme::PANEL_HI
            } else {
                theme::PANEL
            },
        );
        if focused {
            self.outline(x, y, w, h, 1.5, theme::ACCENT_HI);
        }
        let mut submitted = false;
        if focused {
            for c in self.chars.drain(..) {
                if value.chars().count() < max_chars {
                    value.push(c);
                }
            }
            if self.backspace {
                value.pop();
            }
            if self.enter {
                submitted = true;
                self.focused = None;
            }
        }
        let size = 17.0;
        let ty = y + (h - size) / 2.0;
        if value.is_empty() && !focused {
            self.text(placeholder, x + 12.0, ty, size, theme::MUTED);
        } else {
            // Tampilkan bagian akhir teks jika terlalu panjang.
            let mut shown: String = value.clone();
            while self.measure(&shown, size) > w - 30.0 && !shown.is_empty() {
                shown.remove(0);
            }
            self.text(&shown, x + 12.0, ty, size, theme::TEXT);
            if focused && (get_time() * 2.0) as i64 % 2 == 0 {
                let cx = x + 13.0 + self.measure(&shown, size);
                self.rect(cx, ty, 2.0, size, theme::TEXT);
            }
        }
        submitted
    }

    /// Stepper angka `- nilai +`. Mengembalikan nilai baru jika berubah.
    #[allow(clippy::too_many_arguments)]
    pub fn stepper(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        label: &str,
        value: usize,
        min: usize,
        max: usize,
    ) -> Option<usize> {
        let h = 52.0;
        self.rounded(x, y, w, h, 8.0, theme::PANEL);
        self.text(label, x + 14.0, y + 16.0, 17.0, theme::TEXT);
        let bw = 44.0;
        let mut out = None;
        if self.button_enabled(
            x + w - bw * 2.0 - 52.0,
            y + 4.0,
            bw,
            h - 8.0,
            "-",
            ButtonStyle::Secondary,
            value > min,
        ) {
            out = Some(value - 1);
        }
        self.text_center(
            &value.to_string(),
            x + w - bw - 30.0,
            y + 14.0,
            22.0,
            theme::TEXT,
        );
        if self.button_enabled(
            x + w - bw - 4.0,
            y + 4.0,
            bw,
            h - 8.0,
            "+",
            ButtonStyle::Secondary,
            value < max,
        ) {
            out = Some(value + 1);
        }
        out
    }

    /// Saklar on/off. Mengembalikan `true` saat diketuk.
    pub fn toggle(&mut self, x: f32, y: f32, on: bool) -> bool {
        let (w, h) = (52.0, 28.0);
        self.rounded(
            x,
            y,
            w,
            h,
            14.0,
            if on { theme::SUCCESS } else { theme::DISABLED },
        );
        let kx = if on { x + w - 14.0 } else { x + 14.0 };
        let oy = self.offset();
        draw_circle(
            self.px(kx),
            self.px(y + h / 2.0 - oy),
            self.px(11.0),
            theme::TEXT,
        );
        self.tapped(x - 6.0, y - 6.0, w + 12.0, h + 12.0)
    }

    // ---------- layout umum ----------

    /// Kolom konten utama (maks lebar logis), mengembalikan `(x, w)`.
    pub fn column(&self) -> (f32, f32) {
        let w = (self.w - 32.0).min(LOGICAL_WIDTH - 32.0);
        ((self.w - w) / 2.0, w)
    }

    /// Header layar dengan judul dan subjudul; mengembalikan y di bawah header.
    pub fn header(&self, title: &str, subtitle: Option<&str>) -> f32 {
        let (x, w) = self.column();
        self.text_center(title, x + w / 2.0, 22.0, 26.0, theme::TEXT);
        match subtitle {
            Some(s) => {
                let h = self.paragraph_center(s, x + w / 2.0, 56.0, w, 14.0, theme::MUTED);
                64.0 + h
            }
            None => 66.0,
        }
    }

    /// Area tombol bawah: mengembalikan y awal untuk `n` tombol setinggi `h`.
    pub fn footer_top(&self, n: usize, h: f32) -> f32 {
        self.h - 16.0 - n as f32 * (h + 10.0) + 10.0
    }
}
