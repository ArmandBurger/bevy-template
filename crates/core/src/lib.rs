pub mod app;
pub mod click_filter;
pub mod platform;

pub use app::*;
pub use click_filter::{ClickGuard, MAX_CLICK_DURATION, MAX_TAP_DRIFT_PX};
pub use platform::*;

use bevy::prelude::*;

/// Top-level plugin for the core crate. Registers platform detection and
/// inserts the [`crate::platform::Platform`] resource.
pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(PlatformPlugin);
    }
}
