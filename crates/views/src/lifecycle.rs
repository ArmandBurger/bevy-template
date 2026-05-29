use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___lifecycle::{AppLifecycleEvent, BackPressed};
use __APP_CRATE_NAME_SNAKE___states::AppState;

use crate::ViewRoot;

pub struct LifecycleConsumerPlugin;

impl Plugin for LifecycleConsumerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                LifecycleConsumerPlugin::on_back_pressed,
                LifecycleConsumerPlugin::on_lifecycle_event,
            ),
        );
    }
}

impl LifecycleConsumerPlugin {
    fn on_back_pressed(
        mut back: MessageReader<BackPressed>,
        app_state: Res<State<AppState>>,
        mut next_app: ResMut<NextState<AppState>>,
        _roots: Query<Entity, With<ViewRoot>>,
    ) {
        if back.read().count() == 0 {
            return;
        }

        debug!("LifecycleConsumerPlugin::on_back_pressed");

        match *app_state.get() {
            AppState::Home => {
                // Template placeholder: move app to background or open an exit
                // confirmation dialog. Implement app-specific exit behavior here.
            }
            _ => {
                next_app.set(AppState::Home);
            }
        }
    }

    fn on_lifecycle_event(mut lifecycle: MessageReader<AppLifecycleEvent>) {
        let lifecycle_events: Vec<AppLifecycleEvent> = lifecycle.read().copied().collect();

        if !lifecycle_events.is_empty() {
            debug!("LifecycleConsumerPlugin::on_lifecycle_event: {lifecycle_events:?}");
        }
    }
}
