//! # __APP_DISPLAY_NAME__ Haptics
//!
//! Mobile vibration feedback. The Bevy-facing surface is the
//! [`HapticEvent`] message — callers fire and forget, with no
//! `cfg(target_os)` dancing of their own. The engine implementation
//! is selected at compile time:
//!
//! - **Android, iOS**: a dedicated worker thread holds the
//!   platform-native state (JVM attachment for Android, UIKit
//!   handle for iOS) and dispatches coalesced bursts.
//! - **Linux, Windows, macOS**: a zero-sized no-op engine — no
//!   thread, no allocations, `try_fire` compiles to nothing.
//!
//! Web (`wasm32`) is intentionally unsupported and rejected at
//! compile time; haptics on the web would need a non-threaded
//! backend tied to `navigator.vibrate()`, which is out of scope.

#[cfg(target_arch = "wasm32")]
compile_error!(
    "__APP_CRATE_NAME__-haptics does not support wasm32. Haptics ship on Android, iOS, Linux, Windows, and macOS."
);

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;
mod engine;
mod event;
mod pattern;
mod priority;

pub use event::HapticEvent;
pub use pattern::HapticPattern;

use bevy::prelude::*;

use crate::engine::HapticEngineHandle;

pub struct HapticsPlugin;

impl Plugin for HapticsPlugin {
    fn build(&self, app: &mut App) {
        // Stays ungated: haptic events fire from any AppState (cell selection, button taps, dialog confirmations).
        app.add_message::<HapticEvent>()
            .insert_resource(HapticEngineHandle::start())
            .add_systems(Update, HapticEvent::dispatch);
    }
}
