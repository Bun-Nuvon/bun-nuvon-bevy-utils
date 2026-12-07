use bevy::{
    animation::{
        AnimatedBy, AnimationClip, AnimationPlayer,
        graph::{AnimationGraph, AnimationGraphHandle},
    },
    app::{App, Plugin, Update},
    asset::Assets,
    ecs::{
        lifecycle::Add,
        observer::On,
        query::Changed,
        system::{Commands, Populated, Query, ResMut},
    },
    time::DelayedCommandsExt,
    transform::components::Transform,
    ui::{UiTransform, Val2},
};

use crate::{
    animate::{AnimatableUiTranslation, Animate},
    init_animation,
};

/// Plugin for handling animations using [Animate]
pub struct AnimationPlugin;

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_animatable_ui_translation)
            .add_observer(on_add_animate);
    }
}

fn sync_animatable_ui_translation(
    mut query: Populated<
        (&mut UiTransform, &AnimatableUiTranslation),
        Changed<AnimatableUiTranslation>,
    >,
) {
    query
        .par_iter_mut()
        .for_each(|(mut transform, AnimatableUiTranslation(translation))| {
            transform.translation = Val2::px(translation.x, translation.y);
        });
}

fn on_add_animate(
    trigger: On<Add<Animate>>,
    mut commands: Commands,
    mut animates: Query<(&mut Animate, Option<&Transform>, Option<&UiTransform>)>,
    mut animations: ResMut<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let entity = trigger.entity;

    if let Ok((mut animate, transform_option, ui_transform_option)) = animates.get_mut(entity) {
        let animation_handle = animations.add(animate.animation.clone());

        let (graph, node_index) = AnimationGraph::from_clip(animation_handle);
        let graph_handle = graphs.add(graph);
        animate.node_index = Some(node_index);

        let mut player = AnimationPlayer::default();

        player.play(node_index);

        init_animation(
            commands.reborrow(),
            entity,
            &animate,
            transform_option,
            ui_transform_option,
        );

        commands
            .delayed()
            .secs(animate.delay)
            .entity(entity)
            // TODO: repeatable animations?
            .remove_if::<Animate>(|| animate.remove_on_finish)
            .try_insert((
                player,
                AnimationGraphHandle(graph_handle),
                animate.target_id,
                AnimatedBy(entity),
            ));
    }
}
