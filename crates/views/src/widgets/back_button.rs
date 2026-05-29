//! Generic "BACK" pill button. 108x44 px brand card, ACCENT shadow,
//! white face, 2.5 px BLACK border, "< BACK" label. Caller supplies
//! the target [`AppState`] to return to on tap.

use bevy::picking::events::{Click, Pointer};
use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};
use bevy::ui_widgets::observe;
use __APP_CRATE_NAME_SNAKE___core::ClickGuard;
use __APP_CRATE_NAME_SNAKE___haptics::{HapticEvent, HapticPattern};
use __APP_CRATE_NAME_SNAKE___states::AppState;
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::{ACCENT, BLACK};

use super::hover_shadow::HoverShadow;

const SHADOW_OFFSET: f32 = 5.0;
const BORDER: f32 = 2.5;

#[derive(Component)]
pub struct BackButton {
    pub target: AppState,
}

#[derive(Component)]
pub struct BackButtonShadow;

impl BackButton {
    pub fn spawn(parent: &mut ChildSpawnerCommands, target: AppState) {
        parent
            .spawn(Self::wrapper_bundle(target))
            .with_children(|wrapper| {
                wrapper.spawn(Self::shadow_bundle());
                wrapper.spawn(Self::face_bundle());
            });
    }

    fn on_click(
        event: On<Pointer<Click>>,
        buttons: Query<&BackButton>,
        mut next: ResMut<NextState<AppState>>,
        mut haptic_writer: MessageWriter<HapticEvent>,
    ) {
        debug!("BackButton::on_click");
        if !event.is_tap() {
            return;
        }

        let target_entity = event.event_target();
        let Ok(button) = buttons.get(target_entity) else {
            return;
        };
        haptic_writer.write(HapticEvent(HapticPattern::UiTap));
        next.set(button.target.clone());
    }

    fn wrapper_bundle(target: AppState) -> impl Bundle {
        (
            BackButton { target },
            Button,
            Node {
                width: Val::Px(108.0),
                height: Val::Px(44.0),
                flex_shrink: 0.0,
                ..Default::default()
            },
            observe(Self::on_click),
        )
    }

    fn shadow_bundle() -> impl Bundle {
        (
            BackButtonShadow,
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

    fn face_bundle() -> impl Bundle {
        (
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border: UiRect::all(Val::Px(BORDER)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.0),
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(BLACK),
            children![
                (
                    Text::new("<"),
                    TextFont {
                        font_size: 14.0,
                        weight: FontWeight::BOLD,
                        ..Default::default()
                    },
                    TextColor(BLACK),
                ),
                (
                    Text::new("BACK"),
                    TextFont {
                        font_size: 14.0,
                        weight: FontWeight::BOLD,
                        ..Default::default()
                    },
                    TextColor(BLACK),
                ),
            ],
        )
    }
}
