use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

struct Environment {
    path: PathBuf,
}

impl Environment {
    fn new() -> Self {
        loop {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

            let path = std::env::temp_dir().join(format!("ptime-cli-{}-{id}", std::process::id(),));

            match std::fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    continue;
                }
                Err(error) => panic!("{error}"),
            }
        }
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ptime"))
            .args(args)
            .env("XDG_CONFIG_HOME", &self.path)
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    }

    fn success(&self, args: &[&str]) -> String {
        let output = self.run(args);

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr),
        );

        String::from_utf8(output.stdout).unwrap()
    }
}

impl Drop for Environment {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn cli_help() {
    let env = Environment::new();
    let output = env.success(&["--help"]);

    assert!(output.contains("COMMANDS"));
    assert!(output.contains("convert"));
    assert!(output.contains("--json"));
}

#[test]
fn cli_version() {
    let env = Environment::new();

    assert!(env.success(&["--version"]).starts_with("ptime "));
}

#[test]
fn cli_default_calendar() {
    let env = Environment::new();

    assert!(
        env.success(&["config", "show"])
            .contains("calendar = \"solar\"")
    );
}

#[test]
fn cli_configuration_persistence() {
    let env = Environment::new();

    env.success(&["config", "set", "calendar", "imperial"]);

    assert!(
        env.success(&["config", "show"])
            .contains("calendar = \"imperial\"")
    );

    env.success(&["config", "reset"]);

    assert!(
        env.success(&["config", "show"])
            .contains("calendar = \"solar\"")
    );
}

#[test]
fn cli_configuration_override() {
    let env = Environment::new();

    env.success(&["config", "set", "calendar", "imperial"]);

    let output = env.success(&["info", "2026/12/04", "--calendar", "gregorian"]);

    assert!(output.contains("2026/12/04"));

    assert!(
        env.success(&["config", "show"])
            .contains("calendar = \"imperial\"")
    );
}

#[test]
fn cli_convert() {
    let env = Environment::new();

    let output = env.success(&[
        "convert",
        "2026/12/04",
        "--from",
        "gregorian",
        "--to",
        "solar",
    ]);

    assert_eq!(output.trim(), "1405/09/13");
}

#[test]
fn cli_convert_imperial() {
    let env = Environment::new();

    let output = env.success(&[
        "convert",
        "1405/09/13",
        "--from",
        "solar",
        "--to",
        "imperial",
    ]);

    assert_eq!(output.trim(), "2585/09/13");
}

#[test]
fn cli_add_days() {
    let env = Environment::new();

    let output = env.success(&[
        "add",
        "2026/12/04",
        "--calendar",
        "gregorian",
        "--days",
        "30",
    ]);

    assert_eq!(output.trim(), "2027/01/03");
}

#[test]
fn cli_subtract_months() {
    let env = Environment::new();

    let output = env.success(&[
        "subtract",
        "2024/03/31",
        "--calendar",
        "gregorian",
        "--months",
        "1",
    ]);

    assert_eq!(output.trim(), "2024/02/29");
}

#[test]
fn cli_negative_offset() {
    let env = Environment::new();

    let output = env.success(&[
        "add",
        "2026/01/01",
        "--calendar",
        "gregorian",
        "--days",
        "-1",
    ]);

    assert_eq!(output.trim(), "2025/12/31");
}

#[test]
fn cli_difference() {
    let env = Environment::new();

    let output = env.success(&[
        "diff",
        "2026/12/01",
        "2026/12/04",
        "--calendar",
        "gregorian",
    ]);

    assert_eq!(output.trim(), "3");
}

#[test]
fn cli_weekday() {
    let env = Environment::new();

    assert_eq!(env.success(&["weekday", "1405/09/13"]).trim(), "Friday",);
}

#[test]
fn cli_persian_language() {
    let env = Environment::new();

    assert_eq!(
        env.success(&["weekday", "۱۴۰۵/۰۹/۱۳", "--lang", "fa",])
            .trim(),
        "جمعه",
    );
}

#[test]
fn cli_month() {
    let env = Environment::new();

    let output = env.success(&["month", "1405", "9", "--no-color"]);

    assert!(output.contains("Azar 1405"));
    assert!(!output.contains('\x1b'));
}

#[test]
fn cli_year() {
    let env = Environment::new();

    let output = env.success(&["year", "1405"]);

    assert!(output.contains("Farvardin 1405"));
    assert!(output.contains("Esfand 1405"));
}

#[test]
fn cli_json_output() {
    let env = Environment::new();

    let output = env.success(&["info", "1405/09/13", "--json"]);

    assert!(output.contains("\"solar_hijri\": \"1405-09-13\""));
    assert!(output.contains("\"gregorian\": \"2026-12-04\""));
    assert!(output.contains("\"jdn\": 2461379"));
    assert!(!output.contains('\x1b'));
    assert!(!output.contains("P T I M E"));
}

#[test]
fn cli_invalid_date() {
    let env = Environment::new();

    let output = env.run(&["info", "2026/02/30", "--calendar", "gregorian"]);

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn cli_unknown_option() {
    let env = Environment::new();

    assert!(!env.run(&["--unknown"]).status.success());
}

#[test]
fn cli_multiple_arithmetic_units() {
    let env = Environment::new();

    assert!(
        !env.run(&["add", "1405/09/13", "--days", "1", "--weeks", "1",])
            .status
            .success()
    );
}

#[test]
fn cli_missing_conversion_option() {
    let env = Environment::new();

    assert!(
        !env.run(&["convert", "1405/09/13", "--from", "solar",])
            .status
            .success()
    );
}

#[test]
fn cli_dashboard_once() {
    let env = Environment::new();

    let output = env.success(&["today", "--once", "--no-color"]);

    assert!(output.contains("P T I M E"));
    assert!(!output.contains('\x1b'));
}

#[test]
fn cli_live_option_rejected_for_conversion() {
    let env = Environment::new();

    let output = env.run(&[
        "convert",
        "2026/12/04",
        "--from",
        "gregorian",
        "--to",
        "solar",
        "--once",
    ]);

    assert!(!output.status.success());
}

#[test]
fn cli_events_json() {
    let env = Environment::new();
    let output = env.success(&["events", "1405/09/30", "--json"]);
    let value: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(value["events"][0]["id"], "yalda");
    assert_eq!(value["calendar"], "solar");
}

#[test]
fn tui_rejects_noninteractive_input() {
    let env = Environment::new();
    assert!(!env.run(&["tui"]).status.success());
}

#[test]
fn personal_events_round_trip() {
    let env = Environment::new();
    env.success(&["personal", "add", "1405/09/30", "Test event"]);
    let result = env.success(&["personal", "list", "--json"]);
    let rows: serde_json::Value = serde_json::from_str(&result).unwrap();
    assert_eq!(rows[0]["title"], "Test event");
    env.success(&["personal", "remove", "1"]);
    assert_eq!(env.success(&["personal", "list", "--json"]).trim(), "[]");
}
