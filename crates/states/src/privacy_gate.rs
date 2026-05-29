//! Holds the splash on [`AppState::Splash`] for [`SPLASH_DURATION`],
//! then routes to either [`AppState::PrivacyGate`] or [`AppState::Home`]
//! depending on whether the user has previously acknowledged the privacy
//! notice (read from `PrivacyAcknowledgedAtSetting` via
//! [`SettingsResource`]).
//!
//! When persistence is stripped at configure time or `SettingsPlugin` is
//! otherwise absent, the gate is shown — the safe default for an unknown
//! acknowledgment state. To remove the gate entirely (e.g. for a desktop
//! build with no privacy requirement), delete this file along with the
//! `mod privacy_gate;` and `add_plugins(PrivacyGatePlugin)` lines in
//! [`crate`].

use std::time::Duration;

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___persistence::{PrivacyAcknowledgedAtSetting, SettingsResource};

use crate::app_state::AppState;

pub const SPLASH_DURATION: Duration = Duration::from_millis(1500);

/// Counts down the splash hold. Removed on exit from [`AppState::Splash`].
#[derive(Resource)]
pub struct SplashTimer(pub Timer);

pub struct PrivacyGatePlugin;

impl Plugin for PrivacyGatePlugin {
    fn build(&self, app: &mut App) {
        debug!("PrivacyGatePlugin::build");
        app.add_systems(OnEnter(AppState::Splash), Self::start_splash_timer)
            .add_systems(OnExit(AppState::Splash), Self::clear_splash_timer)
            .add_systems(
                Update,
                Self::tick_and_route.run_if(in_state(AppState::Splash)),
            );
    }
}

impl PrivacyGatePlugin {
    fn start_splash_timer(mut commands: Commands) {
        debug!("PrivacyGatePlugin::start_splash_timer");
        commands.insert_resource(SplashTimer(Timer::new(SPLASH_DURATION, TimerMode::Once)));
    }

    fn clear_splash_timer(mut commands: Commands) {
        debug!("PrivacyGatePlugin::clear_splash_timer");
        commands.remove_resource::<SplashTimer>();
    }

    fn tick_and_route(
        time: Res<Time>,
        mut timer: ResMut<SplashTimer>,
        settings: Option<Res<SettingsResource>>,
        mut next_state: ResMut<NextState<AppState>>,
    ) {
        trace!("PrivacyGatePlugin::tick_and_route");
        if !timer.0.tick(time.delta()).just_finished() {
            return;
        }

        debug!("PrivacyGatePlugin::tick_and_route splash hold elapsed");
        let already_acknowledged = settings
            .as_deref()
            .map(|resource| resource.get::<PrivacyAcknowledgedAtSetting>().is_some())
            .unwrap_or(false);

        if already_acknowledged {
            next_state.set(AppState::Home);
        } else {
            next_state.set(AppState::PrivacyGate);
        }
    }
}
