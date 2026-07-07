use criterion::{Criterion, black_box, criterion_group, criterion_main};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

// The dummy Tile enum so it compiles
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Empty = 0x00,
    Wall = 0x01,
    Player = 0x0A,
    Enemy = 0x0B,
    Health = 0x10,
    Smoke = 0x12,
    Mine = 0x13,
    Resource = 0x14,
    Wreck = 0x11,
}

fn bench_map_generation(c: &mut Criterion) {
    let size = 128 * 128; // Example map size
    let seed = 42;

    c.bench_function("map_generation_separate_loops", |b| {
        b.iter(|| {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut map = vec![Tile::Empty as u8; size];

            // Place walls randomly (~12% of tiles)
            for item in map.iter_mut().take(size) {
                if rng.gen_bool(0.12) {
                    *item = Tile::Wall as u8;
                }
            }

            // Place resource nodes (~3%) and pickups (~4%)
            for item in map.iter_mut().take(size) {
                if *item == Tile::Empty as u8 {
                    let roll: f64 = rng.gen_range(0.0..1.0);
                    if roll < 0.03 {
                        *item = Tile::Resource as u8;
                    } else if roll < 0.07 {
                        // health or other pickups
                        *item = if rng.gen_bool(0.5) {
                            Tile::Health as u8
                        } else {
                            Tile::Smoke as u8
                        };
                    }
                }
            }

            let mut player_idx = 0;
            // Ensure at least one player and one enemy placed
            let mut placed = 0;
            for (i, item) in map.iter_mut().take(size).enumerate() {
                if *item == Tile::Empty as u8 {
                    if placed == 0 {
                        *item = Tile::Player as u8;
                        player_idx = i;
                    } else if placed == 1 {
                        *item = Tile::Enemy as u8;
                    }
                    placed += 1;
                    if placed >= 2 {
                        break;
                    }
                }
            }

            black_box((map, player_idx));
        })
    });

    c.bench_function("map_generation_combined_loop", |b| {
        b.iter(|| {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut map = vec![Tile::Empty as u8; size];

            for item in map.iter_mut().take(size) {
                if rng.gen_bool(0.12) {
                    *item = Tile::Wall as u8;
                } else {
                    let roll: f64 = rng.gen_range(0.0..1.0);
                    if roll < 0.03 {
                        *item = Tile::Resource as u8;
                    } else if roll < 0.07 {
                        *item = if rng.gen_bool(0.5) {
                            Tile::Health as u8
                        } else {
                            Tile::Smoke as u8
                        };
                    }
                }
            }

            let mut player_idx = 0;
            // Ensure at least one player and one enemy placed
            let mut placed = 0;
            for (i, item) in map.iter_mut().take(size).enumerate() {
                if *item == Tile::Empty as u8 {
                    if placed == 0 {
                        *item = Tile::Player as u8;
                        player_idx = i;
                    } else if placed == 1 {
                        *item = Tile::Enemy as u8;
                    }
                    placed += 1;
                    if placed >= 2 {
                        break;
                    }
                }
            }

            black_box((map, player_idx));
        })
    });
}

criterion_group!(benches, bench_map_generation);
criterion_main!(benches);
