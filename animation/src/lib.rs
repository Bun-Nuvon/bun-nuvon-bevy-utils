#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

pub use animate::*;
use bevy::{
    animation::AnimationPlayer,
    ecs::{
        change_detection::DetectChanges,
        entity::Entity,
        system::{Commands, Populated, Res},
    },
    state::state::{State, States},
    transform::components::Transform,
    ui::{UiTransform, Val2},
};
pub use plugin::AnimationPlugin;

mod animate;
mod plugin;

fn init_animation(
    mut commands: Commands,
    entity: Entity,
    animate: &Animate,
    transform_option: Option<&Transform>,
    ui_transform_option: Option<&UiTransform>,
) {
    let transform = transform_option.cloned().unwrap_or_default();
    let mut ui_transform = ui_transform_option.cloned().unwrap_or_default();

    if let Some(ref init) = animate.init {
        if animate.delay == 0.0 {
            match init {
                InitialAnimateValue::Translate(start) => {
                    commands
                        .entity(entity)
                        .try_insert(transform.with_translation(*start));
                }
                InitialAnimateValue::Rotate(start) => {
                    commands
                        .entity(entity)
                        .try_insert(transform.with_rotation(*start));
                }
                InitialAnimateValue::Scale(start) => {
                    commands
                        .entity(entity)
                        .try_insert(transform.with_scale(*start));
                }
                // Handled below
                InitialAnimateValue::UiTranslate(..) => {}
                InitialAnimateValue::UiRotate(start) => {
                    ui_transform.rotation = *start;
                    commands.entity(entity).try_insert(ui_transform);
                }
                InitialAnimateValue::UiScale(start) => {
                    ui_transform.scale = *start;
                    commands.entity(entity).try_insert(ui_transform);
                }
            }
        }

        // This struct must always be added to make ui translation work
        if let InitialAnimateValue::UiTranslate(start) = init {
            commands.entity(entity).try_insert((
                UiTransform::from_translation(Val2::px(start.x, start.y)),
                AnimatableUiTranslation(*start),
            ));
        }
    }
}

/// Helper system to replay animations after a state change.
/// Make sure to that [Animate::remove_on_finish] is set to `false` for animations you want to repeat
pub fn replay_animations_on_state_change<S: States>(
    mut commands: Commands,
    state: Res<State<S>>,
    mut query: Populated<(
        Entity,
        &Animate,
        &mut AnimationPlayer,
        Option<&Transform>,
        Option<&UiTransform>,
    )>,
) {
    if !state.is_changed() {
        return;
    }

    for (entity, animate, mut player, transform_option, ui_transform_option) in query.iter_mut() {
        if !animate.remove_on_finish {
            if let Some(node_index) = animate.node_index {
                player.play(node_index).replay();
            }

            init_animation(
                commands.reborrow(),
                entity,
                animate,
                transform_option,
                ui_transform_option,
            );

            continue;
        }
    }
}
