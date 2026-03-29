use bevy::prelude::*;
use std::f32::consts::PI;

use crate::components::bullet::*;
use crate::components::combat::*;
use crate::components::player::*;
use crate::data::weapons::{self, WeaponId};
use crate::resources::campaign::CampaignState;
use crate::textures::TextureHandles;

pub fn player_fire_system(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    paused: Res<CombatPaused>,
    rapid_fire: Res<RapidFireTimer>,
    campaign: Res<CampaignState>,
    tex: Res<TextureHandles>,
    mut query: Query<(&Transform, &mut FireCooldown, &PlayerAlive), With<Player>>,
) {
    if paused.0 {
        return;
    }

    let Ok((transform, mut cooldown, alive)) = query.single_mut() else {
        return;
    };

    if !alive.0 {
        return;
    }

    let is_firing = keyboard.pressed(KeyCode::Space) || mouse.pressed(MouseButton::Left);
    if !is_firing {
        return;
    }

    cooldown.timer.tick(time.delta());
    if !cooldown.timer.finished() {
        return;
    }

    // Get weapon config with ship buffs
    let weapon_id = WeaponId::from_str(&campaign.equipped_weapon_id).unwrap_or(WeaponId::PulseCannon);
    let mut config = weapons::resolve_weapon_config(weapon_id, &campaign.research_unlocked, rapid_fire.active);

    // Apply ship passive buffs
    if let Some(ship) = crate::data::ships::find_ship(&campaign.equipped_ship) {
        config.fire_rate *= ship.fire_rate_mult;
        config.damage *= ship.damage_mult;
        config.cooldown = 1000.0 / config.fire_rate;
    }

    // Reset cooldown
    cooldown.timer = Timer::from_seconds(config.cooldown / 1000.0, TimerMode::Once);

    let px = transform.translation.x;
    let py = transform.translation.y + 8.0; // Fire from top of ship

    let Some(bullet_img) = &tex.bullet_player else {
        return;
    };

    // Fire spread
    let count = config.bullet_count;
    let spread_rad = config.spread.to_radians();
    let base_angle = PI / 2.0; // Up in Bevy coords

    for i in 0..count {
        let angle_offset = if count > 1 {
            (i as f32 / (count - 1) as f32 - 0.5) * spread_rad
        } else {
            0.0
        };
        let angle = base_angle + angle_offset;
        let vx = angle.cos() * config.bullet_speed;
        let vy = angle.sin() * config.bullet_speed;

        commands.spawn((
            Sprite {
                image: bullet_img.clone(),
                ..default()
            },
            Transform::from_xyz(px, py, 5.0)
                .with_rotation(Quat::from_rotation_z(angle - PI / 2.0)),
            Bullet,
            PlayerBullet,
            BulletDamage(config.damage),
            BulletVelocity(Vec2::new(vx, vy)),
            BulletLifetime {
                timer: Timer::from_seconds(4.0, TimerMode::Once),
            },
            CombatEntity,
        ));
    }
}
