//! Touch controls for display preferences and fullscreen confirmation.

use super::*;

pub(super) fn draw_open_button(mouse: Vec2) -> bool {
    button(
        Rect::new(752.0, 24.0, 122.0, 46.0),
        "SETTINGS",
        true,
        ButtonTone::Secondary,
        mouse,
    )
}

pub(super) fn draw_overlay(ctx: &UiContext<'_>, mouse: Vec2) -> Vec<UiAction> {
    draw_rectangle(
        0.0,
        0.0,
        LOGICAL_WIDTH,
        LOGICAL_HEIGHT,
        Color::new(0.01, 0.035, 0.045, 0.86),
    );
    let panel = Rect::new(300.0, 184.0, 680.0, 352.0);
    draw_surface(
        panel,
        &SurfaceStyle::new(Color::new(0.045, 0.075, 0.10, 1.0))
            .with_border(2.0, Color::new(0.87, 0.67, 0.31, 1.0))
            .with_top_highlight(4.0, Color::new(0.34, 0.82, 0.70, 1.0)),
    );
    draw_ui_text_ex(
        "SETTINGS",
        panel.x + 32.0,
        panel.y + 50.0,
        TextStyle::new(25.0, Color::new(0.90, 0.96, 0.86, 1.0)).params(),
    );
    draw_ui_text_ex(
        "DISPLAY",
        panel.x + 34.0,
        panel.y + 88.0,
        TextStyle::new(12.0, Color::new(0.50, 0.82, 0.78, 1.0)).params(),
    );

    let mut actions = Vec::new();
    if let Some(remaining) = ctx.display_preview_remaining {
        draw_text_block(
            "Keep this fullscreen setting? The display will revert automatically if the timer ends.",
            panel.x + 34.0,
            panel.y + 110.0,
            panel.w - 68.0,
            54.0,
            16.0,
            3.0,
            Color::new(0.80, 0.90, 0.84, 1.0),
        );
        draw_ui_text_ex(
            &format!("REVERTING IN {} SECONDS", remaining.ceil().max(0.0) as u32),
            panel.x + 34.0,
            panel.y + 190.0,
            TextStyle::new(13.0, Color::new(0.94, 0.69, 0.34, 1.0)).params(),
        );
        if button(
            Rect::new(panel.x + 34.0, panel.bottom() - 78.0, 278.0, 56.0),
            "KEEP DISPLAY",
            true,
            ButtonTone::Primary,
            mouse,
        ) {
            actions.push(UiAction::KeepDisplay);
        }
        if button(
            Rect::new(panel.right() - 312.0, panel.bottom() - 78.0, 278.0, 56.0),
            "REVERT",
            true,
            ButtonTone::Secondary,
            mouse,
        ) {
            actions.push(UiAction::RevertDisplay);
        }
    } else {
        let fullscreen_label = if ctx.fullscreen {
            "EXIT FULLSCREEN"
        } else {
            "ENTER FULLSCREEN"
        };
        let preference = if ctx.fullscreen_preference {
            "Fullscreen preference saved as on."
        } else {
            "Fullscreen preference saved as off."
        };
        let preference_detail = if ctx.fullscreen_preference && !ctx.fullscreen {
            "Tap Enter Fullscreen to apply this preference in the browser."
        } else {
            preference
        };
        if button(
            Rect::new(panel.x + 34.0, panel.y + 116.0, panel.w - 68.0, 62.0),
            fullscreen_label,
            true,
            ButtonTone::Primary,
            mouse,
        ) {
            actions.push(UiAction::ToggleFullscreen);
        }
        draw_text_block(
            preference_detail,
            panel.x + 34.0,
            panel.y + 196.0,
            panel.w - 68.0,
            46.0,
            14.0,
            2.0,
            Color::new(0.63, 0.79, 0.76, 1.0),
        );
        if button(
            Rect::new(panel.x + 34.0, panel.bottom() - 78.0, panel.w - 68.0, 56.0),
            "BACK TO THE WORLD",
            true,
            ButtonTone::Secondary,
            mouse,
        ) {
            actions.push(UiAction::CloseSettings);
        }
    }
    actions
}
