use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::equipment::{self, EquipmentSlot};
use crate::data::weapons::{get_base_weapon, WeaponId};
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct EquipmentEntity;

#[derive(Resource, Default)]
pub struct EquipmentUiState {
    /// Which slot is expanded for selection (None = all collapsed)
    pub selecting_slot: Option<EquipmentSlot>,
}

pub fn setup_equipment(mut commands: Commands) {
    commands.spawn((Camera2d, EquipmentEntity));
    commands.insert_resource(EquipmentUiState::default());
}

pub fn equipment_ui(
    mut contexts: EguiContexts,
    mut next_state: ResMut<NextState<GameState>>,
    mut campaign: ResMut<CampaignState>,
    mut ui_state: ResMut<EquipmentUiState>,
    windows: Query<&Window>,
) {
    let window = windows.single().unwrap();
    let w = window.width();

    let ctx = contexts.ctx_mut();

    let mut go_back = false;

    // Footer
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

    // Main content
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
                    egui::RichText::new("Select modules for each slot. Click a slot to change equipment.")
                        .size(11.0)
                        .color(egui::Color32::from_rgb(113, 128, 150))
                        .family(egui::FontFamily::Monospace),
                );

                ui.add_space(20.0);

                let slots = [
                    EquipmentSlot::Weapon,
                    EquipmentSlot::Shield,
                    EquipmentSlot::Engine,
                    EquipmentSlot::Special,
                ];

                let max_width = (w * 0.6).max(400.0);

                for &slot in &slots {
                    let equipped_id = campaign.get_equipped(slot).map(|s| s.to_string());
                    let is_selecting = ui_state.selecting_slot == Some(slot);

                    // Slot header
                    let slot_color = match slot {
                        EquipmentSlot::Weapon => egui::Color32::from_rgb(255, 45, 85),
                        EquipmentSlot::Shield => egui::Color32::from_rgb(0, 255, 255),
                        EquipmentSlot::Engine => egui::Color32::from_rgb(255, 170, 0),
                        EquipmentSlot::Special => egui::Color32::from_rgb(155, 48, 255),
                    };

                    let equipped_name = match slot {
                        EquipmentSlot::Weapon => {
                            WeaponId::from_str(equipped_id.as_deref().unwrap_or(""))
                                .map(|id| get_base_weapon(id).name.to_string())
                                .unwrap_or_else(|| equipped_id.clone().unwrap_or("EMPTY".to_string()).to_uppercase().replace('_', " "))
                        }
                        _ => {
                            equipped_id.as_ref()
                                .and_then(|id| equipment::find_module(id))
                                .map(|m| m.name.to_string())
                                .unwrap_or("[ EMPTY ]".to_string())
                        }
                    };

                    let has_item = match slot {
                        EquipmentSlot::Weapon => true, // always has a weapon
                        _ => equipped_id.is_some(),
                    };

                    let border_color = if has_item { slot_color } else { egui::Color32::from_rgb(50, 50, 60) };
                    let bg = if has_item {
                        egui::Color32::from_rgba_unmultiplied(15, 15, 25, 220)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(10, 10, 15, 200)
                    };

                    let frame = egui::Frame::default()
                        .inner_margin(10.0)
                        .stroke(egui::Stroke::new(if is_selecting { 2.0 } else { 1.0 }, border_color))
                        .fill(bg);

                    frame.show(ui, |ui| {
                        ui.set_min_width(max_width);

                        ui.horizontal(|ui| {
                            // Slot label
                            ui.label(
                                egui::RichText::new(format!("{}:", slot.label()))
                                    .size(13.0)
                                    .color(slot_color)
                                    .strong()
                                    .family(egui::FontFamily::Monospace),
                            );

                            ui.add_space(8.0);

                            // Equipped item name
                            let name_color = if has_item {
                                egui::Color32::from_rgb(220, 220, 220)
                            } else {
                                egui::Color32::from_rgb(80, 80, 90)
                            };
                            ui.label(
                                egui::RichText::new(&equipped_name)
                                    .size(13.0)
                                    .color(name_color)
                                    .family(egui::FontFamily::Monospace),
                            );

                            // Stat info for equipped module
                            if let Some(ref eid) = equipped_id {
                                if slot != EquipmentSlot::Weapon {
                                    if let Some(module) = equipment::find_module(eid) {
                                        ui.add_space(10.0);
                                        ui.label(
                                            egui::RichText::new(module.stat_label)
                                                .size(10.0)
                                                .color(egui::Color32::from_rgb(57, 255, 20))
                                                .family(egui::FontFamily::Monospace),
                                        );
                                    }
                                }
                            }

                            // Right-aligned buttons
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let change_label = if is_selecting { "CANCEL" } else { "CHANGE" };
                                let change_btn = ui.add(
                                    egui::Button::new(
                                        egui::RichText::new(change_label)
                                            .size(10.0)
                                            .color(slot_color)
                                            .family(egui::FontFamily::Monospace),
                                    )
                                    .fill(egui::Color32::TRANSPARENT)
                                    .stroke(egui::Stroke::new(1.0, slot_color)),
                                );
                                if change_btn.clicked() {
                                    if is_selecting {
                                        ui_state.selecting_slot = None;
                                    } else {
                                        ui_state.selecting_slot = Some(slot);
                                    }
                                }

                                // Unequip button (not for weapons)
                                if has_item && slot != EquipmentSlot::Weapon {
                                    let remove_btn = ui.add(
                                        egui::Button::new(
                                            egui::RichText::new("REMOVE")
                                                .size(10.0)
                                                .color(egui::Color32::from_rgb(255, 45, 85))
                                                .family(egui::FontFamily::Monospace),
                                        )
                                        .fill(egui::Color32::TRANSPARENT)
                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 45, 85))),
                                    );
                                    if remove_btn.clicked() {
                                        campaign.unequip_slot(slot);
                                    }
                                    ui.add_space(5.0);
                                }
                            });
                        });
                    });

                    // Selection dropdown
                    if is_selecting {
                        ui.add_space(2.0);

                        match slot {
                            EquipmentSlot::Weapon => {
                                // Show weapons from inventory
                                let inventory = campaign.inventory.clone();
                                for weapon_item in &inventory {
                                    let is_current = weapon_item.id == campaign.equipped_weapon_id;
                                    let stats = WeaponId::from_str(&weapon_item.id)
                                        .map(|id| get_base_weapon(id));

                                    let item_frame = egui::Frame::default()
                                        .inner_margin(8.0)
                                        .fill(if is_current {
                                            egui::Color32::from_rgba_unmultiplied(0, 30, 10, 180)
                                        } else {
                                            egui::Color32::from_rgba_unmultiplied(20, 20, 30, 180)
                                        })
                                        .stroke(egui::Stroke::new(1.0, if is_current {
                                            egui::Color32::from_rgb(57, 255, 20)
                                        } else {
                                            egui::Color32::from_rgb(50, 50, 60)
                                        }));

                                    item_frame.show(ui, |ui| {
                                        ui.set_min_width(max_width - 20.0);
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&weapon_item.name)
                                                        .size(12.0)
                                                        .color(egui::Color32::from_rgb(200, 200, 200))
                                                        .family(egui::FontFamily::Monospace),
                                                );
                                                if let Some(ref s) = stats {
                                                    ui.label(
                                                        egui::RichText::new(format!(
                                                            "DMG:{:.0} RATE:{:.1}/s SPD:{:.0} x{} {:.0}°",
                                                            s.damage, s.fire_rate, s.bullet_speed, s.bullet_count, s.spread
                                                        ))
                                                        .size(9.0)
                                                        .color(egui::Color32::from_rgb(113, 128, 150))
                                                        .family(egui::FontFamily::Monospace),
                                                    );
                                                }
                                            });
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if is_current {
                                                    ui.label(
                                                        egui::RichText::new("ACTIVE")
                                                            .size(10.0)
                                                            .color(egui::Color32::from_rgb(57, 255, 20))
                                                            .family(egui::FontFamily::Monospace),
                                                    );
                                                } else {
                                                    let btn = ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new("SELECT")
                                                                .size(10.0)
                                                                .color(egui::Color32::from_rgb(0, 255, 255))
                                                                .family(egui::FontFamily::Monospace),
                                                        )
                                                        .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                                                    );
                                                    if btn.clicked() {
                                                        campaign.equip_weapon(&weapon_item.id);
                                                        ui_state.selecting_slot = None;
                                                    }
                                                }
                                            });
                                        });
                                    });
                                    ui.add_space(2.0);
                                }
                            }
                            _ => {
                                // Show modules for this slot
                                let modules = equipment::get_modules_for_slot(slot);
                                for module in &modules {
                                    let is_current = equipped_id.as_deref() == Some(module.id);

                                    let item_frame = egui::Frame::default()
                                        .inner_margin(8.0)
                                        .fill(if is_current {
                                            egui::Color32::from_rgba_unmultiplied(0, 30, 10, 180)
                                        } else {
                                            egui::Color32::from_rgba_unmultiplied(20, 20, 30, 180)
                                        })
                                        .stroke(egui::Stroke::new(1.0, if is_current {
                                            egui::Color32::from_rgb(57, 255, 20)
                                        } else {
                                            egui::Color32::from_rgb(50, 50, 60)
                                        }));

                                    item_frame.show(ui, |ui| {
                                        ui.set_min_width(max_width - 20.0);
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(module.name)
                                                        .size(12.0)
                                                        .color(egui::Color32::from_rgb(200, 200, 200))
                                                        .family(egui::FontFamily::Monospace),
                                                );
                                                ui.label(
                                                    egui::RichText::new(module.description)
                                                        .size(9.0)
                                                        .color(egui::Color32::from_rgb(140, 140, 140))
                                                        .family(egui::FontFamily::Monospace),
                                                );
                                                ui.label(
                                                    egui::RichText::new(module.stat_label)
                                                        .size(10.0)
                                                        .color(egui::Color32::from_rgb(57, 255, 20))
                                                        .family(egui::FontFamily::Monospace),
                                                );
                                            });
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if is_current {
                                                    ui.label(
                                                        egui::RichText::new("ACTIVE")
                                                            .size(10.0)
                                                            .color(egui::Color32::from_rgb(57, 255, 20))
                                                            .family(egui::FontFamily::Monospace),
                                                    );
                                                } else {
                                                    let btn = ui.add(
                                                        egui::Button::new(
                                                            egui::RichText::new("SELECT")
                                                                .size(10.0)
                                                                .color(egui::Color32::from_rgb(0, 255, 255))
                                                                .family(egui::FontFamily::Monospace),
                                                        )
                                                        .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                                                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                                                    );
                                                    if btn.clicked() {
                                                        campaign.equip_slot(slot, module.id);
                                                        ui_state.selecting_slot = None;
                                                    }
                                                }
                                            });
                                        });
                                    });
                                    ui.add_space(2.0);
                                }
                            }
                        }

                        ui.add_space(4.0);
                    }

                    ui.add_space(8.0);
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
    commands.remove_resource::<EquipmentUiState>();
}
