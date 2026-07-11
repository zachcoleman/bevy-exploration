use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use clap::Parser;
use std::time::Duration;

mod assets;
mod camera;
mod config;
mod enemy;
mod game;
mod grid;
mod hex;
mod map;
mod prefabs;
mod projectile;
mod reference_strategies;
mod scenario;
// The targeting module is the candidate-facing API: it intentionally exposes
// fields/helpers a given strategy may not all use.
#[allow(dead_code)]
mod targeting;
mod tower;
mod visuals;
mod your_strategy;

use config::{GameStatus, Score};
use game::GamePlugin;
use scenario::Scenario;
use visuals::VisualsPlugin;

/// Fixed timestep used when running headless (so a run is fast and reproducible).
const HEADLESS_DT: f32 = 1.0 / 60.0;

/// Tower-defense targeting challenge. One Bevy app: render a window, run a single
/// headless game, or batch-evaluate a strategy across many seeds.
#[derive(Parser, Debug)]
#[command(about = "Tower-defense targeting challenge")]
struct Args {
    /// Spawn distribution: uniform | clustered | columns.
    #[arg(short, long, default_value = "uniform")]
    scenario: String,

    /// RNG seed for spawning (batch mode uses seed, seed+1, ...).
    #[arg(long, default_value_t = 0)]
    seed: u64,

    /// Targeting strategy: your (src/your_strategy.rs) | nearest | greedy.
    #[arg(long, default_value = "your")]
    strategy: String,

    /// Run without a window (headless Bevy), fast-forwarding to the result.
    #[arg(long)]
    headless: bool,

    /// Batch-evaluate across N seeds and print aggregate stats. Requires --headless.
    #[arg(long, default_value_t = 1)]
    seeds: u64,
}

/// How to run a single game.
enum Mode {
    Windowed,
    Headless,
    Batch,
}

fn main() {
    let args = Args::parse();
    let scenario: Scenario = args.scenario.parse().unwrap_or_else(|e| {
        eprintln!("error: {e}");
        std::process::exit(2);
    });

    if args.seeds > 1 {
        // Batch evaluation is a headless-only operation.
        if !args.headless {
            eprintln!("error: --seeds requires --headless");
            std::process::exit(2);
        }
        run_batch(scenario, args.seed, args.seeds, &args.strategy);
    } else {
        let mode = if args.headless {
            Mode::Headless
        } else {
            Mode::Windowed
        };
        build_app(scenario, args.seed, &args.strategy, mode).run();
    }
}

/// Build (but do not run) a game app for the given mode.
fn build_app(scenario: Scenario, seed: u64, strategy: &str, mode: Mode) -> App {
    let mut app = App::new();
    match mode {
        Mode::Windowed => {
            app.add_plugins(DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: format!("targeting challenge — {}", scenario.name()),
                    fit_canvas_to_parent: true,
                    ..Default::default()
                }),
                ..Default::default()
            }))
            .add_plugins(VisualsPlugin);
        }
        // No window/render and no LogPlugin (its global subscriber would panic on
        // the second app built in a batch). Advance a fixed dt per update and run
        // the schedule as fast as possible.
        Mode::Headless | Mode::Batch => {
            app.add_plugins(MinimalPlugins)
                .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                    HEADLESS_DT,
                )));
        }
    }
    app.add_plugins(GamePlugin {
        scenario,
        seed,
        // Send AppExit when the run ends (so `run()` returns for single games).
        exit_when_done: !matches!(mode, Mode::Windowed),
        // Suppress the per-run score line in batch mode; we print an aggregate.
        quiet: matches!(mode, Mode::Batch),
        strategy: strategy.to_string(),
    });
    app
}

/// Run `count` headless games (seeds `base_seed..base_seed+count`) and print
/// aggregate stats. Uses a manual update loop because `App::run()` empties the
/// app, which would prevent reading the final score.
fn run_batch(scenario: Scenario, base_seed: u64, count: u64, strategy: &str) {
    eprintln!(
        "evaluating strategy={strategy} scenario={} over {count} seeds ({base_seed}..{})...",
        scenario.name(),
        base_seed + count - 1,
    );

    let mut waves: Vec<u32> = Vec::with_capacity(count as usize);
    let mut times: Vec<f32> = Vec::with_capacity(count as usize);
    let mut scores: Vec<u32> = Vec::with_capacity(count as usize);

    for i in 0..count {
        let mut app = build_app(scenario, base_seed + i, strategy, Mode::Batch);
        app.finish();
        app.cleanup();
        loop {
            app.update();
            let world = app.world();
            let done = *world.resource::<GameStatus>() != GameStatus::Playing
                || world.resource::<Time>().elapsed_secs() >= game::MAX_RUN_SECONDS;
            if done {
                break;
            }
        }
        let world = app.world();
        waves.push(world.resource::<Score>().waves);
        times.push(world.resource::<Time>().elapsed_secs());
        scores.push(world.resource::<Score>().score);
    }

    let n = waves.len();
    let mut sorted = waves.clone();
    sorted.sort_unstable();
    let mean_waves = waves.iter().map(|&w| w as f64).sum::<f64>() / n as f64;
    let median_waves = if n % 2 == 1 {
        sorted[n / 2] as f64
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) as f64 / 2.0
    };
    let mean_time = times.iter().sum::<f32>() / n as f32;

    let mut sorted_scores = scores.clone();
    sorted_scores.sort_unstable();
    let mean_score = scores.iter().map(|&s| s as f64).sum::<f64>() / n as f64;
    let median_score = if n % 2 == 1 {
        sorted_scores[n / 2] as f64
    } else {
        (sorted_scores[n / 2 - 1] + sorted_scores[n / 2]) as f64 / 2.0
    };

    println!(
        "strategy={strategy} scenario={} seeds={n} | score: mean={mean_score:.1} median={median_score:.1} min={} max={} | waves: mean={mean_waves:.1} median={median_waves:.1} min={} max={} | time: mean={mean_time:.1}s",
        scenario.name(),
        sorted_scores.first().copied().unwrap_or(0),
        sorted_scores.last().copied().unwrap_or(0),
        sorted.first().copied().unwrap_or(0),
        sorted.last().copied().unwrap_or(0),
    );
}
