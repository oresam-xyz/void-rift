import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'
import { MISSIONS } from '@/game/data/missions'

export class SectorMapScene extends Phaser.Scene {
  constructor() {
    super({ key: 'SectorMap' })
  }

  create(): void {
    const { width, height } = this.scale
    const store = useCampaignStore()

    // Nebula background
    this.buildNebulaBackground(width, height)

    this.add
      .text(width / 2, 24, 'SECTOR MAP', {
        fontFamily: 'monospace',
        fontSize: '20px',
        color: '#00ffff',
        stroke: '#000000',
        strokeThickness: 3,
      })
      .setOrigin(0.5)
      .setDepth(5)

    // Resources display
    this.add.text(12, 12, `SCRAP: ${store.state.scrap}  DATA CORES: ${store.state.dataCores}`, {
      fontFamily: 'monospace',
      fontSize: '11px',
      color: '#718096',
      stroke: '#000000',
      strokeThickness: 2,
    }).setDepth(5)

    // Draw connections first
    MISSIONS.forEach(mission => {
      const nodeX = mission.mapX * width
      const nodeY = mission.mapY * height
      mission.connections.forEach(connId => {
        const conn = MISSIONS.find(m => m.id === connId)
        if (conn) {
          this.drawDashedLine(nodeX, nodeY, conn.mapX * width, conn.mapY * height)
        }
      })
    })

    // Draw mission nodes
    const TYPE_PREFIX: Record<string, string> = {
      combat: '⬟',
      boss: '★',
      choice: '?',
      anomaly: '◈',
      merchant: '$',
    }

    MISSIONS.forEach(mission => {
      const completed = store.state.completedNodes.includes(mission.id)
      const accessible = this.isMissionAccessible(mission.id, store.state.completedNodes)

      const color = completed ? '#39ff14' : accessible ? '#00ffff' : '#4a5568'
      const nodeX = mission.mapX * width
      const nodeY = mission.mapY * height

      const texKey = mission.type === 'boss'
        ? 'sector_node_boss'
        : completed
          ? 'sector_node_complete'
          : accessible
            ? 'sector_node_active'
            : 'sector_node_idle'

      const nodeSprite = this.add.image(nodeX, nodeY, texKey).setDepth(2)

      // Pulse tween for accessible non-completed nodes
      if (accessible && !completed) {
        this.tweens.add({
          targets: nodeSprite,
          scaleX: 1.25,
          scaleY: 1.25,
          duration: 900,
          yoyo: true,
          repeat: -1,
          ease: 'Sine.easeInOut',
        })
      }

      // Type label above node
      const typeLabel = mission.type === 'boss' ? '[BOSS]' : mission.type === 'choice' ? '[?]' : ''
      if (typeLabel) {
        this.add
          .text(nodeX, nodeY - 18, typeLabel, {
            fontFamily: 'monospace',
            fontSize: '8px',
            color: mission.type === 'boss' ? '#ff2d55' : '#ffd700',
            stroke: '#000000',
            strokeThickness: 2,
          })
          .setOrigin(0.5)
          .setDepth(3)
      }

      // Label below node with prefix
      const prefix = TYPE_PREFIX[mission.type] ?? ''
      this.add
        .text(nodeX, nodeY + 14, `${prefix} ${mission.title}`, {
          fontFamily: 'monospace',
          fontSize: '9px',
          color,
          stroke: '#000000',
          strokeThickness: 2,
        })
        .setOrigin(0.5, 0)
        .setDepth(3)

      // Clickable zone for accessible missions
      if (accessible && !completed) {
        const zone = this.add
          .zone(nodeX, nodeY, 32, 32)
          .setInteractive({ useHandCursor: true })
          .setDepth(4)

        zone.on('pointerdown', () => {
          store.selectMission(mission.id)
          gameBridge.emit(GameEvents.BRIEFING_OPEN, { missionId: mission.id })
          this.scene.start('Briefing')
        })
      }
    })

    // Research button
    this.add
      .text(width - 12, height - 12, '[ RESEARCH ]', {
        fontFamily: 'monospace',
        fontSize: '13px',
        color: '#9b30ff',
        stroke: '#000000',
        strokeThickness: 2,
      })
      .setOrigin(1, 1)
      .setDepth(5)
      .setInteractive({ useHandCursor: true })
      .on('pointerdown', () => gameBridge.emit(GameEvents.RESEARCH_OPEN))
  }

