//! Static hex-tile ground, purely decorative — gives the field a sense of scale.

use crate::assets::GameAssets;
use crate::hex::hex_center;
use bevy::prelude::*;

pub fn spawn_grid(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.1, 0.1, 0.1),
        ..default()
    });
    let n = 10;
    for col in -n..=n {
        for row in -n..=n {
            commands.spawn((
                Mesh3d(assets.hexagon_mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(hex_center(col, row)),
                Name::new("Cell"),
            ));
        }
    }
}
