use bevy::prelude::*;
use std::f32::consts::PI;

use crate::components::boss::*;
use crate::components::bullet::*;
use crate::components::combat::*;
use crate::components::enemy::*;
use crate::components::player::Player;
use crate::resources::campaign::CampaignState;
use crate::textures::TextureHandles;

/// Regular enemy firing system — aimed bullets toward player
pub fn enemy_fire_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<CombatPaused>,
    settings: Res<crate::resources::settings::SettingsState>,
    tex: Res<TextureHandles>,
    player_query: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut EnemyFireTimer), (With<Enemy>, Without<Boss>)>,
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

    let bullet_count = match settings.difficulty {
        crate::resources::settings::Difficulty::Easy => 1,
        crate::resources::settings::Difficulty::Normal => 2,
        crate::resources::settings::Difficulty::Hard => 3,
        crate::resources::settings::Difficulty::Nightmare => 4,
    };
    let spread = if bullet_count > 1 { 15.0 } else { 0.0 };

    for (enemy_tf, mut fire_timer) in enemies.iter_mut() {
        fire_timer.timer.tick(time.delta());

        if fire_timer.timer.just_finished() {
            let origin = enemy_tf.translation.truncate();
            fire_aimed(&mut commands, bullet_img, &tex, origin, player_pos, bullet_count, 180.0, spread, 12.0, false);
        }
    }
}

/// Boss firing system — fires patterns based on phase
pub fn boss_fire_system(
    mut commands: Commands,
    time: Res<Time>,
    paused: Res<CombatPaused>,
    tex: Res<TextureHandles>,
    campaign: Res<CampaignState>,
    player_query: Query<&Transform, With<Player>>,
    mut bosses: Query<(&Transform, &mut EnemyFireTimer, &BossPhaseTracker), With<Boss>>,
    mut spiral_angle: Local<f32>,
) {
    if paused.0 {
        return;
    }

    let player_pos = player_query
        .single()
        .map(|t| t.translation.truncate())
        .unwrap_or(Vec2::ZERO);

    let mission_id = campaign.current_mission_id.as_deref().unwrap_or("");

    for (boss_tf, mut fire_timer, phase_tracker) in bosses.iter_mut() {
        fire_timer.timer.tick(time.delta());

        if fire_timer.timer.just_finished() {
            let origin = boss_tf.translation.truncate();
            let phase = phase_tracker.current_phase;

            match mission_id {
                "act1_boss" => fire_act1_boss_pattern(&mut commands, &tex, origin, player_pos, phase, &mut spiral_angle),
                "act2_boss" => fire_act2_boss_pattern(&mut commands, &tex, origin, player_pos, phase, &mut spiral_angle),
                _ => fire_act1_boss_pattern(&mut commands, &tex, origin, player_pos, phase, &mut spiral_angle),
            }
        }
    }
}

// ── Act 1 Boss: Dreadnought ─────────────────────────────────────────────────

fn fire_act1_boss_pattern(
    commands: &mut Commands,
    tex: &TextureHandles,
    origin: Vec2,
    player_pos: Vec2,
    phase: usize,
    _spiral: &mut f32,
) {
    let bullet_img = tex.bullet_boss.as_ref().or(tex.bullet_enemy.as_ref());
    let Some(img) = bullet_img else { return };
    let enemy_img = tex.bullet_enemy.as_ref().unwrap_or(img);

    match phase {
        0 => {
            // Phase 0: aimed burst (3 bullets, 180 speed, 20° spread)
            fire_aimed(commands, img, tex, origin, player_pos, 3, 180.0, 20.0, 15.0, true);
        }
        _ => {
            // Phase 1: radial (8 bullets) + aimed (5 bullets, 30° spread)
            fire_radial(commands, img, origin, 8, 200.0, 0.0, 15.0);
            fire_aimed(commands, enemy_img, tex, origin, player_pos, 5, 220.0, 30.0, 12.0, true);
        }
    }
}

// ── Act 2 Boss: Silence Shard ───────────────────────────────────────────────

