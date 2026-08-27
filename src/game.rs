//! Game loop, presentation wiring, and persistent save-slot actions.

use crate::data::GameData;
use crate::state::{migrate_save_value, GameSession, SaveData};
use crate::ui::{self, UiAction, UiContext};
use macroquad::prelude::*;
use macroquad_toolkit::assets::AssetManager;
use macroquad_toolkit::events::EventBus;
use macroquad_toolkit::notifications::{
    NotificationAnchor, NotificationManager, NotificationRenderConfig,
};
use macroquad_toolkit::persistence::{
    delete_slot, get_save_slots, load_from_slot_with_migration, save_to_slot_with_version,
    slot_exists,
};
use macroquad_toolkit::prelude::{begin_virtual_ui_frame, dark, end_virtual_ui_frame};

pub struct Game {
    data: GameData,
    session: GameSession,
    assets: AssetManager,
    notifications: NotificationManager,
    events: EventBus<UiAction>,
    save_exists: bool,
    save_slots: Vec<String>,
}

impl Game {
    pub async fn new() -> Self {
        let data = GameData::load().unwrap_or_else(|error| {
            panic!("The World Machine embedded data failed to load: {error}");
        });
        let mut assets = AssetManager::new();
        let placeholder = Image::gen_image_color(8, 8, Color::new(0.12, 0.2, 0.22, 1.0));
        assets.set_placeholder_texture_direct(Texture2D::from_image(&placeholder));
        assets.load_texture_configs(&data.texture_manifest).await;

        let notifications = NotificationManager::new();
        let mut game = Self {
            session: GameSession::new(&data),
            data,
            assets,
            notifications,
            events: EventBus::new(),
            save_exists: false,
            save_slots: Vec::new(),
        };
        game.refresh_save_state();
        game
    }

    pub fn update(&mut self, dt: f32) {
        self.notifications.update(dt);

        if is_key_pressed(KeyCode::S) {
            self.events.push(UiAction::Save);
        }
        if is_key_pressed(KeyCode::L) {
            self.events.push(UiAction::Load);
        }
        if is_key_pressed(KeyCode::N) {
            self.events.push(UiAction::NewGame);
        }

        let actions: Vec<UiAction> = self.events.drain().collect();
        for action in actions {
            self.apply_action(action);
        }
        let _ = dt;
    }

    pub fn draw(&mut self) {
        clear_background(dark::BACKGROUND);
        let virtual_ui = begin_virtual_ui_frame(ui::LOGICAL_WIDTH, ui::LOGICAL_HEIGHT);
        let ctx = UiContext {
            data: &self.data,
            session: &self.session,
            save_exists: self.save_exists,
            save_slots: &self.save_slots,
            loaded_assets: self.assets.len(),
            ui: &virtual_ui,
        };
        let actions = ui::draw_game_ui(ctx);
        end_virtual_ui_frame();

        for action in actions {
            self.events.push(action);
        }
        self.notifications
            .draw_with_config(&NotificationRenderConfig {
                anchor: NotificationAnchor::BottomRight,
                ..Default::default()
            });
    }

    fn apply_action(&mut self, action: UiAction) {
        match action {
            UiAction::NewGame => {
                self.session = GameSession::new(&self.data);
                self.notifications
                    .info("A new World Machine journey begins.");
            }
            UiAction::Save => self.save_game(),
            UiAction::Load => self.load_game(),
            UiAction::DeleteSave => self.delete_save(),
            UiAction::SelectComponent(id) => {
                self.session.select_component(&id);
            }
            UiAction::Inspect(id) => {
                if let Some(component) = self.session.world.component(&id) {
                    self.notifications.info(format!(
                        "{}: {}",
                        component.name,
                        component.status_detail()
                    ));
                }
            }
            UiAction::Repair(id) => match self.session.repair_component(&id, &self.data) {
                Ok(()) => self.notifications.success(format!("Repaired {id}.")),
                Err(error) => self.notifications.warning(error),
            },
            UiAction::ToggleActivation(id) => {
                match self.session.toggle_component(&id, &self.data) {
                    Ok(enabled) => self.notifications.info(if enabled {
                        format!("Activated {id}.")
                    } else {
                        format!("Disabled {id}; connected systems will respond.")
                    }),
                    Err(error) => self.notifications.warning(error),
                }
            }
            UiAction::RerouteWater => {
                let target = self.session.reroute_water(&self.data);
                self.notifications.warning(format!(
                    "Water now flows toward the {target}. The other route will go dry."
                ));
            }
            UiAction::AdvanceStory => match self.session.advance_story(&self.data) {
                Ok(phase) => self
                    .notifications
                    .success(format!("Entered {}.", phase.label())),
                Err(error) => self.notifications.warning(error),
            },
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
                    .success("The day's repairs are written to the log.");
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
                    .success("The machine remembers your last route.");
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
}
