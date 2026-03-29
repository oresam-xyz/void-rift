import Phaser from 'phaser'

export interface WaveData {
  amplitude: number
  frequency: number
  phase: number
  startX: number
}

export class Bullet extends Phaser.Physics.Arcade.Image {
  damage = 0
  piercing = false
  homing = false
  homingTarget: Phaser.GameObjects.GameObject | null = null
  waveData: WaveData | null = null
  private _lifetime = 0
  private readonly MAX_LIFETIME = 4000 // ms

  constructor(scene: Phaser.Scene, x: number, y: number) {
    super(scene, x, y, 'bullet_player')
    this.setActive(false)
    this.setVisible(false)
  }

  activate(
    x: number,
    y: number,
    vx: number,
    vy: number,
    damage: number,
    textureKey: string,
    options?: { piercing?: boolean; homing?: boolean; wave?: WaveData },
  ): void {
    this.setActive(true)
    this.setVisible(true)
    this.setTexture(textureKey)
    this.setPosition(x, y)
    this.setVelocity(vx, vy)
    this.damage = damage
    this.piercing = options?.piercing ?? false
    this.homing = options?.homing ?? false
    this.homingTarget = null
    this.waveData = options?.wave ?? null
    this._lifetime = 0

    // Rotate bullet to match velocity direction
    const angle = Math.atan2(vy, vx)
    this.setRotation(angle + Math.PI / 2)
  }

  deactivate(): void {
    this.setActive(false)
    this.setVisible(false)
    this.setVelocity(0, 0)
    this.waveData = null
    this.homingTarget = null
  }

  preUpdate(_time: number, delta: number): void {
    if (!this.active) return

    this._lifetime += delta

    // Auto-deactivate bullets that live too long or leave world bounds
    const { width, height } = this.scene.scale
    const margin = 60
    const oob =
      this.x < -margin ||
      this.x > width + margin ||
      this.y < -margin ||
      this.y > height + margin

    if (oob || this._lifetime > this.MAX_LIFETIME) {
      this.deactivate()
      return
    }

    // Wave movement: oscillate perpendicular to velocity
    if (this.waveData) {
      const t = this._lifetime / 1000
      const offset = Math.sin(t * this.waveData.frequency + this.waveData.phase) * this.waveData.amplitude
      this.x = this.waveData.startX + offset
    }

    // Homing: gently steer toward target
    if (this.homing && this.homingTarget && (this.homingTarget as Phaser.GameObjects.GameObject).active) {
      const target = this.homingTarget as Phaser.Physics.Arcade.Image
      const dx = target.x - this.x
      const dy = target.y - this.y
      const dist = Math.sqrt(dx * dx + dy * dy)
      if (dist > 0) {
        const body = this.body as Phaser.Physics.Arcade.Body
        const currentSpeed = Math.sqrt(body.velocity.x ** 2 + body.velocity.y ** 2)
        const steerStrength = 0.05 // lerp factor
        const nx = (dx / dist) * currentSpeed
        const ny = (dy / dist) * currentSpeed
        body.velocity.x += (nx - body.velocity.x) * steerStrength
        body.velocity.y += (ny - body.velocity.y) * steerStrength
      }
    }
  }
}
