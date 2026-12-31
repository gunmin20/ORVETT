//! Fixed-input, headless ECS measurements. Run in release mode.
use orvett::prelude::*;
use std::{hint::black_box, time::Instant};

const WARMUPS: usize = 5;
const SAMPLES: usize = 31;
const NAMES: [&str; 6] = [
    "spawn",
    "dense_pair",
    "sparse_second",
    "sparse_first",
    "update",
    "despawn",
];

struct Position(u64);
struct Velocity(u64);
struct Marker(u64);

fn measure<T>(work: impl FnOnce() -> T) -> (u128, T) {
    let start = Instant::now();
    let result = black_box(work());
    (start.elapsed().as_nanos(), result)
}

// Include both the number of matches and a value from each component.
fn checksum(values: impl Iterator<Item = u64>) -> (usize, u64) {
    values.fold((0, 0), |(n, sum), value| (n + 1, sum + value))
}

fn sample(size: usize) -> [u128; NAMES.len()] {
    let mut world = World::default();
    let mut entities = Vec::with_capacity(size);
    let (spawn, ()) = measure(|| {
        for _ in 0..size {
            entities.push(world.spawn());
        }
    });
    assert!(entities.windows(2).all(|pair| pair[0] < pair[1]));
    for (i, &e) in entities.iter().enumerate() {
        assert!(world.contains(e));
        world.insert(e, Position(i as u64)).unwrap();
        world.insert(e, Velocity(3)).unwrap();
        if i % 100 == 0 {
            world.insert(e, Marker(7)).unwrap();
        }
    }

    let (dense, all) = measure(|| {
        checksum(
            world
                .query_pair::<Position, Velocity>()
                .map(|(_, p, v)| p.0 + v.0),
        )
    });
    let (second, right) = measure(|| {
        checksum(
            world
                .query_pair::<Position, Marker>()
                .map(|(_, p, m)| p.0 + m.0),
        )
    });
    let (first, left) = measure(|| {
        checksum(
            world
                .query_pair::<Marker, Position>()
                .map(|(_, m, p)| p.0 + m.0),
        )
    });
    let (update, ()) = measure(|| {
        for (_, p) in world.query_mut::<Position>() {
            p.0 += 3;
        }
    });
    assert_eq!(all, checksum((0..size as u64).map(|i| i + 3)));
    let expected = checksum((0..size as u64).step_by(100).map(|i| i + 7));
    assert_eq!(left, expected);
    assert_eq!(right, expected);
    assert!(
        world
            .query::<Position>()
            .map(|(e, p)| (e, p.0))
            .eq(entities.iter().enumerate().map(|(i, &e)| (e, i as u64 + 3)))
    );

    let (despawn, removed) = measure(|| entities.iter().filter(|&&e| world.despawn(e)).count());
    assert_eq!(removed, size);
    assert!(entities.iter().all(|&e| !world.contains(e)));
    assert_eq!(world.query::<Position>().count(), 0);
    assert_eq!(world.query::<Velocity>().count(), 0);
    assert_eq!(world.query::<Marker>().count(), 0);
    [spawn, dense, second, first, update, despawn]
}

fn summary(mut values: [u128; SAMPLES]) -> (u128, u128) {
    values.sort_unstable();
    (
        values[SAMPLES / 2],
        values[(95 * SAMPLES).div_ceil(100) - 1],
    )
}

fn main() {
    if cfg!(debug_assertions) {
        eprintln!("Debug build. Use --release for measurements.");
    }
    println!("entities,workload,warmups,samples,median_ns,p95_ns");
    for size in [1_000, 10_000] {
        for _ in 0..WARMUPS {
            sample(size);
        }
        let rows: [_; SAMPLES] = std::array::from_fn(|_| sample(size));
        for (index, name) in NAMES.iter().enumerate() {
            let (median, p95) = summary(std::array::from_fn(|i| rows[i][index]));
            println!("{size},{name},{WARMUPS},{SAMPLES},{median},{p95}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_empty_and_partial_sparse_groups() {
        for size in [0, 1, 99, 100, 101, 257] {
            sample(size);
        }
    }
    #[test]
    fn nearest_rank_on_unsorted_samples() {
        let values = std::array::from_fn(|i| (SAMPLES - i) as u128);
        assert_eq!(summary(values), (16, 30));
    }
}
