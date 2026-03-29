use bevy::prelude::*;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Health {
    pub current: f32,
    pub max: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum MovementPattern {
    DriftDown,
    SineWave,
    Strafe,
    Circle,
    Stationary,
}

#[derive(Component)]
pub struct ScrapValue(pub u32);

#[derive(Component)]
pub struct EnemySpawnTime(pub f32);

#[derive(Component)]
pub struct EnemyFireTimer {
    pub timer: Timer,
}
