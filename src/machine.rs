//! Deterministic infrastructure graph independent from Macroquad rendering.

use crate::data::{DistrictDef, ReactionDef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineKind {
    Generator,
    Reservoir,
    Pump,
    Filter,
    Valve,
    Village,
    Cooling,
    Workshop,
    Cistern,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKind {
    Power,
    Water,
    Pressure,
    Cooling,
    Parts,
}

impl ResourceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Power => "power",
            Self::Water => "water",
            Self::Pressure => "pressure",
            Self::Cooling => "cooling",
            Self::Parts => "parts",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    Seized,
    Damaged,
    Disconnected,
    Unpowered,
    Blocked,
    Leaking,
    Misconfigured,
    Overloaded,
}

impl Fault {
    fn blocks_operation(self) -> bool {
        !matches!(self, Self::Unpowered | Self::Misconfigured)
    }

    fn repairable(self) -> bool {
        matches!(
            self,
            Self::Seized
                | Self::Damaged
                | Self::Disconnected
                | Self::Blocked
                | Self::Leaking
                | Self::Misconfigured
                | Self::Overloaded
        )
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Seized => "seized",
            Self::Damaged => "damaged",
            Self::Disconnected => "disconnected",
            Self::Unpowered => "unpowered",
            Self::Blocked => "blocked",
            Self::Leaking => "leaking",
            Self::Misconfigured => "misconfigured",
            Self::Overloaded => "overloaded",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairState {
    Intact,
    NeedsRepair,
    Repaired,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentStatus {
    Disabled,
    NeedsRepair,
    Faulted,
    WaitingForInput,
    Active,
}

impl ComponentStatus {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::NeedsRepair => "needs repair",
            Self::Faulted => "faulted",
            Self::WaitingForInput => "waiting for input",
            Self::Active => "active",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Location {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Requirement {
    pub resource: ResourceKind,
    pub minimum: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputSpec {
    pub resource: ResourceKind,
    pub amount: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineDef {
    pub id: String,
    pub name: String,
    pub kind: MachineKind,
    pub district_id: String,
    pub location: Location,
    pub requirements: Vec<Requirement>,
    pub outputs: Vec<OutputSpec>,
    pub dependencies: Vec<String>,
    pub faults: Vec<Fault>,
    pub repair_state: RepairState,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionDef {
    pub id: String,
    pub from: String,
    pub to: String,
    pub resource: ResourceKind,
    pub capacity: f32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub id: String,
    pub from: String,
    pub to: String,
    pub resource: ResourceKind,
    pub capacity: f32,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineComponent {
    pub id: String,
    pub name: String,
    pub kind: MachineKind,
    pub district_id: String,
    pub location: Location,
    pub requirements: Vec<Requirement>,
    pub outputs: Vec<OutputSpec>,
    pub dependencies: Vec<String>,
    pub faults: Vec<Fault>,
    pub repair_state: RepairState,
    pub enabled: bool,
    pub inputs: BTreeMap<ResourceKind, f32>,
    pub output_levels: BTreeMap<ResourceKind, f32>,
    pub status: ComponentStatus,
}

impl MachineComponent {
    fn from_def(def: &MachineDef) -> Self {
        Self {
            id: def.id.clone(),
            name: def.name.clone(),
            kind: def.kind,
            district_id: def.district_id.clone(),
            location: def.location,
            requirements: def.requirements.clone(),
            outputs: def.outputs.clone(),
            dependencies: def.dependencies.clone(),
            faults: def.faults.clone(),
            repair_state: def.repair_state,
            enabled: def.enabled,
            inputs: BTreeMap::new(),
            output_levels: BTreeMap::new(),
            status: ComponentStatus::Disabled,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == ComponentStatus::Active
    }

    pub fn input(&self, resource: ResourceKind) -> f32 {
        self.inputs.get(&resource).copied().unwrap_or(0.0)
    }

    pub fn output(&self, resource: ResourceKind) -> f32 {
        self.output_levels.get(&resource).copied().unwrap_or(0.0)
    }

    pub fn effective_faults(&self) -> Vec<Fault> {
        let mut faults = self.faults.clone();
        if self.status == ComponentStatus::WaitingForInput {
            for requirement in &self.requirements {
                if self.input(requirement.resource) < requirement.minimum {
                    let dynamic = match requirement.resource {
                        ResourceKind::Power => Fault::Unpowered,
                        ResourceKind::Water | ResourceKind::Pressure => Fault::Blocked,
                        ResourceKind::Cooling | ResourceKind::Parts => Fault::Unpowered,
                    };
                    if !faults.contains(&dynamic) {
                        faults.push(dynamic);
                    }
                }
            }
        }
        faults
    }

    pub fn status_detail(&self) -> String {
        match self.status {
            ComponentStatus::Active => "All requirements met; output is propagating.".to_owned(),
            ComponentStatus::Disabled => "The controls are switched off.".to_owned(),
            ComponentStatus::NeedsRepair => format!(
                "Repair required before activation ({}).",
                self.faults
                    .iter()
                    .map(|fault| fault.label())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            ComponentStatus::Faulted => "A machine fault prevents operation.".to_owned(),
            ComponentStatus::WaitingForInput => {
                let missing = self
                    .requirements
                    .iter()
                    .filter(|req| self.input(req.resource) < req.minimum)
                    .map(|req| req.resource.label())
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Waiting for {missing}.")
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DistrictProgress {
    pub district_id: String,
    pub level: u8,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldReaction {
    pub id: String,
    pub label: String,
    pub description: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineWorld {
    pub components: Vec<MachineComponent>,
    pub connections: Vec<Connection>,
    pub restoration: Vec<DistrictProgress>,
    pub reactions: Vec<WorldReaction>,
    pub routing_changes: BTreeMap<String, String>,
}

impl MachineWorld {
    pub fn from_definitions(
        machines: &[MachineDef],
        connections: &[ConnectionDef],
        districts: &[DistrictDef],
        reactions: &[ReactionDef],
    ) -> Self {
        let mut world = Self {
            components: machines.iter().map(MachineComponent::from_def).collect(),
            connections: connections
                .iter()
                .map(|connection| Connection {
                    id: connection.id.clone(),
                    from: connection.from.clone(),
                    to: connection.to.clone(),
                    resource: connection.resource,
                    capacity: connection.capacity,
                    enabled: connection.enabled,
                })
                .collect(),
            restoration: Vec::new(),
            reactions: reactions
                .iter()
                .map(|reaction| WorldReaction {
                    id: reaction.id.clone(),
                    label: reaction.label.clone(),
                    description: reaction.description.clone(),
                    active: false,
                })
                .collect(),
            routing_changes: BTreeMap::new(),
        };
        world.refresh(districts, reactions);
        world
    }

    pub fn refresh(&mut self, districts: &[DistrictDef], reactions: &[ReactionDef]) {
        self.simulate();
        self.restoration = districts
            .iter()
            .map(|district| {
                let level = district
                    .milestones
                    .iter()
                    .filter(|milestone| {
                        milestone
                            .requires_active
                            .iter()
                            .all(|id| self.component(id).is_some_and(MachineComponent::is_active))
                    })
                    .map(|milestone| milestone.level)
                    .max()
                    .unwrap_or(0);
                let label = district
                    .milestones
                    .iter()
                    .find(|milestone| milestone.level == level)
                    .map(|milestone| milestone.label.clone())
                    .unwrap_or_else(|| "Uncharted".to_owned());
                DistrictProgress {
                    district_id: district.id.clone(),
                    level,
                    label,
                }
            })
            .collect();

        self.reactions = reactions
            .iter()
            .map(|reaction| WorldReaction {
                id: reaction.id.clone(),
                label: reaction.label.clone(),
                description: reaction.description.clone(),
                active: self.reaction_is_active(reaction),
            })
            .collect();
    }

    pub fn simulate(&mut self) {
        let passes = self.components.len().max(1) + 2;
        for _ in 0..passes {
            let inputs = self.propagated_inputs();
            let mut changed = false;
            for (index, component) in self.components.iter_mut().enumerate() {
                let (status, outputs) = evaluate_component(component, &inputs[index]);
                if component.output_levels != outputs || component.status != status {
                    changed = true;
                }
                component.inputs = inputs[index].clone();
                component.output_levels = outputs;
                component.status = status;
            }
            if !changed {
                break;
            }
        }
        let final_inputs = self.propagated_inputs();
        for (index, component) in self.components.iter_mut().enumerate() {
            component.inputs = final_inputs[index].clone();
            let (status, outputs) = evaluate_component(component, &component.inputs);
            component.status = status;
            component.output_levels = outputs;
        }
    }

    fn propagated_inputs(&self) -> Vec<BTreeMap<ResourceKind, f32>> {
        let mut inputs = vec![BTreeMap::new(); self.components.len()];
        let outputs: Vec<&BTreeMap<ResourceKind, f32>> = self
            .components
            .iter()
            .map(|component| &component.output_levels)
            .collect();
        for connection in self
            .connections
            .iter()
            .filter(|connection| connection.enabled)
        {
            let Some(from) = self.component_index(&connection.from) else {
                continue;
            };
            let Some(to) = self.component_index(&connection.to) else {
                continue;
            };
            let available = outputs[from]
                .get(&connection.resource)
                .copied()
                .unwrap_or(0.0);
            if available > 0.0 {
                let delivered = available.min(connection.capacity);
                *inputs[to].entry(connection.resource).or_insert(0.0) += delivered;
            }
        }
        inputs
    }

    fn reaction_is_active(&self, reaction: &ReactionDef) -> bool {
        if let Some(component_id) = &reaction.component_id {
            return self
                .component(component_id)
                .is_some_and(MachineComponent::is_active);
        }
        if let Some(district_id) = &reaction.district_id {
            let level = self
                .restoration
                .iter()
                .find(|progress| &progress.district_id == district_id)
                .map(|progress| progress.level)
                .unwrap_or(0);
            return level >= reaction.minimum_milestone.unwrap_or(0);
        }
        false
    }

    pub fn component(&self, id: &str) -> Option<&MachineComponent> {
        self.components.iter().find(|component| component.id == id)
    }

    pub fn component_index(&self, id: &str) -> Option<usize> {
        self.components
            .iter()
            .position(|component| component.id == id)
    }

    #[allow(dead_code)]
    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> bool {
        let Some(component) = self
            .components
            .iter_mut()
            .find(|component| component.id == id)
        else {
            return false;
        };
        component.enabled = enabled;
        true
    }

    pub fn repair(&mut self, id: &str) -> Result<(), String> {
        let component = self
            .components
            .iter_mut()
            .find(|component| component.id == id)
            .ok_or_else(|| format!("Unknown machine {id}"))?;
        if component.faults.is_empty() {
            return Err(format!("{} does not need repair.", component.name));
        }
        component.faults.retain(|fault| !fault.repairable());
        component.repair_state = RepairState::Repaired;
        Ok(())
    }

    pub fn activate(&mut self, id: &str) -> Result<(), String> {
        let needs_repair = self
            .component(id)
            .ok_or_else(|| format!("Unknown machine {id}"))?
            .repair_state
            == RepairState::NeedsRepair;
        if needs_repair {
            return Err(format!("Repair {id} before activation."));
        }
        if id == "water_junction" {
            if self.water_route_target() == "waterworks" {
                return Err(
                    "Water Junction C is already sending water to the Waterworks.".to_owned(),
                );
            }
            self.set_water_route("waterworks")?;
            return Ok(());
        }
        let component = self
            .components
            .iter_mut()
            .find(|component| component.id == id)
            .ok_or_else(|| format!("Unknown machine {id}"))?;
        if component.enabled {
            return Err(format!("{} is already active.", component.name));
        }
        component.enabled = true;
        Ok(())
    }

    pub fn set_water_route(&mut self, target: &str) -> Result<(), String> {
        if target != "village" && target != "waterworks" {
            return Err(format!("Unknown water route {target}."));
        }
        for connection in &mut self.connections {
            match connection.id.as_str() {
                "junction_to_village" => connection.enabled = target == "village",
                "junction_to_foundry" => connection.enabled = target == "waterworks",
                _ => {}
            }
        }
        self.routing_changes
            .insert("water_supply".to_owned(), target.to_owned());
        Ok(())
    }

    #[allow(dead_code)]
    pub fn reroute_water(&mut self) -> String {
        let send_to_foundry = self
            .routing_changes
            .get("water_supply")
            .map(|target| target != "foundry")
            .unwrap_or(true);
        let target = if send_to_foundry {
            "foundry"
        } else {
            "village"
        };
        let graph_target = if target == "foundry" {
            "waterworks"
        } else {
            "village"
        };
        let _ = self.set_water_route(graph_target);
        target.to_owned()
    }

    pub fn water_route_target(&self) -> &str {
        self.routing_changes
            .get("water_supply")
            .map(String::as_str)
            .unwrap_or("village")
    }

    #[allow(dead_code)]
    pub fn active_component_count(&self) -> usize {
        self.components
            .iter()
            .filter(|component| component.is_active())
            .count()
    }
}

fn evaluate_component(
    component: &MachineComponent,
    inputs: &BTreeMap<ResourceKind, f32>,
) -> (ComponentStatus, BTreeMap<ResourceKind, f32>) {
    if !component.enabled {
        return (ComponentStatus::Disabled, BTreeMap::new());
    }
    if component.repair_state == RepairState::NeedsRepair {
        return (ComponentStatus::NeedsRepair, BTreeMap::new());
    }
    if component
        .faults
        .iter()
        .copied()
        .any(Fault::blocks_operation)
    {
        return (ComponentStatus::Faulted, BTreeMap::new());
    }
    if component.requirements.iter().any(|requirement| {
        inputs.get(&requirement.resource).copied().unwrap_or(0.0) < requirement.minimum
    }) {
        return (ComponentStatus::WaitingForInput, BTreeMap::new());
    }
    let outputs = component
        .outputs
        .iter()
        .map(|output| (output.resource, output.amount))
        .collect();
    (ComponentStatus::Active, outputs)
}

#[cfg(test)]
mod tests;
