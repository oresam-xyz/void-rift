import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { MissionCompleteData } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'

export class ResultScene extends Phaser.Scene {
  constructor() {
    super({ key: 'Result' })
  }

  init(data: MissionCompleteData): void {
    const store = useCampaignStore()
    store.completeMission(data.missionId, data.scrapEarned, data.dataCoresEarned)
    gameBridge.emit(GameEvents.MISSION_COMPLETE, data)
  }

  create(): void {
    const { width, height } = this.scale
    const data = this.scene.settings.data as MissionCompleteData

    this.add
      .text(width / 2, height * 0.2, 'MISSION COMPLETE', {
        fontFamily: 'monospace',
        fontSize: '28px',
        color: '#39ff14',
      })
      .setOrigin(0.5)

    this.add
      .text(width / 2, height * 0.38, `SCORE: ${data?.score ?? 0}`, {
        fontFamily: 'monospace',
        fontSize: '18px',
        color: '#00ffff',
      })
      .setOrigin(0.5)

    this.add
      .text(width / 2, height * 0.48, `+${data?.scrapEarned ?? 0} SCRAP   +${data?.dataCoresEarned ?? 0} DATA CORES`, {
        fontFamily: 'monospace',
        fontSize: '14px',
        color: '#9b30ff',
      })
      .setOrigin(0.5)

    if (data?.storyBeat) {
      this.add
        .text(width / 2, height * 0.6, `"${data.storyBeat}"`, {
          fontFamily: 'monospace',
          fontSize: '12px',
          color: '#718096',
          wordWrap: { width: width * 0.7 },
          align: 'center',
        })
        .setOrigin(0.5)
    }

    this.add
      .text(width / 2, height * 0.8, '> CONTINUE', {
        fontFamily: 'monospace',
        fontSize: '18px',
        color: '#9b30ff',
      })
      .setOrigin(0.5)
      .setInteractive({ useHandCursor: true })
      .on('pointerover', function (this: Phaser.GameObjects.Text) { this.setColor('#00ffff') })
      .on('pointerout', function (this: Phaser.GameObjects.Text) { this.setColor('#9b30ff') })
      .on('pointerdown', () => this.scene.start('SectorMap'))
  }
}
