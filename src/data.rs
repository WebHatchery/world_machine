//! Embedded, data-driven definitions for the first World Machine region.

use crate::machine::{ConnectionDef, MachineDef};
use macroquad_toolkit::assets::TextureConfig;
use macroquad_toolkit::data_loader::load_embedded_json_labeled;
use serde::{Deserialize, Serialize};

const GAME_CONFIG_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/game_config.json");
const MACHINE_DEFS_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/machines.json");
const CONNECTION_DEFS_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/connections.json");
const DISTRICT_DEFS_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/districts.json");
const REACTION_DEFS_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/reactions.json");
const TEXTURE_MANIFEST_JSON: &str =
    macroquad_toolkit::include_json_str!("../assets/data/texture_manifest.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameConfig {
    pub game_name: String,
    pub display_name: String,
    pub subtitle: String,
    pub save_slot: String,
    pub version: String,
    pub starting_day: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistrictDef {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub milestones: Vec<MilestoneDef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneDef {
    pub level: u8,
    pub label: String,
    pub requires_active: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionDef {
    pub id: String,
    pub label: String,
    pub description: String,
    pub component_id: Option<String>,
    pub district_id: Option<String>,
    pub minimum_milestone: Option<u8>,
}

#[derive(Debug, Clone)]
pub struct GameData {
    pub config: GameConfig,
    pub machines: Vec<MachineDef>,
    pub connections: Vec<ConnectionDef>,
    pub districts: Vec<DistrictDef>,
    pub reactions: Vec<ReactionDef>,
    pub texture_manifest: Vec<TextureConfig>,
}

impl GameData {
    pub fn load() -> Result<Self, String> {
        let config = load_embedded_json_labeled("game_config", GAME_CONFIG_JSON)?;
        let machines = load_embedded_json_labeled("machines", MACHINE_DEFS_JSON)?;
        let connections = load_embedded_json_labeled("connections", CONNECTION_DEFS_JSON)?;
        let districts = load_embedded_json_labeled("districts", DISTRICT_DEFS_JSON)?;
        let reactions = load_embedded_json_labeled("reactions", REACTION_DEFS_JSON)?;
        let texture_manifest =
            load_embedded_json_labeled("texture_manifest", TEXTURE_MANIFEST_JSON)?;

        let data = Self {
            config,
            machines,
            connections,
            districts,
            reactions,
            texture_manifest,
        };
        data.validate()?;
        Ok(data)
    }

    fn validate(&self) -> Result<(), String> {
        let machine_ids: std::collections::BTreeSet<&str> = self
            .machines
            .iter()
            .map(|machine| machine.id.as_str())
            .collect();
        if machine_ids.len() != self.machines.len() {
            return Err("machines contains duplicate ids".to_owned());
        }
        for connection in &self.connections {
            if !machine_ids.contains(connection.from.as_str())
                || !machine_ids.contains(connection.to.as_str())
            {
                return Err(format!(
                    "connection {} references a missing machine",
                    connection.id
                ));
            }
        }
        let district_ids: std::collections::BTreeSet<&str> = self
            .districts
            .iter()
            .map(|district| district.id.as_str())
            .collect();
        for machine in &self.machines {
            if !district_ids.contains(machine.district_id.as_str()) {
                return Err(format!(
                    "machine {} references a missing district",
                    machine.id
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
