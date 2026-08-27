//! The World Machine: a deterministic repair-and-propagation vertical slice.

use macroquad::prelude::*;
use macroquad_toolkit::capture;

mod data;
mod game;
mod machine;
mod state;
mod ui;
mod world;

use game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf(
        "THE_WORLD_MACHINE",
        "The World Machine",
        ui::LOGICAL_WIDTH as i32,
        ui::LOGICAL_HEIGHT as i32,
    )
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    if let Some(configs) = capture::CaptureConfig::all_from_env("THE_WORLD_MACHINE") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                game.update(dt);
                game.draw();
            })
            .await;
        }
        return;
    }

    loop {
        let dt = get_frame_time().min(0.1);
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
