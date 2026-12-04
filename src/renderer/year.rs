use crate::calendar::converter::Calendar;
use crate::calendar::date::Date;

use super::colors;
use super::digits::format_number;
use super::language::RenderOptions;
use super::month::{calendar_color, render_month};
use super::month_names::calendar_name;

pub fn render_year(
    year: i32,
    calendar: Calendar,
    selected: Option<&Date>,
    options: &RenderOptions,
) -> Option<String> {
    let mut output = String::new();

    let title = format!(
        "{} — {}",
        calendar_name(calendar, options.language),
        format_number(year, options.numerals),
    );

    output.push_str(&colors::paint(
        &title,
        calendar_color(calendar),
        options.colors,
    ));

    output.push('\n');
    output.push_str(&"=".repeat(35));
    output.push_str("\n\n");

    for month in 1..=12 {
        let rendered = render_month(year, month, calendar, selected, options)?;

        output.push_str(&rendered);
        output.push('\n');
    }

    Some(output)
}
