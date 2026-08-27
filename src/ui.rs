//! Presentation-only UI for the machine graph and player interaction.

use crate::data::{DistrictDef, GameData};
use crate::machine::{ComponentStatus, Location, MachineComponent, ResourceKind};
use crate::state::GameSession;
use macroquad::prelude::*;
use macroquad_toolkit::prelude::*;
use macroquad_toolkit::ui::draw_ui_text_ex;
use macroquad_toolkit::ui::{RectExt, VirtualUi};

pub const LOGICAL_WIDTH: f32 = 1280.0;
pub const LOGICAL_HEIGHT: f32 = 720.0;

const MAP_RECT: Rect = Rect::new(18.0, 104.0, 794.0, 504.0);
const SIDE_RECT: Rect = Rect::new(830.0, 104.0, 432.0, 504.0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    NewGame,
    Save,
    Load,
    DeleteSave,
    SelectComponent(String),
    Inspect(String),
    Repair(String),
    ToggleActivation(String),
    RerouteWater,
    AdvanceStory,
}

pub struct UiContext<'a> {
    pub data: &'a GameData,
    pub session: &'a GameSession,
    pub save_exists: bool,
    pub save_slots: &'a [String],
    pub loaded_assets: usize,
    pub ui: &'a VirtualUi,
}

pub fn draw_game_ui(ctx: UiContext<'_>) -> Vec<UiAction> {
    let mut actions = Vec::new();
    let mouse = ctx.ui.mouse_position();
    draw_header(ctx.data, ctx.session);
    draw_circuit_map(&ctx, mouse, &mut actions);
    draw_side_panel(&ctx, mouse, &mut actions);
    draw_footer(&ctx, &mut actions);
    actions
}

fn draw_header(data: &GameData, session: &GameSession) {
    let rect = Rect::new(18.0, 16.0, LOGICAL_WIDTH - 36.0, 70.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.045, 0.10, 0.115, 0.98))
            .with_border(1.0, Color::new(0.28, 0.72, 0.67, 0.8))
            .with_top_highlight(3.0, Color::new(0.58, 0.9, 0.72, 0.8)),
    );
    draw_ui_text_ex(
        &data.config.display_name,
        rect.x + 20.0,
        rect.y + 32.0,
        TextStyle::new(28.0, Color::new(0.88, 0.96, 0.88, 1.0)).params(),
    );
    draw_ui_text_ex(
        &data.config.subtitle,
        rect.x + 21.0,
        rect.y + 56.0,
        TextStyle::new(15.0, Color::new(0.58, 0.76, 0.72, 1.0)).params(),
    );
    draw_badge(
        Rect::new(rect.right() - 360.0, rect.y + 20.0, 112.0, 30.0),
        &format!("DAY {}", session.player.day),
        Color::new(0.09, 0.24, 0.25, 1.0),
        Color::new(0.76, 0.96, 0.87, 1.0),
    );
    draw_badge(
        Rect::new(rect.right() - 236.0, rect.y + 20.0, 218.0, 30.0),
        &format!(
            "{} / {} MACHINES ACTIVE",
            session.world.active_component_count(),
            session.world.components.len()
        ),
        Color::new(0.16, 0.20, 0.21, 1.0),
        Color::new(0.76, 0.86, 0.82, 1.0),
    );
}

fn draw_circuit_map(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_surface_with_title(
        MAP_RECT,
        Some("THE FIRST CIRCUIT"),
        &SurfaceStyle::new(Color::new(0.035, 0.07, 0.08, 0.98))
            .with_border(1.0, Color::new(0.20, 0.48, 0.48, 0.8))
            .with_header(44.0, Color::new(0.055, 0.13, 0.14, 1.0))
            .with_header_divider(1.0, Color::new(0.22, 0.58, 0.54, 0.65)),
        TextStyle::new(18.0, Color::new(0.74, 0.94, 0.85, 1.0)),
    );
    let map = Rect::new(
        MAP_RECT.x + 22.0,
        MAP_RECT.y + 58.0,
        MAP_RECT.w - 44.0,
        392.0,
    );
    draw_map_background(map);
    draw_connections(ctx, map);

    for component in &ctx.session.world.components {
        let node = node_rect(map, component.location);
        draw_machine_node(
            component,
            node,
            component.id == ctx.session.player.selected_component,
        );
        if node.contains_point(mouse) && is_mouse_button_released(MouseButton::Left) {
            actions.push(UiAction::SelectComponent(component.id.clone()));
        }
    }

    draw_map_legend(map);
}

