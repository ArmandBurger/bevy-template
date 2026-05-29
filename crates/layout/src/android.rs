//! Android-specific inbound JNI bridge.
//!
//! `MainActivity` forwards Android `Configuration` changes (rotation,
//! density, font scale, locale direction, night-mode toggle) and display
//! cutout geometry to native through two `nativeOnX` callbacks. Each
//! callback stores raw values into atomics and flips a dirty flag; per-frame
//! drain systems mirror them into [`DisplayConfig`] / [`EdgeCutouts`] and
//! emit the matching Messages.
//!
//! Mirrors the pattern used by `crates/insets/src/android.rs` and
//! `crates/lifecycle/src/android.rs`.

use std::os::raw::{c_int, c_void};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::cutouts::{CutoutEdge, EdgeCutouts};
use crate::density::DensityBucket;
use crate::direction::LayoutDirection;
use crate::display_config::DisplayConfig;
use crate::layout::Layout;
use crate::messages::{
    CutoutsChanged, DarkModeChanged, DensityChanged, FontScaleChanged, LayoutChanged,
    LayoutDirectionChanged,
};

static RAW_DENSITY_DPI: AtomicI32 = AtomicI32::new(160);
static RAW_FONT_SCALE_X100: AtomicI32 = AtomicI32::new(100);
static RAW_DARK_MODE: AtomicI32 = AtomicI32::new(0);
static RAW_LAYOUT_DIRECTION: AtomicI32 = AtomicI32::new(0);
static CONFIGURATION_DIRTY: AtomicBool = AtomicBool::new(false);

static RAW_CUTOUT_TOP: AtomicI32 = AtomicI32::new(0);
static RAW_CUTOUT_BOTTOM: AtomicI32 = AtomicI32::new(0);
static RAW_CUTOUT_LEFT: AtomicI32 = AtomicI32::new(0);
static RAW_CUTOUT_RIGHT: AtomicI32 = AtomicI32::new(0);
static CUTOUT_DIRTY: AtomicBool = AtomicBool::new(false);

/// JNI entry point invoked from `MainActivity.onConfigurationChanged`.
///
/// `font_scale_x100` is `Configuration.fontScale * 100` rounded to an
/// `int` so we can use `AtomicI32` instead of bit-tricking an
/// `AtomicU32` for a single float. The drain system divides by 100.0.
///
/// `dark_mode` is `1` when `(uiMode & UI_MODE_NIGHT_MASK) ==
/// UI_MODE_NIGHT_YES`, `0` otherwise. `layout_direction` is `0` for
/// LTR and `1` for RTL.
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_MainActivity_nativeOnConfigurationChanged(
    _env: *mut c_void,
    _class: *mut c_void,
    density_dpi: c_int,
    font_scale_x100: c_int,
    dark_mode: c_int,
    layout_direction: c_int,
) {
    RAW_DENSITY_DPI.store(density_dpi, Ordering::Relaxed);
    RAW_FONT_SCALE_X100.store(font_scale_x100, Ordering::Relaxed);
    RAW_DARK_MODE.store(dark_mode, Ordering::Relaxed);
    RAW_LAYOUT_DIRECTION.store(layout_direction, Ordering::Relaxed);
    CONFIGURATION_DIRTY.store(true, Ordering::Release);
}

/// JNI entry point invoked from `MainActivity.onAttachedToWindow` after the
/// window has measured its `WindowInsets`. Raw values are pixel insets from
/// `DisplayCutout.getSafeInset*`; the drain converts to logical pixels
/// using the primary window's scale factor.
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_MainActivity_nativeOnCutoutsChanged(
    _env: *mut c_void,
    _class: *mut c_void,
    top: c_int,
    bottom: c_int,
    left: c_int,
    right: c_int,
) {
    RAW_CUTOUT_TOP.store(top, Ordering::Relaxed);
    RAW_CUTOUT_BOTTOM.store(bottom, Ordering::Relaxed);
    RAW_CUTOUT_LEFT.store(left, Ordering::Relaxed);
    RAW_CUTOUT_RIGHT.store(right, Ordering::Relaxed);
    CUTOUT_DIRTY.store(true, Ordering::Release);
}

