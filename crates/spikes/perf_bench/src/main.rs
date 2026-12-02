//! Medidor de escalabilidad de los sistemas del juego (headless, sin GPU).
//!
//! Mide el coste de CPU de los sistemas que escalan con el número de entidades:
//! movimiento del kit de combate, visión de guardias y solubilidad del puzle.
//! No mide render (eso necesita GPU y una escena real): sirve para detectar
//! algoritmos que crecen mal antes de que lleguen a la escena.
//!
//! Uso: cargo run -p perf_bench --release

use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use scar_kit_combat::{Health, Meteor, Velocity};
use scar_kit_puzzle::Grid;
use scar_kit_stealth::{Guard, can_see};

/// Escalas a medir por sistema.
const SCALES: [usize; 4] = [100, 1_000, 5_000, 10_000];
/// Frames medidos por escala (tras un calentamiento).
const FRAMES: usize = 30;
/// Frames de calentamiento para que el allocator y las cachés se estabilicen.
const WARMUP: usize = 5;

/// Estadísticas de una medición.
#[derive(Debug, Default)]
struct Stats {
    avg: Duration,
    p95: Duration,
    max: Duration,
}

impl Stats {
    fn from_samples(mut samples: Vec<Duration>) -> Self {
        if samples.is_empty() {
            return Self::default();
        }
        samples.sort_unstable();
        let total: Duration = samples.iter().sum();
        let index = ((samples.len() as f32) * 0.95).ceil() as usize;
        Self {
            avg: total / samples.len() as u32,
            p95: samples[(index.saturating_sub(1)).min(samples.len() - 1)],
            max: *samples.last().expect("no vacío"),
        }
    }
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn main() {
    println!(
        "{:<28} {:>7} {:>10} {:>10} {:>10}",
        "sistema", "entidades", "media ms", "p95 ms", "max ms"
    );
    for scale in SCALES {
        let stats = bench_combat_movement(scale);
        println!(
            "{:<28} {:>7} {:>10.3} {:>10.3} {:>10.3}",
            "combate: movimiento",
            scale,
            ms(stats.avg),
            ms(stats.p95),
            ms(stats.max)
        );
    }
    for scale in SCALES {
        let stats = bench_guard_vision(scale);
        println!(
            "{:<28} {:>7} {:>10.3} {:>10.3} {:>10.3}",
            "sigilo: visión",
            scale,
            ms(stats.avg),
            ms(stats.p95),
            ms(stats.max)
        );
    }
    for scale in [1, 2, 4] {
        let stats = bench_puzzle_solvable(scale);
        println!(
            "{:<28} {:>7} {:>10.3} {:>10.3} {:>10.3}",
            "puzle: solubilidad",
            format!("{scale} paredes"),
            ms(stats.avg),
            ms(stats.p95),
            ms(stats.max)
        );
    }
}

/// Coste de `apply_velocity` con N entidades que se mueven.
fn bench_combat_movement(count: usize) -> Stats {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        // Sin esto TimePlugin sobrescribe Time<Fixed> cada frame y FixedUpdate
        // apenas se ejecuta: el benchmark mediría casi nada.
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .add_systems(FixedUpdate, scar_kit_combat::apply_velocity);
    for index in 0..count {
        let x = (index % 100) as f32;
        let z = (index / 100) as f32;
        app.world_mut().spawn((
            Transform::from_xyz(x, 0.0, z),
            Velocity(Vec3::new(0.5, 0.0, 0.25)),
            Meteor,
            Health::new(1),
        ));
    }
    let mut samples = Vec::with_capacity(FRAMES);
    for frame in 0..(FRAMES + WARMUP) {
        let start = Instant::now();
        app.update();
        let elapsed = start.elapsed();
        if frame >= WARMUP {
            samples.push(elapsed);
        }
    }
    Stats::from_samples(samples)
}

/// Coste de la visión de N guardias con coberturas.
fn bench_guard_vision(count: usize) -> Stats {
    let covers: Vec<(Vec3, Vec3)> = (0..count.min(200))
        .map(|index| {
            (
                Vec3::new((index % 20) as f32 * 3.0, 1.0, (index / 20) as f32 * 3.0),
                Vec3::splat(0.8),
            )
        })
        .collect();
    let guards: Vec<(Vec3, Guard)> = (0..count)
        .map(|index| {
            let angle = index as f32 * 0.37;
            (
                Vec3::new(angle.cos() * 5.0, 0.5, angle.sin() * 5.0),
                Guard::new(Vec3::Z, 14.0, 70.0),
            )
        })
        .collect();
    let player = Vec3::new(0.0, 0.5, 12.0);

    let mut samples = Vec::with_capacity(FRAMES);
    for frame in 0..(FRAMES + WARMUP) {
        let start = Instant::now();
        let mut seen = 0;
        for (position, guard) in &guards {
            if can_see(
                *position,
                guard.facing,
                guard.half_fov,
                guard.sight_range,
                player,
                &covers,
            ) {
                seen += 1;
            }
        }
        std::hint::black_box(seen);
        let elapsed = start.elapsed();
        if frame >= WARMUP {
            samples.push(elapsed);
        }
    }
    Stats::from_samples(samples)
}

/// Coste de `is_solvable` con un nivel más grande (BFS acotada).
fn bench_puzzle_solvable(walls_per_row: usize) -> Stats {
    let width = 12 + walls_per_row * 2;
    let mut map = String::new();
    for y in 0..8 {
        for x in 0..width {
            let border = y == 0 || y == 7 || x == 0 || x == width - 1;
            let wall = border || ((x + y) % (walls_per_row + 2) == 0 && y % 2 == 1);
            map.push(if wall { '#' } else { '.' });
        }
        map.push('\n');
    }
    // Jugador, dos cajas y dos metas en posiciones libres.
    let mut chars: Vec<char> = map.chars().collect();
    let mut place = |index: usize, ch: char| {
        let mut seen = 0;
        for slot in &mut chars {
            if *slot == '.' {
                if seen == index {
                    *slot = ch;
                    return;
                }
                seen += 1;
            }
        }
    };
    place(0, 'S');
    place(1, 'C');
    place(2, 'C');
    place(3, 'G');
    place(4, 'G');
    let map: String = chars.into_iter().collect();
    let grid = Grid::from_ascii(&map).expect("mapa de benchmark válido");

    let mut samples = Vec::with_capacity(FRAMES);
    for frame in 0..(FRAMES + WARMUP) {
        let start = Instant::now();
        let solvable = grid.is_solvable(20_000);
        std::hint::black_box(solvable);
        let elapsed = start.elapsed();
        if frame >= WARMUP {
            samples.push(elapsed);
        }
    }
    Stats::from_samples(samples)
}
