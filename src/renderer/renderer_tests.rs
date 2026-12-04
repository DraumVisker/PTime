use crate::calendar::converter::Calendar;
use crate::calendar::date::Date;
use crate::calendar::weekday::Weekday;

use super::colors::*;
use super::date_info::*;
use super::digits::*;
use super::language::*;
use super::month::*;
use super::month_names::*;
use super::year::*;

const G: Calendar = Calendar::Gregorian;
const S: Calendar = Calendar::SolarHijri;
const I: Calendar = Calendar::Imperial;

fn date(year: i32, month: u8, day: u8) -> Date {
    Date { year, month, day }
}

fn options(calendar: Calendar) -> RenderOptions {
    RenderOptions::for_calendar(calendar).without_colors()
}

#[test]
fn test_persian_digits() {
    assert_eq!(to_persian_digits("0123456789"), "۰۱۲۳۴۵۶۷۸۹");

    assert_eq!(to_persian_digits("1405/09/13"), "۱۴۰۵/۰۹/۱۳");
}

#[test]
fn test_latin_digits() {
    assert_eq!(to_latin_digits("۱۴۰۵/۰۹/۱۳"), "1405/09/13");

    assert_eq!(to_latin_digits("١٢٣٤٥٦٧٨٩٠"), "1234567890");
}

#[test]
fn test_format_number() {
    assert_eq!(format_number(2585, Numerals::Persian), "۲۵۸۵");

    assert_eq!(format_number(-123, Numerals::Latin), "-123");
}

#[test]
fn test_month_names() {
    assert_eq!(month_name(1, G, Language::English), Some("January"));

    assert_eq!(month_name(12, G, Language::Persian), Some("دسامبر"));

    assert_eq!(month_name(9, S, Language::English), Some("Azar"));

    assert_eq!(month_name(9, I, Language::Persian), Some("آذر"));
}

#[test]
fn test_invalid_month_names() {
    for calendar in [G, S, I] {
        assert_eq!(month_name(0, calendar, Language::English), None);

        assert_eq!(month_name(13, calendar, Language::Persian), None);
    }
}

#[test]
fn test_calendar_names() {
    assert_eq!(calendar_name(G, Language::English), "Gregorian");

    assert_eq!(calendar_name(S, Language::Persian), "هجری شمسی");

    assert_eq!(calendar_name(I, Language::Persian), "شاهنشاهی");
}

#[test]
fn test_color_control() {
    assert_eq!(paint("PTime", GOLD, false), "PTime");

    assert_eq!(paint("PTime", GOLD, true), format!("{GOLD}PTime{RESET}"));
}

#[test]
fn test_default_render_options() {
    assert_eq!(options(G).week_start, WeekStart::Monday);

    assert_eq!(options(S).week_start, WeekStart::Saturday);

    assert_eq!(options(I).week_start, WeekStart::Saturday);

    let persian = options(I).persian();

    assert_eq!(persian.language, Language::Persian);
    assert_eq!(persian.numerals, Numerals::Persian);
    assert!(!persian.colors);
}

#[test]
fn test_weekday_offsets() {
    assert_eq!(weekday_offset(Weekday::Monday, WeekStart::Monday), 0);

    assert_eq!(weekday_offset(Weekday::Saturday, WeekStart::Saturday), 0);

    assert_eq!(weekday_offset(Weekday::Sunday, WeekStart::Sunday), 0);

    assert_eq!(weekday_offset(Weekday::Friday, WeekStart::Saturday), 6);
}

#[test]
fn test_weekday_headers() {
    assert_eq!(
        weekday_headers(Language::English, WeekStart::Saturday,),
        ["Sa", "Su", "Mo", "Tu", "We", "Th", "Fr"]
    );

    assert_eq!(
        weekday_headers(Language::English, WeekStart::Sunday,),
        ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"]
    );

    assert_eq!(
        weekday_headers(Language::Persian, WeekStart::Saturday,),
        ["ش", "ی", "د", "س", "چ", "پ", "ج"]
    );
}

