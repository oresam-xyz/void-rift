<template>
  <div class="absolute inset-0 bg-void-black/85 flex items-end justify-center pb-16 pointer-events-auto z-40">
    <div class="border border-hull-grey/40 bg-void-dark/95 p-6 max-w-2xl w-full mx-4 font-mono">
      <div v-if="dialogue">
        <!-- Speaker -->
        <div class="text-xs tracking-widest mb-2" :style="{ color: dialogue.speakerColor }">
          {{ dialogue.speaker }}
        </div>

        <!-- Dialogue text with typewriter -->
        <p class="text-hull-light text-sm leading-relaxed mb-6 min-h-[3rem]">{{ displayedText }}</p>

        <!-- Choices (shown after text is done) -->
        <div v-if="textComplete" class="flex flex-col gap-2">
          <button
            v-for="(choice, i) in dialogue.choices"
            :key="i"
            class="text-left border border-hull-grey/30 hover:border-neon-cyan/60 px-3 py-2 text-sm text-hull-grey hover:text-neon-cyan transition-colors"
            @click="choose(choice)"
          >
            {{ i + 1 }}. {{ choice.label }}
          </button>
        </div>
        <div v-else class="text-hull-grey/50 text-xs animate-pulse">...</div>
      </div>
      <div v-else class="text-hull-grey text-sm">Loading...</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onUnmounted } from 'vue'
import { DIALOGUES } from '@/game/data/dialogue'
import type { DialogueChoice } from '@/game/data/dialogue'
import { gameBridge, GameEvents } from '@/game/GameBridge'
import type { FactionChoiceData } from '@/game/GameBridge'

const props = defineProps<{ dialogueId: string }>()
const emit = defineEmits<{ close: [] }>()

const dialogue = computed(() => DIALOGUES[props.dialogueId])
const displayedText = ref('')
const textComplete = ref(false)
let typewriterInterval: ReturnType<typeof setInterval> | null = null

function startTypewriter(text: string): void {
  displayedText.value = ''
  textComplete.value = false
  let i = 0
  if (typewriterInterval) clearInterval(typewriterInterval)
  typewriterInterval = setInterval(() => {
    displayedText.value += text[i]
    i++
    if (i >= text.length) {
      clearInterval(typewriterInterval!)
      textComplete.value = true
    }
  }, 22)
}

function choose(choice: DialogueChoice): void {
  gameBridge.emit(GameEvents.FACTION_CHOICE, {
    dialogueId: props.dialogueId,
    choice: choice.faction,
  } satisfies FactionChoiceData)

  // Show response text briefly, then close
  displayedText.value = choice.nextText
  textComplete.value = false
  setTimeout(() => {
    gameBridge.emit(GameEvents.DIALOGUE_CLOSE)
    emit('close')
  }, 1800)
}

watch(() => props.dialogueId, () => {
  if (dialogue.value) startTypewriter(dialogue.value.text)
}, { immediate: true })

onUnmounted(() => {
  if (typewriterInterval) clearInterval(typewriterInterval)
})
</script>
