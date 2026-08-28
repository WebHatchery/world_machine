//! Reusable drawing primitives for the connected district cutaway.

use super::{UiContext, MAP_RECT};
use crate::machine::{ComponentStatus, MachineComponent};
use crate::world::PlayerPosition;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;

pub(super) fn building(
    position: PlayerPosition,
    width: f32,
    height: f32,
    label: &str,
    roof: Color,
) {
    let c = screen_point(position);
    let sx = MAP_RECT.w / 900.0;
    let sy = MAP_RECT.h / 600.0;
    let r = Rect::new(c.x, c.y, width * sx, height * sy);
    draw_rectangle(
        r.x + 5.0,
        r.y + 7.0,
        r.w,
        r.h,
        Color::new(0.02, 0.04, 0.05, 0.45),
    );
    draw_rectangle(
        r.x,
        r.y + 15.0,
        r.w,
        r.h - 15.0,
        Color::new(0.46, 0.34, 0.27, 1.0),
    );
    draw_triangle(
        vec2(r.x - 6.0, r.y + 17.0),
        vec2(r.center().x, r.y - 11.0),
        vec2(r.right() + 6.0, r.y + 17.0),
        roof,
    );
    draw_ui_text_ex(
        label,
        r.x + 7.0,
        r.y + 42.0,
        TextStyle::new(9.0, Color::new(0.98, 0.84, 0.57, 1.0)).params(),
    );
}

pub(super) fn reservoir(position: PlayerPosition) {
    let c = screen_point(position);
    draw_circle(c.x, c.y, 50.0, Color::new(0.16, 0.27, 0.31, 1.0));
    draw_circle(c.x, c.y, 38.0, Color::new(0.11, 0.42, 0.54, 1.0));
    draw_circle_lines(c.x, c.y, 50.0, 4.0, Color::new(0.43, 0.74, 0.77, 1.0));
    draw_text_centered_in_box(
        "UPPER\nRESERVOIR",
        c.x - 52.0,
        c.y - 14.0,
        104.0,
        32.0,
        10.0,
        Color::new(0.79, 0.92, 0.86, 1.0),
    );
}

pub(super) fn machine(
    position: PlayerPosition,
    label: &str,
    component: Option<&MachineComponent>,
    time: f32,
) {
    let c = screen_point(position);
    let color =
        status_color(component.map_or(ComponentStatus::Disabled, |component| component.status));
    draw_rectangle(
        c.x - 43.0,
        c.y - 36.0,
        86.0,
        72.0,
        Color::new(0.04, 0.08, 0.09, 0.96),
    );
    draw_rectangle_lines(c.x - 43.0, c.y - 36.0, 86.0, 72.0, 3.0, color);
    draw_circle(c.x, c.y, 12.0, color);
    draw_circle(c.x, c.y, 5.0, Color::new(0.91, 0.97, 0.83, 1.0));
    let angle = time * 2.4;
    for arm in 0..3 {
        let a = angle + arm as f32 * std::f32::consts::TAU / 3.0;
        draw_line(
            c.x,
            c.y,
            c.x + a.cos() * 16.0,
            c.y + a.sin() * 16.0,
            2.0,
            Color::new(0.78, 0.93, 0.82, 0.9),
        );
    }
    draw_text_centered_in_box(
        label,
        c.x - 70.0,
        c.y + 41.0,
        140.0,
        17.0,
        9.0,
        Color::new(0.86, 0.93, 0.82, 1.0),
    );
}

pub(super) fn fountain(ctx: &UiContext<'_>, position: PlayerPosition, water: f32) {
    let c = screen_point(position);
    draw_circle(c.x, c.y, 39.0, Color::new(0.33, 0.41, 0.38, 1.0));
    draw_circle(
        c.x,
        c.y,
        29.0,
        if water > 0.0 {
            Color::new(0.12, 0.49, 0.62, 1.0)
        } else {
            Color::new(0.15, 0.20, 0.20, 1.0)
        },
    );
    draw_circle_lines(c.x, c.y, 39.0, 3.0, Color::new(0.75, 0.67, 0.45, 1.0));
    if water > 0.0 {
        let splash = 10.0 + (ctx.animation_time * 5.0).sin().abs() * 7.0;
        draw_line(
            c.x,
            c.y - 3.0,
            c.x,
            c.y - splash,
            4.0,
            Color::new(0.63, 0.90, 0.95, 1.0),
        );
    }
}

