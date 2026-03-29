export type WeaponId = 'pulse_cannon' | 'scatter_shot' | 'beam_laser' | 'homing_missiles' | 'void_lance'
export type WeaponType = 'pulse' | 'scatter' | 'beam' | 'homing' | 'lance'

export interface BaseWeapon {
  id: WeaponId
  name: string
  type: WeaponType
  description: string
  damage: number
  fireRate: number   // shots per second
  bulletSpeed: number
  bulletCount: number
  spread: number     // degrees, 0 = straight
  cooldown: number   // ms between shots (derived: 1000/fireRate)
}

export const BASE_WEAPONS: Record<WeaponId, BaseWeapon> = {
  pulse_cannon: {
    id: 'pulse_cannon',
    name: 'Pulse Cannon',
    type: 'pulse',
    description: 'Standard rapid-fire energy rounds.',
    damage: 10,
    fireRate: 4,
    bulletSpeed: 500,
    bulletCount: 1,
    spread: 0,
    cooldown: 250,
  },
  scatter_shot: {
    id: 'scatter_shot',
    name: 'Scatter Shot',
    type: 'scatter',
    description: 'Fires a spread of pellets. High coverage, lower per-shot damage.',
    damage: 6,
    fireRate: 2.5,
    bulletSpeed: 420,
    bulletCount: 3,
    spread: 20,
    cooldown: 400,
  },
  beam_laser: {
    id: 'beam_laser',
    name: 'Beam Laser',
    type: 'beam',
    description: 'Continuous laser beam. High DPS, drains power on sustained fire.',
    damage: 18,
    fireRate: 8,
    bulletSpeed: 700,
    bulletCount: 1,
    spread: 0,
    cooldown: 125,
  },
  homing_missiles: {
    id: 'homing_missiles',
    name: 'Homing Missiles',
    type: 'homing',
    description: 'Slow projectiles that lock onto the nearest enemy.',
    damage: 25,
    fireRate: 1.5,
    bulletSpeed: 200,
    bulletCount: 1,
    spread: 0,
    cooldown: 666,
  },
  void_lance: {
    id: 'void_lance',
    name: 'Void Lance',
    type: 'lance',
    description: 'A charged shot that pierces through all enemies in a line.',
    damage: 35,
    fireRate: 1,
    bulletSpeed: 600,
    bulletCount: 1,
    spread: 0,
    cooldown: 1000,
  },
}
