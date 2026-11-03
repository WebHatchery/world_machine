//! HUD, dialogue, machine inspection, and touch controls for the RPG slice.

mod settings;
mod world_objects;
mod world_render;

use crate::machine::{ComponentStatus, MachineComponent, RepairState, ResourceKind};
use crate::state::GameSession;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;
use macroquad_toolkit::ui::{RectExt, VirtualUi};

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;
pub(super) const MAP_RECT: Rect = Rect::new(42.0, 142.0, 828.0, 516.0);
const HUD_RECT: Rect = Rect::new(904.0, 98.0, 352.0, 606.0);
const PAD_ORIGIN: Vec2 = Vec2::new(64.0, 576.0);
const PAD_SIZE: f32 = 44.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    NewGame,
    Save,
    Load,
    DeleteSave,
    OpenSettings,
    CloseSettings,
    ToggleFullscreen,
    KeepDisplay,
    RevertDisplay,
    Interact,
    ContinueDialogue,
    CloseInspection,
    Repair(String),
    Activate(String),
}

pub struct UiContext<'a> {
    pub(super) session: &'a GameSession,
    pub(super) save_exists: bool,
    pub(super) save_slots: &'a [String],
    pub(super) loaded_assets: usize,
    pub(super) animation_time: f32,
    pub(super) settings_open: bool,
    pub(super) fullscreen: bool,
    pub(super) fullscreen_preference: bool,
    pub(super) display_preview_remaining: Option<f32>,
    pub(super) ui: &'a VirtualUi,
}

pub fn movement_input(mouse: Vec2, pointer_down: bool) -> Vec2 {
    if !pointer_down {
        return Vec2::ZERO;
    }
    let areas = [
        (
            Rect::new(PAD_ORIGIN.x + PAD_SIZE, PAD_ORIGIN.y, PAD_SIZE, PAD_SIZE),
            vec2(0.0, -1.0),
        ),
        (
            Rect::new(
                PAD_ORIGIN.x + PAD_SIZE,
                PAD_ORIGIN.y + PAD_SIZE * 2.0,
                PAD_SIZE,
                PAD_SIZE,
            ),
            vec2(0.0, 1.0),
        ),
        (
            Rect::new(PAD_ORIGIN.x, PAD_ORIGIN.y + PAD_SIZE, PAD_SIZE, PAD_SIZE),
            vec2(-1.0, 0.0),
        ),
        (
            Rect::new(
                PAD_ORIGIN.x + PAD_SIZE * 2.0,
                PAD_ORIGIN.y + PAD_SIZE,
                PAD_SIZE,
                PAD_SIZE,
            ),
            vec2(1.0, 0.0),
        ),
    ];
    areas
        .into_iter()
        .find_map(|(rect, direction)| rect.contains_point(mouse).then_some(direction))
        .unwrap_or(Vec2::ZERO)
}

pub fn draw_game_ui(ctx: UiContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = ctx.ui.mouse_position();
    let dialogue_open = ctx.session.dialogue.is_some();
    draw_header(ctx.session);
    if settings::draw_open_button(background_pointer(
        mouse,
        dialogue_open || ctx.settings_open,
    )) {
        actions.push(UiAction::OpenSettings);
    }
    world_render::draw_world(&ctx);
    let blocked_mouse = background_pointer(mouse, dialogue_open || ctx.settings_open);
    draw_hud(&ctx, blocked_mouse, &mut actions);
    draw_movement_pad(blocked_mouse);
    if dialogue_open {
        draw_dialogue(
            &ctx,
            background_pointer(mouse, ctx.settings_open),
            &mut actions,
        );
    }
    if ctx.settings_open {
        actions.extend(settings::draw_overlay(&ctx, mouse));
    }
    actions
}

fn background_pointer(mouse: Vec2, modal_open: bool) -> Vec2 {
    if modal_open {
        vec2(-10_000.0, -10_000.0)
    } else {
        mouse
    }
}

