use bevy::prelude::*;
use rand::Rng;

use crate::components::bullet::*;
use crate::components::combat::*;
use crate::components::enemy::*;
use crate::components::player::*;
use crate::components::powerup::*;
use crate::events::*;
use crate::resources::campaign::CampaignState;
use crate::resources::settings::SettingsState;
use crate::textures::TextureHandles;

const BULLET_ENEMY_RADIUS: f32 = 14.0;
const BULLET_PLAYER_RADIUS: f32 = 18.0;
const PLAYER_POWERUP_RADIUS: f32 = 16.0;

pub fn collision_system(
    mut commands: Commands,
    paused: Res<CombatPaused>,
    tex: Res<TextureHandles>,
    campaign: Res<CampaignState>,
    settings: Res<SettingsState>,
    mut score: ResMut<CombatScore>,
    mut scrap_earned: ResMut<CombatScrapEarned>,
    mut enemy_killed_events: EventWriter<EnemyKilledEvent>,
    mut player_query: Query<(&Transform, &PlayerAlive, &mut Shield, &mut Invincible, &mut BombCount, &mut Speed), With<Player>>,
    player_bullets: Query<(Entity, &Transform, &BulletDamage, Option<&Piercing>), With<PlayerBullet>>,
    enemy_bullets: Query<(Entity, &Transform, &BulletDamage), (With<EnemyBullet>, Without<PlayerBullet>)>,
    mut enemies: Query<(Entity, &Transform, &mut Health, &ScrapValue), With<Enemy>>,
    powerups: Query<(Entity, &Transform, &Powerup)>,
) {
    if paused.0 {
        return;
    }

    // Need to use unsafe query access since we need mutable + immutable from same query
    let Ok((player_tf, player_alive, mut shield, mut invincible, mut bombs, mut speed)) = player_query.single_mut() else {
        return;
    };

    if !player_alive.0 {
        return;
    }

    let player_pos = player_tf.translation.truncate();

    // Player bullets → Enemies
    for (bullet_entity, bullet_tf, bullet_dmg, piercing) in player_bullets.iter() {
        let bullet_pos = bullet_tf.translation.truncate();

        for (enemy_entity, enemy_tf, mut health, scrap_value) in enemies.iter_mut() {
            let enemy_pos = enemy_tf.translation.truncate();
            let dist = bullet_pos.distance(enemy_pos);

            if dist < BULLET_ENEMY_RADIUS {
                health.current -= bullet_dmg.0;

                if piercing.is_none() {
                    commands.entity(bullet_entity).despawn();
                }

                if health.current <= 0.0 {
                    score.0 += scrap_value.0 * 10;
                    let mut scrap = scrap_value.0;
                    if campaign.equipped_special.as_deref() == Some("special_scrapmagnet") {
                        scrap = (scrap as f32 * 1.3).round() as u32;
                    }
                    scrap_earned.0 += scrap;
                    enemy_killed_events.write(EnemyKilledEvent { score: score.0 });

                    // Maybe spawn powerup
                    let mut rng = rand::thread_rng();
                    if rng.gen::<f32>() < 0.2 {
                        let powerup_type = match rng.gen_range(0..4) {
                            0 => PowerupType::Speed,
                            1 => PowerupType::Shield,
                            2 => PowerupType::Bomb,
                            _ => PowerupType::RapidFire,
                        };
                        if let (Some(img), Some(layout)) = (&tex.powerup_sheet, &tex.powerup_layout) {
                            let frame = match powerup_type {
                                PowerupType::Speed => 0,
                                PowerupType::Shield => 1,
                                PowerupType::Bomb => 2,
                                PowerupType::RapidFire => 3,
                            };
                            commands.spawn((
                                Sprite {
                                    image: img.clone(),
                                    texture_atlas: Some(TextureAtlas {
                                        layout: layout.clone(),
                                        index: frame,
                                    }),
                                    ..default()
                                },
                                Transform::from_xyz(enemy_pos.x, enemy_pos.y, 6.0),
                                Powerup { powerup_type },
                                PowerupVelocity(Vec2::new(0.0, -40.0)),
                                CombatEntity,
                            ));
                        }
                    }

                    commands.entity(enemy_entity).despawn();
                }

                break;
            }
        }
    }

    // Enemy bullets → Player
    let is_invincible = !invincible.timer.finished();

    if !is_invincible {
        for (bullet_entity, bullet_tf, bullet_dmg) in enemy_bullets.iter() {
            let bullet_pos = bullet_tf.translation.truncate();
            let dist = bullet_pos.distance(player_pos);

            if dist < BULLET_PLAYER_RADIUS {
                let dmg = bullet_dmg.0 * settings.difficulty.damage_mult();
                shield.current = (shield.current - dmg).max(0.0);
                commands.entity(bullet_entity).despawn();

                // Start invincibility
                invincible.timer = Timer::from_seconds(1.5, TimerMode::Once);

                break;
            }
        }
    }

    // Player → Powerups
    for (powerup_entity, powerup_tf, powerup) in powerups.iter() {
        let powerup_pos = powerup_tf.translation.truncate();
        let dist = player_pos.distance(powerup_pos);

        if dist < PLAYER_POWERUP_RADIUS {
            match powerup.powerup_type {
                PowerupType::Speed => { speed.0 *= 1.3; }
                PowerupType::Shield => {
                    shield.current = (shield.current + 30.0).min(shield.max);
                }
                PowerupType::Bomb => { bombs.current += 1; }
                PowerupType::RapidFire => { /* handled by rapid fire timer */ }
            }
            commands.entity(powerup_entity).despawn();
        }
    }
}
