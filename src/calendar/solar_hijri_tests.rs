use crate::calendar::date::Date;

use crate::calendar::solar_hijri::{
    MAX_YEAR, MIN_YEAR, day_of_year, days_in_month, days_in_year, is_leap_year, is_supported_year,
    is_valid_date,
};

#[test]
fn test_supported_years() {
    assert!(is_supported_year(MIN_YEAR));
    assert!(is_supported_year(MAX_YEAR));
    assert!(is_supported_year(1405));
    assert!(is_supported_year(1400));
    assert!(is_supported_year(1));
}

#[test]
fn test_unsupported_years() {
    assert!(!is_supported_year(MIN_YEAR - 1));
    assert!(!is_supported_year(MAX_YEAR + 1));
    assert!(!is_supported_year(i32::MIN));
    assert!(!is_supported_year(i32::MAX));
}

#[test]
fn test_known_leap_years() {
    for year in [1370, 1375, 1379, 1383, 1387, 1391, 1395, 1399, 1403, 1408] {
        assert_eq!(is_leap_year(year), Some(true), "Expected leap year: {year}");
    }
}

#[test]
fn test_known_common_years() {
    for year in [1396, 1397, 1398, 1400, 1401, 1402, 1404, 1405, 1406, 1407] {
        assert_eq!(
            is_leap_year(year),
            Some(false),
            "Expected common year: {year}"
        );
    }
}

#[test]
fn test_leap_year_out_of_range() {
    assert_eq!(is_leap_year(MIN_YEAR - 1), None);
    assert_eq!(is_leap_year(MAX_YEAR + 1), None);
    assert_eq!(is_leap_year(i32::MIN), None);
    assert_eq!(is_leap_year(i32::MAX), None);
}

#[test]
fn test_leap_year_boundaries() {
    assert!(is_leap_year(MIN_YEAR).is_some());
    assert!(is_leap_year(MAX_YEAR).is_some());
}

#[test]
fn test_first_six_months() {
    for month in 1..=6 {
        assert_eq!(days_in_month(1405, month), Some(31));
        assert_eq!(days_in_month(1403, month), Some(31));
    }
}

#[test]
fn test_months_seven_to_eleven() {
    for month in 7..=11 {
        assert_eq!(days_in_month(1405, month), Some(30));
        assert_eq!(days_in_month(1403, month), Some(30));
    }
}

#[test]
fn test_esfand_common_year() {
    assert_eq!(days_in_month(1405, 12), Some(29));
    assert_eq!(days_in_month(1404, 12), Some(29));
    assert_eq!(days_in_month(1400, 12), Some(29));
}

#[test]
fn test_esfand_leap_year() {
    assert_eq!(days_in_month(1399, 12), Some(30));
    assert_eq!(days_in_month(1403, 12), Some(30));
    assert_eq!(days_in_month(1408, 12), Some(30));
}

#[test]
fn test_invalid_months() {
    for month in [0, 13, 14, 255] {
        assert_eq!(days_in_month(1405, month), None);
    }
}

#[test]
fn test_months_with_unsupported_years() {
    for month in 1..=12 {
        assert_eq!(days_in_month(MIN_YEAR - 1, month), None);
        assert_eq!(days_in_month(MAX_YEAR + 1, month), None);
    }
}

#[test]
fn test_days_in_common_year() {
    assert_eq!(days_in_year(1405), Some(365));
    assert_eq!(days_in_year(1404), Some(365));
    assert_eq!(days_in_year(1400), Some(365));
}

#[test]
fn test_days_in_leap_year() {
    assert_eq!(days_in_year(1399), Some(366));
    assert_eq!(days_in_year(1403), Some(366));
    assert_eq!(days_in_year(1408), Some(366));
}

#[test]
fn test_days_in_year_out_of_range() {
    assert_eq!(days_in_year(MIN_YEAR - 1), None);
    assert_eq!(days_in_year(MAX_YEAR + 1), None);
}

#[test]
fn test_valid_dates() {
    for (year, month, day) in [
        (1405, 1, 1),
        (1405, 1, 31),
        (1405, 6, 31),
        (1405, 7, 30),
        (1405, 11, 30),
        (1405, 12, 29),
        (1403, 12, 30),
    ] {
        let date = Date { year, month, day };

        assert!(
            is_valid_date(&date),
            "Expected valid date: {year}/{month}/{day}"
        );
    }
}

#[test]
fn test_invalid_dates() {
    for (year, month, day) in [
        (1405, 0, 1),
        (1405, 13, 1),
        (1405, 1, 0),
        (1405, 1, 32),
        (1405, 7, 31),
        (1405, 12, 30),
        (1403, 12, 31),
        (1405, 1, 255),
    ] {
        let date = Date { year, month, day };

        assert!(
            !is_valid_date(&date),
            "Expected invalid date: {year}/{month}/{day}"
        );
    }
}

#[test]
fn test_dates_out_of_range() {
    assert!(!is_valid_date(&Date {
        year: MIN_YEAR - 1,
        month: 1,
        day: 1,
    }));

    assert!(!is_valid_date(&Date {
        year: MAX_YEAR + 1,
        month: 1,
        day: 1,
    }));
}

#[test]
fn test_day_of_year_first_day() {
    assert_eq!(
        day_of_year(&Date {
            year: 1405,
            month: 1,
            day: 1,
        }),
        Some(1)
    );
}

#[test]
fn test_day_of_year_month_boundaries() {
    for (month, day, expected) in [
        (1, 31, 31),
        (2, 1, 32),
        (6, 31, 186),
        (7, 1, 187),
        (7, 30, 216),
        (8, 1, 217),
        (11, 30, 336),
        (12, 1, 337),
    ] {
        let date = Date {
            year: 1405,
            month,
            day,
        };

        assert_eq!(day_of_year(&date), Some(expected));
    }
}

#[test]
fn test_day_of_year_common_last_day() {
    assert_eq!(
        day_of_year(&Date {
            year: 1405,
            month: 12,
            day: 29,
        }),
        Some(365)
    );
}

#[test]
fn test_day_of_year_leap_last_day() {
    assert_eq!(
        day_of_year(&Date {
            year: 1403,
            month: 12,
            day: 30,
        }),
        Some(366)
    );
}

#[test]
fn test_day_of_year_invalid_dates() {
    for (year, month, day) in [
        (1405, 12, 30),
        (1405, 13, 1),
        (1405, 1, 0),
        (MIN_YEAR - 1, 1, 1),
        (MAX_YEAR + 1, 1, 1),
    ] {
        assert_eq!(day_of_year(&Date { year, month, day }), None);
    }
}

#[test]
fn test_year_length_consistency() {
    for year in MIN_YEAR..=MAX_YEAR {
        let mut total: u16 = 0;

        for month in 1..=12 {
            total += u16::from(days_in_month(year, month).unwrap());
        }

        assert_eq!(
            Some(total),
            days_in_year(year),
            "Year length mismatch: {year}"
        );
    }
}

#[test]
fn test_day_of_year_sequence() {
    for year in [MIN_YEAR, 1375, 1399, 1400, 1403, 1405, 1408, MAX_YEAR] {
        let mut expected: u16 = 1;

        for month in 1..=12 {
            let max_days = days_in_month(year, month).unwrap();

            for day in 1..=max_days {
                let date = Date { year, month, day };

                assert!(is_valid_date(&date));

                assert_eq!(
                    day_of_year(&date),
                    Some(expected),
                    "Sequence mismatch: {year}/{month}/{day}"
                );

                expected += 1;
            }
        }

        assert_eq!(Some(expected - 1), days_in_year(year));
    }
}
