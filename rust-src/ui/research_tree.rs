use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::research::{get_research_nodes, ResearchBranch, ResearchEffect, ResearchNode};
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

pub fn research_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    mut tab: Local<usize>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();

    let nodes = get_research_nodes();
    let ctx = contexts.ctx_mut();

    let branch = match *tab {
        0 => ResearchBranch::Weapons,
        1 => ResearchBranch::Ship,
        _ => ResearchBranch::Intel,
    };

    let filtered: Vec<_> = nodes.iter().filter(|n| n.branch == branch).collect();
    let boosts: Vec<_> = filtered.iter().filter(|n| matches!(&n.effect, ResearchEffect::Stat { .. })).copied().collect();
    let equips: Vec<_> = filtered.iter().filter(|n| matches!(&n.effect, ResearchEffect::Unlock { .. })).copied().collect();

    let mut go_back = false;
    let mut go_equip = false;
    let mut unlock_id: Option<String> = None;

    // Footer
    egui::TopBottomPanel::bottom("research_bottom")
        .frame(egui::Frame::default()
            .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240))
            .inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.add(btn("< BACK TO SECTOR MAP", [155, 48, 255])).clicked() { go_back = true; }
                ui.add_space(20.0);
                if ui.add(btn("> EQUIP SHIP", [57, 255, 20])).clicked() { go_equip = true; }
            });
        });

    // Header
    egui::TopBottomPanel::top("research_top")
        .frame(egui::Frame::default()
            .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240))
            .inner_margin(egui::Margin { left: 10, right: 10, top: 10, bottom: 5 }))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(rt("RESEARCH LAB", 24.0, [0, 255, 255]).strong());
                ui.add_space(3.0);
                ui.label(rt(
                    &format!("SCRAP: {} | DATA CORES: {}", campaign.scrap, campaign.data_cores),
                    12.0, [113, 128, 150],
                ));
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    let tab_names = ["WEAPONS", "SHIP", "INTEL"];
                    let tab_colors: [[u8; 3]; 3] = [[255, 45, 85], [0, 255, 255], [155, 48, 255]];
                    for (i, (name, color)) in tab_names.iter().zip(tab_colors.iter()).enumerate() {
                        let is_active = *tab == i;
                        let tc = if is_active { *color } else { [74, 85, 104] };
                        let b = ui.add(
                            egui::Button::new(rt(name, 14.0, tc))
                                .fill(if is_active { egui::Color32::from_rgba_unmultiplied(20, 20, 40, 200) } else { egui::Color32::TRANSPARENT })
                                .stroke(if is_active { egui::Stroke::new(1.0, egui::Color32::from_rgb(color[0], color[1], color[2])) } else { egui::Stroke::NONE }),
                        );
                        if b.clicked() { *tab = i; }
                        ui.add_space(5.0);
                    }
                });
            });
        });

    // Scrollable content
    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(10.0);

                        if !boosts.is_empty() {
                            ui.label(rt("── BOOSTS ──", 13.0, [113, 128, 150]).strong());
                            ui.add_space(6.0);
                            for node in &boosts {
                                if let Some(id) = render_node(ui, node, &campaign, &nodes, w) {
                                    unlock_id = Some(id.to_string());
                                }
                            }
                            ui.add_space(10.0);
                        }

                        if !equips.is_empty() {
                            ui.label(rt("── EQUIPMENT UNLOCKS ──", 13.0, [113, 128, 150]).strong());
                            ui.add_space(6.0);
                            for node in &equips {
                                if let Some(id) = render_node(ui, node, &campaign, &nodes, w) {
                                    unlock_id = Some(id.to_string());
                                }
                            }
                        }

                        ui.add_space(20.0);
                    });
                });
        });

    // Apply unlock after UI
    if let Some(id) = unlock_id {
        if let Some(node) = nodes.iter().find(|n| n.id == id.as_str()) {
            campaign.unlock_research(node.id, node.cost_scrap, node.cost_data_cores);
        }
    }

    if go_back { next_state.set(GameState::SectorMap); }
    else if go_equip { next_state.set(GameState::Equipment); }
}

/// Renders a single research node. Returns the node ID if the UNLOCK button was clicked.
fn render_node<'a>(
    ui: &mut egui::Ui,
    node: &'a ResearchNode,
    campaign: &CampaignState,
    all_nodes: &[ResearchNode],
    w: f32,
) -> Option<&'a str> {
    let is_unlocked = campaign.research_unlocked.contains(&node.id.to_string());
    let prereqs_met = node.requires.iter().all(|r| campaign.research_unlocked.contains(&r.to_string()));
    let faction_ok = match (node.faction_gate, node.faction_rep_required) {
        (Some(f), Some(r)) => campaign.get_faction_rep(f) >= r,
        _ => true,
    };
    let can_afford = campaign.scrap >= node.cost_scrap && campaign.data_cores >= node.cost_data_cores;
    let can_unlock = !is_unlocked && prereqs_met && faction_ok && can_afford;

    let color = if is_unlocked { [57u8, 255, 20] } else if can_unlock { [0, 255, 255] } else { [74, 85, 104] };
    let fc = egui::Color32::from_rgb(color[0], color[1], color[2]);

    let mut clicked = false;

    egui::Frame::default()
        .inner_margin(10.0)
        .stroke(egui::Stroke::new(1.0, fc))
        .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200))
        .show(ui, |ui| {
            ui.set_max_width(w * 0.55);
            ui.label(rt(node.name, 14.0, color).strong());
            ui.label(rt(node.description, 11.0, [180, 180, 180]));

            ui.horizontal(|ui| {
                ui.label(rt(&format!("Cost: {} scrap, {} cores", node.cost_scrap, node.cost_data_cores), 10.0, [113, 128, 150]));

                if is_unlocked {
                    ui.label(rt("[UNLOCKED]", 10.0, [57, 255, 20]));
                } else if can_unlock {
                    let b = ui.add(
                        egui::Button::new(rt("UNLOCK", 10.0, [0, 255, 255]))
                            .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                    );
                    if b.clicked() { clicked = true; }
                } else if !prereqs_met {
                    let names: Vec<String> = node.requires.iter()
                        .filter(|r| !campaign.research_unlocked.contains(&r.to_string()))
                        .map(|r| all_nodes.iter().find(|n| n.id == *r).map(|n| n.name.to_string()).unwrap_or_else(|| r.to_string()))
                        .collect();
                    ui.label(rt(&format!("Requires: {}", names.join(", ")), 9.0, [255, 170, 0]));
                }
            });

            if let Some(faction) = node.faction_gate {
                if !faction_ok {
                    let fname = match faction { "dominion" => "Dominion", "collective" => "Collective", "silence" => "Silence", f => f };
                    ui.label(rt(&format!("Requires {} rep: {}", fname, node.faction_rep_required.unwrap_or(0)), 9.0, [255, 45, 85]));
                }
            }
        });

    ui.add_space(5.0);
    if clicked { Some(node.id) } else { None }
}

fn btn(label: &str, color: [u8; 3]) -> egui::Button<'_> {
    egui::Button::new(rt(label, 14.0, color)).fill(egui::Color32::TRANSPARENT).stroke(egui::Stroke::NONE)
}

fn rt(text: &str, size: f32, color: [u8; 3]) -> egui::RichText {
    egui::RichText::new(text).size(size).color(egui::Color32::from_rgb(color[0], color[1], color[2])).family(egui::FontFamily::Monospace)
}
