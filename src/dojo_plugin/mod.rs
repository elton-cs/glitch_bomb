mod dojo_rust_types;
mod blockchain_state;
mod types;

pub use dojo_rust_types::*;
pub use blockchain_state::BlockchainState;
// Re-export specific types to avoid naming conflicts
pub use types::{GameStatus as NewGameStatus, DojoModel};

use bevy::prelude::*;
use dojo_bevy_plugin::{DojoEntityUpdatedV2, DojoInitializedEventV2, DojoPluginV2, DojoResourceV2};
use dojo_types::schema::Struct;
use starknet::core::types::{Call, Felt};
use starknet::macros::selector;
use torii_grpc_client::types::{Pagination, PaginationDirection, Query as ToriiQuery};

use self::types::convert_dojo_struct;

const TORII_URL: &str = "http://localhost:8080";
const KATANA_URL: &str = "http://localhost:5050";
const WORLD_ADDRESS: &str = "0x7cb61df9ec4bdd30ca1f195bc20ff3c7afd0e45e3a3f156767fe05129fd499b";
const ACTION_ADDRESS: &str = "0x063c6462b86d89f1fa7b2088af4dd8c130cc1111eebb0acc9630927894db914e";

const CLAIM_MOONROCKS_SELECTOR: Felt = selector!("claim_moonrocks");
const START_GAME_SELECTOR: Felt = selector!("start_game");
const PULL_ORB_SELECTOR: Felt = selector!("pull_orb");


#[derive(Event)]
pub struct MoonrocksUpdatedEvent(pub Moonrocks);

#[derive(Event)]
pub struct GameUpdatedEvent(pub Game);

#[derive(Event)]
pub struct GameCounterUpdatedEvent(pub GameCounter);


pub(super) fn plugin(app: &mut App) {
    app.add_plugins(DojoPluginV2);
    app.init_resource::<DojoResourceV2>();
    app.init_resource::<BlockchainState>();
    app.add_event::<MoonrocksUpdatedEvent>();
    app.add_event::<GameUpdatedEvent>();
    app.add_event::<GameCounterUpdatedEvent>();
    app.add_systems(Startup, init_dojo_connections);
    app.add_systems(Update, on_dojo_events);
}

fn init_dojo_connections(mut dojo: ResMut<DojoResourceV2>) {
    info!("Initializing Dojo connections...");

    let world_address = Felt::from_hex(WORLD_ADDRESS).expect("Invalid world address");
    dojo.connect_torii(TORII_URL.to_string(), world_address);
    dojo.connect_predeployed_account(KATANA_URL.to_string(), 0);

    info!("Dojo connection initialization started");
}

fn on_dojo_events(
    mut dojo: ResMut<DojoResourceV2>,
    mut blockchain_state: ResMut<BlockchainState>,
    mut ev_initialized: EventReader<DojoInitializedEventV2>,
    mut ev_entity_updated: EventReader<DojoEntityUpdatedV2>,
    mut ev_moonrocks_updated: EventWriter<MoonrocksUpdatedEvent>,
    mut ev_game_updated: EventWriter<GameUpdatedEvent>,
    mut ev_game_counter_updated: EventWriter<GameCounterUpdatedEvent>,
) {
    for _ in ev_initialized.read() {
        info!("Dojo initialized successfully!");

        // Subscribe to all entities
        dojo.subscribe_entities("all".to_string(), None);

        // Initial fetch of entities
        dojo.queue_retrieve_entities(ToriiQuery {
            clause: None,
            pagination: Pagination {
                limit: 100,
                cursor: None,
                direction: PaginationDirection::Forward,
                order_by: vec![],
            },
            no_hashed_keys: false,
            models: vec![],
            historical: false,
        });

        info!("Subscribed to entity updates and fetched initial state");
    }

    for ev in ev_entity_updated.read() {
        if ev.entity_id == Felt::ZERO {
            continue;
        }

        info!("Entity updated: {:?}", ev.entity_id);

        for model in &ev.models {
            // Try to convert using the new types system
            match convert_dojo_struct(model) {
                Ok(dojo_model) => {
                    // Update persistent state
                    blockchain_state.update_from_model(&dojo_model);
                    
                    // Also emit events for backward compatibility
                    match &dojo_model {
                        DojoModel::Moonrocks(moonrocks) => {
                            info!(
                                "Moonrocks updated - Player: {:?}, Amount: {}",
                                moonrocks.player, moonrocks.amount
                            );
                            // Convert to old format for events
                            let old_moonrocks = dojo_rust_types::Moonrocks {
                                player: moonrocks.player,
                                amount: moonrocks.amount,
                            };
                            ev_moonrocks_updated.write(MoonrocksUpdatedEvent(old_moonrocks));
                        }
                        DojoModel::Game(game) => {
                            info!(
                                "Game updated - Player: {:?}, Game ID: {}, Health: {}, Points: {}",
                                game.player, game.game_id, game.health, game.points
                            );
                            // Convert to old format for events
                            let old_game = dojo_rust_types::Game {
                                player: game.player,
                                game_id: game.game_id,
                                health: game.health,
                                points: game.points,
                                status: match game.status {
                                    types::GameStatus::Active => dojo_rust_types::GameStatus::Active,
                                    types::GameStatus::Completed => dojo_rust_types::GameStatus::Completed,
                                },
                            };
                            ev_game_updated.write(GameUpdatedEvent(old_game));
                        }
                        DojoModel::GameCounter(counter) => {
                            info!(
                                "GameCounter updated - Player: {:?}, Count: {}",
                                counter.player, counter.count
                            );
                            // Convert to old format for events
                            let old_counter = dojo_rust_types::GameCounter {
                                player: counter.player,
                                count: counter.count,
                            };
                            ev_game_counter_updated.write(GameCounterUpdatedEvent(old_counter));
                        }
                    }
                }
                Err(_) => {
                    // Fallback to old conversion system
                    match model.name.as_str() {
                        "di-Moonrocks" => {
                            let moonrocks: dojo_rust_types::Moonrocks = model.into();
                            info!(
                                "Moonrocks updated (fallback) - Player: {:?}, Amount: {}",
                                moonrocks.player, moonrocks.amount
                            );
                            ev_moonrocks_updated.write(MoonrocksUpdatedEvent(moonrocks));
                        }
                        "di-Game" => {
                            let game: dojo_rust_types::Game = model.into();
                            info!(
                                "Game updated (fallback) - Player: {:?}, Game ID: {}, Health: {}, Points: {}",
                                game.player, game.game_id, game.health, game.points
                            );
                            ev_game_updated.write(GameUpdatedEvent(game));
                        }
                        "di-GameCounter" => {
                            let game_counter: dojo_rust_types::GameCounter = model.into();
                            info!(
                                "GameCounter updated (fallback) - Player: {:?}, Count: {}",
                                game_counter.player, game_counter.count
                            );
                            ev_game_counter_updated.write(GameCounterUpdatedEvent(game_counter));
                        }
                        _ => {
                            warn!("Unknown model type: {}", model.name);
                        }
                    }
                }
            }
        }
    }
}


