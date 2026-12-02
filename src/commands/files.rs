use std::{
    fs::File,
    io::{self, BufReader, BufWriter, ErrorKind, Read, Write},
    path::PathBuf,
};

use anyhow::{Context, Result};

const BUFFER_SIZE: usize = 8 * 1024;

pub fn run(files: Vec<PathBuf>, show_tabs: bool, number_lines: bool) -> Result<()> {
    let stdout = io::stdout();
    let mut output = BufWriter::new(stdout.lock());

    let mut buffer = [0u8; BUFFER_SIZE];
    let mut transformed = Vec::with_capacity(BUFFER_SIZE * 2);

    let mut line_number = 1;
    let mut at_line_start = true;

    for filepath in files {
        let file = File::open(&filepath)
            .with_context(|| format!("failed to open {}", filepath.display()))?;
        let mut reader = BufReader::new(file);

        loop {
            let n = match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => n,
                Err(err) if err.kind() == ErrorKind::Interrupted => continue,
                Err(err) => {
                    return Err(err)
                        .with_context(|| format!("failed to read {}", filepath.display()));
                }
            };

            let result = if show_tabs || number_lines {
                transform(
                    &buffer[..n],
                    &mut transformed,
                    show_tabs,
                    number_lines,
                    &mut line_number,
                    &mut at_line_start,
                );

                output.write_all(&transformed)
            } else {
                output.write_all(&buffer[..n])
            };

            match result {
                Ok(()) => {}
                Err(err) if err.kind() == ErrorKind::BrokenPipe => return Ok(()),
                Err(err) => {
                    return Err(err)
                        .with_context(|| format!("failed to write {}", filepath.display()));
                }
            }
        }
    }

    match output.flush() {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(err).context("failed to write to standard output"),
    }
}

fn transform(
    input: &[u8],
    output: &mut Vec<u8>,
    show_tabs: bool,
    number_lines: bool,
    line_number: &mut usize,
    at_line_start: &mut bool,
) {
    output.clear();

    for &byte in input {
        if number_lines && *at_line_start {
            write!(output, "{:<6}  ", *line_number).expect("writing to a Vec cannot fail");

            *line_number += 1;
            *at_line_start = false;
        }

        if show_tabs && byte == b'\t' {
            output.extend_from_slice(b"\\t");
        } else {
            output.push(byte);
        }

        if byte == b'\n' {
            *at_line_start = true;
        }
    }
}
