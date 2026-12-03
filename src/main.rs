//! The World Machine: a deterministic repair-and-propagation vertical slice.

use macroquad::prelude::*;
use macroquad_toolkit::capture;
use macroquad_toolkit::menu::{self, MenuEvent};
use macroquad_toolkit::settings::SettingsFeatures;

mod data;
mod game;
mod machine;
mod state;
mod ui;
mod world;

use game::Game;

fn window_conf() -> Conf {
    capture::capture_window_conf("THE_WORLD_MACHINE", "The World Machine", 1920, 1080)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;
    let settings = menu::install(
        "the_world_machine",
        SettingsFeatures {
            ambience: true,
            fullscreen: true,
            ..Default::default()
        },
    );
    game.apply_settings(&settings);

    if let Some(configs) = capture::CaptureConfig::all_from_env("THE_WORLD_MACHINE") {
        for config in configs {
            game.begin_capture_scene(&config.scene);
            capture::run_capture_once(&config, |dt| {
                if menu::begin_frame() {
                    game.update(dt);
                    game.draw();
                    menu::end_frame();
                }
            })
            .await;
        }
        return;
    }

    let mut analytics = macroquad_toolkit::analytics::GameAnalytics::start(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/analytics.json")),
        env!("CARGO_PKG_VERSION"),
        true,
        option_env!("WEBHATCHERY_ANALYTICS_SOURCE"),
    )
    .await;

    loop {
        let dt = get_frame_time().min(0.1);
        if menu::begin_frame() {
            game.update(dt);
            game.draw();
            menu::end_frame();
        }
        while let Some(event) = menu::take_event() {
            if let MenuEvent::SettingsApplied(settings) = event {
                game.apply_settings(&settings);
            }
        }
        analytics.update(game.analytics_playing());
        next_frame().await;
    }
}