fn fire_act2_boss_pattern(
    commands: &mut Commands,
    tex: &TextureHandles,
    origin: Vec2,
    player_pos: Vec2,
    phase: usize,
    spiral_angle: &mut f32,
) {
    let bullet_img = tex.bullet_boss.as_ref().or(tex.bullet_enemy.as_ref());
    let Some(img) = bullet_img else { return };

    match phase {
        0 => {
            // Phase 0: spiral (single bullet, rotating 18°)
            fire_spiral(commands, img, origin, spiral_angle, 18.0_f32.to_radians(), 180.0, 18.0);
        }
        1 => {
            // Phase 1: radial (12 bullets)
            fire_radial(commands, img, origin, 12, 200.0, 0.0, 18.0);
        }
        _ => {
            // Phase 2: wave aimed (5 bullets, 40° spread) + radial (16 bullets)
            fire_aimed(commands, img, tex, origin, player_pos, 5, 160.0, 40.0, 15.0, true);
            fire_radial(commands, img, origin, 16, 220.0, 0.0, 20.0);
        }
    }
}

// ── Pattern helpers ─────────────────────────────────────────────────────────

fn fire_aimed(
    commands: &mut Commands,
    img: &Handle<Image>,
    _tex: &TextureHandles,
    origin: Vec2,
    target: Vec2,
    count: u32,
    speed: f32,
    spread_deg: f32,
    damage: f32,
    is_boss: bool,
) {
    let dx = target.x - origin.x;
    let dy = target.y - origin.y;
    let base_angle = dy.atan2(dx);
    let spread_rad = spread_deg.to_radians();

    for i in 0..count {
        let offset = if count > 1 {
            (i as f32 / (count - 1) as f32 - 0.5) * spread_rad
        } else {
            0.0
        };
        let angle = base_angle + offset;
        let vx = angle.cos() * speed;
        let vy = angle.sin() * speed;

        commands.spawn((
            Sprite { image: img.clone(), ..default() },
            Transform::from_xyz(origin.x, origin.y, 4.0)
                .with_rotation(Quat::from_rotation_z(angle - PI / 2.0)),
            Bullet,
            EnemyBullet,
            BulletDamage(damage),
            BulletVelocity(Vec2::new(vx, vy)),
            BulletLifetime { timer: Timer::from_seconds(if is_boss { 5.0 } else { 4.0 }, TimerMode::Once) },
            CombatEntity,
        ));
    }
}

fn fire_radial(
    commands: &mut Commands,
    img: &Handle<Image>,
    origin: Vec2,
    count: u32,
    speed: f32,
    rot_offset: f32,
    damage: f32,
) {
    let step = (PI * 2.0) / count as f32;
    for i in 0..count {
        let angle = step * i as f32 + rot_offset;
        let vx = angle.cos() * speed;
        let vy = angle.sin() * speed;

        commands.spawn((
            Sprite { image: img.clone(), ..default() },
            Transform::from_xyz(origin.x, origin.y, 4.0)
                .with_rotation(Quat::from_rotation_z(angle - PI / 2.0)),
            Bullet,
            EnemyBullet,
            BulletDamage(damage),
            BulletVelocity(Vec2::new(vx, vy)),
            BulletLifetime { timer: Timer::from_seconds(5.0, TimerMode::Once) },
            CombatEntity,
        ));
    }
}

fn fire_spiral(
    commands: &mut Commands,
    img: &Handle<Image>,
    origin: Vec2,
    spiral_angle: &mut f32,
    rotation_step: f32,
    speed: f32,
    damage: f32,
) {
    *spiral_angle += rotation_step;
    let vx = spiral_angle.cos() * speed;
    let vy = spiral_angle.sin() * speed;

    commands.spawn((
        Sprite { image: img.clone(), ..default() },
        Transform::from_xyz(origin.x, origin.y, 4.0)
            .with_rotation(Quat::from_rotation_z(*spiral_angle - PI / 2.0)),
        Bullet,
        EnemyBullet,
        BulletDamage(damage),
        BulletVelocity(Vec2::new(vx, vy)),
        BulletLifetime { timer: Timer::from_seconds(5.0, TimerMode::Once) },
        CombatEntity,
    ));
}
