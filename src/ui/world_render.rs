//! Draw the connected hydraulic district as one readable machine cutaway.

use super::world_objects::{
    building, fountain, label_box, machine, person, pipe_path, player, reservoir, screen_point,
};
use super::{UiContext, MAP_RECT};
use crate::world::{machine_position, npc_position, NpcId, PlayerPosition, SceneId, WorldTarget};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

const RESERVOIR: PlayerPosition = PlayerPosition::new(92.0, 112.0);
const PRESSURE_PUMP: PlayerPosition = PlayerPosition::new(232.0, 112.0);
const FILTER: PlayerPosition = PlayerPosition::new(360.0, 112.0);
const JUNCTION: PlayerPosition = PlayerPosition::new(475.0, 245.0);
const INTAKE: PlayerPosition = PlayerPosition::new(725.0, 205.0);
const RETURN_PUMP: PlayerPosition = PlayerPosition::new(725.0, 390.0);
const FOUNTAIN: PlayerPosition = PlayerPosition::new(250.0, 430.0);

pub(super) fn draw_world(ctx: &UiContext<'_>) {
    draw_frame();
    draw_cutaway_base();
    draw_districts();
    draw_buildings();
    draw_network(ctx);
    draw_people(ctx);
    player(ctx.session.player.position);
    draw_target(ctx);
}

fn draw_frame() {
    draw_surface(
        Rect::new(24.0, 98.0, 864.0, 606.0),
        &SurfaceStyle::new(Color::new(0.04, 0.075, 0.095, 1.0))
            .with_border(1.0, Color::new(0.22, 0.47, 0.47, 0.9)),
    );
    draw_surface_with_title(
        Rect::new(24.0, 98.0, 864.0, 38.0),
        Some("THE FIRST WATER // COMPLETE HYDRAULIC CIRCUIT"),
        &SurfaceStyle::new(Color::new(0.06, 0.13, 0.15, 1.0))
            .with_border(1.0, Color::new(0.22, 0.47, 0.47, 0.9)),
        TextStyle::new(15.0, Color::new(0.73, 0.92, 0.82, 1.0)),
    );
}

fn draw_cutaway_base() {
    draw_rectangle(
        MAP_RECT.x,
        MAP_RECT.y,
        MAP_RECT.w,
        MAP_RECT.h,
        Color::new(0.075, 0.12, 0.13, 1.0),
    );
    for x in 0..13 {
        let px = MAP_RECT.x + x as f32 * MAP_RECT.w / 12.0;
        draw_line(
            px,
            MAP_RECT.y,
            px,
            MAP_RECT.bottom(),
            1.0,
            Color::new(0.34, 0.52, 0.48, 0.10),
        );
    }
    for y in 0..9 {
        let py = MAP_RECT.y + y as f32 * MAP_RECT.h / 8.0;
        draw_line(
            MAP_RECT.x,
            py,
            MAP_RECT.right(),
            py,
            1.0,
            Color::new(0.34, 0.52, 0.48, 0.10),
        );
    }
}

fn draw_districts() {
    let waterworks = world_rect(575.0, 35.0, 290.0, 425.0);
    let route_control = world_rect(415.0, 175.0, 175.0, 210.0);
    let village = world_rect(35.0, 305.0, 380.0, 240.0);
    draw_rectangle(
        waterworks.x,
        waterworks.y,
        waterworks.w,
        waterworks.h,
        Color::new(0.055, 0.18, 0.22, 0.66),
    );
    draw_rectangle(
        route_control.x,
        route_control.y,
        route_control.w,
        route_control.h,
        Color::new(0.18, 0.14, 0.10, 0.55),
    );
    draw_rectangle(
        village.x,
        village.y,
        village.w,
        village.h,
        Color::new(0.12, 0.24, 0.16, 0.72),
    );
    label_box(
        PlayerPosition::new(720.0, 55.0),
        "WATERWORKS // SOURCE + RETURN",
        true,
    );
    label_box(
        PlayerPosition::new(500.0, 190.0),
        "JUNCTION C // ROUTE CONTROL",
        true,
    );
    label_box(
        PlayerPosition::new(215.0, 318.0),
        "HOME VILLAGE // END OF BOTH ROUTES",
        true,
    );
}

fn draw_buildings() {
    building(
        PlayerPosition::new(48.0, 338.0),
        105.0,
        70.0,
        "MILL",
        Color::new(0.55, 0.36, 0.24, 1.0),
    );
    building(
        PlayerPosition::new(165.0, 345.0),
        145.0,
        52.0,
        "CHANNEL HOUSE",
        Color::new(0.42, 0.31, 0.26, 1.0),
    );
}

