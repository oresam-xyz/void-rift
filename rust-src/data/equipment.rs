use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EquipmentSlot {
    Weapon,
    Shield,
    Engine,
    Special,
}

impl EquipmentSlot {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Weapon => "WEAPON",
            Self::Shield => "SHIELD",
            Self::Engine => "ENGINE",
            Self::Special => "SPECIAL",
        }
    }
}

#[derive(Debug, Clone)]
pub struct EquipmentModule {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: EquipmentSlot,
    pub description: &'static str,
    pub stat_label: &'static str,
    pub stat_value: f32,
    pub required_unlock: &'static str,
}

pub fn get_shield_modules() -> Vec<EquipmentModule> {
    vec![
        EquipmentModule {
            id: "shield_basic", name: "Basic Shield", slot: EquipmentSlot::Shield,
            description: "Standard energy barrier. Absorbs moderate damage.",
            stat_label: "+50 Shield HP", stat_value: 50.0,
            required_unlock: "shield_basic",
        },
        EquipmentModule {
            id: "shield_reinforced", name: "Reinforced Shield", slot: EquipmentSlot::Shield,
            description: "Layered composite barrier. High damage absorption.",
            stat_label: "+100 Shield HP", stat_value: 100.0,
            required_unlock: "shield_reinforced",
        },
        EquipmentModule {
            id: "shield_phase", name: "Phase Shield", slot: EquipmentSlot::Shield,
            description: "Experimental phase-shift barrier. Maximum protection.",
            stat_label: "+150 Shield HP", stat_value: 150.0,
            required_unlock: "shield_phase",
        },
    ]
}

pub fn get_engine_modules() -> Vec<EquipmentModule> {
    vec![
        EquipmentModule {
            id: "engine_standard", name: "Standard Thruster", slot: EquipmentSlot::Engine,
            description: "Reliable chemical thruster. Baseline maneuverability.",
            stat_label: "+20% Speed", stat_value: 0.2,
            required_unlock: "engine_standard",
        },
        EquipmentModule {
            id: "engine_ion", name: "Ion Drive", slot: EquipmentSlot::Engine,
            description: "Efficient ion propulsion. Excellent sustained speed.",
            stat_label: "+40% Speed", stat_value: 0.4,
            required_unlock: "engine_ion",
        },
        EquipmentModule {
            id: "engine_void", name: "Void Skipper", slot: EquipmentSlot::Engine,
            description: "Rift-tech engine. Unmatched velocity.",
            stat_label: "+60% Speed", stat_value: 0.6,
            required_unlock: "engine_void",
        },
    ]
}

pub fn get_special_modules() -> Vec<EquipmentModule> {
    vec![
        EquipmentModule {
            id: "special_autorepair", name: "Auto-Repair", slot: EquipmentSlot::Special,
            description: "Nanobots slowly restore shield during combat.",
            stat_label: "+2 Shield/sec", stat_value: 2.0,
            required_unlock: "special_autorepair",
        },
        EquipmentModule {
            id: "special_bombbay", name: "Bomb Bay Extension", slot: EquipmentSlot::Special,
            description: "Additional ordnance storage. More bombs per mission.",
            stat_label: "+3 Bombs", stat_value: 3.0,
            required_unlock: "special_bombbay",
        },
        EquipmentModule {
            id: "special_scrapmagnet", name: "Scrap Magnet", slot: EquipmentSlot::Special,
            description: "Electromagnetic collector. Increases salvage yield.",
            stat_label: "+30% Scrap", stat_value: 0.3,
            required_unlock: "special_scrapmagnet",
        },
    ]
}

pub fn get_all_modules() -> Vec<EquipmentModule> {
    let mut all = Vec::new();
    all.extend(get_shield_modules());
    all.extend(get_engine_modules());
    all.extend(get_special_modules());
    all
}

pub fn get_modules_for_slot(slot: EquipmentSlot) -> Vec<EquipmentModule> {
    match slot {
        EquipmentSlot::Shield => get_shield_modules(),
        EquipmentSlot::Engine => get_engine_modules(),
        EquipmentSlot::Special => get_special_modules(),
        EquipmentSlot::Weapon => vec![], // weapons handled via data/weapons.rs
    }
}

pub fn find_module(id: &str) -> Option<EquipmentModule> {
    get_all_modules().into_iter().find(|m| m.id == id)
}
