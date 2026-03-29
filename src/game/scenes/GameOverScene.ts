import Phaser from 'phaser'
import { useCampaignStore } from '@/stores/campaign'

interface GameOverData {
  missionId?: string
  score?: number
}

export class GameOverScene extends Phaser.Scene {
  constructor() {
    super({ key: 'GameOver' })
  }

  create(): void {
    const { width, height } = this.scale
    const data = this.scene.settings.data as GameOverData

    this.add
      .text(width / 2, height * 0.25, 'HULL BREACH', {
        fontFamily: 'monospace',
        fontSize: '36px',
        color: '#ff2d55',
        stroke: '#000000',
        strokeThickness: 4,
      })
      .setOrigin(0.5)

    this.add
      .text(width / 2, height * 0.4, 'YOUR SHIP HAS BEEN DESTROYED', {
        fontFamily: 'monospace',
        fontSize: '13px',
        color: '#718096',
      })
      .setOrigin(0.5)

    if (data?.score !== undefined) {
      this.add
        .text(width / 2, height * 0.5, `FINAL SCORE: ${data.score}`, {
          fontFamily: 'monospace',
          fontSize: '16px',
          color: '#4a5568',
        })
        .setOrigin(0.5)
    }

    // Retry button (only if we have a mission to retry)
    if (data?.missionId) {
      this.add
        .text(width / 2, height * 0.65, '> RETRY MISSION', {
          fontFamily: 'monospace',
          fontSize: '18px',
          color: '#9b30ff',
        })
        .setOrigin(0.5)
        .setInteractive({ useHandCursor: true })
        .on('pointerover', function (this: Phaser.GameObjects.Text) { this.setColor('#00ffff') })
        .on('pointerout', function (this: Phaser.GameObjects.Text) { this.setColor('#9b30ff') })
        .on('pointerdown', () => this.scene.start('Combat'))
    }

    this.add
      .text(width / 2, height * 0.78, '> ABANDON MISSION', {
        fontFamily: 'monospace',
        fontSize: '18px',
        color: '#4a5568',
      })
      .setOrigin(0.5)
      .setInteractive({ useHandCursor: true })
      .on('pointerover', function (this: Phaser.GameObjects.Text) { this.setColor('#718096') })
      .on('pointerout', function (this: Phaser.GameObjects.Text) { this.setColor('#4a5568') })
      .on('pointerdown', () => {
        // Abandon: deselect mission but keep campaign state
        const store = useCampaignStore()
        store.selectMission('')
        this.scene.start('SectorMap')
      })
  }
}
