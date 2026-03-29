use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::weapons::{get_base_weapon, WeaponId};
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct EquipmentEntity;

pub fn setup_equipment(mut commands: Commands) {
    commands.spawn((Camera2d, EquipmentEntity));
}

pub fn equipment_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();
    let _h = window.height();

    let ctx = contexts.ctx_mut();

    // Bottom bar
    let mut go_back = false;
    egui::TopBottomPanel::bottom("equip_bottom")
        .frame(
            egui::Frame::default()
                .fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240))
                .inner_margin(egui::Margin { left: 10, right: 10, top: 6, bottom: 6 }),
        )
        .show(ctx, |ui| {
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
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);

                ui.label(
                    egui::RichText::new("SHIP EQUIPMENT")
                        .size(24.0)
                        .color(egui::Color32::from_rgb(57, 255, 20))
                        .strong()
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(5.0);

                ui.label(
                    egui::RichText::new(format!(
                        "EQUIPPED: {}",
                        campaign.equipped_weapon_id.to_uppercase().replace('_', " ")
                    ))
                    .size(13.0)
                    .color(egui::Color32::from_rgb(0, 255, 255))
                    .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                // Weapon list
                let inventory = campaign.inventory.clone();
                let equipped_id = campaign.equipped_weapon_id.clone();

                for weapon_item in &inventory {
                    let is_equipped = weapon_item.id == equipped_id;

                    let weapon_stats = WeaponId::from_str(&weapon_item.id)
                        .map(|id| get_base_weapon(id));

                    let border_color = if is_equipped {
                        egui::Color32::from_rgb(57, 255, 20)
                    } else {
                        egui::Color32::from_rgb(74, 85, 104)
                    };

                    let frame = egui::Frame::default()
                        .inner_margin(12.0)
                        .stroke(egui::Stroke::new(
                            if is_equipped { 2.0 } else { 1.0 },
                            border_color,
                        ))
                        .fill(if is_equipped {
                            egui::Color32::from_rgba_unmultiplied(0, 30, 10, 200)
                        } else {
                            egui::Color32::from_rgba_unmultiplied(8, 8, 15, 200)
                        });

                    frame.show(ui, |ui| {
                        ui.set_min_width(w * 0.5);

                        ui.horizontal(|ui| {
                            // Weapon name
                            ui.vertical(|ui| {
                                let name_color = if is_equipped {
                                    egui::Color32::from_rgb(57, 255, 20)
                                } else {
                                    egui::Color32::from_rgb(0, 255, 255)
                                };

                                ui.label(
                                    egui::RichText::new(&weapon_item.name)
                                        .size(16.0)
                                        .color(name_color)
                                        .strong()
                                        .family(egui::FontFamily::Monospace),
                                );

                                if let Some(ref stats) = weapon_stats {
                                    ui.label(
                                        egui::RichText::new(stats.description)
                                            .size(11.0)
                                            .color(egui::Color32::from_rgb(180, 180, 180))
                                            .family(egui::FontFamily::Monospace),
                                    );

                                    ui.add_space(4.0);

                                    ui.label(
                                        egui::RichText::new(format!(
                                            "DMG: {:.0}  RATE: {:.1}/s  SPD: {:.0}  COUNT: {}  SPREAD: {:.0}°",
                                            stats.damage,
                                            stats.fire_rate,
                                            stats.bullet_speed,
                                            stats.bullet_count,
                                            stats.spread,
                                        ))
                                        .size(10.0)
                                        .color(egui::Color32::from_rgb(113, 128, 150))
                                        .family(egui::FontFamily::Monospace),
                                    );
                                }
                            });

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if is_equipped {
                                    ui.label(
                                        egui::RichText::new("[EQUIPPED]")
                                            .size(12.0)
                                            .color(egui::Color32::from_rgb(57, 255, 20))
                                            .family(egui::FontFamily::Monospace),
                                    );
                                } else {
                                    let btn = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("EQUIP")
                                                .size(12.0)
                                                .color(egui::Color32::from_rgb(0, 255, 255))
                                                .family(egui::FontFamily::Monospace),
                                        )
                                        .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                                    );
                                    if btn.clicked() {
                                        campaign.equip_weapon(&weapon_item.id);
                                    }
                                }
                            });
                        });
                    });

                    ui.add_space(6.0);
                }
            });
        });

    if go_back {
        next_state.set(GameState::SectorMap);
    }
}

pub fn cleanup_equipment(mut commands: Commands, entities: Query<Entity, With<EquipmentEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
}
