//! Draw the small, readable top-down rooms.

use super::{UiContext, MAP_RECT};
use crate::machine::{ComponentStatus, MachineComponent};
use crate::world::{
    exit_position, machine_position, npc_position, NpcId, PlayerPosition, SceneId, WorldTarget,
};
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn draw_world(ctx: &UiContext<'_>) {
    draw_surface(
        Rect::new(24.0, 98.0, 864.0, 606.0),
        &SurfaceStyle::new(Color::new(0.04, 0.075, 0.095, 1.0))
            .with_border(1.0, Color::new(0.22, 0.47, 0.47, 0.9)),
    );
    draw_surface_with_title(
        Rect::new(24.0, 98.0, 864.0, 38.0),
        Some(ctx.session.player.scene.label()),
        &SurfaceStyle::new(Color::new(0.06, 0.13, 0.15, 1.0))
            .with_border(1.0, Color::new(0.22, 0.47, 0.47, 0.9)),
        TextStyle::new(16.0, Color::new(0.73, 0.92, 0.82, 1.0)),
    );
    draw_room_base(ctx.session.player.scene);
    room_markings(ctx.session.player.scene, ctx.animation_time);
    match ctx.session.player.scene {
        SceneId::HomeVillage => home(ctx),
        SceneId::MaintenanceArea => maintenance(ctx),
        SceneId::Waterworks => waterworks(ctx),
    }
    player(ctx.session.player.position);
    if let Some(target) = ctx.session.nearby_target() {
        if let Some(position) = target_position(ctx.session.player.scene, target) {
            let p = screen_point(position);
            let pulse = 3.0 + (ctx.animation_time * 4.0).sin().abs() * 4.0;
            draw_circle_lines(
                p.x,
                p.y,
                25.0 + pulse,
                2.0,
                Color::new(1.0, 0.84, 0.38, 0.9),
            );
            draw_ui_text_ex(
                "●",
                p.x - 5.0,
                p.y - 28.0,
                TextStyle::new(16.0, Color::new(1.0, 0.84, 0.38, 1.0)).params(),
            );
        }
    }
}

fn draw_room_base(scene: SceneId) {
    let base = match scene {
        SceneId::HomeVillage => Color::new(0.12, 0.20, 0.16, 1.0),
        SceneId::MaintenanceArea => Color::new(0.10, 0.14, 0.17, 1.0),
        SceneId::Waterworks => Color::new(0.07, 0.15, 0.20, 1.0),
    };
    draw_rectangle(MAP_RECT.x, MAP_RECT.y, MAP_RECT.w, MAP_RECT.h, base);
    for x in 0..13 {
        let px = MAP_RECT.x + x as f32 * MAP_RECT.w / 12.0;
        draw_line(
            px,
            MAP_RECT.y,
            px,
            MAP_RECT.bottom(),
            1.0,
            Color::new(0.32, 0.51, 0.47, 0.12),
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
            Color::new(0.32, 0.51, 0.47, 0.12),
        );
    }
}

fn room_markings(scene: SceneId, time: f32) {
    let (position, label, color) = match scene {
        SceneId::HomeVillage => (
            PlayerPosition::new(545.0, 535.0),
            "HOME CHANNEL DISTRICT",
            Color::new(0.55, 0.82, 0.66, 0.9),
        ),
        SceneId::MaintenanceArea => (
            PlayerPosition::new(650.0, 70.0),
            "ROUTE CONTROL // SERVICE DECK",
            Color::new(0.94, 0.68, 0.34, 0.9),
        ),
        SceneId::Waterworks => (
            PlayerPosition::new(570.0, 80.0),
            "INTAKE DECK // LOWER RETURN",
            Color::new(0.45, 0.84, 0.92, 0.9),
        ),
    };
    let p = screen_point(position);
    draw_surface(
        Rect::new(p.x - 130.0, p.y - 15.0, 260.0, 28.0),
        &SurfaceStyle::new(Color::new(0.03, 0.07, 0.08, 0.72)).with_border(1.0, color),
    );
    draw_text_centered_in_box(label, p.x - 126.0, p.y - 11.0, 252.0, 20.0, 10.0, color);
    let glow = 4.0 + time.sin().abs() * 2.0;
    let light_position = match scene {
        SceneId::HomeVillage => PlayerPosition::new(745.0, 330.0),
        SceneId::MaintenanceArea => PlayerPosition::new(760.0, 95.0),
        SceneId::Waterworks => PlayerPosition::new(760.0, 95.0),
    };
    let light = screen_point(light_position);
    draw_circle(
        light.x,
        light.y,
        10.0 + glow,
        Color::new(color.r, color.g, color.b, 0.10),
    );
    draw_circle(light.x, light.y, 5.0, color);
}

