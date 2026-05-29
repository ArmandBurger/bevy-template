//! Filter `Pointer<Click>` events that are actually drag-releases.
//!
//! Bevy 0.18 picking emits `Click` on every press-release where the
//! pointer was over a previously-pressed entity, regardless of whether
//! a drag occurred in between. On touch displays this means a flick
//! scroll fires both `Drag` and `Click`, causing widgets inside
//! scrollable areas to react to flick gestures. Two guards are
//! offered: a duration check (`is_tap`) for press-and-hold style
//! drags, and a combined duration + drag-distance check
//! (`is_tap_in_place`) for fast flicks that defeat the duration
//! check.

use bevy::picking::events::{Click, Pointer, PointerState};
use bevy::picking::pointer::PointerButton;
use core::time::Duration;

pub const MAX_CLICK_DURATION: Duration = Duration::from_millis(150);

/// Logical-pixel slop allowed between press and release before a
/// click is reclassified as a drag-release. Matches the iOS/Android
/// touch-slop convention.
pub const MAX_TAP_DRIFT_PX: f32 = 8.0;

pub trait ClickGuard {
    /// True when the press-release is short enough to be a tap rather
    /// than the tail of a drag.
    fn is_tap(&self) -> bool;

    /// True when the press-release is both short (<= `MAX_CLICK_DURATION`)
    /// and the pointer stayed within `MAX_TAP_DRIFT_PX` of its press
    /// position. Use inside scrollable areas where a fast flick can
    /// defeat the duration check alone.
    fn is_tap_in_place(&self, pointer_state: &PointerState) -> bool;
}

impl ClickGuard for Pointer<Click> {
    fn is_tap(&self) -> bool {
        self.duration <= MAX_CLICK_DURATION
    }

    fn is_tap_in_place(&self, pointer_state: &PointerState) -> bool {
        if !self.is_tap() {
            return false;
        }

        let max_drift_squared = MAX_TAP_DRIFT_PX * MAX_TAP_DRIFT_PX;
        for button in PointerButton::iter() {
            let Some(state) = pointer_state.get(self.pointer_id, button) else {
                continue;
            };

            for drag in state.dragging.values() {
                if (drag.latest_pos - drag.start_pos).length_squared() > max_drift_squared {
                    return false;
                }
            }
        }

        true
    }
}