impl From<&Struct> for dojo_rust_types::Moonrocks {
    fn from(struct_value: &Struct) -> Self {
        let player = struct_value
            .get("player")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_contract_address()
            .unwrap();
        let amount = struct_value
            .get("amount")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();

        dojo_rust_types::Moonrocks { player, amount }
    }
}

impl From<&Struct> for dojo_rust_types::Game {
    fn from(struct_value: &Struct) -> Self {
        let player = struct_value
            .get("player")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_contract_address()
            .unwrap();
        let game_id = struct_value
            .get("game_id")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();
        let health = struct_value
            .get("health")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u8()
            .unwrap();
        let points = struct_value
            .get("points")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();
        let status_value = struct_value
            .get("status")
            .unwrap()
            .as_enum()
            .unwrap();
        
        let status = match status_value.option {
            Some(0) => dojo_rust_types::GameStatus::Active,
            Some(1) => dojo_rust_types::GameStatus::Completed,
            _ => dojo_rust_types::GameStatus::Active, // Default fallback
        };

        dojo_rust_types::Game { player, game_id, health, points, status }
    }
}

impl From<&Struct> for dojo_rust_types::GameCounter {
    fn from(struct_value: &Struct) -> Self {
        let player = struct_value
            .get("player")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_contract_address()
            .unwrap();
        let count = struct_value
            .get("count")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();

        dojo_rust_types::GameCounter { player, count }
    }
}


pub fn claim_moonrocks(dojo: &mut ResMut<DojoResourceV2>) {
    info!("Calling claim_moonrocks on Cairo contract...");
    let action_address = Felt::from_hex(ACTION_ADDRESS).expect("Invalid action address");
    let calls = vec![Call {
        to: action_address,
        selector: CLAIM_MOONROCKS_SELECTOR,
        calldata: vec![],
    }];
    dojo.queue_tx(calls);
}

pub fn start_game(dojo: &mut ResMut<DojoResourceV2>) {
    info!("Calling start_game on Cairo contract...");
    let action_address = Felt::from_hex(ACTION_ADDRESS).expect("Invalid action address");
    let calls = vec![Call {
        to: action_address,
        selector: START_GAME_SELECTOR,
        calldata: vec![],
    }];
    dojo.queue_tx(calls);
}

pub fn pull_orb(dojo: &mut ResMut<DojoResourceV2>, choice: u8) {
    info!("Calling pull_orb on Cairo contract with choice: {}", choice);
    let action_address = Felt::from_hex(ACTION_ADDRESS).expect("Invalid action address");
    let calls = vec![Call {
        to: action_address,
        selector: PULL_ORB_SELECTOR,
        calldata: vec![Felt::from(choice)],
    }];
    dojo.queue_tx(calls);
}
