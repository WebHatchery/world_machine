use super::*;
use crate::data::GameData;
use crate::machine::{ComponentStatus, RepairState, ResourceKind};
use crate::world::{ExitId, PlayerPosition, SceneId};

fn session() -> (GameData, GameSession) {
    let data = GameData::load().unwrap();
    let session = GameSession::new(&data);
    (data, session)
}

fn at_mira(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(290.0, 370.0);
}

fn at_junction(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(430.0, 280.0);
}

fn at_toma(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(570.0, 270.0);
}

fn at_intake(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(300.0, 220.0);
}

fn at_sella(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(155.0, 190.0);
}

fn at_return_pump(session: &mut GameSession) {
    session.player.position = PlayerPosition::new(560.0, 400.0);
}

#[test]
fn opening_starts_in_home_village_with_weak_water_and_touch_objective() {
    let (_data, session) = session();
    assert_eq!(session.player.scene, SceneId::HomeVillage);
    assert_eq!(session.player.phase, StoryPhase::Opening);
    assert!(session.village_water() > 0.0);
    assert_eq!(session.waterworks_water(), 0.0);
    assert!(session.objective().contains("Talk to Mira"));
}

#[test]
fn village_conversation_and_exit_are_story_gated() {
    let (data, mut session) = session();
    assert!(session.enter_exit(ExitId::Maintenance, &data).is_err());
    at_mira(&mut session);
    session.interact(&data).unwrap();
    assert!(session.player.story.heard_village_concern);
    assert!(session.objective().contains("Junction C"));
    assert!(session.interact(&data).is_err());
    session.continue_dialogue(&data);
    session.continue_dialogue(&data);
    session.enter_exit(ExitId::Maintenance, &data).unwrap();
    assert_eq!(session.player.scene, SceneId::MaintenanceArea);
    assert_eq!(session.player.position, PlayerPosition::new(85.0, 280.0));
}

#[test]
fn mira_dialogue_reacts_after_the_village_loses_its_route() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session
        .enter_exit(ExitId::VillageFromMaintenance, &data)
        .unwrap();
    at_mira(&mut session);
    session.interact(&data).unwrap();

    assert!(session
        .dialogue
        .as_ref()
        .unwrap()
        .current_line()
        .contains("dry"));
    assert!(session.objective().contains("Talk to Toma"));
}

#[test]
fn returning_from_an_area_lands_at_the_matching_village_gate() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session
        .enter_exit(ExitId::VillageFromMaintenance, &data)
        .unwrap();
    assert_eq!(session.player.position, PlayerPosition::new(790.0, 250.0));

    session.player.story.heard_village_challenge = true;
    session.enter_exit(ExitId::Waterworks, &data).unwrap();
    assert_eq!(session.player.position, PlayerPosition::new(85.0, 470.0));
}

#[test]
fn mira_dialogue_acknowledges_partial_return_flow() {
    let data = GameData::load().unwrap();
    let mut session = GameSession::capture_fixture(&data, "after_waterworks_activation").unwrap();
    session
        .enter_exit(ExitId::VillageFromWaterworks, &data)
        .unwrap();
    at_mira(&mut session);
    session.interact(&data).unwrap();

    assert!(session
        .dialogue
        .as_ref()
        .unwrap()
        .current_line()
        .contains("breathing"));
    assert!(session.player.story.return_pump_activated);
}

#[test]
fn first_repair_clears_fault_without_changing_the_accidental_route() {
    let (data, mut session) = session();
    session.player.story.heard_village_concern = true;
    session.enter_exit(ExitId::Maintenance, &data).unwrap();
    at_junction(&mut session);
    assert!(session.repair_component("water_junction", &data).is_err());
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
    assert_eq!(
        session.world.component("water_junction").unwrap().status,
        ComponentStatus::Active
    );
}

#[test]
fn first_activation_propagates_to_waterworks_and_removes_village_supply() {
    let (data, mut session) = session();
    session.player.story.heard_village_concern = true;
    session.enter_exit(ExitId::Maintenance, &data).unwrap();
    at_junction(&mut session);
    session.interact(&data).unwrap();
    session.repair_component("water_junction", &data).unwrap();
    assert!(session.activate_component("water_junction", &data).is_ok());
    assert_eq!(session.world.water_route_target(), "waterworks");
    assert_eq!(session.village_water(), 0.0);
    assert!(session.waterworks_water() > 0.0);
    assert!(session.player.story.first_machine_activated);
}

