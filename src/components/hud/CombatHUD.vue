<template>
  <div
    v-if="visible"
    class="absolute inset-0 pointer-events-none"
  >
    <!-- Top-left: Shield bar -->
    <div class="absolute top-3 left-3 flex flex-col gap-1">
      <div class="flex items-center gap-2">
        <span class="text-neon-cyan font-mono text-xs tracking-widest">SHIELD</span>
        <div class="relative w-32 h-2 bg-void-purple border border-neon-cyan/30">
          <div
            class="absolute inset-y-0 left-0 bg-neon-cyan transition-all duration-100"
            :style="{ width: shieldPct + '%' }"
          />
        </div>
        <span class="text-neon-cyan/60 font-mono text-xs">{{ shield }} / {{ maxShield }}</span>
      </div>

      <!-- Bombs -->
      <div class="flex items-center gap-1 mt-1">
        <span class="text-hull-grey font-mono text-xs">BOMBS</span>
        <span
          v-for="n in maxBombs"
          :key="n"
          class="font-mono text-sm"
          :class="n <= bombs ? 'text-neon-purple' : 'text-void-purple'"
        >⬡</span>
      </div>
    </div>

    <!-- Top-right: Score + weapon -->
    <div class="absolute top-3 right-3 text-right">
      <div class="font-mono text-xs text-hull-grey">{{ weaponName }}</div>
    </div>

    <!-- Base integrity bar (bottom of screen) -->
    <div class="absolute bottom-0 left-0 right-0 h-4 bg-void-dark/80 flex items-center px-1 gap-2 pointer-events-none">
      <span class="text-neon-cyan font-mono text-[8px] tracking-widest shrink-0">BASE</span>
      <div class="flex-1 h-2 bg-hull-grey/20 relative">
        <div
          class="h-full transition-all duration-300"
          :style="{ width: baseHpPct + '%', background: baseBarColor }"
        />
      </div>
      <span class="font-mono text-[8px] shrink-0" :style="{ color: baseBarColor }">{{ baseHp }}</span>
    </div>

    <!-- Pause overlay -->
    <div
      v-if="paused"
      class="absolute inset-0 bg-void-black/70 flex flex-col items-center justify-center pointer-events-auto"
    >
      <div class="font-mono text-2xl text-neon-cyan tracking-widest mb-8">PAUSED</div>
      <button
        class="font-mono text-lg text-neon-purple hover:text-neon-cyan mb-4 pointer-events-auto"
        @click="resume"
      >
        > RESUME
      </button>
      <button
        class="font-mono text-sm text-hull-grey hover:text-hull-light pointer-events-auto"
        @click="quitToMap"
      >
        > ABANDON MISSION
      </button>
    </div>

    <!-- Powerup flash message -->
    <Transition name="fade">
      <div
        v-if="powerupMsg"
        class="absolute top-1/3 left-1/2 -translate-x-1/2 font-mono text-sm text-neon-green tracking-widest"
      >
        {{ powerupMsg }}
      </div>
    </Transition>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { CombatHitData, CombatBombData, CombatBaseHitData } from '@/game/GameBridge'
import { useCampaignStore } from '@/stores/campaign'

const visible = ref(false)
const shield = ref(100)
const maxShield = ref(100)
const bombs = ref(2)
const maxBombs = ref(4)
const paused = ref(false)
const powerupMsg = ref('')
let powerupMsgTimer: ReturnType<typeof setTimeout> | null = null

const shieldPct = computed(() => Math.max(0, (shield.value / maxShield.value) * 100))

const baseHp    = ref(100)
const maxBaseHp = ref(100)
const baseHpPct = computed(() => Math.max(0, (baseHp.value / maxBaseHp.value) * 100))
const baseBarColor = computed(() => {
  const f = baseHp.value / maxBaseHp.value
  return f > 0.5 ? '#00ff88' : f > 0.25 ? '#ffaa00' : '#ff2200'
})

const store = useCampaignStore()
const weaponName = computed(() => {
  const id = store.state.equippedWeaponId
  const names: Record<string, string> = {
    pulse_cannon: 'PULSE CANNON',
    scatter_shot: 'SCATTER SHOT',
    beam_laser: 'BEAM LASER',
    homing_missiles: 'HOMING MISSILES',
    void_lance: 'VOID LANCE',
  }
  return names[id] ?? id.toUpperCase()
})

function onShieldUpdate(data: unknown) {
  const d = data as CombatHitData
  shield.value = d.shieldRemaining
  maxShield.value = d.maxShield
  visible.value = true
}

function onBombUpdate(data: unknown) {
  const d = data as CombatBombData
  bombs.value = d.bombsRemaining
}

function onPause() { paused.value = true }
function onResume() { paused.value = false }

function onPowerup(data: unknown) {
  const type = data as string
  const msgs: Record<string, string> = {
    speed: '⚡ SPEED BOOST',
    shield: '🛡 SHIELD RESTORED',
    bomb: '💣 +1 BOMB',
    rapidfire: '🔥 RAPID FIRE',
  }
  powerupMsg.value = msgs[type] ?? ''
  if (powerupMsgTimer) clearTimeout(powerupMsgTimer)
  powerupMsgTimer = setTimeout(() => { powerupMsg.value = '' }, 2000)
}

function onBaseHit(data: unknown) {
  const d = data as CombatBaseHitData
  baseHp.value = d.baseHp
  maxBaseHp.value = d.maxBaseHp
}

function onVictory() { visible.value = false }
function onGameOver() { visible.value = false }

function resume() {
  gameBridge.emit(GameEvents.COMBAT_RESUME)
  paused.value = false
}

function quitToMap() {
  paused.value = false
  // Signal Phaser to go to sector map — safest via ESC again
  gameBridge.emit(GameEvents.COMBAT_RESUME)
}

onMounted(() => {
  gameBridge.on(GameEvents.COMBAT_SHIELD_UPDATE, onShieldUpdate)
  gameBridge.on(GameEvents.COMBAT_PLAYER_HIT, onShieldUpdate)
  gameBridge.on(GameEvents.COMBAT_BOMB_USED, onBombUpdate)
  gameBridge.on(GameEvents.COMBAT_PAUSE, onPause)
  gameBridge.on(GameEvents.COMBAT_RESUME, onResume)
  gameBridge.on(GameEvents.COMBAT_POWERUP_COLLECTED, onPowerup)
  gameBridge.on(GameEvents.COMBAT_BASE_HIT, onBaseHit)
  gameBridge.on(GameEvents.COMBAT_VICTORY, onVictory)
  gameBridge.on(GameEvents.COMBAT_GAME_OVER, onGameOver)
})

onUnmounted(() => {
  gameBridge.off(GameEvents.COMBAT_SHIELD_UPDATE, onShieldUpdate)
  gameBridge.off(GameEvents.COMBAT_PLAYER_HIT, onShieldUpdate)
  gameBridge.off(GameEvents.COMBAT_BOMB_USED, onBombUpdate)
  gameBridge.off(GameEvents.COMBAT_PAUSE, onPause)
  gameBridge.off(GameEvents.COMBAT_RESUME, onResume)
  gameBridge.off(GameEvents.COMBAT_POWERUP_COLLECTED, onPowerup)
  gameBridge.off(GameEvents.COMBAT_BASE_HIT, onBaseHit)
  gameBridge.off(GameEvents.COMBAT_VICTORY, onVictory)
  gameBridge.off(GameEvents.COMBAT_GAME_OVER, onGameOver)
  if (powerupMsgTimer) clearTimeout(powerupMsgTimer)
})
</script>

<style scoped>
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease;
}
.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
