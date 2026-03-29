use bevy::prelude::*;

use crate::components::bullet::*;
use crate::components::combat::CombatPaused;

pub fn bullet_update_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<CombatPaused>,
    mut query: Query<(Entity, &mut Transform, &BulletVelocity, &mut BulletLifetime), With<Bullet>>,
) {
    if paused.0 {
        return;
    }

    let dt = time.delta_secs();

    for (entity, mut transform, velocity, mut lifetime) in query.iter_mut() {
        // Move bullet
        transform.translation.x += velocity.0.x * dt;
        transform.translation.y += velocity.0.y * dt;

        // Lifetime check
        lifetime.timer.tick(time.delta());
        if lifetime.timer.finished() {
            commands.entity(entity).despawn();
            continue;
        }

        // Out of bounds check
        let x = transform.translation.x;
        let y = transform.translation.y;
        if x < -540.0 || x > 540.0 || y < -420.0 || y > 420.0 {
            commands.entity(entity).despawn();
        }
    }
}
