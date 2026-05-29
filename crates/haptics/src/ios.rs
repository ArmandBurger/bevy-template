//! iOS haptics backend — placeholder. iOS supports rich haptics
//! through UIKit's `UIImpactFeedbackGenerator` and Core Haptics, but
//! those calls must originate on the main thread. Wiring that up
//! from the engine's worker thread (likely a `dispatch_async` bounce
//! to the main thread) is a follow-up.
//!
//! For now this stub lets the threaded engine compile and run on
//! iOS without crashing. `fire` is a no-op pending real integration.

use crate::HapticPattern;

pub struct IosBackend;

impl IosBackend {
    pub fn new() -> Result<Self, String> {
        Ok(Self)
    }

    pub fn fire(&mut self, _pattern: HapticPattern) {
        // TODO: bridge to UIImpactFeedbackGenerator via main-thread
        // dispatch.
    }
}