#[test]
fn village_reaction_and_challenge_derive_from_the_changed_world() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    assert!(!session
        .world
        .reactions
        .iter()
        .any(|reaction| reaction.id == "village_fountain" && reaction.active));
    session
        .enter_exit(ExitId::VillageFromMaintenance, &data)
        .unwrap();
    assert!(session.player.story.witnessed_village_consequence);
    assert!(session.objective().contains("Talk to Toma"));
    at_toma(&mut session);
    session.interact(&data).unwrap();
    assert!(session.player.story.heard_village_challenge);
    assert!(session
        .dialogue
        .as_ref()
        .unwrap()
        .current_line()
        .contains("dry"));
}

#[test]
fn waterworks_return_repair_alone_does_not_produce_flow_but_activation_does() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session.player.story.witnessed_village_consequence = true;
    session.player.story.heard_village_challenge = true;
    session.player.scene = SceneId::Waterworks;
    session.player.story.waterworks_arrived = true;
    at_sella(&mut session);
    session.interact(&data).unwrap();
    session.continue_dialogue(&data);
    session.continue_dialogue(&data);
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
            .output(ResourceKind::Water),
        0.0
    );
    assert_eq!(session.village_water(), 0.0);
    session
        .activate_component("waterworks_return_pump", &data)
        .unwrap();
    assert!(session.village_water() > 0.0);
    assert!(session.partial_return_active());
}

#[test]
fn story_gates_reject_out_of_order_repairs_and_routes() {
    let (data, mut session) = session();
    assert!(session.activate_component("water_junction", &data).is_err());
    assert!(session.enter_exit(ExitId::Waterworks, &data).is_err());
    session.player.story.heard_village_concern = true;
    session.enter_exit(ExitId::Maintenance, &data).unwrap();
    at_junction(&mut session);
    session.interact(&data).unwrap();
    assert!(session.activate_component("water_junction", &data).is_err());
    assert!(session
        .enter_exit(ExitId::VillageFromMaintenance, &data)
        .is_err());
}

#[test]
fn waterworks_requires_sella_before_intake_and_requires_return_pump_before_exit() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session.player.story.witnessed_village_consequence = true;
    session.player.story.heard_village_challenge = true;
    session.player.story.waterworks_arrived = true;
    session.player.scene = SceneId::Waterworks;
    at_intake(&mut session);
    assert!(session.inspect_component("foundry_cistern", &data).is_err());
    at_sella(&mut session);
    session.interact(&data).unwrap();
    assert!(session.player.story.spoke_to_sella);
    session.continue_dialogue(&data);
    session.continue_dialogue(&data);
    at_intake(&mut session);
    session.interact(&data).unwrap();
    assert!(session.player.story.inspected_waterworks_intake);
    assert!(session
        .enter_exit(ExitId::VillageFromWaterworks, &data)
        .is_err());
}

#[test]
fn sella_dialogue_reacts_after_return_pump_activation() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session.player.story.witnessed_village_consequence = true;
    session.player.story.heard_village_challenge = true;
    session.player.story.waterworks_arrived = true;
    session.player.story.spoke_to_sella = true;
    session.player.scene = SceneId::Waterworks;
    at_intake(&mut session);
    session.interact(&data).unwrap();
    at_return_pump(&mut session);
    session.interact(&data).unwrap();
    session
        .repair_component("waterworks_return_pump", &data)
        .unwrap();
    session
        .activate_component("waterworks_return_pump", &data)
        .unwrap();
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
fn save_load_round_trip_restores_scene_player_story_route_components_and_reactions() {
    let (data, mut session) = session();
    session.seed_first_activation(&data).unwrap();
    session
        .enter_exit(ExitId::VillageFromMaintenance, &data)
        .unwrap();
    at_toma(&mut session);
    session.interact(&data).unwrap();
    let save = session.to_save(&data.config.version);
    let encoded = serde_json::to_value(&save).unwrap();
    let decoded: SaveData = serde_json::from_value(encoded).unwrap();
    let restored = GameSession::from_save(decoded, &data);
    assert_eq!(restored.player.scene, SceneId::HomeVillage);
    assert_eq!(restored.player.position, PlayerPosition::new(570.0, 270.0));
    assert!(restored.player.story.heard_village_challenge);
    assert_eq!(restored.world.water_route_target(), "waterworks");
    assert_eq!(
        restored
            .world
            .component("water_junction")
            .unwrap()
            .repair_state,
        RepairState::Repaired
    );
    assert!(!restored
        .world
        .reactions
        .iter()
        .any(|reaction| reaction.id == "village_fountain" && reaction.active));
    assert!(restored.dialogue.is_none());
}

