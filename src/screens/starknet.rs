//! The Starknet game mode screen with Dojo contract interactions.

use bevy::{prelude::*, ui::Val::*};
use dojo_bevy_plugin::DojoResourceV2;

use crate::{
    dojo_plugin::{spawn_player, move_player, claim_moonrocks, start_game, pull_orb, Direction, PositionUpdatedEvent, MovesUpdatedEvent, MoonrocksUpdatedEvent, GameUpdatedEvent, GameCounterUpdatedEvent},
    screens::Screen,
    theme::widget,
};

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<OrbState>();
    app.add_systems(OnEnter(Screen::Starknet), (spawn_ui, spawn_game_display));
    app.add_systems(OnExit(Screen::Starknet), cleanup_starknet_ui);
    
    app.add_systems(
        Update,
        (
            update_position_display,
            update_moves_display,
            update_moonrocks_display,
            update_game_display,
            update_game_counter_display,
            handle_escape_key.run_if(in_state(Screen::Starknet)),
        ),
    );
}

#[derive(Component)]
struct StarknetUI;

#[derive(Component)]
struct PositionDisplay;

#[derive(Component)]
struct MovesDisplay;

#[derive(Component)]
struct MoonrocksDisplay;

#[derive(Component)]
struct GameDisplay;

#[derive(Resource, Default)]
struct OrbState {
    next_choice: u8,
}

#[derive(Component)]
struct PlayerDisplay;

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Name::new("Starknet UI Root"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(20.0)),
            ..default()
        },
        StarknetUI,
        StateScoped(Screen::Starknet),
        children![
            spawn_title(),
            spawn_game_info_panel(),
            spawn_control_panel(),
            spawn_back_button(),
        ],
    ));
}

fn spawn_title() -> impl Bundle {
    (
        Name::new("Starknet Title"),
        Text::new("Starknet Game Mode"),
        TextFont {
            font_size: 48.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            margin: UiRect::bottom(Px(30.0)),
            ..default()
        },
    )
}

fn spawn_game_info_panel() -> impl Bundle {
    (
        Name::new("Game Info Panel"),
        Node {
            width: Px(400.0),
            padding: UiRect::all(Px(20.0)),
            margin: UiRect::bottom(Px(30.0)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            border: UiRect::all(Px(2.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.5, 0.5, 0.5)),
        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.9)),
        children![
            spawn_position_info(),
            spawn_moves_info(),
            spawn_moonrocks_info(),
            spawn_game_info(),
        ],
    )
}

