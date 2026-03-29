use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct VictoryEntity;

pub fn setup_victory(mut commands: Commands) {
    commands.spawn((Camera2d, VictoryEntity));
}

pub fn victory_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    campaign: Res<CampaignState>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let ctx = contexts.ctx_mut();

    // Determine dominant faction
    let dom = campaign.faction_rep.dominion;
    let col = campaign.faction_rep.collective;
    let sil = campaign.faction_rep.silence;

    let (faction_name, faction_color, ending_text) = if sil > dom && sil > col {
        ("THE SILENCE", [138, 43, 226],
         "You walked the void and returned. The Silence acknowledged you — not as an ally, but as something rarer: a witness. The rift remembers.")
    } else if dom > col {
        ("THE DOMINION",  [255, 215, 0],
         "Order restored. The Dominion's grip tightens across the sector. You earned your rank, your pay, your silence. The breach is sealed — by force.")
    } else if col > dom {
        ("THE COLLECTIVE", [0, 206, 209],
         "Freedom won, for now. The Collective spreads through the breach, building where others only took. You gave them a chance. Whether they keep it is up to them.")
    } else {
        ("NO ONE", [113, 128, 150],
         "You chose no side. A ghost in the breach. The factions will fill the vacuum you left, and the rift will keep pulsing. Neutrality has a cost you haven't paid yet.")
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 255)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.1);

                ui.label(
                    egui::RichText::new("CAMPAIGN COMPLETE")
                        .size(36.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                ui.label(
                    egui::RichText::new(format!("ALIGNED WITH: {}", faction_name))
                        .size(18.0)
                        .color(egui::Color32::from_rgb(faction_color[0], faction_color[1], faction_color[2]))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                // Ending text
                let frame = egui::Frame::default()
                    .inner_margin(20.0)
                    .fill(egui::Color32::from_rgba_unmultiplied(15, 12, 25, 220));
                frame.show(ui, |ui| {
                    ui.set_max_width(w * 0.6);
                    ui.label(
                        egui::RichText::new(ending_text)
                            .size(14.0)
                            .color(egui::Color32::from_rgb(200, 200, 200))
                            .family(egui::FontFamily::Monospace),
                    );
                });

                ui.add_space(25.0);

                // Campaign stats
                let stats_frame = egui::Frame::default()
                    .inner_margin(15.0)
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(74, 85, 104)))
                    .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200));
                stats_frame.show(ui, |ui| {
                    ui.set_max_width(w * 0.4);

                    ui.label(egui::RichText::new("CAMPAIGN STATS")
                        .size(14.0).color(egui::Color32::from_rgb(0, 255, 255))
                        .strong().family(egui::FontFamily::Monospace));
                    ui.add_space(8.0);

                    let stat = |label: &str, value: &str| -> egui::RichText {
                        egui::RichText::new(format!("{}: {}", label, value))
                            .size(12.0)
                            .color(egui::Color32::from_rgb(180, 180, 180))
                            .family(egui::FontFamily::Monospace)
                    };

                    ui.label(stat("Missions Completed", &campaign.completed_nodes.len().to_string()));
                    ui.label(stat("Total Scrap", &campaign.scrap.to_string()));
                    ui.label(stat("Data Cores", &campaign.data_cores.to_string()));
                    ui.label(stat("Ship", &campaign.equipped_ship.to_uppercase()));
                    ui.add_space(5.0);
                    ui.label(stat("Dominion Rep", &dom.to_string()));
                    ui.label(stat("Collective Rep", &col.to_string()));
                    ui.label(stat("Silence Rep", &sil.to_string()));
                });

                ui.add_space(20.0);

                // Teaser
                ui.label(
                    egui::RichText::new("The rift pulses. Something stirs.")
                        .size(11.0)
                        .color(egui::Color32::from_rgb(138, 43, 226))
                        .family(egui::FontFamily::Monospace),
                );
                ui.label(
                    egui::RichText::new("[END OF PROTOTYPE]")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(74, 85, 104))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(30.0);

                let btn = ui.add(
                    egui::Button::new(
                        egui::RichText::new(">> RETURN TO MENU <<")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                );
                if btn.clicked() {
                    next_state.set(GameState::MainMenu);
                }
            });
        });
}

pub fn cleanup_victory(mut commands: Commands, entities: Query<Entity, With<VictoryEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
