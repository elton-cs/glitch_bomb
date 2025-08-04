//! Orb pulling mechanics and choice alternating logic.

use bevy::prelude::*;
use dojo_bevy_plugin::DojoResourceV2;

use crate::dojo_plugin::pull_orb;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<OrbState>();
}

/// Resource tracking the alternating orb choice (0 or 1)
#[derive(Resource, Default)]
pub struct OrbState {
    next_choice: u8,
}

impl OrbState {
    /// Get the current choice and advance to the next
    pub fn pull_and_advance(&mut self) -> u8 {
        let current_choice = self.next_choice;
        // Alternate between 0 and 1
        self.next_choice = if self.next_choice == 0 { 1 } else { 0 };
        current_choice
    }
    
    /// Get the current choice without advancing
    pub fn current_choice(&self) -> u8 {
        self.next_choice
    }
    
    /// Reset to default choice (0)
    pub fn reset(&mut self) {
        self.next_choice = 0;
    }
}

/// Handler for orb pulling that manages choice alternation
pub fn handle_orb_pull(
    mut dojo: ResMut<DojoResourceV2>,
    mut orb_state: ResMut<OrbState>
) {
    let choice = orb_state.pull_and_advance();
    pull_orb(&mut dojo, choice);
}