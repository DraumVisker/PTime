#![forbid(unsafe_code)]

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,

        Err(error) => {
            eprintln!("ptime: {error}");

            ExitCode::FAILURE
        }
    }
}
