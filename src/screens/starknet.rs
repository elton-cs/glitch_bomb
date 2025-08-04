//! The Starknet game mode screen with flexbox-based responsive UI.

use bevy::{prelude::*, ui::Val::*, picking::Pickable, ecs::spawn::SpawnWith};
use dojo_bevy_plugin::DojoResourceV2;

use crate::{
    dojo_plugin::{claim_moonrocks, start_game, BlockchainState, NewGameStatus as GameStatus},
    orbs,
    screens::Screen,
    theme::palette::*,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Starknet), spawn_ui);
    app.add_systems(OnExit(Screen::Starknet), cleanup_ui);
    
    app.add_systems(
        Update,
        (
            update_moonrocks_display,
            update_game_display,
            update_health_display,
            update_points_display,
            handle_escape_key.run_if(in_state(Screen::Starknet)),
        ),
    );
}

#[derive(Component)]
struct StarknetUI;

#[derive(Component)]
struct MoonrocksDisplay;

#[derive(Component)]
struct PointsDisplay;

#[derive(Component)]
struct HealthDisplay;

#[derive(Component)]
struct GameInfoDisplay;

#[derive(Component)]
struct LevelDisplay;

fn spawn_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Main Flexbox Container
    commands.spawn((
        Name::new("Starknet UI Root"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Stretch,
            padding: UiRect::all(Vw(1.5)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.1, 0.7)), // More transparent to show starfield
        StarknetUI,
        StateScoped(Screen::Starknet),
        children![
            spawn_header_bar(),
            spawn_main_game_area(&asset_server),
            spawn_bottom_controls(&asset_server),
        ],
    ));
}

fn spawn_header_bar() -> impl Bundle {
    (
        Name::new("Header Bar"),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::all(Vw(1.0)),
            ..default()
        },
        children![
            spawn_quit_button(),
            spawn_game_title(),
            spawn_level_indicator(),
        ],
    )
}

fn spawn_quit_button() -> impl Bundle {
    (
        Name::new("Quit Button"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Vw(8.0),
                        height: Vw(4.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Px(2.0)),
                        ..default()
                    },
                    BorderRadius::all(Px(8.0)),
                    BorderColor(Color::srgb(0.8, 0.2, 0.2)),
                    BackgroundColor(Color::srgba(0.6, 0.1, 0.1, 0.8)),
                    children![(
                        Text::new("Quit"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(back_to_menu);
        })),
    )
}

fn spawn_game_title() -> impl Bundle {
    (
        Name::new("Game Title"),
        Text::new("Glitch Bomb"),
        TextFont {
            font_size: 28.0,
            ..default()
        },
        TextColor(SPACE_HEADER_TEXT),
    )
}

fn spawn_level_indicator() -> impl Bundle {
    (
        Name::new("Level Indicator"),
        Node {
            padding: UiRect::all(Vw(1.0)),
            border: UiRect::all(Px(1.0)),
            ..default()
        },
        BorderRadius::all(Px(8.0)),
        BorderColor(CYAN_ACCENT.with_alpha(0.5)),
        BackgroundColor(Color::srgba(0.05, 0.05, 0.1, 0.8)),
        LevelDisplay,
        Text::new("LEVEL 1"),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(CYAN_ACCENT),
    )
}

fn spawn_main_game_area(asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Main Game Area"),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            flex_grow: 1.0,
            padding: UiRect::all(Vw(2.0)),
            ..default()
        },
        children![
            spawn_left_resources(asset_server),
            spawn_central_game_display(),
            spawn_right_health(asset_server),
        ],
    )
}

fn spawn_left_resources(_asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Left Resources Panel"),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Vw(2.0)),
            border: UiRect::all(Px(2.0)),
            row_gap: Px(8.0),
            ..default()
        },
        BorderRadius::all(Px(12.0)),
        BorderColor(MOONROCK_COLOR.with_alpha(0.6)),
        BackgroundColor(MOONROCK_BG),
        children![
            spawn_resource_label("MOON ROCKS"),
            spawn_moonrocks_value(),
        ],
    )
}

