//! Application state graph.
//!
//! Top-level lifecycle lives in [`AppState`]; per-screen sub-pages
//! live in [`HomeSubState`] and [`GameSubState`]. Each variant has a
//! matching [`ComputedStates`] (e.g. [`HomeSettingsActive`]) so
//! systems can schedule against a single page without matching on the
//! sub-state enum in every body.
//!
//! [`StatesPlugin`] composes three sub-plugins —
//! [`HomeStatesPlugin`], [`GameStatesPlugin`], [`PrivacyGatePlugin`].
//! Strip any of them by deleting the matching module file, its
//! `pub mod` / `pub use` lines below, and its `add_plugins` line in
//! `StatesPlugin::build`.

pub mod app_state;
pub mod game;
pub mod home;
pub mod privacy_gate;

use bevy::prelude::*;

pub use crate::app_state::AppState;
pub use crate::game::{
    AnyAdShown, GameInProgress, GameInterstitialActive, GameLoadingActive, GameOverActive,
    GamePausedActive, GamePlayingActive, GameResultActive, GameRewardedAdActive, GameStatesPlugin,
    GameSubState,
};
pub use crate::home::{
    HomeAboutActive, HomeLeaderboardActive, HomeLevelSelectActive, HomeOnboardingActive,
    HomePrivacyPolicyActive, HomeProfileActive, HomeRootActive, HomeSettingsActive,
    HomeStatesPlugin, HomeStoreActive, HomeSubState, HomeTutorialActive,
};
pub use crate::privacy_gate::PrivacyGatePlugin;

pub struct StatesPlugin;

impl Plugin for StatesPlugin {
    fn build(&self, app: &mut App) {
        debug!("StatesPlugin::build");
        app.init_state::<AppState>()
            .add_plugins(HomeStatesPlugin)
            .add_plugins(GameStatesPlugin)
            .add_plugins(PrivacyGatePlugin);
    }
}
