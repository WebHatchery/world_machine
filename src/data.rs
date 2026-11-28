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
        fn unique_ids<'a>(
            ids: impl Iterator<Item = &'a str>,
            source: &str,
        ) -> Result<std::collections::BTreeSet<&'a str>, String> {
            let mut seen = std::collections::BTreeSet::new();
            for id in ids {
                if id.trim().is_empty() || !seen.insert(id) {
                    return Err(format!(
                        "assets/data/{source}.json: empty or duplicate id {id:?}"
                    ));
                }
            }
            Ok(seen)
        }
        let machine_ids = unique_ids(
            self.machines.iter().map(|machine| machine.id.as_str()),
            "machines",
        )?;
        unique_ids(
            self.connections
                .iter()
                .map(|connection| connection.id.as_str()),
            "connections",
        )?;
        let district_ids = unique_ids(
            self.districts.iter().map(|district| district.id.as_str()),
            "districts",
        )?;
        unique_ids(
            self.reactions.iter().map(|reaction| reaction.id.as_str()),
            "reactions",
        )?;
        for connection in &self.connections {
            if !machine_ids.contains(connection.from.as_str())
                || !machine_ids.contains(connection.to.as_str())
            {
                return Err(format!(
                    "assets/data/connections.json: connection {} references a missing machine",
                    connection.id
                ));
            }
        }
        for machine in &self.machines {
            if !district_ids.contains(machine.district_id.as_str()) {
                return Err(format!(
                    "assets/data/machines.json: machine {} references a missing district",
                    machine.id
                ));
            }
            for dependency in &machine.dependencies {
                if !machine_ids.contains(dependency.as_str()) {
                    return Err(format!("assets/data/machines.json: machine {} references missing dependency {dependency:?}", machine.id));
                }
            }
        }
        for district in &self.districts {
            if !district
                .milestones
                .iter()
                .any(|milestone| milestone.level == 0 && milestone.requires_active.is_empty())
            {
                return Err(format!("assets/data/districts.json: district {} needs an unconditional level 0 milestone", district.id));
            }
            let mut levels = std::collections::BTreeSet::new();
            for milestone in &district.milestones {
                if !levels.insert(milestone.level) {
                    return Err(format!(
                        "assets/data/districts.json: district {} has duplicate milestone {}",
                        district.id, milestone.level
                    ));
                }
                for required in &milestone.requires_active {
                    if !machine_ids.contains(required.as_str()) {
                        return Err(format!("assets/data/districts.json: district {} milestone {} references missing machine {required:?}", district.id, milestone.level));
                    }
                }
            }
        }
        for reaction in &self.reactions {
            match (&reaction.component_id, &reaction.district_id, reaction.minimum_milestone) {
                (Some(component), None, None) if machine_ids.contains(component.as_str()) => {}
                (None, Some(district), Some(level)) if self.districts.iter().any(|entry| entry.id == *district && entry.milestones.iter().any(|milestone| milestone.level == level)) => {}
                _ => return Err(format!("assets/data/reactions.json: reaction {} has an invalid component or district milestone condition", reaction.id)),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
