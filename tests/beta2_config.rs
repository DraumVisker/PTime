use ptime::config::Config;
use std::process::Command;
#[test]
fn display_configuration_round_trip() {
    let mut config = Config::default();
    for (key, value) in [
        ("theme", "dracula"),
        ("layout", "compact"),
        ("watch", "5"),
        ("show-events", "false"),
        ("show-progress", "true"),
        ("show-clock", "false"),
    ] {
        config.set(key, value).unwrap();
    }
    assert_eq!(Config::parse(&config.serialize()).unwrap(), config);
    assert_eq!(config.refresh, Some(5));
    assert_eq!(config.show_events, Some(false));
}
#[test]
fn invalid_display_config() {
    let mut config = Config::default();
    assert!(config.set("watch", "0").is_err());
    assert!(config.set("theme", "unknown").is_err());
    assert!(config.set("show-clock", "yes").is_err());
}
#[test]
fn json_alias() {
    let out = Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(["today", "--format", "json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(value["timezones"].is_object());
}
#[test]
fn csv_today() {
    let out = Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(["today", "--format", "csv"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 4);
    assert!(text.contains("Asia/Tehran"));
    assert!(text.lines().all(|line| line.split(',').count() == 8));
}
