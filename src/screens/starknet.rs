//! The Starknet game mode screen with Dojo contract interactions.

use bevy::{prelude::*, ui::Val::*, picking::Pickable};
use dojo_bevy_plugin::DojoResourceV2;

use crate::{
    dojo_plugin::{claim_moonrocks, start_game, MoonrocksUpdatedEvent, GameUpdatedEvent, GameCounterUpdatedEvent, GameStatus},
    orbs,
    screens::Screen,
    theme::widget,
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

fn spawn_ui(mut commands: Commands) {
    commands.spawn((
        Name::new("Starknet UI Root"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        StarknetUI,
        StateScoped(Screen::Starknet),
        children![
            spawn_header_bar(),
            spawn_main_content(),
            spawn_footer_bar(),
        ],
    ));
}

fn spawn_header_bar() -> impl Bundle {
    (
        Name::new("Header Bar"),
        Node {
            width: Percent(100.0),
            height: Px(80.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(20.0)),
            border: UiRect::bottom(Px(2.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.3, 0.3, 0.3)),
        BackgroundColor(Color::srgba(0.05, 0.05, 0.05, 0.95)),
        children![
            spawn_title(),
        ],
    )
}

fn spawn_title() -> impl Bundle {
    (
        Name::new("Starknet Title"),
        Text::new("Starknet Game Mode"),
        TextFont {
            font_size: 36.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
    )
}

fn spawn_main_content() -> impl Bundle {
    (
        Name::new("Main Content"),
        Node {
            width: Percent(100.0),
            height: Percent(100.0), // flex: 1 equivalent
            flex_direction: FlexDirection::Row,
            ..default()
        },
        children![
            spawn_game_info_sidebar(),
            spawn_game_area(),
            spawn_control_sidebar(),
        ],
    )
}

fn spawn_game_info_sidebar() -> impl Bundle {
    (
        Name::new("Game Info Sidebar"),
        Node {
            width: Px(300.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Px(20.0)),
            border: UiRect::right(Px(2.0)),
            row_gap: Px(20.0),
            ..default()
        },
        BorderColor(Color::srgb(0.3, 0.3, 0.3)),
        BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.95)),
        children![
            spawn_stats_section(),
        ],
    )
}

fn spawn_stats_section() -> impl Bundle {
    (
        Name::new("Stats Section"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(15.0),
            ..default()
        },
        children![
            spawn_section_header("Game Status"),
            spawn_moonrocks_info(),
            spawn_game_info(),
        ],
    )
}

fn spawn_section_header(text: &'static str) -> impl Bundle {
    (
        Name::new("Section Header"),
        Text::new(text),
        TextFont {
            font_size: 20.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Left),
        Node {
            width: Percent(100.0),
            padding: UiRect::bottom(Px(5.0)),
            border: UiRect::bottom(Px(1.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.4, 0.4, 0.4)),
    )
}

fn spawn_game_area() -> impl Bundle {
    (
        Name::new("Game Area"),
        Node {
            width: Percent(100.0), // flex: 1 - takes remaining space
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(Px(40.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.02, 0.02, 0.5)),
        children![
            spawn_game_visualization(),
        ],
    )
}

fn spawn_game_visualization() -> impl Bundle {
    (
        Name::new("Game Visualization"),
        Text::new("🎮 Game View\n\nOrb interactions and\ngame state will be\nvisualized here"),
        TextFont {
            font_size: 24.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Center),
        Node {
            padding: UiRect::all(Px(30.0)),
            border: UiRect::all(Px(2.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.4, 0.4, 0.4)),
        BackgroundColor(Color::srgba(0.1, 0.1, 0.1, 0.7)),
    )
}

fn spawn_control_sidebar() -> impl Bundle {
    (
        Name::new("Control Sidebar"),
        Node {
            width: Px(300.0),
            height: Percent(100.0),
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(Px(20.0)),
            border: UiRect::left(Px(2.0)),
            row_gap: Px(20.0),
            ..default()
        },
        BorderColor(Color::srgb(0.3, 0.3, 0.3)),
        BackgroundColor(Color::srgba(0.08, 0.08, 0.08, 0.95)),
        children![
            spawn_control_section(),
        ],
    )
}

fn spawn_control_section() -> impl Bundle {
    (
        Name::new("Control Section"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(15.0),
            ..default()
        },
        children![
            spawn_section_header("Actions"),
            spawn_action_buttons(),
        ],
    )
}

fn spawn_action_buttons() -> impl Bundle {
    (
        Name::new("Action Buttons"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(10.0),
            ..default()
        },
        children![
            spawn_claim_moonrocks_button(),
            spawn_game_buttons(),
        ],
    )
}


fn spawn_moonrocks_info() -> impl Bundle {
    (
        Name::new("Moonrocks Info"),
        Node {
            width: Percent(100.0),
            padding: UiRect::all(Px(10.0)),
            border: UiRect::all(Px(1.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.6, 0.4, 0.2)),
        BackgroundColor(Color::srgba(0.15, 0.1, 0.05, 0.9)),
        MoonrocksDisplay,
        Text::new("🌙 0"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Left),
    )
}

fn spawn_game_info() -> impl Bundle {
    (
        Name::new("Game Info"),
        Node {
            width: Percent(100.0),
            padding: UiRect::all(Px(10.0)),
            border: UiRect::all(Px(1.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.2, 0.4, 0.6)),
        BackgroundColor(Color::srgba(0.05, 0.1, 0.15, 0.9)),
        GameDisplay,
        Text::new("🎮 Not started"),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextLayout::new_with_justify(JustifyText::Left),
    )
}



fn spawn_claim_moonrocks_button() -> impl Bundle {
    (
        Name::new("Claim Moonrocks Button Container"),
        Node {
            width: Percent(100.0),
            ..default()
        },
        children![
            widget::button("Claim 500 🌙", on_claim_moonrocks),
        ],
    )
}

fn spawn_game_buttons() -> impl Bundle {
    (
        Name::new("Game Buttons Container"),
        Node {
            width: Percent(100.0),
            flex_direction: FlexDirection::Column,
            row_gap: Px(10.0),
            ..default()
        },
        children![
            widget::button("Start Game (10 🌙)", on_start_game),
            widget::button("Pull Orb", on_pull_orb),
        ],
    )
}



fn spawn_footer_bar() -> impl Bundle {
    (
        Name::new("Footer Bar"),
        Node {
            width: Percent(100.0),
            height: Px(60.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::all(Px(20.0)),
            border: UiRect::top(Px(2.0)),
            ..default()
        },
        BorderColor(Color::srgb(0.3, 0.3, 0.3)),
        BackgroundColor(Color::srgba(0.05, 0.05, 0.05, 0.95)),
        children![
            spawn_back_button(),
            spawn_help_text(),
        ],
    )
}

fn spawn_back_button() -> impl Bundle {
    widget::button("← Back to Main Menu", back_to_menu)
}

fn spawn_help_text() -> impl Bundle {
    (
        Name::new("Help Text"),
        Text::new("Press ESC to return to menu"),
        TextFont {
            font_size: 14.0,
            ..default()
        },
        TextColor(Color::srgba(0.7, 0.7, 0.7, 0.8)),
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
            text.0 = format!("🌙 {}", event.0.amount);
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
                        " (WIN!)"
                    } else if event.0.health == 0 {
                        " (LOST)"
                    } else {
                        ""
                    }
                },
                GameStatus::Completed => {
                    if event.0.points >= 10 {
                        " (WON! 🏆)"
                    } else {
                        " (GAME OVER)"
                    }
                }
            };
            
            text.0 = format!(
                "🎮 Game #{}: ❤️{} | ⭐{}/10{}", 
                event.0.game_id, 
                event.0.health, 
                event.0.points,
                status_text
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