mod calendar;
mod renderer;

use std::io::{self, IsTerminal};
use std::process::ExitCode;

use calendar::calculations::today_local;
use calendar::converter::Calendar;

use renderer::date_info::render_date_info;
use renderer::language::RenderOptions;
use renderer::month::render_month;

fn print_banner() {
    println!(
        "\n    Persian Calendar & History\n\n\
         \x20   Persian Time, History & Civilization\n\
         \x20   Inside Your Terminal.\n"
    );
}

fn run() -> Result<(), &'static str> {
    let calendar = Calendar::Imperial;

    let mut options = RenderOptions::for_calendar(calendar);

    options.colors = io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();

    let today = today_local(calendar).ok_or("Unable to determine local date")?;

    let month = render_month(today.year, today.month, calendar, Some(&today), &options)
        .ok_or("Unable to render calendar")?;

    let information =
        render_date_info(&today, calendar, &options).ok_or("Unable to render date information")?;

    print_banner();

    println!("{month}");
    println!("{information}");

    Ok(())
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
