use std::path::PathBuf;

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    version,
    about,
    arg_required_else_help = true,
    help_template = "{name} {version}\n{about-with-newline}\n{usage-heading} {usage}\n\n{all-args}"
)]
pub struct Cli {
    /// Files to display.
    #[arg(value_name = "FILE", required = true)]
    pub files: Vec<PathBuf>,

    /// Display tabs as \t
    #[arg(short = 't', long)]
    pub show_tabs: bool,

    /// Display line numbers
    #[arg(short = 'n', long)]
    pub number_lines: bool,
}
