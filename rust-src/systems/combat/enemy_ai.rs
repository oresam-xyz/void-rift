use bevy::prelude::*;

use crate::components::combat::{CombatEntity, CombatPaused};
use crate::components::enemy::*;

pub fn enemy_movement_system(
    time: Res<Time>,
    paused: Res<CombatPaused>,
    mut query: Query<
        (&mut Transform, &MovementPattern, &EnemySpawnTime),
        (With<Enemy>, With<CombatEntity>),
    >,
) {
    if paused.0 {
        return;
    }

    let dt = time.delta_secs();

    for (mut transform, pattern, spawn_time) in query.iter_mut() {
        let elapsed = time.elapsed_secs() - spawn_time.0;
        let speed = 60.0_f32;
        let t = elapsed;

        let (vx, vy) = match pattern {
            MovementPattern::DriftDown => (0.0, -speed), // Down in Bevy is negative Y
            MovementPattern::SineWave => {
                let vx = (t * 2.0).sin() * speed * 1.5;
                let vy = -speed * 0.7;
                (vx, vy)
            }
            MovementPattern::Strafe => {
                let dir = if (t * 1.5).sin() > 0.0 { 1.0 } else { -1.0 };
                (dir * speed * 1.2, -speed * 0.5)
            }
            MovementPattern::Circle => {
                let vx = (t * 1.2).cos() * speed;
                let vy = (t * 0.6).sin() * speed * 0.5 - speed * 0.3;
                (vx, vy)
            }
            MovementPattern::Stationary => (0.0, 0.0),
        };

        transform.translation.x += vx * dt;
        transform.translation.y += vy * dt;

        // Clamp to play area
        transform.translation.x = transform.translation.x.clamp(-460.0, 460.0);
    }
}
