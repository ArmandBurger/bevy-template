use bevy::prelude::*;

pub struct AppPlugins;

impl Plugin for AppPlugins {
    fn build(&self, app: &mut App) {
        app.add_plugins(__APP_CRATE_NAME_SNAKE___core::CorePlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___states::StatesPlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___insets::InsetsPlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___lifecycle::LifecyclePlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___asset_cache::AssetCachePlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___layout::LayoutPlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___views::ViewsPlugin);
        app.add_plugins(__APP_CRATE_NAME_SNAKE___audio::AudioPlugin);          // MANIFEST: subsystem=audio
        app.add_plugins(__APP_CRATE_NAME_SNAKE___haptics::HapticsPlugin);      // MANIFEST: subsystem=haptics
        app.add_plugins(__APP_CRATE_NAME_SNAKE___ads::AdsPlugin);              // MANIFEST: subsystem=ads
        app.add_plugins(__APP_CRATE_NAME_SNAKE___persistence::PersistencePlugin); // MANIFEST: subsystem=persistence
        app.add_plugins(__APP_CRATE_NAME_SNAKE___persistence::SettingsPlugin);    // MANIFEST: subsystem=persistence
        app.add_plugins(__APP_CRATE_NAME_SNAKE___theme::ThemePlugin);          // MANIFEST: subsystem=theme
    }
}
