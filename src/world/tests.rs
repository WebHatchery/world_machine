use super::*;

#[test]
fn movement_stays_inside_room_and_does_not_cross_scenery() {
    let edge = move_player(
        SceneId::HomeVillage,
        PlayerPosition::new(850.0, 540.0),
        PlayerPosition::new(100.0, 100.0),
    );
    assert_eq!(edge, PlayerPosition::new(872.0, 548.0));

    let blocked = move_player(
        SceneId::HomeVillage,
        PlayerPosition::new(150.0, 220.0),
        PlayerPosition::new(0.0, -30.0),
    );
    assert_eq!(blocked, PlayerPosition::new(150.0, 220.0));
}

#[test]
fn proximity_targets_are_only_available_near_world_objects() {
    assert_eq!(
        nearby_target(SceneId::MaintenanceArea, PlayerPosition::new(480.0, 280.0)),
        Some(WorldTarget::Machine("water_junction"))
    );
    assert_eq!(
        nearby_target(SceneId::MaintenanceArea, PlayerPosition::new(480.0, 500.0)),
        None
    );
}
