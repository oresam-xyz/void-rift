import Phaser from 'phaser'

function hex(color: number): string {
  return '#' + color.toString(16).padStart(6, '0')
}

export function generateGameTextures(scene: Phaser.Scene): void {
  generatePlayerShip(scene)
  generateEnemyScout(scene)
  generateEnemyGunship(scene)
  generateBossDreadnought(scene)
  generateBulletPlayer(scene)
  generateBulletEnemy(scene)
  generateBulletBoss(scene)
  generatePowerupSheet(scene)
  generateStars(scene)
  generateExplosionSheet(scene)
  generateSectorNodes(scene)
  generateParticle(scene)
}

// ─── Helper ─────────────────────────────────────────────────────────────────

function drawPlayerShip(
  ctx: CanvasRenderingContext2D,
  ox: number,  // frame x offset on spritesheet
  tiltX: number,
  flashHit: boolean,
): void {
  const S = (color: string) => { ctx.fillStyle = flashHit && color !== '#ff8800' && color !== '#ffcc44' ? '#ffffff' : color }

  // Dark hull spine
  S('#1a2a4a')
  ctx.fillRect(ox + 13, 2, 6, 24)
  ctx.fillRect(ox + 12, 4, 8, 20)
  ctx.fillRect(ox + 11, 10, 10, 12)

  // Mid-blue surface
  S('#2255aa')
  ctx.fillRect(ox + 14, 3, 4, 22)
  ctx.fillRect(ox + 13, 6, 6, 16)

  // Nose (shifts with tilt)
  S('#4499ff')
  ctx.fillRect(ox + 15 + tiltX, 1, 2, 3)
  ctx.fillRect(ox + 14 + tiltX, 3, 4, 2)

  // Cockpit (shifts with tilt)
  S('#00ffff')
  ctx.fillRect(ox + 14 + tiltX, 7, 4, 5)
  if (!flashHit) {
    ctx.fillStyle = '#ffffff'
    ctx.fillRect(ox + 15 + tiltX, 7, 1, 2)
  }

  // Left delta wing (NOT shifted — body leans inside wings)
  S('#1a2a4a')
  const lwEdge = [[5,8],[4,8],[3,8],[2,8],[1,9],[2,8],[3,7],[4,6],[5,4],[6,3],[7,2]]
  for (let i = 0; i < 11; i++) {
    const y = 10 + i
    const x = lwEdge[i][0]
    const w = lwEdge[i][1]
    ctx.fillRect(ox + x, y, w, 1)
  }
  // Left wing inner surface
  S('#2255aa')
  const lwInner = [[7,4],[6,4],[5,4],[4,4],[4,4],[4,3]]
  for (let i = 0; i < 6; i++) {
    ctx.fillRect(ox + lwInner[i][0], 10 + i, lwInner[i][1], 1)
  }

  // Right delta wing (mirror)
  S('#1a2a4a')
  const rwEdge = [[19,8],[20,8],[21,8],[22,8],[22,9],[22,8],[22,7],[22,6],[22,4],[23,3],[24,2]]
  for (let i = 0; i < 11; i++) {
    const y = 10 + i
    const x = rwEdge[i][0]
    const w = rwEdge[i][1]
    ctx.fillRect(ox + x, y, w, 1)
  }
  S('#2255aa')
  const rwInner = [[21,4],[22,4],[23,4],[24,4],[24,4],[24,3]]
  for (let i = 0; i < 6; i++) {
    ctx.fillRect(ox + rwInner[i][0], 10 + i, rwInner[i][1], 1)
  }

  // Wing-tip accent lights
  S('#4499ff')
  ctx.fillRect(ox + 1, 14, 2, 2)
  ctx.fillRect(ox + 29, 14, 2, 2)

  // Dual nacelles
  S('#1a2a4a')
  ctx.fillRect(ox + 10, 22, 5, 8)
  ctx.fillRect(ox + 17, 22, 5, 8)
  S('#2255aa')
  ctx.fillRect(ox + 11, 22, 3, 7)
  ctx.fillRect(ox + 18, 22, 3, 7)

  // Engine glow
  ctx.fillStyle = '#ff8800'
  ctx.fillRect(ox + 11, 28, 3, 3)
  ctx.fillRect(ox + 18, 28, 3, 3)
  ctx.fillStyle = '#ffcc44'
  ctx.fillRect(ox + 12, 29, 1, 2)
  ctx.fillRect(ox + 19, 29, 1, 2)

  // Panel lines
  S('#0f1e38')
  ctx.fillRect(ox + 11, 14, 10, 1)
  ctx.fillRect(ox + 13, 8, 1, 12)
  ctx.fillRect(ox + 18, 8, 1, 12)
}

