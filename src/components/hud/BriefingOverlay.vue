<template>
  <div class="absolute inset-0 bg-void-black/90 flex items-center justify-center pointer-events-auto z-40">
    <div class="border border-neon-cyan/40 bg-void-purple/30 p-8 max-w-3xl w-full mx-4 font-mono flex flex-col gap-6">

      <!-- Cutscene row: portrait + dialogue -->
      <div class="flex gap-6">
        <!-- Portrait -->
        <div class="flex flex-col items-center gap-2 shrink-0">
          <canvas
            ref="portraitCanvas"
            width="160"
            height="200"
            class="border border-neon-cyan/30"
            style="image-rendering: pixelated; image-rendering: crisp-edges;"
          />
          <div class="text-center">
            <div class="text-xs text-neon-cyan tracking-widest">CPT. CANE</div>
            <div class="text-xs text-hull-grey/70 italic mt-1 max-w-[160px] leading-tight">{{ caneLine }}</div>
          </div>
        </div>

        <!-- Dialogue panel -->
        <div class="flex-1 min-w-0 flex flex-col justify-between">
          <div>
            <div class="text-neon-cyan text-xs tracking-widest mb-1">MISSION BRIEFING</div>
            <h2 class="text-xl text-white mb-3">{{ mission?.title ?? '—' }}</h2>
            <p
              class="text-hull-grey text-sm leading-relaxed min-h-[5rem] cursor-pointer select-none"
              @click="skipTypewriter"
            >{{ displayedText }}</p>
            <div v-if="!textComplete" class="text-hull-grey/50 text-xs animate-pulse mt-1">...</div>
          </div>

          <!-- Rewards preview (shown once text complete) -->
          <div v-if="textComplete" class="flex gap-6 text-xs text-hull-grey mt-4">
            <span>SCRAP: <span class="text-neon-green">~{{ mission?.scrapReward }}</span></span>
            <span v-if="(mission?.dataCoreReward ?? 0) > 0">DATA: <span class="text-neon-purple">{{ mission?.dataCoreReward }}</span></span>
            <span>{{ mission?.isBoss ? '⚠ BOSS ENCOUNTER' : `WAVES: ${mission?.enemyWaves}` }}</span>
          </div>
        </div>
      </div>

      <!-- Bottom: weapon select + buttons (shown after text completes) -->
      <div v-if="textComplete" class="border-t border-hull-grey/20 pt-4 flex flex-col gap-3">
        <div>
          <div class="text-xs text-hull-grey tracking-widest mb-2">SELECT WEAPON</div>
          <div class="flex flex-wrap gap-2">
            <button
              v-for="weapon in store.state.inventory"
              :key="weapon.id"
              class="border px-3 py-1.5 text-left text-xs transition-colors"
              :class="selected === weapon.id
                ? 'border-neon-cyan text-neon-cyan bg-neon-cyan/10'
                : 'border-hull-grey/40 text-hull-grey hover:border-neon-cyan/40'"
              @click="selected = weapon.id"
            >
              {{ weaponName(weapon.id) }}
            </button>
          </div>
        </div>

        <div class="flex gap-3">
          <button
            class="flex-1 border border-neon-cyan text-neon-cyan hover:bg-neon-cyan/10 px-4 py-2 text-sm transition-colors"
            @click="launch"
          >
            LAUNCH MISSION
          </button>
          <button
            class="border border-hull-grey/40 text-hull-grey hover:text-hull-light px-4 py-2 text-sm transition-colors"
            @click="$emit('close')"
          >
            BACK
          </button>
        </div>
      </div>

    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import { useCampaignStore } from '@/stores/campaign'
import { MISSIONS } from '@/game/data/missions'
import { BASE_WEAPONS } from '@/game/data/weapons'

const props = defineProps<{ missionId: string }>()
const emit = defineEmits<{ close: [] }>()

const store = useCampaignStore()
const selected = ref(store.state.equippedWeaponId)
const portraitCanvas = ref<HTMLCanvasElement | null>(null)

