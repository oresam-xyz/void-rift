use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::research::{get_research_nodes, ResearchBranch};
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

    let mut go_back = false;
    let mut go_equip = false;

    // Footer
    egui::TopBottomPanel::bottom("research_bottom")
        .frame(
            egui::Frame::default()
                .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240))
                .inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let back = ui.add(
                    egui::Button::new(
                        egui::RichText::new("< BACK TO SECTOR MAP")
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

    // Main content
    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);

                ui.label(
                    egui::RichText::new("RESEARCH LAB")
                        .size(24.0)
                        .color(egui::Color32::from_rgb(0, 255, 255))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(5.0);

                ui.label(
                    egui::RichText::new(format!(
                        "SCRAP: {} | DATA CORES: {}",
                        campaign.scrap, campaign.data_cores
                    ))
                    .size(12.0)
                    .color(egui::Color32::from_rgb(113, 128, 150))
                    .family(egui::FontFamily::Monospace),
                );

                ui.add_space(15.0);

                // Branch tabs
                ui.horizontal(|ui| {
                    let tab_names = ["WEAPONS", "SHIP", "INTEL"];
                    let tab_colors = [
                        egui::Color32::from_rgb(255, 45, 85),
                        egui::Color32::from_rgb(0, 255, 255),
                        egui::Color32::from_rgb(155, 48, 255),
                    ];

                    for (i, (name, color)) in tab_names.iter().zip(tab_colors.iter()).enumerate() {
                        let is_active = *tab == i;
                        let text_color = if is_active { *color } else { egui::Color32::from_rgb(74, 85, 104) };
                        let btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new(*name)
                                    .size(14.0)
                                    .color(text_color)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .fill(if is_active {
                                egui::Color32::from_rgba_unmultiplied(20, 20, 40, 200)
                            } else {
                                egui::Color32::TRANSPARENT
                            })
                            .stroke(if is_active {
                                egui::Stroke::new(1.0, *color)
                            } else {
                                egui::Stroke::NONE
                            }),
                        );
                        if btn.clicked() {
                            *tab = i;
                        }
                        ui.add_space(5.0);
                    }
                });

                ui.add_space(15.0);

                // Research nodes with hidden scrollbar
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                for node in &filtered {
                    let is_unlocked = campaign.research_unlocked.contains(&node.id.to_string());
                    let prereqs_met = node.requires.iter().all(|r| {
                        campaign.research_unlocked.contains(&r.to_string())
                    });
                    let faction_ok = match (node.faction_gate, node.faction_rep_required) {
                        (Some(faction), Some(rep)) => campaign.get_faction_rep(faction) >= rep,
                        _ => true,
                    };
                    let can_afford = campaign.scrap >= node.cost_scrap
                        && campaign.data_cores >= node.cost_data_cores;
                    let can_unlock = !is_unlocked && prereqs_met && faction_ok && can_afford;

                    let frame_color = if is_unlocked {
                        egui::Color32::from_rgb(57, 255, 20)
                    } else if can_unlock {
                        egui::Color32::from_rgb(0, 255, 255)
                    } else {
                        egui::Color32::from_rgb(74, 85, 104)
                    };

                    let frame = egui::Frame::default()
                        .inner_margin(10.0)
                        .stroke(egui::Stroke::new(1.0, frame_color))
                        .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200));

                    frame.show(ui, |ui| {
                        ui.set_max_width(w * 0.5);

                        ui.label(
                            egui::RichText::new(node.name)
                                .size(14.0)
                                .color(frame_color)
                                .strong()
                                .family(egui::FontFamily::Monospace),
                        );

                        ui.label(
                            egui::RichText::new(node.description)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(180, 180, 180))
                                .family(egui::FontFamily::Monospace),
                        );

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Cost: {} scrap, {} cores",
                                    node.cost_scrap, node.cost_data_cores
                                ))
                                .size(10.0)
                                .color(egui::Color32::from_rgb(113, 128, 150))
                                .family(egui::FontFamily::Monospace),
                            );

                            if is_unlocked {
                                ui.label(
                                    egui::RichText::new("[UNLOCKED]")
                                        .size(10.0)
                                        .color(egui::Color32::from_rgb(57, 255, 20))
                                        .family(egui::FontFamily::Monospace),
                                );
                            } else if can_unlock {
                                let btn = ui.add(
                                    egui::Button::new(
                                        egui::RichText::new("UNLOCK")
                                            .size(10.0)
                                            .color(egui::Color32::from_rgb(0, 255, 255))
                                            .family(egui::FontFamily::Monospace),
                                    )
                                    .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                                );
                                if btn.clicked() {
                                    campaign.unlock_research(
                                        node.id,
                                        node.cost_scrap,
                                        node.cost_data_cores,
                                    );
                                }
                            }
                        });

                        if let Some(faction) = node.faction_gate {
                            if !faction_ok {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Requires {} rep: {}",
                                        faction,
                                        node.faction_rep_required.unwrap_or(0)
                                    ))
                                    .size(9.0)
                                    .color(egui::Color32::from_rgb(255, 45, 85))
                                    .family(egui::FontFamily::Monospace),
                                );
                            }
                        }
                    });

                    ui.add_space(5.0);
                }
                }); // end ScrollArea
            });
        });

    if go_back {
        next_state.set(GameState::SectorMap);
    } else if go_equip {
        next_state.set(GameState::Equipment);
    }
}
