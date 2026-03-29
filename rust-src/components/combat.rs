use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct CombatScore(pub u32);

/// Tracks scrap earned from killing enemies during combat
#[derive(Resource, Default)]
pub struct CombatScrapEarned(pub u32);

#[derive(Resource)]
pub struct WaveTracker {
    pub current_wave: usize,
    pub total_waves: usize,
    pub wave_timer: Timer,
    pub enemies_alive: u32,
    pub wave_started: bool,
    pub mission_complete: bool,
}

#[derive(Resource)]
pub struct BaseDefense {
    pub hp: f32,
    pub max_hp: f32,
}

impl Default for BaseDefense {
    fn default() -> Self {
        Self {
            hp: 100.0,
            max_hp: 100.0,
        }
    }
}

#[derive(Resource, Default)]
pub struct CombatPaused(pub bool);

#[derive(Resource)]
pub struct RapidFireTimer {
    pub timer: Timer,
    pub active: bool,
}

impl Default for RapidFireTimer {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(5.0, TimerMode::Once),
            active: false,
        }
    }
}

/// Tag for entities that belong to the combat scene
#[derive(Component)]
pub struct CombatEntity;
