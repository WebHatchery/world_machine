use super::*;
use crate::data::GameData;
use crate::machine::{ComponentStatus, RepairState};

fn session() -> (GameData, GameSession) {
    let data = GameData::load().unwrap();
    let session = GameSession::new(&data);
    (data, session)
}

fn at(session: &mut GameSession, position: PlayerPosition) {
    session.player.position = position;
    session.inspected_component = None;
}

fn at_mira(session: &mut GameSession) {
    at(session, PlayerPosition::new(145.0, 455.0));
}

fn at_toma(session: &mut GameSession) {
    at(session, PlayerPosition::new(355.0, 460.0));
}

fn at_sella(session: &mut GameSession) {
    at(session, PlayerPosition::new(645.0, 110.0));
}

fn at_junction(session: &mut GameSession) {
    at(session, PlayerPosition::new(425.0, 245.0));
}

fn at_intake(session: &mut GameSession) {
    at(session, PlayerPosition::new(675.0, 205.0));
}

fn at_return_pump(session: &mut GameSession) {
    at(session, PlayerPosition::new(675.0, 390.0));
}

fn close_dialogue(session: &mut GameSession, data: &GameData) {
    while session.dialogue.is_some() {
        session.continue_dialogue(data);
    }
}

fn activate_first_route(session: &mut GameSession, data: &GameData) {
    at_mira(session);
    session.interact(data).unwrap();
    close_dialogue(session, data);
    at_junction(session);
    session.interact(data).unwrap();
    session.repair_component("water_junction", data).unwrap();
    session.activate_component("water_junction", data).unwrap();
}

fn witness_and_talk_to_toma(session: &mut GameSession, data: &GameData) {
    at_toma(session);
    session.update_movement(PlayerPosition::new(0.0, 0.0), 0.0);
    session.interact(data).unwrap();
    close_dialogue(session, data);
}

#[test]
fn opening_places_the_player_in_one_connected_district() {
    let (_, session) = session();
    assert_eq!(session.player.scene, SceneId::HomeVillage);
    assert_eq!(session.player.scene.label(), "HYDRAULIC DISTRICT");
    assert!(session.village_water() > 0.0);
    assert_eq!(session.waterworks_water(), 0.0);
    assert!(session.objective().contains("Mira"));
}

#[test]
fn first_repair_keeps_the_visible_overflow_route() {
    let (data, mut session) = session();
    at_mira(&mut session);
    session.interact(&data).unwrap();
    close_dialogue(&mut session, &data);
    at_junction(&mut session);
    session.interact(&data).unwrap();
    session.repair_component("water_junction", &data).unwrap();

    assert_eq!(session.world.water_route_target(), "village");
    assert!(session.village_water() > 0.0);
    assert_eq!(
        session
            .world
            .component("water_junction")
            .unwrap()
            .repair_state,
        RepairState::Repaired
    );
}

#[test]
fn junction_activation_moves_water_to_the_intake_and_drains_the_village() {
    let (data, mut session) = session();
    activate_first_route(&mut session, &data);

    assert_eq!(session.world.water_route_target(), "waterworks");
    assert_eq!(session.village_water(), 0.0);
    assert!(session.waterworks_water() > 0.0);
    assert!(!session.player.story.witnessed_village_consequence);

    session.player.position = PlayerPosition::new(300.0, 420.0);
    session.update_movement(PlayerPosition::new(0.0, 0.0), 0.0);
    assert!(session.player.story.witnessed_village_consequence);
    assert!(session.objective().contains("Toma"));
}

#[test]
fn connected_story_walks_from_consequence_to_intake_to_return_pump() {
    let (data, mut session) = session();
    activate_first_route(&mut session, &data);
    witness_and_talk_to_toma(&mut session, &data);

    at_sella(&mut session);
    let sella_position = session.player.position;
    session.interact(&data).unwrap();
    assert_eq!(session.player.position, sella_position);
    assert!(session.player.story.waterworks_arrived);
    assert!(session.player.story.spoke_to_sella);
    close_dialogue(&mut session, &data);

    at_intake(&mut session);
    session.interact(&data).unwrap();
    assert!(session.player.story.inspected_waterworks_intake);
    at_return_pump(&mut session);
    session.interact(&data).unwrap();
    session
        .repair_component("waterworks_return_pump", &data)
        .unwrap();
    assert_eq!(session.village_water(), 0.0);
    session
        .activate_component("waterworks_return_pump", &data)
        .unwrap();

    assert!(session.partial_return_active());
    assert!(session.village_water() > 0.0);
    let pump = session.world.component("waterworks_return_pump").unwrap();
    assert!(pump.input(ResourceKind::Water) > 0.0);
    assert!(pump.input(ResourceKind::Power) > 0.0);
}

#[test]
fn intake_and_return_pump_reject_out_of_order_actions() {
    let (data, mut session) = session();
    at_intake(&mut session);
    assert!(session.interact(&data).is_err());
    at_return_pump(&mut session);
    assert!(session.interact(&data).is_err());
    at_junction(&mut session);
    session.interact(&data).unwrap();
    assert!(session.activate_component("water_junction", &data).is_err());
}