// ─── Player Ship ─────────────────────────────────────────────────────────────

function generatePlayerShip(scene: Phaser.Scene): void {
  if (scene.textures.exists('player_ship')) return
  const FRAME_W = 32
  const FRAMES = 4
  const canvas = document.createElement('canvas')
  canvas.width = FRAME_W * FRAMES
  canvas.height = 32
  const ctx = canvas.getContext('2d')!
  ctx.imageSmoothingEnabled = false

  drawPlayerShip(ctx, 0, 0, false)    // frame 0: idle
  drawPlayerShip(ctx, 32, -2, false)  // frame 1: bank left
  drawPlayerShip(ctx, 64, 2, false)   // frame 2: bank right
  drawPlayerShip(ctx, 96, 0, true)    // frame 3: hit flash

  const tex = scene.textures.addCanvas('player_ship', canvas)!
  for (let i = 0; i < FRAMES; i++) {
    tex.add(i, 0, i * FRAME_W, 0, FRAME_W, 32)
  }
}

// ─── Enemy Scout ─────────────────────────────────────────────────────────────

function generateEnemyScout(scene: Phaser.Scene): void {
  if (scene.textures.exists('enemy_scout')) return
  const canvas = document.createElement('canvas')
  canvas.width = 24
  canvas.height = 24
  const ctx = canvas.getContext('2d')!
  ctx.imageSmoothingEnabled = false

  // Dark base body (wide at top, nose points DOWN)
  ctx.fillStyle = '#1a0a0a'
  ctx.fillRect(5, 2, 14, 10)
  // Narrowing nose rows
  ;[[7,10],[8,8],[9,6],[10,4],[10,4],[11,2],[11,2],[11,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 12 + i, w, 1)
  })

  // Hull surface
  ctx.fillStyle = '#cc3300'
  ctx.fillRect(6, 3, 12, 8)
  ;[[8,8],[9,6],[10,4],[11,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 11 + i, w, 1)
  })

  // Forward-swept wings (left — sweeps toward top-left)
  ctx.fillStyle = '#1a0a0a'
  ;[[0,6],[1,5],[2,4],[3,3],[4,2],[4,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 2 + i, w, 1)
  })
  ctx.fillStyle = '#cc3300'
  ;[[1,3],[2,3],[3,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 2 + i, w, 1)
  })

  // Right wing (mirror)
  ctx.fillStyle = '#1a0a0a'
  ;[[18,6],[18,5],[18,4],[18,3],[18,2],[18,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 2 + i, w, 1)
  })
  ctx.fillStyle = '#cc3300'
  ;[[20,3],[19,3],[19,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 2 + i, w, 1)
  })

  // Triple engine ports (top = rear)
  ctx.fillStyle = '#ff8800'
  ctx.fillRect(6, 1, 3, 2)
  ctx.fillRect(10, 0, 4, 2)
  ctx.fillRect(15, 1, 3, 2)
  ctx.fillStyle = '#ffcc44'
  ctx.fillRect(7, 1, 1, 1)
  ctx.fillRect(11, 0, 2, 1)
  ctx.fillRect(16, 1, 1, 1)

  // Eye sensor
  ctx.fillStyle = '#ff8800'
  ctx.fillRect(10, 5, 4, 4)
  ctx.fillStyle = '#ff2200'
  ctx.fillRect(11, 6, 2, 2)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(11, 6, 1, 1)

  // Panel line
  ctx.fillStyle = '#0d0505'
  ctx.fillRect(7, 8, 10, 1)

  scene.textures.addCanvas('enemy_scout', canvas)
}

// ─── Enemy Gunship ────────────────────────────────────────────────────────────

