use bevy::prelude::*;
use starknet::core::types::Felt;
use std::collections::HashMap;

use super::types::*;

#[derive(Resource, Default, Debug)]
pub struct BlockchainState {
    pub moonrocks: HashMap<Felt, Moonrocks>,
    pub games: HashMap<(Felt, u32), Game>,
    pub game_counters: HashMap<Felt, GameCounter>,
}

impl BlockchainState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_from_model(&mut self, model: &DojoModel) {
        match model {
            DojoModel::Moonrocks(moonrocks) => {
                self.moonrocks.insert(moonrocks.player, moonrocks.clone());
            }
            DojoModel::Game(game) => {
                self.games.insert((game.player, game.game_id), game.clone());
            }
            DojoModel::GameCounter(counter) => {
                self.game_counters.insert(counter.player, counter.clone());
            }
        }
    }

    pub fn get_player_moonrocks(&self, player: &Felt) -> Option<&Moonrocks> {
        self.moonrocks.get(player)
    }

    pub fn get_player_moonrocks_amount(&self, player: &Felt) -> u32 {
        self.moonrocks.get(player).map_or(0, |mr| mr.amount)
    }

    pub fn get_game(&self, player: &Felt, game_id: u32) -> Option<&Game> {
        self.games.get(&(*player, game_id))
    }

    pub fn get_player_game_counter(&self, player: &Felt) -> Option<&GameCounter> {
        self.game_counters.get(player)
    }

    pub fn get_player_current_game(&self, player: &Felt) -> Option<&Game> {
        let counter = self.game_counters.get(player)?;
        if counter.count > 0 {
            self.games.get(&(*player, counter.count))
        } else {
            None
        }
    }

    pub fn get_player_games(&self, player: &Felt) -> Vec<&Game> {
        self.games
            .iter()
            .filter_map(|((p, _), game)| {
                if p == player {
                    Some(game)
                } else {
                    None
                }
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.moonrocks.clear();
        self.games.clear();
        self.game_counters.clear();
    }
}