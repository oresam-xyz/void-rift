use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::missions::get_missions;
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct BriefingEntity;

#[derive(Resource)]
pub struct BriefingState {
    pub char_index: usize,
    pub elapsed: f32,
}

pub fn setup_briefing(mut commands: Commands) {
    commands.spawn((Camera2d, BriefingEntity));
    commands.insert_resource(BriefingState {
        char_index: 0,
        elapsed: 0.0,
    });
}

pub fn briefing_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    campaign: Res<CampaignState>,
    mut briefing_state: ResMut<BriefingState>,
    time: Res<Time>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let missions = get_missions();
    let mission = campaign
        .current_mission_id
        .as_ref()
        .and_then(|id| missions.iter().find(|m| m.id == id.as_str()));

    let Some(mission) = mission else {
        next_state.set(GameState::SectorMap);
        return;
    };

    // Typewriter effect
    briefing_state.elapsed += time.delta_secs();
    let chars_per_sec = 30.0;
    briefing_state.char_index = (briefing_state.elapsed * chars_per_sec) as usize;

    let desc = mission.description;
    let visible_chars = briefing_state.char_index.min(desc.len());
    let visible_text: String = desc.chars().take(visible_chars).collect();

    let ctx = contexts.ctx_mut();

    egui::Area::new(egui::Id::new("briefing"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.15);

                // Mission title
                ui.label(
                    egui::RichText::new("MISSION BRIEFING")
                        .size(14.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );
                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new(mission.title)
                        .size(28.0)
                        .color(egui::Color32::from_rgb(0, 255, 255))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                // Captain portrait placeholder
                ui.label(
                    egui::RichText::new("[CPT. CANE]")
                        .size(12.0)
                        .color(egui::Color32::from_rgb(155, 48, 255))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(15.0);

                // Description with typewriter effect
                let frame = egui::Frame::default()
                    .inner_margin(20.0)
                    .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200));
                frame.show(ui, |ui| {
                    ui.set_max_width(w * 0.6);
                    ui.label(
                        egui::RichText::new(&visible_text)
                            .size(14.0)
                            .color(egui::Color32::from_rgb(200, 200, 200))
                            .family(egui::FontFamily::Monospace),
                    );
                });

                ui.add_space(20.0);

                // Weapon info
                ui.label(
                    egui::RichText::new(format!("WEAPON: {}", campaign.equipped_weapon_id.to_uppercase().replace('_', " ")))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new(format!("WAVES: {}", mission.enemy_waves))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(30.0);

                // Launch button
                let launch = ui.add(
                    egui::Button::new(
                        egui::RichText::new(">> LAUNCH <<")
                            .size(20.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                );
                if launch.clicked() {
                    next_state.set(GameState::Combat);
                }

                ui.add_space(10.0);

                // Back button
                let back = ui.add(
                    egui::Button::new(
                        egui::RichText::new("< BACK")
                            .size(14.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if back.clicked() {
                    next_state.set(GameState::SectorMap);
                }
            });
        });
}

pub fn cleanup_briefing(mut commands: Commands, entities: Query<Entity, With<BriefingEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<BriefingState>();
}