fn home(ctx: &UiContext<'_>) {
    building(
        PlayerPosition::new(135.0, 120.0),
        170.0,
        105.0,
        "MILL HOUSE",
        Color::new(0.55, 0.36, 0.24, 1.0),
    );
    building(
        PlayerPosition::new(470.0, 115.0),
        180.0,
        105.0,
        "STOREHOUSE",
        Color::new(0.42, 0.31, 0.26, 1.0),
    );
    building(
        PlayerPosition::new(725.0, 120.0),
        110.0,
        108.0,
        "GATE",
        Color::new(0.32, 0.40, 0.34, 1.0),
    );
    line_world(
        PlayerPosition::new(80.0, 358.0),
        PlayerPosition::new(760.0, 358.0),
        18.0,
        Color::new(0.44, 0.31, 0.22, 0.9),
    );
    let water = ctx.session.village_water();
    let color = if water > 0.0 {
        Color::new(0.23, 0.74, 0.91, 1.0)
    } else {
        Color::new(0.18, 0.25, 0.25, 1.0)
    };
    line_world(
        PlayerPosition::new(95.0, 358.0),
        PlayerPosition::new(290.0, 358.0),
        8.0,
        color,
    );
    if water > 0.0 {
        flow_dashes(
            PlayerPosition::new(95.0, 358.0),
            PlayerPosition::new(290.0, 358.0),
            ctx.animation_time,
            Color::new(0.72, 0.94, 0.98, 1.0),
        );
    } else {
        for x in [118.0, 160.0, 210.0, 255.0] {
            line_world(
                PlayerPosition::new(x, 350.0),
                PlayerPosition::new(x + 10.0, 366.0),
                2.0,
                Color::new(0.56, 0.45, 0.32, 0.9),
            );
        }
    }
    fountain(ctx, PlayerPosition::new(300.0, 358.0), water);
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
    exit(PlayerPosition::new(820.0, 250.0), "MAINTENANCE", true);
    exit(
        PlayerPosition::new(820.0, 470.0),
        "WATERWORKS",
        ctx.session.player.story.heard_village_challenge,
    );
    let text = if water > 0.0 {
        "fountain: a thin, steady run"
    } else {
        "fountain: dry / channel drained"
    };
    let color = if water > 0.0 {
        Color::new(0.53, 0.88, 0.92, 1.0)
    } else {
        Color::new(0.95, 0.66, 0.39, 1.0)
    };
    let p = screen_point(PlayerPosition::new(270.0, 425.0));
    draw_ui_text_ex(text, p.x, p.y, TextStyle::new(13.0, color).params());
}

