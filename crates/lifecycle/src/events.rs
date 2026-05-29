//! Platform-agnostic lifecycle translation. Bevy's `AppLifecycle` is a
//! 5-variant state machine driven by `bevy_winit` from
//! `android-activity`'s Pause/Resume; consumers only care about three
//! semantic moments. This module collapses the former into the latter,
//! de-duplicating the `WillSuspend`→`Suspended` (and
//! `WillResume`→`Running`) double-signal winit reports per real
//! transition.

use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowDestroyed};

use crate::AppLifecycleEvent;

pub(crate) fn translate_lifecycle(
    mut incoming: MessageReader<AppLifecycle>,
    mut outgoing: MessageWriter<AppLifecycleEvent>,
    mut last: Local<Option<AppLifecycleEvent>>,
) {
    for event in incoming.read() {
        let mapped = match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => {
                Some(AppLifecycleEvent::Backgrounded)
            }
            AppLifecycle::WillResume | AppLifecycle::Running => {
                Some(AppLifecycleEvent::Foregrounded)
            }
            AppLifecycle::Idle => None,
        };

        if let Some(mapped) = mapped {
            if *last != Some(mapped) {
                *last = Some(mapped);
                debug!("translate_lifecycle: emitting {mapped:?}");
                outgoing.write(mapped);
            }
        }
    }
}

pub(crate) fn translate_destroy(
    mut destroyed: MessageReader<WindowDestroyed>,
    mut outgoing: MessageWriter<AppLifecycleEvent>,
) {
    if destroyed.read().next().is_some() {
        debug!("translate_destroy: emitting Destroying");
        outgoing.write(AppLifecycleEvent::Destroying);
    }
}
