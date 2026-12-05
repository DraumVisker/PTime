use ptime::{Calendar, Date};

use ptime::calendar::calculations as calc;
use ptime::calendar::converter::convert;
use ptime::calendar::weekday::day_of_week;

use ptime::config::{Config, calendar_name, config_path};

use ptime::renderer::date_info::{format_date, render_date_info};

use ptime::renderer::language::{Language, Numerals, RenderOptions, WeekStart};

use ptime::renderer::layout::center_dashboard;
use ptime::renderer::month::render_month;
use ptime::renderer::royal::{render_royal_responsive, render_today_snapshot};
use ptime::renderer::terminal::{is_interactive, terminal_size};
use ptime::renderer::year::render_year;

use super::parser::Arguments;
use super::{json, parser};

fn today(calendar: Calendar, args: &Arguments) -> Result<Date, String> {
    let result = if args.flag("--utc") {
        calc::today_utc(calendar)
    } else {
        ptime::today(calendar)
    };

    result.ok_or_else(|| "Unable to determine current date".to_owned())
}

fn selected_calendar(args: &Arguments) -> Result<Calendar, String> {
    match args.value("--calendar") {
        Some(value) => parser::calendar(value),
        None => Config::load()
            .map(|config| config.calendar)
            .map_err(|error| error.to_string()),
    }
}

fn options(calendar: Calendar, args: &Arguments) -> Result<RenderOptions, String> {
    let mut options = RenderOptions::for_calendar(calendar);

    options.colors = is_interactive()
        && !args.flag("--no-color")
        && !args.flag("--json")
        && std::env::var_os("NO_COLOR").is_none();

    let saved = Config::load().map_err(|error| error.to_string())?;
    let default_language = match saved.language {
        Some(Language::Persian) => "fa",
        _ => "en",
    };
    match args.value("--lang").or(Some(default_language)) {
        None | Some("en") => {}
        Some("fa") => {
            options = options.persian();
        }
        Some(value) => {
            return Err(format!("Unsupported language: {value}"));
        }
    }

    let default_digits = saved.numerals.map(|value| match value {
        Numerals::Latin => "latin",
        Numerals::Persian => "persian",
    });
    match args.value("--digits").or(default_digits) {
        None => {}
        Some("latin") => options.numerals = Numerals::Latin,
        Some("persian") => options.numerals = Numerals::Persian,
        Some(value) => {
            return Err(format!("Unsupported numerals: {value}"));
        }
    }

    let default_week = saved.week_start.map(|value| match value {
        WeekStart::Monday => "monday",
        WeekStart::Saturday => "saturday",
        WeekStart::Sunday => "sunday",
    });
    match args.value("--week-start").or(default_week) {
        None => {}
        Some("monday") => options.week_start = WeekStart::Monday,
        Some("saturday") => options.week_start = WeekStart::Saturday,
        Some("sunday") => options.week_start = WeekStart::Sunday,
        Some(value) => {
            return Err(format!("Unsupported week start: {value}"));
        }
    }

    options.show_events = !args.flag("--no-events") && saved.show_events.unwrap_or(true);
    options.show_progress = !args.flag("--no-progress") && saved.show_progress.unwrap_or(true);
    options.show_clock = !args.flag("--no-clock") && saved.show_clock.unwrap_or(true);
    options.compact = match args.value("--layout") {
        None => saved.layout.unwrap_or(false),
        Some("royal") => false,
        Some("compact") => true,
        Some(value) => return Err(format!("Unsupported layout: {value}")),
    };
    Ok(options)
}

fn valid_date(value: &str, calendar: Calendar) -> Result<Date, String> {
    let date = parser::parse_date(value)?;

    if !calc::is_valid_date(&date, calendar) {
        return Err(format!("Invalid date: {value}"));
    }

    Ok(date)
}

fn print_date(
    date: &Date,
    calendar: Calendar,
    args: &Arguments,
    options: &RenderOptions,
) -> Result<(), String> {
    if args.flag("--json") {
        println!(
            "{}",
            super::export::reformat(
                &json::date_json(date, calendar).ok_or("Unable to serialize date")?
            )?
        );
    } else {
        println!("{}", format_date(date, options.numerals));
    }

    Ok(())
}