fn spawn_position_info() -> impl Bundle {
    (
        Name::new("Position Info"),
        Node {
            width: Percent(100.0),
            margin: UiRect::bottom(Px(10.0)),
            ..default()
        },
        PositionDisplay,
        Text::new("Position: Not spawned"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_moves_info() -> impl Bundle {
    (
        Name::new("Moves Info"),
        Node {
            width: Percent(100.0),
            margin: UiRect::bottom(Px(10.0)),
            ..default()
        },
        MovesDisplay,
        Text::new("Moves Remaining: Not spawned"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_moonrocks_info() -> impl Bundle {
    (
        Name::new("Moonrocks Info"),
        Node {
            width: Percent(100.0),
            margin: UiRect::bottom(Px(10.0)),
            ..default()
        },
        MoonrocksDisplay,
        Text::new("Moonrocks: 0"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_game_info() -> impl Bundle {
    (
        Name::new("Game Info"),
        Node {
            width: Percent(100.0),
            ..default()
        },
        GameDisplay,
        Text::new("Game: Not started"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_control_panel() -> impl Bundle {
    (
        Name::new("Control Panel"),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            margin: UiRect::bottom(Px(30.0)),
            ..default()
        },
        children![
            spawn_spawn_button(),
            spawn_claim_moonrocks_button(),
            spawn_game_buttons(),
            spawn_movement_controls(),
        ],
    )
}

fn spawn_spawn_button() -> impl Bundle {
    (
        Name::new("Spawn Button Container"),
        Node {
            margin: UiRect::bottom(Px(10.0)),
            ..default()
        },
        children![
            widget::button("Spawn Player", on_spawn_player),
        ],
    )
}

fn spawn_claim_moonrocks_button() -> impl Bundle {
    (
        Name::new("Claim Moonrocks Button Container"),
        Node {
            margin: UiRect::bottom(Px(10.0)),
            ..default()
        },
        children![
            widget::button("Claim 500 Moonrocks", on_claim_moonrocks),
        ],
    )
}

fn spawn_game_buttons() -> impl Bundle {
    (
        Name::new("Game Buttons Container"),
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: Px(10.0),
            margin: UiRect::bottom(Px(20.0)),
            ..default()
        },
        children![
            widget::button("Start Game", on_start_game),
            widget::button("Pull Orb", on_pull_orb),
        ],
    )
}

fn spawn_movement_controls() -> impl Bundle {
    (
        Name::new("Movement Controls"),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            spawn_movement_row_up(),
            spawn_movement_row_middle(),
            spawn_movement_row_down(),
        ],
    )
}

fn spawn_movement_row_up() -> impl Bundle {
    (
        Name::new("Movement Row Up"),
        Node {
            margin: UiRect::bottom(Px(5.0)),
            ..default()
        },
        children![
            widget::button("↑", on_move_up),
        ],
    )
}

fn spawn_movement_row_middle() -> impl Bundle {
    (
        Name::new("Movement Row Middle"),
        Node {
            margin: UiRect::bottom(Px(5.0)),
            column_gap: Px(5.0),
            ..default()
        },
        children![
            widget::button("←", on_move_left),
            widget::button("→", on_move_right),
        ],
    )
}

fn spawn_movement_row_down() -> impl Bundle {
    (
        Name::new("Movement Row Down"),
        Node {
            ..default()
        },
        children![
            widget::button("↓", on_move_down),
        ],
    )
}

fn spawn_back_button() -> impl Bundle {
    widget::button("Back to Main Menu", back_to_menu)
}

fn spawn_game_display(mut commands: Commands) {
    commands.spawn((
        Name::new("Starknet Game Display"),
        Node {
            position_type: PositionType::Absolute,
            width: Percent(100.0),
            height: Percent(100.0),
            ..default()
        },
        PlayerDisplay,
        StateScoped(Screen::Starknet),
    ));
}

fn on_spawn_player(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    spawn_player(&mut dojo);
}

fn on_claim_moonrocks(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    claim_moonrocks(&mut dojo);
}

fn on_start_game(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    start_game(&mut dojo);
}

fn on_pull_orb(
    _: Trigger<Pointer<Click>>, 
    mut dojo: ResMut<DojoResourceV2>,
    mut orb_state: ResMut<OrbState>
) {
    pull_orb(&mut dojo, orb_state.next_choice);
    
    // Alternate between 0 and 1
    orb_state.next_choice = if orb_state.next_choice == 0 { 1 } else { 0 };
}

fn on_move_up(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    move_player(&mut dojo, Direction::Up);
}

fn on_move_down(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    move_player(&mut dojo, Direction::Down);
}

fn on_move_left(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    move_player(&mut dojo, Direction::Left);
}

fn on_move_right(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    move_player(&mut dojo, Direction::Right);
}

fn back_to_menu(_: Trigger<Pointer<Click>>, mut next_screen: ResMut<NextState<Screen>>) {
    next_screen.set(Screen::Title);
}

fn handle_escape_key(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_screen: ResMut<NextState<Screen>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_screen.set(Screen::Title);
    }
}

fn update_position_display(
    mut ev_position: EventReader<PositionUpdatedEvent>,
    mut query: Query<&mut Text, With<PositionDisplay>>,
) {
    for event in ev_position.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("Position: X: {}, Y: {}", event.0.x, event.0.y);
        }
    }
}

fn update_moves_display(
    mut ev_moves: EventReader<MovesUpdatedEvent>,
    mut query: Query<&mut Text, With<MovesDisplay>>,
) {
    for event in ev_moves.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("Moves Remaining: {}", event.0.remaining);
        }
    }
}

fn update_moonrocks_display(
    mut ev_moonrocks: EventReader<MoonrocksUpdatedEvent>,
    mut query: Query<&mut Text, With<MoonrocksDisplay>>,
) {
    for event in ev_moonrocks.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("Moonrocks: {}", event.0.amount);
        }
    }
}

fn update_game_display(
    mut ev_game: EventReader<GameUpdatedEvent>,
    mut query: Query<&mut Text, With<GameDisplay>>,
) {
    for event in ev_game.read() {
        if let Ok(mut text) = query.single_mut() {
            let status = if event.0.health == 0 { " (GAME OVER)" } else { "" };
            text.0 = format!(
                "Game #{}: Health: {} | Points: {}{}", 
                event.0.game_id, 
                event.0.health, 
                event.0.points,
                status
            );
        }
    }
}

fn update_game_counter_display(
    mut ev_game_counter: EventReader<GameCounterUpdatedEvent>,
) {
    for event in ev_game_counter.read() {
        info!("Game counter updated - Total games: {}", event.0.count);
    }
}

fn cleanup_starknet_ui(
    mut commands: Commands,
    query: Query<Entity, With<StarknetUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}