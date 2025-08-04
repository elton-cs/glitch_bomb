
#[starknet::interface]
pub trait IActions<T> {
    fn claim_moonrocks(ref self: T);
    fn start_game(ref self: T);
    fn pull_orb(ref self: T, choice: u8);
}


#[dojo::contract]
pub mod actions {
    use super::IActions;
    use crate::models::{Game, GameCounter, GameStatus, Moonrocks};

    use core::num::traits::SaturatingSub;
    use dojo::model::ModelStorage;

    #[abi(embed_v0)]
    impl ActionsImpl of IActions<ContractState> {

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
            let game_counter: GameCounter = world.read_model(player);
            
            // Check if there's an active game
            if game_counter.count > 0 {
                let current_game: Game = world.read_model((player, game_counter.count));
                assert!(current_game.status == GameStatus::Completed, "Previous game still active");
            }

            // Check player has enough moonrocks
            let mut moonrocks: Moonrocks = world.read_model(player);
            assert!(moonrocks.amount >= 10, "Insufficient moonrocks (need 10)");
            
            // Deduct 10 moonrocks for starting the game
            moonrocks.amount -= 10;
            world.write_model(@moonrocks);
            
            // Increment the game counter
            let mut game_counter_mut = game_counter;
            game_counter_mut.count += 1;
            
            // Create new game with default values
            let game = Game {
                player,
                game_id: game_counter_mut.count,
                health: 5,
                points: 0,
                status: GameStatus::Active,
            };

            // Save both the new game and updated counter
            world.write_model(@game);
            world.write_model(@game_counter_mut);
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

            // Ensure game is still active
            assert!(game.status == GameStatus::Active, "Game already completed");

            // Apply the choice: 0 = lose health, 1 = gain points
            if choice == 0 {
                game.health = game.health.saturating_sub(1);
            } else if choice == 1 {
                game.points += 2;
            } else {
                panic!("Invalid choice: must be 0 or 1");
            }

            // Check for game completion conditions
            if game.health == 0 || game.points >= 10 {
                game.status = GameStatus::Completed;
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
