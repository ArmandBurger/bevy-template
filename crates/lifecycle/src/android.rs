//! Android JNI producers (back button, low memory) +
//! `AndroidBackground` (Rust → Java move-task-to-back).
//!
//! Back/low-memory inbound: `MainActivity` calls
//! `nativeOnBackPressed`/`nativeOnLowMemory`; the callback sets an
//! atomic flag; a per-frame drain system emits the Bevy message.
//! Mirrors `crates/insets/src/android.rs`.
//!
//! Background outbound: the back-press callback runs on the Android
//! main thread (APK class loader on the stack) and JNI hands it the
//! `MainActivity` `jclass` as arg 2. We cache that class + the
//! `moveToBackground` static method id once, then call it from any
//! thread via `attach_current_thread` (method ids + global class refs
//! are thread- and class-loader-agnostic). This avoids `FindClass` of
//! an application class on a Bevy task-pool thread — the exact trap
//! the ads `nativeRegisterAdsManager` fix addressed.

use std::os::raw::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;
use jni::errors::Error as JniError;
use jni::objects::{JClass, JStaticMethodID};
use jni::refs::Global;
use jni::signature::{Primitive, ReturnType};
use jni::vm::JavaVM;
use jni::{Env, EnvUnowned, Outcome, jni_sig, jni_str};
use ndk_context::android_context;

use crate::{BackPressed, LowMemory};

static BACK_PRESSED: AtomicBool = AtomicBool::new(false);
static LOW_MEMORY: AtomicBool = AtomicBool::new(false);

struct BackgroundHandle {
    vm: JavaVM,
    main_activity_class: Global<JClass<'static>>,
    move_to_back: JStaticMethodID,
}

static BACKGROUND_HANDLE: OnceLock<BackgroundHandle> = OnceLock::new();

pub(crate) fn drain_back(mut writer: MessageWriter<BackPressed>) {
    if BACK_PRESSED.swap(false, Ordering::Acquire) {
        debug!("drain_back: emitting BackPressed");
        writer.write(BackPressed);
    }
}

pub(crate) fn drain_low_memory(mut writer: MessageWriter<LowMemory>) {
    if LOW_MEMORY.swap(false, Ordering::Acquire) {
        debug!("drain_low_memory: emitting LowMemory");
        writer.write(LowMemory);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_MainActivity_nativeOnBackPressed(
    env: *mut c_void,
    class: *mut c_void,
) {
    AndroidBackground::cache_from_callback(env, class);
    BACK_PRESSED.store(true, Ordering::Release);
}

#[unsafe(no_mangle)]
pub extern "C" fn Java_com_example_bevytemplate_MainActivity_nativeOnLowMemory(
    _env: *mut c_void,
    _class: *mut c_void,
) {
    LOW_MEMORY.store(true, Ordering::Release);
}

pub struct AndroidBackground;

impl AndroidBackground {
    fn cache_from_callback(env: *mut c_void, class: *mut c_void) {
        if BACKGROUND_HANDLE.get().is_some() {
            return;
        }

        let context = android_context();
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) };

        let mut unowned_env = unsafe { EnvUnowned::from_raw(env.cast::<jni::sys::JNIEnv>()) };
        let outcome = unowned_env
            .with_env(|env: &mut Env| -> Result<BackgroundHandle, JniError> {
                let class_local =
                    unsafe { JClass::from_raw(env, class as jni::sys::jclass) };
                let move_to_back = env.get_static_method_id(
                    &class_local,
                    jni_str!("moveToBackground"),
                    jni_sig!("()V"),
                )?;
                let main_activity_class = env.new_global_ref(&class_local)?;
                Ok(BackgroundHandle {
                    vm,
                    main_activity_class,
                    move_to_back,
                })
            })
            .into_outcome();

        match outcome {
            Outcome::Ok(handle) => {
                let _ = BACKGROUND_HANDLE.set(handle);
                debug!("AndroidBackground: cached MainActivity.moveToBackground");
            }
            _ => {
                warn!(
                    "AndroidBackground: failed to cache moveToBackground; \
                     background-on-back will no-op"
                );
            }
        }
    }

    pub fn move_to_back() {
        let Some(handle) = BACKGROUND_HANDLE.get() else {
            warn!("AndroidBackground::move_to_back: no cached handle; ignoring");
            return;
        };

        let result = handle
            .vm
            .attach_current_thread(|env| -> Result<(), JniError> {
                // Safety: `move_to_back` is a static JStaticMethodID resolved
                // from `main_activity_class` with signature `()V`.
                unsafe {
                    env.call_static_method_unchecked(
                        &handle.main_activity_class,
                        handle.move_to_back,
                        ReturnType::Primitive(Primitive::Void),
                        &[],
                    )?;
                }

                Ok(())
            });

        if let Err(error) = result {
            warn!("AndroidBackground::move_to_back failed: {error}");
        }
    }
}
