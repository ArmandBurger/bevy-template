use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___layout::{DarkModeChanged, DisplayConfig};

use crate::ThemeMode;

/// Mirrors the system-reported dark/light preference (Android
/// `UI_MODE_NIGHT_*`, desktop winit `Window::theme()`). Updated by
/// [`DetectedSystemMode::sync_from_layout`] whenever
/// [`DisplayConfig::dark_mode`] changes via a [`DarkModeChanged`] Message.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Deref, DerefMut)]
pub struct DetectedSystemMode(ThemeMode);

impl Default for DetectedSystemMode {
    fn default() -> Self {
        Self(ThemeMode::Dark)
    }
}

impl DetectedSystemMode {
    /// Seed the resource from the current `DisplayConfig` snapshot — runs
    /// once at `Startup` so a consumer reading `DetectedSystemMode` before
    /// the first `DarkModeChanged` fires sees a sane value.
    pub fn seed_from_display_config(
        display_config: Res<DisplayConfig>,
        mut detected: ResMut<DetectedSystemMode>,
    ) {
        debug!("DetectedSystemMode::seed_from_display_config");
        detected.0 = ThemeMode::from_dark_mode(display_config.dark_mode);
    }

    /// Listen for layout's `DarkModeChanged` Message and update the
    /// resource accordingly.
    pub fn sync_from_layout(
        mut reader: MessageReader<DarkModeChanged>,
        mut detected: ResMut<DetectedSystemMode>,
    ) {
        for change in reader.read() {
            debug!("DetectedSystemMode::sync_from_layout — dark_mode={}", change.current);
            detected.0 = ThemeMode::from_dark_mode(change.current);
        }
    }
}
