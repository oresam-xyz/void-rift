use bevy::prelude::*;
use std::f32::consts::PI;

use crate::components::bullet::*;
use crate::components::combat::*;
use crate::components::enemy::*;
use crate::components::player::Player;
use crate::textures::TextureHandles;

pub fn enemy_fire_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<CombatPaused>,
    tex: Res<TextureHandles>,
    player_query: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut EnemyFireTimer), With<Enemy>>,
) {
    if paused.0 {
        return;
    }

    let player_pos = player_query
        .single()
        .map(|t| t.translation.truncate())
        .unwrap_or(Vec2::ZERO);

    let Some(bullet_img) = &tex.bullet_enemy else {
        return;
    };

    for (enemy_tf, mut fire_timer) in enemies.iter_mut() {
        fire_timer.timer.tick(time.delta());

        if fire_timer.timer.just_finished() {
            let origin = enemy_tf.translation.truncate();

            // Fire aimed bullet toward player
            let dx = player_pos.x - origin.x;
            let dy = player_pos.y - origin.y;
            let dist = (dx * dx + dy * dy).sqrt();

            if dist > 0.0 {
                let speed = 160.0;
                let vx = (dx / dist) * speed;
                let vy = (dy / dist) * speed;
                let angle = dy.atan2(dx);

                commands.spawn((
                    Sprite {
                        image: bullet_img.clone(),
                        ..default()
                    },
                    Transform::from_xyz(origin.x, origin.y, 4.0)
                        .with_rotation(Quat::from_rotation_z(angle - PI / 2.0)),
                    Bullet,
                    EnemyBullet,
                    BulletDamage(12.0),
                    BulletVelocity(Vec2::new(vx, vy)),
                    BulletLifetime {
                        timer: Timer::from_seconds(4.0, TimerMode::Once),
                    },
                    CombatEntity,
                ));
            }
        }
    }
}
