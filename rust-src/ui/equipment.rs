use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::data::equipment::{self, EquipmentSlot};
use crate::data::ships;
use crate::data::weapons::{get_base_weapon, WeaponId};
use crate::resources::campaign::CampaignState;
use crate::states::GameState;

#[derive(Component)]
pub struct EquipmentEntity;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlotSelection {
    Ship,
    Slot(EquipmentSlot),
}

#[derive(Resource, Default)]
pub struct EquipmentUiState {
    pub selecting: Option<SlotSelection>,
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
            if back.clicked() { go_back = true; }
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::default().fill(egui::Color32::from_rgba_unmultiplied(8, 8, 15, 240)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(15.0);
                ui.label(rt("SHIP EQUIPMENT", 24.0, [57, 255, 20]).strong());
                ui.add_space(5.0);
                ui.label(rt("Click a slot to change equipment. Modules must be researched first.", 10.0, [113, 128, 150]));
                ui.add_space(15.0);

                let max_w = (w * 0.65).max(420.0);

                // ── SHIP SLOT ──
                render_ship_slot(ui, &mut campaign, &mut ui_state, max_w);
                ui.add_space(10.0);

                // ── EQUIPMENT SLOTS ──
                let slots = [
                    (EquipmentSlot::Weapon, [255u8, 45, 85]),
                    (EquipmentSlot::Shield, [0, 255, 255]),
                    (EquipmentSlot::Engine, [255, 170, 0]),
                    (EquipmentSlot::Special, [155, 48, 255]),
                ];
                for &(slot, color) in &slots {
                    render_equipment_slot(ui, &mut campaign, &mut ui_state, slot, color, max_w);
                    ui.add_space(6.0);
                }
            });
                }); // ScrollArea
        });

    if go_back { next_state.set(GameState::SectorMap); }
}

fn render_ship_slot(
    ui: &mut egui::Ui,
    campaign: &mut ResMut<CampaignState>,
    ui_state: &mut ResMut<EquipmentUiState>,
    max_w: f32,
) {
    let is_selecting = ui_state.selecting == Some(SlotSelection::Ship);
    let current_ship = ships::find_ship(&campaign.equipped_ship);
    let ship_name = current_ship.as_ref().map(|s| s.name).unwrap_or("Unknown");
    let ship_desc = current_ship.as_ref().map(|s| s.description).unwrap_or("");

    let color = egui::Color32::from_rgb(200, 180, 255);
    let frame = egui::Frame::default()
        .inner_margin(10.0)
        .stroke(egui::Stroke::new(if is_selecting { 2.0 } else { 1.0 }, color))
        .fill(egui::Color32::from_rgba_unmultiplied(20, 12, 30, 220));

    frame.show(ui, |ui| {
        ui.set_min_width(max_w);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(rt("SHIP:", 13.0, [200, 180, 255]).strong());
                ui.label(rt(ship_name, 15.0, [220, 220, 220]).strong());
                ui.label(rt(ship_desc, 9.0, [140, 140, 140]));
                if let Some(ref ship) = current_ship {
                    let buffs = format!(
                        "RATE:{:.0}%  DMG:{:.0}%  SPD:{:.0}%  SHIELD:+{:.0}",
                        (ship.fire_rate_mult - 1.0) * 100.0,
                        (ship.damage_mult - 1.0) * 100.0,
                        (ship.speed_mult - 1.0) * 100.0,
                        ship.shield_bonus,
                    );
                    ui.label(rt(&buffs, 9.0, [57, 255, 20]));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if is_selecting { "CANCEL" } else { "CHANGE" };
                let btn = ui.add(
                    egui::Button::new(rt(label, 10.0, [200, 180, 255]))
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(egui::Stroke::new(1.0, color)),
                );
                if btn.clicked() {
                    ui_state.selecting = if is_selecting { None } else { Some(SlotSelection::Ship) };
                }
            });
        });
    });

    if is_selecting {
        ui.add_space(2.0);
        let all_ships = ships::get_ships();
        for ship in &all_ships {
            let is_current = ship.id == campaign.equipped_ship;
            let unlocked = ship.required_unlock.is_empty()
                || campaign.research_unlocked.contains(&ship.required_unlock.to_string());

            let item_frame = egui::Frame::default()
                .inner_margin(8.0)
                .fill(if is_current {
                    egui::Color32::from_rgba_unmultiplied(0, 30, 10, 180)
                } else if !unlocked {
                    egui::Color32::from_rgba_unmultiplied(15, 10, 10, 180)
                } else {
                    egui::Color32::from_rgba_unmultiplied(20, 20, 30, 180)
                })
                .stroke(egui::Stroke::new(1.0, if is_current {
                    egui::Color32::from_rgb(57, 255, 20)
                } else if !unlocked {
                    egui::Color32::from_rgb(60, 40, 40)
                } else {
                    egui::Color32::from_rgb(50, 50, 60)
                }));

            item_frame.show(ui, |ui| {
                ui.set_min_width(max_w - 20.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        let name_color = if !unlocked { [80, 60, 60] } else { [200, 200, 200] };
                        ui.label(rt(ship.name, 12.0, name_color));
                        ui.label(rt(ship.description, 9.0, if unlocked { [140, 140, 140] } else { [60, 50, 50] }));
                        let buffs = format!(
                            "RATE:+{:.0}%  DMG:+{:.0}%  SPD:+{:.0}%  SHIELD:+{:.0}",
                            (ship.fire_rate_mult - 1.0) * 100.0,
                            (ship.damage_mult - 1.0) * 100.0,
                            (ship.speed_mult - 1.0) * 100.0,
                            ship.shield_bonus,
                        );
                        ui.label(rt(&buffs, 9.0, if unlocked { [57, 255, 20] } else { [50, 50, 50] }));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if is_current {
                            ui.label(rt("ACTIVE", 10.0, [57, 255, 20]));
                        } else if !unlocked {
                            ui.label(rt("LOCKED", 10.0, [255, 45, 85]));
                        } else {
                            let btn = ui.add(
                                egui::Button::new(rt("SELECT", 10.0, [0, 255, 255]))
                                    .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                            );
                            if btn.clicked() {
                                campaign.equipped_ship = ship.id.to_string();
                                ui_state.selecting = None;
                            }
                        }
                    });
                });
            });
            ui.add_space(2.0);
        }
    }
}

