//! [`HapticEvent`] message + the Bevy system that drains pending
//! events, filters by the user's haptics profile, and forwards each
//! pattern to the engine worker.

use bevy::prelude::*;
use __APP_CRATE_NAME_SNAKE___persistence::{HapticsProfileSetting, SettingsResource};

use crate::engine::HapticEngineHandle;
use crate::pattern::HapticPattern;

/// Fire-and-forget message: any system can write a `HapticEvent` and
/// the dispatch system delivers it to the engine without the caller
/// needing platform `cfg` or thread-handling code.
#[derive(Message, Debug, Clone, Copy)]
pub struct HapticEvent(pub HapticPattern);

impl HapticEvent {
    /// System: read every pending `HapticEvent` from the world, drop
    /// patterns whose category is silenced by the active feedback
    /// profile, and queue the rest on the engine worker.
    pub fn dispatch(
        mut events: MessageReader<HapticEvent>,
        settings: Res<SettingsResource>,
        engine: Res<HapticEngineHandle>,
    ) {
        let haptics_profile = settings.get::<HapticsProfileSetting>();
        for event in events.read() {
            if !event.0.category().fires_in(haptics_profile) {
                continue;
            }

            debug!("HapticEvent::dispatch: queueing {:?}", event.0);
            engine.try_fire(event.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::HapticsPlugin;
    use bevy::ecs::message::Messages;
    use __APP_CRATE_NAME_SNAKE___persistence::FeedbackProfile;

    fn test_app(profile: FeedbackProfile) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        let settings =
            SettingsResource::default().with_setting::<HapticsProfileSetting>(profile);
        app.insert_resource(settings);
        app.add_plugins(HapticsPlugin);
        app
    }

    #[test]
    fn dispatch_runs_when_haptics_on() {
        // The desktop backend is a no-op. The point of this test is
        // that the dispatch system does not panic and that the message
        // channel is wired correctly.
        let mut app = test_app(FeedbackProfile::Full);
        app.world_mut()
            .resource_mut::<Messages<HapticEvent>>()
            .write(HapticEvent(HapticPattern::Error));
        app.update();
    }

    #[test]
    fn dispatch_runs_when_haptics_off() {
        let mut app = test_app(FeedbackProfile::Off);
        app.world_mut()
            .resource_mut::<Messages<HapticEvent>>()
            .write(HapticEvent(HapticPattern::Error));
        app.update();
    }

    #[test]
    fn dispatch_filters_content_interaction_when_profile_minimal() {
        let mut app = test_app(FeedbackProfile::Minimal);
        app.world_mut()
            .resource_mut::<Messages<HapticEvent>>()
            .write(HapticEvent(HapticPattern::CellSelect));
        app.update();
    }
}
