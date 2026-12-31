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
}
