use ptime::{Calendar, Date};

use ptime::events::{EventCategory, all_events, event_by_id, events_by_category, events_on};

fn date(year: i32, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

#[test]
fn catalog_not_empty() {
    assert!(!all_events().is_empty());
}

#[test]
fn unique_event_ids() {
    let events = all_events();

    for (index, event) in events.iter().enumerate() {
        assert!(!events[index + 1..].iter().any(|other| other.id == event.id));
    }
}

#[test]
fn find_nowruz() {
    let event = event_by_id("nowruz").unwrap();
    assert_eq!(event.name_fa, "نوروز");
}

#[test]
fn solar_nowruz() {
    let events = events_on(&date(1405, 1, 1), Calendar::SolarHijri);

    assert!(events.iter().any(|e| e.id == "nowruz"));
}

#[test]
fn imperial_nowruz() {
    let events = events_on(&date(2585, 1, 1), Calendar::Imperial);

    assert!(events.iter().any(|e| e.id == "nowruz"));
}

#[test]
fn gregorian_nowruz() {
    let events = events_on(&date(2026, 3, 21), Calendar::Gregorian);

    assert!(events.iter().any(|e| e.id == "nowruz"));
}

#[test]
fn solar_yalda() {
    let events = events_on(&date(1405, 9, 30), Calendar::SolarHijri);

    assert!(events.iter().any(|e| e.id == "yalda"));
}

#[test]
fn gregorian_yalda() {
    let events = events_on(&date(2026, 12, 21), Calendar::Gregorian);

    assert!(events.iter().any(|e| e.id == "yalda"));
}

#[test]
fn invalid_date_has_no_events() {
    let events = events_on(&date(1405, 13, 1), Calendar::SolarHijri);

    assert!(events.is_empty());
}

#[test]
fn filter_cultural_events() {
    let events = events_by_category(EventCategory::Cultural);

    assert!(events.iter().any(|e| e.id == "nowruz"));
    assert!(events.iter().any(|e| e.id == "yalda"));
}

#[test]
fn ordinary_date() {
    let events = events_on(&date(1405, 9, 14), Calendar::SolarHijri);

    assert!(events.is_empty());
}

#[test]
fn every_event_has_source() {
    assert!(all_events().iter().all(|event| !event.source.is_empty()));
}

#[test]
fn nowruz_public_holiday() {
    let holidays = ptime::holidays_on(&date(1405, 1, 1), Calendar::SolarHijri);

    assert!(!holidays.is_empty());
}

#[test]
fn imperial_public_holiday() {
    let holidays = ptime::holidays_on(&date(2585, 1, 1), Calendar::Imperial);

    assert!(!holidays.is_empty());
}

#[test]
fn gregorian_public_holiday() {
    let holidays = ptime::holidays_on(&date(2026, 3, 21), Calendar::Gregorian);

    assert!(!holidays.is_empty());
}

#[test]
fn yalda_is_not_public_holiday() {
    assert!(ptime::holidays_on(&date(1405, 9, 30), Calendar::SolarHijri,).is_empty());
}

#[test]
fn historical_holiday_not_inferred() {
    assert!(ptime::holidays_on(&date(1300, 1, 12), Calendar::SolarHijri,).is_empty());
}

#[test]
fn upcoming_yalda() {
    let days = ptime::upcoming_events(&date(1405, 9, 14), Calendar::SolarHijri, 30).unwrap();

    assert!(
        days.iter().any(|day| {
            day.days_until == 16 && day.events.iter().any(|event| event.id == "yalda")
        })
    );
}

#[test]
fn upcoming_across_leap_year_boundary() {
    let days = ptime::upcoming_events(&date(1403, 12, 29), Calendar::SolarHijri, 3).unwrap();

    assert!(
        days.iter().any(|day| {
            day.days_until == 2 && day.events.iter().any(|event| event.id == "nowruz")
        })
    );
}

#[test]
fn upcoming_across_common_year_boundary() {
    let days = ptime::upcoming_events(&date(1404, 12, 29), Calendar::SolarHijri, 3).unwrap();

    assert!(
        days.iter().any(|day| {
            day.days_until == 1 && day.events.iter().any(|event| event.id == "nowruz")
        })
    );
}

#[test]
fn upcoming_invalid_date() {
    assert!(ptime::upcoming_events(&date(1405, 13, 1), Calendar::SolarHijri, 30,).is_none());
}

#[test]
fn upcoming_range_limit() {
    assert!(ptime::upcoming_events(&date(1405, 1, 1), Calendar::SolarHijri, 3661,).is_none());
}

#[test]
fn historical_constitution_holiday() {
    assert!(!ptime::holidays_on(&date(1976, 8, 5), Calendar::Gregorian).is_empty());
    assert!(ptime::holidays_on(&date(1405, 5, 14), Calendar::SolarHijri).is_empty());
}

#[test]
fn historical_events_are_not_annual() {
    let event = event_by_id("oil-nationalization-senate").unwrap();
    assert!(event.matches(&date(1951, 3, 20), Calendar::Gregorian));
    assert!(!event.matches(&date(2026, 3, 20), Calendar::Gregorian));
}

#[test]
fn heritage_festivals() {
    for (m, d, id) in [(4, 13, "tirgan"), (7, 16, "mehregan"), (11, 10, "sadeh")] {
        assert!(
            events_on(&date(1405, m, d), Calendar::SolarHijri)
                .iter()
                .any(|e| e.id == id)
        );
    }
}

#[test]
fn search_normalizes_persian_and_filters() {
    assert!(
        ptime::search_events("NOWRUZ", Some(EventCategory::Cultural),)
            .iter()
            .any(|e| e.id == "nowruz")
    );

    assert!(
        ptime::search_events("يلدا", None)
            .iter()
            .any(|e| e.id == "yalda")
    );

    assert!(ptime::search_events("nowruz", Some(EventCategory::Historical),).is_empty());
}
