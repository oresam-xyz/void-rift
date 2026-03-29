use bevy::prelude::*;

use crate::components::boss::*;
use crate::components::combat::CombatPaused;
use crate::components::enemy::*;

/// Check boss HP and trigger phase transitions
pub fn boss_phase_system(
    paused: Res<CombatPaused>,
    mut bosses: Query<(&Health, &mut BossPhaseTracker, &mut MovementPattern), With<Boss>>,
) {
    if paused.0 {
        return;
    }

    for (health, mut tracker, mut pattern) in bosses.iter_mut() {
        let hp_fraction = health.current / health.max;

        // Find the correct phase based on HP
        let mut target_phase = tracker.current_phase;
        for (i, phase_config) in tracker.phases.iter().enumerate() {
            if hp_fraction <= phase_config.hp_threshold && i > tracker.current_phase {
                target_phase = i;
            }
        }

        if target_phase != tracker.current_phase {
            tracker.current_phase = target_phase;
            if let Some(phase_config) = tracker.phases.get(target_phase) {
                *pattern = phase_config.movement_pattern;
            }
        }
    }
}
