import Phaser from 'phaser'
import type { PowerupType } from './Powerup'

export type MovementPattern = 'drift_down' | 'sine_wave' | 'strafe' | 'circle' | 'stationary'

export interface EnemyDef {
  textureKey: string
  hp: number
  speed: number
  movementPattern: MovementPattern
  scrapValue: number
  dropChance: number
  dropType?: PowerupType
}

export class EnemyShip extends Phaser.Physics.Arcade.Sprite {
  hp: number
  maxHp: number
  scrapValue: number
  dropChance: number
  dropType?: PowerupType

  protected movementPattern: MovementPattern
  protected spawnX = 0
  protected _elapsed = 0

  constructor(scene: Phaser.Scene, x: number, y: number, def: EnemyDef) {
    super(scene, x, y, def.textureKey)
    this.hp = def.hp
    this.maxHp = def.hp
    this.scrapValue = def.scrapValue
    this.dropChance = def.dropChance
    this.dropType = def.dropType
    this.movementPattern = def.movementPattern
    this.spawnX = x

    scene.add.existing(this)
    scene.physics.add.existing(this)

    const body = this.body as Phaser.Physics.Arcade.Body
    body.setSize(12, 12)
    body.setCollideWorldBounds(true)
    this.setDepth(5)
  }

  update(_time: number, delta: number): void {
    if (!this.active) return
    this._elapsed += delta
    this.applyMovement(delta)
  }

  protected applyMovement(_delta: number): void {
    const speed = 60
    const t = this._elapsed / 1000

    switch (this.movementPattern) {
      case 'drift_down':
        this.setVelocity(0, speed)
        break
      case 'sine_wave':
        this.setVelocityX(Math.sin(t * 2) * speed * 1.5)
        this.setVelocityY(speed * 0.7)
        break
      case 'strafe': {
        const dir = Math.sin(t * 1.5) > 0 ? 1 : -1
        this.setVelocityX(dir * speed * 1.2)
        this.setVelocityY(speed * 0.5)
        break
      }
      case 'circle':
        this.setVelocityX(Math.cos(t * 1.2) * speed)
        this.setVelocityY(Math.sin(t * 0.6) * speed * 0.5 + speed * 0.3)
        break
      case 'stationary':
        this.setVelocity(0, 0)
        break
    }
  }

  takeDamage(amount: number): boolean {
    this.hp -= amount
    // Brief red flash
    this.setTint(0xff4444)
    this.scene.time.delayedCall(80, () => { if (this.active) this.clearTint() })
    return this.hp <= 0
  }

  shouldDrop(): boolean {
    return Math.random() < this.dropChance
  }

  deactivate(): void {
    this.setActive(false)
    this.setVisible(false)
    this.setVelocity(0, 0)
  }
}
