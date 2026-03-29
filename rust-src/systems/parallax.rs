use bevy::prelude::*;

use crate::components::parallax::ParallaxLayer;

pub fn parallax_system(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &ParallaxLayer)>,
) {
    let dt = time.delta_secs();
    let base_speed = 60.0; // pixels per second

    for (mut transform, layer) in query.iter_mut() {
        transform.translation.y -= layer.speed * base_speed * dt;

        // Wrap around
        if transform.translation.y < -400.0 {
            transform.translation.y += 800.0;
        }
    }
}
