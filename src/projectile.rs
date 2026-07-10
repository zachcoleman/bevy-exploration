//! Projectiles fired by towers: travel along their launch velocity, cull when
//! they leave the field, and clear an enemy once its hits are spent. Pure
//! logic — visuals attached in `visuals.rs`.

use crate::config::{GameConfig, GameStatus, Score};
use crate::enemy::{Enemy, Health};
use bevy::prelude::*;
use std::collections::HashSet;

/// A tower projectile, moving in a straight line.
#[derive(Component)]
pub struct Projectile {
    pub velocity: Vec3,
}

pub fn move_projectiles(
    time: Res<Time>,
    status: Res<GameStatus>,
    config: Res<GameConfig>,
    mut commands: Commands,
    mut query: Query<(Entity, &Projectile, &mut Transform)>,
) {
    if *status != GameStatus::Playing {
        return;
    }
    let dt = time.delta_secs();
    let cull_sq = {
        let c = config.spawn_radius + 6.0;
        c * c
    };
    for (entity, projectile, mut transform) in &mut query {
        transform.translation += projectile.velocity * dt;
        if transform.translation.length_squared() > cull_sq {
            commands.entity(entity).despawn();
        }
    }
}

pub fn resolve_hits(
    config: Res<GameConfig>,
    mut commands: Commands,
    mut score: ResMut<Score>,
    projectiles: Query<(Entity, &Transform), With<Projectile>>,
    mut enemies: Query<(Entity, &Transform, &mut Health), With<Enemy>>,
) {
    let hit = config.bullet_radius + config.enemy_radius;
    let hit_sq = hit * hit;

    let mut spent_projectiles: HashSet<Entity> = HashSet::new();
    let mut cleared_enemies: HashSet<Entity> = HashSet::new();

    for (pe, pt) in &projectiles {
        // Each projectile is consumed by the first active enemy it overlaps,
        // taking one hit off its remaining hits; the enemy clears only at zero.
        for (ee, et, mut health) in &mut enemies {
            if cleared_enemies.contains(&ee) {
                continue;
            }
            if (pt.translation - et.translation).length_squared() <= hit_sq {
                spent_projectiles.insert(pe);
                health.hits_remaining = health.hits_remaining.saturating_sub(1);
                if health.hits_remaining == 0 {
                    cleared_enemies.insert(ee);
                    score.score += 1;
                }
                break;
            }
        }
    }

    for entity in spent_projectiles.into_iter().chain(cleared_enemies) {
        commands.entity(entity).despawn();
    }
}
