export type ResearchBranch = 'weapons' | 'ship' | 'intel'

export interface ResearchEffect {
  stat: string
  value: number
}

export interface ResearchUnlock {
  unlock: string
}

export interface ResearchNode {
  id: string
  name: string
  branch: ResearchBranch
  description: string
  cost: { scrap: number; dataCores: number }
  requires: string[]
  factionGate?: 'dominion' | 'collective' | 'silence'
  factionRepRequired?: number
  effect: ResearchEffect | ResearchUnlock
}

export const RESEARCH_NODES: ResearchNode[] = [
  // ─── WEAPONS BRANCH ─────────────────────────────────────────
  {
    id: 'w_fire_rate_1',
    name: 'Pulse Capacitor I',
    branch: 'weapons',
    description: '+15% fire rate for all weapons.',
    cost: { scrap: 30, dataCores: 0 },
    requires: [],
    effect: { stat: 'global_fire_rate', value: 0.15 },
  },
  {
    id: 'w_fire_rate_2',
    name: 'Pulse Capacitor II',
    branch: 'weapons',
    description: '+20% fire rate for all weapons.',
    cost: { scrap: 60, dataCores: 1 },
    requires: ['w_fire_rate_1'],
    effect: { stat: 'global_fire_rate', value: 0.2 },
  },
  {
    id: 'w_damage_1',
    name: 'Plasma Amplifier I',
    branch: 'weapons',
    description: '+20% damage for all weapons.',
    cost: { scrap: 40, dataCores: 0 },
    requires: [],
    effect: { stat: 'global_damage', value: 0.2 },
  },
  {
    id: 'w_damage_2',
    name: 'Plasma Amplifier II',
    branch: 'weapons',
    description: '+25% damage for all weapons.',
    cost: { scrap: 80, dataCores: 2 },
    requires: ['w_damage_1'],
    effect: { stat: 'global_damage', value: 0.25 },
  },
  {
    id: 'w_scatter_spread',
    name: 'Scatter Choke',
    branch: 'weapons',
    description: 'Tightens scatter shot spread by 8 degrees.',
    cost: { scrap: 50, dataCores: 1 },
    requires: ['w_fire_rate_1'],
    effect: { stat: 'scatter_spread', value: -8 },
  },
  {
    id: 'w_scatter_count',
    name: 'Extra Pellets',
    branch: 'weapons',
    description: 'Scatter shot fires 2 additional pellets.',
    cost: { scrap: 70, dataCores: 1 },
    requires: ['w_scatter_spread'],
    effect: { stat: 'scatter_count', value: 2 },
  },
  {
    id: 'w_unlock_scatter',
    name: 'Scatter Array',
    branch: 'weapons',
    description: 'Unlocks Scatter Shot weapon.',
    cost: { scrap: 80, dataCores: 1 },
    requires: ['w_fire_rate_1'],
    effect: { unlock: 'scatter_shot' },
  },
  {
    id: 'w_unlock_beam',
    name: 'Beam Projector',
    branch: 'weapons',
    description: 'Unlocks Beam Laser weapon.',
    cost: { scrap: 100, dataCores: 2 },
    requires: ['w_damage_1'],
    effect: { unlock: 'beam_laser' },
  },
  {
    id: 'w_unlock_homing',
    name: 'Lock-On System',
    branch: 'weapons',
    description: 'Unlocks Homing Missiles.',
    cost: { scrap: 60, dataCores: 2 },
    requires: ['w_damage_2'],
    effect: { unlock: 'homing_missiles' },
  },
  {
    id: 'w_unlock_lance',
    name: 'Void Resonator',
    branch: 'weapons',
    description: 'Unlocks the Void Lance. Requires Silence affinity.',
    cost: { scrap: 50, dataCores: 4 },
    requires: ['w_damage_2', 'i_silence_scanner'],
    factionGate: 'silence',
    factionRepRequired: 20,
    effect: { unlock: 'void_lance' },
  },

  // ─── SHIP SYSTEMS BRANCH ─────────────────────────────────────
  {
    id: 's_shield_1',
    name: 'Shield Matrix I',
    branch: 'ship',
    description: '+25 max shield HP.',
    cost: { scrap: 35, dataCores: 0 },
    requires: [],
    effect: { stat: 'shield_hp', value: 25 },
  },
  {
    id: 's_shield_2',
    name: 'Shield Matrix II',
    branch: 'ship',
    description: '+35 max shield HP.',
    cost: { scrap: 70, dataCores: 1 },
    requires: ['s_shield_1'],
    effect: { stat: 'shield_hp', value: 35 },
  },
  {
    id: 's_engine_1',
    name: 'Thruster Boost I',
    branch: 'ship',
    description: '+15% movement speed.',
    cost: { scrap: 30, dataCores: 0 },
    requires: [],
    effect: { stat: 'speed', value: 0.15 },
  },
  {
    id: 's_engine_2',
    name: 'Thruster Boost II',
    branch: 'ship',
    description: '+20% movement speed.',
    cost: { scrap: 65, dataCores: 1 },
    requires: ['s_engine_1'],
    effect: { stat: 'speed', value: 0.2 },
  },
  {
    id: 's_bomb_1',
    name: 'Bomb Bay',
    branch: 'ship',
    description: 'Start each mission with +1 extra bomb.',
    cost: { scrap: 50, dataCores: 1 },
    requires: ['s_shield_1'],
    effect: { stat: 'bomb_count', value: 1 },
  },
  {
    id: 's_bomb_2',
    name: 'Extended Ordnance',
    branch: 'ship',
    description: 'Start each mission with +2 extra bombs.',
    cost: { scrap: 90, dataCores: 2 },
    requires: ['s_bomb_1'],
    effect: { stat: 'bomb_count', value: 2 },
  },

  // ─── INTEL / FACTION BRANCH ─────────────────────────────────
  {
    id: 'i_salvage',
    name: 'Salvage Rig',
    branch: 'intel',
    description: '+20% scrap from all combat.',
    cost: { scrap: 25, dataCores: 0 },
    requires: [],
    effect: { stat: 'scrap_mult', value: 0.2 },
  },
  {
    id: 'i_dominion_decoder',
    name: 'Dominion Decoder',
    branch: 'intel',
    description: 'Reveals hidden Dominion patrol routes on the sector map.',
    cost: { scrap: 40, dataCores: 2 },
    requires: ['i_salvage'],
    factionGate: 'dominion',
    factionRepRequired: 10,
    effect: { unlock: 'dominion_routes' },
  },
  {
    id: 'i_collective_network',
    name: 'Collective Network',
    branch: 'intel',
    description: 'Collective contacts give 50% more scrap rewards.',
    cost: { scrap: 40, dataCores: 2 },
    requires: ['i_salvage'],
    factionGate: 'collective',
    factionRepRequired: 10,
    effect: { stat: 'collective_scrap_mult', value: 0.5 },
  },
  {
    id: 'i_silence_scanner',
    name: 'Rift Scanner',
    branch: 'intel',
    description: 'Reveals Silence anomaly nodes. Required for Void Lance unlock.',
    cost: { scrap: 30, dataCores: 3 },
    requires: [],
    factionGate: 'silence',
    factionRepRequired: 10,
    effect: { unlock: 'silence_nodes' },
  },
]