fn draw_map_background(rect: Rect) {
    for x in 0..12 {
        let line_x = rect.x + 18.0 + x as f32 * (rect.w - 36.0) / 11.0;
        draw_line(
            line_x,
            rect.y,
            line_x,
            rect.bottom(),
            1.0,
            Color::new(0.10, 0.22, 0.23, 0.42),
        );
    }
    for y in 0..7 {
        let line_y = rect.y + 12.0 + y as f32 * (rect.h - 24.0) / 6.0;
        draw_line(
            rect.x,
            line_y,
            rect.right(),
            line_y,
            1.0,
            Color::new(0.10, 0.22, 0.23, 0.42),
        );
    }
    draw_circle(
        rect.x + 120.0,
        rect.y + 270.0,
        74.0,
        Color::new(0.06, 0.17, 0.17, 0.7),
    );
    draw_circle(
        rect.right() - 130.0,
        rect.y + 92.0,
        86.0,
        Color::new(0.12, 0.13, 0.10, 0.65),
    );
}

fn draw_connections(ctx: &UiContext<'_>, map: Rect) {
    for connection in &ctx.session.world.connections {
        let Some(from) = ctx.session.world.component(&connection.from) else {
            continue;
        };
        let Some(to) = ctx.session.world.component(&connection.to) else {
            continue;
        };
        let start = node_rect(map, from.location).center();
        let end = node_rect(map, to.location).center();
        let color = resource_color(connection.resource, connection.enabled);
        draw_line(
            start.x,
            start.y,
            end.x,
            end.y,
            if connection.enabled { 4.0 } else { 2.0 },
            color,
        );
        let direction = (end - start).normalize_or_zero();
        let arrow = end - direction * 62.0;
        draw_triangle(
            arrow,
            arrow - direction * 12.0 + vec2(-direction.y, direction.x) * 6.0,
            arrow - direction * 12.0 - vec2(-direction.y, direction.x) * 6.0,
            color,
        );
    }
}

fn draw_machine_node(component: &MachineComponent, rect: Rect, selected: bool) {
    let status_color = status_color(component.status);
    let fill = if selected {
        Color::new(0.10, 0.24, 0.23, 1.0)
    } else {
        Color::new(0.07, 0.13, 0.14, 0.98)
    };
    draw_surface(
        rect,
        &SurfaceStyle::new(fill)
            .with_border(if selected { 3.0 } else { 1.0 }, status_color)
            .with_left_accent(5.0, status_color),
    );
    draw_circle(rect.x + 18.0, rect.y + 18.0, 7.0, status_color);
    draw_text_centered_in_box(
        &compact_name(&component.name),
        rect.x + 28.0,
        rect.y + 7.0,
        rect.w - 34.0,
        25.0,
        13.0,
        Color::new(0.84, 0.94, 0.88, 1.0),
    );
    draw_text_centered_in_box(
        &component.status.label().to_uppercase(),
        rect.x + 8.0,
        rect.y + 33.0,
        rect.w - 16.0,
        18.0,
        11.0,
        status_color,
    );
}

fn draw_map_legend(rect: Rect) {
    let legend = Rect::new(rect.x + 14.0, rect.bottom() - 34.0, 390.0, 26.0);
    draw_surface(
        legend,
        &SurfaceStyle::new(Color::new(0.035, 0.09, 0.095, 0.9))
            .with_border(1.0, Color::new(0.2, 0.4, 0.4, 0.7)),
    );
    let entries = [
        (ResourceKind::Power, "POWER"),
        (ResourceKind::Pressure, "PRESSURE"),
        (ResourceKind::Water, "WATER"),
    ];
    for (index, (resource, label)) in entries.iter().enumerate() {
        let x = legend.x + 14.0 + index as f32 * 122.0;
        draw_line(
            x,
            legend.y + 13.0,
            x + 20.0,
            legend.y + 13.0,
            4.0,
            resource_color(*resource, true),
        );
        draw_ui_text_ex(
            label,
            x + 28.0,
            legend.y + 18.0,
            TextStyle::new(11.0, Color::new(0.57, 0.76, 0.73, 1.0)).params(),
        );
    }
}

