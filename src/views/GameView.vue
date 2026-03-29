<template>
  <div class="relative w-full h-full bg-void-black">
    <GameCanvas />
    <CombatHUD />
    <ResearchOverlay v-if="showResearch" @close="showResearch = false" />
    <BriefingOverlay v-if="showBriefing" :mission-id="briefingMissionId" @close="onBriefingClose" />
    <DialogueOverlay v-if="showDialogue" :dialogue-id="dialogueId" @close="showDialogue = false" />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import GameCanvas from '@/components/GameCanvas.vue'
import CombatHUD from '@/components/hud/CombatHUD.vue'
import ResearchOverlay from '@/components/hud/ResearchTree.vue'
import BriefingOverlay from '@/components/hud/BriefingOverlay.vue'
import DialogueOverlay from '@/components/hud/DialogueOverlay.vue'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { BriefingOpenData, DialogueOpenData } from '@/game/GameBridge'

const showResearch = ref(false)
const showBriefing = ref(false)
const briefingMissionId = ref('')
const showDialogue = ref(false)
const dialogueId = ref('')

function onResearchOpen() { showResearch.value = true }
function onBriefingOpen(data: unknown) {
  const d = data as BriefingOpenData
  briefingMissionId.value = d.missionId
  showBriefing.value = true
}
function onDialogueOpen(data: unknown) {
  const d = data as DialogueOpenData
  dialogueId.value = d.dialogueId
  showDialogue.value = true
}

function onBriefingClose() {
  showBriefing.value = false
  gameBridge.emit(GameEvents.BRIEFING_CLOSE)
}

onMounted(() => {
  gameBridge.on(GameEvents.RESEARCH_OPEN, onResearchOpen)
  gameBridge.on(GameEvents.BRIEFING_OPEN, onBriefingOpen)
  gameBridge.on(GameEvents.DIALOGUE_OPEN, onDialogueOpen)
})

onUnmounted(() => {
  gameBridge.off(GameEvents.RESEARCH_OPEN, onResearchOpen)
  gameBridge.off(GameEvents.BRIEFING_OPEN, onBriefingOpen)
  gameBridge.off(GameEvents.DIALOGUE_OPEN, onDialogueOpen)
})
</script>
