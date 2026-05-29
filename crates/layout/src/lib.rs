//! # Layout
//!
//! Responsive layout plugin providing breakpoint detection, system display
//! configuration (density, dark mode, font scale, writing direction),
//! display-cutout topology, and fine-grained Bevy Messages for every
//! dimension that can change at runtime.
//!
//! ## Resources
//!
//! - [`Layout`] — window geometry (breakpoint, orientation, width, height).
//! - [`DisplayConfig`] — system display facts (density bucket, scale
//!   factor, dark mode, font scale, layout direction).
//! - [`EdgeCutouts`] — per-edge cutout topology (notches, punch-holes).
//!
//! ## Messages
//!
//! Per-dimension Messages let consumers filter to the signal they care
//! about: [`BreakpointChanged`], [`OrientationChanged`],
//! [`DensityChanged`], [`DarkModeChanged`], [`FontScaleChanged`],
//! [`LayoutDirectionChanged`], [`CutoutsChanged`]. Each carries
//! `previous` + `current`.
//!
//! [`LayoutChanged`] is an aggregate Message — it fires whenever any
//! per-dimension Message fires in the same frame. Use it for
//! "rerun everything responsive" handlers.
//!
//! ## Usage
//!
//! **Polling (one-shot)** — react only on the frame anything changes:
//! ```rust,ignore
//! fn my_system(layout: Res<Layout>) {
//!     if layout.just_changed() {
//!         // runs once per breakpoint/orientation/density/etc change
//!     }
//! }
//! ```
//!
//! **Polling (continuous)** — read the current state any frame:
//! ```rust,ignore
//! fn my_system(layout: Res<Layout>, display: Res<DisplayConfig>) {
//!     if layout.is_at_least_expanded() && !display.dark_mode {
//!         // tablet-or-larger and in light mode
//!     }
//! }
//! ```
//!
//! **Per-dimension Message** — react only to one signal:
//! ```rust,ignore
//! fn on_orientation_changed(mut reader: MessageReader<OrientationChanged>) {
//!     for change in reader.read() {
//!         // change.previous, change.current
//!     }
//! }
//! ```

pub mod breakpoint;
pub mod cutouts;
pub mod density;
pub mod direction;
pub mod display_config;
pub mod layout;
pub mod messages;
pub mod orientation;

#[cfg(target_os = "android")]
pub mod android;
#[cfg(not(target_os = "android"))]
pub mod noop;

pub use breakpoint::Breakpoint;
pub use cutouts::{CutoutEdge, EdgeCutouts};
pub use density::DensityBucket;
pub use direction::LayoutDirection;
pub use display_config::DisplayConfig;
pub use layout::Layout;
pub use messages::{
    BreakpointChanged, CutoutsChanged, DarkModeChanged, DensityChanged, FontScaleChanged,
    LayoutChanged, LayoutDirectionChanged, OrientationChanged,
};
pub use orientation::Orientation;

#[cfg(target_os = "android")]
use android as platform;
#[cfg(not(target_os = "android"))]
use noop as platform;

use bevy::prelude::*;

/// Plugin that initialises the layout resources + Messages, registers the
/// detection systems, and wires the Android JNI drain systems when
/// targeting Android.
///
/// Register early in the plugin chain so layout data is available to all
/// other plugins.
pub struct LayoutPlugin;

impl Plugin for LayoutPlugin {
    fn build(&self, app: &mut App) {
        debug!("LayoutPlugin::build");
        app.init_resource::<Layout>()
            .init_resource::<DisplayConfig>()
            .init_resource::<EdgeCutouts>()
            .add_message::<BreakpointChanged>()
            .add_message::<OrientationChanged>()
            .add_message::<DensityChanged>()
            .add_message::<DarkModeChanged>()
            .add_message::<FontScaleChanged>()
            .add_message::<LayoutDirectionChanged>()
            .add_message::<CutoutsChanged>()
            .add_message::<LayoutChanged>()
            .add_systems(
                First,
                (
                    Layout::clear_just_changed,
                    Layout::update_from_window,
                    platform::drain_configuration,
                    platform::drain_cutouts,
                )
                    .chain(),
            );
    }
}
