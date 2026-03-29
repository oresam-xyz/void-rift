import Phaser from 'phaser'

export class ParallaxSystem {
  private layers: Array<{ tile: Phaser.GameObjects.TileSprite; speed: number }> = []

  constructor(scene: Phaser.Scene, w?: number, h?: number) {
    const width  = w ?? scene.scale.width
    const height = h ?? scene.scale.height

    const layerDefs = [
      { key: 'star_small',  speed: 0.4 },
      { key: 'star_medium', speed: 1.0 },
      { key: 'star_large',  speed: 2.0 },
    ]

    layerDefs.forEach(({ key, speed }, i) => {
      const tile = scene.add.tileSprite(0, 0, width, height, key)
      tile.setOrigin(0, 0)
      tile.setDepth(-10 + i)
      tile.setAlpha(0.6 + i * 0.15)
      this.layers.push({ tile, speed })
    })
  }

  update(delta: number): void {
    const pixelsPerMs = 1 / 16 // base scroll speed at 60fps
    this.layers.forEach(({ tile, speed }) => {
      tile.tilePositionY -= speed * pixelsPerMs * delta
    })
  }

  resize(width: number, height: number): void {
    this.layers.forEach(({ tile }) => {
      tile.setSize(width, height)
    })
  }
}
