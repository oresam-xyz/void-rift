use bevy::prelude::*;

use crate::components::combat::*;
use crate::components::enemy::Enemy;
use crate::events::CombatBaseHitEvent;
use crate::states::GameState;

pub fn base_defense_system(
    mut commands: Commands,
    mut base: ResMut<BaseDefense>,
    paused: Res<CombatPaused>,
    mut base_hit_events: EventWriter<CombatBaseHitEvent>,
    mut next_state: ResMut<NextState<GameState>>,
    enemies: Query<(Entity, &Transform), With<Enemy>>,
) {
    if paused.0 {
        return;
    }

    for (entity, transform) in enemies.iter() {
        // If enemy reaches the bottom of the play area
        if transform.translation.y < -340.0 {
            base.hp = (base.hp - 20.0).max(0.0);
            commands.entity(entity).despawn();

            base_hit_events.write(CombatBaseHitEvent {
                base_hp: base.hp,
                max_base_hp: base.max_hp,
            });

            if base.hp <= 0.0 {
                next_state.set(GameState::GameOver);
            }
        }
    }
}
