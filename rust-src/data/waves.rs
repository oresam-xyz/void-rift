use crate::components::enemy::MovementPattern;

#[derive(Debug, Clone)]
pub struct EnemyWaveEntry {
    pub enemy_type: &'static str,
    pub count: u32,
    pub pattern: MovementPattern,
    pub hp: f32,
    pub scrap: u32,
}

#[derive(Debug, Clone)]
pub struct WaveDefinition {
    pub enemies: Vec<EnemyWaveEntry>,
}

pub fn get_waves_for_mission(enemy_waves: u32, is_boss: bool) -> Vec<WaveDefinition> {
    let mut waves = Vec::new();

    for i in 0..enemy_waves {
        let base_count = 3 + i;
        let mut enemies = vec![EnemyWaveEntry {
            enemy_type: "scout",
            count: base_count,
            pattern: if i % 2 == 0 {
                MovementPattern::DriftDown
            } else {
                MovementPattern::SineWave
            },
            hp: 20.0 + (i as f32) * 5.0,
            scrap: 5 + i,
        }];

        if i >= 2 {
            enemies.push(EnemyWaveEntry {
                enemy_type: "gunship",
                count: 1 + i / 3,
                pattern: MovementPattern::Strafe,
                hp: 50.0 + (i as f32) * 10.0,
                scrap: 15 + i * 2,
            });
        }

        waves.push(WaveDefinition { enemies });
    }

    if is_boss {
        waves.push(WaveDefinition {
            enemies: vec![EnemyWaveEntry {
                enemy_type: "boss",
                count: 1,
                pattern: MovementPattern::Strafe,
                hp: 500.0,
                scrap: 100,
            }],
        });
    }

    waves
}

#[derive(Debug, Clone)]
pub struct BossPattern {
    pub pattern_type: &'static str,
    pub bullet_count: u32,
    pub fire_rate: f32,
}

pub fn get_boss_patterns() -> Vec<Vec<BossPattern>> {
    vec![
        // Phase 1
        vec![
            BossPattern { pattern_type: "radial", bullet_count: 8, fire_rate: 1.5 },
            BossPattern { pattern_type: "aimed", bullet_count: 3, fire_rate: 2.0 },
        ],
        // Phase 2
        vec![
            BossPattern { pattern_type: "spiral", bullet_count: 12, fire_rate: 1.0 },
            BossPattern { pattern_type: "radial", bullet_count: 16, fire_rate: 0.8 },
            BossPattern { pattern_type: "aimed", bullet_count: 5, fire_rate: 1.5 },
        ],
    ]
}