fn draw_side_panel(ctx: &UiContext<'_>, mouse: Vec2, actions: &mut Vec<UiAction>) {
    draw_surface_with_title(
        SIDE_RECT,
        Some("FIELD LOG"),
        &SurfaceStyle::new(Color::new(0.055, 0.085, 0.09, 0.98))
            .with_border(1.0, Color::new(0.20, 0.46, 0.46, 0.8))
            .with_header(44.0, Color::new(0.07, 0.15, 0.15, 1.0))
            .with_header_divider(1.0, Color::new(0.22, 0.55, 0.52, 0.65)),
        TextStyle::new(18.0, Color::new(0.74, 0.94, 0.85, 1.0)),
    );
    let content = SIDE_RECT.inset(18.0);
    draw_ui_text_ex(
        &format!("AREA  •  {}", ctx.session.player.phase.label()),
        content.x,
        content.y + 30.0,
        TextStyle::new(12.0, Color::new(0.45, 0.68, 0.65, 1.0)).params(),
    );
    draw_ui_text_ex(
        "RESTORATION MILESTONES",
        content.x,
        content.y + 48.0,
        TextStyle::new(14.0, Color::new(0.51, 0.75, 0.70, 1.0)).params(),
    );
    let mut y = content.y + 62.0;
    for district in &ctx.data.districts {
        draw_district_row(ctx, district, Rect::new(content.x, y, content.w, 54.0));
        y += 62.0;
    }

    let selected = ctx.session.selected();
    let Some(component) = selected else {
        return;
    };
    let card = Rect::new(content.x, 374.0, content.w, 126.0);
    draw_component_card(ctx, component, card, mouse, actions);
    let story_button = Rect::new(content.x, 512.0, content.w, 34.0);
    if small_button(
        story_button,
        ctx.session.player.phase.action_label(),
        ctx.session.player.phase.can_advance(&ctx.session.world),
        ButtonTone::Warning,
        mouse,
    ) {
        actions.push(UiAction::AdvanceStory);
    }
}

fn draw_district_row(ctx: &UiContext<'_>, district: &DistrictDef, rect: Rect) {
    let progress = ctx
        .session
        .world
        .restoration
        .iter()
        .find(|progress| progress.district_id == district.id);
    let (level, label) =
        progress.map_or((0, "Uncharted".to_owned()), |p| (p.level, p.label.clone()));
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.07, 0.13, 0.14, 1.0))
            .with_border(1.0, Color::new(0.16, 0.35, 0.35, 0.8)),
    );
    draw_ui_text_ex(
        &district.name,
        rect.x + 12.0,
        rect.y + 20.0,
        TextStyle::new(15.0, Color::new(0.84, 0.93, 0.87, 1.0)).params(),
    );
    draw_ui_text_ex(
        &format!("LEVEL {level}  •  {label}"),
        rect.x + 12.0,
        rect.y + 40.0,
        TextStyle::new(12.0, Color::new(0.48, 0.72, 0.68, 1.0)).params(),
    );
    draw_badge(
        Rect::new(rect.right() - 48.0, rect.y + 13.0, 34.0, 28.0),
        &level.to_string(),
        Color::new(0.12, 0.28, 0.27, 1.0),
        Color::new(0.75, 0.95, 0.82, 1.0),
    );
}

