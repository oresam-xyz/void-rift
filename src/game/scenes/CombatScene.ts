import Phaser from 'phaser'
import { PlayerShip } from '@/game/sprites/PlayerShip'
import { EnemyShip } from '@/game/sprites/EnemyShip'
import { BossShip } from '@/game/sprites/BossShip'
import { Powerup } from '@/game/sprites/Powerup'
import type { PowerupType } from '@/game/sprites/Powerup'
import { BulletSystem } from '@/game/systems/BulletSystem'
import type { BulletPattern } from '@/game/systems/BulletSystem'
import { ParallaxSystem } from '@/game/systems/ParallaxSystem'
import { getWeaponConfig, computeShieldHp, computePlayerSpeed, computeBombCount } from '@/game/systems/WeaponSystem'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { MissionCompleteData } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'
import { MISSIONS } from '@/game/data/missions'
import type { WeaponId } from '@/game/data/weapons'
import type { EnemyDef } from '@/game/sprites/EnemyShip'
import type { BossPhaseConfig } from '@/game/sprites/BossShip'
import { Bullet } from '@/game/sprites/Bullet'

const ENEMY_WAVES: Record<number, EnemyDef[][]> = {
  3: [
    [
      { textureKey: 'enemy_scout', hp: 30, speed: 60, movementPattern: 'drift_down', scrapValue: 8, dropChance: 0.15 },
      { textureKey: 'enemy_scout', hp: 30, speed: 60, movementPattern: 'sine_wave', scrapValue: 8, dropChance: 0.15 },
      { textureKey: 'enemy_scout', hp: 30, speed: 60, movementPattern: 'drift_down', scrapValue: 8, dropChance: 0.15 },
    ],
    [
      { textureKey: 'enemy_gunship', hp: 60, speed: 40, movementPattern: 'strafe', scrapValue: 15, dropChance: 0.3, dropType: 'shield' },
      { textureKey: 'enemy_scout', hp: 30, speed: 80, movementPattern: 'sine_wave', scrapValue: 8, dropChance: 0.1 },
    ],
    [
      { textureKey: 'enemy_gunship', hp: 60, speed: 50, movementPattern: 'strafe', scrapValue: 15, dropChance: 0.2 },
      { textureKey: 'enemy_gunship', hp: 60, speed: 50, movementPattern: 'strafe', scrapValue: 15, dropChance: 0.2 },
      { textureKey: 'enemy_scout', hp: 25, speed: 90, movementPattern: 'drift_down', scrapValue: 5, dropChance: 0.1 },
    ],
  ],
  4: [
    [
      { textureKey: 'enemy_scout', hp: 35, speed: 65, movementPattern: 'drift_down', scrapValue: 8, dropChance: 0.1 },
      { textureKey: 'enemy_scout', hp: 35, speed: 65, movementPattern: 'sine_wave', scrapValue: 8, dropChance: 0.1 },
      { textureKey: 'enemy_scout', hp: 35, speed: 65, movementPattern: 'drift_down', scrapValue: 8, dropChance: 0.1 },
      { textureKey: 'enemy_scout', hp: 35, speed: 65, movementPattern: 'sine_wave', scrapValue: 8, dropChance: 0.1 },
    ],
    [
      { textureKey: 'enemy_gunship', hp: 70, speed: 45, movementPattern: 'strafe', scrapValue: 18, dropChance: 0.25, dropType: 'speed' },
      { textureKey: 'enemy_gunship', hp: 70, speed: 45, movementPattern: 'circle', scrapValue: 18, dropChance: 0.25 },
    ],
    [
      { textureKey: 'enemy_scout', hp: 30, speed: 100, movementPattern: 'sine_wave', scrapValue: 6, dropChance: 0.1 },
      { textureKey: 'enemy_scout', hp: 30, speed: 100, movementPattern: 'circle', scrapValue: 6, dropChance: 0.1 },
      { textureKey: 'enemy_gunship', hp: 80, speed: 50, movementPattern: 'strafe', scrapValue: 20, dropChance: 0.3, dropType: 'bomb' },
    ],
    [
      { textureKey: 'enemy_gunship', hp: 90, speed: 55, movementPattern: 'circle', scrapValue: 22, dropChance: 0.35, dropType: 'rapidfire' },
      { textureKey: 'enemy_gunship', hp: 90, speed: 55, movementPattern: 'strafe', scrapValue: 22, dropChance: 0.2 },
      { textureKey: 'enemy_scout', hp: 25, speed: 110, movementPattern: 'sine_wave', scrapValue: 5, dropChance: 0.05 },
    ],
  ],
}

