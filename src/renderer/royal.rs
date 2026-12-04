use crate::calendar::calculations::{
    day_of_year, days_in_year, days_remaining_in_year, first_day_of_month, is_leap_year,
    last_day_of_month,
};

use crate::calendar::converter::{Calendar, convert, to_jdn};

use crate::calendar::date::Date;
use crate::calendar::weekday::day_of_week;

use super::colors;
use super::date_info::{format_date, format_long_date};
use super::digits::format_number;
use super::language::{Language, RenderOptions};
use super::layout::*;
use super::month::{build_month_grid, is_weekend, weekday_headers};
use super::month_names::{calendar_name, month_name};

const PANEL_WIDTH: usize = 40;
const PANEL_GAP: usize = 2;
const WIDE_WIDTH: usize = PANEL_WIDTH * 2 + PANEL_GAP;

fn gold(text: &str, options: &RenderOptions) -> String {
    colors::paint(text, colors::GOLD, options.colors)
}

fn localized<'a>(english: &'a str, persian: &'a str, options: &RenderOptions) -> &'a str {
    match options.language {
        Language::English => english,
        Language::Persian => persian,
    }
}

fn calendar_style(calendar: Calendar) -> &'static str {
    match calendar {
        Calendar::SolarHijri => colors::GREEN,
        Calendar::Imperial => colors::GOLD,
        Calendar::Gregorian => colors::CYAN,
    }
}

fn render_header(width: usize, options: &RenderOptions) -> String {
    let lines = vec![
        String::new(),
        center_text(&gold("P T I M E", options), width - 2),
        center_text(&gold("P E R S I A N   T I M E", options), width - 2),
        center_text("History · Time · Civilization", width - 2),
        String::new(),
    ];

    boxed_panel("", &lines, width, options.colors)
}

fn render_month_panel(date: &Date, calendar: Calendar, options: &RenderOptions) -> Option<String> {
    let grid = build_month_grid(date.year, date.month, calendar, options.week_start)?;

    let name = month_name(date.month, calendar, options.language)?;

    let year = format_number(date.year, options.numerals);

    let title = format!("{name} {year}");

    let mut lines = vec![
        String::new(),
        center_text(&format_long_date(date, calendar, options)?, PANEL_WIDTH - 2),
        String::new(),
    ];

    let mut headers = String::new();

    for header in weekday_headers(options.language, options.week_start) {
        headers.push_str(&gold(&format!("{header:^5}"), options));
    }

    lines.push(center_text(&headers, PANEL_WIDTH - 2));
    lines.push(String::new());

    for week in &grid.weeks {
        let mut line = String::new();

        for cell in week {
            let Some(day) = cell else {
                line.push_str("     ");
                continue;
            };

            let current = Date {
                year: date.year,
                month: date.month,
                day: *day,
            };

            let number = format_number(day, options.numerals);

            let selected = *day == date.day;

            let cell = if selected {
                colors::paint(
                    &format!("[{number:>2}] "),
                    colors::HIGHLIGHT,
                    options.colors,
                )
            } else {
                let text = format!(" {number:>2}  ");

                if is_weekend(day_of_week(&current, calendar)?, calendar) {
                    colors::paint(&text, colors::RED, options.colors)
                } else {
                    text
                }
            };

            line.push_str(&cell);
        }

        lines.push(center_text(&line, PANEL_WIDTH - 2));
    }

    for _ in grid.weeks.len()..6 {
        lines.push(String::new());
    }

    lines.push(String::new());

    let first = first_day_of_month(date, calendar)?;
    let last = last_day_of_month(date, calendar)?;

    if let (Some(first), Some(last)) = (
        convert(&first, calendar, Calendar::Gregorian),
        convert(&last, calendar, Calendar::Gregorian),
    ) {
        let range = format!(
            "{} - {}",
            format_date(&first, options.numerals),
            format_date(&last, options.numerals),
        );

        lines.push(center_text(&range, PANEL_WIDTH - 2));
    } else {
        lines.push(String::new());
    }

    lines.push(String::new());

    Some(boxed_panel(&title, &lines, PANEL_WIDTH, options.colors))
}

