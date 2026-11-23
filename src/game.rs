//! Game loop, input wiring, save slots, and capture fixtures.

mod display;

use crate::data::GameData;
use crate::state::{migrate_save_value, GameSession, SaveData};
use crate::ui::{self, UiAction, UiContext};
use display::DisplaySettings;
use macroquad::audio::PlaySoundParams;
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::audio::SoundManager;
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::notifications::{
    NotificationAnchor, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::persistence::{
    delete_slot, get_save_slots, load_from_slot_with_migration, save_to_slot_with_version,
    slot_exists,
};
use macroquad_toolkit::prelude::{begin_virtual_ui_frame, dark, end_virtual_ui_frame};
use macroquad_toolkit::ui::VirtualUi;

pub struct Game {
    data: GameData,
    session: GameSession,
    assets: AssetManager,
    notifications: NotificationManager,
    events: EventBus<UiAction>,
    save_exists: bool,
    save_slots: Vec<String>,
    animation_time: f32,
    water_sound: SoundManager<()>,
    water_sound_playing: bool,
    settings_open: bool,
    display_settings: DisplaySettings,
}

impl Game {
    pub fn analytics_playing(&self) -> bool {
        !self.settings_open
    }

    pub async fn new() -> Self {
        let data = GameData::load().unwrap_or_else(|error| {
            panic!("The World Machine embedded data failed to load: {error}");
        });
        let capture_mode = macroquad_toolkit::capture::capture_requested("THE_WORLD_MACHINE");
        let display_settings = DisplaySettings::load(&data.config.game_name, capture_mode);
        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(8, 8, Color::new(0.12, 0.2, 0.22, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        assets.load_texture_configs(&data.texture_manifest).await;
        let mut water_sound = SoundManager::new();
        let _ = water_sound
            .load_sound_bytes((), include_bytes!("../assets/audio/water_loop.ogg"))
            .await;
        let mut game = Self {
            session: GameSession::new(&data),
            data,
            assets,
            notifications: NotificationManager::with_settings(3, 3.0),
            events: EventBus::new(),
            save_exists: false,
            save_slots: Vec::new(),
            animation_time: 0.0,
            water_sound,
            water_sound_playing: false,
            settings_open: false,
            display_settings,
        };
        game.refresh_save_state();
        game.sync_audio();
        game
    }

    pub fn begin_capture_scene(&mut self, fixture: &str) {
        let scene = if fixture == "settings" {
            self.settings_open = true;
            "opening"
        } else {
            self.settings_open = false;
            fixture
        };
        self.session = GameSession::capture_fixture(&self.data, scene).unwrap_or_else(|error| {
            panic!("The World Machine capture fixture {fixture:?} failed: {error}");
        });
        self.animation_time = 0.0;
        self.sync_audio();
    }

    pub fn update(&mut self, dt: f32) {
        if self.display_settings.update(dt) {
            self.notifications
                .info("Fullscreen preview reverted after 15 seconds.");
        }
        let virtual_ui = VirtualUi::new(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let pointer = virtual_ui.mouse_position();
        self.animation_time += if self.settings_open { 0.0 } else { dt };
        if !self.settings_open {
            let touch = ui::movement_input(pointer, is_mouse_button_down(MouseButton::Left));
            let keyboard = vec2(
                (is_key_down(KeyCode::D) || is_key_down(KeyCode::Right)) as i32 as f32
                    - (is_key_down(KeyCode::A) || is_key_down(KeyCode::Left)) as i32 as f32,
                (is_key_down(KeyCode::S) || is_key_down(KeyCode::Down)) as i32 as f32
                    - (is_key_down(KeyCode::W) || is_key_down(KeyCode::Up)) as i32 as f32,
            );
            let direction = (touch + keyboard).normalize_or_zero();
            self.session.update_movement(
                crate::world::PlayerPosition::new(direction.x, direction.y),
                dt,
            );
        }
        self.notifications.update(dt);

        if self.settings_open {
            if is_key_pressed(KeyCode::Escape) {
                self.events.push(UiAction::CloseSettings);
            }
        } else {
            if is_key_pressed(KeyCode::F) {
                self.events.push(UiAction::Interact);
            }
            if is_key_pressed(KeyCode::Escape) {
                self.events.push(UiAction::CloseInspection);
            }
            if is_key_pressed(KeyCode::S) && !is_key_down(KeyCode::LeftShift) {
                self.events.push(UiAction::Save);
            }
            if is_key_pressed(KeyCode::L) {
                self.events.push(UiAction::Load);
            }
            if is_key_pressed(KeyCode::N) {
                self.events.push(UiAction::NewGame);
            }
        }

        let actions: Vec<UiAction> = self.events.drain().collect();
        for action in actions {
            self.apply_action(action);
        }
        self.sync_audio();
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);
        let virtual_ui = begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let ctx = UiContext {
            session: &self.session,
            save_exists: self.save_exists,
            save_slots: &self.save_slots,
            loaded_assets: self.assets.len(),
            animation_time: self.animation_time,
            settings_open: self.settings_open,
            fullscreen: self.display_settings.fullscreen(),
            fullscreen_preference: self.display_settings.fullscreen_preference(),
            display_preview_remaining: self.display_settings.preview_remaining(),
            ui: &virtual_ui,
        };
        let actions = ui::draw_game_ui(ctx);
        end_virtual_ui_frame();
        for action in actions {
            self.events.push(action);
        }
        self.notifications
            .draw_with_config(&NotificationRenderConfig {
                anchor: NotificationAnchor::TopRight,
                margin: 16.0,
                width: 300.0,
                row_height: 38.0,
                spacing: 6.0,
                padding: 8.0,
                font_size: 14.0,
                ..Default::default()
            });
    }

    fn apply_action(&mut self, action: UiAction) {
        let result = match action {
            UiAction::OpenSettings => {
                self.settings_open = true;
                return;
            }
            UiAction::CloseSettings => {
                self.display_settings.revert_preview();
                self.settings_open = false;
                return;
            }
            UiAction::ToggleFullscreen => {
                self.display_settings.begin_preview();
                return;
            }
            UiAction::KeepDisplay => {
                if !self.display_settings.is_previewing() {
                    return;
                }
                match self.display_settings.keep_preview() {
                    Ok(()) => self.notifications.success("Fullscreen preference saved."),
                    Err(error) => self
                        .notifications
                        .danger(format!("Settings could not be saved: {error}")),
                }
                return;
            }
            UiAction::RevertDisplay => {
                self.display_settings.revert_preview();
                return;
            }
            UiAction::NewGame => {
                self.session = GameSession::new(&self.data);
                self.notifications
                    .info("A new journey begins in Home Village.");
                return;
            }
            UiAction::Save => {
                self.save_game();
                return;
            }
            UiAction::Load => {
                self.load_game();
                return;
            }
            UiAction::DeleteSave => {
                self.delete_save();
                return;
            }
            UiAction::Interact => self.session.interact(&self.data),
            UiAction::ContinueDialogue => {
                self.session.continue_dialogue(&self.data);
                return;
            }
            UiAction::CloseInspection => {
                self.session.close_inspection();
                return;
            }
            UiAction::Repair(id) => self.session.repair_component(&id, &self.data),
            UiAction::Activate(id) => self.session.activate_component(&id, &self.data).map(|_| ()),
        };
        if let Err(error) = result {
            self.notifications.warning(error);
        } else {
            self.notifications.success("The world state changed.");
        }
    }

    fn save_game(&mut self) {
        let save = self.session.to_save(&self.data.config.version);
        match save_to_slot_with_version(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &save,
            &self.data.config.version,
        ) {
            Ok(()) => {
                self.notifications
                    .success("The field log remembers your position and route.");
                self.refresh_save_state();
            }
            Err(error) => self.notifications.danger(format!("Save failed: {error}")),
        }
    }

    fn load_game(&mut self) {
        let loaded: Result<SaveData, String> = load_from_slot_with_migration(
            &self.data.config.game_name,
            &self.data.config.save_slot,
            &self.data.config.version,
            |version, value| migrate_save_value(version, value, &self.data.config, &self.data),
        );
        match loaded {
            Ok(save) => {
                self.session = GameSession::from_save(save, &self.data);
                self.notifications
                    .success("The machine remembers your last position and route.");
                self.refresh_save_state();
            }
            Err(error) => self.notifications.warning(format!("Load failed: {error}")),
        }
    }

    fn delete_save(&mut self) {
        match delete_slot(&self.data.config.game_name, &self.data.config.save_slot) {
            Ok(()) => {
                self.notifications.info("The field log was cleared.");
                self.refresh_save_state();
            }
            Err(error) => self.notifications.danger(format!("Delete failed: {error}")),
        }
    }

    fn refresh_save_state(&mut self) {
        self.save_exists = slot_exists(&self.data.config.game_name, &self.data.config.save_slot);
        self.save_slots = get_save_slots(&self.data.config.game_name);
    }

    fn sync_audio(&mut self) {
        let flowing = self.session.village_water() > 0.0 || self.session.waterworks_water() > 0.0;
        if flowing && !self.water_sound_playing {
            if self.water_sound.has_sound(()) {
                self.water_sound.play_raw(
                    (),
                    PlaySoundParams {
                        looped: true,
                        volume: 0.16,
                    },
                );
                self.water_sound_playing = true;
            }
        } else if !flowing && self.water_sound_playing {
            self.water_sound.stop_raw(());
            self.water_sound_playing = false;
        }
    }
}
