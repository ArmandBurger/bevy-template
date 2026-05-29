//! No-op haptics engine for platforms without vibration support
//! (Linux, Windows, macOS).
//!
//! [`HapticEngineHandle`] is a zero-sized type — it spawns no thread,
//! allocates nothing, and `try_fire` compiles to a no-op. The public
//! API mirrors the threaded engine so the plugin and dispatch system
//! stay identical across all targets.

use bevy::prelude::*;

use crate::HapticPattern;

#[derive(Resource, Clone, Copy, Default)]
pub struct HapticEngineHandle;

impl HapticEngineHandle {
    /// Construct the handle. Returns the zero-sized value with no
    /// side effects — no thread spawn, no allocation.
    pub fn start() -> Self {
        Self
    }

    /// Discard the pattern. Compiles to nothing in optimized builds.
    pub fn try_fire(&self, _pattern: HapticPattern) {}
}
