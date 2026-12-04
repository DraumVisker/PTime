use crate::calendar::calculations::days_in_month;
use crate::calendar::converter::Calendar;
use crate::calendar::date::Date;
use crate::calendar::weekday::{Weekday, day_of_week};

use super::colors;
use super::digits::format_number;
use super::language::{Language, RenderOptions, WeekStart};
use super::month_names::month_name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthGrid {
    pub year: i32,
    pub month: u8,
    pub days: u8,
    pub offset: usize,
    pub weeks: Vec<[Option<u8>; 7]>,
}

pub fn weekday_offset(weekday: Weekday, week_start: WeekStart) -> usize {
    let iso = usize::from(weekday.iso_number() - 1);

    match week_start {
        WeekStart::Monday => iso,
        WeekStart::Saturday => (iso + 2) % 7,
        WeekStart::Sunday => (iso + 1) % 7,
    }
}

pub fn weekday_headers(language: Language, week_start: WeekStart) -> [&'static str; 7] {
    let mut headers = match language {
        Language::English => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        Language::Persian => ["د", "س", "چ", "پ", "ج", "ش", "ی"],
    };

    match week_start {
        WeekStart::Monday => {}
        WeekStart::Saturday => headers.rotate_right(2),
        WeekStart::Sunday => headers.rotate_right(1),
    }

    headers
}

pub fn build_month_grid(
    year: i32,
    month: u8,
    calendar: Calendar,
    week_start: WeekStart,
) -> Option<MonthGrid> {
    let days = days_in_month(year, month, calendar)?;

    let first = Date {
        year,
        month,
        day: 1,
    };

    let weekday = day_of_week(&first, calendar)?;

    let offset = weekday_offset(weekday, week_start);

    let mut cells = vec![None; offset];

    for day in 1..=days {
        cells.push(Some(day));
    }

    while cells.len() % 7 != 0 {
        cells.push(None);
    }

    let weeks = cells.as_chunks::<7>().0.to_vec();

    Some(MonthGrid {
        year,
        month,
        days,
        offset,
        weeks,
    })
}

pub fn calendar_color(calendar: Calendar) -> &'static str {
    match calendar {
        Calendar::Gregorian => colors::CYAN,
        Calendar::SolarHijri => colors::GREEN,
        Calendar::Imperial => colors::GOLD,
    }
}

pub fn is_weekend(weekday: Weekday, calendar: Calendar) -> bool {
    match calendar {
        Calendar::Gregorian => {
            matches!(weekday, Weekday::Saturday | Weekday::Sunday)
        }
        Calendar::SolarHijri | Calendar::Imperial => weekday == Weekday::Friday,
    }
}

pub fn render_month(
    year: i32,
    month: u8,
    calendar: Calendar,
    selected: Option<&Date>,
    options: &RenderOptions,
) -> Option<String> {
    let grid = build_month_grid(year, month, calendar, options.week_start)?;

    let name = month_name(month, calendar, options.language)?;

    let title = format!("{} {}", name, format_number(year, options.numerals),);

    let mut output = String::new();

    output.push_str(&colors::paint(
        &title,
        calendar_color(calendar),
        options.colors,
    ));

    output.push('\n');
    output.push_str(&"-".repeat(35));
    output.push('\n');

    let headers = weekday_headers(options.language, options.week_start);

    for header in headers {
        output.push_str(&format!("{header:^5}"));
    }

    output.push('\n');

    for week in &grid.weeks {
        for cell in week {
            let Some(day) = cell else {
                output.push_str("     ");
                continue;
            };

            let date = Date {
                year,
                month,
                day: *day,
            };

            let weekday = day_of_week(&date, calendar)?;

            let number = format_number(day, options.numerals);

            let selected_day = selected.is_some_and(|value| {
                value.year == year && value.month == month && value.day == *day
            });

            let formatted = if selected_day {
                format!("[{number:>2}] ")
            } else {
                format!(" {number:>2}  ")
            };

            let cell = if selected_day {
                colors::paint(&formatted, colors::HIGHLIGHT, options.colors)
            } else if is_weekend(weekday, calendar)
                || !crate::events::holidays_on(&date, calendar).is_empty()
            {
                colors::paint(&formatted, colors::RED, options.colors)
            } else {
                formatted
            };

            output.push_str(&cell);
        }

        output.push('\n');
    }

    output.push_str(&"-".repeat(35));
    output.push('\n');

    Some(output)
}