fn render_equipment_slot(
    ui: &mut egui::Ui,
    campaign: &mut ResMut<CampaignState>,
    ui_state: &mut ResMut<EquipmentUiState>,
    slot: EquipmentSlot,
    color: [u8; 3],
    max_w: f32,
) {
    let is_selecting = ui_state.selecting == Some(SlotSelection::Slot(slot));
    let equipped_id = campaign.get_equipped(slot).map(|s| s.to_string());
    let has_item = match slot {
        EquipmentSlot::Weapon => true,
        _ => equipped_id.is_some(),
    };

    let equipped_name = match slot {
        EquipmentSlot::Weapon => {
            WeaponId::from_str(equipped_id.as_deref().unwrap_or(""))
                .map(|id| get_base_weapon(id).name.to_string())
                .unwrap_or_else(|| equipped_id.clone().unwrap_or("EMPTY".to_string()).to_uppercase().replace('_', " "))
        }
        _ => equipped_id.as_ref()
            .and_then(|id| equipment::find_module(id))
            .map(|m| m.name.to_string())
            .unwrap_or("[ EMPTY ]".to_string()),
    };

    let slot_color = egui::Color32::from_rgb(color[0], color[1], color[2]);
    let border = if has_item { slot_color } else { egui::Color32::from_rgb(50, 50, 60) };

    let frame = egui::Frame::default()
        .inner_margin(10.0)
        .stroke(egui::Stroke::new(if is_selecting { 2.0 } else { 1.0 }, border))
        .fill(if has_item {
            egui::Color32::from_rgba_unmultiplied(15, 15, 25, 220)
        } else {
            egui::Color32::from_rgba_unmultiplied(10, 10, 15, 200)
        });

    frame.show(ui, |ui| {
        ui.set_min_width(max_w);
        ui.horizontal(|ui| {
            ui.label(rt(&format!("{}:", slot.label()), 13.0, color).strong());
            ui.add_space(8.0);
            let name_c = if has_item { [220, 220, 220] } else { [80, 80, 90] };
            ui.label(rt(&equipped_name, 13.0, name_c));

            if let Some(ref eid) = equipped_id {
                if slot != EquipmentSlot::Weapon {
                    if let Some(m) = equipment::find_module(eid) {
                        ui.add_space(10.0);
                        ui.label(rt(m.stat_label, 10.0, [57, 255, 20]));
                    }
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let label = if is_selecting { "CANCEL" } else { "CHANGE" };
                let btn = ui.add(
                    egui::Button::new(rt(label, 10.0, color))
                        .fill(egui::Color32::TRANSPARENT)
                        .stroke(egui::Stroke::new(1.0, slot_color)),
                );
                if btn.clicked() {
                    ui_state.selecting = if is_selecting { None } else { Some(SlotSelection::Slot(slot)) };
                }
                if has_item && slot != EquipmentSlot::Weapon {
                    let rm = ui.add(
                        egui::Button::new(rt("REMOVE", 10.0, [255, 45, 85]))
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 45, 85))),
                    );
                    if rm.clicked() { campaign.unequip_slot(slot); }
                    ui.add_space(5.0);
                }
            });
        });
    });

    if is_selecting {
        ui.add_space(2.0);
        match slot {
            EquipmentSlot::Weapon => {
                // Show ALL weapons, not just inventory
                let all_weapons = [
                    WeaponId::PulseCannon,
                    WeaponId::ScatterShot,
                    WeaponId::BeamLaser,
                    WeaponId::HomingMissiles,
                    WeaponId::VoidLance,
                ];
                for &wid in &all_weapons {
                    let base = get_base_weapon(wid);
                    let id_str = wid.as_str();
                    let is_current = campaign.equipped_weapon_id == id_str;
                    let in_inventory = campaign.inventory.iter().any(|w| w.id == id_str);
                    let stats_str = format!("DMG:{:.0} RATE:{:.1}/s x{} {:.0}°",
                        base.damage, base.fire_rate, base.bullet_count, base.spread);
                    render_selectable_item(ui, base.name, is_current, in_inventory,
                        Some(&stats_str), Some(base.description), max_w,
                        || { campaign.equip_weapon(id_str); ui_state.selecting = None; },
                    );
                }
            }
            _ => {
                let modules = equipment::get_modules_for_slot(slot);
                for module in &modules {
                    let is_current = equipped_id.as_deref() == Some(module.id);
                    let unlocked = campaign.research_unlocked.contains(&module.required_unlock.to_string());
                    render_selectable_item(ui, module.name, is_current, unlocked,
                        Some(module.stat_label), Some(module.description), max_w,
                        || { campaign.equip_slot(slot, module.id); ui_state.selecting = None; },
                    );
                }
            }
        }
    }
}

