import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'

export class ResearchScene extends Phaser.Scene {
  constructor() {
    super({ key: 'Research' })
  }

  create(): void {
    // Research UI is a Vue overlay. Emit open event and wait.
    gameBridge.emit(GameEvents.RESEARCH_OPEN)
    gameBridge.on(GameEvents.RESEARCH_CLOSE, this.handleClose.bind(this))
  }

  private handleClose(): void {
    gameBridge.off(GameEvents.RESEARCH_CLOSE, this.handleClose.bind(this))
    this.scene.start('SectorMap')
  }
}
