//! Shared markers that suppress a widget's default click feedback.
//! Attach to a widget's root entity to opt out of the auto-emitted
//! `SoundEvent(Sfx::ButtonTap)` and/or `HapticEvent(HapticPattern::UiTap)`.

use bevy::prelude::*;

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SuppressClickSound;

#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SuppressClickHaptic;
