//! `AdEvent` — Java-to-Bevy ad lifecycle messages. The JNI callback
//! in `android.rs` pushes events into the static `EVENT_QUEUE`; the
//! `dispatch_events` system drains the queue once per `Update` frame
//! and emits each as a Bevy message.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use bevy::prelude::*;

// Ad-kind codes. Must match the matching `public static final int`
// constants in `AdsManager.java`.
pub(crate) const AD_KIND_BANNER: i32 = 0;
pub(crate) const AD_KIND_INTERSTITIAL: i32 = 1;
pub(crate) const AD_KIND_REWARDED: i32 = 2;

// Event codes. Must match the matching `public static final int`
// constants in `AdsManager.java`.
pub(crate) const EVENT_LOADED: i32 = 0;
pub(crate) const EVENT_FAILED_TO_LOAD: i32 = 1;
pub(crate) const EVENT_SHOWN: i32 = 2;
pub(crate) const EVENT_DISMISSED: i32 = 3;
pub(crate) const EVENT_IMPRESSION: i32 = 4;
pub(crate) const EVENT_CLICKED: i32 = 5;
pub(crate) const EVENT_REWARDED_EARNED: i32 = 6;
pub(crate) const EVENT_SDK_INITIALIZED: i32 = 7;
pub(crate) const EVENT_BANNER_HIDDEN: i32 = 8;

/// Newtype around the shared event queue. The only access path is
/// `lock_recovering`, which silently recovers from a poisoned mutex
/// instead of returning `Err`. A `Mutex::lock()` returning `Err` once
/// is sticky — every subsequent `lock()` returns `Err` forever — so
/// falling through on poison would silently drop every ad lifecycle
/// event for the rest of the session (rewarded hints never pay out,
/// interstitial dismiss events never land, etc.) with no log surface.
pub(crate) struct EventQueue(Mutex<Vec<AdEvent>>);

impl EventQueue {
    const fn new() -> Self {
        Self(Mutex::new(Vec::new()))
    }

    /// Lock the queue, recovering the inner `Vec` if the mutex was
    /// poisoned by a prior panic. Warns at most once per process so
    /// the recovery is observable in logs but doesn't spam if poison
    /// recurs.
    pub(crate) fn lock_recovering(&self) -> MutexGuard<'_, Vec<AdEvent>> {
        match self.0.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                static POISON_LOGGED: AtomicBool = AtomicBool::new(false);
                if !POISON_LOGGED.swap(true, Ordering::Relaxed) {
                    warn!(
                        "EVENT_QUEUE poisoned by a prior panic — recovering the inner queue so ad lifecycle events continue to flow. Subsequent poisons will be silently recovered without logging."
                    );
                }
                poisoned.into_inner()
            }
        }
    }
}

pub(crate) static EVENT_QUEUE: EventQueue = EventQueue::new();

#[derive(Message, Debug, Clone)]
pub enum AdEvent {
    SdkInitialized,
    BannerLoaded,
    BannerFailedToLoad { code: i64 },
    BannerImpression,
    BannerClicked,
    BannerHidden,
    InterstitialLoaded,
    InterstitialFailedToLoad { code: i64 },
    InterstitialShown,
    InterstitialDismissed,
    InterstitialImpression,
    InterstitialClicked,
    RewardedLoaded,
    RewardedFailedToLoad { code: i64 },
    RewardedShown,
    RewardedDismissed,
    RewardedImpression,
    RewardedEarned { amount: i64, currency: String },
}

impl AdEvent {
    /// Pure mapping from the wire-format `(ad_kind, event_code,
    /// extra_long, extra_string)` tuple to the typed variant. Called
    /// from the JNI callback in `android.rs`.
    pub(crate) fn from_native(
        ad_kind: i32,
        event_code: i32,
        extra_long: i64,
        extra_string: Option<String>,
    ) -> Option<Self> {
        match (ad_kind, event_code) {
            (_, EVENT_SDK_INITIALIZED) => Some(Self::SdkInitialized),
            (AD_KIND_BANNER, EVENT_LOADED) => Some(Self::BannerLoaded),
            (AD_KIND_BANNER, EVENT_FAILED_TO_LOAD) => Some(Self::BannerFailedToLoad {
                code: extra_long,
            }),
            (AD_KIND_BANNER, EVENT_IMPRESSION) => Some(Self::BannerImpression),
            (AD_KIND_BANNER, EVENT_CLICKED) => Some(Self::BannerClicked),
            (AD_KIND_BANNER, EVENT_BANNER_HIDDEN) => Some(Self::BannerHidden),
            (AD_KIND_INTERSTITIAL, EVENT_LOADED) => Some(Self::InterstitialLoaded),
            (AD_KIND_INTERSTITIAL, EVENT_FAILED_TO_LOAD) => Some(
                Self::InterstitialFailedToLoad { code: extra_long },
            ),
            (AD_KIND_INTERSTITIAL, EVENT_SHOWN) => Some(Self::InterstitialShown),
            (AD_KIND_INTERSTITIAL, EVENT_DISMISSED) => Some(Self::InterstitialDismissed),
            (AD_KIND_INTERSTITIAL, EVENT_IMPRESSION) => Some(Self::InterstitialImpression),
            (AD_KIND_INTERSTITIAL, EVENT_CLICKED) => Some(Self::InterstitialClicked),
            (AD_KIND_REWARDED, EVENT_LOADED) => Some(Self::RewardedLoaded),
            (AD_KIND_REWARDED, EVENT_FAILED_TO_LOAD) => Some(Self::RewardedFailedToLoad {
                code: extra_long,
            }),
            (AD_KIND_REWARDED, EVENT_SHOWN) => Some(Self::RewardedShown),
            (AD_KIND_REWARDED, EVENT_DISMISSED) => Some(Self::RewardedDismissed),
            (AD_KIND_REWARDED, EVENT_IMPRESSION) => Some(Self::RewardedImpression),
            (AD_KIND_REWARDED, EVENT_REWARDED_EARNED) => Some(Self::RewardedEarned {
                amount: extra_long,
                currency: extra_string.unwrap_or_default(),
            }),
            _ => None,
        }
    }

    pub(crate) fn dispatch_events(mut writer: MessageWriter<AdEvent>) {
        let mut queue = EVENT_QUEUE.lock_recovering();
        for event in queue.drain(..) {
            debug!("AdEvent::dispatch_events: emitting {event:?}");
            writer.write(event);
        }
    }
}
