use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovementMode {
    Wasd,
    Mouse,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct SettingsState {
    pub movement_mode: MovementMode,
    pub master_volume: f32,
    pub sfx_volume: f32,
    pub music_volume: f32,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            movement_mode: MovementMode::Wasd,
            master_volume: 0.7,
            sfx_volume: 0.8,
            music_volume: 0.5,
        }
    }
}
