//! Compare the actual iterators without exposing strategy controls to applications.
use super::{Column, Entity, PairPlan, World, pair_iter};
use std::{hint::black_box, time::Instant};

#[derive(Clone, Copy)]
enum Layout {
    Spread,
    Prefix,
    Suffix,
}

struct Fixture {
    world: World,
    ids: Vec<Entity>,
}

impl Fixture {
    fn new(large: usize, small: usize, common: usize, layout: Layout) -> Self {
        assert!(common <= small && small <= large);
        let mut world = World::default();
        world.register::<u64>();
        world.register::<i64>();
        let mut ids = Vec::new();
        for i in 0..large {
            let e = world.spawn();
            ids.push(e);
            world.insert(e, i as u64).unwrap();
            // Count smaller keys assigned through the first n larger keys.
            let through = |n: usize| match layout {
                Layout::Spread => n * small / large,
                Layout::Prefix => n.min(small),
                Layout::Suffix => n.saturating_sub(large - small),
            };
            let j = through(i);
            if through(i + 1) != j {
                let other = if (j + 1) * common / small != j * common / small {
                    e
                } else {
                    let extra = world.spawn();
                    ids.push(extra);
                    extra
                };
                world.insert(other, -(j as i64)).unwrap();
            }
        }
        Self { world, ids }
    }

    fn columns(&self) -> (&Column<u64>, &Column<i64>) {
        (self.world.column().unwrap(), self.world.column().unwrap())
    }

    fn verify(&self, large: usize, small: usize, common: usize) -> u64 {
        let (a, b) = self.columns();
        assert_eq!((a.len(), b.len()), (large, small));
        let expected: Vec<_> = self
            .ids
            .iter()
            .filter_map(|&e| Some((e, self.world.get::<u64>(e)?, self.world.get::<i64>(e)?)))
            .collect();
        assert_eq!(expected.len(), common);
        for plan in [PairPlan::Merge, PairPlan::ProbeLeft, PairPlan::ProbeRight] {
            assert!(pair_iter(a, b, plan).eq(expected.iter().copied()));
        }
        assert!(
            self.world
                .query_pair::<u64, i64>()
                .eq(expected.iter().copied())
        );
        assert!(
            self.world
                .query_pair::<i64, u64>()
                .eq(expected.iter().map(|&(e, x, y)| (e, y, x)))
        );
        expected
            .iter()
            .map(|(_, x, y)| **x + y.unsigned_abs() + 1)
            .sum()
    }
}

#[test]
fn unequal_and_disjoint_columns_match_direct_access() {
    for large in [1, 7, 64, 513] {
        for small in [0, 1, large / 4, large / 2, large - 1, large] {
            for common in [0, small / 2, small] {
                for layout in [Layout::Spread, Layout::Prefix, Layout::Suffix] {
                    Fixture::new(large, small, common, layout).verify(large, small, common);
                }
            }
        }
    }
}

const WARMUPS: usize = 5;
const SAMPLES: usize = 31;

fn compare(large: usize, small: usize, common: usize, layout: Layout) {
    let fixture = Fixture::new(large, small, common, layout);
    let expected = fixture.verify(large, small, common);
    let (a, b) = fixture.columns();
    let mut times = [[0u128; SAMPLES]; 2];
    for round in 0..WARMUPS + SAMPLES {
        for i in [round % 2, 1 - round % 2] {
            let plan = black_box([PairPlan::ProbeLeft, PairPlan::Merge][i]);
            let start = Instant::now();
            let sum = pair_iter(a, b, plan)
                .map(|(_, x, y)| *x + y.unsigned_abs() + 1)
                .sum::<u64>();
            let actual = black_box(sum);
            let ns = start.elapsed().as_nanos();
            assert_eq!(actual, expected);
            if round >= WARMUPS {
                times[i][round - WARMUPS] = ns;
            }
        }
    }
    for t in &mut times {
        t.sort_unstable();
    }
    let [probe, merge] = times;
    let mid = SAMPLES / 2;
    let tail = (95 * SAMPLES).div_ceil(100) - 1;
    println!(
        "{large},{small},{common},{},{},{},{}",
        probe[mid], probe[tail], merge[mid], merge[tail]
    );
}

#[test]
#[ignore = "manual release measurements"]
fn compare_pairs() {
    println!("\nlarge,small,common,probe_ns,probe_p95_ns,merge_ns,merge_p95_ns");
    for large in [1000, 10_000] {
        for small in [
            large / 100,
            large / 20,
            large / 10,
            large / 8,
            large / 4,
            large / 2,
            large * 3 / 4,
            large - 1,
            large,
        ] {
            for common in [0, small / 2, small] {
                compare(large, small, common, Layout::Spread);
            }
        }
    }
}

#[test]
fn selection_is_symmetric_at_quarter_boundary() {
    for large in [1, 4, 5, 999, 1_000, 10_000, usize::MAX] {
        let threshold = large.div_ceil(4);
        assert_eq!(PairPlan::select(large, threshold), PairPlan::Merge);
        assert_eq!(PairPlan::select(threshold, large), PairPlan::Merge);
        assert_eq!(PairPlan::select(large, threshold - 1), PairPlan::ProbeLeft);
        assert_eq!(PairPlan::select(threshold - 1, large), PairPlan::ProbeRight);
    }
}

#[test]
#[ignore = "manual release measurements"]
fn clustered_pairs() {
    println!("\nlayout,large,small,common,probe_ns,probe_p95_ns,merge_ns,merge_p95_ns");
    for (label, layout) in [("prefix", Layout::Prefix), ("suffix", Layout::Suffix)] {
        for small in [100, 1000, 1250, 2500, 5000, 9999] {
            for common in [0, small / 2, small] {
                print!("{label},");
                compare(10_000, small, common, layout);
            }
        }
    }
}
