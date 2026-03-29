use bevy::prelude::*;

use crate::components::combat::CombatPaused;
use crate::components::player::*;
use crate::resources::settings::{MovementMode, SettingsState};

pub fn player_movement_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    settings: Res<SettingsState>,
    paused: Res<CombatPaused>,
    time: Res<Time>,
    mut query: Query<(&mut Transform, &Speed, &PlayerAlive, &mut Sprite), With<Player>>,
) {
    if paused.0 {
        return;
    }

    let Ok((mut transform, speed, alive, mut sprite)) = query.single_mut() else {
        return;
    };

    if !alive.0 {
        return;
    }

    let dt = time.delta_secs();

    match settings.movement_mode {
        MovementMode::Wasd => {
            let mut vx = 0.0_f32;
            let mut vy = 0.0_f32;

            if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
                vx = -1.0;
            } else if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
                vx = 1.0;
            }

            if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
                vy = 1.0; // Bevy Y is up
            } else if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
                vy = -1.0;
            }

            // Diagonal normalization
            let len = (vx * vx + vy * vy).sqrt();
            if len > 0.0 {
                vx /= len;
                vy /= len;
            }

            transform.translation.x += vx * speed.0 * dt;
            transform.translation.y += vy * speed.0 * dt;

            // Tilt animation
            let frame = if vx < -0.1 {
                1
            } else if vx > 0.1 {
                2
            } else {
                0
            };
            if let Some(atlas) = &mut sprite.texture_atlas {
                atlas.index = frame;
            }
        }
        MovementMode::Mouse => {
            let window = windows.single().unwrap();
            if let Some(cursor_pos) = window.cursor_position() {
                // Convert screen coords to world coords (centered)
                let wx = cursor_pos.x - window.width() / 2.0;
                let wy = -(cursor_pos.y - window.height() / 2.0); // flip Y

                let dx = wx - transform.translation.x;
                let dy = wy - transform.translation.y;
                let dist = (dx * dx + dy * dy).sqrt();

                if dist > 8.0 {
                    let nx = dx / dist;
                    let ny = dy / dist;
                    transform.translation.x += nx * speed.0 * dt;
                    transform.translation.y += ny * speed.0 * dt;

                    let frame = if nx < -0.3 {
                        1
                    } else if nx > 0.3 {
                        2
                    } else {
                        0
                    };
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = frame;
                    }
                }
            }
        }
    }

    // Clamp to play area bounds
    let half_w = 480.0_f32;
    let half_h = 360.0_f32;
    transform.translation.x = transform.translation.x.clamp(-half_w + 16.0, half_w - 16.0);
    transform.translation.y = transform.translation.y.clamp(-half_h + 16.0, half_h - 16.0);
}
