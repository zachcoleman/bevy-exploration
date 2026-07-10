//! Everything rendering-related, added only when running with a window. It
//! attaches meshes to the logical entities `game.rs` spawns and draws the aim
//! indicators, so the game logic itself stays headless-safe.

use crate::assets;
use crate::camera::CameraPlayerPlugin;
use crate::config::{GameConfig, GameStatus, Score};
use crate::enemy::{Enemy, Health};
use crate::grid;
use crate::map;
use crate::prefabs::{self, Prefabs};
use crate::projectile::Projectile;
use crate::tower::Tower;
use bevy::prelude::*;

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb(0., 0., 0.)))
            // Even ambient so vertical faces read the same from every camera
            // angle, but kept modest so it doesn't wash out the colors. The
            // straight-down directional adds gentle form on the tops.
            .insert_resource(GlobalAmbientLight {
                brightness: 1200.0,
                color: Color::srgb(1., 1., 1.),
                ..default()
            })
            .add_plugins(CameraPlayerPlugin)
            .add_systems(PreStartup, assets::asset_loading)
            .add_systems(
                Startup,
                (
                    prefabs::setup_prefabs,
                    map::spawn_basic_scene,
                    grid::spawn_grid,
                    spawn_goal,
                    spawn_hud,
                ),
            )
            .add_systems(
                Update,
                (
                    attach_tower_visuals,
                    attach_enemy_visuals,
                    attach_projectile_visuals,
                    dim_damaged_enemies,
                    update_goal_color,
                    update_hud,
                    draw_aim_indicators,
                ),
            );
    }
}

/// Marker for the on-screen HUD text.
#[derive(Component)]
struct HudText;

fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.9, 0.9)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(12.0),
            left: Val::Px(12.0),
            ..default()
        },
        HudText,
    ));
}

/// Update the HUD each frame; the timer freezes once the run is lost (score
/// components already stop updating).
fn update_hud(
    time: Res<Time>,
    score: Res<Score>,
    status: Res<GameStatus>,
    mut frozen_time: Local<f32>,
    mut query: Query<&mut Text, With<HudText>>,
) {
    if *status == GameStatus::Playing {
        *frozen_time = time.elapsed_secs();
    }
    let Ok(mut text) = query.single_mut() else {
        return;
    };
    let suffix = if *status == GameStatus::Lost {
        "   —   LOST"
    } else {
        ""
    };
    text.0 = format!(
        "Time {:.1}s    Wave {}    Score {}    Shots {}{}",
        *frozen_time, score.waves, score.score, score.shots, suffix,
    );
}

/// Marker for the goal cube at the center.
#[derive(Component)]
struct Goal;

fn goal_color(status: GameStatus) -> Color {
    match status {
        GameStatus::Playing => Color::srgb(0.1, 0.75, 0.2), // green
        GameStatus::Lost => Color::srgb(0.85, 0.1, 0.1),    // red
    }
}

/// The objective: a cube on the center hex, green while defended.
fn spawn_goal(
    mut commands: Commands,
    config: Res<GameConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let edge = config.goal_radius * 0.75;
    let goal = config.goal();
    // Rest the cube on the ground centered over the goal's hex, so it reads as
    // sitting on the center tile rather than floating above it.
    let position = Vec3::new(goal.x, edge * 0.5, goal.z);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(edge, edge, edge))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: goal_color(GameStatus::Playing),
            ..default()
        })),
        Transform::from_translation(position),
        Goal,
        Name::new("Goal"),
    ));
}

/// Flip the goal cube red the moment the run is lost.
fn update_goal_color(
    status: Res<GameStatus>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<&MeshMaterial3d<StandardMaterial>, With<Goal>>,
) {
    if !status.is_changed() {
        return;
    }
    for material in &query {
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = goal_color(*status);
        }
    }
}

/// Base enemy color (RGB); alpha is driven by health for the dimming effect.
const ENEMY_RGB: (f32, f32, f32) = (0.8, 0.15, 0.15);

fn attach_tower_visuals(
    mut commands: Commands,
    prefabs: Res<Prefabs>,
    query: Query<Entity, Added<Tower>>,
) {
    for entity in &query {
        commands.entity(entity).insert((
            Mesh3d(prefabs.tower_mesh.clone()),
            MeshMaterial3d(prefabs.tower_material.clone()),
        ));
    }
}

fn attach_enemy_visuals(
    mut commands: Commands,
    prefabs: Res<Prefabs>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<Entity, Added<Enemy>>,
) {
    let (r, g, b) = ENEMY_RGB;
    for entity in &query {
        // Each enemy owns its material so it can dim independently.
        let material = materials.add(StandardMaterial {
            base_color: Color::srgba(r, g, b, 1.0),
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.entity(entity).insert((
            Mesh3d(prefabs.enemy_mesh.clone()),
            MeshMaterial3d(material),
        ));
    }
}

/// Fade an enemy toward transparent as it loses health: fully opaque at full
/// health, dimmer with each hit (matching the original feel).
fn dim_damaged_enemies(
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<(&Health, &MeshMaterial3d<StandardMaterial>), Changed<Health>>,
) {
    let (r, g, b) = ENEMY_RGB;
    for (health, material) in &query {
        if let Some(mut material) = materials.get_mut(&material.0) {
            let alpha = health.hits_remaining as f32 / (2.0 * health.max_hits as f32) + 0.5;
            material.base_color = Color::srgba(r, g, b, alpha);
        }
    }
}

fn attach_projectile_visuals(
    mut commands: Commands,
    prefabs: Res<Prefabs>,
    query: Query<Entity, Added<Projectile>>,
) {
    for entity in &query {
        commands.entity(entity).insert((
            Mesh3d(prefabs.projectile_mesh.clone()),
            MeshMaterial3d(prefabs.projectile_material.clone()),
        ));
    }
}

/// Draw the aim line poking out of each tower's sphere; green when ready to
/// fire, amber while on cooldown.
fn draw_aim_indicators(
    config: Res<GameConfig>,
    mut gizmos: Gizmos,
    towers: Query<(&Tower, &Transform)>,
) {
    let fire_offset = Vec3::Y * config.tower_fire_height;
    for (tower, transform) in &towers {
        let fire_point = transform.translation + fire_offset;
        let end = fire_point + tower.aim_dir * 3.0;
        let color = if tower.cooldown <= 0.0 {
            Color::srgb(0.4, 1.0, 0.4)
        } else {
            Color::srgb(1.0, 0.55, 0.2)
        };
        gizmos.line(fire_point, end, color);
    }
}
