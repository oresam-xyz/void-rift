use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::missions::get_missions;
use crate::resources::campaign::CampaignState;
use crate::states::GameState;
use crate::textures::TextureHandles;

#[derive(Component)]
pub struct BriefingEntity;

#[derive(Resource)]
pub struct BriefingState {
    pub char_index: usize,
    pub elapsed: f32,
    pub portrait_texture_id: Option<egui::TextureId>,
}

pub fn setup_briefing(
    mut commands: Commands,
    mut contexts: EguiContexts,
    tex: Res<TextureHandles>,
) {
    commands.spawn((Camera2d, BriefingEntity));

    // Register portrait texture with egui
    let portrait_id = tex.captain_cane_portrait.as_ref().map(|handle| {
        contexts.add_image(handle.clone())
    });

    commands.insert_resource(BriefingState {
        char_index: 0,
        elapsed: 0.0,
        portrait_texture_id: portrait_id,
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

    let portrait_id = briefing_state.portrait_texture_id;

    let ctx = contexts.ctx_mut();

    egui::Area::new(egui::Id::new("briefing"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.08);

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

                ui.add_space(15.0);

                // Captain Cane portrait
                if let Some(tex_id) = portrait_id {
                    let portrait_frame = egui::Frame::default()
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(155, 48, 255)))
                        .fill(egui::Color32::from_rgba_unmultiplied(6, 8, 15, 255));
                    portrait_frame.show(ui, |ui| {
                        ui.image(egui::load::SizedTexture::new(tex_id, egui::vec2(120.0, 150.0)));
                    });
                } else {
                    ui.label(
                        egui::RichText::new("[CPT. CANE]")
                            .size(12.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    );
                }

                ui.add_space(12.0);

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

                ui.add_space(15.0);

                // Weapon info
                ui.label(
                    egui::RichText::new(format!("WEAPON: {}", campaign.equipped_weapon_id.to_uppercase().replace('_', " ")))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(8.0);

                ui.label(
                    egui::RichText::new(format!("WAVES: {}", mission.enemy_waves))
                        .size(12.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(25.0);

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