function generateEnemyGunship(scene: Phaser.Scene): void {
  if (scene.textures.exists('enemy_gunship')) return
  const canvas = document.createElement('canvas')
  canvas.width = 32
  canvas.height = 32
  const ctx = canvas.getContext('2d')!
  ctx.imageSmoothingEnabled = false

  // Dark base
  ctx.fillStyle = '#111111'
  ctx.fillRect(9, 2, 14, 24)
  ctx.fillRect(5, 6, 22, 14)
  ctx.fillRect(7, 4, 18, 18)

  // Gunmetal surface
  ctx.fillStyle = '#334433'
  ctx.fillRect(10, 3, 12, 22)
  ctx.fillRect(7, 7, 18, 12)
  ctx.fillStyle = '#445544'
  ctx.fillRect(11, 5, 10, 6)
  ctx.fillRect(8, 10, 6, 6)
  ctx.fillRect(18, 10, 6, 6)

  // Armor panel lines
  ctx.fillStyle = '#111111'
  ctx.fillRect(7, 9, 18, 1)
  ctx.fillRect(7, 19, 18, 1)
  ctx.fillRect(13, 3, 1, 20)
  ctx.fillRect(18, 3, 1, 20)

  // Nose (DOWN)
  ctx.fillStyle = '#334433'
  ;[[12,8],[13,6],[13,6],[14,4],[14,4],[15,2]].forEach(([x, w], i) => {
    ctx.fillRect(x, 25 + i, w, 1)
  })

  // Left weapon pod
  ctx.fillStyle = '#111111'
  ctx.fillRect(2, 10, 6, 8)
  ctx.fillStyle = '#334433'
  ctx.fillRect(3, 11, 4, 6)
  ctx.fillStyle = '#111111'
  ctx.fillRect(1, 15, 2, 2)
  ctx.fillStyle = '#00aa44'
  ctx.fillRect(2, 15, 1, 2)

  // Right weapon pod (mirror)
  ctx.fillStyle = '#111111'
  ctx.fillRect(24, 10, 6, 8)
  ctx.fillStyle = '#334433'
  ctx.fillRect(25, 11, 4, 6)
  ctx.fillStyle = '#111111'
  ctx.fillRect(29, 15, 2, 2)
  ctx.fillStyle = '#00aa44'
  ctx.fillRect(29, 15, 1, 2)

  // Cooling vents
  ctx.fillStyle = '#111111'
  ctx.fillRect(8, 5, 4, 1)
  ctx.fillRect(8, 7, 4, 1)
  ctx.fillRect(20, 5, 4, 1)
  ctx.fillRect(20, 7, 4, 1)

  // Red danger stripe
  ctx.fillStyle = '#aa2200'
  ctx.fillRect(10, 12, 12, 2)
  ctx.fillStyle = '#cc3300'
  ctx.fillRect(11, 12, 10, 1)

  // Engine array (top = rear)
  ctx.fillStyle = '#111111'
  ctx.fillRect(9, 0, 14, 3)
  ctx.fillStyle = '#334433'
  ctx.fillRect(10, 0, 12, 2)
  ctx.fillStyle = '#aa2200'
  ctx.fillRect(10, 0, 3, 2)
  ctx.fillRect(14, 0, 4, 2)
  ctx.fillRect(19, 0, 3, 2)
  ctx.fillStyle = '#cc3300'
  ctx.fillRect(11, 0, 1, 1)
  ctx.fillRect(15, 0, 2, 1)
  ctx.fillRect(20, 0, 1, 1)

  // Green weapon status panel
  ctx.fillStyle = '#00aa44'
  ctx.fillRect(14, 13, 4, 4)
  ctx.fillStyle = '#00ff66'
  ctx.fillRect(15, 14, 2, 2)

  scene.textures.addCanvas('enemy_gunship', canvas)
}

// ─── Boss Dreadnought ─────────────────────────────────────────────────────────