  private buildNebulaBackground(width: number, height: number): void {
    if (!this.textures.exists('nebula_bg')) {
      const c = document.createElement('canvas')
      c.width = width
      c.height = height
      const ctx = c.getContext('2d')!
      ctx.fillStyle = '#08080f'
      ctx.fillRect(0, 0, width, height)

      // Cloud 1 — purple
      const g1 = ctx.createRadialGradient(width * 0.25, height * 0.35, 0, width * 0.25, height * 0.35, width * 0.45)
      g1.addColorStop(0, 'rgba(80,20,120,0.6)')
      g1.addColorStop(1, 'rgba(80,20,120,0)')
      ctx.fillStyle = g1
      ctx.fillRect(0, 0, width, height)

      // Cloud 2 — teal
      const g2 = ctx.createRadialGradient(width * 0.75, height * 0.6, 0, width * 0.75, height * 0.6, width * 0.4)
      g2.addColorStop(0, 'rgba(10,80,80,0.5)')
      g2.addColorStop(1, 'rgba(10,80,80,0)')
      ctx.fillStyle = g2
      ctx.fillRect(0, 0, width, height)

      // Cloud 3 — red
      const g3 = ctx.createRadialGradient(width * 0.5, height * 0.8, 0, width * 0.5, height * 0.8, width * 0.35)
      g3.addColorStop(0, 'rgba(100,15,15,0.4)')
      g3.addColorStop(1, 'rgba(100,15,15,0)')
      ctx.fillStyle = g3
      ctx.fillRect(0, 0, width, height)

      // Stars
      for (let i = 0; i < 120; i++) {
        const sx = Math.random() * width
        const sy = Math.random() * height
        const sr = Math.random() < 0.3 ? 1 : 0.5
        const alpha = 0.3 + Math.random() * 0.7
        ctx.fillStyle = `rgba(255,255,255,${alpha})`
        ctx.beginPath()
        ctx.arc(sx, sy, sr, 0, Math.PI * 2)
        ctx.fill()
      }

      this.textures.addCanvas('nebula_bg', c)
    }
    this.add.image(0, 0, 'nebula_bg').setOrigin(0, 0).setDepth(-5)
  }

  private drawDashedLine(x1: number, y1: number, x2: number, y2: number): void {
    const dx = x2 - x1
    const dy = y2 - y1
    const dist = Math.sqrt(dx * dx + dy * dy)
    const nx = dx / dist
    const ny = dy / dist

    // Pass 1: thick dim glow
    const gfxGlow = this.add.graphics().setDepth(0)
    gfxGlow.lineStyle(3, 0x2255aa, 0.25)
    gfxGlow.beginPath()
    gfxGlow.moveTo(x1, y1)
    gfxGlow.lineTo(x2, y2)
    gfxGlow.strokePath()

    // Pass 2: dashed bright line (segments every 8px, skip odd)
    const gfxDash = this.add.graphics().setDepth(1)
    gfxDash.lineStyle(1, 0x4499ff, 0.7)
    const segLen = 8
    const totalSegs = Math.floor(dist / segLen)
    for (let s = 0; s < totalSegs; s++) {
      if (s % 2 !== 0) continue
      const startT = s * segLen
      const endT = Math.min(startT + segLen * 0.6, dist)
      gfxDash.beginPath()
      gfxDash.moveTo(x1 + nx * startT, y1 + ny * startT)
      gfxDash.lineTo(x1 + nx * endT, y1 + ny * endT)
      gfxDash.strokePath()
    }
  }

  private isMissionAccessible(missionId: string, completed: string[]): boolean {
    const mission = MISSIONS.find(m => m.id === missionId)
    if (!mission) return false
    if (!mission.requires || mission.requires.length === 0) return true
    return mission.requires.every(req => completed.includes(req))
  }
}
