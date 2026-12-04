use std::io::{self, IsTerminal};
use std::process::ExitCode;

use ptime::calendar::calculations::today_local;
use ptime::calendar::converter::Calendar;

use ptime::config::{Config, calendar_name, config_path, parse_calendar};

use ptime::renderer::language::RenderOptions;

fn print_help() {
    println!(
        "PTime - Persian Calendar & History\n\n\
         Usage:\n\
         \x20 ptime\n\
         \x20 ptime --calendar <solar|imperial|gregorian>\n\
         \x20 ptime config show\n\
         \x20 ptime config path\n\
         \x20 ptime config set calendar <calendar>\n\
         \x20 ptime config reset\n\
         \x20 ptime --help\n\
         \x20 ptime --version"
    );
}

fn render_today(calendar: Calendar) -> Result<(), String> {
    let interactive = ptime::renderer::terminal::is_interactive();

    let size = ptime::renderer::terminal::terminal_size().unwrap_or_default();

    let mut options = RenderOptions::for_calendar(calendar);

    options.colors = interactive && std::env::var_os("NO_COLOR").is_none();

    let today = today_local(calendar).ok_or("Unable to determine local date")?;

    let dashboard = ptime::renderer::royal::render_royal_responsive(
        &today,
        calendar,
        &options,
        if interactive { size.columns } else { 84 },
    )
    .ok_or("Unable to render calendar")?;

    if interactive {
        let centered =
            ptime::renderer::layout::center_dashboard(&dashboard, size.columns, size.rows);

        print!("\x1b[2J\x1b[H{centered}\n");
    } else {
        println!("{dashboard}");
    }

    Ok(())
}

fn handle_config(args: &[String]) -> Result<(), String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    match args.as_slice() {
        ["show"] => {
            let config = Config::load().map_err(|error| error.to_string())?;

            println!("Configuration");
            println!("-------------");
            print!("{}", config.serialize());
        }

        ["path"] => {
            let path = config_path().map_err(|error| error.to_string())?;

            println!("{}", path.display());
        }

        ["set", "calendar", value] => {
            let calendar = parse_calendar(value).ok_or("Unsupported calendar")?;

            let mut config = Config::load().map_err(|error| error.to_string())?;

            config.calendar = calendar;

            config.save().map_err(|error| error.to_string())?;

            println!("Default calendar saved: {}", calendar_name(calendar));
        }

        ["reset"] => {
            let config = Config::default();

            config.save().map_err(|error| error.to_string())?;

            println!("Configuration reset successfully.");
            println!("Default calendar: {}", calendar_name(config.calendar));
        }

        _ => {
            return Err("Invalid config command. Use ptime --help".to_owned());
        }
    }

    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let arguments: Vec<&str> = args.iter().map(String::as_str).collect();

    match arguments.as_slice() {
        [] => {
            let config = Config::load().map_err(|error| error.to_string())?;

            render_today(config.calendar)
        }

        ["--calendar", value] | ["-c", value] => {
            let calendar = parse_calendar(value).ok_or("Unsupported calendar")?;

            render_today(calendar)
        }

        ["--help"] | ["-h"] => {
            print_help();
            Ok(())
        }

        ["--version"] | ["-V"] => {
            println!("ptime {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }

        ["config", ..] => handle_config(&args[1..]),

        _ => Err("Invalid arguments. Use ptime --help".to_owned()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ptime: {error}");
            ExitCode::FAILURE
        }
    }
}
