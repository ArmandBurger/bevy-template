//! Fine-grained layout-change Messages. Each dimension that can shift at
//! runtime emits its own `Message` so consumers can `MessageReader<T>`
//! exactly the signal they care about.
//!
//! [`LayoutChanged`] is an aggregate Message that fires whenever *any* of
//! the per-dimension Messages also fired in the same frame. Use it for
//! "rerun everything responsive" handlers; use the per-dimension Messages
//! for targeted responses.

use bevy::prelude::*;

use crate::breakpoint::Breakpoint;
use crate::cutouts::EdgeCutouts;
use crate::density::DensityBucket;
use crate::direction::LayoutDirection;
use crate::layout::Layout;
use crate::orientation::Orientation;

#[derive(Message, Debug, Clone, Copy)]
pub struct BreakpointChanged {
    pub previous: Breakpoint,
    pub current: Breakpoint,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct OrientationChanged {
    pub previous: Orientation,
    pub current: Orientation,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct DensityChanged {
    pub previous: DensityBucket,
    pub current: DensityBucket,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct DarkModeChanged {
    pub previous: bool,
    pub current: bool,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct FontScaleChanged {
    pub previous: f32,
    pub current: f32,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct LayoutDirectionChanged {
    pub previous: LayoutDirection,
    pub current: LayoutDirection,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct CutoutsChanged {
    pub previous: EdgeCutouts,
    pub current: EdgeCutouts,
}

/// Aggregate Message — fired whenever any per-dimension Message fired on
/// the same frame. Carries a snapshot of the post-change [`Layout`] so a
/// single handler can rerun all responsive logic without joining multiple
/// `MessageReader`s.
#[derive(Message, Debug, Clone)]
pub struct LayoutChanged {
    pub layout: Layout,
}