function generateBossDreadnought(scene: Phaser.Scene): void {
  if (scene.textures.exists('boss_dreadnought')) return
  const W = 48
  const canvas = document.createElement('canvas')
  canvas.width = W * 2
  canvas.height = W
  const ctx = canvas.getContext('2d')!
  ctx.imageSmoothingEnabled = false

  // Color palettes per phase
  const palettes = [
    // Phase 1 — cold blue-grey
    {
      deep: '#0a0c14', hull1: '#1c2038', hull2: '#2a3050', hull3: '#3a4468',
      accent: '#4466aa', ring: '#2288cc', eng1: '#334488', eng2: '#4466aa',
      win: '#4466aa', barrel: '#2288cc',
    },
    // Phase 2 — battle stations red
    {
      deep: '#140a0a', hull1: '#381c1c', hull2: '#502030', hull3: '#683040',
      accent: '#aa2244', ring: '#cc2244', eng1: '#ff4400', eng2: '#ff8800',
      win: '#ff6644', barrel: '#ff2244',
    },
  ]

  palettes.forEach((p, phase) => {
    const ox = phase * W

    // Massive body (layered from darkest to lightest)
    ctx.fillStyle = p.deep
    ctx.fillRect(ox + 10, 4, 28, 36)
    ctx.fillRect(ox + 4, 14, 40, 16)
    ctx.fillRect(ox + 7, 8, 34, 28)

    ctx.fillStyle = p.hull1
    ctx.fillRect(ox + 11, 5, 26, 34)
    ctx.fillRect(ox + 6, 15, 36, 14)

    ctx.fillStyle = p.hull2
    ctx.fillRect(ox + 13, 7, 22, 30)
    ctx.fillRect(ox + 8, 17, 32, 10)

    ctx.fillStyle = p.hull3
    ctx.fillRect(ox + 16, 10, 16, 20)
    ctx.fillRect(ox + 10, 19, 28, 6)

    // Bridge tower
    ctx.fillStyle = p.hull1
    ctx.fillRect(ox + 18, 4, 12, 12)
    ctx.fillStyle = p.hull2
    ctx.fillRect(ox + 19, 5, 10, 10)
    ctx.fillStyle = p.hull3
    ctx.fillRect(ox + 20, 6, 8, 8)
    // Windows
    ctx.fillStyle = p.win
    ctx.fillRect(ox + 21, 8, 2, 3)
    ctx.fillRect(ox + 25, 8, 2, 3)
    ctx.fillStyle = '#ffffff'
    ctx.fillRect(ox + 21, 8, 1, 1)
    ctx.fillRect(ox + 25, 8, 1, 1)

    // Left weapon hardpoints
    ctx.fillStyle = p.deep
    ctx.fillRect(ox + 2, 13, 8, 6)
    ctx.fillRect(ox + 2, 22, 6, 4)
    ctx.fillStyle = p.hull2
    ctx.fillRect(ox + 3, 14, 6, 4)
    ctx.fillRect(ox + 3, 23, 4, 2)
    ctx.fillRect(ox + 1, 16, 3, 1)
    ctx.fillRect(ox + 1, 23, 2, 1)
    ctx.fillStyle = p.barrel
    ctx.fillRect(ox + 1, 16, 1, 1)
    ctx.fillRect(ox + 1, 23, 1, 1)

    // Right weapon hardpoints (mirror)
    ctx.fillStyle = p.deep
    ctx.fillRect(ox + 38, 13, 8, 6)
    ctx.fillRect(ox + 40, 22, 6, 4)
    ctx.fillStyle = p.hull2
    ctx.fillRect(ox + 39, 14, 6, 4)
    ctx.fillRect(ox + 41, 23, 4, 2)
    ctx.fillRect(ox + 44, 16, 3, 1)
    ctx.fillRect(ox + 45, 23, 2, 1)
    ctx.fillStyle = p.barrel
    ctx.fillRect(ox + 45, 16, 1, 1)
    ctx.fillRect(ox + 45, 23, 1, 1)

    // Shield generator ring fragments (left)
    ctx.fillStyle = p.ring
    ctx.fillRect(ox + 12, 10, 4, 1)
    ctx.fillRect(ox + 11, 11, 2, 1)
    ctx.fillRect(ox + 10, 12, 1, 9)
    ctx.fillRect(ox + 11, 21, 2, 1)
    ctx.fillRect(ox + 12, 22, 4, 1)
    // (right)
    ctx.fillRect(ox + 32, 10, 4, 1)
    ctx.fillRect(ox + 35, 11, 2, 1)
    ctx.fillRect(ox + 37, 12, 1, 9)
    ctx.fillRect(ox + 35, 21, 2, 1)
    ctx.fillRect(ox + 32, 22, 4, 1)

    // Panel lines
    ctx.fillStyle = p.deep
    ctx.fillRect(ox + 4, 14, 40, 1)
    ctx.fillRect(ox + 4, 30, 40, 1)
    ctx.fillRect(ox + 10, 22, 28, 1)
    ctx.fillRect(ox + 23, 4, 2, 36)
    ctx.fillRect(ox + 10, 12, 5, 1)
    ctx.fillRect(ox + 33, 12, 5, 1)

    // Engine array at top (rear)
    ctx.fillStyle = p.deep
    ctx.fillRect(ox + 10, 0, 28, 6)
    ctx.fillStyle = p.hull1
    ctx.fillRect(ox + 11, 0, 26, 5)
    ctx.fillStyle = p.eng1
    ctx.fillRect(ox + 11, 0, 5, 4)
    ctx.fillRect(ox + 18, 0, 5, 4)
    ctx.fillRect(ox + 25, 0, 5, 4)
    ctx.fillRect(ox + 32, 0, 5, 4)
    ctx.fillStyle = p.eng2
    ctx.fillRect(ox + 12, 0, 3, 3)
    ctx.fillRect(ox + 19, 0, 3, 3)
    ctx.fillRect(ox + 26, 0, 3, 3)
    ctx.fillRect(ox + 33, 0, 3, 3)

    // Nose (DOWN)
    ctx.fillStyle = p.hull2
    ;[[17,14],[18,12],[19,10],[20,8],[21,6],[22,4],[23,2]].forEach(([x, w], i) => {
      ctx.fillRect(ox + x, 38 + i, w, 1)
    })
  })

  const tex = scene.textures.addCanvas('boss_dreadnought', canvas)!
  tex.add(0, 0, 0, 0, W, W)
  tex.add(1, 0, W, 0, W, W)
}

