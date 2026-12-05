use super::rtl::display_text;
use crate::calendar::calculations::{
    day_of_year, first_day_of_month, is_leap_year, last_day_of_month,
};
use crate::calendar::timezone::TodaySnapshot;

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
        center_text(&gold("P T I M E (Persian Time)", options), width - 2),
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
        center_text(
            &display_text(&format_long_date(date, calendar, options)?),
            PANEL_WIDTH - 2,
        ),
        String::new(),
    ];

    let mut headers = String::new();

    let mut labels = weekday_headers(options.language, options.week_start);

    if options.language == Language::Persian {
        labels.reverse();
    }

    for header in labels {
        headers.push_str(&gold(&format!("{header:^5}"), options));
    }

    lines.push(center_text(&headers, PANEL_WIDTH - 2));
    lines.push(String::new());

    for week in &grid.weeks {
        let mut line = String::new();

        let mut cells = *week;

        if options.language == Language::Persian {
            cells.reverse();
        }

        for cell in &cells {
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

                if is_weekend(day_of_week(&current, calendar)?, calendar)
                    || !crate::events::holidays_on(&current, calendar).is_empty()
                {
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
    snapshot: Option<&TodaySnapshot>,
) -> Option<String> {
    let mut lines = vec![String::new()];

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let label = calendar_name(target, options.language);

        let value = match match snapshot {
            Some(snapshot) => {
                let current = snapshot.date(target);

                Some(Date {
                    year: current.year,
                    month: current.month,
                    day: current.day,
                })
            }
            None => convert(date, calendar, target),
        } {
            Some(converted) => format_date(&converted, options.numerals),
            None => localized("Unavailable", "خارج از محدوده", options).to_owned(),
        };

        lines.push(format!(
            "  {}",
            colors::paint(&display_text(label), calendar_style(target), options.colors,)
        ));

        if let Some(snapshot) = snapshot {
            let clock = snapshot.clock(target);

            if options.show_clock {
                let time = format_number(clock.format(), options.numerals);
                lines.push(format!("  {value}  {time}"));
            } else {
                lines.push(format!("  {value}"));
            }

            lines.push(format!(
                "  {}",
                display_text(match (options.language, target) {
                    (Language::Persian, Calendar::Gregorian) => "زمان هماهنگ جهانی",
                    (Language::Persian, _) => "زمان رسمی ایران",
                    _ => crate::timezone_name(target),
                }),
            ));
        } else {
            lines.push(format!("  {value}"));
        }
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

    lines.push(format!(
        "  {}",
        display_text(&format!("{weekday} · {status}"))
    ));

    lines.push(format!(
        "  {}",
        display_text(&format!(
            "{}: {}",
            localized("Day of year", "روز سال", options,),
            format_number(day_of_year(date, calendar)?, options.numerals,),
        ))
    ));

    lines.push(String::new());

    while lines.len() < 14 {
        lines.push(String::new());
    }

    Some(boxed_panel(
        localized("Date & Time", "تاریخ و زمان", options),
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
    snapshot: Option<&TodaySnapshot>,
) -> Option<String> {
    let mut lines = Vec::new();

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let progress = match snapshot {
            Some(snapshot) => snapshot.year_progress(target),
            None => convert(date, calendar, target)
                .and_then(|date| crate::YearProgress::calculate(&date, target)),
        };

        let label = display_text(calendar_name(target, options.language));

        let style = calendar_style(target);

        let Some(progress) = progress else {
            lines.push(colors::paint(&label, style, options.colors));

            lines.push(display_text(localized(
                "Unavailable",
                "خارج از محدوده",
                options,
            )));

            lines.push(String::new());
            continue;
        };

        let number = |value: u16| format_number(value, options.numerals);

        let year = format_number(progress.year, options.numerals);

        let mut percentage = format_number(format!("{:.2}", progress.percentage), options.numerals);

        if options.language == Language::Persian {
            percentage = percentage.replace('.', "٫");
            percentage.push('٪');
        } else {
            percentage.push('%');
        }

        let title = format!("{label} · {year}");

        lines.push(center_text(
            &colors::paint(&title, style, options.colors),
            width - 2,
        ));

        let bar_width = width.saturating_sub(16);

        let filled = progress.filled_cells(bar_width).min(bar_width);

        let active = colors::paint(&"█".repeat(filled), style, options.colors);

        let inactive = colors::paint(&"░".repeat(bar_width - filled), colors::DIM, options.colors);

        let bar = if options.language == Language::Persian {
            format!("{percentage} {inactive}{active}")
        } else {
            format!("{active}{inactive} {percentage}")
        };

        lines.push(center_text(&bar, width - 2));

        let remaining_label =
            display_text(localized("Days remaining", "روزهای باقی‌مانده", options));

        let statistics = format!(
            "{} / {} | {}: {}",
            number(progress.elapsed),
            number(progress.total),
            remaining_label,
            number(progress.remaining),
        );

        lines.push(center_text(&statistics, width - 2));
    }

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
    snapshot: Option<&TodaySnapshot>,
) -> Option<String> {
    let mut lines = vec![
        "P T I M E (Persian Time)".to_owned(),
        format_long_date(date, calendar, options)?,
        String::new(),
    ];

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        if let Some(value) = match snapshot {
            Some(snapshot) => {
                let date = snapshot.date(target);

                Some(Date {
                    year: date.year,
                    month: date.month,
                    day: date.day,
                })
            }
            None => convert(date, calendar, target),
        } {
            lines.push(display_text(calendar_name(target, options.language)));

            let date_text = format_date(&value, options.numerals);
            if let Some(snapshot) = snapshot.filter(|_| options.show_clock) {
                lines.push(format!(
                    "{date_text}  {}",
                    format_number(snapshot.clock(target).format(), options.numerals)
                ));
            } else {
                lines.push(date_text);
            }
        }
    }

    if options.show_progress {
        lines.push(String::new());

        for target in [
            Calendar::SolarHijri,
            Calendar::Imperial,
            Calendar::Gregorian,
        ] {
            let progress = match snapshot {
                Some(snapshot) => snapshot.year_progress(target),
                None => convert(date, calendar, target)
                    .and_then(|date| crate::YearProgress::calculate(&date, target)),
            };

            let Some(progress) = progress else {
                continue;
            };

            lines.push(display_text(calendar_name(target, options.language)));

            let remaining = format_number(progress.remaining, options.numerals);

            let percentage = format_number(format!("{:.2}", progress.percentage), options.numerals);

            let percentage = if options.language == Language::Persian {
                format!("{}٪", percentage.replace('.', "٫"))
            } else {
                format!("{percentage}%")
            };

            lines.push(format!(
                "{}: {}",
                display_text(localized("Days remaining", "روزهای باقی‌مانده", options,)),
                remaining,
            ));

            lines.push(percentage);
        }
    }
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

fn render_royal_internal(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
    columns: usize,
    snapshot: Option<&TodaySnapshot>,
) -> Option<String> {
    to_jdn(date, calendar)?;

    if options.compact || columns < 42 {
        return render_compact(date, calendar, columns, options, snapshot);
    }

    let wide = columns >= 84;

    let width = if wide { WIDE_WIDTH } else { PANEL_WIDTH };

    let header = render_header(width, options);

    let month = render_month_panel(date, calendar, options)?;

    let info = render_information_panel(date, calendar, options, snapshot)?;

    let progress = if options.show_progress {
        format!(
            "{}\n",
            render_progress_panel(date, calendar, width, options, snapshot)?
        )
    } else {
        String::new()
    };

    let body = if wide {
        {
            let (month, info) = equalize_panel_heights(&month, &info);

            join_columns(&month, &info, PANEL_GAP)
        }
    } else {
        format!("{month}\n{info}")
    };

    let footer = [
        center_text("Persian Calendar & History", width),
        center_text("Inside Your Terminal.", width),
    ]
    .join("\n");

    Some(format!("{header}\n{body}\n{progress}{footer}"))
}

pub fn render_royal(date: &Date, calendar: Calendar, options: &RenderOptions) -> Option<String> {
    render_royal_responsive(date, calendar, options, 84)
}

pub fn render_royal_responsive(
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
    columns: usize,
) -> Option<String> {
    render_royal_internal(date, calendar, options, columns, None)
}

pub fn render_today_snapshot(
    snapshot: &TodaySnapshot,
    calendar: Calendar,
    options: &RenderOptions,
    columns: usize,
) -> Option<String> {
    render_royal_internal(
        snapshot.date(calendar),
        calendar,
        options,
        columns,
        Some(snapshot),
    )
}

pub fn render_live_events(date: &Date, calendar: Calendar, options: &RenderOptions) -> String {
    super::events::event_lines(date, calendar, options.language == Language::Persian)
        .iter()
        .map(|line| display_text(line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Keep complete frames inside the available terminal height.
#[allow(clippy::too_many_arguments)]
pub fn fit_live_dashboard(
    output: &str,
    date: &Date,
    calendar: Calendar,
    options: &RenderOptions,
    snapshot: Option<&TodaySnapshot>,
    columns: usize,
    rows: usize,
) -> String {
    if (options.compact || !options.show_events) && output.lines().count() <= rows {
        return output.to_owned();
    }
    let width = output.lines().map(visible_width).max().unwrap_or(0);
    let lines = if options.show_events {
        super::events::event_lines(date, calendar, options.language == Language::Persian)
            .iter()
            .map(|line| display_text(line))
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    // Only trim the header's decorative padding. Calendar information
    // contains intentional blank separators and must remain intact.
    fn line_is_empty_border(line: &str) -> bool {
        let mut chars = line.chars();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' && chars.next() == Some('[') {
                for next in chars.by_ref() {
                    if ('@'..='~').contains(&next) {
                        break;
                    }
                }
            } else if ch != '│' && !ch.is_whitespace() {
                return false;
            }
        }
        true
    }
    let mut header_finished = false;
    let tight = output
        .lines()
        .filter(|line| {
            if line.contains('╰') && line.contains('╯') {
                header_finished = true;
            }
            header_finished || !line_is_empty_border(line)
        })
        .collect::<Vec<_>>()
        .join("\n");
    if !options.compact && options.show_events && width >= 40 && width <= columns {
        let event_title = localized("Events & Holidays", "مناسبت‌ها", options);
        for limit in (1..=lines.len()).rev() {
            for base in [output, tight.as_str()] {
                let content = lines
                    .iter()
                    .filter(|line| !line.trim().is_empty())
                    .take(limit)
                    .map(|line| {
                        if options.language == Language::Persian {
                            format!(
                                "{}{} ",
                                " ".repeat(width.saturating_sub(3 + visible_width(line))),
                                line
                            )
                        } else {
                            format!(" {line}")
                        }
                    })
                    .collect::<Vec<_>>();
                if content.iter().any(|line| visible_width(line) > width - 2) {
                    continue;
                }
                let panel = boxed_panel(event_title, &content, width, options.colors);
                let full = if let Some((body, _)) = base.rsplit_once("Persian Calendar & History") {
                    format!(
                        "{}\n{panel}\n{}\n{}",
                        body.trim_end(),
                        center_text("Persian Calendar & History", width),
                        center_text("Inside Your Terminal.", width)
                    )
                } else {
                    format!("{base}\n{panel}")
                };
                if full.lines().count() <= rows {
                    return full;
                }
            }
        }
        if tight.lines().count() <= rows {
            return tight;
        }
    }

    let mut compact = vec!["P T I M E (Persian Time)".to_owned()];
    if !options.compact {
        for message in [
            localized(
                "Insufficient terminal space",
                "فضای ترمینال کافی نیست",
                options,
            ),
            localized(
                "Reduce font size or enlarge the window.",
                "فونت را کوچک‌تر کنید یا پنجره را بزرگ‌تر کنید.",
                options,
            ),
            localized(
                "Royal dashboard will restore automatically.",
                "داشبورد به صورت خودکار بازمی‌گردد.",
                options,
            ),
        ] {
            compact.push(display_text(message));
        }

        compact.insert(1, String::new());
        compact.push(String::new());
        compact.push("Ctrl+C to exit".to_owned());

        let width = compact
            .iter()
            .map(|line| crate::renderer::layout::visible_width(line))
            .max()
            .unwrap_or(0);

        return compact
            .iter()
            .map(|line| crate::renderer::layout::center_text(line, width))
            .collect::<Vec<_>>()
            .join("\n");
    }

    for target in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let value = match snapshot {
            Some(s) => Some(Date {
                year: s.date(target).year,
                month: s.date(target).month,
                day: s.date(target).day,
            }),
            None => convert(date, calendar, target),
        };
        if let Some(value) = value {
            compact.push(display_text(calendar_name(target, options.language)));
            let clock = snapshot
                .filter(|_| options.show_clock)
                .map(|s| format_number(s.clock(target).format(), options.numerals))
                .unwrap_or_default();
            compact.push(format!(
                "{}  {}",
                format_date(&value, options.numerals),
                clock
            ));
            if let Some(p) =
                crate::YearProgress::calculate(&value, target).filter(|_| options.show_progress)
            {
                compact.push(format!(
                    "{} / {} | {}: {}",
                    format_number(p.elapsed, options.numerals),
                    format_number(p.total, options.numerals),
                    display_text(localized("Remaining", "باقی‌مانده", options)),
                    format_number(p.remaining, options.numerals)
                ));
            }
        }
    }
    compact.extend(lines);
    compact
        .into_iter()
        .flat_map(|line| {
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                vec![String::new()]
            } else {
                chars
                    .chunks(columns.max(1))
                    .map(|chunk| chunk.iter().collect::<String>())
                    .collect()
            }
        })
        .take(rows)
        .collect::<Vec<_>>()
        .join("\n")
}