fn draw_component_card(
    ctx: &UiContext<'_>,
    component: &MachineComponent,
    rect: Rect,
    mouse: Vec2,
    actions: &mut Vec<UiAction>,
) {
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.08, 0.15, 0.15, 1.0))
            .with_border(1.0, status_color(component.status))
            .with_top_highlight(2.0, status_color(component.status)),
    );
    draw_ui_text_ex(
        &component.name,
        rect.x + 12.0,
        rect.y + 22.0,
        TextStyle::new(16.0, Color::new(0.88, 0.96, 0.89, 1.0)).params(),
    );
    draw_ui_text_ex(
        &format!(
            "{}  •  {}",
            component.kind_label(),
            component.status.label()
        ),
        rect.x + 12.0,
        rect.y + 42.0,
        TextStyle::new(12.0, status_color(component.status)).params(),
    );
    let output = [
        ResourceKind::Power,
        ResourceKind::Water,
        ResourceKind::Pressure,
        ResourceKind::Cooling,
        ResourceKind::Parts,
    ]
    .iter()
    .find_map(|resource| {
        let amount = component.output(*resource);
        (amount > 0.0).then(|| format!("Output: {amount:.0} {}", resource.label()))
    })
    .unwrap_or_else(|| "Output: none".to_owned());
    let faults = component
        .effective_faults()
        .iter()
        .map(|fault| fault.label())
        .collect::<Vec<_>>()
        .join(", ");
    let detail = if faults.is_empty() {
        format!("{}\n{}", component.status_detail(), output)
    } else {
        format!(
            "{}\n{}  •  Faults: {}",
            component.status_detail(),
            output,
            faults
        )
    };
    draw_text_block(
        &detail,
        rect.x + 12.0,
        rect.y + 51.0,
        rect.w - 24.0,
        30.0,
        12.0,
        2.0,
        Color::new(0.56, 0.72, 0.70, 1.0),
    );

    let button_y = rect.bottom() - 36.0;
    let inspect = Rect::new(rect.x + 10.0, button_y, 92.0, 30.0);
    if small_button(inspect, "INSPECT", true, ButtonTone::Secondary, mouse) {
        actions.push(UiAction::Inspect(component.id.clone()));
    }
    let repair_enabled = !component.faults.is_empty()
        && ctx.session.player.phase != crate::state::StoryPhase::Opening;
    let repair = Rect::new(rect.x + 110.0, button_y, 92.0, 30.0);
    if small_button(
        repair,
        "REPAIR",
        repair_enabled,
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::Repair(component.id.clone()));
    }
    let toggle = Rect::new(rect.x + 210.0, button_y, 100.0, 30.0);
    let toggle_label = if component.enabled {
        "DISABLE"
    } else {
        "ACTIVATE"
    };
    if small_button(
        toggle,
        toggle_label,
        component.repair_state != crate::machine::RepairState::NeedsRepair,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::ToggleActivation(component.id.clone()));
    }
    let reroute = Rect::new(rect.x + 318.0, button_y, 88.0, 30.0);
    let reroute_label = if ctx.session.world.water_route_target() == "village" {
        "TO FOUNDRY"
    } else {
        "TO VILLAGE"
    };
    if small_button(
        reroute,
        reroute_label,
        component.id == "water_junction",
        ButtonTone::Warning,
        mouse,
    ) {
        actions.push(UiAction::RerouteWater);
    }
}

fn draw_footer(ctx: &UiContext<'_>, actions: &mut Vec<UiAction>) {
    let rect = Rect::new(18.0, 622.0, LOGICAL_WIDTH - 36.0, 82.0);
    draw_surface(
        rect,
        &SurfaceStyle::new(Color::new(0.04, 0.075, 0.08, 0.98))
            .with_border(1.0, Color::new(0.18, 0.40, 0.40, 0.75)),
    );
    let reaction = ctx
        .session
        .world
        .reactions
        .iter()
        .find(|reaction| reaction.active);
    let reaction_text = reaction.map_or(
        "No world reactions active yet. Inspect the circuit and follow the dependencies.",
        |reaction| reaction.description.as_str(),
    );
    let save_note = if ctx.save_slots.is_empty() {
        "field log unsaved"
    } else {
        "field log ready"
    };
    draw_text_block(
        &format!(
            "{}  •  OBJECTIVE\n{}\nWORLD REACTION  •  {}\n{}\nWater feed: {:.0}/4  •  {}  •  {} runtime textures",
            ctx.session.player.phase.label(),
            ctx.session.player.phase.objective(),
            reaction.map_or("QUIET", |reaction| reaction.label.as_str()),
            reaction_text,
            ctx.session.village_water(),
            save_note,
            ctx.loaded_assets
        ),
        rect.x + 16.0,
        rect.y + 13.0,
        700.0,
        70.0,
        14.0,
        3.0,
        Color::new(0.58, 0.78, 0.74, 1.0),
    );

    let button_w = 102.0;
    let gap = 8.0;
    let start_x = rect.right() - (button_w * 4.0 + gap * 3.0) - 16.0;
    let mouse = ctx.ui.mouse_position();
    let button_y = rect.y + 38.0;
    if small_button(
        Rect::new(start_x, button_y, button_w, 30.0),
        "NEW LOG",
        true,
        ButtonTone::Secondary,
        mouse,
    ) {
        actions.push(UiAction::NewGame);
    }
    if small_button(
        Rect::new(start_x + button_w + gap, button_y, button_w, 30.0),
        "SAVE",
        true,
        ButtonTone::Positive,
        mouse,
    ) {
        actions.push(UiAction::Save);
    }
    if small_button(
        Rect::new(start_x + (button_w + gap) * 2.0, button_y, button_w, 30.0),
        "LOAD",
        ctx.save_exists,
        ButtonTone::Primary,
        mouse,
    ) {
        actions.push(UiAction::Load);
    }
    if small_button(
        Rect::new(start_x + (button_w + gap) * 3.0, button_y, button_w, 30.0),
        "CLEAR LOG",
        ctx.save_exists,
        ButtonTone::Danger,
        mouse,
    ) {
        actions.push(UiAction::DeleteSave);
    }
}

