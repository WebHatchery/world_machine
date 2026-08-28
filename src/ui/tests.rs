use super::*;

#[test]
fn visible_movement_pad_maps_each_direction_without_keyboard_input() {
    let up = movement_input(
        Vec2::new(PAD_ORIGIN.x + PAD_SIZE * 1.5, PAD_ORIGIN.y + PAD_SIZE * 0.5),
        true,
    );
    let left = movement_input(
        Vec2::new(PAD_ORIGIN.x + PAD_SIZE * 0.5, PAD_ORIGIN.y + PAD_SIZE * 1.5),
        true,
    );
    let right = movement_input(
        Vec2::new(PAD_ORIGIN.x + PAD_SIZE * 2.5, PAD_ORIGIN.y + PAD_SIZE * 1.5),
        true,
    );
    let down = movement_input(
        Vec2::new(PAD_ORIGIN.x + PAD_SIZE * 1.5, PAD_ORIGIN.y + PAD_SIZE * 2.5),
        true,
    );

    assert_eq!(up, Vec2::new(0.0, -1.0));
    assert_eq!(left, Vec2::new(-1.0, 0.0));
    assert_eq!(right, Vec2::new(1.0, 0.0));
    assert_eq!(down, Vec2::new(0.0, 1.0));
    assert_eq!(movement_input(Vec2::ZERO, false), Vec2::ZERO);
}

#[test]
fn dialogue_makes_every_background_control_non_interactive() {
    let pointer = Vec2::new(1_100.0, 635.0);
    assert_eq!(background_pointer(pointer, false), pointer);
    assert_eq!(
        background_pointer(pointer, true),
        Vec2::new(-10_000.0, -10_000.0)
    );
}
