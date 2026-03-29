use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementMode {
    Wasd,
    Mouse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
    Nightmare,
}

impl Difficulty {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Easy => "EASY",
            Self::Normal => "NORMAL",
            Self::Hard => "HARD",
            Self::Nightmare => "NIGHTMARE",
        }
    }

    pub fn hp_mult(&self) -> f32 {
        match self {
            Self::Easy => 0.7,
            Self::Normal => 1.0,
            Self::Hard => 1.3,
            Self::Nightmare => 1.6,
        }
    }

    pub fn fire_rate_mult(&self) -> f32 {
        match self {
            Self::Easy => 0.7,
            Self::Normal => 1.0,
            Self::Hard => 1.5,
            Self::Nightmare => 2.0,
        }
    }

    pub fn speed_mult(&self) -> f32 {
        match self {
            Self::Easy => 0.8,
            Self::Normal => 1.0,
            Self::Hard => 1.2,
            Self::Nightmare => 1.4,
        }
    }

    pub fn damage_mult(&self) -> f32 {
        match self {
            Self::Easy => 0.7,
            Self::Normal => 1.0,
            Self::Hard => 1.3,
            Self::Nightmare => 1.6,
        }
    }

    pub fn extra_enemies(&self) -> usize {
        match self {
            Self::Easy => 0,
            Self::Normal => 1,
            Self::Hard => 2,
            Self::Nightmare => 3,
        }
    }
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SettingsState {
    pub movement_mode: MovementMode,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
    pub difficulty: Difficulty,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            movement_mode: MovementMode::Wasd,
            master_volume: 0.7,
            sfx_volume: 0.8,
            music_volume: 0.5,
            difficulty: Difficulty::Normal,
        }
    }
}
