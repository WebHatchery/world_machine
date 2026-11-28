use super::*;

#[test]
fn embedded_world_data_loads_and_connects() {
    let data = GameData::load().unwrap();

    assert_eq!(data.config.game_name, "the_world_machine");
    assert_eq!(data.machines.len(), 10);
    assert_eq!(data.connections.len(), 12);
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
    let baseline = data;
    let mut invalid = baseline.clone();
    invalid.connections[1].id = invalid.connections[0].id.clone();
    assert!(invalid.validate().unwrap_err().contains("connections.json"));
    let mut invalid = baseline.clone();
    invalid.districts[1].id = invalid.districts[0].id.clone();
    assert!(invalid.validate().unwrap_err().contains("districts.json"));
    let mut invalid = baseline.clone();
    invalid.reactions[1].id = invalid.reactions[0].id.clone();
    assert!(invalid.validate().unwrap_err().contains("reactions.json"));
    let mut invalid = baseline.clone();
    invalid.machines[0].dependencies.push("missing".into());
    assert!(invalid
        .validate()
        .unwrap_err()
        .contains("missing dependency"));
    let mut invalid = baseline.clone();
    invalid.districts[0].milestones[0]
        .requires_active
        .push("missing".into());
    assert!(invalid.validate().unwrap_err().contains("districts.json"));
    let mut invalid = baseline.clone();
    invalid.districts[0].milestones[1].level = invalid.districts[0].milestones[0].level;
    assert!(invalid
        .validate()
        .unwrap_err()
        .contains("duplicate milestone"));
    let mut invalid = baseline;
    invalid.reactions[0].component_id = Some("missing".into());
    assert!(invalid.validate().unwrap_err().contains("reactions.json"));
}
