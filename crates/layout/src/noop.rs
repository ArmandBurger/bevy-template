//! Non-Android stand-in for [`android`]. The plugin still wants to
//! register drain systems unconditionally so the Bevy `App` graph stays
//! shape-identical across targets; these are empty bodies that do nothing.
//!
//! [`android`]: crate::android

use bevy::prelude::*;

pub fn drain_configuration() {
    trace!("layout::noop::drain_configuration");
}

pub fn drain_cutouts() {
    trace!("layout::noop::drain_cutouts");
}
