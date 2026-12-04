use crate::calendar::converter::Calendar;
use crate::calendar::date::Date;
use crate::calendar::weekday::{Weekday, day_of_week};

#[test]
fn test_unix_epoch_weekday() {
    let date = Date {
        year: 1970,
        month: 1,
        day: 1,
    };

    assert_eq!(
        day_of_week(&date, Calendar::Gregorian),
        Some(Weekday::Thursday)
    );
}

#[test]
fn test_reference_weekday_2000() {
    let date = Date {
        year: 2000,
        month: 1,
        day: 1,
    };

    assert_eq!(
        day_of_week(&date, Calendar::Gregorian),
        Some(Weekday::Saturday)
    );
}

#[test]
fn test_weekday_reference_2026() {
    let date = Date {
        year: 2026,
        month: 12,
        day: 4,
    };

    assert_eq!(
        day_of_week(&date, Calendar::Gregorian),
        Some(Weekday::Friday)
    );
}

#[test]
fn test_weekday_sequence() {
    let expected = [
        Weekday::Monday,
        Weekday::Tuesday,
        Weekday::Wednesday,
        Weekday::Thursday,
        Weekday::Friday,
        Weekday::Saturday,
        Weekday::Sunday,
    ];

    for (index, weekday) in expected.iter().enumerate() {
        let date = Date {
            year: 2026,
            month: 11,
            day: 30,
        };

        let next =
            crate::calendar::calculations::add_days(&date, index as i64, Calendar::Gregorian)
                .unwrap();

        assert_eq!(day_of_week(&next, Calendar::Gregorian), Some(*weekday));
    }
}

#[test]
fn test_weekday_all_calendars() {
    for (calendar, year, month, day) in [
        (Calendar::Gregorian, 2024, 3, 20),
        (Calendar::SolarHijri, 1403, 1, 1),
        (Calendar::Imperial, 2583, 1, 1),
    ] {
        assert_eq!(
            day_of_week(&Date { year, month, day }, calendar),
            Some(Weekday::Wednesday)
        );
    }
}

#[test]
fn test_weekday_names() {
    assert_eq!(Weekday::Monday.name_en(), "Monday");
    assert_eq!(Weekday::Saturday.name_en(), "Saturday");
    assert_eq!(Weekday::Friday.name_fa(), "جمعه");
    assert_eq!(Weekday::Saturday.name_fa(), "شنبه");
    assert_eq!(Weekday::Sunday.name_fa(), "یکشنبه");
}

#[test]
fn test_weekday_numbering() {
    for (weekday, iso, iranian) in [
        (Weekday::Monday, 1, 3),
        (Weekday::Tuesday, 2, 4),
        (Weekday::Wednesday, 3, 5),
        (Weekday::Thursday, 4, 6),
        (Weekday::Friday, 5, 7),
        (Weekday::Saturday, 6, 1),
        (Weekday::Sunday, 7, 2),
    ] {
        assert_eq!(weekday.iso_number(), iso);
        assert_eq!(weekday.iranian_number(), iranian);
    }
}

#[test]
fn test_invalid_date_and_negative_jdn() {
    let date = Date {
        year: 2026,
        month: 2,
        day: 30,
    };

    assert_eq!(day_of_week(&date, Calendar::Gregorian), None);

    assert_eq!(Weekday::from_jdn(-1), Weekday::Sunday);

    assert_eq!(Weekday::from_jdn(0), Weekday::Monday);
}
