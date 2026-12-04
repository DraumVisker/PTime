use ptime::{Calendar, Date, TodaySnapshot, date_at, timezone_name, to_jdn};

fn fields(date: &Date) -> (i32, u8, u8) {
    (date.year, date.month, date.day)
}

fn timestamp(hour: i64, minute: i64, second: i64) -> i64 {
    let date = Date {
        year: 2026,
        month: 12,
        day: 4,
    };

    let jdn = to_jdn(&date, Calendar::Gregorian).unwrap();

    (jdn - 2440588) * 86400 + hour * 3600 + minute * 60 + second
}

#[test]
fn timezone_defaults() {
    assert_eq!(timezone_name(Calendar::Gregorian), "UTC");

    assert_eq!(timezone_name(Calendar::SolarHijri), "Asia/Tehran");

    assert_eq!(timezone_name(Calendar::Imperial), "Asia/Tehran");
}

#[test]
fn before_tehran_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(20, 29, 59)).unwrap();

    assert_eq!(fields(&snapshot.solar_hijri), (1405, 9, 13));
}

#[test]
fn at_tehran_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(20, 30, 0)).unwrap();

    assert_eq!(fields(&snapshot.solar_hijri), (1405, 9, 14));

    assert_eq!(fields(&snapshot.imperial), (2585, 9, 14));

    assert_eq!(fields(&snapshot.gregorian), (2026, 12, 4));
}

#[test]
fn before_utc_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(23, 59, 59)).unwrap();

    assert_eq!(fields(&snapshot.gregorian), (2026, 12, 4));

    assert_eq!(fields(&snapshot.solar_hijri), (1405, 9, 14));
}

#[test]
fn at_utc_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(24, 0, 0)).unwrap();

    assert_eq!(fields(&snapshot.gregorian), (2026, 12, 5));

    assert_eq!(fields(&snapshot.solar_hijri), (1405, 9, 14));
}

#[test]
fn utc_date_at_unix_epoch() {
    let date = date_at(0, Calendar::Gregorian).unwrap();

    assert_eq!(fields(&date), (1970, 1, 1));
}

#[test]
fn tehran_clock_at_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(20, 30, 0)).unwrap();

    assert_eq!(snapshot.tehran_clock.format(), "00:00:00");
}

#[test]
fn utc_clock_at_tehran_midnight() {
    let snapshot = TodaySnapshot::at(timestamp(20, 30, 0)).unwrap();

    assert_eq!(snapshot.utc_clock.format(), "20:30:00");
}

#[test]
fn modern_tehran_offset() {
    let snapshot = TodaySnapshot::at(timestamp(21, 0, 0)).unwrap();

    assert_eq!(snapshot.tehran_clock.offset_seconds, 12600);

    assert_eq!(snapshot.tehran_clock.offset_string(), "UTC+03:30");
}

#[test]
fn utc_offset() {
    let snapshot = TodaySnapshot::at(timestamp(21, 0, 0)).unwrap();

    assert_eq!(snapshot.utc_clock.offset_seconds, 0);

    assert_eq!(snapshot.utc_clock.offset_string(), "UTC+00:00");
}

#[test]
fn imperial_and_solar_clocks_match() {
    let snapshot = TodaySnapshot::at(timestamp(21, 0, 0)).unwrap();

    assert_eq!(
        snapshot.clock(Calendar::SolarHijri),
        snapshot.clock(Calendar::Imperial)
    );
}

#[test]
fn invalid_timestamp_rejected() {
    assert!(TodaySnapshot::at(i64::MAX).is_none());

    assert!(TodaySnapshot::at(i64::MIN).is_none());
}

#[test]
fn royal_snapshot_uses_independent_dates() {
    use ptime::renderer::language::RenderOptions;
    use ptime::renderer::royal::render_today_snapshot;

    let snapshot = TodaySnapshot::at(timestamp(21, 0, 0)).unwrap();

    let options = RenderOptions::for_calendar(Calendar::SolarHijri).without_colors();

    let output = render_today_snapshot(&snapshot, Calendar::SolarHijri, &options, 120).unwrap();

    assert!(output.contains("1405/09/14"));
    assert!(output.contains("2585/09/14"));
    assert!(output.contains("2026/12/04"));
    assert!(output.contains("00:30:00"));
    assert!(output.contains("21:00:00"));
    assert!(output.contains("Asia/Tehran"));
    assert!(!output.contains("UTC+03:30"));
}

#[test]
fn compact_snapshot_uses_independent_dates() {
    use ptime::renderer::language::RenderOptions;
    use ptime::renderer::royal::render_today_snapshot;

    let snapshot = TodaySnapshot::at(timestamp(21, 0, 0)).unwrap();

    let options = RenderOptions::for_calendar(Calendar::SolarHijri).without_colors();

    let output = render_today_snapshot(&snapshot, Calendar::SolarHijri, &options, 30).unwrap();

    assert!(output.contains("1405/09/14"));
    assert!(output.contains("2585/09/14"));
    assert!(output.contains("2026/12/04"));
}