fn render_information_panel(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
) -> Option<String> {
    let mut lines = vec![String::new()];

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let label = calendar_name(target, options.language);

        let value = match convert(date, calendar, target) {
            Some(converted) => format_date(&converted, options.numerals),
            None => localized("Unavailable", "خارج از محدوده", options).to_owned(),
        };

        lines.push(format!(
            "  {}",
            colors::paint(label, calendar_style(target), options.colors,)
        ));

        lines.push(format!("  {value}"));
        lines.push(String::new());
    }

    let leap = is_leap_year(date.year, calendar)?;

    let status = if leap {
        localized("Leap Year", "سال کبیسه", options)
    } else {
        localized("Common Year", "سال عادی", options)
    };

    let weekday = day_of_week(date, calendar)?;

    let weekday = match options.language {
        Language::English => weekday.name_en(),
        Language::Persian => weekday.name_fa(),
    };

    lines.push(format!("  {weekday} · {status}"));

    lines.push(format!(
        "  JDN: {}",
        format_number(to_jdn(date, calendar)?, options.numerals,)
    ));

    lines.push(String::new());

    while lines.len() < 14 {
        lines.push(String::new());
    }

    Some(boxed_panel(
        localized("Date Information", "اطلاعات تاریخ", options),
        &lines,
        PANEL_WIDTH,
        options.colors,
    ))
}

fn render_progress_panel(
    date: &Date,
    calendar: Calendar,
    width: usize,
    options: &RenderOptions,
) -> Option<String> {
    let ordinal = day_of_year(date, calendar)?;
    let total = days_in_year(date.year, calendar)?;

    let remaining = days_remaining_in_year(date, calendar)?;

    let percentage = f64::from(ordinal) * 100.0 / f64::from(total);

    let bar_width = width.saturating_sub(16);

    let filled = usize::from(ordinal) * bar_width / usize::from(total);

    let bar = format!(
        "{}{}",
        colors::paint(&"█".repeat(filled), colors::GOLD, options.colors,),
        colors::paint(&"░".repeat(bar_width - filled), colors::DIM, options.colors,),
    );

    let percentage = format_number(format!("{percentage:.2}"), options.numerals);

    let progress = format!("{bar} {percentage}%");

    let elapsed = format!(
        "{} / {}",
        format_number(ordinal, options.numerals),
        format_number(total, options.numerals),
    );

    let remaining = format!(
        "{}: {}",
        localized("Days remaining", "روزهای باقی‌مانده", options,),
        format_number(remaining, options.numerals),
    );

    let lines = vec![
        String::new(),
        center_text(&progress, width - 2),
        center_text(&elapsed, width - 2),
        center_text(&remaining, width - 2),
        String::new(),
    ];

    Some(boxed_panel(
        localized("Year Progress", "پیشرفت سال", options),
        &lines,
        width,
        options.colors,
    ))
}

fn render_compact(
    date: &Date,
    calendar: Calendar,
    columns: usize,
    options: &RenderOptions,
) -> Option<String> {
    let mut lines = vec![
        "P T I M E".to_owned(),
        format_long_date(date, calendar, options)?,
        String::new(),
    ];

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        if let Some(value) = convert(date, calendar, target) {
            lines.push(calendar_name(target, options.language).to_owned());

            lines.push(format_date(&value, options.numerals));
        }
    }

    let ordinal = day_of_year(date, calendar)?;
    let total = days_in_year(date.year, calendar)?;

    let percentage = f64::from(ordinal) * 100.0 / f64::from(total);

    lines.push(String::new());

    lines.push(format!(
        "{}%",
        format_number(format!("{percentage:.2}"), options.numerals,),
    ));

    let mut output = Vec::new();

    for line in lines {
        if line.is_empty() {
            output.push(String::new());
            continue;
        }

        let chars: Vec<char> = line.chars().collect();

        for chunk in chars.chunks(columns.max(1)) {
            output.push(chunk.iter().collect::<String>());
        }
    }

    Some(output.join("\n"))
}

pub fn render_royal_responsive(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
    columns: usize,
) -> Option<String> {
    to_jdn(date, calendar)?;

    if columns < 42 {
        return render_compact(date, calendar, columns, options);
    }

    let wide = columns >= 84;

    let width = if wide { WIDE_WIDTH } else { PANEL_WIDTH };

    let header = render_header(width, options);

    let month = render_month_panel(date, calendar, options)?;

    let info = render_information_panel(date, calendar, options)?;

    let progress = render_progress_panel(date, calendar, width, options)?;

    let body = if wide {
        join_columns(&month, &info, PANEL_GAP)
    } else {
        format!("{month}\n{info}")
    };

    let footer = [
        center_text("Persian Calendar & History", width),
        center_text("Inside Your Terminal.", width),
    ]
    .join("\n");

    Some(format!("{header}\n{body}\n{progress}\n{footer}"))
}

pub fn render_royal(date: &Date, calendar: Calendar, options: &RenderOptions) -> Option<String> {
    render_royal_responsive(date, calendar, options, 84)
}