pub(super) fn person(position: PlayerPosition, color: Color, label: &str) {
    let c = screen_point(position);
    draw_circle(
        c.x + 3.0,
        c.y + 14.0,
        16.0,
        Color::new(0.02, 0.04, 0.05, 0.45),
    );
    draw_circle(c.x, c.y - 8.0, 12.0, Color::new(0.88, 0.68, 0.49, 1.0));
    draw_circle(c.x, c.y - 15.0, 10.0, Color::new(0.24, 0.18, 0.16, 1.0));
    draw_rectangle(c.x - 15.0, c.y + 2.0, 30.0, 32.0, color);
    draw_line(
        c.x - 9.0,
        c.y + 34.0,
        c.x - 11.0,
        c.y + 45.0,
        5.0,
        Color::new(0.10, 0.13, 0.14, 1.0),
    );
    draw_line(
        c.x + 9.0,
        c.y + 34.0,
        c.x + 11.0,
        c.y + 45.0,
        5.0,
        Color::new(0.10, 0.13, 0.14, 1.0),
    );
    draw_ui_text_ex(
        label,
        c.x - 30.0,
        c.y + 51.0,
        TextStyle::new(10.0, Color::new(0.88, 0.94, 0.82, 1.0)).params(),
    );
}

pub(super) fn player(position: PlayerPosition) {
    let c = screen_point(position);
    draw_circle(
        c.x + 3.0,
        c.y + 17.0,
        18.0,
        Color::new(0.01, 0.03, 0.04, 0.55),
    );
    draw_circle(c.x, c.y - 10.0, 13.0, Color::new(0.92, 0.70, 0.48, 1.0));
    draw_circle(c.x, c.y - 17.0, 11.0, Color::new(0.18, 0.16, 0.18, 1.0));
    draw_rectangle(
        c.x - 17.0,
        c.y + 1.0,
        34.0,
        36.0,
        Color::new(0.86, 0.48, 0.32, 1.0),
    );
    draw_triangle(
        vec2(c.x - 22.0, c.y + 4.0),
        vec2(c.x, c.y - 4.0),
        vec2(c.x + 22.0, c.y + 4.0),
        Color::new(0.26, 0.55, 0.55, 1.0),
    );
    draw_line(
        c.x - 10.0,
        c.y + 36.0,
        c.x - 13.0,
        c.y + 48.0,
        5.0,
        Color::new(0.10, 0.13, 0.15, 1.0),
    );
    draw_line(
        c.x + 10.0,
        c.y + 36.0,
        c.x + 13.0,
        c.y + 48.0,
        5.0,
        Color::new(0.10, 0.13, 0.15, 1.0),
    );
    draw_circle(
        c.x + 10.0,
        c.y + 14.0,
        4.0,
        Color::new(0.97, 0.84, 0.39, 1.0),
    );
}

pub(super) fn pipe_path(points: &[PlayerPosition], active: bool, time: f32, flow_color: Color) {
    for pair in points.windows(2) {
        line_world(pair[0], pair[1], 15.0, Color::new(0.16, 0.28, 0.31, 1.0));
        line_world(
            pair[0],
            pair[1],
            6.0,
            if active {
                Color::new(
                    flow_color.r * 0.72,
                    flow_color.g * 0.72,
                    flow_color.b * 0.72,
                    1.0,
                )
            } else {
                Color::new(0.22, 0.34, 0.36, 1.0)
            },
        );
        if active {
            flow_dashes(pair[0], pair[1], time, flow_color);
        }
    }
}

pub(super) fn label_box(position: PlayerPosition, label: &str, active: bool) {
    let p = screen_point(position);
    let color = if active {
        Color::new(0.31, 0.74, 0.76, 0.9)
    } else {
        Color::new(0.32, 0.39, 0.38, 0.8)
    };
    draw_surface(
        Rect::new(p.x - 92.0, p.y - 13.0, 184.0, 25.0),
        &SurfaceStyle::new(Color::new(0.04, 0.09, 0.11, 0.90)).with_border(1.0, color),
    );
    draw_text_centered_in_box(
        label,
        p.x - 89.0,
        p.y - 10.0,
        178.0,
        19.0,
        8.0,
        if active {
            Color::new(0.68, 0.92, 0.91, 1.0)
        } else {
            Color::new(0.58, 0.64, 0.59, 1.0)
        },
    );
}

pub(super) fn screen_point(position: PlayerPosition) -> Vec2 {
    vec2(
        MAP_RECT.x + position.x * MAP_RECT.w / 900.0,
        MAP_RECT.y + position.y * MAP_RECT.h / 600.0,
    )
}

fn line_world(from: PlayerPosition, to: PlayerPosition, width: f32, color: Color) {
    let a = screen_point(from);
    let b = screen_point(to);
    draw_line(a.x, a.y, b.x, b.y, width * MAP_RECT.w / 900.0, color);
}

fn flow_dashes(from: PlayerPosition, to: PlayerPosition, time: f32, color: Color) {
    let a = screen_point(from);
    let b = screen_point(to);
    let direction = (b - a).normalize_or_zero();
    let length = a.distance(b);
    for index in 0..5 {
        let distance = (index as f32 * 52.0 + time * 82.0) % length.max(1.0);
        let p = a + direction * distance;
        draw_circle(p.x, p.y, 3.2, color);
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
