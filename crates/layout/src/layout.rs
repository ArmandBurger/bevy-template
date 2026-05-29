//! Queryable [`Layout`] resource (window-derived geometry) and the
//! per-frame system that keeps it in sync with the primary window.
//!
//! [`Layout`] is geometry-only — breakpoint, orientation, width, height.
//! System-config facts (density, dark mode, font scale, writing
//! direction) live on the separate [`crate::DisplayConfig`] resource.
//! Cutout topology lives on [`crate::EdgeCutouts`].

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowTheme};

use crate::breakpoint::Breakpoint;
use crate::density::DensityBucket;
use crate::display_config::DisplayConfig;
use crate::messages::{
    BreakpointChanged, DarkModeChanged, DensityChanged, LayoutChanged, OrientationChanged,
};
use crate::orientation::Orientation;

/// Queryable resource holding the current window-derived layout state.
///
/// Updated every frame from the primary window. Use `Res<Layout>` in any
/// system to read the current breakpoint / orientation / size.
///
/// Use [`Layout::just_changed()`] to react exactly once per breakpoint or
/// orientation change — similar to Bevy's `Timer::just_finished()`.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct Layout {
    pub breakpoint: Breakpoint,
    pub orientation: Orientation,
    /// Current window width in logical pixels.
    pub width: f32,
    /// Current window height in logical pixels.
    pub height: f32,
    /// `true` for exactly one frame after the breakpoint or orientation changes.
    changed: bool,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            breakpoint: Breakpoint::Compact,
            orientation: Orientation::Portrait,
            width: 600.0,
            height: 600.0,
            changed: false,
        }
    }
}

impl Layout {
    pub fn is_compact(&self) -> bool {
        self.breakpoint == Breakpoint::Compact
    }

    pub fn is_portrait(&self) -> bool {
        self.orientation == Orientation::Portrait
    }

    pub fn is_landscape(&self) -> bool {
        self.orientation == Orientation::Landscape
    }

    /// Returns `true` if the current breakpoint is `breakpoint` or larger.
    pub fn is_at_least(&self, breakpoint: Breakpoint) -> bool {
        self.breakpoint >= breakpoint
    }

    /// Returns `true` if the current breakpoint is `Expanded` or larger
    /// (i.e. tablet / foldable / desktop sizes).
    pub fn is_at_least_expanded(&self) -> bool {
        self.breakpoint >= Breakpoint::Expanded
    }

    /// Returns `true` if the current breakpoint is `Large` or larger
    /// (i.e. laptop / desktop sizes).
    pub fn is_at_least_large(&self) -> bool {
        self.breakpoint >= Breakpoint::Large
    }

    /// Returns `true` for exactly one frame after the breakpoint or
    /// orientation changed. Cleared automatically on the next frame.
    ///
    /// This is the polling equivalent of the [`LayoutChanged`] Message —
    /// use it in systems that already run every frame but only need to
    /// react once per change.
    pub fn just_changed(&self) -> bool {
        self.changed
    }

    /// Mark `just_changed` for the current frame. Used by platform drain
    /// systems that update sibling resources (`DisplayConfig`,
    /// `EdgeCutouts`) and want consumers polling `Layout::just_changed()`
    /// to react on the same frame.
    pub(crate) fn set_changed_flag(&mut self) {
        self.changed = true;
    }

    /// System: clears the `just_changed` flag from the previous frame.
    /// Guard the write so we don't trigger Bevy's change-detection on
    /// every frame when nothing happened.
    pub fn clear_just_changed(mut layout: ResMut<Layout>) {
        if !layout.changed {
            return;
        }
        debug!("Layout::clear_just_changed");
        layout.changed = false;
    }

