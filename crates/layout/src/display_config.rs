//! `DisplayConfig` resource — system-sourced facts about how the user has
//! configured their display (density, dark mode, font scale, writing
//! direction). Updated from the platform layer (Android `Configuration`
//! callbacks; winit `Window::theme()` + `scale_factor()` on desktop).

use bevy::prelude::*;

use crate::density::DensityBucket;
use crate::direction::LayoutDirection;

/// Queryable resource holding the current display configuration.
///
/// On Android this is refreshed from `ComponentCallbacks2.onConfigurationChanged`
/// via JNI. On desktop the scale factor + dark mode come from the primary
/// winit window; the remaining fields stay at their defaults until a
/// platform source is wired in.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct DisplayConfig {
    /// Discrete density tier for asset selection.
    pub density_bucket: DensityBucket,
    /// Raw logical-pixel scale factor (1.0 = mdpi).
    pub scale_factor: f32,
    /// `true` when the system is in dark/night mode.
    pub dark_mode: bool,
    /// User font-size multiplier (typically 0.85..1.30).
    pub font_scale: f32,
    /// Writing direction of the active locale.
    pub layout_direction: LayoutDirection,
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            density_bucket: DensityBucket::Mdpi,
            scale_factor: 1.0,
            dark_mode: true,
            font_scale: 1.0,
            layout_direction: LayoutDirection::LeftToRight,
        }
    }
}