#[test]
fn repair_alone_leaves_return_pump_disabled_and_dry() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::capture_fixture(&data, "after_first_activation").unwrap();
    session.player.story.heard_village_challenge = true;
    at_sella(&mut session);
    session.interact(&data).unwrap();
    close_dialogue(&mut session, &data);
    at_intake(&mut session);
    session.interact(&data).unwrap();
    at_return_pump(&mut session);
    session.interact(&data).unwrap();
    session
        .repair_component("waterworks_return_pump", &data)
        .unwrap();

    assert_eq!(
        session
            .world
            .component("waterworks_return_pump")
            .unwrap()
            .status,
        ComponentStatus::Disabled
    );
    assert_eq!(session.village_water(), 0.0);
}

#[test]
fn dialogue_reacts_to_the_partial_return() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::capture_fixture(&data, "after_waterworks_activation").unwrap();
    at_mira(&mut session);
    session.interact(&data).unwrap();
    assert!(session
        .dialogue
        .as_ref()
        .unwrap()
        .current_line()
        .contains("breathing"));

    close_dialogue(&mut session, &data);
    at_sella(&mut session);
    session.interact(&data).unwrap();
    assert!(session
        .dialogue
        .as_ref()
        .unwrap()
        .current_line()
        .contains("singing"));
}

#[test]
fn save_load_round_trip_preserves_connected_progress() {
    let data = GameData::load().unwrap();
    let session = GameSession::capture_fixture(&data, "after_waterworks_activation").unwrap();
    let encoded = serde_json::to_value(session.to_save(&data.config.version)).unwrap();
    let decoded: SaveData = serde_json::from_value(encoded).unwrap();
    let restored = GameSession::from_save(decoded, &data);

    assert_eq!(restored.player.scene, SceneId::HomeVillage);
    assert!(restored.player.story.return_pump_activated);
    assert!(restored.partial_return_active());
    assert!(restored.world.component("waterworks_intake").is_some());
    assert!(restored.dialogue.is_none());
}

#[test]
fn old_room_save_is_rebuilt_into_the_connected_graph() {
    let (data, session) = session();
    let mut save = session.to_save("0.1.0");
    save.player.scene = SceneId::Waterworks;
    save.player.selected_component = "foundry_cistern".to_owned();
    save.player.story.first_machine_repaired = true;
    save.player.story.first_machine_activated = true;
    save.world
        .components
        .retain(|component| component.id != "waterworks_intake");

    let restored = GameSession::from_save(save, &data);
    assert_eq!(restored.player.scene, SceneId::HomeVillage);
    assert_eq!(restored.player.selected_component, "waterworks_intake");
    assert!(restored.world.component("waterworks_intake").is_some());
    assert_eq!(restored.world.water_route_target(), "waterworks");
}

#[test]
fn saving_during_dialogue_keeps_progress_but_closes_the_panel_on_load() {
    let (data, mut session) = session();
    at_mira(&mut session);
    session.interact(&data).unwrap();
    let restored = GameSession::from_save(session.to_save(&data.config.version), &data);
    assert!(restored.player.story.heard_village_concern);
    assert!(restored.dialogue.is_none());
}

#[test]
fn legacy_field_log_migrates_to_the_connected_opening() {
    let (data, _) = session();
    let value = serde_json::json!({
        "day": 8,
        "selected_component": "water_junction",
        "journal": ["An old dashboard note"]
    });
    let migrated =
        migrate_save_value(Some("0.1.0".to_owned()), value, &data.config, &data).unwrap();
    let restored = GameSession::from_save(migrated, &data);
    assert_eq!(restored.player.scene.label(), "HYDRAULIC DISTRICT");
    assert!(restored.village_water() > 0.0);
    assert!(restored.objective().contains("Mira"));
}

#[test]
fn capture_fixtures_are_coherent_connected_states() {
    let data = GameData::load().unwrap();
    for fixture in [
        "opening",
        "before_first_repair",
        "after_first_repair",
        "after_first_activation",
        "village_consequence",
        "waterworks_arrival",
        "after_waterworks_activation",
    ] {
        let session = GameSession::capture_fixture(&data, fixture).unwrap();
        assert_eq!(session.player.scene, SceneId::HomeVillage, "{fixture}");
        assert!(session.player.position.x.is_finite(), "{fixture}");
        assert!(
            session.nearby_target().is_some() || fixture == "opening",
            "{fixture}"
        );
    }

    let opening = GameSession::capture_fixture(&data, "opening").unwrap();
    assert!(opening.village_water() > 0.0);
    let activated = GameSession::capture_fixture(&data, "after_first_activation").unwrap();
    assert!(activated.waterworks_water() > 0.0);
    assert_eq!(activated.village_water(), 0.0);
    let completed = GameSession::capture_fixture(&data, "after_waterworks_activation").unwrap();
    assert!(completed.partial_return_active());
    assert!(completed.village_water() > 0.0);
}
