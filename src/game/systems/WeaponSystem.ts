import { BASE_WEAPONS } from '@/game/data/weapons'
import { RESEARCH_NODES } from '@/game/data/research'
import type { WeaponId } from '@/game/data/weapons'
import type { ResearchEffect } from '@/game/data/research'

export interface ResolvedWeaponConfig {
  id: WeaponId
  name: string
  damage: number
  fireRate: number
  bulletSpeed: number
  bulletCount: number
  spread: number
  cooldown: number  // ms
  piercing: boolean
}

export function getWeaponConfig(weaponId: WeaponId, researchUnlocked: string[], rapidFireActive = false): ResolvedWeaponConfig {
  const base = BASE_WEAPONS[weaponId]

  let fireRateMult = 1.0
  let damageMult = 1.0
  let spreadAdd = 0
  let extraBullets = 0
  let piercing = false

  for (const nodeId of researchUnlocked) {
    const node = RESEARCH_NODES.find(n => n.id === nodeId)
    if (!node || !('stat' in node.effect)) continue
    const eff = node.effect as ResearchEffect

    switch (eff.stat) {
      case 'global_fire_rate': fireRateMult += eff.value; break
      case 'global_damage': damageMult += eff.value; break
      case 'scatter_spread': if (weaponId === 'scatter_shot') spreadAdd += eff.value; break
      case 'scatter_count': if (weaponId === 'scatter_shot') extraBullets += eff.value; break
    }
  }

  if (weaponId === 'void_lance') piercing = true
  if (rapidFireActive) fireRateMult *= 1.5

  const resolvedFireRate = base.fireRate * fireRateMult

  return {
    id: weaponId,
    name: base.name,
    damage: Math.round(base.damage * damageMult),
    fireRate: resolvedFireRate,
    bulletSpeed: base.bulletSpeed,
    bulletCount: base.bulletCount + extraBullets,
    spread: base.spread + spreadAdd,
    cooldown: Math.round(1000 / resolvedFireRate),
    piercing,
  }
}

export function computeShieldHp(researchUnlocked: string[]): number {
  const BASE_SHIELD = 100
  let bonus = 0
  for (const nodeId of researchUnlocked) {
    const node = RESEARCH_NODES.find(n => n.id === nodeId)
    if (node && 'stat' in node.effect && node.effect.stat === 'shield_hp') {
      bonus += (node.effect as ResearchEffect).value
    }
  }
  return BASE_SHIELD + bonus
}

export function computePlayerSpeed(researchUnlocked: string[]): number {
  const BASE_SPEED = 220
  let mult = 1.0
  for (const nodeId of researchUnlocked) {
    const node = RESEARCH_NODES.find(n => n.id === nodeId)
    if (node && 'stat' in node.effect && node.effect.stat === 'speed') {
      mult += (node.effect as ResearchEffect).value
    }
  }
  return BASE_SPEED * mult
}

export function computeBombCount(researchUnlocked: string[]): number {
  const BASE_BOMBS = 2
  let bonus = 0
  for (const nodeId of researchUnlocked) {
    const node = RESEARCH_NODES.find(n => n.id === nodeId)
    if (node && 'stat' in node.effect && node.effect.stat === 'bomb_count') {
      bonus += (node.effect as ResearchEffect).value
    }
  }
  return BASE_BOMBS + bonus
}
