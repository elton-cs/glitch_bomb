//! The Starknet game mode screen with Dojo contract interactions.

use bevy::{prelude::*, ui::Val::*, picking::Pickable, ecs::spawn::SpawnWith};
use dojo_bevy_plugin::DojoResourceV2;

use crate::{
    dojo_plugin::{claim_moonrocks, start_game, MoonrocksUpdatedEvent, GameUpdatedEvent, GameCounterUpdatedEvent, GameStatus},
    orbs,
    screens::Screen,
    theme::palette::*,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Starknet), (spawn_ui, spawn_game_display));
    app.add_systems(OnExit(Screen::Starknet), cleanup_starknet_ui);
    
    app.add_systems(
        Update,
        (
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
struct MoonrocksDisplay;

#[derive(Component)]
struct GameDisplay;

#[derive(Component)]
struct PlayerDisplay;

#[derive(Component)]
struct GameCounterDisplay;

#[derive(Component)]
struct StatusIndicator;

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Name::new("Starknet UI Root"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(Color::srgb(0.02, 0.02, 0.03)),
        StarknetUI,
        StateScoped(Screen::Starknet),
        children![
            spawn_header_bar(),
            spawn_main_content(),
            spawn_action_bar(),
        ],
    ));
}

fn spawn_header_bar() -> impl Bundle {
    (
        Name::new("Header Bar"),
        Node {
            width: Percent(100.0),
            height: Px(60.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::horizontal(Px(16.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.98)),
        ZIndex(10),
        children![
            spawn_back_icon(),
            spawn_title(),
            spawn_network_status(),
        ],
    )
}

fn spawn_back_icon() -> impl Bundle {
    (
        Name::new("Back Button Container"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Px(40.0),
                        height: Px(40.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Px(8.0)),
                    BackgroundColor(Color::NONE),
                    children![(
                        Text::new("←"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(LABEL_TEXT),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(back_to_menu);
        })),
    )
}

fn spawn_title() -> impl Bundle {
    (
        Name::new("Starknet Title"),
        Text::new("Starknet Mode"),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextColor(HEADER_TEXT),
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_network_status() -> impl Bundle {
    (
        Name::new("Network Status"),
        Node {
            padding: UiRect::axes(Px(8.0), Px(4.0)),
            border: UiRect::all(Px(1.0)),
            ..default()
        },
        BorderRadius::all(Px(12.0)),
        BorderColor(Color::srgb(0.2, 0.8, 0.4)),
        BackgroundColor(Color::srgba(0.1, 0.4, 0.2, 0.3)),
        StatusIndicator,
        children![
            (
                Text::new("● Connected"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.4, 0.9, 0.5)),
            )
        ],
    )
}

fn spawn_main_content() -> impl Bundle {
    (
        Name::new("Main Content"),
        Node {
            width: Percent(100.0),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Px(16.0)),
            row_gap: Px(16.0),
            overflow: Overflow::scroll_y(),
            ..default()
        },
        children![
            spawn_stats_row(),
            spawn_game_area(),
            spawn_orb_actions(),
        ],
    )
}

fn spawn_stats_row() -> impl Bundle {
    (
        Name::new("Stats Row"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Px(12.0),
            ..default()
        },
        children![
            spawn_stat_card("🌙 Moonrocks", "0", Color::srgb(0.9, 0.7, 0.3), true),
            spawn_stat_card("🎮 Game", "Idle", Color::srgb(0.3, 0.7, 0.9), false),
        ],
    )
}

fn spawn_stat_card(title: &'static str, value: &'static str, accent_color: Color, is_moonrocks: bool) -> impl Bundle {
    (
        Name::new(format!("{} Card", title)),
        Node {
            flex_basis: Percent(50.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Px(16.0)),
            row_gap: Px(8.0),
            ..default()
        },
        BorderRadius::all(Px(12.0)),
        BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.9)),
        children![
            (
                Text::new(title),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.7, 0.7, 0.7, 0.8)),
            ),
            spawn_stat_value(value, accent_color, is_moonrocks),
        ],
    )
}

fn spawn_stat_value(value: &'static str, accent_color: Color, is_moonrocks: bool) -> impl Bundle {
    (
        Node::default(),
        Children::spawn(SpawnWith(move |parent: &mut ChildSpawner| {
            if is_moonrocks {
                parent.spawn((
                    MoonrocksDisplay,
                    Text::new(value),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(accent_color),
                ));
            } else {
                parent.spawn((
                    GameDisplay,
                    Text::new(value),
                    TextFont {
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(accent_color),
                ));
            }
        })),
    )
}


fn spawn_game_area() -> impl Bundle {
    (
        Name::new("Game Area"),
        Node {
            width: Percent(100.0),
            flex_grow: 1.0,
            min_height: Px(300.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(20.0)),
            ..default()
        },
        BorderRadius::all(Px(16.0)),
        BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.6)),
        children![
            spawn_game_visualization(),
        ],
    )
}