#[test]
fn test_gregorian_month_grid() {
    let grid = build_month_grid(2026, 12, G, WeekStart::Monday).unwrap();

    assert_eq!(grid.days, 31);
    assert_eq!(grid.offset, 1);
    assert_eq!(grid.weeks[0][0], None);
    assert_eq!(grid.weeks[0][1], Some(1));
}

#[test]
fn test_solar_and_imperial_grids() {
    let solar = build_month_grid(1405, 9, S, WeekStart::Saturday).unwrap();

    let imperial = build_month_grid(2585, 9, I, WeekStart::Saturday).unwrap();

    assert_eq!(solar.days, 30);
    assert_eq!(solar.offset, 1);
    assert_eq!(solar.weeks, imperial.weeks);
}

#[test]
fn test_leap_month_grids() {
    for (calendar, year, month, days) in [
        (G, 2024, 2, 29),
        (G, 2026, 2, 28),
        (S, 1403, 12, 30),
        (I, 2583, 12, 30),
    ] {
        let grid = build_month_grid(year, month, calendar, WeekStart::Saturday).unwrap();

        assert_eq!(grid.days, days);
    }
}

#[test]
fn test_all_month_grid_sequences() {
    for (calendar, year) in [(G, 2026), (S, 1405), (I, 2585)] {
        for month in 1..=12 {
            for start in [WeekStart::Monday, WeekStart::Saturday, WeekStart::Sunday] {
                let grid = build_month_grid(year, month, calendar, start).unwrap();

                let days: Vec<u8> = grid
                    .weeks
                    .iter()
                    .flatten()
                    .filter_map(|cell| *cell)
                    .collect();

                let expected: Vec<u8> = (1..=grid.days).collect();

                assert_eq!(days, expected);
                assert!(grid.weeks.len() <= 6);
                assert!(grid.weeks.len() >= 4);
            }
        }
    }
}

#[test]
fn test_invalid_month_grid() {
    assert!(build_month_grid(2026, 0, G, WeekStart::Monday).is_none());

    assert!(build_month_grid(1405, 13, S, WeekStart::Saturday).is_none());

    assert!(build_month_grid(4358, 1, I, WeekStart::Saturday).is_none());
}

#[test]
fn test_render_month_plain_text() {
    let result = render_month(2585, 9, I, Some(&date(2585, 9, 13)), &options(I)).unwrap();

    assert!(result.contains("Azar 2585"));
    assert!(result.contains("[13]"));
    assert!(!result.contains('\x1b'));
}

#[test]
fn test_render_month_persian() {
    let result = render_month(1405, 9, S, Some(&date(1405, 9, 13)), &options(S).persian()).unwrap();

    assert!(result.contains("آذر ۱۴۰۵"));
    assert!(result.contains("[۱۳]"));
    assert!(!result.contains("1405"));
}

#[test]
fn test_render_year() {
    let result = render_year(2026, G, None, &options(G)).unwrap();

    for month in 1..=12 {
        let name = month_name(month, G, Language::English).unwrap();

        assert!(result.contains(&format!("{name} 2026")));
    }

    assert!(!result.contains('\x1b'));
}

#[test]
fn test_progress_bar() {
    assert_eq!(progress_bar(0, 100, 10), Some("[----------]".to_owned()));

    assert_eq!(progress_bar(50, 100, 10), Some("[=====-----]".to_owned()));

    assert_eq!(progress_bar(100, 100, 10), Some("[==========]".to_owned()));

    assert_eq!(progress_bar(1, 0, 10), None);
    assert_eq!(progress_bar(101, 100, 10), None);
    assert_eq!(progress_bar(50, 100, 1001), None);
}

#[test]
fn test_render_date_information() {
    let input = date(2026, 12, 4);

    let result = render_date_info(&input, G, &options(G)).unwrap();

    assert!(result.contains("2026/12/04"));
    assert!(result.contains("1405/09/13"));
    assert!(result.contains("2585/09/13"));
    assert!(result.contains("Friday"));
    assert!(result.contains("338 / 365"));
    assert!(result.contains("Days remaining: 27"));
    assert!(result.contains("Leap year: No"));

    let invalid = date(2026, 2, 30);

    assert!(render_date_info(&invalid, G, &options(G),).is_none());
}