const BOSS_DREADNOUGHT_PHASES: BossPhaseConfig[] = [
  { hpThreshold: 0.5, movementPattern: 'strafe' },
  { hpThreshold: 0.0, movementPattern: 'circle' },
]

const BOSS_SILENCE_PHASES: BossPhaseConfig[] = [
  { hpThreshold: 0.6, movementPattern: 'circle' },
  { hpThreshold: 0.3, movementPattern: 'sine_wave' },
  { hpThreshold: 0.0, movementPattern: 'stationary' },
]

const BOSS_PATTERNS: Record<string, BulletPattern[][]> = {
  act1_boss: [
    // Phase 0
    [
      { type: 'aimed', count: 3, speed: 180, spread: 20, interval: 1200, damage: 15, textureKey: 'bullet_boss' },
    ],
    // Phase 1
    [
      { type: 'radial', count: 8, speed: 200, spread: 0, interval: 1000, damage: 15, textureKey: 'bullet_boss' },
      { type: 'aimed', count: 5, speed: 220, spread: 30, interval: 800, damage: 12, textureKey: 'bullet_enemy' },
    ],
  ],
  act2_boss: [
    [
      { type: 'spiral', count: 1, speed: 180, spread: 0, interval: 80, damage: 18, textureKey: 'bullet_boss', rotationOffset: 18 },
    ],
    [
      { type: 'radial', count: 12, speed: 200, spread: 0, interval: 700, damage: 18, textureKey: 'bullet_boss' },
    ],
    [
      { type: 'wave', count: 5, speed: 160, spread: 40, interval: 600, damage: 15, textureKey: 'bullet_boss' },
      { type: 'radial', count: 16, speed: 220, spread: 0, interval: 900, damage: 20, textureKey: 'bullet_boss' },
    ],
  ],
}

export class CombatScene extends Phaser.Scene {
  private player!: PlayerShip
  private enemies: EnemyShip[] = []
  private powerups!: Phaser.Physics.Arcade.Group
  private bulletSystem!: BulletSystem
  private parallax!: ParallaxSystem

  private paused = false
  private score = 0
  private scrapEarned = 0
  private missionId = ''
  private currentWave = 0
  private totalWaves = 0
  private isBossMission = false
  private allWavesSpawned = false
  private bossPatternTimers: Phaser.Time.TimerEvent[] = []

  private escKey!: Phaser.Input.Keyboard.Key
  private fireKey!: Phaser.Input.Keyboard.Key
  private bombKey!: Phaser.Input.Keyboard.Key
  private lastFiredAt = 0
  private rapidFireActive = false

  private waveText!: Phaser.GameObjects.Text
  private scoreText!: Phaser.GameObjects.Text

  // Play area (half of canvas due to zoom=2)
  private playW = 0
  private playH = 0

  // Base defense
  private baseHp = 100
  private maxBaseHp = 100
  private baseGfx!: Phaser.GameObjects.Graphics
  private baseLabel!: Phaser.GameObjects.Text

  constructor() {
    super({ key: 'Combat' })
  }

