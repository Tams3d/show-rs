use std::process;

mod cli;
mod commands;

use clap::Parser;

fn main() -> process::ExitCode {
    let cli = cli::Cli::parse();

    match commands::run(cli) {
        Ok(()) => process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            process::ExitCode::FAILURE
        }
    }
}
