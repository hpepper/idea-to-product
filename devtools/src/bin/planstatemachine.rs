//! Workflow state tool for the idea-to-product agent workflow.
//!
//! Requirements: `devtools/docs/REQUIREMENTS.md`.
//! Design: `devtools/docs/DESIGN.md`; the command line lives in `devtools::cli`.

use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let outcome = devtools::cli::run(&args, &devtools::cli::today_utc());
    // A failed write to a closed pipe cannot be reported anywhere better,
    // and the exit status still tells the caller the outcome.
    let _ = std::io::stdout().write_all(outcome.stdout.as_bytes());
    let _ = std::io::stderr().write_all(outcome.stderr.as_bytes());
    ExitCode::from(outcome.exit)
}
