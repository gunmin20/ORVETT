use std::process::Command;

#[test]
fn rejected_reset_is_reported_and_simulation_continues() {
    let output = Command::new(env!("CARGO_BIN_EXE_registration"))
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout.lines().collect::<Vec<_>>(),
        [
            "cannot register a system for Update while the app is Running",
            "ticks=5 count=5",
        ]
    );
}
