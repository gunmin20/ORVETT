//! Replay fixed-tick player inputs in independent headless applications.
mod simulation;
use simulation::{TICKS, first_difference, parse_inputs, run};
use std::{env, fs, process::ExitCode};

const SCRIPT: &str = include_str!("../inputs.txt");

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next();
    if args.next().is_some() {
        return Err("usage: scenario [candidate.txt]".into());
    }
    let inputs = parse_inputs(SCRIPT)?;
    let candidate = if let Some(path) = &path {
        parse_inputs(&fs::read_to_string(path)?)?
    } else {
        parse_inputs(include_str!("../changed.txt"))?
    };

    let reference = run(inputs, &[TICKS as u64])?;
    let split = run(inputs, &[0, 3, 1, 2, 0, 5, 1])?;
    assert_eq!(reference, split);
    println!("baseline matched {} checkpoints", reference.len());

    let replay = run(candidate, &[1; TICKS])?;
    if let Some((expected, actual)) = first_difference(&reference, &replay) {
        println!(
            "first difference tick={} expected=({}, {}) actual=({}, {})",
            expected.tick,
            expected.motion.position,
            expected.motion.velocity,
            actual.motion.position,
            actual.motion.velocity
        );
        if path.is_some() {
            return Ok(ExitCode::from(2));
        }
        assert_eq!(expected.tick, 7);
    } else if path.is_some() {
        println!("candidate matched {} checkpoints", replay.len());
    } else {
        return Err("expected the demonstration input to diverge".into());
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_ticks_and_malformed_changes() {
        for bad in [
            "0 1",
            "13 1",
            "1 2\n1 3",
            "2 2\n1 1",
            "x 1",
            "3",
            "1 2 3",
            "1 2147483648",
        ] {
            assert!(parse_inputs(bad).is_err(), "{bad}");
        }
        assert!(
            parse_inputs("# comment\n\n1 2\n2 no")
                .unwrap_err()
                .contains("line 4")
        );
    }

    #[test]
    fn known_trajectory_including_last_tick() {
        let trace = run(parse_inputs(SCRIPT).unwrap(), &[12]).unwrap();
        let expected = [
            (2, 2),
            (4, 2),
            (6, 2),
            (7, 1),
            (8, 1),
            (9, 1),
            (7, -2),
            (5, -2),
            (3, -2),
            (3, 0),
            (3, 0),
            (4, 1),
        ];
        assert!(
            trace
                .iter()
                .map(|c| (c.motion.position, c.motion.velocity))
                .eq(expected)
        );
    }

    #[test]
    fn all_batch_partitions_agree() {
        let inputs = parse_inputs(SCRIPT).unwrap();
        let expected = run(inputs, &[12]).unwrap();
        // Each of the eleven gaps can independently end a batch.
        for cuts in 0..(1 << (TICKS - 1)) {
            let mut batches = Vec::new();
            let mut start = 0;
            for tick in 1..=TICKS {
                if tick == TICKS || cuts & (1 << (tick - 1)) != 0 {
                    batches.push((tick - start) as u64);
                    start = tick;
                }
            }
            assert_eq!(
                run(inputs, &batches).unwrap(),
                expected,
                "batches={batches:?}"
            );
        }
    }

    #[test]
    fn fractional_frames_and_catch_up_match_single_steps() {
        use std::time::Duration;
        let inputs = parse_inputs(SCRIPT).unwrap();
        let mut app = simulation::setup(inputs);
        for ms in [35, 65, 250, 50, 400, 400] {
            app.step(Duration::from_millis(ms)).unwrap();
            assert_eq!(app.clock().diagnostics().dropped, 0);
        }
        assert_eq!(app.clock().frame(), 6);
        assert_eq!(simulation::finish(app), run(inputs, &[1; TICKS]).unwrap());
    }

    #[test]
    fn each_changed_input_is_detected_on_its_own_tick() {
        let inputs = parse_inputs(SCRIPT).unwrap();
        let reference = run(inputs, &[12]).unwrap();
        assert_eq!(first_difference(&reference, &reference), None);
        for index in 0..TICKS {
            let mut changed = inputs;
            changed[index] += 1;
            let replay = run(changed, &[5, 7]).unwrap();
            let (before, after) = first_difference(&reference, &replay).unwrap();
            assert_eq!(before.tick, index as u64 + 1);
            assert_eq!(after.motion.position, before.motion.position + 1);
            assert_eq!(after.motion.velocity, before.motion.velocity + 1);
        }
    }

    #[test]
    fn transient_difference_survives_reconvergence() {
        let baseline = run([0; TICKS], &[12]).unwrap();
        let replay = run(parse_inputs("3 1\n4 -2\n5 1").unwrap(), &[3, 9]).unwrap();
        assert_eq!(baseline[4..], replay[4..]);
        assert_eq!(first_difference(&baseline, &replay).unwrap().0.tick, 3);
    }

    #[test]
    fn extreme_impulses_fit_the_fixed_horizon() {
        for change in [i32::MIN, i32::MAX] {
            let trace = run([change; TICKS], &[100]).unwrap();
            assert_eq!(trace[TICKS - 1].motion.position, 78 * i64::from(change));
        }
    }

    #[test]
    fn dropped_intervals_do_not_skip_inputs_or_create_checkpoints() {
        use std::time::Duration;
        let inputs = parse_inputs(SCRIPT).unwrap();
        let reference = run(inputs, &[12]).unwrap();
        let mut app = simulation::setup(inputs);
        app.step(Duration::from_millis(975)).unwrap();
        assert_eq!(app.clock().diagnostics().dropped, 5);
        assert_eq!(app.clock().tick(), 4);
        assert_eq!(app.clock().remainder(), Duration::from_millis(75));
        assert_eq!(
            app.world()
                .resource::<Vec<simulation::Checkpoint>>()
                .unwrap(),
            &reference[..4]
        );
        app.step(Duration::from_millis(25)).unwrap();
        assert_eq!(app.clock().tick(), 5);
        app.run_ticks(7).unwrap();
        assert_eq!(simulation::finish(app), reference);
    }

    #[test]
    fn exit_during_catch_up_keeps_the_last_checkpoint() {
        use std::time::Duration;
        let inputs = parse_inputs(SCRIPT).unwrap();
        let mut app = simulation::setup(inputs);
        app.run_ticks(11).unwrap();
        app.step(Duration::from_millis(650)).unwrap();
        let d = app.clock().diagnostics();
        assert_eq!((d.executed, d.dropped, d.cancelled), (1, 2, 3));
        assert_eq!(simulation::finish(app), run(inputs, &[12]).unwrap());
    }
}
