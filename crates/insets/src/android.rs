//! Android-specific inset producer. Receives raw px values from
//! `MainActivity.OnApplyWindowInsetsListener` via JNI, stores them in
//! static `AtomicI32`s plus an `AtomicBool` dirty flag, and mirrors them
//! into `Res<SafeAreaInsets>` once per frame via the `sync_insets`
//! system. Pixel → logical px conversion happens here using the primary
//! window's scale factor.

use std::os::raw::{c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::SafeAreaInsets;

static RAW_TOP: AtomicI32 = AtomicI32::new(0);
static RAW_BOTTOM: AtomicI32 = AtomicI32::new(0);
static RAW_LEFT: AtomicI32 = AtomicI32::new(0);
static RAW_RIGHT: AtomicI32 = AtomicI32::new(0);
static DIRTY: AtomicBool = AtomicBool::new(false);

/// JNI entry point invoked from `MainActivity.OnApplyWindowInsetsListener`
/// on the Android UI thread. The JNI ABI passes `JNIEnv*` and a `jobject`
/// (the class reference) as the first two implicit args; they are typed
/// as `*mut c_void` because they are never dereferenced.
///
/// The four `AtomicI32` stores use `Relaxed` ordering; the trailing
/// `Release` store on `DIRTY` publishes them to the game thread (which
/// performs an `Acquire`-swap on `DIRTY` before reading the values).
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_MainActivity_nativeOnInsetsChanged(
    _env: *mut c_void,
    _class: *mut c_void,
    top: c_int,
    bottom: c_int,
    left: c_int,
    right: c_int,
) {
    RAW_TOP.store(top, Ordering::Relaxed);
    RAW_BOTTOM.store(bottom, Ordering::Relaxed);
    RAW_LEFT.store(left, Ordering::Relaxed);
    RAW_RIGHT.store(right, Ordering::Relaxed);
    DIRTY.store(true, Ordering::Release);
}

/// Per-frame Bevy system. Cheap when nothing changed (one window query
/// + one acquire-swap on `DIRTY` and immediate return).
pub fn sync_insets(
    mut insets: ResMut<SafeAreaInsets>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
) {
    trace!("InsetsPlugin::sync_insets");
    let Some(window) = window.as_deref() else {
        return;
    };

    if !DIRTY.swap(false, Ordering::Acquire) {
        return;
    }

    let scale_factor = window.resolution.scale_factor();
    let next = SafeAreaInsets {
        top: RAW_TOP.load(Ordering::Relaxed) as f32 / scale_factor,
        bottom: RAW_BOTTOM.load(Ordering::Relaxed) as f32 / scale_factor,
        left: RAW_LEFT.load(Ordering::Relaxed) as f32 / scale_factor,
        right: RAW_RIGHT.load(Ordering::Relaxed) as f32 / scale_factor,
    };

    debug!("InsetsPlugin::sync_insets — applying {next:?}");
    insets.set_if_neq(next);
}
