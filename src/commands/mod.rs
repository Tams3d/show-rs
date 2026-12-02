pub mod files;

use crate::cli::Cli;
use anyhow::Result;

pub fn run(args: Cli) -> Result<()> {
    files::run(args.files, args.show_tabs, args.number_lines)
}