fn draw_header(session: &GameSession) {
    let rect = Rect::new(24.0, 16.0, LOGICAL_WIDTH - 48.0, 66.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.045, 0.07, 0.11, 0.98))
            .with_border(1.0, Color::new(0.42, 0.72, 0.67, 0.9))
            .with_top_highlight(3.0, Color::new(0.92, 0.69, 0.34, 0.9)),
    );
    draw_ui_text_ex(
        "THE WORLD MACHINE",
        rect.x + 20.0,
        rect.y + 30.0,
        TextStyle::new(27.0, Color::new(0.92, 0.96, 0.84, 1.0)).params(),
    );
    draw_ui_text_ex(
        "Understand the machine. Repair it. Change the world.",
        rect.x + 21.0,
        rect.y + 51.0,
        TextStyle::new(13.0, Color::new(0.57, 0.75, 0.73, 1.0)).params(),
    );
    draw_badge(
        Rect::new(rect.right() - 360.0, rect.y + 18.0, 132.0, 30.0),
        session.player.scene.label(),
        Color::new(0.10, 0.26, 0.28, 1.0),
        Color::new(0.78, 0.96, 0.84, 1.0),
    );
    draw_badge(
        Rect::new(rect.right() - 218.0, rect.y + 18.0, 86.0, 30.0),
        &format!("DAY {}", session.player.day),
        Color::new(0.27, 0.18, 0.12, 1.0),
        Color::new(0.98, 0.80, 0.47, 1.0),
    );
    draw_badge(
        Rect::new(rect.right() - 118.0, rect.y + 18.0, 100.0, 30.0),
        if session.partial_return_active() {
            "FLOW LIVE"
        } else {
            "FLOW TRACE"
        },
        Color::new(0.12, 0.21, 0.24, 1.0),
        Color::new(0.44, 0.84, 0.92, 1.0),
    );
}

fn draw_hud(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_surface(
        HUD_RECT,
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.10, 0.98))
            .with_border(1.0, Color::new(0.25, 0.51, 0.51, 0.9)),
    );
    draw_ui_text_ex(
        "FIELD NOTES",
        HUD_RECT.x + 18.0,
        HUD_RECT.y + 30.0,
        TextStyle::new(18.0, Color::new(0.80, 0.94, 0.83, 1.0)).params(),
    );
    draw_ui_text_ex(
        ctx.session.player.phase.label(),
        HUD_RECT.x + 18.0,
        HUD_RECT.y + 51.0,
        TextStyle::new(12.0, Color::new(0.94, 0.68, 0.34, 1.0)).params(),
    );
    let objective = Rect::new(
        HUD_RECT.x + 14.0,
        HUD_RECT.y + 72.0,
        HUD_RECT.w - 28.0,
        112.0,
    );
    draw_surface(
        objective,
        &SurfaceStyle::new(Color::new(0.08, 0.15, 0.16, 1.0))
            .with_border(1.0, Color::new(0.35, 0.64, 0.57, 0.9))
            .with_left_accent(5.0, Color::new(0.92, 0.66, 0.31, 1.0)),
    );
    draw_ui_text_ex(
        "CURRENT OBJECTIVE",
        objective.x + 14.0,
        objective.y + 23.0,
        TextStyle::new(12.0, Color::new(0.94, 0.69, 0.34, 1.0)).params(),
    );
    draw_text_block(
        ctx.session.objective(),
        objective.x + 14.0,
        objective.y + 33.0,
        objective.w - 28.0,
        68.0,
        14.0,
        3.0,
        Color::new(0.80, 0.91, 0.84, 1.0),
    );
    progress(
        ctx.session,
        Rect::new(
            HUD_RECT.x + 14.0,
            HUD_RECT.y + 200.0,
            HUD_RECT.w - 28.0,
            58.0,
        ),
    );
    if let Some(id) = ctx.session.inspected_component.as_deref() {
        inspection(ctx, id, mouse, actions);
    } else {
        explore_hint(ctx, mouse, actions);
    }
    save_bar(ctx, mouse, actions);
}

fn progress(session: &GameSession, rect: Rect) {
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.06, 0.12, 0.14, 1.0))
            .with_border(1.0, Color::new(0.16, 0.34, 0.36, 1.0)),
    );
    let steps = [
        (session.player.story.heard_village_concern, "TALK"),
        (session.player.story.first_machine_activated, "ROUTE"),
        (session.player.story.witnessed_village_consequence, "RETURN"),
        (session.player.story.waterworks_arrived, "FOLLOW"),
        (session.player.story.return_pump_activated, "SUPPLY"),
    ];
    for (i, (complete, label)) in steps.iter().enumerate() {
        let c = vec2(rect.x + 32.0 + i as f32 * 60.0, rect.y + 25.0);
        draw_circle(
            c.x,
            c.y,
            10.0,
            if *complete {
                Color::new(0.34, 0.86, 0.63, 1.0)
            } else {
                Color::new(0.18, 0.28, 0.29, 1.0)
            },
        );
        draw_text_centered_in_box(
            label,
            c.x - 25.0,
            c.y + 13.0,
            50.0,
            16.0,
            9.0,
            Color::new(0.55, 0.76, 0.72, 1.0),
        );
        if i < steps.len() - 1 {
            draw_line(
                c.x + 12.0,
                c.y,
                c.x + 48.0,
                c.y,
                2.0,
                Color::new(0.24, 0.43, 0.42, 1.0),
            );
        }
    }
}