const mission = computed(() => MISSIONS.find(m => m.id === props.missionId))

const CANE_LINES: Record<string, string> = {
  combat:   '"Clean sweep. Leave nothing standing."',
  boss:     '"We\'ve been hunting this one for weeks."',
  choice:   '"Choose carefully. Both factions are watching."',
  anomaly:  '"My instruments are going dark out there."',
  default:  '"You know what needs to be done."',
}
const caneLine = computed(() =>
  CANE_LINES[mission.value?.type ?? 'default'] ?? CANE_LINES.default
)

const displayedText = ref('')
const textComplete = ref(false)
let typewriterInterval: ReturnType<typeof setInterval> | null = null

function startTypewriter(text: string): void {
  displayedText.value = ''
  textComplete.value = false
  let i = 0
  if (typewriterInterval) clearInterval(typewriterInterval)
  typewriterInterval = setInterval(() => {
    displayedText.value += text[i++]
    if (i >= text.length) {
      clearInterval(typewriterInterval!)
      textComplete.value = true
    }
  }, 22)
}

function skipTypewriter(): void {
  if (!textComplete.value) {
    if (typewriterInterval) clearInterval(typewriterInterval)
    displayedText.value = mission.value?.description ?? ''
    textComplete.value = true
  }
}

watch(() => props.missionId, () => {
  if (mission.value) startTypewriter(mission.value.description)
}, { immediate: true })

onUnmounted(() => { if (typewriterInterval) clearInterval(typewriterInterval) })

function weaponName(id: string): string {
  const w = BASE_WEAPONS[id as keyof typeof BASE_WEAPONS]
  return w ? `${w.name} DMG:${w.damage} RATE:${w.fireRate}/s` : id
}

function launch(): void {
  store.equipWeapon(selected.value)
  emit('close')
}

onMounted(() => {
  const ctx = portraitCanvas.value?.getContext('2d')
  if (ctx) drawCaptainCanePortrait(ctx)
})

