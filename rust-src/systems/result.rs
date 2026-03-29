use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::resources::campaign::CampaignState;
use crate::states::GameState;
use crate::systems::combat::waves::MissionResult;

#[derive(Component)]
pub struct ResultEntity;

pub fn setup_result(mut commands: Commands) {
    commands.spawn((Camera2d, ResultEntity));
}

pub fn result_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    result: Option<Res<MissionResult>>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let (mission_id, score, scrap, data_cores, story_beat) = if let Some(ref result) = result {
        (
            result.mission_id.clone(),
            result.score,
            result.scrap_earned,
            result.data_cores_earned,
            result.story_beat.clone(),
        )
    } else {
        ("unknown".to_string(), 0, 0, 0, None)
    };

    let ctx = contexts.ctx_mut();

    egui::Area::new(egui::Id::new("result"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.15);

                ui.label(
                    egui::RichText::new("MISSION COMPLETE")
                        .size(32.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(30.0);

                ui.label(
                    egui::RichText::new(format!("SCORE: {}", score))
                        .size(20.0)
                        .color(egui::Color32::from_rgb(0, 255, 255))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new(format!("SCRAP: +{}", scrap))
                        .size(16.0)
                        .color(egui::Color32::from_rgb(255, 221, 0))
                        .family(egui::FontFamily::Monospace),
                );

                ui.label(
                    egui::RichText::new(format!("DATA CORES: +{}", data_cores))
                        .size(16.0)
                        .color(egui::Color32::from_rgb(155, 48, 255))
                        .family(egui::FontFamily::Monospace),
                );

                if let Some(beat) = &story_beat {
                    ui.add_space(25.0);
                    let frame = egui::Frame::default()
                        .inner_margin(15.0)
                        .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200));
                    frame.show(ui, |ui| {
                        ui.set_max_width(w * 0.6);
                        ui.label(
                            egui::RichText::new(beat)
                                .size(13.0)
                                .color(egui::Color32::from_rgb(200, 200, 200))
                                .family(egui::FontFamily::Monospace),
                        );
                    });
                }

                ui.add_space(30.0);

                let cont = ui.add(
                    egui::Button::new(
                        egui::RichText::new(">> CONTINUE <<")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                );
                if cont.clicked() {
                    campaign.complete_mission(&mission_id, scrap, data_cores);

                    // Route based on mission type
                    match mission_id.as_str() {
                        "act1_boss" => {
                            // Trigger aftermath dialogue with Commander Veth
                            campaign.current_dialogue_id = Some("act1_boss_aftermath".to_string());
                            next_state.set(GameState::Dialogue);
                        }
                        "act2_boss" => {
                            // Trigger ending dialogue then victory
                            campaign.current_dialogue_id = Some("act2_boss_victory".to_string());
                            next_state.set(GameState::Dialogue);
                        }
                        _ => {
                            next_state.set(GameState::SectorMap);
                        }
                    }
                }
            });
        });
}

pub fn cleanup_result(mut commands: Commands, entities: Query<Entity, With<ResultEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<MissionResult>();
}
