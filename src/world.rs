//! Scene geometry, proximity targets, and collision for the compact RPG slice.

use serde::{Deserialize, Serialize};

const PLAYER_RADIUS: f32 = 16.0;
const WORLD_MIN_X: f32 = 28.0;
const WORLD_MAX_X: f32 = 872.0;
const WORLD_MIN_Y: f32 = 28.0;
const WORLD_MAX_Y: f32 = 548.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneId {
    #[default]
    HomeVillage,
    MaintenanceArea,
    Waterworks,
}

impl SceneId {
    pub fn label(self) -> &'static str {
        match self {
            Self::HomeVillage => "HOME VILLAGE",
            Self::MaintenanceArea => "MAINTENANCE AREA",
            Self::Waterworks => "WATERWORKS",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PlayerPosition {
    pub x: f32,
    pub y: f32,
}

impl PlayerPosition {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn distance(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

impl Default for PlayerPosition {
    fn default() -> Self {
        Self::new(150.0, 390.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitId {
    Maintenance,
    VillageFromMaintenance,
    Waterworks,
    VillageFromWaterworks,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcId {
    Mira,
    Toma,
    Sella,
}

impl NpcId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Mira => "MIRA",
            Self::Toma => "TOMA",
            Self::Sella => "SELLA",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldTarget {
    Npc(NpcId),
    Machine(&'static str),
    Exit(ExitId),
}

impl WorldTarget {
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Npc(NpcId::Mira) => "TALK TO MIRA",
            Self::Npc(NpcId::Toma) => "TALK TO TOMA",
            Self::Npc(NpcId::Sella) => "TALK TO SELLA",
            Self::Machine("water_junction") => "INSPECT JUNCTION C",
            Self::Machine("foundry_cistern") => "INSPECT INTAKE",
            Self::Machine("waterworks_return_pump") => "INSPECT RETURN PUMP D",
            Self::Machine(_) => "INSPECT MACHINE",
            Self::Exit(ExitId::Maintenance) => "ENTER MAINTENANCE",
            Self::Exit(ExitId::VillageFromMaintenance) => "RETURN TO VILLAGE",
            Self::Exit(ExitId::Waterworks) => "ENTER WATERWORKS",
            Self::Exit(ExitId::VillageFromWaterworks) => "RETURN TO VILLAGE",
        }
    }
}

pub fn spawn(scene: SceneId) -> PlayerPosition {
    match scene {
        SceneId::HomeVillage => PlayerPosition::new(150.0, 390.0),
        SceneId::MaintenanceArea => PlayerPosition::new(180.0, 290.0),
        SceneId::Waterworks => PlayerPosition::new(120.0, 330.0),
    }
}

/// Returns the fixed landing point on the far side of a paired exit.
///
/// A generic scene spawn makes a round trip feel like a teleport to an
/// unrelated part of the room. Keeping these points beside the exit geometry
/// makes travel deterministic and leaves the player ready to retrace the same
/// route.
pub fn arrival_position(destination: SceneId, exit: ExitId) -> PlayerPosition {
    match (destination, exit) {
        (SceneId::MaintenanceArea, ExitId::Maintenance) => PlayerPosition::new(85.0, 280.0),
        (SceneId::HomeVillage, ExitId::VillageFromMaintenance) => PlayerPosition::new(790.0, 250.0),
        (SceneId::Waterworks, ExitId::Waterworks) => PlayerPosition::new(85.0, 470.0),
        (SceneId::HomeVillage, ExitId::VillageFromWaterworks) => PlayerPosition::new(790.0, 470.0),
        _ => spawn(destination),
    }
}

pub fn machine_position(scene: SceneId, id: &str) -> Option<PlayerPosition> {
    match (scene, id) {
        (SceneId::MaintenanceArea, "water_junction") => Some(PlayerPosition::new(480.0, 280.0)),
        (SceneId::Waterworks, "foundry_cistern") => Some(PlayerPosition::new(350.0, 220.0)),
        (SceneId::Waterworks, "waterworks_return_pump") => Some(PlayerPosition::new(610.0, 400.0)),
        _ => None,
    }
}

pub fn npc_position(scene: SceneId, id: NpcId) -> Option<PlayerPosition> {
    match (scene, id) {
        (SceneId::HomeVillage, NpcId::Mira) => Some(PlayerPosition::new(290.0, 370.0)),
        (SceneId::HomeVillage, NpcId::Toma) => Some(PlayerPosition::new(610.0, 270.0)),
        (SceneId::Waterworks, NpcId::Sella) => Some(PlayerPosition::new(155.0, 190.0)),
        _ => None,
    }
}

pub fn exit_position(scene: SceneId, exit: ExitId) -> Option<PlayerPosition> {
    match (scene, exit) {
        (SceneId::HomeVillage, ExitId::Maintenance) => Some(PlayerPosition::new(820.0, 250.0)),
        (SceneId::HomeVillage, ExitId::Waterworks) => Some(PlayerPosition::new(820.0, 470.0)),
        (SceneId::MaintenanceArea, ExitId::VillageFromMaintenance) => {
            Some(PlayerPosition::new(45.0, 280.0))
        }
        (SceneId::Waterworks, ExitId::VillageFromWaterworks) => {
            Some(PlayerPosition::new(45.0, 470.0))
        }
        _ => None,
    }
}

pub fn nearby_target(scene: SceneId, position: PlayerPosition) -> Option<WorldTarget> {
    let mut candidates = Vec::new();
    match scene {
        SceneId::HomeVillage => {
            candidates.push((
                WorldTarget::Npc(NpcId::Mira),
                npc_position(scene, NpcId::Mira),
            ));
            candidates.push((
                WorldTarget::Npc(NpcId::Toma),
                npc_position(scene, NpcId::Toma),
            ));
            candidates.push((
                WorldTarget::Exit(ExitId::Maintenance),
                exit_position(scene, ExitId::Maintenance),
            ));
            candidates.push((
                WorldTarget::Exit(ExitId::Waterworks),
                exit_position(scene, ExitId::Waterworks),
            ));
        }
        SceneId::MaintenanceArea => {
            candidates.push((
                WorldTarget::Machine("water_junction"),
                machine_position(scene, "water_junction"),
            ));
            candidates.push((
                WorldTarget::Exit(ExitId::VillageFromMaintenance),
                exit_position(scene, ExitId::VillageFromMaintenance),
            ));
        }
        SceneId::Waterworks => {
            candidates.push((
                WorldTarget::Npc(NpcId::Sella),
                npc_position(scene, NpcId::Sella),
            ));
            candidates.push((
                WorldTarget::Machine("foundry_cistern"),
                machine_position(scene, "foundry_cistern"),
            ));
            candidates.push((
                WorldTarget::Machine("waterworks_return_pump"),
                machine_position(scene, "waterworks_return_pump"),
            ));
            candidates.push((
                WorldTarget::Exit(ExitId::VillageFromWaterworks),
                exit_position(scene, ExitId::VillageFromWaterworks),
            ));
        }
    }
    candidates
        .into_iter()
        .filter_map(|(target, point)| point.map(|point| (target, position.distance(point))))
        .filter(|(_, distance)| *distance <= 86.0)
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(target, _)| target)
}

pub fn move_player(
    scene: SceneId,
    current: PlayerPosition,
    delta: PlayerPosition,
) -> PlayerPosition {
    let mut next = PlayerPosition::new(
        (current.x + delta.x).clamp(WORLD_MIN_X, WORLD_MAX_X),
        (current.y + delta.y).clamp(WORLD_MIN_Y, WORLD_MAX_Y),
    );
    next.x = resolve_axis(scene, current, next, true);
    next.y = resolve_axis(scene, current, next, false);
    next
}

fn resolve_axis(
    scene: SceneId,
    current: PlayerPosition,
    candidate: PlayerPosition,
    x_axis: bool,
) -> f32 {
    let value = if x_axis { candidate.x } else { candidate.y };
    for obstacle in scenery(scene) {
        if circle_hits_rect(candidate, *obstacle) {
            return if x_axis { current.x } else { current.y };
        }
    }
    value
}

fn circle_hits_rect(point: PlayerPosition, rect: (f32, f32, f32, f32)) -> bool {
    let closest_x = point.x.clamp(rect.0, rect.0 + rect.2);
    let closest_y = point.y.clamp(rect.1, rect.1 + rect.3);
    let dx = point.x - closest_x;
    let dy = point.y - closest_y;
    dx * dx + dy * dy < PLAYER_RADIUS * PLAYER_RADIUS
}

fn scenery(scene: SceneId) -> &'static [(f32, f32, f32, f32)] {
    match scene {
        SceneId::HomeVillage => &[
            (70.0, 80.0, 180.0, 120.0),
            (370.0, 70.0, 190.0, 120.0),
            (650.0, 85.0, 150.0, 125.0),
            (230.0, 300.0, 92.0, 72.0),
            (520.0, 400.0, 130.0, 80.0),
        ],
        SceneId::MaintenanceArea => &[
            (90.0, 80.0, 170.0, 105.0),
            (345.0, 120.0, 270.0, 70.0),
            (700.0, 85.0, 120.0, 90.0),
            (690.0, 390.0, 130.0, 100.0),
        ],
        SceneId::Waterworks => &[
            (80.0, 70.0, 170.0, 80.0),
            (285.0, 90.0, 155.0, 90.0),
            (500.0, 80.0, 240.0, 80.0),
            (730.0, 260.0, 110.0, 160.0),
        ],
    }
}

#[cfg(test)]
mod tests;
