use bevy::prelude::*;

use crate::components::combat::*;

pub fn cleanup_combat(
    mut commands: Commands,
    entities: Query<Entity, With<CombatEntity>>,
) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }

    commands.remove_resource::<CombatScore>();
    commands.remove_resource::<CombatScrapEarned>();
    commands.remove_resource::<BaseDefense>();
    commands.remove_resource::<CombatPaused>();
    commands.remove_resource::<RapidFireTimer>();
    commands.remove_resource::<WaveTracker>();
    // MissionResult is cleaned up in result::cleanup_result instead,
    // so the Result screen can read it after combat ends.
}
