//! Two worked example strategies to read and to benchmark against. **You do not
//! edit this file** — write your own in `src/your_strategy.rs`.
//!
//! Run them with `--strategy nearest` or `--strategy greedy`. Both simply pick
//! one target per tower and hand it to [`engage`]; the only difference is *which*
//! enemy each tower picks. That single choice is the crux of the challenge.

use crate::targeting::{engage, TargetingStrategy, TowerAction, WorldView};

/// The simplest baseline: each tower engages the enemy nearest to *itself*,
/// leads it, and fires when aligned. Efficient (little wasted rotation) but
/// totally uncoordinated — a clean bar to beat.
pub struct NearestStrategy {
    /// Fire when aim is within this many radians of the target direction.
    pub align_tolerance: f32,
}

impl Default for NearestStrategy {
    fn default() -> Self {
        Self {
            align_tolerance: 0.05,
        }
    }
}

impl TargetingStrategy for NearestStrategy {
    fn name(&self) -> &str {
        "nearest"
    }

    fn decide(&mut self, view: &WorldView) -> Vec<TowerAction> {
        view.towers
            .iter()
            .map(|tower| {
                // Nearest enemy to this tower.
                let target = view
                    .enemies
                    .iter()
                    .min_by(|a, b| {
                        let da = (a.position - tower.fire_point).length_squared();
                        let db = (b.position - tower.fire_point).length_squared();
                        da.total_cmp(&db)
                    });

                match target {
                    Some(enemy) => engage(tower, enemy, &view.config, self.align_tolerance),
                    None => TowerAction::Hold,
                }
            })
            .collect()
    }
}

/// Each tower engages the enemy closest to the *goal* (the most immediately
/// threatening). Sounds smart, but all towers keep swinging toward the same
/// central threat and re-aiming, wasting shots mid-rotation — so it leaks under
/// heavy or clustered load. A cautionary example.
pub struct GreedyStrategy {
    /// Fire when aim is within this many radians of the target direction.
    pub align_tolerance: f32,
}

impl Default for GreedyStrategy {
    fn default() -> Self {
        Self {
            align_tolerance: 0.05,
        }
    }
}

impl TargetingStrategy for GreedyStrategy {
    fn name(&self) -> &str {
        "greedy"
    }

    fn decide(&mut self, view: &WorldView) -> Vec<TowerAction> {
        view.towers
            .iter()
            .map(|tower| {
                // Most threatening enemy = closest to the goal.
                let target = view.enemies.iter().min_by(|a, b| {
                    let da = (a.position - view.goal).length_squared();
                    let db = (b.position - view.goal).length_squared();
                    da.total_cmp(&db)
                });

                match target {
                    Some(enemy) => engage(tower, enemy, &view.config, self.align_tolerance),
                    None => TowerAction::Hold,
                }
            })
            .collect()
    }
}