fn draw_network(ctx: &UiContext<'_>) {
    let source_active = active(ctx, "upper_reservoir");
    let pump_active = active(ctx, "water_pump");
    let filter_active = active(ctx, "filtration_tower");
    let intake_active = ctx.session.waterworks_water() > 0.0;
    let village_active = ctx.session.village_water() > 0.0;
    let return_active = ctx.session.partial_return_active();
    let original_route = ctx.session.world.water_route_target() == "waterworks";

    pipe_path(
        &[RESERVOIR, PRESSURE_PUMP],
        source_active,
        ctx.animation_time,
        Color::new(0.32, 0.76, 0.92, 1.0),
    );
    pipe_path(
        &[PRESSURE_PUMP, FILTER],
        pump_active,
        ctx.animation_time,
        Color::new(0.94, 0.69, 0.32, 1.0),
    );
    pipe_path(
        &[FILTER, PlayerPosition::new(430.0, 112.0), JUNCTION],
        filter_active,
        ctx.animation_time,
        Color::new(0.35, 0.82, 0.93, 1.0),
    );
    pipe_path(
        &[
            JUNCTION,
            PlayerPosition::new(475.0, 300.0),
            PlayerPosition::new(250.0, 300.0),
            FOUNTAIN,
        ],
        village_active && !original_route,
        ctx.animation_time,
        Color::new(0.34, 0.78, 0.92, 1.0),
    );
    pipe_path(
        &[
            JUNCTION,
            PlayerPosition::new(590.0, 245.0),
            PlayerPosition::new(590.0, 205.0),
            INTAKE,
        ],
        intake_active && original_route,
        ctx.animation_time,
        Color::new(0.34, 0.78, 0.92, 1.0),
    );
    pipe_path(
        &[
            INTAKE,
            PlayerPosition::new(820.0, 205.0),
            PlayerPosition::new(820.0, 390.0),
            RETURN_PUMP,
        ],
        intake_active,
        ctx.animation_time,
        Color::new(0.34, 0.78, 0.92, 1.0),
    );
    pipe_path(
        &[
            RETURN_PUMP,
            PlayerPosition::new(650.0, 485.0),
            PlayerPosition::new(250.0, 485.0),
            FOUNTAIN,
        ],
        return_active,
        ctx.animation_time,
        Color::new(0.42, 0.94, 0.76, 1.0),
    );

    reservoir(RESERVOIR);
    machine(
        PRESSURE_PUMP,
        "PRESSURE PUMP B",
        ctx.session.world.component("water_pump"),
        ctx.animation_time,
    );
    machine(
        FILTER,
        "FILTRATION TOWER",
        ctx.session.world.component("filtration_tower"),
        ctx.animation_time,
    );
    machine(
        JUNCTION,
        "JUNCTION C",
        ctx.session.world.component("water_junction"),
        ctx.animation_time,
    );
    machine(
        INTAKE,
        "INTAKE CISTERN",
        ctx.session.world.component("waterworks_intake"),
        ctx.animation_time,
    );
    machine(
        RETURN_PUMP,
        "RETURN PUMP D",
        ctx.session.world.component("waterworks_return_pump"),
        ctx.animation_time,
    );
    fountain(ctx, FOUNTAIN, ctx.session.village_water());

    label_box(
        PlayerPosition::new(165.0, 205.0),
        "SOURCE WATER → PRESSURE → FILTERED WATER",
        filter_active,
    );
    label_box(
        PlayerPosition::new(360.0, 285.0),
        if original_route {
            "OVERFLOW TO VILLAGE // DRY"
        } else {
            "ACCIDENTAL OVERFLOW → VILLAGE"
        },
        !original_route,
    );
    label_box(
        PlayerPosition::new(665.0, 275.0),
        if intake_active {
            "RESTORED ROUTE → INTAKE → RETURN PUMP"
        } else {
            "ORIGINAL ROUTE → WATERWORKS"
        },
        intake_active,
    );
    label_box(
        PlayerPosition::new(485.0, 515.0),
        if return_active {
            "PARTIAL RETURN → HOME VILLAGE"
        } else {
            "RETURN LINE // WAITING"
        },
        return_active,
    );
}

fn draw_people(ctx: &UiContext<'_>) {
    person(
        npc_position(SceneId::HomeVillage, NpcId::Mira).unwrap(),
        Color::new(0.92, 0.55, 0.34, 1.0),
        "MIRA",
    );
    person(
        npc_position(SceneId::HomeVillage, NpcId::Toma).unwrap(),
        Color::new(0.72, 0.68, 0.36, 1.0),
        "TOMA",
    );
    person(
        npc_position(SceneId::HomeVillage, NpcId::Sella).unwrap(),
        Color::new(0.60, 0.78, 0.88, 1.0),
        "SELLA",
    );
    let water_text = if ctx.session.village_water() > 0.0 {
        if ctx.session.partial_return_active() {
            "FOUNTAIN // PARTIAL RETURN"
        } else {
            "FOUNTAIN // WEAK OVERFLOW"
        }
    } else {
        "FOUNTAIN // DRY"
    };
    let point = screen_point(PlayerPosition::new(250.0, 390.0));
    draw_ui_text_ex(
        water_text,
        point.x - 74.0,
        point.y,
        TextStyle::new(
            11.0,
            if ctx.session.village_water() > 0.0 {
                Color::new(0.58, 0.91, 0.90, 1.0)
            } else {
                Color::new(0.95, 0.65, 0.38, 1.0)
            },
        )
        .params(),
    );
}

fn draw_target(ctx: &UiContext<'_>) {
    let Some(target) = ctx.session.nearby_target() else {
        return;
    };
    let position = match target {
        WorldTarget::Npc(id) => npc_position(SceneId::HomeVillage, id),
        WorldTarget::Machine(id) => machine_position(SceneId::HomeVillage, id),
    };
    let Some(position) = position else {
        return;
    };
    let p = screen_point(position);
    let pulse = 3.0 + (ctx.animation_time * 4.0).sin().abs() * 4.0;
    draw_circle_lines(
        p.x,
        p.y,
        25.0 + pulse,
        2.0,
        Color::new(1.0, 0.84, 0.38, 0.9),
    );
}

fn active(ctx: &UiContext<'_>, id: &str) -> bool {
    ctx.session
        .world
        .component(id)
        .is_some_and(|component| component.is_active())
}

fn world_rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    let top_left = screen_point(PlayerPosition::new(x, y));
    Rect::new(
        top_left.x,
        top_left.y,
        w * MAP_RECT.w / 900.0,
        h * MAP_RECT.h / 600.0,
    )
}
