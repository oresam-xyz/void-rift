use bevy::prelude::*;

#[derive(Component)]
pub struct Bullet;

#[derive(Component)]
pub struct PlayerBullet;

#[derive(Component)]
pub struct EnemyBullet;

#[derive(Component)]
pub struct BulletDamage(pub f32);

#[derive(Component)]
pub struct Piercing;

#[derive(Component)]
pub struct Homing {
    pub steer_strength: f32,
}

#[derive(Component)]
pub struct BulletVelocity(pub Vec2);

#[derive(Component)]
pub struct BulletLifetime {
    pub timer: Timer,
}
