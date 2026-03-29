import { defineStore } from 'pinia'
import { ref, watch } from 'vue'

export type MovementMode = 'wasd' | 'mouse'

export const useSettingsStore = defineStore('settings', () => {
  const movementMode = ref<MovementMode>('wasd')
  const masterVolume = ref(0.7)
  const sfxVolume = ref(0.8)
  const musicVolume = ref(0.5)

  // Hydrate from localStorage
  const raw = localStorage.getItem('void-rift-settings')
  if (raw) {
    try {
      const saved = JSON.parse(raw) as Partial<{
        movementMode: MovementMode
        masterVolume: number
        sfxVolume: number
        musicVolume: number
      }>
      if (saved.movementMode) movementMode.value = saved.movementMode
      if (saved.masterVolume !== undefined) masterVolume.value = saved.masterVolume
      if (saved.sfxVolume !== undefined) sfxVolume.value = saved.sfxVolume
      if (saved.musicVolume !== undefined) musicVolume.value = saved.musicVolume
    } catch {
      // ignore malformed save
    }
  }

  // Persist on change
  watch([movementMode, masterVolume, sfxVolume, musicVolume], () => {
    localStorage.setItem('void-rift-settings', JSON.stringify({
      movementMode: movementMode.value,
      masterVolume: masterVolume.value,
      sfxVolume: sfxVolume.value,
      musicVolume: musicVolume.value,
    }))
  })

  return { movementMode, masterVolume, sfxVolume, musicVolume }
})
