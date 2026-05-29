//! Android-specific ads backend.
//!
//! - **Java → Rust (registration)**: `AdsManager`'s constructor calls
//!   `nativeRegisterAdsManager(this)` from the Android main thread,
//!   where the APK class loader is on the stack. We resolve the seven
//!   method IDs there, promote the instance to a `Global`, and cache
//!   both in a `OnceLock`. This avoids `FindClass` of an application
//!   class on a native-attached thread (which resolves through the
//!   system class loader and fails — that was the original bug).
//! - **Rust → Java (dispatch)**: `dispatch` reads the cached `Global`
//!   + method IDs and calls them via `attach_current_thread`. Method
//!   IDs and global refs are valid across threads, so no class lookup
//!   ever runs on the Bevy task-pool thread.
//! - **Java → Rust (events)**: `nativeOnAdEvent` pushes onto
//!   `EVENT_QUEUE`; the per-frame `dispatch_events` system in
//!   `event.rs` drains it.

use std::os::raw::{c_int, c_longlong, c_void};
use std::sync::OnceLock;

use bevy::prelude::*;
use jni::errors::Error as JniError;
use jni::objects::{JMethodID, JObject, JString};
use jni::refs::Global;
use jni::signature::{Primitive, ReturnType};
use jni::vm::JavaVM;
use jni::{Env, EnvUnowned, Outcome, jni_sig, jni_str};
use ndk_context::android_context;

use crate::AdsRequest;
use crate::event::{AdEvent, EVENT_QUEUE};

static ADS_BACKEND: OnceLock<AndroidAdsBackend> = OnceLock::new();

pub struct AndroidAdsBackend {
    vm: JavaVM,
    manager: Global<JObject<'static>>,
    load_banner: JMethodID,
    show_banner: JMethodID,
    hide_banner: JMethodID,
    load_interstitial: JMethodID,
    show_interstitial: JMethodID,
    load_rewarded: JMethodID,
    show_rewarded: JMethodID,
}

impl AndroidAdsBackend {
    fn build(env: &mut Env<'_>, manager_local: &JObject<'_>) -> Result<Self, JniError> {
        let context = android_context();
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) };

        let manager_class = env.get_object_class(manager_local)?;

        let load_banner =
            env.get_method_id(&manager_class, jni_str!("loadBanner"), jni_sig!("()V"))?;
        let show_banner =
            env.get_method_id(&manager_class, jni_str!("showBanner"), jni_sig!("()V"))?;
        let hide_banner =
            env.get_method_id(&manager_class, jni_str!("hideBanner"), jni_sig!("()V"))?;
        let load_interstitial = env.get_method_id(
            &manager_class,
            jni_str!("loadInterstitial"),
            jni_sig!("()V"),
        )?;
        let show_interstitial = env.get_method_id(
            &manager_class,
            jni_str!("showInterstitial"),
            jni_sig!("()V"),
        )?;
        let load_rewarded =
            env.get_method_id(&manager_class, jni_str!("loadRewarded"), jni_sig!("()V"))?;
        let show_rewarded =
            env.get_method_id(&manager_class, jni_str!("showRewarded"), jni_sig!("()V"))?;

        let manager = env.new_global_ref(manager_local)?;

        Ok(Self {
            vm,
            manager,
            load_banner,
            show_banner,
            hide_banner,
            load_interstitial,
            show_interstitial,
            load_rewarded,
            show_rewarded,
        })
    }

    pub fn dispatch(request: AdsRequest) {
        let Some(backend) = ADS_BACKEND.get() else {
            warn!(
                "AdsRequest::dispatch: {request:?} dropped — AdsManager not registered yet"
            );
            return;
        };

        let method = match request {
            AdsRequest::LoadBanner => backend.load_banner,
            AdsRequest::ShowBanner => backend.show_banner,
            AdsRequest::HideBanner => backend.hide_banner,
            AdsRequest::LoadInterstitial => backend.load_interstitial,
            AdsRequest::ShowInterstitial => backend.show_interstitial,
            AdsRequest::LoadRewarded => backend.load_rewarded,
            AdsRequest::ShowRewarded => backend.show_rewarded,
        };

        let result = backend
            .vm
            .attach_current_thread(|env| -> Result<(), JniError> {
                // Safety: `method` is a JMethodID resolved during
                // registration from the same class as `manager`;
                // signature is `()V` for all seven. `manager` is a
                // live global ref to the singleton.
                unsafe {
                    env.call_method_unchecked(
                        &backend.manager,
                        method,
                        ReturnType::Primitive(Primitive::Void),
                        &[],
                    )?;
                }

                Ok(())
            });

        if let Err(error) = result {
            warn!("AdsRequest::dispatch: {request:?} failed: {error}");
        }
    }
}