pub fn handle_config(args: &[String]) -> Result<(), String> {
    let parts: Vec<&str> = args.iter().map(String::as_str).collect();

    match parts.as_slice() {
        ["show"] => {
            let config = Config::load().map_err(|error| error.to_string())?;

            print!("{}", config.serialize());
        }

        ["path"] => {
            let path = config_path().map_err(|error| error.to_string())?;

            println!("{}", path.display());
        }

        ["set", "calendar", value] => {
            let calendar = parser::calendar(value)?;

            let mut config = Config::load().map_err(|error| error.to_string())?;

            config.calendar = calendar;

            config.save().map_err(|error| error.to_string())?;

            println!("Default calendar saved: {}", calendar_name(calendar),);
        }

        [
            "set",
            key @ ("language" | "digits" | "week-start" | "theme" | "layout" | "watch"
            | "show-events" | "show-progress" | "show-clock"),
            value,
        ] => {
            let mut config = Config::load().map_err(|error| error.to_string())?;
            config.set(key, value).map_err(|error| error.to_string())?;
            config.save().map_err(|error| error.to_string())?;
            println!("Saved {key}: {value}");
        }

        ["reset"] => {
            Config::default()
                .save()
                .map_err(|error| error.to_string())?;

            println!("Configuration reset successfully.");
            println!("Default calendar: solar");
        }

        _ => return Err("Invalid config command. Use ptime --help".to_owned()),
    }

    Ok(())
}

fn dashboard(
    date: &Date,
    calendar: Calendar,
    args: &Arguments,
    options: &RenderOptions,
    snapshot: Option<&ptime::TodaySnapshot>,
) -> Result<(), String> {
    if args.flag("--json") {
        if let Some(snapshot) = snapshot {
            println!(
                "{}",
                super::export::reformat(
                    &json::snapshot_json(snapshot, calendar)
                        .ok_or("Unable to serialize snapshot")?
                )?
            );

            return Ok(());
        }

        return print_date(date, calendar, args, options);
    }

    let interactive = is_interactive();
    let size = terminal_size().unwrap_or_default();

    let columns = if interactive { size.columns } else { 84 };

    let output = match snapshot {
        Some(snapshot) => render_today_snapshot(snapshot, calendar, options, columns),
        None => render_royal_responsive(date, calendar, options, columns),
    }
    .ok_or("Unable to render dashboard")?;

    let output = ptime::renderer::royal::fit_live_dashboard(
        &output,
        date,
        calendar,
        options,
        snapshot,
        columns,
        if interactive {
            size.rows.saturating_sub(1)
        } else {
            usize::MAX
        },
    );

    if interactive {
        let centered = center_dashboard(&output, size.columns, size.rows);

        println!("\x1b[2J\x1b[H{centered}");
    } else {
        println!("{output}");
    }

    Ok(())
}

fn arithmetic(
    date: &Date,
    calendar: Calendar,
    args: &Arguments,
    subtract: bool,
) -> Result<Date, String> {
    let units = ["--days", "--weeks", "--months", "--years"];

    let selected: Vec<&str> = units
        .into_iter()
        .filter(|unit| args.value(unit).is_some())
        .collect();

    if selected.len() != 1 {
        return Err("Specify exactly one date unit".to_owned());
    }

    let unit = selected[0];
    let amount = parser::number::<i64>(args.require(unit)?)?;

    let result = match (subtract, unit) {
        (false, "--days") => calc::add_days(date, amount, calendar),
        (true, "--days") => calc::subtract_days(date, amount, calendar),
        (false, "--weeks") => calc::add_weeks(date, amount, calendar),
        (true, "--weeks") => calc::subtract_weeks(date, amount, calendar),
        (false, "--months") => calc::add_months(date, amount, calendar),
        (true, "--months") => calc::subtract_months(date, amount, calendar),
        (false, "--years") => calc::add_years(date, amount, calendar),
        (true, "--years") => calc::subtract_years(date, amount, calendar),
        _ => None,
    };

    result.ok_or_else(|| "Date arithmetic exceeds supported range".to_owned())
}

