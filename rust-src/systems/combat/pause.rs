use bevy::prelude::*;

use crate::components::combat::CombatPaused;
use crate::states::GameState;

pub fn pause_toggle_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut paused: ResMut<CombatPaused>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        paused.0 = !paused.0;
    }
}