fn spawn_game_visualization() -> impl Bundle {
    (
        Name::new("Game Visualization"),
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Px(20.0),
            ..default()
        },
        children![
            (
                Text::new("🎮"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::srgba(0.5, 0.5, 0.6, 0.8)),
            ),
            (
                Text::new("Game Area"),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(LABEL_TEXT),
            ),
            (
                Text::new("Orb interactions will appear here"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgba(0.6, 0.6, 0.6, 0.7)),
            ),
        ],
    )
}

fn spawn_orb_actions() -> impl Bundle {
    (
        Name::new("Orb Actions"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(12.0),
            ..default()
        },
        children![
            spawn_action_header(),
            spawn_primary_actions(),
        ],
    )
}

fn spawn_action_header() -> impl Bundle {
    (
        Name::new("Action Header"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::bottom(Px(8.0)),
            ..default()
        },
        children![
            (
                Text::new("Quick Actions"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(LABEL_TEXT),
            ),
            (
                GameCounterDisplay,
                Text::new("Total Games: 0"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgba(0.6, 0.6, 0.6, 0.7)),
            ),
        ],
    )
}

fn spawn_primary_actions() -> impl Bundle {
    (
        Name::new("Primary Actions"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(10.0),
            ..default()
        },
        children![
            spawn_start_game_button(),
            spawn_pull_orb_button(),
        ],
    )
}

fn spawn_start_game_button() -> impl Bundle {
    (
        Name::new("Start Game Button Container"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Percent(100.0),
                        height: Px(56.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Px(12.0)),
                    BackgroundColor(BUTTON_BACKGROUND),
                    children![(
                        Text::new("🎮 Start Game • 10 🌙"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(on_start_game);
        })),
    )
}

fn spawn_pull_orb_button() -> impl Bundle {
    (
        Name::new("Pull Orb Button Container"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Percent(100.0),
                        height: Px(56.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Px(12.0)),
                    BackgroundColor(Color::srgb(0.5, 0.3, 0.7)),
                    children![(
                        Text::new("🎲 Pull Orb"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(on_pull_orb);
        })),
    )
}



fn spawn_action_bar() -> impl Bundle {
    (
        Name::new("Action Bar"),
        Node {
            width: Percent(100.0),
            height: Px(72.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(16.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.08, 0.12, 0.98)),
        ZIndex(10),
        children![
            spawn_claim_button(),
        ],
    )
}

fn spawn_claim_button() -> impl Bundle {
    (
        Name::new("Claim Button Container"),
        Node::default(),
        Children::spawn(SpawnWith(|parent: &mut ChildSpawner| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Percent(100.0),
                        max_width: Px(300.0),
                        height: Px(48.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BorderRadius::all(Px(24.0)),
                    BackgroundColor(Color::srgb(0.9, 0.7, 0.3)),
                    children![(
                        Text::new("🌙 Claim 500 Moonrocks"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.1, 0.08, 0.02)),
                        Pickable::IGNORE,
                    )],
                ))
                .observe(on_claim_moonrocks);
        })),
    )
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
        Pickable::IGNORE, // Ignore all picking events so clicks pass through
    ));
}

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
    mut query: Query<&mut Text, With<GameDisplay>>,
) {
    for event in ev_game.read() {
        if let Ok(mut text) = query.single_mut() {
            let status_text = match event.0.status {
                GameStatus::Active => {
                    if event.0.points >= 10 {
                        "Won! 🏆"
                    } else if event.0.health == 0 {
                        "Lost 💀"
                    } else {
                        &format!("❤️{} ⭐{}/10", event.0.health, event.0.points)
                    }
                },
                GameStatus::Completed => {
                    if event.0.points >= 10 {
                        "Victory! 🏆"
                    } else {
                        "Game Over"
                    }
                }
            };
            
            text.0 = status_text.to_string();
        }
    }
}

fn update_game_counter_display(
    mut ev_game_counter: EventReader<GameCounterUpdatedEvent>,
    mut query: Query<&mut Text, With<GameCounterDisplay>>,
) {
    for event in ev_game_counter.read() {
        if let Ok(mut text) = query.single_mut() {
            text.0 = format!("Total Games: {}", event.0.count);
        }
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