/// Per-frame Bevy system. Cheap when nothing changed (one acquire-swap on
/// `CONFIGURATION_DIRTY` and immediate return).
pub fn drain_configuration(
    mut layout: ResMut<Layout>,
    mut display_config: ResMut<DisplayConfig>,
    mut density_writer: MessageWriter<DensityChanged>,
    mut dark_mode_writer: MessageWriter<DarkModeChanged>,
    mut font_scale_writer: MessageWriter<FontScaleChanged>,
    mut direction_writer: MessageWriter<LayoutDirectionChanged>,
    mut layout_changed_writer: MessageWriter<LayoutChanged>,
) {
    trace!("layout::android::drain_configuration");
    if !CONFIGURATION_DIRTY.swap(false, Ordering::Acquire) {
        return;
    }

    let density_dpi = RAW_DENSITY_DPI.load(Ordering::Relaxed);
    let font_scale_x100 = RAW_FONT_SCALE_X100.load(Ordering::Relaxed);
    let dark_mode = RAW_DARK_MODE.load(Ordering::Relaxed) != 0;
    let layout_direction = if RAW_LAYOUT_DIRECTION.load(Ordering::Relaxed) == 0 {
        LayoutDirection::LeftToRight
    } else {
        LayoutDirection::RightToLeft
    };

    let density_bucket = DensityBucket::from_dpi(density_dpi);
    let font_scale = font_scale_x100 as f32 / 100.0;

    debug!(
        "layout::android::drain_configuration — density_dpi={density_dpi} \
         font_scale={font_scale:.2} dark_mode={dark_mode} \
         layout_direction={layout_direction:?}"
    );

    let mut aggregate_changed = false;

    if density_bucket != display_config.density_bucket {
        let previous = display_config.density_bucket;
        display_config.density_bucket = density_bucket;
        density_writer.write(DensityChanged {
            previous,
            current: density_bucket,
        });
        aggregate_changed = true;
    }

    if dark_mode != display_config.dark_mode {
        let previous = display_config.dark_mode;
        display_config.dark_mode = dark_mode;
        dark_mode_writer.write(DarkModeChanged {
            previous,
            current: dark_mode,
        });
        aggregate_changed = true;
    }

    if (font_scale - display_config.font_scale).abs() > f32::EPSILON {
        let previous = display_config.font_scale;
        display_config.font_scale = font_scale;
        font_scale_writer.write(FontScaleChanged {
            previous,
            current: font_scale,
        });
        aggregate_changed = true;
    }

    if layout_direction != display_config.layout_direction {
        let previous = display_config.layout_direction;
        display_config.layout_direction = layout_direction;
        direction_writer.write(LayoutDirectionChanged {
            previous,
            current: layout_direction,
        });
        aggregate_changed = true;
    }

    if aggregate_changed {
        layout.set_changed_flag();
        layout_changed_writer.write(LayoutChanged {
            layout: layout.clone(),
        });
    }
}

/// Per-frame Bevy system: drain the cutout atomics. Requires the primary
/// window for pixel → logical-px conversion (same pattern as insets).
pub fn drain_cutouts(
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    mut layout: ResMut<Layout>,
    mut cutouts: ResMut<EdgeCutouts>,
    mut cutouts_writer: MessageWriter<CutoutsChanged>,
    mut layout_changed_writer: MessageWriter<LayoutChanged>,
) {
    trace!("layout::android::drain_cutouts");
    let Some(window) = window.as_deref() else {
        return;
    };
    if !CUTOUT_DIRTY.swap(false, Ordering::Acquire) {
        return;
    }

    let scale_factor = window.resolution.scale_factor();
    let next = EdgeCutouts {
        top: CutoutEdge::from_thickness(
            RAW_CUTOUT_TOP.load(Ordering::Relaxed) as f32 / scale_factor,
        ),
        bottom: CutoutEdge::from_thickness(
            RAW_CUTOUT_BOTTOM.load(Ordering::Relaxed) as f32 / scale_factor,
        ),
        left: CutoutEdge::from_thickness(
            RAW_CUTOUT_LEFT.load(Ordering::Relaxed) as f32 / scale_factor,
        ),
        right: CutoutEdge::from_thickness(
            RAW_CUTOUT_RIGHT.load(Ordering::Relaxed) as f32 / scale_factor,
        ),
    };

    if next == *cutouts {
        return;
    }

    debug!("layout::android::drain_cutouts — applying {next:?}");
    let previous = *cutouts;
    *cutouts = next;
    cutouts_writer.write(CutoutsChanged {
        previous,
        current: next,
    });
    layout.set_changed_flag();
    layout_changed_writer.write(LayoutChanged {
        layout: layout.clone(),
    });
}
