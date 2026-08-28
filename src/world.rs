//! Geometry, proximity targets, and collision for the connected hydraulic district.

use serde::{Deserialize, Serialize};

const PLAYER_RADIUS: f32 = 16.0;
const WORLD_MIN_X: f32 = 28.0;
const WORLD_MAX_X: f32 = 872.0;
const WORLD_MIN_Y: f32 = 28.0;
const WORLD_MAX_Y: f32 = 548.0;

/// Older saves used three rooms. They remain deserializable, but current play
/// normalizes them into one continuous district.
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
        "HYDRAULIC DISTRICT"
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
        spawn(SceneId::HomeVillage)
    }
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
}

impl WorldTarget {
    pub fn prompt(self) -> &'static str {
        match self {
            Self::Npc(NpcId::Mira) => "TALK TO MIRA",
            Self::Npc(NpcId::Toma) => "TALK TO TOMA",
            Self::Npc(NpcId::Sella) => "TALK TO SELLA",
            Self::Machine("water_junction") => "INSPECT JUNCTION C",
            Self::Machine("waterworks_intake") => "INSPECT INTAKE",
            Self::Machine("waterworks_return_pump") => "INSPECT RETURN PUMP D",
            Self::Machine(_) => "INSPECT MACHINE",
        }
    }
}

pub fn spawn(_scene: SceneId) -> PlayerPosition {
    PlayerPosition::new(105.0, 515.0)
}

pub fn machine_position(_scene: SceneId, id: &str) -> Option<PlayerPosition> {
    match id {
        "water_junction" => Some(PlayerPosition::new(475.0, 245.0)),
        "waterworks_intake" => Some(PlayerPosition::new(725.0, 205.0)),
        "waterworks_return_pump" => Some(PlayerPosition::new(725.0, 390.0)),
        _ => None,
    }
}

pub fn npc_position(_scene: SceneId, id: NpcId) -> Option<PlayerPosition> {
    match id {
        NpcId::Mira => Some(PlayerPosition::new(145.0, 455.0)),
        NpcId::Toma => Some(PlayerPosition::new(355.0, 460.0)),
        NpcId::Sella => Some(PlayerPosition::new(645.0, 110.0)),
    }
}

pub fn nearby_target(scene: SceneId, position: PlayerPosition) -> Option<WorldTarget> {
    let candidates = [
        (
            WorldTarget::Npc(NpcId::Mira),
            npc_position(scene, NpcId::Mira),
        ),
        (
            WorldTarget::Npc(NpcId::Toma),
            npc_position(scene, NpcId::Toma),
        ),
        (
            WorldTarget::Npc(NpcId::Sella),
            npc_position(scene, NpcId::Sella),
        ),
        (
            WorldTarget::Machine("water_junction"),
            machine_position(scene, "water_junction"),
        ),
        (
            WorldTarget::Machine("waterworks_intake"),
            machine_position(scene, "waterworks_intake"),
        ),
        (
            WorldTarget::Machine("waterworks_return_pump"),
            machine_position(scene, "waterworks_return_pump"),
        ),
    ];
    candidates
        .into_iter()
        .filter_map(|(target, point)| point.map(|point| (target, position.distance(point))))
        .filter(|(_, distance)| *distance <= 82.0)
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(target, _)| target)
}

pub fn move_player(
    _scene: SceneId,
    current: PlayerPosition,
    delta: PlayerPosition,
) -> PlayerPosition {
    let mut next = PlayerPosition::new(
        (current.x + delta.x).clamp(WORLD_MIN_X, WORLD_MAX_X),
        (current.y + delta.y).clamp(WORLD_MIN_Y, WORLD_MAX_Y),
    );
    next.x = resolve_axis(current, next, true);
    next.y = resolve_axis(current, next, false);
    next
}

fn resolve_axis(current: PlayerPosition, candidate: PlayerPosition, x_axis: bool) -> f32 {
    let value = if x_axis { candidate.x } else { candidate.y };
    for obstacle in scenery() {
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

fn scenery() -> &'static [(f32, f32, f32, f32)] {
    &[
        (32.0, 48.0, 120.0, 118.0),
        (190.0, 58.0, 90.0, 96.0),
        (325.0, 50.0, 85.0, 112.0),
        (42.0, 315.0, 110.0, 82.0),
        (160.0, 330.0, 150.0, 58.0),
    ]
}

#[cfg(test)]
mod tests;
