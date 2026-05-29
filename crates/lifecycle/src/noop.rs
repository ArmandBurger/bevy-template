//! Non-Android fallback. `translate_lifecycle`/`translate_destroy` in
//! `events.rs` still run (desktop Bevy emits `AppLifecycle` on
//! minimise/focus); only `AndroidBackground` and the JNI producers are
//! Android-specific. On desktop/iOS there is no Activity to background,
//! so `move_to_back` is a no-op.

pub struct AndroidBackground;

impl AndroidBackground {
    pub fn move_to_back() {
        // No Android activity to background on desktop/iOS.
    }
}
