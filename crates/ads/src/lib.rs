//! # __APP_DISPLAY_NAME__ Ads
//!
//! Google AdMob foundation for banner / interstitial / rewarded ads.
//! Two Bevy `Message` types form the public surface:
//!
//! - [`AdsRequest`] — write into `MessageWriter<AdsRequest>` to load,
//!   show, or hide an ad. Lands on the Android side via JNI.
//! - [`AdEvent`] — subscribe via `MessageReader<AdEvent>` to observe
//!   ad lifecycle events (loaded, shown, dismissed, rewarded, etc.).
//!
//! On non-Android targets all requests silently drop and no events
//! ever fire. This is a no-op stub that exists to keep consumer code
//! buildable on desktop and iOS.

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod noop;

mod event;
mod request;

use bevy::prelude::*;

pub use event::AdEvent;
pub use request::AdsRequest;

pub struct AdsPlugin;

impl Plugin for AdsPlugin {
    fn build(&self, app: &mut App) {
        debug!("AdsPlugin::build");
        app.add_message::<AdsRequest>()
            .add_message::<AdEvent>()
            .add_systems(
                Update,
                (
                    AdsRequest::dispatch_requests,
                    AdEvent::dispatch_events,
                ),
            );
    }
}
