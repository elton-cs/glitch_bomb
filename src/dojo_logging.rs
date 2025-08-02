use bevy::prelude::*;
use dojo_bevy::{DojoPluginV2, DojoResourceV2, DojoInitializedEventV2};
use starknet::core::types::Felt;

const TORII_URL: &str = "http://localhost:8080";
const KATANA_URL: &str = "http://localhost:5050";
const WORLD_ADDRESS: &str = "0x07cb61df9ec4bdd30ca1f195bc20ff3c7afd0e45e3a3f156767fe05129fd499b";

pub struct DojoLoggingPlugin;

impl Plugin for DojoLoggingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(DojoPluginV2);
        app.init_resource::<DojoResourceV2>();
        app.add_systems(Startup, (log_dojo_startup, init_dojo_connections));
        app.add_systems(Update, on_dojo_initialized);
    }
}

fn log_dojo_startup() {
    info!("this is a dojo logger");
}

fn init_dojo_connections(mut dojo: ResMut<DojoResourceV2>) {
    info!("Initializing Dojo connections...");
    
    // Connect to Torii
    let world_address = Felt::from_hex(WORLD_ADDRESS).expect("Invalid world address");
    dojo.connect_torii(TORII_URL.to_string(), world_address);
    
    // Connect to Katana with predeployed account (index 0)
    dojo.connect_predeployed_account(KATANA_URL.to_string(), 0);
    
    info!("Dojo connection initialization started");
}

fn on_dojo_initialized(
    mut events: EventReader<DojoInitializedEventV2>,
    mut dojo: ResMut<DojoResourceV2>,
) {
    for _ in events.read() {
        info!("Dojo initialized successfully!");
        
        // Subscribe to all entities (you can customize the subscription as needed)
        dojo.subscribe_entities("all".to_string(), None);
        info!("Subscribed to entity updates");
    }
}