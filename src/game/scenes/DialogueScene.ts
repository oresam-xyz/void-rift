import Phaser from 'phaser'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { DialogueOpenData, FactionChoiceData } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'

export class DialogueScene extends Phaser.Scene {
  constructor() {
    super({ key: 'Dialogue' })
  }

  init(data: DialogueOpenData): void {
    gameBridge.emit(GameEvents.DIALOGUE_OPEN, data)
  }

  create(): void {
    gameBridge.on(GameEvents.DIALOGUE_CLOSE, this.handleClose.bind(this))
    gameBridge.on(GameEvents.FACTION_CHOICE, this.handleFactionChoice.bind(this))
  }

  private handleFactionChoice(data: unknown): void {
    const choice = data as FactionChoiceData
    const store = useCampaignStore()
    const REP_AMOUNTS: Record<string, number> = { dominion: 15, collective: 15, silence: 10, neutral: 0 }
    if (choice.choice !== 'neutral') {
      store.applyFactionChoice(choice.choice as 'dominion' | 'collective' | 'silence', REP_AMOUNTS[choice.choice] ?? 0)
    }
  }

  private handleClose(): void {
    gameBridge.off(GameEvents.DIALOGUE_CLOSE, this.handleClose.bind(this))
    gameBridge.off(GameEvents.FACTION_CHOICE, this.handleFactionChoice.bind(this))
    this.scene.start('SectorMap')
  }
}
