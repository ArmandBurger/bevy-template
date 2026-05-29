pub mod palette;
pub mod preference;
pub mod system_detect;
pub mod theme;

pub use preference::ThemePreference;
pub use system_detect::DetectedSystemMode;
pub use theme::ThemeMode;

use bevy::prelude::*;

pub struct ThemePlugin;

impl Plugin for ThemePlugin {
    fn build(&self, app: &mut App) {
        debug!("ThemePlugin::build");
        app.insert_resource(ThemeMode::default())
            .init_resource::<DetectedSystemMode>()
            .add_systems(Startup, DetectedSystemMode::seed_from_display_config)
            .add_systems(Update, DetectedSystemMode::sync_from_layout);
    }
}