fn small_button(rect: Rect, text: &str, enabled: bool, tone: ButtonTone, mouse: Vec2) -> bool {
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
            12.0,
            if enabled {
                style.text_color
            } else {
                dark::TEXT_DIM
            },
        ),
    );
    hovered && is_mouse_button_released(MouseButton::Left)
}

fn node_rect(map: Rect, location: Location) -> Rect {
    let x = map.x + 26.0 + location.x as f32 * (map.w - 150.0) / 10.0;
    let y = map.y + 22.0 + location.y as f32 * (map.h - 118.0) / 6.0;
    Rect::new(x, y, 108.0, 54.0)
}

fn compact_name(name: &str) -> String {
    if name.chars().count() <= 16 {
        name.to_owned()
    } else {
        format!("{}…", name.chars().take(15).collect::<String>())
    }
}

fn resource_color(resource: ResourceKind, enabled: bool) -> Color {
    let color = match resource {
        ResourceKind::Power => Color::new(0.97, 0.77, 0.30, 1.0),
        ResourceKind::Water => Color::new(0.30, 0.72, 0.95, 1.0),
        ResourceKind::Pressure => Color::new(0.40, 0.92, 0.68, 1.0),
        ResourceKind::Cooling => Color::new(0.52, 0.65, 0.98, 1.0),
        ResourceKind::Parts => Color::new(0.92, 0.52, 0.82, 1.0),
    };
    if enabled {
        color
    } else {
        Color::new(color.r * 0.35, color.g * 0.35, color.b * 0.35, 1.0)
    }
}

fn status_color(status: ComponentStatus) -> Color {
    match status {
        ComponentStatus::Active => Color::new(0.38, 0.92, 0.65, 1.0),
        ComponentStatus::Disabled => Color::new(0.40, 0.48, 0.50, 1.0),
        ComponentStatus::NeedsRepair => Color::new(0.98, 0.68, 0.30, 1.0),
        ComponentStatus::Faulted => Color::new(0.96, 0.34, 0.36, 1.0),
        ComponentStatus::WaitingForInput => Color::new(0.36, 0.70, 0.92, 1.0),
    }
}

trait ComponentLabels {
    fn kind_label(&self) -> &'static str;
}

impl ComponentLabels for MachineComponent {
    fn kind_label(&self) -> &'static str {
        match self.kind {
            crate::machine::MachineKind::Generator => "generator",
            crate::machine::MachineKind::Reservoir => "reservoir",
            crate::machine::MachineKind::Pump => "pump",
            crate::machine::MachineKind::Filter => "filtration",
            crate::machine::MachineKind::Valve => "valve",
            crate::machine::MachineKind::Village => "village",
            crate::machine::MachineKind::Cooling => "cooling",
            crate::machine::MachineKind::Workshop => "workshop",
            crate::machine::MachineKind::Cistern => "cistern",
        }
    }
}
