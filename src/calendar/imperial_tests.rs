use crate::calendar::date::Date;
use crate::calendar::{imperial, solar_hijri};

use imperial::{
    MAX_YEAR, MIN_YEAR, YEAR_OFFSET,
    day_of_year, days_in_month, days_in_year,
    from_solar_hijri, from_solar_hijri_year,
    is_leap_year, is_supported_year, is_valid_date,
    to_solar_hijri, to_solar_hijri_year,
};

#[test]
fn test_year_offset() {
    assert_eq!(YEAR_OFFSET, 1180);
    assert_eq!(MIN_YEAR, 1119);
    assert_eq!(MAX_YEAR, 4357);
}

#[test]
fn test_supported_years() {
    for year in [
        MIN_YEAR, 2535, 2536, 2537,
        2583, 2584, 2585, MAX_YEAR,
    ] {
        assert!(is_supported_year(year));
    }
}

#[test]
fn test_unsupported_years() {
    for year in [
        MIN_YEAR - 1,
        MAX_YEAR + 1,
        0,
        -1,
        i32::MIN,
        i32::MAX,
    ] {
        assert!(!is_supported_year(year));
    }
}

#[test]
fn test_to_solar_hijri_year() {
    assert_eq!(to_solar_hijri_year(2535), Some(1355));
    assert_eq!(to_solar_hijri_year(2536), Some(1356));
    assert_eq!(to_solar_hijri_year(2537), Some(1357));
    assert_eq!(to_solar_hijri_year(2583), Some(1403));
    assert_eq!(to_solar_hijri_year(2584), Some(1404));
    assert_eq!(to_solar_hijri_year(2585), Some(1405));

    assert_eq!(
        to_solar_hijri_year(MIN_YEAR),
        Some(solar_hijri::MIN_YEAR)
    );

    assert_eq!(
        to_solar_hijri_year(MAX_YEAR),
        Some(solar_hijri::MAX_YEAR)
    );
}

#[test]
fn test_from_solar_hijri_year() {
    assert_eq!(from_solar_hijri_year(1355), Some(2535));
    assert_eq!(from_solar_hijri_year(1356), Some(2536));
    assert_eq!(from_solar_hijri_year(1357), Some(2537));
    assert_eq!(from_solar_hijri_year(1403), Some(2583));
    assert_eq!(from_solar_hijri_year(1404), Some(2584));
    assert_eq!(from_solar_hijri_year(1405), Some(2585));

    assert_eq!(
        from_solar_hijri_year(solar_hijri::MIN_YEAR),
        Some(MIN_YEAR)
    );

    assert_eq!(
        from_solar_hijri_year(solar_hijri::MAX_YEAR),
        Some(MAX_YEAR)
    );
}

#[test]
fn test_integer_overflow_protection() {
    assert_eq!(to_solar_hijri_year(i32::MIN), None);
    assert_eq!(to_solar_hijri_year(i32::MAX), None);

    assert_eq!(from_solar_hijri_year(i32::MIN), None);
    assert_eq!(from_solar_hijri_year(i32::MAX), None);
}

#[test]
fn test_year_conversion_out_of_range() {
    assert_eq!(to_solar_hijri_year(MIN_YEAR - 1), None);
    assert_eq!(to_solar_hijri_year(MAX_YEAR + 1), None);

    assert_eq!(
        from_solar_hijri_year(solar_hijri::MIN_YEAR - 1),
        None
    );

    assert_eq!(
        from_solar_hijri_year(solar_hijri::MAX_YEAR + 1),
        None
    );
}

#[test]
fn test_known_leap_years() {
    for year in [
        2555, 2559, 2563, 2567,
        2571, 2575, 2579, 2583, 2588,
    ] {
        assert_eq!(
            is_leap_year(year),
            Some(true),
            "Expected leap year: {year}"
        );
    }
}

#[test]
fn test_known_common_years() {
    for year in [
        2576, 2577, 2578, 2580,
        2581, 2582, 2584, 2585,
        2586, 2587,
    ] {
        assert_eq!(
            is_leap_year(year),
            Some(false),
            "Expected common year: {year}"
        );
    }
}

#[test]
fn test_month_lengths() {
    for month in 1..=6 {
        assert_eq!(days_in_month(2585, month), Some(31));
        assert_eq!(days_in_month(2583, month), Some(31));
    }

    for month in 7..=11 {
        assert_eq!(days_in_month(2585, month), Some(30));
        assert_eq!(days_in_month(2583, month), Some(30));
    }

    assert_eq!(days_in_month(2585, 12), Some(29));
    assert_eq!(days_in_month(2583, 12), Some(30));
}

#[test]
fn test_invalid_months() {
    for month in [0, 13, 14, 255] {
        assert_eq!(days_in_month(2585, month), None);
    }
}

#[test]
fn test_days_in_year() {
    assert_eq!(days_in_year(2583), Some(366));
    assert_eq!(days_in_year(2584), Some(365));
    assert_eq!(days_in_year(2585), Some(365));
    assert_eq!(days_in_year(2588), Some(366));
}

