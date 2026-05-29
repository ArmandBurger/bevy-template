//! Cross-platform safe-area-inset producer. Owns the `SafeAreaInsets`
//! resource and the platform-specific update path that keeps it
//! synchronised with the host OS.
//!
//! - Android: an `OnApplyWindowInsetsListener` in `MainActivity` pushes
//!   raw px values through `Java_..._nativeOnInsetsChanged`; a per-frame
//!   Update system mirrors them into `Res<SafeAreaInsets>` after pixel
//!   → logical px conversion.
//! - Desktop / iOS / Web: zero-valued resource. The `__APP_CRATE_NAME_UPPER_SNAKE___INSETS`
//!   environment variable, if set, seeds the resource at Startup so UI
//!   work that depends on insets can be developed without a device.

use bevy::prelude::*;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod env_override;

/// Marker for any `Node` whose `padding` field should be kept in sync
/// with `Res<SafeAreaInsets>::ui_rect()`. Attach to view roots, modal
/// scrims, or any absolute-positioned overlay that needs its children
/// to respect the device's safe area.
#[derive(Component)]
pub struct SafeAreaPadded;

#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct SafeAreaInsets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

impl Default for SafeAreaInsets {
    fn default() -> Self {
        Self {
            top: 0.0,
            bottom: 0.0,
            left: 0.0,
            right: 0.0,
        }
    }
}

impl SafeAreaInsets {
    pub fn horizontal(self) -> f32 {
        self.left + self.right
    }

    pub fn vertical(self) -> f32 {
        self.top + self.bottom
    }

    pub fn ui_rect(self) -> UiRect {
        UiRect {
            top: Val::Px(self.top),
            bottom: Val::Px(self.bottom),
            left: Val::Px(self.left),
            right: Val::Px(self.right),
        }
    }
}

pub struct InsetsPlugin;

impl Plugin for InsetsPlugin {
    fn build(&self, app: &mut App) {
        debug!("InsetsPlugin::build");
        app.init_resource::<SafeAreaInsets>()
            .add_systems(Update, SafeAreaPadded::sync_padded_nodes);

        #[cfg(target_os = "android")]
        {
            app.add_systems(Update, android::sync_insets);
        }

        #[cfg(not(target_os = "android"))]
        {
            app.add_systems(Startup, env_override::apply_if_set);
        }
    }
}

impl SafeAreaPadded {
    pub fn sync_padded_nodes(
        insets: Res<SafeAreaInsets>,
        mut padded: Query<&mut Node, With<SafeAreaPadded>>,
    ) {
        if !insets.is_changed() {
            return;
        }

        trace!("SafeAreaPadded::sync_padded_nodes");
        let padding = insets.ui_rect();
        for mut node in padded.iter_mut() {
            if node.padding != padding {
                node.padding = padding;
            }
        }
    }
}