// ─── Bullets ─────────────────────────────────────────────────────────────────

function generateBulletPlayer(scene: Phaser.Scene): void {
  if (scene.textures.exists('bullet_player')) return
  const canvas = document.createElement('canvas')
  canvas.width = 4; canvas.height = 10
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#00ffff'
  ctx.fillRect(1, 0, 2, 10)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(1, 0, 2, 3)
  scene.textures.addCanvas('bullet_player', canvas)
}

function generateBulletEnemy(scene: Phaser.Scene): void {
  if (scene.textures.exists('bullet_enemy')) return
  const canvas = document.createElement('canvas')
  canvas.width = 4; canvas.height = 10
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#ff4400'
  ctx.fillRect(1, 0, 2, 10)
  ctx.fillStyle = '#ffaa00'
  ctx.fillRect(1, 7, 2, 3)
  scene.textures.addCanvas('bullet_enemy', canvas)
}

function generateBulletBoss(scene: Phaser.Scene): void {
  if (scene.textures.exists('bullet_boss')) return
  const canvas = document.createElement('canvas')
  canvas.width = 8; canvas.height = 12
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#ff00ff'
  ctx.beginPath()
  ctx.moveTo(4, 0); ctx.lineTo(8, 6); ctx.lineTo(4, 12); ctx.lineTo(0, 6)
  ctx.closePath()
  ctx.fill()
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(3, 4, 2, 4)
  scene.textures.addCanvas('bullet_boss', canvas)
}

// ─── Powerups ─────────────────────────────────────────────────────────────────

function generatePowerupSheet(scene: Phaser.Scene): void {
  if (scene.textures.exists('powerup_sheet')) return
  const FRAME_W = 12
  const FRAMES = 4
  const canvas = document.createElement('canvas')
  canvas.width = FRAME_W * FRAMES; canvas.height = 12
  const ctx = canvas.getContext('2d')!
  const colors = [0xffdd00, 0x00ffff, 0x9b30ff, 0xff8800]
  const labels = ['S', 'H', 'B', 'R']
  colors.forEach((color, i) => {
    const ox = i * FRAME_W
    ctx.fillStyle = hex(color)
    ctx.beginPath()
    ctx.arc(ox + 6, 6, 5, 0, Math.PI * 2)
    ctx.fill()
    ctx.fillStyle = '#000000'
    ctx.font = 'bold 7px monospace'
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'
    ctx.fillText(labels[i], ox + 6, 6)
  })
  const tex = scene.textures.addCanvas('powerup_sheet', canvas)!
  for (let i = 0; i < FRAMES; i++) {
    tex.add(i, 0, i * FRAME_W, 0, FRAME_W, 12)
  }
}

// ─── Stars ────────────────────────────────────────────────────────────────────

function generateStars(scene: Phaser.Scene): void {
  if (!scene.textures.exists('star_small')) {
    const c = document.createElement('canvas'); c.width = 2; c.height = 2
    const ctx = c.getContext('2d')!
    ctx.fillStyle = 'rgba(255,255,255,0.6)'; ctx.fillRect(0, 0, 2, 2)
    scene.textures.addCanvas('star_small', c)
  }
  if (!scene.textures.exists('star_medium')) {
    const c = document.createElement('canvas'); c.width = 3; c.height = 3
    const ctx = c.getContext('2d')!
    ctx.fillStyle = 'rgba(200,220,255,0.8)'; ctx.fillRect(0, 0, 3, 3)
    scene.textures.addCanvas('star_medium', c)
  }
  if (!scene.textures.exists('star_large')) {
    const c = document.createElement('canvas'); c.width = 4; c.height = 4
    const ctx = c.getContext('2d')!
    ctx.fillStyle = 'rgba(255,255,255,1)'; ctx.fillRect(0, 0, 4, 4)
    ctx.fillStyle = 'rgba(200,240,255,0.5)'
    ctx.fillRect(1, 0, 2, 4); ctx.fillRect(0, 1, 4, 2)
    scene.textures.addCanvas('star_large', c)
  }
}

