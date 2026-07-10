//! The headless-safe game logic plugin: resources, the fixed gameplay schedule,
//! and score reporting. Works under `MinimalPlugins` (no rendering) exactly as
//! it does in the windowed app.

use crate::config::{GameConfig, GameStatus, Score};
use crate::enemy::{self, EnemyCounter};
use crate::projectile;
use crate::reference_strategies::{GreedyStrategy, NearestStrategy};
use crate::scenario::{Scenario, Spawner};
use crate::targeting::TargetingStrategy;
use crate::tower::{self, StrategyRes};
use crate::your_strategy::YourStrategy;
use bevy::app::AppExit;
use bevy::prelude::*;

/// Build a boxed strategy by name.
///   * `your`    — the candidate's strategy (src/your_strategy.rs)
///   * `nearest` / `greedy` — reference examples (src/reference_strategies.rs)
pub fn strategy_by_name(name: &str) -> Box<dyn TargetingStrategy> {
    match name.trim().to_ascii_lowercase().as_str() {
        "your" => Box::new(YourStrategy::default()),
        "nearest" => Box::new(NearestStrategy::default()),
        "greedy" => Box::new(GreedyStrategy::default()),
        other => {
            warn!("unknown strategy '{other}', falling back to 'your'");
            Box::new(YourStrategy::default())
        }
    }
}

/// Safety cap so a run always ends even if the strategy never loses.
pub const MAX_RUN_SECONDS: f32 = 600.0;

/// Identifying info for the current run, used in the score line.
#[derive(Resource)]
pub struct RunInfo {
    pub scenario: Scenario,
    pub seed: u64,
    /// Send `AppExit` when the run ends (so a single `App::run()` returns).
    pub exit_when_done: bool,
    /// Suppress the per-run score line (batch mode prints its own aggregate).
    pub quiet: bool,
    pub strategy: String,
}

/// All game logic, decoupled from rendering.
pub struct GamePlugin {
    pub scenario: Scenario,
    pub seed: u64,
    pub exit_when_done: bool,
    pub quiet: bool,
    pub strategy: String,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let config = GameConfig::default();
        let spawner = Spawner::new(self.scenario, self.seed, &config);

        app.insert_resource(config)
            .insert_resource(spawner)
            .insert_resource(GameStatus::Playing)
            .insert_resource(StrategyRes(strategy_by_name(&self.strategy)))
            .insert_resource(RunInfo {
                scenario: self.scenario,
                seed: self.seed,
                exit_when_done: self.exit_when_done,
                quiet: self.quiet,
                strategy: self.strategy.clone(),
            })
            .init_resource::<Score>()
            .init_resource::<EnemyCounter>()
            .add_systems(Startup, tower::spawn_tower_ring)
            .add_systems(
                Update,
                (
                    tower::tower_ai,
                    tower::tick_cooldowns,
                    enemy::spawn_waves,
                    enemy::move_enemies,
                    projectile::move_projectiles,
                    projectile::resolve_hits,
                    enemy::check_loss,
                    report_and_exit,
                )
                    .chain(),
            );
    }
}

/// Print the score once the run ends (a loss, or the safety cap). In headless
/// mode, exit the process afterward.
fn report_and_exit(
    time: Res<Time>,
    status: Res<GameStatus>,
    score: Res<Score>,
    info: Res<RunInfo>,
    mut exit: MessageWriter<AppExit>,
    mut reported: Local<bool>,
) {
    if *reported {
        return;
    }
    let timed_out = time.elapsed_secs() >= MAX_RUN_SECONDS;
    let lost = *status == GameStatus::Lost;
    if !lost && !timed_out {
        return;
    }
    *reported = true;

    let outcome = if lost {
        "LOST (enemy reached center)"
    } else {
        "SURVIVED to time cap"
    };
    let accuracy = if score.shots > 0 {
        score.score as f32 / score.shots as f32 * 100.0
    } else {
        0.0
    };
    if !info.quiet {
        println!(
            "strategy={} scenario={} seed={} | {} | waves={} time={:.1}s score={} spawned={} shots={} acc={:.0}%",
            info.strategy,
            info.scenario.name(),
            info.seed,
            outcome,
            score.waves,
            time.elapsed_secs(),
            score.score,
            score.spawned,
            score.shots,
            accuracy,
        );
    }

    if info.exit_when_done {
        exit.write(AppExit::Success);
    }
}
