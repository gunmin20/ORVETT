use std::process::Command;

#[test]
fn update_exit_and_lifecycle_records() {
    let output = Command::new(env!("CARGO_BIN_EXE_hello_orvett"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "frame=1 x=2",
            "frame=2 x=4",
            "frame=3 x=6",
            "Goodbye from Orvett!"
        ]
    );
    assert_eq!(
        String::from_utf8(output.stderr)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        [
            "level=INFO event=lifecycle state=Running frame=0 tick=0",
            "level=INFO event=lifecycle state=Stopped frame=3 tick=3"
        ]
    );
}
