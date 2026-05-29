//! # __APP_DISPLAY_NAME__ Assets
//!
//! Path constants and embedded byte slices for every asset the app
//! ships with. The actual files live at the workspace root in
//! `assets/`; this crate exposes their paths as `&'static str`
//! relative to that root, plus the launcher icon as a static
//! `&[u8]` for direct embedding.
//!
//! A build script (`build.rs`) reads each path-constant module at
//! build time and asserts every referenced file exists on disk —
//! a missing asset fails the build instead of surfacing as a
//! runtime "asset not found" warning.

pub mod brand; // MANIFEST: subsystem=publisher
pub mod home_cards;
pub mod icons;
pub mod policy;
pub mod sfx;
pub mod window;
