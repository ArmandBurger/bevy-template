//! Non-Android fallback. Every `AdsRequest` is dropped with a debug
//! log; no events ever fire. Keeps `AdsTestView` and any other
//! consumer building and rendering on desktop / iOS without ad
//! behavior.

use bevy::prelude::*;

use crate::AdsRequest;

pub(crate) fn dispatch(request: AdsRequest) {
    debug!("AdsRequest::dispatch_requests: no-op stub dropped {request:?}");
}
