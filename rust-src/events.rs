use bevy::prelude::*;

#[derive(Event)]
pub struct SceneChangeEvent {
    pub target: String,
    pub mission_id: Option<String>,
    pub dialogue_id: Option<String>,
}

#[derive(Event)]
pub struct CombatShieldEvent {
    pub shield_remaining: f32,
    pub max_shield: f32,
}

#[derive(Event)]
pub struct CombatBossPhaseEvent {
    pub phase: u32,
    pub total_phases: u32,
}

#[derive(Event)]
pub struct CombatScoreEvent {
    pub score: u32,
}

#[derive(Event)]
pub struct CombatBombEvent {
    pub bombs_remaining: u32,
}

#[derive(Event)]
pub struct CombatBaseHitEvent {
    pub base_hp: f32,
    pub max_base_hp: f32,
}

#[derive(Event)]
pub struct MissionCompleteEvent {
    pub mission_id: String,
    pub score: u32,
    pub scrap_earned: u32,
    pub data_cores_earned: u32,
    pub story_beat: Option<String>,
}

#[derive(Event)]
pub struct FactionChoiceEvent {
    pub dialogue_id: String,
    pub faction: String,
}

#[derive(Event)]
pub struct PowerupCollectedEvent {
    pub powerup_type: crate::components::powerup::PowerupType,
}

#[derive(Event)]
pub struct EnemyKilledEvent {
    pub score: u32,
}

#[derive(Event)]
pub struct WaveCompleteEvent;
