//! Shared game constants and top-level run state, as Bevy resources.

use crate::targeting::TargetingConfig;
use bevy::prelude::*;

/// Number of towers in the ring. Also sets the theoretical scoring capacity the
/// spawn ramp is anchored to.
pub const TOWER_COUNT: usize = 6;

/// Fixed constants for a run. Lengths are world units, angles radians, times
/// seconds. Tunable in one place.
#[derive(Resource, Clone, Debug)]
pub struct GameConfig {
    /// Radius of the hexagonal tower ring around the goal.
    pub tower_ring_radius: f32,
    /// Height of a tower's fire point (top-middle of its sphere) above ground.
    pub tower_fire_height: f32,

    /// An enemy whose horizontal distance to the center drops below this ends
    /// the run.
    pub goal_radius: f32,
    /// Horizontal radius at which enemies spawn and travel inward from.
    pub spawn_radius: f32,

    /// Max tower aim rotation speed, radians/second.
    pub turn_rate: f32,
    /// Seconds between shots.
    pub fire_cooldown: f32,
    /// Engagement range used by strategies.
    pub tower_range: f32,

    /// Projectile speed, units/second.
    pub bullet_speed: f32,
    /// Projectile collision radius.
    pub bullet_radius: f32,

    /// Constant altitude (Y of cube center) enemies travel at.
    pub enemy_altitude: f32,
    /// Half the cube edge length (so top/bottom = altitude ± this).
    pub enemy_half: f32,
    /// Base enemy speed, units/second (scaled up by the wave ramp).
    pub enemy_base_speed: f32,
    /// Enemy collision radius.
    pub enemy_radius: f32,
    /// Projectile hits required to clear an enemy.
    pub enemy_max_hits: u32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            tower_ring_radius: 3.0,
            tower_fire_height: 2.0,
            goal_radius: 1.0,
            spawn_radius: 25.0,
            turn_rate: 2.0,
            fire_cooldown: 0.5,
            tower_range: f32::INFINITY,
            bullet_speed: 26.0,
            bullet_radius: 0.2,
            enemy_altitude: 0.8,
            enemy_half: 0.375,
            enemy_base_speed: 2.0,
            enemy_radius: 0.5,
            enemy_max_hits: 2,
        }
    }
}

impl GameConfig {
    /// The center point enemies march toward (at cube altitude).
    pub fn goal(&self) -> Vec3 {
        Vec3::new(0.0, self.enemy_altitude, 0.0)
    }

    /// Theoretical maximum score per second: every tower firing on every
    /// cooldown with every shot landing. The spawn ramp is expressed as a
    /// fraction of this, so difficulty tracks the towers' actual capacity.
    pub fn score_capacity(&self) -> f32 {
        TOWER_COUNT as f32 / self.fire_cooldown / self.enemy_max_hits as f32
    }

    /// The constants a strategy sees.
    pub fn targeting(&self) -> TargetingConfig {
        TargetingConfig {
            bullet_speed: self.bullet_speed,
            bullet_radius: self.bullet_radius,
            turn_rate: self.turn_rate,
            fire_cooldown: self.fire_cooldown,
            tower_range: self.tower_range,
            enemy_radius: self.enemy_radius,
        }
    }
}

/// Whether the run is still going.
#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameStatus {
    Playing,
    Lost,
}

/// Running tally for the current run.
#[derive(Resource, Default, Debug)]
pub struct Score {
    /// Enemies cleared — the player's score.
    pub score: u32,
    pub shots: u32,
    pub spawned: u32,
    pub waves: u32,
}
