//! Persistent RPG session state and story-gated world actions.

use crate::data::{GameConfig, GameData};
use crate::machine::{MachineWorld, ResourceKind};
use crate::world::{
    arrival_position, move_player, nearby_target, spawn, ExitId, NpcId, PlayerPosition, SceneId,
    WorldTarget,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoryPhase {
    #[default]
    Opening,
    Maintenance,
    VillageConsequence,
    WaterworksArrival,
    ReturnSupply,
}

impl StoryPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Opening => "THE FIRST WATER",
            Self::Maintenance => "THE MISALIGNED ROUTE",
            Self::VillageConsequence => "A VILLAGE WITHOUT WATER",
            Self::WaterworksArrival => "FOLLOWING THE FLOW",
            Self::ReturnSupply => "A PARTIAL RETURN",
        }
    }

    #[allow(dead_code)]
    pub fn objective(self) -> &'static str {
        match self {
            Self::Opening => "Talk to Mira about the weakening village water.",
            Self::Maintenance => "Inspect, repair, then activate Junction C.",
            Self::VillageConsequence => "Return to the village and face the dry fountain.",
            Self::WaterworksArrival => "Follow the new flow and inspect the Waterworks intake.",
            Self::ReturnSupply => "Activate Return Pump D to begin a partial supply home.",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoryFlags {
    #[serde(default)]
    pub heard_village_concern: bool,
    #[serde(default)]
    pub inspected_junction: bool,
    #[serde(default)]
    pub first_machine_repaired: bool,
    #[serde(default)]
    pub first_machine_activated: bool,
    #[serde(default)]
    pub witnessed_village_consequence: bool,
    #[serde(default)]
    pub heard_village_challenge: bool,
    #[serde(default)]
    pub waterworks_arrived: bool,
    #[serde(default)]
    pub spoke_to_sella: bool,
    #[serde(default)]
    pub inspected_waterworks_intake: bool,
    #[serde(default)]
    pub return_pump_repaired: bool,
    #[serde(default)]
    pub return_pump_activated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    #[serde(default = "default_day")]
    pub day: u32,
    #[serde(default)]
    pub selected_component: String,
    #[serde(default)]
    pub journal: Vec<String>,
    #[serde(default)]
    pub phase: StoryPhase,
    #[serde(default)]
    pub scene: SceneId,
    #[serde(default)]
    pub position: PlayerPosition,
    #[serde(default)]
    pub objective: String,
    #[serde(default)]
    pub story: StoryFlags,
}

fn default_day() -> u32 {
    1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveData {
    pub version: String,
    pub player: PlayerState,
    pub world: MachineWorld,
}

#[derive(Debug, Clone)]
pub struct DialogueState {
    pub speaker: String,
    pub lines: Vec<String>,
    pub index: usize,
}

impl DialogueState {
    fn new(speaker: NpcId, lines: &[&str]) -> Self {
        Self {
            speaker: speaker.name().to_owned(),
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
            index: 0,
        }
    }

    pub fn current_line(&self) -> &str {
        self.lines.get(self.index).map(String::as_str).unwrap_or("")
    }
}

#[derive(Debug, Clone)]
pub struct GameSession {
    pub player: PlayerState,
    pub world: MachineWorld,
    pub dialogue: Option<DialogueState>,
    pub inspected_component: Option<String>,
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
                    "The village water is weakening. Find someone who knows the old channels."
                        .to_owned(),
                ],
                phase: StoryPhase::Opening,
                scene: SceneId::HomeVillage,
                position: spawn(SceneId::HomeVillage),
                objective: String::new(),
                story: StoryFlags::default(),
            },
            world: MachineWorld::from_definitions(
                &data.machines,
                &data.connections,
                &data.districts,
                &data.reactions,
            ),
            dialogue: None,
            inspected_component: None,
        };
        session.refresh(data);
        session
    }

    pub fn from_save(save: SaveData, data: &GameData) -> Self {
        let mut session = Self {
            player: save.player,
            world: save.world,
            dialogue: None,
            inspected_component: None,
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
        session.player.position = safe_position(session.player.scene, session.player.position);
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
        self.sync_story();
    }

    pub fn update_movement(&mut self, direction: PlayerPosition, dt: f32) {
        if self.dialogue.is_some() {
            return;
        }
        let speed = 220.0 * dt;
        self.player.position = move_player(
            self.player.scene,
            self.player.position,
            PlayerPosition::new(direction.x * speed, direction.y * speed),
        );
        if let Some(id) = self.inspected_component.as_deref() {
            let nearby = crate::world::machine_position(self.player.scene, id)
                .is_some_and(|machine| self.player.position.distance(machine) <= 100.0);
            if !nearby {
                self.inspected_component = None;
            }
        }
    }

    pub fn nearby_target(&self) -> Option<WorldTarget> {
        nearby_target(self.player.scene, self.player.position)
    }

    pub fn interact(&mut self, data: &GameData) -> Result<(), String> {
        if self.dialogue.is_some() {
            return Err("Finish the open conversation with CONTINUE or CLOSE first.".to_owned());
        }
        let target = self
            .nearby_target()
            .ok_or_else(|| "Move closer to a person, machine, or marked exit.".to_owned())?;
        match target {
            WorldTarget::Npc(id) => self.talk_to(id),
            WorldTarget::Machine(id) => {
                self.inspect_component(id, data)?;
                Ok(())
            }
            WorldTarget::Exit(exit) => self.enter_exit(exit, data),
        }
    }

    pub fn continue_dialogue(&mut self, data: &GameData) {
        let Some(dialogue) = self.dialogue.as_mut() else {
            return;
        };
        if dialogue.index + 1 < dialogue.lines.len() {
            dialogue.index += 1;
        } else {
            self.dialogue = None;
            self.refresh(data);
        }
    }

    pub fn inspect_component(&mut self, id: &str, data: &GameData) -> Result<(), String> {
        let allowed = matches!(
            (self.player.scene, id),
            (SceneId::MaintenanceArea, "water_junction")
                | (SceneId::Waterworks, "foundry_cistern")
                | (SceneId::Waterworks, "waterworks_return_pump")
        );
        if !allowed {
            return Err("That machinery is not part of this playable area.".to_owned());
        }
        if id == "foundry_cistern"
            && (!self.player.story.waterworks_arrived || !self.player.story.spoke_to_sella)
        {
            return Err("Speak with Sella before reading the Waterworks intake.".to_owned());
        }
        if id == "waterworks_return_pump" && !self.player.story.inspected_waterworks_intake {
            return Err(
                "Inspect the receiving intake before approaching Return Pump D.".to_owned(),
            );
        }
        let Some(machine) = crate::world::machine_position(self.player.scene, id) else {
            return Err("That machine has no position in this room.".to_owned());
        };
        if self.player.position.distance(machine) > 100.0 {
            return Err("Move closer to the machine before inspecting it.".to_owned());
        }
        self.player.selected_component = id.to_owned();
        self.inspected_component = Some(id.to_owned());
        if id == "water_junction" {
            self.player.story.inspected_junction = true;
        }
        if id == "foundry_cistern" {
            self.player.story.inspected_waterworks_intake = true;
        }
        self.refresh(data);
        Ok(())
    }

    pub fn close_inspection(&mut self) {
        self.inspected_component = None;
    }

    pub fn repair_component(&mut self, id: &str, data: &GameData) -> Result<(), String> {
        self.require_inspection(id)?;
        match (self.player.scene, id) {
            (SceneId::MaintenanceArea, "water_junction")
                if self.player.story.inspected_junction => {}
            (SceneId::Waterworks, "waterworks_return_pump")
                if self.player.story.inspected_waterworks_intake => {}
            _ => return Err("Reach and inspect the correct machine first.".to_owned()),
        }
        self.world.repair(id)?;
        if id == "water_junction" {
            self.player.story.first_machine_repaired = true;
        } else if id == "waterworks_return_pump" {
            self.player.story.return_pump_repaired = true;
        }
        self.record(format!("Repaired {}.", machine_name(&self.world, id)));
        self.refresh(data);
        Ok(())
    }

    pub fn activate_component(&mut self, id: &str, data: &GameData) -> Result<(), String> {
        self.require_inspection(id)?;
        match (self.player.scene, id) {
            (SceneId::MaintenanceArea, "water_junction")
                if self.player.story.first_machine_repaired => {}
            (SceneId::Waterworks, "waterworks_return_pump")
                if self.player.story.return_pump_repaired => {}
            _ => return Err("Repair the nearby component before activating it.".to_owned()),
        }
        self.world.activate(id)?;
        if id == "water_junction" {
            self.player.story.first_machine_activated = true;
            self.record("Activated Junction C; the original route is open again.".to_owned());
        } else {
            self.player.story.return_pump_activated = true;
            self.record("Activated Return Pump D; a partial supply is moving home.".to_owned());
        }
        self.refresh(data);
        Ok(())
    }

    pub fn enter_exit(&mut self, exit: ExitId, data: &GameData) -> Result<(), String> {
        let destination = match (self.player.scene, exit) {
            (SceneId::HomeVillage, ExitId::Maintenance)
                if self.player.story.heard_village_concern =>
            {
                SceneId::MaintenanceArea
            }
            (SceneId::MaintenanceArea, ExitId::VillageFromMaintenance)
                if self.player.story.first_machine_activated =>
            {
                SceneId::HomeVillage
            }
            (SceneId::HomeVillage, ExitId::Waterworks)
                if self.player.story.heard_village_challenge =>
            {
                SceneId::Waterworks
            }
            (SceneId::Waterworks, ExitId::VillageFromWaterworks)
                if self.player.story.return_pump_activated =>
            {
                SceneId::HomeVillage
            }
            _ => return Err(self.exit_blocked_message(exit)),
        };
        self.player.scene = destination;
        self.player.position = arrival_position(destination, exit);
        self.inspected_component = None;
        self.dialogue = None;
        if destination == SceneId::HomeVillage && self.player.story.first_machine_activated {
            self.player.story.witnessed_village_consequence = true;
        }
        if destination == SceneId::Waterworks {
            self.player.story.waterworks_arrived = true;
        }
        self.record(format!("Arrived in {}.", destination.label()));
        self.refresh(data);
        Ok(())
    }

    pub fn objective(&self) -> &str {
        &self.player.objective
    }

    pub fn village_water(&self) -> f32 {
        self.world
            .component("village_water")
            .map(|component| component.input(ResourceKind::Water))
            .unwrap_or(0.0)
    }

    pub fn waterworks_water(&self) -> f32 {
        self.world
            .component("foundry_cistern")
            .map(|component| component.input(ResourceKind::Water))
            .unwrap_or(0.0)
    }

    pub fn partial_return_active(&self) -> bool {
        self.world
            .component("waterworks_return_pump")
            .is_some_and(|component| component.is_active())
    }

    pub fn capture_fixture(data: &GameData, fixture: &str) -> Result<Self, String> {
        let mut session = Self::new(data);
        match fixture {
            "opening" => {}
            "before_first_repair" => {
                session.player.story.heard_village_concern = true;
                session.player.scene = SceneId::MaintenanceArea;
                session.player.position = PlayerPosition::new(410.0, 280.0);
                session.inspect_component("water_junction", data)?;
            }
            "after_first_repair" => {
                session.player.story.heard_village_concern = true;
                session.player.scene = SceneId::MaintenanceArea;
                session.player.position = PlayerPosition::new(410.0, 280.0);
                session.inspect_component("water_junction", data)?;
                session.repair_component("water_junction", data)?;
            }
            "after_first_activation" => {
                session.seed_first_activation(data)?;
                session.player.scene = SceneId::MaintenanceArea;
                session.player.position = PlayerPosition::new(410.0, 280.0);
                session.inspect_component("water_junction", data)?;
            }
            "village_consequence" => {
                session.seed_first_activation(data)?;
                session.player.scene = SceneId::HomeVillage;
                session.player.position = PlayerPosition::new(540.0, 290.0);
                session.inspected_component = None;
                session.player.story.witnessed_village_consequence = true;
                session.player.story.heard_village_challenge = true;
                session.talk_to(NpcId::Toma)?;
            }
            "waterworks_arrival" => {
                session.seed_first_activation(data)?;
                session.player.story.witnessed_village_consequence = true;
                session.player.story.heard_village_challenge = true;
                session.player.story.waterworks_arrived = true;
                session.player.scene = SceneId::Waterworks;
                session.player.position = PlayerPosition::new(155.0, 190.0);
                session.inspected_component = None;
                session.talk_to(NpcId::Sella)?;
            }
            "after_waterworks_activation" => {
                session.seed_first_activation(data)?;
                session.player.story.witnessed_village_consequence = true;
                session.player.story.heard_village_challenge = true;
                session.player.story.waterworks_arrived = true;
                session.player.scene = SceneId::Waterworks;
                session.player.position = PlayerPosition::new(560.0, 400.0);
                session.player.story.spoke_to_sella = true;
                session.player.story.inspected_waterworks_intake = true;
                session.inspect_component("waterworks_return_pump", data)?;
                session.repair_component("waterworks_return_pump", data)?;
                session.activate_component("waterworks_return_pump", data)?;
            }
            _ => return Err(format!("Unknown capture fixture: {fixture}")),
        }
        session.refresh(data);
        Ok(session)
    }

    fn seed_first_activation(&mut self, data: &GameData) -> Result<(), String> {
        self.player.scene = SceneId::MaintenanceArea;
        self.player.story.heard_village_concern = true;
        self.player.position = PlayerPosition::new(430.0, 280.0);
        self.inspect_component("water_junction", data)?;
        self.repair_component("water_junction", data)?;
        self.activate_component("water_junction", data)
    }

    fn require_inspection(&self, id: &str) -> Result<(), String> {
        if self.inspected_component.as_deref() == Some(id) {
            Ok(())
        } else {
            Err("Inspect the nearby machine before choosing an action.".to_owned())
        }
    }

    fn talk_to(&mut self, id: NpcId) -> Result<(), String> {
        match id {
            NpcId::Mira => {
                self.player.story.heard_village_concern = true;
                let lines = if self.player.story.return_pump_activated {
                    &[
                        "The return pressure has reached us. It is only a little water, but the fountain is breathing again.",
                        "You found a way through the machine without abandoning the village. Keep listening to what the routes ask of us.",
                    ][..]
                } else if self.player.story.witnessed_village_consequence {
                    &[
                        "The fountain is dry, and the old route carries our water away. Toma says the Waterworks is where it went.",
                        "Find a way to bring some of that flow home. The machine can be repaired, but it still needs a choice.",
                    ][..]
                } else if self.player.story.first_machine_activated {
                    &[
                        "The fountain has gone quiet since Junction C woke. I can hear the restored route pulling water east.",
                        "Follow that flow to the Waterworks, then learn whether the old return line can carry anything home.",
                    ][..]
                } else {
                    &[
                        "The fountain is coughing again. Every morning, the channel runs a little weaker.",
                        "Mira says the old control station lies beyond the east gate. If it still moves water, it may tell us why.",
                    ][..]
                };
                self.dialogue = Some(DialogueState::new(id, lines));
            }
            NpcId::Toma => {
                if self.player.story.witnessed_village_consequence {
                    self.player.story.heard_village_challenge = true;
                    self.dialogue = Some(DialogueState::new(
                        id,
                        &[
                            "You touched the junction, and now the village channel is dry. Was this your repair?",
                            "Find where the water went. Then bring a reliable supply home.",
                        ],
                    ));
                } else {
                    self.dialogue = Some(DialogueState::new(
                        id,
                        &["The old pipes groan beneath our feet. Mira keeps the fountain going by hand."],
                    ));
                }
            }
            NpcId::Sella => {
                if !self.player.story.waterworks_arrived {
                    return Err(
                        "Sella is not available until the Waterworks is reached.".to_owned()
                    );
                }
                self.player.story.spoke_to_sella = true;
                let lines = if self.player.story.return_pump_activated {
                    vec![
                        "The return pipe is singing now. Not enough for the whole village, but enough to keep the first circuit alive.",
                        "That is the machine's answer: every repair changes who gets to drink.",
                    ]
                } else {
                    vec![
                        "Listen—there it is. The restored route is filling the Waterworks intake.",
                        "Return Pump D can send a little pressure back toward home, if its seized housing will turn.",
                    ]
                };
                self.dialogue = Some(DialogueState::new(id, &lines));
            }
        }
        self.sync_story();
        Ok(())
    }

    fn exit_blocked_message(&self, exit: ExitId) -> String {
        match exit {
            ExitId::Maintenance => "Mira has not explained the failing water yet.".to_owned(),
            ExitId::Waterworks => {
                "Toma has not asked you to investigate the new flow yet.".to_owned()
            }
            ExitId::VillageFromMaintenance => {
                "The route is still unresolved; there is nothing to return with.".to_owned()
            }
            ExitId::VillageFromWaterworks => "The return pump is not active yet.".to_owned(),
        }
    }

    fn record(&mut self, entry: String) {
        self.player.day += 1;
        self.player.journal.push(entry);
    }

    fn sync_story(&mut self) {
        let flags = &self.player.story;
        self.player.phase = if flags.return_pump_activated {
            StoryPhase::ReturnSupply
        } else if flags.heard_village_challenge {
            StoryPhase::WaterworksArrival
        } else if flags.witnessed_village_consequence {
            StoryPhase::VillageConsequence
        } else if self.player.scene == SceneId::MaintenanceArea || flags.first_machine_activated {
            StoryPhase::Maintenance
        } else {
            StoryPhase::Opening
        };
        self.player.objective = if !flags.heard_village_concern {
            "Talk to Mira about the weakening village water.".to_owned()
        } else if !flags.first_machine_repaired {
            "Walk to the east gate, inspect Junction C, and repair its misaligned route.".to_owned()
        } else if !flags.first_machine_activated {
            "Junction C is repaired. Activate it to restore the original water route.".to_owned()
        } else if !flags.witnessed_village_consequence {
            "The water has left home. Return to the village and see what changed.".to_owned()
        } else if !flags.heard_village_challenge {
            "Talk to Toma. The village needs to know where the water went.".to_owned()
        } else if !flags.waterworks_arrived {
            "Leave through the lower route and follow the water to the Waterworks.".to_owned()
        } else if !flags.spoke_to_sella {
            "Talk to Sella. She is waiting beside the Waterworks intake.".to_owned()
        } else if !flags.inspected_waterworks_intake {
            "Follow the blue flow and inspect the receiving Waterworks intake.".to_owned()
        } else if !flags.return_pump_repaired {
            "Repair Return Pump D. Repair and activation are separate actions.".to_owned()
        } else if !flags.return_pump_activated {
            "Return Pump D is repaired. Activate it to begin a partial supply home.".to_owned()
        } else {
            "PARTIAL RETURN FLOW ACTIVE — the first circuit is stable.".to_owned()
        };
    }
}

fn machine_name(world: &MachineWorld, id: &str) -> String {
    world
        .component(id)
        .map(|component| component.name.clone())
        .unwrap_or_else(|| id.to_owned())
}

fn safe_position(scene: SceneId, position: PlayerPosition) -> PlayerPosition {
    let fallback = spawn(scene);
    if position.x.is_finite() && position.y.is_finite() {
        PlayerPosition::new(position.x.clamp(28.0, 872.0), position.y.clamp(28.0, 548.0))
    } else {
        fallback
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
        let has_rpg_state = payload
            .get("player")
            .and_then(|player| player.get("story"))
            .is_some();
        if !has_rpg_state {
            let mut session = GameSession::new(data);
            session.player.day = current.player.day.max(config.starting_day);
            session.player.selected_component = current.player.selected_component;
            session.player.journal = current.player.journal;
            return Ok(session.to_save(&config.version));
        }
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
        if session.world.component(&selected_component).is_some() {
            session.player.selected_component = selected_component;
        }
    }
    if let Some(journal) = legacy.journal {
        session.player.journal = journal;
    }
    Ok(session.to_save(&config.version))
}

#[cfg(test)]
mod tests;
