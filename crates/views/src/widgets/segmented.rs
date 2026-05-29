//! Reusable segmented control (N-way single-select), brand-styled.
//! Container has a heavy BLACK border with thin BLACK dividers between
//! segments. The active segment fills with the caller-supplied accent
//! color; inactive segments stay white. Clicking a segment emits
//! `SegmentChanged { entity, value }`, a `SoundEvent(Sfx::Click)`
//! unless the control carries a `SuppressClickSound` marker, and a
//! `HapticEvent(HapticPattern::UiTap)` unless the control carries a
//! `SuppressClickHaptic` marker.

use bevy::ecs::schedule::common_conditions::any_with_component;
use bevy::picking::events::{Click, Pointer, PointerState};
use bevy::prelude::*;
use bevy::ui_widgets::observe;
use __APP_CRATE_NAME_SNAKE___core::ClickGuard;
use __APP_CRATE_NAME_SNAKE___haptics::{HapticEvent, HapticPattern};
use __APP_CRATE_NAME_SNAKE___theme::palette::brand::BLACK;

use super::click_sound::SuppressClickHaptic;

const CONTAINER_BORDER: f32 = 2.0;
const SEGMENT_DIVIDER: f32 = 2.0;

#[derive(Component, Debug, Clone)]
pub struct SegmentedControl {
    pub selected: String,
    pub accent: Color,
}

#[derive(Component, Debug, Clone)]
pub struct SegmentedSegment {
    pub value: String,
    pub control: Entity,
}

#[derive(Message)]
pub struct SegmentChanged {
    pub entity: Entity,
    pub value: String,
}

pub struct SegmentedControlPlugin;

impl Plugin for SegmentedControlPlugin {
    fn build(&self, app: &mut App) {
        debug!("SegmentedControlPlugin::build");
        app.add_message::<SegmentChanged>()
            .add_systems(
                Update,
                SegmentedControl::restyle_on_change.run_if(any_with_component::<SegmentedControl>),
            );
    }
}

impl SegmentedControl {
    /// Spawn a horizontal N-way segmented control and return its root
    /// entity. Each element in `options` is `(value_tag, display_label)`.
    /// `accent` is the brand color used for the active segment fill.
    pub fn spawn(
        parent: &mut ChildSpawnerCommands,
        options: &[(&str, &str)],
        selected: &str,
        accent: Color,
    ) -> Entity {
        let mut builder = parent.spawn(Self::container_bundle(selected, accent));
        let control = builder.id();
        builder.with_children(|row| {
            let last_index = options.len().saturating_sub(1);
            for (index, (value, label)) in options.iter().enumerate() {
                let is_last = index == last_index;
                Self::spawn_segment(row, control, value, label, selected, accent, is_last);
            }
        });
        control
    }

    fn spawn_segment(
        parent: &mut ChildSpawnerCommands,
        control: Entity,
        value: &str,
        label: &str,
        selected: &str,
        accent: Color,
        is_last: bool,
    ) {
        let is_selected = value == selected;
        parent.spawn(Self::segment_bundle(
            control,
            value,
            label,
            is_selected,
            accent,
            is_last,
        ));
    }

    fn container_bundle(selected: &str, accent: Color) -> impl Bundle {
        (
            SegmentedControl {
                selected: selected.to_string(),
                accent,
            },
            Node {
                flex_direction: FlexDirection::Row,
                border: UiRect::all(Val::Px(CONTAINER_BORDER)),
                ..Default::default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor::all(BLACK),
        )
    }

    fn segment_bundle(
        control: Entity,
        value: &str,
        label: &str,
        is_selected: bool,
        accent: Color,
        is_last: bool,
    ) -> impl Bundle {
        let background = if is_selected { accent } else { Color::WHITE };
        let text_color = if is_selected {
            Color::WHITE
        } else {
            BLACK.with_alpha(0.6)
        };
        let border = if is_last {
            UiRect::ZERO
        } else {
            UiRect::right(Val::Px(SEGMENT_DIVIDER))
        };
        (
            Button,
            SegmentedSegment {
                value: value.to_string(),
                control,
            },
            Node {
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                border,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..Default::default()
            },
            BackgroundColor(background),
            BorderColor::all(BLACK),
            children![(
                Text::new(label.to_string()),
                TextFont {
                    font_size: 13.0,
                    weight: FontWeight::BOLD,
                    ..Default::default()
                },
                TextColor(text_color),
            )],
            observe(Self::on_segment_click),
        )
    }

    fn on_segment_click(
        event: On<Pointer<Click>>,
        pointer_state: Res<PointerState>,
        segments: Query<&SegmentedSegment>,
        mut controls: Query<&mut SegmentedControl>,
        mut writer: MessageWriter<SegmentChanged>,
        mut haptic_writer: MessageWriter<HapticEvent>,
        suppressed_haptic: Query<(), With<SuppressClickHaptic>>,
    ) {
        if !event.is_tap_in_place(&pointer_state) {
            return;
        }

        let target = event.event_target();
        debug!("SegmentedControl::on_segment_click entity={:?}", target);
        let Ok(segment) = segments.get(target) else {
            return;
        };
        let Ok(mut control) = controls.get_mut(segment.control) else {
            return;
        };
        if control.selected == segment.value {
            return;
        }

        control.selected = segment.value.clone();

        if suppressed_haptic.get(segment.control).is_err() {
            haptic_writer.write(HapticEvent(HapticPattern::UiTap));
        }

        writer.write(SegmentChanged {
            entity: segment.control,
            value: segment.value.clone(),
        });
    }

    fn restyle_on_change(
        controls: Query<(&SegmentedControl, &Children), Changed<SegmentedControl>>,
        mut segments: Query<(&SegmentedSegment, &Children, &mut BackgroundColor)>,
        mut texts: Query<&mut TextColor>,
    ) {
        trace!("SegmentedControl::restyle_on_change");
        for (control, children) in &controls {
            for child in children.iter() {
                let Ok((segment, segment_children, mut background)) = segments.get_mut(child)
                else {
                    continue;
                };
                let is_selected = segment.value == control.selected;
                background.0 = if is_selected {
                    control.accent
                } else {
                    Color::WHITE
                };
                for text_child in segment_children.iter() {
                    if let Ok(mut color) = texts.get_mut(text_child) {
                        color.0 = if is_selected {
                            Color::WHITE
                        } else {
                            BLACK.with_alpha(0.6)
                        };
                    }
                }
            }
        }
    }
}
