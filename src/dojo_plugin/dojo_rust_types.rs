use bevy::prelude::*;
use starknet::core::types::Felt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub enum Direction {
    Left = 0,
    Right = 1,
    Up = 2,
    Down = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Position {
    pub player: Felt,
    pub x: u32,
    pub y: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct Moves {
    pub player: Felt,
    pub remaining: u8,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Component)]
pub struct GameCounter {
    pub player: Felt,
    pub count: u32,
}

impl Position {
    pub fn new(player: Felt, x: u32, y: u32) -> Self {
        Self { player, x, y }
    }

    pub fn apply_direction(&mut self, direction: Direction) {
        match direction {
            Direction::Left => self.x = self.x.saturating_sub(1),
            Direction::Right => self.x = self.x.saturating_add(1),
            Direction::Up => self.y = self.y.saturating_add(1),
            Direction::Down => self.y = self.y.saturating_sub(1),
        }
    }
}

impl Moves {
    pub fn new(player: Felt, remaining: u8) -> Self {
        Self { player, remaining }
    }

    pub fn consume_move(&mut self) -> bool {
        if self.remaining > 0 {
            self.remaining = self.remaining.saturating_sub(1);
            true
        } else {
            false
        }
    }
}

impl Moonrocks {
    pub fn new(player: Felt, amount: u32) -> Self {
        Self { player, amount }
    }
}

impl Game {
    pub fn new(player: Felt, game_id: u32, health: u8, points: u32) -> Self {
        Self { player, game_id, health, points }
    }

    pub fn new_default_game(player: Felt, game_id: u32) -> Self {
        Self { 
            player, 
            game_id, 
            health: 5, 
            points: 0 
        }
    }
}

impl GameCounter {
    pub fn new(player: Felt, count: u32) -> Self {
        Self { player, count }
    }
}

pub const INIT_COORD: u32 = 10;
pub const INIT_REMAINING_MOVES: u8 = 100;