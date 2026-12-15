use macroquad::prelude::*;
use undercover::app::App;

fn window_conf() -> Conf {
    Conf {
        window_title: "Undercover Woi".to_owned(),
        window_width: 420,
        window_height: 820,
        window_resizable: true,
        // MSAA bisa membuat pemilihan konfigurasi EGL gagal di sebagian HP Android.
        sample_count: if cfg!(target_os = "android") { 1 } else { 4 },
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::new();
    loop {
        app.frame();
        next_frame().await;
    }
}
