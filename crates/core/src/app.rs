//! # App bootstrap
//!
//! Centralises the application's entry-point constants, default plugin
//! configuration, and the always-run setup systems. The root `__APP_CRATE_NAME__`
//! crate composes these into the final `App`.

use bevy::log::{Level, LogPlugin};
use bevy::render::RenderPlugin;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::window::PresentMode;
use bevy::prelude::*;

pub const TITLE: &'static str = "__APP_DISPLAY_NAME__";

pub const WINDOW_SIZE_CONSTRAINTS: WindowResizeConstraints =
    if cfg!(not(any(target_os = "android", target_os = "ios"))) {
        WindowResizeConstraints {
            min_width: 600.0,
            min_height: 600.0,
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
        }
    } else {
        WindowResizeConstraints {
            min_width: 180.,
            min_height: 120.,
            max_width: f32::INFINITY,
            max_height: f32::INFINITY,
        }
    };

pub const LOG_LEVEL: Level = if cfg!(debug_assertions) {
    Level::DEBUG
} else {
    Level::INFO
};

pub const LOGGING_FILTER: &'static str = if cfg!(debug_assertions) {
    "calloop=info,wgpu=error,wgpu_hal=warn,naga=warn,bevy_render=info,bevy_ecs=info,bevy_app=info,cosmic_text=info,bevy_shader=info,offset_allocator=info,winit=warn,android_activity=warn,__APP_CRATE_NAME__=debug"
} else {
    ""
};

/// Returns Bevy's `DefaultPlugins` with the project's window and log
/// configuration applied. Add to the `App` with `add_plugins(default_plugins())`.
pub fn default_plugins() -> impl PluginGroup {
    let render_plugin = RenderPlugin {
        render_creation: RenderCreation::Automatic(WgpuSettings {
            backends: Some(Backends::VULKAN),
            ..Default::default()
        }),
        ..Default::default()
    };

    let window_plugin = WindowPlugin {
        primary_window: Some(Window {
            title: TITLE.to_string(),
            name: Some(TITLE.to_string()),
            focused: true,
            resize_constraints: WINDOW_SIZE_CONSTRAINTS,
            present_mode: PresentMode::AutoVsync,
            ..Default::default()
        }),
        ..Default::default()
    };

    let logging_plugin = LogPlugin {
        level: LOG_LEVEL,
        filter: LOGGING_FILTER.to_string(),
        ..Default::default()
    };

    DefaultPlugins
        .set(window_plugin)
        .set(logging_plugin)
        .set(render_plugin)
}

/// Spawns the default 2D camera flagged as the UI camera. Register on `Startup`.
pub fn setup_camera(mut commands: Commands) {
    debug!("setup_camera: spawning default Camera2d");
    commands.spawn((
        Camera2d,
        IsDefaultUiCamera,
    ));
}

/// Maximizes the primary window. Desktop-only — `set_maximized` is unsupported
/// on mobile winit backends and may panic. Register on `Startup`, gated by the
/// same `cfg` so it is omitted entirely on Android/iOS builds.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub fn maximize_window(mut windows: Query<&mut Window>) {
    debug!("maximize_window: maximizing primary window");
    if let Ok(mut window) = windows.single_mut() {
        window.set_maximized(true);
    }
}