fn render_selectable_item(
    ui: &mut egui::Ui,
    name: &str,
    is_current: bool,
    unlocked: bool,
    stat_line: Option<&str>,
    desc: Option<&str>,
    max_w: f32,
    mut on_select: impl FnMut(),
) {
    let item_frame = egui::Frame::default()
        .inner_margin(8.0)
        .fill(if is_current {
            egui::Color32::from_rgba_unmultiplied(0, 30, 10, 180)
        } else if !unlocked {
            egui::Color32::from_rgba_unmultiplied(15, 10, 10, 180)
        } else {
            egui::Color32::from_rgba_unmultiplied(20, 20, 30, 180)
        })
        .stroke(egui::Stroke::new(1.0, if is_current {
            egui::Color32::from_rgb(57, 255, 20)
        } else if !unlocked {
            egui::Color32::from_rgb(60, 40, 40)
        } else {
            egui::Color32::from_rgb(50, 50, 60)
        }));

    item_frame.show(ui, |ui| {
        ui.set_min_width(max_w - 20.0);
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                let nc = if !unlocked { [80, 60, 60] } else { [200, 200, 200] };
                ui.label(rt(name, 12.0, nc));
                if let Some(d) = desc {
                    let dc = if unlocked { [140, 140, 140] } else { [60, 50, 50] };
                    ui.label(rt(d, 9.0, dc));
                }
                if let Some(s) = stat_line {
                    let sc = if unlocked { [113, 128, 150] } else { [50, 50, 50] };
                    ui.label(rt(s, 9.0, sc));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if is_current {
                    ui.label(rt("ACTIVE", 10.0, [57, 255, 20]));
                } else if !unlocked {
                    ui.label(rt("LOCKED", 10.0, [255, 45, 85]));
                } else {
                    let btn = ui.add(
                        egui::Button::new(rt("SELECT", 10.0, [0, 255, 255]))
                            .fill(egui::Color32::from_rgba_unmultiplied(0, 68, 102, 100))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 255, 255))),
                    );
                    if btn.clicked() { on_select(); }
                }
            });
        });
    });
    ui.add_space(2.0);
}

/// Helper to create monospace RichText
fn rt(text: &str, size: f32, color: [u8; 3]) -> egui::RichText {
    egui::RichText::new(text)
        .size(size)
        .color(egui::Color32::from_rgb(color[0], color[1], color[2]))
        .family(egui::FontFamily::Monospace)
}

pub fn cleanup_equipment(mut commands: Commands, entities: Query<Entity, With<EquipmentEntity>>) {
    for entity in entities.iter() {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<EquipmentUiState>();
}