fn maintenance(ctx: &UiContext<'_>) {
    for x in [90.0, 210.0, 330.0, 450.0, 570.0, 690.0, 810.0] {
        line_world(
            PlayerPosition::new(x, 35.0),
            PlayerPosition::new(x, 555.0),
            3.0,
            Color::new(0.22, 0.31, 0.33, 0.8),
        );
    }
    for y in [70.0, 190.0, 310.0, 430.0, 530.0] {
        line_world(
            PlayerPosition::new(35.0, y),
            PlayerPosition::new(865.0, y),
            2.0,
            Color::new(0.19, 0.28, 0.30, 0.8),
        );
    }
    draw_rectangle_lines(
        MAP_RECT.x + 18.0,
        MAP_RECT.y + 20.0,
        160.0,
        100.0,
        3.0,
        Color::new(0.43, 0.55, 0.52, 1.0),
    );
    draw_text_centered_in_box(
        "SERVICE\nBAY",
        MAP_RECT.x + 20.0,
        MAP_RECT.y + 48.0,
        156.0,
        34.0,
        14.0,
        Color::new(0.60, 0.72, 0.69, 1.0),
    );
    let original = ctx.session.world.water_route_target() == "waterworks";
    let upper = PlayerPosition::new(810.0, 190.0);
    let lower = PlayerPosition::new(810.0, 405.0);
    line_world(
        PlayerPosition::new(55.0, 280.0),
        PlayerPosition::new(480.0, 280.0),
        18.0,
        Color::new(0.27, 0.39, 0.42, 1.0),
    );
    line_world(
        PlayerPosition::new(480.0, 280.0),
        upper,
        18.0,
        Color::new(0.22, 0.34, 0.37, 1.0),
    );
    line_world(
        PlayerPosition::new(480.0, 280.0),
        lower,
        18.0,
        Color::new(0.22, 0.34, 0.37, 1.0),
    );
    let end = if original { upper } else { lower };
    line_world(
        PlayerPosition::new(480.0, 280.0),
        end,
        8.0,
        Color::new(0.25, 0.76, 0.92, 1.0),
    );
    flow_dashes(
        PlayerPosition::new(480.0, 280.0),
        end,
        ctx.animation_time,
        Color::new(0.73, 0.95, 0.98, 1.0),
    );
    machine(
        PlayerPosition::new(480.0, 280.0),
        "JUNCTION C",
        ctx.session.world.component("water_junction"),
        ctx.animation_time,
    );
    pipe_label(
        PlayerPosition::new(660.0, 170.0),
        "ORIGINAL ROUTE → WATERWORKS",
        original,
    );
    pipe_label(
        PlayerPosition::new(660.0, 445.0),
        "ACCIDENTAL OVERFLOW → VILLAGE",
        !original,
    );
    exit(
        PlayerPosition::new(45.0, 280.0),
        "HOME VILLAGE",
        ctx.session.player.story.first_machine_activated,
    );
    draw_ui_text_ex(
        "Approach the control housing to read its route and dependency.",
        MAP_RECT.x + 18.0,
        MAP_RECT.y + 32.0,
        TextStyle::new(13.0, Color::new(0.59, 0.75, 0.72, 1.0)).params(),
    );
}

fn waterworks(ctx: &UiContext<'_>) {
    reservoir(PlayerPosition::new(110.0, 250.0));
    let incoming = ctx.session.waterworks_water() > 0.0;
    let color = if incoming {
        Color::new(0.22, 0.76, 0.93, 1.0)
    } else {
        Color::new(0.22, 0.32, 0.36, 1.0)
    };
    line_world(
        PlayerPosition::new(55.0, 250.0),
        PlayerPosition::new(350.0, 250.0),
        20.0,
        Color::new(0.18, 0.29, 0.34, 1.0),
    );
    line_world(
        PlayerPosition::new(55.0, 250.0),
        PlayerPosition::new(350.0, 250.0),
        9.0,
        color,
    );
    if incoming {
        flow_dashes(
            PlayerPosition::new(55.0, 250.0),
            PlayerPosition::new(350.0, 250.0),
            ctx.animation_time,
            Color::new(0.72, 0.96, 1.0, 1.0),
        );
    }
    machine(
        PlayerPosition::new(350.0, 220.0),
        "INTAKE CISTERN",
        ctx.session.world.component("foundry_cistern"),
        ctx.animation_time,
    );
    person(
        npc_position(SceneId::Waterworks, NpcId::Sella).unwrap(),
        Color::new(0.60, 0.78, 0.88, 1.0),
        "SELLA",
    );
    machine(
        PlayerPosition::new(610.0, 400.0),
        "RETURN PUMP D",
        ctx.session.world.component("waterworks_return_pump"),
        ctx.animation_time,
    );
    let active = ctx.session.partial_return_active();
    line_world(
        PlayerPosition::new(610.0, 430.0),
        PlayerPosition::new(610.0, 505.0),
        16.0,
        Color::new(0.18, 0.29, 0.34, 1.0),
    );
    line_world(
        PlayerPosition::new(610.0, 430.0),
        PlayerPosition::new(610.0, 505.0),
        7.0,
        if active {
            color
        } else {
            Color::new(0.22, 0.32, 0.36, 1.0)
        },
    );
    line_world(
        PlayerPosition::new(610.0, 505.0),
        PlayerPosition::new(60.0, 505.0),
        12.0,
        Color::new(0.18, 0.29, 0.34, 1.0),
    );
    if active {
        line_world(
            PlayerPosition::new(610.0, 505.0),
            PlayerPosition::new(60.0, 505.0),
            6.0,
            Color::new(0.26, 0.72, 0.86, 1.0),
        );
        flow_dashes(
            PlayerPosition::new(610.0, 505.0),
            PlayerPosition::new(60.0, 505.0),
            ctx.animation_time,
            Color::new(0.72, 0.96, 1.0, 1.0),
        );
    }
    pipe_label(
        PlayerPosition::new(110.0, 305.0),
        if incoming {
            "INCOMING WATER — ROUTE FOUND"
        } else {
            "INCOMING WATER — DRY"
        },
        incoming,
    );
    pipe_label(
        PlayerPosition::new(340.0, 540.0),
        if active {
            "PARTIAL RETURN → HOME VILLAGE"
        } else {
            "RETURN LINE — NO PRESSURE"
        },
        active,
    );
    exit(PlayerPosition::new(45.0, 470.0), "HOME VILLAGE", active);
    draw_ui_text_ex(
        "Follow the bright flow. The old system carries its own explanation.",
        MAP_RECT.x + 18.0,
        MAP_RECT.y + 32.0,
        TextStyle::new(13.0, Color::new(0.59, 0.78, 0.86, 1.0)).params(),
    );
}

