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

#[cfg(test)]
mod tests {
    use super::*;

    fn step(app: &mut App, ms: u64) {
        app.step(Duration::from_millis(ms)).unwrap();
    }

    #[test]
    fn no_tick_frames_change_only_the_blend() {
        let mut app = setup(parse_inputs(SCRIPT).unwrap());
        let samples = extract(&mut app);
        step(&mut app, 50);
        assert_eq!(
            samples.get(),
            Positions {
                previous: 0,
                current: 0
            }
        );
        step(&mut app, 100);
        let pair = samples.get();
        assert_eq!(pair.display(app.clock().interpolation_alpha()), 1.0);
        step(&mut app, 25);
        assert_eq!(app.clock().diagnostics().executed, 0);
        assert_eq!(samples.get(), pair);
        assert_eq!(pair.display(app.clock().interpolation_alpha()), 1.5);
        assert_eq!(app.world().query::<Motion>().next().unwrap().1.position, 2);
    }

    #[test]
    fn exact_boundary_retains_the_last_two_ticks_of_a_frame() {
        let mut app = setup(parse_inputs(SCRIPT).unwrap());
        let samples = extract(&mut app);
        step(&mut app, 400);
        assert_eq!(
            samples.get(),
            Positions {
                previous: 6,
                current: 7
            }
        );
        assert_eq!(
            samples.get().display(app.clock().interpolation_alpha()),
            6.0
        );
        step(&mut app, 0);
        assert_eq!(
            samples.get(),
            Positions {
                previous: 6,
                current: 7
            }
        );
    }

    #[test]
    fn capped_frame_interpolates_backwards_without_extrapolating() {
        let mut app = setup(parse_inputs(SCRIPT).unwrap());
        let samples = extract(&mut app);
        step(&mut app, 400);
        step(&mut app, 975);
        let d = app.clock().diagnostics();
        assert_eq!((d.executed, d.dropped), (4, 5));
        assert_eq!(
            samples.get(),
            Positions {
                previous: 7,
                current: 5
            }
        );
        assert_eq!(
            samples.get().display(app.clock().interpolation_alpha()),
            5.5
        );
    }

    #[test]
    fn final_sample_is_available_when_exit_skips_update() {
        let inputs = parse_inputs(SCRIPT).unwrap();
        let mut app = setup(inputs);
        let samples = extract(&mut app);
        app.run_ticks(11).unwrap();
        step(&mut app, 350);
        assert_eq!(app.state(), Lifecycle::Stopped);
        assert_eq!(app.clock().diagnostics().cancelled, 2);
        let pair = samples.get();
        let alpha = app.clock().interpolation_alpha();
        assert_eq!(finish(app), run(inputs, &[12]).unwrap());
        assert_eq!(pair.display(alpha), 3.5);
    }

    #[test]
    fn frame_schedules_preserve_every_checkpoint() {
        let inputs = parse_inputs(SCRIPT).unwrap();
        let reference = run(inputs, &[12]).unwrap();
        for frames in [
            &[100; 12][..],
            &[25; 48],
            &[400; 3],
            &[50, 100, 25, 225, 975, 25, 300],
        ] {
            let mut app = setup(inputs);
            let stats = app.world().stats();
            let samples = extract(&mut app);
            for &ms in frames {
                step(&mut app, ms);
                let tick = app.clock().tick() as usize;
                let position_at = |t: usize| {
                    if t == 0 {
                        0
                    } else {
                        reference[t - 1].motion.position
                    }
                };
                let pair = samples.get();
                assert_eq!(pair.previous, position_at(tick.saturating_sub(1)));
                assert_eq!(pair.current, position_at(tick));
                let x = pair.display(app.clock().interpolation_alpha());
                assert!(
                    (pair.previous.min(pair.current) as f64
                        ..=pair.previous.max(pair.current) as f64)
                        .contains(&x)
                );
                assert_eq!(app.world().stats(), stats);
            }
            assert_eq!(finish(app), reference);
        }
    }
}
