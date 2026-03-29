use bevy::prelude::*;
use rand::Rng;

use crate::components::combat::*;
use crate::components::parallax::ParallaxLayer;
use crate::components::player::*;
use crate::data::missions::get_missions;
use crate::data::weapons;
use crate::resources::campaign::CampaignState;
use crate::textures::TextureHandles;

pub fn setup_combat(
    mut commands: Commands,
    campaign: Res<CampaignState>,
    tex: Res<TextureHandles>,
) {
    let research = &campaign.research_unlocked;
    let mission_id = campaign.current_mission_id.clone().unwrap_or("act1_m1".to_string());
    let missions = get_missions();
    let mission = missions.iter().find(|m| m.id == mission_id.as_str());
    let total_waves = mission.map(|m| m.enemy_waves).unwrap_or(3) as usize;
    let _is_boss = mission.map(|m| m.is_boss).unwrap_or(false);

    // Camera
    commands.spawn((
        Camera2d,
        CombatEntity,
    ));

    // Player ship
    // Get ship buffs
    let ship = crate::data::ships::find_ship(&campaign.equipped_ship);
    let ship_shield_bonus = ship.as_ref().map(|s| s.shield_bonus).unwrap_or(0.0);
    let ship_speed_mult = ship.as_ref().map(|s| s.speed_mult).unwrap_or(1.0);

    let shield_hp = weapons::compute_shield_hp(research, campaign.equipped_shield.as_deref()) + ship_shield_bonus;
    let speed = weapons::compute_player_speed(research, campaign.equipped_engine.as_deref()) * ship_speed_mult;
    let bomb_count = weapons::compute_bomb_count(research, campaign.equipped_special.as_deref());

    // Select ship texture based on equipped ship
    let (ship_img, ship_layout) = match campaign.equipped_ship.as_str() {
        "falcon" => (&tex.ship_falcon, &tex.ship_falcon_layout),
        "raptor" => (&tex.ship_raptor, &tex.ship_raptor_layout),
        "void_wraith" => (&tex.ship_void_wraith, &tex.ship_void_wraith_layout),
        _ => (&tex.player_ship, &tex.player_ship_layout), // sparrow = default
    };

    if let (Some(img), Some(layout)) = (ship_img, ship_layout) {
        commands.spawn((
            Sprite {
                image: img.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: layout.clone(),
                    index: 0,
                }),
                ..default()
            },
            Transform::from_xyz(0.0, -200.0, 10.0),
            Player,
            Shield {
                current: shield_hp,
                max: shield_hp,
            },
            Speed(speed),
            BombCount {
                current: bomb_count,
                max: bomb_count,
            },
            PlayerAlive(true),
            Invincible {
                timer: Timer::from_seconds(0.0, TimerMode::Once),
            },
            FireCooldown {
                timer: Timer::from_seconds(0.25, TimerMode::Once),
            },
            CombatEntity,
        ));
    }

    // Parallax stars
    let mut rng = rand::thread_rng();
    let star_textures = [
        (&tex.star_small, 0.4_f32, 0.6_f32),
        (&tex.star_medium, 1.0, 0.75),
        (&tex.star_large, 2.0, 0.9),
    ];

    for (tex_opt, speed, alpha) in &star_textures {
        if let Some(img) = tex_opt {
            for _ in 0..40 {
                let x = rng.gen_range(-480.0..480.0);
                let y = rng.gen_range(-360.0..360.0);
                commands.spawn((
                    Sprite {
                        image: img.clone(),
                        color: Color::srgba(1.0, 1.0, 1.0, *alpha),
                        ..default()
                    },
                    Transform::from_xyz(x, y, -10.0 + speed),
                    ParallaxLayer { speed: *speed },
                    CombatEntity,
                ));
            }
        }
    }

    // Combat resources
    commands.insert_resource(CombatScore(0));
    commands.insert_resource(CombatScrapEarned(0));
    commands.insert_resource(BaseDefense::default());
    commands.insert_resource(CombatPaused(false));
    commands.insert_resource(RapidFireTimer::default());
    commands.insert_resource(WaveTracker {
        current_wave: 0,
        total_waves,
        wave_timer: Timer::from_seconds(1.2, TimerMode::Once),
        enemies_alive: 0,
        wave_started: false,
        mission_complete: false,
    });
}
