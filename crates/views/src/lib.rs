//! Views — generic UI primitives and the three starter-template screens
//! (Splash, Home, Game) wired against the [`AppState`] graph. The
//! per-screen plugins are kept thin so downstream developers can delete
//! any of them by removing its `pub mod` + `add_plugins` line below.
//!
//! Widgets in [`widgets`] are state-graph-aware where it makes sense
//! (e.g. [`widgets::back_button::BackButton`] takes a target
//! [`AppState`]) but otherwise self-contained.

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::CREAM;

pub mod game;
pub mod home;
pub mod lifecycle;
pub mod splash;
pub mod widgets;

pub use game::GamePlugin;
pub use home::HomePlugin;
pub use lifecycle::LifecycleConsumerPlugin;
pub use splash::SplashPlugin;
pub use widgets::*;

/// Mounts the screen plugins (Splash, Home, Game), the platform back-press
/// handler, and the widget runtime plugins (hover animations, message
/// types). Strip an individual screen by deleting its `add_plugins` line
/// and its source module.
pub struct ViewsPlugin;

impl Plugin for ViewsPlugin {
    fn build(&self, app: &mut App) {
        debug!("ViewsPlugin::build");
        app.add_plugins(widgets::hover_shadow::HoverShadowPlugin)
            .add_plugins(widgets::toggle::TogglePlugin)
            .add_plugins(widgets::segmented::SegmentedControlPlugin)
            .add_plugins(lifecycle::LifecycleConsumerPlugin)
            .add_plugins(SplashPlugin)
            .add_plugins(HomePlugin)
            .add_plugins(GamePlugin);
    }
}

/// Marker component for a view's root node. Used for cleanup on state exit.
#[derive(Component)]
pub struct ViewRoot;

impl ViewRoot {
    /// Despawn all entities with [`ViewRoot`] and their descendants.
    pub fn cleanup(mut commands: Commands, query: Query<Entity, With<ViewRoot>>) {
        debug!("ViewRoot::cleanup");

        for entity in &query {
            commands.entity(entity).despawn();
        }
    }

    /// Spawn the full-screen view root as a Wrapper > Content hierarchy.
    /// Wrapper carries the `ViewRoot` + `SafeAreaPadded` markers, the
    /// brand background, the safe-area padding, and a `DespawnOnExit`
    /// for the caller-supplied state so the whole screen is cleaned up
    /// automatically on state exit. Content is the entity returned and
    /// is where callers attach their view-specific children.
    pub fn spawn<DespawnState: States>(
        commands: &mut Commands,
        insets: &__APP_CRATE_NAME_SNAKE___insets::SafeAreaInsets,
        despawn_on_exit: DespawnState,
    ) -> Entity {
        let wrapper = commands
            .spawn((
                ViewRoot,
                __APP_CRATE_NAME_SNAKE___insets::SafeAreaPadded,
                DespawnOnExit(despawn_on_exit),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: insets.ui_rect(),
                    ..Default::default()
                },
                BackgroundColor(CREAM),
            ))
            .id();

        let content = commands
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(24.0),
                    ..Default::default()
                },
                BackgroundColor(Color::NONE),
            ))
            .id();

        commands.entity(wrapper).add_child(content);
        content
    }
}
