use super::*;

#[test]
fn movement_stays_inside_the_connected_district_and_respects_scenery() {
    let edge = move_player(
        SceneId::HomeVillage,
        PlayerPosition::new(850.0, 530.0),
        PlayerPosition::new(100.0, 100.0),
    );
    assert_eq!(edge, PlayerPosition::new(872.0, 548.0));

    let blocked = move_player(
        SceneId::HomeVillage,
        PlayerPosition::new(175.0, 112.0),
        PlayerPosition::new(-30.0, 0.0),
    );
    assert_eq!(blocked, PlayerPosition::new(175.0, 112.0));
}

#[test]
fn every_story_target_occupies_the_same_playable_space() {
    let targets = [
        (
            PlayerPosition::new(475.0, 245.0),
            WorldTarget::Machine("water_junction"),
        ),
        (
            PlayerPosition::new(725.0, 205.0),
            WorldTarget::Machine("waterworks_intake"),
        ),
        (
            PlayerPosition::new(725.0, 390.0),
            WorldTarget::Machine("waterworks_return_pump"),
        ),
        (
            PlayerPosition::new(145.0, 455.0),
            WorldTarget::Npc(NpcId::Mira),
        ),
        (
            PlayerPosition::new(645.0, 110.0),
            WorldTarget::Npc(NpcId::Sella),
        ),
    ];
    for (position, expected) in targets {
        assert_eq!(
            nearby_target(SceneId::HomeVillage, position),
            Some(expected)
        );
    }
}

#[test]
fn legacy_scene_ids_resolve_to_the_connected_district_geometry() {
    for scene in [
        SceneId::HomeVillage,
        SceneId::MaintenanceArea,
        SceneId::Waterworks,
    ] {
        assert_eq!(
            machine_position(scene, "water_junction"),
            Some(PlayerPosition::new(475.0, 245.0))
        );
        assert_eq!(scene.label(), "HYDRAULIC DISTRICT");
    }
}
