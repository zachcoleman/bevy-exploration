# Tower Targeting Challenge

Six towers stand in a ring around a goal. Waves of enemy cubes stream in from all
directions and march toward the center. Your job is to write the **targeting
strategy**: each tick, decide what every tower does so that as few enemies as
possible reach the goal.

You will lose eventually — the difficulty ramps until the incoming rate exceeds
what six towers can physically clear. The question is *how long you last*, and a
good strategy lasts much longer than a naive one.

---

## The task

Implement **one method** in **one file**:

- Open [`src/your_strategy.rs`](src/your_strategy.rs).
- Fill in `YourStrategy::decide`.

That's the whole challenge. Everything else — rendering, physics, spawning,
scoring — is done for you. You never need to touch the engine.

```rust
fn decide(&mut self, view: &WorldView) -> Vec<TowerAction> {
    // return one action per tower, in view.towers order
}
```

Each tick you get a `WorldView` (perfect information about the field) and return
one `TowerAction` per tower. `YourStrategy` is a plain struct, so add fields for
any state you want to remember across ticks, and helper methods in its `impl`.

---

## Quick start

Requires a recent Rust toolchain (Rust 1.85+).

```sh
# Play your strategy in a window (this is the default):
cargo run

# Run a reference strategy to see the bar you're aiming to beat:
cargo run -- --strategy nearest

# Pick a scenario and seed:
cargo run -- --strategy your --scenario clustered --seed 3

# Headless: no window, fast-forwards the whole game and prints the score.
# This is the fast iteration loop — a full game runs in a fraction of a second.
cargo run -- --strategy your --scenario uniform --seed 7 --headless
```

> A blank `YourStrategy` makes every tower `Hold` (do nothing), so enemies walk
> straight to the goal and you lose quickly. That's expected until you implement
> `decide`.

### Flags

| Flag | Values | Default | Meaning |
|------|--------|---------|---------|
| `--strategy` | `your`, `nearest`, `greedy` | `your` | Which strategy to run |
| `--scenario` | `uniform`, `clustered`, `columns` | `uniform` | Spawn distribution |
| `--seed` | any integer | `0` | RNG seed (a run is fully reproducible from it). In batch, the first seed. |
| `--headless` | (flag) | off | No window; simulate at max speed and print the score |
| `--seeds` | integer ≥ 1 | `1` | Batch-evaluate over N seeds (`seed`..`seed+N-1`) and print aggregate stats. **Requires `--headless`.** |

The score line looks like:

```
strategy=nearest scenario=uniform seed=7 | LOST (enemy reached center) | waves=39 time=57.3s score=185 spawned=276 shots=534 acc=35%
```

---

## Rules of the game

- **Six towers**, fixed on a hexagon (k=2) ring around the goal.
- Each tower has an **aim direction**. On a given tick a tower does exactly one
  action: rotate, fire, or hold. It **cannot rotate and fire on the same tick**.
- **Rotation is rate-limited** (`turn_rate` rad/s). Rotation is not free and takes time.
- **Firing** launches a projectile along the tower's *current* aim, and only if
  the tower is off cooldown (`fire_cooldown` s between shots).
- Projectiles travel at a finite speed, so you _may want to lead moving targets_.
- An enemy takes **`enemy_max_hits` hits to score** (set to 2).
- Every tower can consider every enemy. The
  binding constraint is fire-rate × tower-count, not distance.
- You **lose** the moment any enemy reaches the goal.

### Difficulty ramp

Incoming load is expressed as a fraction of the towers' **theoretical score
capacity**:

```
capacity = tower_count / fire_cooldown / enemy_max_hits   (currently 6 / 0.5 / 2 = 6 per second)
```

The ramp has three phases (by run time):

| Phase | Time | Incoming load |
|-------|------|----------------|
| Warm-up | 0–10 s | 45% → 70% of capacity |
| **Stretch** | 10–55 s | **75% → 90%** — where strategy efficiency decides how long you last |
| Overwhelm | 55 s+ | 100% → 150%+ — a loss is guaranteed |

A strong strategy rides out the whole stretch and only drowns in the overwhelm
phase; a wasteful one cracks during the stretch.

---

## The interface

