import Phaser from 'phaser'
import { EnemyShip } from './EnemyShip'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { CombatBossPhaseData } from '@/game/GameBridge'
import type { EnemyDef } from './EnemyShip'

export interface BossPhaseConfig {
  hpThreshold: number  // 0..1 — transition when HP drops below this fraction
  movementPattern: import('./EnemyShip').MovementPattern
}

export class BossShip extends EnemyShip {
  currentPhase = 0
  readonly phases: BossPhaseConfig[]
  private phaseInvincible = false

  constructor(
    scene: Phaser.Scene,
    x: number,
    y: number,
    def: EnemyDef,
    phases: BossPhaseConfig[],
  ) {
    super(scene, x, y, def)
    this.phases = phases
    const body = this.body as Phaser.Physics.Arcade.Body
    body.setSize(36, 36)
  }

  override takeDamage(amount: number): boolean {
    if (this.phaseInvincible) return false

    this.hp -= amount
    this.setTint(0xff4444)
    this.scene.time.delayedCall(80, () => { if (this.active) this.clearTint() })

    // Check phase transition
    const hpFraction = this.hp / this.maxHp
    const nextPhase = this.phases.findIndex(p => hpFraction <= p.hpThreshold)
    if (nextPhase !== -1 && nextPhase !== this.currentPhase) {
      this.triggerPhaseTransition(nextPhase)
    }

    return this.hp <= 0
  }

  private triggerPhaseTransition(newPhase: number): void {
    this.currentPhase = newPhase
    this.movementPattern = this.phases[newPhase].movementPattern

    // Brief invincibility
    this.phaseInvincible = true
    this.scene.time.delayedCall(1500, () => { this.phaseInvincible = false })

    // Flash tween
    this.scene.tweens.add({
      targets: this,
      alpha: 0.15,
      duration: 100,
      yoyo: true,
      repeat: 7,
      onComplete: () => {
        this.setAlpha(1)
        if (newPhase >= 1) this.setFrame(1)
      },
    })

    gameBridge.emit(GameEvents.COMBAT_BOSS_PHASE, {
      phase: newPhase,
      totalPhases: this.phases.length,
    } satisfies CombatBossPhaseData)
  }
}
