use std::process::Command;
fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(args)
        .env("NO_COLOR", "1")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
#[test]
fn structured_today() {
    for format in ["json", "jsonl"] {
        let output = run(&["today", "-c", "solar", "--format", format]);
        let parsed: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(parsed["timezone"], "Asia/Tehran");
    }
}
#[test]
fn history_jsonl() {
    let output = run(&["history", "achaemenid", "--format", "jsonl"]);
    assert!(output.lines().count() > 1);
    for line in output.lines() {
        let value: serde_json::Value = serde_json::from_str(line).unwrap();
        assert_eq!(value["period"], "achaemenid");
    }
}
#[test]
fn xml_yaml_toml() {
    for (format, prefix) in [("xml", "<?xml"), ("yaml", "---"), ("toml", "data = ")] {
        let output = run(&["events", "1405/09/30", "-c", "solar", "--format", format]);
        assert!(output.starts_with(prefix));
        assert!(output.contains("Yalda"));
    }
}
#[test]
fn csv_history() {
    let output = run(&["history", "achaemenid", "--format", "csv"]);
    assert!(output.lines().next().unwrap().contains("\"name_fa\""));
    assert!(output.contains("BCE"));
}
#[test]
fn ics_uses_gregorian_all_day_dates() {
    let output = run(&["events", "1405/09/30", "-c", "solar", "--format", "ics"]);
    assert!(output.contains("DTSTART;VALUE=DATE:20261221\r\n"));
    assert!(output.contains("SUMMARY:Yalda Night\r\n"));
    assert!(output.ends_with("END:VCALENDAR\r\n"));
    assert!(output.lines().all(|line| line.len() <= 75));
}
#[test]
fn incompatible_ics_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_ptime"))
        .args(["history", "--format", "ics"])
        .output()
        .unwrap();
    assert!(!output.status.success());
}