fn explore_hint(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let rect = Rect::new(
        HUD_RECT.x + 14.0,
        HUD_RECT.y + 278.0,
        HUD_RECT.w - 28.0,
        190.0,
    );
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.06, 0.11, 0.14, 1.0))
            .with_border(1.0, Color::new(0.18, 0.36, 0.39, 1.0)),
    );
    draw_ui_text_ex(
        "TRACE THE DISTRICT",
        rect.x + 14.0,
        rect.y + 23.0,
        TextStyle::new(12.0, Color::new(0.48, 0.80, 0.82, 1.0)).params(),
    );
    let (hint, enabled) = if ctx.session.dialogue.is_some() {
        (
            "Conversation open. Tap CONTINUE or CLOSE in the dialogue panel.",
            false,
        )
    } else {
        ctx.session.nearby_target().map_or(
            (
                "Move with the visible pad; follow the pipes and approach a person or machine.",
                false,
            ),
            |target| (target.prompt(), true),
        )
    };
    draw_text_block(
        hint,
        rect.x + 14.0,
        rect.y + 33.0,
        rect.w - 28.0,
        64.0,
        14.0,
        3.0,
        Color::new(0.80, 0.90, 0.84, 1.0),
    );
    if button(
        Rect::new(rect.x + 14.0, rect.bottom() - 54.0, rect.w - 28.0, 38.0),
        "INTERACT",
        enabled,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::Interact);
    }
}

fn inspection(ctx: &UiContext<'_>, id: &str, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let rect = Rect::new(
        HUD_RECT.x + 14.0,
        HUD_RECT.y + 278.0,
        HUD_RECT.w - 28.0,
        190.0,
    );
    let Some(component) = ctx.session.world.component(id) else {
        return;
    };
    let machine_color = inspection_status_color(id, component, ctx.session);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.07, 0.14, 0.15, 1.0))
            .with_border(2.0, machine_color)
            .with_top_highlight(3.0, machine_color),
    );
    draw_ui_text_ex(
        "MACHINE INSPECTION",
        rect.x + 14.0,
        rect.y + 23.0,
        TextStyle::new(12.0, Color::new(0.50, 0.82, 0.78, 1.0)).params(),
    );
    draw_ui_text_ex(
        &component.name,
        rect.x + 14.0,
        rect.y + 47.0,
        TextStyle::new(19.0, Color::new(0.90, 0.96, 0.86, 1.0)).params(),
    );
    draw_ui_text_ex(
        &format!("CONDITION  •  {}", condition(id, component, ctx.session)),
        rect.x + 14.0,
        rect.y + 68.0,
        TextStyle::new(12.0, machine_color).params(),
    );
    let route = if id == "water_junction" {
        if ctx.session.world.water_route_target() == "waterworks" {
            "Waterworks original route"
        } else {
            "Home Village overflow route"
        }
    } else if id == "waterworks_intake" {
        if ctx.session.waterworks_water() > 0.0 {
            "Receiving restored water"
        } else {
            "Dry intake / no incoming water"
        }
    } else if ctx.session.partial_return_active() {
        "Partial return route to village"
    } else {
        "Return line is waiting"
    };
    let deps = if id == "waterworks_return_pump" {
        "Intake Cistern + Generator A".to_owned()
    } else {
        component
            .dependencies
            .iter()
            .filter_map(|d| ctx.session.world.component(d).map(|c| c.name.as_str()))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let deps = if deps.is_empty() {
        "none"
    } else {
        deps.as_str()
    };
    draw_text_block(
        &format!(
            "STATUS • {}\nROUTE • {route}\nDEPENDS ON • {deps}\nFLOW • {}",
            status_detail(id, component, ctx.session),
            flow_summary(component)
        ),
        rect.x + 14.0,
        rect.y + 78.0,
        rect.w - 28.0,
        58.0,
        11.0,
        2.0,
        Color::new(0.63, 0.79, 0.76, 1.0),
    );
    let y = rect.bottom() - 40.0;
    if button(
        Rect::new(rect.x + 12.0, y, 86.0, 30.0),
        "CLOSE",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::CloseInspection);
    }
    if button(
        Rect::new(rect.x + 106.0, y, 86.0, 30.0),
        "REPAIR",
        !component.faults.is_empty(),
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::Repair(id.to_owned()));
    }
    let can_activate = (!component.is_active()
        && component.repair_state != RepairState::NeedsRepair)
        || (id == "water_junction"
            && ctx.session.player.story.first_machine_repaired
            && ctx.session.world.water_route_target() == "village");
    if button(
        Rect::new(rect.x + 200.0, y, 104.0, 30.0),
        if component.is_active() && id != "water_junction" {
            "ACTIVE"
        } else {
            "ACTIVATE"
        },
        can_activate,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::Activate(id.to_owned()));
    }
}

