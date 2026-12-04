use std::cmp::Ordering;

use crate::calendar::calculations::*;
use crate::calendar::converter::Calendar;
use crate::calendar::date::Date;

const G: Calendar = Calendar::Gregorian;
const S: Calendar = Calendar::SolarHijri;
const I: Calendar = Calendar::Imperial;

fn date(year: i32, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

fn assert_date(result: Option<Date>, year: i32, month: u8, day: u8) {
    let result = result.expect("Expected a valid date");

    assert_eq!((result.year, result.month, result.day), (year, month, day));
}

#[test]
fn test_calendar_dispatch() {
    for (calendar, year) in [(G, 2024), (S, 1403), (I, 2583)] {
        assert_eq!(is_leap_year(year, calendar), Some(true));
        assert_eq!(days_in_year(year, calendar), Some(366));
        assert!(is_valid_date(&date(year, 1, 1), calendar));

        assert_eq!(day_of_year(&date(year, 1, 1), calendar), Some(1));
    }

    assert_eq!(days_in_month(2024, 2, G), Some(29));
    assert_eq!(days_in_month(1403, 12, S), Some(30));
    assert_eq!(days_in_month(2583, 12, I), Some(30));
}

#[test]
fn test_add_days() {
    assert_date(add_days(&date(2026, 1, 31), 1, G), 2026, 2, 1);

    assert_date(add_days(&date(2026, 12, 31), 1, G), 2027, 1, 1);

    assert_date(add_days(&date(2026, 1, 1), -1, G), 2025, 12, 31);
}

#[test]
fn test_subtract_days() {
    assert_date(subtract_days(&date(2026, 1, 1), 1, G), 2025, 12, 31);

    assert_date(subtract_days(&date(2024, 3, 1), 1, G), 2024, 2, 29);
}

#[test]
fn test_solar_and_imperial_year_transition() {
    assert_date(add_days(&date(1403, 12, 30), 1, S), 1404, 1, 1);

    assert_date(add_days(&date(2583, 12, 30), 1, I), 2584, 1, 1);

    assert_date(subtract_days(&date(1404, 1, 1), 1, S), 1403, 12, 30);
}

#[test]
fn test_week_arithmetic() {
    assert_date(add_weeks(&date(2026, 1, 1), 1, G), 2026, 1, 8);

    assert_date(subtract_weeks(&date(2026, 1, 8), 1, G), 2026, 1, 1);

    assert_date(add_weeks(&date(1405, 1, 1), 2, S), 1405, 1, 15);
}

#[test]
fn test_add_months() {
    assert_date(add_months(&date(2026, 11, 15), 3, G), 2027, 2, 15);

    assert_date(add_months(&date(1405, 11, 15), 3, S), 1406, 2, 15);
}

#[test]
fn test_month_clamping() {
    assert_date(add_months(&date(2026, 1, 31), 1, G), 2026, 2, 28);

    assert_date(add_months(&date(2024, 1, 31), 1, G), 2024, 2, 29);

    assert_date(add_months(&date(1405, 6, 31), 1, S), 1405, 7, 30);

    assert_date(add_months(&date(2585, 11, 30), 1, I), 2585, 12, 29);
}

#[test]
fn test_subtract_months() {
    assert_date(subtract_months(&date(2026, 1, 15), 1, G), 2025, 12, 15);

    assert_date(subtract_months(&date(2024, 3, 31), 1, G), 2024, 2, 29);
}

#[test]
fn test_year_arithmetic() {
    assert_date(add_years(&date(2026, 6, 15), 2, G), 2028, 6, 15);

    assert_date(subtract_years(&date(1405, 9, 15), 2, S), 1403, 9, 15);

    assert_date(add_years(&date(2585, 1, 1), 1, I), 2586, 1, 1);
}

#[test]
fn test_year_clamping() {
    assert_date(add_years(&date(2024, 2, 29), 1, G), 2025, 2, 28);

    assert_date(add_years(&date(1403, 12, 30), 1, S), 1404, 12, 29);

    assert_date(add_years(&date(2583, 12, 30), 1, I), 2584, 12, 29);
}

#[test]
fn test_days_between() {
    assert_eq!(
        days_between(&date(2026, 1, 1), G, &date(2026, 1, 31), G,),
        Some(30)
    );

    assert_eq!(
        days_between(&date(2026, 1, 31), G, &date(2026, 1, 1), G,),
        Some(-30)
    );

    assert_eq!(
        days_between(&date(2024, 1, 1), G, &date(2025, 1, 1), G,),
        Some(366)
    );
}

#[test]
fn test_cross_calendar_difference() {
    assert_eq!(
        days_between(&date(2024, 3, 20), G, &date(1403, 1, 1), S,),
        Some(0)
    );

    assert_eq!(
        days_between(&date(1403, 1, 1), S, &date(2583, 1, 2), I,),
        Some(1)
    );
}

#[test]
fn test_compare_dates() {
    assert_eq!(
        compare_dates(&date(2024, 3, 20), G, &date(1403, 1, 1), S,),
        Some(Ordering::Equal)
    );

    assert_eq!(
        compare_dates(&date(2024, 3, 19), G, &date(1403, 1, 1), S,),
        Some(Ordering::Less)
    );

    assert_eq!(
        compare_dates(&date(2024, 3, 21), G, &date(2583, 1, 1), I,),
        Some(Ordering::Greater)
    );
}

#[test]
fn test_days_remaining() {
    assert_eq!(days_remaining_in_year(&date(2026, 1, 1), G), Some(364));

    assert_eq!(days_remaining_in_year(&date(2024, 12, 31), G), Some(0));

    assert_eq!(days_remaining_in_year(&date(1403, 12, 29), S), Some(1));

    assert_eq!(days_remaining_in_year(&date(2585, 12, 29), I), Some(0));
}

#[test]
fn test_month_boundaries() {
    assert_date(first_day_of_month(&date(2024, 2, 15), G), 2024, 2, 1);

    assert_date(last_day_of_month(&date(2024, 2, 15), G), 2024, 2, 29);

    assert_date(last_day_of_month(&date(1405, 12, 15), S), 1405, 12, 29);
}

#[test]
fn test_year_boundaries() {
    assert_date(first_day_of_year(&date(2026, 6, 15), G), 2026, 1, 1);

    assert_date(last_day_of_year(&date(1403, 6, 15), S), 1403, 12, 30);

    assert_date(last_day_of_year(&date(2585, 6, 15), I), 2585, 12, 29);
}

#[test]
fn test_unix_timestamps() {
    assert_date(unix_timestamp_to_date(0, G), 1970, 1, 1);

    assert_date(unix_timestamp_to_date(86400, G), 1970, 1, 2);

    assert_date(unix_timestamp_to_date(-1, G), 1969, 12, 31);

    assert_date(unix_timestamp_to_date(-86400, G), 1969, 12, 31);

    assert_date(unix_timestamp_to_date(946684800, G), 2000, 1, 1);

    assert_date(unix_timestamp_to_date(0, S), 1348, 10, 11);

    assert_date(unix_timestamp_to_date(0, I), 2528, 10, 11);
}

#[test]
fn test_invalid_input() {
    let invalid = date(2026, 2, 30);

    assert!(add_days(&invalid, 1, G).is_none());
    assert!(subtract_days(&invalid, 1, G).is_none());
    assert!(add_months(&invalid, 1, G).is_none());
    assert!(add_years(&invalid, 1, G).is_none());
    assert!(first_day_of_month(&invalid, G).is_none());
    assert!(last_day_of_month(&invalid, G).is_none());
    assert!(first_day_of_year(&invalid, G).is_none());
    assert!(last_day_of_year(&invalid, G).is_none());

    assert_eq!(days_remaining_in_year(&invalid, G), None);

    assert_eq!(compare_dates(&invalid, G, &date(2026, 1, 1), G), None);

    assert_eq!(days_between(&invalid, G, &date(2026, 1, 1), G), None);
}

#[test]
fn test_overflow_and_calendar_limits() {
    let valid = date(2026, 1, 1);

    assert!(add_days(&valid, i64::MAX, G).is_none());
    assert!(subtract_days(&valid, i64::MIN, G).is_none());
    assert!(add_weeks(&valid, i64::MAX, G).is_none());
    assert!(subtract_weeks(&valid, i64::MIN, G).is_none());
    assert!(add_months(&valid, i64::MAX, G).is_none());
    assert!(subtract_months(&valid, i64::MIN, G).is_none());
    assert!(add_years(&valid, i64::MAX, G).is_none());
    assert!(subtract_years(&valid, i64::MIN, G).is_none());

    assert!(add_years(&date(i32::MAX, 1, 1), 1, G).is_none());

    assert!(subtract_days(&date(i32::MIN, 1, 1), 1, G).is_none());

    assert!(subtract_days(&date(-61, 1, 1), 1, S).is_none());

    assert!(add_years(&date(3177, 1, 1), 1, S).is_none());

    assert!(add_years(&date(4357, 1, 1), 1, I).is_none());

    assert!(unix_timestamp_to_date(i64::MAX, G).is_none());
}

#[test]
fn test_date_arithmetic_round_trip() {
    for (calendar, year) in [(G, 2026), (S, 1405), (I, 2585)] {
        let original = date(year, 6, 15);

        for offset in [-1000, -30, -1, 0, 1, 30, 1000] {
            let shifted = add_days(&original, offset, calendar).unwrap();

            assert_date(subtract_days(&shifted, offset, calendar), year, 6, 15);

            assert_eq!(
                days_between(&original, calendar, &shifted, calendar,),
                Some(offset)
            );
        }
    }
}
