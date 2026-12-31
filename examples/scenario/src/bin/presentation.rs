//! Extract two samples per moving object and interpolate without a display.
use orvett::prelude::*;
use scenario::{Motion, SCRIPT, TICKS, finish, parse_inputs, run, setup};
use std::{cell::Cell, rc::Rc, time::Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Positions {
    previous: i64,
    current: i64,
}

impl Positions {
    // Display math receives a copy and never borrows the simulation world.
    fn display(self, alpha: f64) -> f64 {
        let from = self.previous as f64;
        from + (self.current as f64 - from) * alpha
    }
}

// This fixture has exactly one player. Keep the two samples outside the ECS.
fn extract(app: &mut App) -> Rc<Cell<Positions>> {
    fn position(world: &World) -> i64 {
        world
            .query::<Motion>()
            .next()
            .expect("scenario player")
            .1
            .position
    }
    let initial = position(app.world());
    let samples = Rc::new(Cell::new(Positions {
        previous: initial,
        current: initial,
    }));
    let output = Rc::clone(&samples);
    // Register after movement. Capture every tick even on multi-tick frames.
    app.add_system(Stage::FixedUpdate, move |world, _| {
        output.set(Positions {
            previous: output.get().current,
            current: position(world),
        });
    });
    samples
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = parse_inputs(SCRIPT)?;
    let reference = run(inputs, &[TICKS as u64])?;
    let mut app = setup(inputs);
    let samples = extract(&mut app);
    for ms in [50, 100, 25, 225, 975, 25, 300] {
        app.step(Duration::from_millis(ms))?;
        let clock = app.clock();
        let pair = samples.get();
        let alpha = clock.interpolation_alpha();
        let d = clock.diagnostics();
        println!(
            "frame={} tick={} steps={} dropped={} previous={} current={} alpha={alpha:.2} display={:.2}",
            clock.frame(),
            clock.tick(),
            d.executed,
            d.dropped,
            pair.previous,
            pair.current,
            pair.display(alpha)
        );
    }
    assert_eq!(finish(app), reference);
    println!("matched {TICKS} simulation checkpoints");
    Ok(())
}
