use std::process::{Command, Output};

fn scenario(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_scenario"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn default_demo_is_repeatable_across_processes() {
    let first = scenario(&[]);
    assert!(first.status.success());
    assert_eq!(first.stdout, scenario(&[]).stdout);
    assert!(
        String::from_utf8(first.stdout)
            .unwrap()
            .contains("first difference tick=7 expected=(7, -2) actual=(8, -1)")
    );
}

#[test]
fn file_comparison_has_distinct_exit_codes() {
    let same = scenario(&["inputs.txt"]);
    assert!(same.status.success());
    assert!(
        String::from_utf8(same.stdout)
            .unwrap()
            .contains("candidate matched 12 checkpoints")
    );
    let changed = scenario(&["changed.txt"]);
    assert_eq!(changed.status.code(), Some(2));
    assert!(
        String::from_utf8(changed.stdout)
            .unwrap()
            .contains("first difference tick=7")
    );
    let invalid = scenario(&["Cargo.toml"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert!(
        String::from_utf8(invalid.stderr)
            .unwrap()
            .contains("line 1")
    );
}
