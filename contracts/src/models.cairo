use starknet::ContractAddress;

#[derive(Serde, Copy, Drop, Introspect, PartialEq)]
pub enum GameStatus {
    Active,
    Completed,
}

#[derive(Copy, Drop, Serde)]
#[dojo::model]
pub struct Moonrocks {
    #[key]
    pub player: ContractAddress,
    pub amount: u32,
}

#[derive(Copy, Drop, Serde)]
#[dojo::model]
pub struct Game {
    #[key]
    pub player: ContractAddress,
    #[key]
    pub game_id: u32,
    pub health: u8,
    pub points: u32,
    pub status: GameStatus,
}

#[derive(Copy, Drop, Serde)]
#[dojo::model]
pub struct GameCounter {
    #[key]
    pub player: ContractAddress,
    pub count: u32,
}

