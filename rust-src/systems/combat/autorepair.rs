use bevy::prelude::*;

use crate::components::combat::CombatPaused;
use crate::components::player::*;
use crate::resources::campaign::CampaignState;

pub fn autorepair_system(
    time: Res<Time>,
    paused: Res<CombatPaused>,
    campaign: Res<CampaignState>,
    mut query: Query<(&mut Shield, &PlayerAlive), With<Player>>,
) {
    if paused.0 {
        return;
    }

    // Only active if auto-repair module is equipped
    if campaign.equipped_special.as_deref() != Some("special_autorepair") {
        return;
    }

    let Ok((mut shield, alive)) = query.single_mut() else {
        return;
    };

    if !alive.0 || shield.current >= shield.max {
        return;
    }

    // Regen 2 HP per second
    let regen = 2.0 * time.delta_secs();
    shield.current = (shield.current + regen).min(shield.max);
}
