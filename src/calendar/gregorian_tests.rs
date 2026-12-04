use crate::calendar::date::Date;
use crate::calendar::gregorian::{day_of_year, days_in_month, is_leap_year, is_valid_date};

#[test]
fn test_leap_year_divisible_by_four() {
    assert!(is_leap_year(2024));
    assert!(is_leap_year(2028));
    assert!(is_leap_year(2032));
}

#[test]
fn test_common_year() {
    assert!(!is_leap_year(2023));
    assert!(!is_leap_year(2025));
    assert!(!is_leap_year(2026));
}

#[test]
fn test_leap_year_century() {
    assert!(!is_leap_year(1700));
    assert!(!is_leap_year(1800));
    assert!(!is_leap_year(1900));
    assert!(!is_leap_year(2100));
}

#[test]
fn test_leap_year_divisible_by_400() {
    assert!(is_leap_year(1600));
    assert!(is_leap_year(2000));
    assert!(is_leap_year(2400));
}

#[test]
fn test_months_with_31_days() {
    for month in [1, 3, 5, 7, 8, 10, 12] {
        assert_eq!(days_in_month(2026, month), Some(31));
    }
}

#[test]
fn test_months_with_30_days() {
    for month in [4, 6, 9, 11] {
        assert_eq!(days_in_month(2026, month), Some(30));
    }
}

#[test]
fn test_february_common_year() {
    assert_eq!(days_in_month(2026, 2), Some(28));
    assert_eq!(days_in_month(1900, 2), Some(28));
}

#[test]
fn test_february_leap_year() {
    assert_eq!(days_in_month(2024, 2), Some(29));
    assert_eq!(days_in_month(2000, 2), Some(29));
}

#[test]
fn test_invalid_months() {
    assert_eq!(days_in_month(2026, 0), None);
    assert_eq!(days_in_month(2026, 13), None);
    assert_eq!(days_in_month(2026, 255), None);
}

#[test]
fn test_valid_dates() {
    assert!(is_valid_date(&Date {
        year: 2026,
        month: 1,
        day: 1,
    }));

    assert!(is_valid_date(&Date {
        year: 2026,
        month: 12,
        day: 31,
    }));

    assert!(is_valid_date(&Date {
        year: 2026,
        month: 4,
        day: 30,
    }));
}

#[test]
fn test_valid_leap_date() {
    assert!(is_valid_date(&Date {
        year: 2024,
        month: 2,
        day: 29,
    }));

    assert!(is_valid_date(&Date {
        year: 2000,
        month: 2,
        day: 29,
    }));
}

#[test]
fn test_invalid_leap_date() {
    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 2,
        day: 29,
    }));

    assert!(!is_valid_date(&Date {
        year: 1900,
        month: 2,
        day: 29,
    }));
}

#[test]
fn test_invalid_days() {
    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 1,
        day: 0,
    }));

    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 1,
        day: 32,
    }));

    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 4,
        day: 31,
    }));

    assert!(!is_valid_date(&Date {
        year: 2024,
        month: 2,
        day: 30,
    }));

    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 1,
        day: 255,
    }));
}

#[test]
fn test_invalid_date_months() {
    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 0,
        day: 1,
    }));

    assert!(!is_valid_date(&Date {
        year: 2026,
        month: 13,
        day: 1,
    }));
}

#[test]
fn test_day_of_year_first_day() {
    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 1,
            day: 1,
        }),
        Some(1)
    );
}

#[test]
fn test_day_of_year_common_year() {
    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 3,
            day: 1,
        }),
        Some(60)
    );

    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 4,
            day: 15,
        }),
        Some(105)
    );
}

#[test]
fn test_day_of_year_leap_year() {
    assert_eq!(
        day_of_year(&Date {
            year: 2024,
            month: 2,
            day: 29,
        }),
        Some(60)
    );

    assert_eq!(
        day_of_year(&Date {
            year: 2024,
            month: 3,
            day: 1,
        }),
        Some(61)
    );
}

#[test]
fn test_day_of_year_last_day() {
    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 12,
            day: 31,
        }),
        Some(365)
    );

    assert_eq!(
        day_of_year(&Date {
            year: 2024,
            month: 12,
            day: 31,
        }),
        Some(366)
    );
}

#[test]
fn test_day_of_year_invalid_dates() {
    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 2,
            day: 29,
        }),
        None
    );

    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 13,
            day: 1,
        }),
        None
    );

    assert_eq!(
        day_of_year(&Date {
            year: 2026,
            month: 1,
            day: 0,
        }),
        None
    );
}

#[test]
fn test_total_days_in_common_year() {
    let mut total: u16 = 0;

    for month in 1..=12 {
        total += u16::from(days_in_month(2026, month).unwrap());
    }

    assert_eq!(total, 365);
}

#[test]
fn test_total_days_in_leap_year() {
    let mut total: u16 = 0;

    for month in 1..=12 {
        total += u16::from(days_in_month(2024, month).unwrap());
    }

    assert_eq!(total, 366);
}

#[test]
fn test_day_of_year_sequence() {
    for year in [1900, 2000, 2024, 2026] {
        let mut expected: u16 = 1;

        for month in 1..=12 {
            let max_days = days_in_month(year, month).unwrap();

            for day in 1..=max_days {
                let date = Date { year, month, day };

                assert!(is_valid_date(&date));
                assert_eq!(
                    day_of_year(&date),
                    Some(expected),
                    "Failed for {year}/{month}/{day}"
                );

                expected += 1;
            }
        }

        let expected_total = if is_leap_year(year) { 366 } else { 365 };

        assert_eq!(expected - 1, expected_total);
    }
}