All defined in [`src/targeting.rs`](src/targeting.rs) (you don't edit it):

**`WorldView`** — the read-only snapshot you get each tick:

| Field | Type | Notes |
|-------|------|-------|
| `goal` | `Vec3` | Where every enemy is headed |
| `towers` | `&[TowerView]` | Your six towers |
| `enemies` | `&[EnemyView]` | Every live enemy |
| `projectiles` | `&[ProjectileView]` | In-flight shots (avoid over-committing) |
| `config` | `TargetingConfig` | Constants (speeds, turn rate, cooldown) |
| `time` | `f32` | Seconds since the run started |

**`TowerView`**: `index`, `fire_point: Vec3`, `aim_dir: Vec3`, `cooldown_remaining: f32` (0 = ready).

**`EnemyView`**: `id`, `position: Vec3`, `velocity: Vec3`, `top_y`, `bottom_y`.

**`TowerAction`** — return one per tower:

- `TowerAction::Hold` — keep aim, let cooldown tick down.
- `TowerAction::RotateToward(Vec3)` — rotate aim toward a world point (rate-capped).
- `TowerAction::Fire` — fire along current aim, if off cooldown.

**Optional helpers** (in `targeting.rs`) you may call:

- `lead_point(fire_point, enemy, bullet_speed) -> Vec3` — intercept aim point.
- `engage(tower, enemy, &config, tolerance) -> TowerAction` — rotate-or-fire for a chosen target.

With those helpers, a strategy boils down to the interesting part: **which enemy
should each tower target?**

---

## Reference strategies

Read them in [`src/reference_strategies.rs`](src/reference_strategies.rs) and run
them to benchmark against:

- **`nearest`** — each tower targets the enemy nearest to itself. Efficient
  (little wasted rotation), uncoordinated.
- **`greedy`** — each tower targets the enemy nearest the *goal*.

```sh
# Compare across all three scenarios, headless:
for s in uniform clustered columns; do
  cargo run -q -r -- --strategy nearest --scenario $s --seed 7 --headless
done
```

---

## Configuration reference

Do NOT change. This is purely informational for you.

All config information lives in [`src/config.rs`](src/config.rs) (`GameConfig`).

| Constant | Value | Meaning |
|----------|-------|---------|
| `tower_ring_radius` | 3.0 | Radius of the tower ring around the goal |
| `tower_fire_height` | 2.0 | Height a tower fires from (top of its sphere) |
| `goal_radius` | 1.0 | An enemy within this of center = you lose |
| `spawn_radius` | 40.0 | Distance enemies spawn and travel in from |
| `turn_rate` | 2.0 | Max tower aim rotation, rad/s |
| `fire_cooldown` | 0.5 | Seconds between a tower's shots |
| `tower_range` | ∞ | Engagement range (infinite — no distance limit) |
| `bullet_speed` | 26.0 | Projectile speed, units/s |
| `bullet_radius` | 0.2 | Projectile collision radius |
| `enemy_altitude` | 0.8 | Height enemy cubes travel at |
| `enemy_half` | 0.375 | Half the cube edge length |
| `enemy_base_speed` | 2.0 | Enemy speed, units/s |
| `enemy_radius` | 0.5 | Enemy collision radius |
| `enemy_max_hits` | 2 | Hits to clear an enemy |
| `TOWER_COUNT` | 6 | Number of towers |

`TargetingConfig` (the subset your strategy sees) exposes `bullet_speed`,
`bullet_radius`, `turn_rate`, `fire_cooldown`, `tower_range`, and `enemy_radius`.

---

## Scenarios

- **`uniform`** — a full, evenly spaced ring of enemies each wave. Constant,
  balanced pressure.
- **`clustered`** — a few tight clusters per wave at random spots.
- **`columns`** — a few radial lanes, each a line of enemies streaming inward
  single file.

---

## Fast iteration

Headless runs the full game with no rendering, advancing a fixed timestep as fast
as the CPU allows (~200× real time — an 80-second game finishes in a fraction of a
second). Runs are deterministic per seed.

**Batch mode** (`--seeds N`, requires `--headless`) is the tuning loop: it plays
N seeds — `--seed` sets the first, then `seed+1`, `seed+2`, … — and prints
aggregate stats, so you optimize against a robust average instead of one lucky
seed. Use a release build (`-r`) — it's dramatically faster:

```sh
# Evaluate your strategy over 50 seeds (0..49) on each scenario:
for s in uniform clustered columns; do
  cargo run -r -q -- --strategy your --scenario $s --seeds 50 --headless
done

# Evaluate a specific block of seeds (100..149) on one scenario:
cargo run -r -q -- --strategy your --scenario clustered --seed 100 --seeds 50 --headless
```

```
strategy=your scenario=uniform seeds=50 | waves: mean=41.2 median=42.0 min=35 max=49 | time: mean=60.3s
```

---

## Camera controls (windowed)

- `WASD` — move; `Q`/`E` — rotate; scroll — zoom; `Space`/`L-Shift` — up/down.

The HUD (top-left) shows time, wave, score, and shots; it freezes when you lose.

---

## Where the code lives

```
src/
  your_strategy.rs         <- YOU EDIT THIS
  targeting.rs             the interface: WorldView, TowerAction, the trait, helpers
  reference_strategies.rs  nearest / greedy examples
  config.rs                all tunable constants
  scenario.rs              spawn distributions + the capacity-anchored ramp
  game.rs, tower.rs, enemy.rs, projectile.rs    the engine (logic)
  visuals.rs, grid.rs, map.rs, camera.rs, prefabs.rs, hex.rs    rendering
  main.rs                  CLI + app wiring
```
