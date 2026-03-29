<template>
  <div class="absolute inset-0 bg-void-black/95 overflow-auto flex flex-col items-center py-6 pointer-events-auto z-50">
    <div class="w-full max-w-4xl px-4">
      <div class="flex justify-between items-center mb-6">
        <h1 class="font-mono text-2xl text-neon-cyan tracking-widest">RESEARCH LAB</h1>
        <div class="font-mono text-sm text-hull-grey">
          <span class="text-neon-green">{{ store.state.scrap }}</span> SCRAP &nbsp;
          <span class="text-neon-purple">{{ store.state.dataCores }}</span> DATA CORES
        </div>
        <button class="font-mono text-hull-grey hover:text-neon-cyan text-lg" @click="$emit('close')">[ CLOSE ]</button>
      </div>

      <!-- Branch tabs -->
      <div class="flex gap-2 mb-6">
        <button
          v-for="branch in branches"
          :key="branch.id"
          class="font-mono text-sm px-4 py-1 border transition-colors"
          :class="activeBranch === branch.id
            ? 'border-neon-cyan text-neon-cyan bg-neon-cyan/10'
            : 'border-hull-grey text-hull-grey hover:border-neon-cyan/50'"
          @click="activeBranch = branch.id"
        >
          {{ branch.label }}
        </button>
      </div>

      <!-- Nodes grid -->
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-3">
        <div
          v-for="node in visibleNodes"
          :key="node.id"
          class="border p-3 font-mono transition-all"
          :class="nodeClass(node)"
        >
          <div class="flex justify-between items-start mb-1">
            <span class="text-sm font-bold" :class="nodeTextClass(node)">{{ node.name }}</span>
            <span
              v-if="isUnlocked(node.id)"
              class="text-neon-green text-xs"
            >✓ UNLOCKED</span>
          </div>

          <p class="text-hull-grey text-xs mb-2 leading-relaxed">{{ node.description }}</p>

          <div class="flex items-center justify-between">
            <div class="text-xs text-hull-grey/70">
              <span v-if="node.cost.scrap > 0" class="text-neon-green mr-2">{{ node.cost.scrap }} SCRAP</span>
              <span v-if="node.cost.dataCores > 0" class="text-neon-purple">{{ node.cost.dataCores }} CORES</span>
            </div>
            <button
              v-if="!isUnlocked(node.id)"
              class="text-xs px-2 py-0.5 border font-mono transition-colors"
              :class="canUnlock(node)
                ? 'border-neon-cyan text-neon-cyan hover:bg-neon-cyan/20 cursor-pointer'
                : 'border-hull-grey/30 text-hull-grey/30 cursor-not-allowed'"
              :disabled="!canUnlock(node)"
              @click="unlock(node)"
            >
              RESEARCH
            </button>
          </div>

          <div v-if="node.factionGate" class="mt-1 text-xs" :class="factionGateColor(node.factionGate)">
            ⚑ Requires {{ node.factionGate }} affinity ({{ node.factionRepRequired ?? 10 }}+)
          </div>
          <div v-if="node.requires.length > 0 && !prereqsMet(node)" class="mt-1 text-xs text-hull-grey/50">
            Requires: {{ node.requires.join(', ') }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useCampaignStore } from '@/stores/campaign'
import { RESEARCH_NODES } from '@/game/data/research'
import type { ResearchNode } from '@/game/data/research'
import { gameBridge, GameEvents } from '@/game/GameBridge'

defineEmits<{ close: [] }>()

const store = useCampaignStore()
const activeBranch = ref<'weapons' | 'ship' | 'intel'>('weapons')

const branches = [
  { id: 'weapons' as const, label: 'WEAPONS' },
  { id: 'ship' as const, label: 'SHIP SYSTEMS' },
  { id: 'intel' as const, label: 'INTEL / FACTION' },
]

const visibleNodes = computed(() => RESEARCH_NODES.filter(n => n.branch === activeBranch.value))

function isUnlocked(id: string): boolean {
  return store.state.researchUnlocked.includes(id)
}

function prereqsMet(node: ResearchNode): boolean {
  return node.requires.every(id => isUnlocked(id))
}

function factionGateMet(node: ResearchNode): boolean {
  if (!node.factionGate) return true
  const rep = store.state.factionRep[node.factionGate]
  return rep >= (node.factionRepRequired ?? 10)
}

function canAfford(node: ResearchNode): boolean {
  return store.state.scrap >= node.cost.scrap &&
    store.state.dataCores >= node.cost.dataCores
}

function canUnlock(node: ResearchNode): boolean {
  return !isUnlocked(node.id) && prereqsMet(node) && factionGateMet(node) && canAfford(node)
}

function unlock(node: ResearchNode): void {
  if (!canUnlock(node)) return
  const success = store.unlockResearch(node.id, node.cost.scrap, node.cost.dataCores)
  if (success) {
    gameBridge.emit(GameEvents.RESEARCH_UNLOCKED, { nodeId: node.id })
  }
}

function nodeClass(node: ResearchNode): string {
  if (isUnlocked(node.id)) return 'border-neon-green/40 bg-neon-green/5'
  if (!prereqsMet(node) || !factionGateMet(node)) return 'border-hull-grey/20 bg-void-dark/50 opacity-50'
  if (canAfford(node)) return 'border-neon-cyan/40 bg-void-purple/30 hover:border-neon-cyan/70'
  return 'border-hull-grey/30 bg-void-dark/30'
}

function nodeTextClass(node: ResearchNode): string {
  if (isUnlocked(node.id)) return 'text-neon-green'
  if (!prereqsMet(node) || !factionGateMet(node)) return 'text-hull-grey'
  return 'text-neon-cyan'
}

function factionGateColor(faction: string): string {
  const map: Record<string, string> = {
    dominion: 'text-dominion-gold',
    collective: 'text-collective-teal',
    silence: 'text-silence-violet',
  }
  return map[faction] ?? 'text-hull-grey'
}
</script>
