use crate::calendar::converter::*;
use crate::calendar::date::Date;

fn assert_date(date: Date, year: i32, month: u8, day: u8) {
    assert_eq!((date.year, date.month, date.day), (year, month, day));
}

#[test]
fn test_gregorian_to_solar_hijri() {
    let date = Date {
        year: 2024,
        month: 3,
        day: 20,
    };

    assert_date(gregorian_to_solar_hijri(&date).unwrap(), 1403, 1, 1);
}

#[test]
fn test_solar_hijri_to_gregorian() {
    let date = Date {
        year: 1403,
        month: 1,
        day: 1,
    };

    assert_date(solar_hijri_to_gregorian(&date).unwrap(), 2024, 3, 20);
}

#[test]
fn test_gregorian_to_imperial() {
    let date = Date {
        year: 2024,
        month: 3,
        day: 20,
    };

    assert_date(gregorian_to_imperial(&date).unwrap(), 2583, 1, 1);
}

#[test]
fn test_imperial_to_gregorian() {
    let date = Date {
        year: 2583,
        month: 1,
        day: 1,
    };

    assert_date(imperial_to_gregorian(&date).unwrap(), 2024, 3, 20);
}

#[test]
fn test_solar_hijri_to_imperial() {
    let date = Date {
        year: 1405,
        month: 9,
        day: 13,
    };

    assert_date(solar_hijri_to_imperial(&date).unwrap(), 2585, 9, 13);
}

#[test]
fn test_imperial_to_solar_hijri() {
    let date = Date {
        year: 2585,
        month: 9,
        day: 13,
    };

    assert_date(imperial_to_solar_hijri(&date).unwrap(), 1405, 9, 13);
}

#[test]
fn test_nowruz_1405() {
    let date = Date {
        year: 1405,
        month: 1,
        day: 1,
    };

    assert_date(solar_hijri_to_gregorian(&date).unwrap(), 2026, 3, 21);
}

#[test]
fn test_reference_date_1970() {
    let date = Date {
        year: 1970,
        month: 1,
        day: 1,
    };

    assert_date(gregorian_to_solar_hijri(&date).unwrap(), 1348, 10, 11);
}

#[test]
fn test_reference_date_2000() {
    let date = Date {
        year: 2000,
        month: 1,
        day: 1,
    };

    assert_date(gregorian_to_solar_hijri(&date).unwrap(), 1378, 10, 11);
}

#[test]
fn test_solar_leap_day_conversion() {
    let date = Date {
        year: 1403,
        month: 12,
        day: 30,
    };

    assert_date(solar_hijri_to_gregorian(&date).unwrap(), 2025, 3, 20);
}

#[test]
fn test_invalid_source_dates() {
    let cases = [
        (
            Calendar::Gregorian,
            Date {
                year: 2026,
                month: 2,
                day: 30,
            },
        ),
        (
            Calendar::SolarHijri,
            Date {
                year: 1405,
                month: 12,
                day: 30,
            },
        ),
        (
            Calendar::Imperial,
            Date {
                year: 2585,
                month: 12,
                day: 30,
            },
        ),
    ];

    for (source, date) in cases {
        for target in [
            Calendar::Gregorian,
            Calendar::SolarHijri,
            Calendar::Imperial,
        ] {
            assert!(convert(&date, source, target).is_none());
        }
    }
}

#[test]
fn test_unsupported_target_year() {
    let date = Date {
        year: 5000,
        month: 1,
        day: 1,
    };

    assert!(gregorian_to_solar_hijri(&date).is_none());
    assert!(gregorian_to_imperial(&date).is_none());
}

#[test]
fn test_same_calendar_conversion() {
    for (calendar, year) in [
        (Calendar::Gregorian, 2026),
        (Calendar::SolarHijri, 1405),
        (Calendar::Imperial, 2585),
    ] {
        let date = Date {
            year,
            month: 1,
            day: 1,
        };

        assert_date(convert(&date, calendar, calendar).unwrap(), year, 1, 1);
    }
}

#[test]
fn test_all_calendars_share_same_jdn() {
    let gregorian = Date {
        year: 2024,
        month: 3,
        day: 20,
    };

    let solar = Date {
        year: 1403,
        month: 1,
        day: 1,
    };

    let imperial = Date {
        year: 2583,
        month: 1,
        day: 1,
    };

    let jdn = to_jdn(&gregorian, Calendar::Gregorian);

    assert_eq!(jdn, to_jdn(&solar, Calendar::SolarHijri));

    assert_eq!(jdn, to_jdn(&imperial, Calendar::Imperial));
}

#[test]
fn test_all_calendar_round_trips() {
    let calendars = [
        Calendar::Gregorian,
        Calendar::SolarHijri,
        Calendar::Imperial,
    ];

    for year in [1970, 2000, 2024, 2025, 2026] {
        for month in 1..=12 {
            let original = Date {
                year,
                month,
                day: 15,
            };

            let jdn = to_jdn(&original, Calendar::Gregorian).unwrap();

            for source in calendars {
                let source_date = from_jdn(jdn, source).unwrap();

                for target in calendars {
                    let converted = convert(&source_date, source, target).unwrap();

                    let restored = convert(&converted, target, source).unwrap();

                    assert_eq!(
                        (restored.year, restored.month, restored.day),
                        (source_date.year, source_date.month, source_date.day)
                    );

                    assert_eq!(to_jdn(&converted, target), Some(jdn));
                }
            }
        }
    }
}
