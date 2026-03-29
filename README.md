# Void Rift

A bullet-hell space combat game built in Rust with [Bevy](https://bevyengine.org/).

![Mission Briefing](screenshot.png)

## Features

- **Campaign** with 14 missions across 2 acts and 3-way faction branching
- **3 factions** (Dominion, Collective, Silence) with reputation-gated paths
- **Wave-based combat** with hardcoded enemy compositions and boss bullet patterns
- **Boss encounters** with multi-phase transitions (radial, spiral, wave patterns)
- **Research lab** with 33 nodes across Weapons, Ship, and Intel branches
- **Ship equipment** system with 4 slots (Weapon, Shield, Engine, Special)
- **4 ship types** with unique procedural pixel art and passive buffs
- **Difficulty selector** (Easy, Normal, Hard, Nightmare)
- **Multi-slot save system** with 3 save slots
- **All assets procedurally generated** — no external image files

## Tech Stack

- **Bevy 0.16** — ECS game engine
- **bevy_egui** — immediate-mode UI for menus, HUD, and overlays
- **image** crate — procedural texture generation
- **serde** — save/load to JSON

## Building & Running

```bash
# Install system dependencies (Linux)
sudo apt install libudev-dev libasound2-dev

# Build and run
cargo run
```

## Controls

- **WASD / Arrow Keys** — move ship
- **Space / Left Click** — fire weapon
- **X** — use bomb (clears enemy bullets)
- **Escape** — pause

## Campaign Structure

```
ACT 1: The Breach Sector
  Dominion Patrol → Asteroid Ambush → Vanguard Screen → Dreadnought (Boss)
  Optional: Distress Signal (Choice), Signal Anomaly

ACT 2: The Divide (3-way branching, rep-gated)
  Dominion Path (rep >= 5): Contract → Suppression Run
  Collective Path (rep >= 5): Supply Run → Rift Gate Assault
  Silence Path (rep >= 10): Void Incursion → Rift Dive → The Watcher

  Final Boss: The Silence Shard (3 phases)
```

## License

Prototype — not licensed for redistribution.