// ─── Explosions ───────────────────────────────────────────────────────────────

function generateExplosionSheet(scene: Phaser.Scene): void {
  if (scene.textures.exists('explosion_sheet')) return
  const FRAME_W = 16; const FRAMES = 6
  const canvas = document.createElement('canvas')
  canvas.width = FRAME_W * FRAMES; canvas.height = 16
  const ctx = canvas.getContext('2d')!
  const radii = [2, 4, 6, 7, 5, 3]
  const colors = [0xffffff, 0xffff00, 0xff8800, 0xff4400, 0xaa2200, 0x440000]
  const alphas = [1, 0.9, 0.8, 0.6, 0.4, 0.2]
  radii.forEach((r, i) => {
    ctx.globalAlpha = alphas[i]
    ctx.fillStyle = hex(colors[i])
    ctx.beginPath()
    ctx.arc(i * FRAME_W + 8, 8, r, 0, Math.PI * 2)
    ctx.fill()
  })
  ctx.globalAlpha = 1
  const tex = scene.textures.addCanvas('explosion_sheet', canvas)!
  for (let i = 0; i < FRAMES; i++) {
    tex.add(i, 0, i * FRAME_W, 0, FRAME_W, 16)
  }
}

// ─── Sector Nodes ─────────────────────────────────────────────────────────────

function generateSectorNodes(scene: Phaser.Scene): void {
  const defs: Array<{ key: string; fill: number; rim: number }> = [
    { key: 'sector_node_idle',     fill: 0x1a1a1a, rim: 0x4a5568 },
    { key: 'sector_node_active',   fill: 0x004466, rim: 0x00ffff },
    { key: 'sector_node_complete', fill: 0x003311, rim: 0x39ff14 },
    { key: 'sector_node_boss',     fill: 0x220000, rim: 0xff2d55 },
  ]
  defs.forEach(({ key, fill, rim }) => {
    if (scene.textures.exists(key)) return
    const canvas = document.createElement('canvas')
    canvas.width = 22; canvas.height = 22
    const ctx = canvas.getContext('2d')!
    const rHex = (rim >> 16) & 0xff
    const gHex = (rim >> 8) & 0xff
    const bHex = rim & 0xff
    // Outer glow
    const glow = ctx.createRadialGradient(11, 11, 4, 11, 11, 11)
    glow.addColorStop(0, `rgba(${rHex},${gHex},${bHex},0.25)`)
    glow.addColorStop(1, `rgba(${rHex},${gHex},${bHex},0)`)
    ctx.fillStyle = glow
    ctx.fillRect(0, 0, 22, 22)
    // Fill circle
    const fR = (fill >> 16) & 0xff
    const fG = (fill >> 8) & 0xff
    const fB = fill & 0xff
    ctx.fillStyle = `rgb(${fR},${fG},${fB})`
    ctx.beginPath(); ctx.arc(11, 11, 9, 0, Math.PI * 2); ctx.fill()
    // Rim
    ctx.strokeStyle = `rgb(${rHex},${gHex},${bHex})`
    ctx.lineWidth = 1.5
    ctx.beginPath(); ctx.arc(11, 11, 9, 0, Math.PI * 2); ctx.stroke()
    // Inner highlight
    ctx.fillStyle = `rgba(${rHex},${gHex},${bHex},0.4)`
    ctx.beginPath(); ctx.arc(9, 8, 3, 0, Math.PI * 2); ctx.fill()
    scene.textures.addCanvas(key, canvas)
  })
}

// ─── Particle ─────────────────────────────────────────────────────────────────

function generateParticle(scene: Phaser.Scene): void {
  if (scene.textures.exists('particle')) return
  const canvas = document.createElement('canvas')
  canvas.width = 4; canvas.height = 4
  const ctx = canvas.getContext('2d')!
  ctx.fillStyle = '#ffffff'; ctx.fillRect(0, 0, 4, 4)
  scene.textures.addCanvas('particle', canvas)
}
