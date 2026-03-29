use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::components::combat::*;
use crate::components::player::*;
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

pub fn combat_hud_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut paused: Option<ResMut<CombatPaused>>,
    score: Option<Res<CombatScore>>,
    base: Option<Res<BaseDefense>>,
    wave_tracker: Option<Res<WaveTracker>>,
    campaign: Res<CampaignState>,
    player_query: Query<(&Shield, &BombCount), With<Player>>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();

    let ctx = contexts.ctx_mut();

    let is_paused = paused.as_ref().map(|p| p.0).unwrap_or(false);
    let can_unpause = paused.is_some();
    let current_score = score.as_ref().map(|s| s.0).unwrap_or(0);

    // Top HUD bar
    egui::TopBottomPanel::top("combat_hud_top")
        .frame(
            egui::Frame::default()
                .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200))
                .inner_margin(egui::Margin { left: 10, right: 10, top: 5, bottom: 5 }),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                // Shield bar
                if let Ok((shield, bombs)) = player_query.single() {
                    let shield_pct = shield.current / shield.max;
                    ui.label(
                        egui::RichText::new("SHIELD")
                            .size(11.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    );

                    let bar_w = 120.0;
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(bar_w, 10.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        rect,
                        0.0,
                        egui::Color32::from_rgb(20, 20, 40),
                    );
                    let fill_rect = egui::Rect::from_min_size(
                        rect.min,
                        egui::vec2(bar_w * shield_pct, 10.0),
                    );
                    let bar_color = if shield_pct > 0.5 {
                        egui::Color32::from_rgb(0, 255, 255)
                    } else if shield_pct > 0.25 {
                        egui::Color32::from_rgb(255, 170, 0)
                    } else {
                        egui::Color32::from_rgb(255, 34, 0)
                    };
                    ui.painter().rect_filled(fill_rect, 0.0, bar_color);

                    ui.add_space(15.0);

                    // Bombs
                    ui.label(
                        egui::RichText::new(format!("BOMBS: {}", bombs.current))
                            .size(11.0)
                            .color(egui::Color32::from_rgb(155, 48, 255))
                            .family(egui::FontFamily::Monospace),
                    );
                }

                ui.add_space(15.0);

                // Weapon name
                ui.label(
                    egui::RichText::new(campaign.equipped_weapon_id.to_uppercase().replace('_', " "))
                        .size(11.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .family(egui::FontFamily::Monospace),
                );

                // Score (right-aligned)
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("SCORE: {}", current_score))
                            .size(11.0)
                            .color(egui::Color32::from_rgb(74, 85, 104))
                            .family(egui::FontFamily::Monospace),
                    );

                    // Wave info
                    if let Some(ref wt) = wave_tracker {
                        ui.add_space(15.0);
                        let wave_text = if wt.mission_complete {
                            "CLEAR".to_string()
                        } else {
                            format!("WAVE {}/{}", wt.current_wave, wt.total_waves)
                        };
                        ui.label(
                            egui::RichText::new(wave_text)
                                .size(11.0)
                                .color(egui::Color32::from_rgb(113, 128, 150))
                                .family(egui::FontFamily::Monospace),
                        );
                    }
                });
            });
        });

    // Base defense bar at bottom
    if let Some(ref base) = base {
        egui::TopBottomPanel::bottom("combat_hud_bottom")
            .frame(
                egui::Frame::default()
                    .fill(egui::Color32::from_rgba_unmultiplied(10, 20, 40, 220))
                    .inner_margin(egui::Margin { left: 4, right: 4, top: 2, bottom: 2 }),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("BASE")
                            .size(9.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .family(egui::FontFamily::Monospace),
                    );

                    let hp_pct = base.hp / base.max_hp;
                    let bar_w = w - 60.0;
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(bar_w, 8.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().rect_filled(
                        rect,
                        0.0,
                        egui::Color32::from_rgb(10, 20, 40),
                    );
                    let fill_rect = egui::Rect::from_min_size(
                        rect.min,
                        egui::vec2(bar_w * hp_pct, 8.0),
                    );
                    let bar_color = if hp_pct > 0.5 {
                        egui::Color32::from_rgb(0, 255, 136)
                    } else if hp_pct > 0.25 {
                        egui::Color32::from_rgb(255, 170, 0)
                    } else {
                        egui::Color32::from_rgb(255, 34, 0)
                    };
                    ui.painter().rect_filled(fill_rect, 0.0, bar_color);
                });
            });
    }

    // Pause overlay
    if is_paused {
        egui::Area::new(egui::Id::new("pause_overlay"))
            .fixed_pos(egui::pos2(0.0, 0.0))
            .show(ctx, |ui| {
                let h = window.height();
                ui.set_min_size(egui::vec2(w, h));

                // Dark overlay
                let painter = ui.painter();
                painter.rect_filled(
                    egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h)),
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(0, 0, 0, 180),
                );

                ui.vertical_centered(|ui| {
                    ui.add_space(h * 0.35);

                    ui.label(
                        egui::RichText::new("PAUSED")
                            .size(32.0)
                            .color(egui::Color32::from_rgb(0, 255, 255))
                            .strong()
                            .family(egui::FontFamily::Monospace),
                    );

                    ui.add_space(30.0);

                    let resume = ui.add(
                        egui::Button::new(
                            egui::RichText::new("> RESUME")
                                .size(18.0)
                                .color(egui::Color32::from_rgb(57, 255, 20))
                                .family(egui::FontFamily::Monospace),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(egui::Stroke::NONE),
                    );
                    if resume.clicked() {
                        if let Some(ref mut p) = paused {
                            p.0 = false;
                        }
                    }

                    ui.add_space(10.0);

                    let abandon = ui.add(
                        egui::Button::new(
                            egui::RichText::new("> ABANDON MISSION")
                                .size(18.0)
                                .color(egui::Color32::from_rgb(255, 45, 85))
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
}
