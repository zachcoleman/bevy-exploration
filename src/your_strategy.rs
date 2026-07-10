//! ┌─────────────────────────────────────────────────────────────────────────┐
//! │  THIS IS THE ONLY FILE YOU NEED TO EDIT.                                  │
//! └─────────────────────────────────────────────────────────────────────────┘
//!
//! Implement [`TargetingStrategy::decide`] for [`YourStrategy`] below. Each tick
//! you receive a [`WorldView`] (perfect information — see `src/targeting.rs`)
//! and must return exactly one [`TowerAction`] per tower, in `view.towers` order.
//!
//! A tower can do ONE of these per tick:
//!   * `TowerAction::Hold`                    — keep current aim; cooldown ticks down
//!   * `TowerAction::RotateToward(Vec3)`      — rotate aim toward a world point
//!                                              (capped by `config.turn_rate`)
//!   * `TowerAction::Fire`                    — fire along the CURRENT aim, if off
//!                                              cooldown (a bad aim misses)
//!
//! Because a tower rotates OR fires (never both) and firing goes along the
//! current heading, hitting a moving enemy means rotating into alignment over a
//! few ticks, then spending a tick to fire. Coordinating that across all six
//! towers against the incoming load is the whole challenge.
//!
//! Run yours with:   cargo run -- --strategy your
//! Compare against:  cargo run -- --strategy nearest      (see reference_strategies.rs)
//!
//! `YourStrategy` is a struct, so add fields for any state you want to keep
//! across ticks (assignments, timers, etc.) and helper methods in the `impl`.
//! The `&mut self` in `decide` lets you read and update that state.

use crate::targeting::{TargetingStrategy, TowerAction, WorldView};

/// Your target-selection strategy. Add fields here for cross-tick state.
#[derive(Default)]
pub struct YourStrategy {
    // e.g. `assignments: Vec<Option<EnemyId>>,` to remember what each tower is on.
}

impl TargetingStrategy for YourStrategy {
    fn name(&self) -> &str {
        "your"
    }

    fn decide(&mut self, view: &WorldView) -> Vec<TowerAction> {
        // TODO: replace this. Right now every tower does nothing, so enemies
        // move straight to the goal and you'll lose quickly.
        //
        // Available each tick (all read-only):
        //   view.goal                     : Vec3   — where enemies are ALWAYS headed
        //   view.towers[i].fire_point     : Vec3   — where tower i shoots from
        //   view.towers[i].aim_dir        : Vec3   — tower i's current aim (unit)
        //   view.towers[i].cooldown_remaining : f32 — 0.0 means ready to fire
        //   view.enemies[j].position/velocity : Vec3
        //   view.enemies[j].top_y / bottom_y  : f32
        //   view.config                   : bullet_speed, turn_rate, fire_cooldown, ...
        //
        // Helpers you may use (from src/targeting.rs):
        //   crate::targeting::lead_point(fire_point, enemy, bullet_speed) -> Vec3
        //   crate::targeting::engage(tower, enemy, &view.config, tolerance) -> TowerAction
        //
        // Return one action per tower, in order:
        vec![TowerAction::Hold; view.towers.len()]
    }
}
