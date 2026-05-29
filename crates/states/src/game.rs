//! The Game screen's sub-states and [`ComputedStates`] for both
//! per-variant scheduling and common phase combinations
//! ([`AnyAdShown`], [`GameInProgress`]).
//!
//! Removing the entire Game cluster is one delete of this file plus
//! the `mod game;` + `add_plugins(GameStatesPlugin)` lines in
//! [`crate`].

use bevy::prelude::*;

use crate::app_state::AppState;

/// Phases of an active game session. Lives only while
/// [`AppState::Game`] is active; entering Game from elsewhere resets
/// this to [`GameSubState::Loading`].
#[derive(SubStates, Debug, Clone, PartialEq, Eq, Hash, Default)]
#[source(AppState = AppState::Game)]
pub enum GameSubState {
    #[default]
    Loading,
    Playing,
    Paused,
    Interstitial,
    RewardedAd,
    GameOver,
    Result,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameLoadingActive;
impl ComputedStates for GameLoadingActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Loading).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GamePlayingActive;
impl ComputedStates for GamePlayingActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Playing).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GamePausedActive;
impl ComputedStates for GamePausedActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Paused).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameInterstitialActive;
impl ComputedStates for GameInterstitialActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Interstitial).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameRewardedAdActive;
impl ComputedStates for GameRewardedAdActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::RewardedAd).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameOverActive;
impl ComputedStates for GameOverActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::GameOver).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameResultActive;
impl ComputedStates for GameResultActive {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Result).then_some(Self)
    }
}

/// Active while a full-screen ad — either an interstitial or a
/// rewarded ad — is shown. Hook audio ducking, haptics suppression,
/// HUD hiding, and pause logic on `OnEnter(AnyAdShown)` /
/// `OnExit(AnyAdShown)` to avoid duplicating across the two ad
/// variants.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AnyAdShown;
impl ComputedStates for AnyAdShown {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Interstitial | GameSubState::RewardedAd).then_some(Self)
    }
}

/// Active while the game session is mid-play — `Playing` or `Paused`.
/// Excludes loading, ads, and terminal states. Use this for save-on-
/// pause logic and to decide whether a back-press opens a pause menu.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameInProgress;
impl ComputedStates for GameInProgress {
    type SourceStates = GameSubState;
    fn compute(source: GameSubState) -> Option<Self> {
        matches!(source, GameSubState::Playing | GameSubState::Paused).then_some(Self)
    }
}

pub struct GameStatesPlugin;

impl Plugin for GameStatesPlugin {
    fn build(&self, app: &mut App) {
        debug!("GameStatesPlugin::build");
        app.add_sub_state::<GameSubState>()
            .add_computed_state::<GameLoadingActive>()
            .add_computed_state::<GamePlayingActive>()
            .add_computed_state::<GamePausedActive>()
            .add_computed_state::<GameInterstitialActive>()
            .add_computed_state::<GameRewardedAdActive>()
            .add_computed_state::<GameOverActive>()
            .add_computed_state::<GameResultActive>()
            .add_computed_state::<AnyAdShown>()
            .add_computed_state::<GameInProgress>();
    }
}
