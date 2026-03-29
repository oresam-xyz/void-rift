use bevy::prelude::*;
use rand::Rng;

use crate::components::boss::*;
use crate::components::combat::*;
use crate::components::enemy::*;
use crate::data::missions::get_missions;
use crate::resources::campaign::CampaignState;
use crate::states::GameState;
use crate::textures::TextureHandles;

pub fn wave_system(
    mut commands: Commands,
    time: Res<Time>,
    mut wave_tracker: ResMut<WaveTracker>,
    paused: Res<CombatPaused>,
    campaign: Res<CampaignState>,
    tex: Res<TextureHandles>,
    mut next_state: ResMut<NextState<GameState>>,
    score: Option<Res<CombatScore>>,
    scrap_earned: Option<Res<CombatScrapEarned>>,
    enemies: Query<Entity, With<Enemy>>,
) {
    if paused.0 {
        return;
    }

    // Tick wave timer
    wave_tracker.wave_timer.tick(time.delta());

    // Count alive enemies
    let alive_count = enemies.iter().count() as u32;
    wave_tracker.enemies_alive = alive_count;

    // Handle victory transition (must come before the early return)
    if wave_tracker.mission_complete {
        if wave_tracker.wave_timer.finished() {
            next_state.set(GameState::Result);
        }
        return;
    }

    // If timer fired and no enemies alive, spawn next wave
    if wave_tracker.wave_timer.finished() && alive_count == 0 {
        let mission_id = campaign.current_mission_id.clone().unwrap_or("act1_m1".to_string());
        let missions = get_missions();
        let mission = missions.iter().find(|m| m.id == mission_id.as_str());
        let is_boss = mission.map(|m| m.is_boss).unwrap_or(false);

        if is_boss && wave_tracker.current_wave == 0 {
            spawn_boss(&mut commands, &tex, &mission_id, &time);
            wave_tracker.current_wave = 1;
            wave_tracker.wave_started = true;
            return;
        }

        if wave_tracker.current_wave >= wave_tracker.total_waves {
            // Victory!
            wave_tracker.mission_complete = true;

            let scrap_reward = mission.map(|m| m.scrap_reward).unwrap_or(0);
            let kill_scrap = scrap_earned.as_ref().map(|s| s.0).unwrap_or(0);
            let data_core_reward = mission.map(|m| m.data_core_reward).unwrap_or(0);
            let story_beat = mission.and_then(|m| m.story_beat.map(|s| s.to_string()));
            let current_score = score.as_ref().map(|s| s.0).unwrap_or(0);

            commands.insert_resource(MissionResult {
                mission_id,
                score: current_score,
                scrap_earned: scrap_reward + kill_scrap,
                data_cores_earned: data_core_reward,
                story_beat,
            });

            // Delay transition
            wave_tracker.wave_timer = Timer::from_seconds(1.2, TimerMode::Once);
            return;
        }

        // Spawn next wave
        spawn_wave(&mut commands, &tex, wave_tracker.current_wave, wave_tracker.total_waves, &time);
        wave_tracker.current_wave += 1;
        wave_tracker.wave_started = true;
        wave_tracker.wave_timer = Timer::from_seconds(0.8, TimerMode::Once);
    }
}

#[derive(Resource)]
pub struct MissionResult {
    pub mission_id: String,
    pub score: u32,
    pub scrap_earned: u32,
    pub data_cores_earned: u32,
    pub story_beat: Option<String>,
}

fn spawn_wave(
    commands: &mut Commands,
    tex: &TextureHandles,
    wave_idx: usize,
    total_waves: usize,
    time: &Time,
) {
    let mut rng = rand::thread_rng();
    let spawn_time = time.elapsed_secs();

    // Use hardcoded wave data
    let wave_defs = crate::data::waves::get_waves(total_waves as u32);
    let wave_def = wave_defs.get(wave_idx);

    if let Some(wave) = wave_def {
        let enemy_count = wave.enemies.len();
        for (i, entry) in wave.enemies.iter().enumerate() {
            let img = match entry.enemy_type {
                "gunship" => &tex.enemy_gunship,
                _ => &tex.enemy_scout,
            };

            if let Some(img) = img {
                let x = if enemy_count > 1 {
                    -200.0 + (i as f32) * (400.0 / (enemy_count - 1).max(1) as f32)
                } else {
                    0.0
                };
                let y = 360.0 + (i as f32) * 20.0;

                commands.spawn((
                    Sprite {
                        image: img.clone(),
                        ..default()
                    },
                    Transform::from_xyz(x, y, 5.0),
                    Enemy,
                    Health { current: entry.hp, max: entry.hp },
                    entry.pattern,
                    ScrapValue(entry.scrap),
                    EnemySpawnTime(spawn_time),
                    EnemyFireTimer {
                        timer: Timer::from_seconds(rng.gen_range(2.0..3.5), TimerMode::Repeating),
                    },
                    CombatEntity,
                ));
            }
        }
    }
}

fn spawn_boss(
    commands: &mut Commands,
    tex: &TextureHandles,
    mission_id: &str,
    time: &Time,
) {
    let is_silence = mission_id == "act2_boss";
    let hp = if is_silence { 600.0 } else { 400.0 };

    if let (Some(img), Some(layout)) = (&tex.boss_dreadnought, &tex.boss_layout) {
        let phases = if is_silence {
            vec![
                BossPhaseConfig {
                    hp_threshold: 0.6,
                    movement_pattern: MovementPattern::Circle,
                    fire_rate: 1.5,
                },
                BossPhaseConfig {
                    hp_threshold: 0.3,
                    movement_pattern: MovementPattern::SineWave,
                    fire_rate: 1.0,
                },
                BossPhaseConfig {
                    hp_threshold: 0.0,
                    movement_pattern: MovementPattern::Stationary,
                    fire_rate: 0.5,
                },
            ]
        } else {
            vec![
                BossPhaseConfig {
                    hp_threshold: 0.5,
                    movement_pattern: MovementPattern::Strafe,
                    fire_rate: 1.2,
                },
                BossPhaseConfig {
                    hp_threshold: 0.0,
                    movement_pattern: MovementPattern::Circle,
                    fire_rate: 0.8,
                },
            ]
        };

        commands.spawn((
            Sprite {
                image: img.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                }),
                ..default()
            },
            Transform::from_xyz(0.0, 260.0, 5.0),
            Enemy,
            Boss,
            Health {
                current: hp,
                max: hp,
            },
            BossPhaseTracker {
                phases,
                current_phase: 0,
            },
            MovementPattern::Strafe,
            ScrapValue(100),
            EnemySpawnTime(time.elapsed_secs()),
            EnemyFireTimer {
                timer: Timer::from_seconds(1.0, TimerMode::Repeating),
            },
            CombatEntity,
        ));
    }
}
