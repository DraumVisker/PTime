use ptime::history::{HISTORY, search_history};
#[test]
fn ancient_record_has_year_precision() {
    let records = search_history("کوروش");
    assert!(records.iter().any(|r| r.year == -539));
}
#[test]
fn historical_period_search() {
    assert!(search_history("pahlavi").iter().any(|r| r.year == 1976));
}
#[test]
fn unique_history_ids() {
    for (i, r) in HISTORY.iter().enumerate() {
        assert_ne!(r.year, 0);
        assert!(!r.source.is_empty());
        assert!(!HISTORY[i + 1..].iter().any(|other| other.id == r.id));
    }
}
#[test]
fn royal_holiday_is_historical_only() {
    use ptime::{Calendar, Date, holidays_on};
    assert!(
        holidays_on(
            &Date {
                year: 1976,
                month: 10,
                day: 26
            },
            Calendar::Gregorian
        )
        .iter()
        .any(|h| h.name_en.contains("Shahanshah"))
    );
    assert!(
        holidays_on(
            &Date {
                year: 2026,
                month: 10,
                day: 26
            },
            Calendar::Gregorian
        )
        .iter()
        .all(|h| !h.name_en.contains("Shahanshah"))
    );
}
