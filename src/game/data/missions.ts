export type MissionType = 'combat' | 'choice' | 'boss' | 'anomaly' | 'merchant'

export interface MissionNode {
  id: string
  act: number
  type: MissionType
  title: string
  description: string
  mapX: number  // 0..1 relative position
  mapY: number
  connections: string[]
  requires: string[]
  storyBeat?: string
  scrapReward: number
  dataCoreReward: number
  enemyWaves: number
  isBoss: boolean
}

export const MISSIONS: MissionNode[] = [
  // ─── ACT 1: The Breach Sector ───────────────────────────────
  {
    id: 'act1_m1',
    act: 1,
    type: 'combat',
    title: 'Dominion Patrol',
    description: 'Intercept a Dominion patrol pushing through the outer belt.',
    mapX: 0.5,
    mapY: 0.15,
    connections: ['act1_m2', 'act1_choice1'],
    requires: [],
    storyBeat: 'The Dominion moves fast. Someone tipped them off about this route.',
    scrapReward: 40,
    dataCoreReward: 0,
    enemyWaves: 3,
    isBoss: false,
  },
  {
    id: 'act1_choice1',
    act: 1,
    type: 'choice',
    title: 'Distress Signal',
    description: 'A Collective mining crew is pinned down. You can help — or not.',
    mapX: 0.25,
    mapY: 0.28,
    connections: ['act1_m3'],
    requires: ['act1_m1'],
    scrapReward: 0,
    dataCoreReward: 1,
    enemyWaves: 0,
    isBoss: false,
  },
  {
    id: 'act1_m2',
    act: 1,
    type: 'combat',
    title: 'Asteroid Ambush',
    description: 'Pirates using the belt for cover. Clear them out.',
    mapX: 0.72,
    mapY: 0.28,
    connections: ['act1_m3'],
    requires: ['act1_m1'],
    storyBeat: 'Scrap salvaged. Something strange in the debris — a Silence glyph.',
    scrapReward: 55,
    dataCoreReward: 0,
    enemyWaves: 4,
    isBoss: false,
  },
  {
    id: 'act1_m3',
    act: 1,
    type: 'combat',
    title: 'Vanguard Screen',
    description: 'Break through the Dominion forward line.',
    mapX: 0.5,
    mapY: 0.42,
    connections: ['act1_boss'],
    requires: ['act1_m2'],
    scrapReward: 50,
    dataCoreReward: 1,
    enemyWaves: 4,
    isBoss: false,
  },
  {
    id: 'act1_boss',
    act: 1,
    type: 'boss',
    title: 'Dreadnought',
    description: 'The IDS Omen — a Dominion command vessel. Two phases.',
    mapX: 0.5,
    mapY: 0.58,
    connections: ['act2_branch_a1', 'act2_branch_b1'],
    requires: ['act1_m3'],
    storyBeat: 'With the Dreadnought down, the breach is open. But two very different factions are watching.',
    scrapReward: 120,
    dataCoreReward: 3,
    enemyWaves: 1,
    isBoss: true,
  },

  // ─── ACT 2 BRANCH A: Dominion-aligned ───────────────────────
  {
    id: 'act2_branch_a1',
    act: 2,
    type: 'combat',
    title: 'Dominion Contract',
    description: 'Enforce a Dominion blockade in exchange for safe passage.',
    mapX: 0.22,
    mapY: 0.7,
    connections: ['act2_branch_a2'],
    requires: ['act1_boss'],
    storyBeat: 'The Dominion commander calls it justice. The Collective calls it betrayal.',
    scrapReward: 70,
    dataCoreReward: 2,
    enemyWaves: 4,
    isBoss: false,
  },
  {
    id: 'act2_branch_a2',
    act: 2,
    type: 'combat',
    title: 'Suppression Run',
    description: 'Crush the last Collective holdout in the sector.',
    mapX: 0.22,
    mapY: 0.83,
    connections: ['act2_boss'],
    requires: ['act2_branch_a1'],
    scrapReward: 80,
    dataCoreReward: 2,
    enemyWaves: 5,
    isBoss: false,
  },

  // ─── ACT 2 BRANCH B: Collective-aligned ─────────────────────
  {
    id: 'act2_branch_b1',
    act: 2,
    type: 'combat',
    title: 'Supply Run',
    description: 'Escort Collective freighters through Dominion space.',
    mapX: 0.78,
    mapY: 0.7,
    connections: ['act2_branch_b2'],
    requires: ['act1_boss'],
    storyBeat: 'They fight for scraps while the Dominion feasts. Something has to change.',
    scrapReward: 60,
    dataCoreReward: 2,
    enemyWaves: 4,
    isBoss: false,
  },
  {
    id: 'act2_branch_b2',
    act: 2,
    type: 'combat',
    title: 'Rift Gate Assault',
    description: 'Storm the Dominion command station.',
    mapX: 0.78,
    mapY: 0.83,
    connections: ['act2_boss'],
    requires: ['act2_branch_b1'],
    scrapReward: 80,
    dataCoreReward: 2,
    enemyWaves: 5,
    isBoss: false,
  },

  // ─── ACT 2 BOSS ─────────────────────────────────────────────
  {
    id: 'act2_boss',
    act: 2,
    type: 'boss',
    title: 'The Silence Shard',
    description: 'An ancient construct awakened by the fighting. It has no allegiance.',
    mapX: 0.5,
    mapY: 0.93,
    connections: [],
    requires: ['act2_branch_a2', 'act2_branch_b2'],
    storyBeat: 'The Silence was never dormant. It was waiting.',
    scrapReward: 200,
    dataCoreReward: 5,
    enemyWaves: 1,
    isBoss: true,
  },

  // ─── SECRET: Silence Anomaly ─────────────────────────────────
  {
    id: 'act1_anomaly',
    act: 1,
    type: 'anomaly',
    title: 'Signal Anomaly',
    description: 'A strange signal echoing from a dead zone. Not Dominion. Not Collective.',
    mapX: 0.88,
    mapY: 0.44,
    connections: [],
    requires: ['act1_m2'],
    storyBeat: 'The glyph pulses once, then goes dark. Something ancient is aware of you now.',
    scrapReward: 0,
    dataCoreReward: 2,
    enemyWaves: 0,
    isBoss: false,
  },
]
