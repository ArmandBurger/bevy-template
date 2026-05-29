//! Compile-time platform identification.
//!
//! Exposes a [`Platform`] resource that records whether the binary is
//! running on a desktop OS, a mobile OS (iOS / Android), or the web
//! (wasm32). Use it for behaviors the operating system genuinely dictates
//! (safe area insets, haptics, touch target minimums). For viewport-size
//! questions (columns, font scaling, wrap) reach for `__APP_CRATE_NAME_SNAKE___layout::Layout`
//! instead.
//!
//! [`PlatformPlugin`] inserts the resource at app startup; consumers read it
//! via `Res<Platform>`.
//!
//! ## Dev override
//!
//! Desktop builds honour the `__APP_CRATE_NAME_UPPER_SNAKE___PLATFORM` environment variable so you
//! can test mobile layout code without deploying to a device:
//!
//! ```bash
//! __APP_CRATE_NAME_UPPER_SNAKE___PLATFORM=ios cargo run
//! __APP_CRATE_NAME_UPPER_SNAKE___PLATFORM=android cargo run
//! __APP_CRATE_NAME_UPPER_SNAKE___PLATFORM=web cargo run
//! ```
//!
//! Unknown values are ignored and compile-time detection is used.
//!
//! ## Usage
//!
//! ```rust,ignore
//! fn my_system(platform: Res<Platform>) {
//!     if platform.is_mobile() {
//!         // mobile-specific UX
//!     }
//! }
//! ```

use bevy::prelude::*;

pub const PLATFORM_OVERRIDE_ENV: &str = "__APP_CRATE_NAME_UPPER_SNAKE___PLATFORM";

/// Operating system family the binary was compiled for, with a dev override
/// escape hatch.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Desktop,
    Mobile(MobileOs),
    Web,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MobileOs {
    Ios,
    Android,
}

impl Platform {
    /// Compile-time detection. Returns the platform the binary was built for.
    pub const fn compile_time() -> Self {
        #[cfg(target_os = "ios")]
        {
            Platform::Mobile(MobileOs::Ios)
        }
        #[cfg(target_os = "android")]
        {
            Platform::Mobile(MobileOs::Android)
        }
        #[cfg(target_arch = "wasm32")]
        {
            Platform::Web
        }
        #[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
        {
            Platform::Desktop
        }
    }

    /// Detect the platform at startup, consulting the `__APP_CRATE_NAME_UPPER_SNAKE___PLATFORM`
    /// environment variable first so desktop builds can simulate mobile for
    /// UI testing. Falls back to [`Platform::compile_time`] if the override
    /// is unset or unrecognised.
    pub fn detect() -> Self {
        if let Ok(raw) = std::env::var(PLATFORM_OVERRIDE_ENV) {
            let trimmed = raw.trim().to_ascii_lowercase();
            match trimmed.as_str() {
                "desktop" => return Platform::Desktop,
                "ios" => return Platform::Mobile(MobileOs::Ios),
                "android" => return Platform::Mobile(MobileOs::Android),
                "mobile" => return Platform::Mobile(MobileOs::Ios),
                "web" | "wasm" => return Platform::Web,
                _ => {
                    warn!(
                        "Unknown {PLATFORM_OVERRIDE_ENV} value '{raw}', falling back to compile-time platform"
                    );
                }
            }
        }
        Self::compile_time()
    }

    pub const fn is_desktop(self) -> bool {
        matches!(self, Platform::Desktop)
    }

    pub const fn is_mobile(self) -> bool {
        matches!(self, Platform::Mobile(_))
    }

    pub const fn is_web(self) -> bool {
        matches!(self, Platform::Web)
    }

    pub const fn is_ios(self) -> bool {
        matches!(self, Platform::Mobile(MobileOs::Ios))
    }

    pub const fn is_android(self) -> bool {
        matches!(self, Platform::Mobile(MobileOs::Android))
    }

    /// `true` when pointer input is primarily touch: any mobile OS or the
    /// web build (browsers on phones).
    pub const fn is_touch_primary(self) -> bool {
        matches!(self, Platform::Mobile(_) | Platform::Web)
    }
}

/// Plugin that detects the active platform once at startup and inserts the
/// [`Platform`] resource. Add this after the default plugins (so the logger
/// is up) and before any consumer that reads `Res<Platform>`.
pub struct PlatformPlugin;

impl Plugin for PlatformPlugin {
    fn build(&self, app: &mut App) {
        let platform = Platform::detect();
        debug!("PlatformPlugin: detected platform {platform:?}");
        app.insert_resource(platform);
    }
}
