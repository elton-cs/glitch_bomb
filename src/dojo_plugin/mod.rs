mod dojo_rust_types;

pub use dojo_rust_types::*;

use bevy::prelude::*;
use dojo_bevy_plugin::{DojoEntityUpdatedV2, DojoInitializedEventV2, DojoPluginV2, DojoResourceV2};
use dojo_types::schema::Struct;
use starknet::core::types::{Call, Felt};
use starknet::macros::selector;
use std::collections::HashSet;
use torii_grpc_client::types::{Pagination, PaginationDirection, Query as ToriiQuery};

const TORII_URL: &str = "http://localhost:8080";
const KATANA_URL: &str = "http://localhost:5050";
const WORLD_ADDRESS: &str = "0x7cb61df9ec4bdd30ca1f195bc20ff3c7afd0e45e3a3f156767fe05129fd499b";
const ACTION_ADDRESS: &str = "0x7c5a4635f2a98bed46eeb6e7fa0f93cc05e86cfe9c15f2d2413fa4883613696";

const SPAWN_SELECTOR: Felt = selector!("spawn");
const MOVE_SELECTOR: Felt = selector!("move");
const CLAIM_MOONROCKS_SELECTOR: Felt = selector!("claim_moonrocks");
const START_GAME_SELECTOR: Felt = selector!("start_game");
const PULL_ORB_SELECTOR: Felt = selector!("pull_orb");

#[derive(Event)]
pub struct PositionUpdatedEvent(pub Position);

#[derive(Event)]
pub struct MovesUpdatedEvent(pub Moves);

#[derive(Event)]
pub struct MoonrocksUpdatedEvent(pub Moonrocks);

#[derive(Event)]
pub struct GameUpdatedEvent(pub Game);

#[derive(Event)]
pub struct GameCounterUpdatedEvent(pub GameCounter);

#[derive(Resource, Default)]
pub struct EntityTracker {
    pub existing_entities: HashSet<Felt>,
}

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(DojoPluginV2);
    app.init_resource::<DojoResourceV2>();
    app.init_resource::<EntityTracker>();
    app.add_event::<PositionUpdatedEvent>();
    app.add_event::<MovesUpdatedEvent>();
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
    mut ev_initialized: EventReader<DojoInitializedEventV2>,
    mut ev_entity_updated: EventReader<DojoEntityUpdatedV2>,
    mut ev_position_updated: EventWriter<PositionUpdatedEvent>,
    mut ev_moves_updated: EventWriter<MovesUpdatedEvent>,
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
            match model.name.as_str() {
                "di-Position" => {
                    let position: Position = model.into();
                    info!(
                        "Position updated - Player: {:?}, X: {}, Y: {}",
                        position.player, position.x, position.y
                    );
                    ev_position_updated.write(PositionUpdatedEvent(position));
                }
                "di-Moves" => {
                    let moves: Moves = model.into();
                    info!(
                        "Moves updated - Player: {:?}, Remaining: {}",
                        moves.player, moves.remaining
                    );
                    ev_moves_updated.write(MovesUpdatedEvent(moves));
                }
                "di-Moonrocks" => {
                    let moonrocks: Moonrocks = model.into();
                    info!(
                        "Moonrocks updated - Player: {:?}, Amount: {}",
                        moonrocks.player, moonrocks.amount
                    );
                    ev_moonrocks_updated.write(MoonrocksUpdatedEvent(moonrocks));
                }
                "di-Game" => {
                    let game: Game = model.into();
                    info!(
                        "Game updated - Player: {:?}, Game ID: {}, Health: {}, Points: {}",
                        game.player, game.game_id, game.health, game.points
                    );
                    ev_game_updated.write(GameUpdatedEvent(game));
                }
                "di-GameCounter" => {
                    let game_counter: GameCounter = model.into();
                    info!(
                        "GameCounter updated - Player: {:?}, Count: {}",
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

impl From<&Struct> for Position {
    fn from(struct_value: &Struct) -> Self {
        let player = struct_value
            .get("player")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_contract_address()
            .unwrap();
        let x = struct_value
            .get("x")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();
        let y = struct_value
            .get("y")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u32()
            .unwrap();

        Position { player, x, y }
    }
}

impl From<&Struct> for Moves {
    fn from(struct_value: &Struct) -> Self {
        let player = struct_value
            .get("player")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_contract_address()
            .unwrap();
        let remaining = struct_value
            .get("remaining")
            .unwrap()
            .as_primitive()
            .unwrap()
            .as_u8()
            .unwrap();

        Moves { player, remaining }
    }
}

impl From<&Struct> for Moonrocks {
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

        Moonrocks { player, amount }
    }
}

impl From<&Struct> for Game {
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

        Game { player, game_id, health, points }
    }
}

impl From<&Struct> for GameCounter {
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

        GameCounter { player, count }
    }
}

pub fn spawn_player(dojo: &mut ResMut<DojoResourceV2>) {
    info!("Calling spawn on Cairo contract...");
    let action_address = Felt::from_hex(ACTION_ADDRESS).expect("Invalid action address");
    let calls = vec![Call {
        to: action_address,
        selector: SPAWN_SELECTOR,
        calldata: vec![],
    }];
    dojo.queue_tx(calls);
}

pub fn move_player(dojo: &mut ResMut<DojoResourceV2>, direction: Direction) {
    info!(
        "Calling move on Cairo contract with direction: {:?}",
        direction
    );
    let action_address = Felt::from_hex(ACTION_ADDRESS).expect("Invalid action address");
    let calls = vec![Call {
        to: action_address,
        selector: MOVE_SELECTOR,
        calldata: vec![Felt::from(direction as u8)],
    }];
    dojo.queue_tx(calls);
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
