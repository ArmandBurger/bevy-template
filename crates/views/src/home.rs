//! Home screen: the `__APP_DISPLAY_NAME__` title centered above a single
//! PLAY [`PrimaryButton`] that transitions to [`AppState::Game`].
//! Intentionally minimal — downstream developers build their actual home
//! UI here (menu rows, leaderboards, settings access via
//! `HomeSubState`).
//!
//! Strip the entire home screen by deleting this file along with the
//! `mod home;` + `add_plugins(HomePlugin)` lines in [`crate`].

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___insets::SafeAreaInsets;
use __APP_CRATE_NAME_SNAKE___states::AppState;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::BLACK;

use crate::ViewRoot;
use crate::widgets::primary_button::PrimaryButton;

pub const TITLE_FONT_SIZE: f32 = 48.0;

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        debug!("HomePlugin::build");
        app.add_systems(OnEnter(AppState::Home), Self::on_enter);
    }
}

impl HomePlugin {
    fn on_enter(mut commands: Commands, insets: Res<SafeAreaInsets>) {
        debug!("HomePlugin::on_enter");
        let content = ViewRoot::spawn(&mut commands, &insets, AppState::Home);
        commands.entity(content).with_children(|content| {
            content.spawn((
                Text::new("__APP_DISPLAY_NAME__"),
                TextFont {
                    font_size: TITLE_FONT_SIZE,
                    weight: FontWeight::BOLD,
                    ..Default::default()
                },
                TextColor(BLACK),
            ));
            PrimaryButton::spawn(content, "PLAY", AppState::Game);
        });
    }
}
