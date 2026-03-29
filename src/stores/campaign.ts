import { defineStore } from 'pinia'
import { ref, watch } from 'vue'

export interface FactionRep {
  dominion: number
  collective: number
  silence: number
}

export interface Weapon {
  id: string
  name: string
  type: 'pulse' | 'scatter' | 'beam' | 'homing' | 'lance'
}

export interface CampaignState {
  started: boolean
  currentAct: number
  currentMissionId: string | null
  completedNodes: string[]
  factionRep: FactionRep
  researchUnlocked: string[]
  inventory: Weapon[]
  equippedWeaponId: string
  scrap: number
  dataCores: number
}

const DEFAULT_STATE: CampaignState = {
  started: false,
  currentAct: 1,
  currentMissionId: null,
  completedNodes: [],
  factionRep: { dominion: 0, collective: 0, silence: 0 },
  researchUnlocked: [],
  inventory: [{ id: 'pulse_cannon', name: 'Pulse Cannon', type: 'pulse' }],
  equippedWeaponId: 'pulse_cannon',
  scrap: 0,
  dataCores: 0,
}

export const useCampaignStore = defineStore('campaign', () => {
  const state = ref<CampaignState>({ ...DEFAULT_STATE, factionRep: { ...DEFAULT_STATE.factionRep } })

  // Hydrate from localStorage
  const raw = localStorage.getItem('void-rift-campaign')
  if (raw) {
    try {
      const saved = JSON.parse(raw) as Partial<CampaignState>
      state.value = { ...DEFAULT_STATE, ...saved, factionRep: { ...DEFAULT_STATE.factionRep, ...(saved.factionRep ?? {}) } }
    } catch {
      // ignore malformed save
    }
  }

  // Persist on change
  watch(state, () => {
    localStorage.setItem('void-rift-campaign', JSON.stringify(state.value))
  }, { deep: true })

  function newGame() {
    state.value = { ...DEFAULT_STATE, factionRep: { ...DEFAULT_STATE.factionRep }, inventory: [...DEFAULT_STATE.inventory], completedNodes: [], researchUnlocked: [], started: true }
  }

  function selectMission(missionId: string) {
    state.value.currentMissionId = missionId
  }

  function completeMission(missionId: string, scrapEarned: number, dataCoresEarned: number) {
    if (!state.value.completedNodes.includes(missionId)) {
      state.value.completedNodes.push(missionId)
    }
    state.value.scrap += scrapEarned
    state.value.dataCores += dataCoresEarned
    state.value.currentMissionId = null
  }

  function applyFactionChoice(faction: keyof FactionRep, amount: number) {
    state.value.factionRep[faction] = Math.max(-100, Math.min(100, state.value.factionRep[faction] + amount))
  }

  function unlockResearch(nodeId: string, scrapCost: number, dataCoresCost: number): boolean {
    if (state.value.researchUnlocked.includes(nodeId)) return false
    if (state.value.scrap < scrapCost || state.value.dataCores < dataCoresCost) return false
    state.value.scrap -= scrapCost
    state.value.dataCores -= dataCoresCost
    state.value.researchUnlocked.push(nodeId)
    return true
  }

  function equipWeapon(weaponId: string) {
    const found = state.value.inventory.find(w => w.id === weaponId)
    if (found) state.value.equippedWeaponId = weaponId
  }

  function addToInventory(weapon: Weapon) {
    if (!state.value.inventory.find(w => w.id === weapon.id)) {
      state.value.inventory.push(weapon)
    }
  }

  return {
    state,
    newGame,
    selectMission,
    completeMission,
    applyFactionChoice,
    unlockResearch,
    equipWeapon,
    addToInventory,
  }
})
