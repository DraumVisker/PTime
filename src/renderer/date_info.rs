use crate::calendar::calculations::{
    day_of_year, days_in_year, days_remaining_in_year, is_leap_year,
};

use crate::calendar::converter::{Calendar, convert, to_jdn};

use crate::calendar::date::Date;
use crate::calendar::weekday::day_of_week;

use super::colors;
use super::digits::format_number;
use super::language::{Language, Numerals, RenderOptions};
use super::month::calendar_color;
use super::month_names::{calendar_name, month_name};

pub fn format_date(date: &Date, numerals: Numerals) -> String {
    format_number(
        format!("{:04}/{:02}/{:02}", date.year, date.month, date.day,),
        numerals,
    )
}

pub fn format_long_date(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
) -> Option<String> {
    let weekday = day_of_week(date, calendar)?;

    let month = month_name(date.month, calendar, options.language)?;

    let day = format_number(date.day, options.numerals);

    let year = format_number(date.year, options.numerals);

    Some(match options.language {
        Language::English => {
            format!("{}, {} {} {}", weekday.name_en(), day, month, year,)
        }
        Language::Persian => {
            format!("{}، {} {} {}", weekday.name_fa(), day, month, year,)
        }
    })
}

pub fn progress_bar(current: u16, total: u16, width: usize) -> Option<String> {
    if total == 0 || current > total || width > 1000 {
        return None;
    }

    let filled = usize::from(current) * width / usize::from(total);

    Some(format!(
        "[{}{}]",
        "=".repeat(filled),
        "-".repeat(width - filled),
    ))
}

pub fn render_date_info(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
) -> Option<String> {
    let jdn = to_jdn(date, calendar)?;

    let mut output = String::new();

    let title = match options.language {
        Language::English => "Date Information",
        Language::Persian => "اطلاعات تاریخ",
    };

    output.push_str(&colors::paint(title, colors::BOLD, options.colors));

    output.push_str("\n\n");

    for target in [
        Calendar::Imperial,
        Calendar::SolarHijri,
        Calendar::Gregorian,
    ] {
        let name = calendar_name(target, options.language);

        let value = match convert(date, calendar, target) {
            Some(converted) => format_date(&converted, options.numerals),
            None => match options.language {
                Language::English => "Unavailable",
                Language::Persian => "خارج از محدوده",
            }
            .to_owned(),
        };

        output.push_str(&colors::paint(
            &format!("{name}: {value}"),
            calendar_color(target),
            options.colors,
        ));

        output.push('\n');
    }

    output.push('\n');

    let long_date = format_long_date(date, calendar, options)?;

    output.push_str(&long_date);
    output.push_str("\n\n");

    let ordinal = day_of_year(date, calendar)?;
    let total = days_in_year(date.year, calendar)?;

    let remaining = days_remaining_in_year(date, calendar)?;

    let leap = is_leap_year(date.year, calendar)?;

    let (day_label, remaining_label, leap_label, progress_label) = match options.language {
        Language::English => (
            "Day of year",
            "Days remaining",
            "Leap year",
            "Year progress",
        ),
        Language::Persian => ("روز سال", "روزهای باقی‌مانده", "سال کبیسه", "پیشرفت سال"),
    };

    let leap_text = match (leap, options.language) {
        (true, Language::English) => "Yes",
        (false, Language::English) => "No",
        (true, Language::Persian) => "بله",
        (false, Language::Persian) => "خیر",
    };

    let number = |value: u16| format_number(value, options.numerals);

    output.push_str(&format!(
        "{day_label}: {} / {}\n",
        number(ordinal),
        number(total),
    ));

    output.push_str(&format!("{remaining_label}: {}\n", number(remaining),));

    output.push_str(&format!("{leap_label}: {leap_text}\n",));

    output.push_str(&format!(
        "JDN: {}\n\n",
        format_number(jdn, options.numerals),
    ));

    let bar = progress_bar(ordinal, total, 25)?;

    let percentage = f64::from(ordinal) * 100.0 / f64::from(total);

    let progress = format!(
        "{bar} {}%",
        format_number(format!("{percentage:.2}"), options.numerals,),
    );

    output.push_str(progress_label);
    output.push('\n');

    output.push_str(&colors::paint(
        &progress,
        calendar_color(calendar),
        options.colors,
    ));

    output.push('\n');

    Some(output)
}
