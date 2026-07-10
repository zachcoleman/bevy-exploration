//! Prebuilt mesh/material handles for entities, used only when rendering.

use crate::assets::GameAssets;
use crate::config::GameConfig;
use bevy::prelude::*;

/// Shared render handles so visual-attach systems just clone them.
#[derive(Resource)]
pub struct Prefabs {
    pub tower_mesh: Handle<Mesh>,
    pub tower_material: Handle<StandardMaterial>,
    // Enemies get a per-entity material (created on attach) so each can dim
    // independently as it is hit.
    pub enemy_mesh: Handle<Mesh>,
    pub projectile_mesh: Handle<Mesh>,
    pub projectile_material: Handle<StandardMaterial>,
}

/// Build the shared handles once at startup (rendering only).
pub fn setup_prefabs(
    mut commands: Commands,
    config: Res<GameConfig>,
    assets: Res<GameAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let edge = config.enemy_half * 2.0;
    commands.insert_resource(Prefabs {
        tower_mesh: assets.tower_mesh.clone(),
        tower_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.0, 0.5, 0.5),
            ..default()
        }),
        enemy_mesh: meshes.add(Cuboid::new(edge, edge, edge)),
        projectile_mesh: meshes.add(Sphere::new(config.bullet_radius)),
        projectile_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.85, 0.2),
            emissive: LinearRgba::new(1.0, 0.7, 0.1, 1.0),
            ..default()
        }),
    });
}
