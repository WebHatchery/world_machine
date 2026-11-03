//! Persisted fullscreen preference and its timed confirmation preview.

use macroquad_toolkit::settings::{DisplayPreview, GameSettings};

pub(super) struct DisplaySettings {
    game_name: String,
    committed: GameSettings,
    current_fullscreen: bool,
    candidate: Option<GameSettings>,
    preview: Option<DisplayPreview>,
}

impl DisplaySettings {
    pub(super) fn load(game_name: &str, capture_mode: bool) -> Self {
        let mut committed = GameSettings::load(game_name);
        if capture_mode {
            committed.fullscreen = false;
        }
        #[cfg(not(target_arch = "wasm32"))]
        let current_fullscreen = {
            if !capture_mode {
                committed.apply_display();
            }
            committed.fullscreen
        };
        #[cfg(target_arch = "wasm32")]
        let current_fullscreen = false;

        Self {
            game_name: game_name.to_owned(),
            committed,
            current_fullscreen,
            candidate: None,
            preview: None,
        }
    }

    pub(super) fn fullscreen(&self) -> bool {
        self.candidate
            .as_ref()
            .map(|settings| settings.fullscreen)
            .unwrap_or(self.current_fullscreen)
    }

    pub(super) fn fullscreen_preference(&self) -> bool {
        self.candidate
            .as_ref()
            .map(|settings| settings.fullscreen)
            .unwrap_or(self.committed.fullscreen)
    }

    pub(super) fn preview_remaining(&self) -> Option<f32> {
        self.preview.as_ref().map(DisplayPreview::remaining)
    }

    pub(super) fn is_previewing(&self) -> bool {
        self.preview.is_some()
    }

    pub(super) fn begin_preview(&mut self) {
        if self.preview.is_some() {
            return;
        }
        let mut original = self.committed.clone();
        original.fullscreen = self.current_fullscreen;
        let mut candidate = self.committed.clone();
        candidate.fullscreen = !self.current_fullscreen;
        self.preview = Some(DisplayPreview::begin(&original, &candidate));
        self.candidate = Some(candidate);
    }

    pub(super) fn update(&mut self, real_dt: f32) -> bool {
        let expired = self
            .preview
            .as_mut()
            .map(|preview| preview.update(real_dt))
            .unwrap_or(false);
        if expired {
            self.preview = None;
            self.candidate = None;
        }
        expired
    }

    pub(super) fn keep_preview(&mut self) -> Result<(), String> {
        let Some(candidate) = self.candidate.take() else {
            return Ok(());
        };
        if let Err(error) = candidate.save(&self.game_name) {
            if let Some(mut preview) = self.preview.take() {
                preview.revert();
            }
            return Err(error);
        }
        if let Some(mut preview) = self.preview.take() {
            preview.confirm();
        }
        self.current_fullscreen = candidate.fullscreen;
        self.committed = candidate;
        Ok(())
    }

    pub(super) fn revert_preview(&mut self) {
        if let Some(mut preview) = self.preview.take() {
            preview.revert();
        }
        self.candidate = None;
    }
}
