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

### Contract/Frontend Synchronization

**IMPORTANT**: When making changes to Cairo contracts, always update both contracts and frontend simultaneously.

#### Workflow for Contract Changes:

1. **Update Cairo Contracts** (`contracts/src/`):
   - Modify models in `models.cairo`
   - Update actions in `systems/actions.cairo`
   - Update any configuration files if needed
   - **IMPORTANT**: Run `sozo build` to check for contract compilation errors

2. **Update Frontend Rust Types** (`src/dojo_plugin/dojo_rust_types.rs`):
   - Mirror Cairo model structs in Rust
   - Update field types and names to match Cairo
   - Ensure `From<&Struct>` implementations handle new fields

3. **Update Frontend Functions** (`src/dojo_plugin/mod.rs`):
   - Update action selectors if function names changed
   - Modify function parameters to match Cairo calldata
   - Update event handling for new model fields

4. **Update UI** (`src/screens/starknet.rs`):
   - Add UI elements for new model fields
   - Update display functions to show new data
   - Add buttons/controls for new actions

5. **Update Constants** (if addresses/selectors change):
   - Update `WORLD_ADDRESS` and `ACTION_ADDRESS` after redeployment
   - Update selectors if function signatures changed

6. **Update Contract Addresses** (after adding/modifying actions or models):
   - **IMPORTANT**: Only run `sozo inspect` AFTER running `sozo build`
   - **CRITICAL**: Always run `sozo inspect` after `sozo build` to get the most recent contract addresses
   - Contract addresses change when models or actions are modified
   - Run `sozo inspect` to get updated contract addresses and selectors
   - Update `ACTION_ADDRESS` in `src/dojo_plugin/mod.rs` with new contract address
   - Update `WORLD_ADDRESS` if world was redeployed

7. **Verify Both Sides Compile**:
   - Run `sozo build` to ensure contracts compile
   - **MANDATORY**: Run `sozo inspect` to verify contract addresses are current
   - Update frontend contract addresses if they changed
   - Run `bevy build web` to ensure frontend compiles

#### Examples of Synchronized Changes:

- **New Model Field**: Add to Cairo model → Add to Rust struct → Update `From` impl → Update UI display
- **New Action**: Add to Cairo actions → Add selector constant → Add Rust function → Add UI button
- **Changed Field Type**: Update Cairo type → Update Rust type → Update conversion logic → Update UI formatting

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

- Use `bevy build web` for compiling and checking frontend compile errors
- Use `sozo build` for compiling and checking contract compile errors
- Use `sozo inspect` to get updated contract addresses after modifications
- **IMPORTANT**: Always run both build commands after making changes:
  - Run `sozo build` after contract changes to verify Cairo compilation
  - Run `bevy build web` after frontend changes to verify Rust compilation
  - Run `sozo inspect` after adding/modifying actions or models to get updated addresses
  - Both builds must succeed before considering a task complete

### Contract Address Management

When adding new actions or models to contracts:

1. **After modifying contracts**: Run `sozo build` to compile
2. **Get updated addresses**: Run `sozo inspect` to see current deployment info
   - **NOTE**: Always run `sozo build` BEFORE `sozo inspect`
   - **CRITICAL**: `sozo inspect` must be run after EVERY `sozo build` when contracts change
   - Contract addresses change when models or actions are modified, even minor changes
   - `sozo inspect` shows the deployed state, which updates after building
3. **Update frontend**: Copy the new `di-actions` contract address to `ACTION_ADDRESS` in `src/dojo_plugin/mod.rs`
4. **Verify**: Run `bevy build web` to ensure frontend works with new address

Example `sozo inspect` output shows current deployed contract addresses:
```
 Contracts  | Status | Contract Address                                                   
------------+--------+--------------------------------------------------------------------
 di-actions | Synced | 0x07c5a4635f2a98bed46eeb6e7fa0f93cc05e86cfe9c15f2d2413fa4883613696 
```