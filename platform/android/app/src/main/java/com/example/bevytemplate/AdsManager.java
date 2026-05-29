package com.example.bevytemplate;

import android.app.Activity;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;

import com.google.android.gms.ads.AdRequest;
import com.google.android.gms.ads.AdSize;
import com.google.android.gms.ads.AdView;
import com.google.android.gms.ads.LoadAdError;
import com.google.android.gms.ads.MobileAds;
import com.google.android.gms.ads.RequestConfiguration;
import com.google.android.gms.ads.AdListener;
import com.google.android.gms.ads.FullScreenContentCallback;
import com.google.android.gms.ads.interstitial.InterstitialAd;
import com.google.android.gms.ads.interstitial.InterstitialAdLoadCallback;
import com.google.android.gms.ads.rewarded.RewardedAd;
import com.google.android.gms.ads.rewarded.RewardedAdLoadCallback;
import com.google.android.gms.ads.rewarded.RewardItem;

import java.util.Arrays;

public class AdsManager {
    // Ad-unit IDs flow from gradle's resValue strings (which gradle
    // populates from ads.properties for release builds, or the public
    // test IDs for debug + fallback). Read them via R.string inside
    // each load call so they reflect the merged config at runtime.

    // Ad-kind codes (must match crates/ads/src/event.rs constants).
    public static final int AD_KIND_BANNER = 0;
    public static final int AD_KIND_INTERSTITIAL = 1;
    public static final int AD_KIND_REWARDED = 2;

    // Event codes (must match crates/ads/src/event.rs constants).
    public static final int EVENT_LOADED = 0;
    public static final int EVENT_FAILED_TO_LOAD = 1;
    public static final int EVENT_SHOWN = 2;
    public static final int EVENT_DISMISSED = 3;
    public static final int EVENT_IMPRESSION = 4;
    public static final int EVENT_CLICKED = 5;
    public static final int EVENT_REWARDED_EARNED = 6;
    public static final int EVENT_SDK_INITIALIZED = 7;
    public static final int EVENT_BANNER_HIDDEN = 8;

    // Locally-defined failure code for "user tried to show before load".
    static final long ERROR_CODE_NOT_LOADED = -1L;

    private final Activity activity;
    private FrameLayout bannerContainer;
    private AdView bannerView;
    private InterstitialAd interstitialAd;
    private RewardedAd rewardedAd;

    public AdsManager(Activity activity) {
        this.activity = activity;
        applyTestDeviceConfiguration();
        MobileAds.initialize(activity, initializationStatus ->
                nativeOnAdEvent(0, EVENT_SDK_INITIALIZED, 0L, null));
        // Runs on the Android main thread with the APK class loader on
        // the stack, so Rust can resolve this instance's method IDs
        // (FindClass of an app class from a native-attached thread
        // would fail). Pushes the singleton into the Rust backend.
        nativeRegisterAdsManager(this);
    }

    // Read the comma-separated test-device IDs gradle injected from
    // platform/android/test-devices.properties. When non-empty, real ad
    // units serve test creatives to those devices — AdMob policy
    // requires this for developer devices to avoid invalid-traffic
    // suspensions. Must run before MobileAds.initialize.
    private void applyTestDeviceConfiguration() {
        String testDeviceIdsString = activity.getString(R.string.admob_test_device_ids);
        if (testDeviceIdsString.isEmpty()) {
            return;
        }
        RequestConfiguration requestConfiguration = new RequestConfiguration.Builder()
                .setTestDeviceIds(Arrays.asList(testDeviceIdsString.split(",")))
                .build();
        MobileAds.setRequestConfiguration(requestConfiguration);
    }

    public void onPause() {
        if (bannerView != null) bannerView.pause();
    }

    public void onResume() {
        if (bannerView != null) bannerView.resume();
    }

    public void onDestroy() {
        if (bannerView != null) bannerView.destroy();
    }

    // Called once from the constructor on the Android main thread.
    private static native void nativeRegisterAdsManager(AdsManager manager);

    // Fan-in from Java into Rust for ad lifecycle events.
    private static native void nativeOnAdEvent(
            int adKind, int eventCode, long extraLong, String extraString);

