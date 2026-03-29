#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResearchBranch {
    Weapons,
    Ship,
    Intel,
}

#[derive(Debug, Clone)]
pub enum ResearchEffect {
    Stat { stat: &'static str, value: f32 },
    Unlock { unlock: &'static str },
}

#[derive(Debug, Clone)]
pub struct ResearchNode {
    pub id: &'static str,
    pub name: &'static str,
    pub branch: ResearchBranch,
    pub description: &'static str,
    pub cost_scrap: u32,
    pub cost_data_cores: u32,
    pub requires: &'static [&'static str],
    pub faction_gate: Option<&'static str>,
    pub faction_rep_required: Option<i32>,
    pub effect: ResearchEffect,
}

pub fn get_research_nodes() -> Vec<ResearchNode> {
    vec![
        // WEAPONS BRANCH
        ResearchNode {
            id: "w_fire_rate_1", name: "Pulse Capacitor I", branch: ResearchBranch::Weapons,
            description: "+15% fire rate for all weapons.",
            cost_scrap: 30, cost_data_cores: 0, requires: &[],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "global_fire_rate", value: 0.15 },
        },
        ResearchNode {
            id: "w_fire_rate_2", name: "Pulse Capacitor II", branch: ResearchBranch::Weapons,
            description: "+20% fire rate for all weapons.",
            cost_scrap: 60, cost_data_cores: 1, requires: &["w_fire_rate_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "global_fire_rate", value: 0.2 },
        },
        ResearchNode {
            id: "w_damage_1", name: "Plasma Amplifier I", branch: ResearchBranch::Weapons,
            description: "+20% damage for all weapons.",
            cost_scrap: 40, cost_data_cores: 0, requires: &[],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "global_damage", value: 0.2 },
        },
        ResearchNode {
            id: "w_damage_2", name: "Plasma Amplifier II", branch: ResearchBranch::Weapons,
            description: "+25% damage for all weapons.",
            cost_scrap: 80, cost_data_cores: 2, requires: &["w_damage_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "global_damage", value: 0.25 },
        },
        ResearchNode {
            id: "w_scatter_spread", name: "Scatter Choke", branch: ResearchBranch::Weapons,
            description: "Tightens scatter shot spread by 8 degrees.",
            cost_scrap: 50, cost_data_cores: 1, requires: &["w_fire_rate_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "scatter_spread", value: -8.0 },
        },
        ResearchNode {
            id: "w_scatter_count", name: "Extra Pellets", branch: ResearchBranch::Weapons,
            description: "Scatter shot fires 2 additional pellets.",
            cost_scrap: 70, cost_data_cores: 1, requires: &["w_scatter_spread"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "scatter_count", value: 2.0 },
        },
        ResearchNode {
            id: "w_unlock_scatter", name: "Scatter Array", branch: ResearchBranch::Weapons,
            description: "Unlocks Scatter Shot weapon.",
            cost_scrap: 80, cost_data_cores: 1, requires: &["w_fire_rate_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Unlock { unlock: "scatter_shot" },
        },
        ResearchNode {
            id: "w_unlock_beam", name: "Beam Projector", branch: ResearchBranch::Weapons,
            description: "Unlocks Beam Laser weapon.",
            cost_scrap: 100, cost_data_cores: 2, requires: &["w_damage_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Unlock { unlock: "beam_laser" },
        },
        ResearchNode {
            id: "w_unlock_homing", name: "Lock-On System", branch: ResearchBranch::Weapons,
            description: "Unlocks Homing Missiles.",
            cost_scrap: 60, cost_data_cores: 2, requires: &["w_damage_2"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Unlock { unlock: "homing_missiles" },
        },
        ResearchNode {
            id: "w_unlock_lance", name: "Void Resonator", branch: ResearchBranch::Weapons,
            description: "Unlocks the Void Lance. Requires Silence affinity.",
            cost_scrap: 50, cost_data_cores: 4, requires: &["w_damage_2", "i_silence_scanner"],
            faction_gate: Some("silence"), faction_rep_required: Some(20),
            effect: ResearchEffect::Unlock { unlock: "void_lance" },
        },
        // SHIP SYSTEMS BRANCH
        ResearchNode {
            id: "s_shield_1", name: "Shield Matrix I", branch: ResearchBranch::Ship,
            description: "+25 max shield HP.",
            cost_scrap: 35, cost_data_cores: 0, requires: &[],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "shield_hp", value: 25.0 },
        },
        ResearchNode {
            id: "s_shield_2", name: "Shield Matrix II", branch: ResearchBranch::Ship,
            description: "+35 max shield HP.",
            cost_scrap: 70, cost_data_cores: 1, requires: &["s_shield_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "shield_hp", value: 35.0 },
        },
        ResearchNode {
            id: "s_engine_1", name: "Thruster Boost I", branch: ResearchBranch::Ship,
            description: "+15% movement speed.",
            cost_scrap: 30, cost_data_cores: 0, requires: &[],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "speed", value: 0.15 },
        },
        ResearchNode {
            id: "s_engine_2", name: "Thruster Boost II", branch: ResearchBranch::Ship,
            description: "+20% movement speed.",
            cost_scrap: 65, cost_data_cores: 1, requires: &["s_engine_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "speed", value: 0.2 },
        },
        ResearchNode {
            id: "s_bomb_1", name: "Bomb Bay", branch: ResearchBranch::Ship,
            description: "Start each mission with +1 extra bomb.",
            cost_scrap: 50, cost_data_cores: 1, requires: &["s_shield_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "bomb_count", value: 1.0 },
        },
        ResearchNode {
            id: "s_bomb_2", name: "Extended Ordnance", branch: ResearchBranch::Ship,
            description: "Start each mission with +2 extra bombs.",
            cost_scrap: 90, cost_data_cores: 2, requires: &["s_bomb_1"],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "bomb_count", value: 2.0 },
        },
        // INTEL / FACTION BRANCH
        ResearchNode {
            id: "i_salvage", name: "Salvage Rig", branch: ResearchBranch::Intel,
            description: "+20% scrap from all combat.",
            cost_scrap: 25, cost_data_cores: 0, requires: &[],
            faction_gate: None, faction_rep_required: None,
            effect: ResearchEffect::Stat { stat: "scrap_mult", value: 0.2 },
        },
        ResearchNode {
            id: "i_dominion_decoder", name: "Dominion Decoder", branch: ResearchBranch::Intel,
            description: "Reveals hidden Dominion patrol routes on the sector map.",
            cost_scrap: 40, cost_data_cores: 2, requires: &["i_salvage"],
            faction_gate: Some("dominion"), faction_rep_required: Some(10),
            effect: ResearchEffect::Unlock { unlock: "dominion_routes" },
        },
        ResearchNode {
            id: "i_collective_network", name: "Collective Network", branch: ResearchBranch::Intel,
            description: "Collective contacts give 50% more scrap rewards.",
            cost_scrap: 40, cost_data_cores: 2, requires: &["i_salvage"],
            faction_gate: Some("collective"), faction_rep_required: Some(10),
            effect: ResearchEffect::Stat { stat: "collective_scrap_mult", value: 0.5 },
        },
        ResearchNode {
            id: "i_silence_scanner", name: "Rift Scanner", branch: ResearchBranch::Intel,
            description: "Reveals Silence anomaly nodes. Required for Void Lance unlock.",
            cost_scrap: 30, cost_data_cores: 3, requires: &[],
            faction_gate: Some("silence"), faction_rep_required: Some(10),
            effect: ResearchEffect::Unlock { unlock: "silence_nodes" },
        },
    ]
}
