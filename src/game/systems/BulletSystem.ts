import Phaser from 'phaser'
import { Bullet } from '@/game/sprites/Bullet'

export type PatternType = 'radial' | 'aimed' | 'spiral' | 'wave' | 'straight'

export interface BulletPattern {
  type: PatternType
  count: number
  speed: number
  spread: number     // degrees, for aimed spread
  interval: number   // ms between bursts
  damage: number
  textureKey: string
  rotationOffset?: number  // degrees, for spiral offset increment per burst
}

export class BulletSystem {
  private scene: Phaser.Scene
  playerBullets: Phaser.Physics.Arcade.Group
  enemyBullets: Phaser.Physics.Arcade.Group
  private activeTimers: Phaser.Time.TimerEvent[] = []
  private spiralAngle = 0

  constructor(scene: Phaser.Scene) {
    this.scene = scene

    this.playerBullets = scene.physics.add.group({
      classType: Bullet,
      maxSize: 120,
      runChildUpdate: true,
    })

    this.enemyBullets = scene.physics.add.group({
      classType: Bullet,
      maxSize: 500,
      runChildUpdate: true,
    })
  }

  // ─── Player fires a burst ────────────────────────────────────

  firePlayerBurst(
    x: number,
    y: number,
    weaponConfig: {
      damage: number
      bulletSpeed: number
      bulletCount: number
      spread: number
      piercing: boolean
    },
  ): void {
    const count = weaponConfig.bulletCount
    const spreadRad = Phaser.Math.DegToRad(weaponConfig.spread)
    const baseAngle = -Math.PI / 2  // straight up

    for (let i = 0; i < count; i++) {
      const angleOffset = count > 1
        ? (i / (count - 1) - 0.5) * spreadRad
        : 0
      const angle = baseAngle + angleOffset
      const vx = Math.cos(angle) * weaponConfig.bulletSpeed
      const vy = Math.sin(angle) * weaponConfig.bulletSpeed

      const bullet = this.playerBullets.get(x, y) as Bullet | null
      if (bullet) {
        bullet.activate(x, y, vx, vy, weaponConfig.damage, 'bullet_player', {
          piercing: weaponConfig.piercing,
        })
      }
    }
  }

  // ─── Enemy fires a pattern ───────────────────────────────────

  startEnemyPattern(
    getOrigin: () => { x: number; y: number } | null,
    getTarget: () => { x: number; y: number } | null,
    pattern: BulletPattern,
  ): Phaser.Time.TimerEvent {
    let spiralOffset = 0

    const timer = this.scene.time.addEvent({
      delay: pattern.interval,
      loop: true,
      callback: () => {
        const origin = getOrigin()
        if (!origin) {
          timer.remove()
          return
        }
        switch (pattern.type) {
          case 'radial':
            this.fireRadial(origin.x, origin.y, pattern, spiralOffset)
            break
          case 'aimed': {
            const tgt = getTarget()
            if (tgt) this.fireAimed(origin.x, origin.y, tgt.x, tgt.y, pattern)
            break
          }
          case 'spiral':
            this.fireSingleSpiralBullet(origin.x, origin.y, pattern)
            spiralOffset += Phaser.Math.DegToRad(pattern.rotationOffset ?? 15)
            break
          case 'wave': {
            const tgt2 = getTarget()
            if (tgt2) this.fireWave(origin.x, origin.y, tgt2.x, tgt2.y, pattern)
            break
          }
          case 'straight':
            this.fireStraight(origin.x, origin.y, pattern)
            break
        }
      },
    })

    this.activeTimers.push(timer)
    return timer
  }

  private fireRadial(x: number, y: number, pattern: BulletPattern, rotOffset: number): void {
    const step = (Math.PI * 2) / pattern.count
    for (let i = 0; i < pattern.count; i++) {
      const angle = step * i + rotOffset
      const bullet = this.enemyBullets.get(x, y) as Bullet | null
      if (bullet) {
        bullet.activate(
          x, y,
          Math.cos(angle) * pattern.speed,
          Math.sin(angle) * pattern.speed,
          pattern.damage,
          pattern.textureKey,
        )
      }
    }
  }

  private fireAimed(ox: number, oy: number, tx: number, ty: number, pattern: BulletPattern): void {
    const baseAngle = Math.atan2(ty - oy, tx - ox)
    const spreadRad = Phaser.Math.DegToRad(pattern.spread)
    for (let i = 0; i < pattern.count; i++) {
      const offset = pattern.count > 1
        ? (i / (pattern.count - 1) - 0.5) * spreadRad
        : 0
      const angle = baseAngle + offset
      const bullet = this.enemyBullets.get(ox, oy) as Bullet | null
      if (bullet) {
        bullet.activate(
          ox, oy,
          Math.cos(angle) * pattern.speed,
          Math.sin(angle) * pattern.speed,
          pattern.damage,
          pattern.textureKey,
        )
      }
    }
  }

  private fireSingleSpiralBullet(x: number, y: number, pattern: BulletPattern): void {
    this.spiralAngle += Phaser.Math.DegToRad(pattern.rotationOffset ?? 12)
    const bullet = this.enemyBullets.get(x, y) as Bullet | null
    if (bullet) {
      bullet.activate(
        x, y,
        Math.cos(this.spiralAngle) * pattern.speed,
        Math.sin(this.spiralAngle) * pattern.speed,
        pattern.damage,
        pattern.textureKey,
      )
    }
  }

  private fireWave(ox: number, oy: number, tx: number, ty: number, pattern: BulletPattern): void {
    const baseAngle = Math.atan2(ty - oy, tx - ox)
    for (let i = 0; i < pattern.count; i++) {
      const offset = pattern.count > 1
        ? (i / (pattern.count - 1) - 0.5) * Phaser.Math.DegToRad(pattern.spread)
        : 0
      const angle = baseAngle + offset
      const bullet = this.enemyBullets.get(ox, oy) as Bullet | null
      if (bullet) {
        bullet.activate(
          ox, oy,
          Math.cos(angle) * pattern.speed,
          Math.sin(angle) * pattern.speed,
          pattern.damage,
          pattern.textureKey,
          {
            wave: {
              amplitude: 20 + Math.random() * 10,
              frequency: 3 + Math.random(),
              phase: (i / pattern.count) * Math.PI * 2,
              startX: ox + Math.cos(angle) * 10,
            },
          },
        )
      }
    }
  }

  private fireStraight(x: number, y: number, pattern: BulletPattern): void {
    for (let i = 0; i < pattern.count; i++) {
      const offsetX = (i - (pattern.count - 1) / 2) * 12
      const bullet = this.enemyBullets.get(x + offsetX, y) as Bullet | null
      if (bullet) {
        bullet.activate(x + offsetX, y, 0, pattern.speed, pattern.damage, pattern.textureKey)
      }
    }
  }

  // ─── Clear all enemy bullets (bomb) ──────────────────────────

  clearEnemyBullets(): void {
    this.enemyBullets.getChildren().forEach(b => {
      const bullet = b as Bullet
      if (bullet.active) bullet.deactivate()
    })
  }

  // ─── Stop all enemy patterns ──────────────────────────────────

  stopAllPatterns(): void {
    this.activeTimers.forEach(t => t.remove())
    this.activeTimers = []
  }

  destroy(): void {
    this.stopAllPatterns()
  }
}
