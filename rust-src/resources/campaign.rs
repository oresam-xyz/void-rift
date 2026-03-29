use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionRep {
    pub dominion: i32,
    pub collective: i32,
    pub silence: i32,
}

impl Default for FactionRep {
    fn default() -> Self {
        Self {
            dominion: 0,
            collective: 0,
            silence: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeaponItem {
    pub id: String,
    pub name: String,
    pub weapon_type: String,
}

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct CampaignState {
    pub started: bool,
    pub current_act: u32,
    pub current_mission_id: Option<String>,
    pub completed_nodes: Vec<String>,
    pub faction_rep: FactionRep,
    pub research_unlocked: Vec<String>,
    pub inventory: Vec<WeaponItem>,
    pub equipped_weapon_id: String,
    pub equipped_shield: Option<String>,
    pub equipped_engine: Option<String>,
    pub equipped_special: Option<String>,
    pub equipped_ship: String,
    pub scrap: u32,
    pub data_cores: u32,
    // Non-serialized transient state
    #[serde(skip)]
    pub current_dialogue_id: Option<String>,
    #[serde(skip)]
    pub last_mission_score: u32,
    #[serde(skip)]
    pub last_mission_scrap: u32,
    #[serde(skip)]
    pub last_mission_data_cores: u32,
    #[serde(skip)]
    pub last_story_beat: Option<String>,
    #[serde(skip)]
    pub active_save_slot: Option<usize>,
}

impl Default for CampaignState {
    fn default() -> Self {
        Self {
            started: false,
            current_act: 1,
            current_mission_id: None,
            completed_nodes: Vec::new(),
            faction_rep: FactionRep::default(),
            research_unlocked: Vec::new(),
            inventory: vec![WeaponItem {
                id: "pulse_cannon".to_string(),
                name: "Pulse Cannon".to_string(),
                weapon_type: "pulse".to_string(),
            }],
            equipped_weapon_id: "pulse_cannon".to_string(),
            equipped_shield: None,
            equipped_engine: None,
            equipped_special: None,
            equipped_ship: "sparrow".to_string(),
            scrap: 999,
            data_cores: 999,
            current_dialogue_id: None,
            last_mission_score: 0,
            last_mission_scrap: 0,
            last_mission_data_cores: 0,
            last_story_beat: None,
            active_save_slot: None,
        }
    }
}

impl CampaignState {
    pub fn new_game(&mut self) {
        *self = Self {
            started: true,
            ..Default::default()
        };
    }

    pub fn select_mission(&mut self, mission_id: &str) {
        self.current_mission_id = Some(mission_id.to_string());
    }

    pub fn complete_mission(&mut self, mission_id: &str, scrap_earned: u32, data_cores_earned: u32) {
        if !self.completed_nodes.contains(&mission_id.to_string()) {
            self.completed_nodes.push(mission_id.to_string());
        }
        self.scrap += scrap_earned;
        self.data_cores += data_cores_earned;
        self.current_mission_id = None;
    }

    pub fn apply_faction_choice(&mut self, faction: &str, amount: i32) {
        match faction {
            "dominion" => {
                self.faction_rep.dominion = (self.faction_rep.dominion + amount).clamp(-100, 100)
            }
            "collective" => {
                self.faction_rep.collective =
                    (self.faction_rep.collective + amount).clamp(-100, 100)
            }
            "silence" => {
                self.faction_rep.silence = (self.faction_rep.silence + amount).clamp(-100, 100)
            }
            _ => {}
        }
    }

    pub fn unlock_research(&mut self, node_id: &str, scrap_cost: u32, data_cores_cost: u32) -> bool {
        if self.research_unlocked.contains(&node_id.to_string()) {
            return false;
        }
        if self.scrap < scrap_cost || self.data_cores < data_cores_cost {
            return false;
        }
        self.scrap -= scrap_cost;
        self.data_cores -= data_cores_cost;
        self.research_unlocked.push(node_id.to_string());

        // Look up the research node and process its Unlock effect
        let nodes = crate::data::research::get_research_nodes();
        if let Some(node) = nodes.iter().find(|n| n.id == node_id) {
            if let crate::data::research::ResearchEffect::Unlock { unlock } = &node.effect {
                let unlock_str = unlock.to_string();
                // Store the unlock string so equipment filtering works
                if !self.research_unlocked.contains(&unlock_str) {
                    self.research_unlocked.push(unlock_str.clone());
                }
                // If this unlocks a weapon, add it to inventory
                if let Some(weapon_id) = crate::data::weapons::WeaponId::from_str(&unlock_str) {
                    let base = crate::data::weapons::get_base_weapon(weapon_id);
                    self.add_to_inventory(WeaponItem {
                        id: unlock_str,
                        name: base.name.to_string(),
                        weapon_type: format!("{:?}", base.weapon_type).to_lowercase(),
                    });
                }
            }
        }
        true
    }

    pub fn equip_weapon(&mut self, weapon_id: &str) {
        if self.inventory.iter().any(|w| w.id == weapon_id) {
            self.equipped_weapon_id = weapon_id.to_string();
        }
    }

    pub fn add_to_inventory(&mut self, weapon: WeaponItem) {
        if !self.inventory.iter().any(|w| w.id == weapon.id) {
            self.inventory.push(weapon);
        }
    }

    pub fn get_faction_rep(&self, faction: &str) -> i32 {
        match faction {
            "dominion" => self.faction_rep.dominion,
            "collective" => self.faction_rep.collective,
            "silence" => self.faction_rep.silence,
            _ => 0,
        }
    }

    pub fn equip_slot(&mut self, slot: crate::data::equipment::EquipmentSlot, module_id: &str) {
        use crate::data::equipment::EquipmentSlot;
        match slot {
            EquipmentSlot::Weapon => self.equipped_weapon_id = module_id.to_string(),
            EquipmentSlot::Shield => self.equipped_shield = Some(module_id.to_string()),
            EquipmentSlot::Engine => self.equipped_engine = Some(module_id.to_string()),
            EquipmentSlot::Special => self.equipped_special = Some(module_id.to_string()),
        }
    }

    pub fn unequip_slot(&mut self, slot: crate::data::equipment::EquipmentSlot) {
        use crate::data::equipment::EquipmentSlot;
        match slot {
            EquipmentSlot::Weapon => {} // always need a weapon
            EquipmentSlot::Shield => self.equipped_shield = None,
            EquipmentSlot::Engine => self.equipped_engine = None,
            EquipmentSlot::Special => self.equipped_special = None,
        }
    }

    pub fn get_equipped(&self, slot: crate::data::equipment::EquipmentSlot) -> Option<&str> {
        use crate::data::equipment::EquipmentSlot;
        match slot {
            EquipmentSlot::Weapon => Some(&self.equipped_weapon_id),
            EquipmentSlot::Shield => self.equipped_shield.as_deref(),
            EquipmentSlot::Engine => self.equipped_engine.as_deref(),
            EquipmentSlot::Special => self.equipped_special.as_deref(),
        }
    }
}
