use bevy::prelude::*;
use super::enemy::MovementPattern;

#[derive(Component)]
pub struct Boss;

#[derive(Clone)]
pub struct BossPhaseConfig {
    pub hp_threshold: f32,
    pub movement_pattern: MovementPattern,
    pub fire_rate: f32,
}

#[derive(Component)]
pub struct BossPhaseTracker {
    pub phases: Vec<BossPhaseConfig>,
    pub current_phase: usize,
}
