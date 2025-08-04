//! 3D starfield background system inspired by web_moonbag

use bevy::prelude::*;
use crate::screens::Screen;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Starknet), spawn_background);
    app.add_systems(OnExit(Screen::Starknet), cleanup_background);
    app.add_systems(Update, rotate_background.run_if(in_state(Screen::Starknet)));
}

#[derive(Component)]
struct StarfieldBackground;

#[derive(Component)]
struct BackgroundCamera;

fn spawn_background(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
) {
    // Spawn 3D camera for background
    commands.spawn((
        Name::new("Background Camera"),
        Camera3d::default(),
        Transform::from_translation(Vec3::new(0.0, 0.0, 5.0))
            .looking_at(Vec3::ZERO, Vec3::Y),
        BackgroundCamera,
        StateScoped(Screen::Starknet),
    ));

    // Spawn starfield background mesh
    commands.spawn((
        Name::new("Starfield Background"),
        Mesh3d(meshes.add(Rectangle::new(20.0, 20.0))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(asset_server.load("images/starbg.png")),
            unlit: true, // No lighting calculations for background
            ..default()
        })),
        Transform::from_translation(Vec3::new(0.0, 0.0, -5.0)),
        StarfieldBackground,
        StateScoped(Screen::Starknet),
    ));

    // Add directional light for depth
    commands.spawn((
        Name::new("Background Light"),
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.8),
            illuminance: 1000.0,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.5, -0.5, 0.0)),
        StateScoped(Screen::Starknet),
    ));

    // Add ambient light
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.4, 0.4, 0.5),
        brightness: 200.0,
        affects_lightmapped_meshes: false,
    });
}

fn rotate_background(
    time: Res<Time>,
    mut query: Query<&mut Transform, With<StarfieldBackground>>,
) {
    for mut transform in query.iter_mut() {
        // Slow rotation for subtle movement
        transform.rotation *= Quat::from_rotation_z(0.05 * time.delta_secs());
    }
}

fn cleanup_background(
    mut commands: Commands,
    background_query: Query<Entity, With<StarfieldBackground>>,
    camera_query: Query<Entity, With<BackgroundCamera>>,
) {
    // Cleanup background entities
    for entity in background_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // Cleanup background camera
    for entity in camera_query.iter() {
        commands.entity(entity).despawn();
    }
    
    // Reset ambient light
    commands.insert_resource(AmbientLight::default());
}