use bevy::prelude::*;

pub struct DojoLoggingPlugin;

impl Plugin for DojoLoggingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, log_dojo_startup);
    }
}

fn log_dojo_startup() {
    info!("this is a dojo logger");
}