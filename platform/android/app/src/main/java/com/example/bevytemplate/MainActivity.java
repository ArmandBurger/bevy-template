package com.example.bevytemplate;

import android.content.res.Configuration;
import android.os.Build;
import android.os.Bundle;
import android.view.DisplayCutout;
import android.view.View;
import android.view.ViewTreeObserver;
import android.view.WindowInsets;
import android.window.OnBackInvokedDispatcher;

import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

public class MainActivity extends GameActivity {
    private static final long SPLASH_EXTRA_HOLD_MS = 250L;

    static {
        System.loadLibrary("__APP_CRATE_NAME_SNAKE__");
    }

    private static native void nativeOnInsetsChanged(int top, int bottom, int left, int right);
    private static native void nativeOnBackPressed();
    private static native void nativeOnLowMemory();
    private static native void nativeOnConfigurationChanged(
            int densityDpi, int fontScaleX100, int darkMode, int layoutDirection);
    private static native void nativeOnCutoutsChanged(int top, int bottom, int left, int right);

    private static MainActivity mainActivityInstance;

    public static void moveToBackground() {
        if (mainActivityInstance != null) {
            mainActivityInstance.runOnUiThread(
                    () -> mainActivityInstance.moveTaskToBack(true));
        }
    }

    private static AdsManager adsManagerInstance;

    public static AdsManager getAdsManager() {
        return adsManagerInstance;
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        WindowCompat.setDecorFitsSystemWindows(getWindow(), false);
        attachInsetsListener();
        extendSplashScreen();
        adsManagerInstance = new AdsManager(this);
        mainActivityInstance = this;
        registerBackHandler();
        // Push the initial Configuration snapshot so the native side
        // doesn't have to wait for the first user-triggered change to
        // learn the current density / dark mode / font scale / direction.
        forwardConfiguration(getResources().getConfiguration());
    }

    @Override
    public void onConfigurationChanged(Configuration newConfig) {
        super.onConfigurationChanged(newConfig);
        forwardConfiguration(newConfig);
    }

    @Override
    public void onAttachedToWindow() {
        super.onAttachedToWindow();
        reportCutouts();
    }

    private void registerBackHandler() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                    () -> nativeOnBackPressed());
        }
        // API 26–32 uses the deprecated onBackPressed() override below.
    }

    @Override
    @SuppressWarnings("deprecation")
    public void onBackPressed() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
            nativeOnBackPressed();
            // Deliberately NOT calling super.onBackPressed(): Rust owns
            // the decision (dismiss modal / navigate Home / background).
            // Backgrounding is routed back via
            // MainActivity.moveToBackground().
        }
    }

    @Override
    protected void onPause() {
        super.onPause();
        if (adsManagerInstance != null) {
            adsManagerInstance.onPause();
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (adsManagerInstance != null) {
            adsManagerInstance.onResume();
        }
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        if (adsManagerInstance != null) {
            adsManagerInstance.onDestroy();
        }
    }

    @Override
    public void onTrimMemory(int level) {
        super.onTrimMemory(level);
        if (level >= TRIM_MEMORY_RUNNING_LOW) {
            nativeOnLowMemory();
        }
    }

    @Override
    public void onLowMemory() {
        super.onLowMemory();
        nativeOnLowMemory();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);

        if (hasFocus) {
            hideSystemUi();
        }
    }

    // Forwards the relevant Configuration fields (density, font scale,
    // night mode, layout direction) to the native layout crate. Called
    // both on first attach (from onCreate) and on subsequent system
    // configuration changes.
    private void forwardConfiguration(Configuration configuration) {
        int darkMode = (configuration.uiMode & Configuration.UI_MODE_NIGHT_MASK)
                == Configuration.UI_MODE_NIGHT_YES ? 1 : 0;
        int layoutDirection =
                configuration.getLayoutDirection() == View.LAYOUT_DIRECTION_RTL ? 1 : 0;
        int fontScaleX100 = Math.round(configuration.fontScale * 100f);
        nativeOnConfigurationChanged(
                configuration.densityDpi,
                fontScaleX100,
                darkMode,
                layoutDirection);
    }

    // Forwards display cutout geometry to the native layout crate. Called
    // from onAttachedToWindow; cutouts are stable for the lifetime of the
    // attached window so this fires once per attach.
    private void reportCutouts() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) {
            nativeOnCutoutsChanged(0, 0, 0, 0);
            return;
        }
        WindowInsets insets = getWindow().getDecorView().getRootWindowInsets();
        DisplayCutout cutout = insets != null ? insets.getDisplayCutout() : null;
        if (cutout == null) {
            nativeOnCutoutsChanged(0, 0, 0, 0);
            return;
        }
        nativeOnCutoutsChanged(
                cutout.getSafeInsetTop(),
                cutout.getSafeInsetBottom(),
                cutout.getSafeInsetLeft(),
                cutout.getSafeInsetRight());
    }

    // Forwards the current safe-area insets (status/nav bar + display cutout)
    // to the native side. Fires on rotation, multi-window changes, system-bar
    // reveal/hide, fold transitions, etc.
    private void attachInsetsListener() {
        View content = findViewById(android.R.id.content);
        ViewCompat.setOnApplyWindowInsetsListener(content, (view, windowInsets) -> {
            Insets safe = windowInsets.getInsets(
                    WindowInsetsCompat.Type.systemBars()
                            | WindowInsetsCompat.Type.displayCutout());
            nativeOnInsetsChanged(safe.top, safe.bottom, safe.left, safe.right);
            return windowInsets;
        });
        ViewCompat.requestApplyInsets(content);
    }

    // Keep the Android 12+ splash screen visible for an extra SPLASH_EXTRA_HOLD_MS
    // after Bevy signals its first frame is ready. Prevents a visible flash
    // between the splash dismiss and the first rendered game frame.
    private void extendSplashScreen() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
            return;
        }
        final View content = findViewById(android.R.id.content);
        final ViewTreeObserver.OnPreDrawListener[] holder = new ViewTreeObserver.OnPreDrawListener[1];
        holder[0] = new ViewTreeObserver.OnPreDrawListener() {
            private boolean scheduled = false;

            @Override
            public boolean onPreDraw() {
                if (!scheduled) {
                    scheduled = true;
                    content.postDelayed(() -> {
                        content.getViewTreeObserver().removeOnPreDrawListener(holder[0]);
                        content.invalidate();
                    }, SPLASH_EXTRA_HOLD_MS);
                }
                return false;
            }
        };
        content.getViewTreeObserver().addOnPreDrawListener(holder[0]);
    }

    private void hideSystemUi() {
        WindowInsetsControllerCompat controller =
                new WindowInsetsControllerCompat(getWindow(), getWindow().getDecorView());
        controller.hide(WindowInsetsCompat.Type.systemBars());
        controller.setSystemBarsBehavior(
                WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
    }
}
