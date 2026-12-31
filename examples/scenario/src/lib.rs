//! Shared integer fixture for the scenario and presentation examples.

use orvett::prelude::*;

pub const SCRIPT: &str = include_str!("../inputs.txt");
pub const TICKS: usize = 12;
pub type Inputs = [i32; TICKS];

/// Reject the entire input before creating a world or registering systems.
pub fn parse_inputs(text: &str) -> Result<Inputs, String> {
    let mut inputs = [0; TICKS];
    let mut previous = 0;
    for (index, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let invalid = || {
            format!(
                "line {} requires an increasing tick in 1..={TICKS} and an i32 velocity change",
                index + 1
            )
        };
        let mut fields = line.split_whitespace();
        let tick: usize = fields
            .next()
            .and_then(|v| v.parse().ok())
            .ok_or_else(invalid)?;
        if tick <= previous || tick > TICKS {
            return Err(invalid());
        }
        inputs[tick - 1] = fields
            .next()
            .and_then(|v| v.parse().ok())
            .ok_or_else(invalid)?;
        if fields.next().is_some() {
            return Err(invalid());
        }
        previous = tick;
    }
    Ok(inputs)
}

// Twelve i32 impulses and their accumulated positions fit in i64.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Motion {
    pub position: i64,
    pub velocity: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Checkpoint {
    pub tick: u64,
    pub motion: Motion,
}

pub fn setup(inputs: Inputs) -> App {
    let mut app = App::new(EngineConfig::new(10, 4).unwrap());
    app.set_logger(|_| {});
    let world = app.world_mut();
    let player = world.spawn();
    world.insert(player, Motion::default()).unwrap();
    world.insert_resource(Vec::<Checkpoint>::with_capacity(TICKS));

    app.add_system(Stage::FixedUpdate, move |w, ctx| {
        let motion = w.get_mut::<Motion>(player).unwrap();
        let tick = ctx.clock.tick();
        motion.velocity += i64::from(inputs[(tick - 1) as usize]);
        motion.position += motion.velocity;
        if tick == TICKS as u64 {
            ctx.request_exit();
        }
    });
    // Exit requests finish the current stage, so this also captures tick 12.
    app.add_system(Stage::FixedUpdate, move |w, ctx| {
        let checkpoint = Checkpoint {
            tick: ctx.clock.tick(),
            motion: *w.get::<Motion>(player).unwrap(),
        };
        w.resource_mut::<Vec<Checkpoint>>()
            .unwrap()
            .push(checkpoint);
    });
    app
}

pub type Trace = [Checkpoint; TICKS];

pub fn finish(mut app: App) -> Trace {
    assert_eq!(app.state(), Lifecycle::Stopped);
    let trace = app
        .world_mut()
        .remove_resource::<Vec<Checkpoint>>()
        .unwrap();

    assert!(trace.iter().map(|c| c.tick).eq(1..=TICKS as u64));
    trace
        .try_into()
        .expect("expected exactly twelve checkpoints")
}

pub fn run(inputs: Inputs, batches: &[u64]) -> Result<Trace, EngineError> {
    let mut app = setup(inputs);
    for &count in batches {
        if app.run_ticks(count)? == Lifecycle::Stopped {
            break;
        }
    }
    Ok(finish(app))
}

pub fn first_difference(reference: &Trace, replay: &Trace) -> Option<(Checkpoint, Checkpoint)> {
    reference
        .iter()
        .copied()
        .zip(replay.iter().copied())
        .find(|(a, b)| a != b)
}