fn spawn_resource_label(text: &'static str) -> impl Bundle {
    (
        Text::new(text),
        TextFont {
            font_size: 12.0,
            ..default()
        },
        TextColor(Color::srgba(0.7, 0.7, 0.7, 0.8)),
        Node {
            margin: UiRect::bottom(Px(5.0)),
            ..default()
        },
    )
}

fn spawn_moonrocks_value() -> impl Bundle {
    (
        Name::new("Moonrocks Value"),
        MoonrocksDisplay,
        Text::new("0"),
        TextFont {
            font_size: 28.0,
            ..default()
        },
        TextColor(MOONROCK_COLOR),
    )
}

fn spawn_central_game_display() -> impl Bundle {
    (
        Name::new("Central Game Display"),
        Node {
            width: Vw(35.0),
            aspect_ratio: Some(1.0), // Maintains perfect circle
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Px(3.0)),
            row_gap: Vw(1.0),
            ..default()
        },
        BorderRadius::all(Percent(50.0)),
        BorderColor(CYAN_ACCENT),
        BackgroundColor(MOON_CIRCLE_BG),
        children![
            spawn_points_counter(),
            spawn_game_status_text(),
            spawn_orb_pull_button(),
        ],
    )
}

fn spawn_points_counter() -> impl Bundle {
    (
        Name::new("Points Counter"),
        PointsDisplay,
        Text::new("0"),
        TextFont {
            font_size: 96.0,
            ..default()
        },
        TextColor(SPACE_HEADER_TEXT),
    )
}

fn spawn_game_status_text() -> impl Bundle {
    (
        Name::new("Game Status"),
        GameInfoDisplay,
        Text::new("Ready to Play"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(CYAN_ACCENT.with_alpha(0.8)),
    )
}

fn spawn_orb_pull_button() -> impl Bundle {
    (
        Name::new("Orb Pull Button"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Vw(3.0), Vw(1.2)),
                        border: UiRect::all(Px(2.0)),
                        ..default()
                    },
                    BorderRadius::all(Px(20.0)),
                    BorderColor(BUTTON_BORDER),
                    BackgroundColor(BUTTON_BACKGROUND),
                    children![(
                        Text::new("PULL ORB"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(BUTTON_TEXT),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(on_pull_orb);
        })),
    )
}

fn spawn_right_health(asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Right Health Panel"),
        Node {
            width: Vw(8.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Vw(1.0)),
            border: UiRect::all(Px(2.0)),
            row_gap: Px(8.0),
            ..default()
        },
        BorderRadius::all(Px(12.0)),
        BorderColor(HEALTH_RED.with_alpha(0.5)),
        BackgroundColor(HEALTH_BG),
        HealthDisplay,
        children![
            spawn_heart(true, asset_server),
            spawn_heart(true, asset_server),
            spawn_heart(true, asset_server),
            spawn_heart(false, asset_server),
            spawn_heart(false, asset_server),
        ],
    )
}

fn spawn_heart(filled: bool, asset_server: &Res<AssetServer>) -> impl Bundle {
    let image_path = if filled {
        "ui/Heart.png"
    } else {
        "ui/grey heart.png"
    };
    
    (
        ImageNode::new(asset_server.load(image_path)),
        Node {
            width: Vw(4.0),
            height: Vw(4.0),
            ..default()
        },
    )
}

fn spawn_bottom_controls(_asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Bottom Controls"),
        Node {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::End,
            padding: UiRect::all(Vw(1.0)),
            ..default()
        },
        children![
            spawn_action_buttons_panel(),
        ],
    )
}

fn spawn_action_buttons_panel() -> impl Bundle {
    (
        Name::new("Action Buttons Panel"),
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: Vw(2.0),
            ..default()
        },
        children![
            spawn_action_button("START GAME", on_start_game, BUTTON_BACKGROUND),
            spawn_action_button("CLAIM 500", on_claim_moonrocks, MOONROCK_COLOR.with_alpha(0.8)),
        ],
    )
}

fn spawn_action_button(
    text: &'static str,
    action: fn(Trigger<Pointer<Click>>, ResMut<DojoResourceV2>),
    color: Color
) -> impl Bundle {
    (
        Name::new(format!("{} Button", text)),
        Node::default(),
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Vw(2.5), Vw(1.2)),
                        border: UiRect::all(Px(2.0)),
                        ..default()
                    },
                    BorderRadius::all(Px(8.0)),
                    BorderColor(color.lighter(0.2)),
                    BackgroundColor(color),
                    children![(
                        Text::new(text),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(action);
        })),
    )
}


