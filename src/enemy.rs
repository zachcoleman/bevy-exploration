//! Enemy cubes: spawned by the scenario, marching horizontally toward the goal.
//! One reaching the center ends the run. Pure logic — visuals attached in
//! `visuals.rs`.

use crate::config::{GameConfig, GameStatus, Score};
use crate::scenario::Spawner;
use bevy::prelude::*;

/// A marching enemy cube.
#[derive(Component)]
pub struct Enemy {
    pub id: u32,
    pub speed: f32,
    pub velocity: Vec3,
}

/// Remaining projectile hits before an enemy is cleared. No regeneration.
#[derive(Component)]
pub struct Health {
    pub hits_remaining: u32,
    pub max_hits: u32,
}

/// Monotonic source of [`Enemy`] ids.
#[derive(Resource, Default)]
pub struct EnemyCounter(u32);

/// Horizontal (XZ) unit direction from `from` toward `to`.
fn horizontal_dir(from: Vec3, to: Vec3) -> Vec3 {
    let d = to - from;
    Vec3::new(d.x, 0.0, d.z).normalize_or_zero()
}

pub fn spawn_waves(
    time: Res<Time>,
    status: Res<GameStatus>,
    config: Res<GameConfig>,
    mut spawner: ResMut<Spawner>,
    mut counter: ResMut<EnemyCounter>,
    mut score: ResMut<Score>,
    mut commands: Commands,
) {
    if *status != GameStatus::Playing {
        return;
    }
    let goal = config.goal();
    for req in spawner.due(time.elapsed_secs()) {
        let dir = horizontal_dir(req.position, goal);
        commands.spawn((
            Transform::from_translation(req.position),
            Enemy {
                id: counter.0,
                speed: req.speed,
                velocity: dir * req.speed,
            },
            Health {
                hits_remaining: config.enemy_max_hits,
                max_hits: config.enemy_max_hits,
            },
        ));
        counter.0 += 1;
        score.spawned += 1;
    }
    score.waves = spawner.waves_spawned();
}

pub fn move_enemies(
    time: Res<Time>,
    status: Res<GameStatus>,
    config: Res<GameConfig>,
    mut query: Query<(&mut Enemy, &mut Transform)>,
) {
    if *status != GameStatus::Playing {
        return;
    }
    let dt = time.delta_secs();
    let goal = config.goal();
    for (mut enemy, mut transform) in &mut query {
        let dir = horizontal_dir(transform.translation, goal);
        enemy.velocity = dir * enemy.speed;
        transform.translation += enemy.velocity * dt;
        transform.translation.y = config.enemy_altitude;
    }
}

pub fn check_loss(
    config: Res<GameConfig>,
    mut status: ResMut<GameStatus>,
    query: Query<&Transform, With<Enemy>>,
) {
    if *status != GameStatus::Playing {
        return;
    }
    let goal = config.goal();
    for transform in &query {
        let d = transform.translation - goal;
        if Vec2::new(d.x, d.z).length() <= config.goal_radius {
            *status = GameStatus::Lost;
            break;
        }
    }
}
