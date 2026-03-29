use bevy::prelude::*;
use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

use super::campaign::CampaignState;
use super::settings::SettingsState;

fn save_dir() -> Option<PathBuf> {
    ProjectDirs::from("", "", "void-rift").map(|dirs| dirs.data_dir().to_path_buf())
}

fn campaign_path() -> Option<PathBuf> {
    save_dir().map(|d| d.join("campaign.json"))
}

fn settings_path() -> Option<PathBuf> {
    save_dir().map(|d| d.join("settings.json"))
}

pub fn load_on_startup(
    mut campaign: ResMut<CampaignState>,
    mut settings: ResMut<SettingsState>,
) {
    if let Some(path) = campaign_path() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<CampaignState>(&data) {
                *campaign = saved;
            }
        }
    }

    if let Some(path) = settings_path() {
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(saved) = serde_json::from_str::<SettingsState>(&data) {
                *settings = saved;
            }
        }
    }
}

pub fn auto_save_system(
    campaign: Res<CampaignState>,
    settings: Res<SettingsState>,
) {
    if campaign.is_changed() {
        save_campaign(&campaign);
    }
    if settings.is_changed() {
        save_settings(&settings);
    }
}

fn save_campaign(campaign: &CampaignState) {
    if let Some(path) = campaign_path() {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(campaign) {
            let _ = fs::write(&path, data);
        }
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
