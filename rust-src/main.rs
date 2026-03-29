#![allow(dead_code)]

mod components;
mod data;
mod events;
mod resources;
mod states;
mod systems;
mod textures;
mod ui;

use bevy::prelude::*;
use bevy_egui::EguiPlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "VOID RIFT".to_string(),
                resolution: (960.0, 720.0).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(EguiPlugin { enable_multipass_for_primary_context: false })
        .init_state::<states::GameState>()
        .insert_resource(ClearColor(Color::srgb_u8(8, 8, 15)))
        // Resources
        .init_resource::<resources::campaign::CampaignState>()
        .init_resource::<resources::settings::SettingsState>()
        .init_resource::<textures::TextureHandles>()
        // Events
        .add_event::<events::SceneChangeEvent>()
        .add_event::<events::MissionCompleteEvent>()
        .add_event::<events::FactionChoiceEvent>()
        .add_event::<events::CombatScoreEvent>()
        .add_event::<events::CombatShieldEvent>()
        .add_event::<events::CombatBossPhaseEvent>()
        .add_event::<events::CombatBombEvent>()
        .add_event::<events::CombatBaseHitEvent>()
        .add_event::<events::PowerupCollectedEvent>()
        .add_event::<events::EnemyKilledEvent>()
        .add_event::<events::WaveCompleteEvent>()
        // Boot systems
        .add_systems(OnEnter(states::GameState::Boot), systems::boot::setup_boot)
        .add_systems(
            Update,
            systems::boot::check_boot_done.run_if(in_state(states::GameState::Boot)),
        )
        // Main menu systems
        .add_systems(OnEnter(states::GameState::MainMenu), systems::main_menu::setup_main_menu)
        .add_systems(
            Update,
            systems::main_menu::main_menu_ui.run_if(in_state(states::GameState::MainMenu)),
        )
        .add_systems(OnExit(states::GameState::MainMenu), systems::main_menu::cleanup_main_menu)
        // Sector map systems
        .add_systems(OnEnter(states::GameState::SectorMap), systems::sector_map::setup_sector_map)
        .add_systems(
            Update,
            systems::sector_map::sector_map_ui.run_if(in_state(states::GameState::SectorMap)),
        )
        .add_systems(OnExit(states::GameState::SectorMap), systems::sector_map::cleanup_sector_map)
        // Briefing systems
        .add_systems(OnEnter(states::GameState::Briefing), systems::briefing::setup_briefing)
        .add_systems(
            Update,
            systems::briefing::briefing_ui.run_if(in_state(states::GameState::Briefing)),
        )
        .add_systems(OnExit(states::GameState::Briefing), systems::briefing::cleanup_briefing)
        // Combat systems
        .add_systems(
            OnEnter(states::GameState::Combat),
            systems::combat::setup::setup_combat,
        )
        .add_systems(Update, systems::combat::pause::pause_toggle_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::movement::player_movement_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::firing::player_fire_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::enemy_ai::enemy_movement_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::bullet_update::bullet_update_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::waves::wave_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::collision::collision_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::base_defense::base_defense_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::bullet_patterns::enemy_fire_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::bullet_patterns::boss_fire_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::boss_phase::boss_phase_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(Update, systems::combat::autorepair::autorepair_system.run_if(in_state(states::GameState::Combat)))
        .add_systems(
            Update,
            ui::combat_hud::combat_hud_ui.run_if(in_state(states::GameState::Combat)),
        )
        .add_systems(
            OnExit(states::GameState::Combat),
            systems::combat::cleanup::cleanup_combat,
        )
        // Result systems
        .add_systems(OnEnter(states::GameState::Result), systems::result::setup_result)
        .add_systems(
            Update,
            systems::result::result_ui.run_if(in_state(states::GameState::Result)),
        )
        .add_systems(OnExit(states::GameState::Result), systems::result::cleanup_result)
        // Research systems
        .add_systems(
            Update,
            ui::research_tree::research_ui.run_if(in_state(states::GameState::Research)),
        )
        .add_systems(OnExit(states::GameState::Research), systems::research::cleanup_research)
        // Equipment systems
        .add_systems(OnEnter(states::GameState::Equipment), ui::equipment::setup_equipment)
        .add_systems(
            Update,
            ui::equipment::equipment_ui.run_if(in_state(states::GameState::Equipment)),
        )
        .add_systems(OnExit(states::GameState::Equipment), ui::equipment::cleanup_equipment)
        // Dialogue systems
        .add_systems(OnEnter(states::GameState::Dialogue), systems::dialogue::setup_dialogue)
        .add_systems(
            Update,
            systems::dialogue::dialogue_ui.run_if(in_state(states::GameState::Dialogue)),
        )
        .add_systems(OnExit(states::GameState::Dialogue), systems::dialogue::cleanup_dialogue)
        // Game over systems
        .add_systems(OnEnter(states::GameState::GameOver), systems::game_over::setup_game_over)
        .add_systems(
            Update,
            systems::game_over::game_over_ui.run_if(in_state(states::GameState::GameOver)),
        )
        .add_systems(OnExit(states::GameState::GameOver), systems::game_over::cleanup_game_over)
        // Victory systems
        .add_systems(OnEnter(states::GameState::Victory), systems::victory::setup_victory)
        .add_systems(
            Update,
            systems::victory::victory_ui.run_if(in_state(states::GameState::Victory)),
        )
        .add_systems(OnExit(states::GameState::Victory), systems::victory::cleanup_victory)
        // Parallax (runs in combat and sector map)
        .add_systems(
            Update,
            systems::parallax::parallax_system
                .run_if(in_state(states::GameState::Combat).or(in_state(states::GameState::SectorMap))),
        )
        // Save system (runs in Last schedule to catch all changes)
        .add_systems(Last, resources::save::auto_save_system)
        // Load save on startup
        .add_systems(Startup, resources::save::load_on_startup)
        .run();
}
