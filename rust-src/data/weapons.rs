use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponId {
    PulseCannon,
    ScatterShot,
    BeamLaser,
    HomingMissiles,
    VoidLance,
}

impl WeaponId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PulseCannon => "pulse_cannon",
            Self::ScatterShot => "scatter_shot",
            Self::BeamLaser => "beam_laser",
            Self::HomingMissiles => "homing_missiles",
            Self::VoidLance => "void_lance",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "pulse_cannon" => Some(Self::PulseCannon),
            "scatter_shot" => Some(Self::ScatterShot),
            "beam_laser" => Some(Self::BeamLaser),
            "homing_missiles" => Some(Self::HomingMissiles),
            "void_lance" => Some(Self::VoidLance),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponType {
    Pulse,
    Scatter,
    Beam,
    Homing,
    Lance,
}

#[derive(Debug, Clone)]
pub struct BaseWeapon {
    pub id: WeaponId,
    pub name: &'static str,
    pub weapon_type: WeaponType,
    pub description: &'static str,
    pub damage: f32,
    pub fire_rate: f32,
    pub bullet_speed: f32,
    pub bullet_count: u32,
    pub spread: f32,
    pub cooldown: f32,
}

pub fn get_base_weapon(id: WeaponId) -> BaseWeapon {
    match id {
        WeaponId::PulseCannon => BaseWeapon {
            id: WeaponId::PulseCannon,
            name: "Pulse Cannon",
            weapon_type: WeaponType::Pulse,
            description: "Standard rapid-fire energy rounds.",
            damage: 10.0,
            fire_rate: 4.0,
            bullet_speed: 500.0,
            bullet_count: 1,
            spread: 0.0,
            cooldown: 250.0,
        },
        WeaponId::ScatterShot => BaseWeapon {
            id: WeaponId::ScatterShot,
            name: "Scatter Shot",
            weapon_type: WeaponType::Scatter,
            description: "Fires a spread of pellets. High coverage, lower per-shot damage.",
            damage: 6.0,
            fire_rate: 2.5,
            bullet_speed: 420.0,
            bullet_count: 3,
            spread: 20.0,
            cooldown: 400.0,
        },
        WeaponId::BeamLaser => BaseWeapon {
            id: WeaponId::BeamLaser,
            name: "Beam Laser",
            weapon_type: WeaponType::Beam,
            description: "Continuous laser beam. High DPS, drains power on sustained fire.",
            damage: 18.0,
            fire_rate: 8.0,
            bullet_speed: 700.0,
            bullet_count: 1,
            spread: 0.0,
            cooldown: 125.0,
        },
        WeaponId::HomingMissiles => BaseWeapon {
            id: WeaponId::HomingMissiles,
            name: "Homing Missiles",
            weapon_type: WeaponType::Homing,
            description: "Slow projectiles that lock onto the nearest enemy.",
            damage: 25.0,
            fire_rate: 1.5,
            bullet_speed: 200.0,
            bullet_count: 1,
            spread: 0.0,
            cooldown: 666.0,
        },
        WeaponId::VoidLance => BaseWeapon {
            id: WeaponId::VoidLance,
            name: "Void Lance",
            weapon_type: WeaponType::Lance,
            description: "A charged shot that pierces through all enemies in a line.",
            damage: 35.0,
            fire_rate: 1.0,
            bullet_speed: 600.0,
            bullet_count: 1,
            spread: 0.0,
            cooldown: 1000.0,
        },
    }
}

/// Resolve weapon config with research bonuses applied
pub fn resolve_weapon_config(
    id: WeaponId,
    research_unlocked: &[String],
    rapid_fire: bool,
) -> BaseWeapon {
    let mut weapon = get_base_weapon(id);
    let mut fire_rate_mult = 1.0_f32;
    let mut damage_mult = 1.0_f32;

    for node_id in research_unlocked {
        match node_id.as_str() {
            "w_fire_rate_1" => fire_rate_mult *= 1.15,
            "w_fire_rate_2" => fire_rate_mult *= 1.20,
            "w_damage_1" => damage_mult *= 1.20,
            "w_damage_2" => damage_mult *= 1.25,
            "w_scatter_spread" => {
                if id == WeaponId::ScatterShot {
                    weapon.spread = (weapon.spread - 8.0).max(0.0);
                }
            }
            "w_scatter_count" => {
                if id == WeaponId::ScatterShot {
                    weapon.bullet_count += 2;
                }
            }
            _ => {}
        }
    }

    weapon.fire_rate *= fire_rate_mult;
    weapon.damage *= damage_mult;
    if rapid_fire {
        weapon.fire_rate *= 2.0;
    }
    weapon.cooldown = 1000.0 / weapon.fire_rate;

    weapon
}

pub fn compute_shield_hp(research_unlocked: &[String], equipped_shield: Option<&str>) -> f32 {
    let mut hp = 100.0_f32;
    for node_id in research_unlocked {
        match node_id.as_str() {
            "s_shield_1" => hp += 25.0,
            "s_shield_2" => hp += 35.0,
            _ => {}
        }
    }
    if let Some(shield_id) = equipped_shield {
        if let Some(module) = super::equipment::find_module(shield_id) {
            hp += module.stat_value;
        }
    }
    hp
}

pub fn compute_player_speed(research_unlocked: &[String], equipped_engine: Option<&str>) -> f32 {
    let mut speed = 200.0_f32;
    let mut mult = 1.0_f32;
    for node_id in research_unlocked {
        match node_id.as_str() {
            "s_engine_1" => mult *= 1.15,
            "s_engine_2" => mult *= 1.20,
            _ => {}
        }
    }
    if let Some(engine_id) = equipped_engine {
        if let Some(module) = super::equipment::find_module(engine_id) {
            mult *= 1.0 + module.stat_value;
        }
    }
    speed *= mult;
    speed
}

pub fn compute_bomb_count(research_unlocked: &[String], equipped_special: Option<&str>) -> u32 {
    let mut count = 2_u32;
    for node_id in research_unlocked {
        match node_id.as_str() {
            "s_bomb_1" => count += 1,
            "s_bomb_2" => count += 2,
            _ => {}
        }
    }
    if let Some(special_id) = equipped_special {
        if let Some(module) = super::equipment::find_module(special_id) {
            if special_id == "special_bombbay" {
                count += module.stat_value as u32;
            }
        }
    }
    count
}
