use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::missions::{get_missions, MissionType};
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct SectorMapEntity;

pub fn setup_sector_map(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        SectorMapEntity,
    ));
}

pub fn sector_map_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();
    let missions = get_missions();

    let ctx = contexts.ctx_mut();

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240);
    ctx.set_style(style);

    // Collect click actions to apply after rendering
    let mut clicked_mission: Option<(String, MissionType)> = None;
    let mut go_back = false;
    let mut go_research = false;
    let mut go_equip = false;

    // Bottom button bar (rendered first so Area knows available space)
    egui::TopBottomPanel::bottom("sector_map_bottom")
        .frame(
            egui::Frame::default()
                .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240))
                .inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let back = ui.add(
                    egui::Button::new(
                        egui::RichText::new("< BACK TO MENU")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if back.clicked() {
                    go_back = true;
                }

                ui.add_space(20.0);

                let research = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> RESEARCH LAB")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if research.clicked() {
                    go_research = true;
                }

                ui.add_space(20.0);

                let equip = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> EQUIP SHIP")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(57, 255, 20))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if equip.clicked() {
                    go_equip = true;
                }
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240)))
        .show(ctx, |ui| {

            // Title
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new("SECTOR MAP")
                        .size(24.0)
                        .color(egui::Color32::from_rgb(0, 255, 255))
                        .family(egui::FontFamily::Monospace),
                );
                ui.add_space(5.0);

                ui.label(
                    egui::RichText::new(format!(
                        "SCRAP: {} | DATA CORES: {} | ACT {}",
                        campaign.scrap, campaign.data_cores, campaign.current_act
                    ))
                    .size(12.0)
                    .color(egui::Color32::from_rgb(113, 128, 150))
                    .family(egui::FontFamily::Monospace),
                );
            });

            let area_top = 60.0;
            let panel_h = ui.available_height() + area_top;
            let area_h = panel_h - area_top - 10.0;

            // First pass: allocate click regions for accessible nodes
            for mission in &missions {
                let mx = mission.map_x * w;
                let my = area_top + mission.map_y * area_h;
                let is_completed = campaign.completed_nodes.contains(&mission.id.to_string());
                let is_accessible = is_mission_accessible(mission, &campaign) && !is_completed;

                if is_accessible {
                    let rect = egui::Rect::from_center_size(
                        egui::pos2(mx, my),
                        egui::vec2(28.0, 28.0),
                    );
                    let response = ui.allocate_rect(rect, egui::Sense::click());
                    if response.clicked() {
                        clicked_mission = Some((mission.id.to_string(), mission.mission_type));
                    }
                }
            }

            // Second pass: paint everything
            let painter = ui.painter();

            // Draw connections
            for mission in &missions {
                let mx = mission.map_x * w;
                let my = area_top + mission.map_y * area_h;

                for conn_id in mission.connections {
                    if let Some(target) = missions.iter().find(|m| m.id == *conn_id) {
                        let tx = target.map_x * w;
                        let ty = area_top + target.map_y * area_h;
                        painter.line_segment(
                            [egui::pos2(mx, my), egui::pos2(tx, ty)],
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(74, 85, 104)),
                        );
                    }
                }
            }

            // Draw nodes
            for mission in &missions {
                let mx = mission.map_x * w;
                let my = area_top + mission.map_y * area_h;

                let is_completed = campaign.completed_nodes.contains(&mission.id.to_string());
                let is_accessible = is_mission_accessible(mission, &campaign) && !is_completed;

                let (node_color, text_color) = if is_completed {
                    (
                        egui::Color32::from_rgb(0, 51, 17),
                        egui::Color32::from_rgb(57, 255, 20),
                    )
                } else if is_accessible {
                    (
                        egui::Color32::from_rgb(0, 68, 102),
                        egui::Color32::from_rgb(0, 255, 255),
                    )
                } else if mission.is_boss {
                    (
                        egui::Color32::from_rgb(34, 0, 0),
                        egui::Color32::from_rgb(255, 45, 85),
                    )
                } else {
                    (
                        egui::Color32::from_rgb(26, 26, 26),
                        egui::Color32::from_rgb(74, 85, 104),
                    )
                };

                painter.circle_filled(egui::pos2(mx, my), 12.0, node_color);
                painter.circle_stroke(
                    egui::pos2(mx, my),
                    12.0,
                    egui::Stroke::new(1.5, text_color),
                );

                let icon = match mission.mission_type {
                    MissionType::Combat => "!",
                    MissionType::Boss => "B",
                    MissionType::Choice => "?",
                    MissionType::Anomaly => "~",
                    MissionType::Merchant => "$",
                };
                painter.text(
                    egui::pos2(mx, my),
                    egui::Align2::CENTER_CENTER,
                    icon,
                    egui::FontId::monospace(10.0),
                    text_color,
                );

                painter.text(
                    egui::pos2(mx, my + 18.0),
                    egui::Align2::CENTER_TOP,
                    mission.title,
                    egui::FontId::monospace(9.0),
                    text_color,
                );
            }

            // (bottom buttons are in the TopBottomPanel above)
        });

    // Apply actions after UI closures
    if go_back {
        next_state.set(GameState::MainMenu);
    } else if go_research {
        next_state.set(GameState::Research);
    } else if go_equip {
        next_state.set(GameState::Equipment);
    } else if let Some((mission_id, mission_type)) = clicked_mission {
        campaign.select_mission(&mission_id);
        match mission_type {
            MissionType::Choice | MissionType::Anomaly => {
                campaign.current_dialogue_id = Some(mission_id);
                next_state.set(GameState::Dialogue);
            }
            _ => {
                next_state.set(GameState::Briefing);
            }
        }
    }
}

fn is_mission_accessible(
    mission: &crate::data::missions::MissionNode,
    campaign: &crate::resources::campaign::CampaignState,
) -> bool {
    // Check prerequisite missions (AND or OR gate)
    let prereqs_met = if mission.requires.is_empty() {
        true
    } else if mission.requires_any {
        // OR gate: any one prerequisite completed
        mission.requires.iter().any(|req| {
            campaign.completed_nodes.contains(&req.to_string())
        })
    } else {
        // AND gate: all prerequisites completed
        mission.requires.iter().all(|req| {
            campaign.completed_nodes.contains(&req.to_string())
        })
    };

    if !prereqs_met {
        return false;
    }

    // Check faction reputation gate
    if let (Some(faction), Some(rep_required)) = (mission.faction_gate, mission.faction_rep_required) {
        let player_rep = campaign.get_faction_rep(faction);
        if player_rep < rep_required {
            return false;
        }
    }

    true
}

pub fn cleanup_sector_map(mut commands: Commands, entities: Query<Entity, With<SectorMapEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
