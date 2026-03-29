use bevy::prelude::*;

use crate::states::GameState;
use crate::textures::{generate_all_textures, TextureHandles};

#[derive(Component)]
pub struct BootEntity;

pub fn setup_boot(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        BootEntity,
    ));
}

pub fn check_boot_done(
    mut next_state: ResMut<NextState<GameState>>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut handles: ResMut<TextureHandles>,
    boot_entities: Query<Entity, With<BootEntity>>,
    mut commands: Commands,
) {
    if !handles.generated {
        generate_all_textures(&mut images, &mut layouts, &mut handles);
    }

    // Cleanup boot entities
    for entity in boot_entities.iter() {
        commands.entity(entity).despawn();
    }

    next_state.set(GameState::MainMenu);
}
