use bevy::prelude::*;

#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub enum PowerupType {
    Speed,
    Shield,
    Bomb,
    RapidFire,
}

#[derive(Component)]
pub struct Powerup {
    pub powerup_type: PowerupType,
}

#[derive(Component)]
pub struct PowerupVelocity(pub Vec2);
