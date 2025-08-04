//! The Starknet game mode screen with web_moonbag-inspired UI.

use bevy::{prelude::*, ui::Val::*, picking::Pickable, ecs::spawn::SpawnWith};
use dojo_bevy_plugin::DojoResourceV2;

use crate::{
    dojo_plugin::{claim_moonrocks, start_game, MoonrocksUpdatedEvent, GameUpdatedEvent, GameStatus},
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

#[derive(Component)]
struct PlayerAddressDisplay;

fn spawn_ui(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Main UI Container
    commands.spawn((
        Name::new("Starknet UI Root"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0),
            position_type: PositionType::Absolute,
            ..default()
        },
        BackgroundColor(SPACE_BACKGROUND),
        StarknetUI,
        StateScoped(Screen::Starknet),
        children![
            spawn_top_bar(),
            spawn_central_game_display(),
            spawn_bottom_left_resources(&asset_server),
            spawn_bottom_right_actions(),
            spawn_health_display(&asset_server),
            spawn_escape_button(),
        ],
    ));
}

fn spawn_top_bar() -> impl Bundle {
    (
        Name::new("Top Bar"),
        Node {
            position_type: PositionType::Absolute,
            top: Px(20.0),
            width: Percent(100.0),
            height: Px(50.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Px(20.0),
            ..default()
        },
        children![
            spawn_player_nav_button("< PREV", false),
            spawn_player_info(),
            spawn_player_nav_button("NEXT >", true),
            spawn_level_indicator(),
        ],
    )
}

fn spawn_player_nav_button(text: &'static str, is_next: bool) -> impl Bundle {
    (
        Name::new(format!("Player Nav {}", if is_next { "Next" } else { "Prev" })),
        Node::default(),
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        padding: UiRect::axes(Px(15.0), Px(8.0)),
                        border: UiRect::all(Px(2.0)),
                        ..default()
                    },
                    BorderRadius::all(Px(4.0)),
                    BorderColor(BUTTON_BORDER),
                    BackgroundColor(BUTTON_BACKGROUND),
                    children![(
                        Text::new(text),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(BUTTON_TEXT),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(move |_: Trigger<Pointer<Click>>| {
                    info!("Player navigation: {}", if is_next { "next" } else { "prev" });
                });
        })),
    )
}

