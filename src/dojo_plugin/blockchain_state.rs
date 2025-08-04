use bevy::prelude::*;
use starknet::core::types::Felt;

use super::types::*;

#[derive(Resource, Default, Debug)]
pub struct BlockchainState {
    pub player_address: Option<Felt>,
    pub moonrocks: Option<Moonrocks>,
    pub current_game: Option<Game>,
    pub game_counter: Option<GameCounter>,
}

impl BlockchainState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_from_model(&mut self, model: &DojoModel) {
        match model {
            DojoModel::Moonrocks(moonrocks) => {
                // Set player address if not already set
                if self.player_address.is_none() {
                    self.player_address = Some(moonrocks.player);
                }
                self.moonrocks = Some(moonrocks.clone());
            }
            DojoModel::Game(game) => {
                // Set player address if not already set
                if self.player_address.is_none() {
                    self.player_address = Some(game.player);
                }
                self.current_game = Some(game.clone());
            }
            DojoModel::GameCounter(counter) => {
                // Set player address if not already set
                if self.player_address.is_none() {
                    self.player_address = Some(counter.player);
                }
                self.game_counter = Some(counter.clone());
            }
        }
    }

    pub fn get_player_address(&self) -> Option<&Felt> {
        self.player_address.as_ref()
    }

    pub fn get_moonrocks(&self) -> Option<&Moonrocks> {
        self.moonrocks.as_ref()
    }

    pub fn get_moonrocks_amount(&self) -> u32 {
        self.moonrocks.as_ref().map_or(0, |mr| mr.amount)
    }

    pub fn get_current_game(&self) -> Option<&Game> {
        self.current_game.as_ref()
    }

    pub fn get_game_counter(&self) -> Option<&GameCounter> {
        self.game_counter.as_ref()
    }

    pub fn clear(&mut self) {
        self.player_address = None;
        self.moonrocks = None;
        self.current_game = None;
        self.game_counter = None;
    }
}