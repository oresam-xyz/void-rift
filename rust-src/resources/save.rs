use bevy::prelude::*;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

use super::campaign::CampaignState;
use super::settings::SettingsState;

pub const MAX_SAVE_SLOTS: usize = 3;

fn save_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "", "void-rift").map(|dirs| dirs.data_dir().to_path_buf())
}

fn slot_path(slot: usize) -> Option<PathBuf> {
    save_dir().map(|d| d.join(format!("save_{}.json", slot)))
}

fn settings_path() -> Option<PathBuf> {
    save_dir().map(|d| d.join("settings.json"))
}

/// Summary of a save slot for display in the menu
#[derive(Debug, Clone)]
pub struct SaveSlotInfo {
    pub slot: usize,
    pub occupied: bool,
    pub act: u32,
    pub scrap: u32,
    pub data_cores: u32,
    pub completed_count: usize,
    pub equipped_ship: String,
}

/// Resource holding info about all save slots
#[derive(Resource, Default)]
pub struct SaveSlots {
    pub slots: Vec<SaveSlotInfo>,
}

impl SaveSlots {
    pub fn has_any_saves(&self) -> bool {
        self.slots.iter().any(|s| s.occupied)
    }
}

/// Scan all save slots and populate SaveSlots resource
pub fn scan_save_slots() -> SaveSlots {
    let mut slots = Vec::new();
    for i in 1..=MAX_SAVE_SLOTS {
        if let Some(path) = slot_path(i) {
            if let Ok(data) = fs::read_to_string(&path) {
                if let Ok(campaign) = serde_json::from_str::<CampaignState>(&data) {
                    slots.push(SaveSlotInfo {
                        slot: i,
                        occupied: campaign.started,
                        act: campaign.current_act,
                        scrap: campaign.scrap,
                        data_cores: campaign.data_cores,
                        completed_count: campaign.completed_nodes.len(),
                        equipped_ship: campaign.equipped_ship.clone(),
                    });
                    continue;
                }
            }
        }
        slots.push(SaveSlotInfo {
            slot: i,
            occupied: false,
            act: 0,
            scrap: 0,
            data_cores: 0,
            completed_count: 0,
            equipped_ship: String::new(),
        });
    }
    SaveSlots { slots }
}

pub fn save_to_slot(slot: usize, campaign: &CampaignState) {
    if let Some(path) = slot_path(slot) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(campaign) {
            let _ = fs::write(&path, data);
        }
    }
}

pub fn load_from_slot(slot: usize) -> Option<CampaignState> {
    let path = slot_path(slot)?;
    let data = fs::read_to_string(&path).ok()?;
    let mut campaign: CampaignState = serde_json::from_str(&data).ok()?;
    campaign.active_save_slot = Some(slot);
    Some(campaign)
}

/// Startup system: just load settings and scan slots
pub fn load_on_startup(
    mut commands: Commands,
    mut settings: ResMut<SettingsState>,
) {
    if let Some(path) = settings_path() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SettingsState>(&data) {
                *settings = saved;
            }
        }
    }
    commands.insert_resource(scan_save_slots());
}

/// Auto-save to the active slot whenever campaign changes
pub fn auto_save_system(
    campaign: Res<CampaignState>,
    settings: Res<SettingsState>,
) {
    if campaign.is_changed() {
        if let Some(slot) = campaign.active_save_slot {
            save_to_slot(slot, &campaign);
        }
    }
    if settings.is_changed() {
        save_settings(&settings);
    }
}

fn save_settings(settings: &SettingsState) {
    if let Some(path) = settings_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(settings) {
            let _ = fs::write(&path, data);
        }
    }
}
