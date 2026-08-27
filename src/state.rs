//! Persistent player/session state around the presentation-independent world.

use crate::data::{GameConfig, GameData};
use crate::machine::{MachineWorld, ResourceKind};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryPhase {
    #[default]
    Opening,
    Maintenance,
    WaterworksArrival,
    ReturnSupply,
}

impl StoryPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Opening => "HOME VILLAGE",
            Self::Maintenance => "MAINTENANCE AREA",
            Self::WaterworksArrival => "WATERWORKS",
            Self::ReturnSupply => "RETURN ROUTE",
        }
    }

    pub fn objective(self) -> &'static str {
        match self {
            Self::Opening => "The village water is weakening. Enter the maintenance area.",
            Self::Maintenance => "Inspect the Water Junction and repair its misaligned route.",
            Self::WaterworksArrival => {
                "Water is flowing to the Foundry. Repair and activate Return Pump D."
            }
            Self::ReturnSupply => "A partial supply is moving home. Return to the village.",
        }
    }

    pub fn action_label(self) -> &'static str {
        match self {
            Self::Opening => "ENTER MAINTENANCE",
            Self::Maintenance => "TRAVEL TO WATERWORKS",
            Self::WaterworksArrival => "RETURN TO VILLAGE",
            Self::ReturnSupply => "CIRCUIT STABLE",
        }
    }

    pub fn can_advance(self, world: &MachineWorld) -> bool {
        match self {
            Self::Opening => true,
            Self::Maintenance => {
                world
                    .component("water_junction")
                    .is_some_and(|component| component.faults.is_empty())
                    && world.water_route_target() == "foundry"
            }
            Self::WaterworksArrival => world
                .component("waterworks_return_pump")
                .is_some_and(|component| component.is_active()),
            Self::ReturnSupply => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub day: u32,
    pub selected_component: String,
    pub journal: Vec<String>,
    #[serde(default)]
    pub phase: StoryPhase,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub version: String,
    pub player: PlayerState,
    pub world: MachineWorld,
}

#[derive(Debug, Clone)]
pub struct GameSession {
    pub player: PlayerState,
    pub world: MachineWorld,
}

impl GameSession {
    pub fn new(data: &GameData) -> Self {
        let selected_component = data
            .machines
            .first()
            .map(|machine| machine.id.clone())
            .unwrap_or_default();
        let mut session = Self {
            player: PlayerState {
                day: data.config.starting_day,
                selected_component,
                journal: vec![
                    "The village water is weakening. Find the old water-control system.".to_owned(),
                ],
                phase: StoryPhase::Opening,
            },
            world: MachineWorld::from_definitions(
                &data.machines,
                &data.connections,
                &data.districts,
                &data.reactions,
            ),
        };
        session.refresh(data);
        session
    }

    pub fn from_save(save: SaveData, data: &GameData) -> Self {
        let mut session = Self {
            player: save.player,
            world: save.world,
        };
        if session.player.selected_component.is_empty()
            || session
                .world
                .component(&session.player.selected_component)
                .is_none()
        {
            session.player.selected_component = data
                .machines
                .first()
                .map(|machine| machine.id.clone())
                .unwrap_or_default();
        }
        session.refresh(data);
        session
    }

    pub fn to_save(&self, version: &str) -> SaveData {
        SaveData {
            version: version.to_owned(),
            player: self.player.clone(),
            world: self.world.clone(),
        }
    }

    pub fn refresh(&mut self, data: &GameData) {
        self.world.refresh(&data.districts, &data.reactions);
    }

    pub fn select_component(&mut self, id: &str) -> bool {
        if self.world.component(id).is_some() {
            self.player.selected_component = id.to_owned();
            true
        } else {
            false
        }
    }

    pub fn repair_component(&mut self, id: &str, data: &GameData) -> Result<(), String> {
        if self.player.phase == StoryPhase::Opening {
            return Err("Enter the maintenance area before repairing machinery.".to_owned());
        }
        self.world.repair(id)?;
        if id == "water_junction" {
            self.world.reroute_water();
        }
        self.player.day += 1;
        self.player.journal.push(format!(
            "Repaired {}.",
            self.world.component(id).map_or(id, |c| c.name.as_str())
        ));
        self.refresh(data);
        Ok(())
    }

    pub fn advance_story(&mut self, data: &GameData) -> Result<StoryPhase, String> {
        let next = match self.player.phase {
            StoryPhase::Opening => StoryPhase::Maintenance,
            StoryPhase::Maintenance => {
                if !self.player.phase.can_advance(&self.world) {
                    return Err("Repair the Water Junction before traveling onward.".to_owned());
                }
                StoryPhase::WaterworksArrival
            }
            StoryPhase::WaterworksArrival => {
                if !self.player.phase.can_advance(&self.world) {
                    return Err("Repair and activate Return Pump D first.".to_owned());
                }
                StoryPhase::ReturnSupply
            }
            StoryPhase::ReturnSupply => {
                return Err("The first circuit is stable. The wider world is next.".to_owned());
            }
        };
        self.player.phase = next;
        self.player.day += 1;
        self.player
            .journal
            .push(format!("Entered {}.", next.label()));
        self.refresh(data);
        Ok(next)
    }

    pub fn toggle_component(&mut self, id: &str, data: &GameData) -> Result<bool, String> {
        let enabled = self
            .world
            .component(id)
            .ok_or_else(|| format!("Unknown machine {id}"))?
            .enabled;
        self.world.set_enabled(id, !enabled);
        self.player.day += 1;
        self.player.journal.push(if enabled {
            format!("Disabled {}.", self.world.component(id).unwrap().name)
        } else {
            format!("Activated {}.", self.world.component(id).unwrap().name)
        });
        self.refresh(data);
        Ok(!enabled)
    }

    pub fn reroute_water(&mut self, data: &GameData) -> String {
        let target = self.world.reroute_water();
        self.player.day += 1;
        self.player
            .journal
            .push(format!("Rerouted the water supply to the {target}."));
        self.refresh(data);
        target
    }

    pub fn selected(&self) -> Option<&crate::machine::MachineComponent> {
        self.world.component(&self.player.selected_component)
    }

    pub fn village_water(&self) -> f32 {
        self.world
            .component("village_water")
            .map(|component| component.input(ResourceKind::Water))
            .unwrap_or(0.0)
    }
}

#[derive(Debug, Deserialize)]
struct LegacySave {
    day: Option<u32>,
    selected_component: Option<String>,
    journal: Option<Vec<String>>,
}

pub fn migrate_save_value(
    detected_version: Option<String>,
    value: Value,
    config: &GameConfig,
    data: &GameData,
) -> Result<SaveData, String> {
    let payload = value.get("data").cloned().unwrap_or(value);
    if let Ok(mut current) = serde_json::from_value::<SaveData>(payload.clone()) {
        current.version = config.version.clone();
        return Ok(current);
    }

    let legacy: LegacySave = serde_json::from_value(payload)
        .map_err(|err| format!("Unsupported save format {:?}: {}", detected_version, err))?;
    let mut session = GameSession::new(data);
    if let Some(day) = legacy.day {
        session.player.day = day.max(config.starting_day);
    }
    if let Some(selected_component) = legacy.selected_component {
        session.select_component(&selected_component);
    }
    if let Some(journal) = legacy.journal {
        session.player.journal = journal;
    }
    Ok(session.to_save(&config.version))
}

#[cfg(test)]
mod tests;
