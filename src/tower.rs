//! The ring of towers, the per-tick AI that runs the candidate's strategy, and
//! the turn-speed-limited aiming + firing it drives. Pure logic — visuals are
//! attached separately (see `visuals.rs`), so this runs headless too.

use crate::config::{GameConfig, GameStatus, Score, TOWER_COUNT};
use crate::enemy::Enemy;
use crate::hex::snap_to_hex;
use crate::projectile::Projectile;
use crate::targeting::{
    EnemyId, EnemyView, ProjectileView, TargetingStrategy, TowerAction, TowerView, WorldView,
};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// A tower: fixed base position, live aim direction and fire cooldown.
#[derive(Component)]
pub struct Tower {
    pub index: usize,
    pub aim_dir: Vec3,
    pub cooldown: f32,
}

/// The active target-selection algorithm. Swap the boxed value to run a
/// different (e.g. candidate) strategy.
#[derive(Resource)]
pub struct StrategyRes(pub Box<dyn TargetingStrategy>);

/// Spawn the six towers on a regular hexagon around the goal (logic only).
pub fn spawn_tower_ring(mut commands: Commands, config: Res<GameConfig>) {
    for i in 0..TOWER_COUNT {
        let angle = (i as f32 / TOWER_COUNT as f32) * TAU;
        // Ideal ring position, snapped onto the nearest hex center so towers sit
        // squarely on tiles.
        let base = snap_to_hex(Vec3::new(
            angle.cos() * config.tower_ring_radius,
            0.0,
            angle.sin() * config.tower_ring_radius,
        ));
        // Start each tower aiming outward, toward the incoming field.
        let aim_dir = Vec3::new(base.x, 0.0, base.z).normalize_or_zero();
        commands.spawn((
            Transform::from_translation(base),
            Tower {
                index: i,
                aim_dir,
                cooldown: 0.0,
            },
            Name::new(format!("Tower {i}")),
        ));
    }
}

/// Gather the world view, ask the strategy for one action per tower, and apply
/// them: rotate aim (capped by turn rate) or fire a projectile.
pub fn tower_ai(
    time: Res<Time>,
    status: Res<GameStatus>,
    config: Res<GameConfig>,
    mut strategy: ResMut<StrategyRes>,
    mut score: ResMut<Score>,
    mut commands: Commands,
    mut towers: Query<(Entity, &mut Tower, &Transform)>,
    enemies: Query<(&Enemy, &Transform)>,
    projectiles: Query<(&Projectile, &Transform)>,
) {
    if *status != GameStatus::Playing {
        return;
    }
    let dt = time.delta_secs();
    let fire_offset = Vec3::Y * config.tower_fire_height;

    let enemy_views: Vec<EnemyView> = enemies
        .iter()
        .map(|(enemy, t)| EnemyView {
            id: EnemyId(enemy.id),
            position: t.translation,
            velocity: enemy.velocity,
            top_y: t.translation.y + config.enemy_half,
            bottom_y: t.translation.y - config.enemy_half,
        })
        .collect();

    let projectile_views: Vec<ProjectileView> = projectiles
        .iter()
        .map(|(p, t)| ProjectileView {
            position: t.translation,
            velocity: p.velocity,
        })
        .collect();

    // Collect towers in a stable index order so actions map back correctly.
    let mut list: Vec<(usize, Entity, Vec3, Vec3, f32)> = towers
        .iter()
        .map(|(entity, tower, t)| {
            (
                tower.index,
                entity,
                t.translation + fire_offset,
                tower.aim_dir,
                tower.cooldown,
            )
        })
        .collect();
    list.sort_by_key(|x| x.0);

    let tower_views: Vec<TowerView> = list
        .iter()
        .map(|(index, _e, fire_point, aim_dir, cooldown)| TowerView {
            index: *index,
            fire_point: *fire_point,
            aim_dir: *aim_dir,
            cooldown_remaining: *cooldown,
        })
        .collect();

    let view = WorldView {
        config: config.targeting(),
        goal: config.goal(),
        towers: &tower_views,
        enemies: &enemy_views,
        projectiles: &projectile_views,
        time: time.elapsed_secs(),
    };

    let actions = strategy.0.decide(&view);

    for (i, (_index, entity, fire_point, _aim, _cd)) in list.iter().enumerate() {
        let action = actions.get(i).copied().unwrap_or(TowerAction::Hold);
        let Ok((_e, mut tower, _t)) = towers.get_mut(*entity) else {
            continue;
        };
        match action {
            TowerAction::Hold => {}
            TowerAction::RotateToward(point) => {
                let desired = (point - *fire_point).normalize_or_zero();
                if desired != Vec3::ZERO {
                    tower.aim_dir = rotate_toward(tower.aim_dir, desired, config.turn_rate * dt);
                }
            }
            TowerAction::Fire => {
                if tower.cooldown <= 0.0 {
                    commands.spawn((
                        Transform::from_translation(*fire_point),
                        Projectile {
                            velocity: tower.aim_dir * config.bullet_speed,
                        },
                    ));
                    tower.cooldown = config.fire_cooldown;
                    score.shots += 1;
                }
            }
        }
    }
}

pub fn tick_cooldowns(time: Res<Time>, status: Res<GameStatus>, mut towers: Query<&mut Tower>) {
    if *status != GameStatus::Playing {
        return;
    }
    let dt = time.delta_secs();
    for mut tower in &mut towers {
        tower.cooldown = (tower.cooldown - dt).max(0.0);
    }
}

/// Rotate unit vector `from` toward unit vector `to` by at most `max_step`
/// radians (shortest arc).
fn rotate_toward(from: Vec3, to: Vec3, max_step: f32) -> Vec3 {
    let from = from.normalize_or_zero();
    let to = to.normalize_or_zero();
    if from == Vec3::ZERO {
        return to;
    }
    if to == Vec3::ZERO {
        return from;
    }
    let angle = from.dot(to).clamp(-1.0, 1.0).acos();
    if !angle.is_finite() || angle <= max_step {
        return to;
    }
    let axis = from.cross(to);
    let axis = if axis.length_squared() < 1e-12 {
        from.any_orthonormal_vector()
    } else {
        axis.normalize()
    };
    (Quat::from_axis_angle(axis, max_step) * from).normalize_or_zero()
}
