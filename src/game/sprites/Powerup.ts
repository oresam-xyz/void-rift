import Phaser from 'phaser'

export type PowerupType = 'speed' | 'shield' | 'bomb' | 'rapidfire'

const POWERUP_FRAMES: Record<PowerupType, number> = {
  speed: 0,
  shield: 1,
  bomb: 2,
  rapidfire: 3,
}

export class Powerup extends Phaser.Physics.Arcade.Image {
  powerupType: PowerupType = 'speed'
  private _lifetime = 0
  private readonly MAX_LIFETIME = 8000

  constructor(scene: Phaser.Scene, x: number, y: number) {
    super(scene, x, y, 'powerup_sheet', 0)
    this.setActive(false)
    this.setVisible(false)
  }

  activate(x: number, y: number, type: PowerupType): void {
    this.setActive(true)
    this.setVisible(true)
    this.setPosition(x, y)
    this.setFrame(POWERUP_FRAMES[type])
    this.powerupType = type
    this._lifetime = 0
    this.setVelocity(0, 40) // drift down slowly
  }

  deactivate(): void {
    this.setActive(false)
    this.setVisible(false)
    this.setVelocity(0, 0)
  }

  preUpdate(_time: number, delta: number): void {
    if (!this.active) return
    this._lifetime += delta
    // Gentle bob
    this.y += Math.sin(this._lifetime / 300) * 0.3

    if (this._lifetime > this.MAX_LIFETIME) {
      this.deactivate()
    }
  }
}