fn building(position: PlayerPosition, width: f32, height: f32, label: &str, roof: Color) {
    let c = screen_point(position);
    let sx = MAP_RECT.w / 900.0;
    let sy = MAP_RECT.h / 600.0;
    let r = Rect::new(c.x, c.y, width * sx, height * sy);
    draw_rectangle(
        r.x + 6.0,
        r.y + 8.0,
        r.w,
        r.h,
        Color::new(0.02, 0.04, 0.05, 0.45),
    );
    draw_rectangle(
        r.x,
        r.y + 18.0,
        r.w,
        r.h - 18.0,
        Color::new(0.50, 0.38, 0.29, 1.0),
    );
    draw_triangle(
        vec2(r.x - 8.0, r.y + 20.0),
        vec2(r.center().x, r.y - 15.0),
        vec2(r.right() + 8.0, r.y + 20.0),
        roof,
    );
    draw_rectangle(
        r.center().x - 12.0,
        r.bottom() - 45.0,
        24.0,
        45.0,
        Color::new(0.19, 0.16, 0.15, 1.0),
    );
    draw_ui_text_ex(
        label,
        r.x + 8.0,
        r.y + 52.0,
        TextStyle::new(10.0, Color::new(0.98, 0.84, 0.57, 1.0)).params(),
    );
}

fn fountain(ctx: &UiContext<'_>, position: PlayerPosition, water: f32) {
    let c = screen_point(position);
    draw_circle(c.x, c.y, 48.0, Color::new(0.33, 0.41, 0.38, 1.0));
    draw_circle(
        c.x,
        c.y,
        36.0,
        if water > 0.0 {
            Color::new(0.12, 0.49, 0.62, 1.0)
        } else {
            Color::new(0.15, 0.20, 0.20, 1.0)
        },
    );
    draw_circle_lines(c.x, c.y, 48.0, 3.0, Color::new(0.75, 0.67, 0.45, 1.0));
    if water > 0.0 {
        let splash = 12.0 + (ctx.animation_time * 5.0).sin().abs() * 8.0;
        draw_line(
            c.x,
            c.y - 4.0,
            c.x,
            c.y - splash,
            4.0,
            Color::new(0.63, 0.90, 0.95, 1.0),
        );
    } else {
        draw_line(
            c.x - 12.0,
            c.y - 8.0,
            c.x + 13.0,
            c.y + 9.0,
            3.0,
            Color::new(0.69, 0.56, 0.38, 1.0),
        );
    }
}

