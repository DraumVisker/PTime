use ptime::{Calendar, Date, events_on};
#[test]
fn abangan_is_cultural() {
    let date = Date {
        year: 1405,
        month: 8,
        day: 10,
    };
    assert!(
        events_on(&date, Calendar::SolarHijri)
            .iter()
            .any(|e| e.id == "abangan")
    );
}
#[test]
fn historical_search_uses_normalization() {
    assert!(
        ptime::history::search_history("داريوش")
            .iter()
            .any(|r| r.id == "darius-accession")
    );
    assert!(
        ptime::history::search_history("آريا‌مهر")
            .iter()
            .any(|r| r.id == "aryamehr-title")
    );
}
