pub mod assets;
pub mod audio;
pub mod game;
pub mod input;
pub mod net;
pub mod physics;
pub mod platform;
pub mod save;
pub mod settings;
pub mod sync;
pub mod ui;

#[cfg(target_os = "android")]
use game::Game;
#[cfg(target_os = "android")]
use macroquad::prelude::*;

#[cfg(target_os = "android")]
fn window_conf() -> Conf {
    let mut conf = Conf::default();
    conf.window_title = "Dell Thrower 2".to_string();
    conf.window_width = 1280;
    conf.window_height = 720;
    conf.window_resizable = true;
    conf.fullscreen = true;
    conf.high_dpi = true;
    conf
}

#[cfg(target_os = "android")]
async fn amain() {
    platform::install_crash_log();
    let mut game = Game::new().await;
    game.run().await;
}

// android loads the cdylib and calls quad_main. that's the whole entry.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    macroquad::Window::from_config(window_conf(), amain());
}