/// JNI registration callback invoked from `AdsManager`'s constructor
/// on the Android main thread (APK class loader on the stack).
/// Resolves the seven method IDs and caches the singleton as a
/// `Global` in `ADS_BACKEND`.
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_AdsManager_nativeRegisterAdsManager(
    env: *mut c_void,
    _class: *mut c_void,
    manager: *mut c_void,
) {
    if ADS_BACKEND.get().is_some() {
        return;
    }

    let mut unowned_env = unsafe { EnvUnowned::from_raw(env.cast::<jni::sys::JNIEnv>()) };
    let outcome = unowned_env
        .with_env(|env: &mut Env| -> Result<AndroidAdsBackend, JniError> {
            let manager_local =
                unsafe { JObject::from_raw(env, manager as jni::sys::jobject) };
            if manager_local.is_null() {
                return Err(JniError::NullPtr(
                    "nativeRegisterAdsManager: null manager",
                ));
            }

            AndroidAdsBackend::build(env, &manager_local)
        })
        .into_outcome();

    match outcome {
        Outcome::Ok(backend) => {
            let _ = ADS_BACKEND.set(backend);
            debug!("ads: AndroidAdsBackend registered from AdsManager constructor");
        }
        _ => {
            warn!("ads: nativeRegisterAdsManager failed; ad requests will no-op");
        }
    }
}

/// JNI fan-in invoked from `AdsManager.nativeOnAdEvent`. Lands on
/// whatever Java thread emitted the callback. Reads the optional
/// `extraString` while the `jstring`'s buffer is still valid on the
/// JNI stack, maps the wire tuple to an `AdEvent`, and pushes onto
/// the shared queue.
#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_AdsManager_nativeOnAdEvent(
    env: *mut c_void,
    _class: *mut c_void,
    ad_kind: c_int,
    event_code: c_int,
    extra_long: c_longlong,
    extra_string: *mut c_void,
) {
    let extra_string = if extra_string.is_null() {
        None
    } else {
        // Safety: `env` is a valid `*mut JNIEnv` for the duration of
        // this JNI call. `EnvUnowned::with_env` upgrades it to a live
        // `Env` without taking ownership of the JVM-managed stack
        // frame, and wraps the closure in `catch_unwind` so a panic
        // can't unwind across the JNI boundary. The Java string is
        // copied into an owned Rust `String` before the closure (and
        // the borrowed jstring) goes out of scope.
        let mut unowned_env =
            unsafe { EnvUnowned::from_raw(env.cast::<jni::sys::JNIEnv>()) };
        let outcome = unowned_env
            .with_env(|env: &mut Env| -> Result<String, JniError> {
                let java_string =
                    unsafe { JString::from_raw(env, extra_string as jni::sys::jstring) };
                java_string.try_to_string(env)
            })
            .into_outcome();

        match outcome {
            Outcome::Ok(java_string) => Some(java_string),
            _ => None,
        }
    };

    let Some(event) = AdEvent::from_native(
        ad_kind as i32,
        event_code as i32,
        extra_long as i64,
        extra_string,
    ) else {
        warn!("nativeOnAdEvent: unmapped (kind={ad_kind}, code={event_code})");
        return;
    };

    let mut queue = EVENT_QUEUE.lock_recovering();
    queue.push(event);
}