#[test]
fn test_calculations_out_of_range() {
    for year in [
        MIN_YEAR - 1,
        MAX_YEAR + 1,
        i32::MIN,
        i32::MAX,
    ] {
        assert_eq!(is_leap_year(year), None);
        assert_eq!(days_in_year(year), None);

        for month in 1..=12 {
            assert_eq!(days_in_month(year, month), None);
        }
    }
}

#[test]
fn test_valid_dates() {
    for (year, month, day) in [
        (2585, 1, 1),
        (2585, 1, 31),
        (2585, 6, 31),
        (2585, 7, 30),
        (2585, 11, 30),
        (2585, 12, 29),
        (2583, 12, 30),
        (MIN_YEAR, 1, 1),
        (MAX_YEAR, 1, 1),
    ] {
        assert!(
            is_valid_date(&Date { year, month, day }),
            "Expected valid date: {year}/{month}/{day}"
        );
    }
}

#[test]
fn test_invalid_dates() {
    for (year, month, day) in [
        (2585, 0, 1),
        (2585, 13, 1),
        (2585, 1, 0),
        (2585, 1, 32),
        (2585, 7, 31),
        (2585, 12, 30),
        (2583, 12, 31),
        (2585, 1, 255),
        (MIN_YEAR - 1, 1, 1),
        (MAX_YEAR + 1, 1, 1),
        (i32::MIN, 1, 1),
        (i32::MAX, 1, 1),
    ] {
        let date = Date { year, month, day };

        assert!(!is_valid_date(&date));
        assert!(to_solar_hijri(&date).is_none());
        assert_eq!(day_of_year(&date), None);
    }
}

#[test]
fn test_to_solar_hijri_date() {
    let imperial_date = Date {
        year: 2585,
        month: 9,
        day: 13,
    };

    let solar_date =
        to_solar_hijri(&imperial_date).unwrap();

    assert_eq!(solar_date.year, 1405);
    assert_eq!(solar_date.month, 9);
    assert_eq!(solar_date.day, 13);

    let invalid_date = Date {
        year: 2585,
        month: 12,
        day: 30,
    };

    assert!(to_solar_hijri(&invalid_date).is_none());
}

#[test]
fn test_from_solar_hijri_date() {
    let solar_date = Date {
        year: 1403,
        month: 12,
        day: 30,
    };

    let imperial_date =
        from_solar_hijri(&solar_date).unwrap();

    assert_eq!(imperial_date.year, 2583);
    assert_eq!(imperial_date.month, 12);
    assert_eq!(imperial_date.day, 30);

    let invalid_date = Date {
        year: 1405,
        month: 12,
        day: 30,
    };

    assert!(from_solar_hijri(&invalid_date).is_none());
}

#[test]
fn test_day_of_year() {
    for (year, month, day, expected) in [
        (2585, 1, 1, 1),
        (2585, 1, 31, 31),
        (2585, 2, 1, 32),
        (2585, 6, 31, 186),
        (2585, 7, 1, 187),
        (2585, 11, 30, 336),
        (2585, 12, 1, 337),
        (2585, 12, 29, 365),
        (2583, 12, 30, 366),
    ] {
        assert_eq!(
            day_of_year(&Date { year, month, day }),
            Some(expected),
            "Incorrect ordinal: {year}/{month}/{day}"
        );
    }
}

#[test]
fn test_all_supported_years_consistency() {
    for year in MIN_YEAR..=MAX_YEAR {
        let solar_year =
            to_solar_hijri_year(year).unwrap();

        assert_eq!(
            from_solar_hijri_year(solar_year),
            Some(year)
        );

        assert_eq!(
            is_leap_year(year),
            solar_hijri::is_leap_year(solar_year)
        );

        assert_eq!(
            days_in_year(year),
            solar_hijri::days_in_year(solar_year)
        );

        let mut total: u16 = 0;

        for month in 1..=12 {
            assert_eq!(
                days_in_month(year, month),
                solar_hijri::days_in_month(
                    solar_year, month
                )
            );

            total += u16::from(
                days_in_month(year, month).unwrap()
            );
        }

        assert_eq!(Some(total), days_in_year(year));
    }
}

#[test]
fn test_date_round_trip_and_sequence() {
    for year in [
        MIN_YEAR, 2535, 2536, 2537,
        2579, 2583, 2585, 2588, MAX_YEAR,
    ] {
        let mut ordinal: u16 = 1;

        for month in 1..=12 {
            let max_days =
                days_in_month(year, month).unwrap();

            for day in 1..=max_days {
                let original = Date { year, month, day };

                let solar_date =
                    to_solar_hijri(&original).unwrap();

                let restored =
                    from_solar_hijri(&solar_date).unwrap();

                assert_eq!(restored.year, original.year);
                assert_eq!(restored.month, original.month);
                assert_eq!(restored.day, original.day);

                assert!(is_valid_date(&original));

                assert_eq!(
                    day_of_year(&original),
                    Some(ordinal)
                );

                assert_eq!(
                    day_of_year(&original),
                    solar_hijri::day_of_year(&solar_date)
                );

                ordinal += 1;
            }
        }

        assert_eq!(
            Some(ordinal - 1),
            days_in_year(year)
        );
    }
}
