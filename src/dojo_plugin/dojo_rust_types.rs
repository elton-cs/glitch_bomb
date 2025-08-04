use bevy::prelude::*;
use starknet::core::types::Felt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    Active,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Moonrocks {
    pub player: Felt,
    pub amount: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Game {
    pub player: Felt,
    pub game_id: u32,
    pub health: u8,
    pub points: u32,
    pub status: GameStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct GameCounter {
    pub player: Felt,
    pub count: u32,
}


impl Moonrocks {
    pub fn new(player: Felt, amount: u32) -> Self {
        Self { player, amount }
    }
}

impl Game {
    pub fn new(player: Felt, game_id: u32, health: u8, points: u32, status: GameStatus) -> Self {
        Self { player, game_id, health, points, status }
    }

    pub fn new_default_game(player: Felt, game_id: u32) -> Self {
        Self { 
            player, 
            game_id, 
            health: 5, 
            points: 0,
            status: GameStatus::Active
        }
    }
    
    pub fn is_completed(&self) -> bool {
        self.status == GameStatus::Completed
    }
}

impl GameCounter {
    pub fn new(player: Felt, count: u32) -> Self {
        Self { player, count }
    }
}

