//! Cached icon handles. Each is loaded at its native SVG resolution —
//! the rendering layer scales via `ImageNode` node sizing.
//!
//! The placeholder icon is provided so `cargo check` passes on a fresh clone.
//! Replace with real icon paths once you have production SVG assets, and add
//! the `app_brand` field back (with the `// MANIFEST: subsystem=publisher`
//! marker) if you re-enable the publisher subsystem.

use bevy::prelude::*;

pub struct IconCache {
    pub placeholder: Handle<Image>,
    pub app_brand: Handle<Image>, // MANIFEST: subsystem=publisher
}

impl IconCache {
    pub fn load(asset_server: &AssetServer) -> Self {
        Self {
            placeholder: asset_server.load(__APP_CRATE_NAME_SNAKE___assets::icons::PLACEHOLDER),
            app_brand: asset_server.load(__APP_CRATE_NAME_SNAKE___assets::brand::APP_BRAND), // MANIFEST: subsystem=publisher
        }
    }
}
