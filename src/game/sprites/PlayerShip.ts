import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { CombatHitData } from '@/game/GameBridge'
import { useSettingsStore } from '@/stores/settings'

export interface PlayerShipConfig {
  shieldHp: number
  speed: number
  bombCount: number
}

export class PlayerShip extends Phaser.Physics.Arcade.Sprite {
  maxShield: number
  shield: number
  speed: number
  bombsRemaining: number
  alive = true

  private cursors!: Phaser.Types.Input.Keyboard.CursorKeys
  private wasd!: {
    W: Phaser.Input.Keyboard.Key
    A: Phaser.Input.Keyboard.Key
    S: Phaser.Input.Keyboard.Key
    D: Phaser.Input.Keyboard.Key
  }
  private invincible = false
  private invincibleTimer = 0
  private readonly INVINCIBLE_DURATION = 1500 // ms after getting hit

  constructor(scene: Phaser.Scene, x: number, y: number, config: PlayerShipConfig) {
    super(scene, x, y, 'player_ship', 0)
    this.maxShield = config.shieldHp
    this.shield = config.shieldHp
    this.speed = config.speed
    this.bombsRemaining = config.bombCount

    scene.add.existing(this)
    scene.physics.add.existing(this)

    const body = this.body as Phaser.Physics.Arcade.Body
    body.setCollideWorldBounds(true)
    body.setSize(20, 24)
    body.setOffset(6, 5)

    // Input
    this.cursors = scene.input.keyboard!.createCursorKeys()
    this.wasd = {
      W: scene.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.W),
      A: scene.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.A),
      S: scene.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.S),
      D: scene.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.D),
    }

    this.setDepth(10)
  }

  update(_time: number, delta: number): void {
    if (!this.alive) return

    // Invincibility countdown
    if (this.invincible) {
      this.invincibleTimer -= delta
      // Flicker effect
      this.setAlpha(Math.floor(this.invincibleTimer / 100) % 2 === 0 ? 0.4 : 1)
      if (this.invincibleTimer <= 0) {
        this.invincible = false
        this.setAlpha(1)
      }
    }

    const settings = useSettingsStore()

    if (settings.movementMode === 'wasd') {
      this.updateWASD()
    } else {
      this.updateMouseAim(delta)
    }
  }

  private updateWASD(): void {
    let vx = 0
    let vy = 0

    if (this.cursors.left.isDown || this.wasd.A.isDown) vx = -1
    else if (this.cursors.right.isDown || this.wasd.D.isDown) vx = 1

    if (this.cursors.up.isDown || this.wasd.W.isDown) vy = -1
    else if (this.cursors.down.isDown || this.wasd.S.isDown) vy = 1

    // Diagonal normalization
    if (vx !== 0 && vy !== 0) {
      const len = Math.sqrt(vx * vx + vy * vy)
      vx /= len
      vy /= len
    }

    this.setVelocity(vx * this.speed, vy * this.speed)

    // Tilt animation based on horizontal movement
    if (vx < 0) this.setFrame(1)
    else if (vx > 0) this.setFrame(2)
    else this.setFrame(0)
  }

  private updateMouseAim(_delta: number): void {
    const pointer = this.scene.input.activePointer
    const dx = pointer.x - this.x
    const dy = pointer.y - this.y
    const dist = Math.sqrt(dx * dx + dy * dy)

    if (dist > 8) {
      const nx = dx / dist
      const ny = dy / dist
      this.setVelocity(nx * this.speed, ny * this.speed)

      if (nx < -0.3) this.setFrame(1)
      else if (nx > 0.3) this.setFrame(2)
      else this.setFrame(0)
    } else {
      this.setVelocity(0, 0)
      this.setFrame(0)
    }
  }

  takeDamage(amount: number): void {
    if (this.invincible || !this.alive) return

    this.shield = Math.max(0, this.shield - amount)
    gameBridge.emit(GameEvents.COMBAT_PLAYER_HIT, {
      shieldRemaining: this.shield,
      maxShield: this.maxShield,
    } satisfies CombatHitData)

    if (this.shield <= 0) {
      this.die()
    } else {
      this.triggerInvincibility()
      // Hit flash frame
      this.setFrame(3)
      this.scene.time.delayedCall(120, () => { if (this.alive) this.setFrame(0) })
    }
  }

  private triggerInvincibility(): void {
    this.invincible = true
    this.invincibleTimer = this.INVINCIBLE_DURATION
  }

  private die(): void {
    this.alive = false
    this.setActive(false)
    this.setVisible(false)
    gameBridge.emit(GameEvents.COMBAT_PLAYER_DIED)
  }

  useBomb(): boolean {
    if (this.bombsRemaining <= 0) return false
    this.bombsRemaining--
    gameBridge.emit(GameEvents.COMBAT_BOMB_USED, { bombsRemaining: this.bombsRemaining })
    return true
  }

  collectPowerup(type: string): void {
    switch (type) {
      case 'speed':
        this.speed *= 1.3
        this.scene.time.delayedCall(5000, () => { this.speed /= 1.3 })
        break
      case 'shield':
        this.shield = Math.min(this.maxShield, this.shield + 30)
        gameBridge.emit(GameEvents.COMBAT_SHIELD_UPDATE, { shieldRemaining: this.shield, maxShield: this.maxShield } satisfies CombatHitData)
        break
      case 'bomb':
        this.bombsRemaining++
        gameBridge.emit(GameEvents.COMBAT_BOMB_USED, { bombsRemaining: this.bombsRemaining })
        break
      case 'rapidfire':
        // Handled in WeaponSystem via a temporary multiplier flag
        gameBridge.emit(GameEvents.COMBAT_POWERUP_COLLECTED, type)
        break
    }
  }
}
