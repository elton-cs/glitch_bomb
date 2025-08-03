# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Glitch Bomb is a hybrid 2D game combining:
- **Frontend**: Bevy game engine (Rust) for graphics, input, and gameplay
- **Backend**: Cairo smart contracts on StarkNet via Dojo framework

## Architecture Overview

### Bevy Plugin Architecture

The game follows a plugin-based architecture where `GamePlugin` (in `src/lib.rs`) orchestrates all subsystems:

1. **Screen Flow**: `Splash` → `Title` → `Loading` → `Gameplay`
   - Managed by `screens/` module with state transitions
   - Each screen is a Bevy state with enter/exit systems

2. **Core Game Systems**:
   - **Player System**: Input handling, movement intent → `demo/player.rs`
   - **Movement System**: Physics and screen wrapping → `demo/movement.rs`
   - **Animation System**: Sprite animation with sound effects → `demo/animation.rs`
   - **Level System**: World spawning and management → `demo/level.rs`

3. **System Execution Order**:
   ```rust
   TickTimers → RecordInput → Update
   ```
   - Pausable systems respect the global `Pause` state
   - Systems use `AppSystems` and `PausableSystems` system sets

4. **Asset Management**:
   - `asset_tracking` module provides `LoadResource` trait
   - Assets auto-load on startup via `FromWorld` implementations
   - Hot-reloading enabled in development

### Cairo/Dojo Integration

Smart contracts in `contracts/src/` define:
- **Models**: `Position`, `Moves` for game state
- **Systems**: `actions.cairo` for player actions
- **World**: Configured in `dojo_dev.toml` with namespace "di"

## Key Development Patterns

### Adding New Features

1. **New Screen/Menu**: 
   - Add state variant to screen enum
   - Create module in `screens/` or `menus/`
   - Wire up state transitions

2. **New Game System**:
   - Add to appropriate module or create new one
   - Register in plugin function
   - Use proper system sets (`AppSystems`, `PausableSystems`)

3. **New Assets**:
   - Define asset struct implementing `Resource + Asset`
   - Implement `FromWorld` for auto-loading
   - Use `LoadResource` trait

### Debug Features

- Press **backtick (`)** to toggle debug UI overlay
- Development builds include extensive logging
- Use `--features dev` for additional debug tools

## Important Notes

- The `demo/` module contains placeholder gameplay - replace with actual game logic
- Web builds require `wasm32-unknown-unknown` target installed
- Contract deployment requires local Katana node or StarkNet connection
- Assets use `.ogg` for audio and `.png` for images

## Development Commands

- Use "bevy build web" for compiling and checking for compile errors
- **IMPORTANT**: Always run `bevy build web` after making code changes to verify the build succeeds before considering a task complete