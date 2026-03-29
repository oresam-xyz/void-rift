use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Boot,
    MainMenu,
    SectorMap,
    Briefing,
    Combat,
    Result,
    Research,
    Equipment,
    Dialogue,
    GameOver,
    Victory,
}