// Event handlers
fn on_claim_moonrocks(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    claim_moonrocks(&mut dojo);
}

fn on_start_game(_: Trigger<Pointer<Click>>, mut dojo: ResMut<DojoResourceV2>) {
    start_game(&mut dojo);
}

fn on_pull_orb(
    _: Trigger<Pointer<Click>>, 
    dojo: ResMut<DojoResourceV2>,
    orb_state: ResMut<orbs::OrbState>
) {
    orbs::handle_orb_pull(dojo, orb_state);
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

// Update systems
fn update_moonrocks_display(
    blockchain_state: Res<BlockchainState>,
    mut query: Query<&mut Text, With<MoonrocksDisplay>>,
) {
    if let Ok(mut text) = query.single_mut() {
        let amount = blockchain_state.get_moonrocks_amount();
        let new_text = format!("{}", amount);
        if text.0 != new_text {
            text.0 = new_text;
        }
    }
}

fn update_game_display(
    blockchain_state: Res<BlockchainState>,
    mut status_query: Query<&mut Text, (With<GameInfoDisplay>, Without<PointsDisplay>)>,
    mut level_query: Query<&mut Text, (With<LevelDisplay>, Without<GameInfoDisplay>, Without<PointsDisplay>)>,
) {
    if let Some(game) = blockchain_state.get_current_game() {
        // Update game status text
        if let Ok(mut text) = status_query.single_mut() {
            let new_status = match game.status {
                GameStatus::Active => {
                    if game.health == 0 {
                        "Game Over".to_string()
                    } else if game.points >= 10 {
                        "Victory!".to_string()
                    } else {
                        format!("Game #{}", game.game_id)
                    }
                },
                GameStatus::Completed => "Completed".to_string(),
            };
            if text.0 != new_status {
                text.0 = new_status;
            }
        }
        
        // Update level based on points
        if let Ok(mut text) = level_query.single_mut() {
            let level = calculate_level(game.points);
            let new_level = format!("LEVEL {}", level);
            if text.0 != new_level {
                text.0 = new_level;
            }
        }
    } else {
        // No current game - show default state
        if let Ok(mut text) = status_query.single_mut() {
            if text.0 != "Ready to Play" {
                text.0 = "Ready to Play".to_string();
            }
        }
        if let Ok(mut text) = level_query.single_mut() {
            if text.0 != "LEVEL 1" {
                text.0 = "LEVEL 1".to_string();
            }
        }
    }
}

fn update_points_display(
    blockchain_state: Res<BlockchainState>,
    mut query: Query<&mut Text, With<PointsDisplay>>,
) {
    if let Ok(mut text) = query.single_mut() {
        let points = blockchain_state.get_current_game()
            .map_or(0, |game| game.points);
        let new_text = format!("{}", points);
        if text.0 != new_text {
            text.0 = new_text;
        }
    }
}

fn update_health_display(
    blockchain_state: Res<BlockchainState>,
    mut heart_query: Query<&mut ImageNode, Without<HealthDisplay>>,
    health_query: Query<&Children, With<HealthDisplay>>,
    asset_server: Res<AssetServer>,
) {
    if let Ok(children) = health_query.single() {
        let health = blockchain_state.get_current_game()
            .map_or(3, |game| game.health) as usize; // Default to 3 hearts when no game
        
        // Update heart images based on health
        for (i, child) in children.iter().enumerate() {
            if let Ok(mut image) = heart_query.get_mut(child) {
                let image_path = if i < health {
                    "ui/Heart.png"
                } else {
                    "ui/grey heart.png"
                };
                *image = ImageNode::new(asset_server.load(image_path));
            }
        }
    }
}

fn calculate_level(points: u32) -> u32 {
    match points {
        0..=11 => 1,
        12..=17 => 2,
        18..=27 => 3,
        28..=43 => 4,
        44..=65 => 5,
        66..=93 => 6,
        94..=129 => 7,
        _ => 8,
    }
}

fn cleanup_ui(
    mut commands: Commands,
    query: Query<Entity, With<StarknetUI>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}