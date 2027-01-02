// desktop entry. the actual game lives in the lib so android shares it.
use dell_thrower_2::game::Game;
use dell_thrower_2::settings;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    let mut conf = Conf::default();
    conf.window_title = "Dell Thrower 2".to_string();
    conf.window_width = 1280;
    conf.window_height = 720;
    conf.window_resizable = true;
    let path = dell_thrower_2::platform::config_dir().join("settings.json");
    if let Ok(data) = std::fs::read_to_string(path) {
        if let Ok(s) = serde_json::from_str::<settings::Settings>(&data) {
            conf.fullscreen = s.display.fullscreen;
            if let Some((w, h)) = s.display.resolution {
                conf.window_width = w as i32;
                conf.window_height = h as i32;
            }
        }
    }
    conf
}

#[macroquad::main(window_conf)]
async fn main() {
    dell_thrower_2::platform::install_crash_log();
    let mut game = Game::new().await;
    game.run().await;
}
