use ptime::{
    Calendar, Date, Weekday, add_days, convert, day_of_week, days_between, from_jdn, to_jdn,
};

use ptime::renderer::language::RenderOptions;
use ptime::renderer::royal::render_royal;

#[test]
fn public_calendar_conversion() {
    let input = Date {
        year: 2026,
        month: 12,
        day: 4,
    };

    let result = convert(&input, Calendar::Gregorian, Calendar::SolarHijri).unwrap();

    assert_eq!((result.year, result.month, result.day), (1405, 9, 13));
}

#[test]
fn public_date_arithmetic() {
    let input = Date {
        year: 1405,
        month: 1,
        day: 1,
    };

    let result = add_days(&input, 31, Calendar::SolarHijri).unwrap();

    assert_eq!((result.year, result.month, result.day), (1405, 2, 1));

    assert_eq!(
        days_between(&input, Calendar::SolarHijri, &result, Calendar::SolarHijri),
        Some(31)
    );
}

#[test]
fn public_weekday() {
    let input = Date {
        year: 1405,
        month: 9,
        day: 13,
    };

    assert_eq!(
        day_of_week(&input, Calendar::SolarHijri),
        Some(Weekday::Friday)
    );
}

#[test]
fn public_jdn_round_trip() {
    let input = Date {
        year: 2585,
        month: 9,
        day: 13,
    };

    let jdn = to_jdn(&input, Calendar::Imperial).unwrap();

    let restored = from_jdn(jdn, Calendar::Imperial).unwrap();

    assert_eq!((restored.year, restored.month, restored.day), (2585, 9, 13));
}

#[test]
fn public_royal_renderer() {
    let input = Date {
        year: 1405,
        month: 9,
        day: 13,
    };

    let options = RenderOptions::for_calendar(Calendar::SolarHijri).without_colors();

    let output = render_royal(&input, Calendar::SolarHijri, &options).unwrap();

    assert!(output.contains("P T I M E"));
    assert!(output.contains("Azar 1405"));
    assert!(output.contains("[13]"));
    assert!(output.contains("2585/09/13"));
    assert!(output.contains("2026/12/04"));
    assert!(output.contains("70.96%"));
    assert!(!output.contains('\x1b'));
}

#[test]
fn public_royal_invalid_date() {
    let input = Date {
        year: 1405,
        month: 12,
        day: 30,
    };

    let options = RenderOptions::for_calendar(Calendar::SolarHijri);

    assert!(render_royal(&input, Calendar::SolarHijri, &options,).is_none());
}