  create(): void {
    const store = useCampaignStore()
    this.missionId = store.state.currentMissionId ?? 'act1_m1'
    const missionDef = MISSIONS.find(m => m.id === this.missionId)
    this.totalWaves = missionDef?.enemyWaves ?? 3
    this.isBossMission = missionDef?.isBoss ?? false
    this.currentWave = 0
    this.score = 0
    this.scrapEarned = 0
    this.allWavesSpawned = false

    const research = store.state.researchUnlocked
    const equippedId = store.state.equippedWeaponId as WeaponId

    const { width, height } = this.scale
    this.playW = Math.round(width / 2)
    this.playH = Math.round(height / 2)

    // Background
    this.cameras.main.setBackgroundColor('#08080f')
    this.cameras.main.setZoom(2)
    this.physics.world.setBounds(0, 0, this.playW, this.playH)
    this.physics.world.setBoundsCollision(true, true, false, false)
    this.parallax = new ParallaxSystem(this, this.playW, this.playH)

    // Base defense
    this.baseHp = 100
    this.maxBaseHp = 100
    this.baseGfx = this.add.graphics().setDepth(8)
    this.baseLabel = this.add.text(4, this.playH - 11, 'BASE', {
      fontFamily: 'monospace', fontSize: '8px', color: '#00ffff',
    }).setDepth(9)
    this.drawBase()

    // Player
    this.player = new PlayerShip(this, this.playW / 2, this.playH * 0.8, {
      shieldHp: computeShieldHp(research),
      speed: computePlayerSpeed(research),
      bombCount: computeBombCount(research),
    })
    // Store the equipped weapon ID on the scene for use in update
    ;(this as unknown as Record<string, unknown>)._equippedWeaponId = equippedId

    // Bullet system
    this.bulletSystem = new BulletSystem(this)

    // Powerup group
    this.powerups = this.physics.add.group({
      classType: Powerup,
      maxSize: 20,
      runChildUpdate: true,
    })

    // Collisions: enemy bullets → player
    this.physics.add.overlap(
      this.player,
      this.bulletSystem.enemyBullets,
      (_player, bullet) => {
        const b = bullet as Bullet
        if (!b.active) return
        this.player.takeDamage(b.damage)
        b.deactivate()
        this.cameras.main.shake(180, 0.008)
      },
    )

    // Collisions: player bullets → enemies (handled per-wave, re-added each wave)

    // Collisions: player → powerups
    this.physics.add.overlap(
      this.player,
      this.powerups,
      (_player, powerup) => {
        const p = powerup as Powerup
        if (!p.active) return
        this.player.collectPowerup(p.powerupType)
        gameBridge.emit(GameEvents.COMBAT_POWERUP_COLLECTED, p.powerupType)
        if (p.powerupType === 'rapidfire') {
          this.rapidFireActive = true
          this.time.delayedCall(5000, () => { this.rapidFireActive = false })
        }
        p.deactivate()
      },
    )

    // Input
    this.escKey = this.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.ESC)
    this.fireKey = this.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.SPACE)
    this.bombKey = this.input.keyboard!.addKey(Phaser.Input.Keyboard.KeyCodes.X)

    // HUD text (minimal — main HUD is Vue overlay)
    this.waveText = this.add.text(this.playW / 2, 14, '', {
      fontFamily: 'monospace',
      fontSize: '12px',
      color: '#718096',
    }).setOrigin(0.5).setDepth(20)

    this.scoreText = this.add.text(this.playW - 10, 10, 'SCORE: 0', {
      fontFamily: 'monospace',
      fontSize: '11px',
      color: '#4a5568',
    }).setOrigin(1, 0).setDepth(20)

    // Listen for game events
    gameBridge.on(GameEvents.COMBAT_PLAYER_DIED, this.handlePlayerDeath.bind(this))
    gameBridge.on(GameEvents.COMBAT_BOSS_PHASE, this.handleBossPhase.bind(this))

    // Emit initial shield state
    gameBridge.emit(GameEvents.COMBAT_SHIELD_UPDATE, {
      shieldRemaining: this.player.shield,
      maxShield: this.player.maxShield,
    })
    gameBridge.emit(GameEvents.COMBAT_BOMB_USED, { bombsRemaining: this.player.bombsRemaining })

    // Start first wave after short delay
    this.time.delayedCall(1200, () => this.spawnNextWave())
  }

  update(time: number, delta: number): void {
    if (this.paused) return

    this.parallax.update(delta)
    this.player.update(time, delta)
    this.enemies.forEach(e => e.update(time, delta))

    // Fire input
    this.handleFiring(time)

    // Bomb input
    if (Phaser.Input.Keyboard.JustDown(this.bombKey)) {
      if (this.player.useBomb()) {
        this.bulletSystem.clearEnemyBullets()
        this.cameras.main.flash(200, 255, 255, 255, false)
      }
    }

    // Pause toggle
    if (Phaser.Input.Keyboard.JustDown(this.escKey)) {
      this.togglePause()
    }

    // Check enemies reaching the base
    this.enemies.forEach(e => {
      if (e.active && e.y >= this.playH - 16) {
        this.onEnemyHitBase(e)
      }
    })

    // Check if wave is cleared
    if (!this.allWavesSpawned) {
      const aliveEnemies = this.enemies.filter(e => e.active)
      if (aliveEnemies.length === 0 && this.enemies.length > 0) {
        this.enemies = []
        this.time.delayedCall(800, () => this.spawnNextWave())
      }
    }
  }

  private handleFiring(time: number): void {
    const isFiring =
      this.fireKey.isDown ||
      this.input.activePointer.isDown

    if (!isFiring) return

    const store = useCampaignStore()
    const equippedId = ((this as unknown as Record<string, unknown>)._equippedWeaponId as WeaponId) ?? 'pulse_cannon'
    const weaponConfig = getWeaponConfig(equippedId, store.state.researchUnlocked, this.rapidFireActive)

    if (time - this.lastFiredAt >= weaponConfig.cooldown) {
      this.lastFiredAt = time
      this.bulletSystem.firePlayerBurst(this.player.x, this.player.y - 8, weaponConfig)

      // Player bullet → enemy overlap (add fresh each frame is fine since Phaser deduplicates)
      const enemyGroup = this.physics.add.group(this.enemies.filter(e => e.active))
      this.physics.add.overlap(
        this.bulletSystem.playerBullets,
        enemyGroup,
        (bulletObj, enemyObj) => {
          const bullet = bulletObj as Bullet
          const enemy = enemyObj as EnemyShip
          if (!bullet.active || !enemy.active) return

          const killed = enemy.takeDamage(bullet.damage)
          if (!bullet.piercing) bullet.deactivate()

          if (killed) {
            this.onEnemyKilled(enemy)
          }
        },
      )
    }
  }

  private onEnemyKilled(enemy: EnemyShip): void {
    this.score += enemy.scrapValue * 10
    this.scrapEarned += enemy.scrapValue
    this.scoreText.setText(`SCORE: ${this.score}`)
    gameBridge.emit(GameEvents.COMBAT_ENEMY_KILLED, { score: this.score })
    gameBridge.emit(GameEvents.COMBAT_SCORE_UPDATE, { score: this.score })

    // Explosion particles
    this.spawnExplosion(enemy.x, enemy.y)

    // Powerup drop
    if (enemy.shouldDrop()) {
      const dropType = enemy.dropType ?? (['speed', 'shield', 'bomb', 'rapidfire'] as PowerupType[])[Math.floor(Math.random() * 4)]
      const p = this.powerups.get(enemy.x, enemy.y) as Powerup | null
      if (p) p.activate(enemy.x, enemy.y, dropType)
    }

    enemy.deactivate()
  }

  private spawnExplosion(x: number, y: number): void {
    const particles = this.add.particles(x, y, 'particle', {
      speed: { min: 40, max: 120 },
      lifespan: 400,
      quantity: 8,
      scale: { start: 1, end: 0 },
      alpha: { start: 1, end: 0 },
      tint: [0xff8800, 0xff4400, 0xffff00],
      emitting: false,
    })
    particles.explode(8, x, y)
    this.time.delayedCall(500, () => particles.destroy())
  }

  private drawBase(): void {
    this.baseGfx.clear()
    const hp = this.baseHp / this.maxBaseHp
    const barColor = hp > 0.5 ? 0x00ff88 : hp > 0.25 ? 0xffaa00 : 0xff2200
    // Hull backing
    this.baseGfx.fillStyle(0x0a1428)
    this.baseGfx.fillRect(0, this.playH - 14, this.playW, 14)
    // HP fill
    this.baseGfx.fillStyle(barColor, 0.85)
    this.baseGfx.fillRect(2, this.playH - 12, Math.round((this.playW - 4) * hp), 10)
    // Border line
    this.baseGfx.lineStyle(1, 0x2255aa, 0.6)
    this.baseGfx.strokeRect(0, this.playH - 14, this.playW, 14)
    // Move label so it draws after graphics
    if (this.baseLabel) this.baseLabel.setY(this.playH - 11)
  }

  private onEnemyHitBase(enemy: EnemyShip): void {
    this.baseHp = Math.max(0, this.baseHp - 20)
    this.cameras.main.shake(250, 0.015)
    this.spawnExplosion(enemy.x, enemy.y)
    enemy.deactivate()
    this.drawBase()
    gameBridge.emit(GameEvents.COMBAT_BASE_HIT, {
      baseHp: this.baseHp,
      maxBaseHp: this.maxBaseHp,
    })
    if (this.baseHp <= 0) this.handleBaseDeath()
  }

  private handleBaseDeath(): void {
    if (this.allWavesSpawned) return
    this.allWavesSpawned = true
    this.bulletSystem.stopAllPatterns()
    this.time.delayedCall(1500, () => {
      gameBridge.emit(GameEvents.COMBAT_GAME_OVER)
      this.scene.start('GameOver', { missionId: this.missionId, score: this.score })
    })
  }

  private spawnNextWave(): void {
    if (!this.player.alive) return

    if (this.isBossMission && this.currentWave === 0) {
      this.spawnBoss()
      return
    }

    if (this.currentWave >= this.totalWaves) {
      this.onCombatVictory()
      return
    }

    const waveKey = this.totalWaves as 3 | 4
    const waveDefs = ENEMY_WAVES[waveKey]?.[this.currentWave] ?? ENEMY_WAVES[3][0]

    this.currentWave++
    this.waveText.setText(`WAVE ${this.currentWave} / ${this.totalWaves}`)

    const enemies: EnemyShip[] = []
    waveDefs.forEach((def, i) => {
      const x = (this.playW / (waveDefs.length + 1)) * (i + 1)
      const y = -30 - i * 20
      const enemy = new EnemyShip(this, x, y, def)
      enemies.push(enemy)

      // Each enemy fires aimed bullets every 2.5s
      this.bulletSystem.startEnemyPattern(
        () => enemy.active ? { x: enemy.x, y: enemy.y } : null,
        () => this.player.alive ? { x: this.player.x, y: this.player.y } : null,
        { type: 'aimed', count: 1, speed: 160, spread: 0, interval: 2500, damage: 12, textureKey: 'bullet_enemy' },
      )
    })

    this.enemies = enemies
  }

  private spawnBoss(): void {
    const isSilenceBoss = this.missionId === 'act2_boss'

    const bossDef: import('@/game/sprites/EnemyShip').EnemyDef = {
      textureKey: 'boss_dreadnought',
      hp: isSilenceBoss ? 600 : 400,
      speed: 50,
      movementPattern: 'strafe',
      scrapValue: 100,
      dropChance: 1,
      dropType: 'shield',
    }

    const phases = isSilenceBoss ? BOSS_SILENCE_PHASES : BOSS_DREADNOUGHT_PHASES
    const boss = new BossShip(this, this.playW / 2, 60, bossDef, phases)
    this.enemies = [boss]

    this.waveText.setText('⚠ BOSS ⚠')

    // Start boss bullet patterns for phase 0
    const patternSets = BOSS_PATTERNS[this.missionId] ?? BOSS_PATTERNS['act1_boss']
    this.startBossPatterns(boss, patternSets[0] ?? [])
  }

  private startBossPatterns(boss: BossShip, patterns: BulletPattern[]): void {
    this.bossPatternTimers.forEach(t => t.remove())
    this.bossPatternTimers = []

    patterns.forEach(pattern => {
      const timer = this.bulletSystem.startEnemyPattern(
        () => boss.active ? { x: boss.x, y: boss.y } : null,
        () => this.player.alive ? { x: this.player.x, y: this.player.y } : null,
        pattern,
      )
      this.bossPatternTimers.push(timer)
    })
  }

  private handleBossPhase(data: unknown): void {
    const { phase } = data as { phase: number }
    const boss = this.enemies[0] as BossShip | undefined
    if (!boss) return

    const patternSets = BOSS_PATTERNS[this.missionId] ?? BOSS_PATTERNS['act1_boss']
    const nextPatterns = patternSets[phase]
    if (nextPatterns) {
      this.startBossPatterns(boss, nextPatterns)
    }
  }

  private handlePlayerDeath(): void {
    this.bulletSystem.stopAllPatterns()
    this.time.delayedCall(1500, () => {
      gameBridge.emit(GameEvents.COMBAT_GAME_OVER)
      this.scene.start('GameOver', { missionId: this.missionId, score: this.score })
    })
  }

  private onCombatVictory(): void {
    this.allWavesSpawned = true
    this.bulletSystem.stopAllPatterns()

    const missionDef = MISSIONS.find(m => m.id === this.missionId)
    const totalScrap = this.scrapEarned + (missionDef?.scrapReward ?? 0)
    const dataCores = missionDef?.dataCoreReward ?? 0

    gameBridge.emit(GameEvents.COMBAT_VICTORY)

    const resultData: MissionCompleteData = {
      missionId: this.missionId,
      score: this.score,
      scrapEarned: totalScrap,
      dataCoresEarned: dataCores,
      storyBeat: missionDef?.storyBeat,
    }

    this.time.delayedCall(1200, () => {
      this.scene.start('Result', resultData)
    })
  }

  private togglePause(): void {
    this.paused = !this.paused
    if (this.paused) {
      this.physics.world.pause()
      this.time.paused = true
      gameBridge.emit(GameEvents.COMBAT_PAUSE)
    } else {
      this.physics.world.resume()
      this.time.paused = false
      gameBridge.emit(GameEvents.COMBAT_RESUME)
    }
  }

  shutdown(): void {
    gameBridge.off(GameEvents.COMBAT_PLAYER_DIED, this.handlePlayerDeath.bind(this))
    gameBridge.off(GameEvents.COMBAT_BOSS_PHASE, this.handleBossPhase.bind(this))
    this.bulletSystem.destroy()
  }
}
