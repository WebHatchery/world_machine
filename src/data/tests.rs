use super::*;

#[test]
fn embedded_world_data_loads_and_connects() {
    let data = GameData::load().unwrap();

    assert_eq!(data.config.game_name, "the_world_machine");
    assert_eq!(data.machines.len(), 10);
    assert_eq!(data.connections.len(), 11);
    assert_eq!(data.districts.len(), 3);
    assert!(!data.reactions.is_empty());
}

#[test]
fn every_machine_has_a_district_and_every_district_has_a_milestone() {
    let data = GameData::load().unwrap();
    for machine in &data.machines {
        assert!(data
            .districts
            .iter()
            .any(|district| district.id == machine.district_id));
    }
    for district in &data.districts {
        assert!(!district.milestones.is_empty());
    }
}
