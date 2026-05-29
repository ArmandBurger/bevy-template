//! `AdsRequest` — Bevy-to-Java commands. The dispatch system reads
//! the message queue once per `Update` frame and forwards each
//! request to the platform backend (Android JNI on Android; silent
//! no-op everywhere else). The Android backend self-guards on whether
//! the `AdsManager` singleton has registered yet, so no resource or
//! readiness gate is needed at this layer.

use bevy::prelude::*;

#[derive(Message, Debug, Clone, Copy)]
pub enum AdsRequest {
    LoadBanner,
    ShowBanner,
    HideBanner,
    LoadInterstitial,
    ShowInterstitial,
    LoadRewarded,
    ShowRewarded,
}

impl AdsRequest {
    pub(crate) fn dispatch_requests(mut reader: MessageReader<AdsRequest>) {
        for request in reader.read() {
            debug!("AdsRequest::dispatch_requests: dispatching {request:?}");

            #[cfg(target_os = "android")]
            crate::android::AndroidAdsBackend::dispatch(*request);

            #[cfg(not(target_os = "android"))]
            crate::noop::dispatch(*request);
        }
    }
}