fn save_bar(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let rect = Rect::new(
        HUD_RECT.x + 14.0,
        HUD_RECT.bottom() - 122.0,
        HUD_RECT.w - 28.0,
        104.0,
    );
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.035, 0.07, 0.09, 1.0))
            .with_border(1.0, Color::new(0.16, 0.34, 0.36, 1.0)),
    );
    draw_ui_text_ex(
        if ctx.save_slots.is_empty() {
            "FIELD LOG • UNSAVED"
        } else {
            "FIELD LOG • SAVED"
        },
        rect.x + 14.0,
        rect.y + 22.0,
        TextStyle::new(11.0, Color::new(0.52, 0.76, 0.72, 1.0)).params(),
    );
    draw_ui_text_ex(
        &format!("{} embedded art set", ctx.loaded_assets),
        rect.x + 14.0,
        rect.y + 90.0,
        TextStyle::new(10.0, Color::new(0.35, 0.55, 0.57, 1.0)).params(),
    );
    for (i, (label, enabled, action)) in [
        ("NEW", true, UiAction::NewGame),
        ("SAVE", true, UiAction::Save),
        ("LOAD", ctx.save_exists, UiAction::Load),
        ("CLEAR", ctx.save_exists, UiAction::DeleteSave),
    ]
    .into_iter()
    .enumerate()
    {
        if button(
            Rect::new(rect.x + 12.0 + i as f32 * 76.0, rect.y + 40.0, 70.0, 32.0),
            label,
            enabled,
            if label == "CLEAR" {
                ButtonTone::Danger
            } else {
                ButtonTone::Secondary
            },
            mouse,
        ) {
            actions.push(action);
        }
    }
}

fn draw_dialogue(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    let Some(dialogue) = ctx.session.dialogue.as_ref() else {
        return;
    };
    let rect = Rect::new(48.0, 476.0, 1174.0, 188.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.10, 0.98))
            .with_border(2.0, Color::new(0.87, 0.67, 0.31, 1.0))
            .with_top_highlight(4.0, Color::new(0.34, 0.82, 0.70, 1.0)),
    );
    draw_badge(
        Rect::new(rect.x + 18.0, rect.y + 18.0, 118.0, 30.0),
        &dialogue.speaker,
        Color::new(0.14, 0.28, 0.29, 1.0),
        Color::new(0.88, 0.98, 0.84, 1.0),
    );
    draw_text_block(
        dialogue.current_line(),
        rect.x + 18.0,
        rect.y + 62.0,
        rect.w - 210.0,
        72.0,
        17.0,
        4.0,
        Color::new(0.90, 0.95, 0.86, 1.0),
    );
    let label = if dialogue.index + 1 < dialogue.lines.len() {
        "CONTINUE"
    } else {
        "CLOSE"
    };
    if button(
        Rect::new(rect.right() - 170.0, rect.bottom() - 54.0, 142.0, 38.0),
        label,
        true,
        ButtonTone::Warning,
        mouse,
    ) {
        actions.push(UiAction::ContinueDialogue);
    }
    if button(
        Rect::new(rect.right() - 294.0, rect.bottom() - 54.0, 110.0, 38.0),
        "SAVE",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::Save);
    }
}

fn draw_movement_pad(mouse: Vec2) {
    draw_ui_text_ex(
        "MOVE",
        PAD_ORIGIN.x,
        PAD_ORIGIN.y - 9.0,
        TextStyle::new(11.0, Color::new(0.58, 0.78, 0.73, 1.0)).params(),
    );
    let buttons = [
        Rect::new(PAD_ORIGIN.x + PAD_SIZE, PAD_ORIGIN.y, PAD_SIZE, PAD_SIZE),
        Rect::new(PAD_ORIGIN.x, PAD_ORIGIN.y + PAD_SIZE, PAD_SIZE, PAD_SIZE),
        Rect::new(
            PAD_ORIGIN.x + PAD_SIZE,
            PAD_ORIGIN.y + PAD_SIZE,
            PAD_SIZE,
            PAD_SIZE,
        ),
        Rect::new(
            PAD_ORIGIN.x + PAD_SIZE * 2.0,
            PAD_ORIGIN.y + PAD_SIZE,
            PAD_SIZE,
            PAD_SIZE,
        ),
        Rect::new(
            PAD_ORIGIN.x + PAD_SIZE,
            PAD_ORIGIN.y + PAD_SIZE * 2.0,
            PAD_SIZE,
            PAD_SIZE,
        ),
    ];
    for (index, rect) in buttons.into_iter().enumerate() {
        let active = rect.contains_point(mouse) && is_mouse_button_down(MouseButton::Left);
        draw_surface(
            rect,
            &SurfaceStyle::new(if active {
                Color::new(0.25, 0.48, 0.46, 0.98)
            } else {
                Color::new(0.08, 0.19, 0.21, 0.96)
            })
            .with_border(1.0, Color::new(0.37, 0.71, 0.64, 0.9)),
        );
        draw_pad_icon(rect, index, Color::new(0.80, 0.95, 0.84, 1.0));
    }
}

