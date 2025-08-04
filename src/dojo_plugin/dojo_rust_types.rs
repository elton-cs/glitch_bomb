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

pub const INIT_COORD: u32 = 10;
pub const INIT_REMAINING_MOVES: u8 = 100;