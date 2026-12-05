use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn date_only() {
    let out = run(&["--date-only", "-c", "gregorian", "--digits", "latin"]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.trim().split('/').count(), 3);
    assert_eq!(text.lines().count(), 1);
}
#[test]
fn time_only_pipe() {
    let out = run(&["--time-only", "--digits", "latin"]);
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout)
            .unwrap()
            .trim()
            .split(':')
            .count(),
        3
    );
}
#[test]
fn compact_without_progress() {
    let out = run(&[
        "--layout",
        "compact",
        "--no-progress",
        "--no-events",
        "--lang",
        "en",
        "--once",
    ]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("Days remaining"));
    assert!(!text.contains("Upcoming Events"));
}
#[test]
fn invalid_watch() {
    assert!(!run(&["--watch", "0"]).status.success());
    assert!(!run(&["--watch", "3601"]).status.success());
}
#[test]
fn conflicting_flags() {
    assert!(!run(&["--date-only", "--time-only"]).status.success());
    assert!(!run(&["--time-only", "--no-clock"]).status.success());
}
#[test]
fn unrelated_command_rejects_flags() {
    assert!(!run(&["events", "--no-progress"]).status.success());
}