fn draw_pad_icon(rect: Rect, index: usize, color: Color) {
    let c = rect.center();
    match index {
        0 => draw_triangle(
            vec2(c.x, c.y - 12.0),
            vec2(c.x - 11.0, c.y + 9.0),
            vec2(c.x + 11.0, c.y + 9.0),
            color,
        ),
        1 => draw_triangle(
            vec2(c.x - 12.0, c.y),
            vec2(c.x + 9.0, c.y - 11.0),
            vec2(c.x + 9.0, c.y + 11.0),
            color,
        ),
        2 => draw_circle(c.x, c.y, 7.0, color),
        3 => draw_triangle(
            vec2(c.x + 12.0, c.y),
            vec2(c.x - 9.0, c.y - 11.0),
            vec2(c.x - 9.0, c.y + 11.0),
            color,
        ),
        4 => draw_triangle(
            vec2(c.x, c.y + 12.0),
            vec2(c.x - 11.0, c.y - 9.0),
            vec2(c.x + 11.0, c.y - 9.0),
            color,
        ),
        _ => {}
    }
}

fn condition(id: &str, component: &MachineComponent, session: &GameSession) -> String {
    if id == "water_junction"
        && component.repair_state == RepairState::Repaired
        && session.world.water_route_target() == "village"
    {
        return "REPAIRED • ACTIVATION PENDING".to_owned();
    }
    let faults = component.effective_faults();
    if faults.is_empty() {
        component.status.label().to_uppercase()
    } else {
        faults
            .iter()
            .map(|fault| fault.label())
            .collect::<Vec<_>>()
            .join(", ")
            .to_uppercase()
    }
}

fn inspection_status_color(id: &str, component: &MachineComponent, session: &GameSession) -> Color {
    if id == "water_junction"
        && component.repair_state == RepairState::Repaired
        && session.world.water_route_target() == "village"
    {
        Color::new(0.98, 0.68, 0.30, 1.0)
    } else {
        status_color(component.status)
    }
}

fn status_detail(id: &str, component: &MachineComponent, session: &GameSession) -> String {
    if id == "water_junction" {
        if session.world.water_route_target() == "waterworks" {
            return "Activated; original route is live.".to_owned();
        }
        if component.repair_state == RepairState::Repaired {
            return "Repaired; accidental village route remains until activation.".to_owned();
        }
    }
    component.status_detail()
}
fn flow_summary(component: &MachineComponent) -> String {
    [
        ResourceKind::Water,
        ResourceKind::Pressure,
        ResourceKind::Power,
    ]
    .into_iter()
    .find_map(|resource| {
        (component.output(resource) > 0.0)
            .then(|| format!("{:.0} {}", component.output(resource), resource.label()))
    })
    .unwrap_or_else(|| "no output".to_owned())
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
fn button(rect: Rect, text: &str, enabled: bool, tone: ButtonTone, mouse: Vec2) -> bool {
    let style = ButtonStyle::from_tone(tone);
    let hovered = enabled && rect.contains_point(mouse);
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let fill = if !enabled {
        style.disabled
    } else if pressed {
        style.pressed
    } else if hovered {
        style.hovered
    } else {
        style.normal
    };
    draw_surface(
        rect,
        &SurfaceStyle::new(fill).with_border(1.0, style.border),
    );
    draw_text_centered_in_box_ex(
        text,
        rect.x + 4.0,
        rect.y + if pressed { 2.0 } else { 0.0 },
        rect.w - 8.0,
        rect.h,
        TextStyle::new(
            11.0,
            if enabled {
                style.text_color
            } else {
                dark::TEXT_DIM
            },
        ),
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

#[cfg(test)]
mod tests;
