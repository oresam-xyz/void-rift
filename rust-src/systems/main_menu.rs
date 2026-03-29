use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::resources::campaign::CampaignState;
use crate::resources::save::{self, SaveSlots};
use crate::resources::settings::{Difficulty, SettingsState};
use crate::states::GameState;

#[derive(Component)]
pub struct MainMenuEntity;

#[derive(Debug, Clone, Copy, PartialEq)]
enum MenuMode {
    Main,
    NewGameSlots,
    ContinueSlots,
    ConfirmOverwrite(usize),
}

#[derive(Resource)]
pub struct MainMenuState {
    mode: MenuMode,
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self { mode: MenuMode::Main }
    }
}

pub fn setup_main_menu(mut commands: Commands) {
    commands.spawn((Camera2d, MainMenuEntity));
    commands.insert_resource(MainMenuState::default());
    // Refresh save slots whenever we enter the menu
    commands.insert_resource(save::scan_save_slots());
}

pub fn main_menu_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    mut settings: ResMut<SettingsState>,
    mut menu_state: ResMut<MainMenuState>,
    save_slots: Option<Res<SaveSlots>>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let h = window.height();

    let ctx = contexts.ctx_mut();

    let mut style = (*ctx.style()).clone();
    style.visuals.panel_fill = egui::Color32::TRANSPARENT;
    style.visuals.window_fill = egui::Color32::TRANSPARENT;
    ctx.set_style(style);

    let has_saves = save_slots.as_ref().map(|s| s.has_any_saves()).unwrap_or(false);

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

                ui.add_space(h * 0.1);

                match menu_state.mode {
                    MenuMode::Main => {
                        // Difficulty selector
                        ui.label(rt("DIFFICULTY:", 12.0, [113, 128, 150]));
                        ui.add_space(5.0);
                        {
                            let difficulties = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard, Difficulty::Nightmare];
                            let diff_colors: [[u8; 3]; 4] = [[57, 255, 20], [0, 255, 255], [255, 170, 0], [255, 45, 85]];
                            let btn_w = 80.0_f32;
                            let gap = 6.0_f32;
                            let total = btn_w * 4.0 + gap * 3.0;
                            let start_x = (w - total) / 2.0;

                            let y = ui.cursor().min.y;
                            let mut x = start_x;

                            for (diff, color) in difficulties.iter().zip(diff_colors.iter()) {
                                let is_active = settings.difficulty == *diff;
                                let tc = if is_active { *color } else { [74, 85, 104] };

                                let rect = egui::Rect::from_min_size(
                                    egui::pos2(x, y),
                                    egui::vec2(btn_w, 22.0),
                                );

                                let response = ui.allocate_rect(rect, egui::Sense::click());

                                // Draw button
                                let painter = ui.painter();
                                if is_active {
                                    painter.rect_filled(rect, 2.0, egui::Color32::from_rgba_unmultiplied(20, 20, 40, 200));
                                    painter.rect_stroke(rect, 2.0, egui::Stroke::new(1.0, egui::Color32::from_rgb(color[0], color[1], color[2])), egui::epaint::StrokeKind::Outside);
                                }
                                painter.text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    diff.label(),
                                    egui::FontId::monospace(12.0),
                                    egui::Color32::from_rgb(tc[0], tc[1], tc[2]),
                                );

                                if response.clicked() {
                                    settings.difficulty = *diff;
                                }

                                x += btn_w + gap;
                            }

                            // Reserve the vertical space
                            ui.allocate_space(egui::vec2(total, 22.0));
                        }

                        ui.add_space(20.0);

                        // New Game — always available
                        if menu_btn(ui, "> NEW GAME", [155, 48, 255]) {
                            menu_state.mode = MenuMode::NewGameSlots;
                        }
                        ui.add_space(10.0);

                        // Continue — only if saves exist
                        if has_saves {
                            if menu_btn(ui, "> CONTINUE", [155, 48, 255]) {
                                menu_state.mode = MenuMode::ContinueSlots;
                            }
                            ui.add_space(10.0);
                        }
                    }

                    MenuMode::NewGameSlots => {
                        ui.label(rt("SELECT SAVE SLOT", 16.0, [0, 255, 255]));
                        ui.add_space(15.0);

                        if let Some(ref slots) = save_slots {
                            for info in &slots.slots {
                                let label = if info.occupied {
                                    format!(
                                        "SLOT {} — Act {} | {} scrap | {} missions",
                                        info.slot, info.act, info.scrap, info.completed_count
                                    )
                                } else {
                                    format!("SLOT {} — [ EMPTY ]", info.slot)
                                };

                                let color = if info.occupied { [255, 170, 0] } else { [57, 255, 20] };
                                if menu_btn(ui, &format!("> {}", label), color) {
                                    if info.occupied {
                                        menu_state.mode = MenuMode::ConfirmOverwrite(info.slot);
                                    } else {
                                        start_new_game(&mut campaign, &mut next_state, info.slot);
                                    }
                                }
                                ui.add_space(6.0);
                            }
                        }

                        ui.add_space(10.0);
                        if menu_btn(ui, "< BACK", [113, 128, 150]) {
                            menu_state.mode = MenuMode::Main;
                        }
                    }

                    MenuMode::ConfirmOverwrite(slot) => {
                        ui.label(rt(
                            &format!("OVERWRITE SLOT {}?", slot),
                            18.0,
                            [255, 45, 85],
                        ));
                        ui.add_space(5.0);
                        ui.label(rt("This will erase the existing save.", 12.0, [200, 200, 200]));
                        ui.add_space(20.0);

                        if menu_btn(ui, "> CONFIRM", [255, 45, 85]) {
                            start_new_game(&mut campaign, &mut next_state, slot);
                        }
                        ui.add_space(10.0);
                        if menu_btn(ui, "< CANCEL", [113, 128, 150]) {
                            menu_state.mode = MenuMode::NewGameSlots;
                        }
                    }

                    MenuMode::ContinueSlots => {
                        ui.label(rt("SELECT SAVE TO LOAD", 16.0, [0, 255, 255]));
                        ui.add_space(15.0);

                        if let Some(ref slots) = save_slots {
                            for info in &slots.slots {
                                if !info.occupied {
                                    continue;
                                }
                                let label = format!(
                                    "SLOT {} — Act {} | {} scrap | {} missions | {}",
                                    info.slot, info.act, info.scrap, info.completed_count,
                                    info.equipped_ship.to_uppercase()
                                );

                                if menu_btn(ui, &format!("> {}", label), [0, 255, 255]) {
                                    if let Some(loaded) = save::load_from_slot(info.slot) {
                                        *campaign = loaded;
                                        next_state.set(GameState::SectorMap);
                                    }
                                }
                                ui.add_space(6.0);
                            }
                        }

                        ui.add_space(10.0);
                        if menu_btn(ui, "< BACK", [113, 128, 150]) {
                            menu_state.mode = MenuMode::Main;
                        }
                    }
                }

                // Version tag
                ui.add_space(h * 0.1);
                ui.label(
                    egui::RichText::new("v0.1.0-prototype")
                        .size(10.0)
                        .color(egui::Color32::from_rgb(74, 85, 104))
                        .family(egui::FontFamily::Monospace),
                );
            });
        });
}

fn start_new_game(
    campaign: &mut ResMut<CampaignState>,
    next_state: &mut ResMut<NextState<GameState>>,
    slot: usize,
) {
    campaign.new_game();
    campaign.active_save_slot = Some(slot);
    save::save_to_slot(slot, campaign);
    next_state.set(GameState::SectorMap);
}

fn menu_btn(ui: &mut egui::Ui, label: &str, color: [u8; 3]) -> bool {
    let btn = ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(20.0)
                .color(egui::Color32::from_rgb(color[0], color[1], color[2]))
                .family(egui::FontFamily::Monospace),
        )
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::NONE),
    );
    btn.clicked()
}

fn rt(text: &str, size: f32, color: [u8; 3]) -> egui::RichText {
    egui::RichText::new(text)
        .size(size)
        .color(egui::Color32::from_rgb(color[0], color[1], color[2]))
        .family(egui::FontFamily::Monospace)
}

pub fn cleanup_main_menu(mut commands: Commands, entities: Query<Entity, With<MainMenuEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<MainMenuState>();
}
