use anyhow::{Context, Result};
use std::{
    env,
    fs::File,
    io::{self, copy, Write},
    process,
};

fn run() -> Result<()> {
    let args = env::args_os().skip(1);
    let mut output = io::stdout().lock();

    for filepath in args {
        let mut file =
            File::open(&filepath).with_context(|| format!("failed to open {:?}", filepath))?;
        
        copy(&mut file, &mut output).with_context(|| format!("failed to copy {:?}", filepath))?;
    }

    output.flush()?;

    Ok(())
}

fn main() -> process::ExitCode {
    match run() {
        Ok(()) => process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            process::ExitCode::FAILURE
        }
    }
}
