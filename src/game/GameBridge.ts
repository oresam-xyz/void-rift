type EventCallback = (...args: unknown[]) => void

export const GameEvents = {
  // Scene transitions
  SCENE_CHANGE: 'scene:change',
  GAME_READY: 'game:ready',

  // Combat events
  COMBAT_PLAYER_HIT: 'combat:player_hit',
  COMBAT_PLAYER_DIED: 'combat:player_died',
  COMBAT_ENEMY_KILLED: 'combat:enemy_killed',
  COMBAT_WAVE_COMPLETE: 'combat:wave_complete',
  COMBAT_BOSS_PHASE: 'combat:boss_phase',
  COMBAT_GAME_OVER: 'combat:game_over',
  COMBAT_VICTORY: 'combat:victory',
  COMBAT_PAUSE: 'combat:pause',
  COMBAT_RESUME: 'combat:resume',
  COMBAT_BOMB_USED: 'combat:bomb_used',
  COMBAT_POWERUP_COLLECTED: 'combat:powerup_collected',
  COMBAT_SCORE_UPDATE: 'combat:score_update',
  COMBAT_SHIELD_UPDATE: 'combat:shield_update',
  COMBAT_BASE_HIT: 'combat:base_hit',

  // Campaign events
  MISSION_COMPLETE: 'mission:complete',
  MISSION_SELECTED: 'mission:selected',
  FACTION_CHOICE: 'faction:choice',

  // Research events
  RESEARCH_UNLOCKED: 'research:unlocked',
  RESEARCH_OPEN: 'research:open',
  RESEARCH_CLOSE: 'research:close',

  // Dialogue events
  DIALOGUE_OPEN: 'dialogue:open',
  DIALOGUE_CLOSE: 'dialogue:close',

  // Briefing events
  BRIEFING_OPEN: 'briefing:open',
  BRIEFING_CLOSE: 'briefing:close',
} as const

export type GameEvent = (typeof GameEvents)[keyof typeof GameEvents]

// Payload types
export interface SceneChangeData {
  target: 'mainmenu' | 'sectormap' | 'briefing' | 'combat' | 'result' | 'research' | 'dialogue' | 'gameover' | 'settings'
  missionId?: string
  dialogueId?: string
}

export interface CombatHitData {
  shieldRemaining: number
  maxShield: number
}

export interface CombatBossPhaseData {
  phase: number
  totalPhases: number
}

export interface CombatScoreData {
  score: number
}

export interface CombatBombData {
  bombsRemaining: number
}

export interface MissionCompleteData {
  missionId: string
  score: number
  scrapEarned: number
  dataCoresEarned: number
  storyBeat?: string
}

export interface FactionChoiceData {
  dialogueId: string
  choice: 'dominion' | 'collective' | 'silence' | 'neutral'
}

export interface DialogueOpenData {
  dialogueId: string
}

export interface BriefingOpenData {
  missionId: string
}

export interface CombatBaseHitData {
  baseHp: number
  maxBaseHp: number
}

class GameBridge {
  private listeners: Map<string, Set<EventCallback>> = new Map()

  on(event: string, callback: EventCallback): void {
    if (!this.listeners.has(event)) {
      this.listeners.set(event, new Set())
    }
    this.listeners.get(event)!.add(callback)
  }

  off(event: string, callback: EventCallback): void {
    this.listeners.get(event)?.delete(callback)
  }

  emit(event: string, ...args: unknown[]): void {
    this.listeners.get(event)?.forEach(cb => cb(...args))
  }

  removeAllListeners(): void {
    this.listeners.clear()
  }
}

export const gameBridge = new GameBridge()
