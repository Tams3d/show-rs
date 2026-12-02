# show

A fast, lightweight file concatenation utility.

`show` writes one or more files to standard output, in the order given. It\
streams data instead of loading whole files into memory, so it works the same\
for a short note or a multi-gigabyte log.

## Features

- Concatenate any number of files to standard output
- Streams file contents in fixed-size chunks
- Optional tab rendering with `-t` / `--show-tabs`
- Binary-safe by default - bytes outside tab handling are written unchanged
- Clear errors with the failing file name
- Exits cleanly when the downstream pipe closes early

## Installation

From the project directory:

```
$ cargo install --path .
```

Or build a release binary:

```
$ cargo build --release
```

Requires Rust 1.75 or newer.

## Usage

```
$ show <FILE>...
```

`show` reads from the named files only; it does not read standard input.

### Examples

Display a single file:

```
$ show notes.txt
```

Concatenate several files into one output:

```
$ show header.txt body.txt footer.txt > document.txt
```

Display tab characters as the literal text `\t`:

```
$ show --show-tabs source.rs
```

The short form works too:

```
$ show -t source.rs
```

Number output lines with `-n`:

```
$ show --number-lines notes.txt
```

Flags can be combined:

```
$ show -nt source.rs
```

Running `show` without any files prints the usage message.

### Options

| Option                 | Description                    |
| ---------------------- | ------------------------------ |
| `-t`, `--show-tabs`    | Display tab characters as `\t` |
| `-n`, `--number-lines` | Number output lines            |
| `-h`, `--help`         | Print help                     |
| `-V`, `--version`      | Print version                  |

### Errors

Errors are written to standard error and the process exits with status `1`.

### Exit status

| Code | Meaning                             |
| ---- | ----------------------------------- |
| `0`  | Success                             |
| `1`  | A file could not be read or written |
| `2`  | Invalid command-line usage          |

## Development

```
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo run -- --help
```

## License

Licensed under the Apache License, Version 2.0.