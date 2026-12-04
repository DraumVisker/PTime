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

    let args = parser::Arguments::parse(raw)?;

    if args.flag("--help") {
        help::print_help();

        return Ok(());
    }

    if args.flag("--version") {
        println!("ptime {}", env!("CARGO_PKG_VERSION"));

        return Ok(());
    }

    commands::execute(&args)
}

mod live;

mod events;

mod tui;

mod personal;

mod final_commands;
