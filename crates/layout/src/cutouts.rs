//! `EdgeCutouts` resource — per-edge cutout topology (notches, punch-holes,
//! waterfall displays).
//!
//! ## Boundary with `crates/insets`
//!
//! `SafeAreaInsets` (in `crates/insets`) reports **padding values** — the
//! logical-pixel inset a layout must apply per edge to avoid all
//! obstructions (system bars *and* cutouts unioned together). Most UI work
//! only needs that.
//!
//! `EdgeCutouts` (here) reports **shape facts** — which edges are
//! physically obstructed by a hardware cutout and the thickness of that
//! obstruction. Use it when rendering decoration that needs to be aware
//! of cutout topology (rounded-corner masks, gradient bleeds that should
//! avoid a notch, debug overlays).
//!
//! Both resources are derived from the same Android `WindowInsets` /
//! `DisplayCutout` APIs, but the two crates source them independently —
//! neither reads from the other.

use bevy::prelude::*;

/// One edge of the display: whether a cutout obstructs it and how thick
/// the obstruction is in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CutoutEdge {
    /// `true` when a hardware cutout intrudes on this edge.
    pub present: bool,
    /// Thickness of the cutout obstruction in logical pixels (`0.0` when
    /// `present` is `false`).
    pub thickness_logical_px: f32,
}

impl CutoutEdge {
    pub fn from_thickness(thickness_logical_px: f32) -> Self {
        Self {
            present: thickness_logical_px > 0.0,
            thickness_logical_px,
        }
    }
}

/// Queryable resource holding per-edge cutout topology for the primary
/// display.
///
/// All four edges default to a zero-thickness, not-present `CutoutEdge`.
/// Desktop/iOS builds leave it at default; Android populates it from
/// `WindowInsets.getDisplayCutout()` via JNI.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct EdgeCutouts {
    pub top: CutoutEdge,
    pub bottom: CutoutEdge,
    pub left: CutoutEdge,
    pub right: CutoutEdge,
}

impl EdgeCutouts {
    /// `true` if any edge has a cutout.
    pub fn any_present(&self) -> bool {
        self.top.present
            || self.bottom.present
            || self.left.present
            || self.right.present
    }
}
