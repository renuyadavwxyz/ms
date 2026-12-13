//! `ms` command-line tool.
//!
//! ```text
//! $ ms "2 days" 1h 90000
//! 172800000
//! 3600000
//! 2m
//! $ ms --long 90000
//! 2 minutes
//! ```

use std::process::ExitCode;

const USAGE: &str = "\
Usage: ms [--long] <value>...

Converts each value and prints one result per line:
  a time string such as \"2 days\", \"1h\" or \"-.5hr\" -> milliseconds
  a plain number such as 90000                    -> short time string

Options:
  -l, --long     write out units in full (\"2 minutes\" instead of \"2m\")
  -h, --help     show this help
  -V, --version  show the version";

fn main() -> ExitCode {
    let mut options = ms::Options::default();
    let mut values = Vec::new();
    let mut only_values = false;

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            _ if only_values => values.push(arg),
            "--" => only_values = true,
            "-l" | "--long" => options.long = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("ms {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            // A negative number such as "-500" is a value, not an option.
            s if s.starts_with('-') && ms::parse(s).is_err() => {
                eprintln!("ms: unknown option {s:?}\n\n{USAGE}");
                return ExitCode::from(2);
            }
            _ => values.push(arg),
        }
    }

    if values.is_empty() {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }

    let mut status = ExitCode::SUCCESS;
    for value in &values {
        match convert(value, options) {
            Ok(out) => println!("{out}"),
            Err(err) => {
                eprintln!("ms: {err}");
                status = ExitCode::FAILURE;
            }
        }
    }
    status
}

/// Plain numbers are formatted; anything else is parsed.
fn convert(value: &str, options: ms::Options) -> Result<String, ms::Error> {
    let trimmed = value.trim();
    let is_plain_number = !trimmed.is_empty()
        && trimmed
            .trim_start_matches('-')
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.');
    match trimmed.parse::<f64>() {
        Ok(n) if is_plain_number => ms::format_with(n, options),
        _ => Ok(ms::parse(value)?.to_string()),
    }
}
