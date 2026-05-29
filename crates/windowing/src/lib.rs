//! # __APP_DISPLAY_NAME__ Windowing
//!
//! Desktop-only window customization. Today this applies the launcher icon to
//! every winit window once the backend has created them. The crate is
//! structured around a [`WindowCustomizer`] marker component so future
//! window-level customizations (icon overlays, captions, decorations) can
//! attach to the same entity without growing the system surface.
//!
//! Mobile platforms manage their app icon through the Android/iOS launcher
//! manifest, not winit, so this crate refuses to compile for those targets.

#[cfg(any(target_os = "android", target_os = "ios"))]
compile_error!("__APP_CRATE_NAME__-windowing is desktop-only; do not depend on it from android/ios builds");

use bevy::{
    ecs::system::NonSendMarker,
    prelude::*,
    winit::{WINIT_WINDOWS, WinitWindows},
};
use winit::window::Icon;

pub struct WindowingPlugin;

impl Plugin for WindowingPlugin {
    fn build(&self, app: &mut App) {
        // Stays ungated: desktop-only window-init hook. Re-runs are inexpensive query no-ops; not state-driven.
        app.add_systems(Startup, WindowCustomizer::spawn)
            .add_systems(Update, WindowCustomizer::apply_window_icon);
    }
}

/// Marker component for entities that request window-level customization.
/// `WindowingPlugin` spawns one on `Startup`; the icon-application system
/// despawns it once the icon has been applied so the system becomes a
/// no-op on subsequent frames without any manual `Local<bool>` guard.
#[derive(Component, Default)]
pub struct WindowCustomizer;

impl WindowCustomizer {
    fn spawn(mut commands: Commands) {
        debug!("WindowCustomizer::spawn_window_customizer: queueing window customization request");
        commands.spawn(WindowCustomizer);
    }

    /// Applies the launcher icon to every winit window. The `NonSendMarker`
    /// parameter forces this system onto the main thread, which is mandatory
    /// because `WINIT_WINDOWS` is a thread-local owned by winit's event loop.
    fn apply_window_icon(
        _marker: NonSendMarker,
        pending: Query<Entity, With<WindowCustomizer>>,
        mut commands: Commands,
    ) {
        trace!("WindowCustomizer::apply_window_icon");
        if pending.is_empty() {
            return;
        }

        let applied = WINIT_WINDOWS.with_borrow(Self::apply_icon_to_winit_windows);
        if !applied {
            return;
        }

        for entity in pending.iter() {
            commands.entity(entity).despawn();
        }
    }

    /// Decodes the launcher PNG and applies it to every live winit window.
    /// Returns `true` when the icon was successfully applied; `false` if winit
    /// has not yet created any windows (caller should retry on a later frame)
    /// or if decoding/icon construction failed (caller leaves the marker entity
    /// alive but the warnings have already been logged).
    fn apply_icon_to_winit_windows(winit_windows: &WinitWindows) -> bool {
        if winit_windows.windows.is_empty() {
            return false;
        }

        debug!(
            "WindowCustomizer::apply_icon_to_winit_windows: applying launcher icon to {} window(s)",
            winit_windows.windows.len()
        );

        let decoded = match image::load_from_memory(__APP_CRATE_NAME_SNAKE___assets::window::LAUNCHER_ICON_64) {
            Ok(decoded) => decoded.into_rgba8(),
            Err(error) => {
                warn!("Failed to decode window icon: {error}");
                return false;
            }
        };

        let (width, height) = decoded.dimensions();
        let rgba = decoded.into_raw();
        let icon = match Icon::from_rgba(rgba, width, height) {
            Ok(icon) => icon,
            Err(error) => {
                warn!("Failed to create window icon: {error}");
                return false;
            }
        };

        for window in winit_windows.windows.values() {
            window.set_window_icon(Some(icon.clone()));
        }

        true
    }
}
