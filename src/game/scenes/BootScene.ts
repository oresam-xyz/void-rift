import Phaser from 'phaser'
import { generateGameTextures } from '@/game/textures/GameTextures'

export class BootScene extends Phaser.Scene {
  constructor() {
    super({ key: 'Boot' })
  }

  preload(): void {
    // Show loading text while textures are generated
    const { width, height } = this.scale
    this.add
      .text(width / 2, height / 2, 'LOADING...', {
        fontFamily: 'monospace',
        fontSize: '16px',
        color: '#00ffff',
      })
      .setOrigin(0.5)
  }

  create(): void {
    generateGameTextures(this)
    this.scene.start('MainMenu')
  }
}
