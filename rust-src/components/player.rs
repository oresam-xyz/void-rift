use bevy::prelude::*;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Shield {
    pub current: f32,
    pub max: f32,
}

#[derive(Component)]
pub struct Speed(pub f32);

#[derive(Component)]
pub struct BombCount {
    pub current: u32,
    pub max: u32,
}

#[derive(Component)]
pub struct Invincible {
    pub timer: Timer,
}

#[derive(Component)]
pub struct PlayerAlive(pub bool);

#[derive(Component)]
pub struct FireCooldown {
    pub timer: Timer,
}
