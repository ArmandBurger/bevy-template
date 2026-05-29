//! # SVG Asset Loader
//!
//! A custom Bevy asset loader that rasterizes `.svg` files into [`Image`] textures.
//! Supports loading at native resolution, a custom resolution, or a scale factor.
//!
//! # Usage
//!
//! Add [`SvgAssetPlugin`] to your Bevy app:
//! ```ignore
//! app.add_plugins(SvgAssetPlugin);
//! ```
//!
//! Load SVGs as images:
//! ```ignore
//! // Native resolution (from SVG viewBox)
//! let icon: Handle<Image> = asset_server.load("icons/my_icon.svg");
//!
//! // Scaled down (blurry at small sizes)
//! let icon_small: Handle<Image> = asset_server.load_with_settings(
//!     "icons/my_icon.svg#small",
//!     |s: &mut SvgLoaderSettings| *s = SvgLoaderSettings::Scale(0.1),
//! );
//!
//! // Exact resolution
//! let icon_hd: Handle<Image> = asset_server.load_with_settings(
//!     "icons/my_icon.svg#hd",
//!     |s: &mut SvgLoaderSettings| *s = SvgLoaderSettings::Resolution { width: 256, height: 256 },
//! );
//! ```
//!
//! [`Image`]: bevy::image::Image

pub mod error;
pub mod loader;
pub mod settings;

pub use error::SvgLoaderError;
pub use loader::SvgAssetLoader;
pub use settings::{SvgLoaderSettings, SvgMutation, SvgSizing};

use bevy::prelude::*;

/// Plugin that registers the SVG asset loader.
pub struct SvgAssetPlugin;

impl Plugin for SvgAssetPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset_loader::<SvgAssetLoader>();
    }
}
