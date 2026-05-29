//! Android haptics backend. Talks to `android.os.Vibrator` via JNI,
//! using the Application `Context` supplied by `ndk_context`.
//!
//! All JNI work runs inside `JavaVM::attach_current_thread`, which is
//! cheap on a thread that is already attached. The worker thread
//! that owns this backend permanently attaches on the first call and
//! stays attached for its lifetime.

use bevy::prelude::*;
use jni::errors::Error as JniError;
use jni::objects::{JClass, JMethodID, JObject, JStaticMethodID};
use jni::refs::Global;
use jni::signature::{Primitive, ReturnType};
use jni::sys::jvalue;
use jni::vm::JavaVM;
use jni::{Env, jni_sig, jni_str};
use ndk_context::android_context;

use crate::HapticPattern;

/// `VibrationEffect.DEFAULT_AMPLITUDE` — stable since API 26.
pub const DEFAULT_AMPLITUDE: i32 = -1;

/// First API level on which `VibratorManager.getDefaultVibrator()` is
/// available — Android 12 / SDK 31.
pub const VIBRATOR_MANAGER_SDK_LEVEL: i32 = 31;

pub struct AndroidBackend {
    vm: JavaVM,
    vibrator: Global<JObject<'static>>,
    vibration_effect_class: Global<JClass<'static>>,
    create_one_shot: JStaticMethodID,
    vibrate_effect: JMethodID,
}

impl AndroidBackend {
    pub fn new() -> Result<Self, String> {
        let context = android_context();
        if context.vm().is_null() || context.context().is_null() {
            return Err("ndk_context not initialized".into());
        }

        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) };
        let raw_context = context.context();

        let (vibrator, vibration_effect_class, create_one_shot, vibrate_effect) = vm
            .attach_current_thread(|env| -> Result<_, JniError> {
                let application = unsafe { JObject::from_raw(env, raw_context.cast()) };

                let sdk_int = Self::read_sdk_int(env)?;
                let vibrator_local = Self::acquire_vibrator(env, &application, sdk_int)?;
                let vibrate_effect = Self::vibrate_method(env, &vibrator_local)?;
                let vibrator = env.new_global_ref(&vibrator_local)?;

                let class_local = env.find_class(jni_str!("android/os/VibrationEffect"))?;
                let create_one_shot = env.get_static_method_id(
                    &class_local,
                    jni_str!("createOneShot"),
                    jni_sig!("(JI)Landroid/os/VibrationEffect;"),
                )?;
                let vibration_effect_class = env.new_global_ref(&class_local)?;

                debug!("haptics: AndroidBackend ready (sdk_int={sdk_int})");
                Ok((
                    vibrator,
                    vibration_effect_class,
                    create_one_shot,
                    vibrate_effect,
                ))
            })
            .map_err(|error| format!("AndroidBackend init failed: {error}"))?;

        Ok(Self {
            vm,
            vibrator,
            vibration_effect_class,
            create_one_shot,
            vibrate_effect,
        })
    }

    pub fn fire(&mut self, pattern: HapticPattern) {
        let millis: i64 = pattern.duration().as_millis() as i64;
        let vibrator = &self.vibrator;
        let vibration_effect_class = &self.vibration_effect_class;
        let create_one_shot = self.create_one_shot;
        let vibrate_effect = self.vibrate_effect;

        let result = self
            .vm
            .attach_current_thread(|env| -> Result<(), JniError> {
                let create_args = [
                    jvalue { j: millis },
                    jvalue {
                        i: DEFAULT_AMPLITUDE,
                    },
                ];
                let effect = unsafe {
                    env.call_static_method_unchecked(
                        vibration_effect_class,
                        create_one_shot,
                        ReturnType::Object,
                        &create_args,
                    )
                }?
                .l()?;

                let vibrate_args = [jvalue { l: effect.as_raw() }];
                unsafe {
                    env.call_method_unchecked(
                        vibrator,
                        vibrate_effect,
                        ReturnType::Primitive(Primitive::Void),
                        &vibrate_args,
                    )
                }?;

                env.delete_local_ref(effect);
                Ok(())
            });

        if let Err(error) = result {
            warn!("haptics: fire failed: {error}");
        }
    }

    fn read_sdk_int(env: &mut Env<'_>) -> Result<i32, JniError> {
        env.get_static_field(
            jni_str!("android/os/Build$VERSION"),
            jni_str!("SDK_INT"),
            jni_sig!("I"),
        )?
        .i()
    }

    fn acquire_vibrator<'local>(
        env: &mut Env<'local>,
        application: &JObject<'_>,
        sdk_int: i32,
    ) -> Result<JObject<'local>, JniError> {
        if sdk_int >= VIBRATOR_MANAGER_SDK_LEVEL {
            Self::resolve_vibrator_via_manager(env, application)
        } else {
            Self::resolve_vibrator_legacy(env, application)
        }
    }

    fn resolve_vibrator_via_manager<'local>(
        env: &mut Env<'local>,
        application: &JObject<'_>,
    ) -> Result<JObject<'local>, JniError> {
        let service_name = env.new_string("vibrator_manager")?;
        let manager = env
            .call_method(
                application,
                jni_str!("getSystemService"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[(&service_name).into()],
            )?
            .l()?;
        if manager.is_null() {
            return Err(JniError::NullPtr("VIBRATOR_MANAGER_SERVICE returned null"));
        }

        let vibrator = env
            .call_method(
                &manager,
                jni_str!("getDefaultVibrator"),
                jni_sig!("()Landroid/os/Vibrator;"),
                &[],
            )?
            .l()?;
        if vibrator.is_null() {
            return Err(JniError::NullPtr("getDefaultVibrator returned null"));
        }
        Ok(vibrator)
    }

    fn resolve_vibrator_legacy<'local>(
        env: &mut Env<'local>,
        application: &JObject<'_>,
    ) -> Result<JObject<'local>, JniError> {
        let service_name = env.new_string("vibrator")?;
        let vibrator = env
            .call_method(
                application,
                jni_str!("getSystemService"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[(&service_name).into()],
            )?
            .l()?;
        if vibrator.is_null() {
            return Err(JniError::NullPtr("VIBRATOR_SERVICE returned null"));
        }
        Ok(vibrator)
    }

    fn vibrate_method(env: &mut Env<'_>, vibrator: &JObject<'_>) -> Result<JMethodID, JniError> {
        let class = env.get_object_class(vibrator)?;
        env.get_method_id(
            &class,
            jni_str!("vibrate"),
            jni_sig!("(Landroid/os/VibrationEffect;)V"),
        )
    }
}
