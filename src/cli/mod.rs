mod commands;
mod help;
mod json;
mod parser;

pub fn run() -> Result<(), String> {
    let raw = std::env::args_os()
        .skip(1)
        .map(|value| {
            value
                .into_string()
                .map_err(|_| "Arguments must be valid UTF-8".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut args = parser::Arguments::parse(raw)?;

    if args.flag("--help") {
        help::print_help();

        return Ok(());
    }

    if args.flag("--version") {
        println!("ptime {}", env!("CARGO_PKG_VERSION"));

        return Ok(());
    }

    use ptime::renderer::colors::{Theme, with_theme};

    let theme = match args.values.remove("--theme") {
        Some(value) => {
            if !matches!(
                args.positional.first().map(String::as_str),
                None | Some("today" | "tui" | "month" | "year" | "info")
            ) {
                return Err("--theme is supported for dashboard, tui, month, year and info".into());
            }
            Theme::parse(&value).ok_or_else(|| format!("Unsupported theme: {value}"))?
        }
        None => Theme::Royal,
    };
    with_theme(theme, || commands::execute(&args))
}

mod live;

mod events;

mod tui;

mod personal;

mod final_commands;