function drawCaptainCanePortrait(ctx: CanvasRenderingContext2D): void {
  ctx.imageSmoothingEnabled = false

  // 1. Background
  ctx.fillStyle = '#06080f'
  ctx.fillRect(0, 0, 160, 200)

  // 2. Holographic glow from below
  const holoGlow = ctx.createRadialGradient(80, 220, 0, 80, 220, 180)
  holoGlow.addColorStop(0, 'rgba(0,100,200,0.4)')
  holoGlow.addColorStop(1, 'rgba(0,100,200,0)')
  ctx.fillStyle = holoGlow
  ctx.fillRect(0, 0, 160, 200)

  // 3. Cape behind body (canes_statement pattern)
  // Main cape body
  ctx.fillStyle = '#1A0808'
  for (let y = 120; y < 200; y++) {
    const spread = Math.min(90, 20 + (y - 120) * 1.3)
    ctx.fillRect(Math.round(80 - spread), y, Math.round(spread * 2), 1)
  }
  // Cape collar band (COLLAR = 0xCC1111)
  ctx.fillStyle = '#CC1111'
  ctx.fillRect(50, 120, 60, 4)
  // Red diagonal streaks (STREAK pattern from canes_statement)
  ctx.fillStyle = '#991111'
  for (let i = 0; i < 5; i++) {
    ctx.fillRect(58 + i * 10, 130 + i * 4, 6, 2)
    ctx.fillRect(95 - i * 8, 135 + i * 4, 4, 2)
  }
  // TRIM bright accents at cape edges
  ctx.fillStyle = '#FF2200'
  for (let y = 125; y < 175; y += 8) {
    ctx.fillRect(80 - Math.round(20 + (y - 120) * 1.3), y, 2, 2)
    ctx.fillRect(80 + Math.round(18 + (y - 120) * 1.3), y, 2, 2)
  }
  // Ragged hem
  ctx.fillStyle = '#FF2200'
  const hemY = 190
  const hemPoints = [0, 3, 1, 4, 0, 2, 3, 1, 4, 0, 2, 3]
  for (let i = 0; i < hemPoints.length; i++) {
    const hx = 16 + i * 11
    ctx.fillRect(hx, hemY - hemPoints[i], 8, hemPoints[i] + 2)
  }

  // 4. Dark suit jacket
  ctx.fillStyle = '#0d1010'
  for (let y = 130; y < 200; y++) {
    const sw = Math.min(52, 14 + (y - 130) * 0.6)
    ctx.fillRect(Math.round(80 - sw), y, Math.round(sw * 2), 1)
  }
  // Jacket collar/lapels
  ctx.fillStyle = '#1a1010'
  ctx.beginPath(); ctx.moveTo(80, 128); ctx.lineTo(58, 145); ctx.lineTo(62, 165); ctx.lineTo(79, 150); ctx.closePath(); ctx.fill()
  ctx.beginPath(); ctx.moveTo(80, 128); ctx.lineTo(102, 145); ctx.lineTo(98, 165); ctx.lineTo(81, 150); ctx.closePath(); ctx.fill()
  // Lapel red trim (canes_statement edge color = 0xCC2222)
  ctx.fillStyle = '#CC2222'
  ctx.fillRect(60, 145, 2, 16)
  ctx.fillRect(98, 145, 2, 16)

  // Rank pips (3 per side)
  ctx.fillStyle = '#CC2222'
  ctx.fillRect(22, 134, 3, 3); ctx.fillRect(28, 134, 3, 3); ctx.fillRect(34, 134, 3, 3)
  ctx.fillRect(110, 134, 3, 3); ctx.fillRect(116, 134, 3, 3); ctx.fillRect(122, 134, 3, 3)

  // 5. Neck
  ctx.fillStyle = '#c8856a'
  ctx.fillRect(72, 118, 16, 14)

  // 6. Head
  for (let y = 70; y <= 122; y++) {
    let lx: number, rx: number
    if (y < 78) { lx = 50; rx = 110 }
    else if (y < 88) { lx = 48; rx = 112 }
    else if (y < 104) { const t = (y - 88) / 16; lx = Math.round(48 + t * 8); rx = Math.round(112 - t * 8) }
    else { const t = (y - 104) / 18; lx = Math.round(56 + t * 12); rx = Math.round(104 - t * 12) }
    ctx.fillStyle = '#c8856a'
    ctx.fillRect(lx, y, rx - lx, 1)
  }

  // 7. Fedora hat — key distinguishing feature
  // Wide brim (dark, slightly wider than head)
  ctx.fillStyle = '#0d0d0d'
  for (let y = 62; y < 76; y++) {
    const t = (y - 62) / 14
    ctx.fillRect(Math.round(38 + t * 8), y, Math.round(84 - t * 16), 1)
  }
  // Brim shadow on face
  const brimShadow = ctx.createLinearGradient(0, 68, 0, 82)
  brimShadow.addColorStop(0, 'rgba(0,0,0,0.45)')
  brimShadow.addColorStop(1, 'rgba(0,0,0,0)')
  ctx.fillStyle = brimShadow
  ctx.fillRect(48, 68, 64, 14)
  // Hat crown (tall, tapered top)
  ctx.fillStyle = '#1a1a1a'
  for (let y = 28; y < 68; y++) {
    const t = (y - 28) / 40
    const hw = Math.round(18 + t * 14)
    ctx.fillRect(80 - hw, y, hw * 2, 1)
  }
  // Hat band (red stripe — canes_statement CC1111)
  ctx.fillStyle = '#CC1111'
  ctx.fillRect(46, 63, 68, 4)
  // Hat highlight/top face
  ctx.fillStyle = '#222222'
  ctx.fillRect(66, 28, 28, 3)
  // Brim front face (lighter edge)
  ctx.fillStyle = '#333333'
  ctx.fillRect(38, 73, 84, 2)

  // 8. Hair (visible below brim sides and back)
  ctx.fillStyle = '#120808'
  for (let y = 68; y < 88; y++) {
    ctx.fillRect(46, y, 6, 1)   // left side
    ctx.fillRect(108, y, 6, 1)  // right side
  }

  // 9. Eyes — stern, narrowed
  // Eye socket shadow
  ctx.fillStyle = '#1a1010'
  ctx.fillRect(56, 82, 18, 10)
  ctx.fillRect(86, 82, 18, 10)
  // Whites
  ctx.fillStyle = '#d8d0c8'
  ctx.fillRect(58, 84, 14, 6)
  ctx.fillRect(88, 84, 14, 6)
  // Iris (amber)
  ctx.fillStyle = '#cc7700'
  ctx.fillRect(63, 84, 6, 6)
  ctx.fillRect(93, 84, 6, 6)
  // Pupils
  ctx.fillStyle = '#1a0a00'
  ctx.fillRect(65, 85, 3, 4)
  ctx.fillRect(95, 85, 3, 4)
  // Highlights
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(66, 85, 1, 1)
  ctx.fillRect(96, 85, 1, 1)
  // Narrowed upper lids (stern look)
  ctx.fillStyle = '#100808'
  ctx.fillRect(58, 82, 14, 3)
  ctx.fillRect(88, 82, 14, 3)
  // Defined brows (straight, not arched — serious)
  ctx.fillStyle = '#180808'
  ctx.fillRect(56, 79, 20, 2)
  ctx.fillRect(84, 79, 20, 2)

  // 10. Cheekbone highlights
  ctx.fillStyle = '#d08060'
  for (let i = 0; i < 6; i++) {
    ctx.fillRect(50 + i, 94 + i, 4, 1)
    ctx.fillRect(102 - i, 94 + i, 4, 1)
  }

  // 11. Nose — straight military
  ctx.fillStyle = '#a86850'
  ctx.fillRect(77, 90, 6, 14)
  ctx.fillStyle = '#886040'
  ctx.fillRect(74, 101, 4, 3)
  ctx.fillRect(82, 101, 4, 3)
  ctx.fillStyle = '#c08060'
  ctx.fillRect(78, 96, 4, 3)

  // 12. Lips — firm, neutral (not red lipstick)
  ctx.fillStyle = '#a06858'
  ctx.fillRect(68, 108, 24, 4)
  // Upper lip
  ctx.fillStyle = '#8a5844'
  ctx.fillRect(68, 108, 24, 2)
  // Lower lip
  ctx.fillStyle = '#b87868'
  ctx.fillRect(68, 110, 24, 4)
  // Mouth line
  ctx.fillStyle = '#6a4434'
  ctx.fillRect(68, 109, 24, 1)
  // Jaw definition
  ctx.fillStyle = '#a06050'
  ctx.fillRect(54, 112, 8, 2)
  ctx.fillRect(98, 112, 8, 2)
  // Strong square chin
  ctx.fillStyle = '#c87858'
  ctx.fillRect(74, 118, 12, 4)

  // 13. Scanline CRT overlay
  ctx.fillStyle = 'rgba(0,0,0,0.15)'
  for (let y = 0; y < 200; y += 2) {
    ctx.fillRect(0, y, 160, 1)
  }

  // 14. Blue-red rim light from left (canes_statement red edge)
  const rimGrad = ctx.createLinearGradient(0, 0, 40, 0)
  rimGrad.addColorStop(0, 'rgba(180,30,30,0.25)')
  rimGrad.addColorStop(1, 'rgba(180,30,30,0)')
  ctx.fillStyle = rimGrad
  ctx.fillRect(0, 0, 40, 200)

  // Terminal data lines at bottom
  ctx.fillStyle = 'rgba(0,180,255,0.12)'
  ctx.fillRect(0, 182, 160, 2)
  ctx.fillRect(0, 188, 160, 2)
  ctx.fillRect(0, 194, 160, 2)
}
</script>
