use bevy::prelude::*;
use bevy::winit::WinitSettings;

pub mod plugins;

use plugins::AppPlugins;
use __APP_CRATE_NAME_SNAKE___core::setup_camera;

#[bevy_main]
pub fn main() {
    // Make the winit loop wait more aggressively when no user input is received
    // on mobile to reduce CPU/battery drain; desktop uses the game profile for
    // snappier continuous rendering.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let winit_settings = WinitSettings::mobile();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let winit_settings = WinitSettings::game();

    App::new()
        .insert_resource(winit_settings)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "__APP_DISPLAY_NAME__".into(),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_plugins(AppPlugins)
        .add_systems(Startup, setup_camera)
        .run();
}