    /// System: read the primary window each frame and apply the matching
    /// updates — fine-grained per-dimension Messages plus an aggregate
    /// [`LayoutChanged`] when any threshold is crossed.
    pub fn update_from_window(
        window: Option<Single<&Window, With<PrimaryWindow>>>,
        mut layout: ResMut<Layout>,
        mut display_config: ResMut<DisplayConfig>,
        mut breakpoint_writer: MessageWriter<BreakpointChanged>,
        mut orientation_writer: MessageWriter<OrientationChanged>,
        mut density_writer: MessageWriter<DensityChanged>,
        mut dark_mode_writer: MessageWriter<DarkModeChanged>,
        mut layout_changed_writer: MessageWriter<LayoutChanged>,
    ) {
        trace!("Layout::update_from_window");
        let Some(window) = window else {
            return;
        };
        let measurement = WindowMeasurement::from_window(&window);

        let mut aggregate_changed = false;

        let previous_breakpoint = layout.breakpoint;
        let previous_orientation = layout.orientation;

        if measurement.breakpoint != previous_breakpoint {
            debug!(
                "Layout::update_from_window: breakpoint {:?} → {:?}",
                previous_breakpoint, measurement.breakpoint
            );
            layout.breakpoint = measurement.breakpoint;
            breakpoint_writer.write(BreakpointChanged {
                previous: previous_breakpoint,
                current: measurement.breakpoint,
            });
            aggregate_changed = true;
        }

        if measurement.orientation != previous_orientation {
            debug!(
                "Layout::update_from_window: orientation {:?} → {:?}",
                previous_orientation, measurement.orientation
            );
            layout.orientation = measurement.orientation;
            orientation_writer.write(OrientationChanged {
                previous: previous_orientation,
                current: measurement.orientation,
            });
            aggregate_changed = true;
        }

        if measurement.dimensions_differ_from(&layout) {
            layout.width = measurement.width;
            layout.height = measurement.height;
        }

        let scale_factor_drift =
            (measurement.scale_factor - display_config.scale_factor).abs() > f32::EPSILON;
        if scale_factor_drift {
            display_config.scale_factor = measurement.scale_factor;
            let next_bucket = DensityBucket::from_scale(measurement.scale_factor);
            if next_bucket != display_config.density_bucket {
                debug!(
                    "Layout::update_from_window: density {:?} → {:?}",
                    display_config.density_bucket, next_bucket
                );
                let previous_bucket = display_config.density_bucket;
                display_config.density_bucket = next_bucket;
                density_writer.write(DensityChanged {
                    previous: previous_bucket,
                    current: next_bucket,
                });
                aggregate_changed = true;
            }
        }

        if let Some(theme) = measurement.window_theme {
            let next_dark = matches!(theme, WindowTheme::Dark);
            if next_dark != display_config.dark_mode {
                debug!(
                    "Layout::update_from_window: dark_mode {} → {}",
                    display_config.dark_mode, next_dark
                );
                let previous_dark = display_config.dark_mode;
                display_config.dark_mode = next_dark;
                dark_mode_writer.write(DarkModeChanged {
                    previous: previous_dark,
                    current: next_dark,
                });
                aggregate_changed = true;
            }
        }

        if aggregate_changed {
            layout.changed = true;
            layout_changed_writer.write(LayoutChanged {
                layout: layout.clone(),
            });
        }
    }
}

/// One-frame snapshot of what the primary window currently reports, with
/// the derived breakpoint, orientation, scale factor, and reported theme.
/// Used to compare against the live [`Layout`] / [`DisplayConfig`]
/// resources without repeated reads of the same fields.
struct WindowMeasurement {
    width: f32,
    height: f32,
    breakpoint: Breakpoint,
    orientation: Orientation,
    scale_factor: f32,
    window_theme: Option<WindowTheme>,
}

impl WindowMeasurement {
    fn from_window(window: &Window) -> Self {
        let width = window.resolution.width();
        let height = window.resolution.height();
        Self {
            width,
            height,
            breakpoint: Breakpoint::from_width(width),
            orientation: Orientation::from_dimensions(width, height),
            scale_factor: window.resolution.scale_factor(),
            window_theme: window.window_theme,
        }
    }

    /// `true` if width or height has drifted from the current layout
    /// beyond a half-pixel epsilon (which ignores pure floating-point noise
    /// without missing real sub-pixel resizes).
    fn dimensions_differ_from(&self, layout: &Layout) -> bool {
        (self.width - layout.width).abs() > 0.5 || (self.height - layout.height).abs() > 0.5
    }
}
