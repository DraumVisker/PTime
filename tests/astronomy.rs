use chrono::{TimeZone, Utc};
use ptime::astronomy::march_equinox;
#[test]
fn reference_equinoxes() {
    for (year, hour, minute) in [(2024, 3, 6), (2025, 9, 1), (2026, 14, 46)] {
        let reference = Utc.with_ymd_and_hms(year, 3, 20, hour, minute, 0).unwrap();
        let estimate = march_equinox(year).unwrap();
        assert!((estimate - reference).num_seconds().abs() < 600);
    }
}
#[test]
fn range_is_explicit() {
    assert!(march_equinox(2004).is_none());
    assert!(march_equinox(2051).is_none());
    assert!(march_equinox(2005).is_some());
    assert!(march_equinox(2050).is_some());
}
