//! Replay fixed-tick player inputs in independent headless applications.
mod simulation;
use simulation::{TICKS, parse_inputs, run};

const SCRIPT: &str = include_str!("../inputs.txt");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let inputs = parse_inputs(SCRIPT)?;
    let reference = run(inputs, &[TICKS as u64])?;
    let split = run(inputs, &[0, 3, 1, 2, 0, 5, 1])?;
    assert_eq!(reference, split);
    println!("matched {} checkpoints", reference.len());
    Ok(())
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
