import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { SceneChangeData } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'

export class MainMenuScene extends Phaser.Scene {
  constructor() {
    super({ key: 'MainMenu' })
  }

  create(): void {
    const { width, height } = this.scale

    // Title
    this.add
      .text(width / 2, height * 0.25, 'VOID RIFT', {
        fontFamily: 'monospace',
        fontSize: '48px',
        color: '#00ffff',
        stroke: '#9b30ff',
        strokeThickness: 4,
      })
      .setOrigin(0.5)

    this.add
      .text(width / 2, height * 0.38, 'A BULLET HELL ODYSSEY', {
        fontFamily: 'monospace',
        fontSize: '12px',
        color: '#718096',
      })
      .setOrigin(0.5)

    // Menu items
    this.makeMenuButton(width / 2, height * 0.55, 'NEW GAME', () => {
      const store = useCampaignStore()
      store.newGame()
      gameBridge.emit(GameEvents.SCENE_CHANGE, { target: 'sectormap' } satisfies SceneChangeData)
      this.scene.start('SectorMap')
    })

    const campaignRaw = localStorage.getItem('void-rift-campaign')
    const hasSave = campaignRaw ? (JSON.parse(campaignRaw) as { started?: boolean }).started === true : false

    if (hasSave) {
      this.makeMenuButton(width / 2, height * 0.65, 'CONTINUE', () => {
        gameBridge.emit(GameEvents.SCENE_CHANGE, { target: 'sectormap' } satisfies SceneChangeData)
        this.scene.start('SectorMap')
      })
    }

    this.makeMenuButton(width / 2, height * 0.75, 'RESEARCH', () => {
      gameBridge.emit(GameEvents.RESEARCH_OPEN)
    })

    // Subtle version tag
    this.add
      .text(8, height - 12, 'v0.1.0-prototype', {
        fontFamily: 'monospace',
        fontSize: '10px',
        color: '#4a5568',
      })
      .setOrigin(0, 1)
  }

  private makeMenuButton(x: number, y: number, label: string, onClick: () => void): Phaser.GameObjects.Text {
    const btn = this.add
      .text(x, y, `> ${label}`, {
        fontFamily: 'monospace',
        fontSize: '20px',
        color: '#9b30ff',
      })
      .setOrigin(0.5)
      .setInteractive({ useHandCursor: true })

    btn.on('pointerover', () => btn.setColor('#00ffff'))
    btn.on('pointerout', () => btn.setColor('#9b30ff'))
    btn.on('pointerdown', onClick)
    return btn
  }
}
