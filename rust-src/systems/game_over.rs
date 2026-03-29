use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::states::GameState;

#[derive(Component)]
pub struct GameOverEntity;

pub fn setup_game_over(mut commands: Commands) {
    commands.spawn((Camera2d, GameOverEntity));
}

pub fn game_over_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let ctx = contexts.ctx_mut();

    egui::Area::new(egui::Id::new("game_over"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.25);

                ui.label(
                    egui::RichText::new("MISSION FAILED")
                        .size(36.0)
                        .color(egui::Color32::from_rgb(255, 45, 85))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(15.0);

                ui.label(
                    egui::RichText::new("Your ship has been destroyed.")
                        .size(14.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(40.0);

                let retry = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> RETRY MISSION")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if retry.clicked() {
                    next_state.set(GameState::Briefing);
                }

                ui.add_space(15.0);

                let abandon = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> ABANDON MISSION")
                            .size(18.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if abandon.clicked() {
                    next_state.set(GameState::SectorMap);
                }
            });
        });
}

pub fn cleanup_game_over(mut commands: Commands, entities: Query<Entity, With<GameOverEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