#[test]
fn save_during_dialogue_keeps_story_progress_but_loads_without_transient_dialogue() {
    let (data, mut session) = session();
    at_mira(&mut session);
    session.interact(&data).unwrap();
    assert!(session.dialogue.is_some());
    assert!(session.player.story.heard_village_concern);
    let encoded = serde_json::to_value(session.to_save(&data.config.version)).unwrap();
    let decoded: SaveData = serde_json::from_value(encoded).unwrap();
    let restored = GameSession::from_save(decoded, &data);
    assert!(restored.dialogue.is_none());
    assert!(restored.player.story.heard_village_concern);
    assert!(restored.objective().contains("Junction C"));
}

#[test]
fn prior_dashboard_save_migrates_to_a_coherent_home_village_opening() {
    let (data, session) = session();
    let value = serde_json::json!({
        "version": "0.1.0",
        "player": {
            "day": 8,
            "selected_component": "water_junction",
            "journal": ["An old dashboard note"],
            "phase": "opening"
        },
        "world": session.world
    });
    let migrated =
        migrate_save_value(Some("0.1.0".to_owned()), value, &data.config, &data).unwrap();
    let restored = GameSession::from_save(migrated, &data);
    assert_eq!(restored.player.scene, SceneId::HomeVillage);
    assert_eq!(restored.player.phase, StoryPhase::Opening);
    assert_eq!(restored.world.water_route_target(), "village");
    assert!(restored.village_water() > 0.0);
    assert!(restored.objective().contains("Talk to Mira"));
}

#[test]
fn capture_fixtures_seed_each_coherent_playable_state() {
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
        assert!(session.player.position.x.is_finite());
        assert!(session.player.position.y.is_finite());
        assert!(!session.objective().is_empty());
    }
}

#[test]
fn capture_fixtures_match_their_story_and_machine_expectations() {
    let data = GameData::load().unwrap();
    let opening = GameSession::capture_fixture(&data, "opening").unwrap();
    assert_eq!(opening.player.scene, SceneId::HomeVillage);
    assert!(opening.village_water() > 0.0);
    assert_eq!(opening.waterworks_water(), 0.0);
    assert!(opening.dialogue.is_none());

    let before = GameSession::capture_fixture(&data, "before_first_repair").unwrap();
    assert_eq!(before.player.scene, SceneId::MaintenanceArea);
    assert_eq!(
        before.inspected_component.as_deref(),
        Some("water_junction")
    );
    assert_eq!(before.world.water_route_target(), "village");
    assert!(before.nearby_target().is_some());

    let after = GameSession::capture_fixture(&data, "after_first_activation").unwrap();
    assert_eq!(after.world.water_route_target(), "waterworks");
    assert_eq!(after.village_water(), 0.0);
    assert!(after.waterworks_water() > 0.0);
    assert_eq!(after.inspected_component.as_deref(), Some("water_junction"));

    let repaired = GameSession::capture_fixture(&data, "after_first_repair").unwrap();
    assert_eq!(repaired.world.water_route_target(), "village");
    assert_eq!(
        repaired
            .world
            .component("water_junction")
            .unwrap()
            .repair_state,
        RepairState::Repaired
    );
    assert!(!repaired.player.story.first_machine_activated);
    assert!(repaired.objective().contains("Activate"));

    let consequence = GameSession::capture_fixture(&data, "village_consequence").unwrap();
    assert_eq!(consequence.player.scene, SceneId::HomeVillage);
    assert_eq!(consequence.village_water(), 0.0);
    assert_eq!(consequence.dialogue.as_ref().unwrap().speaker, "TOMA");
    assert!(consequence.player.story.heard_village_challenge);
    assert!(consequence.objective().contains("Waterworks"));

    let arrival = GameSession::capture_fixture(&data, "waterworks_arrival").unwrap();
    assert_eq!(arrival.player.scene, SceneId::Waterworks);
    assert!(arrival.player.story.spoke_to_sella);
    assert!(arrival.dialogue.as_ref().unwrap().speaker == "SELLA");
    assert!(arrival.inspected_component.is_none());
    assert!(arrival.waterworks_water() > 0.0);

    let mut completed = GameSession::capture_fixture(&data, "after_waterworks_activation").unwrap();
    assert!(completed.partial_return_active());
    assert!(completed.village_water() > 0.0);
    assert!(completed.player.story.return_pump_activated);
    assert!(completed
        .enter_exit(ExitId::VillageFromWaterworks, &data)
        .is_ok());
}
