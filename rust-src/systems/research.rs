use bevy::prelude::*;

#[derive(Component)]
pub struct ResearchEntity;

pub fn cleanup_research(mut commands: Commands, entities: Query<Entity, With<ResearchEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
