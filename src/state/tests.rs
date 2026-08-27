use super::*;

#[test]
fn a_new_session_starts_with_a_selected_machine_and_story_note() {
    let data = GameData::load().unwrap();
    let session = GameSession::new(&data);

    assert_eq!(session.player.day, 1);
    assert_eq!(session.player.selected_component, "village_generator");
    assert_eq!(session.player.phase, StoryPhase::Opening);
    assert!(!session.player.journal.is_empty());
    assert!(session.village_water() > 0.0);
}

#[test]
fn save_migration_preserves_the_small_legacy_shape() {
    let data = GameData::load().unwrap();
    let value = serde_json::json!({
        "day": 7,
        "selected_component": "water_pump",
        "journal": ["A remembered note"]
    });

    let migrated =
        migrate_save_value(Some("0.0.1".to_owned()), value, &data.config, &data).unwrap();

    assert_eq!(migrated.version, data.config.version);
    assert_eq!(migrated.player.day, 7);
    assert_eq!(migrated.player.selected_component, "water_pump");
    assert_eq!(migrated.player.journal, vec!["A remembered note"]);
    assert_eq!(migrated.world.water_route_target(), "village");
}

#[test]
fn the_first_slice_story_moves_from_repair_to_partial_return_supply() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::new(&data);

    session.advance_story(&data).unwrap();
    session.repair_component("water_junction", &data).unwrap();
    assert_eq!(session.player.phase, StoryPhase::Maintenance);
    assert_eq!(session.world.water_route_target(), "foundry");
    assert_eq!(session.village_water(), 0.0);

    session.advance_story(&data).unwrap();
    session
        .repair_component("waterworks_return_pump", &data)
        .unwrap();
    session
        .toggle_component("waterworks_return_pump", &data)
        .unwrap();
    assert_eq!(
        session
            .world
            .component("waterworks_return_pump")
            .unwrap()
            .status,
        crate::machine::ComponentStatus::Active
    );
    assert!(session.village_water() > 0.0);
    session.advance_story(&data).unwrap();
    assert_eq!(session.player.phase, StoryPhase::ReturnSupply);
}
