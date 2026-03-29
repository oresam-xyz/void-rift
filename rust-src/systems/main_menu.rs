use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct MainMenuEntity;

pub fn setup_main_menu(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        MainMenuEntity,
    ));
}

pub fn main_menu_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let ctx = contexts.ctx_mut();

    // Configure style
    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::TRANSPARENT;
    style.visuals.window_fill = egui::Color32::TRANSPARENT;
    ctx.set_style(style);

    egui::Area::new(egui::Id::new("main_menu"))
        .fixed_pos(egui::pos2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.set_min_size(egui::vec2(w, h));

            ui.vertical_centered(|ui| {
                ui.add_space(h * 0.2);

                // Title
                ui.label(
                    egui::RichText::new("VOID RIFT")
                        .size(48.0)
                        .color(egui::Color32::from_rgb(0, 255, 255))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(10.0);

                ui.label(
                    egui::RichText::new("A BULLET HELL ODYSSEY")
                        .size(12.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(h * 0.12);

                // New Game button
                let new_game = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> NEW GAME")
                            .size(20.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if new_game.hovered() {
                    ui.ctx().output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                }
                if new_game.clicked() {
                    campaign.new_game();
                    next_state.set(GameState::SectorMap);
                }

                ui.add_space(10.0);

                // Continue button (only if save exists)
                if campaign.started {
                    let cont = ui.add(
                        egui::Button::new(
                            egui::RichText::new("> CONTINUE")
                                .size(20.0)
                                .color(egui::Color32::from_rgb(155, 48, 255))
                                .family(egui::FontFamily::Monospace),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(egui::Stroke::NONE),
                    );
                    if cont.clicked() {
                        next_state.set(GameState::SectorMap);
                    }
                    ui.add_space(10.0);
                }

                // Research button
                let research = ui.add(
                    egui::Button::new(
                        egui::RichText::new("> RESEARCH")
                            .size(20.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    )
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::NONE),
                );
                if research.clicked() {
                    next_state.set(GameState::Research);
                }

                // Version tag at bottom
                ui.add_space(h * 0.15);
                ui.label(
                    egui::RichText::new("v0.1.0-prototype")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(74, 85, 104))
                        .family(egui::FontFamily::Monospace),
                );
            });
        });
}

pub fn cleanup_main_menu(mut commands: Commands, entities: Query<Entity, With<MainMenuEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
