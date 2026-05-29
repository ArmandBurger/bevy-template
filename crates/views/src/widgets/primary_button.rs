//! Generic primary-action button. 280x56 px brand card with an ACCENT
//! offset shadow, white face, 2.5 px BLACK border, and a caller-supplied
//! label. On tap, transitions [`AppState`] to the caller-supplied target.
//!
//! For non-navigation behavior, write a custom observer instead of using
//! this widget — `PrimaryButton::spawn` wires `NextState<AppState>::set`
//! directly to keep the call site one line.

use bevy::picking::events::{Click, Pointer};
use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};
use bevy::ui_widgets::observe;
use __APP_CRATE_NAME_SNAKE___core::ClickGuard;
use __APP_CRATE_NAME_SNAKE___haptics::{HapticEvent, HapticPattern};
use __APP_CRATE_NAME_SNAKE___states::AppState;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::{ACCENT, BLACK};

use super::hover_shadow::HoverShadow;

pub const WIDTH: f32 = 280.0;
pub const HEIGHT: f32 = 56.0;
pub const SHADOW_OFFSET: f32 = 6.0;
pub const BORDER: f32 = 2.5;

#[derive(Component)]
pub struct PrimaryButton {
    pub label: String,
    pub target: AppState,
}

#[derive(Component)]
pub struct PrimaryButtonShadow;

impl PrimaryButton {
    pub fn spawn(parent: &mut ChildSpawnerCommands, label: &str, target: AppState) {
        let label_owned = label.to_string();
        parent
            .spawn(Self::wrapper_bundle(label_owned.clone(), target))
            .with_children(|wrapper| {
                wrapper.spawn(Self::shadow_bundle());
                wrapper.spawn(Self::face_bundle(&label_owned));
            });
    }

    fn on_click(
        event: On<Pointer<Click>>,
        buttons: Query<&PrimaryButton>,
        mut next: ResMut<NextState<AppState>>,
        mut haptic_writer: MessageWriter<HapticEvent>,
    ) {
        debug!("PrimaryButton::on_click");
        if !event.is_tap() {
            return;
        }

        let target_entity = event.event_target();
        let Ok(button) = buttons.get(target_entity) else {
            return;
        };
        haptic_writer.write(HapticEvent(HapticPattern::Action));
        next.set(button.target.clone());
    }

    fn wrapper_bundle(label: String, target: AppState) -> impl Bundle {
        (
            PrimaryButton { label, target },
            Button,
            Node {
                width: Val::Px(WIDTH),
                height: Val::Px(HEIGHT),
                flex_shrink: 0.0,
                ..Default::default()
            },
            observe(Self::on_click),
        )
    }

    fn shadow_bundle() -> impl Bundle {
        (
            PrimaryButtonShadow,
            HoverShadow {
                rest_offset: SHADOW_OFFSET,
            },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..Default::default()
            },
            BackgroundColor(ACCENT),
            UiTransform::from_translation(Val2::px(SHADOW_OFFSET, SHADOW_OFFSET)),
        )
    }

    fn face_bundle(label: &str) -> impl Bundle {
        (
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border: UiRect::all(Val::Px(BORDER)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(BLACK),
            children![(
                Text::new(label.to_string()),
                TextFont {
                    font_size: 20.0,
                    weight: FontWeight::BOLD,
                    ..Default::default()
                },
                TextColor(BLACK),
            )],
        )
    }
}