pub fn execute(args: &Arguments) -> Result<(), String> {
    let parts: Vec<&str> = args.positional.iter().map(String::as_str).collect();

    if let ["config", rest @ ..] = parts.as_slice() {
        args.validate_options(&[], &[])?;

        let rest: Vec<String> = rest.iter().map(|value| (*value).to_owned()).collect();

        return handle_config(&rest);
    }

    if let ["convert", value] = parts.as_slice() {
        args.validate_options(
            &["--from", "--to", "--lang", "--digits"],
            &["--json", "--no-color"],
        )?;

        let source = parser::calendar(args.require("--from")?)?;
        let target = parser::calendar(args.require("--to")?)?;
        let date = valid_date(value, source)?;

        let result = convert(&date, source, target).ok_or("Conversion exceeds supported range")?;

        return print_date(&result, target, args, &options(target, args)?);
    }

    if let ["search", query] = parts.as_slice() {
        args.validate_options(&["--lang", "--category"], &["--json", "--no-color"])?;
        let options = options(Calendar::SolarHijri, args)?;
        return super::events::show_search(
            query,
            args.value("--category"),
            options.language == Language::Persian,
            args.flag("--json"),
        );
    }

    if let ["history", rest @ ..] = parts.as_slice() {
        if rest.len() > 1 {
            return Err("Usage: ptime history [QUERY]".into());
        }
        let opts = options(Calendar::SolarHijri, args)?;
        return super::final_commands::history(
            args,
            rest.first().copied().unwrap_or(""),
            opts.language == Language::Persian,
        );
    }

    if let ["equinox", year] = parts.as_slice() {
        return super::final_commands::equinox(args, year);
    }

    let common = ["--calendar", "--lang", "--digits", "--week-start"];

    if parts.as_slice() == ["tui"] {
        args.validate_options(&common, &["--no-color"])?;
        let calendar = selected_calendar(args)?;
        return super::tui::run(calendar, options(calendar, args)?);
    }

    if let ["personal", rest @ ..] = parts.as_slice() {
        args.validate_options(&["--calendar"], &["--json"])?;
        if args.flag("--json") && rest != ["list"] {
            return Err("JSON is supported for personal list only".into());
        }
        return super::personal::run(rest, selected_calendar(args)?, args.flag("--json"));
    }

    let flags = ["--json", "--utc", "--no-color"];

    match parts.as_slice() {
        ["events"] | ["events", _] => {
            args.validate_options(&common, &["--json", "--utc", "--no-color"])?;
        }

        ["upcoming"] => {
            let mut allowed = common.to_vec();
            allowed.push("--days");

            args.validate_options(&allowed, &["--json", "--utc", "--no-color"])?;
        }

        ["add" | "subtract", _] => {
            args.validate_options(
                &[
                    "--calendar",
                    "--lang",
                    "--digits",
                    "--days",
                    "--weeks",
                    "--months",
                    "--years",
                ],
                &["--json", "--no-color"],
            )?;
        }

        ["month", ..] | ["year", ..] => {
            args.validate_options(&common, &["--utc", "--no-color"])?;
        }

        [] | ["today"] => {
            let mut allowed = common.to_vec();
            allowed.extend(["--watch", "--layout"]);
            args.validate_options(
                &allowed,
                &[
                    "--json",
                    "--utc",
                    "--no-color",
                    "--once",
                    "--date-only",
                    "--time-only",
                    "--no-events",
                    "--no-progress",
                    "--no-clock",
                ],
            )?;
            if args.flag("--date-only") && args.flag("--time-only") {
                return Err("Choose either --date-only or --time-only".into());
            }
            if args.flag("--json") && (args.flag("--time-only") || args.flag("--date-only")) {
                return Err("Use --json without date-only or time-only".into());
            }
            if args.value("--watch").is_some()
                && (args.flag("--once") || args.flag("--json") || args.flag("--date-only"))
            {
                return Err("--watch requires live mode".into());
            }
            if args.flag("--time-only") && args.flag("--no-clock") {
                return Err("--time-only conflicts with --no-clock".into());
            }
        }

        ["info", _] | ["weekday", _] | ["diff", _, _] => {
            args.validate_options(&common, &flags)?;
        }

        _ => return Err("Invalid command. Use ptime --help".to_owned()),
    }

    let calendar = selected_calendar(args)?;
    let options = options(calendar, args)?;

    match parts.as_slice() {
        ["events"] | ["events", _] => {
            let date = if let Some(value) = parts.get(1) {
                super::parser::parse_date(value)?
            } else {
                today(calendar, args)?
            };

            if !calc::is_valid_date(&date, calendar) {
                return Err("Invalid date".to_owned());
            }

            super::events::show_events(
                &date,
                calendar,
                options.language == Language::Persian,
                args.flag("--json"),
            )
        }

        ["upcoming"] => {
            let days = parser::number::<u32>(args.value("--days").unwrap_or("30"))?;

            let date = today(calendar, args)?;

            super::events::show_upcoming(
                &date,
                calendar,
                days,
                options.language == Language::Persian,
                args.flag("--json"),
            )
        }

        [] | ["today"] => {
            let refresh = match args.value("--watch") {
                Some(value) => parser::number::<u64>(value)?,
                None => Config::load()
                    .map_err(|error| error.to_string())?
                    .refresh
                    .unwrap_or(1),
            };
            if !(1..=3600).contains(&refresh) {
                return Err("Refresh interval must be 1..=3600 seconds".into());
            }
            if args.flag("--date-only") {
                return print_date(&today(calendar, args)?, calendar, args, &options);
            }
            let render = || {
                if args.flag("--time-only") {
                    let timestamp = calc::system_unix_timestamp().ok_or("Time unavailable")?;
                    let target = if args.flag("--utc") {
                        Calendar::Gregorian
                    } else {
                        calendar
                    };
                    let clock = ptime::clock_at(timestamp, target).ok_or("Time unavailable")?;
                    let text =
                        ptime::renderer::digits::format_number(clock.format(), options.numerals);
                    if is_interactive() && !args.flag("--once") {
                        print!("\r{text}");
                    } else {
                        println!("{text}");
                    }
                    return Ok(());
                }
                if args.flag("--utc") {
                    let date = today(calendar, args)?;

                    dashboard(&date, calendar, args, &options, None)
                } else {
                    let snapshot =
                        ptime::TodaySnapshot::now().ok_or("Unable to determine current time")?;

                    dashboard(
                        snapshot.date(calendar),
                        calendar,
                        args,
                        &options,
                        Some(&snapshot),
                    )
                }
            };

            if is_interactive() && !args.flag("--once") && !args.flag("--json") {
                super::live::run(render, refresh)
            } else {
                render()
            }
        }

        ["month"] => {
            let date = today(calendar, args)?;

            let output = render_month(date.year, date.month, calendar, Some(&date), &options)
                .ok_or("Unable to render month")?;

            println!("{output}");

            Ok(())
        }

        ["month", year, month] => {
            let year = parser::number::<i32>(year)?;
            let month = parser::number::<u8>(month)?;

            let current = today(calendar, args).ok();

            let output = render_month(year, month, calendar, current.as_ref(), &options)
                .ok_or("Invalid or unsupported month")?;

            println!("{output}");

            Ok(())
        }

        ["year"] | ["year", _] => {
            let current = today(calendar, args).ok();

            let year = match parts.get(1) {
                Some(value) => parser::number::<i32>(value)?,
                None => {
                    current
                        .as_ref()
                        .ok_or("Unable to determine current year")?
                        .year
                }
            };

            let output = render_year(year, calendar, current.as_ref(), &options)
                .ok_or("Invalid or unsupported year")?;

            println!("{output}");

            Ok(())
        }

        ["info", value] => {
            let date = valid_date(value, calendar)?;

            if args.flag("--json") {
                return print_date(&date, calendar, args, &options);
            }

            let output = render_date_info(&date, calendar, &options)
                .ok_or("Unable to render date information")?;

            println!("{output}");

            Ok(())
        }

        ["weekday", value] => {
            let date = valid_date(value, calendar)?;

            let weekday = day_of_week(&date, calendar).ok_or("Unable to calculate weekday")?;

            if args.flag("--json") {
                println!(
                    "{}",
                    super::export::serialize(
                        &serde_json::json!({"weekday":weekday.name_en(),"iso_number":weekday.iso_number(),"iranian_number":weekday.iranian_number()})
                    )?
                );
            } else {
                let name = match options.language {
                    Language::English => weekday.name_en(),
                    Language::Persian => weekday.name_fa(),
                };

                println!("{}", ptime::renderer::rtl::display_text(name));
            }

            Ok(())
        }

        [command @ ("add" | "subtract"), value] => {
            let date = valid_date(value, calendar)?;

            let result = arithmetic(&date, calendar, args, *command == "subtract")?;

            print_date(&result, calendar, args, &options)
        }

        ["diff", first, second] => {
            let first = valid_date(first, calendar)?;
            let second = valid_date(second, calendar)?;

            let days = calc::days_between(&first, calendar, &second, calendar)
                .ok_or("Unable to calculate date difference")?;

            if args.flag("--json") {
                println!(
                    "{}",
                    super::export::serialize(&serde_json::json!({"days":days}))?
                );
            } else {
                println!(
                    "{}",
                    ptime::renderer::digits::format_number(days, options.numerals,)
                );
            }

            Ok(())
        }

        _ => Err("Invalid arguments. Use ptime --help".to_owned()),
    }
}

pub fn export_today_csv(args: &Arguments) -> Result<(), String> {
    if !args.positional.is_empty() && args.positional != ["today"] {
        return Err("CSV is currently supported only for today".into());
    }
    args.validate_options(&[], &["--once", "--no-color"])?;
    let snapshot = ptime::TodaySnapshot::now().ok_or("Time unavailable")?;
    let mut output = String::from(
        "calendar,date,time,timezone,day_of_year,days_in_year,days_remaining,year_progress\n",
    );
    for calendar in [
        Calendar::SolarHijri,
        Calendar::Imperial,
        Calendar::Gregorian,
    ] {
        let date = snapshot.date(calendar);
        let progress = snapshot
            .year_progress(calendar)
            .ok_or("Progress unavailable")?;
        output.push_str(&format!(
            "{},{:04}-{:02}-{:02},{},{},{},{},{},{:.2}\n",
            calendar_name(calendar),
            date.year,
            date.month,
            date.day,
            snapshot.clock(calendar).format(),
            ptime::timezone_name(calendar),
            progress.elapsed,
            progress.total,
            progress.remaining,
            progress.percentage
        ));
    }
    print!("{output}");
    Ok(())
}
