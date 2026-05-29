//! The Home screen's sub-states and the [`ComputedStates`] that mirror
//! each variant for fine-grained `OnEnter`/`OnExit` scheduling.
//!
//! Adding a new sub-page is two edits: append a variant to
//! [`HomeSubState`] and declare a matching computed state below.
//! Removing the entire Home cluster is one delete of this file plus
//! the `mod home;` + `add_plugins(HomeStatesPlugin)` lines in
//! [`crate`].

use bevy::prelude::*;

use crate::app_state::AppState;

/// Dialogs, overlays, and sub-pages reachable from the Home screen.
/// Lives only while [`AppState::Home`] is active; entering Home from
/// elsewhere resets this to [`HomeSubState::Root`].
#[derive(SubStates, Debug, Clone, PartialEq, Eq, Hash, Default)]
#[source(AppState = AppState::Home)]
pub enum HomeSubState {
    #[default]
    Root,
    Settings,
    About,
    PrivacyPolicy,
    Tutorial,
    Onboarding,
    LevelSelect,
    Leaderboard,
    Profile,
    Store,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeRootActive;
impl ComputedStates for HomeRootActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Root).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeSettingsActive;
impl ComputedStates for HomeSettingsActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Settings).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeAboutActive;
impl ComputedStates for HomeAboutActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::About).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomePrivacyPolicyActive;
impl ComputedStates for HomePrivacyPolicyActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::PrivacyPolicy).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeTutorialActive;
impl ComputedStates for HomeTutorialActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Tutorial).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeOnboardingActive;
impl ComputedStates for HomeOnboardingActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Onboarding).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeLevelSelectActive;
impl ComputedStates for HomeLevelSelectActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::LevelSelect).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeLeaderboardActive;
impl ComputedStates for HomeLeaderboardActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Leaderboard).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeProfileActive;
impl ComputedStates for HomeProfileActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Profile).then_some(Self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct HomeStoreActive;
impl ComputedStates for HomeStoreActive {
    type SourceStates = HomeSubState;
    fn compute(source: HomeSubState) -> Option<Self> {
        matches!(source, HomeSubState::Store).then_some(Self)
    }
}

pub struct HomeStatesPlugin;

impl Plugin for HomeStatesPlugin {
    fn build(&self, app: &mut App) {
        debug!("HomeStatesPlugin::build");
        app.add_sub_state::<HomeSubState>()
            .add_computed_state::<HomeRootActive>()
            .add_computed_state::<HomeSettingsActive>()
            .add_computed_state::<HomeAboutActive>()
            .add_computed_state::<HomePrivacyPolicyActive>()
            .add_computed_state::<HomeTutorialActive>()
            .add_computed_state::<HomeOnboardingActive>()
            .add_computed_state::<HomeLevelSelectActive>()
            .add_computed_state::<HomeLeaderboardActive>()
            .add_computed_state::<HomeProfileActive>()
            .add_computed_state::<HomeStoreActive>();
    }
}
