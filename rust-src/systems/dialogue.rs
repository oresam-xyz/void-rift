use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::dialogue::get_dialogues;
use crate::data::missions::get_missions;
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct DialogueEntity;

#[derive(Resource)]
pub struct DialogueState {
    pub char_index: usize,
    pub elapsed: f32,
    pub choice_made: bool,
    pub response_text: Option<String>,
}

pub fn setup_dialogue(mut commands: Commands) {
    commands.spawn((Camera2d, DialogueEntity));
    commands.insert_resource(DialogueState {
        char_index: 0,
        elapsed: 0.0,
        choice_made: false,
        response_text: None,
    });
}

pub fn dialogue_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    mut dialogue_state: ResMut<DialogueState>,
    time: Res<Time>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let dialogue_id = campaign.current_dialogue_id.clone().unwrap_or_default();
    let dialogues = get_dialogues();
    let Some(dialogue) = dialogues.get(dialogue_id.as_str()) else {
        next_state.set(GameState::SectorMap);
        return;
    };

    // Typewriter effect
    dialogue_state.elapsed += time.delta_secs();
    let chars_per_sec = 25.0;
    dialogue_state.char_index = (dialogue_state.elapsed * chars_per_sec) as usize;

    let text = if dialogue_state.choice_made {
        dialogue_state.response_text.as_deref().unwrap_or("")
    } else {
        dialogue.text
    };
    let visible_chars = dialogue_state.char_index.min(text.len());
    let visible_text: String = text.chars().take(visible_chars).collect();

    let ctx = contexts.ctx_mut();

    egui::Area::new(egui::Id::new("dialogue"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.2);

                // Speaker name
                let [r, g, b] = dialogue.speaker_color;
                ui.label(
                    egui::RichText::new(dialogue.speaker)
                        .size(16.0)
                        .color(egui::Color32::from_rgb(r, g, b))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                // Dialogue text
                let frame = egui::Frame::default()
                    .inner_margin(20.0)
                    .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 220));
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

                if dialogue_state.choice_made {
                    // Show continue button after choice
                    let cont = ui.add(
                        egui::Button::new(
                            egui::RichText::new(">> CONTINUE <<")
                                .size(16.0)
                                .color(egui::Color32::from_rgb(0, 255, 255))
                                .family(egui::FontFamily::Monospace),
                        )
                        .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                    );
                    if cont.clicked() {
                        // Complete the mission node (if this dialogue is a mission)
                        let missions = get_missions();
                        if let Some(mission) = missions.iter().find(|m| m.id == dialogue_id.as_str()) {
                            campaign.complete_mission(
                                mission.id,
                                mission.scrap_reward,
                                mission.data_core_reward,
                            );
                        }

                        // Route based on dialogue type
                        let next = match dialogue_id.as_str() {
                            "act2_boss_victory" => GameState::Victory,
                            _ => GameState::SectorMap,
                        };
                        campaign.current_dialogue_id = None;
                        next_state.set(next);
                    }
                } else {
                    // Show choices
                    for choice in &dialogue.choices {
                        let faction_color = match choice.faction {
                            "dominion" => egui::Color32::from_rgb(255, 215, 0),
                            "collective" => egui::Color32::from_rgb(0, 206, 209),
                            "silence" => egui::Color32::from_rgb(138, 43, 226),
                            _ => egui::Color32::from_rgb(113, 128, 150),
                        };

                        let btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new(format!("> {}", choice.label))
                                    .size(14.0)
                                    .color(faction_color)
                                    .family(egui::FontFamily::Monospace),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE),
                        );

                        if btn.clicked() {
                            campaign.apply_faction_choice(choice.faction, choice.rep_change);
                            dialogue_state.choice_made = true;
                            dialogue_state.response_text = Some(choice.next_text.to_string());
                            dialogue_state.char_index = 0;
                            dialogue_state.elapsed = 0.0;
                        }

                        ui.add_space(5.0);
                    }
                }
            });
        });
}

pub fn cleanup_dialogue(mut commands: Commands, entities: Query<Entity, With<DialogueEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<DialogueState>();
}
