//! Reusable on/off toggle, brand-styled. White face when OFF, ACCENT
//! face when ON; 2.5 px BLACK border on both. Observer emits
//! `ToggleChanged` on click, a `SoundEvent(Sfx::Click)` unless the
//! widget carries a `SuppressClickSound` marker, and a
//! `HapticEvent(HapticPattern::UiTap)` unless the widget carries a
//! `SuppressClickHaptic` marker.

use bevy::ecs::schedule::common_conditions::any_with_component;
use bevy::picking::events::{Click, Pointer, PointerState};
use bevy::prelude::*;
use bevy::ui_widgets::observe;
use __APP_CRATE_NAME_SNAKE___haptics::{HapticEvent, HapticPattern};
use __APP_CRATE_NAME_SNAKE___core::ClickGuard;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::{ACCENT, BLACK};

use super::click_sound::SuppressClickHaptic;

#[derive(Component, Debug, Clone, Copy)]
pub struct Toggle {
    pub on: bool,
}

#[derive(Message)]
pub struct ToggleChanged {
    pub entity: Entity,
    pub on: bool,
}

pub const TOGGLE_WIDTH: f32 = 68.0;
pub const TOGGLE_HEIGHT: f32 = 28.0;
const BORDER: f32 = 2.5;

impl Toggle {
    pub fn bundle(on: bool) -> impl Bundle {
        let background = if on { ACCENT } else { Color::WHITE };
        let label = if on { "ON" } else { "OFF" };
        let label_color = if on {
            BLACK
        } else {
            BLACK.with_alpha(0.5)
        };
        (
            Button,
            Toggle { on },
            Node {
                width: Val::Px(TOGGLE_WIDTH),
                height: Val::Px(TOGGLE_HEIGHT),
                border: UiRect::all(Val::Px(BORDER)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..Default::default()
            },
            BackgroundColor(background),
            BorderColor::all(BLACK),
            children![(
                Text::new(label),
                TextFont {
                    font_size: 13.0,
                    weight: FontWeight::BOLD,
                    ..Default::default()
                },
                TextColor(label_color),
            )],
            observe(Self::on_click),
        )
    }

    fn on_click(
        event: On<Pointer<Click>>,
        pointer_state: Res<PointerState>,
        mut query: Query<&mut Toggle>,
        mut writer: MessageWriter<ToggleChanged>,
        mut haptic_writer: MessageWriter<HapticEvent>,
        suppressed_haptic: Query<(), With<SuppressClickHaptic>>,
    ) {
        if !event.is_tap_in_place(&pointer_state) {
            return;
        }

        let target = event.event_target();
        debug!("Toggle::on_click entity={:?}", target);
        let Ok(mut toggle) = query.get_mut(target) else {
            return;
        };
        toggle.on = !toggle.on;
        if suppressed_haptic.get(target).is_err() {
            haptic_writer.write(HapticEvent(HapticPattern::UiTap));
        }

        writer.write(ToggleChanged {
            entity: target,
            on: toggle.on,
        });
    }

    fn restyle_on_change(
        mut toggles: Query<(&Toggle, &mut BackgroundColor, &Children), Changed<Toggle>>,
        mut texts: Query<(&mut Text, &mut TextColor)>,
    ) {
        trace!("Toggle::restyle_on_change");
        for (toggle, mut background, children) in &mut toggles {
            background.0 = if toggle.on { ACCENT } else { Color::WHITE };
            let label_color = if toggle.on {
                BLACK
            } else {
                BLACK.with_alpha(0.5)
            };
            for child in children.iter() {
                if let Ok((mut text, mut color)) = texts.get_mut(child) {
                    *text = Text::new(if toggle.on { "ON" } else { "OFF" });
                    color.0 = label_color;
                }
            }
        }
    }
}

pub struct TogglePlugin;

impl Plugin for TogglePlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<ToggleChanged>()
            .add_systems(
                Update,
                Toggle::restyle_on_change.run_if(any_with_component::<Toggle>),
            );
    }
}
