//! Hover-animated shadow and rotation used by card-style buttons.
//!
//! Mark the shadow child entity with [`HoverShadow`] and/or any descendant
//! with [`HoverRotate`]. Two systems lerp each marked entity's
//! [`UiTransform`] between rest and hover states based on the nearest
//! [`Button`] ancestor's [`Interaction`]. [`HoverShadow`] only reaches
//! direct children (the standard card-shadow layout); [`HoverRotate`]
//! walks the full descendant tree so artwork nested inside a card face
//! can rotate on hover.

use bevy::ecs::schedule::common_conditions::any_with_component;
use bevy::math::Rot2;
use bevy::prelude::*;
use bevy::ui::{UiTransform, Val2};

const HOVER_LERP_RATE: f32 = 10.0;

#[derive(Component)]
pub struct HoverShadow {
    pub rest_offset: f32,
}

#[derive(Component)]
pub struct HoverRotate {
    pub target_degrees: f32,
}

pub struct HoverShadowPlugin;

impl Plugin for HoverShadowPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                HoverShadow::animate.run_if(any_with_component::<HoverShadow>),
                HoverRotate::animate.run_if(any_with_component::<HoverRotate>),
            ),
        );
    }
}

impl HoverShadow {
    fn animate(
        parents: Query<(&Interaction, &Children), With<Button>>,
        mut shadows: Query<(&HoverShadow, &mut UiTransform)>,
        time: Res<Time>,
    ) {
        trace!("HoverShadow::animate");
        let lerp_factor = (HOVER_LERP_RATE * time.delta_secs()).min(1.0);

        for (interaction, children) in parents.iter() {
            let hovered = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
            for child in children.iter() {
                if let Ok((shadow, mut transform)) = shadows.get_mut(child) {
                    let target_offset = if hovered { 0.0 } else { shadow.rest_offset };
                    let current_offset = match transform.translation.x {
                        Val::Px(value) => value,
                        _ => shadow.rest_offset,
                    };
                    let next_offset =
                        current_offset + (target_offset - current_offset) * lerp_factor;
                    transform.translation = Val2::px(next_offset, next_offset);
                }
            }
        }
    }
}

impl HoverRotate {
    fn animate(
        parents: Query<(&Interaction, &Children), With<Button>>,
        children_query: Query<&Children>,
        mut rotations: Query<(&HoverRotate, &mut UiTransform)>,
        time: Res<Time>,
    ) {
        trace!("HoverRotate::animate");
        let lerp_factor = (HOVER_LERP_RATE * time.delta_secs()).min(1.0);

        for (interaction, root_children) in parents.iter() {
            let hovered = matches!(interaction, Interaction::Hovered | Interaction::Pressed);
            let mut stack: Vec<Entity> = root_children.iter().collect();
            while let Some(entity) = stack.pop() {
                if let Ok((rotate, mut transform)) = rotations.get_mut(entity) {
                    let target_degrees = if hovered { rotate.target_degrees } else { 0.0 };
                    let current_degrees = transform.rotation.as_radians().to_degrees();
                    let next_degrees =
                        current_degrees + (target_degrees - current_degrees) * lerp_factor;
                    transform.rotation = Rot2::radians(next_degrees.to_radians());
                }

                if let Ok(grandchildren) = children_query.get(entity) {
                    stack.extend(grandchildren.iter());
                }
            }
        }
    }
}
