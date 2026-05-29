//! # Asset Cache
//!
//! Preemptive asset loading and handle retention. The [`AssetCachePlugin`]
//! eagerly loads icons and sounds at startup so they're ready before the first
//! view that needs them is entered. Handles are kept alive in the
//! [`AssetCache`] resource — as long as the resource exists, the underlying
//! assets won't be unloaded by Bevy's reference-counted asset system.
//!
//! Fonts are intentionally not cached here. Drop your own TTF/OTF into
//! `assets/fonts/` and load it via `asset_server.load("fonts/your-font.ttf")`
//! in your view code; out of the box, `TextFont` falls back to Bevy's built-in
//! font.
//!
//! ## Usage
//!
//! ```rust,ignore
//! fn my_system(cache: Res<AssetCache>) {
//!     let icon = cache.icons.placeholder.clone();
//! }
//! ```
//!
//! ## What's loaded
//!
//! Out of the box the cache loads a single placeholder for each asset category
//! (icon, sound). Replace the placeholder constants in
//! `<crate>-assets/src/{icons,sfx}.rs` and the corresponding fields in
//! `<crate>-asset-cache/src/{icon,sound}.rs` with your project's real
//! assets once you have them.

pub mod icon;
pub mod sound;

pub use icon::IconCache;
pub use sound::SoundCache;

use bevy::prelude::*;

pub mod paths {
    pub use __APP_CRATE_NAME_SNAKE___assets::*;
}

pub struct AssetCachePlugin;

impl Plugin for AssetCachePlugin {
    fn build(&self, app: &mut App) {
        let asset_server = app.world().resource::<AssetServer>().clone();
        app.insert_resource(AssetCache::load(&asset_server));
    }
}

#[derive(Resource)]
pub struct AssetCache {
    pub icons: IconCache,
    pub sounds: SoundCache,
}

impl AssetCache {
    fn load(asset_server: &AssetServer) -> Self {
        Self {
            icons: IconCache::load(asset_server),
            sounds: SoundCache::load(asset_server),
        }
    }
}
