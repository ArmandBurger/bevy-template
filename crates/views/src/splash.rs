//! Splash screen shown for [`SPLASH_DURATION`] on launch. Renders the
//! configured `__APP_DISPLAY_NAME__` as a centered title on a solid
//! background. The timer + state routing live in
//! [`__APP_CRATE_NAME_SNAKE___states::PrivacyGatePlugin`] — this module
//! owns only the visible UI.
//!
//! Strip the entire splash screen by deleting this file along with the
//! `mod splash;` + `add_plugins(SplashPlugin)` lines in [`crate`].

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___insets::SafeAreaInsets;
use __APP_CRATE_NAME_SNAKE___states::AppState;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::BLACK;

use crate::ViewRoot;

pub const TITLE_FONT_SIZE: f32 = 56.0;

pub struct SplashPlugin;

impl Plugin for SplashPlugin {
    fn build(&self, app: &mut App) {
        debug!("SplashPlugin::build");
        app.add_systems(OnEnter(AppState::Splash), Self::on_enter);
    }
}

impl SplashPlugin {
    fn on_enter(mut commands: Commands, insets: Res<SafeAreaInsets>) {
        debug!("SplashPlugin::on_enter");
        let content = ViewRoot::spawn(&mut commands, &insets, AppState::Splash);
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
        });
    }
}
