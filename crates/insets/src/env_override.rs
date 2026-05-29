//! Desktop / iOS / Web inset override. Reads the `__APP_CRATE_NAME_UPPER_SNAKE___INSETS`
//! environment variable at Startup and seeds `Res<SafeAreaInsets>` so
//! UI work that depends on insets can be developed without a device.
//!
//! Format: `top,bottom,left,right` as four non-negative finite numbers
//! in logical pixels. Whitespace around each value is trimmed.
//! Malformed input is logged as a warning and ignored.

use bevy::prelude::*;

use crate::SafeAreaInsets;

pub const INSETS_ENV: &str = "__APP_CRATE_NAME_UPPER_SNAKE___INSETS";

pub fn apply_if_set(mut insets: ResMut<SafeAreaInsets>) {
    debug!("InsetsPlugin::apply_if_set");
    let Ok(raw) = std::env::var(INSETS_ENV) else {
        return;
    };

    match parse(&raw) {
        Some(parsed) => {
            debug!("InsetsPlugin: applying {INSETS_ENV} override {parsed:?}");
            *insets = parsed;
        }
        None => {
            warn!(
                "InsetsPlugin: ignoring malformed {INSETS_ENV}='{raw}' \
                 (expected 'top,bottom,left,right' as four non-negative finite numbers)"
            );
        }
    }
}

fn parse(raw: &str) -> Option<SafeAreaInsets> {
    let parts: Vec<&str> = raw.split(',').map(str::trim).collect();
    if parts.len() != 4 {
        return None;
    }

    let top = parts[0].parse::<f32>().ok()?;
    let bottom = parts[1].parse::<f32>().ok()?;
    let left = parts[2].parse::<f32>().ok()?;
    let right = parts[3].parse::<f32>().ok()?;

    if [top, bottom, left, right]
        .iter()
        .any(|value| *value < 0.0 || !value.is_finite())
    {
        return None;
    }

    Some(SafeAreaInsets {
        top,
        bottom,
        left,
        right,
    })
}
