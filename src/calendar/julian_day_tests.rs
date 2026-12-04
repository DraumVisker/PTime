use crate::calendar::date::Date;
use crate::calendar::julian_day::*;
use crate::calendar::{gregorian, solar_hijri};

fn assert_date(date: Date, year: i32, month: u8, day: u8) {
    assert_eq!((date.year, date.month, date.day), (year, month, day));
}

#[test]
fn test_jdn_reference_2000() {
    assert_eq!(
        gregorian_to_jdn(&Date {
            year: 2000,
            month: 1,
            day: 1,
        }),
        Some(2451545)
    );
}

#[test]
fn test_jdn_unix_epoch() {
    assert_eq!(
        gregorian_to_jdn(&Date {
            year: 1970,
            month: 1,
            day: 1,
        }),
        Some(2440588)
    );
}

#[test]
fn test_jdn_gregorian_reference() {
    assert_eq!(
        gregorian_to_jdn(&Date {
            year: 1582,
            month: 10,
            day: 15,
        }),
        Some(2299161)
    );
}

#[test]
fn test_gregorian_round_trip() {
    for year in [1, 1582, 1900, 1970, 2000, 2024, 2026] {
        for month in 1..=12 {
            let max_days = gregorian::days_in_month(year, month).unwrap();

            for day in 1..=max_days {
                let date = Date { year, month, day };

                let jdn = gregorian_to_jdn(&date).unwrap();
                let restored = jdn_to_gregorian(jdn).unwrap();

                assert_date(restored, year, month, day);
            }
        }
    }
}

#[test]
fn test_gregorian_year_boundaries() {
    for year in [i32::MIN, -5000, -1, 0, 1, i32::MAX] {
        for (month, day) in [(1, 1), (12, 31)] {
            let date = Date { year, month, day };
            let jdn = gregorian_to_jdn(&date).unwrap();

            assert_date(jdn_to_gregorian(jdn).unwrap(), year, month, day);
        }
    }
}

#[test]
fn test_invalid_gregorian_dates() {
    for (year, month, day) in [(2026, 2, 29), (2026, 13, 1), (2026, 1, 0), (2026, 4, 31)] {
        assert_eq!(gregorian_to_jdn(&Date { year, month, day }), None);
    }
}

#[test]
fn test_invalid_jdn_values() {
    assert!(jdn_to_gregorian(i64::MIN).is_none());
    assert!(jdn_to_gregorian(i64::MAX).is_none());
    assert!(jdn_to_solar_hijri(i64::MIN).is_none());
    assert!(jdn_to_solar_hijri(i64::MAX).is_none());
}

#[test]
fn test_solar_epoch() {
    assert_eq!(
        solar_hijri_to_jdn(&Date {
            year: 1,
            month: 1,
            day: 1,
        }),
        Some(1948321)
    );
}

#[test]
fn test_nowruz_1399() {
    assert_eq!(
        solar_year_start_jdn(1399),
        gregorian_to_jdn(&Date {
            year: 2020,
            month: 3,
            day: 20,
        })
    );
}

#[test]
fn test_nowruz_1403() {
    assert_eq!(
        solar_year_start_jdn(1403),
        gregorian_to_jdn(&Date {
            year: 2024,
            month: 3,
            day: 20,
        })
    );
}

#[test]
fn test_nowruz_1404() {
    assert_eq!(
        solar_year_start_jdn(1404),
        gregorian_to_jdn(&Date {
            year: 2025,
            month: 3,
            day: 21,
        })
    );
}

#[test]
fn test_solar_round_trip() {
    for year in [
        solar_hijri::MIN_YEAR,
        1,
        1355,
        1399,
        1400,
        1403,
        1404,
        1405,
        solar_hijri::MAX_YEAR,
    ] {
        for month in 1..=12 {
            let max_days = solar_hijri::days_in_month(year, month).unwrap();

            for day in 1..=max_days {
                let date = Date { year, month, day };

                let jdn = solar_hijri_to_jdn(&date).unwrap();
                let restored = jdn_to_solar_hijri(jdn).unwrap();

                assert_date(restored, year, month, day);
            }
        }
    }
}

#[test]
fn test_solar_year_continuity() {
    for year in solar_hijri::MIN_YEAR..solar_hijri::MAX_YEAR {
        let start = solar_year_start_jdn(year).unwrap();
        let next = solar_year_start_jdn(year + 1).unwrap();

        let expected = i64::from(solar_hijri::days_in_year(year).unwrap());

        assert_eq!(next - start, expected, "Year continuity mismatch: {year}");
    }
}

#[test]
fn test_solar_jdn_boundaries() {
    let first = solar_year_start_jdn(solar_hijri::MIN_YEAR).unwrap();

    let last_year = solar_hijri::MAX_YEAR;

    let last = solar_year_start_jdn(last_year).unwrap()
        + i64::from(solar_hijri::days_in_year(last_year).unwrap())
        - 1;

    assert!(jdn_to_solar_hijri(first - 1).is_none());
    assert!(jdn_to_solar_hijri(last + 1).is_none());
    assert!(jdn_to_solar_hijri(first).is_some());
    assert!(jdn_to_solar_hijri(last).is_some());
}

#[test]
fn test_invalid_solar_dates() {
    for (year, month, day) in [
        (1405, 12, 30),
        (1405, 13, 1),
        (1405, 1, 0),
        (solar_hijri::MIN_YEAR - 1, 1, 1),
        (solar_hijri::MAX_YEAR + 1, 1, 1),
    ] {
        assert_eq!(solar_hijri_to_jdn(&Date { year, month, day }), None);
    }
}
