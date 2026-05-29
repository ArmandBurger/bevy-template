//! Game screen placeholder. Renders a centered "GAME" label so the
//! transition from Home → Game is visibly confirmed end-to-end on a
//! fresh template. Back-press returns to Home via
//! [`crate::lifecycle::LifecycleConsumerPlugin`]'s default arm.
//!
//! Downstream developers replace the spawn body with their actual
//! gameplay UI. Sub-phases (loading, playing, paused, ad, result) are
//! addressable via [`__APP_CRATE_NAME_SNAKE___states::GameSubState`].
//!
//! Strip the entire game screen by deleting this file along with the
//! `mod game;` + `add_plugins(GamePlugin)` lines in [`crate`].

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___insets::SafeAreaInsets;
use __APP_CRATE_NAME_SNAKE___states::AppState;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::BLACK;

use crate::ViewRoot;

pub const PLACEHOLDER_FONT_SIZE: f32 = 64.0;

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        debug!("GamePlugin::build");
        app.add_systems(OnEnter(AppState::Game), Self::on_enter);
    }
}

impl GamePlugin {
    fn on_enter(mut commands: Commands, insets: Res<SafeAreaInsets>) {
        debug!("GamePlugin::on_enter");
        let content = ViewRoot::spawn(&mut commands, &insets, AppState::Game);
        commands.entity(content).with_children(|content| {
            content.spawn((
                Text::new("GAME"),
                TextFont {
                    font_size: PLACEHOLDER_FONT_SIZE,
                    weight: FontWeight::BOLD,
                    ..Default::default()
                },
                TextColor(BLACK),
            ));
        });
    }
}
