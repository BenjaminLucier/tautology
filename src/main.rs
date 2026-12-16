//! The tautology.dev CLI.

mod theme;

use std::io::{ErrorKind, Write};
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;

/// The tautology.dev CLI.
#[derive(Parser)]
#[command(
    name = "tautology",
    version,
    about = "The tautology.dev CLI",
    styles = theme::clap_styles()
)]
struct Args {}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut stderr = anstream::stderr();
            let _ = writeln!(stderr, "{} {error:#}", theme::paint(theme::BAD, "error:"));
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let _args = Args::parse();
    let mut stdout = anstream::stdout();
    match writeln!(stdout, "It must be true.") {
        Ok(()) => {
            let _ = stdout.flush();
            Ok(())
        }
        // A closed pipe (`tautology | head`) is not a failure.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(error).context("writing to standard output"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn eponymous() {
        let left = true;
        let right = true;
        assert_eq!(left, right);
    }
}
