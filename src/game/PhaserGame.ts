import Phaser from 'phaser'
import { BootScene } from './scenes/BootScene'
import { MainMenuScene } from './scenes/MainMenuScene'
import { SectorMapScene } from './scenes/SectorMapScene'
import { BriefingScene } from './scenes/BriefingScene'
import { CombatScene } from './scenes/CombatScene'
import { ResultScene } from './scenes/ResultScene'
import { ResearchScene } from './scenes/ResearchScene'
import { DialogueScene } from './scenes/DialogueScene'
import { GameOverScene } from './scenes/GameOverScene'

function basePhaserConfig(
  container: HTMLElement,
  scenes: Array<new (...args: unknown[]) => Phaser.Scene>,
): Phaser.Types.Core.GameConfig {
  return {
    type: Phaser.AUTO,
    parent: container,
    width: container.clientWidth,
    height: container.clientHeight,
    backgroundColor: '#08080f',
    pixelArt: true,
    scale: {
      mode: Phaser.Scale.RESIZE,
      autoCenter: Phaser.Scale.CENTER_BOTH,
    },
    physics: {
      default: 'arcade',
      arcade: {
        gravity: { x: 0, y: 0 },
        debug: false,
      },
    },
    scene: scenes,
    input: {
      keyboard: true,
      mouse: true,
      touch: true,
    },
    render: {
      antialias: false,
      pixelArt: true,
      roundPixels: true,
    },
  }
}

export function createGame(container: HTMLElement): Phaser.Game {
  const scenes = [
    BootScene,
    MainMenuScene,
    SectorMapScene,
    BriefingScene,
    CombatScene,
    ResultScene,
    ResearchScene,
    DialogueScene,
    GameOverScene,
  ]
  return new Phaser.Game(basePhaserConfig(container, scenes))
}