    void loadBanner() {
        activity.runOnUiThread(() -> {
            if (bannerContainer == null) {
                bannerContainer = new FrameLayout(activity);
                FrameLayout.LayoutParams params = new FrameLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT,
                        Gravity.BOTTOM);
                activity.addContentView(bannerContainer, params);
            }
            if (bannerView == null) {
                bannerView = new AdView(activity);
                bannerView.setAdSize(AdSize.BANNER);
                bannerView.setAdUnitId(activity.getString(R.string.admob_banner_unit_id));
                bannerView.setAdListener(new AdListener() {
                    @Override public void onAdLoaded() {
                        nativeOnAdEvent(AD_KIND_BANNER, EVENT_LOADED, 0L, null);
                    }
                    @Override public void onAdFailedToLoad(LoadAdError error) {
                        nativeOnAdEvent(AD_KIND_BANNER, EVENT_FAILED_TO_LOAD,
                                error.getCode(), error.getMessage());
                    }
                    @Override public void onAdImpression() {
                        nativeOnAdEvent(AD_KIND_BANNER, EVENT_IMPRESSION, 0L, null);
                    }
                    @Override public void onAdClicked() {
                        nativeOnAdEvent(AD_KIND_BANNER, EVENT_CLICKED, 0L, null);
                    }
                });
                bannerContainer.addView(bannerView);
            }
            bannerView.loadAd(new AdRequest.Builder().build());
        });
    }

    void showBanner() {
        activity.runOnUiThread(() -> {
            if (bannerView == null) {
                nativeOnAdEvent(AD_KIND_BANNER, EVENT_FAILED_TO_LOAD,
                        ERROR_CODE_NOT_LOADED, "not_loaded");
                return;
            }
            bannerView.setVisibility(View.VISIBLE);
        });
    }

    void hideBanner() {
        activity.runOnUiThread(() -> {
            if (bannerView != null) {
                bannerView.setVisibility(View.GONE);
                nativeOnAdEvent(AD_KIND_BANNER, EVENT_BANNER_HIDDEN, 0L, null);
            }
        });
    }

    void loadInterstitial() {
        activity.runOnUiThread(() -> {
            InterstitialAd.load(activity, activity.getString(R.string.admob_interstitial_unit_id),
                    new AdRequest.Builder().build(),
                    new InterstitialAdLoadCallback() {
                        @Override public void onAdLoaded(InterstitialAd ad) {
                            interstitialAd = ad;
                            ad.setFullScreenContentCallback(new FullScreenContentCallback() {
                                @Override public void onAdShowedFullScreenContent() {
                                    nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_SHOWN, 0L, null);
                                }
                                @Override public void onAdDismissedFullScreenContent() {
                                    interstitialAd = null;
                                    nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_DISMISSED, 0L, null);
                                }
                                @Override public void onAdImpression() {
                                    nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_IMPRESSION, 0L, null);
                                }
                                @Override public void onAdClicked() {
                                    nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_CLICKED, 0L, null);
                                }
                            });
                            nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_LOADED, 0L, null);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError error) {
                            interstitialAd = null;
                            nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_FAILED_TO_LOAD,
                                    error.getCode(), error.getMessage());
                        }
                    });
        });
    }

    void showInterstitial() {
        activity.runOnUiThread(() -> {
            if (interstitialAd == null) {
                nativeOnAdEvent(AD_KIND_INTERSTITIAL, EVENT_FAILED_TO_LOAD,
                        ERROR_CODE_NOT_LOADED, "not_loaded");
                return;
            }
            interstitialAd.show(activity);
        });
    }

    void loadRewarded() {
        activity.runOnUiThread(() -> {
            RewardedAd.load(activity, activity.getString(R.string.admob_rewarded_unit_id),
                    new AdRequest.Builder().build(),
                    new RewardedAdLoadCallback() {
                        @Override public void onAdLoaded(RewardedAd ad) {
                            rewardedAd = ad;
                            ad.setFullScreenContentCallback(new FullScreenContentCallback() {
                                @Override public void onAdShowedFullScreenContent() {
                                    nativeOnAdEvent(AD_KIND_REWARDED, EVENT_SHOWN, 0L, null);
                                }
                                @Override public void onAdDismissedFullScreenContent() {
                                    rewardedAd = null;
                                    nativeOnAdEvent(AD_KIND_REWARDED, EVENT_DISMISSED, 0L, null);
                                }
                                @Override public void onAdImpression() {
                                    nativeOnAdEvent(AD_KIND_REWARDED, EVENT_IMPRESSION, 0L, null);
                                }
                            });
                            nativeOnAdEvent(AD_KIND_REWARDED, EVENT_LOADED, 0L, null);
                        }
                        @Override public void onAdFailedToLoad(LoadAdError error) {
                            rewardedAd = null;
                            nativeOnAdEvent(AD_KIND_REWARDED, EVENT_FAILED_TO_LOAD,
                                    error.getCode(), error.getMessage());
                        }
                    });
        });
    }

    void showRewarded() {
        activity.runOnUiThread(() -> {
            if (rewardedAd == null) {
                nativeOnAdEvent(AD_KIND_REWARDED, EVENT_FAILED_TO_LOAD,
                        ERROR_CODE_NOT_LOADED, "not_loaded");
                return;
            }
            rewardedAd.show(activity, (RewardItem reward) ->
                    nativeOnAdEvent(AD_KIND_REWARDED, EVENT_REWARDED_EARNED,
                            reward.getAmount(), reward.getType()));
        });
    }
}
