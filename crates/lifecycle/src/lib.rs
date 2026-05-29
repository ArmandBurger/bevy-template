//! # __APP_DISPLAY_NAME__ Lifecycle
//!
//! Producer of three Bevy messages that give the app first-class
//! handling of Android lifecycle and the OS back button:
//!
//! - [`AppLifecycleEvent`] — `Foregrounded` / `Backgrounded` /
//!   `Destroying`, translated from Bevy's `AppLifecycle` (no JNI).
//! - [`BackPressed`] — the OS back button (Android: JNI; elsewhere
//!   never fires).
//! - [`LowMemory`] — `onTrimMemory`/`onLowMemory` (Android: JNI).
//!
//! The crate owns zero policy; consumers (the back-navigation and
//! autosave/timer systems in `__APP_CRATE_NAME__-views`) interpret these events.

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod noop;

mod events;

use bevy::prelude::*;

#[cfg(target_os = "android")]
pub use android::AndroidBackground;
#[cfg(not(target_os = "android"))]
pub use noop::AndroidBackground;

#[derive(Message, Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppLifecycleEvent {
    Foregrounded,
    Backgrounded,
    Destroying,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct BackPressed;

#[derive(Message, Debug, Clone, Copy)]
pub struct LowMemory;

pub struct LifecyclePlugin;

impl Plugin for LifecyclePlugin {
    fn build(&self, app: &mut App) {
        debug!("LifecyclePlugin::build");
        app.add_message::<AppLifecycleEvent>()
            .add_message::<BackPressed>()
            .add_message::<LowMemory>()
            .add_systems(
                Update,
                (events::translate_lifecycle, events::translate_destroy),
            );

        #[cfg(target_os = "android")]
        app.add_systems(
            Update,
            (android::drain_back, android::drain_low_memory),
        );
    }
}
