use bevy::prelude::*;
use dojo_bevy_plugin::{DojoEntityUpdatedV2, DojoInitializedEventV2, DojoPluginV2, DojoResourceV2};
use starknet::core::types::Felt;
use starknet::macros::selector;
use torii_grpc_client::types::{Pagination, PaginationDirection, Query as ToriiQuery};

pub(super) fn plugin(app: &mut App) {
    app.add_plugins(DojoPluginV2);
    app.init_resource::<DojoResourceV2>();
    app.add_systems(Startup, init_dojo_connections);
    app.add_systems(Update, (on_dojo_init, on_dojo_events).chain());
}

const TORII_URL: &str = "http://localhost:8080";
const KATANA_URL: &str = "http://localhost:5050";
const WORLD_ADDRESS: &str = "0x7cb61df9ec4bdd30ca1f195bc20ff3c7afd0e45e3a3f156767fe05129fd499b";
const ACTION_ADDRESS: &str = "0x063c6462b86d89f1fa7b2088af4dd8c130cc1111eebb0acc9630927894db914e";

const CLAIM_MOONROCKS_SELECTOR: Felt = selector!("claim_moonrocks");
const START_GAME_SELECTOR: Felt = selector!("start_game");
const PULL_ORB_SELECTOR: Felt = selector!("pull_orb");

fn init_dojo_connections(mut dojo: ResMut<DojoResourceV2>) {
    info!("Initializing Dojo connections...");

    let world_address = Felt::from_hex(WORLD_ADDRESS).expect("Invalid world address");
    dojo.connect_torii(TORII_URL.to_string(), world_address);
    dojo.connect_predeployed_account(KATANA_URL.to_string(), 0);

    info!("Dojo connection initialization started");
}

fn on_dojo_init(
    mut ev_initialized: EventReader<DojoInitializedEventV2>,
    mut dojo: ResMut<DojoResourceV2>,
) {
    for _ in ev_initialized.read() {
        info!("Dojo Plugin Initialized");

        // Initial fetch using v2 resource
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
    }
}

fn on_dojo_events(mut ev_retrieve_entities: EventReader<DojoEntityUpdatedV2>) {
    for ev in ev_retrieve_entities.read() {
        info!(entity_id = ?ev.entity_id, "Torii v2 update");

        if ev.entity_id == Felt::ZERO {
            continue;
        }

        for m in &ev.models {
            debug!("model updated: {:?}", &m);

            match m.name.as_str() {
                "di-Moonrocks" => {
                    info!("Moonrocks model updated: {:?}", m);
                }
                "di-Game" => {
                    info!("Game model updated: {:?}", m);
                }
                "di-GameCounter" => {
                    info!("GameCounter model updated: {:?}", m);
                }
                name if name == "di-Moves".to_string() => {}
                _ => {
                    warn!("Model not handled: {:?}", m);
                }
            }
        }
    }
}
