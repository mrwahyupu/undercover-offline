use macroquad::prelude::*;
use undercover::app::App;

fn window_conf() -> Conf {
    Conf {
        window_title: "UNDERCOVER".to_owned(),
        window_width: 420,
        window_height: 820,
        window_resizable: true,
        sample_count: 4,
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
