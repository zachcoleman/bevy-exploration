//! Enemy spawn distributions and the wave ramp that makes losing inevitable.

use crate::config::GameConfig;
use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::f32::consts::TAU;
use std::str::FromStr;

/// How enemies are distributed as they spawn each wave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scenario {
    /// A full ring of enemies at a fixed radius, evenly spaced around the goal.
    Uniform,
    /// A few tight clumps per wave at random spots, arriving as blotches.
    Clustered,
    /// A few radial lanes, each a line of enemies streaming inward single file.
    Columns,
}

impl Scenario {
    pub fn name(self) -> &'static str {
        match self {
            Scenario::Uniform => "uniform",
            Scenario::Clustered => "clustered",
            Scenario::Columns => "columns",
        }
    }
}

impl FromStr for Scenario {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "uniform" => Ok(Scenario::Uniform),
            "clustered" | "clusters" | "cluster" => Ok(Scenario::Clustered),
            "columns" | "column" => Ok(Scenario::Columns),
            other => Err(format!(
                "unknown scenario '{other}' (expected: uniform, clustered, columns)"
            )),
        }
    }
}

/// One enemy to create.
pub struct SpawnRequest {
    pub position: Vec3,
    pub speed: f32,
}

/// Seconds between waves. Kept fixed; difficulty is driven by how many enemies
/// each wave spawns, not by wave timing.
const WAVE_INTERVAL: f32 = 1.5;

// Difficulty is expressed as a fraction of the towers' theoretical scoring
// capacity, on a *staircase*: a brief warm-up, then flat plateaus at rising
// fractions, each held long enough that a strategy which cannot sustain a level
// breaches within its step. The step where a strategy breaks measures its
// sustainable throughput — this is a much sharper instrument than a smooth ramp,
// since near-equal strategies separate by *which* plateau defeats them. A final
// climb past the top guarantees an eventual loss for anyone who survives 100%.
const WARMUP_END: f32 = 10.0;
const STEP_SECONDS: f32 = 20.0;
const STEP_LEVELS: [f32; 5] = [0.80, 0.85, 0.90, 0.95, 1.00];

/// Target incoming load as a fraction of the towers' scoring capacity, at run
/// time `t`. Warm up quickly to the interesting band, then step through 80% →
/// 100% on short plateaus, then climb fast to force a loss.
fn load_fraction(t: f32) -> f32 {
    if t < WARMUP_END {
        return lerp(0.50, STEP_LEVELS[0], t / WARMUP_END);
    }
    let step = ((t - WARMUP_END) / STEP_SECONDS) as usize;
    match STEP_LEVELS.get(step) {
        Some(&level) => level,
        // Past the top of the staircase: climb until a loss is unavoidable.
        None => {
            let over = t - WARMUP_END - STEP_LEVELS.len() as f32 * STEP_SECONDS;
            1.0 + over * 0.10
        }
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Drives wave timing, per-wave counts, and the difficulty ramp. Owns the run's
/// RNG so spawning is reproducible from a seed.
#[derive(Resource)]
pub struct Spawner {
    scenario: Scenario,
    rng: ChaCha8Rng,
    spawn_radius: f32,
    altitude: f32,
    base_speed: f32,
    /// Theoretical score per second the towers can achieve; the load fraction is
    /// relative to this.
    capacity: f32,
    next_wave_time: f32,
    wave: u32,
}

impl Spawner {
    pub fn new(scenario: Scenario, seed: u64, config: &GameConfig) -> Self {
        Self {
            scenario,
            rng: ChaCha8Rng::seed_from_u64(seed),
            spawn_radius: config.spawn_radius,
            altitude: config.enemy_altitude,
            base_speed: config.enemy_base_speed,
            capacity: config.score_capacity(),
            next_wave_time: 0.0,
            wave: 0,
        }
    }

    pub fn waves_spawned(&self) -> u32 {
        self.wave
    }

    /// Enemy speed. Currently constant — difficulty comes from the count ramp.
    /// (Uncomment the ramp to make later waves faster: `+ t * 0.004`.)
    fn wave_speed(&self, _t: f32) -> f32 {
        // self.base_speed * (1.0 + t * 0.004)
        self.base_speed
    }

    /// Number of enemies to spawn this wave so the average incoming rate equals
    /// `load_fraction(t) × capacity`.
    fn wave_count(&self, t: f32) -> u32 {
        (load_fraction(t) * self.capacity * WAVE_INTERVAL)
            .round()
            .max(1.0) as u32
    }

    /// Advance the wave clock and return everything to spawn this frame.
    pub fn due(&mut self, time: f32) -> Vec<SpawnRequest> {
        let mut out = Vec::new();
        while time >= self.next_wave_time {
            let t = self.next_wave_time;
            let speed = self.wave_speed(t);
            let count = self.wave_count(t);
            self.spawn_wave(count, speed, &mut out);
            self.next_wave_time += WAVE_INTERVAL;
            self.wave += 1;
        }
        out
    }

    fn spawn_wave(&mut self, count: u32, speed: f32, out: &mut Vec<SpawnRequest>) {
        match self.scenario {
            Scenario::Uniform => {
                let base = self.rng.random_range(0.0..TAU);
                for i in 0..count {
                    let angle = base + (i as f32 / count as f32) * TAU;
                    out.push(self.at(angle, self.spawn_radius, speed));
                }
            }
            Scenario::Clustered => {
                // A few tight blotches per wave, each a bunch of enemies packed
                // around a random point so they arrive as a clump, not a scatter.
                let cluster_count = (count / 6).clamp(1, 4);
                let spread = 2.5;
                let centers: Vec<Vec3> = (0..cluster_count)
                    .map(|_| {
                        let angle = self.rng.random_range(0.0..TAU);
                        let radius = self
                            .rng
                            .random_range(self.spawn_radius * 0.7..self.spawn_radius);
                        Vec3::new(angle.cos() * radius, self.altitude, angle.sin() * radius)
                    })
                    .collect();
                for i in 0..count {
                    let center = centers[i as usize % centers.len()];
                    let dx = self.rng.random_range(-spread..spread);
                    let dz = self.rng.random_range(-spread..spread);
                    out.push(SpawnRequest {
                        position: Vec3::new(center.x + dx, self.altitude, center.z + dz),
                        speed,
                    });
                }
            }
            Scenario::Columns => {
                // Distribute this wave's enemies across a few lanes, each a line
                // streaming inward. Lanes grow with load so lines stay line-like.
                let lanes = (count / 8).clamp(1, 3);
                let per_column = count.div_ceil(lanes);
                let gap = 1.1;
                for _ in 0..lanes {
                    let angle = self.rng.random_range(0.0..TAU);
                    for j in 0..per_column {
                        // Strung outward from the spawn radius so they file in.
                        let radius = self.spawn_radius + j as f32 * gap;
                        out.push(self.at(angle, radius, speed));
                    }
                }
            }
        }
    }

    fn at(&self, angle: f32, radius: f32, speed: f32) -> SpawnRequest {
        SpawnRequest {
            position: Vec3::new(angle.cos() * radius, self.altitude, angle.sin() * radius),
            speed,
        }
    }
}
