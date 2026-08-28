use super::*;
use crate::data::GameData;

fn world() -> (GameData, MachineWorld) {
    let data = GameData::load().unwrap();
    let world = MachineWorld::from_definitions(
        &data.machines,
        &data.connections,
        &data.districts,
        &data.reactions,
    );
    (data, world)
}

#[test]
fn disabling_generator_propagates_through_power_pressure_and_water() {
    let (data, mut world) = world();
    assert!(world.component("water_pump").unwrap().is_active());
    assert!(world.component("village_water").unwrap().is_active());

    world.set_enabled("village_generator", false);
    world.refresh(&data.districts, &data.reactions);

    let pump = world.component("water_pump").unwrap();
    assert_eq!(pump.status, ComponentStatus::WaitingForInput);
    assert!(pump.effective_faults().contains(&Fault::Unpowered));
    assert_eq!(pump.output(ResourceKind::Pressure), 0.0);
    assert!(!world.component("village_water").unwrap().is_active());
}

#[test]
fn repairing_and_activating_generator_restores_the_chain() {
    let (data, mut world) = world();
    world.set_enabled("village_generator", false);
    world.refresh(&data.districts, &data.reactions);

    world.set_enabled("village_generator", true);
    world.refresh(&data.districts, &data.reactions);

    assert!(world.component("water_pump").unwrap().is_active());
    assert!(
        world
            .component("water_pump")
            .unwrap()
            .output(ResourceKind::Pressure)
            > 0.0
    );
    assert!(world.component("village_water").unwrap().is_active());
    assert_eq!(world.restoration[0].level, 3);
}

#[test]
fn repair_clears_explicit_faults_but_activation_remains_a_separate_action() {
    let (data, mut world) = world();
    let cooling = world.component("foundry_cooling").unwrap();
    assert_eq!(cooling.status, ComponentStatus::NeedsRepair);

    world.repair("foundry_cooling").unwrap();
    world.set_enabled("foundry_cooling", false);
    world.refresh(&data.districts, &data.reactions);

    assert_eq!(
        world.component("foundry_cooling").unwrap().status,
        ComponentStatus::Disabled
    );
    world.set_enabled("foundry_cooling", true);
    world.refresh(&data.districts, &data.reactions);
    assert!(world.component("foundry_cooling").unwrap().is_active());
}

#[test]
fn rerouting_water_persists_and_changes_the_reacted_to_area() {
    let (data, mut world) = world();
    assert_eq!(world.water_route_target(), "village");
    assert!(world.component("village_water").unwrap().is_active());

    assert_eq!(world.reroute_water(), "waterworks");
    world.refresh(&data.districts, &data.reactions);

    assert_eq!(world.water_route_target(), "waterworks");
    assert!(!world.component("village_water").unwrap().is_active());
    assert!(world.component("waterworks_intake").unwrap().is_active());
}

#[test]
fn repairing_junction_alone_keeps_the_accidental_village_route() {
    let (data, mut world) = world();
    world.repair("water_junction").unwrap();
    world.refresh(&data.districts, &data.reactions);

    assert_eq!(world.water_route_target(), "village");
    assert!(world.component("village_water").unwrap().is_active());
    assert!(!world.component("waterworks_intake").unwrap().is_active());
}

#[test]
fn activating_repaired_junction_restores_original_waterworks_route() {
    let (data, mut world) = world();
    world.repair("water_junction").unwrap();
    world.activate("water_junction").unwrap();
    world.refresh(&data.districts, &data.reactions);

    assert_eq!(world.water_route_target(), "waterworks");
    assert_eq!(
        world
            .component("village_water")
            .unwrap()
            .input(ResourceKind::Water),
        0.0
    );
    assert!(world.component("waterworks_intake").unwrap().is_active());
}

#[test]
fn repairing_return_pump_does_not_activate_it() {
    let (data, mut world) = world();
    world.repair("waterworks_return_pump").unwrap();
    world.refresh(&data.districts, &data.reactions);
    assert_eq!(
        world.component("waterworks_return_pump").unwrap().status,
        ComponentStatus::Disabled
    );
    assert_eq!(
        world
            .component("waterworks_return_pump")
            .unwrap()
            .output(ResourceKind::Water),
        0.0
    );
}

#[test]
fn return_pump_receives_water_from_the_visible_intake() {
    let (data, mut world) = world();
    world.repair("water_junction").unwrap();
    world.activate("water_junction").unwrap();
    world.repair("waterworks_return_pump").unwrap();
    world.activate("waterworks_return_pump").unwrap();
    world.refresh(&data.districts, &data.reactions);

    let intake = world.component("waterworks_intake").unwrap();
    let return_pump = world.component("waterworks_return_pump").unwrap();
    assert!(intake.output(ResourceKind::Water) > 0.0);
    assert!(return_pump.input(ResourceKind::Water) > 0.0);
    assert!(return_pump.input(ResourceKind::Power) > 0.0);
    assert!(return_pump.output(ResourceKind::Water) > 0.0);
    assert!(world.connections.iter().any(|connection| {
        connection.from == "waterworks_intake"
            && connection.to == "waterworks_return_pump"
            && connection.resource == ResourceKind::Water
    }));
}
