use crate::components::enemy::MovementPattern;
use crate::components::powerup::PowerupType;

#[derive(Debug, Clone)]
pub struct EnemyWaveEntry {
    pub enemy_type: &'static str,
    pub hp: f32,
    pub speed: f32,
    pub pattern: MovementPattern,
    pub scrap: u32,
    pub drop_chance: f32,
    pub drop_type: Option<PowerupType>,
}

#[derive(Debug, Clone)]
pub struct WaveDefinition {
    pub enemies: Vec<EnemyWaveEntry>,
}

/// Get wave compositions for a mission based on wave count.
pub fn get_waves(enemy_waves: u32) -> Vec<WaveDefinition> {
    match enemy_waves {
        3 => waves_3(),
        4 => waves_4(),
        5 => waves_5(),
        6 => waves_6(),
        n => {
            // Fallback: generate procedurally for unknown counts
            let mut waves = waves_4();
            for i in 4..n {
                waves.push(WaveDefinition {
                    enemies: vec![
                        enemy("scout", 40.0 + i as f32 * 5.0, 80.0, MovementPattern::SineWave, 8, 0.1, None),
                        enemy("gunship", 80.0 + i as f32 * 10.0, 50.0, MovementPattern::Strafe, 18, 0.25, Some(PowerupType::Shield)),
                    ],
                });
            }
            waves
        }
    }
}

// ── 3-wave missions (Act 1 early) ────────────────────────────────────────

fn waves_3() -> Vec<WaveDefinition> {
    vec![
        WaveDefinition {
            enemies: vec![
                enemy("scout", 30.0, 60.0, MovementPattern::DriftDown, 8, 0.15, None),
                enemy("scout", 30.0, 60.0, MovementPattern::SineWave, 8, 0.15, None),
                enemy("scout", 30.0, 60.0, MovementPattern::DriftDown, 8, 0.15, None),
            ],
        },
        WaveDefinition {
            enemies: vec![
                enemy("gunship", 60.0, 40.0, MovementPattern::Strafe, 15, 0.3, Some(PowerupType::Shield)),
                enemy("scout", 30.0, 80.0, MovementPattern::SineWave, 8, 0.1, None),
            ],
        },
        WaveDefinition {
            enemies: vec![
                enemy("gunship", 60.0, 50.0, MovementPattern::Strafe, 15, 0.2, None),
                enemy("gunship", 60.0, 50.0, MovementPattern::Strafe, 15, 0.2, None),
                enemy("scout", 25.0, 90.0, MovementPattern::DriftDown, 5, 0.1, None),
            ],
        },
    ]
}

// ── 4-wave missions (Act 1 mid, Act 2 early) ────────────────────────────

fn waves_4() -> Vec<WaveDefinition> {
    vec![
        WaveDefinition {
            enemies: vec![
                enemy("scout", 35.0, 65.0, MovementPattern::DriftDown, 8, 0.1, None),
                enemy("scout", 35.0, 65.0, MovementPattern::SineWave, 8, 0.1, None),
                enemy("scout", 35.0, 65.0, MovementPattern::DriftDown, 8, 0.1, None),
                enemy("scout", 35.0, 65.0, MovementPattern::SineWave, 8, 0.1, None),
            ],
        },
        WaveDefinition {
            enemies: vec![
                enemy("gunship", 70.0, 45.0, MovementPattern::Strafe, 18, 0.25, Some(PowerupType::Speed)),
                enemy("gunship", 70.0, 45.0, MovementPattern::Circle, 18, 0.25, None),
            ],
        },
        WaveDefinition {
            enemies: vec![
                enemy("scout", 30.0, 100.0, MovementPattern::SineWave, 6, 0.1, None),
                enemy("scout", 30.0, 100.0, MovementPattern::Circle, 6, 0.1, None),
                enemy("gunship", 80.0, 50.0, MovementPattern::Strafe, 20, 0.3, Some(PowerupType::Bomb)),
            ],
        },
        WaveDefinition {
            enemies: vec![
                enemy("gunship", 90.0, 55.0, MovementPattern::Circle, 22, 0.35, Some(PowerupType::RapidFire)),
                enemy("gunship", 90.0, 55.0, MovementPattern::Strafe, 22, 0.2, None),
                enemy("scout", 25.0, 110.0, MovementPattern::SineWave, 5, 0.05, None),
            ],
        },
    ]
}

// ── 5-wave missions (Act 2 mid) ─────────────────────────────────────────

fn waves_5() -> Vec<WaveDefinition> {
    let mut waves = waves_4();
    waves.push(WaveDefinition {
        enemies: vec![
            enemy("gunship", 100.0, 60.0, MovementPattern::Circle, 25, 0.3, Some(PowerupType::Shield)),
            enemy("gunship", 100.0, 60.0, MovementPattern::Strafe, 25, 0.3, None),
            enemy("scout", 40.0, 120.0, MovementPattern::SineWave, 8, 0.15, None),
            enemy("scout", 40.0, 120.0, MovementPattern::DriftDown, 8, 0.15, None),
        ],
    });
    waves
}

// ── 6-wave missions (Silence path — hardest) ────────────────────────────

fn waves_6() -> Vec<WaveDefinition> {
    let mut waves = waves_5();
    waves.push(WaveDefinition {
        enemies: vec![
            enemy("gunship", 120.0, 65.0, MovementPattern::Circle, 30, 0.4, Some(PowerupType::RapidFire)),
            enemy("gunship", 120.0, 65.0, MovementPattern::Circle, 30, 0.3, Some(PowerupType::Bomb)),
            enemy("gunship", 100.0, 55.0, MovementPattern::Strafe, 25, 0.2, None),
            enemy("scout", 50.0, 130.0, MovementPattern::SineWave, 10, 0.1, None),
            enemy("scout", 50.0, 130.0, MovementPattern::SineWave, 10, 0.1, None),
        ],
    });
    waves
}

fn enemy(
    enemy_type: &'static str,
    hp: f32,
    speed: f32,
    pattern: MovementPattern,
    scrap: u32,
    drop_chance: f32,
    drop_type: Option<PowerupType>,
) -> EnemyWaveEntry {
    EnemyWaveEntry { enemy_type, hp, speed, pattern, scrap, drop_chance, drop_type }
}