fn spawn_player_info() -> impl Bundle {
    (
        Name::new("Player Info"),
        Node {
            padding: UiRect::axes(Px(20.0), Px(10.0)),
            border: UiRect::all(Px(1.0)),
            ..default()
        },
        BorderRadius::all(Px(8.0)),
        BorderColor(CYAN_ACCENT.with_alpha(0.5)),
        BackgroundColor(Color::srgba(0.05, 0.05, 0.1, 0.8)),
        PlayerAddressDisplay,
        Text::new("0x1234...5678"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(SPACE_HEADER_TEXT),
    )
}

fn spawn_level_indicator() -> impl Bundle {
    (
        Name::new("Level Indicator"),
        Node {
            position_type: PositionType::Absolute,
            right: Px(20.0),
            padding: UiRect::all(Px(10.0)),
            ..default()
        },
        LevelDisplay,
        Text::new("LEVEL 1"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(CYAN_ACCENT),
    )
}

fn spawn_central_game_display() -> impl Bundle {
    (
        Name::new("Central Game Display"),
        Node {
            position_type: PositionType::Absolute,
            left: Percent(50.0),
            top: Percent(50.0),
            width: Px(300.0),
            height: Px(300.0),
            margin: UiRect {
                left: Px(-150.0),
                top: Px(-150.0),
                ..default()
            },
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Px(3.0)),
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
            font_size: 120.0,
            ..default()
        },
        TextColor(SPACE_HEADER_TEXT),
        Node {
            margin: UiRect::bottom(Px(20.0)),
            ..default()
        },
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
        Node {
            margin: UiRect::bottom(Px(30.0)),
            ..default()
        },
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
                        padding: UiRect::axes(Px(30.0), Px(12.0)),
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

fn spawn_bottom_left_resources(asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Bottom Left Resources"),
        Node {
            position_type: PositionType::Absolute,
            left: Px(20.0),
            bottom: Px(20.0),
            width: Px(232.0), // Adjusted to match asset aspect ratio
            height: Px(98.0), // Adjusted to match asset aspect ratio
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        ImageNode::new(asset_server.load("ui/Moon Rock supply.png")),
        children![
            spawn_moonrocks_overlay(),
        ],
    )
}

fn spawn_moonrocks_overlay() -> impl Bundle {
    (
        Name::new("Moonrocks Overlay"),
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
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

fn spawn_bottom_right_actions() -> impl Bundle {
    (
        Name::new("Bottom Right Actions"),
        Node {
            position_type: PositionType::Absolute,
            right: Px(20.0),
            bottom: Px(20.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(10.0),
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
                        padding: UiRect::axes(Px(25.0), Px(12.0)),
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

fn spawn_health_display(asset_server: &Res<AssetServer>) -> impl Bundle {
    (
        Name::new("Health Display"),
        Node {
            position_type: PositionType::Absolute,
            right: Px(20.0),
            top: Percent(50.0),
            margin: UiRect::top(Px(-75.0)),
            width: Px(60.0),
            height: Px(150.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(10.0)),
            border: UiRect::all(Px(2.0)),
            row_gap: Px(5.0),
            ..default()
        },
        BorderRadius::all(Px(8.0)),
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
            width: Px(32.0),
            height: Px(32.0),
            ..default()
        },
    )
}

fn spawn_escape_button() -> impl Bundle {
    (
        Name::new("Escape Button"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        position_type: PositionType::Absolute,
                        top: Px(20.0),
                        left: Px(20.0),
                        width: Px(40.0),
                        height: Px(40.0),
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
                            font_size: 14.0,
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
    mut ev_moonrocks: EventReader<MoonrocksUpdatedEvent>,
    mut query: Query<&mut Text, With<MoonrocksDisplay>>,
) {
    for event in ev_moonrocks.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("{}", event.0.amount);
        }
    }
}

fn update_game_display(
    mut ev_game: EventReader<GameUpdatedEvent>,
    mut status_query: Query<&mut Text, (With<GameInfoDisplay>, Without<PointsDisplay>)>,
    mut level_query: Query<&mut Text, (With<LevelDisplay>, Without<GameInfoDisplay>, Without<PointsDisplay>)>,
) {
    for event in ev_game.read() {
        // Update game status text
        if let Ok(mut text) = status_query.single_mut() {
            text.0 = match event.0.status {
                GameStatus::Active => {
                    if event.0.health == 0 {
                        "Game Over".to_string()
                    } else if event.0.points >= 10 {
                        "Victory!".to_string()
                    } else {
                        format!("Game #{}", event.0.game_id)
                    }
                },
                GameStatus::Completed => "Completed".to_string(),
            };
        }
        
        // Update level based on points
        if let Ok(mut text) = level_query.single_mut() {
            let level = calculate_level(event.0.points);
            text.0 = format!("LEVEL {}", level);
        }
    }
}

fn update_points_display(
    mut ev_game: EventReader<GameUpdatedEvent>,
    mut query: Query<&mut Text, With<PointsDisplay>>,
) {
    for event in ev_game.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("{}", event.0.points);
        }
    }
}

fn update_health_display(
    mut ev_game: EventReader<GameUpdatedEvent>,
    mut heart_query: Query<&mut ImageNode, Without<HealthDisplay>>,
    health_query: Query<&Children, With<HealthDisplay>>,
    asset_server: Res<AssetServer>,
) {
    for event in ev_game.read() {
        if let Ok(children) = health_query.single() {
            let health = event.0.health as usize;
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