fn person(position: PlayerPosition, color: Color, label: &str) {
    let c = screen_point(position);
    draw_circle(
        c.x + 3.0,
        c.y + 15.0,
        17.0,
        Color::new(0.02, 0.04, 0.05, 0.45),
    );
    draw_circle(c.x, c.y - 8.0, 13.0, Color::new(0.88, 0.68, 0.49, 1.0));
    draw_circle(c.x, c.y - 15.0, 11.0, Color::new(0.24, 0.18, 0.16, 1.0));
    draw_circle(c.x - 4.0, c.y - 8.0, 2.0, Color::new(0.05, 0.08, 0.08, 1.0));
    draw_circle(c.x + 4.0, c.y - 8.0, 2.0, Color::new(0.05, 0.08, 0.08, 1.0));
    draw_rectangle(c.x - 17.0, c.y + 2.0, 34.0, 35.0, color);
    draw_triangle(
        vec2(c.x - 22.0, c.y + 5.0),
        vec2(c.x, c.y - 1.0),
        vec2(c.x + 22.0, c.y + 5.0),
        color,
    );
    draw_line(
        c.x - 12.0,
        c.y + 37.0,
        c.x - 14.0,
        c.y + 49.0,
        5.0,
        Color::new(0.10, 0.13, 0.14, 1.0),
    );
    draw_line(
        c.x + 12.0,
        c.y + 37.0,
        c.x + 14.0,
        c.y + 49.0,
        5.0,
        Color::new(0.10, 0.13, 0.14, 1.0),
    );
    draw_line(c.x - 20.0, c.y + 13.0, c.x - 28.0, c.y + 24.0, 4.0, color);
    draw_line(c.x + 20.0, c.y + 13.0, c.x + 28.0, c.y + 24.0, 4.0, color);
    draw_ui_text_ex(
        label,
        c.x - 32.0,
        c.y + 54.0,
        TextStyle::new(11.0, Color::new(0.88, 0.94, 0.82, 1.0)).params(),
    );
}
fn player(position: PlayerPosition) {
    let c = screen_point(position);
    draw_circle(
        c.x + 3.0,
        c.y + 18.0,
        19.0,
        Color::new(0.01, 0.03, 0.04, 0.55),
    );
    draw_circle(c.x, c.y - 11.0, 14.0, Color::new(0.92, 0.70, 0.48, 1.0));
    draw_circle(c.x, c.y - 18.0, 12.0, Color::new(0.18, 0.16, 0.18, 1.0));
    draw_circle(
        c.x - 5.0,
        c.y - 11.0,
        2.0,
        Color::new(0.05, 0.08, 0.08, 1.0),
    );
    draw_circle(
        c.x + 5.0,
        c.y - 11.0,
        2.0,
        Color::new(0.05, 0.08, 0.08, 1.0),
    );
    draw_rectangle(
        c.x - 18.0,
        c.y + 1.0,
        36.0,
        38.0,
        Color::new(0.86, 0.48, 0.32, 1.0),
    );
    draw_triangle(
        vec2(c.x - 24.0, c.y + 4.0),
        vec2(c.x, c.y - 4.0),
        vec2(c.x + 24.0, c.y + 4.0),
        Color::new(0.26, 0.55, 0.55, 1.0),
    );
    draw_line(
        c.x - 12.0,
        c.y + 39.0,
        c.x - 15.0,
        c.y + 52.0,
        6.0,
        Color::new(0.10, 0.13, 0.15, 1.0),
    );
    draw_line(
        c.x + 12.0,
        c.y + 39.0,
        c.x + 15.0,
        c.y + 52.0,
        6.0,
        Color::new(0.10, 0.13, 0.15, 1.0),
    );
    draw_circle(
        c.x + 11.0,
        c.y + 15.0,
        4.0,
        Color::new(0.97, 0.84, 0.39, 1.0),
    );
}
fn exit(position: PlayerPosition, label: &str, open: bool) {
    let c = screen_point(position);
    let color = if open {
        Color::new(0.43, 0.85, 0.73, 1.0)
    } else {
        Color::new(0.43, 0.46, 0.42, 1.0)
    };
    draw_rectangle(
        c.x - 30.0,
        c.y - 38.0,
        60.0,
        76.0,
        Color::new(0.06, 0.10, 0.11, 0.9),
    );
    draw_rectangle_lines(c.x - 30.0, c.y - 38.0, 60.0, 76.0, 2.0, color);
    draw_text_centered_in_box(
        if open { "OPEN" } else { "LOCKED" },
        c.x - 45.0,
        c.y - 12.0,
        90.0,
        22.0,
        11.0,
        color,
    );
    draw_text_centered_in_box(
        label,
        c.x - 70.0,
        c.y + 46.0,
        140.0,
        18.0,
        10.0,
        Color::new(0.74, 0.82, 0.71, 1.0),
    );
}
fn machine(position: PlayerPosition, label: &str, component: Option<&MachineComponent>, time: f32) {
    let c = screen_point(position);
    let color =
        status_color(component.map_or(ComponentStatus::Disabled, |component| component.status));
    draw_rectangle(
        c.x - 52.0,
        c.y - 44.0,
        104.0,
        88.0,
        Color::new(0.04, 0.08, 0.09, 0.95),
    );
    draw_rectangle_lines(c.x - 52.0, c.y - 44.0, 104.0, 88.0, 3.0, color);
    draw_rectangle(
        c.x - 34.0,
        c.y - 22.0,
        68.0,
        42.0,
        Color::new(color.r * 0.36, color.g * 0.42, color.b * 0.42, 1.0),
    );
    draw_circle(c.x, c.y - 2.0, 11.0, color);
    draw_circle(c.x, c.y - 2.0, 5.0, Color::new(0.91, 0.97, 0.83, 1.0));
    let rotor_center = vec2(c.x, c.y - 2.0);
    let rotor_angle = time * 2.4;
    for arm in 0..3 {
        let angle = rotor_angle + arm as f32 * std::f32::consts::TAU / 3.0;
        let end = rotor_center + vec2(angle.cos(), angle.sin()) * 15.0;
        draw_line(
            rotor_center.x,
            rotor_center.y,
            end.x,
            end.y,
            2.0,
            Color::new(0.78, 0.93, 0.82, 0.9),
        );
    }
    draw_text_centered_in_box(
        label,
        c.x - 78.0,
        c.y + 50.0,
        156.0,
        18.0,
        11.0,
        Color::new(0.86, 0.93, 0.82, 1.0),
    );
}
fn reservoir(position: PlayerPosition) {
    let c = screen_point(position);
    draw_circle(c.x, c.y, 58.0, Color::new(0.16, 0.27, 0.31, 1.0));
    draw_circle(c.x, c.y, 44.0, Color::new(0.11, 0.38, 0.49, 1.0));
    draw_arc(
        c.x,
        c.y,
        48,
        48.0,
        0.0,
        360.0,
        4.0,
        Color::new(0.43, 0.74, 0.77, 1.0),
    );
    draw_text_centered_in_box(
        "UPPER\nRESERVOIR",
        c.x - 55.0,
        c.y - 13.0,
        110.0,
        30.0,
        11.0,
        Color::new(0.79, 0.92, 0.86, 1.0),
    );
}
fn pipe_label(position: PlayerPosition, label: &str, active: bool) {
    let p = screen_point(position);
    let color = if active {
        Color::new(0.27, 0.72, 0.78, 0.9)
    } else {
        Color::new(0.32, 0.39, 0.38, 0.8)
    };
    draw_surface(
        Rect::new(p.x - 100.0, p.y - 16.0, 200.0, 30.0),
        &SurfaceStyle::new(Color::new(0.04, 0.09, 0.11, 0.9)).with_border(1.0, color),
    );
    draw_text_centered_in_box(
        label,
        p.x - 96.0,
        p.y - 12.0,
        192.0,
        22.0,
        10.0,
        if active {
            Color::new(0.66, 0.91, 0.92, 1.0)
        } else {
            Color::new(0.58, 0.64, 0.59, 1.0)
        },
    );
}
fn flow_dashes(from: PlayerPosition, to: PlayerPosition, time: f32, color: Color) {
    let a = screen_point(from);
    let b = screen_point(to);
    let direction = (b - a).normalize_or_zero();
    let length = a.distance(b);
    for index in 0..8 {
        let distance = ((index as f32 * 62.0 + time * 90.0) % length.max(1.0)) - 20.0;
        let p = a + direction * distance;
        draw_circle(p.x, p.y, 3.5, color);
    }
}
fn line_world(from: PlayerPosition, to: PlayerPosition, width: f32, color: Color) {
    let a = screen_point(from);
    let b = screen_point(to);
    draw_line(a.x, a.y, b.x, b.y, width * MAP_RECT.w / 900.0, color);
}
fn screen_point(position: PlayerPosition) -> Vec2 {
    vec2(
        MAP_RECT.x + position.x * MAP_RECT.w / 900.0,
        MAP_RECT.y + position.y * MAP_RECT.h / 600.0,
    )
}
fn target_position(scene: SceneId, target: WorldTarget) -> Option<PlayerPosition> {
    match target {
        WorldTarget::Npc(id) => npc_position(scene, id),
        WorldTarget::Machine(id) => machine_position(scene, id),
        WorldTarget::Exit(id) => exit_position(scene, id),
    }
}
fn status_color(status: ComponentStatus) -> Color {
    match status {
        ComponentStatus::Active => Color::new(0.35, 0.91, 0.65, 1.0),
        ComponentStatus::Disabled => Color::new(0.38, 0.48, 0.50, 1.0),
        ComponentStatus::NeedsRepair => Color::new(0.98, 0.68, 0.30, 1.0),
        ComponentStatus::Faulted => Color::new(0.96, 0.36, 0.40, 1.0),
        ComponentStatus::WaitingForInput => Color::new(0.34, 0.70, 0.92, 1.0),
    }
}
