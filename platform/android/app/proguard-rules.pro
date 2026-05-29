# SuDoKew ProGuard / R8 rules.
#
# This file is referenced by `buildTypes.release` but is only applied
# when `minifyEnabled = true`. The project currently ships with code
# shrinking disabled (Bevy uses reflection extensively and requires
# careful keep rules to survive R8). Leave the file in place so the
# gradle reference resolves and so a future developer can opt in to
# minification without re-plumbing the build config.
#
# If/when enabling minification, at minimum keep:
#   - GameActivity and its native callbacks
#   - JNI entry points (classes reached via `System.loadLibrary`)
#   - Any Bevy reflection targets registered via type_registry

-keep class com.google.androidgamesdk.** { *; }
-keep class com.afrispel.sudokew.** { *; }
-keepclasseswithmembernames class * {
    native <methods>;
}
