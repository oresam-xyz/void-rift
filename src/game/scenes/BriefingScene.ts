import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'

export class BriefingScene extends Phaser.Scene {
  private boundStartCombat = this.startCombat.bind(this)

  constructor() {
    super({ key: 'Briefing' })
  }

  create(): void {
    gameBridge.on(GameEvents.BRIEFING_CLOSE, this.boundStartCombat)
  }

  private startCombat(): void {
    gameBridge.off(GameEvents.BRIEFING_CLOSE, this.boundStartCombat)
    this.scene.start('Combat')
  }
}
