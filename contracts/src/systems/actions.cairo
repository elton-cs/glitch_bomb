use crate::models::Direction;
use starknet::ContractAddress;

#[starknet::interface]
pub trait IActions<T> {
    fn spawn(ref self: T);
    fn move(ref self: T, direction: Direction);
    fn move_random(ref self: T);
    fn claim_moonrocks(ref self: T);
    fn start_game(ref self: T);
    fn pull_orb(ref self: T, choice: u8);
}

#[starknet::interface]
trait IVrfProvider<T> {
    fn request_random(self: @T, caller: ContractAddress, source: Source);
    fn consume_random(ref self: T, source: Source) -> felt252;
}

#[derive(Drop, Copy, Clone, Serde)]
pub enum Source {
    Nonce: ContractAddress,
    Salt: felt252,
}

#[dojo::contract]
pub mod actions {
    use super::{IActions, IVrfProviderDispatcher, IVrfProviderDispatcherTrait, Source};
    use crate::models::{Direction, Game, GameCounter, Moves, Moonrocks, Position, PositionTrait};

    use core::num::traits::SaturatingSub;
    use dojo::model::ModelStorage;

    pub const INIT_COORD: u32 = 10;
    pub const INIT_REMAINING_MOVES: u8 = 100;
    const VRF_PROVIDER_ADDRESS: felt252 = 0x15f542e25a4ce31481f986888c179b6e57412be340b8095f72f75a328fbb27b;

    #[abi(embed_v0)]
    impl ActionsImpl of IActions<ContractState> {
        fn spawn(ref self: ContractState) {
            let mut world = self.world_default();

            let player = starknet::get_caller_address();

            let position = Position {
                player,
                x: INIT_COORD,
                y: INIT_COORD,
            };

            let moves = Moves {
                player,
                remaining: INIT_REMAINING_MOVES,
            };

            world.write_model(@position);
            world.write_model(@moves);
        }

        fn move(ref self: ContractState, direction: Direction) {
            let mut world = self.world_default();

            let player = starknet::get_caller_address();

            let mut position: Position = world.read_model(player);
            position.apply_direction(direction);
            world.write_model(@position);

            let mut moves: Moves = world.read_model(player);
            moves.remaining = moves.remaining.saturating_sub(1);
            world.write_model(@moves);
        }

        fn move_random(ref self: ContractState) {
            let player = starknet::get_caller_address();

            let vrf_provider = IVrfProviderDispatcher { contract_address: VRF_PROVIDER_ADDRESS.try_into().unwrap() };
            let random_value: u256 = vrf_provider.consume_random(Source::Nonce(player)).into();
            let random_dir: felt252 = (random_value % 4).try_into().unwrap();

            let direction = match random_dir {
                0 => Direction::Up,
                1 => Direction::Down,
                2 => Direction::Left,
                3 => Direction::Right,
                _ => panic!("Invalid random direction"),
            };

            self.move(direction);
        }

        fn claim_moonrocks(ref self: ContractState) {
            let mut world = self.world_default();

            let player = starknet::get_caller_address();

            // Read current moonrocks for this player
            let current_moonrocks: Moonrocks = world.read_model(player);

            // Only allow claiming if the player has 0 moonrocks
            assert!(current_moonrocks.amount == 0, "Already claimed moonrocks");

            // Give the player 500 moonrocks
            let moonrocks = Moonrocks {
                player,
                amount: 500,
            };

            world.write_model(@moonrocks);
        }

        fn start_game(ref self: ContractState) {
            let mut world = self.world_default();

            let player = starknet::get_caller_address();

            // Get current game counter for this player
            let mut game_counter: GameCounter = world.read_model(player);
            
            // Increment the game counter
            game_counter.count += 1;
            
            // Create new game with default values
            let game = Game {
                player,
                game_id: game_counter.count,
                health: 5,
                points: 0,
            };

            // Save both the new game and updated counter
            world.write_model(@game);
            world.write_model(@game_counter);
        }

        fn pull_orb(ref self: ContractState, choice: u8) {
            let mut world = self.world_default();

            let player = starknet::get_caller_address();

            // Get the current game counter to find the active game
            let game_counter: GameCounter = world.read_model(player);
            
            // Ensure player has at least one game
            assert!(game_counter.count > 0, "No active game found");

            // Get the current game (latest game_id)
            let mut game: Game = world.read_model((player, game_counter.count));

            // Ensure game is still active (health > 0)
            assert!(game.health > 0, "Game over");

            // Apply the choice: 0 = lose health, 1 = gain points
            if choice == 0 {
                game.health = game.health.saturating_sub(1);
            } else if choice == 1 {
                game.points += 2;
            } else {
                panic!("Invalid choice: must be 0 or 1");
            }

            // Save the updated game
            world.write_model(@game);
        }

    }

    #[generate_trait]
    impl InternalImpl of InternalTrait {
        fn world_default(self: @ContractState) -> dojo::world::WorldStorage {
            self.world(@"di")
        }
    }
}
